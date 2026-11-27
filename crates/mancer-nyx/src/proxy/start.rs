use crate::proxy::{builder, Proxy, Result};
use mancer_common::assets::Assets;

pub fn start(smithy_url: String, smithy_token: String, assets: Assets) -> Result<Proxy> {
    builder().assets(assets).start(smithy_url, smithy_token)
}
