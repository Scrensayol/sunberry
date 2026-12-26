local open class Animal
	public name
	function __init(self, name)
		self.name = name
	end
	function speak(self)
		return self.name .. " makes a sound"
	end
	function kind()
		return "animal"
	end
end
local class Dog extends Animal
	public tricks
	function __init(self, name2)
		self.name = name2
		self.tricks = 0
	end
	function speak(self)
		return self.name .. " barks"
	end
	function learn(self)
		self.tricks += 1
		return self
	end
end
local zoo = {Animal("cat"), Dog("rex"):learn():learn()}
for _, a in zoo do
	print(a:speak(), a.name)
end
print(zoo[2].tricks, Animal.kind())
