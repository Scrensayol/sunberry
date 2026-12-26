local class Point
	public x
	public y
	function length(self)
		return math.sqrt(self.x * self.x + self.y * self.y)
	end
	function scale(self, p1: number)
		self.x *= p1
		self.y *= p1
		return self
	end
	function origin()
		return Point({x = 0, y = 0})
	end
end
local v2 = Point({x = 3, y = 4})
print(v2:length(), v2:scale(2):length())
print(Point.origin().x, v2.y)
