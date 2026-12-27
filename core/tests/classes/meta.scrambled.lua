local class Vec
	public x
	public y
	function __init(self, x, y)
		self.x = x
		self.y = y
	end
	function __add(self, p1)
		return Vec(self.x + p1.x, self.y + p1.y)
	end
	function __eq(self, p2)
		return self.x == p2.x and self.y == p2.y
	end
	function __len(self)
		return 2
	end
	function __call(self, p3)
		if p3 == 1 then
			return self.x
		elseif p3 == 2 then
			return self.y
		end
		return nil
	end
	function __lt(self, p4)
		return self.x < p4.x
	end
	function __unm(self)
		return Vec(-self.x, -self.y)
	end
end
local v5 = Vec(1, 2)
local v6 = Vec(3, 4)
local v7 = v5 + v6
print(v7.x, v7.y, #v7, v7(1), v7(2), v7(3))
print(v5 == Vec(1, 2), v5 == v6, v5 < v6, (-v5).y)
