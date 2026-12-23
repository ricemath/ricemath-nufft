package main;

use strict;
use warnings;
use Carp        qw(croak);
use Digest::MD5 qw(md5_hex);
use Test2::V0;
use Math::RiceMath::Nufft qw();

# The expected digests are the MD5 of the packed result bits (big endian). They were written from
# one run of the Rust core through the C library; f32 results are packed with the 'f' format.
my %EXPECT = (
    'nudft1_direct:f64:0'     => 'd910600db3953b3344a2666575d05b9d',
    'nudft1_direct:f64:1'     => '4502e7390a8bdca1036b8a8e171df36a',
    'nudft1_direct:f32:0'     => 'a1abeb75d864fee30736e99136dd0f67',
    'nudft1_direct:f32:1'     => 'a326f80a96a75c1b73e58e9276daffa1',
    'nudft1_direct_u:f64:0'   => 'df4e53b6fc5f6c4aaded029889bc66fb',
    'nudft1_direct_u:f64:1'   => '5689c5ae5ae6192ddc94d1257a6fba77',
    'nudft1_direct_u:f32:0'   => 'b0f92938442b1dd63fdd2fb6e649d10b',
    'nudft1_direct_u:f32:1'   => '66d86ff04e66283fd6d5821f4f07229e',
    'nudft2_direct:f64:0'     => 'a76e51c4894599aa42cc6d7f512b7d5f',
    'nudft2_direct:f64:1'     => 'f8f6f937abfbb2dc1adc58cb6a7379df',
    'nudft2_direct:f32:0'     => '90f62ee96117ab962661354c56b4efd3',
    'nudft2_direct:f32:1'     => 'f413130c65853204ce3d4f2be2b925a4',
    'nufft1:f64:0'            => '6cc53cd3b07e43687ac8dd42c9ca3cd5',
    'nufft1:f64:1'            => 'f4bf91877e49e4e66460ea7947764bd0',
    'nufft1:f32:0'            => '3a0b2a78b2816d7714c9a112330695b7',
    'nufft1:f32:1'            => 'ded2b129b0cfe77408c24ec2f1d42f1e',
    'nufft1_u:f64:0'          => 'a2f8d57c27a7212d55a57dc60f5635ff',
    'nufft1_u:f64:1'          => '23a6df1d6e20af7388ce2fd2b3bc512e',
    'nufft1_u:f32:0'          => 'e74d9c7e039216deace7d861707eda33',
    'nufft1_u:f32:1'          => '2525295e3c3da64acf85fd4d334e0395',
    'nufft2:f64:0'            => '3086bd2f45f98fa0cd2a8a2f63f8c42a',
    'nufft2:f64:1'            => '289e4a747d2e485f67dd6e547256176f',
    'nufft2:f32:0'            => 'ccd125f2d674c0b9394ebe239774906e',
    'nufft2:f32:1'            => '88d49765f8874975082e988e41fb97a4',
    'nufft2_u:f64:0'          => '55c21a081a15d38173c8abc8f92a6a11',
    'nufft2_u:f64:1'          => '67cae77aedc8e9216d068ea0187bc5a2',
    'nufft2_u:f32:0'          => '9eef29057fc7a50487527eb3bd4baab7',
    'nufft2_u:f32:1'          => 'a7250d701dc225519b9f35ec0e75a8fc',
    'nufft_scratch_len:f64:0' => '6364d3f0f495b6ab9dcf8d3b5c6e0b01',
    'nufft_scratch_len:f64:1' => 'f718499c1c8cef6730f9fd03c8125cab',
    'nufft_scratch_len:f32:0' => '6364d3f0f495b6ab9dcf8d3b5c6e0b01',
    'nufft_scratch_len:f32:1' => 'f718499c1c8cef6730f9fd03c8125cab',
    'polar:f64:0'             => 'ddb064934eb134070a8708cc29911e07',
    'polar:f64:1'             => '2b3d8ccb7d4d2da14c758e76f903b47a',
    'polar:f32:0'             => '65ded3e603ab8e2f9737dfb470c87748',
    'polar:f32:1'             => 'bd213ecd823a5cb8c5714c8652a0d8aa',
);

