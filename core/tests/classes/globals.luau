class Counter
	public n
	private _step
	function __init(self, step)
		self.n = 0
		self._step = step
	end
	function tick(self)
		local function go()
			self.n += self._step
		end
		go()
		go()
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
