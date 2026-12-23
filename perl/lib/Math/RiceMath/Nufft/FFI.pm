package Math::RiceMath::Nufft::FFI;

use strict;
use warnings;
use Carp           qw(croak);
use Cwd            ();
use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use Math::RiceMath::Nufft::Error ();

our $VERSION = '0.0.0';

my $LIB_NAME = 'libricemath_nufft_capi';
my $ffi;

my %LAYOUTS = (
    Detail => [
        kind     => 'sint32',
        name     => 'string(32)',
        reason   => 'string(64)',
        expected => 'uint64',
        found    => 'uint64',
    ],
    Complex         => [ re => 'double', im => 'double' ],
    ComplexVariance => [ re => 'double', im => 'double', covariance => 'double' ],
    Polar           => [
        amplitude         => 'double',
        amplitude_std_dev => 'double',
        phase             => 'double',
        phase_std_dev     => 'double',
    ],
    Complex32         => [ re => 'float', im => 'float' ],
    ComplexVariance32 => [ re => 'float', im => 'float', covariance => 'float' ],
    Polar32           => [
        amplitude         => 'float',
        amplitude_std_dev => 'float',
        phase             => 'float',
        phase_std_dev     => 'float',
    ],
);

sub _default_path {
    my $here = File::Basename::dirname( Cwd::abs_path(__FILE__) );
    my $root = Cwd::abs_path( File::Spec->catdir( $here, ( File::Spec->updir ) x 5 ) );
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    return File::Spec->catfile( $root, 'target', 'release', "$LIB_NAME.$ext" );
}

sub find_library {
    my $env     = $ENV{RICEMATH_NUFFT_LIB};
    my $default = _default_path();
    return $env     if defined $env && length $env && -f $env;
    return $default if -f $default;
    my $given = defined $env ? $env : q{};
    return Math::RiceMath::Nufft::Error::LibraryNotFound->throw(
        status    => -1,
        kind      => -1,
        kind_name => 'LibraryNotFound',
        reason    => "RICEMATH_NUFFT_LIB='$given' and $default do not name the library",
    );
}

sub record_class {
    my ($name) = @_;
    return "Math::RiceMath::Nufft::FFI::$name";
}

sub _define_records {
    for my $name ( sort keys %LAYOUTS ) {
        my $class  = record_class($name);
        my @pairs  = @{ $LAYOUTS{$name} };
        my @layout = map { ( $pairs[ $_ + 1 ], $pairs[$_] ) } grep { !( $_ % 2 ) } 0 .. $#pairs;
        my $code   = "package $class; use FFI::Platypus::Record; record_layout_1(\@layout); 1;";
        ## no critic (BuiltinFunctions::ProhibitStringyEval) -- record_layout_1 reads its caller package
        eval $code or croak "record $class: $@";
    }
    return;
}

sub platypus {
    return $ffi if $ffi;
    my $path = find_library();
    _define_records();
    $ffi = FFI::Platypus->new( api => 2, lib => [$path] );
    return $ffi;
}

1;

__END__

=head1 NAME

Math::RiceMath::Nufft::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

This module is internal. It finds the C library and builds the L<FFI::Platypus> object and the
record classes of the C structures. The path comes from C<RICEMATH_NUFFT_LIB>, else from
C<target/release/libricemath_nufft_capi.so> (C<.dylib> on macOS) under the repository root. If the
file is missing, it throws C<Math::RiceMath::Nufft::Error::LibraryNotFound>.

=head1 FUNCTIONS

=head2 find_library

Returns the path of the library or throws.

=head2 record_class

Returns the name of a record class, for example C<Detail>.

=head2 platypus

Returns the shared L<FFI::Platypus> object.

=head1 LICENSE

MIT OR Apache-2.0

=cut
