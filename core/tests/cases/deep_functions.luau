-- functions in functions, each called once: Luau inlines five levels, so every copy is one level
-- short of the function it was made from
local root = 1
local function chain()
	local function c0()
		root += 1
		local function c1()
			root += 1
			local function c2()
				root += 1
				local function c3()
					root += 1
					local function c4()
						root += 1
						local function c5()
							root += 1
							local function c6()
								root += 1
								local function c7()
									root += 1
									local function c8()
										root += 1
										local function c9()
											root += 1
											local function c10()
												root += 1
												local function c11()
													root += 1
													return root + 11
												end
												return c11() + 1
											end
											return c10() + 1
										end
										return c9() + 1
									end
									return c8() + 1
								end
								return c7() + 1
							end
							return c6() + 1
						end
						return c5() + 1
					end
					return c4() + 1
				end
				return c3() + 1
			end
			return c2() + 1
		end
		return c1() + 1
	end
	return c0()
end
print(chain(), chain(), root)
