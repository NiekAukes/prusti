//! Verification-mode stand-ins for the `cuda-macros` attributes.
//!
//! Nothing GPU-related is generated here:
//! * `#[kernel]` keeps the fn and adds the marker `#[prusti::gpu_kernel]` (the
//!   `prusti` tool is registered by the Prusti driver for every crate it compiles).
//! * `#[device]`, `#[launch_bounds]`, ... keep their item unchanged.
//! * `#[cuda_module] mod m { .. }` keeps every item (kernels expand through their
//!   own `#[kernel]`, so their specs stay) and adds a `#[trusted]` `m::load`, one
//!   `unsafe` launcher method per kernel on `m::LoadedModule` taking
//!   `(stream, cfg, args..)` (arguments generic), and per kernel a `#[trusted]`
//!   `#[prusti::gpu_launch]` stub `m::__launch::k(n, args..)` the launcher calls with
//!   `n = cfg.num_threads()`. All return `Result<(), ::cuda_core::DriverError>`.
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, Item, ItemFn, ItemMod};

fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs
        .iter()
        .any(|a| a.path().segments.last().is_some_and(|s| s.ident == name))
}

/// Keeps the kernel and marks it for the encoder. Arguments such as
/// `launch_context = ..` only matter for codegen and are dropped.
#[proc_macro_attribute]
pub fn kernel(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    quote!(#[prusti::gpu_kernel] #item).into()
}

macro_rules! passthrough {
    ($($name:ident),* $(,)?) => {$(
        #[proc_macro_attribute]
        pub fn $name(_attr: TokenStream, item: TokenStream) -> TokenStream {
            item
        }
    )*};
}

passthrough!(
    device,
    constant,
    launch_bounds,
    launch_contract,
    cluster_launch,
    cooperative_launch,
    convergent,
    readonly,
    tile_export,
);
// `pure` is deliberately absent: it would clash with Prusti's `#[pure]`.
// `cuda_launch`, `gpu_printf`, `ptx_asm` have no stub yet.

/// The launcher method on `LoadedModule` and the tagged stub in `__launch` it calls.
/// Both are generic: host code passes device buffers, not the kernel's argument types.
fn launcher(f: &ItemFn) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    let name = &f.sig.ident;
    let vis = &f.vis;
    let n = f.sig.inputs.len();
    let tys: Vec<_> = (0..n).map(|i| format_ident!("A{i}")).collect();
    let args: Vec<_> = (0..n).map(|i| format_ident!("a{i}")).collect();
    let method = quote! {
        #vis unsafe fn #name<__S, #(#tys),*>(
            &self, _stream: __S, cfg: ::cuda_core::simt::LaunchConfig, #(#args: #tys),*
        ) -> ::core::result::Result<(), ::cuda_core::DriverError> {
            __launch::#name(cfg.num_threads(), #(#args),*)
        }
    };
    let stub = quote! {
        #[::prusti_contracts::trusted]
        #[prusti::gpu_launch]
        pub fn #name<#(#tys),*>(_n: u32, #(#args: #tys),*)
            -> ::core::result::Result<(), ::cuda_core::DriverError> {
            unimplemented!()
        }
    };
    (method, stub)
}

#[proc_macro_attribute]
pub fn cuda_module(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let Ok(mut m) = syn::parse::<ItemMod>(item.clone()) else {
        return item;
    };
    let Some((_, items)) = m.content.take() else {
        return item;
    };
    let (launchers, stubs): (Vec<_>, Vec<_>) = items
        .iter()
        .filter_map(|it| match it {
            Item::Fn(f) if has_attr(&f.attrs, "kernel") => Some(launcher(f)),
            _ => None,
        })
        .unzip();
    let (attrs, vis, ident) = (&m.attrs, &m.vis, &m.ident);
    quote! {
        #(#attrs)*
        #vis mod #ident {
            #(#items)*
            pub struct LoadedModule;
            #[::prusti_contracts::trusted]
            pub fn load<__C>(_ctx: &__C)
                -> ::core::result::Result<LoadedModule, ::cuda_core::DriverError> {
                unimplemented!()
            }
            impl LoadedModule { #(#launchers)* }
            #[doc(hidden)]
            pub mod __launch { #(#stubs)* }
        }
    }
    .into()
}
