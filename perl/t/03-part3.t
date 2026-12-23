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
    'nufft1_2d:f64:0'              => '50e97c4c2aeb37b27d22108bccafdb7c',
    'nufft1_2d:f64:1'              => 'a67076c25dcacfd92aeec171dffadd48',
    'nufft1_2d:f32:0'              => 'f58f8f9d80da42ee9fadd0e65359bf36',
    'nufft1_2d:f32:1'              => '4188af89b8ae679a897166bc31e35a98',
    'nufft1_2d_u:f64:0'            => 'ffb4cdd9a61cea25bcd394b9c4936f8a',
    'nufft1_2d_u:f64:1'            => '686f7aa9b4ec69ca40cc306cc0b5758f',
    'nufft1_2d_u:f32:0'            => 'f33c72607e904089824ea775e68cd47b',
    'nufft1_2d_u:f32:1'            => '10d5fbd9714bcec1ca74ea2c53f439b3',
    'nufft1_3d:f64:0'              => '74743dc77882584996176209f247630d',
    'nufft1_3d:f64:1'              => 'b4bb9b2a0882ea82173ed075c51eda9c',
    'nufft1_3d:f32:0'              => '45625b9c0cc315e986ec63580921e036',
    'nufft1_3d:f32:1'              => 'bd4c8ac4cc7be95cd7c519b1d9ce8f2a',
    'nufft1_3d_u:f64:0'            => '6309159cbb4563055834f1c3608d2eac',
    'nufft1_3d_u:f64:1'            => 'df337f926131ce2abfad4dddb0cddeee',
    'nufft1_3d_u:f32:0'            => '8297de67f7ae346f648ef3545a82e41d',
    'nufft1_3d_u:f32:1'            => '23c4d582086a478ec1c612cc979ab424',
    'nufft1_batch:f64:0'           => '0de16bf895e7307a0127348c6ae87f44',
    'nufft1_batch:f64:1'           => 'd604949709ed62c76350fd88bab2c906',
    'nufft1_batch:f32:0'           => '1d98a65656e0188bda0811db1325a2f7',
    'nufft1_batch:f32:1'           => 'df358455d8904b1301712bda713ccbec',
    'nufft1_batch_u:f64:0'         => '9bf09f440ae2a230d33c0178c94327a5',
    'nufft1_batch_u:f64:1'         => 'c1c7f0d86f7bf797d5ca1a65a839604d',
    'nufft1_batch_u:f32:0'         => 'b114d6d8fa2ed5eac8ab0ce231e3cc6b',
    'nufft1_batch_u:f32:1'         => 'a6f0acd46e48abaaf1b0c3a04795e290',
    'nufft2_2d:f64:0'              => '10ec8c2e356cdcbf8ea4d1bb00be4e37',
    'nufft2_2d:f64:1'              => 'ef9e7c25615ba087093d093d33edaa2a',
    'nufft2_2d:f32:0'              => '80ff07f53843782610bf1300b1a1ff6f',
    'nufft2_2d:f32:1'              => 'db64c35b851e0c72ece645fa489fdcaf',
    'nufft2_2d_u:f64:0'            => 'f63adc5cffff53a7694548edebe34dae',
    'nufft2_2d_u:f64:1'            => 'c1eb93fdbccef469f5b7c0fda5f37b45',
    'nufft2_2d_u:f32:0'            => '0d9fde14e8a1ec7d3770a3095586a67a',
    'nufft2_2d_u:f32:1'            => 'e55a00225a7d30f11a0b454fef07af35',
    'nufft2_3d:f64:0'              => '79c5439a029a8b64dd71a78aa4c86599',
    'nufft2_3d:f64:1'              => '6b85e67bf1a56d4bf59eb73dfcacdc0c',
    'nufft2_3d:f32:0'              => '1ba1f30e9117f20219afdbad126baefc',
    'nufft2_3d:f32:1'              => '05b2ad8340fca334b0c711daeccf3b90',
    'nufft2_3d_u:f64:0'            => '857a9bcb457e1a0224ba732b5c535027',
    'nufft2_3d_u:f64:1'            => '0ee8d95e34ec2c315b28e706f3de208f',
    'nufft2_3d_u:f32:0'            => 'c1e789b2cddfe351b0b11cb45d776224',
    'nufft2_3d_u:f32:1'            => '78d531af398c92bb611a611edf944b24',
    'nufft2_batch:f64:0'           => '67cce4f52471fde3193e4067398a4061',
    'nufft2_batch:f64:1'           => '95305dbb798a66867b33d06f025cef04',
    'nufft2_batch:f32:0'           => 'e23f39bb5438401480c6a8a0c4b98189',
    'nufft2_batch:f32:1'           => '6014db17a6ea6ef75da91cea6929b897',
    'nufft2_batch_u:f64:0'         => 'b66a943e116f604a40f19365521c299b',
    'nufft2_batch_u:f64:1'         => 'f85458559726888f06174c8469645df5',
    'nufft2_batch_u:f32:0'         => '7f2cf5fb0d3eea935249aeb3ab700918',
    'nufft2_batch_u:f32:1'         => 'c7f73c813bb066c2dfbbaa7961ef7d80',
    'nufft3:f64:0'                 => '220b2153ab98600754d291d98ded3e96',
    'nufft3:f64:1'                 => '7e841e5e763a0be81b56986520e90315',
    'nufft3:f32:0'                 => '0998818020fd760f97cf981a48bafa80',
    'nufft3:f32:1'                 => '33bef696de3f469b7387031a7900c65b',
    'nufft3_scratch_len:f64:0'     => '839ab46820b524afda05122893c2fe8e',
    'nufft3_scratch_len:f64:1'     => '53c3bce66e43be4f209556518c2fcb54',
    'nufft3_scratch_len:f32:0'     => '6c4b761a28b734fe93831e3fb400ce87',
    'nufft3_scratch_len:f32:1'     => '839ab46820b524afda05122893c2fe8e',
    'nufft3_u:f64:0'               => 'dfb170c728b2a83bebb8cc0bc56bf5f5',
    'nufft3_u:f64:1'               => '1718e044a64b0cea7b93e800cc95d21f',
    'nufft3_u:f32:0'               => '565c0ffe165f61051495093a9086e075',
    'nufft3_u:f32:1'               => '05a4eb05c9b74d66413151e58d944362',
    'nufft_grid_scratch_len:f64:0' => '4ca82782c5372a547c104929f03fe7a9',
    'nufft_grid_scratch_len:f64:1' => '4ca82782c5372a547c104929f03fe7a9',
    'nufft_grid_scratch_len:f32:0' => '4ca82782c5372a547c104929f03fe7a9',
    'nufft_grid_scratch_len:f32:1' => '4ca82782c5372a547c104929f03fe7a9',
);

