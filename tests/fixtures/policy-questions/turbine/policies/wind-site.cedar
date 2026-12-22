permit(
  principal in WindSite::Role::"site-operator",
  action in [WindSite::Action::"change_settings", WindSite::Action::"read"],
  resource is WindSite::Turbine7
);
permit(
  principal in WindSite::Role::"supplier-technician",
  action == WindSite::Action::"read",
  resource is WindSite::Turbine7
);
