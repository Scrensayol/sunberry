local open class Shape
	public id
	function __init(self, id)
		self.id = id
	end
	function area(_)
		return 0
	end
	function describe(self)
		return self.id .. "=" .. self:area()
	end
end
local Shape2 = ({Shape = Shape}).Shape
local class Square extends Shape2
	private _field1
	function __init(self, _field1)
		self.id = "square"
		self._field1 = _field1
	end
	function area(self)
		return self._field1 ^ 2
	end
	function grow(self, p1)
		local v2 = self._field1 + p1
		local v3 = "bigger"
		self._field1 = v2
		self.id = v3
		return self
	end
	function same(self, p4)
		return self._field1 == p4._field1
	end
	function __eq(self, p5)
		return self:same(p5)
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
	function area(_)
		return 7
	end
	function __init(self)
		self.id = "leaf"
		self.extra = {1}
	end
end
print(Square(3):describe(), Square(2):grow(2):describe(), Square(2) == Square(2), Square(2) == Square(3))
print(Leaf():describe(), #Leaf().extra, Mid():describe())
local success, result = pcall(function()
	return Square(1)._side
end)
print(success)