my @INPUTS = (
    {   points    => [ 0.1,      0.5,      -0.7 ],
        strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
        std_dev   => {
            strengths => [ [ 0.1, 0.1 ], [ 0.2, 0.1 ], [ 0.1, 0.3 ] ],
            points    => [ 0.01,         0.02,         0.01 ]
        },
        sign      => 1,
        scratch_n => 4,
        value     => [ 1,   2 ],
        variance  => [ 0.1, 0.2, 0.05 ],
    },
    {   points    => [ 1.0,      -2.0,        0.3 ],
        strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
        std_dev   => {
            strengths => [ [ 0.3, 0.2 ], [ 0.1, 0.1 ], [ 0.2, 0.2 ] ],
            points    => [ 0.05,         0.01,         0.02 ]
        },
        sign      => -1,
        scratch_n => 100,
        value     => [ -3,  0.5 ],
        variance  => [ 0.4, 0.1, -0.02 ],
    },
);

my $EPS = 1e-6;
my $N   = 4;

sub zeros {
    my ($n) = @_;
    return [ map { [ 0, 0 ] } 1 .. $n ];
}

sub zeros3 {
    my ($n) = @_;
    return [ map { [ 0, 0, 0 ] } 1 .. $n ];
}

sub flat {
    my @items = @_;
    return map { ref $_ ? @{$_} : $_ } @items;
}

# Each case: the name, then a code ref that makes the result list from a set and the f32 flag.
my %CASE = (
    polar => sub {
        my ( $input, $f32 ) = @_;
        my $fn = $f32 ? \&Math::RiceMath::Nufft::polar_f32 : \&Math::RiceMath::Nufft::polar;
        my $r  = $fn->( $input->{value}, $input->{variance} );
        return @{$r}{qw(amplitude amplitude_std_dev phase phase_std_dev)};
    },
    nudft1_direct => sub {
        my ( $input, $f32 ) = @_;
        my $fn
            = $f32
            ? \&Math::RiceMath::Nufft::nudft1_direct_f32
            : \&Math::RiceMath::Nufft::nudft1_direct;
        my $out = zeros($N);
        $fn->( $input->{points}, $input->{strengths}, $input->{sign}, $out );
        return flat( @{$out} );
    },
    nudft1_direct_u => sub {
        my ( $input, $f32 ) = @_;
        my $fn
            = $f32
            ? \&Math::RiceMath::Nufft::nudft1_direct_u_f32
            : \&Math::RiceMath::Nufft::nudft1_direct_u;
        my ( $out, $var ) = ( zeros($N), zeros3($N) );
        $fn->(
            $input->{points}, $input->{strengths}, $input->{std_dev}, $input->{sign}, $out, $var
        );
        return flat( @{$out}, @{$var} );
    },
    nudft2_direct => sub {
        my ( $input, $f32 ) = @_;
        my $fn
            = $f32
            ? \&Math::RiceMath::Nufft::nudft2_direct_f32
            : \&Math::RiceMath::Nufft::nudft2_direct;
        my $out = zeros( scalar @{ $input->{points} } );
        $fn->( $input->{points}, $input->{strengths}, $input->{sign}, $out );
        return flat( @{$out} );
    },
    nufft_scratch_len => sub {
        my ( $input, $f32 ) = @_;
        my $fn
            = $f32
            ? \&Math::RiceMath::Nufft::nufft_scratch_len_f32
            : \&Math::RiceMath::Nufft::nufft_scratch_len;
        return $fn->( $input->{scratch_n}, $f32 ? 1e-4 : $EPS );
    },
    nufft1 => sub {
        my ( $input, $f32 )     = @_;
        my ( $fn,    $len )     = _fast( $f32, 'nufft1' );
        my ( $out,   $scratch ) = ( zeros($N), zeros($len) );
        $fn->( $input->{points}, $input->{strengths}, $input->{sign}, _eps($f32), $out, $scratch );
        return flat( @{$out} );
    },
    nufft2 => sub {
        my ( $input, $f32 )     = @_;
        my ( $fn,    $len )     = _fast( $f32, 'nufft2' );
        my ( $out,   $scratch ) = ( zeros( scalar @{ $input->{points} } ), zeros($len) );
        $fn->( $input->{points}, $input->{strengths}, $input->{sign}, _eps($f32), $out, $scratch );
        return flat( @{$out} );
    },
    nufft1_u => sub {
        my ( $input, $f32 ) = @_;
        my ( $fn,    $len ) = _fast( $f32, 'nufft1_u' );
        my ( $out, $var, $scratch ) = ( zeros($N), zeros3($N), zeros($len) );
        $fn->(
            $input->{points}, $input->{strengths}, $input->{std_dev}, $input->{sign}, _eps($f32),
            $out, $var, $scratch
        );
        return flat( @{$out}, @{$var} );
    },
    nufft2_u => sub {
        my ( $input, $f32 ) = @_;
        my ( $fn, $len )    = _fast( $f32, 'nufft2_u' );
        my $n = scalar @{ $input->{points} };
        my ( $out, $var, $scratch ) = ( zeros($n), zeros3($n), zeros($len) );
        $fn->(
            $input->{points}, $input->{strengths}, $input->{std_dev}, $input->{sign}, _eps($f32),
            $out, $var, $scratch
        );
        return flat( @{$out}, @{$var} );
    },
);

