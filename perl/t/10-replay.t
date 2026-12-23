package main;

use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Replay;

# The path of the results file: the test dies with a message that names the variable when unset.
my $path = Replay::results_path( \%ENV );
my $file = Replay::read_results($path);
my @rows = @{ $file->{rows} };

# The path variable must be named in the message when it is unset or empty.
like( dies { Replay::results_path( {} ) },
    qr/RICEMATH_NUFFT_RESULTS/xms,
    'an unset RICEMATH_NUFFT_RESULTS dies with a message that names it' );
like( dies { Replay::results_path( { RICEMATH_NUFFT_RESULTS => q{} } ) },
    qr/RICEMATH_NUFFT_RESULTS/xms,
    'an empty RICEMATH_NUFFT_RESULTS dies with a message that names it' );

# The count of R lines equals END and every function has a line.
ok( defined $file->{end}, 'the file has an END line' );
is( scalar @rows, $file->{end}, 'the count of R lines equals END' );
my %by_name;
$by_name{ $_->{name} }++ for @rows;
my @bound = Replay::names_bound();
for my $name ( sort( @bound, @Replay::MISSING ) ) {
    ok( $by_name{$name}, "the function $name has a line" );
}
is( [ sort keys %by_name ],
    [ sort( @bound, @Replay::MISSING ) ],
    'the file has no function outside the table and the missing list'
);

# The functions of the C library that the dist does not bind; the test fails when this changes.
is( \@Replay::MISSING, [qw(type3_2d type3_3d)], 'the list of functions with no Perl sub' );
for my $name (@Replay::MISSING) {
    my $perl_name = $name =~ s/\Atype/nufft/xmsr;
    ok( !Math::RiceMath::Nufft->can($perl_name), "no Perl sub $perl_name for $name" );
}

# Every R line of a bound function gives the same status, bits and detail field.
my ( $replayed, $skipped, @diff ) = ( 0, 0 );
for my $row (@rows) {
    if ( !Replay::is_bound( $row->{name} ) ) { $skipped++; next }
    my $got = Replay::replay_row($row);
    $replayed++;
    my @bad;
    push @bad,  "status $got->{status} want $row->{status}" if $got->{status} != $row->{status};
    push @bad,  "detail $got->{detail} want $row->{detail}" if $got->{detail} ne $row->{detail};
    push @bad,  'result bits differ'                        if $got->{results} ne $row->{results};
    push @diff, "$row->{id}: " . join q{; }, @bad if @bad;
}
note("replayed $replayed lines, skipped $skipped lines of functions with no Perl sub");
note( "differences: " . scalar @diff );
note($_) for @diff[ 0 .. ( @diff > 10 ? 9 : $#diff ) ];
is( \@diff, [], 'every replayed line has the same status, bits and detail field' );
ok( $replayed > 0, 'at least one line was replayed' );
is( $replayed + $skipped, $file->{end}, 'replayed and skipped lines add up to END' );

done_testing;

1;
