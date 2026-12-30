-- Add to a client integration resource AFTER ox_inventory starts.
exports.ox_inventory:displayMetadata({
 plate='Biển số',plateId='Mã đăng ký',ownerName='Chủ sở hữu',ownerCitizenId='Citizen ID',
 issuedByName='Người cấp',issuedAt='Ngày cấp',statusLabel='Trạng thái'
})
-- Metadata is a snapshot. Installed/revoked status must be read from the registry,
-- not trusted from an old item. Default installs consume the physical item.
