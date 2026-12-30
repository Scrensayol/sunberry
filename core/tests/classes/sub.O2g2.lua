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
local shapes = {Shape = Shape}
local class Square extends shapes.Shape
	private _field1
	function __init(self, side)
		self.id = "square"
		self._field1 = side
	end
	function area(self)
		return self._field1 ^ 2
	end
	function grow(self, by)
		local field1 = self._field1 + by
		local id = "bigger"
		self._field1 = field1
		self.id = id
		return self
	end
	function same(self, other)
		return self._field1 == other._field1
	end
	function __eq(self, other)
		return self:same(other)
	end
end
local open class Mid extends Shape
	public extra
	function __init(self)
		self.id = "mid"
		self.extra = {}
	end
end
local class Leaf extends Mid
	function area(self)
		return 7
	end
	function __init(self)
		self.id = "leaf"
		self.extra = {1}
	end
end
print(Square(3):describe(), Square(2):grow(2):describe(), Square(2) == Square(2), Square(2) == Square(3))
print(Leaf():describe(), #Leaf().extra, Mid():describe())
local ok, err = pcall(function()
	return Square(1)._side
end)
print(ok)
