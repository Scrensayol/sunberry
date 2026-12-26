local open class Shape
	public id
	function __init(self, id)
		self.id = id
	end
	function area(self)
		return 0
	end
	function describe(self)
		return self.id .. "=" .. self:area()
	end
end
local shapes = { Shape = Shape }
local class Square extends shapes.Shape
	private _side
	function __init(self, side)
		self.id = "square"
		self._side = side
	end
	function area(self)
		return self._side ^ 2
	end
	function grow(self, by)
		self._side, self.id = self._side + by, "bigger"
		return self
	end
	function same(self, other)
		return self._side == other._side
	end
	function __eq(self, other)
		return self:same(other)
	end
end
local open class Mid extends Shape
	public extra
	function __init(self) self.id = "mid" self.extra = {} end
end
local class Leaf extends Mid
	function area(self) return 7 end
	function __init(self) self.id = "leaf" self.extra = { 1 } end
end
print(Square(3):describe(), Square(2):grow(2):describe(), Square(2) == Square(2), Square(2) == Square(3))
print(Leaf():describe(), #Leaf().extra, Mid():describe())
local ok, err = pcall(function() return Square(1)._side end)
print(ok)
