local class Point
	public x
	public y
	function length(self)
		return math.sqrt(self.x * self.x + self.y * self.y)
	end
	function scale(self, by: number)
		self.x *= by
		self.y *= by
		return self
	end
	function origin()
		return Point({x = 0, y = 0})
	end
end
local p = Point({x = 3, y = 4})
print(p:length(), p:scale(2):length())
print(Point.origin().x, p.y)
