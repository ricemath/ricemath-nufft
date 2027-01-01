package Math::RiceMath::Nufft;

use strict;
use warnings;
use Exporter 'import';
use FFI::Platypus::Buffer        ();
use Math::RiceMath::Nufft::Error ();
use Math::RiceMath::Nufft::FFI   ();

our $VERSION = '0.1.0';
our @EXPORT_OK;

# One line for each function: Perl name, C name, result kind, then the arguments (name => kind).
# A kind is one of: reals, complexes, std_dev, sign, eps, size, complex, variance_value,
# complexes_out, variances_out.
my @TABLE = (
    [ 'polar', 'polar', 'polar', value => 'complex', variance => 'variance_value' ],
    [   'nudft1_direct', 'nudft1_direct', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        sign      => 'sign',
        out       => 'complexes_out'
    ],
    [   'nudft1_direct_u', 'nudft1_direct_u', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        std_dev   => 'std_dev',
        sign      => 'sign',
        out       => 'complexes_out',
        variance  => 'variances_out'
    ],
    [   'nudft2_direct', 'nudft2_direct', 'ok',
        points => 'reals',
        modes  => 'complexes',
        sign   => 'sign',
        out    => 'complexes_out'
    ],
    [ 'nufft_scratch_len', 'scratch_len', 'size', n => 'size', eps => 'eps' ],
    [   'nufft1', 'nufft1', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        sign      => 'sign',
        eps       => 'eps',
        out       => 'complexes_out',
        scratch   => 'complexes_out'
    ],
    [   'nufft2', 'nufft2', 'ok',
        points  => 'reals',
        modes   => 'complexes',
        sign    => 'sign',
        eps     => 'eps',
        out     => 'complexes_out',
        scratch => 'complexes_out'
    ],
    [   'nufft1_u', 'nufft1_u', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        std_dev   => 'std_dev',
        sign      => 'sign',
        eps       => 'eps',
        out       => 'complexes_out',
        variance  => 'variances_out',
        scratch   => 'complexes_out'
    ],
    [   'nufft2_u', 'nufft2_u', 'ok',
        points   => 'reals',
        modes    => 'complexes',
        std_dev  => 'std_dev',
        sign     => 'sign',
        eps      => 'eps',
        out      => 'complexes_out',
        variance => 'variances_out',
        scratch  => 'complexes_out'
    ],
    [ 'nufft_grid_scratch_len', 'grid_scratch_len_%Dd', 'size', shape => 'shape', eps => 'eps' ],
    [   'nufft3_scratch_len', 'nufft3_scratch_len_1d', 'size',
        points  => 'reals',
        targets => 'reals',
        eps     => 'eps'
    ],
    [   'nufft3', 'nufft3_1d', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        targets   => 'reals',
        sign      => 'sign',
        eps       => 'eps',
        out       => 'complexes_out',
        scratch   => 'complexes_out'
    ],
    [   'nufft3_u', 'nufft3_1d_u', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        targets   => 'reals',
        std_dev   => 'std_dev',
        sign      => 'sign',
        eps       => 'eps',
        buffers   => 'buffers',
        scratch   => 'complexes_out'
    ],
    [   'nufft1_batch', 'nufft1_batch', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        setup     => 'setup',
        out       => 'complexes_out',
        memory    => 'memory'
    ],
    [   'nufft2_batch', 'nufft2_batch', 'ok',
        points => 'reals',
        modes  => 'complexes',
        setup  => 'setup',
        out    => 'complexes_out',
        memory => 'memory'
    ],
    [   'nufft1_batch_u', 'nufft1_batch_u', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        std_dev   => 'std_dev',
        setup     => 'setup',
        out       => 'complexes_out',
        variance  => 'variances_out',
        memory    => 'memory'
    ],
    [   'nufft2_batch_u', 'nufft2_batch_u', 'ok',
        points   => 'reals',
        modes    => 'complexes',
        std_dev  => 'std_dev',
        setup    => 'setup',
        out      => 'complexes_out',
        variance => 'variances_out',
        memory   => 'memory'
    ],
    [   'nufft1_2d', 'nufft1_2d', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        shape     => 'shape',
        sign      => 'sign',
        eps       => 'eps',
        out       => 'complexes_out',
        scratch   => 'complexes_out'
    ],
    [   'nufft2_2d', 'nufft2_2d', 'ok',
        points  => 'reals',
        modes   => 'complexes',
        shape   => 'shape',
        sign    => 'sign',
        eps     => 'eps',
        out     => 'complexes_out',
        scratch => 'complexes_out'
    ],
    [   'nufft1_2d_u', 'nufft1_2d_u', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        shape     => 'shape',
        std_dev   => 'std_dev',
        sign      => 'sign',
        eps       => 'eps',
        buffers   => 'buffers',
        scratch   => 'complexes_out'
    ],
    [   'nufft2_2d_u', 'nufft2_2d_u', 'ok',
        points  => 'reals',
        modes   => 'complexes',
        shape   => 'shape',
        std_dev => 'std_dev',
        sign    => 'sign',
        eps     => 'eps',
        buffers => 'buffers',
        scratch => 'complexes_out'
    ],
    [   'nufft1_3d', 'nufft1_3d', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        shape     => 'shape',
        sign      => 'sign',
        eps       => 'eps',
        out       => 'complexes_out',
        scratch   => 'complexes_out'
    ],
    [   'nufft2_3d', 'nufft2_3d', 'ok',
        points  => 'reals',
        modes   => 'complexes',
        shape   => 'shape',
        sign    => 'sign',
        eps     => 'eps',
        out     => 'complexes_out',
        scratch => 'complexes_out'
    ],
    [   'nufft1_3d_u', 'nufft1_3d_u', 'ok',
        points    => 'reals',
        strengths => 'complexes',
        shape     => 'shape',
        std_dev   => 'std_dev',
        sign      => 'sign',
        eps       => 'eps',
        buffers   => 'buffers',
        scratch   => 'complexes_out'
    ],
    [   'nufft2_3d_u', 'nufft2_3d_u', 'ok',
        points  => 'reals',
        modes   => 'complexes',
        shape   => 'shape',
        std_dev => 'std_dev',
        sign    => 'sign',
        eps     => 'eps',
        buffers => 'buffers',
        scratch => 'complexes_out'
    ],
);