my $NS = 'Math::RiceMath::Nufft::';

sub zeros {
    my ( $n, $w ) = @_;
    return [ map { [ (0) x ( $w || 2 ) ] } 1 .. $n ];
}

sub flat {
    my @items = @_;
    return map { ref $_ ? @{$_} : $_ } @items;
}

sub eps_of { my ($f32) = @_; return $f32 ? 1e-4 : 1e-6 }

sub fn {
    my ( $name, $f32 ) = @_;
    no strict q{refs};    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- looks the sub up by name
    return \&{ $NS . $name . ( $f32 ? '_f32' : q{} ) };
}

# Two sets of values for each dimension: points, strengths, modes, standard deviations.
my %SET = (
    2 => [
        {   points    => [ [ 0.1, 0.2 ], [ 0.5, -0.3 ], [ -0.7, 0.9 ] ],
            strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
            sign      => 1,
            shape     => [ 3, 4 ],
        },
        {   points    => [ [ 1.0, -2.0 ], [ 0.3, 0.4 ], [ -1.1, 0.6 ] ],
            strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
            sign      => -1,
            shape     => [ 4, 4 ],
        },
    ],
    3 => [
        {   points    => [ [ 0.1, 0.2, 0.3 ], [ 0.5, -0.3, 0.4 ], [ -0.7, 0.9, 0.1 ] ],
            strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
            sign      => 1,
            shape     => [ 2, 3, 4 ],
        },
        {   points    => [ [ 1.0, -2.0, 0.3 ], [ 0.4, -1.1, 0.6 ], [ 0.2, 0.1, -0.5 ] ],
            strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
            sign      => -1,
            shape     => [ 4, 2, 2 ],
        },
    ],
    1 => [
        {   points    => [ 0.1,      0.5,      -0.7 ],
            strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
            targets   => [ 0.3,      -0.2,     1.1, 0.7 ],
            sign      => 1,
        },
        {   points    => [ 1.0,      -2.0,        0.3 ],
            strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
            targets   => [ -1.5,     0.4,         0.9 ],
            sign      => -1,
        },
    ],
);

