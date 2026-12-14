//! Verification-mode stand-ins for the `cuda-macros` attributes.
//!
//! Nothing GPU-related is generated here:
//! * `#[kernel]` keeps the fn and adds the marker `#[prusti::gpu_kernel]` (the
//!   `prusti` tool is registered by the Prusti driver for every crate it compiles).
//! * `#[device]`, `#[launch_bounds]`, ... keep their item unchanged.
//! * `#[cuda_module] mod m { .. }` drops every kernel/device fn and emits only
//!   `#[trusted]` stubs: `m::load` and one launcher method per kernel on
//!   `m::LoadedModule`. Launchers take `(stream, cfg, args..)` with every argument
//!   generic, and return `Result<(), ::cuda_core::DriverError>`.
//!
//! Limitation: `#[requires]`/`#[ensures]` written on a kernel are dropped with it
//! when the kernel sits inside `#[cuda_module]`. Standalone kernels keep their specs.
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, Item, ItemFn, ItemMod};

fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs
        .iter()
        .any(|a| a.path().segments.last().is_some_and(|s| s.ident == name))
}

const GPU_ONLY: &[&str] = &[
    "kernel",
    "device",
    "constant",
    "launch_bounds",
    "launch_contract",
    "cluster_launch",
    "cooperative_launch",
    "convergent",
    "readonly",
    "tile_export",
];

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

fn launcher(f: &ItemFn) -> proc_macro2::TokenStream {
    let name = &f.sig.ident;
    let vis = &f.vis;
    let unsafety = &f.sig.unsafety;
    let n = f.sig.inputs.len();
    let tys: Vec<_> = (0..n).map(|i| format_ident!("A{i}")).collect();
    let args: Vec<_> = (0..n).map(|i| format_ident!("_a{i}")).collect();
    quote! {
        #[::prusti_contracts::trusted]
        #vis #unsafety fn #name<__S, __C, #(#tys),*>(
            &self, _stream: __S, _cfg: __C, #(#args: #tys),*
        ) -> ::core::result::Result<(), ::cuda_core::DriverError> {
            unimplemented!()
        }
    }
}

#[proc_macro_attribute]
pub fn cuda_module(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let Ok(mut m) = syn::parse::<ItemMod>(item.clone()) else {
        return item;
    };
    let Some((_, items)) = m.content.take() else {
        return item;
    };
    let (mut kept, mut stubs) = (Vec::new(), Vec::new());
    for it in items {
        match &it {
            Item::Fn(f) if has_attr(&f.attrs, "kernel") => stubs.push(launcher(f)),
            Item::Fn(f) if GPU_ONLY.iter().any(|n| has_attr(&f.attrs, n)) => {}
            Item::Static(s) if has_attr(&s.attrs, "constant") => {}
            _ => kept.push(it),
        }
    }
    let (attrs, vis, ident) = (&m.attrs, &m.vis, &m.ident);
    quote! {
        #(#attrs)*
        #vis mod #ident {
            #(#kept)*
            pub struct LoadedModule;
            #[::prusti_contracts::trusted]
            pub fn load<__C>(_ctx: &__C)
                -> ::core::result::Result<LoadedModule, ::cuda_core::DriverError> {
                unimplemented!()
            }
            impl LoadedModule { #(#stubs)* }
        }
    }
    .into()
}
