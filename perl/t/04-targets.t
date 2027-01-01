package main;

use strict;
use warnings;
use Carp       qw(croak);
use FindBin    qw($Bin);
use File::Spec ();
use Test2::V0;
use Math::RiceMath::Nufft ();

my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
my $data = File::Spec->catfile( $root, 'tests', 'data', 'plain_api.tsv' );
skip_all('repository replay data is absent') if !-f $data;

sub text_of {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my $source   = text_of( File::Spec->catfile( $root, 'tests', 'plain_api.rs' ) );
my %expected = map { split /\t/xms, $_, 2 } split /\n/xms, text_of($data);

# Read the existing replay inputs, without a second copy of their numbers.
sub input_rows {
    my ( $key, $width ) = @_;
    my ($body) = $source =~ /^const\s+\Q$key\E\s*:.*?=\s*(.*?);/xms;
    croak "no replay input $key" if !defined $body;
    my @values = $body =~ /(-?\d+(?:\.\d+)?(?:e[+-]?\d+)?)/xmsg;
    my @rows;
    push @rows, [ splice @values, 0, $width ] while @values;
    return \@rows;
}

sub zeros {
    my ( $n, $width ) = @_;
    return [ map { [ (0) x $width ] } 1 .. $n ];
}

sub replay_value {
    my ($key) = @_;
    my $value = $expected{$key};
    croak "no replay result $key" if !defined $value;
    return $value;
}

# Given the saved API rows, dimension dispatch must replay their lengths and values.
for my $dim ( 2, 3 ) {
    my $points    = input_rows( "P$dim", $dim );
    my $targets   = input_rows( "T$dim", $dim );
    my $strengths = input_rows( "S$dim", 2 );
    my $eps       = $dim == 2 ? 1e-6 : 1e-7;
    my $sign      = $dim == 2 ? -1   : 1;
    my ($length) = replay_value("nufft3_scratch_len(&P$dim, &T$dim, 1e-6_f64)") =~ /Ok\((\d+)\)/xms;
    is( Math::RiceMath::Nufft::nufft3_scratch_len( $points, $targets, 1e-6 ),
        $length, "${dim}d scratch length replays tests/data" );
    my $len = Math::RiceMath::Nufft::nufft3_scratch_len( $points, $targets, $eps );
    my $n   = scalar @{$targets};
    my ( $out, $var, $scratch ) = ( zeros( $n, 2 ), zeros( $n, 3 ), $dim == 2 ? zeros( $len, 2 ) : $len );
    Math::RiceMath::Nufft::nufft3( $points, $strengths, $targets, $sign, $eps, $out, $scratch );
    my $sign_name = $sign == 1 ? 'Plus'  : 'Minus';
    my $work      = $dim == 2  ? '40000' : '2_200_000';
    my $eps_text  = $dim == 2  ? '1e-6'  : '1e-7';
    my $key
        = "with(&zeros($n), |out| nufft3(&P$dim, &S$dim, &T$dim, Sign::$sign_name, $eps_text, out, &mut zeros($work)))";
    my @want = replay_value($key) =~ /(?:re|im):\s*([^\s,}]+)/xmsg;
    my @got  = map { @{$_} } @{$out};
    is( scalar @got, scalar @want, "${dim}d replay result length" );

    for my $i ( 0 .. $#want ) {
        is( $got[$i], 0 + $want[$i], "${dim}d replay result $i has the same value" );
    }
    my $sd  = { strengths => [ [ 0, 0 ] ], points => [ [ (0) x $dim ] ] };
    my $unc = zeros( $n, 2 );
    Math::RiceMath::Nufft::nufft3_u( $points, $strengths, $targets, $sd, $sign, $eps,
        { out => $unc, variance => $var }, $scratch );
    is( $unc, $out,           "${dim}d uncertain values have the plain bits" );
    is( $var, zeros( $n, 3 ), "${dim}d zero deviations give zero variance" );

    # Project one target onto one axis and compare both paths with nonzero deviations.
    my $measured = { strengths => [ [ 1, 2 ] ], points => [ [ (1) x $dim ] ] };
    Math::RiceMath::Nufft::nufft3_u( $points, $strengths, $targets, $measured, $sign, $eps,
        { out => $unc, variance => $var }, $scratch );
    for my $j ( 0 .. $n - 1 ) {
        my $target = $targets->[$j];
        my @projected;
        for my $point ( @{$points} ) {
            my $dot = 0;
            $dot += $point->[$_] * $target->[$_] for 0 .. $dim - 1;
            push @projected, $dot;
        }
        my $square = 0;
        $square += $_ * $_ for @{$target};
        my $dev  = { strengths => [ [ 1, 2 ] ], points => [ sqrt $square ] };
        my $size = Math::RiceMath::Nufft::nufft3_scratch_len( \@projected, [1], $eps );
        my ( $value, $variance ) = ( zeros( 1, 2 ), zeros( 1, 3 ) );
        Math::RiceMath::Nufft::nufft3_u(
            \@projected, $strengths, [1], $dev, $sign, $eps,
            { out => $value, variance => $variance },
            $size    # a count: no scratch list is built
        );
        for my $k ( 0 .. 2 ) {
            my $ref = $variance->[0][$k];
            ok( abs( $var->[$j][$k] - $ref ) < 1e-5 * ( 1 + abs $ref ),
                "${dim}d nonzero variance $j/$k agrees with 1D projection"
            );
        }
    }
    $unc = [ map { [ @{$_} ] } @{$out} ];
    like(
        dies {
            Math::RiceMath::Nufft::nufft3( $points, $strengths, $targets, $sign, $eps, $out, [] )
        },
        qr/scratch/xms,
        "${dim}d short scratch is rejected"
    );
    is( $out, $unc, "${dim}d scratch error leaves output unchanged" );
}