sub std_dev_for {
    my ( $in, $dim ) = @_;
    my $n = scalar @{ $in->{strengths} };
    return {
        strengths => [ map { [ 0.1 + 0.05 * $_, 0.1 ] } 0 .. $n - 1 ],
        points    => [ map { 0.01 * ( 1 + $_ % 3 ) } 0 .. $n * $dim - 1 ],
    };
}

sub prod {
    my @factors = @_;
    my $p       = 1;
    $p *= $_ for @factors;
    return $p;
}

sub row_of {
    my ( $r, $dim ) = @_;
    return [ map { 0.01 * ( 1 + ( $r + $_ ) % 3 ) } 1 .. $dim ];
}

# The grid functions: 2d and 3d, types 1 and 2, with and without the variance.
sub grid_case {
    my ( $dim, $type, $unc ) = @_;
    return sub {
        my ( $in, $f32 ) = @_;
        my $eps   = eps_of($f32);
        my $name  = "nufft${type}_${dim}d" . ( $unc ? '_u' : q{} );
        my $len   = fn( 'nufft_grid_scratch_len', $f32 )->( $in->{shape}, $eps );
        my $n     = scalar @{ $in->{strengths} };
        my $m     = prod( @{ $in->{shape} } );
        my $out_n = $type == 1 ? $m : $n;
        my $modes = [ map { [ 0.1 * $_, 1 - 0.05 * $_ ] } 1 .. $m ];
        my $vals  = $type == 1 ? $in->{strengths} : $modes;
        my @pre   = ( $in->{points}, $vals, $in->{shape} );
        my ( $out, $var, $scratch ) = ( zeros($out_n), zeros( $out_n, 3 ), zeros($len) );

        if ($unc) {
            my $sd = _sd2( scalar @{$vals}, $n, $dim );
            fn( $name, $f32 )
                ->( @pre, $sd, $in->{sign}, $eps, { out => $out, variance => $var }, $scratch );
            return flat( @{$out}, @{$var} );
        }
        fn( $name, $f32 )->( @pre, $in->{sign}, $eps, $out, $scratch );
        return flat( @{$out} );
    };
}

sub _sd2 {
    my ( $m, $n, $dim ) = @_;
    return {
        strengths => [ map { [ 0.1 + 0.01 * $_, 0.1 ] } 1 .. $m ],
        points    => [ map { row_of( $_, $dim ) } 1 .. $n ],
    };
}

sub batch_case {
    my ( $type, $unc ) = @_;
    return sub {
        my ( $in, $f32 ) = @_;
        my $eps   = eps_of($f32);
        my $count = 2;
        my $modes = 4;
        my $n     = scalar @{ $in->{points} };
        my $setup = {
            count      => $count,
            sign       => $in->{sign},
            eps        => $eps,
            mode_order => $unc ? 'rising' : 'fft'
        };
        my $len = fn( 'nufft_scratch_len', $f32 )->( $modes, $eps );
        my $mem = { order => [ (0) x $n ], scratch => zeros($len) };
        my $vals
            = $type == 1
            ? [ @{ $in->{strengths} }, map { [ $_->[1], $_->[0] ] } @{ $in->{strengths} } ]
            : [ map { [ 0.1 * $_, 1 - 0.1 * $_ ] } 1 .. $count * $modes ];
        my $out_n = $count * ( $type == 1 ? $modes : $n );
        my ( $out, $var ) = ( zeros($out_n), zeros( $out_n / $count, 3 ) );
        my $name = "nufft${type}_batch" . ( $unc ? '_u' : q{} );

        if ($unc) {
            my $sd = {
                strengths => [ map { [ 0.1 + 0.01 * $_, 0.1 ] } 1 .. ( $type == 1 ? $n : $modes ) ],
                points    => [ (0) x $n ],    # a batch needs zero position errors
            };
            fn( $name, $f32 )->( $in->{points}, $vals, $sd, $setup, $out, $var, $mem );
            return flat( @{$out}, @{$var}, @{ $mem->{order} } );
        }
        fn( $name, $f32 )->( $in->{points}, $vals, $setup, $out, $mem );
        return flat( @{$out}, @{ $mem->{order} } );
    };
}

