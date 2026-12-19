> **Feedback welcome!**  
> Found a bug, missing docs, or have a feature request?  
> Please open an issue on [GitHub](https://github.com/StefanMathis/stem_material.git).

This crate provides a [`Material`] definition for simulation of electromagnetic
devices – especially electric machines – built on top of the [var_quantity] crate.

# Modeling soft magnetism

The following models for soft magnetism can both be used stand-alone and as part
of a [`Material`].

## Ferromagnetic permeability

The [`FerromagneticPermeability`] struct offers a spline-based way to model the
ferromagnetic behavior of a material from measured datapoints. It is
particularly optimized for usage with iterative solvers and slightly modifies
the resulting curve to achieve numerical stability and fast convergence.
Additionally, it can also take the iron fill factor of lamination sheets into
account.

The struct models both `µr = f(H)` and `µr = f(B)`, meaning that either the
magnetic field strength `H` or the magnetic flux density `B` can be used to
calculate the relative permeability.

The following image shows the (modified) spline derived from raw data both for
an iron fill factor of 100 % and of 95 % (the other 5 % are modeled as air with
a relative permeability of 1).

![Relative permeability][relative_permeability.svg]

## Jordan model for iron losses

For sinusoidal flux density, [`JordanModel`] calculates the specific iron
loss in W/kg as `p = kh * f * B² + kec * (f * B)²`. Here `f` is the frequency
relative to 50 Hz and `B` is the peak flux density relative to 1.5 T.
At a fixed peak flux density, doubling the frequency doubles the hysteresis
loss and quadruples the eddy current loss.

The [module] can fit both coefficients to measured loss curves by least
squares. The plot below shows how closely a single pair of coefficients
reproduces the measurements at 50, 100 and 200 Hz.

![Jordan model][jordan_model.svg]

# Serialization and deserialization

The serde integration is gated behind the `serde` feature flag.

Most of the types (except errors) in this crate implement serialization and
deserialization. See the docstrings of the individual types for details.

# Documentation

The doc images are created by a second crate located within its repository 
(`docs/create_doc_images`) which uses this crate and the awesome
[plotters](https://crates.io/crates/plotters) crate.
The images shown in this documentation can be created with `cargo run` from
within `docs/create_doc_images`.
