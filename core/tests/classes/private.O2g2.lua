local class Account
	public owner
	private _field1
	private _field2
	function __init(self, owner: string, start: number?)
		self.owner = owner
		self._field1 = start or 0
		self._field2 = {}
	end
	function deposit(self, n: number)
		self:_note("deposit", n)
		self._field1 += n
	end
	function withdraw(self, n: number)
		if self._field1 < n then
			self:_note("refused", n)
			return false
		end
		self._field1 -= n
		self:_note("withdraw", n)
		return true
	end
	private function _note(self, what: string, n: number)
		table.insert(self._field2, `{what} {n}`)
	end
	function report(self)
		for i, line in self._field2 do
			print(i, line)
		end
		return `{self.owner}: {self._field1}`
	end
	function __tostring(self)
		return "Account(" .. self.owner .. ")"
	end
end
local a = Account("mila", 10)
a:deposit(5)
print(a:withdraw(100), a:withdraw(12))
print(a:report())
print(tostring(a))
