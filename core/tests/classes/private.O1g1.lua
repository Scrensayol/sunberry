local class Account
	public owner
	private _field1
	private _field2
	function __init(self, owner: string, p1: number?)
		self.owner = owner
		self._field1 = p1 or 0
		self._field2 = {}
	end
	function deposit(self, p2: number)
		self:_note("deposit", p2)
		self._field1 += p2
	end
	function withdraw(self, p3: number)
		if self._field1 < p3 then
			self:_note("refused", p3)
			return false
		end
		self._field1 -= p3
		self:_note("withdraw", p3)
		return true
	end
	private function _note(self, p4: string, p5: number)
		table.insert(self._field2, `{p4} {p5}`)
	end
	function report(self)
		for k, v in self._field2 do
			print(k, v)
		end
		return `{self.owner}: {self._field1}`
	end
	function __tostring(self)
		return "Account(" .. self.owner .. ")"
	end
end
local accountResult = Account("mila", 10)
accountResult:deposit(5)
print(accountResult:withdraw(100), accountResult:withdraw(12))
print(accountResult:report())
print(tostring(accountResult))