# Numbers of reals in one item of each list kind.
my %STRIDE = ( reals => 1, complexes => 2, complexes_out => 2, variances_out => 3, order_out => 1 );

# The C types of the arguments that one kind gives.
my %C_TYPES = (
    reals         => [ 'opaque', 'size_t' ],
    complexes     => [ 'opaque', 'size_t' ],
    complexes_out => [ 'opaque', 'size_t' ],
    variances_out => [ 'opaque', 'size_t' ],
    order_out     => [ 'opaque', 'size_t' ],
    shape         => ['opaque'],
    buffers       => [ 'opaque', 'size_t', 'opaque', 'size_t' ],
    memory        => [ 'opaque', 'size_t', 'opaque', 'size_t' ],
    std_dev       => [ 'opaque', 'size_t', 'opaque', 'size_t' ],
    sign          => ['sint32'],
    size          => ['size_t'],
);

sub _pack_list {
    my ( $call, $values, $stride, $keep ) = @_;
    my $rows = @{$values}   && ref $values->[0];    # rows of D values (grid points)
    my @flat = $stride == 1 && !$rows ? @{$values} : map { ref $_ ? @{$_} : $_ } @{$values};
    my $buf  = @flat ? pack( $call->{pack} . q{*}, @flat ) : q{};
    push @{$keep}, \$buf;
    my ( $ptr, $len ) = @flat ? FFI::Platypus::Buffer::scalar_to_buffer($buf) : ( 0, 0 );
    return ( $ptr, scalar @{$values} );
}

sub _sign_code {
    my ($sign) = @_;
    return $sign == -1 ? 0 : $sign;
}

