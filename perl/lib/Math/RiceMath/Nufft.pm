package Math::RiceMath::Nufft;

use strict;
use warnings;
use Exporter 'import';
use FFI::Platypus::Buffer        ();
use Math::RiceMath::Nufft::Error ();
use Math::RiceMath::Nufft::FFI   ();

our $VERSION = '0.0.0';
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
);

# Numbers of reals in one item of each list kind.
my %STRIDE = ( reals => 1, complexes => 2, complexes_out => 2, variances_out => 3 );

# The C types of the arguments that one kind gives.
my %C_TYPES = (
    reals         => [ 'opaque', 'size_t' ],
    complexes     => [ 'opaque', 'size_t' ],
    complexes_out => [ 'opaque', 'size_t' ],
    variances_out => [ 'opaque', 'size_t' ],
    std_dev       => [ 'opaque', 'size_t', 'opaque', 'size_t' ],
    sign          => ['sint32'],
    size          => ['size_t'],
);

sub _pack_list {
    my ( $call, $values, $stride, $keep ) = @_;
    my @flat = $stride == 1 ? @{$values}                          : map { @{$_} } @{$values};
    my $buf  = @flat        ? pack( $call->{pack} . q{*}, @flat ) : q{};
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
    if ( $kind eq 'sign' )                   { return ( _sign_code($value) ) }
    if ( $kind eq 'eps' || $kind eq 'size' ) { return ($value) }
    if ( $kind eq 'complex' ) { return ( _record( $call, 'Complex', [ 're', 'im' ], $value ) ) }
    if ( $kind eq 'variance_value' ) {
        return ( _record( $call, 'ComplexVariance', [ 're', 'im', 'covariance' ], $value ) );
    }
    if ( $kind =~ /_out\z/xms ) {
        my $n   = scalar @{$value};
        my $buf = "\0" x ( $n * $STRIDE{$kind} * $call->{size} );
        push @{ $state->{keep} }, \$buf;
        push @{ $state->{outs} }, [ $value, \$buf, $STRIDE{$kind} ];
        my $ptr = $n ? ( FFI::Platypus::Buffer::scalar_to_buffer($buf) )[0] : 0;
        return ( $ptr, $n );
    }
    return _pack_list( $call, $value, $STRIDE{$kind}, $state->{keep} );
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
        my ( $target, $buf, $stride ) = @{$out};
        my @flat = unpack $call->{pack} . q{*}, ${$buf};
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
    my $full_c = 'rm_nufft_' . $c_name . ( $f32 ? '_f32' : q{} );
    my $function;
    return sub {
        my @args = @_;
        croak_args( $perl_name, scalar @arg_names, scalar @args );
        my $ffi   = Math::RiceMath::Nufft::FFI::platypus();
        my @types = _c_types( $call, undef, \@kinds );
        push @types, 'record(' . Math::RiceMath::Nufft::FFI::record_class('Detail') . ')*';
        my $state  = { keep => [], outs => [] };
        my @c_args = map { _c_args( $call, $kinds[$_], $args[$_], $state ) } 0 .. $#kinds;
        my $detail = Math::RiceMath::Nufft::FFI::record_class('Detail')->new;
        my $extra  = _result_slot( $result, $f32, \@types, \@c_args );
        $function //= $ffi->function( $full_c => \@types => 'sint32' );
        my $status = $function->call( @c_args, $detail );
        _throw( $status, $detail ) if $status != 0;
        _unpack_outs( $state, $call );
        return _result_value( $result, $extra );
    };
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
L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
