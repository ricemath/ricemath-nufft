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
@@EXPECT@@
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
        {   points    => [ 0.1, 0.2, 0.5, -0.3, -0.7, 0.9 ],
            strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
            sign      => 1,
            shape     => [ 3, 4 ],
        },
        {   points    => [ 1.0, -2.0, 0.3, 0.4, -1.1, 0.6 ],
            strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
            sign      => -1,
            shape     => [ 4, 4 ],
        },
    ],
    3 => [
        {   points    => [ 0.1, 0.2, 0.3, 0.5, -0.3, 0.4, -0.7, 0.9, 0.1 ],
            strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
            sign      => 1,
            shape     => [ 2, 3, 4 ],
        },
        {   points    => [ 1.0, -2.0, 0.3, 0.4, -1.1, 0.6, 0.2, 0.1, -0.5 ],
            strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
            sign      => -1,
            shape     => [ 4, 2, 2 ],
        },
    ],
    1 => [
        {   points    => [ 0.1, 0.5, -0.7 ],
            strengths => [ [ 1, 0 ], [ 0, 1 ], [ 0.5, -0.5 ] ],
            targets   => [ 0.3, -0.2, 1.1, 0.7 ],
            sign      => 1,
        },
        {   points    => [ 1.0, -2.0, 0.3 ],
            strengths => [ [ 2, 1 ], [ -1, 0.5 ], [ 0.25, 0.75 ] ],
            targets   => [ -1.5, 0.4, 0.9 ],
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

sub prod { my $p = 1; $p *= $_ for @_; return $p }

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
            my $sd = std_dev_for( { strengths => $type == 1 ? $vals : [ (0) x $n ] }, $dim );
            $sd = std_dev_for( { strengths => $vals }, $dim ) if $type == 1;
            $sd = _sd2( $n, $m, $dim ) if $type == 2;
            fn( $name, $f32 )->( @pre, $sd, $in->{sign}, $eps, { out => $out, variance => $var }, $scratch );
            return flat( @{$out}, @{$var} );
        }
        fn( $name, $f32 )->( @pre, $in->{sign}, $eps, $out, $scratch );
        return flat( @{$out} );
    };
}

sub _sd2 {
    my ( $n, $m, $dim ) = @_;
    return {
        strengths => [ map { [ 0.1 + 0.01 * $_, 0.1 ] } 1 .. $m ],
        points    => [ map { 0.01 * ( 1 + $_ % 3 ) } 1 .. $n * $dim ],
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
        my $setup = { count => $count, sign => $in->{sign}, eps => $eps, mode_order => 'fft' };
        my $len   = fn( 'nufft_scratch_len', $f32 )->( $modes, $eps );
        my $mem   = { order => [ (0) x $n ], scratch => zeros($len) };
        my $vals  = $type == 1
            ? [ @{ $in->{strengths} }, map { [ $_->[1], $_->[0] ] } @{ $in->{strengths} } ]
            : [ map { [ 0.1 * $_, 1 - 0.1 * $_ ] } 1 .. $count * $modes ];
        my $out_n = $count * ( $type == 1 ? $modes : $n );
        my ( $out, $var ) = ( zeros($out_n), zeros( $out_n, 3 ) );
        my $name = "nufft${type}_batch" . ( $unc ? '_u' : q{} );
        if ($unc) {
            my $sd = {
                strengths => [ map { [ 0.1 + 0.01 * $_, 0.1 ] } 1 .. scalar @{$vals} ],
                points    => [ map { 0.01 * ( 1 + $_ % 3 ) } 1 .. $n ],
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
            $in->{sign}, $eps, { out => $out, variance => $var }, $scratch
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
$CASE{nufft3}              = [ 1, targets_case('plain') ];
$CASE{nufft3_u}            = [ 1, targets_case('unc') ];
$CASE{nufft3_scratch_len}  = [ 1, targets_case('len') ];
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
    Math::RiceMath::Nufft::nufft1_2d( [ 0.1, 0.2 ], [ [ 1, 0 ] ], $sh, 1, 1e-6, zeros(12), zeros(1) );
};
isa_ok( $err, ['Math::RiceMath::Nufft::Error'], 'grid: class' );
is( $err->field, 'points', 'grid: field' );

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
    Math::RiceMath::Nufft::nufft3( [ 0.1, 0.2 ], [ [ 1, 0 ] ], [ 0.5 ], 1, 1e-6, zeros(1), zeros(1) );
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