sub _eps { my ($f32) = @_; return $f32 ? 1e-4 : $EPS }

sub _fast {
    my ( $f32, $name ) = @_;
    my $suffix = $f32 ? '_f32' : q{};
    no strict q{refs};    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- looks the sub up by name
    my $fn  = \&{"Math::RiceMath::Nufft::$name$suffix"};
    my $len = &{"Math::RiceMath::Nufft::nufft_scratch_len$suffix"}( $N, _eps($f32) );
    return ( $fn, $len );
}

sub digest {
    my ( $f32, @values ) = @_;
    my $format = $f32 ? 'f>*' : 'd>*';
    return md5_hex( pack $format, @values );
}

my $generate = grep { $_ eq 'generate' } @ARGV;
for my $name ( sort keys %CASE ) {
    for my $f32 ( 0, 1 ) {
        for my $i ( 0 .. $#INPUTS ) {
            my $key = join q{:}, $name, $f32 ? 'f32' : 'f64', $i;
            my @got = $CASE{$name}->( $INPUTS[$i], $f32 );
            my $sum = $name eq 'nufft_scratch_len' ? md5_hex("@got") : digest( $f32, @got );
            if ($generate) { print "        '$key' => '$sum',\n"; next }
            is( $sum, $EXPECT{$key}, "$key bits" );
        }
    }
}
exit 0 if $generate;

# One error case for each module.
my $bad = [ [ 1, 0 ] ];
my $out = zeros(4);
my $err;

$err = dies { Math::RiceMath::Nufft::polar( [ 'nan' + 0, 0 ], [ 1, 1, 0 ] ) };
isa_ok( $err, ['Math::RiceMath::Nufft::Error::InvalidInput'], 'uncertainty: class' );
is( $err->field,     'value',        'uncertainty: field' );
is( $err->status,    $err->kind,     'uncertainty: status is the kind' );
is( $err->kind_name, 'InvalidInput', 'uncertainty: kind name' );
like( "$err", qr/value/, 'uncertainty: string' );

$err = dies { Math::RiceMath::Nufft::nudft1_direct( [ 0.1, 0.2 ], $bad, 1, $out ) };
isa_ok( $err, ['Math::RiceMath::Nufft::Error::Length'], 'nudft: class' );
is( $err->field,    'strengths', 'nudft: field' );
is( $err->expected, 2,           'nudft: expected' );
is( $err->found,    1,           'nudft: found' );

$err = dies { Math::RiceMath::Nufft::nufft1( [ 0.1, 0.2 ], $bad, 1, $EPS, $out, zeros(1) ) };
isa_ok( $err, ['Math::RiceMath::Nufft::Error'], 'line: class' );
is( $err->field, 'strengths', 'line: field' );

# The library is missing.
{
    local $ENV{RICEMATH_NUFFT_LIB} = '/nonexistent/none.so';
    my $path = Math::RiceMath::Nufft::FFI::find_library();
    ok( -f $path, 'the default path is used when the variable is wrong' );
}

# Every name of @EXPORT_OK has POD.
my $pm = $INC{'Math/RiceMath/Nufft.pm'};
open my $fh, '<', $pm or croak "open $pm: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh or croak "close $pm: $!";
for my $name (@Math::RiceMath::Nufft::EXPORT_OK) {
    like( $pod, qr/^=head2\s+\Q$name\E\s*$/xms, "POD for $name" );
}

done_testing;

1;
