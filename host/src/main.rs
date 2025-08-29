use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

use rustforge::plugin;
wasmtime::component::bindgen!({
    world: "plugin",
    path: "../plugin.wit"
});

#[allow(dead_code)]
struct PluginHost;

impl plugin::host::Host for PluginHost {
    fn print(&mut self, message: String) {
        println!("{message}");
    }

    fn request(
        &mut self,
        url: String,
        method: plugin::types::RequestMethod,
        headers: wasmtime::component::__internal::Vec<plugin::types::Header>,
        body: Option<String>,
    ) -> Result<plugin::types::Response, plugin::types::RequestError> {
        let client = Client::new();
        let mut req = match method {
            plugin::types::RequestMethod::Get => client.get(url),
            plugin::types::RequestMethod::Post => client.post(url),
            plugin::types::RequestMethod::Put => client.put(url),
            plugin::types::RequestMethod::Delete => client.delete(url),
        };

        // Set headers
        let header_map = headers.iter().fold(HeaderMap::new(), |mut map, h| {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(h.name.as_bytes()),
                HeaderValue::from_str(&h.value),
            ) {
                map.insert(name, value);
            }
            map
        });
        req = req.headers(header_map);

        // Set body if present
        if let Some(b) = body {
            req = req.body(b.to_string());
        }

        let resp = req.send();
        match resp {
            Ok(r) => {
                let status = r.status().as_u16();
                let text = r.text().unwrap_or_default();
                let headers = vec![]; // You can populate this if needed
                Ok(plugin::types::Response {
                    status,
                    body: Some(text),
                    headers,
                })
            }
            Err(_) => Err(plugin::types::RequestError {
                message: "Request failed".to_string(),
            }),
        }
    }
}

fn main() {
    // This is where your code to load wasm binaries would go.
}