sub targets_case {
    my ($which) = @_;
    return sub {
        my ( $in, $f32 ) = @_;
        my $eps = eps_of($f32);
        my $len = fn( 'nufft3_scratch_len', $f32 )->( $in->{points}, $in->{targets}, $eps );
        my $m   = scalar @{ $in->{targets} };
        return $len if $which eq 'len';
        my ( $out, $var, $scratch ) = ( zeros($m), zeros( $m, 3 ), zeros($len) );
        if ( $which eq 'plain' ) {
            fn( 'nufft3', $f32 )->(
                $in->{points}, $in->{strengths}, $in->{targets}, $in->{sign}, $eps, $out, $scratch
            );
            return flat( @{$out} );
        }
        fn( 'nufft3_u', $f32 )->(
            $in->{points}, $in->{strengths}, $in->{targets}, std_dev_for( $in, 1 ),
            $in->{sign},   $eps, { out => $out, variance => $var }, $scratch
        );
        return flat( @{$out}, @{$var} );
    };
}

my %CASE;
for my $dim ( 2, 3 ) {
    for my $type ( 1, 2 ) {
        for my $unc ( 0, 1 ) {
            $CASE{ "nufft${type}_${dim}d" . ( $unc ? '_u' : q{} ) }
                = [ $dim, grid_case( $dim, $type, $unc ) ];
        }
    }
}
for my $type ( 1, 2 ) {
    for my $unc ( 0, 1 ) {
        $CASE{ "nufft${type}_batch" . ( $unc ? '_u' : q{} ) } = [ 1, batch_case( $type, $unc ) ];
    }
}
$CASE{nufft3}                 = [ 1, targets_case('plain') ];
$CASE{nufft3_u}               = [ 1, targets_case('unc') ];
$CASE{nufft3_scratch_len}     = [ 1, targets_case('len') ];
$CASE{nufft_grid_scratch_len} = [
    2,
    sub {
        my ( $in, $f32 ) = @_;
        return fn( 'nufft_grid_scratch_len', $f32 )->( $in->{shape}, eps_of($f32) );
    }
];

sub digest {
    my ( $f32, @values ) = @_;
    return md5_hex( pack( $f32 ? 'f>*' : 'd>*', @values ) );
}

my $generate = grep { $_ eq 'generate' } @ARGV;
for my $name ( sort keys %CASE ) {
    my ( $dim, $code ) = @{ $CASE{$name} };
    for my $f32 ( 0, 1 ) {
        for my $i ( 0, 1 ) {
            my $key = join q{:}, $name, $f32 ? 'f32' : 'f64', $i;
            my @got = $code->( $SET{$dim}[$i], $f32 );
            my $sum = $name =~ /scratch_len/xms ? md5_hex("@got") : digest( $f32, @got );
            if ($generate) { print "    '$key' => '$sum',\n"; next }
            is( $sum, $EXPECT{$key}, "$key bits" );
        }
    }
}
exit 0 if $generate;

# One error case for each module: grid, plan, targets.
my $err;
my $sh = [ 3, 4 ];
$err = dies {
    Math::RiceMath::Nufft::nufft1_2d(
        [ [ 0.1, 0.2 ], [ 0.3, 0.4 ] ],
        [ [ 1,   0 ] ],
        $sh, 1, 1e-6, zeros(12), zeros(1)
    );
};
isa_ok( $err, ['Math::RiceMath::Nufft::Error::Length'], 'grid: class' );
is( $err->field,    'strengths', 'grid: field' );
is( $err->expected, 2,           'grid: expected' );
is( $err->found,    1,           'grid: found' );

$err = dies {
    Math::RiceMath::Nufft::nufft1_batch(
        [ 0.1, 0.2 ],
        [ [ 1, 0 ] ],
        { count => 2, sign => 1, eps => 1e-6, mode_order => 'rising' },
        zeros(4), { order => [ 0, 0 ], scratch => zeros(1) }
    );
};
isa_ok( $err, ['Math::RiceMath::Nufft::Error'], 'plan: class' );
ok( length $err->field, 'plan: field' );

$err = dies {
    Math::RiceMath::Nufft::nufft3( [ 0.1, 0.2 ], [ [ 1, 0 ] ], [0.5], 1, 1e-6, zeros(1), zeros(1) );
};
isa_ok( $err, ['Math::RiceMath::Nufft::Error::Length'], 'targets: class' );
is( $err->field,    'strengths', 'targets: field' );
is( $err->expected, 2,           'targets: expected' );
is( $err->found,    1,           'targets: found' );

$err = dies { Math::RiceMath::Nufft::nufft_grid_scratch_len( [3], 1e-6 ) };
like( $err, qr/axes/xms, 'grid: shape of one axis' );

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