# Make the C arguments of one argument of the Perl call.
sub _c_args {
    my ( $call, $kind, $value, $state ) = @_;
    if ( $kind eq 'std_dev' ) {
        return (
            _pack_list( $call, $value->{strengths} // [], 2, $state->{keep} ),
            _pack_list( $call, $value->{points}    // [], 1, $state->{keep} )
        );
    }
    if ( $kind eq 'shape' ) { return _shape_args( $value, $state ) }
    if ( $kind eq 'setup' ) { return _setup_args($value) }
    if ( $kind eq 'buffers' ) {
        return (
            _c_args( $call, 'complexes_out', $value->{out},      $state ),
            _c_args( $call, 'variances_out', $value->{variance}, $state )
        );
    }
    if ( $kind eq 'memory' ) {
        return (
            _c_args( $call, 'order_out',     $value->{order},   $state ),
            _c_args( $call, 'complexes_out', $value->{scratch}, $state )
        );
    }
    if ( $kind eq 'sign' )                   { return ( _sign_code($value) ) }
    if ( $kind eq 'eps' || $kind eq 'size' ) { return ($value) }
    if ( $kind eq 'complex' ) { return ( _record( $call, 'Complex', [ 're', 'im' ], $value ) ) }
    if ( $kind eq 'variance_value' ) {
        return ( _record( $call, 'ComplexVariance', [ 're', 'im', 'covariance' ], $value ) );
    }
    if ( $kind eq 'complexes_out' && !ref $value ) {

        # A plain count makes a zero buffer of that many pairs; nothing is copied back.
        my $n = $value // 0;
        require Carp;
        Carp::croak('scratch: expected a list or a count') if $n !~ /\A\d+\z/xms;
        my $buf = "\0" x ( $n * 2 * $call->{size} );
        push @{ $state->{keep} }, \$buf;
        return ( $n ? ( FFI::Platypus::Buffer::scalar_to_buffer($buf) )[0] : 0, $n );
    }
    if ( $kind =~ /_out\z/xms ) {
        my $n    = scalar @{$value};
        my $unit = $kind eq 'order_out' ? 8 : $call->{size};
        my $buf  = "\0" x ( $n * $STRIDE{$kind} * $unit );
        push @{ $state->{keep} }, \$buf;
        push @{ $state->{outs} }, [ $value, \$buf, $STRIDE{$kind}, $kind eq 'order_out' ];
        my $ptr = $n ? ( FFI::Platypus::Buffer::scalar_to_buffer($buf) )[0] : 0;
        return ( $ptr, $n );
    }
    return _pack_list( $call, $value, $STRIDE{$kind}, $state->{keep} );
}

sub _shape_args {
    my ( $shape, $state ) = @_;
    my $buf = pack 'Q*', @{$shape};
    push @{ $state->{keep} }, \$buf;
    return ( ( FFI::Platypus::Buffer::scalar_to_buffer($buf) )[0] );
}

my %ORDER = ( rising => 0, fft => 1 );

sub _setup_args {
    my ($setup) = @_;
    my $order   = $setup->{mode_order} // 'rising';
    $order = $ORDER{$order} // $order;
    return ( $setup->{count}, _sign_code( $setup->{sign} ), $setup->{eps}, $order );
}

sub _record {
    my ( $call, $name, $fields, $value ) = @_;
    my $class = Math::RiceMath::Nufft::FFI::record_class( $name . $call->{suffix_class} );
    my @items = ref $value eq 'HASH' ? @{$value}{ @{$fields} } : @{$value};
    my %init;
    @init{ @{$fields} } = @items;
    return $class->new(%init);
}

sub _c_types {
    my ( $call, $spec, $kinds ) = @_;
    my $f32 = $call->{pack} eq 'f';
    my @types;
    for my $kind ( @{$kinds} ) {
        if ( $kind eq 'setup' ) {
            push @types, 'size_t', 'sint32', $f32 ? 'float' : 'double', 'sint32';
            next;
        }
        if ( $kind eq 'eps' )     { push @types, $f32 ? 'float' : 'double';                   next }
        if ( $kind eq 'complex' ) { push @types, 'record(' . _class( 'Complex', $f32 ) . ')'; next }
        if ( $kind eq 'variance_value' ) {
            push @types, 'record(' . _class( 'ComplexVariance', $f32 ) . ')';
            next;
        }
        push @types, @{ $C_TYPES{$kind} };
    }
    return @types;
}

sub _class {
    my ( $name, $f32 ) = @_;
    return Math::RiceMath::Nufft::FFI::record_class( $name . ( $f32 ? '32' : q{} ) );
}

sub _unpack_outs {
    my ( $state, $call ) = @_;
    for my $out ( @{ $state->{outs} } ) {
        my ( $target, $buf, $stride, $is_order ) = @{$out};
        my @flat = unpack( ( $is_order ? 'Q' : $call->{pack} ) . q{*}, ${$buf} );
        my @items;
        while (@flat) { push @items, [ splice @flat, 0, $stride ] }
        @{$target} = @items;
    }
    return;
}

sub _text {
    my ($text) = @_;
    $text //= q{};
    $text =~ s/[\x00\s]+\z//xms;
    return $text;
}

sub _throw {
    my ( $status, $detail ) = @_;
    my $class  = Math::RiceMath::Nufft::Error->class_for_status($status);
    my %fields = (
        status => $status,
        kind   => $detail->kind,
        field  => _text( $detail->name ),
        reason => _text( $detail->reason )
    );
    $fields{kind_name} = ( split /::/xms, $class )[-1];
    if ( $detail->kind == 2 ) {
        @fields{qw(expected found)} = ( $detail->expected, $detail->found );
    }
    return $class->throw(%fields);
}

sub _make_sub {
    my ( $perl_name, $c_name, $result, $f32, @arg_spec ) = @_;
    my @names     = grep { !( $_ % 2 ) } 0 .. $#arg_spec;
    my @arg_names = @arg_spec[@names];
    my @kinds     = @arg_spec[ map { $_ + 1 } @names ];
    my $call
        = { pack => $f32 ? 'f' : 'd', size => $f32 ? 4 : 8, suffix_class => $f32 ? '32' : q{} };
    my %function;
    return sub {
        my @args = @_;
        croak_args( $perl_name, scalar @arg_names, scalar @args );
        my $full_c = _full_name( $c_name, $f32, \@kinds, \@args );
        my $ffi    = Math::RiceMath::Nufft::FFI::platypus();
        my $state  = { keep => [], outs => [] };
        my @groups = map { _group( $call, $kinds[$_], $args[$_], $state ) } 0 .. $#kinds;
        @groups = _c_order( \@kinds, @groups );
        my @types  = map { @{ $_->[0] } } @groups;
        my @c_args = map { @{ $_->[1] } } @groups;
        push @types, 'record(' . Math::RiceMath::Nufft::FFI::record_class('Detail') . ')*';
        my $detail   = Math::RiceMath::Nufft::FFI::record_class('Detail')->new;
        my $extra    = _result_slot( $result, $f32, \@types, \@c_args );
        my $function = $function{$full_c} //= $ffi->function( $full_c => \@types => 'sint32' );
        my $status   = $function->call( @c_args, $detail );
        _throw( $status, $detail ) if $status != 0;
        _unpack_outs( $state, $call );
        return _result_value( $result, $extra );
    };
}

# Grid calls take their dimension from the shape; type 3 calls use coordinate rows.
sub _full_name {
    my ( $c_name, $f32, $kinds, $args ) = @_;
    if ( $c_name =~ /%D/xms ) {
        my ($at) = grep { $kinds->[$_] eq 'shape' } 0 .. $#{$kinds};
        my $dims = scalar @{ $args->[$at] };
        require Carp;
        Carp::croak("shape: expected 2 or 3 axes, got $dims") if $dims < 2 || $dims > 3;
        $c_name =~ s/%D/$dims/xms;
    }
    if ( $c_name =~ /\Anufft3(?:_scratch_len)?_1d/xms ) {
        my $dim = _target_dimension( $kinds, $args );
        $c_name =~ s/_1d/_${dim}d/xms;
    }
    return 'rm_nufft_' . $c_name . ( $f32 ? '_f32' : q{} );
}

# All source and target rows have the same width. Empty sets use the other set's width.
sub _target_dimension {
    my ( $kinds, $args ) = @_;
    my $dim;
    for my $at ( grep { $kinds->[$_] eq 'reals' } 0 .. $#{$kinds} ) {
        for my $row ( @{ $args->[$at] } ) {
            my $width = ref $row eq 'ARRAY' ? scalar @{$row} : 1;
            $dim //= $width;
            if ( $width < 1 || $width > 3 || $width != $dim ) {
                require Carp;
                Carp::croak('points and targets: expected rows of the same width, from 1 to 3');
            }
        }
    }
    return $dim // 1;
}

# The C types and the C arguments of one argument.
sub _group {
    my ( $call, $kind, $value, $state ) = @_;
    my @types  = _c_types( $call, undef, [$kind] );
    my @c_args = _c_args( $call, $kind, $value, $state );
    return [ \@types, \@c_args ];
}

# The C functions take the standard deviations after the values; the Perl call can have the shape
# or the targets first.
sub _c_order {
    my ( $kinds, @groups ) = @_;
    my ($at) = grep { $kinds->[$_] eq 'std_dev' } 0 .. $#{$kinds};
    return @groups if !defined $at || $at <= 2;
    my ($moved) = splice @groups, $at, 1;
    splice @groups, 2, 0, $moved;
    return @groups;
}

# polar and scratch_len have one more C argument: the place of the result.
sub _result_slot {
    my ( $result, $f32, $types, $c_args ) = @_;
    return if $result eq 'ok';
    my $slot;
    if ( $result eq 'polar' ) {
        $slot = _class( 'Polar', $f32 )->new;
        splice @{$types}, -1, 0, 'record(' . _class( 'Polar', $f32 ) . ')*';
    }
    else {
        $slot = 0;
        splice @{$types}, -1, 0, 'size_t*';
        $slot = \$slot;
    }
    splice @{$c_args}, scalar @{$c_args}, 0, $slot;
    return $slot;
}

sub _result_value {
    my ( $result, $slot ) = @_;
    return 1        if $result eq 'ok';
    return ${$slot} if $result eq 'size';
    return { map { $_ => $slot->$_ } qw(amplitude amplitude_std_dev phase phase_std_dev) };
}

sub croak_args {
    my ( $name, $want, $got ) = @_;
    return if $want == $got;
    require Carp;
    return Carp::croak("$name: expected $want arguments, got $got");
}

sub _install {
    for my $row (@TABLE) {
        my ( $perl_name, $c_name, $result, @arg_spec ) = @{$row};
        for my $f32 ( 0, 1 ) {
            my $name = $perl_name . ( $f32 ? '_f32' : q{} );
            no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- installs the table subs
            *{ __PACKAGE__ . "::$name" }
                = _make_sub( $perl_name, $c_name, $result, $f32, @arg_spec );
            push @EXPORT_OK, $name;
        }
    }
    return;
}

_install();

1;

__END__

=head1 NAME

Math::RiceMath::Nufft - Perl binding of the ricemath NUFFT C library

=head1 SYNOPSIS

    use Math::RiceMath::Nufft ();
    print "version $Math::RiceMath::Nufft::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath NUFFT crate with
L<FFI::Platypus>.

Each function has a twin with the suffix C<_f32> that works on C<float> values. A list of points is
an array ref of numbers. A list of complex values is an array ref of C<[re, im]> pairs. The
argument C<std_dev> is a hash ref with the keys C<strengths> and C<points>. The argument C<sign> is
C<1> or C<-1>. A list that is named C<out>, C<variance> or C<scratch> is filled in place; give an
array ref of the length that the C library needs.

=head1 FUNCTIONS

=head2 polar

    my $p = polar( [ $re, $im ], [ $var_re, $var_im, $covariance ] );

Returns a hash ref with C<amplitude>, C<amplitude_std_dev>, C<phase> and C<phase_std_dev>.

=head2 polar_f32

The C<float> version of L</polar>.

=head2 nudft1_direct

    nudft1_direct( $points, $strengths, $sign, $out );

The exact sum of type 1. It fills C<out>.

=head2 nudft1_direct_f32

The C<float> version of L</nudft1_direct>.

=head2 nudft1_direct_u

    nudft1_direct_u( $points, $strengths, $std_dev, $sign, $out, $variance );

The exact sum of type 1 with the variance of each value, as C<[re, im, covariance]>.

=head2 nudft1_direct_u_f32

The C<float> version of L</nudft1_direct_u>.

=head2 nudft2_direct

    nudft2_direct( $points, $modes, $sign, $out );

The exact sum of type 2. It fills C<out>.

=head2 nudft2_direct_f32

The C<float> version of L</nudft2_direct>.

=head2 nufft_scratch_len

The C<scratch> argument of every call can be a plain count instead of a list. The function then
makes a packed buffer of that many pairs itself and copies nothing back. Use it for large scratch.

    my $len = nufft_scratch_len( $n, $eps );

Returns the length of the scratch list for C<n> modes and the tolerance C<eps>.

=head2 nufft_scratch_len_f32

The C<float> version of L</nufft_scratch_len>.

=head2 nufft1

    nufft1( $points, $strengths, $sign, $eps, $out, $scratch );

The fast transform of type 1. It fills C<out>.

=head2 nufft1_f32

The C<float> version of L</nufft1>.

=head2 nufft2

    nufft2( $points, $modes, $sign, $eps, $out, $scratch );

The fast transform of type 2. It fills C<out>.

=head2 nufft2_f32

The C<float> version of L</nufft2>.

=head2 nufft1_u

    nufft1_u( $points, $strengths, $std_dev, $sign, $eps, $out, $variance, $scratch );

The fast transform of type 1 with the variance of each value.

=head2 nufft1_u_f32

The C<float> version of L</nufft1_u>.

=head2 nufft2_u

    nufft2_u( $points, $modes, $std_dev, $sign, $eps, $out, $variance, $scratch );

The fast transform of type 2 with the variance of each value.

=head2 nufft2_u_f32

The C<float> version of L</nufft2_u>.

=head2 nufft_grid_scratch_len

    my $len = nufft_grid_scratch_len( $shape, $eps );

Returns the length of the scratch list for a grid with 2 or 3 axes.

=head2 nufft_grid_scratch_len_f32

The C<float> version of L</nufft_grid_scratch_len>.

=head2 nufft1_2d

    nufft1_2d( $points, $strengths, $shape, $sign, $eps, $out, $scratch );

The grid transform of type 1 in 2 dimensions. C<points> is a list of rows of 2 values.

=head2 nufft1_2d_f32

The C<float> version of L</nufft1_2d>.

=head2 nufft1_2d_u

    nufft1_2d_u( $points, $strengths, $shape, $std_dev, $sign, $eps, { out => $out, variance => $variance }, $scratch );

Like L</nufft1_2d>, with the uncertainty of each mode.

=head2 nufft1_2d_u_f32

The C<float> version of L</nufft1_2d_u>.

=head2 nufft2_2d

    nufft2_2d( $points, $modes, $shape, $sign, $eps, $out, $scratch );

The grid transform of type 2 in 2 dimensions.

=head2 nufft2_2d_f32

The C<float> version of L</nufft2_2d>.

=head2 nufft2_2d_u

    nufft2_2d_u( $points, $modes, $shape, $std_dev, $sign, $eps, { out => $out, variance => $variance }, $scratch );

Like L</nufft2_2d>, with the uncertainty of each value.

=head2 nufft2_2d_u_f32

The C<float> version of L</nufft2_2d_u>.

=head2 nufft1_3d

    nufft1_3d( $points, $strengths, $shape, $sign, $eps, $out, $scratch );

The grid transform of type 1 in 3 dimensions. C<points> is a list of rows of 3 values.

=head2 nufft1_3d_f32

The C<float> version of L</nufft1_3d>.

=head2 nufft1_3d_u

    nufft1_3d_u( $points, $strengths, $shape, $std_dev, $sign, $eps, { out => $out, variance => $variance }, $scratch );

Like L</nufft1_3d>, with the uncertainty of each mode.

=head2 nufft1_3d_u_f32

The C<float> version of L</nufft1_3d_u>.

=head2 nufft2_3d

    nufft2_3d( $points, $modes, $shape, $sign, $eps, $out, $scratch );

The grid transform of type 2 in 3 dimensions.

=head2 nufft2_3d_f32

The C<float> version of L</nufft2_3d>.

=head2 nufft2_3d_u

    nufft2_3d_u( $points, $modes, $shape, $std_dev, $sign, $eps, { out => $out, variance => $variance }, $scratch );

Like L</nufft2_3d>, with the uncertainty of each value.

=head2 nufft2_3d_u_f32

The C<float> version of L</nufft2_3d_u>.

=head2 nufft1_batch

    nufft1_batch( $points, $strengths, $setup, $out, $memory );

Type 1 for C<count> vectors that share the points. C<setup> has C<count>, C<sign>, C<eps> and C<mode_order>. C<memory> has C<order> and C<scratch>.

=head2 nufft1_batch_f32

The C<float> version of L</nufft1_batch>.

=head2 nufft2_batch

    nufft2_batch( $points, $modes, $setup, $out, $memory );

Type 2 for C<count> vectors that share the points.

=head2 nufft2_batch_f32

The C<float> version of L</nufft2_batch>.

=head2 nufft1_batch_u

    nufft1_batch_u( $points, $strengths, $std_dev, $setup, $out, $variance, $memory );

Like L</nufft1_batch>, with the uncertainty. The order is C<rising>.

=head2 nufft1_batch_u_f32

The C<float> version of L</nufft1_batch_u>.

=head2 nufft2_batch_u

    nufft2_batch_u( $points, $modes, $std_dev, $setup, $out, $variance, $memory );

Like L</nufft2_batch>, with the uncertainty. The order is C<rising>.

=head2 nufft2_batch_u_f32

The C<float> version of L</nufft2_batch_u>.

=head2 nufft3_scratch_len

The coordinate width selects one, two or three dimensions. Flat lists select one
axis. Rows must have the same width. An empty set takes the width of the other
set. Two empty sets select one axis. Invalid widths throw a Perl error.


    my $len = nufft3_scratch_len( $points, $targets, $eps );

Returns the length of the scratch list of type 3.

=head2 nufft3_scratch_len_f32

The C<float> version of L</nufft3_scratch_len>.

=head2 nufft3

The coordinate rule is the same as L</nufft3_scratch_len>. Use coordinate rows
for two or three dimensions. Each output is a complex pair.


    nufft3( $points, $strengths, $targets, $sign, $eps, $out, $scratch );

The transform of type 3: the values at the targets.

=head2 nufft3_f32

The C<float> version of L</nufft3>.

=head2 nufft3_u

The coordinate rule is the same as L</nufft3_scratch_len>. Position deviations
are rows of the coordinate width, with one row per source or one row for all.


    nufft3_u( $points, $strengths, $targets, $std_dev, $sign, $eps, { out => $out, variance => $variance }, $scratch );

Like L</nufft3>, with the uncertainty of each value.

=head2 nufft3_u_f32

The C<float> version of L</nufft3_u>.

=head1 ERRORS

A call with a non-zero C status throws an object of a subclass of L<Math::RiceMath::Nufft::Error>:
C<InvalidInput>, C<Length>, C<Overflow>, C<NullPointer> or C<Internal>. If the shared library is
missing, the call throws C<LibraryNotFound>. The object has C<status>, C<kind>, C<kind_name>,
C<field>, C<reason>, C<expected> and C<found>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
