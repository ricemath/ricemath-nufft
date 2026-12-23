package Math::RiceMath::Nufft;

use strict;
use warnings;

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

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
