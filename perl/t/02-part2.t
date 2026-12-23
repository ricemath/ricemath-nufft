use strict;
use warnings;
use Digest::MD5 qw(md5_hex);
use Test2::V0;
use Math::RiceMath::Nufft qw();

# The expected digests are the MD5 of the packed result bits (big endian). They were written from
# one run of the Rust core through the C library; f32 results are packed with the 'f' format.
my %EXPECT = ();

my @SETS = (
    {   points    => [ 0.1,  0.5,  -0.7 ],
        strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
        std_dev   => { strengths => [ [ 0.1, 0.1 ], [ 0.2, 0.1 ], [ 0.1, 0.3 ] ], points => [ 0.01, 0.02, 0.01 ] },
        sign      => 1,
        scratch_n => 4,
        value     => [ 1, 2 ],
        variance  => [ 0.1, 0.2, 0.05 ],
    },
    {   points    => [ 1.0, -2.0, 0.3 ],
        strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
        std_dev   => { strengths => [ [ 0.3, 0.2 ], [ 0.1, 0.1 ], [ 0.2, 0.2 ] ], points => [ 0.05, 0.01, 0.02 ] },
        sign      => -1,
        scratch_n => 100,
        value     => [ -3, 0.5 ],
        variance  => [ 0.4, 0.1, -0.02 ],
    },
);

my $EPS = 1e-6;
my $N   = 4;

sub zeros { my ($n) = @_; return [ map { [ 0, 0 ] } 1 .. $n ] }
sub zeros3 { my ($n) = @_; return [ map { [ 0, 0, 0 ] } 1 .. $n ] }

sub flat { return map { ref $_ ? @{$_} : $_ } @_ }

# Each case: the name, then a code ref that makes the result list from a set and the f32 flag.
my %CASE = (
    polar => sub {
        my ( $set, $f32 ) = @_;
        my $fn = $f32 ? \&Math::RiceMath::Nufft::polar_f32 : \&Math::RiceMath::Nufft::polar;
        my $r  = $fn->( $set->{value}, $set->{variance} );
        return @{$r}{qw(amplitude amplitude_std_dev phase phase_std_dev)};
    },
    nudft1_direct => sub {
        my ( $set, $f32 ) = @_;
        my $fn  = $f32 ? \&Math::RiceMath::Nufft::nudft1_direct_f32 : \&Math::RiceMath::Nufft::nudft1_direct;
        my $out = zeros($N);
        $fn->( $set->{points}, $set->{strengths}, $set->{sign}, $out );
        return flat( @{$out} );
    },
    nudft1_direct_u => sub {
        my ( $set, $f32 ) = @_;
        my $fn  = $f32 ? \&Math::RiceMath::Nufft::nudft1_direct_u_f32 : \&Math::RiceMath::Nufft::nudft1_direct_u;
        my ( $out, $var ) = ( zeros($N), zeros3($N) );
        $fn->( $set->{points}, $set->{strengths}, $set->{std_dev}, $set->{sign}, $out, $var );
        return flat( @{$out}, @{$var} );
    },
    nudft2_direct => sub {
        my ( $set, $f32 ) = @_;
        my $fn  = $f32 ? \&Math::RiceMath::Nufft::nudft2_direct_f32 : \&Math::RiceMath::Nufft::nudft2_direct;
        my $out = zeros( scalar @{ $set->{points} } );
        $fn->( $set->{points}, $set->{strengths}, $set->{sign}, $out );
        return flat( @{$out} );
    },
    nufft_scratch_len => sub {
        my ( $set, $f32 ) = @_;
        my $fn = $f32 ? \&Math::RiceMath::Nufft::nufft_scratch_len_f32 : \&Math::RiceMath::Nufft::nufft_scratch_len;
        return $fn->( $set->{scratch_n}, $f32 ? 1e-4 : $EPS );
    },
    nufft1 => sub {
        my ( $set, $f32 ) = @_;
        my ( $fn, $len ) = _fast( $f32, 'nufft1' );
        my ( $out, $scratch ) = ( zeros($N), zeros($len) );
        $fn->( $set->{points}, $set->{strengths}, $set->{sign}, _eps($f32), $out, $scratch );
        return flat( @{$out} );
    },
    nufft2 => sub {
        my ( $set, $f32 ) = @_;
        my ( $fn, $len ) = _fast( $f32, 'nufft2' );
        my ( $out, $scratch ) = ( zeros( scalar @{ $set->{points} } ), zeros($len) );
        $fn->( $set->{points}, $set->{strengths}, $set->{sign}, _eps($f32), $out, $scratch );
        return flat( @{$out} );
    },
    nufft1_u => sub {
        my ( $set, $f32 ) = @_;
        my ( $fn, $len ) = _fast( $f32, 'nufft1_u' );
        my ( $out, $var, $scratch ) = ( zeros($N), zeros3($N), zeros($len) );
        $fn->(
            $set->{points}, $set->{strengths}, $set->{std_dev}, $set->{sign}, _eps($f32), $out, $var,
            $scratch
        );
        return flat( @{$out}, @{$var} );
    },
    nufft2_u => sub {
        my ( $set, $f32 ) = @_;
        my ( $fn, $len ) = _fast( $f32, 'nufft2_u' );
        my $n = scalar @{ $set->{points} };
        my ( $out, $var, $scratch ) = ( zeros($n), zeros3($n), zeros($len) );
        $fn->(
            $set->{points}, $set->{strengths}, $set->{std_dev}, $set->{sign}, _eps($f32), $out, $var,
            $scratch
        );
        return flat( @{$out}, @{$var} );
    },
);

sub _eps { my ($f32) = @_; return $f32 ? 1e-4 : $EPS }

sub _fast {
    my ( $f32, $name ) = @_;
    my $suffix = $f32 ? '_f32' : q{};
    no strict 'refs';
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
        for my $i ( 0 .. $#SETS ) {
            my $key = join q{:}, $name, $f32 ? 'f32' : 'f64', $i;
            my @got = $CASE{$name}->( $SETS[$i], $f32 );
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
is( $err->field,  'value',                       'uncertainty: field' );
is( $err->status, $err->kind,                    'uncertainty: status is the kind' );
is( $err->kind_name, 'InvalidInput',             'uncertainty: kind name' );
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
open my $fh, '<', $pm or die "open $pm: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh or die "close $pm: $!";
for my $name (@Math::RiceMath::Nufft::EXPORT_OK) {
    like( $pod, qr/^=head2\s+\Q$name\E\s*$/xms, "POD for $name" );
}

done_testing;
