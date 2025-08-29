use wit_bindgen::generate;

generate!({
  path: "../../plugin.wit",
  default_bindings_module: "crate::plugin",
  pub_export_macro: true,
});
