local class Vec
	public x
	public y
	function __init(self, x, y)
		self.x = x
		self.y = y
	end
	function __add(self, other)
		return Vec(self.x + other.x, self.y + other.y)
	end
	function __eq(self, other2)
		return self.x == other2.x and self.y == other2.y
	end
	function __len(_)
		return 2
	end
	function __call(self, k)
		if k == 1 then
			return self.x
		elseif k == 2 then
			return self.y
		end
		return nil
	end
	function __lt(self, other3)
		return self.x < other3.x
	end
	function __unm(self)
		return Vec(-self.x, -self.y)
	end
end
local a = Vec(1, 2)
local b = Vec(3, 4)
local c = a + b
print(c.x, c.y, #c, c(1), c(2), c(3))
print(a == Vec(1, 2), a == b, a < b, (-a).y)
