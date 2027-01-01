package Replay;

use strict;
use warnings;
use Scalar::Util          qw(blessed);
use Math::RiceMath::Nufft qw();

our $VERSION = '0.1.0';

# The fixture functions that the Perl dist cannot call: the C library has these names, but the
# dist binds only the one-dimensional type 3 function. A test fails when this list changes.
our @MISSING = ();

# One line for each fixture function: the public sub and the positions (from 0) of the integer
# arguments in the line of the results file.
my %TABLE = (
    polar      => { sub => 'polar',           ints => [] },
    type1_1d   => { sub => 'nufft1',          ints => [ 0, 1 ] },
    type2_1d   => { sub => 'nufft2',          ints => [ 0, 1 ] },
    type1_2d   => { sub => 'nufft1_2d',       ints => [ 0, 1 ] },
    type2_2d   => { sub => 'nufft2_2d',       ints => [ 0, 1 ] },
    type1_3d   => { sub => 'nufft1_3d',       ints => [ 0, 1 ] },
    type2_3d   => { sub => 'nufft2_3d',       ints => [ 0, 1 ] },
    type3_1d   => { sub => 'nufft3',          ints => [0] },
    type3_2d   => { sub => 'nufft3',          ints => [0] },
    type3_3d   => { sub => 'nufft3',          ints => [0] },
    type1_1d_u => { sub => 'nudft1_direct_u', ints => [0] },
);

# The path of the results file; dies with a message that names the variable when it is unset.
sub results_path {
    my ($env) = @_;
    my $path = $env->{RICEMATH_NUFFT_RESULTS};
    die "RICEMATH_NUFFT_RESULTS is not set: it must name the fixture results file\n"
        if !defined $path || $path eq q{};
    return $path;
}

# Bit helpers: the bits are the little-endian integer of the number.
sub bits_of {
    my ( $type, $value ) = @_;
    return $type eq 'f32' ? unpack( 'L<', pack 'f<', $value ) : unpack( 'Q<', pack 'd<', $value );
}

sub number_of {
    my ( $type, $hex ) = @_;
    no warnings 'portable';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- 64-bit hex
    return unpack( 'f<', pack 'L<', hex $hex ) if $type eq 'f32';
    return unpack( 'd<', pack 'Q<', hex $hex );
}

sub hex_of {
    my ( $type, $value ) = @_;
    return sprintf( ( $type eq 'f32' ? '%08x' : '%016x' ), bits_of( $type, $value ) );
}

# Reads the file. Gives { rows => [...], end => N }; a row is a hash of the fields of an R line.
sub read_results {
    my ($path) = @_;
    open my $fh, '<', $path or die "cannot read $path: $!\n";
    my @lines = <$fh>;
    close $fh or die "cannot close $path: $!\n";
    my ( @rows, $end );
    for my $line (@lines) {
        chomp $line;
        my @f = split m{\t}xms, $line, -1;
        if ( $f[0] eq 'R' ) {
            my ( $type, $number, $id, $args, $results, $status, $detail ) = @f[ 1 .. 7 ];
            my $name = substr $id, 0, index $id, q{:};
            push @rows,
                {
                type    => $type,
                number  => $number,
                id      => $id,
                args    => $args,
                results => $results,
                status  => $status,
                detail  => $detail,
                name    => $name,
                };
        }
        elsif ( $line =~ /\A END \s+ (\d+) \z/xms ) { $end = $1; }
    }
    return { rows => \@rows, end => $end };
}

# One argument of a line as a Perl value: a number, an integer, or a list of numbers.
sub parse_args {
    my ( $type, $text ) = @_;
    my @items = $text eq q{-} ? () : split m{,}xms, $text;
    my ( @args, $list, $remaining );
    for my $item (@items) {
        if ( $item =~ /\A n (\d+) \z/xms ) { $list = []; $remaining = $1; push @args, $list; next }
        my $value = $item =~ /\A i (-?\d+) \z/xms ? $1 : number_of( $type, $item );
        if ( defined $list && $remaining > 0 ) {
            push @{$list}, $value;
            $remaining--;
            next;
        }
        push @args, $value;
    }
    return \@args;
}

sub _pairs {
    my ($flat) = @_;
    my @copy = @{$flat};
    my @out;
    push @out, [ splice @copy, 0, 2 ] while @copy;
    return \@out;
}

sub _rows {
    my ( $flat, $dim ) = @_;
    my @copy = @{$flat};
    my @out;
    push @out, [ splice @copy, 0, $dim ] while @copy;
    return \@out;
}

