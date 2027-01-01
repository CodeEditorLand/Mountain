//! # VSCodeAPI::languages::registerCallHierarchyProvider::ImplSurface: `Surface` implementation

#[cfg(feature = "Surface_Generated")]
impl crate::Surface::Projection::Contract::Surface for super::languagesregisterCallHierarchyProvider {
	const TILE:&'static str = super::Contract::TILE::Const;

	const SURFACE:&'static str = super::Contract::SURFACE::Const;

	fn Handle(&self, Args:&str) -> Result<String, String> {
		super::Effect::Resolve::Fn(Args)
	}
}
