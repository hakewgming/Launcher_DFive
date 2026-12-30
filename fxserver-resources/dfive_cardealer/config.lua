Config = {
 Framework = 'auto', -- auto | qb | qbx | esx
 Locale = 'vi', Job = 'cardealer', RequireDuty = true,
 AdminAce = 'df.cardealer.admin', Command = 'cardealer',
 Showroom = vector3(-33.8, -1102.0, 26.4), OpenDistance = 12.0,
 BuyerDistance = 8.0, QuoteSeconds = 90, MaxImport = 20,
 ImportMode = 'delivery', DeliverySeconds = 120, ImportLimit = 50000000,
 LowStock = 2, MinPriceMultiplier = 1.0, MaxPriceMultiplier = 3.0,
 RequirePriceApproval = true, MaxDiscount = { [1] = 0, [2] = 10, [3] = 25, [4] = 50 },
 Permissions = { view = 0, sell = 1, negotiate = 2, import = 3, price = 3,
 approve = 3, finance = 3, refund = 4, employees = 4, configure = 4 },
 RefundsEnabled = false, -- enable ONLY after installing garage release hook in docs/INTEGRATIONS.md
 Garage = 'auto', -- qb | qbx | esx | custom; explicit adapters, never guesses columns
 DefaultGarage = 'pillboxgarage', ESXStoredColumn = 'stored',
 Keys = 'auto', -- qb | qbx | custom | none
 -- internal is a dedicated SQL business wallet. Deposit real bank money in Finance.
 Banking = 'internal', -- internal | qb-banking | Renewed-Banking | esx_society | custom
 Society = 'cardealer', ESXSociety = 'society_cardealer',
 AllowBusinessBuyer = false, -- requires custom authorized debit adapter
 ExternalResource = 'my_dealer_adapter',
 NPC = { enabled = true, model = 'a_m_y_business_03', coords = vector4(-33.8,-1102.0,25.4,70.0) },
 Interaction = 'marker', -- marker | ox_target | qb-target
 Preview = vector4(-45.0,-1097.0,26.0,120.0),
 Displays = { { model = 'sultan', coords = vector4(-48.0,-1093.0,25.9,110.0) } },
 Delivery = vector4(-28.5,-1081.5,26.6,70.0),
 TestDrive = { enabled = true, seconds = 60, cooldown = 120, coords = vector4(-15.0,-1090.0,26.7,70.0) },
 WebhookConvar = 'df_dealer_webhook', -- set in server.cfg; never put secrets in shared config
}
