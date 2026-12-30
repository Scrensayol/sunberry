class Counter
	public n
	private _field1
	function __init(self, _field1)
		self.n = 0
		self._field1 = _field1
	end
	function tick(self)
		local function go()
			self.n += self._field1
		end
		go()
		go()
		return self.n
	end
end
local counterResult = Counter(3)
print(counterResult:tick(), counterResult:tick())
local Late
local function make(p1)
	return Late(p1)
end
class Late
	public v
	function __init(self, v)
		self.v = v
	end
end
print(make(7).v)