# The grid aliases replay both dimensions from the existing saved calls.
for my $case (
    [ [ 5, 7 ], 'nufft_grid_scratch_len([5, 7], 1e-6_f64)', 1e-6, 0 ],
    [ [ 3, 4, 5 ], 'nufft_grid_scratch_len([3, 4, 5], 2.3e-4_f32)', 2.3e-4, 1 ]
    )
{
    my ( $shape, $key, $eps, $f32 ) = @{$case};
    my ($want) = replay_value($key) =~ /Ok\((\d+)\)/xms;
    is( Math::RiceMath::Nufft::nufft_grid_scratch_len( $shape, $eps ),
        $want, 'f64 grid scratch alias replays tests/data' );
    if ($f32) {
        is( Math::RiceMath::Nufft::nufft_grid_scratch_len_f32( $shape, $eps ),
            $want, 'f32 grid scratch alias replays tests/data' );
    }
}

like( dies { Math::RiceMath::Nufft::nufft3_scratch_len( [ [ 0, 0 ] ], [ [0] ], 1e-6 ) },
    qr/width/xms, 'inconsistent coordinate widths are rejected' );
like( dies { Math::RiceMath::Nufft::nufft3_scratch_len( [ [] ], [], 1e-6 ) },
    qr/width/xms, 'empty coordinate rows are rejected' );
like( dies { Math::RiceMath::Nufft::nufft3_scratch_len( [ [ 0, 0, 0, 0 ] ], [], 1e-6 ) },
    qr/width/xms, 'four coordinate axes are rejected' );
for my $dim ( 2, 3 ) {
    my $target = [ [ (0) x $dim ] ];
    my $len    = Math::RiceMath::Nufft::nufft3_scratch_len( [], $target, 1e-6 );
    is( $len,
        Math::RiceMath::Nufft::nufft3_scratch_len( $target, $target, 1e-6 ),
        "${dim}d empty sources use the target dimension"
    );
    my $out = [ [ 1, 1 ] ];
    Math::RiceMath::Nufft::nufft3( [], [], $target, 1, 1e-6, $out, zeros( $len, 2 ) );
    is( $out, [ [ 0, 0 ] ], "${dim}d empty sources give zero" );
    is( Math::RiceMath::Nufft::nufft3_scratch_len( $target, [], 1e-6 ),
        $len, "${dim}d empty targets use the source dimension" );
}

done_testing;

1;
