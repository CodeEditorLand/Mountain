//! # VSCodeAPI::window::showWorkspaceFolderPick::ImplSurface: `Surface` implementation for `Struct`

#[cfg(feature = "Surface_Generated")]
impl crate::Surface::Projection::Contract::Surface
	for super::windowshowWorkspaceFolderPick
{
	const TILE: &'static str = super::Contract::TILE::Const;

	const SURFACE: &'static str = super::Contract::SURFACE::Const;

	fn Handle(&self, Args: &str) -> Result<String, String> {
		super::Effect::Resolve::Fn(Args)
	}
}
