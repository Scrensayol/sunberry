local v1 = 1
local function chain()
	local function c0()
		v1 += 1
		local function c1()
			v1 += 1
			local function c2()
				v1 += 1
				local function c3()
					v1 += 1
					local function c4()
						v1 += 1
						local function c5()
							v1 += 1
							local function c6()
								v1 += 1
								local function c7()
									v1 += 1
									local function c8()
										v1 += 1
										local function c9()
											v1 += 1
											local function c10()
												v1 += 1
												local function c11()
													v1 += 1
													return v1 + 11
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
print(chain(), chain(), v1)
