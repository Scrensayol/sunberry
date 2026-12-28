-- functions nested 22 deep, each reaching the outermost local: holding them against their copies
-- may not take twice as long with every level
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
													local function c12()
														root += 1
														local function c13()
															root += 1
															local function c14()
																root += 1
																local function c15()
																	root += 1
																	local function c16()
																		root += 1
																		local function c17()
																			root += 1
																			local function c18()
																				root += 1
																				local function c19()
																					root += 1
																					local function c20()
																						root += 1
																						local function c21()
																							root += 1
																							return root + 21
																						end
																						return c21() + 1
																					end
																					return c20() + 1
																				end
																				return c19() + 1
																			end
																			return c18() + 1
																		end
																		return c17() + 1
																	end
																	return c16() + 1
																end
																return c15() + 1
															end
															return c14() + 1
														end
														return c13() + 1
													end
													return c12() + 1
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
