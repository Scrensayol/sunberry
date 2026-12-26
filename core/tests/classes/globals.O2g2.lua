class Counter
	public n
	private _field1
	function __init(self, step)
		self.n = 0
		self._field1 = step
	end
	function tick(self)
		local function go()
			self.n += self._field1
		end
		self.n += self._field1
		self.n += self._field1
		return self.n
	end
end
local c = Counter(3)
print(c:tick(), c:tick())
local Late
local function make(n)
	return Late(n)
end
class Late
	public v
	function __init(self, v)
		self.v = v
	end
end
print(make(7).v)
