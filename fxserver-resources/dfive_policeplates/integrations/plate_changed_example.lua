-- SERVER ONLY, put this inside YOUR garage integration resource.
-- Set Config.IntegrationResource to its resource name.
-- Handler MUST be idempotent by payload.registrationId: retries are intentional.
exports('PlateChanged',function(payload)
 -- Update YOUR garage/impound caches, persisted trunk/glovebox identifiers,
 -- outstanding save queues, MDT caches and keys using their supported APIs.
 -- Return true ONLY after all required updates are durable.
 -- No universal implementation is safe across unknown schemas/resources.
 print(('Implement integration for %s -> %s'):format(payload.oldPlate,payload.newPlate))
 return false -- fail closed, never pretend a custom integration succeeded
end)
