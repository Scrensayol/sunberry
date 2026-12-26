local class Account
	public owner: string
	private _balance: number
	private _log
	function __init(self, owner: string, start: number?)
		self.owner = owner
		self._balance = start or 0
		self._log = {}
	end
	function deposit(self, n: number)
		self:_note("deposit", n)
		self._balance += n
	end
	function withdraw(self, n: number): boolean
		if n > self._balance then
			self:_note("refused", n)
			return false
		end
		self._balance -= n
		self:_note("withdraw", n)
		return true
	end
	private function _note(self, what: string, n: number)
		table.insert(self._log, `{what} {n}`)
	end
	function report(self)
		for i, line in self._log do
			print(i, line)
		end
		return `{self.owner}: {self._balance}`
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
