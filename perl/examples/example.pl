package main;

use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Nufft qw(polar nudft1_direct nudft2_direct nufft_scratch_len nufft1);

# 1. Polar form of one complex value with its variance.
my $p = polar( [ 3.0, 4.0 ], [ 0.01, 0.01, 0.0 ] );
printf "amplitude %.3f\n", $p->{amplitude};

# 2. Exact sum of type 1 for three points.
my @points    = ( 0.0, 0.5, 1.0 );
my @strengths = ( [ 1.0, 0.0 ], [ 0.0, 1.0 ], [ 1.0, 1.0 ] );
my @exact     = map { [ 0.0, 0.0 ] } 1 .. 4;
nudft1_direct( \@points, \@strengths, 1, \@exact );
printf "direct mode %d: %.3f %.3f\n", $_, @{ $exact[$_] } for 0 .. 3;

# 3. Exact sum of type 2.
my @values = map { [ 0.0, 0.0 ] } @points;
nudft2_direct( \@points, [ [ 1.0, 0.0 ], [ 0.0, 0.0 ], [ 1.0, 0.0 ], [ 0.0, 0.0 ] ], 1, \@values );
printf "type 2 point 0: %.3f %.3f\n", @{ $values[0] };

# 4. Fast transform of type 1 and the scratch length.
my $len     = nufft_scratch_len( 4, 1e-9 );
my @scratch = map { [ 0.0, 0.0 ] } 1 .. $len;
my @fast    = map { [ 0.0, 0.0 ] } 1 .. 4;
nufft1( \@points, \@strengths, 1, 1e-9, \@fast, \@scratch );
printf "fast mode 0: %.3f %.3f\n", @{ $fast[0] };

# 5. An error: the number of points differs from the number of strengths.
my @out = map { [ 0.0, 0.0 ] } 1 .. 4;
eval { nudft1_direct( \@points, [ [ 1.0, 0.0 ] ], 1, \@out ); 1 } or do {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Nufft::Error') ) {
        print 'caught ', $error->kind_name, "\n";
    }
    else {
        croak $error;
    }
};

1;
