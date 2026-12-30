local class Vec
	public x
	public y
	function __init(self, x, y)
		self.x = x
		self.y = y
	end
	function __add(self, b)
		return Vec(self.x + b.x, self.y + b.y)
	end
	function __eq(self, b)
		return self.x == b.x and self.y == b.y
	end
	function __len(self)
		return 2
	end
	function __call(self, p1)
		if p1 == 1 then
			return self.x
		elseif p1 == 2 then
			return self.y
		end
		return nil
	end
	function __lt(self, b)
		return self.x < b.x
	end
	function __unm(self)
		return Vec(-self.x, -self.y)
	end
end
local v2 = Vec(1, 2)
local v3 = Vec(3, 4)
local v4 = v2 + v3
print(v4.x, v4.y, #v4, v4(1), v4(2), v4(3))
print(v2 == Vec(1, 2), v2 == v3, v2 < v3, (-v2).y)
