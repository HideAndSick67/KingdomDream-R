# Water and water structures

# Water streams
water-stream = Water stream
water-stream-desc = Directed flow of water that can move items and entities.

# Floor water
ent-CP14FloorWaterOptimized = water
ent-CP14FloorWaterOptimizedDeep = deep water
ent-CP14FloorWater = { ent-CP14FloorWaterOptimized }
ent-CP14FloorWaterClean = clean water

ent-CP14FloorWaterStream = water stream
    .desc = Strong underwater current capable of moving items and creatures.
    .suffix = Stream

ent-CP14FloorWaterStreamDeep = deep water stream
    .desc = { ent-CP14FloorWaterStream.desc }
    .suffix = Deep, Stream, Air damage

ent-CP14FloorWaterStreamClean = clean water stream
    .desc = Clean water with a current. Safe to drink but watch the flow.
    .suffix = Clean, Stream

ent-CP14WaterDespawnArea = water despawn area
    .desc = Invisible area that despawns items after 5 minutes.
    .suffix = Despawn, Invisible