sub _zeros {
    my ( $n, $width ) = @_;
    return [ map { [ (0) x $width ] } 1 .. $n ];
}

sub _fn {
    my ( $name, $type ) = @_;
    my $full = 'Math::RiceMath::Nufft::' . $name . ( $type eq 'f32' ? '_f32' : q{} );
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- finds the sub by name
    return \&{$full};
}

# The tolerance of the fast transforms, in the type of the row.
sub _eps { my ($type) = @_; return $type eq 'f32' ? 1e-4 : 1e-12 }

sub _dim { my ($name) = @_; return $name =~ /(\d)d/xms ? $1 : 1 }

# Runs the row through the public sub. Gives the flat list of the result numbers.
sub _call {
    my ( $row, $args )  = @_;
    my ( $name, $type ) = ( $row->{name}, $row->{type} );
    my $call = _fn( $TABLE{$name}{sub}, $type );
    my $eps  = _eps($type);
    if ( $name eq 'polar' ) {
        my $r = $call->( [ @{$args}[ 0, 1 ] ], [ @{$args}[ 2, 3, 4 ] ] );
        return @{$r}{qw(amplitude amplitude_std_dev phase phase_std_dev)};
    }
    my $dim = _dim($name);
    if ( $name eq 'type1_1d_u' ) {
        my ( $n, $points, $strengths, $sd_s, $sd_p ) = @{$args};
        my ( $out, $var ) = ( _zeros( $n, 2 ), _zeros( $n, 3 ) );
        $call->(
            $points, _pairs($strengths), { strengths => _pairs($sd_s), points => $sd_p },
            1, $out, $var
        );
        return map { @{$_} } @{$out}, @{$var};
    }
    my ( $sign, $extra, $first, $other ) = @{$args};
    if ( $name =~ /\Atype3_/xms ) {
        $first = _rows( $first, $dim ) if $dim > 1;
        $extra = _rows( $extra, $dim ) if $dim > 1;
        my $len = _fn( 'nufft3_scratch_len', $type )->( $first, $extra, $eps );
        my ( $out, $scratch ) = ( _zeros( scalar @{$extra}, 2 ), _zeros( $len, 2 ) );
        $call->( $first, _pairs($other), $extra, $sign, $eps, $out, $scratch );
        return map { @{$_} } @{$out};
    }
    my $kind  = $name =~ /\Atype(\d)/xms ? $1 : 0;
    my $count = @{$first} / $dim;
    my ( $points, $values ) = ( $dim == 1 ? $first : _rows( $first, $dim ), _pairs($other) );
    my ( $shape, $mode_count );
    if ( $dim == 1 ) { $mode_count = $kind == 1 ? $extra : scalar @{$values} }
    else {
        $shape      = $extra;
        $mode_count = 1;
        $mode_count *= $_ for @{$shape};
    }
    my $len
        = $dim == 1
        ? _fn( 'nufft_scratch_len',      $type )->( $mode_count, $eps )
        : _fn( 'nufft_grid_scratch_len', $type )->( $shape,      $eps );
    my $out = _zeros( $kind == 1 ? $mode_count : $count, 2 );
    my @pre = ( $points, $values, ( $dim == 1 ? () : $shape ), $sign, $eps );
    $call->( @pre, $out, _zeros( $len, 2 ) );
    return map { @{$_} } @{$out};
}

# Replays one row. Gives { status, detail, results } as text, like the results file.
sub replay_row {
    my ($row) = @_;
    my $args  = parse_args( $row->{type}, $row->{args} );
    my @got   = eval { _call( $row, $args ) };
    my $err   = $@;
    if ( !$err ) {
        my $list = @got ? join q{,}, map { hex_of( $row->{type}, $_ ) } @got : q{-};
        return { status => 0, detail => q{-}, results => $list };
    }
    if ( blessed $err && $err->can('status') ) {
        return { status => $err->status, detail => $err->field, results => q{-} };
    }
    return { status => -1, detail => "$err", results => q{-} };
}

sub is_bound { my ($name) = @_; return exists $TABLE{$name} }

sub names_bound { my @names = sort keys %TABLE; return @names }

1;

__END__

=head1 NAME

Replay - helpers of the fixture replay test

=head1 DESCRIPTION

Reads the fixture results file of the Rust core and runs each row through the public subs of
Math::RiceMath::Nufft.

=cut
