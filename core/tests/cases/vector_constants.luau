-- vector constants keep all four components, including a signed zero in the fourth
local v = vector.create(1, 2, 3, 4)
print(v.X, v.Y, v.Z, v == vector.create(1, 2, 3, 0))
local w = vector.create(-0.0, 0, 0, -0.0)
print(w.X, w.Y, w.Z, w == vector.create(0, 0, 0, 0))
local x = vector.create(0.1, 1e39, 16777217)
print(x.X, x.Y, x.Z)
