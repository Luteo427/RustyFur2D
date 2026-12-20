# Записи 305001–306000

[По модулям](README.md) · [Предыдущий том](symbols-0305.md) · [Следующий том](symbols-0307.md)

<a id="sym-305001"></a>

## PlainProps::AddEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1819 · function

```
void PlainProps::AddEnum(FMemberBuilder & Members,FMemberId Id,const FParsedEnumSchema & Schema,const FTextIndexer & Names,FUtf8StringView String)
```

AST · строки 1819–1824

```
1821 Объявляет — T Value;
1822 Вызывает ParseEnumValue(String, Value, Schema, Names)
1823 Вызывает Members.AddEnum(Id, Schema.Id, Value)
```

<a id="sym-305002"></a>

## PlainProps::AddHex

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1827 · function

```
void PlainProps::AddHex(FMemberBuilder & Members,FMemberId Id,FUtf8StringView String)
```

AST · строки 1827–1833

```
1829 Если (TOptional<T> Value = ParseHex<T>(String))
1831   Вызывает Members.AddHex(Id, Value.GetValue())
```

<a id="sym-305003"></a>

## PlainProps::IsUnicodeString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1835 · function

```
bool PlainProps::IsUnicodeString(const FParsedMemberSchema & MemberSchema)
```

AST · строки 1835–1840

```
1837 Возвращает MemberSchema.Type.IsRange() && MemberSchema.InnerRangeTypes.Num() == 1 && MemberSchema.InnerRangeTypes[0].AsLeaf().Type == ELeafType::Unicode
```

<a id="sym-305004"></a>

## PlainProps::FMemberParser::ParseLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1842 · function

```
bool PlainProps::FMemberParser::ParseLeaf()
```

AST · строки 1842–1929

```
1844 Если (!AdvanceToNextMember())
1846   Возвращает false
1849 Объявляет — FToken Token = MemberTokens.GrabToken(EToken::LeafId);
1850 Записывает в Token значение MemberTokens.GrabToken(EToken::LeafValue)
1851 Объявляет — const FUtf8StringView String = Token.Value();
1853 Объявляет — const FMemberId MemberId = MemberNames[MemberIdx];
1854 Объявляет — const FParsedMemberSchema& MemberSchema = MemberSchemas[MemberIdx];
1856 Если (IsUnicodeString(MemberSchema))
1858   Объявляет — FRangeType RangeType = MemberSchema.Type.AsRange();
1859   Объявляет — FUnpackedLeafType Leaf = MemberSchema.InnerRangeTypes[0].AsLeaf();
1860   Вызывает MemberBuilder.AddRange(MemberId, ParseUnicodeLeafValueAsRange(RangeType.MaxSize, Leaf, String))
1861   Возвращает true
1864 Объявляет — const FUnpackedLeafType Leaf = MemberSchema.Type.AsLeaf();
1865 Объявляет — const FOptionalEnumId Enum = ToOptionalEnum(MemberSchema.InnerSchema);
1867 Выбор ветви — switch (Leaf.Type)
1869   Ветка ELeafType::Bool
1870     Вызывает AddMember<bool>(MemberBuilder, MemberId, String)
1871     Выходит из ближайшего цикла или switch — break;
1872   Ветка ELeafType::IntS
1873     Выбор ветви — switch (Leaf.Width)
1875       Ветка ELeafWidth::B8
1875         Вызывает AddMember<int8 >(MemberBuilder, MemberId, String)
1875         Выходит из ближайшего цикла или switch — break;
1876       Ветка ELeafWidth::B16
1876         Вызывает AddMember<int16>(MemberBuilder, MemberId, String)
1876         Выходит из ближайшего цикла или switch — break;
1877       Ветка ELeafWidth::B32
1877         Вызывает AddMember<int32>(MemberBuilder, MemberId, String)
1877         Выходит из ближайшего цикла или switch — break;
1878       Ветка ELeafWidth::B64
1878         Вызывает AddMember<int64>(MemberBuilder, MemberId, String)
1878         Выходит из ближайшего цикла или switch — break;
1880     Выходит из ближайшего цикла или switch — break;
1881   Ветка ELeafType::IntU
1882     Выбор ветви — switch (Leaf.Width)
1884       Ветка ELeafWidth::B8
1884         Вызывает AddMember<uint8 >(MemberBuilder, MemberId, String)
1884         Выходит из ближайшего цикла или switch — break;
1885       Ветка ELeafWidth::B16
1885         Вызывает AddMember<uint16>(MemberBuilder, MemberId, String)
1885         Выходит из ближайшего цикла или switch — break;
1886       Ветка ELeafWidth::B32
1886         Вызывает AddMember<uint32>(MemberBuilder, MemberId, String)
1886         Выходит из ближайшего цикла или switch — break;
1887       Ветка ELeafWidth::B64
1887         Вызывает AddMember<uint64>(MemberBuilder, MemberId, String)
1887         Выходит из ближайшего цикла или switch — break;
1889     Выходит из ближайшего цикла или switch — break;
1890   Ветка ELeafType::Float
1891     Выбор ветви — switch (Leaf.Width)
1893       Ветка ELeafWidth::B8
1893         Вызывает check(false)
1893         Выходит из ближайшего цикла или switch — break;
1894       Ветка ELeafWidth::B16
1894         Вызывает check(false)
1894         Выходит из ближайшего цикла или switch — break;
1895       Ветка ELeafWidth::B32
1895         Вызывает AddMember<float >(MemberBuilder, MemberId, String)
1895         Выходит из ближайшего цикла или switch — break;
1896       Ветка ELeafWidth::B64
1896         Вызывает AddMember<double>(MemberBuilder, MemberId, String)
1896         Выходит из ближайшего цикла или switch — break;
1898     Выходит из ближайшего цикла или switch — break;
1899   Ветка ELeafType::Hex
1900     Выбор ветви — switch (Leaf.Width)
1902       Ветка ELeafWidth::B8
1902         Вызывает AddHex<uint8 >(MemberBuilder, MemberId, String)
1902         Выходит из ближайшего цикла или switch — break;
1903       Ветка ELeafWidth::B16
1903         Вызывает AddHex<uint16>(MemberBuilder, MemberId, String)
1903         Выходит из ближайшего цикла или switch — break;
1904       Ветка ELeafWidth::B32
1904         Вызывает AddHex<uint32>(MemberBuilder, MemberId, String)
1904         Выходит из ближайшего цикла или switch — break;
1905       Ветка ELeafWidth::B64
1905         Вызывает AddHex<uint64>(MemberBuilder, MemberId, String)
1905         Выходит из ближайшего цикла или switch — break;
1907     Выходит из ближайшего цикла или switch — break;
1908   Ветка ELeafType::Enum
1909     Выбор ветви — switch (Leaf.Width)
1911       Ветка ELeafWidth::B8
1911         Вызывает AddEnum<uint8 >(MemberBuilder, MemberId, ResolveEnumSchema(Schemas, Enum.Get()), Names, String)
1911         Выходит из ближайшего цикла или switch — break;
1912       Ветка ELeafWidth::B16
1912         Вызывает AddEnum<uint16>(MemberBuilder, MemberId, ResolveEnumSchema(Schemas, Enum.Get()), Names, String)
1912         Выходит из ближайшего цикла или switch — break;
1913       Ветка ELeafWidth::B32
1913         Вызывает AddEnum<uint32>(MemberBuilder, MemberId, ResolveEnumSchema(Schemas, Enum.Get()), Names, String)
1913         Выходит из ближайшего цикла или switch — break;
1914       Ветка ELeafWidth::B64
1914         Вызывает AddEnum<uint64>(MemberBuilder, MemberId, ResolveEnumSchema(Schemas, Enum.Get()), Names, String)
1914         Выходит из ближайшего цикла или switch — break;
1916     Выходит из ближайшего цикла или switch — break;
1917   Ветка ELeafType::Unicode
1918     Выбор ветви — switch (Leaf.Width)
1920       Ветка ELeafWidth::B8
1920         Вызывает AddMember<char8_t >(MemberBuilder, MemberId, String)
1920         Выходит из ближайшего цикла или switch — break;
1921       Ветка ELeafWidth::B16
1921         Вызывает AddMember<char16_t>(MemberBuilder, MemberId, String)
1921         Выходит из ближайшего цикла или switch — break;
1922       Ветка ELeafWidth::B32
1922         Вызывает AddMember<char32_t>(MemberBuilder, MemberId, String)
1922         Выходит из ближайшего цикла или switch — break;
1923       Ветка ELeafWidth::B64
1923         Вызывает check(false)
1923         Выходит из ближайшего цикла или switch — break;
1925     Выходит из ближайшего цикла или switch — break;
1928 Возвращает true
```

<a id="sym-305005"></a>

## PlainProps::FMemberParser::ParseStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1931 · function

```
bool PlainProps::FMemberParser::ParseStruct()
```

AST · строки 1931–1969

```
1933 Если (HasSuper && MemberIdx == 0 && MemberTokens.Peek()->Value() == GLiterals.Super)
1935   Объявляет — FToken Token = MemberTokens.GrabToken(EToken::BeginStruct);
1936   Если (!UsedSuper)
1938     Записывает в UsedSuper значение ParseDynamicStructType()
1941   Объявляет — FBuiltStruct* Struct = ParseMembersInternal( SuperStructType.AsStruct(), UsedSuper.Get(), { MemberTokens.GetTokens(), Token });
1943   Вызывает MemberBuilder.AddSuperStruct(UsedSuper.Get(), Struct)
1945   Записывает в Token значение MemberTokens.GrabToken(EToken::EndStruct)
1946   Возвращает true
1949 Если (!AdvanceToNextMember())
1951   Возвращает false
1954 Объявляет — const FMemberId MemberId = MemberNames[MemberIdx];
1955 Объявляет — const FParsedMemberSchema& MemberSchema = MemberSchemas[MemberIdx];
1956 Объявляет — const FStructType StructType = MemberSchema.Type.AsStruct();
1957 Вызывает check(!StructType.IsSuper)
1958 Вызывает check(MemberSchema.InnerSchema || StructType.IsDynamic)
1960 Объявляет — FToken Token = MemberTokens.GrabToken(EToken::BeginStruct);
1962 Объявляет — FDeclId Id = StructType.IsDynamic ? ParseDynamicStructType() : MemberSchema.InnerSchema.Get().AsStructDeclId();
1964 Объявляет — FBuiltStruct* Struct = ParseMembersInternal(StructType, Id, { MemberTokens.GetTokens(), Token });
1965 Вызывает MemberBuilder.AddStruct(MemberId, Id, Struct)
1967 Записывает в Token значение MemberTokens.GrabToken(EToken::EndStruct)
1968 Возвращает true
```

<a id="sym-305006"></a>

## PlainProps::FMemberParser::ParseRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1971 · function

```
bool PlainProps::FMemberParser::ParseRange()
```

AST · строки 1971–1995

```
1973 Если (!AdvanceToNextMember())
1975   Возвращает false
1978 Объявляет — const FMemberId MemberId = MemberNames[MemberIdx];
1979 Объявляет — const FParsedMemberSchema& MemberSchema = MemberSchemas[MemberIdx];
1981 Объявляет — FMemberSchema RangeSchema { .Type = MemberSchema.Type, .InnerRangeType = MemberSchema.InnerRangeTypes[0], .NumInnerRanges = IntCastChecked<uint16>(MemberSchema.InnerRangeTypes.Num()), .InnerSchema = MemberSchema.InnerSchema, .NestedRangeTypes = MemberSchema.InnerRangeTypes.Num() > 1 ? MemberSchema.InnerRangeTypes.GetData() : nullptr, };
1993 Вызывает MemberBuilder.AddRange(MemberId, ParseRangeInternal(RangeSchema))
1994 Возвращает true
```

<a id="sym-305007"></a>

## PlainProps::FMemberParser::AdvanceToNextMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1997 · function

```
bool PlainProps::FMemberParser::AdvanceToNextMember()
```

AST · строки 1997–2029

```
1999 Объявляет — const FUtf8StringView MemberName = MemberTokens.Peek()->Value();
2000 Объявляет — const FOptionalMemberId MemberId = Names.GetMemberId(MemberName);
2002 Если (!MemberId)
2004   Вызывает checkf(false, TEXT("Member name '%s' not found in any schema"), *Print(MemberName))
2005   Возвращает false
2008 Цикл — for (uint16 Idx = MemberIdx, N = MemberNames.Num(); Idx < N; ++Idx)
2010   Если (MemberId == MemberNames[Idx])
2012     Записывает в MemberIdx значение Idx
2013     Возвращает true
2016 Ветка препроцессора — #if DO_CHECK
2017   Цикл — for (uint16 Idx = 0; Idx < MemberIdx; ++Idx)
2019     Если (MemberId == MemberNames[Idx])
2021       Вызывает checkf(false, TEXT("Member '%s' appeared in non-declared order"), *Print(MemberName))
2022       Возвращает false
2027 Вызывает checkf(false, TEXT("Member '%s' not found in struct schema"), *Print(MemberName))
2028 Возвращает false
```

<a id="sym-305008"></a>

## PlainProps::FMemberParser::ParseDynamicStructType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2031 · function

```
FDeclId PlainProps::FMemberParser::ParseDynamicStructType()
```

AST · строки 2031–2044

```
2033 Объявляет — FToken Token = MemberTokens.GrabToken(EToken::LeafId);
2034 Вызывает check(Token.Value() == GLiterals.Dynamic)
2036 Записывает в Token значение MemberTokens.GrabToken(EToken::LeafValue)
2037 Объявляет — const FUtf8StringView StructName = Token.Value();
2038 Объявляет — TOptional<FTypeTokens> TypeTokens = TokenizeType(StructName);
2039 Вызывает check(TypeTokens)
2040 Объявляет — FType Type = MakeType(TypeTokens.GetValue(), Names);
2041 Объявляет — FOptionalDeclId Out = Names.GetStructId(Type);
2042 Вызывает checkf(Out, TEXT("Failed to parse dynamic struct schema '%s'"), *Print(Token))
2043 Возвращает Out.Get()
```

<a id="sym-305009"></a>

## PlainProps::FMemberParser::BuildAndReset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2046 · function

```
FBuiltStruct * PlainProps::FMemberParser::BuildAndReset(FDeclId Id)
```

AST · строки 2046–2049

```
2048 Возвращает MemberBuilder.BuildAndReset(Scratch, Types.Get(Id), GetDebug())
```

<a id="sym-305010"></a>

## PlainProps::ParseLeafRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2052 · function

```
FTypedRange PlainProps::ParseLeafRangeValues(FScratchAllocator & Scratch,ESizeType MaxSize,FScopedTokenReader & RangeTokens)
```

AST · строки 2052–2067

```
2057 Объявляет — TArray<T, TInlineAllocator64<64>> Values;
2058 Цикл с условием — while (RangeTokens.HasMore())
2060   Объявляет — FToken Token = RangeTokens.GrabToken();
2061   Если (TOptional<T> Value = Parse<T>(Token.Value()))
2063     Вызывает Values.Add(Value.GetValue())
2066 Возвращает BuildLeafRange(Scratch, MaxSize, TConstArrayView<T>(Values))
```

<a id="sym-305011"></a>

## PlainProps::ParseEnumRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2070 · function

```
FTypedRange PlainProps::ParseEnumRange(FScratchAllocator & Scratch,const FParsedEnumSchema & Schema,const FTextIndexer & Names,ESizeType MaxSize,FScopedTokenReader & RangeTokens)
```

AST · строки 2070–2087

```
2077 Объявляет — TArray<T, TInlineAllocator64<64>> Values;
2078 Цикл с условием — while (RangeTokens.HasMore())
2080   Объявляет — FToken Token = RangeTokens.GrabToken();
2081   Объявляет — FUtf8StringView String = Token.Value();
2082   Объявляет — T Value;
2083   Вызывает ParseEnumValue(String, Value, Schema, Names)
2084   Вызывает Values.Add(Value)
2086 Возвращает BuildEnumRange(Scratch, Schema.Id, MaxSize, TConstArrayView<T>(Values))
```

<a id="sym-305012"></a>

## PlainProps::ParseHexRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2090 · function

```
FTypedRange PlainProps::ParseHexRange(FScratchAllocator & Scratch,ESizeType MaxSize,FScopedTokenReader & RangeTokens)
```

AST · строки 2090–2105

```
2095 Объявляет — TArray<T, TInlineAllocator64<64>> Values;
2096 Цикл с условием — while (RangeTokens.HasMore())
2098   Объявляет — FToken Token = RangeTokens.GrabToken();
2099   Если (TOptional<T> Value = ParseHex<T>(Token.Value()))
2101     Вызывает Values.Add(Value.GetValue())
2104 Возвращает BuildHexRange(Scratch, MaxSize, TConstArrayView<T>(Values))
```

<a id="sym-305013"></a>

## PlainProps::FMemberParser::ParseLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2107 · function

```
FTypedRange PlainProps::FMemberParser::ParseLeaves(const FMemberSchema & RangeSchema,FScopedTokenReader RangeTokens)
```

AST · строки 2107–2174

```
2109 Объявляет — const FOptionalEnumId Enum = ToOptionalEnum(RangeSchema.InnerSchema);
2110 Объявляет — const FMemberType InnermostType = RangeSchema.GetInnerRangeTypes().Last();
2111 Объявляет — const FUnpackedLeafType Leaf = InnermostType.AsLeaf();
2112 Объявляет — const ESizeType NumType = RangeSchema.Type.AsRange().MaxSize;
2114 Объявляет — FTypedRange TypedRange;
2115 Выбор ветви — switch (Leaf.Type)
2117   Ветка ELeafType::Bool
2118     Записывает в TypedRange значение ParseLeafRangeValues<bool>(Scratch, NumType, RangeTokens)
2119     Выходит из ближайшего цикла или switch — break;
2120   Ветка ELeafType::IntS
2121     Выбор ветви — switch (Leaf.Width)
2123       Ветка ELeafWidth::B8
2123         Записывает в TypedRange значение ParseLeafRangeValues<int8 >(Scratch, NumType, RangeTokens)
2123         Выходит из ближайшего цикла или switch — break;
2124       Ветка ELeafWidth::B16
2124         Записывает в TypedRange значение ParseLeafRangeValues<int16>(Scratch, NumType, RangeTokens)
2124         Выходит из ближайшего цикла или switch — break;
2125       Ветка ELeafWidth::B32
2125         Записывает в TypedRange значение ParseLeafRangeValues<int32>(Scratch, NumType, RangeTokens)
2125         Выходит из ближайшего цикла или switch — break;
2126       Ветка ELeafWidth::B64
2126         Записывает в TypedRange значение ParseLeafRangeValues<int64>(Scratch, NumType, RangeTokens)
2126         Выходит из ближайшего цикла или switch — break;
2128     Выходит из ближайшего цикла или switch — break;
2129   Ветка ELeafType::IntU
2130     Выбор ветви — switch (Leaf.Width)
2132       Ветка ELeafWidth::B8
2132         Записывает в TypedRange значение ParseLeafRangeValues<uint8 >(Scratch, NumType, RangeTokens)
2132         Выходит из ближайшего цикла или switch — break;
2133       Ветка ELeafWidth::B16
2133         Записывает в TypedRange значение ParseLeafRangeValues<uint16>(Scratch, NumType, RangeTokens)
2133         Выходит из ближайшего цикла или switch — break;
2134       Ветка ELeafWidth::B32
2134         Записывает в TypedRange значение ParseLeafRangeValues<uint32>(Scratch, NumType, RangeTokens)
2134         Выходит из ближайшего цикла или switch — break;
2135       Ветка ELeafWidth::B64
2135         Записывает в TypedRange значение ParseLeafRangeValues<uint64>(Scratch, NumType, RangeTokens)
2135         Выходит из ближайшего цикла или switch — break;
2137     Выходит из ближайшего цикла или switch — break;
2138   Ветка ELeafType::Float
2139     Если (Leaf.Width == ELeafWidth::B32)
2141       Записывает в TypedRange значение ParseLeafRangeValues<float>(Scratch, NumType, RangeTokens)
2143     Иначе
2145       Вызывает check(Leaf.Width == ELeafWidth::B64)
2146       Записывает в TypedRange значение ParseLeafRangeValues<double>(Scratch, NumType, RangeTokens)
2148     Выходит из ближайшего цикла или switch — break;
2149   Ветка ELeafType::Hex
2150     Выбор ветви — switch (Leaf.Width)
2152       Ветка ELeafWidth::B8
2152         Записывает в TypedRange значение ParseHexRange<uint8 >(Scratch, NumType, RangeTokens)
2152         Выходит из ближайшего цикла или switch — break;
2153       Ветка ELeafWidth::B16
2153         Записывает в TypedRange значение ParseHexRange<uint16>(Scratch, NumType, RangeTokens)
2153         Выходит из ближайшего цикла или switch — break;
2154       Ветка ELeafWidth::B32
2154         Записывает в TypedRange значение ParseHexRange<uint32>(Scratch, NumType, RangeTokens)
2154         Выходит из ближайшего цикла или switch — break;
2155       Ветка ELeafWidth::B64
2155         Записывает в TypedRange значение ParseHexRange<uint64>(Scratch, NumType, RangeTokens)
2155         Выходит из ближайшего цикла или switch — break;
2157     Выходит из ближайшего цикла или switch — break;
2158   Ветка ELeafType::Enum
2159     Выбор ветви — switch (Leaf.Width)
2161       Ветка ELeafWidth::B8
2161         Записывает в TypedRange значение ParseEnumRange<uint8 >(Scratch, ResolveEnumSchema(Schemas, Enum.Get()), Names, NumType, RangeTokens)
2161         Выходит из ближайшего цикла или switch — break;
2162       Ветка ELeafWidth::B16
2162         Записывает в TypedRange значение ParseEnumRange<uint16>(Scratch, ResolveEnumSchema(Schemas, Enum.Get()), Names, NumType, RangeTokens)
2162         Выходит из ближайшего цикла или switch — break;
2163       Ветка ELeafWidth::B32
2163         Записывает в TypedRange значение ParseEnumRange<uint32>(Scratch, ResolveEnumSchema(Schemas, Enum.Get()), Names, NumType, RangeTokens)
2163         Выходит из ближайшего цикла или switch — break;
2164       Ветка ELeafWidth::B64
2164         Записывает в TypedRange значение ParseEnumRange<uint64>(Scratch, ResolveEnumSchema(Schemas, Enum.Get()), Names, NumType, RangeTokens)
2164         Выходит из ближайшего цикла или switch — break;
2166     Выходит из ближайшего цикла или switch — break;
2167   Ветка ELeafType::Unicode
2168     Вызывает checkf(!RangeTokens.HasMore(), TEXT("Should have been handled by PrintUnicodeRangeAsLeafValue/ParseUnicodeLeafValueAsRange"))
2169     Записывает в TypedRange значение ParseUnicodeLeafValueAsRange(NumType, Leaf, {})
2170     Выходит из ближайшего цикла или switch — break;
2173 Возвращает TypedRange
```

<a id="sym-305014"></a>

## PlainProps::FMemberParser::ParseStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2176 · function

```
FTypedRange PlainProps::FMemberParser::ParseStructs(const FMemberSchema & RangeSchema,FScopedTokenReader RangeTokens)
```

AST · строки 2176–2228

```
2178 Вызывает check(RangeSchema.NumInnerRanges == 1)
2179 Объявляет — ESizeType NumType = RangeSchema.Type.AsRange().MaxSize;
2180 Объявляет — const FStructType StructType = RangeSchema.InnerRangeType.AsStruct();
2181 Вызывает check(!StructType.IsSuper)
2182 Вызывает check(RangeSchema.InnerSchema || StructType.IsDynamic)
2184 Объявляет — TArray<FBuiltStruct*, TInlineAllocator64<64>> Structs;
2185 Объявляет — FOptionalDeclId Schema = ToOptionalDeclId(RangeSchema.InnerSchema);
2187 Если (StructType.IsDynamic)
2189   Вызывает check(!Schema)
2190   Цикл с условием — while (RangeTokens.HasMore())
2192     Объявляет — FToken Token = RangeTokens.GrabToken(EToken::BeginStruct);
2193     Объявляет — FDeclId DynamicSchema = ParseDynamicStructType();
2194     Вызывает checkf(!Schema || Schema == DynamicSchema, TEXT("Heterogeneous struct ranges have not been implemented yet"))
2195     Записывает в Schema значение DynamicSchema
2197     Объявляет — FBuiltStruct* Struct = ParseMembersInternal( DynamicStructType.AsStruct(), Schema.Get(), { RangeTokens.GetTokens(), Token });
2199     Вызывает Structs.Add(Struct)
2200     Записывает в Token значение RangeTokens.GrabToken(EToken::EndStruct)
2203 Иначе
2205   Вызывает check(Schema)
2206   Цикл с условием — while (RangeTokens.HasMore())
2208     Объявляет — FToken Token = RangeTokens.GrabToken(EToken::BeginStruct);
2209     Объявляет — FBuiltStruct* Struct = ParseMembersInternal(StructType, Schema.Get(), { RangeTokens.GetTokens(), Token });
2210     Вызывает Structs.Add(Struct)
2211     Записывает в Token значение RangeTokens.GrabToken(EToken::EndStruct)
2215 Объявляет — FMemberSchema BuildRangeSchema = Schema ? MakeStructRangeSchema(NumType, Schema.Get()) : MakeDynamicStructRangeSchema(NumType);
2219 Объявляет — FTypedRange TypedRange { BuildRangeSchema };
2220 Если (int64 Num = Structs.Num())
2222   Вызывает check(Schema)
2223   Записывает в TypedRange.Values значение FBuiltRange::Create(Scratch, Structs.Num(), sizeof(FBuiltStruct*))
2224   Вызывает FMemory::Memcpy(TypedRange.Values->Data, Structs.GetData(), Structs.NumBytes())
2227 Возвращает TypedRange
```

<a id="sym-305015"></a>

## PlainProps::FMemberParser::ParseRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2230 · function

```
FTypedRange PlainProps::FMemberParser::ParseRanges(const FMemberSchema & RangeSchema,FScopedTokenReader RangeTokens)
```

AST · строки 2230–2270

```
2232 Вызывает check(RangeSchema.NumInnerRanges > 1)
2233 Вызывает check(RangeSchema.NestedRangeTypes)
2235 Объявляет — const ESizeType NumType = RangeSchema.Type.AsRange().MaxSize;
2236 Объявляет — const bool IsDynamic = RangeSchema.GetInnermostType() == DynamicStructType;
2237 Объявляет — const FMemberSchema InnerRangeSchema { .Type = RangeSchema.NestedRangeTypes[0], .InnerRangeType = RangeSchema.NestedRangeTypes[1], .NumInnerRanges = IntCastChecked<uint16>(RangeSchema.NumInnerRanges - 1), .InnerSchema = RangeSchema.InnerSchema, .NestedRangeTypes = RangeSchema.NumInnerRanges > 2 ? RangeSchema.NestedRangeTypes + 1 : nullptr, };
2246 Объявляет — FMemberSchema BuiltInnerRangeSchema = InnerRangeSchema;
2248 Объявляет — TArray64<FBuiltRange*> Ranges;
2249 Цикл с условием — while (RangeTokens.HasMore())
2251   Объявляет — FTypedRange TypedRange = ParseRangeInternal(InnerRangeSchema);
2252   Вызывает Ranges.Add(TypedRange.Values)
2253   Если (IsDynamic)
2255     Вызывает checkf(!BuiltInnerRangeSchema.InnerSchema || BuiltInnerRangeSchema.InnerSchema.Get() == TypedRange.Schema.InnerSchema, TEXT("Heterogeneous struct ranges have not been implemented yet"))
2258     Записывает в BuiltInnerRangeSchema значение TypedRange.Schema
2262 Объявляет — FBuiltRange* Out = nullptr;
2263 Если (int64 Num = Ranges.Num())
2265   Записывает в Out значение FBuiltRange::Create(Scratch, Num, sizeof(FBuiltRange*))
2266   Вызывает FMemory::Memcpy(Out->Data, Ranges.GetData(), Ranges.NumBytes())
2269 Возвращает { MakeNestedRangeSchema(Scratch, NumType, BuiltInnerRangeSchema), Out }
```

<a id="sym-305016"></a>

## PlainProps::IsUnicodeString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2272 · function

```
bool PlainProps::IsUnicodeString(const FMemberSchema & MemberSchema)
```

AST · строки 2272–2277

```
2274 Возвращает MemberSchema.Type.IsRange() && MemberSchema.NumInnerRanges == 1 && MemberSchema.InnerRangeType.AsLeaf().Type == ELeafType::Unicode
```

<a id="sym-305017"></a>

## PlainProps::FMemberParser::ParseRangeInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2279 · function

```
FTypedRange PlainProps::FMemberParser::ParseRangeInternal(const FMemberSchema & RangeSchema)
```

AST · строки 2279–2308

```
2281 Объявляет — FTypedRange TypedRange{ };
2283 Объявляет — FToken Token = MemberTokens.GrabToken();
2285 Если (Token.Token == EToken::Leaf)
2287   Вызывает check(IsUnicodeString(RangeSchema))
2288   Объявляет — FUtf8StringView String = Token.Value();
2289   Объявляет — FRangeType RangeType = RangeSchema.Type.AsRange();
2290   Объявляет — FUnpackedLeafType Leaf = RangeSchema.InnerRangeType.AsLeaf();
2291   Возвращает ParseUnicodeLeafValueAsRange(RangeType.MaxSize, Leaf, String)
2294 Вызывает check(Token.Token == EToken::BeginRange)
2296 Объявляет — FScopedTokenReader RangeTokens(MemberTokens.GetTokens(), Token);
2297 Выбор ветви — switch (RangeSchema.InnerRangeType.GetKind())
2299   Ветка EMemberKind::Leaf
2299     Записывает в TypedRange значение ParseLeaves(RangeSchema, RangeTokens)
2299     Выходит из ближайшего цикла или switch — break;
2300   Ветка EMemberKind::Struct
2300     Записывает в TypedRange значение ParseStructs(RangeSchema, RangeTokens)
2300     Выходит из ближайшего цикла или switch — break;
2301   Ветка EMemberKind::Range
2301     Записывает в TypedRange значение ParseRanges(RangeSchema, RangeTokens)
2301     Выходит из ближайшего цикла или switch — break;
2303 Вызывает check(!RangeTokens.HasMore())
2305 Записывает в Token значение MemberTokens.GrabToken(EToken::EndRange)
2307 Возвращает TypedRange
```

<a id="sym-305018"></a>

## PlainProps::FMemberParser::ParseMembersInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2310 · function

```
FBuiltStruct * PlainProps::FMemberParser::ParseMembersInternal(FStructType StructType,FDeclId Id,FScopedTokenReader InnerTokens)
```

AST · строки 2310–2318

```
2315 Объявляет — const FParsedStructSchema& ParsedSchema = ResolveStructSchema(Schemas, Id);
2316 Объявляет — FMemberParser MemberParser(Scratch, ParsedSchema, InnerTokens, Names, Types, Schemas);
2317 Возвращает MemberParser.ParseMembers(Id)
```

<a id="sym-305019"></a>

## PlainProps::ParseString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2320 · function

```
FUtf8StringView PlainProps::ParseString(TArray<UTF8CHAR> & Out,FUtf8StringView String)
```

AST · строки 2320–2341

```
2322 Объявляет — FUtf8StringView Verbatim = FAsciiSet::FindPrefixWithout(String, BackslashSet);
2323 Если (Verbatim.Len() == String.Len())
2325   Возвращает String
2328 Вызывает Out.Reserve(String.Len())
2329 Цикл с условием — while (!String.IsEmpty())
2331   Вызывает Out.Append(MakeArrayView(Verbatim.GetData(), Verbatim.Len()))
2332   Вызывает String.RightChopInline(Verbatim.Len())
2333   Цикл с условием — while (TOptional<uint32> Codepoint = GrabEscapedCodepoint(String))
2335     Вызывает checkf(Codepoint.GetValue() <= 127, TEXT("Unexpected codepoint: %u"), Codepoint.GetValue())
2336     Вызывает Out.Add(static_cast<UTF8CHAR>(Codepoint.GetValue()))
2338   Записывает в Verbatim значение FAsciiSet::FindPrefixWithout(String, BackslashSet)
2340 Возвращает { Out.GetData(), Out.Num() }
```

<a id="sym-305020"></a>

## PlainProps::FMemberParser::ParseUnicodeLeafValueAsRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2343 · function

```
FTypedRange PlainProps::FMemberParser::ParseUnicodeLeafValueAsRange(ESizeType NumType,FUnpackedLeafType Leaf,FUtf8StringView String)
```

AST · строки 2343–2376

```
2348 Объявляет — TArray<UTF8CHAR> Buffer;
2349 Объявляет — FUtf8StringView Parsed = ParseString(Buffer, String);
2350 Если (Leaf.Width == ELeafWidth::B8)
2352   Объявляет — const char8_t* Src = reinterpret_cast<const char8_t*>(Parsed.GetData());
2353   Возвращает BuildLeafRange(Scratch, NumType, MakeArrayView(Src, Parsed.Len()))
2355 Иначе
2355   Если (Leaf.Width == ELeafWidth::B16)
2357     Объявляет — const int32 DstLen = FPlatformString::ConvertedLength<UTF16CHAR>(Parsed.GetData(), Parsed.Len());
2358     Объявляет — TArray<UTF16CHAR, TInlineAllocator<1024>> Buf;
2359     Вызывает Buf.Reserve(DstLen)
2360     Объявляет — UTF16CHAR* Dst = Buf.GetData();
2361     Объявляет — const UTF16CHAR* DstEnd = FPlatformString::Convert(Dst, DstLen, Parsed.GetData(), Parsed.Len());
2362     Вызывает check(DstEnd)
2363     Вызывает check(DstEnd - Dst == DstLen)
2364     Возвращает BuildLeafRange(Scratch, NumType, MakeArrayView(reinterpret_cast<const char16_t*>(Dst), DstLen))
2366   Иначе
2368     Вызывает check(Leaf.Width == ELeafWidth::B32)
2373     Вызывает checkf(false, TEXT("StringCast<UTF32CHAR>/ToUtf32() not implemented"))
2374     Возвращает FTypedRange{ }
```

<a id="sym-305021"></a>

## PlainProps::FBatchParser::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2380 · function

```
void PlainProps::FBatchParser::Parse(TArray64<uint8> & Out)
```

AST · строки 2380–2386

```
2382 Объявляет — DbgVis::FIdScope _(Names, "Utf8View");
2383 Вызывает Tokenize()
2384 Вызывает ParseAll()
2385 Вызывает Write(Out)
```

<a id="sym-305022"></a>

## PlainProps::FBatchParser::Tokenize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2388 · function

```
void PlainProps::FBatchParser::Tokenize()
```

AST · строки 2388–2425

```
2390 Цикл с условием — while (Tokenizer.HasMore())
2392   Объявляет — TOptional<FToken> Token = Tokenizer.GrabToken();
2393   Если (!Token)
2395     Вызывает checkf(false, TEXT("%s"), *Print(Tokenizer.GetLastError()))
2396     Переходит к следующей итерации — continue;
2399   Если (Token->Depth == 1 && Token->Token == EToken::BeginStruct)
2401     Если (Token->Value() == GLiterals.Structs)
2403       Записывает в StructsIdx значение Tokens.Num()
2405     Иначе
2405       Если (Token->Value() == GLiterals.Enums)
2407         Записывает в EnumsIdx значение Tokens.Num()
2411   Иначе
2411     Если (Token->Depth == 1 && Token->Token == EToken::BeginRange)
2413       Если (Token->Value() == GLiterals.Objects)
2415         Записывает в ObjectsIdx значение Tokens.Num()
2419   Вызывает Tokens.Add(*Token)
2422 Вызывает checkf(EnumsIdx >= 0, TEXT("No '%.*hs' section found"), GLiterals.Structs.Len(), GLiterals.Structs.GetData())
2423 Вызывает checkf(StructsIdx >= 0, TEXT("No '%.*hs' section found"), GLiterals.Enums.Len(), GLiterals.Enums.GetData())
2424 Вызывает checkf(ObjectsIdx >= 0, TEXT("No '%.*hs' section found"), GLiterals.Objects.Len(), GLiterals.Objects.GetData())
```

<a id="sym-305023"></a>

## PlainProps::FBatchParser::ParseAll

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2427 · function

```
void PlainProps::FBatchParser::ParseAll()
```

AST · строки 2427–2433

```
2429 Объявляет — TConstArrayView64<FToken> TokensView(Tokens);
2430 Вызывает ParseEnumSchemas(TokensView.RightChop(EnumsIdx))
2431 Вызывает ParseStructSchemas(TokensView.RightChop(StructsIdx))
2432 Вызывает ParseObjects(TokensView.RightChop(ObjectsIdx))
```

<a id="sym-305024"></a>

## PlainProps::FBatchParser::ParseStructSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2435 · function

```
void PlainProps::FBatchParser::ParseStructSchemas(TConstArrayView64<FToken> TokensView)
```

AST · строки 2435–2450

```
2437 Объявляет — FTokenReader TokenIt(TokensView);
2438 Вызывает verify(TokenIt.GrabToken().Value() == GLiterals.Structs)
2440 Объявляет — FStructSchemaParser Parser(TokenIt, Names, Types.Structs, Schemas);
2441 Цикл с условием — while (Parser.HasMore())
2443   Объявляет — FParsedStructSchema ParsedStructSchema;
2444   Если (Parser.ParseStructSchema(ParsedStructSchema))
2446     Вызывает Schemas.Structs.SetNum(Types.Structs.Num())
2447     Записывает в Schemas.Structs[ParsedStructSchema.Id.Idx] значение MoveTemp(ParsedStructSchema)
```

<a id="sym-305025"></a>

## PlainProps::FBatchParser::ParseEnumSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2452 · function

```
void PlainProps::FBatchParser::ParseEnumSchemas(TConstArrayView64<FToken> TokensView)
```

AST · строки 2452–2467

```
2454 Объявляет — FTokenReader TokenIt(TokensView);
2455 Вызывает verify(TokenIt.GrabToken().Value() == GLiterals.Enums)
2457 Объявляет — FEnumSchemaParser Parser(TokenIt, Names, Types.Enums);
2458 Цикл с условием — while (Parser.HasMore())
2460   Объявляет — FParsedEnumSchema ParsedEnumSchema;
2461   Если (Parser.ParseEnumSchema(ParsedEnumSchema))
2463     Вызывает check(ParsedEnumSchema.Id.Idx == Schemas.Enums.Num())
2464     Вызывает Schemas.Enums.Emplace(MoveTemp(ParsedEnumSchema))
```

<a id="sym-305026"></a>

## PlainProps::FBatchParser::ParseObjects

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2469 · function

```
void PlainProps::FBatchParser::ParseObjects(TConstArrayView64<FToken> TokensView)
```

AST · строки 2469–2519

```
2471 Объявляет — FTokenReader TokenIt(TokensView);
2472 Вызывает verify(TokenIt.GrabToken().Value() == GLiterals.Objects)
2474 Объявляет — FScopedTokenReader ScopedReader(TokenIt);
2475 Цикл с условием — while (ScopedReader.HasMore())
2484   Объявляет — FToken Token;
2485   Если (!GrabToNextBeginStruct(Token, ScopedReader))
2487     Выходит из ближайшего цикла или switch — break;
2490   Объявляет — FScopedTokenReader StructReader(TokenIt);
2491   Если (!GrabToNextBeginStruct(Token, StructReader))
2493     Выходит из ближайшего цикла или switch — break;
2496   Объявляет — TOptional<FTypeTokens> TypeTokens = TokenizeType(Token.Value());
2497   Если (!TypeTokens)
2499     Вызывает checkf(false, TEXT("Invalid object struct schema '%s'"), *Print(Token))
2500     Переходит к следующей итерации — continue;
2503   Объявляет — const FType Type = MakeType(TypeTokens.GetValue(), Names);
2504   Объявляет — const FOptionalDeclId StructId = Names.GetStructId(Type);
2506   Вызывает checkf(StructId, TEXT("Object struct schema '%s' not found"), *Print(Token))
2507   Объявляет — const FParsedStructSchema& ParsedSchema = ResolveStructSchema(Schemas, StructId.Get());
2510   Объявляет — FScopedTokenReader MemberTokens(TokenIt, Token);
2511   Объявляет — FMemberParser MemberParser(Scratch, ParsedSchema, MemberTokens, Names, Types, Schemas);
2512   Объявляет — FBuiltStruct* BuiltStruct = MemberParser.ParseMembers(StructId.Get());
2513   Вызывает check(!MemberTokens.HasMore())
2514   Вызывает Objects.Emplace(StructId.Get(), BuiltStruct)
2517   Записывает в Token значение TokenIt.GrabToken(EToken::EndStruct)
```

<a id="sym-305027"></a>

## PlainProps::FParseDeclarations::Lower

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2521 · function

```
FDeclId PlainProps::FParseDeclarations::Lower(FBindId Id) const
```

AST · строки 2521–2525

```
2523 Вызывает checkf(false, TEXT("All struct ids should be declared, nothing is bound with different names for text"))
2524 Возвращает LowerCast(Id)
```

<a id="sym-305028"></a>

## PlainProps::FParseDeclarations::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2527 · function

```
const FStructDeclaration * PlainProps::FParseDeclarations::Find(FStructId Id) const
```

AST · строки 2527–2534

```
2529 Если (Id.Idx < (uint32)Structs.Num())
2531   Возвращает Structs[Id.Idx]
2533 Возвращает nullptr
```

<a id="sym-305029"></a>

## PlainProps::FBatchParser::Write

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2536 · function

```
void PlainProps::FBatchParser::Write(TArray64<uint8> & Out)
```

AST · строки 2536–2565

```
2538 Объявляет — FSchemasBuilder SchemaBuilders(Names, Types, Scratch, ESchemaFormat::StableNames);
2539 Перебор — for (const TPair<FStructId, FBuiltStruct*>& Object : Objects)
2541   Вызывает SchemaBuilders.NoteStructAndMembers(Object.Key, *Object.Value)
2543 Объявляет — FBuiltSchemas BuiltSchemas = SchemaBuilders.Build();
2545 Объявляет — FWriter Writer(Names, Types, BuiltSchemas, ESchemaFormat::StableNames);
2546 Объявляет — TArray64<uint8> Tmp;
2549 Вызывает Writer.WriteSchemas(Tmp)
2550 Вызывает WriteInt(Out, IntCastChecked<uint32>(Tmp.Num()))
2551 Вызывает WriteArray(Out, Tmp)
2552 Вызывает Tmp.Reset()
2555 Перебор — for (const TPair<FStructId, FBuiltStruct*>& Object : Objects)
2557   Вызывает WriteInt(Tmp, Writer.GetWriteId(Object.Key).Get().Idx)
2558   Вызывает Writer.WriteMembers(Tmp, Object.Key, *Object.Value)
2559   Вызывает WriteSkippableSlice(Out, Tmp)
2560   Вызывает Tmp.Reset()
2564 Вызывает WriteSkippableSlice(Out, TConstArrayView64<uint8>())
```

<a id="sym-305030"></a>

## PlainProps::ParseJsonBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2569 · function

```
void PlainProps::ParseJsonBatch(TArray64<uint8> & OutBinary,FUtf8StringView Json)
```

AST · строки 2569–2575

```
2571 Объявляет — FScratchAllocator Scratch;
2572 Объявляет — FJsonTokenizer JsonScanner(Json);
2573 Объявляет — FBatchParser BatchParser(JsonScanner, Scratch);
2574 Вызывает BatchParser.Parse(OutBinary)
```

<a id="sym-305031"></a>

## PlainProps::ParseYamlBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 2577 · function

```
void PlainProps::ParseYamlBatch(TArray64<uint8> & OutBinary,FUtf8StringView Yaml)
```

AST · строки 2577–2583

```
2579 Объявляет — FScratchAllocator Scratch;
2580 Объявляет — FYamlTokenizer YamlScanner(Yaml);
2581 Объявляет — FBatchParser BatchParser(YamlScanner, Scratch);
2582 Вызывает BatchParser.Parse(OutBinary)
```

<a id="sym-305032"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 26 · function

```
FAnsiStringView PlainProps::ToString(ESizeType Width)
```

AST · строки 26–29

```
28 Возвращает GLiterals.Ranges[(uint8)Width]
```

<a id="sym-305033"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 31 · function

```
FAnsiStringView PlainProps::ToString(FRangeType Range)
```

AST · строки 31–34

```
33 Возвращает GLiterals.RangeTypes[(uint8)Range.MaxSize]
```

<a id="sym-305034"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 36 · function

```
FAnsiStringView PlainProps::ToString(EMemberKind Kind)
```

AST · строки 36–39

```
38 Возвращает GLiterals.Kinds[(uint8)Kind]
```

<a id="sym-305035"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 41 · function

```
FAnsiStringView PlainProps::ToString(FUnpackedLeafType Leaf)
```

AST · строки 41–44

```
43 Возвращает GLiterals.Leaves[(uint8)Leaf.Type][(uint8)Leaf.Width]
```

<a id="sym-305036"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 46 · function

```
FAnsiStringView PlainProps::ToString(ELeafWidth Width)
```

AST · строки 46–49

```
48 Возвращает GLiterals.Widths[(uint8)Width]
```

<a id="sym-305037"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 51 · function

```
FAnsiStringView PlainProps::ToString(FStructType Struct)
```

AST · строки 51–66

```
53 Если (Struct.IsSuper && Struct.IsDynamic)
55   Возвращает "DynamicSuperStruct"
57 Иначе
57   Если (Struct.IsSuper)
59     Возвращает "SuperStruct"
61   Иначе
61     Если (Struct.IsDynamic)
63       Возвращает "DynamicStruct"
65 Возвращает "Struct"
```

<a id="sym-305038"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 68 · function

```
FAnsiStringView PlainProps::ToString(FMemberType Type)
```

AST · строки 68–78

```
70 Выбор ветви — switch (Type.GetKind())
72   Ветка EMemberKind::Leaf
72     Возвращает ToString(Type.AsLeaf())
73   Ветка EMemberKind::Struct
73     Возвращает ToString(Type.AsStruct())
74   Ветка EMemberKind::Range
74     Возвращает ToString(Type.AsRange())
76 Вызывает unimplemented()
77 Возвращает "Unknown"
```

<a id="sym-305039"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 80 · function

```
FAnsiStringView PlainProps::ToString(ESchemaFormat Format)
```

AST · строки 80–88

```
82 Выбор ветви — switch (Format)
84   Ветка ESchemaFormat::InMemoryNames
84     Возвращает "InMemoryNames"
85   Ветка ESchemaFormat::StableNames
85     Возвращает "StableNames"
87 Возвращает "Unknown"
```

<a id="sym-305040"></a>

## PlainProps::FIdIndexerBase::InitParameterNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 92 · function

```
void PlainProps::FIdIndexerBase::InitParameterNames()
```

AST · строки 92–106

```
94 Цикл — for (uint32 T = 0; T < 8; ++T)
96   Цикл — for (uint32 W = 0; W < 4; ++W)
98     Записывает в Leaves[T][W] значение InitParameterName(GLiterals.Leaves[T][W])
102 Цикл — for (uint32 S = 0; S < 9; ++S)
104   Записывает в Ranges[S] значение InitParameterName(GLiterals.Ranges[S])
```

<a id="sym-305041"></a>

## PlainProps::EscapeChar

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 115 · function

```
void PlainProps::EscapeChar(FUtf8Builder & Out,UTF8CHAR Char)
```

AST · строки 115–130

```
117 Выбор ветви — switch (Char)
119   Ветка '\"'
119     Вызывает Out.Append("\\\"")
119     Выходит из ближайшего цикла или switch — break;
120   Ветка '\\'
120     Вызывает Out.Append("\\\\")
120     Выходит из ближайшего цикла или switch — break;
121   Ветка '\b'
121     Вызывает Out.Append("\\b")
121     Выходит из ближайшего цикла или switch — break;
122   Ветка '\f'
122     Вызывает Out.Append("\\f")
122     Выходит из ближайшего цикла или switch — break;
123   Ветка '\n'
123     Вызывает Out.Append("\\n")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка '\r'
124     Вызывает Out.Append("\\r")
124     Выходит из ближайшего цикла или switch — break;
125   Ветка '\t'
125     Вызывает Out.Append("\\t")
125     Выходит из ближайшего цикла или switch — break;
126   Ветка default
127     Вызывает Out.Appendf(UTF8TEXT("\\u%04x"), uint32(Char))
128     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305042"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 133 · function

```
void PlainProps::Print(FUtf8Builder & Out,T Value)
```

AST · строки 133–136

```
135 Вызывает Out.Append(ToString(Value))
```

<a id="sym-305043"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 139 · function

```
requires (std::is_integral_v<T>)void PlainProps::Print(FUtf8Builder & Out,T Value)
```

AST · строки 139–146

```
141 Объявляет — constexpr size_t Size = std::numeric_limits<T>::digits10 + 3;
142 Объявляет — char Buf[Size];
143 Объявляет — std::to_chars_result Result = std::to_chars(Buf, Buf + Size, Value);
144 Вызывает check(Result.ec == std::errc())
145 Вызывает Out.Append(Buf, Result.ptr - Buf)
```

<a id="sym-305044"></a>

## PlainProps::FPrintFormatHex::FPrintFormatHex

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 151 · function

```
PlainProps::FPrintFormatHex::FPrintFormatHex(T InValue)
```

AST · строки 151–151

```
151 Инициализирует — : Value(InValue)
151 Пустое тело функции.
```

<a id="sym-305045"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 156 · function

```
void PlainProps::Print(FUtf8Builder & Out,FPrintFormatHex<T> Hex)
```

AST · строки 156–163

```
158 Объявляет — constexpr size_t Size = sizeof(T) * 2;
159 Объявляет — char Buf[Size];
160 Объявляет — std::to_chars_result Result = std::to_chars(Buf, Buf + Size, Hex.Value, 16);
161 Вызывает check(Result.ec == std::errc())
162 Вызывает Out.Append(Buf, Result.ptr - Buf)
```

<a id="sym-305046"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 166 · function

```
requires (std::is_floating_point_v<T>)void PlainProps::Print(FUtf8Builder & Out,T Value)
```

AST · строки 166–173

```
168 Объявляет — constexpr size_t Size = 32;
169 Объявляет — char Buf[Size];
170 Объявляет — std::to_chars_result Result = std::to_chars(Buf, Buf + Size, Value, std::chars_format::general);
171 Вызывает check(Result.ec == std::errc())
172 Вызывает Out.Append(Buf, Result.ptr - Buf)
```

<a id="sym-305047"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 176 · function

```
void PlainProps::Print(FUtf8Builder & Out,bool Value)
```

Передаёт управление Out.Append с аргументами Value ? GLiterals.True : GLiterals.False. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Out.Append(Value ? GLiterals.True : GLiterals.False)
```

<a id="sym-305048"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 182 · function

```
void PlainProps::Print(FUtf8Builder & Out,char8_t Value)
```

AST · строки 182–193

```
184 Объявляет — UTF8CHAR Char = static_cast<UTF8CHAR>(Value);
185 Если (EscapeSet.Contains(Char))
187   Вызывает EscapeChar(Out, Char)
189 Иначе
191   Вызывает Out.AppendChar(Char)
```

<a id="sym-305049"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 196 · function

```
void PlainProps::Print(FUtf8Builder & Out,char16_t Value)
```

AST · строки 196–206

```
198 Если (Value <= 127)
200   Вызывает Print(Out, static_cast<char8_t>(Value))
202 Иначе
204   Вызывает Out.Append(FUtf8StringView(StringCast<UTF8CHAR>(reinterpret_cast<UTF16CHAR*>(&Value), 1)))
```

<a id="sym-305050"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 209 · function

```
void PlainProps::Print(FUtf8Builder & Out,char32_t Value)
```

AST · строки 209–219

```
211 Если (Value <= 127)
213   Вызывает Print(Out, static_cast<char8_t>(Value))
215 Иначе
217   Вызывает Out.Append(FUtf8StringView(StringCast<UTF8CHAR>(reinterpret_cast<UTF32CHAR*>(&Value), 1)))
```

<a id="sym-305051"></a>

## PlainProps::PrintQuotedString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 221 · function

```
void PlainProps::PrintQuotedString(FUtf8Builder & Out,FUtf8StringView Value,UTF8CHAR VerbatimQuote='\'')
```

AST · строки 221–244

```
223 Объявляет — FUtf8StringView Verbatim = FAsciiSet::FindPrefixWithout(Value, EscapeSet | "'");
224 Если (Verbatim.Len() == Value.Len())
226   Операция — Out << VerbatimQuote << Value << VerbatimQuote
227   Завершает вызов без значения
230 Операция — Out << '\"'
231 Цикл с условием — while (!Value.IsEmpty())
233   Операция — Out << Verbatim
234   Вызывает Value.RightChopInline(Verbatim.Len())
235   Объявляет — FUtf8StringView Escape = FAsciiSet::FindPrefixWith(Value, EscapeSet);
236   Перебор — for (UTF8CHAR Char : Escape)
238     Вызывает EscapeChar(Out, Char)
240   Вызывает Value.RightChopInline(Escape.Len())
241   Записывает в Verbatim значение FAsciiSet::FindPrefixWithout(Value, EscapeSet)
243 Операция — Out << '\"'
```

<a id="sym-305052"></a>

## PlainProps::PrintRangeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 249 · function

```
void PlainProps::PrintRangeType(FUtf8Builder & Out,FRangeType Type)
```

AST · строки 249–254

```
251 Вызывает Out.AppendChar('(')
252 Вызывает Out.Append(ToString(Type.MaxSize))
253 Вызывает Out.AppendChar(')')
```

<a id="sym-305053"></a>

## PlainProps::PrintStructFlags

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 256 · function

```
void PlainProps::PrintStructFlags(FUtf8Builder & Out,FStructType StructType)
```

AST · строки 256–262

```
258 Если (StructType.IsDynamic)
260   Вызывает Out.Append(GLiterals.Dynamic)
```

<a id="sym-305054"></a>

## PlainProps::PrintSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 264 · function

```
void PlainProps::PrintSchema(FUtf8Builder & Out,const FBatchIds & Ids,FStructType StructType,FStructSchemaId Id)
```

AST · строки 264–268

```
266 Вызывает PrintStructFlags(Out, StructType)
267 Вызывает Ids.AppendString(Out, Id)
```

<a id="sym-305055"></a>

## PlainProps::PrintSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 271 · function

```
void PlainProps::PrintSchema(FUtf8Builder & Out,const IdsType & Ids,FStructType StructType,OptionalStructId Id)
```

AST · строки 271–278

```
273 Вызывает PrintStructFlags(Out, StructType)
274 Если (Id)
276   Вызывает Ids.AppendString(Out, Id.Get())
```

<a id="sym-305056"></a>

## PlainProps::PrintSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 281 · function

```
void PlainProps::PrintSchema(FUtf8Builder & Out,const IdsType & Ids,FUnpackedLeafType Leaf,OptionalEnumId Id)
```

AST · строки 281–291

```
283 Если (Id)
285   Вызывает Ids.AppendString(Out, Id.Get())
287 Иначе
289   Вызывает Out.Append(ToString(Leaf))
```

<a id="sym-305057"></a>

## PlainProps::PrintInnermostSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 294 · function

```
void PlainProps::PrintInnermostSchema(FUtf8Builder & Out,const IdsType & Ids,FMemberType InnermostType,OptionalId InnerSchema)
```

AST · строки 294–304

```
296 Если (InnermostType.IsStruct())
298   Вызывает PrintSchema(Out, Ids, InnermostType.AsStruct(), ToOptionalStruct(InnerSchema))
300 Иначе
302   Вызывает PrintSchema(Out, Ids, InnermostType.AsLeaf(), ToOptionalEnum(InnerSchema))
```

<a id="sym-305058"></a>

## PlainProps::PrintSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 306 · function

```
void PlainProps::PrintSchema(FUtf8Builder & Out,const FBatchIds & Ids,FRangeType Type,FRangeSchema Schema)
```

AST · строки 306–316

```
308 Вызывает PrintInnermostSchema(Out, Ids, GetInnermostType(Schema), Schema.InnermostSchema)
310 Вызывает PrintRangeType(Out, Type)
311 Объявляет — FMemberType Inner = Schema.ItemType;
312 Цикл — for (const FMemberType* It = Schema.NestedItemTypes; Inner.IsRange(); Inner = *It++)
314   Вызывает PrintRangeType(Out, Inner.AsRange())
```

<a id="sym-305059"></a>

## PlainProps::PrintMemberSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 318 · function

```
void PlainProps::PrintMemberSchema(FUtf8Builder & Out,const FIds & Ids,FMemberSchema Member)
```

AST · строки 318–331

```
320 Вызывает PrintInnermostSchema(Out, Ids, Member.GetInnermostType(), Member.InnerSchema)
322 Если (Member.Type.IsRange())
324   Вызывает PrintRangeType(Out, Member.Type.AsRange())
325   Вызывает check(!Member.GetInnerRangeTypes().Last().IsRange())
326   Перебор — for (FMemberType Inner : Member.GetInnerRangeTypes().LeftChop(1))
328     Вызывает PrintRangeType(Out, Inner.AsRange())
```

<a id="sym-305060"></a>

## PlainProps::GetEnumConstantId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 335 · function

```
FNameId PlainProps::GetEnumConstantId(const FEnumSchema & Schema,T Value)
```

AST · строки 335–366

```
337 Операция — using ValueType = decltype(Value);
339 Объявляет — TConstArrayView<FNameId> Names = MakeConstArrayView(Schema.Footer, Schema.Num);
341 Если (Schema.ExplicitConstants)
343   Перебор — for (uint32 Idx = 0; ValueType Constant : GetConstants<ValueType>(Schema))
345     Если (Constant == Value)
347       Возвращает Names[Idx]
349     Операция — ++Idx
352 Иначе
354   Если (bFlagIndexing)
356     Записывает в Value значение 63 - FMath::CountLeadingZeros64(uint64(Value))
359   Если (Value < ValueType(Names.Num()))
361     Возвращает Names[Value]
365 Возвращает {}
```

<a id="sym-305061"></a>

## PlainProps::PrintEnumValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 369 · function

```
void PlainProps::PrintEnumValue(FUtf8StringBuilderBase & Buffer,T Value,const FEnumSchema & Schema,const FBatchIds & Ids)
```

AST · строки 369–409

```
375 Если (Schema.FlagMode == 0)
377   Объявляет — FNameId ConstantId = GetEnumConstantId<T, false>(Schema, Value);
378   Вызывает checkf(ConstantId != FNameId(), TEXT("Unknown enum constant value '%lld'"), int64(Value))
379   Вызывает Ids.AppendString(Buffer, ConstantId)
380   Завершает вызов без значения
383 Если (Value == 0)
385   Если (FNameId ConstantId = GetEnumConstantId<T, true>(Schema, Value); ConstantId != FNameId())
387     Вызывает Ids.AppendString(Buffer, ConstantId)
389   Иначе
391     Операция — Buffer << GLiterals.UnsetFlagEnum
393   Завершает вызов без значения
396 Операция — using ValueType = decltype(Value);
397 Объявляет — FUtf8StringView Separator;
398 Тело цикла — do
400   Объявляет — ValueType Flag = Value & (~Value + 1);
401   Обновляет Value операцией ^= с Flag
402   Объявляет — FNameId ConstantId = GetEnumConstantId<T, true>(Schema, Flag);
403   Вызывает checkf(ConstantId != FNameId(), TEXT("Unknown enum flag value '%llx'"), uint64(Flag))
404   Операция — Buffer << Separator
405   Вызывает Ids.AppendString(Buffer, ConstantId)
406   Записывает в Separator значение " | "
398 Условие продолжения — (Value != 0)
```

<a id="sym-305062"></a>

## PlainProps::IMarkupBuilder::PushDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 418 · prototype

```
void PlainProps::IMarkupBuilder::PushDocument()
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305063"></a>

## PlainProps::IMarkupBuilder::PopDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 419 · prototype

```
void PlainProps::IMarkupBuilder::PopDocument()
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305064"></a>

## PlainProps::IMarkupBuilder::PushStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 421 · prototype

```
void PlainProps::IMarkupBuilder::PushStruct()
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305065"></a>

## PlainProps::IMarkupBuilder::PopStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 422 · prototype

```
void PlainProps::IMarkupBuilder::PopStruct()
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305066"></a>

## PlainProps::IMarkupBuilder::WriteId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 423 · prototype

```
void PlainProps::IMarkupBuilder::WriteId(FUtf8StringView Id)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305067"></a>

## PlainProps::IMarkupBuilder::WriteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 424 · prototype

```
void PlainProps::IMarkupBuilder::WriteValue(FUtf8StringView Value,bool bEscape=false)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305068"></a>

## PlainProps::IMarkupBuilder::PushRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 426 · prototype

```
void PlainProps::IMarkupBuilder::PushRange()
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305069"></a>

## PlainProps::IMarkupBuilder::PopRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 427 · prototype

```
void PlainProps::IMarkupBuilder::PopRange()
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305070"></a>

## PlainProps::IMarkupBuilder::WriteItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 428 · prototype

```
void PlainProps::IMarkupBuilder::WriteItem(FUtf8StringView Value)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305071"></a>

## PlainProps::IMarkupBuilder::WriteComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 430 · prototype

```
void PlainProps::IMarkupBuilder::WriteComment(FUtf8StringView Comment)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305072"></a>

## PlainProps::FMarkupBuilder::~FMarkupBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 441 · prototype

```
PlainProps::FMarkupBuilder::~FMarkupBuilder()
```

Явное объявление · строки 441–441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-305073"></a>

## PlainProps::FMarkupBuilder::BeginDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 442 · function

```
void PlainProps::FMarkupBuilder::BeginDocument()
```

Передаёт управление PushDocument без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 442–442

```
442 Вызывает PushDocument()
```

<a id="sym-305074"></a>

## PlainProps::FMarkupBuilder::EndDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 443 · function

```
void PlainProps::FMarkupBuilder::EndDocument()
```

Передаёт управление PopDocument без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 443–443

```
443 Вызывает PopDocument()
```

<a id="sym-305075"></a>

## PlainProps::FMarkupBuilder::BeginStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 444 · function

```
void PlainProps::FMarkupBuilder::BeginStruct()
```

Передаёт управление PushStruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 444–444

```
444 Вызывает PushStruct()
```

<a id="sym-305076"></a>

## PlainProps::FMarkupBuilder::BeginStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 445 · function

```
void PlainProps::FMarkupBuilder::BeginStruct(FUtf8StringView Id)
```

AST · строки 445–445

```
445 Вызывает WriteId(Id)
445 Вызывает BeginStruct()
```

<a id="sym-305077"></a>

## PlainProps::FMarkupBuilder::EndStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 446 · function

```
void PlainProps::FMarkupBuilder::EndStruct()
```

Передаёт управление PopStruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 446–446

```
446 Вызывает PopStruct()
```

<a id="sym-305078"></a>

## PlainProps::FMarkupBuilder::BeginRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 447 · function

```
void PlainProps::FMarkupBuilder::BeginRange()
```

Передаёт управление PushRange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает PushRange()
```

<a id="sym-305079"></a>

## PlainProps::FMarkupBuilder::BeginRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 448 · function

```
void PlainProps::FMarkupBuilder::BeginRange(FUtf8StringView Id)
```

AST · строки 448–448

```
448 Вызывает WriteId(Id)
448 Вызывает BeginRange()
```

<a id="sym-305080"></a>

## PlainProps::FMarkupBuilder::EndRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 449 · function

```
void PlainProps::FMarkupBuilder::EndRange()
```

Передаёт управление PopRange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 449–449

```
449 Вызывает PopRange()
```

<a id="sym-305081"></a>

## PlainProps::FMarkupBuilder::AddComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 450 · function

```
void PlainProps::FMarkupBuilder::AddComment(FUtf8StringView Str)
```

Передаёт управление WriteComment с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 450–450

```
450 Вызывает WriteComment(Str)
```

<a id="sym-305082"></a>

## PlainProps::FMarkupBuilder::AddId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 453 · function

```
void PlainProps::FMarkupBuilder::AddId(FUtf8StringView Id)
```

Передаёт управление WriteId с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 453–453

```
453 Вызывает WriteId(Id)
```

<a id="sym-305083"></a>

## PlainProps::FMarkupBuilder::AddValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 454 · prototype

```
void PlainProps::FMarkupBuilder::AddValue(T Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305090)

<a id="sym-305084"></a>

## PlainProps::FMarkupBuilder::AddValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 455 · prototype

```
void PlainProps::FMarkupBuilder::AddValue(FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305091)

<a id="sym-305085"></a>

## PlainProps::FMarkupBuilder::AddValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 456 · prototype

```
void PlainProps::FMarkupBuilder::AddValue(const auto *)
```

Явное объявление · строки 456–456

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-305086"></a>

## PlainProps::FMarkupBuilder::AddItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 459 · prototype

```
void PlainProps::FMarkupBuilder::AddItem(T Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305092)

Комментарий исходника

```
range items
```

<a id="sym-305087"></a>

## PlainProps::FMarkupBuilder::AddItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 460 · prototype

```
void PlainProps::FMarkupBuilder::AddItem(FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305093)

Комментарий исходника

```
range items
```

<a id="sym-305088"></a>

## PlainProps::FMarkupBuilder::AddItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 461 · prototype

```
void PlainProps::FMarkupBuilder::AddItem(const auto *)
```

Явное объявление · строки 461–461

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-305089"></a>

## PlainProps::FMarkupBuilder::AddLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 465 · function

```
void PlainProps::FMarkupBuilder::AddLeaf(FUtf8StringView Id,T Value)
```

AST · строки 465–469

```
467 Вызывает WriteId(Id)
468 Вызывает AddValue(Value)
```

<a id="sym-305090"></a>

## PlainProps::FMarkupBuilder::AddValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 473 · function

```
void PlainProps::FMarkupBuilder::AddValue(T Value)
```

AST · строки 473–478

```
475 Объявляет — TUtf8StringBuilder<256> Buffer;
476 Вызывает Print(Buffer, Value)
477 Вызывает WriteValue(Buffer)
```

<a id="sym-305091"></a>

## PlainProps::FMarkupBuilder::AddValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 480 · function

```
void PlainProps::FMarkupBuilder::AddValue(FUtf8StringView Value)
```

Передаёт управление WriteValue с аргументами Value, true. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает WriteValue(Value, true)
```

<a id="sym-305092"></a>

## PlainProps::FMarkupBuilder::AddItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 486 · function

```
void PlainProps::FMarkupBuilder::AddItem(T Value)
```

AST · строки 486–491

```
488 Объявляет — TUtf8StringBuilder<256> Buffer;
489 Вызывает Print(Buffer, Value)
490 Вызывает WriteItem(Buffer)
```

<a id="sym-305093"></a>

## PlainProps::FMarkupBuilder::AddItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 493 · function

```
void PlainProps::FMarkupBuilder::AddItem(FUtf8StringView Value)
```

Передаёт управление WriteItem с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает WriteItem(Value)
```

<a id="sym-305094"></a>

## PlainProps::FMemberSchemaView::GetInnermostType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 509 · function

```
FMemberType PlainProps::FMemberSchemaView::GetInnermostType() const
```

AST · строки 509–512

```
511 Возвращает InnerRangeTypes.Num() > 0 ? InnerRangeTypes.Last() : Type
```

<a id="sym-305095"></a>

## PlainProps::FMemberSchemaView::AsRangeSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 514 · function

```
FRangeSchema PlainProps::FMemberSchemaView::AsRangeSchema() const
```

AST · строки 514–518

```
516 Вызывает check(Type.IsRange())
517 Возвращает { InnerRangeTypes[0], Batch, InnerSchema, InnerRangeTypes.Num() > 1 ? &InnerRangeTypes[1] : nullptr }
```

<a id="sym-305096"></a>

## PlainProps::FStructSchemaReader::FStructSchemaReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 526 · prototype

```
PlainProps::FStructSchemaReader::FStructSchemaReader(const FStructSchema & Schema,FSchemaBatchId InBatch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305176)

<a id="sym-305097"></a>

## PlainProps::FStructSchemaReader::GetStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 528 · function

```
FType PlainProps::FStructSchemaReader::GetStruct() const
```

AST · строки 528–528

```
528 Возвращает Struct
```

<a id="sym-305098"></a>

## PlainProps::FStructSchemaReader::IsDense

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 529 · function

```
bool PlainProps::FStructSchemaReader::IsDense() const
```

AST · строки 529–529

```
529 Возвращает bIsDense
```

<a id="sym-305099"></a>

## PlainProps::FStructSchemaReader::HasSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 530 · function

```
bool PlainProps::FStructSchemaReader::HasSuper() const
```

AST · строки 530–530

```
530 Возвращает bHasSuper
```

<a id="sym-305100"></a>

## PlainProps::FStructSchemaReader::GetVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 531 · function

```
uint16 PlainProps::FStructSchemaReader::GetVersion() const
```

AST · строки 531–531

```
531 Возвращает Version
```

<a id="sym-305101"></a>

## PlainProps::FStructSchemaReader::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 533 · function

```
bool PlainProps::FStructSchemaReader::HasMore() const
```

Результат определяет оператор < для левого операнда MemberIdx и правого операнда NumMembers.

AST · строки 533–533

```
533 Возвращает MemberIdx < NumMembers
```

<a id="sym-305102"></a>

## PlainProps::FStructSchemaReader::PeekName

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 535 · prototype

```
FOptionalMemberId PlainProps::FStructSchemaReader::PeekName() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305177)

<a id="sym-305103"></a>

## PlainProps::FStructSchemaReader::PeekKind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 536 · prototype

```
EMemberKind PlainProps::FStructSchemaReader::PeekKind() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305178)

<a id="sym-305104"></a>

## PlainProps::FStructSchemaReader::PeekType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 537 · prototype

```
FMemberType PlainProps::FStructSchemaReader::PeekType() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305179)

<a id="sym-305105"></a>

## PlainProps::FStructSchemaReader::GetSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 539 · prototype

```
FStructSchemaHandle PlainProps::FStructSchemaReader::GetSuper() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305180)

<a id="sym-305106"></a>

## PlainProps::FStructSchemaReader::GrabMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 540 · prototype

```
FMemberSchemaView PlainProps::FStructSchemaReader::GrabMember()
```

[Разбор связанной реализации](symbols-0306.md#sym-305181)

<a id="sym-305107"></a>

## PlainProps::FStructSchemaReader::AdvanceToNextMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 558 · function

```
void PlainProps::FStructSchemaReader::AdvanceToNextMember()
```

AST · строки 558–558

```
558 Операция — ++MemberIdx
```

<a id="sym-305108"></a>

## PlainProps::FStructSchemaReader::GrabRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 562 · prototype

```
FMemberTypeRange PlainProps::FStructSchemaReader::GrabRangeTypes()
```

[Разбор связанной реализации](symbols-0306.md#sym-305182)

<a id="sym-305109"></a>

## PlainProps::FStructSchemaReader::GrabInnerSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 563 · prototype

```
FSchemaId PlainProps::FStructSchemaReader::GrabInnerSchema()
```

[Разбор связанной реализации](symbols-0306.md#sym-305183)

<a id="sym-305110"></a>

## PlainProps::FStructSchemaReader::GrabLeafSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 564 · prototype

```
FOptionalSchemaId PlainProps::FStructSchemaReader::GrabLeafSchema(FLeafType Leaf)
```

[Разбор связанной реализации](symbols-0306.md#sym-305184)

<a id="sym-305111"></a>

## PlainProps::FStructSchemaReader::GrabStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 565 · prototype

```
FOptionalSchemaId PlainProps::FStructSchemaReader::GrabStructSchema(FStructType Struct)
```

[Разбор связанной реализации](symbols-0306.md#sym-305185)

<a id="sym-305112"></a>

## PlainProps::FStructSchemaReader::GrabRangeSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 566 · prototype

```
FOptionalSchemaId PlainProps::FStructSchemaReader::GrabRangeSchema(FMemberType InnermostType)
```

[Разбор связанной реализации](symbols-0306.md#sym-305186)

<a id="sym-305113"></a>

## PlainProps::FStructSchemaReader::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 568 · prototype

```
const FMemberType * PlainProps::FStructSchemaReader::GetMemberTypes() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305187)

<a id="sym-305114"></a>

## PlainProps::FStructSchemaReader::GetRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 569 · prototype

```
const FMemberType * PlainProps::FStructSchemaReader::GetRangeTypes() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305188)

<a id="sym-305115"></a>

## PlainProps::FStructSchemaReader::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 570 · prototype

```
const FSchemaId * PlainProps::FStructSchemaReader::GetInnerSchemas() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305189)

<a id="sym-305116"></a>

## PlainProps::FStructSchemaReader::GetMemberNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 571 · prototype

```
const FMemberId * PlainProps::FStructSchemaReader::GetMemberNames() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305190)

<a id="sym-305117"></a>

## PlainProps::FJsonBuilder::FJsonBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 580 · prototype

```
PlainProps::FJsonBuilder::FJsonBuilder(FUtf8Builder & InBuilder)
```

[Разбор связанной реализации](symbols-0306.md#sym-305130)

<a id="sym-305118"></a>

## PlainProps::FJsonBuilder::~FJsonBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 581 · prototype

```
PlainProps::FJsonBuilder::~FJsonBuilder()
```

[Разбор связанной реализации](symbols-0306.md#sym-305131)

<a id="sym-305119"></a>

## PlainProps::FJsonBuilder::PushDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 595 · prototype

```
void PlainProps::FJsonBuilder::PushDocument()
```

[Разбор связанной реализации](symbols-0306.md#sym-305133)

<a id="sym-305120"></a>

## PlainProps::FJsonBuilder::PopDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 596 · prototype

```
void PlainProps::FJsonBuilder::PopDocument()
```

[Разбор связанной реализации](symbols-0306.md#sym-305134)

<a id="sym-305121"></a>

## PlainProps::FJsonBuilder::PushStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 597 · prototype

```
void PlainProps::FJsonBuilder::PushStruct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305135)

<a id="sym-305122"></a>

## PlainProps::FJsonBuilder::PopStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 598 · prototype

```
void PlainProps::FJsonBuilder::PopStruct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305136)

<a id="sym-305123"></a>

## PlainProps::FJsonBuilder::PushRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 599 · prototype

```
void PlainProps::FJsonBuilder::PushRange()
```

[Разбор связанной реализации](symbols-0306.md#sym-305137)

<a id="sym-305124"></a>

## PlainProps::FJsonBuilder::PopRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 600 · prototype

```
void PlainProps::FJsonBuilder::PopRange()
```

[Разбор связанной реализации](symbols-0306.md#sym-305138)

<a id="sym-305125"></a>

## PlainProps::FJsonBuilder::WriteId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 601 · prototype

```
void PlainProps::FJsonBuilder::WriteId(FUtf8StringView Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305139)

<a id="sym-305126"></a>

## PlainProps::FJsonBuilder::WriteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 602 · prototype

```
void PlainProps::FJsonBuilder::WriteValue(FUtf8StringView Value,bool bEscaped=false)
```

[Разбор связанной реализации](symbols-0306.md#sym-305140)

<a id="sym-305127"></a>

## PlainProps::FJsonBuilder::WriteItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 603 · prototype

```
void PlainProps::FJsonBuilder::WriteItem(FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305141)

<a id="sym-305128"></a>

## PlainProps::FJsonBuilder::WriteComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 604 · prototype

```
void PlainProps::FJsonBuilder::WriteComment(FUtf8StringView Comment)
```

[Разбор связанной реализации](symbols-0306.md#sym-305142)

<a id="sym-305129"></a>

## PlainProps::FJsonBuilder::Prologue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 605 · prototype

```
void PlainProps::FJsonBuilder::Prologue(EAction Action)
```

[Разбор связанной реализации](symbols-0306.md#sym-305132)

<a id="sym-305130"></a>

## PlainProps::FJsonBuilder::FJsonBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 610 · function

```
PlainProps::FJsonBuilder::FJsonBuilder(FUtf8Builder & InBuilder)
```

AST · строки 610–613

```
611 Инициализирует — : Builder(InBuilder)
612 Пустое тело функции.
```

<a id="sym-305131"></a>

## PlainProps::FJsonBuilder::~FJsonBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 615 · function

```
PlainProps::FJsonBuilder::~FJsonBuilder()
```

AST · строки 615–618

```
617 Вызывает check(Scopes.IsEmpty())
```

<a id="sym-305132"></a>

## PlainProps::FJsonBuilder::Prologue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 620 · function

```
void PlainProps::FJsonBuilder::Prologue(EAction Action)
```

AST · строки 620–684

```
622 Если (Scopes.IsEmpty())
624   Завершает вызов без значения
627 Объявляет — FScope& Scope = Scopes.Last();
629 Объявляет — bool bHadItems = Scope.bHasItems;
630 Записывает в Scope.bHasItems значение true
632 Объявляет — bool bIndent = true;
634 Выбор ветви — switch (Action)
636   Ветка EAction::Close
637     Вызывает Scopes.Pop(EAllowShrinking::No)
638     Если (!bHadItems)
640       Завершает вызов без значения
642     Операция — Builder << '\n'
643     Выходит из ближайшего цикла или switch — break;
645   Ветка EAction::Open
646     Если (!Scope.bIsStruct && bHadItems)
648       Операция — Builder << ","
650     Записывает в bIndent значение ((Scope.KeyValueTickTock & 1) == 0)
651     Если (bIndent)
653       Операция — Builder << "\n"
655     Иначе
656       Обновляет Scope.KeyValueTickTock операцией += с (Scope.bIsStruct == true)
657     Выходит из ближайшего цикла или switch — break;
659   Ветка EAction::Add
660     Записывает в bIndent значение ((Scope.KeyValueTickTock & 1) == 0)
661     Если (bIndent)
663       Операция — Builder << (bHadItems ? ",\n" : "\n")
665     Обновляет Scope.KeyValueTickTock операцией += с (Scope.bIsStruct == true)
666     Выходит из ближайшего цикла или switch — break;
669 Если (!bIndent)
671   Завершает вызов без значения
674 Объявляет — int32 IndentNum = Scopes.Num() << 1;
675 Цикл — for (const FUtf8StringView Spaces("                                    ");;)
677   Объявляет — FUtf8StringView Trimmed = Spaces.Left(IndentNum);
678   Операция — Builder << Trimmed
679   Если (IndentNum -= Trimmed.Len(); IndentNum <= 0)
681     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305133"></a>

## PlainProps::FJsonBuilder::PushDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 686 · function

```
void PlainProps::FJsonBuilder::PushDocument()
```

Передаёт управление PushStruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает PushStruct()
```

<a id="sym-305134"></a>

## PlainProps::FJsonBuilder::PopDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 691 · function

```
void PlainProps::FJsonBuilder::PopDocument()
```

AST · строки 691–695

```
693 Вызывает PopStruct()
694 Операция — Builder << '\n'
```

<a id="sym-305135"></a>

## PlainProps::FJsonBuilder::PushStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 697 · function

```
void PlainProps::FJsonBuilder::PushStruct()
```

AST · строки 697–706

```
699 Вызывает Prologue(EAction::Open)
701 Операция — Builder << '{'
703 Вызывает Scopes.Emplace(FScope{ .bIsStruct = true, })
```

<a id="sym-305136"></a>

## PlainProps::FJsonBuilder::PopStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 708 · function

```
void PlainProps::FJsonBuilder::PopStruct()
```

AST · строки 708–712

```
710 Вызывает Prologue(EAction::Close)
711 Операция — Builder << '}'
```

<a id="sym-305137"></a>

## PlainProps::FJsonBuilder::PushRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 714 · function

```
void PlainProps::FJsonBuilder::PushRange()
```

AST · строки 714–719

```
716 Вызывает Prologue(EAction::Open)
717 Операция — Builder << '['
718 Вызывает Scopes.Emplace(FScope{})
```

<a id="sym-305138"></a>

## PlainProps::FJsonBuilder::PopRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 721 · function

```
void PlainProps::FJsonBuilder::PopRange()
```

AST · строки 721–725

```
723 Вызывает Prologue(EAction::Close)
724 Операция — Builder << ']'
```

<a id="sym-305139"></a>

## PlainProps::FJsonBuilder::WriteId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 727 · function

```
void PlainProps::FJsonBuilder::WriteId(FUtf8StringView Id)
```

AST · строки 727–733

```
729 Вызывает Prologue(EAction::Add)
731 Вызывает PrintQuotedString(Builder, Id, '\"')
732 Операция — Builder << " : "
```

<a id="sym-305140"></a>

## PlainProps::FJsonBuilder::WriteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 735 · function

```
void PlainProps::FJsonBuilder::WriteValue(FUtf8StringView Value,bool bEscaped)
```

AST · строки 735–748

```
737 Вызывает Prologue(EAction::Add)
739 Если (bEscaped)
741   Вызывает PrintQuotedString(Builder, Value, '\"')
742   Завершает вызов без значения
745 Операция — Builder << '\"'
746 Операция — Builder << Value
747 Операция — Builder << '\"'
```

<a id="sym-305141"></a>

## PlainProps::FJsonBuilder::WriteItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 750 · function

```
void PlainProps::FJsonBuilder::WriteItem(FUtf8StringView Value)
```

AST · строки 750–754

```
752 Вызывает Prologue(EAction::Add)
753 Вызывает PrintQuotedString(Builder, Value, '\"')
```

<a id="sym-305142"></a>

## PlainProps::FJsonBuilder::WriteComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 756 · function

```
void PlainProps::FJsonBuilder::WriteComment(FUtf8StringView Comment)
```

AST · строки 756–758

```
757 Пустое тело функции.
```

<a id="sym-305143"></a>

## PlainProps::FYamlBuilder::FYamlBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 768 · prototype

```
PlainProps::FYamlBuilder::FYamlBuilder(FUtf8Builder & InStringBuilder)
```

[Разбор связанной реализации](symbols-0306.md#sym-305193)

<a id="sym-305144"></a>

## PlainProps::FYamlBuilder::~FYamlBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 769 · prototype

```
PlainProps::FYamlBuilder::~FYamlBuilder()
```

[Разбор связанной реализации](symbols-0306.md#sym-305194)

<a id="sym-305145"></a>

## PlainProps::FYamlBuilder::PushDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 772 · prototype

```
void PlainProps::FYamlBuilder::PushDocument()
```

[Разбор связанной реализации](symbols-0306.md#sym-305195)

<a id="sym-305146"></a>

## PlainProps::FYamlBuilder::PopDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 773 · prototype

```
void PlainProps::FYamlBuilder::PopDocument()
```

[Разбор связанной реализации](symbols-0306.md#sym-305196)

<a id="sym-305147"></a>

## PlainProps::FYamlBuilder::PushStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 774 · prototype

```
void PlainProps::FYamlBuilder::PushStruct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305197)

<a id="sym-305148"></a>

## PlainProps::FYamlBuilder::PopStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 775 · prototype

```
void PlainProps::FYamlBuilder::PopStruct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305198)

<a id="sym-305149"></a>

## PlainProps::FYamlBuilder::PushRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 776 · prototype

```
void PlainProps::FYamlBuilder::PushRange()
```

[Разбор связанной реализации](symbols-0306.md#sym-305199)

<a id="sym-305150"></a>

## PlainProps::FYamlBuilder::PopRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 777 · prototype

```
void PlainProps::FYamlBuilder::PopRange()
```

[Разбор связанной реализации](symbols-0306.md#sym-305200)

<a id="sym-305151"></a>

## PlainProps::FYamlBuilder::WriteId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 778 · prototype

```
void PlainProps::FYamlBuilder::WriteId(FUtf8StringView Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305201)

<a id="sym-305152"></a>

## PlainProps::FYamlBuilder::WriteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 779 · prototype

```
void PlainProps::FYamlBuilder::WriteValue(FUtf8StringView Value,bool bEscaped=false)
```

[Разбор связанной реализации](symbols-0306.md#sym-305202)

<a id="sym-305153"></a>

## PlainProps::FYamlBuilder::WriteItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 780 · prototype

```
void PlainProps::FYamlBuilder::WriteItem(FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305203)

<a id="sym-305154"></a>

## PlainProps::FYamlBuilder::WriteComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 781 · prototype

```
void PlainProps::FYamlBuilder::WriteComment(FUtf8StringView Comment)
```

[Разбор связанной реализации](symbols-0306.md#sym-305204)

<a id="sym-305155"></a>

## PlainProps::FYamlBuilder::AppendNewLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 782 · prototype

```
void PlainProps::FYamlBuilder::AppendNewLine()
```

[Разбор связанной реализации](symbols-0306.md#sym-305205)

<a id="sym-305156"></a>

## PlainProps::FYamlBuilder::PopScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 783 · prototype

```
void PlainProps::FYamlBuilder::PopScope()
```

[Разбор связанной реализации](symbols-0306.md#sym-305206)

<a id="sym-305157"></a>

## PlainProps::FMemberPrinter::FMemberPrinter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 802 · function

```
PlainProps::FMemberPrinter::FMemberPrinter(FMarkupBuilder & InMarkupBuilder,const FBatchIds & InIds)
```

AST · строки 802–805

```
803 Инициализирует — : MarkupBuilder(InMarkupBuilder) , Ids(InIds)
805 Пустое тело функции.
```

<a id="sym-305158"></a>

## PlainProps::FMemberPrinter::PrintMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 807 · prototype

```
void PlainProps::FMemberPrinter::PrintMembers(FStructView StructView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305217)

<a id="sym-305159"></a>

## PlainProps::FMemberPrinter::PrintLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 810 · prototype

```
void PlainProps::FMemberPrinter::PrintLeaf(FMemberId Id,FLeafView LeafView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305218)

<a id="sym-305160"></a>

## PlainProps::FMemberPrinter::PrintLeafEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 812 · prototype

```
void PlainProps::FMemberPrinter::PrintLeafEnum(FMemberId Id,FLeafView LeafView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305219)

<a id="sym-305161"></a>

## PlainProps::FMemberPrinter::PrintStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 813 · prototype

```
void PlainProps::FMemberPrinter::PrintStruct(FOptionalMemberId Id,FStructType StructType,FStructView StructView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305220)

<a id="sym-305162"></a>

## PlainProps::FMemberPrinter::PrintRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 814 · prototype

```
void PlainProps::FMemberPrinter::PrintRange(FMemberId Id,FRangeType RangeType,const FRangeView & RangeView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305221)

<a id="sym-305163"></a>

## PlainProps::FMemberPrinter::PrintLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 816 · prototype

```
void PlainProps::FMemberPrinter::PrintLeaves(FUnpackedLeafType Leaf,const FLeafRangeView & LeafRange)
```

[Разбор связанной реализации](symbols-0306.md#sym-305222)

<a id="sym-305164"></a>

## PlainProps::FMemberPrinter::PrintLeavesEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 818 · prototype

```
void PlainProps::FMemberPrinter::PrintLeavesEnum(FUnpackedLeafType Leaf,const FLeafRangeView & LeafRange)
```

[Разбор связанной реализации](symbols-0306.md#sym-305223)

<a id="sym-305165"></a>

## PlainProps::FMemberPrinter::PrintStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 819 · prototype

```
void PlainProps::FMemberPrinter::PrintStructs(FStructType StructType,const FStructRangeView & StructRange)
```

[Разбор связанной реализации](symbols-0306.md#sym-305224)

<a id="sym-305166"></a>

## PlainProps::FMemberPrinter::PrintRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 820 · prototype

```
void PlainProps::FMemberPrinter::PrintRanges(FRangeType RangeType,const FNestedRangeView & NestedRange)
```

[Разбор связанной реализации](symbols-0306.md#sym-305225)

<a id="sym-305167"></a>

## PlainProps::FMemberPrinter::PrintMembersInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 822 · prototype

```
void PlainProps::FMemberPrinter::PrintMembersInternal(FStructType StructType,FStructView StructView,const FStructSchema & Schema)
```

[Разбор связанной реализации](symbols-0306.md#sym-305226)

<a id="sym-305168"></a>

## PlainProps::FMemberPrinter::PrintRangeInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 823 · prototype

```
void PlainProps::FMemberPrinter::PrintRangeInternal(FRangeType RangeType,const FRangeView & RangeView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305227)

<a id="sym-305169"></a>

## PlainProps::FMemberPrinter::IsUnicodeString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 825 · prototype

```
bool PlainProps::FMemberPrinter::IsUnicodeString(const FRangeView & RangeView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305228)

<a id="sym-305170"></a>

## PlainProps::FMemberPrinter::PrintUnicodeLeafValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 826 · prototype

```
void PlainProps::FMemberPrinter::PrintUnicodeLeafValue(FLeafView LeafView)
```

Реализация для этой записи пока не установлена.

<a id="sym-305171"></a>

## PlainProps::FMemberPrinter::PrintUnicodeRangeAsLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 827 · prototype

```
void PlainProps::FMemberPrinter::PrintUnicodeRangeAsLeaf(FOptionalMemberId Id,FRangeType RangeType,const FRangeView & RangeView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305230)

<a id="sym-305172"></a>

## PlainProps::FMemberPrinter::PrintSchemaComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 830 · function

```
void PlainProps::FMemberPrinter::PrintSchemaComment(MemberType Type,SchemaType Schema)
```

AST · строки 830–838

```
832 Если (PrintWithComments)
834   Вызывает PrintSchema(/* out */ Tmp, Ids, Type, Schema)
835   Вызывает MarkupBuilder.AddComment(Tmp)
836   Вызывает Tmp.Reset()
```

<a id="sym-305173"></a>

## PlainProps::PrintBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 847 · function

```
void PlainProps::PrintBatch(FMarkupBuilder & MarkupBuilder,FBatchPrinter & Printer,TConstArrayView<FStructView> Objects)
```

AST · строки 847–853

```
849 Вызывает MarkupBuilder.BeginDocument()
850 Вызывает Printer.PrintSchemas()
851 Вызывает Printer.PrintObjects(Objects)
852 Вызывает MarkupBuilder.EndDocument()
```

<a id="sym-305174"></a>

## PlainProps::PrintYamlBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 855 · function

```
void PlainProps::PrintYamlBatch(FUtf8Builder & Out,const FBatchIds & Ids,TConstArrayView<FStructView> Objects)
```

AST · строки 855–860

```
857 Объявляет — FYamlBuilder YamlBuilder(Out);
858 Объявляет — FBatchPrinter Printer(YamlBuilder, Ids);
859 Вызывает PrintBatch(YamlBuilder, Printer, Objects)
```

<a id="sym-305175"></a>

## PlainProps::PrintJsonBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 862 · function

```
void PlainProps::PrintJsonBatch(FUtf8Builder & Out,const FBatchIds & Ids,TConstArrayView<FStructView> Objects)
```

AST · строки 862–867

```
864 Объявляет — FJsonBuilder JsonBuilder(Out);
865 Объявляет — FBatchPrinter Printer(JsonBuilder, Ids);
866 Вызывает PrintBatch(JsonBuilder, Printer, Objects)
```

<a id="sym-305176"></a>

## PlainProps::FStructSchemaReader::FStructSchemaReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 871 · function

```
PlainProps::FStructSchemaReader::FStructSchemaReader(const FStructSchema & Schema,FSchemaBatchId InBatch)
```

AST · строки 871–886

```
872 Инициализирует — : Footer(Schema.Footer) , Batch(InBatch) , Struct(Schema.Type) , bIsDense(Schema.IsDense) , bHasSuper(Schema.Inheritance != ESuper::No) , bUsesSuper(UsesSuper(Schema.Inheritance)) , Version(Schema.Version) , NumMembers(Schema.NumMembers) , NumRangeTypes(Schema.NumRangeTypes) , NumInnerSchemas(Schema.NumInnerSchemas) , InnerSchemaIdx(SkipDeclaredSuperSchema(Schema.Inheritance))
884 Вызывает check(InnerSchemaIdx <= NumInnerSchemas)
885 Вызывает checkf(NumRangeTypes != 0xFFFFu, TEXT("GrabRangeTypes() doesn't check for wrap-around"))
```

<a id="sym-305177"></a>

## PlainProps::FStructSchemaReader::PeekName

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 888 · function

```
FOptionalMemberId PlainProps::FStructSchemaReader::PeekName() const
```

AST · строки 888–892

```
890 Объявляет — int32 MemberNameIdx = MemberIdx - bUsesSuper;
891 Возвращает MemberNameIdx >= 0 ? ToOptional(GetMemberNames()[MemberNameIdx]) : NoId
```

<a id="sym-305178"></a>

## PlainProps::FStructSchemaReader::PeekKind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 894 · function

```
EMemberKind PlainProps::FStructSchemaReader::PeekKind() const
```

AST · строки 894–897

```
896 Возвращает PeekType().GetKind()
```

<a id="sym-305179"></a>

## PlainProps::FStructSchemaReader::PeekType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 899 · function

```
FMemberType PlainProps::FStructSchemaReader::PeekType() const
```

AST · строки 899–903

```
901 Вызывает check(HasMore())
902 Возвращает GetMemberTypes()[MemberIdx]
```

<a id="sym-305180"></a>

## PlainProps::FStructSchemaReader::GetSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 905 · function

```
FStructSchemaHandle PlainProps::FStructSchemaReader::GetSuper() const
```

AST · строки 905–910

```
907 Вызывает check(HasSuper())
908 Вызывает check(NumInnerSchemas > 0)
909 Возвращает { static_cast<FStructSchemaId>(GetInnerSchemas()[0]), Batch }
```

<a id="sym-305181"></a>

## PlainProps::FStructSchemaReader::GrabMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 912 · function

```
FMemberSchemaView PlainProps::FStructSchemaReader::GrabMember()
```

AST · строки 912–935

```
914 Вызывает check(HasMore())
915 Объявляет — FMemberType Type = PeekType();
916 Объявляет — FMemberSchemaView Out{ Type, Batch };
918 Выбор ветви — switch (PeekKind())
920   Ветка EMemberKind::Leaf
921     Записывает в Out.InnerSchema значение GrabLeafSchema(Type.AsLeaf())
922     Выходит из ближайшего цикла или switch — break;
923   Ветка EMemberKind::Struct
924     Записывает в Out.InnerSchema значение GrabStructSchema(Type.AsStruct())
925     Выходит из ближайшего цикла или switch — break;
926   Ветка EMemberKind::Range
927     Записывает в Out.InnerRangeTypes значение GrabRangeTypes()
928     Записывает в Out.InnerSchema значение GrabRangeSchema(Out.InnerRangeTypes.Last())
929     Выходит из ближайшего цикла или switch — break;
932 Вызывает AdvanceToNextMember()
934 Возвращает Out
```

<a id="sym-305182"></a>

## PlainProps::FStructSchemaReader::GrabRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 937 · function

```
FStructSchemaReader::FMemberTypeRange PlainProps::FStructSchemaReader::GrabRangeTypes()
```

AST · строки 937–940

```
939 Возвращает GrabInnerRangeTypes(MakeArrayView(GetRangeTypes(), NumRangeTypes), /* in-out */ RangeTypeIdx)
```

<a id="sym-305183"></a>

## PlainProps::FStructSchemaReader::GrabInnerSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 942 · function

```
FSchemaId PlainProps::FStructSchemaReader::GrabInnerSchema()
```

AST · строки 942–947

```
944 Вызывает check(InnerSchemaIdx < NumInnerSchemas)
945 Объявляет — uint32 Idx = InnerSchemaIdx++;
946 Возвращает GetInnerSchemas()[Idx]
```

<a id="sym-305184"></a>

## PlainProps::FStructSchemaReader::GrabLeafSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 949 · function

```
FOptionalSchemaId PlainProps::FStructSchemaReader::GrabLeafSchema(FLeafType Member)
```

AST · строки 949–952

```
951 Возвращает Member.Type == ELeafType::Enum ? ToOptional(GrabInnerSchema()) : NoId
```

<a id="sym-305185"></a>

## PlainProps::FStructSchemaReader::GrabStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 954 · function

```
FOptionalSchemaId PlainProps::FStructSchemaReader::GrabStructSchema(FStructType Member)
```

AST · строки 954–957

```
956 Возвращает Member.IsDynamic ? NoId : ToOptional(GrabInnerSchema())
```

<a id="sym-305186"></a>

## PlainProps::FStructSchemaReader::GrabRangeSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 959 · function

```
FOptionalSchemaId PlainProps::FStructSchemaReader::GrabRangeSchema(FMemberType InnermostType)
```

AST · строки 959–965

```
961 Вызывает check(!InnermostType.IsRange())
962 Возвращает InnermostType.IsStruct() ? GrabStructSchema(InnermostType.AsStruct()) : GrabLeafSchema(InnermostType.AsLeaf())
```

<a id="sym-305187"></a>

## PlainProps::FStructSchemaReader::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 967 · function

```
const FMemberType * PlainProps::FStructSchemaReader::GetMemberTypes() const
```

Возвращает результат FStructSchema::GetMemberTypes с аргументами Footer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–970

```
969 Возвращает FStructSchema::GetMemberTypes(Footer)
```

<a id="sym-305188"></a>

## PlainProps::FStructSchemaReader::GetRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 972 · function

```
const FMemberType * PlainProps::FStructSchemaReader::GetRangeTypes() const
```

Возвращает результат FStructSchema::GetRangeTypes с аргументами Footer, NumMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–975

```
974 Возвращает FStructSchema::GetRangeTypes(Footer, NumMembers)
```

<a id="sym-305189"></a>

## PlainProps::FStructSchemaReader::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 977 · function

```
const FSchemaId * PlainProps::FStructSchemaReader::GetInnerSchemas() const
```

Возвращает результат FStructSchema::GetInnerSchemas с аргументами Footer, NumMembers, NumRangeTypes, NumMembers - bUsesSuper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–980

```
979 Возвращает FStructSchema::GetInnerSchemas(Footer, NumMembers, NumRangeTypes, NumMembers - bUsesSuper)
```

<a id="sym-305190"></a>

## PlainProps::FStructSchemaReader::GetMemberNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 982 · function

```
const FMemberId * PlainProps::FStructSchemaReader::GetMemberNames() const
```

Возвращает результат FStructSchema::GetMemberNames с аргументами Footer, NumMembers, NumRangeTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает FStructSchema::GetMemberNames(Footer, NumMembers, NumRangeTypes)
```

<a id="sym-305191"></a>

## PlainProps::FMarkupBuilderDeleter::operator ()

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 989 · function

```
void PlainProps::FMarkupBuilderDeleter::operator ()(FMarkupBuilder * MarkupBuilder) const
```

AST · строки 989–992

```
991 Операция — delete MarkupBuilder
```

<a id="sym-305192"></a>

## PlainProps::MakeYamlBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 994 · function

```
FYamlBuilderPtr PlainProps::MakeYamlBuilder(FUtf8Builder & StringBuilder)
```

AST · строки 994–997

```
996 Возвращает FYamlBuilderPtr(new FYamlBuilder(StringBuilder))
```

<a id="sym-305193"></a>

## PlainProps::FYamlBuilder::FYamlBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1001 · function

```
PlainProps::FYamlBuilder::FYamlBuilder(FUtf8Builder & InStringBuilder)
```

AST · строки 1001–1005

```
1002 Инициализирует — : Text(InStringBuilder)
1004 Вызывает Scope.Emplace(FScopeInfo{})
```

<a id="sym-305194"></a>

## PlainProps::FYamlBuilder::~FYamlBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1007 · function

```
PlainProps::FYamlBuilder::~FYamlBuilder()
```

AST · строки 1007–1011

```
1009 Вызывает Scope.Pop(EAllowShrinking::No)
1010 Вызывает check(Scope.IsEmpty())
```

<a id="sym-305195"></a>

## PlainProps::FYamlBuilder::PushDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1013 · function

```
void PlainProps::FYamlBuilder::PushDocument()
```

AST · строки 1013–1019

```
1015 Операция — Text << "---\n"
1016 Вызывает Scope.Emplace(FScopeInfo{ .IsInStruct = true, })
```

<a id="sym-305196"></a>

## PlainProps::FYamlBuilder::PopDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1021 · function

```
void PlainProps::FYamlBuilder::PopDocument()
```

AST · строки 1021–1025

```
1023 Операция — Text << "..."
1024 Вызывает Scope.Pop(EAllowShrinking::No)
```

<a id="sym-305197"></a>

## PlainProps::FYamlBuilder::PushStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1027 · function

```
void PlainProps::FYamlBuilder::PushStruct()
```

AST · строки 1027–1044

```
1029 Записывает в Scope.Last().HasItems значение true
1030 Объявляет — bool bNeedNewLine = Scope.Last().IsInStruct;
1032 Вызывает Scope.Emplace(FScopeInfo{ .IsInStruct = true, })
1037 Записывает в bNeedNewLine значение true
1039 Записывает в LineStart значение Text.Len()
1040 Если (bNeedNewLine)
1042   Вызывает AppendNewLine()
```

<a id="sym-305198"></a>

## PlainProps::FYamlBuilder::PopStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1046 · function

```
void PlainProps::FYamlBuilder::PopStruct()
```

Передаёт управление PopScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1046–1049

```
1048 Вызывает PopScope()
```

<a id="sym-305199"></a>

## PlainProps::FYamlBuilder::PushRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1051 · function

```
void PlainProps::FYamlBuilder::PushRange()
```

AST · строки 1051–1059

```
1053 Записывает в Scope.Last().HasItems значение true
1054 Вызывает Scope.Emplace(FScopeInfo{ .IsInStruct = false, })
1058 Вызывает AppendNewLine()
```

<a id="sym-305200"></a>

## PlainProps::FYamlBuilder::PopRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1061 · function

```
void PlainProps::FYamlBuilder::PopRange()
```

Передаёт управление PopScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1061–1064

```
1063 Вызывает PopScope()
```

<a id="sym-305201"></a>

## PlainProps::FYamlBuilder::WriteId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1066 · function

```
void PlainProps::FYamlBuilder::WriteId(FUtf8StringView Id)
```

AST · строки 1066–1072

```
1068 Вызывает PrintQuotedString(Text, Id)
1069 Вызывает Text.AppendChar(':')
1071 Записывает в Scope.Last().HasItems значение true
```

<a id="sym-305202"></a>

## PlainProps::FYamlBuilder::WriteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1074 · function

```
void PlainProps::FYamlBuilder::WriteValue(FUtf8StringView Value,bool bEscaped)
```

AST · строки 1074–1091

```
1076 Если (bEscaped)
1078   Операция — Text << ' '
1079   Вызывает PrintQuotedString(Text, Value)
1081 Иначе
1083   Операция — Text << " \'"
1084   Операция — Text << Value
1085   Вызывает Text.AppendChar('\'')
1088 Записывает в Scope.Last().HasItems значение true
1090 Вызывает AppendNewLine()
```

<a id="sym-305203"></a>

## PlainProps::FYamlBuilder::WriteItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1093 · function

```
void PlainProps::FYamlBuilder::WriteItem(FUtf8StringView Value)
```

AST · строки 1093–1097

```
1095 Вызывает check(Scope.Last().IsInStruct == false)
1096 Вызывает WriteValue(Value, true)
```

<a id="sym-305204"></a>

## PlainProps::FYamlBuilder::WriteComment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1099 · function

```
void PlainProps::FYamlBuilder::WriteComment(FUtf8StringView Comment)
```

AST · строки 1099–1105

```
1101 Вызывает Text.RemoveSuffix(Text.Len() - LineStart)
1102 Операция — Text << " #" << Comment
1104 Вызывает AppendNewLine()
```

<a id="sym-305205"></a>

## PlainProps::FYamlBuilder::AppendNewLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1107 · function

```
void PlainProps::FYamlBuilder::AppendNewLine()
```

AST · строки 1107–1129

```
1109 Записывает в LineStart значение Text.Len()
1111 Операция — Text << '\n'
1113 Объявляет — int32 IndentNum = (Scope.Num() - 2) << 1;
1114 Вызывает Text.Reserve(LineStart + IndentNum)
1115 Цикл — for (const FUtf8StringView Spaces("                                    ");;)
1117   Объявляет — FUtf8StringView Trimmed = Spaces.Left(IndentNum);
1118   Операция — Text << Trimmed
1119   Если (IndentNum -= Trimmed.Len(); IndentNum <= 0)
1121     Выходит из ближайшего цикла или switch — break;
1125 Если (Scope.Last().IsInStruct == false)
1127   Операция — Text << "- "
```

<a id="sym-305206"></a>

## PlainProps::FYamlBuilder::PopScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1131 · function

```
void PlainProps::FYamlBuilder::PopScope()
```

AST · строки 1131–1144

```
1133 Объявляет — FScopeInfo Last = Scope.Last();
1134 Вызывает Scope.Pop(EAllowShrinking::No)
1136 Вызывает Text.RemoveSuffix(Text.Len() - LineStart)
1138 Если (!Last.HasItems)
1140   Операция — Text << (Last.IsInStruct ? " {}" : " []")
1143 Вызывает AppendNewLine()
```

<a id="sym-305207"></a>

## PlainProps::FBatchPrinter::FBatchPrinter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1149 · function

```
PlainProps::FBatchPrinter::FBatchPrinter(FMarkupBuilder & InMarkupBuilder,const FBatchIds & InIds)
```

AST · строки 1149–1152

```
1150 Инициализирует — : MarkupBuilder(InMarkupBuilder) , Ids(InIds)
1152 Пустое тело функции.
```

<a id="sym-305208"></a>

## PlainProps::FBatchPrinter::~FBatchPrinter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1154 · function

```
PlainProps::FBatchPrinter::~FBatchPrinter()
```

AST · строки 1154–1155

```
1155 Пустое тело функции.
```

<a id="sym-305209"></a>

## PlainProps::FBatchPrinter::PrintSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1157 · function

```
void PlainProps::FBatchPrinter::PrintSchemas()
```

AST · строки 1157–1172

```
1159 Вызывает MarkupBuilder.BeginStruct(GLiterals.Structs)
1160 Перебор — for (const FStructSchema& Struct : GetStructSchemas(Ids.GetSchemas()))
1162   Вызывает PrintStructSchema(Struct, Ids.GetBatchId())
1164 Вызывает MarkupBuilder.EndStruct()
1166 Вызывает MarkupBuilder.BeginStruct(GLiterals.Enums)
1167 Перебор — for (const FEnumSchema& EnumSchema : GetEnumSchemas(Ids.GetSchemas()))
1169   Вызывает PrintEnumSchema(EnumSchema)
1171 Вызывает MarkupBuilder.EndStruct()
```

<a id="sym-305210"></a>

## PlainProps::FBatchPrinter::PrintObjects

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1174 · function

```
void PlainProps::FBatchPrinter::PrintObjects(TConstArrayView<FStructView> Objects)
```

AST · строки 1174–1182

```
1176 Вызывает MarkupBuilder.BeginRange(GLiterals.Objects)
1177 Перебор — for (FStructView Object : Objects)
1179   Вызывает FMemberPrinter(MarkupBuilder, Ids).PrintMembers(Object)
1181 Вызывает MarkupBuilder.EndRange()
```

<a id="sym-305211"></a>

## PlainProps::PrintMemberSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1184 · function

```
void PlainProps::PrintMemberSchema(FUtf8Builder & Out,const FBatchIds & Ids,const FMemberSchemaView & Schema)
```

AST · строки 1184–1192

```
1186 Выбор ветви — switch (Schema.Type.GetKind())
1188   Ветка EMemberKind::Leaf
1188     Вызывает PrintSchema(Out, Ids, Schema.Type.AsLeaf(), ToOptionalEnum(Schema.InnerSchema))
1188     Выходит из ближайшего цикла или switch — break;
1189   Ветка EMemberKind::Range
1189     Вызывает PrintSchema(Out, Ids, Schema.Type.AsRange(), Schema.AsRangeSchema())
1189     Выходит из ближайшего цикла или switch — break;
1190   Ветка EMemberKind::Struct
1190     Вызывает PrintSchema(Out, Ids, Schema.Type.AsStruct(), ToOptionalStruct(Schema.InnerSchema))
1190     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305212"></a>

## PlainProps::FPrintId::FPrintId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1200 · function

```
PlainProps::FPrintId::FPrintId(const FBatchIds & Ids,T Id)
```

Передаёт управление Ids.AppendString с аргументами Buffer, Id. Сам вызов записан как отдельная инструкция.

AST · строки 1200–1200

```
1200 Вызывает Ids.AppendString(Buffer, Id)
```

<a id="sym-305213"></a>

## PlainProps::FPrintId::operator *

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1201 · function

```
FUtf8StringView PlainProps::FPrintId::operator *() const
```

Возвращает результат Buffer.ToView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1201

```
1201 Возвращает Buffer.ToView()
```

<a id="sym-305214"></a>

## PlainProps::FBatchPrinter::PrintStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1204 · function

```
void PlainProps::FBatchPrinter::PrintStructSchema(const FStructSchema & Struct,FSchemaBatchId BatchId)
```

AST · строки 1204–1236

```
1206 Объявляет — FStructSchemaReader Reader(Struct, BatchId);
1208 Вызывает MarkupBuilder.BeginStruct(*FPrintId<128>(Ids, Reader.GetStruct()))
1210 Если (uint16 Version = Reader.GetVersion())
1212   Вызывает MarkupBuilder.AddLeaf(GLiterals.Version, Version)
1215 Если (Reader.HasSuper())
1217   Объявляет — const FStructSchema& SuperSchema = Reader.GetSuper().Resolve();
1218   Вызывает MarkupBuilder.AddLeaf(GLiterals.DeclaredSuper, *FPrintId<128>(Ids, SuperSchema.Type))
1221 Вызывает MarkupBuilder.BeginStruct(GLiterals.Members)
1222 Объявляет — TUtf8StringBuilder<256> Buf;
1223 Цикл с условием — while (Reader.HasMore())
1225   Вызывает Ids.AppendString(Buf, Reader.PeekName())
1226   Вызывает MarkupBuilder.AddId(Buf)
1227   Вызывает Buf.Reset()
1229   Вызывает PrintMemberSchema(Buf, Ids, Reader.GrabMember())
1230   Вызывает MarkupBuilder.AddValue(FUtf8StringView(Buf))
1231   Вызывает Buf.Reset()
1233 Вызывает MarkupBuilder.EndStruct()
1235 Вызывает MarkupBuilder.EndStruct()
```

<a id="sym-305215"></a>

## PlainProps::FBatchPrinter::PrintEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1238 · function

```
void PlainProps::FBatchPrinter::PrintEnumSchema(const FEnumSchema & Enum)
```

AST · строки 1238–1264

```
1240 Вызывает MarkupBuilder.BeginStruct(*FPrintId<128>(Ids, Enum.Type))
1241 Вызывает MarkupBuilder.AddLeaf(GLiterals.FlagMode, !!Enum.FlagMode)
1242 Вызывает MarkupBuilder.AddLeaf(GLiterals.Width, Enum.Width)
1244 Вызывает MarkupBuilder.BeginStruct(GLiterals.Constants)
1245 Объявляет — TConstArrayView<FNameId> EnumNames = MakeConstArrayView(Enum.Footer, Enum.Num);
1246 Выбор ветви — switch (Enum.Width)
1248   Ветка ELeafWidth::B8
1249     Вызывает PrintEnumConstants(EnumNames, GetConstants<uint8>(Enum), Enum.FlagMode)
1250     Выходит из ближайшего цикла или switch — break;
1251   Ветка ELeafWidth::B16
1252     Вызывает PrintEnumConstants(EnumNames, GetConstants<uint16>(Enum), Enum.FlagMode)
1253     Выходит из ближайшего цикла или switch — break;
1254   Ветка ELeafWidth::B32
1255     Вызывает PrintEnumConstants(EnumNames, GetConstants<uint32>(Enum), Enum.FlagMode)
1256     Выходит из ближайшего цикла или switch — break;
1257   Ветка ELeafWidth::B64
1258     Вызывает PrintEnumConstants(EnumNames, GetConstants<uint64>(Enum), Enum.FlagMode)
1259     Выходит из ближайшего цикла или switch — break;
1261 Вызывает MarkupBuilder.EndStruct()
1263 Вызывает MarkupBuilder.EndStruct()
```

<a id="sym-305216"></a>

## PlainProps::FBatchPrinter::PrintEnumConstants

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1267 · function

```
void PlainProps::FBatchPrinter::PrintEnumConstants(TConstArrayView<FNameId> EnumNames,TConstArrayView<IntType> Constants,bool bFlagMode)
```

AST · строки 1267–1297

```
1272 Объявляет — uint16 NamesNum = IntCastChecked<uint16>(EnumNames.Num());
1273 Если (Constants.Num() > 0)
1275   Вызывает check(EnumNames.Num() == Constants.Num())
1276   Цикл — for (uint16 Idx = 0; Idx < NamesNum; ++Idx)
1278     Вызывает MarkupBuilder.AddLeaf(*FPrintId<128>(Ids, EnumNames[Idx]), (uint64)Constants[Idx])
1281 Иначе
1281   Если (bFlagMode)
1283     Объявляет — uint64 Value = 1;
1284     Цикл — for (uint16 Idx = 0; Idx < NamesNum; ++Idx)
1286       Вызывает MarkupBuilder.AddLeaf(*FPrintId<128>(Ids, EnumNames[Idx]), Value)
1287       Обновляет Value операцией <<= с 1
1290   Иначе
1292     Цикл — for (uint16 Idx = 0; Idx < NamesNum; ++Idx)
1294       Вызывает MarkupBuilder.AddLeaf(*FPrintId<128>(Ids, EnumNames[Idx]), (uint64)Idx)
```

<a id="sym-305217"></a>

## PlainProps::FMemberPrinter::PrintMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1301 · function

```
void PlainProps::FMemberPrinter::PrintMembers(FStructView StructView)
```

AST · строки 1301–1308

```
1303 Объявляет — const FStructSchema& Schema = StructView.Schema.Resolve();
1304 Вызывает MarkupBuilder.BeginStruct()
1305 Вызывает MarkupBuilder.BeginStruct(*FPrintId<128>(Ids, Schema.Type))
1306 Вызывает PrintMembersInternal({ EMemberKind::Struct }, StructView, Schema)
1307 Вызывает MarkupBuilder.EndStruct()
```

<a id="sym-305218"></a>

## PlainProps::FMemberPrinter::PrintLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1310 · function

```
void PlainProps::FMemberPrinter::PrintLeaf(FMemberId Id,FLeafView LeafView)
```

AST · строки 1310–1377

```
1312 Вызывает MarkupBuilder.AddId(*FPrintId<128>(Ids, Id))
1314 Выбор ветви — switch (LeafView.Leaf.Type)
1316   Ветка ELeafType::Bool
1317     Вызывает MarkupBuilder.AddValue(LeafView.AsBool())
1318     Выходит из ближайшего цикла или switch — break;
1319   Ветка ELeafType::IntS
1320     Выбор ветви — switch (LeafView.Leaf.Width)
1322       Ветка ELeafWidth::B8
1322         Вызывает MarkupBuilder.AddValue(LeafView.AsS8())
1322         Выходит из ближайшего цикла или switch — break;
1323       Ветка ELeafWidth::B16
1323         Вызывает MarkupBuilder.AddValue(LeafView.AsS16())
1323         Выходит из ближайшего цикла или switch — break;
1324       Ветка ELeafWidth::B32
1324         Вызывает MarkupBuilder.AddValue(LeafView.AsS32())
1324         Выходит из ближайшего цикла или switch — break;
1325       Ветка ELeafWidth::B64
1325         Вызывает MarkupBuilder.AddValue(LeafView.AsS64())
1325         Выходит из ближайшего цикла или switch — break;
1327     Выходит из ближайшего цикла или switch — break;
1328   Ветка ELeafType::IntU
1329     Выбор ветви — switch (LeafView.Leaf.Width)
1331       Ветка ELeafWidth::B8
1331         Вызывает MarkupBuilder.AddValue(LeafView.AsU8())
1331         Выходит из ближайшего цикла или switch — break;
1332       Ветка ELeafWidth::B16
1332         Вызывает MarkupBuilder.AddValue(LeafView.AsU16())
1332         Выходит из ближайшего цикла или switch — break;
1333       Ветка ELeafWidth::B32
1333         Вызывает MarkupBuilder.AddValue(LeafView.AsU32())
1333         Выходит из ближайшего цикла или switch — break;
1334       Ветка ELeafWidth::B64
1334         Вызывает MarkupBuilder.AddValue(LeafView.AsU64())
1334         Выходит из ближайшего цикла или switch — break;
1336     Выходит из ближайшего цикла или switch — break;
1337   Ветка ELeafType::Float
1338     Если (LeafView.Leaf.Width == ELeafWidth::B32)
1340       Вызывает MarkupBuilder.AddValue(LeafView.AsFloat())
1342     Иначе
1344       Вызывает check(LeafView.Leaf.Width == ELeafWidth::B64)
1345       Вызывает MarkupBuilder.AddValue(LeafView.AsDouble())
1347     Выходит из ближайшего цикла или switch — break;
1348   Ветка ELeafType::Hex
1349     Выбор ветви — switch (LeafView.Leaf.Width)
1351       Ветка ELeafWidth::B8
1351         Вызывает MarkupBuilder.AddValue(FPrintFormatHex<uint8 >{LeafView.AsHex8()})
1351         Выходит из ближайшего цикла или switch — break;
1352       Ветка ELeafWidth::B16
1352         Вызывает MarkupBuilder.AddValue(FPrintFormatHex<uint16>{LeafView.AsHex16()})
1352         Выходит из ближайшего цикла или switch — break;
1353       Ветка ELeafWidth::B32
1353         Вызывает MarkupBuilder.AddValue(FPrintFormatHex<uint32>{LeafView.AsHex32()})
1353         Выходит из ближайшего цикла или switch — break;
1354       Ветка ELeafWidth::B64
1354         Вызывает MarkupBuilder.AddValue(FPrintFormatHex<uint64>{LeafView.AsHex64()})
1354         Выходит из ближайшего цикла или switch — break;
1356     Выходит из ближайшего цикла или switch — break;
1357   Ветка ELeafType::Enum
1358     Выбор ветви — switch (LeafView.Leaf.Width)
1360       Ветка ELeafWidth::B8
1360         Вызывает PrintLeafEnum<uint8 >(Id, LeafView)
1360         Выходит из ближайшего цикла или switch — break;
1361       Ветка ELeafWidth::B16
1361         Вызывает PrintLeafEnum<uint16>(Id, LeafView)
1361         Выходит из ближайшего цикла или switch — break;
1362       Ветка ELeafWidth::B32
1362         Вызывает PrintLeafEnum<uint32>(Id, LeafView)
1362         Выходит из ближайшего цикла или switch — break;
1363       Ветка ELeafWidth::B64
1363         Вызывает PrintLeafEnum<uint64>(Id, LeafView)
1363         Выходит из ближайшего цикла или switch — break;
1365     Выходит из ближайшего цикла или switch — break;
1366   Ветка ELeafType::Unicode
1367     Выбор ветви — switch (LeafView.Leaf.Width)
1369       Ветка ELeafWidth::B8
1369         Вызывает MarkupBuilder.AddValue(LeafView.AsChar8())
1369         Выходит из ближайшего цикла или switch — break;
1370       Ветка ELeafWidth::B16
1370         Вызывает MarkupBuilder.AddValue(LeafView.AsChar16())
1370         Выходит из ближайшего цикла или switch — break;
1371       Ветка ELeafWidth::B32
1371         Вызывает MarkupBuilder.AddValue(LeafView.AsChar32())
1371         Выходит из ближайшего цикла или switch — break;
1372       Ветка ELeafWidth::B64
1372         Вызывает check(false)
1372         Выходит из ближайшего цикла или switch — break;
1373     Операция — ;
1376 Вызывает PrintSchemaComment(LeafView.Leaf, LeafView.Enum)
```

<a id="sym-305219"></a>

## PlainProps::FMemberPrinter::PrintLeafEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1380 · function

```
void PlainProps::FMemberPrinter::PrintLeafEnum(FMemberId Id,FLeafView LeafView)
```

AST · строки 1380–1394

```
1382 Вызывает check(LeafView.Leaf.Type == ELeafType::Enum)
1384 Объявляет — T Value = LeafView.AsUnderlyingValue<T>();
1386 Объявляет — FEnumSchemaId EnumSchemaId = LeafView.Enum.Get();
1387 Объявляет — const FSchemaBatch& SchemaBatch = Ids.GetSchemas();
1388 Объявляет — const FEnumSchema& EnumSchema = ResolveEnumSchema(SchemaBatch, EnumSchemaId);
1390 Объявляет — TUtf8StringBuilder<64> Buffer;
1391 Вызывает PrintEnumValue(Buffer, Value, EnumSchema, Ids)
1393 Вызывает MarkupBuilder.AddValue(FUtf8StringView(Buffer))
```

<a id="sym-305220"></a>

## PlainProps::FMemberPrinter::PrintStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1396 · function

```
void PlainProps::FMemberPrinter::PrintStruct(FOptionalMemberId MemberId,FStructType StructType,FStructView StructView)
```

AST · строки 1396–1400

```
1398 Вызывает MarkupBuilder.BeginStruct(*FPrintId<128>(Ids, MemberId))
1399 Вызывает PrintMembersInternal(StructType, StructView, StructView.Schema.Resolve())
```

<a id="sym-305221"></a>

## PlainProps::FMemberPrinter::PrintRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1402 · function

```
void PlainProps::FMemberPrinter::PrintRange(FMemberId Id,FRangeType RangeType,const FRangeView & RangeView)
```

AST · строки 1402–1413

```
1404 Если (IsUnicodeString(RangeView))
1406   Вызывает PrintUnicodeRangeAsLeaf(Id, RangeType, RangeView)
1408 Иначе
1410   Вызывает MarkupBuilder.BeginRange(*FPrintId<128>(Ids, Id))
1411   Вызывает PrintRangeInternal(RangeType, RangeView)
```

<a id="sym-305222"></a>

## PlainProps::FMemberPrinter::PrintLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1415 · function

```
void PlainProps::FMemberPrinter::PrintLeaves(FUnpackedLeafType Leaf,const FLeafRangeView & LeafRange)
```

AST · строки 1415–1472

```
1417 Выбор ветви — switch (Leaf.Type)
1419   Ветка ELeafType::Bool
1420     Перебор — for (bool b : LeafRange.AsBools())
1420       Вызывает MarkupBuilder.AddItem(b)
1420     Выходит из ближайшего цикла или switch — break;
1421   Ветка ELeafType::IntS
1422     Выбор ветви — switch (Leaf.Width)
1424       Ветка ELeafWidth::B8
1424         Перебор — for (const int8& I : LeafRange.AsS8s())
1424           Вызывает MarkupBuilder.AddItem(I)
1424         Выходит из ближайшего цикла или switch — break;
1425       Ветка ELeafWidth::B16
1425         Перебор — for (const int16& I : LeafRange.AsS16s())
1425           Вызывает MarkupBuilder.AddItem(I)
1425         Выходит из ближайшего цикла или switch — break;
1426       Ветка ELeafWidth::B32
1426         Перебор — for (const int32& I : LeafRange.AsS32s())
1426           Вызывает MarkupBuilder.AddItem(I)
1426         Выходит из ближайшего цикла или switch — break;
1427       Ветка ELeafWidth::B64
1427         Перебор — for (const int64& I : LeafRange.AsS64s())
1427           Вызывает MarkupBuilder.AddItem(I)
1427         Выходит из ближайшего цикла или switch — break;
1429     Выходит из ближайшего цикла или switch — break;
1430   Ветка ELeafType::IntU
1431     Выбор ветви — switch (Leaf.Width)
1433       Ветка ELeafWidth::B8
1433         Перебор — for (const uint8& U : LeafRange.AsU8s())
1433           Вызывает MarkupBuilder.AddItem(U)
1433         Выходит из ближайшего цикла или switch — break;
1434       Ветка ELeafWidth::B16
1434         Перебор — for (const uint16& U : LeafRange.AsU16s())
1434           Вызывает MarkupBuilder.AddItem(U)
1434         Выходит из ближайшего цикла или switch — break;
1435       Ветка ELeafWidth::B32
1435         Перебор — for (const uint32& U : LeafRange.AsU32s())
1435           Вызывает MarkupBuilder.AddItem(U)
1435         Выходит из ближайшего цикла или switch — break;
1436       Ветка ELeafWidth::B64
1436         Перебор — for (const uint64& U : LeafRange.AsU64s())
1436           Вызывает MarkupBuilder.AddItem(U)
1436         Выходит из ближайшего цикла или switch — break;
1438     Выходит из ближайшего цикла или switch — break;
1439   Ветка ELeafType::Float
1440     Если (Leaf.Width == ELeafWidth::B32)
1442       Перебор — for (const float& f : LeafRange.AsFloats())
1442         Вызывает MarkupBuilder.AddItem(f)
1444     Иначе
1446       Вызывает check(Leaf.Width == ELeafWidth::B64)
1447       Перебор — for (const double& d : LeafRange.AsDoubles())
1447         Вызывает MarkupBuilder.AddItem(d)
1449     Выходит из ближайшего цикла или switch — break;
1450   Ветка ELeafType::Hex
1451     Выбор ветви — switch (Leaf.Width)
1453       Ветка ELeafWidth::B8
1453         Перебор — for (uint8 U : LeafRange.AsHex8s())
1453           Вызывает MarkupBuilder.AddItem(FPrintFormatHex<uint8> {U})
1453         Выходит из ближайшего цикла или switch — break;
1454       Ветка ELeafWidth::B16
1454         Перебор — for (uint16 U : LeafRange.AsHex16s())
1454           Вызывает MarkupBuilder.AddItem(FPrintFormatHex<uint16>{U})
1454         Выходит из ближайшего цикла или switch — break;
1455       Ветка ELeafWidth::B32
1455         Перебор — for (uint32 U : LeafRange.AsHex32s())
1455           Вызывает MarkupBuilder.AddItem(FPrintFormatHex<uint32>{U})
1455         Выходит из ближайшего цикла или switch — break;
1456       Ветка ELeafWidth::B64
1456         Перебор — for (uint64 U : LeafRange.AsHex64s())
1456           Вызывает MarkupBuilder.AddItem(FPrintFormatHex<uint64>{U})
1456         Выходит из ближайшего цикла или switch — break;
1458     Выходит из ближайшего цикла или switch — break;
1459   Ветка ELeafType::Enum
1460     Выбор ветви — switch (Leaf.Width)
1462       Ветка ELeafWidth::B8
1462         Вызывает PrintLeavesEnum<uint8 >(Leaf, LeafRange)
1462         Выходит из ближайшего цикла или switch — break;
1463       Ветка ELeafWidth::B16
1463         Вызывает PrintLeavesEnum<uint16>(Leaf, LeafRange)
1463         Выходит из ближайшего цикла или switch — break;
1464       Ветка ELeafWidth::B32
1464         Вызывает PrintLeavesEnum<uint32>(Leaf, LeafRange)
1464         Выходит из ближайшего цикла или switch — break;
1465       Ветка ELeafWidth::B64
1465         Вызывает PrintLeavesEnum<uint64>(Leaf, LeafRange)
1465         Выходит из ближайшего цикла или switch — break;
1467     Выходит из ближайшего цикла или switch — break;
1468   Ветка ELeafType::Unicode
1469     Вызывает checkf(LeafRange.Num() == 0, TEXT("Should have been handled by PrintUnicodeRangeAsLeaf"))
1470     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305223"></a>

## PlainProps::FMemberPrinter::PrintLeavesEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1475 · function

```
void PlainProps::FMemberPrinter::PrintLeavesEnum(FUnpackedLeafType Leaf,const FLeafRangeView & LeafRange)
```

AST · строки 1475–1487

```
1477 Объявляет — FEnumSchemaId EnumSchemaId = GetEnumSchemaId(LeafRange).Get();
1478 Объявляет — const FSchemaBatch& SchemaBatch = Ids.GetSchemas();
1479 Объявляет — const FEnumSchema& EnumSchema = ResolveEnumSchema(SchemaBatch, EnumSchemaId);
1481 Перебор — for (const T Value: LeafRange.AsUnderlyingValues<T>())
1483   Объявляет — TUtf8StringBuilder<128> Buffer;
1484   Вызывает PrintEnumValue(Buffer, Value, EnumSchema, Ids)
1485   Вызывает MarkupBuilder.AddItem(FUtf8StringView(Buffer))
```

<a id="sym-305224"></a>

## PlainProps::FMemberPrinter::PrintStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1489 · function

```
void PlainProps::FMemberPrinter::PrintStructs(FStructType StructType,const FStructRangeView & StructRange)
```

AST · строки 1489–1496

```
1491 Перебор — for (FStructView StructView : StructRange)
1493   Вызывает MarkupBuilder.BeginStruct()
1494   Вызывает PrintMembersInternal(StructType, StructView, StructView.Schema.Resolve())
```

<a id="sym-305225"></a>

## PlainProps::FMemberPrinter::PrintRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1498 · function

```
void PlainProps::FMemberPrinter::PrintRanges(FRangeType RangeType,const FNestedRangeView & NestedRange)
```

AST · строки 1498–1512

```
1500 Перебор — for (FRangeView RangeView : NestedRange)
1502   Если (IsUnicodeString(RangeView))
1504     Вызывает PrintUnicodeRangeAsLeaf(NoId, RangeType, RangeView)
1506   Иначе
1508     Вызывает MarkupBuilder.BeginRange()
1509     Вызывает PrintRangeInternal(RangeType, RangeView)
```

<a id="sym-305226"></a>

## PlainProps::FMemberPrinter::PrintMembersInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1514 · function

```
void PlainProps::FMemberPrinter::PrintMembersInternal(FStructType StructType,FStructView StructView,const FStructSchema & Schema)
```

AST · строки 1514–1551

```
1516 Объявляет — FMemberReader It(Schema, StructView.Values, StructView.Schema.Batch);
1518 Объявляет — const bool HasMembers = StructType.IsDynamic || It.HasMore();
1519 Если (HasMembers)
1521   Вызывает PrintSchemaComment(StructType, StructView.Schema.Id)
1524 Если (StructType.IsDynamic)
1526   Вызывает MarkupBuilder.AddLeaf(GLiterals.Dynamic, *FPrintId<128>(Ids, Schema.Type))
1528 Цикл с условием — while (It.HasMore())
1530   Объявляет — FOptionalMemberId Id = It.PeekName();
1531   Объявляет — FMemberType Type = It.PeekType();
1532   Выбор ветви — switch (Type.GetKind())
1534     Ветка EMemberKind::Leaf
1535       Вызывает PrintLeaf(Id.Get(), It.GrabLeaf())
1536       Выходит из ближайшего цикла или switch — break;
1537     Ветка EMemberKind::Struct
1538       Вызывает PrintStruct(Id, Type.AsStruct(), It.GrabStruct())
1539       Выходит из ближайшего цикла или switch — break;
1540     Ветка EMemberKind::Range
1541       Вызывает PrintRange(Id.Get(), Type.AsRange(), It.GrabRange())
1542       Выходит из ближайшего цикла или switch — break;
1545 Вызывает MarkupBuilder.EndStruct()
1547 Если (!HasMembers)
1549   Вызывает PrintSchemaComment(StructType, StructView.Schema.Id)
```

<a id="sym-305227"></a>

## PlainProps::FMemberPrinter::PrintRangeInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1553 · function

```
void PlainProps::FMemberPrinter::PrintRangeInternal(FRangeType RangeType,const FRangeView & RangeView)
```

AST · строки 1553–1579

```
1555 Объявляет — FRangeSchema Schema = GetSchema(RangeView);
1556 Если (RangeView.Num() > 0)
1558   Вызывает PrintSchemaComment(RangeType, Schema)
1561 Выбор ветви — switch (Schema.ItemType.GetKind())
1563   Ветка EMemberKind::Leaf
1564     Вызывает PrintLeaves(Schema.ItemType.AsLeaf(), RangeView.AsLeaves())
1565     Выходит из ближайшего цикла или switch — break;
1566   Ветка EMemberKind::Struct
1567     Вызывает PrintStructs(Schema.ItemType.AsStruct(), RangeView.AsStructs())
1568     Выходит из ближайшего цикла или switch — break;
1569   Ветка EMemberKind::Range
1570     Вызывает PrintRanges(Schema.ItemType.AsRange(), RangeView.AsRanges())
1571     Выходит из ближайшего цикла или switch — break;
1573 Вызывает MarkupBuilder.EndRange()
1575 Если (RangeView.Num() == 0)
1577   Вызывает PrintSchemaComment(RangeType, Schema)
```

<a id="sym-305228"></a>

## PlainProps::FMemberPrinter::IsUnicodeString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1581 · function

```
bool PlainProps::FMemberPrinter::IsUnicodeString(const FRangeView & RangeView)
```

AST · строки 1581–1585

```
1583 Объявляет — FMemberType Type = GetSchema(RangeView).ItemType;
1584 Возвращает RangeView.Num() > 0 && Type.IsLeaf() && Type.AsLeaf().Type == ELeafType::Unicode
```

<a id="sym-305229"></a>

## PlainProps::AddUnicodeRangeLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1588 · function

```
void PlainProps::AddUnicodeRangeLeaf(FMarkupBuilder & MarkupBuilder,FOptionalMemberId Id,TRangeView<RangeCharType> Range)
```

AST · строки 1588–1608

```
1590 Вызывает check(Range.Num() > 0)
1591 Объявляет — const CharType* Src = reinterpret_cast<const CharType*>(Range.begin());
1592 Объявляет — const int32 SrcLen = IntCastChecked<int32>(Range.Num());
1593 Объявляет — const int32 DstLen = FPlatformString::ConvertedLength<UTF8CHAR>(Src, SrcLen);
1594 Объявляет — TArray<UTF8CHAR, TInlineAllocator<1024>> Buf;
1595 Вызывает Buf.SetNumUninitialized(DstLen)
1596 Объявляет — UTF8CHAR* Dst = Buf.GetData();
1597 Объявляет — const UTF8CHAR* DstEnd = FPlatformString::Convert(Dst, DstLen, Src, SrcLen);
1598 Вызывает check(DstEnd)
1599 Вызывает check(DstEnd - Dst == DstLen)
1600 Если (Id)
1602   Вызывает MarkupBuilder.AddValue(FUtf8StringView(Dst, DstLen))
1604 Иначе
1606   Вызывает MarkupBuilder.AddItem(FUtf8StringView(Dst, DstLen))
```

<a id="sym-305230"></a>

## PlainProps::FMemberPrinter::PrintUnicodeRangeAsLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1610 · function

```
void PlainProps::FMemberPrinter::PrintUnicodeRangeAsLeaf(FOptionalMemberId Id,FRangeType RangeType,const FRangeView & RangeView)
```

AST · строки 1610–1631

```
1612 Вызывает check(IsUnicodeString(RangeView))
1614 Если (Id)
1616   Вызывает MarkupBuilder.AddId(*FPrintId<128>(Ids, Id))
1619 Объявляет — const FLeafRangeView LeafRange = RangeView.AsLeaves();
1620 Объявляет — const FUnpackedLeafType Leaf = GetSchema(RangeView).ItemType.AsLeaf();
1622 Выбор ветви — switch (Leaf.Width)
1624   Ветка ELeafWidth::B8
1624     Вызывает AddUnicodeRangeLeaf<UTF8CHAR >(MarkupBuilder, Id, LeafRange.AsUtf8())
1624     Выходит из ближайшего цикла или switch — break;
1625   Ветка ELeafWidth::B16
1625     Вызывает AddUnicodeRangeLeaf<UTF16CHAR>(MarkupBuilder, Id, LeafRange.AsUtf16())
1625     Выходит из ближайшего цикла или switch — break;
1626   Ветка ELeafWidth::B32
1626     Вызывает AddUnicodeRangeLeaf<UTF32CHAR>(MarkupBuilder, Id, LeafRange.AsUtf32())
1626     Выходит из ближайшего цикла или switch — break;
1627   Ветка ELeafWidth::B64
1627     Вызывает check(false)
1627     Выходит из ближайшего цикла или switch — break;
1628 Операция — ;
1630 Вызывает PrintSchemaComment(FRangeType(RangeType), GetSchema(RangeView))
```

<a id="sym-305231"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1635 · function

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FMemberId Name) const
```

Передаёт управление AppendString с аргументами Out, Name.Id. Сам вызов записан как отдельная инструкция.

AST · строки 1635–1638

```
1637 Вызывает AppendString(Out, Name.Id)
```

<a id="sym-305232"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1640 · function

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FOptionalMemberId Name) const
```

AST · строки 1640–1650

```
1642 Если (Name)
1644   Вызывает AppendString(Out, Name.Get().Id)
1646 Иначе
1648   Вызывает Out.Append(GLiterals.Super)
```

<a id="sym-305233"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1652 · function

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FScopeId Scope) const
```

AST · строки 1652–1665

```
1654 Если (Scope.IsFlat())
1656   Вызывает AppendString(Out, Scope.AsFlat().Name)
1658 Иначе
1658   Если (Scope)
1660     Объявляет — FNestedScope Nested = Resolve(Scope.AsNested());
1661     Вызывает AppendString(Out, Nested.Outer)
1662     Вызывает Out.AppendChar('.')
1663     Вызывает AppendString(Out, Nested.Inner.Name)
```

<a id="sym-305234"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1667 · function

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FTypenameId Typename) const
```

AST · строки 1667–1695

```
1669 Если (Typename.IsConcrete())
1671   Вызывает AppendString(Out, Typename.AsConcrete().Id)
1673 Иначе
1675   Объявляет — FParametricTypeView ParametricType = Resolve(Typename.AsParametric());
1676   Объявляет — TConstArrayView<FType> Parameters = ParametricType.GetParameters();
1678   Если (ParametricType.Name)
1680     Вызывает AppendString(Out, ParametricType.Name.Get().Id)
1683   Вызывает Out.AppendChar(ParametricType.Name ? '<' : '[')
1684   Перебор — for (FType Parameter : Parameters.LeftChop(1))
1686     Вызывает AppendString(Out, Parameter)
1687     Вызывает Out.AppendChar(',')
1689   Если (Parameters.Num() > 0)
1691     Вызывает AppendString(Out, Parameters.Last())
1693   Вызывает Out.AppendChar(ParametricType.Name ? '>' : ']')
```

<a id="sym-305235"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1697 · function

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FType Type) const
```

AST · строки 1697–1705

```
1699 Если (Type.Scope)
1701   Вызывает AppendString(Out, Type.Scope)
1702   Вызывает Out.AppendChar('.')
1704 Вызывает AppendString(Out, Type.Name)
```

<a id="sym-305236"></a>

## PlainProps::FIds::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1707 · function

```
void PlainProps::FIds::AppendString(FUtf8Builder & Out,FEnumId Name) const
```

AST · строки 1707–1710

```
1709 Вызывает AppendString(Out, Resolve(Name))
```

<a id="sym-305237"></a>

## PlainProps::FIds::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1712 · function

```
void PlainProps::FIds::AppendString(FUtf8Builder & Out,FStructId Name) const
```

AST · строки 1712–1715

```
1714 Вызывает AppendString(Out, Resolve(Name))
```

<a id="sym-305238"></a>

## PlainProps::FBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1717 · function

```
void PlainProps::FBatchIds::AppendString(FUtf8Builder & Out,FEnumSchemaId Name) const
```

AST · строки 1717–1720

```
1719 Вызывает AppendString(Out, Resolve(Name))
```

<a id="sym-305239"></a>

## PlainProps::FBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1722 · function

```
void PlainProps::FBatchIds::AppendString(FUtf8Builder & Out,FStructSchemaId Name) const
```

AST · строки 1722–1725

```
1724 Вызывает AppendString(Out, Resolve(Name))
```

<a id="sym-305240"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1729 · function

```
FString PlainProps::FDebugIds::Print(FNameId Name) const
```

AST · строки 1729–1741

```
1731 Объявляет — TUtf8StringBuilder<128> Out;
1732 Если (Name.Idx < Ids.NumNames())
1734   Вызывает Ids.AppendString(Out, Name)
1736 Иначе
1738   Операция — Out << GLiterals.Oob
1740 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305241"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1743 · function

```
FString PlainProps::FDebugIds::Print(FMemberId Name) const
```

AST · строки 1743–1755

```
1745 Объявляет — TUtf8StringBuilder<128> Out;
1746 Если (Name.Id.Idx < Ids.NumNames())
1748   Вызывает Ids.AppendString(Out, Name.Id)
1750 Иначе
1752   Операция — Out << GLiterals.Oob
1754 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305242"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1757 · function

```
FString PlainProps::FDebugIds::Print(FOptionalMemberId Name) const
```

AST · строки 1757–1769

```
1759 Объявляет — TUtf8StringBuilder<128> Out;
1760 Если (!Name || Name.Get().Id.Idx < Ids.NumNames())
1762   Вызывает Ids.AppendString(Out, Name)
1764 Иначе
1766   Операция — Out << GLiterals.Oob
1768 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305243"></a>

## PlainProps::IsValidScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1771 · function

```
const bool PlainProps::IsValidScope(FScopeId Scope,const FIds & Ids)
```

AST · строки 1771–1782

```
1773 Если (Scope.IsFlat())
1775   Возвращает Scope.AsFlat().Name.Idx < Ids.NumNames()
1777 Иначе
1777   Если (Scope)
1779     Возвращает Scope.AsNested().Idx < Ids.NumNestedScopes()
1781 Возвращает !Scope
```

<a id="sym-305244"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1784 · function

```
FString PlainProps::FDebugIds::Print(FScopeId Scope) const
```

AST · строки 1784–1796

```
1786 Объявляет — TUtf8StringBuilder<128> Out;
1787 Если (IsValidScope(Scope, Ids))
1789   Вызывает Ids.AppendString(Out, Scope)
1791 Иначе
1793   Операция — Out << GLiterals.Oob
1795 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305245"></a>

## PlainProps::IsValidTypename

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1798 · function

```
const bool PlainProps::IsValidTypename(FTypenameId Typename,const FIds & Ids)
```

AST · строки 1798–1805

```
1800 Если (Typename.IsConcrete())
1802   Возвращает Typename.AsConcrete().Id.Idx < Ids.NumNames()
1804 Возвращает Typename.AsParametric().Idx < Ids.NumNames()
```

<a id="sym-305246"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1807 · function

```
FString PlainProps::FDebugIds::Print(FTypenameId Typename) const
```

AST · строки 1807–1819

```
1809 Объявляет — TUtf8StringBuilder<128> Out;
1810 Если (IsValidTypename(Typename, Ids))
1812   Вызывает Ids.AppendString(Out, Typename)
1814 Иначе
1816   Операция — Out << GLiterals.Oob
1818 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305247"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1821 · function

```
FString PlainProps::FDebugIds::Print(FConcreteTypenameId Typename) const
```

AST · строки 1821–1824

```
1823 Возвращает Print(FTypenameId(Typename))
```

<a id="sym-305248"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1826 · function

```
FString PlainProps::FDebugIds::Print(FParametricTypeId Typename) const
```

AST · строки 1826–1829

```
1828 Возвращает Print(FTypenameId(Typename))
```

<a id="sym-305249"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1831 · function

```
FString PlainProps::FDebugIds::Print(FType Type) const
```

AST · строки 1831–1843

```
1833 Объявляет — TUtf8StringBuilder<128> Out;
1834 Если (IsValidScope(Type.Scope, Ids) && IsValidTypename(Type.Name, Ids))
1836   Вызывает Ids.AppendString(Out, Type)
1838 Иначе
1840   Операция — Out << GLiterals.Oob
1842 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305250"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1845 · function

```
FString PlainProps::FDebugIds::Print(FEnumId Name) const
```

AST · строки 1845–1857

```
1847 Объявляет — TUtf8StringBuilder<128> Out;
1848 Если (Name.Idx < Ids.NumEnums())
1850   Вызывает Ids.AppendString(Out, Name)
1852 Иначе
1854   Операция — Out << GLiterals.Oob
1856 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305251"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1859 · function

```
FString PlainProps::FDebugIds::Print(FStructId Name) const
```

AST · строки 1859–1871

```
1861 Объявляет — TUtf8StringBuilder<128> Out;
1862 Если (Name.Idx < Ids.NumStructs())
1864   Вызывает Ids.AppendString(Out, Name)
1866 Иначе
1868   Операция — Out << GLiterals.Oob
1870 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305252"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1873 · function

```
FString PlainProps::FDebugIds::Print(const FMemberSchema & Schema) const
```

AST · строки 1873–1878

```
1875 Объявляет — TUtf8StringBuilder<128> Out;
1876 Вызывает PrintMemberSchema(Out, Ids, Schema)
1877 Возвращает FString(FStringView(StringCast<TCHAR>(Out.GetData(), Out.Len())))
```

<a id="sym-305253"></a>

## PlainProps::PrintDiff

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1882 · function

```
void PlainProps::PrintDiff(FUtf8Builder & Out,const FIds & Ids,const FDiffPath & Diff)
```

AST · строки 1882–1916

```
1884 Вызывает check(Diff.Num())
1886 Перебор — for (FDiffNode Node : Diff)
1888   Вызывает Ids.AppendString(Out, Node.Name)
1889   Операция — Out << '.'
1891 Вызывает Out.RemoveSuffix(1)
1892 Операция — Out << ' '
1893 Операция — Out << '('
1894 Перебор — for (FDiffNode Node : Diff)
1896   Если (Node.Type.IsStruct())
1898     Вызывает Ids.AppendString(Out, Ids.Resolve(Node.Meta.Struct).Name)
1900   Иначе
1900     Если (Node.Type.IsRange())
1902       Вызывает Ids.AppendString(Out, FTypenameId(Node.Meta.Range.GetBindName()))
1904     Иначе
1904       Если (FOptionalEnumId Enum = Node.Meta.Leaf)
1906         Вызывает Ids.AppendString(Out, Ids.Resolve(Enum.Get()).Name)
1908       Иначе
1910         Операция — Out << ToString(ToLeafType(Node.Type.AsLeaf()))
1912   Операция — Out << ' '
1914 Вызывает Out.RemoveSuffix(1)
1915 Операция — Out << ')'
```

<a id="sym-305254"></a>

## PlainProps::PrintDiffs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1918 · function

```
void PlainProps::PrintDiffs(FUtf8Builder & Out,const FIds & Ids,TConstArrayView<FDiffPath> Diffs)
```

AST · строки 1918–1926

```
1920 Вызывает check(Diffs.Num())
1922 Перебор — for (const FDiffPath& Diff : Diffs)
1924   Вызывает PrintDiff(Out, Ids, Diff)
```

<a id="sym-305255"></a>

## PlainProps::PrintDiff

Plugins/Experimental/PlainProps/Source/Private/PlainPropsPrint.cpp, строка 1928 · function

```
void PlainProps::PrintDiff(FUtf8Builder & Out,const FBatchIds & Ids,const FReadDiffPath & Diff)
```

AST · строки 1928–1964

```
1930 Вызывает check(Diff.Num())
1932 Объявляет — bool bWasName = false;
1934 Если (Diff.Last().Struct)
1936   Вызывает Ids.AppendString(Out, Ids.Resolve(Diff.Last().Struct.Get()).Name)
1937   Записывает в bWasName значение true
1940 Перебор — for (FReadDiffNode Node : ReverseIterate(Diff))
1942   Если (Node.Name || Node.RangeIdx == ~uint64(0))
1944     Если (bWasName)
1946       Операция — Out << '.'
1948     Если (!Node.Name)
1950       Операция — Out << GLiterals.Super
1952     Иначе
1954       Вызывает Ids.AppendString(Out, Node.Name)
1956     Записывает в bWasName значение true
1958   Иначе
1958     Если (Node.Type.IsRange())
1960       Операция — Out << "[" << Node.RangeIdx << "]"
1961       Записывает в bWasName значение false
```

<a id="sym-305256"></a>

## PlainProps::FSchemaBatch::ValidateBounds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 16 · function

```
void PlainProps::FSchemaBatch::ValidateBounds(uint64 NumBytes) const
```

AST · строки 16–40

```
18 Объявляет — static constexpr uint32 Alignment = FMath::Max(alignof(FStructSchema), alignof(FEnumSchema));
19 Вызывает check(IsAligned(this, Alignment))
20 Вызывает check(sizeof(FSchemaBatch) + NumSchemas * sizeof(uint32) <= NestedScopesOffset)
21 Вызывает check(NestedScopesOffset + NumNestedScopes * sizeof(FNestedScope) + NumParametricTypes * sizeof(FParametricType) <= NumBytes)
23 Перебор — for (uint32 SchemaOffset : GetSchemaOffsets())
25   Вызывает check(SchemaOffset < NestedScopesOffset)
26   Вызывает check(IsAligned(SchemaOffset, Alignment))
29 Объявляет — uint32 NumParameters = 0;
30 Перебор — for (FParametricType ParametricType : GetParametricTypes())
32   Вызывает check(ParametricType.Parameters.Idx == NumParameters)
33   Вызывает check(ParametricType.Parameters.NumParameters > 0)
34   Обновляет NumParameters операцией += с ParametricType.Parameters.NumParameters
37 Объявляет — const void* ExpectedEnd = GetFirstParameter() + NumParameters;
38 Объявляет — const void* ActualEnd = reinterpret_cast<const uint8*>(this) + NumBytes;
39 Вызывает check(ExpectedEnd == ActualEnd)
```

<a id="sym-305257"></a>

## PlainProps::FReadSchemaRegistry::FReadSchemaRegistry

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 50 · function

```
PlainProps::FReadSchemaRegistry::FReadSchemaRegistry()
```

AST · строки 50–53

```
52 Вызывает DbgVis::AssignReadSchemasDebuggingState(reinterpret_cast<DbgVis::FSchemaBatch**>(Slots))
```

<a id="sym-305258"></a>

## PlainProps::FReadSchemaRegistry::Mount

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 55 · function

```
FSchemaBatchId PlainProps::FReadSchemaRegistry::Mount(const FSchemaBatch * Batch)
```

AST · строки 55–73

```
57 Объявляет — const uint32 Count = Counter.fetch_add(1, std::memory_order_relaxed);
58 Цикл — for (uint32 BaseIdx = 0; BaseIdx < FReadSchemaRegistry::Capacity; ++BaseIdx)
60   Объявляет — uint32 Idx = (Count + BaseIdx) % FReadSchemaRegistry::Capacity;
61   Объявляет — const FSchemaBatch* Null = nullptr;
62   Если (Slots[Idx].load(std::memory_order_relaxed) == nullptr && Slots[Idx].compare_exchange_strong(Null, Batch, std::memory_order_acq_rel))
65     Объявляет — FSchemaBatchId Out;
66     Записывает в Out.Idx значение static_cast<uint16>(Idx)
67     Возвращает Out
71 Вызывает checkf(false, TEXT("Exceeded fixed limit of 65536 simulatenous read batches"))
72 Цикл с условием — while (true)
72   Операция — ;
```

<a id="sym-305259"></a>

## PlainProps::FReadSchemaRegistry::Unmount

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 75 · function

```
const FSchemaBatch * PlainProps::FReadSchemaRegistry::Unmount(FSchemaBatchId Id)
```

AST · строки 75–80

```
77 Объявляет — const FSchemaBatch* Batch = &Get(Id);
78 Вызывает verify(Slots[Id.Idx].compare_exchange_strong(Batch, nullptr, std::memory_order_acq_rel))
79 Возвращает Batch
```

<a id="sym-305260"></a>

## PlainProps::FReadSchemaRegistry::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 82 · function

```
const FSchemaBatch & PlainProps::FReadSchemaRegistry::Get(FSchemaBatchId Id) const
```

Границы Ctags · строки 82–87

```
84 Объявляет — const FSchemaBatch* Batch = Slots[Id.Idx].load(std::memory_order_relaxed);
85 Вызывает check(Batch)
86 Возвращает *Batch
```

<a id="sym-305261"></a>

## PlainProps::ValidateSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 91 · function

```
const FSchemaBatch * PlainProps::ValidateSchemas(FMemoryView Schemas)
```

AST · строки 91–96

```
93 Объявляет — const FSchemaBatch* Batch = reinterpret_cast<const FSchemaBatch*>(Schemas.GetData());
94 Вызывает Batch->ValidateBounds(Schemas.GetSize())
95 Возвращает Batch
```

<a id="sym-305262"></a>

## PlainProps::MountReadSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 98 · function

```
FSchemaBatchId PlainProps::MountReadSchemas(const FSchemaBatch * Batch)
```

Возвращает результат GReadSchemas.Mount с аргументами Batch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает GReadSchemas.Mount(Batch)
```

<a id="sym-305263"></a>

## PlainProps::UnmountReadSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 103 · function

```
const FSchemaBatch * PlainProps::UnmountReadSchemas(FSchemaBatchId Id)
```

Возвращает результат GReadSchemas.Unmount с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает GReadSchemas.Unmount(Id)
```

<a id="sym-305264"></a>

## PlainProps::NumStructSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 108 · function

```
uint32 PlainProps::NumStructSchemas(FSchemaBatchId Batch)
```

AST · строки 108–111

```
110 Возвращает GReadSchemas.Get(Batch).NumStructSchemas
```

<a id="sym-305265"></a>

## PlainProps::GetReadSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 113 · function

```
const FSchemaBatch & PlainProps::GetReadSchemas(FSchemaBatchId Batch)
```

Возвращает результат GReadSchemas.Get с аргументами Batch. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–116

```
115 Возвращает GReadSchemas.Get(Batch)
```

<a id="sym-305266"></a>

## PlainProps::ResolveStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 118 · function

```
const FStructSchema & PlainProps::ResolveStructSchema(FSchemaBatchId Batch,FStructSchemaId Schema)
```

Границы Ctags · строки 118–121

```
120 Возвращает ResolveStructSchema(GReadSchemas.Get(Batch), Schema)
```

<a id="sym-305267"></a>

## PlainProps::ResolveEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 123 · function

```
const FEnumSchema & PlainProps::ResolveEnumSchema(FSchemaBatchId Batch,FEnumSchemaId Schema)
```

Границы Ctags · строки 123–126

```
125 Возвращает ResolveEnumSchema(GReadSchemas.Get(Batch), Schema)
```

<a id="sym-305268"></a>

## PlainProps::ResolveUntranslatedNestedScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 128 · function

```
FNestedScope PlainProps::ResolveUntranslatedNestedScope(FSchemaBatchId Batch,FNestedScopeId Id)
```

AST · строки 128–131

```
130 Возвращает ResolveNestedScope(GReadSchemas.Get(Batch), Id)
```

<a id="sym-305269"></a>

## PlainProps::ResolveUntranslatedParametricType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 133 · function

```
FParametricTypeView PlainProps::ResolveUntranslatedParametricType(FSchemaBatchId Batch,FParametricTypeId Id)
```

AST · строки 133–136

```
135 Возвращает ResolveParametricType(GReadSchemas.Get(Batch), Id)
```

<a id="sym-305270"></a>

## PlainProps::FRangeView::AsLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 140 · function

```
FLeafRangeView PlainProps::FRangeView::AsLeaves() const
```

AST · строки 140–146

```
142 Объявляет — FUnpackedLeafType Leaf = Schema.ItemType.AsLeaf();
143 Объявляет — FOptionalEnumSchemaId EnumId = static_cast<FOptionalEnumSchemaId>(Schema.InnermostSchema);
144 Объявляет — const uint8* Data = static_cast<const uint8*>(Values.GetData());
145 Возвращает {Leaf, Schema.Batch, EnumId, NumItems, Data }
```

<a id="sym-305271"></a>

## PlainProps::FRangeView::AsStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 148 · function

```
FStructRangeView PlainProps::FRangeView::AsStructs() const
```

AST · строки 148–153

```
150 Вызывает check(IsStructRange())
151 Объявляет — FStructSchemaId Id = static_cast<FStructSchemaId>(Schema.InnermostSchema.Get());
152 Возвращает {NumItems, Values, {Id, Schema.Batch}}
```

<a id="sym-305272"></a>

## PlainProps::FRangeView::AsRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 155 · function

```
FNestedRangeView PlainProps::FRangeView::AsRanges() const
```

AST · строки 155–159

```
157 Вызывает check(IsNestedRange())
158 Возвращает {NumItems, Values, Schema}
```

<a id="sym-305273"></a>

## PlainProps::FNestedRangeIterator::operator *

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 163 · function

```
FRangeView PlainProps::FNestedRangeIterator::operator *() const
```

AST · строки 163–174

```
165 Объявляет — FByteReader PeekBytes = ByteIt;
166 Объявляет — FBitCacheReader PeekBits = BitIt;
168 Объявляет — FRangeView Out;
169 Записывает в Out.Schema значение { Schema.NestedItemTypes[0], Schema.Batch, Schema.InnermostSchema, /* Only valid for nested ranges */ Schema.NestedItemTypes + 1 }
170 Записывает в Out.NumItems значение GrabRangeNum(Schema.ItemType.AsRange().MaxSize, /* in-out */ PeekBytes, /* in-out */ PeekBits)
171 Записывает в Out.Values значение GrabRangeValues(Out.NumItems, Schema.NestedItemTypes[0], /* in-out */ PeekBytes)
173 Возвращает Out
```

<a id="sym-305274"></a>

## PlainProps::FNestedRangeIterator::operator ++

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 176 · function

```
void PlainProps::FNestedRangeIterator::operator ++()
```

AST · строки 176–180

```
178 Объявляет — uint64 Num = GrabRangeNum(Schema.ItemType.AsRange().MaxSize, /* in-out */ ByteIt, /* in-out */ BitIt);
179 Операция — (void)GrabRangeValues(Num, Schema.NestedItemTypes[0], /* in-out */ ByteIt)
```

<a id="sym-305275"></a>

## PlainProps::FMemberReader::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 184 · function

```
const FMemberType * PlainProps::FMemberReader::GetMemberTypes() const
```

Возвращает результат FStructSchema::GetMemberTypes с аргументами Footer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает FStructSchema::GetMemberTypes(Footer)
```

<a id="sym-305276"></a>

## PlainProps::FMemberReader::GetRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 185 · function

```
const FMemberType * PlainProps::FMemberReader::GetRangeTypes() const
```

Возвращает результат FStructSchema::GetRangeTypes с аргументами Footer, NumMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает FStructSchema::GetRangeTypes(Footer, NumMembers)
```

<a id="sym-305277"></a>

## PlainProps::FMemberReader::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 186 · function

```
const FSchemaId * PlainProps::FMemberReader::GetInnerSchemas() const
```

Возвращает результат FStructSchema::GetInnerSchemas с аргументами Footer, NumMembers, NumRangeTypes, NumMembers - UsesSuper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает FStructSchema::GetInnerSchemas(Footer, NumMembers, NumRangeTypes, NumMembers - UsesSuper)
```

<a id="sym-305278"></a>

## PlainProps::FMemberReader::GetMemberNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 187 · function

```
const FMemberId * PlainProps::FMemberReader::GetMemberNames() const
```

Возвращает результат FStructSchema::GetMemberNames с аргументами Footer, NumMembers, NumRangeTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает FStructSchema::GetMemberNames(Footer, NumMembers, NumRangeTypes)
```

<a id="sym-305279"></a>

## PlainProps::FMemberReader::FMemberReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 189 · function

```
PlainProps::FMemberReader::FMemberReader(const FStructSchema & Schema,FByteReader Values,FSchemaBatchId InBatch)
```

AST · строки 189–211

```
190 Инициализирует — : Footer(Schema.Footer) , Batch(InBatch) , IsSparse(!Schema.IsDense) , UsesSuper(PlainProps::UsesSuper(Schema.Inheritance)) , NumMembers(Schema.NumMembers) , NumRangeTypes(Schema.NumRangeTypes) , InnerSchemaIdx(SkipDeclaredSuperSchema(Schema.Inheritance)) , ValueIt(Values) #if DO_CHECK , NumInnerSchemas(Schema.NumInnerSchemas)
202 Ветка препроцессора — #if DO_CHECK
203   Вызывает check(InnerSchemaIdx <= NumInnerSchemas)
205 Вызывает checkf(NumRangeTypes != 0xFFFFu, TEXT("GrabRangeTypes() doesn't check for wrap-around"))
207 Если (IsSparse)
209   Вызывает SkipMissingSparseMembers()
```

<a id="sym-305280"></a>

## PlainProps::FMemberReader::PeekName

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 213 · function

```
FOptionalMemberId PlainProps::FMemberReader::PeekName() const
```

AST · строки 213–217

```
215 Объявляет — int32 MemberNameIdx = MemberIdx - UsesSuper;
216 Возвращает MemberNameIdx >= 0 ? ToOptional(GetMemberNames()[MemberNameIdx]) : NoId
```

<a id="sym-305281"></a>

## PlainProps::FMemberReader::PeekNameUnchecked

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 219 · function

```
FMemberId PlainProps::FMemberReader::PeekNameUnchecked() const
```

AST · строки 219–223

```
221 Объявляет — int32 MemberNameIdx = MemberIdx - UsesSuper;
222 Возвращает GetMemberNames()[MemberNameIdx]
```

<a id="sym-305282"></a>

## PlainProps::FMemberReader::PeekKind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 225 · function

```
EMemberKind PlainProps::FMemberReader::PeekKind() const
```

AST · строки 225–228

```
227 Возвращает PeekType().GetKind()
```

<a id="sym-305283"></a>

## PlainProps::FMemberReader::PeekType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 230 · function

```
FMemberType PlainProps::FMemberReader::PeekType() const
```

AST · строки 230–234

```
232 Вызывает check(HasMore())
233 Возвращает GetMemberTypes()[MemberIdx]
```

<a id="sym-305284"></a>

## PlainProps::FMemberReader::AdvanceToNextMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 236 · function

```
void PlainProps::FMemberReader::AdvanceToNextMember()
```

AST · строки 236–243

```
238 Операция — ++MemberIdx
239 Если (IsSparse)
241   Вызывает SkipMissingSparseMembers()
```

<a id="sym-305285"></a>

## PlainProps::FMemberReader::SkipMissingSparseMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 245 · function

```
void PlainProps::FMemberReader::SkipMissingSparseMembers()
```

AST · строки 245–255

```
248 Цикл с условием — while (MemberIdx < NumMembers && GrabBit())
250   Объявляет — FMemberType Type = GetMemberTypes()[MemberIdx];
251   Объявляет — FMemberType InnermostType = Type.IsRange() ? /* advances RangeTypeIdx */ GrabRangeTypes().Last() : Type;
252   Вызывает SkipSchema(InnermostType)
253   Операция — ++MemberIdx
```

<a id="sym-305286"></a>

## PlainProps::FMemberReader::SkipSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 257 · function

```
void PlainProps::FMemberReader::SkipSchema(FMemberType InnermostType)
```

AST · строки 257–271

```
259 Если (InnermostType.IsStruct())
261   Обновляет InnerSchemaIdx операцией += с !InnermostType.AsStruct().IsDynamic
263 Иначе
265   Обновляет InnerSchemaIdx операцией += с InnermostType.AsLeaf().Type == ELeafType::Enum
268 Ветка препроцессора — #if DO_CHECK
269   Вызывает check(InnerSchemaIdx <= NumInnerSchemas)
```

<a id="sym-305287"></a>

## PlainProps::FMemberReader::GrabInnerSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 273 · function

```
FSchemaId PlainProps::FMemberReader::GrabInnerSchema()
```

AST · строки 273–280

```
275 Ветка препроцессора — #if DO_CHECK
276   Вызывает check(InnerSchemaIdx < NumInnerSchemas)
278 Объявляет — uint32 Idx = InnerSchemaIdx++;
279 Возвращает GetInnerSchemas()[Idx]
```

<a id="sym-305288"></a>

## PlainProps::FMemberReader::GrabStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 282 · function

```
FStructSchemaId PlainProps::FMemberReader::GrabStructSchema(FStructType Type)
```

AST · строки 282–286

```
284 Возвращает Type.IsDynamic ? FStructSchemaId { ValueIt.Grab<uint32>() } : static_cast<FStructSchemaId&&>(GrabInnerSchema())
```

<a id="sym-305289"></a>

## PlainProps::FMemberReader::GrabRangeSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 288 · function

```
FOptionalSchemaId PlainProps::FMemberReader::GrabRangeSchema(FMemberType InnermostType)
```

AST · строки 288–297

```
290 Если (InnermostType.IsStruct())
292   Возвращает FOptionalSchemaId(GrabStructSchema(InnermostType.AsStruct()))
295 Объявляет — ELeafType Type = InnermostType.AsLeaf().Type;
296 Возвращает Type == ELeafType::Enum ? FOptionalSchemaId(GrabEnumSchema()) : NoId
```

<a id="sym-305290"></a>

## PlainProps::FMemberReader::GrabLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 299 · function

```
FLeafView PlainProps::FMemberReader::GrabLeaf()
```

AST · строки 299–316

```
301 Объявляет — FLeafView Out = { PeekType().AsLeaf(), Batch };
302 Записывает в Out.Enum значение Out.Leaf.Type == ELeafType::Enum ? GrabEnumSchema() : FEnumSchemaId{}
304 Если (Out.Leaf.Type == ELeafType::Bool)
306   Записывает в Out.Value.bValue значение GrabBit()
308 Иначе
310   Записывает в Out.Value.Ptr значение ValueIt.GrabBytes(SizeOf(Out.Leaf.Width))
313 Вызывает AdvanceToNextMember()
315 Возвращает Out
```

<a id="sym-305291"></a>

## PlainProps::FMemberReader::GrabStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 318 · function

```
FStructView PlainProps::FMemberReader::GrabStruct()
```

AST · строки 318–328

```
320 Вызывает check(HasMore())
321 Объявляет — FStructType Type = PeekType().AsStruct();
322 Объявляет — FStructSchemaId Struct = Type.IsDynamic ? FStructSchemaId{ ValueIt.Grab<uint32>() } : GrabStructSchema(Type);
323 Объявляет — FMemoryView Values = ValueIt.GrabSkippableSlice();
325 Вызывает AdvanceToNextMember()
327 Возвращает { { Struct, Batch }, FByteReader(Values) }
```

<a id="sym-305292"></a>

## PlainProps::FMemberReader::GrabRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 330 · function

```
TConstArrayView<FMemberType> PlainProps::FMemberReader::GrabRangeTypes()
```

AST · строки 330–333

```
332 Возвращает GrabInnerRangeTypes(MakeArrayView(GetRangeTypes(), NumRangeTypes), /* in-out */ RangeTypeIdx)
```

<a id="sym-305293"></a>

## PlainProps::FMemberReader::GrabRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 335 · function

```
FRangeView PlainProps::FMemberReader::GrabRange()
```

AST · строки 335–351

```
337 Вызывает check(HasMore())
339 Объявляет — FMemberTypeRange RangeTypes = GrabRangeTypes();
340 Объявляет — FRangeView Out;
341 Записывает в Out.Schema.Batch значение Batch
342 Записывает в Out.Schema.InnermostSchema значение GrabRangeSchema(RangeTypes.Last())
343 Записывает в Out.Schema.ItemType значение RangeTypes[0]
344 Записывает в Out.Schema.NestedItemTypes значение RangeTypes.Num() > 1 ? &RangeTypes[1] : nullptr
345 Записывает в Out.NumItems значение GrabRangeNum(PeekType().AsRange().MaxSize, /* in-out */ ValueIt, /* in-out */ Bits)
346 Записывает в Out.Values значение GrabRangeValues(Out.NumItems, Out.Schema.ItemType, /* in-out */ ValueIt)
348 Вызывает AdvanceToNextMember()
350 Возвращает Out
```

<a id="sym-305294"></a>

## PlainProps::FMemberReader::SkipMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 360 · function

```
void PlainProps::FMemberReader::SkipMember()
```

AST · строки 360–368

```
362 Выбор ветви — switch (PeekKind())
364   Ветка EMemberKind::Leaf
364     Операция — (void)GrabLeaf()
364     Выходит из ближайшего цикла или switch — break;
365   Ветка EMemberKind::Struct
365     Операция — (void)GrabStruct()
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EMemberKind::Range
366     Операция — (void)GrabRange()
366     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305295"></a>

## PlainProps::FMemberReader::GrabLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 370 · function

```
void PlainProps::FMemberReader::GrabLeaves(void * Out,uint32 Num,SIZE_T Size)
```

AST · строки 370–405

```
372 Вызывает checkSlow(Num)
373 Вызывает check(MemberIdx + Num <= NumMembers)
374 Объявляет — const FMemberType* Types = GetMemberTypes() + MemberIdx;
375 Объявляет — FLeafType Leaf = Types[0].AsLeaf();
376 Вызывает checkSlow(Leaf.Type != ELeafType::Enum)
377 Вызывает checkSlow(SizeOf(Leaf.Width) == Size)
378 Перебор — for (FMemberType Type : MakeArrayView(Types + 1, Num - 1))
380   Вызывает check(Type == Types[0])
384 Если (IsSparse)
386   Объявляет — uint8* OutIt = static_cast<uint8*>(Out);
387   Цикл — for (uint8* OutLast = OutIt + Num * Size - Size; OutIt != OutLast; OutIt += Size)
389     Вызывает FMemory::Memcpy(OutIt, ValueIt.GrabBytes(Size), Size)
390     Объявляет — bool bSkip = GrabBit();
391     Вызывает check(!bSkip)
394   Вызывает FMemory::Memcpy(OutIt, ValueIt.GrabBytes(Size), Size)
396   Обновляет MemberIdx операцией += с Num
397   Вызывает SkipMissingSparseMembers()
399 Иначе
401   Объявляет — const SIZE_T NumBytes = Num * Size;
402   Вызывает FMemory::Memcpy(Out, ValueIt.GrabBytes(NumBytes), NumBytes)
403   Обновляет MemberIdx операцией += с Num
```

<a id="sym-305296"></a>

## PlainProps::TryGrabSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 409 · function

```
TOptional<FStructView> PlainProps::TryGrabSuper(FMemberReader & Members)
```

AST · строки 409–417

```
411 Если (Members.HasMore() && IsSuper(Members.PeekType()))
413   Возвращает Members.GrabStruct()
416 Возвращает NullOpt
```

<a id="sym-305297"></a>

## PlainProps::FFlatMemberReader::FReader::FReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 419 · function

```
PlainProps::FFlatMemberReader::FReader::FReader(FStructView Struct)
```

Границы Ctags · строки 419–422

```
422 Пустое тело функции.
```

<a id="sym-305298"></a>

## PlainProps::FFlatMemberReader::FFlatMemberReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 425 · function

```
PlainProps::FFlatMemberReader::FFlatMemberReader(FStructView Struct)
```

AST · строки 425–433

```
427 Вызывает Lineage.Emplace(Struct)
428 Цикл с условием — while (TOptional<FStructView> Super = TryGrabSuper(Lineage.Last()))
430   Вызывает Lineage.Emplace(*Super)
432 Записывает в It значение &Lineage.Last()
```

<a id="sym-305299"></a>

## PlainProps::FBatchIds::FBatchIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 437 · function

```
PlainProps::FBatchIds::FBatchIds(FSchemaBatchId Batch)
```

AST · строки 437–437

```
437 Инициализирует — : Schemas(GReadSchemas.Get(Batch)), BatchId(Batch)
437 Пустое тело функции.
```

<a id="sym-305300"></a>

## PlainProps::FBatchIds::NumEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 438 · function

```
uint32 PlainProps::FBatchIds::NumEnums() const
```

AST · строки 438–438

```
438 Возвращает Schemas.NumSchemas - Schemas.NumStructSchemas
```

<a id="sym-305301"></a>

## PlainProps::FBatchIds::NumStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 439 · function

```
uint32 PlainProps::FBatchIds::NumStructs() const
```

AST · строки 439–439

```
439 Возвращает Schemas.NumStructSchemas
```

<a id="sym-305302"></a>

## PlainProps::FBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 440 · function

```
FType PlainProps::FBatchIds::Resolve(FEnumSchemaId Id) const
```

AST · строки 440–440

```
440 Возвращает ResolveEnumSchema(Schemas, Id).Type
```

<a id="sym-305303"></a>

## PlainProps::FBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 441 · function

```
FType PlainProps::FBatchIds::Resolve(FStructSchemaId Id) const
```

AST · строки 441–441

```
441 Возвращает ResolveStructSchema(Schemas, Id).Type
```

<a id="sym-305304"></a>

## PlainProps::FStableBatchIds::NumNestedScopes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 443 · function

```
uint32 PlainProps::FStableBatchIds::NumNestedScopes() const
```

AST · строки 443–443

```
443 Возвращает Schemas.NumNestedScopes
```

<a id="sym-305305"></a>

## PlainProps::FStableBatchIds::NumParametricTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 444 · function

```
uint32 PlainProps::FStableBatchIds::NumParametricTypes() const
```

AST · строки 444–444

```
444 Возвращает Schemas.NumParametricTypes
```

<a id="sym-305306"></a>

## PlainProps::FStableBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 445 · function

```
FNestedScope PlainProps::FStableBatchIds::Resolve(FNestedScopeId Id) const
```

Возвращает результат ResolveNestedScope с аргументами Schemas, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает ResolveNestedScope(Schemas, Id)
```

<a id="sym-305307"></a>

## PlainProps::FStableBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsRead.cpp, строка 446 · function

```
FParametricTypeView PlainProps::FStableBatchIds::Resolve(FParametricTypeId Id) const
```

Возвращает результат ResolveParametricType с аргументами Schemas, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает ResolveParametricType(Schemas, Id)
```

<a id="sym-305308"></a>

## PlainProps::FBaseline::FBaseline

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 16 · function

```
PlainProps::FBaseline::FBaseline(FDefaultLink * Chain UE_LIFETIMEBOUND,int32 Num)
```

Границы Ctags · строки 16–27

```
19 Вызывает check(Num >= 2)
20 Перебор — for (FDefaultLink& Link : MakeArrayView(Chain, Num))
22   Вызывает checkSlow(!(Link.Ptr & TagBit))
26 Обновляет Chain[Num - 1].Ptr операцией |= с TagBit
```

<a id="sym-305309"></a>

## PlainProps::GetBit

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 29 · function

```
uint64 PlainProps::GetBit(uint8 Byte,uint8 BitIdx)
```

AST · строки 29–32

```
31 Возвращает (Byte >> BitIdx) & 1
```

<a id="sym-305310"></a>

## PlainProps::SaveLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 34 · function

```
uint64 PlainProps::SaveLeaf(const uint8 * Member,FUnpackedLeafBindType Leaf)
```

AST · строки 34–66

```
36 Ветка препроцессора — #if DO_CHECK
37   Если (Leaf.Type == ELeafBindType::Float)
39     Выбор ветви — switch (Leaf.Width)
41       Ветка ELeafWidth::B32
41         Возвращает ValueCast(*reinterpret_cast<const float*>(Member))
42       Ветка ELeafWidth::B64
42         Возвращает ValueCast(*reinterpret_cast<const double*>(Member))
43       Ветка default
43         Вызывает check(false)
43         Возвращает 0
49 Если (Leaf.Type == ELeafBindType::BitfieldBool)
51   Возвращает GetBit(*Member, Leaf.BitfieldIdx)
53 Иначе
56   Выбор ветви — switch (Leaf.Width)
58     Ветка ELeafWidth::B8
58       Возвращает *Member
59     Ветка ELeafWidth::B16
59       Возвращает *reinterpret_cast<const uint16*>(Member)
60     Ветка ELeafWidth::B32
60       Возвращает *reinterpret_cast<const uint32*>(Member)
61     Ветка ELeafWidth::B64
61       Возвращает *reinterpret_cast<const uint64*>(Member)
64 Вызывает check(false)
65 Возвращает uint64(0)
```

<a id="sym-305311"></a>

## PlainProps::FLeafRangeSaver::FLeafRangeSaver

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 74 · function

```
PlainProps::FLeafRangeSaver::FLeafRangeSaver(FScratchAllocator & Scratch,uint64 Num,SIZE_T LeafSize)
```

AST · строки 74–78

```
75 Инициализирует — : Out(FBuiltRange::Create(Scratch, Num, LeafSize)) , OutIt(Out->Data) , OutEnd(OutIt + Num * LeafSize)
78 Пустое тело функции.
```

<a id="sym-305312"></a>

## PlainProps::FLeafRangeSaver::Append

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 80 · function

```
void PlainProps::FLeafRangeSaver::Append(FExistingItemSlice Slice,uint32 Stride,SIZE_T LeafSize,const FSaveContext &)
```

AST · строки 80–85

```
82 Вызывает check(OutIt + Slice.Num * LeafSize <= OutEnd)
83 Вызывает FMemory::Memcpy(OutIt, Slice.Data, Slice.Num * LeafSize)
84 Обновляет OutIt операцией += с Slice.Num * LeafSize
```

<a id="sym-305313"></a>

## PlainProps::FLeafRangeSaver::Finish

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 87 · function

```
FBuiltRange * PlainProps::FLeafRangeSaver::Finish()
```

AST · строки 87–91

```
89 Вызывает check(OutIt == OutEnd)
90 Возвращает Out
```

<a id="sym-305314"></a>

## PlainProps::TStridingLeafRangeSaver::TStridingLeafRangeSaver

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 97 · function

```
PlainProps::TStridingLeafRangeSaver::TStridingLeafRangeSaver(FScratchAllocator & Scratch,uint64 Num,SIZE_T)
```

AST · строки 97–97

```
97 Инициализирует — : FLeafRangeSaver(Scratch, Num, LeafSize)
97 Пустое тело функции.
```

<a id="sym-305315"></a>

## PlainProps::TStridingLeafRangeSaver::Append

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 99 · function

```
void PlainProps::TStridingLeafRangeSaver::Append(FExistingItemSlice Slice,uint32 Stride,SIZE_T,const FSaveContext &)
```

AST · строки 99–107

```
101 Объявляет — uint8* Dst = OutIt;
102 Цикл — for (const uint8* Src = static_cast<const uint8*>(Slice.Data), *SrcEnd = Src + Slice.Num * Stride; Src != SrcEnd; Src += Stride, Dst += LeafSize)
104   Вызывает FMemory::Memcpy(Dst, Src, LeafSize)
106 Записывает в OutIt значение Dst
```

<a id="sym-305316"></a>

## PlainProps::TNonLeafRangeSaver::TNonLeafRangeSaver

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 119 · function

```
PlainProps::TNonLeafRangeSaver::TNonLeafRangeSaver(FScratchAllocator & Scratch,uint64 Num,ItemSchemaType)
```

AST · строки 119–122

```
120 Инициализирует — : Out(FBuiltRange::Create(Scratch, Num, sizeof(BuiltItemType))) , It(reinterpret_cast<BuiltItemType*>(Out->Data))
122 Пустое тело функции.
```

<a id="sym-305317"></a>

## PlainProps::TNonLeafRangeSaver::Append

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 124 · function

```
void PlainProps::TNonLeafRangeSaver::Append(FExistingItemSlice Slice,uint32 Stride,ItemSchemaType Schema,const FSaveContext & OuterCtx)
```

AST · строки 124–131

```
126 Вызывает check(It + Slice.Num <= reinterpret_cast<BuiltItemType*>(Out->Data) + Out->Num)
127 Цикл — for (uint64 Idx = 0; Idx < Slice.Num; ++Idx)
129   Записывает в *It++ значение SaveRangeItem(Slice.At(Idx, Stride), Schema, OuterCtx)
```

<a id="sym-305318"></a>

## PlainProps::TNonLeafRangeSaver::Finish

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 133 · function

```
FBuiltRange * PlainProps::TNonLeafRangeSaver::Finish()
```

AST · строки 133–137

```
135 Вызывает check(It == reinterpret_cast<BuiltItemType*>(Out->Data) + Out->Num)
136 Возвращает Out
```

<a id="sym-305319"></a>

## PlainProps::SaveRangeItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 154 · function

```
FBuiltRange * PlainProps::SaveRangeItems(FSaveRangeContext & ReadCtx,const IItemRangeBinding & Binding,const FSaveContext & OuterCtx,InnerContextType InnerCtx)
```

AST · строки 154–172

```
156 Объявляет — const uint64 NumTotal = ReadCtx.Items.NumTotal;
157 Объявляет — SaverType Saver(OuterCtx.Scratch, NumTotal, InnerCtx);
158 Цикл с условием — while (true)
160   Вызывает check(ReadCtx.Items.Slice.Num > 0)
161   Вызывает Saver.Append(ReadCtx.Items.Slice, ReadCtx.Items.Stride, InnerCtx, OuterCtx)
163   Обновляет ReadCtx.Request.NumRead операцией += с ReadCtx.Items.Slice.Num
164   Если (ReadCtx.Request.NumRead >= NumTotal)
166     Вызывает check(ReadCtx.Request.NumRead == NumTotal)
167     Возвращает Saver.Finish()
170   Вызывает Binding.ReadItems(ReadCtx)
```

<a id="sym-305320"></a>

## PlainProps::SaveNonLeafRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 175 · function

```
FBuiltRange * PlainProps::SaveNonLeafRange(const void * Range,const IItemRangeBinding & Binding,const FSaveContext & OuterCtx,InnerContextType InnerCtx)
```

AST · строки 175–186

```
177 Объявляет — FSaveRangeContext ReadCtx = { { Range } };
178 Вызывает Binding.ReadItems(ReadCtx)
180 Если (ReadCtx.Items.NumTotal)
182   Возвращает SaveRangeItems<SaverType>(ReadCtx, Binding, OuterCtx, InnerCtx)
185 Возвращает nullptr
```

<a id="sym-305321"></a>

## PlainProps::SaveLeafRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 188 · function

```
FBuiltRange * PlainProps::SaveLeafRange(const void * Range,const IItemRangeBinding & Binding,const FSaveContext & OuterCtx,ELeafWidth Width)
```

AST · строки 188–210

```
190 Объявляет — SIZE_T LeafSize = SizeOf(Width);
191 Объявляет — FSaveRangeContext ReadCtx = { { Range } };
192 Вызывает Binding.ReadItems(ReadCtx)
194 Если (const uint64 NumTotal = ReadCtx.Items.NumTotal)
196   Если (ReadCtx.Items.Stride == LeafSize)
198     Возвращает SaveRangeItems<FLeafRangeSaver>(ReadCtx, Binding, OuterCtx, LeafSize)
200   Иначе
200     Выбор ветви — switch (Width)
202       Ветка ELeafWidth::B8
202         Возвращает SaveRangeItems<TStridingLeafRangeSaver<1>>(ReadCtx, Binding, OuterCtx, LeafSize)
203       Ветка ELeafWidth::B16
203         Возвращает SaveRangeItems<TStridingLeafRangeSaver<2>>(ReadCtx, Binding, OuterCtx, LeafSize)
204       Ветка ELeafWidth::B32
204         Возвращает SaveRangeItems<TStridingLeafRangeSaver<4>>(ReadCtx, Binding, OuterCtx, LeafSize)
205       Ветка ELeafWidth::B64
205         Возвращает SaveRangeItems<TStridingLeafRangeSaver<8>>(ReadCtx, Binding, OuterCtx, LeafSize)
209 Возвращает nullptr
```

<a id="sym-305322"></a>

## PlainProps::SaveLeafRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 212 · function

```
FBuiltRange * PlainProps::SaveLeafRange(const void * Range,const ILeafRangeBinding & Binding,FUnpackedLeafType Leaf,const FSaveContext & Ctx)
```

AST · строки 212–217

```
214 Объявляет — FLeafRangeAllocator Allocator(Ctx.Scratch, Leaf);
215 Вызывает Binding.SaveLeaves(Range, Allocator)
216 Возвращает Allocator.GetAllocatedRange()
```

<a id="sym-305323"></a>

## PlainProps::GetDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 219 · function

```
const FStructDeclaration & PlainProps::GetDeclaration(const FSaveContext & Ctx,FBindId BindId)
```

Границы Ctags · строки 219–227

```
221 Если (const FStructDeclaration* Out = Ctx.Customs.FindDeclaration(BindId))
223   Возвращает *Out
226 Возвращает Ctx.Schemas.GetDeclaration(BindId)
```

<a id="sym-305324"></a>

## PlainProps::SaveStructRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 229 · function

```
FBuiltRange * PlainProps::SaveStructRange(const void * Range,const IItemRangeBinding & ItemBinding,const FSaveContext & Ctx,FBindId Id)
```

AST · строки 229–240

```
231 Если (Ctx.Defaults && GetDeclaration(Ctx, Id).Occupancy == EMemberPresence::AllowSparse)
233   Объявляет — FDefaultStruct Default = { Id, Ctx.Defaults->Get(Id) };
234   Возвращает SaveNonLeafRange<FInternalStructRangeDeltaSaver>(Range, ItemBinding, Ctx, Default)
236 Иначе
238   Возвращает SaveNonLeafRange<FInternalStructRangeSaver>(Range, ItemBinding, Ctx, Id)
```

<a id="sym-305325"></a>

## PlainProps::SaveRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 242 · function

```
FBuiltRange * PlainProps::SaveRange(const void * Range,FRangeMemberBinding Member,const FSaveContext & Ctx)
```

AST · строки 242–262

```
244 Объявляет — FRangeBinding Binding = Member.RangeBindings[0];
245 Объявляет — FMemberBindType InnerType = Member.InnerTypes[0];
247 Если (Binding.IsLeafBinding())
249   Возвращает SaveLeafRange(Range, Binding.AsLeafBinding(), UnpackNonBitfield(InnerType.AsLeaf()), Ctx)
252 Объявляет — const IItemRangeBinding& ItemBinding = Binding.AsItemBinding();
253 Выбор ветви — switch (InnerType.GetKind())
255   Ветка EMemberKind::Leaf
255     Возвращает SaveLeafRange(Range, ItemBinding, Ctx, GetItemWidth(InnerType.AsLeaf()))
256   Ветка EMemberKind::Range
256     Возвращает SaveNonLeafRange<FInternalNestedRangeSaver>(Range, ItemBinding, Ctx, GetInnerRange(Member))
257   Ветка EMemberKind::Struct
257     Возвращает SaveStructRange(Range, ItemBinding, Ctx, Member.InnermostId.Get().AsStructBindId())
260 Вызывает check(false)
261 Возвращает nullptr
```

<a id="sym-305326"></a>

## PlainProps::SaveRangeItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 266 · function

```
FBuiltRange * PlainProps::SaveRangeItem(const uint8 * Range,FRangeMemberBinding Member,const FSaveContext & Ctx)
```

Возвращает результат SaveRange с аргументами Range, Member, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает SaveRange(Range, Member, Ctx)
```

<a id="sym-305327"></a>

## PlainProps::SaveRangeItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 271 · function

```
FBuiltStruct * PlainProps::SaveRangeItem(const uint8 * Struct,FBindId Id,const FSaveContext & Ctx)
```

Возвращает результат SaveStruct с аргументами Struct, Id, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает SaveStruct(Struct, Id, Ctx)
```

<a id="sym-305328"></a>

## PlainProps::SaveRangeItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 276 · function

```
FBuiltStruct * PlainProps::SaveRangeItem(const uint8 * Struct,FDefaultStruct Default,const FSaveContext & Ctx)
```

Возвращает результат SaveStructDelta с аргументами Struct, Default.Struct, Default.Id, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает SaveStructDelta(Struct, Default.Struct, Default.Id, Ctx)
```

<a id="sym-305329"></a>

## PlainProps::CreateInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 281 · function

```
FMemberType * PlainProps::CreateInnerRangeTypes(FScratchAllocator & Scratch,uint32 NumInnerTypes,const FMemberBindType * InnerTypes)
```

AST · строки 281–294

```
283 Если (NumInnerTypes <= 1)
285   Возвращает nullptr
288 Объявляет — FMemberType* Out = Scratch.AllocateArray<FMemberType>(NumInnerTypes);
289 Цикл — for (uint32 Idx = 0; Idx < NumInnerTypes; ++Idx)
291   Записывает в Out[Idx] значение ToMemberType(InnerTypes[Idx])
293 Возвращает Out
```

<a id="sym-305330"></a>

## PlainProps::CreateRangeSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 296 · function

```
FMemberSchema PlainProps::CreateRangeSchema(FScratchAllocator & Scratch,FRangeMemberBinding Member)
```

AST · строки 296–300

```
298 Объявляет — FMemberType* InnerRangeTypes = CreateInnerRangeTypes(Scratch, Member.NumRanges, Member.InnerTypes);
299 Возвращает { FMemberType(Member.RangeBindings[0].GetSizeType()), ToMemberType(Member.InnerTypes[0]), Member.NumRanges, Member.InnermostId, InnerRangeTypes }
```

<a id="sym-305331"></a>

## PlainProps::SaveMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 302 · function

```
void PlainProps::SaveMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FLeafMemberBinding Member)
```

AST · строки 302–306

```
304 Объявляет — FUnpackedLeafType Type = ToUnpackedLeafType(Member.Leaf);
305 Вызывает Out.AddLeaf(Name, Type, Member.Enum, SaveLeaf(At(Struct, Member.Offset), Member.Leaf))
```

<a id="sym-305332"></a>

## PlainProps::SaveMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 308 · function

```
void PlainProps::SaveMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FRangeMemberBinding Member)
```

AST · строки 308–311

```
310 Вызывает Out.AddRange(Name, { CreateRangeSchema(Ctx.Scratch, Member), SaveRange(At(Struct, Member.Offset), Member, Ctx) })
```

<a id="sym-305333"></a>

## PlainProps::SaveMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 313 · function

```
void PlainProps::SaveMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FStructMemberBinding Member)
```

AST · строки 313–316

```
315 Вызывает Out.AddStruct(Name, Member.Id, SaveStruct(At(Struct, Member.Offset), Member.Id, Ctx))
```

<a id="sym-305334"></a>

## PlainProps::SaveNamedMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 318 · function

```
void PlainProps::SaveNamedMembers(FMemberBuilder & Out,const void * Struct,FMemberVisitor It,TConstArrayView<FMemberId> Names,const FSaveContext & Ctx)
```

AST · строки 318–330

```
320 Перебор — for (FMemberId Name : Names)
322   Выбор ветви — switch (It.PeekKind())
324     Ветка EMemberKind::Leaf
324       Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabLeaf())
324       Выходит из ближайшего цикла или switch — break;
325     Ветка EMemberKind::Range
325       Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabRange())
325       Выходит из ближайшего цикла или switch — break;
326     Ветка EMemberKind::Struct
326       Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabStruct())
326       Выходит из ближайшего цикла или switch — break;
329 Вызывает checkSlow(!It.HasMore())
```

<a id="sym-305335"></a>

## PlainProps::SaveStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 332 · function

```
const FStructDeclaration & PlainProps::SaveStruct(FMemberBuilder & Out,const void * Struct,FBindId Id,const FSaveContext & Ctx)
```

Границы Ctags · строки 332–354

```
334 Объявляет — const FStructDeclaration* Declaration = nullptr;
335 Если (ICustomBinding* Custom = Ctx.Customs.FindStructToSave(Id, /* out */ Declaration))
337   Вызывает Custom->SaveCustom(Out, Struct, nullptr, Ctx)
339 Иначе
341   Объявляет — const FSchemaBinding& Schema = Ctx.Schemas.GetStruct(Id, /* out */ Declaration);
343   Объявляет — FMemberVisitor It(Schema);
344   Если (Declaration->Super)
346     Объявляет — const FStructDeclaration& SuperDecl = SaveStruct(Out, Struct, It.GrabSuper(), Ctx);
347     Вызывает Out.BuildSuperStruct(Ctx.Scratch, SuperDecl, Ctx.Schemas.GetDebug())
348     Вызывает checkSlow(SuperDecl.Id == ToOptionalStruct(Declaration->Super))
351   Вызывает SaveNamedMembers(Out, Struct, It, Declaration->GetMemberOrder(), Ctx)
353 Возвращает *Declaration
```

<a id="sym-305336"></a>

## PlainProps::SaveStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 356 · function

```
FBuiltStruct * PlainProps::SaveStruct(const void * Struct,FBindId Id,const FSaveContext & Ctx)
```

AST · строки 356–361

```
358 Объявляет — FMemberBuilder Out;
359 Объявляет — const FStructDeclaration& Declaration = SaveStruct(Out, Struct, Id, Ctx);
360 Возвращает Out.BuildAndReset(Ctx.Scratch, Declaration, Ctx.Schemas.GetDebug())
```

<a id="sym-305337"></a>

## PlainProps::DiffItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 365 · function

```
bool PlainProps::DiffItem(const uint8 * A,const uint8 * B,const FSaveContext & Ctx,FRangeMemberBinding Member)
```

AST · строки 365–385

```
367 Объявляет — FRangeBinding Binding = Member.RangeBindings[0];
368 Объявляет — FMemberBindType InnerType = Member.InnerTypes[0];
370 Если (Binding.IsLeafBinding())
372   Возвращает Binding.AsLeafBinding().DiffLeaves(A, B)
375 Объявляет — const IItemRangeBinding& ItemBinding = Binding.AsItemBinding();
376 Выбор ветви — switch (InnerType.GetKind())
378   Ветка EMemberKind::Leaf
378     Возвращает DiffItemRange(A, B, ItemBinding, Ctx, SizeOf(GetItemWidth(InnerType.AsLeaf())))
379   Ветка EMemberKind::Range
379     Возвращает DiffItemRange(A, B, ItemBinding, Ctx, GetInnerRange(Member))
380   Ветка EMemberKind::Struct
380     Возвращает DiffItemRange(A, B, ItemBinding, Ctx, Member.InnermostId.Get().AsStructBindId())
383 Вызывает check(false)
384 Возвращает false
```

<a id="sym-305338"></a>

## PlainProps::DiffItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 387 · function

```
bool PlainProps::DiffItem(const uint8 * A,const uint8 * B,const FSaveContext & Ctx,FBindId Id)
```

AST · строки 387–410

```
389 Если (const ICustomBinding* Custom = Ctx.Customs.FindStruct(Id))
391   Возвращает Custom->DiffCustom(A, B, Ctx)
394 Объявляет — bool bOut = false;
395 Цикл — for (FMemberVisitor It(Ctx.Schemas.GetStruct(Id)); It.HasMore() && !bOut; )
397   Объявляет — uint32 Offset = It.PeekOffset();
398   Объявляет — const uint8* ItemA = A + Offset;
399   Объявляет — const uint8* ItemB = B + Offset;
401   Выбор ветви — switch (It.PeekKind())
403     Ветка EMemberKind::Leaf
403       Записывает в bOut значение !!DiffLeaf(ItemA, ItemB, It.GrabLeaf().Leaf)
403       Выходит из ближайшего цикла или switch — break;
404     Ветка EMemberKind::Range
404       Записывает в bOut значение DiffItem(ItemA, ItemB, Ctx, It.GrabRange())
404       Выходит из ближайшего цикла или switch — break;
405     Ветка EMemberKind::Struct
405       Записывает в bOut значение DiffItem(ItemA, ItemB, Ctx, It.GrabStruct().Id)
405       Выходит из ближайшего цикла или switch — break;
409 Возвращает bOut
```

<a id="sym-305339"></a>

## PlainProps::SaveMemberDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 414 · function

```
void PlainProps::SaveMemberDelta(FMemberBuilder & Out,const void * Struct,const void * Default,FMemberId Name,const FSaveContext & Ctx,FLeafMemberBinding Member)
```

AST · строки 414–420

```
416 Если (DiffLeaf(At(Struct, Member.Offset), At(Default, Member.Offset), Member.Leaf))
418   Вызывает SaveMember(Out, Struct, Name, Ctx, Member)
```

<a id="sym-305340"></a>

## PlainProps::SaveMemberDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 422 · function

```
void PlainProps::SaveMemberDelta(FMemberBuilder & Out,const void * Struct,const void * Default,FMemberId Name,const FSaveContext & Ctx,FRangeMemberBinding Member)
```

AST · строки 422–429

```
424 Объявляет — const uint8* Range = At(Struct, Member.Offset);
425 Если (DiffItem(Range, At(Default, Member.Offset), Ctx, Member))
427   Вызывает Out.AddRange(Name, { CreateRangeSchema(Ctx.Scratch, Member), SaveRange(Range, Member, Ctx) })
```

<a id="sym-305341"></a>

## PlainProps::SaveMemberDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 431 · function

```
void PlainProps::SaveMemberDelta(FMemberBuilder & Out,const void * Struct,const void * Default,FMemberId Name,const FSaveContext & Ctx,FStructMemberBinding Member)
```

AST · строки 431–437

```
433 Если (FBuiltStruct* Delta = SaveStructDeltaIfDiff(At(Struct, Member.Offset), At(Default, Member.Offset), Member.Id, Ctx))
435   Вызывает Out.AddStruct(Name, Member.Id, Delta)
```

<a id="sym-305342"></a>

## PlainProps::SaveStructDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 439 · prototype

```
const FStructDeclaration & PlainProps::SaveStructDelta(FMemberBuilder & Out,const void * Struct,FBaseline Base,FBindId Id,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0306.md#sym-305344)

<a id="sym-305343"></a>

## PlainProps::SaveSchemaBoundStructDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 441 · function

```
void PlainProps::SaveSchemaBoundStructDelta(FMemberBuilder & Out,const void * Struct,FBaseline Base,const FSchemaBinding & Schema,const FStructDeclaration & Declaration,const FSaveContext & Ctx)
```

AST · строки 441–471

```
443 Объявляет — FMemberVisitor It(Schema);
444 Если (Declaration.Super)
446   Объявляет — FBindId SuperId = It.GrabSuper();
448   Вызывает check(LowerCast(SuperId) == Declaration.Super)
449   Объявляет — const FStructDeclaration& SuperDecl = SaveStructDelta(Out, Struct, Base.Super(), SuperId, Ctx);
450   Вызывает Out.BuildSuperStruct(Ctx.Scratch, SuperDecl, Ctx.Schemas.GetDebug())
453 Объявляет — const void* Default = Base.Get();
454 Если (Declaration.Occupancy == EMemberPresence::AllowSparse && Default)
456   Перебор — for (FMemberId Name : Declaration.GetMemberOrder())
458     Выбор ветви — switch (It.PeekKind())
460       Ветка EMemberKind::Leaf
460         Вызывает SaveMemberDelta(Out, Struct, Default, Name, Ctx, It.GrabLeaf())
460         Выходит из ближайшего цикла или switch — break;
461       Ветка EMemberKind::Range
461         Вызывает SaveMemberDelta(Out, Struct, Default, Name, Ctx, It.GrabRange())
461         Выходит из ближайшего цикла или switch — break;
462       Ветка EMemberKind::Struct
462         Вызывает SaveMemberDelta(Out, Struct, Default, Name, Ctx, It.GrabStruct())
462         Выходит из ближайшего цикла или switch — break;
465   Вызывает checkSlow(!It.HasMore())
467 Иначе
469   Вызывает SaveNamedMembers(Out, Struct, It, Declaration.GetMemberOrder(), Ctx)
```

<a id="sym-305344"></a>

## PlainProps::SaveStructDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 473 · function

```
const FStructDeclaration & PlainProps::SaveStructDelta(FMemberBuilder & Out,const void * Struct,FBaseline Base,FBindId Id,const FSaveContext & Ctx)
```

Границы Ctags · строки 473–494

```
475 Объявляет — const FStructDeclaration* Declaration = nullptr;
476 Если (ICustomBinding* Custom = Ctx.Customs.FindStructToSave(Id, /* out */ Declaration))
478   Объявляет — const void* Default = Base.Get();
479   Если (!Default || Custom->DiffCustom(Struct, Default, Ctx))
481     Вызывает Custom->SaveCustom(Out, Struct, Base, Ctx)
487 Иначе
489   Объявляет — const FSchemaBinding& Schema = Ctx.Schemas.GetStruct(Id, /* out */ Declaration);
490   Вызывает SaveSchemaBoundStructDelta(Out, Struct, Base, Schema, *Declaration, Ctx)
493 Возвращает *Declaration
```

<a id="sym-305345"></a>

## PlainProps::SaveStructDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 496 · function

```
FBuiltStruct * PlainProps::SaveStructDelta(const void * Struct,FBaseline Base,FBindId Id,const FSaveContext & Ctx)
```

AST · строки 496–501

```
498 Объявляет — FMemberBuilder Out;
499 Объявляет — const FStructDeclaration& Declaration = SaveStructDelta(Out, Struct, Base, Id, Ctx);
500 Возвращает Out.BuildAndReset(Ctx.Scratch, Declaration, Ctx.Schemas.GetDebug())
```

<a id="sym-305346"></a>

## PlainProps::SaveStructDeltaIfDiff

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 503 · function

```
FBuiltStruct * PlainProps::SaveStructDeltaIfDiff(const void * Struct,FBaseline Base,FBindId Id,const FSaveContext & Ctx)
```

AST · строки 503–525

```
505 Объявляет — FMemberBuilder Out;
506 Объявляет — const void* Default = Base.Get();
507 Объявляет — const FStructDeclaration* Declaration;
508 Если (ICustomBinding* Custom = Ctx.Customs.FindStructToSave(Id, /* out */ Declaration))
510   Если (!Default || Custom->DiffCustom(Struct, Default, Ctx))
512     Вызывает Custom->SaveCustom(Out, Struct, Base, Ctx)
515 Иначе
517   Объявляет — const FSchemaBinding& Schema = Ctx.Schemas.GetStruct(Id, /* out */ Declaration);
518   Если (!Default || Declaration->Occupancy == EMemberPresence::AllowSparse || DiffStructs(Struct, Default, Id, Ctx))
520     Вызывает SaveSchemaBoundStructDelta(Out, Struct, Base, Schema, *Declaration, Ctx)
524 Возвращает Out.IsEmpty() ? nullptr : Out.BuildAndReset(Ctx.Scratch, *Declaration, Ctx.Schemas.GetDebug())
```

<a id="sym-305347"></a>

## PlainProps::SaveSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 527 · function

```
void PlainProps::SaveSuper(FMemberBuilder & Out,const void * Super,FBindId SuperId,const FSaveContext & Ctx)
```

AST · строки 527–531

```
529 Объявляет — const FStructDeclaration& Declaration = SaveStruct(Out, Super, SuperId, Ctx);
530 Вызывает Out.BuildSuperStruct(Ctx.Scratch, Declaration, Ctx.Schemas.GetDebug())
```

<a id="sym-305348"></a>

## PlainProps::SaveSuperDelta

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 533 · function

```
void PlainProps::SaveSuperDelta(FMemberBuilder & Out,const void * Super,FBaseline SuperBase,FBindId SuperId,const FSaveContext & Ctx)
```

AST · строки 533–537

```
535 Объявляет — const FStructDeclaration& Declaration = SaveStructDelta(Out, Super, SuperBase, SuperId, Ctx);
536 Вызывает Out.BuildSuperStruct(Ctx.Scratch, Declaration, Ctx.Schemas.GetDebug())
```

<a id="sym-305349"></a>

## PlainProps::FRangeSaverBase::FRangeSaverBase

Plugins/Experimental/PlainProps/Source/Private/PlainPropsSave.cpp, строка 541 · function

```
PlainProps::FRangeSaverBase::FRangeSaverBase(FScratchAllocator & Scratch,uint64 Num,SIZE_T ItemSize)
```

AST · строки 541–547

```
542 Инициализирует — : Range(FBuiltRange::Create(Scratch, Num, ItemSize)) , It(Range->Data) #if DO_CHECK , End(It + Num * ItemSize)
547 Пустое тело функции.
```

<a id="sym-305350"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 12 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FNameEntryId,GDisplayIndexInternal,FName,DisplayIndex)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-305351"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 14 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FNameEntryId,GComparisonIndexInternal,FName,ComparisonIndex)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-305352"></a>

## PlainProps::UE::FSensitiveName::InitValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 22 · function

```
uint32 PlainProps::UE::FSensitiveName::InitValue(FName Name)
```

AST · строки 22–26

```
24 Объявляет — FNameEntryId DisplayId = Name.*GDisplayIndexInternal;
25 Возвращает DisplayId.ToUnstableInt() | (DisplayId != Name.*GComparisonIndexInternal) * DifferentIdsFlag
```

<a id="sym-305353"></a>

## PlainProps::UE::FNumeralGenerator::Grow

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 35 · function

```
FMemberId PlainProps::UE::FNumeralGenerator::Grow(int32 Max)
```

AST · строки 35–49

```
37 Вызывает check(Max >= Cache.Num())
38 Объявляет — int32 OldNum = Cache.Num();
39 Вызывает Cache.SetNumUninitialized(Max + 1)
41 Объявляет — FName Numeral("_");
42 Цикл — for (int32 Idx = OldNum; Idx <= Max; ++Idx)
44   Вызывает Numeral.SetNumber(NAME_EXTERNAL_TO_INTERNAL(Idx))
45   Записывает в Cache[Idx] значение Indexer.NameMember(Numeral)
48 Возвращает Cache[Max]
```

<a id="sym-305354"></a>

## PlainProps::UE::FTransformBinding::Save

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 51 · function

```
void PlainProps::UE::FTransformBinding::Save(FMemberBuilder & Dst,const FTransform & Src,const FTransform * Default,const FSaveContext & Ctx) const
```

AST · строки 51–93

```
53 Операция — static_assert(std::is_same_v<decltype(FTransform().GetTranslation().X), double>);
56 Если (!VectorDeclaration)
58   Записывает в VectorDeclaration значение &Ctx.Schemas.GetDeclaration(VectorId)
59   Записывает в QuatDeclaration значение &Ctx.Schemas.GetDeclaration(QuatId)
61 Объявляет — const FStructDeclaration& VectorDecl = *VectorDeclaration;
62 Объявляет — const FStructDeclaration& QuatDecl = *QuatDeclaration;
64 Объявляет — FDenseMemberBuilder Inner = { Ctx.Scratch, Ctx.Schemas.GetDebug() };
66 Объявляет — FVector T = Src.GetTranslation();
67 Объявляет — FQuat R = Src.GetRotation();
68 Объявляет — FVector S = Src.GetScale3D();
70 Если (Default)
72   Если (T != Default->GetTranslation())
74     Вызывает Dst.AddStruct(MemberIds[(uint8)EMember::Translate], VectorId, Inner.BuildHomogeneous(VectorDecl, T.X, T.Y, T.Z))
77   Если (R != Default->GetRotation())
79     Вызывает Dst.AddStruct(MemberIds[(uint8)EMember::Rotate], QuatId, Inner.BuildHomogeneous(QuatDecl, R.X, R.Y, R.Z, R.W))
82   Если (S != Default->GetScale3D())
84     Вызывает Dst.AddStruct(MemberIds[(uint8)EMember::Scale], VectorId, Inner.BuildHomogeneous(VectorDecl, S.X, S.Y, S.Z))
87 Иначе
89   Вызывает Dst.AddStruct(MemberIds[(uint8)EMember::Translate], VectorId, Inner.BuildHomogeneous(VectorDecl, T.X, T.Y, T.Z))
90   Вызывает Dst.AddStruct(MemberIds[(uint8)EMember::Rotate], QuatId, Inner.BuildHomogeneous(QuatDecl, R.X, R.Y, R.Z, R.W))
91   Вызывает Dst.AddStruct(MemberIds[(uint8)EMember::Scale], VectorId, Inner.BuildHomogeneous(VectorDecl, S.X, S.Y, S.Z))
```

<a id="sym-305355"></a>

## PlainProps::UE::MakeStructDiff

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 95 · function

```
FDiffNode PlainProps::UE::MakeStructDiff(const void * A,const void * B,FMemberId Name,FBindId Id,FDiffContext & Ctx)
```

AST · строки 95–98

```
97 Возвращает { DefaultStructBindType, Name, {.Struct = Id}, A, B, Ctx.LastSibling }
```

<a id="sym-305356"></a>

## PlainProps::UE::FTransformBinding::Diff

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 100 · function

```
bool PlainProps::UE::FTransformBinding::Diff(const FTransform & A,const FTransform & B,FDiffContext & Ctx) const
```

AST · строки 100–119

```
102 Если (!A.TranslationEquals(B, 0.0))
104   Вызывает Ctx.AddDiff(MakeStructDiff(&A, &B, MemberIds[(uint8)EMember::Translate], VectorId, Ctx))
105   Возвращает true
107 Если (!A.RotationEquals(B, 0.0))
109   Вызывает Ctx.AddDiff(MakeStructDiff(&A, &B, MemberIds[(uint8)EMember::Rotate], QuatId, Ctx))
110   Возвращает true
112 Если (!A.Scale3DEquals(B, 0.0))
114   Вызывает Ctx.AddDiff(MakeStructDiff(&A, &B, MemberIds[(uint8)EMember::Scale], VectorId, Ctx))
115   Возвращает true
118 Возвращает false
```

<a id="sym-305357"></a>

## PlainProps::UE::GrabAndMemcpy

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 122 · function

```
T PlainProps::UE::GrabAndMemcpy(FMemberLoader & Members)
```

AST · строки 122–129

```
124 Объявляет — T Out;
125 Объявляет — FStructLoadView Struct = Members.GrabStruct();
126 Вызывает Struct.Values.CheckSize(sizeof(T))
127 Вызывает FMemory::Memcpy(&Out, Struct.Values.Peek(), sizeof(T))
128 Возвращает Out
```

<a id="sym-305358"></a>

## PlainProps::UE::FTransformBinding::Load

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 131 · function

```
void PlainProps::UE::FTransformBinding::Load(FTransform & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 131–170

```
133 Операция — static_assert(std::is_same_v<decltype(FTransform().GetTranslation().X), double>);
135 Объявляет — FMemberLoader Members(Src);
137 Если (Method == ECustomLoadMethod::Construct)
139   Операция — ::new (&Dst) FTransform
142 Если (!Members.HasMore())
144   Завершает вызов без значения
147 Если (Members.PeekNameUnchecked() == MemberIds[(uint8)EMember::Translate])
149   Вызывает Dst.SetTranslation(GrabAndMemcpy<FVector>(Members))
151   Если (!Members.HasMore())
153     Завершает вызов без значения
157 Если (Members.PeekNameUnchecked() == MemberIds[(uint8)EMember::Rotate])
159   Вызывает Dst.SetRotation(GrabAndMemcpy<FQuat>(Members))
161   Если (!Members.HasMore())
163     Завершает вызов без значения
167 Вызывает checkSlow(Members.PeekNameUnchecked() == MemberIds[(uint8)EMember::Scale])
168 Вызывает Dst.SetScale3D(GrabAndMemcpy<FVector>(Members))
169 Вызывает checkSlow(!Members.HasMore())
```

<a id="sym-305359"></a>

## PlainProps::UE::FGuidBinding::Save

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 174 · function

```
void PlainProps::UE::FGuidBinding::Save(FMemberBuilder & Dst,const FGuid & Src,const FGuid *,const FSaveContext &) const
```

AST · строки 174–185

```
176 Вызывает Dst.AddHex(MemberIds[0], Src.A)
177 Вызывает Dst.AddHex(MemberIds[1], Src.B)
178 Вызывает Dst.AddHex(MemberIds[2], Src.C)
179 Вызывает Dst.AddHex(MemberIds[3], Src.D)
181 Операция — static_assert(offsetof(FGuid, A) == 0);
182 Операция — static_assert(offsetof(FGuid, B) == 4);
183 Операция — static_assert(offsetof(FGuid, C) == 8);
184 Операция — static_assert(offsetof(FGuid, D) == 12);
```

<a id="sym-305360"></a>

## PlainProps::UE::FColorBinding::Save

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 189 · function

```
void PlainProps::UE::FColorBinding::Save(FMemberBuilder & Dst,const FColor & Src,const FColor *,const FSaveContext &) const
```

AST · строки 189–200

```
191 Вызывает Dst.Add(MemberIds[0], Src.B)
192 Вызывает Dst.Add(MemberIds[1], Src.G)
193 Вызывает Dst.Add(MemberIds[2], Src.R)
194 Вызывает Dst.Add(MemberIds[3], Src.A)
196 Операция — static_assert(offsetof(FColor, B) == 0);
197 Операция — static_assert(offsetof(FColor, G) == 1);
198 Операция — static_assert(offsetof(FColor, R) == 2);
199 Операция — static_assert(offsetof(FColor, A) == 3);
```

<a id="sym-305361"></a>

## PlainProps::UE::FLinearColorBinding::Save

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 204 · function

```
void PlainProps::UE::FLinearColorBinding::Save(FMemberBuilder & Dst,const FLinearColor & Src,const FLinearColor *,const FSaveContext &) const
```

AST · строки 204–215

```
206 Вызывает Dst.Add(MemberIds[0], Src.R)
207 Вызывает Dst.Add(MemberIds[1], Src.G)
208 Вызывает Dst.Add(MemberIds[2], Src.B)
209 Вызывает Dst.Add(MemberIds[3], Src.A)
211 Операция — static_assert(offsetof(FLinearColor, R) == 0);
212 Операция — static_assert(offsetof(FLinearColor, G) == 4);
213 Операция — static_assert(offsetof(FLinearColor, B) == 8);
214 Операция — static_assert(offsetof(FLinearColor, A) == 12);
```

<a id="sym-305362"></a>

## PlainProps::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUeCoreBindings.cpp, строка 224 · function

```
void PlainProps::AppendString(FUtf8StringBuilderBase & Out,const UE::FSensitiveName & Name)
```

Передаёт управление Name.AppendString с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Name.AppendString(Out)
```

<a id="sym-305363"></a>

## PlainProps::IsDecomposed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 21 · function

```
bool PlainProps::IsDecomposed(FInnermostType T)
```

AST · строки 21–24

```
23 Возвращает (T.Kind == EInnermostKind::Struct && T.Struct.IsDecomposed) || (T.Kind==EInnermostKind::Enum && T.Enum.IsDecomposed)
```

<a id="sym-305364"></a>

## PlainProps::ClearDecomposed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 26 · function

```
FLooseType PlainProps::ClearDecomposed(FLooseType Type)
```

AST · строки 26–40

```
28 Если (Type.InnermostIsStruct())
30   Вызывает check(Type.InnermostType.Struct.IsDecomposed)
31   Записывает в Type.InnermostType.Struct.IsDecomposed значение 0
33 Иначе
35   Вызывает check(Type.InnermostIsEnum())
36   Вызывает check(Type.InnermostType.Enum.IsDecomposed)
37   Записывает в Type.InnermostType.Enum.IsDecomposed значение 0
39 Возвращает Type
```

<a id="sym-305365"></a>

## PlainProps::CompareDecomposedAndRecomposed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 42 · function

```
bool PlainProps::CompareDecomposedAndRecomposed(FLooseType Decomposed,FLooseType Recomposed)
```

AST · строки 42–45

```
44 Возвращает ClearDecomposed(Decomposed).CompareAll(Recomposed)
```

<a id="sym-305366"></a>

## PlainProps::FLooseMember::RecordDynamicType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 47 · function

```
void PlainProps::FLooseMember::RecordDynamicType(FLooseType In)
```

AST · строки 47–53

```
49 Вызывает check(Type.InnermostType == InnermostDynamicStruct)
50 Вызывает check(!Type.InnermostId || Type.InnermostId == In.InnermostId && Type.InnermostVersion == In.InnermostVersion)
51 Записывает в Type.InnermostId значение In.InnermostId
52 Записывает в Type.InnermostVersion значение In.InnermostVersion
```

<a id="sym-305367"></a>

## PlainProps::DebugPrintVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 55 · function

```
void PlainProps::DebugPrintVersion(FString & Out,uint16 Version)
```

AST · строки 55–62

```
57 Если (Version)
59   Вызывает Out.AppendChar('@')
60   Вызывает Out.AppendInt(Version)
```

<a id="sym-305368"></a>

## PlainProps::PrintType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 64 · function

```
FString PlainProps::PrintType(const FDebugIds & Debug,FLooseType Type)
```

AST · строки 64–105

```
66 Объявляет — FString Out;
67 Вызывает Out.Reserve(64)
68 Цикл — for (uint32 N = Type.NumRanges; N; --N)
70   Вызывает Out.AppendChar('[')
73 Если (Type.InnermostIsStruct())
75   Вызывает Out.Append(Type.InnermostId ? Debug.Print(Type.InnermostId.Get().AsStruct()) : "struct")
76   Вызывает DebugPrintVersion(Out, Type.InnermostVersion)
77   Вызывает Out.Append(Type.InnermostType.Struct.IsDynamic ? "(dynamic)" : "")
78   Вызывает Out.Append(Type.InnermostType.Struct.IsSuper ? "(super)" : "")
79   Вызывает Out.Append(Type.InnermostType.Struct.IsDecomposed ? "(decomposed)" : "")
81 Иначе
81   Если (Type.InnermostIsEnum())
83     Вызывает Out.Append(Type.InnermostId ? Debug.Print((Type.InnermostId.Get().AsEnum())) : "enum")
84     Вызывает DebugPrintVersion(Out, Type.InnermostVersion)
85     Вызывает Out.Append(Type.InnermostType.Enum.FlagMode ? "(flag)" : "(flat)")
86     Вызывает Out.Append(Type.InnermostType.Enum.IsDecomposed ? "(decomposed)" : "")
88   Иначе
90     Объявляет — FAnsiStringView Leaves[14] = { ("Bool"), ("S8"), ("S16"), ("S32"), ("S64"), ("U8"), ("U16"), ("U32"), ("U64"), ("F32"), ("F64"), ("UTF8"), ("UTF16"), ("UTF32") };
91     Вызывает Out.Append(Leaves[uint8(Type.InnermostType.Kind) - 2])
94 Если (Type.OptionalParameter)
96   Вызывает Out.AppendChar('?')
99 Цикл — for (uint32 N = Type.NumRanges; N; --N)
101   Вызывает Out.AppendChar(']')
104 Возвращает Out
```

<a id="sym-305369"></a>

## PlainProps::F64BitIndexIterator::operator *

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 113 · function

```
uint8 PlainProps::F64BitIndexIterator::operator *() const
```

AST · строки 113–113

```
113 Вызывает checkSlow(Bits)
113 Возвращает static_cast<uint8>(FMath::FloorLog2NonZero_64(Bits))
```

<a id="sym-305370"></a>

## PlainProps::F64BitIndexIterator::operator ++

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 114 · function

```
void PlainProps::F64BitIndexIterator::operator ++()
```

AST с фрагментами · строки 114–114

```
114 Обновляет Bits операцией -= с (uint64(1) << operator*())
```

<a id="sym-305371"></a>

## PlainProps::F64BitIndexIterator::operator !=

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 115 · function

```
bool PlainProps::F64BitIndexIterator::operator !=(F64BitIndexIterator O) const
```

Результат определяет оператор != для левого операнда Bits и правого операнда O.Bits.

AST · строки 115–115

```
115 Возвращает Bits != O.Bits
```

<a id="sym-305372"></a>

## PlainProps::F64BitIndexRange::begin

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 123 · function

```
F64BitIndexIterator PlainProps::F64BitIndexRange::begin() const
```

AST · строки 123–123

```
123 Возвращает {Bits}
```

<a id="sym-305373"></a>

## PlainProps::F64BitIndexRange::end

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 124 · function

```
F64BitIndexIterator PlainProps::F64BitIndexRange::end() const
```

AST · строки 124–124

```
124 Возвращает {0}
```

<a id="sym-305374"></a>

## PlainProps::BitIndices

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 126 · function

```
F64BitIndexRange PlainProps::BitIndices(uint64 Bits)
```

AST · строки 126–126

```
126 Возвращает {Bits}
```

<a id="sym-305375"></a>

## PlainProps::FEnumeratorIdSetIterator::FEnumeratorIdSetIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 139 · function

```
PlainProps::FEnumeratorIdSetIterator::FEnumeratorIdSetIterator(uint64 Bits)
```

AST · строки 139–139

```
139 Инициализирует — : F64BitIndexIterator{.Bits = Bits}
139 Пустое тело функции.
```

<a id="sym-305376"></a>

## PlainProps::FEnumeratorIdSetIterator::operator *

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 140 · function

```
FEnumeratorId PlainProps::FEnumeratorIdSetIterator::operator *() const
```

AST · строки 140–140

```
140 Возвращает { .Idx = F64BitIndexIterator::operator*() }
```

<a id="sym-305377"></a>

## PlainProps::begin

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 142 · function

```
FEnumeratorIdSetIterator PlainProps::begin(FEnumeratorIdSet Flags)
```

AST · строки 142–142

```
142 Возвращает {Flags.Bits}
```

<a id="sym-305378"></a>

## PlainProps::end

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 143 · function

```
FEnumeratorIdSetIterator PlainProps::end(FEnumeratorIdSet)
```

AST · строки 143–143

```
143 Возвращает {0}
```

<a id="sym-305379"></a>

## PlainProps::begin

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 145 · function

```
F64BitIndexIterator PlainProps::begin(FEnumeratorIndexSet Flags)
```

AST · строки 145–145

```
145 Возвращает {Flags.Bits}
```

<a id="sym-305380"></a>

## PlainProps::end

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 146 · function

```
F64BitIndexIterator PlainProps::end(FEnumeratorIndexSet)
```

AST · строки 146–146

```
146 Возвращает {0}
```

<a id="sym-305381"></a>

## PlainProps::Upgrade::FDebugPrinter::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 153 · function

```
FString PlainProps::Upgrade::FDebugPrinter::Print(FLooseType Type) const
```

Возвращает результат PrintType с аргументами *this, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает PrintType(*this, Type)
```

<a id="sym-305382"></a>

## PlainProps::Upgrade::TlsPrint

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 158 · function

```
FString PlainProps::Upgrade::TlsPrint(FLooseType T)
```

Возвращает результат TlsDebug->Print с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает TlsDebug->Print(T)
```

<a id="sym-305383"></a>

## PlainProps::Upgrade::FFriend::Edit

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 164 · function

```
FLooseMember & PlainProps::Upgrade::FFriend::Edit(FIn & I)
```

Границы Ctags · строки 164–164

```
164 Возвращает I
```

<a id="sym-305384"></a>

## PlainProps::Upgrade::FFriend::Read

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 165 · function

```
const FLooseMember & PlainProps::Upgrade::FFriend::Read(const FOut & O)
```

Границы Ctags · строки 165–165

```
165 Возвращает O
```

<a id="sym-305385"></a>

## PlainProps::Upgrade::FFriend::Edit

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 166 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::FFriend::Edit(TArrayView<FOut> Os)
```

AST · строки 166–166

```
166 Возвращает MakeArrayView(static_cast<FLooseMember*>(Os.GetData()), Os.Num())
```

<a id="sym-305386"></a>

## PlainProps::Upgrade::FFriend::NewRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 169 · function

```
T * PlainProps::Upgrade::FFriend::NewRange(FContext Ctx,uint64 Num)
```

AST · строки 169–169

```
169 Возвращает Ctx.Scratch.AllocateArray<T>(Num, T{})
```

<a id="sym-305387"></a>

## PlainProps::Upgrade::FFriend::Scratch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 170 · function

```
FScratchAllocator & PlainProps::Upgrade::FFriend::Scratch(FContext Ctx)
```

Границы Ctags · строки 170–170

```
170 Возвращает Ctx.Scratch
```

<a id="sym-305388"></a>

## PlainProps::Upgrade::GetDeclaredOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 175 · function

```
TSet<FNameId> PlainProps::Upgrade::GetDeclaredOrder(const FEnumDeclaration & Decl)
```

AST · строки 175–184

```
177 Объявляет — TSet<FNameId> Out;
178 Вызывает Out.Reserve(Decl.NumEnumerators)
179 Перебор — for (FEnumerator Enumerator : Decl.GetEnumerators())
181   Вызывает Out.Add(Enumerator.Name)
183 Возвращает Out
```

<a id="sym-305389"></a>

## PlainProps::Upgrade::GetDeclaredOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 186 · function

```
FParameterIdSet PlainProps::Upgrade::GetDeclaredOrder(const FStructDeclaration & Decl)
```

AST · строки 186–199

```
188 Объявляет — FParameterIdSet Out;
189 Вызывает Out.Reserve(Decl.NumMembers)
190 Если (Decl.Super)
192   Вызывает Out.Add(NoId)
194 Перебор — for (FMemberId Name : Decl.GetMemberOrder())
196   Вызывает Out.Add(Name)
198 Возвращает Out
```

<a id="sym-305390"></a>

## PlainProps::Upgrade::GetIndexer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 202 · function

```
IndexerT & PlainProps::Upgrade::GetIndexer(TMap<IdT,TUniquePtr<IndexerT>> & Map,IdT Id,const IDeclarations & Declarations)
```

Границы Ctags · строки 202–211

```
204 Объявляет — TUniquePtr<IndexerT>& Out = Map.FindOrAdd(Id);
205 Если (!Out)
207   Объявляет — const auto Decl = Declarations.Find(Id);
208   Вызывает Out.Reset(Decl ? new IndexerT(GetDeclaredOrder(*Decl)) : new IndexerT)
210 Возвращает *Out
```

<a id="sym-305391"></a>

## PlainProps::Upgrade::FLooseIndexers::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 213 · function

```
FEnumeratorIndexer & PlainProps::Upgrade::FLooseIndexers::Get(FEnumId Id)
```

Возвращает результат GetIndexer с аргументами /* in-out */ Enums, Id, Declarations. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 213–213

```
213 Возвращает GetIndexer(/* in-out */ Enums, Id, Declarations)
```

<a id="sym-305392"></a>

## PlainProps::Upgrade::FLooseIndexers::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 214 · function

```
FParameterIndexer & PlainProps::Upgrade::FLooseIndexers::Get(FDeclId Id)
```

Возвращает результат GetIndexer с аргументами /* in-out */ Structs, Id, Declarations. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–214

```
214 Возвращает GetIndexer(/* in-out */ Structs, Id, Declarations)
```

<a id="sym-305393"></a>

## PlainProps::Upgrade::ViewSkippableSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 218 · function

```
FMemoryView PlainProps::Upgrade::ViewSkippableSlice(const void * Slice)
```

AST · строки 218–223

```
220 Объявляет — uint32 NumBytesRead;
221 Объявляет — uint64 Size = ReadVarUInt(Slice, NumBytesRead);
222 Возвращает FMemoryView((const uint8*)Slice + NumBytesRead, Size)
```

<a id="sym-305394"></a>

## PlainProps::Upgrade::AsSourceStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 225 · function

```
FStructView PlainProps::Upgrade::AsSourceStruct(FLooseValue Value,FSchemaBatchId Batch)
```

AST · строки 225–228

```
227 Возвращает {{FStructSchemaId(Value.Meta.InnermostSchema.Get()), Batch}, FByteReader(ViewSkippableSlice(Value.Data.Struct.Source))}
```

<a id="sym-305395"></a>

## PlainProps::Upgrade::FSourceStructRangeReader::FSourceStructRangeReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 233 · function

```
PlainProps::Upgrade::FSourceStructRangeReader::FSourceStructRangeReader(FStructRange Structs,uint64 Num)
```

AST · строки 233–233

```
233 Инициализирует — : SourceIt(Structs.Source), NumLeft(Num)
233 Пустое тело функции.
```

<a id="sym-305396"></a>

## PlainProps::Upgrade::FSourceStructRangeReader::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 235 · function

```
bool PlainProps::Upgrade::FSourceStructRangeReader::HasMore() const
```

Результат определяет оператор > для левого операнда NumLeft и правого операнда 0.

AST · строки 235–235

```
235 Возвращает NumLeft > 0
```

<a id="sym-305397"></a>

## PlainProps::Upgrade::FSourceStructRangeReader::GrabView

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 236 · function

```
FStructView PlainProps::Upgrade::FSourceStructRangeReader::GrabView(FStructSchemaHandle Schema)
```

AST · строки 236–236

```
236 Возвращает {Schema, FByteReader(GrabSlice())}
```

<a id="sym-305398"></a>

## PlainProps::Upgrade::FSourceStructRangeReader::GrabData

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 237 · function

```
FStructData PlainProps::Upgrade::FSourceStructRangeReader::GrabData()
```

AST · строки 237–242

```
239 Объявляет — FStructData Out = { .Source = static_cast<const uint8*>(SourceIt) };
240 Операция — (void)GrabSlice()
241 Возвращает Out
```

<a id="sym-305399"></a>

## PlainProps::Upgrade::FSourceStructRangeReader::GrabSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 247 · function

```
FMemoryView PlainProps::Upgrade::FSourceStructRangeReader::GrabSlice()
```

AST · строки 247–254

```
249 Вызывает check(NumLeft)
250 Операция — NumLeft--
251 Объявляет — FMemoryView Out = ViewSkippableSlice(SourceIt);
252 Записывает в SourceIt значение Out.GetDataEnd()
253 Возвращает Out
```

<a id="sym-305400"></a>

## PlainProps::Upgrade::SetBit

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 260 · function

```
void PlainProps::Upgrade::SetBit(uint64 & Word,uint32 Idx,bool bValue)
```

AST · строки 260–271

```
262 Объявляет — uint64 Mask = uint64(1) << Idx;
263 Если (bValue)
265   Обновляет Word операцией |= с Mask
267 Иначе
269   Обновляет Word операцией &= с ~Mask
```

<a id="sym-305401"></a>

## PlainProps::Upgrade::IsOutlined

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 275 · function

```
bool PlainProps::Upgrade::IsOutlined(FEnumeratorIdSet Flags)
```

AST · строки 275–278

```
277 Возвращает Flags.Bits & OutlinedHiBit
```

<a id="sym-305402"></a>

## PlainProps::Upgrade::AsOutlined

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 280 · function

```
uint64 * PlainProps::Upgrade::AsOutlined(FEnumeratorIdSet Flags)
```

AST · строки 280–283

```
282 Возвращает reinterpret_cast<uint64*>(Flags.Bits << 1)
```

<a id="sym-305403"></a>

## PlainProps::Upgrade::NewOutlined

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 285 · function

```
FEnumeratorIdSet PlainProps::Upgrade::NewOutlined(FScratchAllocator & Scratch,uint16 NumEnumeratorIds)
```

AST · строки 285–290

```
287 Объявляет — uint64* Words = Scratch.AllocateArray<uint64>(Align(NumEnumeratorIds, 64) / 64);
288 Объявляет — uint64 Bits = OutlinedHiBit | (reinterpret_cast<uint64>(Words) >> 1);
289 Возвращает { Bits }
```

<a id="sym-305404"></a>

## PlainProps::Upgrade::SetLooseFlag

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 293 · function

```
void PlainProps::Upgrade::SetLooseFlag(FEnumeratorIdSet & Out,FEnumeratorId Name,bool bValue)
```

AST · строки 293–297

```
295 Объявляет — uint64& Word = IsOutlined(Out) ? AsOutlined(Out)[Name.Idx/64] : Out.Bits;
296 Вызывает SetBit(Word, Name.Idx % 64, bValue)
```

<a id="sym-305405"></a>

## PlainProps::Upgrade::GetInnermostState

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 301 · function

```
ELooseState PlainProps::Upgrade::GetInnermostState(FLooseMetadata Meta)
```

AST · строки 301–313

```
303 Если (!Meta.IsSet)
305   Возвращает ELooseState::Unset
307 Иначе
307   Если (Meta.InnermostSchema)
309     Возвращает ELooseState::Source
312 Возвращает Meta.IsFullyUpgraded ? ELooseState::UpgradedLoose : ELooseState::Loose
```

<a id="sym-305406"></a>

## PlainProps::Upgrade::AsStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 315 · function

```
FStructMember PlainProps::Upgrade::AsStruct(FLooseType Type,FLooseMetadata Meta,FStructData Data)
```

AST · строки 315–321

```
317 Вызывает check(Type.IsStruct())
318 Объявляет — FDeclId Id = Type.InnermostId.Get().AsStructDeclId();
319 Объявляет — FOptionalStructSchemaId Schema = ToOptionalStruct(Meta.InnermostSchema);
320 Возвращает { Id, Schema, Meta.Name, Type.InnermostVersion, GetInnermostState(Meta), Meta.Mismatch, Meta.Num, Data }
```

<a id="sym-305407"></a>

## PlainProps::Upgrade::AsEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 323 · function

```
FEnumMember PlainProps::Upgrade::AsEnum(FLooseType Type,FLooseMetadata Meta,FEnumData Data)
```

AST · строки 323–329

```
325 Вызывает check(Type.IsEnum())
326 Объявляет — FEnumId Id = Type.InnermostId.Get().AsEnum();
327 Объявляет — FOptionalEnumSchemaId Schema = ToOptionalEnum(Meta.InnermostSchema);
328 Возвращает { Id, Schema, Meta.Name, Type.InnermostVersion, GetInnermostState(Meta), Type.InnermostType.Enum.FlagMode, IntCastChecked<uint16>(Meta.Num), Data }
```

<a id="sym-305408"></a>

## PlainProps::Upgrade::AsRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 331 · function

```
FRangeMember PlainProps::Upgrade::AsRange(FLooseMember In)
```

AST · строки 331–335

```
333 Вызывает check(In.GetType().IsRange())
334 Возвращает { In.GetType(), In.GetValue().Meta, In.GetValue().Data.Range }
```

<a id="sym-305409"></a>

## PlainProps::Upgrade::AsEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 337 · function

```
FEnumMember PlainProps::Upgrade::AsEnum(FLooseMember In)
```

AST · строки 337–340

```
339 Возвращает AsEnum(In.GetType(), In.GetValue().Meta, In.GetValue().Data.Enum)
```

<a id="sym-305410"></a>

## PlainProps::Upgrade::AsStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 342 · function

```
FStructMember PlainProps::Upgrade::AsStruct(FLooseMember In)
```

AST · строки 342–345

```
344 Возвращает AsStruct(In.GetType(), In.GetValue().Meta, In.GetValue().Data.Struct)
```

<a id="sym-305411"></a>

## PlainProps::Upgrade::AsSource

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 347 · function

```
FStructView PlainProps::Upgrade::AsSource(FStructSchemaId Id,FSchemaBatchId Batch,FByteReader Data)
```

AST · строки 347–350

```
349 Возвращает { {Id, Batch}, Data }
```

<a id="sym-305412"></a>

## PlainProps::Upgrade::AsSource

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 352 · function

```
FStructView PlainProps::Upgrade::AsSource(FStructMember In,FSchemaBatchId Batch)
```

AST · строки 352–356

```
354 Вызывает check(In.State == ELooseState::Source)
355 Возвращает { {In.Schema.Get(), Batch}, FByteReader(In.Data.Source, In.Num) }
```

<a id="sym-305413"></a>

## PlainProps::Upgrade::AsMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 358 · function

```
FLooseMember PlainProps::Upgrade::AsMember(FStructMember In)
```

AST · строки 358–364

```
360 Объявляет — FLooseType Type = {.InnermostType = InnermostStaticStruct, .InnermostVersion = In.Version, .InnermostId = FInnerId(In.Id) };
361 Объявляет — FLooseMetadata Meta = { .IsSet = 1, .IsFullyUpgraded = In.State == ELooseState::UpgradedLoose, .Name = In.Name, .Num = In.Num };
362 Объявляет — FLooseData Data = { .Struct = In.Data };
363 Возвращает FLooseMember(Type, {Meta, Data})
```

<a id="sym-305414"></a>

## PlainProps::Upgrade::OpaqueEnumEquals

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 370 · function

```
bool PlainProps::Upgrade::OpaqueEnumEquals(FInnermostType Actual,FInnermostType Expected)
```

AST · строки 370–373

```
372 Возвращает Actual == InnermostFlagEnum && Expected == InnermostFlatEnum
```

<a id="sym-305415"></a>

## PlainProps::Upgrade::CheckRangeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 375 · function

```
void PlainProps::Upgrade::CheckRangeType(FLooseType Actual,uint16 NumNamed,FInnermostType InnermostType,uint8 NumRanges)
```

AST · строки 375–383

```
377 Объявляет — FLooseType Expected = {.NumRanges = NumRanges, .InnermostType = InnermostType};
379 Вызывает checkf(Actual.NumRanges == NumRanges && (Actual.InnermostType == InnermostType || OpaqueEnumEquals(Actual.InnermostType, InnermostType)), TEXT("Parameter is a %s, not a %s"), *TlsPrint(Actual), *TlsPrint(Expected))
381 Вызывает check(IsDecomposed(InnermostType) == !!NumNamed)
382 Вызывает check(!IsDecomposed(InnermostType) || Actual.InnermostId)
```

<a id="sym-305416"></a>

## PlainProps::Upgrade::FIn::Struct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 388 · function

```
FInStruct PlainProps::Upgrade::FIn::Struct() const
```

AST · строки 388–394

```
390 Вызывает check(Type.IsStruct())
391 Вызывает check(Type.InnermostType == InnermostStaticStruct)
392 Вызывает check(Value)
393 Возвращает FInStruct(Type, Value)
```

<a id="sym-305417"></a>

## PlainProps::Upgrade::FIn::OptStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 396 · function

```
FInStruct PlainProps::Upgrade::FIn::OptStruct() const
```

AST · строки 396–402

```
398 Вызывает check(Type.OptionalParameter)
399 Вызывает check(Type.IsStruct())
400 Вызывает check(Type.InnermostType == InnermostStaticStruct)
401 Возвращает FInStruct(Type, Value)
```

<a id="sym-305418"></a>

## PlainProps::Upgrade::FIn::StructAny

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 404 · function

```
FInAny PlainProps::Upgrade::FIn::StructAny() const
```

AST · строки 404–410

```
406 Вызывает check(Type.IsStruct())
407 Вызывает check(Type.InnermostType == InnermostDynamicStruct)
408 Вызывает check(Value)
409 Возвращает FInAny(Type, Value)
```

<a id="sym-305419"></a>

## PlainProps::Upgrade::FIn::StructMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 412 · function

```
FInMembers PlainProps::Upgrade::FIn::StructMembers() const
```

AST · строки 412–420

```
414 Вызывает check(Type.IsStruct())
415 Вызывает check(Type.InnermostType == InnermostDecomposedStruct)
416 Вызывает check(Value.Meta.Num > 0)
417 Вызывает check(Value)
418 Вызывает check(Value.Data.Struct.Loose)
419 Возвращает FInMembers(Type, Value)
```

<a id="sym-305420"></a>

## PlainProps::Upgrade::FIn::Enum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 422 · function

```
FInEnum PlainProps::Upgrade::FIn::Enum() const
```

AST · строки 422–430

```
424 Вызывает check(Type.IsEnum())
425 Вызывает check(!Type.InnermostType.Enum.IsDecomposed)
426 Вызывает check(Value.Meta.Num == 0)
427 Вызывает check(!Value.Meta.InnermostSchema)
428 Вызывает check(Value)
429 Возвращает FInEnum(Type, Value.Data.Enum.Loose.Enumerator)
```

<a id="sym-305421"></a>

## PlainProps::Upgrade::FOut::FOut

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 434 · function

```
PlainProps::Upgrade::FOut::FOut(FOutParameter Param)
```

AST · строки 434–438

```
435 Инициализирует — : FLooseMember(Param.Type, FLooseValue{{.Name = Param.Name, .Num = Param.NumInners}, {}})
437 Вызывает check(Param.NumInners == 0 || Param.Type.InnermostType.Kind == EInnermostKind::Enum)
```

<a id="sym-305422"></a>

## PlainProps::Upgrade::FOut::FOut

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 440 · function

```
PlainProps::Upgrade::FOut::FOut(FOutParameter Param,FOut * Members)
```

AST · строки 440–444

```
441 Инициализирует — : FLooseMember(Param.Type, FLooseValue{{.IsSet = 1, .Name = Param.Name, .Num = Param.NumInners}, {.Struct = {.Loose = Members}}})
443 Вызывает check(Param.NumInners > 0)
```

<a id="sym-305423"></a>

## PlainProps::Upgrade::FOut::EnumFlags

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 446 · function

```
FOutFlags PlainProps::Upgrade::FOut::EnumFlags()
```

AST · строки 446–453

```
448 Вызывает check(Type.IsEnum())
449 Вызывает check(Type.InnermostType.Enum.FlagMode)
450 Вызывает check(!Value.Meta.InnermostSchema)
451 Вызывает check(Value.Meta.Num > 0 && Value.Meta.Num <= 64)
452 Возвращает FOutFlags(Type, Value)
```

<a id="sym-305424"></a>

## PlainProps::Upgrade::FOut::Struct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 455 · function

```
FOutStruct PlainProps::Upgrade::FOut::Struct()
```

AST · строки 455–460

```
457 Вызывает check(Type.IsStruct())
458 Вызывает check(Type.InnermostType == InnermostStaticStruct)
459 Возвращает FOutStruct(Type, Value)
```

<a id="sym-305425"></a>

## PlainProps::Upgrade::FOut::StructMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 462 · function

```
FOutMembers PlainProps::Upgrade::FOut::StructMembers()
```

AST · строки 462–471

```
464 Вызывает check(Type.IsStruct())
465 Вызывает check(Type.InnermostType == InnermostDecomposedStruct)
466 Вызывает check(!Value.Meta.InnermostSchema)
467 Вызывает check(Value.Meta.Num > 0)
468 Вызывает check(Value)
469 Вызывает check(Value.Data.Struct.Loose)
470 Возвращает FOutMembers(Type, Value)
```

<a id="sym-305426"></a>

## PlainProps::Upgrade::FOutStruct::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 473 · function

```
void PlainProps::Upgrade::FOutStruct::operator =(FInStruct In)
```

AST · строки 473–478

```
475 Вызывает checkf(Type.InnermostId == In.GetType().InnermostId, TEXT("Set wrong struct type"))
476 Вызывает checkf(Type.InnermostVersion == In.GetType().InnermostVersion, TEXT("Set wrong struct version"))
477 Вызывает Value.SetNamed(In.GetValue())
```

<a id="sym-305427"></a>

## PlainProps::Upgrade::FOutAny::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 480 · function

```
void PlainProps::Upgrade::FOutAny::operator =(FInStruct In)
```

AST · строки 480–484

```
482 Вызывает Owner.RecordDynamicType(In.GetType())
483 Вызывает Value.SetNamed(In.GetValue())
```

<a id="sym-305428"></a>

## PlainProps::Upgrade::FOutEnum::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 486 · function

```
void PlainProps::Upgrade::FOutEnum::operator =(FInEnum In)
```

AST · строки 486–491

```
488 Вызывает check(Type.Compare(In.Type))
489 Записывает в Value.Meta.IsSet значение 1
490 Записывает в Value.Data.Enum.Loose.Enumerator значение In.Value
```

<a id="sym-305429"></a>

## PlainProps::Upgrade::FOutFlag::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 493 · function

```
void PlainProps::Upgrade::FOutFlag::operator =(bool bValue)
```

AST · строки 493–497

```
495 Записывает в Out.Meta.IsSet значение 1
496 Вызывает SetBit(Out.Data.Enum.Loose.Enumerator.Flags.Bits, Idx, bValue)
```

<a id="sym-305430"></a>

## PlainProps::Upgrade::FOutFlag::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 499 · function

```
void PlainProps::Upgrade::FOutFlag::operator =(TOptional<bool> bValue)
```

AST с фрагментами · строки 499–505

```
501 Если (bValue)
503   Фрагмент с неоднозначным синтаксисом — operator=(*bValue)
503   Операция — ;
```

<a id="sym-305431"></a>

## PlainProps::Upgrade::FOutBoolItem::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 509 · function

```
void PlainProps::Upgrade::FOutBoolItem::operator =(bool bValue)
```

AST · строки 509–519

```
511 Если (bValue)
513   Обновляет Out операцией |= с Mask
515 Иначе
517   Обновляет Out операцией &= с ~Mask
```

<a id="sym-305432"></a>

## PlainProps::Upgrade::FOutBoolIt::Increment

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 521 · function

```
void PlainProps::Upgrade::FOutBoolIt::Increment()
```

AST · строки 521–529

```
523 Обновляет Mask операцией <<= с 1
524 Если (Mask == 0)
526   Операция — ++Byte
527   Записывает в Mask значение 1
```

<a id="sym-305433"></a>

## PlainProps::Upgrade::FOutEnumItem::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 531 · function

```
void PlainProps::Upgrade::FOutEnumItem::operator =(FInEnum In)
```

AST · строки 531–535

```
533 Вызывает check(Type.Compare(In.Type))
534 Записывает в Out значение In.Value
```

<a id="sym-305434"></a>

## PlainProps::Upgrade::FOutEnumeratorItem::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 537 · function

```
void PlainProps::Upgrade::FOutEnumeratorItem::operator =(uint16 Index)
```

AST · строки 537–541

```
539 Вызывает check(Index < Max)
540 Записывает в Out.Index значение Index
```

<a id="sym-305435"></a>

## PlainProps::Upgrade::FOutFlagItem::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 543 · function

```
void PlainProps::Upgrade::FOutFlagItem::operator =(bool bValue)
```

Передаёт управление SetBit с аргументами Out.Bits, Idx, bValue. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает SetBit(Out.Bits, Idx, bValue)
```

<a id="sym-305436"></a>

## PlainProps::Upgrade::FOutFlagsItem::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 548 · function

```
void PlainProps::Upgrade::FOutFlagsItem::operator =(uint64 Indices)
```

AST · строки 548–552

```
550 Вызывает check(FMath::FloorLog2_64(Indices) < Max)
551 Записывает в Out.Bits значение Indices
```

<a id="sym-305437"></a>

## PlainProps::Upgrade::FOutRange::Set

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 556 · function

```
void PlainProps::Upgrade::FOutRange::Set(const FInRange & In)
```

AST · строки 556–561

```
558 Вызывает check(In.NumNamed == NumNamed)
559 Вызывает checkSlow(Out.GetType().Compare(In.Type))
560 Вызывает Out.EditTypechecked().SetNamed(In.Value)
```

<a id="sym-305438"></a>

## PlainProps::Upgrade::FOutRange::Set

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 563 · function

```
void PlainProps::Upgrade::FOutRange::Set(FLooseNestedRange In)
```

AST · строки 563–569

```
565 Объявляет — FLooseValue& Value = Out.EditTypechecked();
566 Записывает в Value.Meta.IsSet значение 1
567 Записывает в Value.Meta.Num значение In.Num
568 Записывает в Value.Data.Range значение In.Data
```

<a id="sym-305439"></a>

## PlainProps::Upgrade::FOutRange::NewNested

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 571 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewNested(uint64 Num,FContext Ctx) const
```

AST · строки 571–574

```
573 Возвращает { .Ranges = FFriend::NewRange<FLooseNestedRange>(Ctx, Num) }
```

<a id="sym-305440"></a>

## PlainProps::Upgrade::FOutRange::NewStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 575 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewStructs(uint64 Num,FContext Ctx) const
```

AST · строки 575–578

```
577 Возвращает { .Structs = {.Loose = FFriend::NewRange<FLooseValue>(Ctx, Num)} }
```

<a id="sym-305441"></a>

## PlainProps::Upgrade::FOutRange::NewMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 579 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewMembers(uint64 Num,FContext Ctx) const
```

AST · строки 579–587

```
581 Объявляет — FLooseValue* Structs = FFriend::NewRange<FLooseValue>(Ctx, Num);
582 Перебор — for (FLooseValue& Struct : MakeArrayView64(Structs, Num))
584   Записывает в Struct.Meta.Num значение NumNamed
586 Возвращает { .Structs = {.Loose = Structs} }
```

<a id="sym-305442"></a>

## PlainProps::Upgrade::FOutRange::NewEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 588 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewEnums(uint64 Num,FContext Ctx) const
```

AST · строки 588–591

```
590 Возвращает { .Enums = {.Loose = FFriend::NewRange<FEnumLooseData>(Ctx, Num)} }
```

<a id="sym-305443"></a>

## PlainProps::Upgrade::FOutRange::NewEnumerators

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 592 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewEnumerators(uint64 Num,FContext Ctx) const
```

AST · строки 592–595

```
594 Возвращает { .Enums = {.Loose = FFriend::NewRange<FEnumLooseData>(Ctx, Num)} }
```

<a id="sym-305444"></a>

## PlainProps::Upgrade::FOutRange::NewFlags

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 596 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewFlags(uint64 Num,FContext Ctx) const
```

AST · строки 596–599

```
598 Возвращает { .Enums = {.Loose = FFriend::NewRange<FEnumLooseData>(Ctx, Num)} }
```

<a id="sym-305445"></a>

## PlainProps::Upgrade::FOutRange::NewBools

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 600 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewBools(uint64 Num,FContext Ctx) const
```

AST · строки 600–603

```
602 Возвращает { .Arithmetics = {.Loose = FFriend::NewRange<uint8>(Ctx, (Num + 7) / 8)} }
```

<a id="sym-305446"></a>

## PlainProps::Upgrade::FOutRange::NewArithmetics

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 604 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewArithmetics(uint64 Num,FContext Ctx,uint32 SizeOf) const
```

AST · строки 604–607

```
606 Возвращает { .Arithmetics = {.Loose = FFriend::Scratch(Ctx).AllocateZeroed(Num * SizeOf, SizeOf)} }
```

<a id="sym-305447"></a>

## PlainProps::Upgrade::FEnumLoosener::~FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 611 · function

```
PlainProps::Upgrade::FEnumLoosener::~FEnumLoosener()
```

AST · строки 611–618

```
613 Если (Exists() && !IsFlag())
615   Объявляет — TMap<uint64, FEnumeratorId> Empty;
616   Вызывает Swap(reinterpret_cast<FFlatEnumLoosener*>(Ptr & PtrMask)->ConstantNames, Empty)
```

<a id="sym-305448"></a>

## PlainProps::Upgrade::FEnumLooseners::FEnumLooseners

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 620 · function

```
PlainProps::Upgrade::FEnumLooseners::FEnumLooseners(TConstArrayView<FEnumTransformation> Xforms,uint32 InNumStructs)
```

AST · строки 620–624

```
621 Инициализирует — : Data(Xforms.GetData()) , NumStructs(InNumStructs) , NumSchemas(InNumStructs + Xforms.Num())
624 Пустое тело функции.
```

<a id="sym-305449"></a>

## PlainProps::Upgrade::FEnumLooseners::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 626 · function

```
const FEnumLoosener & PlainProps::Upgrade::FEnumLooseners::operator [](FEnumSchemaId Id) const
```

Границы Ctags · строки 626–630

```
628 Вызывает check(Id.Idx >= NumStructs && Id.Idx < NumSchemas)
629 Возвращает Data[Id.Idx - NumStructs].Source
```

<a id="sym-305450"></a>

## PlainProps::Upgrade::ViewLooseners

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 632 · function

```
FEnumLooseners PlainProps::Upgrade::ViewLooseners(FBatchContext & Ctx)
```

Возвращает результат FEnumLooseners с аргументами Ctx.Transformations.Enums, Ctx.Transformations.Schemas.NumStructs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает FEnumLooseners(Ctx.Transformations.Enums, Ctx.Transformations.Schemas.NumStructs)
```

<a id="sym-305451"></a>

## PlainProps::Upgrade::Loosen

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 639 · function

```
FEnumeratorData PlainProps::Upgrade::Loosen(const FFlatEnumLoosener & Loosener,uint64 Constant)
```

AST · строки 639–642

```
641 Возвращает { .Flat = Loosener.ConstantNames.FindChecked(Constant) }
```

<a id="sym-305452"></a>

## PlainProps::Upgrade::Loosen

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 644 · function

```
FEnumeratorData PlainProps::Upgrade::Loosen(const FFlagEnumLoosener & Loosener,uint64 Flags)
```

AST · строки 644–654

```
646 Объявляет — FEnumeratorIdSet Out;
647 Перебор — for (uint8 FlagIdx : BitIndices(Flags))
649   Объявляет — FEnumeratorId Name = Loosener.FlagNames[FlagIdx];
650   Вызывает check(Name.Idx < 64)
651   Обновляет Out.Bits операцией |= с uint64(1) << Name.Idx
653 Возвращает { .Flags = Out }
```

<a id="sym-305453"></a>

## PlainProps::Upgrade::Loosen

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 656 · function

```
FEnumeratorData PlainProps::Upgrade::Loosen(const FEnumLoosener & Loosener,uint64 Constant)
```

AST · строки 656–659

```
658 Возвращает Loosener.IsFlag() ? Loosen(Loosener.AsFlag(), Constant) : Loosen(Loosener.AsFlat(), Constant)
```

<a id="sym-305454"></a>

## PlainProps::Upgrade::Fasten

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 661 · function

```
uint64 PlainProps::Upgrade::Fasten(TConstArrayView<FEnumerator> Enumerators,FEnumeratorId Flat,const FEnumeratorIndexer & Indexer)
```

AST · строки 661–667

```
663 Объявляет — FNameId Name = Indexer.Resolve(Flat);
664 Объявляет — const FEnumerator* Enumerator = Algo::FindBy(Enumerators, Name, &FEnumerator::Name);
665 Вызывает check(Enumerator)
666 Возвращает Enumerator->Constant
```

<a id="sym-305455"></a>

## PlainProps::Upgrade::Fasten

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 669 · function

```
uint64 PlainProps::Upgrade::Fasten(TConstArrayView<FEnumerator> Enumerators,FEnumeratorIdSet Flags,const FEnumeratorIndexer & Indexer)
```

AST · строки 669–678

```
672 Объявляет — uint64 Constants = 0;
673 Перебор — for (FEnumeratorId Flag : Flags)
675   Обновляет Constants операцией |= с Fasten(Enumerators, Flag, Indexer)
677 Возвращает Constants
```

<a id="sym-305456"></a>

## PlainProps::Upgrade::Fasten

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 680 · function

```
uint64 PlainProps::Upgrade::Fasten(FEnumFastener Fastener,FEnumeratorId Flat,const FEnumeratorIndexer & Indexer)
```

AST · строки 680–683

```
682 Возвращает Fastener.Decl ? Fasten(Fastener.Decl->GetEnumerators(), Flat, Indexer) : Flat.Idx
```

<a id="sym-305457"></a>

## PlainProps::Upgrade::Fasten

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 685 · function

```
uint64 PlainProps::Upgrade::Fasten(FEnumFastener Fastener,FEnumeratorIdSet Flags,const FEnumeratorIndexer & Indexer)
```

AST · строки 685–688

```
687 Возвращает Fastener.Decl ? Fasten(Fastener.Decl->GetEnumerators(), Flags, Indexer) : Flags.Bits
```

<a id="sym-305458"></a>

## PlainProps::Upgrade::GetIntegerValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 692 · function

```
uint64 PlainProps::Upgrade::GetIntegerValue(FLeafView In)
```

AST · строки 692–702

```
694 Если (In.Leaf.Type == ELeafType::Bool)
696   Возвращает In.Value.bValue
699 Объявляет — uint64 Out = 0;
700 Вызывает FMemory::Memcpy(&Out, In.Value.Ptr, SizeOf(In.Leaf.Width))
701 Возвращает Out
```

<a id="sym-305459"></a>

## PlainProps::Upgrade::FLooseMemberReader::FLooseMemberReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 704 · function

```
PlainProps::Upgrade::FLooseMemberReader::FLooseMemberReader(const FLooseSchema & Schema,FStructView Source,FEnumLooseners InLooseners,FScratchAllocator & InScratch)
```

AST · строки 704–709

```
705 Инициализирует — : FMemberReader(Source) , Parameters(Schema.Members) , Scratch(InScratch) , Looseners(InLooseners)
709 Пустое тело функции.
```

<a id="sym-305460"></a>

## PlainProps::Upgrade::FLooseMemberReader::Peek

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 711 · function

```
FLooseParameter PlainProps::Upgrade::FLooseMemberReader::Peek() const
```

AST · строки 711–715

```
713 Вызывает check(HasMore())
714 Возвращает Parameters[MemberIdx]
```

<a id="sym-305461"></a>

## PlainProps::Upgrade::FLooseMemberReader::Grab

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 717 · function

```
FLooseValue PlainProps::Upgrade::FLooseMemberReader::Grab()
```

AST · строки 717–756

```
719 Объявляет — FLooseParameter Next = Peek();
720 Если (Next.Type.IsRange())
722   Объявляет — FRangeMember Range = ToLooseRange(Next.Name, Next.Type, FMemberReader::GrabRange());
723   Возвращает { Range.Meta, { .Range = Range.Data } }
725 Иначе
725   Если (Next.Type.IsStruct())
727     Объявляет — FStructView Struct = FMemberReader::GrabStruct();
728     Объявляет — FLooseMetadata Meta = { .IsSet = 1, .Name = Next.Name, .InnermostSchema = Struct.Schema.Id, .Num = Struct.Values.CheckableSize() };
729     Возвращает { Meta, {.Struct = { Struct.Values.Peek() }} }
732 Объявляет — FLeafView Leaf = GrabLeaf();
733 Объявляет — uint64 Value = GetIntegerValue(Leaf);
734 Объявляет — FLooseMetadata Meta = { .IsSet = 1, .Name = Next.Name };
736 Если (Leaf.Enum)
738   Объявляет — const FEnumLoosener& Loosener = Looseners[Leaf.Enum.Get()];
739   Если (Loosener.Needed())
741     Объявляет — FEnumeratorData Data = Next.Type.InnermostType.Enum.FlagMode ? Loosen(Loosener.AsFlag(), Value) : Loosen(Loosener.AsFlat(), Value);
744     Возвращает { Meta, {.Enum = {.Loose = {.Enumerator = Data }}} }
746   Иначе
748     Записывает в Meta.InnermostSchema значение ToOptionalSchema(Leaf.Enum)
749     Возвращает { Meta, {.Enum = {.Source = Value}} }
752 Иначе
754   Возвращает { Meta, FLooseData{.Arithmetic = Value} }
```

<a id="sym-305462"></a>

## PlainProps::Upgrade::FLooseMemberReader::ToLooseRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 758 · function

```
FRangeMember PlainProps::Upgrade::FLooseMemberReader::ToLooseRange(FParameterId Name,FLooseType Type,FRangeView Range)
```

AST · строки 758–779

```
760 Объявляет — FOptionalSchemaId SchemaId = GetSchema(Range).InnermostSchema;
761 Объявляет — FLooseMetadata Meta = { .IsSet = 1, .IsSourceRange = 1, .Name = Name, .InnermostSchema = SchemaId, .Num = Range.Num() };
762 Если (Type.NumRanges > 1)
764   Записывает в Meta.IsSourceRange значение 0
765   Возвращает { Type, Meta, {.Ranges = LoosenRanges(Range.AsRanges())} }
767 Иначе
767   Если (Type.InnermostType.Kind == EInnermostKind::Struct)
769     Возвращает { Type, Meta, {.Structs = {.Source = GetValues(Range).GetData()}} }
771   Иначе
771     Если (Type.InnermostType.Kind == EInnermostKind::Enum)
773       Возвращает { Type, Meta, {.Enums = {.Source = GetValues(Range).GetData()}} }
775     Иначе
777       Возвращает { Type, Meta, {.Arithmetics = {.Source = GetValues(Range).GetData()}} }
```

<a id="sym-305463"></a>

## PlainProps::Upgrade::FLooseMemberReader::LoosenRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 781 · function

```
FLooseNestedRange * PlainProps::Upgrade::FLooseMemberReader::LoosenRanges(FNestedRangeView Ins)
```

AST · строки 781–818

```
783 Вызывает checkSlow(Ins.GetSchema().ItemType.IsRange())
784 Объявляет — FLooseNestedRange* Outs = Scratch.AllocateArray<FLooseNestedRange>(Ins.Num());
785 Объявляет — FLooseNestedRange* OutIt = Outs;
786 Объявляет — FMemberType ItemType = Ins.GetSchema().NestedItemTypes[0];
787 Объявляет — bool bEnum = IsEnum(ItemType);
788 Если (ItemType.IsRange())
790   Перебор — for (FRangeView In : Ins)
792     Записывает в *OutIt++ значение { In.Num(), {.Ranges = LoosenRanges(In.AsRanges())} }
795 Иначе
795   Если (ItemType.IsStruct())
797     Перебор — for (FRangeView In : Ins)
799       Записывает в *OutIt++ значение { In.Num(), {.Structs = {.Source = GetValues(In).GetData()}} }
802   Иначе
802     Если (bEnum)
804       Перебор — for (FRangeView In : Ins)
806         Записывает в *OutIt++ значение { In.Num(), {.Enums = {.Source = GetValues(In).GetData()}} }
809     Иначе
811       Перебор — for (FRangeView In : Ins)
813         Записывает в *OutIt++ значение { In.Num(), {.Arithmetics = {.Source = GetValues(In).GetData()}} }
817 Возвращает Outs
```

<a id="sym-305464"></a>

## PlainProps::Upgrade::PopFirst

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 823 · function

```
T PlainProps::Upgrade::PopFirst(TArrayView<T> & View)
```

AST · строки 823–828

```
825 Объявляет — T Out = View[0];
826 Вызывает View.RightChopInline(1)
827 Возвращает Out
```

<a id="sym-305465"></a>

## PlainProps::Upgrade::PopFront

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 831 · function

```
TArrayView<T> PlainProps::Upgrade::PopFront(TArrayView<T> & View,int32 Num)
```

AST · строки 831–836

```
833 Объявляет — TArrayView<T> Out = View.Slice(0, Num);
834 Вызывает View.RightChopInline(Num)
835 Возвращает Out
```

<a id="sym-305466"></a>

## PlainProps::Upgrade::FOutputStack::FOutputStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 842 · function

```
PlainProps::Upgrade::FOutputStack::FOutputStack(FScratchAllocator & InScratch)
```

AST · строки 842–845

```
843 Инициализирует — : Data(static_cast<FOut*>(InScratch.Allocate(sizeof(FOut) * 2048, alignof(FOut)))) , Scratch(InScratch)
845 Пустое тело функции.
```

<a id="sym-305467"></a>

## PlainProps::Upgrade::AllocateStructMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 847 · function

```
FOut PlainProps::Upgrade::AllocateStructMembers(FOutParameter Param,TConstArrayView<FOutParameter> & InOutParams,FScratchAllocator & Scratch)
```

AST · строки 847–857

```
849 Объявляет — uint32 Num = Param.NumInners;
850 Объявляет — FOut* Members = static_cast<FOut*>(Scratch.Allocate(sizeof(FOut) * Num, alignof(FOut)));
851 Цикл — for (uint8 Idx = 0; Idx < Num; ++Idx)
853   Объявляет — FOutParameter Member = PopFirst(InOutParams);
854   Операция — new (Members + Idx) FOut(Member.NumInners && Param.Type.IsStruct() ? AllocateStructMembers(Member, InOutParams, Scratch) : MoveTemp(Member))
856 Возвращает FOut(Param, Members)
```

<a id="sym-305468"></a>

## PlainProps::Upgrade::FOutputStack::Push

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 859 · function

```
FOuts PlainProps::Upgrade::FOutputStack::Push(TConstArrayView<FOutParameter> Params)
```

AST · строки 859–883

```
861 Вызывает check(Num + Params.Num() < OutputStackSize)
874 Объявляет — const int32 Idx = Num;
875 Цикл с условием — while (!Params.IsEmpty())
877   Объявляет — FOutParameter Param = PopFirst(/* in-out */ Params);
878   Операция — new (Data + Num) FOut(Param.NumInners && Param.Type.IsStruct() ? AllocateStructMembers(Param, /* in-out */ Params, Scratch) : FOut(Param))
879   Операция — ++Num
882 Возвращает MakeArrayView(Data + Idx, Num - Idx)
```

<a id="sym-305469"></a>

## PlainProps::Upgrade::FOutputStack::Pop

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 885 · function

```
void PlainProps::Upgrade::FOutputStack::Pop(int32 InNum)
```

AST · строки 885–890

```
887 Операция — static_assert(std::is_trivially_destructible_v<FOut>);
888 Вызывает checkSlow(Num >= InNum)
889 Обновляет Num операцией -= с InNum
```

<a id="sym-305470"></a>

## PlainProps::Upgrade::FOutputScope::FOutputScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 892 · function

```
PlainProps::Upgrade::FOutputScope::FOutputScope(FOutputStack & InStack,TConstArrayView<FOutParameter> Params)
```

AST · строки 892–895

```
893 Инициализирует — : Stack(InStack) , Outputs(Stack.Push(Params))
895 Пустое тело функции.
```

<a id="sym-305471"></a>

## PlainProps::Upgrade::ViewVersions

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 913 · function

```
TConstArrayView<const FVersionUpgrades * > PlainProps::Upgrade::ViewVersions(const FStructUpgrades & Struct)
```

Возвращает результат MakeArrayView с аргументами Struct.Versions, Struct.NumVersions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–916

```
915 Возвращает MakeArrayView(Struct.Versions, Struct.NumVersions)
```

<a id="sym-305472"></a>

## PlainProps::Upgrade::GetVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 918 · function

```
const FVersionUpgrades * PlainProps::Upgrade::GetVersion(const FStructUpgrades & Struct,uint16 Version)
```

AST · строки 918–922

```
920 Вызывает check(Version >= Struct.FirstVersion && Version < Struct.FirstVersion + Struct.NumVersions)
921 Возвращает Struct.Versions[Version - Struct.FirstVersion]
```

<a id="sym-305473"></a>

## PlainProps::Upgrade::ViewVersionsFrom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 924 · function

```
TConstArrayView<const FVersionUpgrades * > PlainProps::Upgrade::ViewVersionsFrom(const FStructUpgrades & Struct,uint16 FromVersion)
```

AST · строки 924–929

```
926 Объявляет — int32 Skip = FromVersion - Struct.FirstVersion;
927 Вызывает check(Skip >= 0 && Skip <= Struct.NumVersions)
928 Возвращает MakeArrayView(Struct.Versions + Skip, Struct.NumVersions - Skip)
```

<a id="sym-305474"></a>

## PlainProps::Upgrade::ViewNameMatches

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 931 · function

```
TConstArrayView<FMiniSlice> PlainProps::Upgrade::ViewNameMatches(const FVersionUpgrades & Version)
```

AST · строки 931–934

```
933 Возвращает MakeArrayView(Version.NameMatches, static_cast<int32>(Version.NumNames))
```

<a id="sym-305475"></a>

## PlainProps::Upgrade::ViewMatches

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 936 · function

```
TConstArrayView<FMemberMatch> PlainProps::Upgrade::ViewMatches(const FVersionUpgrades & Version)
```

AST · строки 936–939

```
938 Возвращает MakeArrayView(Version.GetMatches(), static_cast<int32>(Version.NumMatches))
```

<a id="sym-305476"></a>

## PlainProps::Upgrade::ViewOps

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 941 · function

```
TConstArrayView<FOp> PlainProps::Upgrade::ViewOps(const FVersionUpgrades & Version)
```

AST · строки 941–944

```
943 Возвращает MakeArrayView(Version.GetOps(), static_cast<int32>(Version.NumOps))
```

<a id="sym-305477"></a>

## PlainProps::Upgrade::AllocateRequiredPartialInputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 949 · function

```
TArrayView<FInputDependencies * > PlainProps::Upgrade::AllocateRequiredPartialInputs(FScratchAllocator & Scratch,TConstArrayView<const FVersionUpgrades * > Versions)
```

AST · строки 949–966

```
951 Объявляет — uint16 MaxOps = 0;
952 Перебор — for (const FVersionUpgrades* Version : Versions)
954   Перебор — for (FOp Op : ViewOps(*Version))
956     Если (Op.NumInputs() > 1)
958       Записывает в MaxOps значение FMath::Max(MaxOps, Version->NumOps)
959       Выходит из ближайшего цикла или switch — break;
964 Объявляет — FInputDependencies** Deps = MaxOps ? Scratch.AllocateArray<FInputDependencies*>(MaxOps, nullptr) : nullptr;
965 Возвращает MakeArrayView(Deps, MaxOps)
```

<a id="sym-305478"></a>

## PlainProps::Upgrade::FInstanceUpgrader::FInstanceUpgrader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 968 · function

```
PlainProps::Upgrade::FInstanceUpgrader::FInstanceUpgrader(FBatchContext & InCtx,const FStructUpgrades & InStruct,uint16 Version)
```

AST · строки 968–975

```
969 Инициализирует — : Ctx(InCtx) , Struct(InStruct) , Current(GetVersion(Struct, Version)) , NumNames(InStruct.Versions[0]->NumNames) , NameToScanIndices(Ctx.Scratch.AllocateArray<uint8>(NumNames, 0)) , PartialInputs(AllocateRequiredPartialInputs(Ctx.Scratch, ViewVersionsFrom(InStruct, Version)))
975 Пустое тело функции.
```

<a id="sym-305479"></a>

## PlainProps::Upgrade::MakeMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 977 · function

```
FLooseMember PlainProps::Upgrade::MakeMember(FLooseParameter Param)
```

AST · строки 977–981

```
979 Объявляет — FLooseValue UnsetNamedValue = {{.Name = Param.Name}, {}};
980 Возвращает FLooseMember(Param.Type, UnsetNamedValue)
```

<a id="sym-305480"></a>

## PlainProps::Upgrade::CreateDummyMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 983 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::CreateDummyMembers(uint16 Num,FBatchContext & Ctx)
```

AST · строки 983–987

```
985 Объявляет — FLooseMember Dummy(Ctx.Obsolete, {});
986 Возвращает MakeArrayView(Ctx.Scratch.AllocateArray<FLooseMember>(Num, Dummy), Num)
```

<a id="sym-305481"></a>

## PlainProps::Upgrade::CreateMembersInNameOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 989 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::CreateMembersInNameOrder(TConstArrayView<FLooseParameter> Params,FBatchContext & Ctx)
```

AST · строки 989–1008

```
991 Вызывает check(Params.Num() > 0)
993 Объявляет — uint16 MaxNameIdx = 0;
994 Перебор — for (FLooseParameter Param : Params)
996   Записывает в MaxNameIdx значение FMath::Max(MaxNameIdx, Param.Name.Idx)
998 Объявляет — const int32 Num = MaxNameIdx + 1;
1000 Объявляет — TArrayView<FLooseMember> Out = CreateDummyMembers(Num, Ctx);
1001 Перебор — for (FLooseParameter Param : Params)
1003   Вызывает check(Out[Param.Name.Idx].GetType().Compare(Ctx.Obsolete))
1004   Записывает в Out[Param.Name.Idx] значение MakeMember(Param)
1007 Возвращает Out
```

<a id="sym-305482"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Expect

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1010 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Expect(const FLooseSchema * Target)
```

AST · строки 1010–1016

```
1012 Вызывает check(!Target || Target->NumMembers <= NumNames)
1013 Записывает в Outcome значение Target ? CreateMembersInNameOrder(Target->GetMembers(), Ctx) : CreateDummyMembers(Ctx.LooseIds.Get(Struct.Id).Num(), Ctx)
1015 Записывает в bUntypedOutcome значение !Target
```

<a id="sym-305483"></a>

## PlainProps::Upgrade::FMatchHelper::FMatchHelper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1020 · function

```
PlainProps::Upgrade::FMatchHelper::FMatchHelper(const FVersionUpgrades & Version)
```

AST · строки 1020–1023

```
1021 Инициализирует — : NameMatches(ViewNameMatches(Version)) , AllMatches(ViewMatches(Version))
1023 Пустое тело функции.
```

<a id="sym-305484"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Feed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1029 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Feed(FLooseMemberReader && It)
```

AST · строки 1029–1037

```
1031 Объявляет — const FMatchHelper Helper(*Current);
1032 Цикл с условием — while (It.HasMore())
1034   Объявляет — FLooseParameter Next = It.Peek();
1035   Вызывает Give(Next.Type, It.Grab(), Helper)
```

<a id="sym-305485"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Feed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1039 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Feed(TConstArrayView<FLooseMember> Members)
```

AST · строки 1039–1050

```
1041 Вызывает check(uint32(Members.Num()) <= NumNames)
1042 Объявляет — const FMatchHelper Helper(*Current);
1043 Перебор — for (FLooseMember Member : Members)
1045   Если (Member)
1047     Вызывает Give(Member.GetType(), Member.GetValue(), Helper)
```

<a id="sym-305486"></a>

## PlainProps::Upgrade::Lookup

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1052 · function

```
const FTransformation & PlainProps::Upgrade::Lookup(const FTransformations & Xforms,FOptionalStructSchemaId Schema,FOptionalDeclId Id)
```

Границы Ctags · строки 1052–1055

```
1054 Возвращает Schema ? Xforms[Schema.Get()] : Xforms[Id.Get()]
```

<a id="sym-305487"></a>

## PlainProps::Upgrade::FindUpgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1057 · function

```
const FTransformation * PlainProps::Upgrade::FindUpgrade(FLooseType Type,FLooseMetadata Meta,FBatchContext & Ctx)
```

AST · строки 1057–1073

```
1059 Если (!Meta.IsSet || Meta.IsFullyUpgraded || !Type.InnermostId)
1061   Возвращает nullptr
1063 Иначе
1063   Если (Type.InnermostType.Kind == EInnermostKind::Struct)
1065     Объявляет — const FTransformation& Xform = Lookup(Ctx.Transformations, ToOptionalStruct(Meta.InnermostSchema), ToOptionalDeclId(Type.InnermostId));
1066     Возвращает Xform.Upgrades ? &Xform : nullptr
1068   Иначе
1070     Вызывает check(Type.InnermostType.Kind == EInnermostKind::Enum)
1071     Возвращает nullptr
```

<a id="sym-305488"></a>

## PlainProps::Upgrade::UpgradeUnmatchedMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1075 · function

```
FORCENOINLINE FLooseMember PlainProps::Upgrade::UpgradeUnmatchedMember(FLooseType Type,FLooseValue Value,const FTransformation & Xform,FBatchContext & Ctx)
```

AST · строки 1075–1082

```
1077 Вызывает checkf(Type.IsStruct(), TEXT("TODO: Upgrade outdated [nested] struct and enum ranges"))
1078 Объявляет — FStructMember In = AsStruct(Type, Value.Meta, Value.Data.Struct);
1079 Объявляет — FInstanceUpgrader Upgrader(Ctx, *Xform.Upgrades, Type.InnermostVersion);
1080 Объявляет — FStructMember Out = Upgrader.Upgrade(In, Xform.TargetSchema);
1081 Возвращает AsMember(Out)
```

<a id="sym-305489"></a>

## PlainProps::Upgrade::LoosenStructRangeOnly

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1085 · function

```
FStructRange PlainProps::Upgrade::LoosenStructRangeOnly(FLooseNestedRange Range,FSchemaId Schema,FScratchAllocator & Scratch)
```

AST · строки 1085–1094

```
1087 Объявляет — FLooseValue* Out = Scratch.AllocateArray<FLooseValue>(Range.Num, FLooseValue{{.IsSet = 1, .InnermostSchema = Schema}});
1088 Объявляет — FSourceStructRangeReader SourceIt(Range.Data.Structs, Range.Num);
1089 Цикл — for (uint64 Idx = 0; Idx < Range.Num; ++Idx)
1091   Записывает в Out[Idx].Data.Struct значение SourceIt.GrabData()
1093 Возвращает { .Loose = Out }
```

<a id="sym-305490"></a>

## PlainProps::Upgrade::LoosenEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1097 · function

```
void PlainProps::Upgrade::LoosenEnums(FEnumLooseData * Dst,TConstArrayView64<T> Src,const LoosenerType & Loosener)
```

AST · строки 1097–1103

```
1099 Перебор — for (T Constant : Src)
1101   Записывает в *Dst++ значение { .Enumerator = Loosen(Loosener, Constant) }
```

<a id="sym-305491"></a>

## PlainProps::Upgrade::BitCastEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1106 · function

```
void PlainProps::Upgrade::BitCastEnums(FEnumLooseData * Dst,TConstArrayView64<T> Src)
```

AST · строки 1106–1112

```
1108 Перебор — for (T Constant : Src)
1110   Записывает в *Dst++ значение { .Enumerator = BitCast<FEnumeratorData>(uint64(Constant)) }
```

<a id="sym-305492"></a>

## PlainProps::Upgrade::LoosenEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1115 · function

```
void PlainProps::Upgrade::LoosenEnums(FEnumLooseData * Dst,const T * Src,uint64 Num,const FEnumLoosener & Loosener)
```

AST · строки 1115–1125

```
1118 Если (!Loosener.Exists())
1120   Возвращает BitCastEnums<T>(Dst, MakeArrayView64(Src, Num))
1123 Возвращает Loosener.IsFlag() ? LoosenEnums<T>(Dst, MakeArrayView64(Src, Num), Loosener.AsFlag()) : LoosenEnums<T>(Dst, MakeArrayView64(Src, Num), Loosener.AsFlat())
```

<a id="sym-305493"></a>

## PlainProps::Upgrade::LoosenEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1127 · function

```
FEnumRange PlainProps::Upgrade::LoosenEnums(ELeafWidth SourceWidth,FLooseNestedRange Range,const FEnumLoosener & Loosener,FScratchAllocator & Scratch)
```

AST · строки 1127–1141

```
1129 Объявляет — const void* Src = Range.Data.Enums.Source;
1130 Объявляет — FEnumLooseData* Dst = Scratch.AllocateArray<FEnumLooseData>(Range.Num);
1131 Выбор ветви — switch (SourceWidth)
1133   Ветка ELeafWidth::B8
1133     Вызывает LoosenEnums(Dst, static_cast<const uint8* >(Src), Range.Num, Loosener)
1133     Выходит из ближайшего цикла или switch — break;
1134   Ветка ELeafWidth::B16
1134     Вызывает LoosenEnums(Dst, static_cast<const uint16*>(Src), Range.Num, Loosener)
1134     Выходит из ближайшего цикла или switch — break;
1135   Ветка ELeafWidth::B32
1135     Вызывает LoosenEnums(Dst, static_cast<const uint32*>(Src), Range.Num, Loosener)
1135     Выходит из ближайшего цикла или switch — break;
1136   Ветка ELeafWidth::B64
1136     Вызывает LoosenEnums(Dst, static_cast<const uint64*>(Src), Range.Num, Loosener)
1136     Выходит из ближайшего цикла или switch — break;
1137   Ветка default
1137     Вызывает check(false)
1137     Выходит из ближайшего цикла или switch — break;
1140 Возвращает { .Loose = Dst }
```

<a id="sym-305494"></a>

## PlainProps::Upgrade::LoosenRangeForInput

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1143 · function

```
FRangeData PlainProps::Upgrade::LoosenRangeForInput(FLooseType Type,FLooseNestedRange Value,FSchemaId SchemaId,FBatchContext & Ctx)
```

AST · строки 1143–1169

```
1145 Вызывает check(Value.Num)
1147 Объявляет — FLooseType ItemType = ItemOf(Type);
1148 Если (ItemType.IsRange())
1150   Перебор — for (FLooseNestedRange& Range : MakeArrayView64(Value.Data.Ranges, Value.Num))
1152     Записывает в Range.Data значение Range.Num ? LoosenRangeForInput(ItemType, Range, SchemaId, Ctx) : Range.Data
1154   Возвращает Value.Data
1156 Иначе
1156   Если (ItemType.IsStruct())
1158     Вызывает check(!Type.InnermostType.Struct.IsDecomposed)
1159     Возвращает { .Structs = LoosenStructRangeOnly(Value, SchemaId, Ctx.Scratch) }
1161   Иначе
1163     Вызывает check(ItemType.IsEnum())
1164     Вызывает check(!Type.InnermostType.Enum.IsDecomposed)
1165     Объявляет — FEnumSchemaId Id(SchemaId);
1166     Объявляет — const FEnumSchema& Schema = ResolveEnumSchema(Ctx.Batch, Id);
1167     Возвращает { .Enums = LoosenEnums(Schema.Width, Value, ViewLooseners(Ctx)[Id], Ctx.Scratch) }
```

<a id="sym-305495"></a>

## PlainProps::Upgrade::LoosenForInput

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1171 · function

```
FLooseValue PlainProps::Upgrade::LoosenForInput(FLooseType Type,FLooseValue Value,FSchemaId SchemaId,FBatchContext & Ctx)
```

AST · строки 1171–1190

```
1173 Если (Type.IsRange())
1175   Вызывает check(Type.NumRanges > 1 || Value.Meta.IsSourceRange)
1176   Если (uint64 Num = Value.Meta.Num)
1178     Записывает в Value.Data.Range значение LoosenRangeForInput(Type, {Value.Meta.Num, Value.Data.Range}, SchemaId, Ctx)
1181 Иначе
1183   Вызывает check(Type.IsEnum())
1184   Записывает в Value.Data.Enum.Loose.Enumerator значение Loosen(ViewLooseners(Ctx)[FEnumSchemaId(SchemaId)], Value.Data.Enum.Source)
1187 Записывает в Value.Meta.InnermostSchema значение NoId
1188 Записывает в Value.Meta.IsSourceRange значение 0
1189 Возвращает Value
```

<a id="sym-305496"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Give

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1192 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Give(FLooseType Type,FLooseValue Value,FMatchHelper Helper)
```

AST · строки 1192–1254

```
1194 Объявляет — FParameterId Name = Value.Meta.Name;
1195 Если (Name.Idx < NumNames)
1197   Объявляет — const FMiniSlice NameMatches = Helper.NameMatches[Name.Idx];
1198   Объявляет — uint8& ScanIdx = NameToScanIndices[Name.Idx];
1199   Операция — Rematch: for (FMemberMatch Match : Helper.AllMatches.Slice(NameMatches.Idx + ScanIdx, NameMatches.Num - ScanIdx)) { ++ScanIdx; check(ScanIdx); if (Match.Type.Compare(Type)) // todo: check code-gen and change WithoutMetadata impl if needed { if (Match.Decomposes()) { Value = Decompose(Type, Value, Match.Idx.Decomp); if (Value.IsMismatch()) { checkSlow(Value.Meta.Mismatch == EMismatch::Inners || Value.Meta.Mismatch == EMismatch::Inputs); Value.Meta.Mismatch = EMismatch::Inputs; goto Done; } checkf(ScanIdx < NameMatches.Num, TEXT("Input decomposition match can't be last match for '%s' in '%s'"), *Print(Name), *Print(Struct.Id)); Match = Helper.AllMatches[NameMatches.Idx + ScanIdx]; ++ScanIdx; checkf(CompareDecomposedAndRecomposed(Match.Type, Type), TEXT("The match after an input decomposition match should be of same type, expected %s, actual %s"), *Print(Type), *Print(Match.Type)); checkf(!Match.Decomposes(), TEXT("Can't input decompose twice")); } else if (Value.Meta.InnermostSchema && (Type.InnermostIsEnum() || Type.IsRange())) { Value = LoosenForInput(Type, Value, Value.Meta.InnermostSchema.Get(), Ctx); } Input(Match, Value); return; } }
1234   Если (const FTransformation* Xform = FindUpgrade(Type, Value.Meta, Ctx))
1238     Объявляет — FLooseMember Upgraded = UpgradeUnmatchedMember(Type, Value, *Xform, Ctx);
1239     Вызывает checkSlow(Name.Idx == Upgraded.GetName().Idx)
1241     Объявляет — bool bVersionUpdated = !Upgraded.GetType().Compare(Type);
1242     Записывает в Type значение Upgraded.GetType()
1243     Записывает в Value значение Upgraded.GetValue()
1245     Если (bVersionUpdated)
1247       Записывает в ScanIdx значение 0
1248       Переходит к метке — goto Rematch;
1252 Операция — Done: Stash(Type, Value);
```

<a id="sym-305497"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Give

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1256 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Give(FLooseType Type,FLooseValue Value)
```

AST · строки 1256–1260

```
1258 Вызывает check(Current)
1259 Вызывает Give(Type, Value, FMatchHelper(*Current))
```

<a id="sym-305498"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Stash

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1262 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Stash(FLooseType Type,FLooseValue Value)
```

AST · строки 1262–1294

```
1264 Объявляет — EMismatch Mismatch = Value.Meta.Mismatch;
1265 Объявляет — FParameterId Name = Value.Meta.Name;
1266 Если (Mismatch != EMismatch::No)
1268 Иначе
1268   Если (Name.Idx >= static_cast<uint32>(Outcome.Num()))
1270     Записывает в Mismatch значение EMismatch::Surplus
1272   Иначе
1272     Если (FLooseMember& Out = Outcome[Name.Idx]; Out)
1274       Записывает в Mismatch значение EMismatch::Duplicate
1275       Вызывает Out.EditTypechecked().SetFirstMismatch(EMismatch::Duplicate)
1277     Иначе
1277       Если (bUntypedOutcome)
1279         Записывает в Out значение FLooseMember(Type, Value)
1280         Завершает вызов без значения
1282       Иначе
1282         Если (Type.Compare(Out.GetType()))
1284           Вызывает Out.SetTypechecked(Value)
1285           Завершает вызов без значения
1287         Иначе
1289           Записывает в Mismatch значение EMismatch::Type
1292 Записывает в Value.Meta.Mismatch значение Mismatch
1293 Вызывает Mismatches.Emplace(Type, Value)
```

<a id="sym-305499"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Input

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1296 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Input(FMemberMatch Match,FLooseValue Value)
```

AST · строки 1296–1335

```
1298 Вызывает check(Match.Idx.Op < Current->NumOps)
1299 Вызывает check(Value.Meta.Mismatch == EMismatch::No)
1300 Объявляет — FOp Op = Current->GetOps()[Match.Idx.Op];
1301 Объявляет — FIn In(Match.Type, Value);
1302 Если (Op.NumInputs() == 1)
1304   Вызывает Run(Op, &In, Match.Recipient)
1306 Иначе
1308   Объявляет — FInputDependencies*& Deps = PartialInputs[Match.Idx.Op];
1309   Если (Deps == nullptr)
1311     Объявляет — FInputDependencies Header = {Op.NumRequiredInputs, Op.NumOptionalInputs};
1312     Объявляет — uint32 Size = offsetof(FInputDependencies, Inputs) + sizeof(FIn) * Op.NumInputs();
1313     Записывает в Deps значение new (Ctx.Scratch.Allocate(Size, alignof(FInputDependencies))) FInputDependencies(Header)
1314     Вызывает FMemory::Memzero(Deps->Inputs, sizeof(FIn) * Op.NumInputs())
1315     Записывает в FirstPartialOpIdx значение FMath::Min(FirstPartialOpIdx, Match.Idx.Op)
1319   Вызывает checkf(!Deps->Inputs[Match.InputIdx], TEXT("Parameter alredy set"))
1320   Записывает в Deps->Inputs[Match.InputIdx] значение In
1323   Объявляет — int32& NumMissing = Match.Type.OptionalParameter ? Deps->MissingOptional : Deps->MissingRequired;
1324   Вызывает check(NumMissing > 0)
1325   Операция — --NumMissing
1327   Если (Deps->MissingRequired + Deps->MissingOptional == 0)
1329     Вызывает Run(Op, Deps->Inputs, Match.Recipient)
1332     Записывает в Deps значение nullptr
```

<a id="sym-305500"></a>

## PlainProps::Upgrade::LoosenStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1337 · function

```
FLooseValue PlainProps::Upgrade::LoosenStruct(const FLooseSchema & LooseSchema,FStructView Source,FEnumLooseners Looseners,FScratchAllocator & Scratch)
```

AST · строки 1337–1349

```
1339 Объявляет — TArray<FLooseMember, TInlineAllocator<16>> Members;
1340 Объявляет — FLooseMemberReader It(LooseSchema, Source, Looseners, Scratch);
1341 Цикл с условием — while (It.HasMore())
1343   Объявляет — FLooseParameter Param = It.Peek();
1344   Вызывает Members.Emplace(Param.Type, It.Grab())
1347 Объявляет — uint64 Num(Members.Num());
1348 Возвращает {{.IsSet = 1, .Num = Num }, {.Struct = {.Loose = Scratch.CloneArray(Num, Members.GetData())}}}
```

<a id="sym-305501"></a>

## PlainProps::Upgrade::ObtainSourceSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1351 · prototype

```
const FLooseSchema & PlainProps::Upgrade::ObtainSourceSchema(FBatchContext & Ctx,FDeclId Id,FStructSchemaId SchemaId)
```

[Разбор связанной реализации](symbols-0306.md#sym-305603)

<a id="sym-305502"></a>

## PlainProps::Upgrade::LoosenItemsForDecomposition

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1353 · function

```
FRangeData PlainProps::Upgrade::LoosenItemsForDecomposition(FLooseType ItemType,FSchemaId SchemaId,FLooseNestedRange Range,FBatchContext & Ctx)
```

AST · строки 1353–1389

```
1355 Если (ItemType.IsRange())
1357   Объявляет — FLooseType InnerItemType = ItemOf(ItemType);
1358   Перебор — for (FLooseNestedRange Item : MakeArrayView64(Range.Data.Ranges, Range.Num))
1360     Вызывает LoosenItemsForDecomposition(InnerItemType, SchemaId, Item, Ctx)
1362   Возвращает {.Ranges = Range.Data.Ranges}
1364 Иначе
1364   Если (ItemType.IsStruct())
1366     Вызывает check(!ItemType.InnermostType.Struct.IsDecomposed)
1367     Объявляет — FDeclId Id = ItemType.InnermostId.Get().AsStructDeclId();
1368     Объявляет — const FLooseSchema& LooseSchema = ObtainSourceSchema(Ctx, Id, FStructSchemaId(SchemaId));
1369     Объявляет — FEnumLooseners Looseners = ViewLooseners(Ctx);
1371     Объявляет — FLooseValue* Out = Ctx.Scratch.AllocateArray<FLooseValue>(Range.Num);
1372     Объявляет — FStructSchemaHandle Schema = { FStructSchemaId(SchemaId), Ctx.Batch };
1373     Объявляет — FSourceStructRangeReader SourceIt(Range.Data.Structs, Range.Num);
1374     Цикл — for (uint64 Idx = 0; Idx < Range.Num; ++Idx)
1376       Записывает в Out[Idx] значение LoosenStruct(LooseSchema, SourceIt.GrabView(Schema), Looseners, Ctx.Scratch)
1379     Возвращает {.Structs = {.Loose = Out}}
1381   Иначе
1383     Вызывает check(ItemType.IsEnum())
1384     Вызывает check(!ItemType.InnermostType.Enum.IsDecomposed)
1385     Объявляет — FEnumSchemaId Id(SchemaId);
1386     Объявляет — const FEnumSchema& Schema = ResolveEnumSchema(Ctx.Batch, Id);
1387     Возвращает { .Enums = LoosenEnums(Schema.Width, Range, ViewLooseners(Ctx)[Id], Ctx.Scratch) }
```

<a id="sym-305503"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1391 · function

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FLooseType Type,FLooseValue Value,uint16 DecompIdx)
```

AST · строки 1391–1412

```
1393 Вызывает check(DecompIdx < Current->NumDecompositions)
1394 Объявляет — uint32 Offset = Current->GetDecompOffsets()[DecompIdx];
1395 Объявляет — const void* Ptr = ((const uint8*)Current) + Offset;
1396 Если (Type.IsRange())
1398   Объявляет — FLooseType ItemType = ItemOf(Type);
1399   Если (FOptionalSchemaId Schema = Value.Meta.InnermostSchema)
1401     Записывает в Value.Data.Range значение LoosenItemsForDecomposition(ItemType, Schema.Get(), {Value.Meta.Num, Value.Data.Range}, Ctx)
1402     Записывает в Value.Meta.InnermostSchema значение NoId
1405   Вызывает Decompose(ItemType, {Value.Meta.Num, Value.Data.Range}, Ptr)
1406   Возвращает Value
1409 Возвращает Type.IsStruct() ? Decompose(AsStruct(Type, Value.Meta, Value.Data.Struct), *static_cast<const FStructDecomposition*>(Ptr)) : Decompose(AsEnum(Type, Value.Meta, Value.Data.Enum), *static_cast<const FEnumDecomposition*>(Ptr))
```

<a id="sym-305504"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1414 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Decompose(FLooseType ItemType,FLooseNestedRange Range,const void * Decomp)
```

AST · строки 1414–1444

```
1416 Если (Range.Num == 0)
1418   Завершает вызов без значения
1420 Иначе
1420   Если (ItemType.IsRange())
1422     Перебор — for (FLooseNestedRange Item : MakeArrayView64(Range.Data.Ranges, Range.Num))
1424       Вызывает Decompose(ItemOf(ItemType), Item, Decomp)
1427   Иначе
1427     Если (ItemType.IsStruct())
1429       Объявляет — const FStructDecomposition& StructDecomp = *static_cast<const FStructDecomposition*>(Decomp);
1430       Перебор — for (FLooseValue& Item : MakeArrayView64(Range.Data.Structs.Loose, Range.Num))
1432         Записывает в Item значение Decompose(AsStruct(ItemType, Item.Meta, Item.Data.Struct), StructDecomp)
1435     Иначе
1437       Объявляет — const FEnumDecomposition& EnumDecomp = *static_cast<const FEnumDecomposition*>(Decomp);
1438       Объявляет — const FLooseMetadata Dummy = {};
1439       Перебор — for (FEnumLooseData& Item : MakeArrayView64(Range.Data.Enums.Loose, Range.Num))
1441         Записывает в Item значение Decompose(AsEnum(ItemType, Dummy, {.Loose = Item}), EnumDecomp).Data.Enum.Loose
```

<a id="sym-305505"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1446 · function

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FLooseType Type,FLooseValue Value,const FEnumDecomposition & Decomp)
```

AST · строки 1446–1450

```
1448 Вызывает check(Value.Meta.IsSet)
1449 Возвращает Decomp.InputOrder.IsEmpty() && Value.Meta.IsFullyUpgraded ? Value : Decompose(AsEnum(Type, Value.Meta, Value.Data.Enum), Decomp)
```

<a id="sym-305506"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1452 · function

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FEnumMember In,const FEnumDecomposition & Decomp)
```

AST · строки 1452–1468

```
1454 Объявляет — FEnumeratorData Enumerator = {};
1455 Если (In.State == ELooseState::Source)
1457   Объявляет — const FEnumLoosener& Loosener = Ctx.Transformations[In.Schema.Get()].Source;
1458   Записывает в Enumerator значение In.FlagMode ? Loosen(Loosener.AsFlag(), In.Data.Source) : Loosen(Loosener.AsFlat(), In.Data.Source)
1461 Иначе
1463   Записывает в Enumerator значение In.Data.Loose.Enumerator
1466 Объявляет — FEnumIndexData Decomposed = Reorder(Enumerator, Decomp.InputOrder, In.FlagMode);
1467 Возвращает { {.IsSet = 1, .Name = In.Name}, {.Enum = {.Loose = {.Decomposed = Decomposed}}} }
```

<a id="sym-305507"></a>

## PlainProps::Upgrade::GetInputIndex

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1470 · function

```
int32 PlainProps::Upgrade::GetInputIndex(FEnumeratorId Name,const TSet<FEnumeratorId> & Order)
```

AST · строки 1470–1475

```
1472 Объявляет — FSetElementId Idx = Order.FindId(Name);
1473 Вызывает check(Idx.IsValidId())
1474 Возвращает Idx.AsInteger()
```

<a id="sym-305508"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reorder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1477 · function

```
FEnumIndexData PlainProps::Upgrade::FInstanceUpgrader::Reorder(FEnumeratorData In,const TSet<FEnumeratorId> & Order,bool bFlagMode)
```

AST · строки 1477–1484

```
1479 Если (Order.IsEmpty())
1481   Возвращает BitCast<FEnumIndexData>(In)
1483 Возвращает bFlagMode ? Reorder(In.Flags, Order) : Reorder(In.Flat, Order)
```

<a id="sym-305509"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reorder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1486 · function

```
FEnumIndexData PlainProps::Upgrade::FInstanceUpgrader::Reorder(FEnumeratorId Flat,const TSet<FEnumeratorId> & Order)
```

AST · строки 1486–1489

```
1488 Возвращает { .Flat = { .Index = static_cast<uint16>(GetInputIndex(Flat, Order)) } }
```

<a id="sym-305510"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reorder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1491 · function

```
FEnumIndexData PlainProps::Upgrade::FInstanceUpgrader::Reorder(FEnumeratorIdSet Flags,const TSet<FEnumeratorId> & Order)
```

AST с фрагментами · строки 1491–1501

```
1493 Объявляет — uint64 Indices = 0;
1494 Перебор — for (FEnumeratorId Flag : Flags)
1496   Объявляет — int32 OutIdx = GetInputIndex(Flag, Order);
1497   Вызывает check(OutIdx < 64)
1498   Обновляет Indices операцией |= с uint64(1) << OutIdx
1500 Возвращает { .Flags { .Bits = Indices } }
```

<a id="sym-305511"></a>

## PlainProps::Upgrade::Fuse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1503 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::Fuse(TArrayView<FLooseMember> As,TConstArrayView<FLooseMember> Bs,FScratchAllocator & Scratch)
```

AST · строки 1503–1529

```
1506 Объявляет — int32 Pos = 0;
1507 Перебор — for (FLooseMember& A : As)
1509   Если (A || A.GetValue().Meta.Mismatch == EMismatch::Missing)
1511     Записывает в As[Pos++] значение A
1516 Вызывает Algo::StableSort(As.Left(Pos), [](FLooseMember A1, FLooseMember A2) { return A1.GetValue().IsMismatch() < A2.GetValue().IsMismatch(); })
1519 Объявляет — TArrayView<FLooseMember> Out(As.GetData(), Pos + Bs.Num());
1520 Если (Out.Num() > As.Num())
1522   Операция — static_assert(std::is_trivially_copyable_v<FLooseMember> && std::is_trivially_destructible_v<FLooseMember>);
1523   Записывает в Out значение MakeArrayView(reinterpret_cast<FLooseMember*>(Scratch.Allocate(Out.NumBytes(), alignof(FLooseMember))), Out.Num())
1524   Вызывает FMemory::Memcpy(Out.GetData(), As.GetData(), As.Left(Pos).NumBytes())
1526 Вызывает FMemory::Memcpy(&Out[Pos], Bs.GetData(), Bs.NumBytes())
1528 Возвращает Out
```

<a id="sym-305512"></a>

## PlainProps::Upgrade::Fuse::__anone0cbe6550102

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1516 · function

```
PlainProps::Upgrade::Fuse::__anone0cbe6550102(FLooseMember A1, FLooseMember A2)
```

Лямбда AST · строки 1516–1516

```
1516 Захват лямбды — []
1516 Возвращает A1.GetValue().IsMismatch() < A2.GetValue().IsMismatch()
```

<a id="sym-305513"></a>

## PlainProps::Upgrade::AddInput

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1531 · function

```
void PlainProps::Upgrade::AddInput(FLooseMember * Expected,FLooseType Type,FLooseValue Value,TArray<FLooseMember> & OutUnexpected)
```

AST · строки 1531–1543

```
1533 Вызывает check(Value.Meta.IsSet)
1534 Если (Expected && Type.Compare(Expected->GetType()))
1536   Вызывает Expected->SetTypechecked(Value)
1538 Иначе
1540   Записывает в Value.Meta.Mismatch значение Expected ? EMismatch::Type : EMismatch::Surplus
1541   Вызывает OutUnexpected.Emplace(Type, Value)
```

<a id="sym-305514"></a>

## PlainProps::Upgrade::FinalizeInputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1545 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::FinalizeInputs(TArrayView<FLooseMember> Expected,TConstArrayView<FLooseMember> Unexpected,FScratchAllocator & Scratch,EMismatch & OutMismatch)
```

AST · строки 1545–1565

```
1548 Перебор — for (FLooseMember& Input : Expected)
1550   Если (!Input && !Input.GetType().OptionalParameter)
1552     Записывает в OutMismatch значение EMismatch::Inputs
1553     Записывает в Input.EditTypechecked().Meta.Mismatch значение EMismatch::Missing
1558 Если (!Unexpected.IsEmpty())
1560   Записывает в OutMismatch значение EMismatch::Inputs
1561   Возвращает Fuse(Expected, Unexpected, Scratch)
1564 Возвращает Expected
```

<a id="sym-305515"></a>

## PlainProps::Upgrade::NewMembersInInputOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1567 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::NewMembersInInputOrder(TConstArrayView<FLooseParameter> Params,FScratchAllocator & Scratch)
```

AST · строки 1567–1576

```
1569 Объявляет — int32 Num = Params.Num();
1570 Объявляет — FLooseMember* OutIt = static_cast<FLooseMember*>(Scratch.Allocate(Num * sizeof(FLooseMember), alignof(FLooseMember)));
1571 Перебор — for (FLooseParameter Param : Params)
1573   Операция — new (OutIt++) FLooseMember(MakeMember(Param))
1575 Возвращает MakeArrayView(OutIt - Num, Num)
```

<a id="sym-305516"></a>

## PlainProps::Upgrade::ReorderInputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1578 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::ReorderInputs(TConstArrayView<FLooseMember> Unsorted,TConstArrayView<FLooseParameter> Params,const TSet<FParameterId> & Order,FScratchAllocator & Scratch,EMismatch & OutMismatch)
```

AST · строки 1578–1594

```
1580 Вызывает check(Params.Num() == Order.Num())
1582 Объявляет — TArray<FLooseMember> Unexpected;
1583 Объявляет — TArrayView<FLooseMember> Expected = NewMembersInInputOrder(Params, Scratch);
1584 Перебор — for (FLooseMember Src : Unsorted)
1586   Если (Src)
1588     Объявляет — FSetElementId Place = Order.FindId(Src.GetName());
1589     Вызывает AddInput(Place.IsValidId() ? &Expected[Place.AsInteger()] : nullptr, Src.GetType(), Src.GetValue(), /* out */ Unexpected)
1593 Возвращает FinalizeInputs(Expected, Unexpected, Scratch, OutMismatch)
```

<a id="sym-305517"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1596 · function

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FStructMember In,const FStructDecomposition & Decomp)
```

AST · строки 1596–1637

```
1598 Вызывает check(In.State != ELooseState::Unset)
1600 Объявляет — const FLooseSchema& To = *Decomp.InputSchema;
1601 Объявляет — TArrayView<FLooseMember> Members;
1602 Объявляет — EMismatch Mismatch = EMismatch::No;
1603 Если (In.State == ELooseState::Source)
1605   Записывает в Members значение Decompose(AsSource(In, Ctx.Batch), Decomp, In.Name, /* out */ Mismatch)
1607 Иначе
1609   Если (In.State == ELooseState::Loose && Decomp.Upgrades)
1611     Объявляет — FInstanceUpgrader Upgrader(Ctx, *Decomp.Upgrades, To.Version);
1612     Объявляет — FStructMember Upgraded = Upgrader.Upgrade(In, &To);
1613     Записывает в Members значение MakeArrayView(Upgraded.Data.Loose, static_cast<int32>(Upgraded.Num))
1614     Записывает в Mismatch значение Upgraded.Mismatch
1616   Иначе
1618     Записывает в Members значение MakeArrayView(In.Data.Loose, static_cast<int32>(In.Num))
1621   Если (!Decomp.InputOrder.IsEmpty())
1623     Записывает в Members значение ReorderInputs(Members, To.GetMembers(), Decomp.InputOrder, Ctx.Scratch, /* out */ Mismatch)
1625   Иначе
1625     Если (Members.Num() > To.NumMembers)
1627       Записывает в Mismatch значение EMismatch::Inputs
1628       Перебор — for (FLooseMember& Surplus : Members.RightChop(To.NumMembers))
1630         Записывает в Surplus.EditTypechecked().Meta.Mismatch значение EMismatch::Surplus
1634 Вызывает check(Members.Num() == To.NumMembers || Mismatch != EMismatch::No)
1636 Возвращает { {.IsSet = 1, .Mismatch = Mismatch, .Name = In.Name, .Num = static_cast<uint32>(Members.Num())}, {.Struct = {.Loose = Members.GetData()}} }
```

<a id="sym-305518"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1639 · function

```
TArrayView<FLooseMember> PlainProps::Upgrade::FInstanceUpgrader::Decompose(FStructView In,const FStructDecomposition & Decomp,FParameterId Name,EMismatch & OutMismatch)
```

AST · строки 1639–1679

```
1641 Объявляет — const FTransformation& Xform = Ctx.Transformations[In.Schema.Id];
1642 Объявляет — const FLooseSchema& From = *Xform.SourceSchema;
1643 Объявляет — const FLooseSchema& To = *Decomp.InputSchema;
1645 Если (Decomp.Upgrades)
1647   Объявляет — FInstanceUpgrader Upgrader(Ctx, *Decomp.Upgrades, To.Version);
1648   Объявляет — FLooseStruct Upgraded = Upgrader.Upgrade(In, From, &To, OutMismatch);
1649   Записывает в OutMismatch значение OutMismatch == EMismatch::Inners ? EMismatch::Inputs : OutMismatch
1650   Объявляет — TArrayView<FLooseMember> Members(Upgraded.Members, Upgraded.Num);
1651   Возвращает Decomp.InputOrder.IsEmpty() ? Members : ReorderInputs(Members, To.GetMembers(), Decomp.InputOrder, Ctx.Scratch, OutMismatch)
1655 Вызывает check(!Xform.Upgrades)
1656 Объявляет — TArrayView<FLooseMember> Expected = NewMembersInInputOrder(To.GetMembers(), Ctx.Scratch);
1657 Объявляет — TArray<FLooseMember> Unexpected;
1658 Объявляет — FLooseMemberReader It(To, In, ViewLooseners(Ctx), Ctx.Scratch);
1659 Объявляет — const TSet<FParameterId>& Order = Decomp.InputOrder;
1660 Если (Order.IsEmpty())
1662   Цикл с условием — while (It.HasMore())
1664     Объявляет — FLooseParameter Param = It.Peek();
1665     Вызывает AddInput(Param.Name.Idx < Expected.Num() ? &Expected[Param.Name.Idx] : nullptr, Param.Type, It.Grab(), /* out */ Unexpected)
1668 Иначе
1670   Цикл с условием — while (It.HasMore())
1672     Объявляет — FLooseParameter Param = It.Peek();
1673     Объявляет — FSetElementId Place = Order.FindId(Param.Name);
1674     Вызывает AddInput(Place.IsValidId() ? &Expected[Place.AsInteger()] : nullptr, Param.Type, It.Grab(), /* out */ Unexpected)
1678 Возвращает FinalizeInputs(Expected, Unexpected, Ctx.Scratch, OutMismatch)
```

<a id="sym-305519"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1681 · function

```
FOuter PlainProps::Upgrade::FInstanceUpgrader::Resolve(uint8 Recipient)
```

AST · строки 1681–1690

```
1683 Объявляет — FInstanceUpgrader* It = this;
1684 Цикл с условием — while (--Recipient)
1686   Записывает в It значение Outer.Instance
1687   Вызывает check(It)
1689 Возвращает It->Outer
```

<a id="sym-305520"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Recompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1692 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Recompose(FRangeData Out,uint64 Num,uint8 Depth,TConstArrayView<FEnumeratorId> Order,FInnermostEnumType Type)
```

AST · строки 1692–1708

```
1694 Если (Depth > 1)
1696   Перебор — for (FLooseNestedRange Inner : TConstArrayView64<FLooseNestedRange>(Out.Ranges, Num))
1698     Вызывает Recompose(Inner.Data, Inner.Num, Depth - 1, Order, Type)
1701 Иначе
1703   Перебор — for (FEnumLooseData& Enum : TArrayView64<FEnumLooseData>(Out.Enums.Loose, Num))
1705     Записывает в Enum.Enumerator значение Recompose(Enum.Decomposed, Order, Type)
```

<a id="sym-305521"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Recompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1711 · function

```
FEnumeratorData PlainProps::Upgrade::FInstanceUpgrader::Recompose(FEnumIndexData In,TConstArrayView<FEnumeratorId> Order,FInnermostEnumType Type)
```

AST · строки 1711–1730

```
1713 Вызывает check(Type.IsDecomposed)
1714 Если (Type.FlagMode)
1716   Объявляет — FEnumeratorIdSet Out = {};
1717   Перебор — for (uint8 InputIdx : In.Flags)
1719     Объявляет — FEnumeratorId Enumerator = Order[InputIdx];
1720     Вызывает check(Enumerator.Idx < 64)
1721     Обновляет Out.Bits операцией |= с uint64(1) << Enumerator.Idx
1724   Возвращает { .Flags = Out }
1726 Иначе
1728   Возвращает { .Flat = Order[In.Flat.Index] }
```

<a id="sym-305522"></a>

## PlainProps::Upgrade::GetRecompOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1732 · function

```
TConstArrayView<FEnumeratorId> PlainProps::Upgrade::GetRecompOrder(const FVersionUpgrades & Version,FOutParameter Output)
```

AST · строки 1732–1736

```
1734 Объявляет — const uint16& Jump = Version.GetRecompJumps()[Output.RecompIdx];
1735 Возвращает MakeArrayView(reinterpret_cast<const FEnumeratorId*>(&Jump + Jump), Output.NumInners)
```

<a id="sym-305523"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Recompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1738 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Recompose(FOuts Outputs,TConstArrayView<FOutParameter> Params)
```

AST · строки 1738–1775

```
1740 Вызывает checkSlow(Outputs.Num() <= Params.Num())
1741 Перебор — for (FLooseMember& Output : FFriend::Edit(Outputs))
1743   Объявляет — FOutParameter Param = PopFirst(Params);
1745   Вызывает check(Output.GetType().CompareAll(Param.Type))
1746   Вызывает checkf(Output || Param.Type.OptionalParameter, TEXT("Required output '%s' missing while upgrading %s"), *Print(Output.GetName()), *Ctx.Debug.Print(Struct.Id))
1749   Если (Param.NumInners)
1751     Если (Param.Type.InnermostType.Kind == EInnermostKind::Enum)
1753       Объявляет — TConstArrayView<FEnumeratorId> Order = GetRecompOrder(*Current, Param);
1754       Объявляет — FLooseValue& OutValue = Output.EditTypechecked();
1755       Если (Param.Type.IsRange())
1757         Вызывает Recompose(OutValue.Data.Range, OutValue.Meta.Num, Param.Type.NumRanges, Order, Param.Type.InnermostType.Enum)
1759       Иначе
1761         Вызывает check(OutValue.Meta.Num == Param.NumInners)
1762         Записывает в OutValue.Meta.Num значение 0
1763         Объявляет — FEnumLooseData& Enum = OutValue.Data.Enum.Loose;
1764         Записывает в Enum.Enumerator значение Recompose(Enum.Decomposed, Order, Param.Type.InnermostType.Enum)
1766       Вызывает Output.MarkEnumRecomposed()
1768     Иначе
1770       Вызывает check(Param.Type.InnermostType.Kind == EInnermostKind::Struct)
1771       Вызывает Output.MarkStructRecomposed()
```

<a id="sym-305524"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Run

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1777 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Run(FOp Op,const FIn * Inputs,uint8 Recipient)
```

AST · строки 1777–1808

```
1779 Объявляет — TConstArrayView<FOutParameter> OutParams(Current->GetOutputs() + Op.Outputs.Idx, Op.Outputs.Num);
1780 Объявляет — FOutputScope Scope(Ctx.OutputStack, OutParams);
1782 Вызывает (*Op.Function)(MakeArrayView(Inputs, Op.NumInputs()), Scope.Outputs, Ctx.OpCtx)
1784 Вызывает Recompose(Scope.Outputs, OutParams)
1786 Если (Recipient)
1788   Объявляет — FOuter To = Resolve(Recipient);
1789   Объявляет — FMatchHelper Helper(*To.Instance->Current);
1790   Перебор — for (const FOut& Output : Scope.Outputs)
1792     Если (const FLooseMember& Member = FFriend::Read(Output))
1794       Вызывает To.Instance->Give(Member.GetType(), Member.GetValue(), Helper)
1798 Иначе
1800   Перебор — for (const FOut& Output : Scope.Outputs)
1802     Если (const FLooseMember& Member = FFriend::Read(Output))
1804       Вызывает Give(Member.GetType(), Member.GetValue())
```

<a id="sym-305525"></a>

## PlainProps::Upgrade::DebugVersionNo

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1810 · function

```
int64 PlainProps::Upgrade::DebugVersionNo(const FStructUpgrades & Struct,const FVersionUpgrades * Version)
```

AST · строки 1810–1814

```
1812 Объявляет — FVersionUpgrades const*const* Pos = Algo::Find(ViewVersions(Struct), Version);
1813 Возвращает Struct.FirstVersion + (Pos - Struct.Versions)
```

<a id="sym-305526"></a>

## PlainProps::Upgrade::CompareAll

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1816 · function

```
bool PlainProps::Upgrade::CompareAll(const FLooseMember & Actual,FLooseParameter Expected)
```

AST · строки 1816–1819

```
1818 Возвращает Actual.GetName() == Expected.Name && Actual.GetType().CompareAll(Expected.Type)
```

<a id="sym-305527"></a>

## PlainProps::Upgrade::MakeMissingInputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1822 · function

```
void PlainProps::Upgrade::MakeMissingInputs(TArrayView<FIn> OutInputs,TConstArrayView<FLooseParameter> OptionalInputs)
```

AST · строки 1822–1838

```
1824 Объявляет — int32 Idx = 0;
1825 Перебор — for (FIn& Input : OutInputs)
1827   Если (FLooseMember& In = FFriend::Edit(Input))
1829     Вызывает check(!In.GetType().OptionalParameter || CompareAll(In, OptionalInputs[Idx]))
1830     Обновляет Idx операцией += с In.GetType().OptionalParameter
1832   Иначе
1834     Записывает в In значение MakeMember(OptionalInputs[Idx++])
1837 Вызывает check(Idx == OptionalInputs.Num())
```

<a id="sym-305528"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Flush

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1840 · function

```
void PlainProps::Upgrade::FInstanceUpgrader::Flush()
```

AST · строки 1840–1867

```
1842 Вызывает check(Current)
1844 Если (FirstPartialOpIdx != 0xFFFF)
1846   Объявляет — uint32 OpIdx = FirstPartialOpIdx;
1847   Перебор — for (FInputDependencies* Deps : PartialInputs.Slice(OpIdx, Current->NumOps - OpIdx))
1849     Если (Deps)
1852       Вызывает checkf(Deps->MissingRequired == 0, TEXT("Required input missing for op %d when upgrading version %lld of %s"), OpIdx, DebugVersionNo(Struct, Current), *Ctx.Debug.Print(Struct.Id))
1854       Вызывает check(Deps->MissingOptional > 0)
1855       Объявляет — FOp Op = Current->GetOps()[OpIdx];
1856       Вызывает check(Deps->MissingOptional < Op.NumOptionalInputs + (Op.NumRequiredInputs > 0))
1857       Вызывает MakeMissingInputs(/* out */ MakeArrayView(Deps->Inputs, Op.NumInputs()), MakeArrayView(Current->GetOptionalInputs() + Op.OptionalInputIdx, Op.NumOptionalInputs))
1858       Вызывает Run(Op, Deps->Inputs, /* Recipient, inputs already given to this */ 0)
1860     Операция — ++OpIdx
1863   Записывает в FirstPartialOpIdx значение 0xFFFF
1866 Записывает в Current значение nullptr
```

<a id="sym-305529"></a>

## PlainProps::Upgrade::RenameMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1869 · function

```
void PlainProps::Upgrade::RenameMembers(TArrayView<FLooseMember> Members,const FParameterIndexer & From,FParameterIndexer & To)
```

AST · строки 1869–1884

```
1871 Перебор — for (FLooseMember& Member : Members)
1873   Если (Member || Member.IsMismatch())
1875     Объявляет — FOptionalMemberId Name = From.Resolve(Member.GetName());
1876     Объявляет — FParameterId Reindexed = To.Index(Name);
1877     Вызывает Member.Rename(Reindexed)
1879   Иначе
1881     Вызывает Member.Rename({})
```

<a id="sym-305530"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Finish

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1886 · function

```
FLooseStruct PlainProps::Upgrade::FInstanceUpgrader::Finish(EMismatch & OutMismatch)
```

AST · строки 1886–1911

```
1888 Вызывает Flush()
1890 Если (Struct.Id != Struct.FinalId)
1892   Вызывает RenameMembers(Outcome, Ctx.LooseIds.Get(Struct.Id), Ctx.LooseIds.Get(Struct.FinalId))
1895 Перебор — for (const FLooseMember& Member : Outcome)
1897   Если (!Member && !Member.IsOptional() && !Algo::FindByPredicate(Mismatches, [&Member](const FLooseMember& Mismatch) { return Member.GetName() == Mismatch.GetName(); }))
1900     Записывает в Mismatches.Add_GetRef(Member).EditTypechecked().Meta.Mismatch значение EMismatch::Missing
1904 Если (Mismatches.Num() > 0)
1906   Записывает в OutMismatch значение EMismatch::Inners
1907   Записывает в Outcome значение Fuse(Outcome, Mismatches, Ctx.Scratch)
1910 Возвращает { Struct.FinalId, Struct.FinalVersion, static_cast<uint16>(Outcome.Num()), Outcome.GetData() }
```

<a id="sym-305531"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Finish::__anone0cbe6550202

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1898 · function

```
PlainProps::Upgrade::FInstanceUpgrader::Finish::__anone0cbe6550202(const FLooseMember& Mismatch)
```

Лямбда AST · строки 1898–1898

```
1898 Захват лямбды — [&Member]
1898 Возвращает Member.GetName() == Mismatch.GetName()
```

<a id="sym-305532"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1913 · function

```
FString PlainProps::Upgrade::FInstanceUpgrader::Print(FParameterId Parameter) const
```

AST · строки 1913–1916

```
1915 Возвращает Ctx.Debug.Print(Ctx.LooseIds.Get(Struct.Id).Resolve(Parameter))
```

<a id="sym-305533"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1918 · function

```
FString PlainProps::Upgrade::FInstanceUpgrader::Print(FLooseType Type) const
```

Возвращает результат Ctx.Debug.Print с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1918–1921

```
1920 Возвращает Ctx.Debug.Print(Type)
```

<a id="sym-305534"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1923 · function

```
FLooseStruct PlainProps::Upgrade::FInstanceUpgrader::Upgrade(FStructView In,const FLooseSchema & From,const FLooseSchema * To,EMismatch & OutMismatch)
```

AST · строки 1923–1929

```
1925 Вызывает check(Current == GetVersion(Struct, From.Version))
1926 Вызывает Expect(To)
1927 Вызывает Feed(FLooseMemberReader(From, In, ViewLooseners(Ctx), Ctx.Scratch))
1928 Возвращает Finish(OutMismatch)
```

<a id="sym-305535"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1931 · function

```
FLooseStruct PlainProps::Upgrade::FInstanceUpgrader::Upgrade(FLooseStruct In,const FLooseSchema * To,EMismatch & OutMismatch)
```

AST · строки 1931–1937

```
1933 Вызывает check(Current == GetVersion(Struct, In.Version))
1934 Вызывает Expect(To)
1935 Вызывает Feed(MakeArrayView(In.Members, In.Num))
1936 Возвращает Finish(OutMismatch)
```

<a id="sym-305536"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1939 · function

```
FStructMember PlainProps::Upgrade::FInstanceUpgrader::Upgrade(FStructMember In,const FLooseSchema * To,FOuter InOuter)
```

AST · строки 1939–1971

```
1941 Вызывает check(Current == GetVersion(Struct, In.Version))
1942 Вызывает check(In.Mismatch == EMismatch::No)
1944 Записывает в Outer значение InOuter
1945 Вызывает Expect(To)
1947 Выбор ветви — switch (In.State)
1949   Ветка ELooseState::Source
1951     Объявляет — const FLooseSchema& SourceSchema = *Ctx.Transformations[In.Schema.Get()].SourceSchema;
1952     Вызывает check(SourceSchema.Version == In.Version)
1953     Вызывает Feed(FLooseMemberReader(SourceSchema, AsSource(In, Ctx.Batch), ViewLooseners(Ctx), Ctx.Scratch))
1954     Выходит из ближайшего цикла или switch — break;
1956   Ветка ELooseState::Loose
1957     Вызывает Feed(MakeArrayView(In.Data.Loose, In.Num))
1958     Выходит из ближайшего цикла или switch — break;
1959   Ветка ELooseState::UpgradedLoose
1960     Вызывает checkf(false, TEXT("Already fully upgraded"))
1961     Выходит из ближайшего цикла или switch — break;
1962   Ветка default
1963     Вызывает checkf(false, TEXT("Unset"))
1964     Выходит из ближайшего цикла или switch — break;
1967 Объявляет — EMismatch Mismatch = EMismatch::No;
1968 Объявляет — FLooseStruct Out = Finish(Mismatch);
1970 Возвращает { Out.Id, NoId, In.Name, Out.Version, ELooseState::UpgradedLoose, Mismatch, Out.Num, { .Loose = Out.Members } }
```

<a id="sym-305537"></a>

## PlainProps::Upgrade::FImplicitFlags::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1977 · function

```
uint64 PlainProps::Upgrade::FImplicitFlags::operator [](int32 Idx) const
```

AST · строки 1977–1977

```
1977 Возвращает uint64(1) << Idx
```

<a id="sym-305538"></a>

## PlainProps::Upgrade::FImplicitConstants::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1982 · function

```
uint64 PlainProps::Upgrade::FImplicitConstants::operator [](int32 Idx) const
```

Возвращает результат uint64 с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1982–1982

```
1982 Возвращает uint64(Idx)
```

<a id="sym-305539"></a>

## PlainProps::Upgrade::MatchEnumerators

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 1986 · function

```
bool PlainProps::Upgrade::MatchEnumerators(TConstArrayView<FEnumerator> Declaration,TConstArrayView<FNameId> Names,T Constants)
```

AST · строки 1986–2007

```
1988 Если (Names.Num() > Declaration.Num())
1990   Возвращает false
1993 Цикл — for (int32 Idx = 0; Idx < Names.Num(); ++Idx)
1995   Объявляет — FEnumerator Needed = {Names[Idx], Constants[Idx]};
1996   Объявляет — int32 FoundIdx = Declaration.Find(Needed);
1997   Если (FoundIdx == INDEX_NONE)
1999     Возвращает false
2003   Вызывает Declaration.RightChopInline(FoundIdx == 0)
2006 Возвращает true
```

<a id="sym-305540"></a>

## PlainProps::Upgrade::MatchEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2010 · function

```
bool PlainProps::Upgrade::MatchEnum(const FEnumDeclaration & Decl,const FEnumSchema & Schema)
```

AST · строки 2010–2034

```
2014 Если (Decl.Width != Schema.Width)
2016   Возвращает false
2019 Объявляет — TConstArrayView<FEnumerator> Enumerators = Decl.GetEnumerators();
2020 Объявляет — TConstArrayView<FNameId> SchemaNames(Schema.Footer, Schema.Num);
2021 Если (!Schema.ExplicitConstants)
2023   Возвращает Schema.FlagMode ? MatchEnumerators(Enumerators, SchemaNames, FImplicitFlags{}) : MatchEnumerators(Enumerators, SchemaNames, FImplicitConstants{})
2026 Иначе
2026   Выбор ветви — switch (Schema.Width)
2028     Ветка ELeafWidth::B8
2028       Возвращает MatchEnumerators(Enumerators, SchemaNames, GetConstants<uint8>(Schema))
2029     Ветка ELeafWidth::B16
2029       Возвращает MatchEnumerators(Enumerators, SchemaNames, GetConstants<uint16>(Schema))
2030     Ветка ELeafWidth::B32
2030       Возвращает MatchEnumerators(Enumerators, SchemaNames, GetConstants<uint32>(Schema))
2031     Ветка ELeafWidth::B64
2031       Возвращает MatchEnumerators(Enumerators, SchemaNames, GetConstants<uint64>(Schema))
2032     Ветка default
2032       Вызывает check(false)
2032       Возвращает false
```

<a id="sym-305541"></a>

## PlainProps::Upgrade::MatchStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2039 · function

```
bool PlainProps::Upgrade::MatchStruct(const FStructDeclaration & Decl,const FStructSchema & Schema,FInnerIds RuntimeIds)
```

AST · строки 2039–2097

```
2041 Объявляет — bool bSkipSuperSchema = SkipDeclaredSuperSchema(Schema.Inheritance);
2042 Объявляет — uint16 NamedInnerSchemas = static_cast<uint16>(Schema.NumInnerSchemas - bSkipSuperSchema);
2045 Объявляет — uint16 D[4] = { Decl.Version, Decl.NumMembers, Decl.NumInnerIds, Decl.NumInnerRanges };
2046 Объявляет — uint16 S[4] = { Schema.Version, Schema.NumMembers, NamedInnerSchemas, Schema.NumRangeTypes };
2047 Если (BitCast<uint64>(D) != BitCast<uint64>(S))
2049   Возвращает false
2053 Если (!Algo::Compare(Decl.GetMemberOrder(), Schema.GetMemberNames()))
2055   Возвращает false
2060 Объявляет — uint32 NumMemberTypes = Decl.NumMembers + Decl.NumInnerRanges;
2061 Если (FMemory::Memcmp(Decl.GetTypes(), Schema.Footer, NumMemberTypes * sizeof(FMemberType)) != 0)
2063   Возвращает false
2067 Объявляет — FOptionalDeclId SchemaSuper = Schema.GetSuper() ? ToOptional(RuntimeIds[Schema.GetSuper().Get()]) : NoId;
2068 Если (Decl.Super != SchemaSuper)
2070   Возвращает false
2074 Если (NamedInnerSchemas > 0)
2076   Объявляет — const FInnerId* DeclIdIt = Decl.GetInnerIds();
2077   Объявляет — const FSchemaId* SchemaIdIt = Schema.GetInnerSchemas();
2078   Объявляет — const FSchemaId* SchemaIdEnd = SchemaIdIt + NamedInnerSchemas;
2079   Объявляет — TConstArrayView<FMemberType> RangeTypes = Schema.GetRangeTypes();
2080   Объявляет — uint16 RangeTypeIdx = 0;
2081   Перебор — for (FMemberType Member : MakeArrayView(Schema.Footer + bSkipSuperSchema, Schema.NumMembers - bSkipSuperSchema))
2083     Объявляет — FMemberType Innermost = Member.IsRange() ? GrabInnerRangeTypes(RangeTypes, /* in-out */ RangeTypeIdx).Last() : Member;
2084     Если (IsStructOrEnum(Innermost))
2086       Объявляет — FInnerId SchemaId = RuntimeIds[*SchemaIdIt++];
2087       Объявляет — FInnerId DeclId = *DeclIdIt++;
2088       Если (SchemaId != DeclId)
2090         Возвращает false
2096 Возвращает true
```

<a id="sym-305542"></a>

## PlainProps::Upgrade::FMemberTypeIterator::FMemberTypeIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2116 · function

```
PlainProps::Upgrade::FMemberTypeIterator::FMemberTypeIterator(TConstArrayView<FMemberType> TypesWithoutSuper,TConstArrayView<FMemberType> RangeTypes)
```

AST · строки 2116–2121

```
2117 Инициализирует — : TypeIt(TypesWithoutSuper.GetData()) , TypeEnd(TypeIt + TypesWithoutSuper.Num()) , RangeIt(RangeTypes.GetData()) , RangeEnd(RangeIt + RangeTypes.Num())
2121 Пустое тело функции.
```

<a id="sym-305543"></a>

## PlainProps::Upgrade::FMemberTypeIterator::~FMemberTypeIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2123 · function

```
PlainProps::Upgrade::FMemberTypeIterator::~FMemberTypeIterator()
```

AST · строки 2123–2127

```
2125 Вызывает check(TypeIt == TypeEnd)
2126 Вызывает check(RangeIt == RangeEnd)
```

<a id="sym-305544"></a>

## PlainProps::Upgrade::FMemberTypeIterator::Grab

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2129 · function

```
FNestedMemberType PlainProps::Upgrade::FMemberTypeIterator::Grab()
```

AST · строки 2129–2134

```
2131 Вызывает check(TypeIt < TypeEnd)
2132 Объявляет — FMemberType Type = *TypeIt++;
2133 Возвращает Type.IsRange() ? GrabInnerRanges(Type) : FNestedMemberType{Type}
```

<a id="sym-305545"></a>

## PlainProps::Upgrade::FMemberTypeIterator::GrabInnerRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2136 · function

```
FNestedMemberType PlainProps::Upgrade::FMemberTypeIterator::GrabInnerRanges(FMemberType Type)
```

AST · строки 2136–2144

```
2138 Объявляет — const FMemberType* Out = RangeIt;
2139 Цикл с условием — while ((RangeIt++)->IsRange())
2141   Вызывает check(RangeIt <= RangeEnd)
2143 Возвращает {Type, static_cast<uint32>(RangeIt - Out), Out}
```

<a id="sym-305546"></a>

## PlainProps::Upgrade::FMidMemberType::FMidMemberType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2149 · function

```
PlainProps::Upgrade::FMidMemberType::FMidMemberType(FNestedMemberType In)
```

AST · строки 2149–2154

```
2150 Инициализирует — : NumRanges(static_cast<uint8>(In.NumInnerRanges)) , Innermost(In.NumInnerRanges ? In.InnerRangeTypes[In.NumInnerRanges - 1] : In.Type)
2153 Вызывает check(In.NumInnerRanges < MaxRangeNesting)
```

<a id="sym-305547"></a>

## PlainProps::Upgrade::FSchemaInnermostIdIterator::GrabStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2168 · function

```
FInnerId PlainProps::Upgrade::FSchemaInnermostIdIterator::GrabStruct(uint16 & OutVersion)
```

AST · строки 2168–2173

```
2170 Записывает в OutVersion значение StructVersions[It->Idx]
2171 Объявляет — FSchemaId Id = *It++;
2172 Возвращает RuntimeIds[Id]
```

<a id="sym-305548"></a>

## PlainProps::Upgrade::FSchemaInnermostIdIterator::GrabEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2175 · function

```
FInnerId PlainProps::Upgrade::FSchemaInnermostIdIterator::GrabEnum(EEnumMode & OutMode)
```

AST · строки 2175–2180

```
2177 Записывает в OutMode значение EnumFlagModes[It->Idx - StructVersions.Num()] ? EEnumMode::Flag : EEnumMode::Flat
2178 Объявляет — FSchemaId Id = *It++;
2179 Возвращает RuntimeIds[Id]
```

<a id="sym-305549"></a>

## PlainProps::Upgrade::FDeclaredInnermostIdIterator::Grab

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2189 · function

```
FInnerId PlainProps::Upgrade::FDeclaredInnermostIdIterator::Grab()
```

AST · строки 2189–2192

```
2191 Возвращает *It++
```

<a id="sym-305550"></a>

## PlainProps::Upgrade::FDeclaredInnermostIdIterator::GrabStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2194 · function

```
FInnerId PlainProps::Upgrade::FDeclaredInnermostIdIterator::GrabStruct(uint16 & OutVersion)
```

AST · строки 2194–2198

```
2196 Записывает в OutVersion значение Declarations.Get(It->AsStruct()).Version
2197 Возвращает Grab()
```

<a id="sym-305551"></a>

## PlainProps::Upgrade::FDeclaredInnermostIdIterator::GrabEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2200 · function

```
FInnerId PlainProps::Upgrade::FDeclaredInnermostIdIterator::GrabEnum(EEnumMode & OutMode)
```

AST · строки 2200–2204

```
2202 Записывает в OutMode значение Declarations.Get(It->AsEnum()).Mode
2203 Возвращает Grab()
```

<a id="sym-305552"></a>

## PlainProps::Upgrade::ArithmeticToInnermost

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2207 · function

```
FInnermostType PlainProps::Upgrade::ArithmeticToInnermost(ELeafType Type,ELeafWidth Width)
```

AST · строки 2207–2225

```
2210 Объявляет — static constexpr EInnermostKind SInts[4] = {EInnermostKind::S8, EInnermostKind::S16, EInnermostKind::S32, EInnermostKind::S64};
2211 Объявляет — static constexpr EInnermostKind UInts[4] = {EInnermostKind::U8, EInnermostKind::U16, EInnermostKind::U32, EInnermostKind::U64};
2212 Объявляет — static constexpr EInnermostKind Chars[4] = {EInnermostKind::UTF8, EInnermostKind::UTF16, EInnermostKind::UTF32, EInnermostKind::UTF32};
2213 Объявляет — static constexpr EInnermostKind Floats[4] = {EInnermostKind::F32, EInnermostKind::F32, EInnermostKind::F32, EInnermostKind::F64};
2215 Выбор ветви — switch (Type)
2217   Ветка ELeafType::Bool
2217     Возвращает { .Kind = EInnermostKind::Bool }
2218   Ветка ELeafType::IntS
2218     Возвращает { .Kind = SInts[(uint8)Width] }
2219   Ветка ELeafType::IntU
2219     Возвращает { .Kind = UInts[(uint8)Width] }
2220   Ветка ELeafType::Float
2220     Возвращает { .Kind = Floats[(uint8)Width] }
2221   Ветка ELeafType::Hex
2221     Возвращает { .Kind = UInts[(uint8)Width] }
2222   Ветка ELeafType::Unicode
2222     Возвращает { .Kind = Chars[(uint8)Width] }
2223   Ветка default
2223     Вызывает check(false)
2223     Возвращает {}
```

<a id="sym-305553"></a>

## PlainProps::Upgrade::GrabInnermost

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2229 · function

```
FInnermostType PlainProps::Upgrade::GrabInnermost(InnermostIterator & InnermostIt,FMemberType In,FOptionalInnerId & OutId,uint16 & OutVersion)
```

AST · строки 2229–2251

```
2231 Если (In.IsStruct())
2233   Объявляет — FStructType InStruct = In.AsStruct();
2234   Если (InStruct.IsDynamic)
2236     Возвращает { .Struct = { EInnermostKind::Struct, /* IsDynamic */ 1, InStruct.IsSuper } }
2238   Записывает в OutId значение ToOptional(InnermostIt.GrabStruct(OutVersion))
2239   Возвращает { .Struct = { EInnermostKind::Struct, /* IsDynamic */ 0, InStruct.IsSuper } }
2242 Объявляет — FUnpackedLeafType Leaf = In.AsLeaf();
2243 Если (Leaf.Type == ELeafType::Enum)
2245   Объявляет — EEnumMode Mode;
2246   Записывает в OutId значение ToOptional(InnermostIt.GrabEnum(/* out */ Mode))
2247   Возвращает { .Enum = { EInnermostKind::Enum, Mode == EEnumMode::Flag } }
2250 Возвращает ArithmeticToInnermost(Leaf.Type, Leaf.Width)
```

<a id="sym-305554"></a>

## PlainProps::Upgrade::FSourceLooseTypeIterator::FSourceLooseTypeIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2256 · function

```
PlainProps::Upgrade::FSourceLooseTypeIterator::FSourceLooseTypeIterator(const FStructSchema & Struct,const FSourceSchemas & Schemas)
```

AST · строки 2256–2258

```
2257 Инициализирует — : FSourceLooseTypeIterator(Struct, Schemas.RuntimeIds, Schemas.StructVersions, Schemas.EnumFlagModes)
2258 Пустое тело функции.
```

<a id="sym-305555"></a>

## PlainProps::Upgrade::FSourceLooseTypeIterator::FSourceLooseTypeIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2260 · function

```
PlainProps::Upgrade::FSourceLooseTypeIterator::FSourceLooseTypeIterator(const FStructSchema & Struct,FInnerIds RuntimeIds,TConstArrayView<uint16> Versions,const TBitArray<> & FlagModes)
```

AST · строки 2260–2264

```
2261 Инициализирует — : SkipSuper(SkipDeclaredSuperSchema(Struct.Inheritance)) , TypeIt(Struct.GetMemberTypes().LeftChop(SkipSuper), Struct.GetRangeTypes()) , InnerIdIt({Struct.GetInnerSchemas() + SkipSuper, RuntimeIds, Versions, FlagModes})
2264 Пустое тело функции.
```

<a id="sym-305556"></a>

## PlainProps::Upgrade::FSourceLooseTypeIterator::Grab

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2270 · function

```
FLooseType PlainProps::Upgrade::FSourceLooseTypeIterator::Grab()
```

AST · строки 2270–2276

```
2272 Объявляет — FMidMemberType Mid = TypeIt.Grab();
2273 Объявляет — FLooseType Out = { .NumRanges = Mid.NumRanges };
2274 Записывает в Out.InnermostType значение GrabInnermost(/* in-out */ InnerIdIt, Mid.Innermost, Out.InnermostId, Out.InnermostVersion)
2275 Возвращает Out
```

<a id="sym-305557"></a>

## PlainProps::Upgrade::FTargetLooseTypeIterator::FTargetLooseTypeIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2282 · function

```
PlainProps::Upgrade::FTargetLooseTypeIterator::FTargetLooseTypeIterator(const FStructDeclaration & Struct,const IDeclarations & Types)
```

AST · строки 2282–2286

```
2283 Инициализирует — : TypeIt(MakeArrayView(Struct.GetTypes(), Struct.NumMembers), MakeArrayView(Struct.GetInnerRangeTypes(), Struct.NumInnerRanges)) , InnerIdIt({Struct.GetInnerIds(), Types})
2286 Пустое тело функции.
```

<a id="sym-305558"></a>

## PlainProps::Upgrade::FTargetLooseTypeIterator::GrabLoose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2291 · function

```
FLooseType PlainProps::Upgrade::FTargetLooseTypeIterator::GrabLoose()
```

AST · строки 2291–2297

```
2293 Объявляет — FMidMemberType Mid = TypeIt.Grab();
2294 Объявляет — FLooseType Out = { .NumRanges = Mid.NumRanges };
2295 Записывает в Out.InnermostType значение GrabInnermost(/* in-out */ InnerIdIt, Mid.Innermost, Out.InnermostId, Out.InnermostVersion)
2296 Возвращает Out
```

<a id="sym-305559"></a>

## PlainProps::Upgrade::FTargetLooseTypeIterator::GrabSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2299 · function

```
FMemberSchema PlainProps::Upgrade::FTargetLooseTypeIterator::GrabSchema()
```

AST · строки 2299–2306

```
2301 Объявляет — FNestedMemberType Mid = TypeIt.Grab();
2302 Объявляет — FMemberType InnerRangeType = Mid.InnerRangeTypes ? Mid.InnerRangeTypes[0] : Mid.Type;
2303 Объявляет — FMemberType InnermostType = Mid.NumInnerRanges ? Mid.InnerRangeTypes[Mid.NumInnerRanges - 1] : Mid.Type;
2304 Объявляет — FOptionalInnerId InnermostId = IsStructOrEnum(InnermostType) ? ToOptional(InnerIdIt.Grab()) : NoId;
2305 Возвращает { Mid.Type, InnerRangeType, static_cast<uint16>(Mid.NumInnerRanges), InnermostId, Mid.InnerRangeTypes }
```

<a id="sym-305560"></a>

## PlainProps::Upgrade::FBatchRun::FBatchRun

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2312 · function

```
PlainProps::Upgrade::FBatchRun::FBatchRun(const FHistory & Upgrades,FScratchAllocator & InScratch,TConstArrayView<FInnerId> InnerIds)
```

AST · строки 2312–2319

```
2313 Инициализирует — : RuntimeIds{{InnerIds}} , History(Upgrades) , Scratch(InScratch) , Debug(Upgrades.Ids, History.LooseIds)
2318 Записывает в TlsDebug значение &Debug
```

<a id="sym-305561"></a>

## PlainProps::Upgrade::FBatchRun::~FBatchRun

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2320 · function

```
PlainProps::Upgrade::FBatchRun::~FBatchRun()
```

Выполняет присваивание TlsDebug из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2320–2323

```
2322 Записывает в TlsDebug значение nullptr
```

<a id="sym-305562"></a>

## PlainProps::Upgrade::FBatchRun::CreateTransformations

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2332 · prototype

```
void PlainProps::Upgrade::FBatchRun::CreateTransformations(const TBitArray<> & MatchingSchemas,const FSchemaBatch & Batch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305604)

<a id="sym-305563"></a>

## PlainProps::Upgrade::FBatchRun::UpgradeOrRebuild

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2333 · prototype

```
FUpgradedInstance PlainProps::Upgrade::FBatchRun::UpgradeOrRebuild(FStructView Source)
```

[Разбор связанной реализации](symbols-0306.md#sym-305608)

<a id="sym-305564"></a>

## PlainProps::Upgrade::FBatchRun::UpgradeStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2334 · prototype

```
FUpgradedInstance PlainProps::Upgrade::FBatchRun::UpgradeStruct(FStructView Source,FTransformation Xform) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305607)

<a id="sym-305565"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2335 · prototype

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::RebuildStruct(FStructView Source) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305626)

<a id="sym-305566"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2336 · prototype

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::RebuildStruct(FStructView Source,FDeclId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305627)

<a id="sym-305567"></a>

## PlainProps::Upgrade::FBatchRun::RebuildMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2337 · prototype

```
void PlainProps::Upgrade::FBatchRun::RebuildMembers(FMemberBuilder & Out,FStructView Source,FDeclId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305628)

<a id="sym-305568"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2338 · prototype

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FMemberReader & It) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305629)

<a id="sym-305569"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2339 · prototype

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FLeafView Leaf) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305630)

<a id="sym-305570"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2340 · prototype

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FMemberType Type,FRangeView Range) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305632)

<a id="sym-305571"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2341 · prototype

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FStructView Struct) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305633)

<a id="sym-305572"></a>

## PlainProps::Upgrade::FBatchRun::RebuildRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2342 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildRange(FRangeView Range) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305634)

<a id="sym-305573"></a>

## PlainProps::Upgrade::FBatchRun::RebuildLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2343 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildLeaves(FLeafRangeView Leaves) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305635)

<a id="sym-305574"></a>

## PlainProps::Upgrade::FBatchRun::RebuildRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2344 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildRanges(FNestedRangeView Ranges) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305636)

<a id="sym-305575"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2345 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildStructs(FStructRangeView Structs) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305637)

<a id="sym-305576"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2346 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildStructs(FStructRangeView Structs,FDeclId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305638)

<a id="sym-305577"></a>

## PlainProps::Upgrade::FBatchRun::FastenStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2347 · prototype

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::FastenStruct(FLooseStruct Loose) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305614)

<a id="sym-305578"></a>

## PlainProps::Upgrade::FBatchRun::FastenMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2348 · prototype

```
void PlainProps::Upgrade::FBatchRun::FastenMembers(FMemberBuilder & Out,TConstArrayView<FLooseMember> Members,const FParameterIndexer & Names,const FStructDeclaration & Declaration) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305615)

<a id="sym-305579"></a>

## PlainProps::Upgrade::FBatchRun::FastenMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2349 · prototype

```
FBuiltValue PlainProps::Upgrade::FBatchRun::FastenMember(FLooseMember Member) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305616)

<a id="sym-305580"></a>

## PlainProps::Upgrade::FBatchRun::FastenEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2350 · prototype

```
uint64 PlainProps::Upgrade::FBatchRun::FastenEnum(FEnumMember Enum) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305618)

<a id="sym-305581"></a>

## PlainProps::Upgrade::FBatchRun::FastenStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2351 · prototype

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::FastenStruct(FStructMember Struct) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305617)

<a id="sym-305582"></a>

## PlainProps::Upgrade::FBatchRun::FastenRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2352 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenRange(FRangeMember Range) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305619)

<a id="sym-305583"></a>

## PlainProps::Upgrade::FBatchRun::FastenRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2353 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenRange(FLooseType Type,FLooseMetadata Meta,FRangeData Data) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305620)

<a id="sym-305584"></a>

## PlainProps::Upgrade::FBatchRun::FastenRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2354 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenRanges(FLooseType Type,FLooseMetadata Meta,TConstArrayView64<FLooseNestedRange> Ranges) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305621)

<a id="sym-305585"></a>

## PlainProps::Upgrade::FBatchRun::FastenStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2355 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenStructs(FDeclId Id,FLooseMetadata Meta,FStructRange Structs) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305622)

<a id="sym-305586"></a>

## PlainProps::Upgrade::FBatchRun::FastenEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2356 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenEnums(FEnumId Id,FInnermostEnumType Type,FLooseMetadata Meta,FRangeData Data) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305624)

<a id="sym-305587"></a>

## PlainProps::Upgrade::FBatchRun::FastenArithmetics

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2357 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenArithmetics(EInnermostKind Kind,uint64 Num,const void * Data) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305625)

<a id="sym-305588"></a>

## PlainProps::Upgrade::FBatchRun::FastenLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2358 · prototype

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenLeaves(uint64 Num,FMemoryView Data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-305589"></a>

## PlainProps::Upgrade::CreateSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2361 · function

```
FLooseSchema * PlainProps::Upgrade::CreateSchema(FScratchAllocator & Scratch,uint16 Version,uint16 NumMembers)
```

AST · строки 2361–2366

```
2363 Объявляет — const uint32 Size = offsetof(FLooseSchema, Members) + NumMembers * sizeof(FLooseParameter);
2364 Объявляет — FLooseSchema Header = {.Version = Version, .NumMembers = NumMembers};
2365 Возвращает new (Scratch.Allocate(Size, alignof(FLooseSchema))) FLooseSchema(Header)
```

<a id="sym-305590"></a>

## PlainProps::Upgrade::CreateSourceSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2368 · function

```
FLooseSchema * PlainProps::Upgrade::CreateSourceSchema(const FStructSchema & Schema,const FSourceSchemas & Schemas,FParameterIndexer & ParamIds,FScratchAllocator & Scratch)
```

AST · строки 2368–2379

```
2370 Объявляет — FLooseSchema* Out = CreateSchema(Scratch, Schema.Version, Schema.NumMembers);
2371 Объявляет — const FMemberId* NameIt = Schema.GetMemberNames().GetData();
2372 Объявляет — FSourceLooseTypeIterator TypeIt(Schema, Schemas);
2373 Перебор — for (FLooseParameter& Param : MakeArrayView(Out->Members, Schema.NumNames()))
2375   Записывает в Param.Name значение ParamIds.Index(*NameIt++)
2376   Записывает в Param.Type значение TypeIt.Grab()
2378 Возвращает Out
```

<a id="sym-305591"></a>

## PlainProps::Upgrade::CreateTargetSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2381 · function

```
FLooseSchema * PlainProps::Upgrade::CreateTargetSchema(const FStructDeclaration & Struct,const IDeclarations & Types,FParameterIndexer & ParamIds)
```

AST · строки 2381–2407

```
2383 Объявляет — uint16 Num = Struct.NumMembers;
2384 Объявляет — const uint32 Size = offsetof(FLooseSchema, Members) + Num * sizeof(FLooseParameter);
2385 Объявляет — FLooseSchema Header = {.Version = Struct.Version, .NumMembers = Num};
2386 Объявляет — FLooseSchema* Out = new (FMemory::Malloc(Size, alignof(FLooseSchema))) FLooseSchema(Header);
2388 Объявляет — TArrayView<FLooseParameter> Parameters(Out->Members, Num);
2389 Если (FOptionalDeclId Super = Struct.Super)
2391   Объявляет — uint16 SuperVersion = Types.Get(Super.Get()).Version;
2392   Записывает в Parameters[0].Name значение ParamIds.IndexSuper()
2394   Записывает в Parameters[0].Type значение FLooseType{ 0, 0, InnermostStaticStruct, SuperVersion, ToOptionalInner(Super) }
2395   Вызывает Parameters.RightChopInline(1)
2398 Объявляет — const FMemberId* NameIt = Struct.GetMemberOrder().GetData();
2399 Объявляет — FTargetLooseTypeIterator TypeIt(Struct, Types);
2400 Перебор — for (FLooseParameter& Parameter : Parameters)
2402   Записывает в Parameter.Name значение ParamIds.Index(*NameIt++)
2403   Записывает в Parameter.Type значение TypeIt.GrabLoose()
2406 Возвращает Out
```

<a id="sym-305592"></a>

## PlainProps::Upgrade::ExtractVersions

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2409 · function

```
TArray<uint16> PlainProps::Upgrade::ExtractVersions(TSchemaRange<const FStructSchema> Schemas)
```

AST · строки 2409–2418

```
2411 Объявляет — TArray<uint16> Out;
2412 Вызывает Out.Reserve(Schemas.Num())
2413 Перебор — for (const FStructSchema& Schema : Schemas)
2415   Вызывает Out.Add(Schema.Version)
2417 Возвращает Out
```

<a id="sym-305593"></a>

## PlainProps::Upgrade::ExtractFlagModes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2420 · function

```
TBitArray<> PlainProps::Upgrade::ExtractFlagModes(TSchemaRange<const FEnumSchema> Schemas)
```

AST · строки 2420–2429

```
2422 Объявляет — TBitArray<> Out;
2423 Вызывает Out.Reserve(Schemas.Num())
2424 Перебор — for (const FEnumSchema& Schema : Schemas)
2426   Вызывает Out.Add(Schema.FlagMode)
2428 Возвращает Out
```

<a id="sym-305594"></a>

## PlainProps::Upgrade::AddEnumInputSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2431 · function

```
void PlainProps::Upgrade::AddEnumInputSchemas(TBitArray<> & OutEnumSchemaInputs,const TSet<FEnumId> & EnumLookup,const FVersionUpgrades & Version)
```

AST · строки 2431–2445

```
2433 Перебор — for (FMemberMatch Match : MakeArrayView(Version.GetMatches(), Version.NumMatches))
2435   Если (Match.Type.InnermostIsEnum())
2437     Объявляет — FEnumId Id = Match.Type.InnermostId.Get().AsEnum();
2438     Объявляет — FSetElementId Idx = EnumLookup.FindId(Id);
2439     Если (Idx.IsValidId() && Idx.AsInteger() < OutEnumSchemaInputs.Num())
2441       Записывает в OutEnumSchemaInputs[Idx.AsInteger()] значение true
```

<a id="sym-305595"></a>

## PlainProps::Upgrade::AddInnerIdOutputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2447 · function

```
void PlainProps::Upgrade::AddInnerIdOutputs(TSet<FDeclId> & OutStructs,TSet<FEnumId> & OutEnums,const FVersionUpgrades & Version)
```

AST · строки 2447–2469

```
2449 Объявляет — const FOutParameter* Outputs = Version.GetOutputs();
2450 Перебор — for (FOp Op : MakeArrayView(Version.GetOps(), Version.NumOps))
2452   Перебор — for (FOutParameter Output : MakeArrayView(Outputs + Op.Outputs.Idx, Op.Outputs.Num))
2454     Если (Output.Type.InnermostId)
2456       Объявляет — FInnerId Inner = Output.Type.InnermostId.Get();
2457       Если (Output.Type.InnermostIsStruct())
2459         Вызывает OutStructs.Emplace(Inner.AsStruct())
2461       Иначе
2463         Вызывает check(Output.Type.InnermostIsEnum())
2464         Вызывает OutEnums.Add(Inner.AsEnum())
```

<a id="sym-305596"></a>

## PlainProps::Upgrade::LoosenerRequired

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2472 · function

```
bool PlainProps::Upgrade::LoosenerRequired(const FFlatEnumLoosener & Loosener)
```

AST · строки 2472–2482

```
2474 Перебор — for (TPair<uint64, FEnumeratorId> Pair : Loosener.ConstantNames)
2476   Если (Pair.Key != Pair.Value.Idx)
2478     Возвращает true
2481 Возвращает false
```

<a id="sym-305597"></a>

## PlainProps::Upgrade::LoosenerRequired

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2484 · function

```
bool PlainProps::Upgrade::LoosenerRequired(const FFlagEnumLoosener & Loosener,uint32 Num)
```

AST · строки 2484–2494

```
2486 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
2488   Если (Loosener.FlagNames[Idx].Idx != Idx)
2490     Возвращает true
2493 Возвращает false
```

<a id="sym-305598"></a>

## PlainProps::Upgrade::CreateFlatLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2497 · function

```
FEnumLoosener PlainProps::Upgrade::CreateFlatLoosener(const FEnumSchema & Schema,bool bNeeded,FEnumeratorIndexer & Ids,FScratchAllocator & Scratch)
```

AST · строки 2497–2518

```
2499 Объявляет — FFlatEnumLoosener Out;
2500 Вызывает Out.ConstantNames.Reserve(Schema.Num)
2501 Объявляет — const FNameId* Names = Schema.Footer;
2502 Если (const T* Constants = Schema.ExplicitConstants ? GetConstants<T>(Schema).GetData() : nullptr)
2504   Цикл — for (uint32 Idx = 0, Num = Schema.Num; Idx < Num; ++Idx)
2506     Вызывает Out.ConstantNames.Emplace(Constants[Idx], Ids.Index(Names[Idx]))
2509 Иначе
2511   Цикл — for (uint32 Idx = 0, Num = Schema.Num; Idx < Num; ++Idx)
2513     Вызывает Out.ConstantNames.Emplace(Idx, Ids.Index(Names[Idx]))
2517 Возвращает LoosenerRequired(Out) ? FEnumLoosener(bNeeded, new (Scratch) FFlatEnumLoosener(MoveTemp(Out))) : FEnumLoosener()
```

<a id="sym-305599"></a>

## PlainProps::Upgrade::CreateFlagLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2521 · function

```
FEnumLoosener PlainProps::Upgrade::CreateFlagLoosener(const FEnumSchema & Schema,bool bNeeded,FEnumeratorIndexer & Ids,FScratchAllocator & Scratch)
```

AST · строки 2521–2542

```
2523 Объявляет — FFlagEnumLoosener Out = {};
2524 Если (const T* Constants = Schema.ExplicitConstants ? GetConstants<T>(Schema).GetData() : nullptr)
2526   Цикл — for (uint32 Idx = 0, Num = Schema.Num; Idx < Num; ++Idx)
2528     Вызывает check(FMath::CountBits64(Constants[Idx]) == 1)
2529     Объявляет — uint64 BitIdx = FMath::FloorLog2NonZero_64(Constants[Idx]);
2530     Записывает в Out.FlagNames[BitIdx] значение Ids.Index(Schema.Footer[Idx])
2533 Иначе
2535   Цикл — for (uint32 Idx = 0, Num = Schema.Num; Idx < Num; ++Idx)
2537     Записывает в Out.FlagNames[Idx] значение Ids.Index(Schema.Footer[Idx])
2541 Возвращает LoosenerRequired(Out, Schema.Num) ? FEnumLoosener(bNeeded, *new (Scratch) FFlagEnumLoosener(Out)) : FEnumLoosener()
```

<a id="sym-305600"></a>

## PlainProps::Upgrade::CreateEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2544 · function

```
FEnumLoosener PlainProps::Upgrade::CreateEnumLoosener(const FEnumSchema & Schema,bool bNeeded,FEnumeratorIndexer & Ids,FScratchAllocator & Scratch)
```

AST · строки 2544–2558

```
2546 Выбор ветви — switch (Schema.Width)
2548   Ветка ELeafWidth::B8
2548     Возвращает Schema.FlagMode ? CreateFlagLoosener<uint8 >(Schema, bNeeded, Ids, Scratch) : CreateFlatLoosener<uint8 >(Schema, bNeeded, Ids, Scratch)
2550   Ветка ELeafWidth::B16
2550     Возвращает Schema.FlagMode ? CreateFlagLoosener<uint16>(Schema, bNeeded, Ids, Scratch) : CreateFlatLoosener<uint16>(Schema, bNeeded, Ids, Scratch)
2552   Ветка ELeafWidth::B32
2552     Возвращает Schema.FlagMode ? CreateFlagLoosener<uint32>(Schema, bNeeded, Ids, Scratch) : CreateFlatLoosener<uint32>(Schema, bNeeded, Ids, Scratch)
2554   Ветка ELeafWidth::B64
2554     Возвращает Schema.FlagMode ? CreateFlagLoosener<uint64>(Schema, bNeeded, Ids, Scratch) : CreateFlatLoosener<uint64>(Schema, bNeeded, Ids, Scratch)
2556   Ветка default
2556     Вызывает check(false)
2556     Возвращает FEnumLoosener()
```

<a id="sym-305601"></a>

## PlainProps::Upgrade::RequiresFastening

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2561 · function

```
bool PlainProps::Upgrade::RequiresFastening(TConstArrayView<FEnumerator> Enumerators,EEnumMode Mode)
```

AST · строки 2561–2585

```
2563 Если (Mode == EEnumMode::Flat)
2565   Цикл — for (int32 Idx = 0; Idx < Enumerators.Num(); ++Idx)
2567     Если (Enumerators[Idx].Constant != uint32(Idx))
2569       Возвращает true
2573 Иначе
2575   Цикл — for (int32 Idx = 0; Idx < Enumerators.Num(); ++Idx)
2577     Если (Enumerators[Idx].Constant != (uint64(1) << Idx))
2579       Возвращает true
2584 Возвращает false
```

<a id="sym-305602"></a>

## PlainProps::Upgrade::CreateEnumFastener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2587 · function

```
FEnumFastener PlainProps::Upgrade::CreateEnumFastener(const FEnumDeclaration * Decl,FScratchAllocator & Scratch)
```

AST · строки 2587–2590

```
2589 Возвращает { Decl && RequiresFastening(Decl->GetEnumerators(), Decl->Mode) ? Decl : nullptr }
```

<a id="sym-305603"></a>

## PlainProps::Upgrade::ObtainSourceSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2592 · function

```
const FLooseSchema & PlainProps::Upgrade::ObtainSourceSchema(FBatchContext & Ctx,FDeclId Id,FStructSchemaId SchemaId)
```

Границы Ctags · строки 2592–2605

```
2594 Объявляет — const FTransformation& Xform = Ctx.Transformations[Id];
2595 Вызывает check(!Xform.Upgrades)
2596 Объявляет — const FLooseSchema*& Cache = Xform.SourceSchema;
2597 Если (!Cache)
2599   Объявляет — const FSourceSchemas& Schemas = Ctx.Transformations.Schemas;
2600   Объявляет — const FStructSchema& Schema = GetStructSchemas(*Schemas.Batch)[SchemaId.Idx];
2601   Записывает в Cache значение CreateSourceSchema(Schema, Schemas, Ctx.LooseIds.Get(Id), Ctx.Scratch)
2604 Возвращает *Cache
```

<a id="sym-305604"></a>

## PlainProps::Upgrade::FBatchRun::CreateTransformations

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2607 · function

```
void PlainProps::Upgrade::FBatchRun::CreateTransformations(const TBitArray<> & MatchingSchemas,const FSchemaBatch & Batch)
```

AST · строки 2607–2726

```
2609 Объявляет — FLooseIndexers& LooseIds = History.LooseIds;
2610 Объявляет — const IDeclarations& Declarations = History.Latest;
2611 Объявляет — const TMap<FDeclId, FStructUpgradesPtr>& CompiledUpgrades = History.CompiledUpgrades;
2612 Объявляет — const TSchemaRange<const FStructSchema> StructSchemas = GetStructSchemas(Batch);
2613 Объявляет — const TSchemaRange<const FEnumSchema> EnumSchemas = GetEnumSchemas(Batch);
2614 Записывает в Transformations.Schemas значение { uint32(StructSchemas.Num()), &Batch, RuntimeIds, ExtractVersions(StructSchemas), ExtractFlagModes(EnumSchemas) }
2616 Объявляет — TArray<FTransformation>& StructXforms = Transformations.Structs;
2617 Объявляет — TSet<FDeclId>& StructLookup = Transformations.StructLookup;
2618 Объявляет — TArray<FEnumTransformation>& EnumXforms = Transformations.Enums;
2619 Объявляет — TSet<FEnumId>& EnumLookup = Transformations.EnumLookup;
2620 Вызывает StructXforms.SetNum(StructSchemas.Num())
2621 Вызывает StructLookup.Reserve(StructSchemas.Num())
2622 Вызывает EnumXforms.SetNum(EnumSchemas.Num())
2623 Вызывает EnumXforms.Reserve(EnumSchemas.Num())
2626 Цикл — for (uint32 Idx = 0; int32(Idx) < StructSchemas.Num(); ++Idx)
2628   Объявляет — FDeclId Id = RuntimeIds[FStructSchemaId{Idx}];
2629   Если (!MatchingSchemas[Idx])
2631     Объявляет — FParameterIndexer& Ids = LooseIds.Get(Id);
2632     Объявляет — FTransformation& Xform = StructXforms[Idx];
2633     Записывает в Xform.SourceSchema значение CreateSourceSchema(StructSchemas[Idx], Transformations.Schemas, Ids, Scratch)
2634     Записывает в Xform.Upgrades значение CompiledUpgrades.FindChecked(Id).Get()
2635     Записывает в Xform.TargetSchema значение History.LatestSchemas.Obtain(Id, Declarations, Ids)
2639   Вызывает StructLookup.Add(Id)
2643 Перебор — for (uint32 Idx = StructSchemas.Num(); const FEnumSchema& Schema : EnumSchemas)
2645   Объявляет — FEnumId Id = RuntimeIds[FEnumSchemaId{Idx}];
2646   Если (!MatchingSchemas[Idx])
2648     Объявляет — FEnumeratorIndexer& Ids = LooseIds.Get(Id);
2649     Объявляет — FEnumTransformation& Xform = EnumXforms[EnumLookup.Num()];
2650     Записывает в Xform.Source значение CreateEnumLoosener(Schema, /* bNeeded */ true, Ids, Scratch)
2651     Записывает в Xform.Loose значение CreateEnumFastener(Declarations.Find(Id), Scratch)
2655   Вызывает EnumLookup.Add(Id)
2656   Операция — ++Idx
2661 Объявляет — TBitArray<> EnumInputSchemas(false, EnumSchemas.Num());
2662 Объявляет — TArrayView<FTransformation> Unscanned = StructXforms;
2663 Цикл с условием — while (Unscanned.Num() > 0)
2665   Перебор — for (const FTransformation& Xform : Unscanned)
2667     Если (const FStructUpgrades* Upgrades = Xform.Upgrades)
2672       Перебор — for (const FVersionUpgrades* Version : ViewVersions(*Upgrades))
2674         Вызывает AddEnumInputSchemas(/* out */ EnumInputSchemas, EnumLookup, *Version)
2675         Вызывает AddInnerIdOutputs(/* out */ StructLookup, /* out */ EnumLookup, *Version)
2678       Если (Upgrades->Id != Upgrades->FinalId)
2680         Вызывает StructLookup.Add(Upgrades->FinalId)
2687   Объявляет — int32 Idx = StructXforms.Num();
2688   Вызывает StructXforms.SetNum(StructLookup.Num())
2689   Записывает в Unscanned значение MakeArrayView(StructXforms).RightChop(Idx)
2690   Перебор — for (FTransformation& Xform : Unscanned)
2692     Объявляет — FDeclId Id = StructLookup.Get(FSetElementId::FromInteger(Idx));
2693     Объявляет — const FStructUpgradesPtr* Upgrades = CompiledUpgrades.Find(Id);
2694     Записывает в Xform.Upgrades значение Upgrades ? Upgrades->Get() : nullptr
2695     Записывает в Xform.TargetSchema значение History.LatestSchemas.Obtain(Id, Declarations, LooseIds.Get(Id))
2696     Операция — ++Idx
2701 Объявляет — TBitArray<> MissingLooseners;
2702 Вызывает MissingLooseners.AddRange(MatchingSchemas, EnumSchemas.Num(), StructSchemas.Num())
2703 Вызывает MissingLooseners.CombineWithBitwiseAND(EnumInputSchemas, EBitwiseOperatorFlags::MinSize)
2704 Цикл — for (TConstSetBitIterator<> It(MissingLooseners); It; ++It)
2706   Объявляет — int32 Idx = It.GetIndex();
2707   Объявляет — FEnumId Id = EnumLookup.Get(FSetElementId::FromInteger(Idx));
2708   Объявляет — FEnumTransformation& Xform = EnumXforms[Idx];
2709   Вызывает check(!Xform.Source.Exists())
2710   Записывает в Xform.Source значение CreateEnumLoosener(EnumSchemas[Idx], /* bNeeded */ false, LooseIds.Get(Id), Scratch)
2712   Записывает в Xform.Loose значение CreateEnumFastener(Declarations.Find(Id), Scratch)
2716 Вызывает EnumXforms.SetNum(EnumLookup.Num())
2717 Объявляет — TArrayView<FEnumTransformation> OutputEnumXforms = MakeArrayView(EnumXforms).RightChop(EnumSchemas.Num());
2718 Перебор — for (int32 Idx = EnumSchemas.Num(); FEnumTransformation& Xform : OutputEnumXforms)
2720   Объявляет — FEnumId Id = EnumLookup.Get(FSetElementId::FromInteger(Idx));
2721   Объявляет — FEnumeratorIndexer& Ids = LooseIds.Get(Id);
2722   Записывает в Xform.Loose значение CreateEnumFastener(Declarations.Find(Id), Scratch)
2723   Операция — ++Idx
```

<a id="sym-305605"></a>

## PlainProps::Upgrade::IndexObsolete

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2728 · function

```
FLooseType PlainProps::Upgrade::IndexObsolete(FLiteralIndexerBase & Ids)
```

AST · строки 2728–2732

```
2730 Объявляет — FStructId Obsolete = Ids.IndexStruct(FType(NoId, FTypenameId(Ids.IndexTypenameLiteral("__obsolete__"))));
2731 Возвращает { .OptionalParameter = 1, .InnermostType = InnermostStaticStruct, .InnermostVersion = 0xBAAD, .InnermostId = FInnerId(Obsolete) }
```

<a id="sym-305606"></a>

## PlainProps::Upgrade::ReorderAsDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2735 · function

```
FLooseStruct PlainProps::Upgrade::ReorderAsDeclaration(FLooseStruct In,const FLooseSchema & Declared,EMismatch & OutMismatch,FScratchAllocator & Scratch,FDebugPrinter Debug)
```

AST · строки 2735–2780

```
2740 Объявляет — FLooseMember* OutIt = static_cast<FLooseMember*>(Scratch.AllocateZeroed(Declared.NumMembers * sizeof(FLooseMember), alignof(FLooseMember)));
2741 Перебор — for (FLooseParameter Param : Declared.GetMembers())
2743   Операция — new (OutIt++) FLooseMember(MakeMember(Param))
2746 Объявляет — TArray<FLooseMember> Mismatches;
2747 Объявляет — TArrayView<FLooseMember> Out(OutIt - Declared.NumMembers, Declared.NumMembers);
2748 Перебор — for (FLooseMember Src : MakeArrayView(In.Members, In.Num))
2750   Если (Src)
2752     Объявляет — FParameterId Name = Src.GetName();
2753     Объявляет — FLooseMember* Dst = Name.Idx < Out.Num() ? &Out[Name.Idx] : nullptr;
2754     Если (Dst && Src.GetType().Compare(Dst->GetType()) && !*Dst)
2756       Вызывает Dst->SetTypechecked(Src.GetValue())
2758     Иначе
2760       Вызывает Src.EditTypechecked().SetFirstMismatch(Dst ? (*Dst ? EMismatch::Duplicate : EMismatch::Type): EMismatch::Surplus)
2761       Вызывает Mismatches.Add(Src)
2766 Если (Mismatches.Num())
2769   Записывает в OutMismatch значение Mismatches[0].GetValue().Meta.Mismatch
2770   Вызывает check(OutMismatch != EMismatch::No)
2772   Объявляет — int32 NumAll = Declared.NumMembers + Mismatches.Num();
2773   Объявляет — FLooseMember* All = static_cast<FLooseMember*>(Scratch.AllocateZeroed(NumAll * sizeof(FLooseMember), alignof(FLooseMember)));
2774   Вызывает FMemory::Memcpy(All, Out.GetData(), Out.NumBytes())
2775   Вызывает FMemory::Memcpy(All + Declared.NumMembers, Mismatches.GetData(), Mismatches.NumBytes())
2776   Записывает в Out значение MakeArrayView(All, NumAll)
2779 Возвращает { In.Id, In.Version, static_cast<uint16>(Out.Num()), Out.GetData() }
```

<a id="sym-305607"></a>

## PlainProps::Upgrade::FBatchRun::UpgradeStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2782 · function

```
FUpgradedInstance PlainProps::Upgrade::FBatchRun::UpgradeStruct(FStructView Source,FTransformation Xform) const
```

AST · строки 2782–2807

```
2784 Объявляет — FBatchContext Ctx = { Transformations, Scratch, History.Ids, History.LooseIds, IndexObsolete(History.Ids), Source.Schema.Batch, {Scratch}, FContext(Scratch), Debug };
2785 Объявляет — FInstanceUpgrader SourceUpgrader(Ctx, *Xform.Upgrades, Xform.SourceSchema->Version);
2786 Объявляет — EMismatch Mismatch = EMismatch::No;
2787 Объявляет — FLooseStruct Upgraded = SourceUpgrader.Upgrade(Source, *Xform.SourceSchema, Xform.TargetSchema, /* out */ Mismatch);
2790 Цикл с условием — while (Upgraded.Id != Xform.Upgrades->Id && Mismatch == EMismatch::No)
2792   Записывает в Xform значение Transformations[Upgraded.Id]
2793   Если (Xform.Upgrades)
2795     Объявляет — FInstanceUpgrader Upgrader(Ctx, *Xform.Upgrades, Upgraded.Version);
2796     Записывает в Upgraded значение Upgrader.Upgrade(Upgraded, Xform.TargetSchema, /* out */ Mismatch)
2798   Иначе
2800     Записывает в Upgraded значение ReorderAsDeclaration(Upgraded, *Xform.TargetSchema, /* out */ Mismatch, Scratch, Ctx.Debug)
2801     Выходит из ближайшего цикла или switch — break;
2805 Объявляет — const FBuiltStruct* Fixed = Mismatch == EMismatch::No ? FastenStruct(Upgraded) : nullptr;
2806 Возвращает { Upgraded.Id, MakeArrayView(Upgraded.Members, Upgraded.Num), Fixed }
```

<a id="sym-305608"></a>

## PlainProps::Upgrade::FBatchRun::UpgradeOrRebuild

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2809 · function

```
FUpgradedInstance PlainProps::Upgrade::FBatchRun::UpgradeOrRebuild(FStructView Source)
```

AST · строки 2809–2816

```
2811 Записывает в SourceBatch значение Source.Schema.Batch
2812 Объявляет — FStructSchemaId SchemaId = Source.Schema.Id;
2813 Объявляет — FDeclId Id = RuntimeIds[SchemaId];
2814 Объявляет — FTransformation Xform = Transformations[Source.Schema.Id];
2815 Возвращает Xform.Upgrades ? UpgradeStruct(Source, Xform) : FUpgradedInstance{ Id, {}, RebuildStruct(Source, Id) }
```

<a id="sym-305609"></a>

## PlainProps::Upgrade::ToLeafType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2818 · function

```
FUnpackedLeafType PlainProps::Upgrade::ToLeafType(EInnermostKind Arithmetic)
```

AST · строки 2818–2838

```
2820 Выбор ветви — switch (Arithmetic)
2822   Ветка EInnermostKind::Bool
2822     Возвращает {ELeafType::Bool, ELeafWidth::B8}
2823   Ветка EInnermostKind::S8
2823     Возвращает {ELeafType::IntS, ELeafWidth::B8}
2824   Ветка EInnermostKind::S16
2824     Возвращает {ELeafType::IntS, ELeafWidth::B16}
2825   Ветка EInnermostKind::S32
2825     Возвращает {ELeafType::IntS, ELeafWidth::B32}
2826   Ветка EInnermostKind::S64
2826     Возвращает {ELeafType::IntS, ELeafWidth::B64}
2827   Ветка EInnermostKind::U8
2827     Возвращает {ELeafType::IntU, ELeafWidth::B8}
2828   Ветка EInnermostKind::U16
2828     Возвращает {ELeafType::IntU, ELeafWidth::B16}
2829   Ветка EInnermostKind::U32
2829     Возвращает {ELeafType::IntU, ELeafWidth::B32}
2830   Ветка EInnermostKind::U64
2830     Возвращает {ELeafType::IntU, ELeafWidth::B64}
2831   Ветка EInnermostKind::F32
2831     Возвращает {ELeafType::Float, ELeafWidth::B32}
2832   Ветка EInnermostKind::F64
2832     Возвращает {ELeafType::Float, ELeafWidth::B64}
2833   Ветка EInnermostKind::UTF8
2833     Возвращает {ELeafType::Unicode, ELeafWidth::B8}
2834   Ветка EInnermostKind::UTF16
2834     Возвращает {ELeafType::Unicode, ELeafWidth::B16}
2835   Ветка EInnermostKind::UTF32
2835     Возвращает {ELeafType::Unicode, ELeafWidth::B32}
2836   Ветка default
2836     Вызывает check(false)
2836     Возвращает {ELeafType::Bool, ELeafWidth::B8}
```

<a id="sym-305610"></a>

## PlainProps::Upgrade::ToLeafWidth

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2840 · function

```
ELeafWidth PlainProps::Upgrade::ToLeafWidth(EInnermostKind Arithmetic)
```

AST · строки 2840–2843

```
2842 Возвращает ToLeafType(Arithmetic).Width
```

<a id="sym-305611"></a>

## PlainProps::Upgrade::CompareLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2845 · function

```
bool PlainProps::Upgrade::CompareLeaf(ELeafType Expected,EInnermostKind Actual)
```

AST · строки 2845–2866

```
2847 Выбор ветви — switch (Actual)
2849   Ветка EInnermostKind::Enum
2849     Возвращает Expected == ELeafType::Enum
2850   Ветка EInnermostKind::Bool
2850     Возвращает Expected == ELeafType::Bool
2851   Ветка EInnermostKind::S8
2851     Возвращает Expected == ELeafType::IntS
2852   Ветка EInnermostKind::S16
2852     Возвращает Expected == ELeafType::IntS
2853   Ветка EInnermostKind::S32
2853     Возвращает Expected == ELeafType::IntS
2854   Ветка EInnermostKind::S64
2854     Возвращает Expected == ELeafType::IntS
2855   Ветка EInnermostKind::U8
2855     Возвращает Expected == ELeafType::IntU
2856   Ветка EInnermostKind::U16
2856     Возвращает Expected == ELeafType::IntU
2857   Ветка EInnermostKind::U32
2857     Возвращает Expected == ELeafType::IntU
2858   Ветка EInnermostKind::U64
2858     Возвращает Expected == ELeafType::IntU
2859   Ветка EInnermostKind::F32
2859     Возвращает Expected == ELeafType::Float
2860   Ветка EInnermostKind::F64
2860     Возвращает Expected == ELeafType::Float
2861   Ветка EInnermostKind::UTF8
2861     Возвращает Expected == ELeafType::Unicode
2862   Ветка EInnermostKind::UTF16
2862     Возвращает Expected == ELeafType::Unicode
2863   Ветка EInnermostKind::UTF32
2863     Возвращает Expected == ELeafType::Unicode
2864   Ветка default
2864     Возвращает false
```

<a id="sym-305612"></a>

## PlainProps::Upgrade::CompareInnermost

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2868 · function

```
bool PlainProps::Upgrade::CompareInnermost(FMemberType Expected,EInnermostKind Actual)
```

AST · строки 2868–2871

```
2870 Возвращает Expected.IsStruct() ? Actual == EInnermostKind::Struct : CompareLeaf(Expected.AsLeaf().Type, Actual)
```

<a id="sym-305613"></a>

## PlainProps::Upgrade::CheckSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2873 · function

```
void PlainProps::Upgrade::CheckSchema(FMemberSchema Expected,FLooseType Actual)
```

AST · строки 2873–2878

```
2875 Вызывает check(Expected.InnerSchema == Actual.InnermostId)
2876 Вызывает check(Expected.NumInnerRanges == Actual.NumRanges)
2877 Вызывает check(CompareInnermost(Expected.GetInnermostType(), Actual.InnermostType.Kind))
```

<a id="sym-305614"></a>

## PlainProps::Upgrade::FBatchRun::FastenStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2880 · function

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::FastenStruct(FLooseStruct Struct) const
```

AST · строки 2880–2888

```
2882 Объявляет — const FParameterIndexer& Names = History.LooseIds.Get(Struct.Id);
2883 Объявляет — const FStructDeclaration& Declaration = History.Latest.Get(Struct.Id);
2885 Объявляет — FMemberBuilder Out;
2886 Вызывает FastenMembers(Out, MakeArrayView(Struct.Members, Struct.Num), Names, Declaration)
2887 Возвращает Out.BuildAndReset(Scratch, Declaration, Debug)
```

<a id="sym-305615"></a>

## PlainProps::Upgrade::FBatchRun::FastenMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2890 · function

```
void PlainProps::Upgrade::FBatchRun::FastenMembers(FMemberBuilder & Out,TConstArrayView<FLooseMember> Members,const FParameterIndexer & Names,const FStructDeclaration & Declaration) const
```

AST · строки 2890–2915

```
2893 Если (Names.Resolve(Members[0].GetName()) == NoId)
2895   Объявляет — FStructMember Super = AsStruct(Members[0]);
2896   Вызывает Members.RightChopInline(1)
2897   Вызывает Out.AddSuperStruct(Super.Id, FastenStruct(Super))
2901 Объявляет — FTargetLooseTypeIterator DeclIt(Declaration, History.Latest);
2902 Перебор — for (FLooseMember Member : Members)
2904   Объявляет — FMemberSchema Declared = DeclIt.GrabSchema();
2905   Вызывает CheckSchema(Declared, Member.GetType())
2906   Если (Member)
2910     Объявляет — FBuiltValue Value = FastenMember(Member /*, Declared.GetInnermostType()*/);
2911     Объявляет — FMemberId Name = Names.Resolve(Member.GetName()).Get();
2912     Вызывает Out.Add(Name, {Declared, Value})
```

<a id="sym-305616"></a>

## PlainProps::Upgrade::FBatchRun::FastenMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2917 · function

```
FBuiltValue PlainProps::Upgrade::FBatchRun::FastenMember(FLooseMember Member) const
```

AST · строки 2917–2936

```
2919 Объявляет — FLooseType Type = Member.GetType();
2920 Если (Type.IsRange())
2922   Возвращает { .Range = FastenRange(AsRange(Member)) }
2924 Иначе
2924   Если (Type.IsStruct())
2926     Возвращает { .Struct = FastenStruct(AsStruct(Member)) }
2928   Иначе
2928     Если (Type.IsEnum())
2930       Возвращает { .Leaf = FastenEnum(AsEnum(Member)) }
2932     Иначе
2934       Возвращает { .Leaf = Member.GetValue().Data.Arithmetic }
```

<a id="sym-305617"></a>

## PlainProps::Upgrade::FBatchRun::FastenStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2938 · function

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::FastenStruct(FStructMember Struct) const
```

AST · строки 2938–2958

```
2940 Вызывает check(Struct.Mismatch == EMismatch::No)
2942 Если (Struct.State == ELooseState::Source)
2944   Возвращает RebuildStruct(AsSource(Struct, SourceBatch))
2947 Объявляет — FLooseStruct Loose = { .Id = Struct.Id, .Version = Struct.Version, .Num = IntCastChecked<uint16>(Struct.Num), .Members = Struct.Data.Loose };
2948 Если (Struct.State == ELooseState::Loose)
2950   Объявляет — FTransformation Xform = Transformations[Struct.Id];
2951   Вызывает checkf(!Xform.Upgrades, TEXT("Struct should've been upgraded already"))
2952   Вызывает check(Xform.TargetSchema)
2953   Записывает в Loose значение ReorderAsDeclaration(Loose, *Xform.TargetSchema, /* out */ Struct.Mismatch, Scratch, Debug)
2954   Вызывает check(Struct.Mismatch == EMismatch::No)
2957 Возвращает FastenStruct(Loose)
```

<a id="sym-305618"></a>

## PlainProps::Upgrade::FBatchRun::FastenEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2960 · function

```
uint64 PlainProps::Upgrade::FBatchRun::FastenEnum(FEnumMember Enum) const
```

AST · строки 2960–2971

```
2962 Если (Enum.State == ELooseState::Source)
2964   Возвращает Enum.Data.Source
2967 Объявляет — FEnumFastener Fastener = Transformations[Enum.Id].Loose;
2968 Объявляет — const FEnumeratorIndexer& Indexer = History.LooseIds.Get(Enum.Id);
2969 Возвращает Enum.FlagMode ? Fasten(Fastener, Enum.Data.Loose.Enumerator.Flags, Indexer) : Fasten(Fastener, Enum.Data.Loose.Enumerator.Flat, Indexer)
```

<a id="sym-305619"></a>

## PlainProps::Upgrade::FBatchRun::FastenRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2973 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenRange(FRangeMember Range) const
```

Возвращает результат FastenRange с аргументами Range.Type, Range.Meta, Range.Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2973–2976

```
2975 Возвращает FastenRange(Range.Type, Range.Meta, Range.Data)
```

<a id="sym-305620"></a>

## PlainProps::Upgrade::FBatchRun::FastenRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 2978 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenRange(FLooseType Type,FLooseMetadata Meta,FRangeData Data) const
```

AST · строки 2978–2998

```
2980 Если (Type.NumRanges > 1)
2982   Возвращает FastenRanges(Type, Meta, MakeArrayView(Data.Ranges, Meta.Num))
2984 Иначе
2984   Если (Type.InnermostIsStruct())
2986     Вызывает check(!Meta.IsSourceRange)
2987     Возвращает FastenStructs(Type.InnermostId.Get().AsStructDeclId(), Meta, Data.Structs)
2989   Иначе
2989     Если (Type.InnermostIsEnum())
2991       Вызывает check(!Meta.IsSourceRange)
2992       Возвращает FastenEnums(Type.InnermostId.Get().AsEnum(), Type.InnermostType.Enum, Meta, Data)
2994     Иначе
2996       Возвращает FastenArithmetics(Type.InnermostType.Kind, Meta.Num, Data.Arithmetics.Source)
```

<a id="sym-305621"></a>

## PlainProps::Upgrade::FBatchRun::FastenRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3000 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenRanges(FLooseType Type,FLooseMetadata Meta,TConstArrayView64<FLooseNestedRange> Ranges) const
```

AST · строки 3000–3046

```
3002 Если (Ranges.IsEmpty())
3004   Возвращает nullptr
3007 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Ranges.Num(), sizeof(FBuiltRange*));
3008 Объявляет — FBuiltRange** OutIt = reinterpret_cast<FBuiltRange**>(Out->Data);
3010 Объявляет — FLooseType ItemType = ItemOf(Type);
3011 Если (ItemType.IsRange())
3013   Перебор — for (FLooseNestedRange Range : Ranges)
3015     Записывает в *OutIt++ значение FastenRanges(ItemType, Meta, MakeArrayView(Range.Data.Ranges, Range.Num))
3018 Иначе
3018   Если (ItemType.IsStruct())
3020     Объявляет — FDeclId Id = ItemType.InnermostId.Get().AsStructDeclId();
3021     Перебор — for (FLooseNestedRange Range : Ranges)
3023       Записывает в Meta.Num значение Range.Num
3024       Записывает в *OutIt++ значение FastenStructs(Id, Meta, Range.Data.Structs)
3027   Иначе
3027     Если (ItemType.IsEnum())
3029       Объявляет — FEnumId Id = ItemType.InnermostId.Get().AsEnum();
3030       Объявляет — FInnermostEnumType InnermostType = ItemType.InnermostType.Enum;
3031       Перебор — for (FLooseNestedRange Range : Ranges)
3033         Записывает в Meta.Num значение Range.Num
3034         Записывает в *OutIt++ значение FastenEnums(Id, InnermostType, Meta, Range.Data)
3037     Иначе
3039       Перебор — for (FLooseNestedRange Range : Ranges)
3041         Записывает в *OutIt++ значение FastenArithmetics(ItemType.InnermostType.Kind, Range.Num, Range.Data.Arithmetics.Source)
3045 Возвращает Out
```

<a id="sym-305622"></a>

## PlainProps::Upgrade::FBatchRun::FastenStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3048 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenStructs(FDeclId Id,FLooseMetadata Meta,FStructRange Structs) const
```

AST · строки 3048–3088

```
3050 Если (Meta.Num == 0)
3052   Возвращает nullptr
3055 Объявляет — const FParameterIndexer& Names = History.LooseIds.Get(Id);
3056 Объявляет — const FStructDeclaration& Declaration = History.Latest.Get(Id);
3058 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Meta.Num, sizeof(FBuiltStruct*));
3059 Объявляет — FBuiltStruct** OutIt = reinterpret_cast<FBuiltStruct**>(Out->Data);
3060 Объявляет — FMemberBuilder Tmp;
3061 Если (Meta.InnermostSchema)
3063   Объявляет — FStructSchemaHandle Schema = { FStructSchemaId(Meta.InnermostSchema.Get()), SourceBatch };
3064   Цикл — for (FSourceStructRangeReader SourceIt(Structs, Meta.Num); SourceIt.HasMore();)
3066     Вызывает RebuildMembers(Tmp, SourceIt.GrabView(Schema), Id)
3067     Записывает в *OutIt++ значение Tmp.BuildAndReset(Scratch, Declaration, Debug)
3070 Иначе
3072   Перебор — for (FLooseValue Struct : TConstArrayView64<FLooseValue>(Structs.Loose, Meta.Num))
3074     Если (Struct.Meta.InnermostSchema)
3076       Вызывает RebuildMembers(Tmp, AsSourceStruct(Struct, SourceBatch), Id)
3078     Иначе
3080       Вызывает FastenMembers(Tmp, MakeArrayView(Struct.Data.Struct.Loose, Struct.Meta.Num), Names, Declaration)
3082     Записывает в *OutIt++ значение Tmp.BuildAndReset(Scratch, Declaration, Debug)
3086 Вызывает check(OutIt == Out->AsStructs().GetData() + Meta.Num)
3087 Возвращает Out
```

<a id="sym-305623"></a>

## PlainProps::Upgrade::FastenLooseEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3091 · function

```
FBuiltRange * PlainProps::Upgrade::FastenLooseEnums(TConstArrayView64<FEnumLooseData> Ins,FEnumFastener Fastener,const FEnumeratorIndexer & Indexer,FScratchAllocator & Scratch)
```

AST · строки 3091–3120

```
3093 Объявляет — const uint64 Num = Ins.Num();
3094 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Num, sizeof(T));
3095 Объявляет — T* OutIt = reinterpret_cast<T*>(Out->Data);
3097 Если (Fastener.Decl == nullptr)
3099   Перебор — for (FEnumLooseData In : Ins)
3101     Записывает в *OutIt++ значение IntCastChecked<T>(BitCast<uint64>(In.Enumerator))
3104 Иначе
3104   Если (Fastener.Decl->Mode == EEnumMode::Flat)
3106     Перебор — for (FEnumLooseData In : Ins)
3108       Записывает в *OutIt++ значение IntCastChecked<T>(Fasten(Fastener, In.Enumerator.Flat, Indexer))
3111   Иначе
3113     Перебор — for (FEnumLooseData In : Ins)
3115       Записывает в *OutIt++ значение IntCastChecked<T>(Fasten(Fastener, In.Enumerator.Flags, Indexer))
3119 Возвращает Out
```

<a id="sym-305624"></a>

## PlainProps::Upgrade::FBatchRun::FastenEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3122 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenEnums(FEnumId Id,FInnermostEnumType Type,FLooseMetadata Meta,FRangeData Data) const
```

AST · строки 3122–3148

```
3124 Если (Meta.Num == 0)
3126   Возвращает nullptr
3128 Иначе
3128   Если (Meta.InnermostSchema)
3130     Объявляет — const FEnumSchema& Schema = ResolveEnumSchema(SourceBatch, FEnumSchemaId(Meta.InnermostSchema.Get()));
3131     Возвращает FBuiltRange::Create(Scratch, Meta.Num, SizeOf(Schema.Width), Data.Enums.Source)
3134 Объявляет — TArrayView64<FEnumLooseData> Enums(Data.Enums.Loose, Meta.Num);
3135 Объявляет — FEnumFastener Fastener = Transformations[Id].Loose;
3136 Объявляет — const FEnumeratorIndexer& Indexer = History.LooseIds.Get(Id);
3137 Объявляет — const FEnumDeclaration& Declaration = History.Latest.Get(Id);
3138 Выбор ветви — switch (Declaration.Width)
3140   Ветка ELeafWidth::B8
3140     Возвращает FastenLooseEnums<uint8 >(Enums, Fastener, Indexer, Scratch)
3141   Ветка ELeafWidth::B16
3141     Возвращает FastenLooseEnums<uint16>(Enums, Fastener, Indexer, Scratch)
3142   Ветка ELeafWidth::B32
3142     Возвращает FastenLooseEnums<uint32>(Enums, Fastener, Indexer, Scratch)
3143   Ветка ELeafWidth::B64
3143     Возвращает FastenLooseEnums<uint64>(Enums, Fastener, Indexer, Scratch)
3146 Вызывает check(false)
3147 Возвращает nullptr
```

<a id="sym-305625"></a>

## PlainProps::Upgrade::FBatchRun::FastenArithmetics

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3150 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::FastenArithmetics(EInnermostKind Kind,uint64 Num,const void * Data) const
```

AST · строки 3150–3169

```
3152 Если (Num == 0)
3154   Возвращает nullptr
3157 Объявляет — SIZE_T LeafSize = SizeOf(ToLeafWidth(Kind));
3158 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Num, LeafSize);
3159 Если (Kind == EInnermostKind::Bool)
3161   Вызывает FBoolRangeView(Data, Num).Copy(Out->Data, Num)
3163 Иначе
3165   Вызывает FMemory::Memcpy(Out->Data, Data, Num * LeafSize)
3168 Возвращает Out
```

<a id="sym-305626"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3171 · function

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::RebuildStruct(FStructView Source) const
```

Возвращает результат RebuildStruct с аргументами Source, RuntimeIds[Source.Schema.Id]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3171–3174

```
3173 Возвращает RebuildStruct(Source, RuntimeIds[Source.Schema.Id])
```

<a id="sym-305627"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3176 · function

```
FBuiltStruct * PlainProps::Upgrade::FBatchRun::RebuildStruct(FStructView Source,FDeclId Id) const
```

AST · строки 3176–3181

```
3178 Объявляет — FMemberBuilder Out;
3179 Вызывает RebuildMembers(Out, Source, Id)
3180 Возвращает Out.BuildAndReset(Scratch, History.Latest.Get(Id), Debug)
```

<a id="sym-305628"></a>

## PlainProps::Upgrade::FBatchRun::RebuildMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3183 · function

```
void PlainProps::Upgrade::FBatchRun::RebuildMembers(FMemberBuilder & Out,FStructView Source,FDeclId Id) const
```

AST · строки 3183–3198

```
3185 Объявляет — FMemberReader It(Source);
3186 Если (It.HasMore() && IsSuper(It.PeekType()))
3188   Объявляет — FStructView Super = It.GrabStruct();
3189   Объявляет — FDeclId SuperId = RuntimeIds[Super.Schema.Id];
3190   Вызывает Out.AddSuperStruct(SuperId, RebuildStruct(Super, SuperId))
3193 Цикл с условием — while (It.HasMore())
3195   Объявляет — FMemberId Name = It.PeekNameUnchecked();
3196   Вызывает Out.Add(Name, RebuildValue(It))
```

<a id="sym-305629"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3200 · function

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FMemberReader & It) const
```

AST · строки 3200–3211

```
3202 Объявляет — FMemberType Type = It.PeekType();
3203 Выбор ветви — switch (Type.GetKind())
3205   Ветка EMemberKind::Leaf
3205     Возвращает RebuildValue(It.GrabLeaf())
3206   Ветка EMemberKind::Range
3206     Возвращает RebuildValue(Type, It.GrabRange())
3207   Ветка EMemberKind::Struct
3207     Возвращает RebuildValue(It.GrabStruct())
3209 Вызывает check(false)
3210 Возвращает {}
```

<a id="sym-305630"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3213 · function

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FLeafView In) const
```

AST · строки 3213–3218

```
3215 Объявляет — FOptionalEnumId Enum = In.Enum ? ToOptional(RuntimeIds[In.Enum.Get()]) : NoId;
3216 Объявляет — FBuiltMember Out(FMemberId{}, In.Leaf, Enum, GetIntegerValue(In));
3217 Возвращает {Out.Schema, Out.Value}
```

<a id="sym-305631"></a>

## PlainProps::Upgrade::CountRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3220 · function

```
uint16 PlainProps::Upgrade::CountRanges(FRangeSchema Schema)
```

AST · строки 3220–3230

```
3222 Если (!Schema.ItemType.IsRange())
3224   Возвращает 1
3227 Объявляет — uint32 Idx = 0;
3228 Цикл с условием — while (Schema.NestedItemTypes[Idx++].IsRange())
3228   Операция — ;
3229 Возвращает IntCastChecked<uint16>(1 + Idx)
```

<a id="sym-305632"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3232 · function

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FMemberType Type,FRangeView Range) const
```

AST · строки 3232–3239

```
3234 Объявляет — FRangeSchema InSchema = GetSchema(Range);
3235 Объявляет — FMemberSchema OutSchema = { Type, InSchema.ItemType, CountRanges(InSchema), RuntimeIds[InSchema.InnermostSchema], InSchema.ItemType.IsRange() ? InSchema.NestedItemTypes : nullptr };
3237 Объявляет — FBuiltRange* OutValue = RebuildRange(Range);
3238 Возвращает { OutSchema, { .Range = OutValue } }
```

<a id="sym-305633"></a>

## PlainProps::Upgrade::FBatchRun::RebuildValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3241 · function

```
FTypedValue PlainProps::Upgrade::FBatchRun::RebuildValue(FStructView Struct) const
```

AST · строки 3241–3246

```
3243 Объявляет — FDeclId Id = RuntimeIds[Struct.Schema.Id];
3244 Объявляет — FMemberSchema Schema = { DefaultStructType, DefaultStructType, 0, FInnerId(Id), nullptr };
3245 Возвращает { Schema, { .Struct = RebuildStruct(Struct, Id) } }
```

<a id="sym-305634"></a>

## PlainProps::Upgrade::FBatchRun::RebuildRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3248 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildRange(FRangeView Range) const
```

AST · строки 3248–3260

```
3250 Если (Range.Num())
3252   Выбор ветви — switch (Range.GetItemType().GetKind())
3254     Ветка EMemberKind::Leaf
3254       Возвращает RebuildLeaves(Range.AsLeaves())
3255     Ветка EMemberKind::Range
3255       Возвращает RebuildRanges(Range.AsRanges())
3256     Ветка EMemberKind::Struct
3256       Возвращает RebuildStructs(Range.AsStructs())
3259 Возвращает nullptr
```

<a id="sym-305635"></a>

## PlainProps::Upgrade::FBatchRun::RebuildLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3263 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildLeaves(FLeafRangeView Leaves) const
```

AST · строки 3263–3277

```
3265 Объявляет — FUnpackedLeafType Leaf = GetType(Leaves);
3266 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Leaves.Num(), SizeOf(Leaf.Width));
3267 Если (Leaf.Type == ELeafType::Bool)
3269   Вызывает Leaves.AsBools().Copy(Out->Data, Leaves.Num())
3271 Иначе
3273   Вызывает FMemory::Memcpy(Out->Data, GetValues(Leaves), Leaves.Num() * SizeOf(Leaf.Width))
3276 Возвращает Out
```

<a id="sym-305636"></a>

## PlainProps::Upgrade::FBatchRun::RebuildRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3279 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildRanges(FNestedRangeView Ranges) const
```

AST · строки 3279–3288

```
3281 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Ranges.Num(), sizeof(FBuiltRange*));
3282 Объявляет — FBuiltRange** OutIt = reinterpret_cast<FBuiltRange**>(Out->Data);
3283 Перебор — for (FRangeView Range : Ranges)
3285   Записывает в *OutIt++ значение RebuildRange(Range)
3287 Возвращает Out
```

<a id="sym-305637"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3290 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildStructs(FStructRangeView Structs) const
```

AST · строки 3290–3293

```
3292 Возвращает RebuildStructs(Structs, RuntimeIds[Structs.GetSchema().Id])
```

<a id="sym-305638"></a>

## PlainProps::Upgrade::FBatchRun::RebuildStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3295 · function

```
FBuiltRange * PlainProps::Upgrade::FBatchRun::RebuildStructs(FStructRangeView Structs,FDeclId Id) const
```

AST · строки 3295–3308

```
3297 Объявляет — const FStructDeclaration& Declaration = History.Latest.Get(Id);
3299 Объявляет — FBuiltRange* Out = FBuiltRange::Create(Scratch, Structs.Num(), sizeof(FBuiltStruct*));
3300 Объявляет — FBuiltStruct** OutIt = reinterpret_cast<FBuiltStruct**>(Out->Data);
3301 Объявляет — FMemberBuilder Tmp;
3302 Перебор — for (FStructView Struct : Structs)
3304   Вызывает RebuildMembers(Tmp, Struct, Id)
3305   Записывает в *OutIt++ значение Tmp.BuildAndReset(Scratch, Declaration, Debug)
3307 Возвращает Out
```

<a id="sym-305639"></a>

## PlainProps::Upgrade::FBatchUpgrader::FBatchUpgrader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3312 · function

```
PlainProps::Upgrade::FBatchUpgrader::FBatchUpgrader(const FSchemaBatch & InBatch,TConstArrayView<FInnerId> InRuntimeIds,FIdIndexerBase & Ids)
```

AST · строки 3312–3315

```
3313 Инициализирует — : Batch(InBatch) , RuntimeIds(InRuntimeIds)
3315 Пустое тело функции.
```

<a id="sym-305640"></a>

## PlainProps::Upgrade::InnerSchemasMatches

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3317 · function

```
bool PlainProps::Upgrade::InnerSchemasMatches(const FStructSchema & Schema,const TBitArray<> & MatchingSchemas)
```

AST · строки 3317–3328

```
3319 Перебор — for (FSchemaId Inner : MakeArrayView(Schema.GetInnerSchemas(), Schema.NumInnerSchemas))
3321   Если (!MatchingSchemas[Inner.Idx])
3323     Возвращает false
3327 Возвращает true
```

<a id="sym-305641"></a>

## PlainProps::Upgrade::UnmatchOuterSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3330 · function

```
bool PlainProps::Upgrade::UnmatchOuterSchemas(TBitArray<> & MatchingSchemas,TSchemaRange<const FStructSchema> Schemas)
```

AST · строки 3330–3343

```
3332 Объявляет — bool bUnmatched = false;
3333 Перебор — for (int32 Idx = 0; const FStructSchema& Schema : Schemas)
3335   Если (MatchingSchemas[Idx] && !InnerSchemasMatches(Schema, MatchingSchemas))
3337     Записывает в bUnmatched значение true
3338     Записывает в MatchingSchemas[Idx] значение false
3340   Операция — ++Idx
3342 Возвращает bUnmatched
```

<a id="sym-305642"></a>

## PlainProps::Upgrade::FBatchUpgrader::MatchSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3345 · function

```
bool PlainProps::Upgrade::FBatchUpgrader::MatchSchemas(const IDeclarations & Types)
```

AST · строки 3345–3389

```
3347 Вызывает check(MatchingSchemas.IsEmpty())
3349 Объявляет — const int32 Num = Batch.NumSchemas;
3350 Объявляет — const int32 NumStructs = Batch.NumStructSchemas;
3351 Объявляет — const int32 NumEnums = Num - NumStructs;
3352 Вызывает MatchingSchemas.SetNumUninitialized(Num)
3355 Вызывает Declarations.Reserve(NumStructs)
3356 Перебор — for (FDeclId Id : FInnerIds({RuntimeIds}).GetDeclIds(NumStructs))
3358   Вызывает Declarations.Emplace(Types.Find(Id))
3362 Объявляет — int32 Idx = 0;
3363 Объявляет — TSchemaRange<const FStructSchema> StructSchemas = GetStructSchemas(Batch);
3364 Перебор — for (const FStructSchema& Schema : StructSchemas)
3366   Объявляет — const FStructDeclaration* Decl = Declarations[Idx];
3367   Записывает в MatchingSchemas[Idx] значение Decl && MatchStruct(*Decl, Schema, {RuntimeIds})
3368   Операция — ++Idx
3372 Перебор — for (const FEnumSchema& Schema : GetEnumSchemas(Batch))
3374   Объявляет — const FEnumDeclaration* Decl = Types.Find(RuntimeIds[Idx].AsEnum());
3375   Записывает в MatchingSchemas[Idx] значение Decl && MatchEnum(*Decl, Schema)
3376   Операция — ++Idx
3381 Если (MatchingSchemas.Contains(false))
3383   Цикл с условием — while (UnmatchOuterSchemas(/* in-out */ MatchingSchemas, StructSchemas))
3383     Операция — ;
3385   Возвращает false
3388 Возвращает true
```

<a id="sym-305643"></a>

## PlainProps::Upgrade::FBatchUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3391 · function

```
TArray<FUpgradedInstance> PlainProps::Upgrade::FBatchUpgrader::Upgrade(TConstArrayView<FStructView> Old,FHistory & Upgrades,FScratchAllocator & Scratch)
```

AST · строки 3391–3408

```
3393 Вызывает check(!MatchingSchemas.IsEmpty())
3395 Вызывает Upgrades.Compile()
3397 Объявляет — FBatchRun Run(Upgrades, Scratch, RuntimeIds);
3398 Вызывает Run.CreateTransformations(MatchingSchemas, Batch)
3400 Объявляет — TArray<FUpgradedInstance> Out;
3401 Вызывает Out.Reserve(Old.Num())
3402 Перебор — for (FStructView Source : Old)
3404   Вызывает Out.Emplace(Run.UpgradeOrRebuild(Source))
3407 Возвращает Out
```

<a id="sym-305644"></a>

## PlainProps::Upgrade::IndexType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3412 · function

```
FType PlainProps::Upgrade::IndexType(FLiteralIndexerBase & Ids,FTypename In)
```

AST · строки 3412–3415

```
3414 Возвращает {Ids.IndexScopeLiteral(In.Scope), FTypenameId(Ids.IndexTypenameLiteral(In.Name))}
```

<a id="sym-305645"></a>

## PlainProps::Upgrade::IndexStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3417 · function

```
FStructId PlainProps::Upgrade::IndexStruct(FLiteralIndexerBase & Ids,FTypename In)
```

AST · строки 3417–3420

```
3419 Возвращает Ids.IndexStruct(IndexType(Ids, In))
```

<a id="sym-305646"></a>

## PlainProps::Upgrade::FInnerSlice::operator bool

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3444 · function

```
PlainProps::Upgrade::FInnerSlice::operator bool()
```

Границы Ctags · строки 3444–3444

```
3444 Возвращает !!NumItems
```

<a id="sym-305647"></a>

## PlainProps::Upgrade::TInnerSlices::AddSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3450 · function

```
uint8 PlainProps::Upgrade::TInnerSlices::AddSlice(TConstArrayView<T> Slice)
```

AST · строки 3450–3456

```
3452 Вызывает check(Slice.Num() > 0)
3453 Вызывает Slices.Emplace(Items.Num(), Slice.Num())
3454 Вызывает Items.Append(Slice)
3455 Возвращает IntCastChecked<uint8>(Slices.Num())
```

<a id="sym-305648"></a>

## PlainProps::Upgrade::TInnerSlices::GetSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3458 · function

```
TConstArrayView<T> PlainProps::Upgrade::TInnerSlices::GetSlice(uint8 Handle) const
```

AST · строки 3458–3464

```
3460 Вызывает check(Handle > 0)
3461 Объявляет — FInnerSlice Slice = Slices[Handle - 1];
3462 Вызывает check(Slice.ItemIdx + Slice.NumItems <= Items.Num())
3463 Возвращает MakeArrayView(Items.GetData() + Slice.ItemIdx, Slice.NumItems)
```

<a id="sym-305649"></a>

## PlainProps::Upgrade::FOps::FOps

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3472 · function

```
PlainProps::Upgrade::FOps::FOps(FDeclId Id,uint16 Ver,FLiteralIndexerBase & InIds,FLooseIndexers & Indexers)
```

AST · строки 3472–3478

```
3473 Инициализирует — : Owner(Id) , Version(Ver) , Ids(InIds) , OwnerIndexer(Indexers.Get(Id)) , InnerIndexers(Indexers)
3478 Пустое тело функции.
```

<a id="sym-305650"></a>

## PlainProps::Upgrade::FOps::NumMatches

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3497 · function

```
int32 PlainProps::Upgrade::FOps::NumMatches() const
```

AST · строки 3497–3497

```
3497 Возвращает NumInputs + NumDecompositions
```

<a id="sym-305651"></a>

## PlainProps::Upgrade::FOps::NumRecompositions

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3498 · function

```
int32 PlainProps::Upgrade::FOps::NumRecompositions() const
```

Возвращает результат InnerEnumerators.Slices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3498–3498

```
3498 Возвращает InnerEnumerators.Slices.Num()
```

<a id="sym-305652"></a>

## PlainProps::Upgrade::FOps::NumRecompositionIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3499 · function

```
int32 PlainProps::Upgrade::FOps::NumRecompositionIds() const
```

Возвращает результат InnerEnumerators.Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3499–3499

```
3499 Возвращает InnerEnumerators.Items.Num()
```

<a id="sym-305653"></a>

## PlainProps::Upgrade::FOps::IndexEnumerators

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3501 · function

```
uint8 PlainProps::Upgrade::FOps::IndexEnumerators(FEnumId Id,std::initializer_list<const char * > Enumerators)
```

AST · строки 3501–3512

```
3503 Объявляет — FEnumeratorIndexer& InnerIndexer = InnerIndexers.Get(Id);
3505 Объявляет — TArray<FEnumeratorId, TInlineAllocator<64>> Slice;
3506 Перебор — for (FAnsiStringView Enumerator : Enumerators)
3508   Вызывает Slice.Add(InnerIndexer.Index(Ids.IndexEnumeratorLiteral(Enumerator)))
3511 Возвращает InnerEnumerators.AddSlice(Slice)
```

<a id="sym-305654"></a>

## PlainProps::Upgrade::FOps::IndexMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3514 · function

```
uint8 PlainProps::Upgrade::FOps::IndexMembers(FStructId Id,TConstArrayView<FParameter> Members)
```

AST · строки 3514–3526

```
3518 Объявляет — FParameterIndexer& InnerIndexer = InnerIndexers.Get(FDeclId(Id));
3519 Объявляет — TArray<FMidParam, TInlineAllocator<64>> Slice;
3520 Вызывает Slice.Reserve(Members.Num())
3521 Перебор — for (FParameter Member : Members)
3523   Вызывает Slice.Add(IndexParameter(Member, InnerIndexer))
3525 Возвращает InnerMembers.AddSlice(Slice)
```

<a id="sym-305655"></a>

## PlainProps::Upgrade::FOps::NameEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3528 · function

```
FEnumId PlainProps::Upgrade::FOps::NameEnum(FTypename Enum)
```

AST · строки 3528–3531

```
3530 Возвращает Ids.IndexEnum(IndexType(Ids, Enum))
```

<a id="sym-305656"></a>

## PlainProps::Upgrade::FOps::NameStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3533 · function

```
FStructId PlainProps::Upgrade::FOps::NameStruct(FTypename Struct)
```

Возвращает результат IndexStruct с аргументами Ids, Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3533–3536

```
3535 Возвращает IndexStruct(Ids, Struct)
```

<a id="sym-305657"></a>

## PlainProps::Upgrade::FOps::NameEnumerators

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3538 · function

```
FEnumeratorNames PlainProps::Upgrade::FOps::NameEnumerators(FEnumId Id,std::initializer_list<const char * > Enumerators)
```

AST · строки 3538–3541

```
3540 Возвращает { Id, IndexEnumerators(Id, Enumerators) }
```

<a id="sym-305658"></a>

## PlainProps::Upgrade::FOps::NameFlags

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3543 · function

```
FEnumFlagNames PlainProps::Upgrade::FOps::NameFlags(FEnumId Id,std::initializer_list<const char * > Flags)
```

AST · строки 3543–3546

```
3545 Возвращает { Id, IndexEnumerators(Id, Flags) }
```

<a id="sym-305659"></a>

## PlainProps::Upgrade::FOps::NameMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3548 · function

```
FStructMemberNames PlainProps::Upgrade::FOps::NameMembers(FStructId Id,TConstArrayView<FParameter> Members)
```

AST · строки 3548–3551

```
3550 Возвращает { Id, IndexMembers(Id, Members) }
```

<a id="sym-305660"></a>

## PlainProps::Upgrade::FOps::IsOpen

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3553 · function

```
bool PlainProps::Upgrade::FOps::IsOpen() const
```

Возвращает результат применения оператора ! к NextVersion.

AST · строки 3553–3556

```
3555 Возвращает !NextVersion
```

<a id="sym-305661"></a>

## PlainProps::Upgrade::FOps::Bump

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3558 · function

```
void PlainProps::Upgrade::FOps::Bump(uint16 Next)
```

AST · строки 3558–3562

```
3560 Вызывает check(IsOpen())
3561 Записывает в NextVersion значение Next
```

<a id="sym-305662"></a>

## PlainProps::Upgrade::FOps::Rename

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3564 · function

```
void PlainProps::Upgrade::FOps::Rename(FTypename To,uint16 ToVersion)
```

AST · строки 3564–3569

```
3566 Вызывает check(IsOpen())
3567 Записывает в Redirect значение FDeclId(IndexStruct(Ids, To))
3568 Записывает в NextVersion значение ToVersion
```

<a id="sym-305663"></a>

## PlainProps::Upgrade::FOps::CountFlat

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3571 · function

```
uint32 PlainProps::Upgrade::FOps::CountFlat(TConstArrayView<FMidParam> Params) const
```

AST · строки 3571–3585

```
3573 Объявляет — uint32 Out = Params.Num();
3574 Перебор — for (FMidParam Param : Params)
3576   Если (uint8 Slice = Param.InnerSlice)
3578     Если (Param.Type.IsStruct())
3580       Обновляет Out операцией += с CountFlat(InnerMembers.GetSlice(Slice))
3584 Возвращает Out
```

<a id="sym-305664"></a>

## PlainProps::Upgrade::FOps::Add

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3587 · function

```
void PlainProps::Upgrade::FOps::Add(TConstArrayView<FParameter> Ins,TConstArrayView<FParameter> Outs,Op Func)
```

AST · строки 3587–3600

```
3589 Вызывает check(IsOpen())
3591 Объявляет — uint8 NumOptionalIns = IntCastChecked<uint8>(Algo::CountIf(Ins, [](FParameter P){ return P.bOptional; }));
3592 Объявляет — uint8 NumRequiredIns = IntCastChecked<uint8>(Ins.Num() - NumOptionalIns);
3593 Вызывает Ops.Emplace(Func, NumOptionalIns, NumRequiredIns, IntCastChecked<uint8>(Outs.Num()))
3594 Вызывает IndexParameters(Ins)
3595 Вызывает CountDecompositions(MakeArrayView(Parameters).Right(Ins.Num()))
3596 Обновляет NumInputs операцией += с Ins.Num()
3597 Обновляет NumOptionalInputs операцией += с NumOptionalIns
3598 Вызывает IndexParameters(Outs)
3599 Обновляет NumOutputsFlat операцией += с CountFlat(MakeArrayView(Parameters).Right(Outs.Num()))
```

<a id="sym-305665"></a>

## PlainProps::Upgrade::FOps::Add::__anone0cbe6550302

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3591 · function

```
PlainProps::Upgrade::FOps::Add::__anone0cbe6550302(FParameter P)
```

Лямбда AST · строки 3591–3591

```
3591 Захват лямбды — []
3591 Возвращает P.bOptional
```

<a id="sym-305666"></a>

## PlainProps::Upgrade::FOps::IndexParameters

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3602 · function

```
void PlainProps::Upgrade::FOps::IndexParameters(TConstArrayView<FParameter> Params)
```

AST · строки 3602–3610

```
3604 Вызывает Parameters.AddUninitialized(Params.Num())
3605 Объявляет — FMidParam* OutIt = Parameters.GetData() + Parameters.Num() - Params.Num();
3606 Перебор — for (FParameter Param : Params)
3608   Записывает в *OutIt++ значение IndexParameter(Param, OwnerIndexer)
```

<a id="sym-305667"></a>

## PlainProps::Upgrade::FOps::IndexParameter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3612 · function

```
FMidParam PlainProps::Upgrade::FOps::IndexParameter(FParameter In,FParameterIndexer & StructIndexer) const
```

AST · строки 3612–3622

```
3614 Вызывает check(In.NumRanges <= MaxRangeNesting)
3615 Вызывает check(In.InnermostHandle.Id || In.InnermostHandle.Version == 0)
3617 Объявляет — FMemberId Member = Ids.IndexMemberLiteral(FAnsiStringView(In.Name, In.NameLen));
3618 Объявляет — FParameterId Name = StructIndexer.Index(Member);
3619 Объявляет — FLooseType Type = { In.bOptional, In.NumRanges, In.InnermostType, In.InnermostHandle.Version, In.InnermostHandle.Id };
3621 Возвращает {Name, Type, In.InnermostHandle.Slice}
```

<a id="sym-305668"></a>

## PlainProps::Upgrade::FOps::CountDecompositions

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3624 · function

```
void PlainProps::Upgrade::FOps::CountDecompositions(TConstArrayView<FMidParam> Inputs)
```

AST · строки 3624–3634

```
3626 Перебор — for (FMidParam Input : Inputs)
3628   Если (Input.InnerSlice)
3630     Операция — ++NumDecompositions
3631     Обновляет NumStructDecompositions операцией += с Input.Type.IsStruct()
```

<a id="sym-305669"></a>

## PlainProps::Upgrade::FSchemaCache::Obtain

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3639 · function

```
const FLooseSchema * PlainProps::Upgrade::FSchemaCache::Obtain(FDeclId Id,const IDeclarations & Types,FParameterIndexer & ParamIds)
```

AST · строки 3639–3652

```
3641 Если (const FLooseSchemaPtr* Out = Cache.Find(Id))
3643   Возвращает Out->Get()
3645 Если (const FStructDeclaration* Struct = Types.Find(Id))
3647   Возвращает Cache.Emplace(Id, CreateTargetSchema(*Struct, Types, ParamIds)).Get()
3651 Возвращает nullptr
```

<a id="sym-305670"></a>

## PlainProps::Upgrade::GetInnerName

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3656 · function

```
FEnumeratorId PlainProps::Upgrade::GetInnerName(FEnumeratorId Inner)
```

AST · строки 3656–3656

```
3656 Возвращает Inner
```

<a id="sym-305671"></a>

## PlainProps::Upgrade::GetInnerName

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3657 · function

```
FParameterId PlainProps::Upgrade::GetInnerName(FMidParam Inner)
```

AST · строки 3657–3657

```
3657 Возвращает Inner.Name
```

<a id="sym-305672"></a>

## PlainProps::Upgrade::IsDeclarationOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3660 · function

```
bool PlainProps::Upgrade::IsDeclarationOrder(TConstArrayView<InnerType> Order)
```

AST · строки 3660–3672

```
3662 Объявляет — uint32 N = 0;
3663 Перебор — for (InnerType Inner : Order)
3665   Если (GetInnerName(Inner).Idx != N++)
3667     Возвращает false
3671 Возвращает true
```

<a id="sym-305673"></a>

## PlainProps::Upgrade::CreateInputOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3674 · function

```
TSet<FParameterId> PlainProps::Upgrade::CreateInputOrder(TConstArrayView<FMidParam> Order)
```

AST · строки 3674–3688

```
3676 Если (IsDeclarationOrder(Order))
3678   Возвращает {}
3681 Объявляет — TSet<FParameterId> Out;
3682 Вызывает Out.Reserve(Order.Num())
3683 Перебор — for (FMidParam Param : Order)
3685   Вызывает Out.Add(Param.Name)
3687 Возвращает Out
```

<a id="sym-305674"></a>

## PlainProps::Upgrade::CreateInputOrder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3690 · function

```
TSet<FEnumeratorId> PlainProps::Upgrade::CreateInputOrder(TConstArrayView<FEnumeratorId> Order)
```

AST · строки 3690–3693

```
3692 Возвращает IsDeclarationOrder(Order) ? TSet<FEnumeratorId>() : TSet<FEnumeratorId>(Order)
```

<a id="sym-305675"></a>

## PlainProps::Upgrade::CreateInputSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3697 · function

```
FLooseSchemaPtr PlainProps::Upgrade::CreateInputSchema(uint16 Version,TConstArrayView<FMidParam> Order)
```

AST · строки 3697–3710

```
3699 Объявляет — const uint32 Size = offsetof(FLooseSchema, Members) + Order.Num() * sizeof(FLooseParameter);
3700 Объявляет — FLooseSchema Header = {Version, IntCastChecked<uint16>(Order.Num())};
3701 Объявляет — FLooseSchema* Out = new (FMemory::MallocZeroed(Size, alignof(FLooseSchema))) FLooseSchema(Header);
3703 Объявляет — FLooseParameter* It = Out->Members;
3704 Перебор — for (FMidParam Param : Order)
3706   Операция — new (It++) FLooseParameter{Param.Name, Param.Type}
3709 Возвращает FLooseSchemaPtr(Out)
```

<a id="sym-305676"></a>

## PlainProps::Upgrade::CopyFlat

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3714 · function

```
uint64 PlainProps::Upgrade::CopyFlat(FOutParameter * Dst,TConstArrayView<FMidParam> Params,const FOps & Ops)
```

AST · строки 3714–3741

```
3716 Объявляет — FOutParameter* It = Dst;
3717 Перебор — for (FMidParam Param : Params)
3719   Объявляет — FOutParameter& Out = *It++;
3720   Записывает в Out значение {Param.Name, 0, 0, Param.Type}
3722   Если (uint8 Slice = Param.InnerSlice)
3724     Если (Param.Type.InnermostType.Kind == EInnermostKind::Struct)
3726       Объявляет — TConstArrayView<FMidParam> Inners = Ops.InnerMembers.GetSlice(Slice);
3727       Записывает в Out.NumInners значение static_cast<uint8>(Inners.Num())
3728       Обновляет It операцией += с CopyFlat(It, Inners, Ops)
3730     Иначе
3732       Вызывает check(Param.Type.InnermostType.Kind == EInnermostKind::Enum)
3733       Объявляет — TConstArrayView<FEnumeratorId> Inners = Ops.InnerEnumerators.GetSlice(Slice);
3734       Записывает в Out.NumInners значение static_cast<uint8>(Inners.Num())
3735       Записывает в Out.RecompIdx значение Slice - 1
3740 Возвращает static_cast<uint64>(It - Dst)
```

<a id="sym-305677"></a>

## PlainProps::Upgrade::CompileDecomposition

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3743 · function

```
void PlainProps::Upgrade::CompileDecomposition(uint8 * & InOutIt,FMidParam Input,TInnerSlices<FMidParam> Members,TInnerSlices<FEnumeratorId> Enumerators)
```

AST · строки 3743–3761

```
3745 Объявляет — FInnerId Id = Input.Type.InnermostId.Get();
3746 Объявляет — uint16 Version = Input.Type.InnermostVersion;
3747 Если (Input.Type.InnermostIsStruct())
3749   Объявляет — TConstArrayView<FMidParam> Inners = Members.GetSlice(Input.InnerSlice);
3750   Операция — new (InOutIt) FStructDecomposition{ Id.AsStructDeclId(), Version, CreateInputOrder(Inners), /* set in Link */ nullptr, CreateInputSchema(Input.Type.InnermostVersion, Inners) }
3752   Обновляет InOutIt операцией += с sizeof(FStructDecomposition)
3754 Иначе
3756   Вызывает check(Input.Type.InnermostIsEnum())
3757   Объявляет — TConstArrayView<FEnumeratorId> Inners = Enumerators.GetSlice(Input.InnerSlice);
3758   Операция — new (InOutIt) FEnumDecomposition{ CreateInputOrder(Inners) }
3759   Обновляет InOutIt операцией += с sizeof(FEnumDecomposition)
```

<a id="sym-305678"></a>

## PlainProps::Upgrade::CompileRecomposition

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3763 · function

```
int32 PlainProps::Upgrade::CompileRecomposition(uint16 & OutJump,FEnumeratorId * Dst,TConstArrayView<FEnumeratorId> Src)
```

AST · строки 3763–3776

```
3766 Если (OutJump)
3768   Возвращает 0
3771 Операция — static_assert(sizeof(OutJump) == sizeof(*Dst), "Jump offset is relative to sel and assumes jump offset and FEnumeratorId have same size");
3772 Записывает в OutJump значение IntCastChecked<uint16>(reinterpret_cast<uint16*>(Dst) - &OutJump)
3773 Вызывает FMemory::Memcpy(Dst, Src.GetData(), Src.NumBytes())
3775 Возвращает Src.Num()
```

<a id="sym-305679"></a>

## PlainProps::Upgrade::CompileOps

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3778 · function

```
void PlainProps::Upgrade::CompileOps(FVersionUpgrades & Out,const FOps & In)
```

AST · строки 3778–3871

```
3780 Операция — using MemberMatches = TArray<FMemberMatch, TInlineAllocator<1>>;
3781 Объявляет — TArray<MemberMatches> AllMatches;
3782 Вызывает AllMatches.SetNum(In.OwnerIndexer.Num())
3784 Объявляет — TConstArrayView<FMidParam> Params = In.Parameters;
3785 Объявляет — FOutParameter* Outputs = const_cast<FOutParameter*>(Out.GetOutputs());
3786 Объявляет — FOp* OutOps = const_cast<FOp*>(Out.GetOps());
3787 Объявляет — uint32* DecompOffsets = const_cast<uint32*>(Out.GetDecompOffsets());
3788 Объявляет — FLooseParameter* OptionalInputs = const_cast<FLooseParameter*>(Out.GetOptionalInputs());
3789 Объявляет — uint16* RecompJumps = const_cast<uint16*>(Out.GetRecompJumps());
3790 Объявляет — FEnumeratorId* RecompIdIt = reinterpret_cast<FEnumeratorId*>(RecompJumps + Out.NumRecompositions);
3791 Объявляет — uint8* DecompDataIt = Align(reinterpret_cast<uint8*>(Outputs + In.NumOutputsFlat), alignof(FStructDecomposition));
3792 Объявляет — uint16 DecompIdx = 0;
3793 Объявляет — uint16 OptionalInputIdx = 0;
3794 Объявляет — uint32 OutputIdx = 0;
3795 Объявляет — TConstArrayView<FMidOp> InOps = In.Ops;
3796 Цикл — for (int32 OpIdx = 0; OpIdx < InOps.Num(); ++OpIdx)
3798   Объявляет — const FMidOp Op = InOps[OpIdx];
3801   Вызывает check(Op.NumOptionalInputs + Op.NumRequiredInputs <= 0xFF)
3802   Объявляет — uint8 InputIdx = 0;
3803   Перебор — for (FMidParam Input : PopFront(Params, Op.NumOptionalInputs + Op.NumRequiredInputs))
3806     Если (Input.InnerSlice)
3808       Объявляет — FMatchIdx Idx = { .Decomp = DecompIdx };
3809       Объявляет — FLooseType Type = ClearDecomposed(Input.Type);
3810       Вызывает AllMatches[Input.Name.Idx].Add({ .Type = Type, .Idx = Idx, .InputIdx = InputIdx, .Recipient = FMemberMatch::DecomposeRecipient })
3813       Записывает в DecompOffsets[DecompIdx] значение IntCastChecked<uint32>(DecompDataIt - reinterpret_cast<uint8*>(&Out))
3814       Вызывает CompileDecomposition(/* in-out */ DecompDataIt, Input, In.InnerMembers, In.InnerEnumerators)
3815       Операция — ++DecompIdx
3819     Если (Input.Type.OptionalParameter)
3821       Записывает в OptionalInputs[OptionalInputIdx++] значение {Input.Name, Input.Type}
3825     Объявляет — FMatchIdx Idx = { .Op = static_cast<uint16>(OpIdx) };
3826     Вызывает AllMatches[Input.Name.Idx].Add({ .Type = Input.Type, .Idx = Idx, .InputIdx = InputIdx, .Recipient = 0 })
3828     Операция — ++InputIdx
3832   Объявляет — TConstArrayView<FMidParam> OutParams = PopFront(/* in-out */ Params, Op.NumOutputs);
3833   Объявляет — uint64 NumOutputsFlat = CopyFlat(Outputs + OutputIdx, OutParams, In);
3834   Вызывает check(NumOutputsFlat == In.CountFlat(OutParams))
3837   Перебор — for (FMidParam Output : OutParams)
3839     Если (Output.InnerSlice && Output.Type.InnermostType.Kind == EInnermostKind::Enum)
3841       Объявляет — uint8 RecompIdx = Output.InnerSlice - 1;
3842       Обновляет RecompIdIt операцией += с CompileRecomposition(/* out */ RecompJumps[RecompIdx], RecompIdIt, In.InnerEnumerators.GetSlice(Output.InnerSlice))
3847   Записывает в OutOps[OpIdx] значение { .Function = Op.Function, .Outputs = { OutputIdx, IntCastChecked<uint8>(NumOutputsFlat) }, .NumOptionalInputs = Op.NumOptionalInputs, .NumRequiredInputs = Op.NumRequiredInputs, .OptionalInputIdx = IntCastChecked<uint16>(OptionalInputIdx - Op.NumOptionalInputs) }
3853   Обновляет OutputIdx операцией += с NumOutputsFlat
3855 Вызывает check(OutputIdx == In.NumOutputsFlat)
3856 Вызывает check(OptionalInputIdx == Out.NumOptionalInputs)
3857 Вызывает check(RecompIdIt == reinterpret_cast<FEnumeratorId*>(RecompJumps + Out.NumRecompositions) + In.InnerEnumerators.Items.Num())
3858 Вызывает check(Out.GetOutputs() == AlignPtr<FOutParameter>(RecompIdIt))
3861 Объявляет — FMiniSlice* NameMatchIt = Out.NameMatches;
3862 Объявляет — FMemberMatch* Matches = const_cast<FMemberMatch*>(Out.GetMatches());
3863 Объявляет — uint32 MatchIdx = 0;
3864 Перебор — for (const MemberMatches& NameMatches : AllMatches)
3866   Вызывает FMemory::Memcpy(Matches + MatchIdx, NameMatches.GetData(), NameMatches.NumBytes())
3867   Операция — new (NameMatchIt++) FMiniSlice(MatchIdx, NameMatches.Num())
3868   Обновляет MatchIdx операцией += с NameMatches.Num()
3870 Вызывает check(MatchIdx == Out.NumMatches)
```

<a id="sym-305680"></a>

## PlainProps::Upgrade::CompileVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3873 · function

```
void PlainProps::Upgrade::CompileVersion(FVersionUpgrades & Out,const FOps & In)
```

AST · строки 3873–3887

```
3875 Записывает в Out.NumNames значение In.OwnerIndexer.Num()
3876 Записывает в Out.NumMatches значение static_cast<uint32>(In.NumMatches())
3877 Записывает в Out.NumOps значение IntCastChecked<uint16>(In.Ops.Num())
3878 Записывает в Out.NumDecompositions значение IntCastChecked<uint16>(In.NumDecompositions)
3879 Записывает в Out.NumRecompositions значение IntCastChecked<uint16>(In.NumRecompositions())
3880 Записывает в Out.NumOptionalInputs значение IntCastChecked<uint16>(In.NumOptionalInputs)
3881 Объявляет — const FEnumeratorId* RecompIds = AlignPtr<FEnumeratorId>(Out.GetRecompJumps() + In.NumRecompositions());
3882 Объявляет — const FOutParameter* Outputs = AlignPtr<FOutParameter>(RecompIds + In.NumRecompositionIds());
3883 Записывает в Out.OutputsOffset значение IntCastChecked<uint32>((const uint8*)Outputs - (uint8*)&Out)
3884 Записывает в Out.NextVersion значение In.NextVersion
3886 Вызывает CompileOps(Out, In)
```

<a id="sym-305681"></a>

## PlainProps::Upgrade::CalculateVersionUpgradesSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3889 · function

```
uint32 PlainProps::Upgrade::CalculateVersionUpgradesSize(const FOps & Ops)
```

AST · строки 3889–3904

```
3891 Объявляет — uint32 Out = offsetof(FVersionUpgrades, NameMatches) + Ops.OwnerIndexer.Num() * sizeof(FMiniSlice);
3892 Записывает в Out значение Align(Out + Ops.NumMatches() * sizeof(FMemberMatch), alignof(FMemberMatch))
3893 Записывает в Out значение Align(Out + Ops.Ops.Num() * sizeof(FOp), alignof(FOp))
3894 Записывает в Out значение Align(Out + Ops.NumDecompositions * sizeof(uint32), alignof(uint32))
3895 Записывает в Out значение Align(Out + Ops.NumOptionalInputs * sizeof(FLooseParameter), alignof(FLooseParameter))
3896 Записывает в Out значение Align(Out + Ops.NumRecompositions() * sizeof(uint16), alignof(uint16))
3897 Записывает в Out значение Align(Out + Ops.NumRecompositionIds() * sizeof(FEnumeratorId), alignof(FEnumeratorId))
3898 Записывает в Out значение Align(Out + Ops.NumOutputsFlat * sizeof(FOutParameter), alignof(FOutParameter))
3899 Операция — static_assert(alignof(FStructDecomposition) == alignof(FEnumDecomposition));
3900 Записывает в Out значение Align(Out + Ops.NumStructDecompositions * sizeof(FStructDecomposition), alignof(FStructDecomposition))
3901 Записывает в Out значение Align(Out + (Ops.NumDecompositions - Ops.NumStructDecompositions) * sizeof(FEnumDecomposition), alignof(FEnumDecomposition))
3903 Возвращает Out
```

<a id="sym-305682"></a>

## PlainProps::Upgrade::FHistory::CompileStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3906 · function

```
void PlainProps::Upgrade::FHistory::CompileStruct(TArrayView<FOpsPtr> AllOps)
```

AST · строки 3906–3935

```
3908 Объявляет — const FDeclId Id = FDeclId(AllOps[0]->Owner);
3909 Объявляет — const uint32 StructSize = sizeof(FStructUpgrades) + AllOps.Num() * sizeof(FVersionUpgrades*);
3911 Объявляет — uint32 VersionOffset = StructSize;
3912 Объявляет — TArray<uint32, TInlineAllocator<32>> VersionOffsets;
3913 Перебор — for (const FOpsPtr& Ops : AllOps)
3915   Записывает в VersionOffset значение Align(VersionOffset, alignof(FVersionUpgrades))
3916   Вызывает VersionOffsets.Add(VersionOffset)
3917   Обновляет VersionOffset операцией += с CalculateVersionUpgradesSize(*Ops)
3920 Объявляет — FOptionalDeclId Redirect = AllOps.Last()->Redirect;
3921 Объявляет — FOptionalVersion RedirectVersion = AllOps.Last()->NextVersion;
3922 Объявляет — FStructUpgrades Header = { .Id = Id, .FinalId = Redirect.GetOr(Id), .FirstVersion = AllOps[0]->Version, .NumVersions = IntCastChecked<uint16>(AllOps.Num()) };
3923 Записывает в Header.FinalVersion значение RedirectVersion ? RedirectVersion.Get() : Header.FirstVersion + Header.NumVersions - 1
3925 Объявляет — FStructUpgrades* Out = new (FMemory::MallocZeroed(VersionOffset, alignof(FStructUpgrades))) FStructUpgrades(Header);
3927 Цикл — for (int32 Idx = 0, Num = AllOps.Num(); Idx < Num; ++Idx)
3929   Объявляет — FVersionUpgrades* Version = reinterpret_cast<FVersionUpgrades*>(reinterpret_cast<uint8*>(Out) + VersionOffsets[Idx]);
3930   Записывает в Out->Versions[Idx] значение Version
3931   Вызывает CompileVersion(*Version, *AllOps[Idx])
3934 Вызывает CompiledUpgrades.Emplace(Id, Out)
```

<a id="sym-305683"></a>

## PlainProps::Upgrade::GrabOwnerRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3937 · function

```
TArrayView<FOpsPtr> PlainProps::Upgrade::GrabOwnerRange(FOpsPtr * & It,FOpsPtr * End)
```

AST · строки 3937–3945

```
3939 Вызывает check(*It != nullptr)
3940 Объявляет — FOpsPtr* First = It++;
3941 Цикл — for (FStructId Owner = (**First).Owner; It != End && *It && (**It).Owner == Owner; ++It)
3941   Операция — ;
3942 Объявляет — int32 Num = It - First;
3943 Цикл — for (; It != End && *It == nullptr; ++It)
3943   Операция — ;
3944 Возвращает MakeArrayView(First, Num)
```

<a id="sym-305684"></a>

## PlainProps::Upgrade::FHistory::Compile

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3947 · function

```
void PlainProps::Upgrade::FHistory::Compile()
```

AST · строки 3947–3964

```
3949 Если (CommitQueue.IsEmpty())
3951   Завершает вызов без значения
3954 Объявляет — FOpsPtr* It = CommitQueue.FindByPredicate([=](FOpsPtr& Ops){ return Ops != nullptr; });
3955 Цикл — for (FOpsPtr* End = GetEnd(CommitQueue); It != End;)
3957   Вызывает CompileStruct(GrabOwnerRange(/* in-out */ It, End))
3960 Вызывает Link(CommitQueue)
3962 Вызывает CommitQueue.Empty()
3963 Вызывает CommitScratch.Reset()
```

<a id="sym-305685"></a>

## PlainProps::Upgrade::FHistory::Compile::__anone0cbe6550402

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3954 · function

```
PlainProps::Upgrade::FHistory::Compile::__anone0cbe6550402(FOpsPtr& Ops)
```

Лямбда AST · строки 3954–3954

```
3954 Захват лямбды — [=]
3954 Возвращает Ops != nullptr
```

<a id="sym-305686"></a>

## PlainProps::Upgrade::FHistory::Erase

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3966 · function

```
void PlainProps::Upgrade::FHistory::Erase(FStructId Owner)
```

AST · строки 3966–3996

```
3970 Вызывает LatestSchemas.Cache.Remove(FDeclId(Owner))
3972 Если (CompiledUpgrades.Remove(FDeclId(Owner)) || CommitQueue.IsEmpty())
3975   Завершает вызов без значения
3979 Если (FOpsPtr* It = CommitQueue.FindByPredicate([=](FOpsPtr& Ops){ return Ops && Ops->Owner == Owner; }))
3981   Цикл — for (FOpsPtr* End = GetEnd(CommitQueue); It != End && *It && (**It).Owner == Owner; ++It)
3983     Вызывает It->Reset()
3987 Цикл с условием — while (!CommitQueue.IsEmpty() && CommitQueue.Last() == nullptr)
3989   Вызывает CommitQueue.Pop(EAllowShrinking::No)
3992 Если (CommitQueue.IsEmpty())
3994   Вызывает CommitScratch.Reset()
```

<a id="sym-305687"></a>

## PlainProps::Upgrade::FHistory::Erase::__anone0cbe6550502

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3979 · function

```
PlainProps::Upgrade::FHistory::Erase::__anone0cbe6550502(FOpsPtr& Ops)
```

Лямбда AST · строки 3979–3979

```
3979 Захват лямбды — [=]
3979 Возвращает Ops && Ops->Owner == Owner
```

<a id="sym-305688"></a>

## PlainProps::Upgrade::FHistory::Link

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 3998 · function

```
void PlainProps::Upgrade::FHistory::Link(TConstArrayView<FOpsPtr> Committed)
```

AST · строки 3998–4009

```
4000 Объявляет — FOptionalDeclId Last;
4001 Перебор — for (const FOpsPtr& Ops : Committed)
4003   Если (Ops && Ops->Owner != Last)
4005     Вызывает Link(Ops->Owner)
4006     Записывает в Last значение Ops->Owner
```

<a id="sym-305689"></a>

## PlainProps::Upgrade::EditDecomposition

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4012 · function

```
T & PlainProps::Upgrade::EditDecomposition(const FVersionUpgrades & Version,uint16 DecompIdx)
```

Границы Ctags · строки 4012–4017

```
4014 Вызывает check(DecompIdx < Version.NumDecompositions)
4015 Объявляет — uint32 Offset = Version.GetDecompOffsets()[DecompIdx];
4016 Возвращает const_cast<T&>(Version.At<T>(Offset))
```

<a id="sym-305690"></a>

## PlainProps::Upgrade::FHistory::Link

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4019 · function

```
void PlainProps::Upgrade::FHistory::Link(FDeclId Compiled)
```

AST · строки 4019–4035

```
4021 Объявляет — FStructUpgrades& Upgrades = *CompiledUpgrades.FindChecked(Compiled).Get();
4022 Перебор — for (const FVersionUpgrades* Version : ViewVersions(Upgrades))
4024   Перебор — for (FMemberMatch Match : ViewMatches(*Version))
4026     Если (Match.Decomposes())
4028       Если (Match.Type.IsStruct())
4030         Вызывает Link(EditDecomposition<FStructDecomposition>(*Version, Match.Idx.Decomp))
```

<a id="sym-305691"></a>

## PlainProps::Upgrade::CompareParameters

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4037 · function

```
bool PlainProps::Upgrade::CompareParameters(FLooseParameter A,FLooseParameter B)
```

AST · строки 4037–4040

```
4039 Возвращает A.Name == B.Name && A.Type.Compare(B.Type)
```

<a id="sym-305692"></a>

## PlainProps::Upgrade::TemporaryInputSchemaCheck

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4043 · function

```
void PlainProps::Upgrade::TemporaryInputSchemaCheck(const FLooseSchema & Declared,const FLooseSchema & Input)
```

AST · строки 4043–4055

```
4045 Вызывает check(Declared.Version == Input.Version)
4046 Вызывает check(Declared.NumMembers >= Input.NumMembers)
4048 Объявляет — TConstArrayView<FLooseParameter> Expecteds = Declared.GetMembers();
4049 Перебор — for (FLooseParameter Actual : Input.GetMembers())
4051   Объявляет — const FLooseParameter* Expected = Expecteds.FindByPredicate([=](FLooseParameter Param) { return CompareParameters(Actual, Param); });
4052   Вызывает check(Expected)
4053   Вызывает Expecteds.RightChopInline(Expected == Expecteds.GetData())
```

<a id="sym-305693"></a>

## PlainProps::Upgrade::TemporaryInputSchemaCheck::__anone0cbe6550602

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4051 · function

```
PlainProps::Upgrade::TemporaryInputSchemaCheck::__anone0cbe6550602(FLooseParameter Param)
```

Лямбда AST · строки 4051–4051

```
4051 Захват лямбды — [=]
4051 Возвращает CompareParameters(Actual, Param)
```

<a id="sym-305694"></a>

## PlainProps::Upgrade::FHistory::Link

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4057 · function

```
void PlainProps::Upgrade::FHistory::Link(FStructDecomposition & Dependency)
```

AST · строки 4057–4070

```
4059 Если (const FStructUpgradesPtr* Upgrades = CompiledUpgrades.Find(Dependency.Id))
4063   Если (const FLooseSchema* DeclaredSchema = LatestSchemas.Obtain(Dependency.Id, Latest, LooseIds.Get(Dependency.Id)))
4065     Вызывает TemporaryInputSchemaCheck(*DeclaredSchema, *Dependency.InputSchema)
4068   Записывает в Dependency.Upgrades значение Upgrades->Get()
```

<a id="sym-305695"></a>

## PlainProps::Upgrade::MakeHistory

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4074 · function

```
FHistoryPtr PlainProps::Upgrade::MakeHistory(IDeclarations & Latest,FLiteralIndexerBase & Ids)
```

Возвращает результат FHistoryPtr с аргументами new FHistory{Latest, {}, Ids, Latest}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4074–4077

```
4076 Возвращает FHistoryPtr(new FHistory{Latest, {}, Ids, Latest})
```

<a id="sym-305696"></a>

## PlainProps::Upgrade::FHistoryDeleter::operator ()

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4079 · function

```
void PlainProps::Upgrade::FHistoryDeleter::operator ()(FHistory * Ptr) const
```

AST · строки 4079–4082

```
4081 Операция — delete Ptr
```

<a id="sym-305697"></a>

## PlainProps::Upgrade::EraseChroniclesOf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4084 · function

```
void PlainProps::Upgrade::EraseChroniclesOf(FHistory & History,FStructId Owner)
```

Передаёт управление History.Erase с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 4084–4087

```
4086 Вызывает History.Erase(Owner)
```

<a id="sym-305698"></a>

## PlainProps::Upgrade::FChronicles::CreateVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4091 · function

```
IOps * PlainProps::Upgrade::FChronicles::CreateVersion(FTypename Struct,uint16 Ver)
```

AST · строки 4091–4095

```
4093 Объявляет — FDeclId Id(IndexStruct(History.Ids, Struct));
4094 Возвращает new (History.CommitScratch) FOps(Id, Ver, History.Ids, History.LooseIds)
```

<a id="sym-305699"></a>

## PlainProps::Upgrade::FChronicles::CommitVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsUpgrade.cpp, строка 4097 · function

```
void PlainProps::Upgrade::FChronicles::CommitVersion(IOps * InOps)
```

AST · строки 4097–4106

```
4099 Объявляет — FOps* Ops = static_cast<FOps*>(InOps);
4100 Вызывает checkf(uint16(PriorVersion + uint16(1)) == Ops->Version, TEXT("Commit versions in contiguous order"))
4101 Вызывает checkf(!bFinalVersion, TEXT("Final version already committed, version %d failed to Bump()"), PriorVersion)
4102 Записывает в PriorVersion значение Ops->Version
4103 Записывает в bFinalVersion значение Ops->Redirect || !Ops->NextVersion
4105 Вызывает History.CommitQueue.Emplace(Ops)
```

<a id="sym-305700"></a>

## PlainProps::PP_DBGVIS_VERIFY_TYPE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 31 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_TYPE(FBuiltStruct)
```

[Одноимённые определения макроса](macros.md#macro-1646)

<a id="sym-305701"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 32 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FBuiltStruct,NumMembers)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305702"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 33 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FBuiltStruct,Members)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305703"></a>

## PlainProps::PP_DBGVIS_VERIFY_TYPE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 35 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_TYPE(FBuiltRange)
```

[Одноимённые определения макроса](macros.md#macro-1646)

<a id="sym-305704"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 36 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FBuiltRange,Num)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305705"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 37 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FBuiltRange,Data)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305706"></a>

## PlainProps::PP_DBGVIS_VERIFY_TYPE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 42 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_TYPE(FSchemaBatch)
```

[Одноимённые определения макроса](macros.md#macro-1646)

<a id="sym-305707"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 43 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FSchemaBatch,NumNestedScopes)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305708"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 44 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FSchemaBatch,NestedScopesOffset)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305709"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 45 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FSchemaBatch,NumParametricTypes)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305710"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 46 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FSchemaBatch,NumSchemas)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305711"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 47 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FSchemaBatch,NumStructSchemas)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305712"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 48 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FSchemaBatch,SchemaOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305713"></a>

## PlainProps::PP_DBGVIS_VERIFY_TYPE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 50 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_TYPE(ESuper)
```

[Одноимённые определения макроса](macros.md#macro-1646)

<a id="sym-305714"></a>

## PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 51 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR(ESuper,No)
```

[Одноимённые определения макроса](macros.md#macro-1644)

<a id="sym-305715"></a>

## PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 52 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR(ESuper,Unused)
```

[Одноимённые определения макроса](macros.md#macro-1644)

<a id="sym-305716"></a>

## PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 53 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR(ESuper,Used)
```

[Одноимённые определения макроса](macros.md#macro-1644)

<a id="sym-305717"></a>

## PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 54 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_ENUMERATOR(ESuper,Reused)
```

[Одноимённые определения макроса](macros.md#macro-1644)

<a id="sym-305718"></a>

## PlainProps::PP_DBGVIS_VERIFY_TYPE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 56 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_TYPE(FStructSchema)
```

[Одноимённые определения макроса](macros.md#macro-1646)

<a id="sym-305719"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 57 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FStructSchema,Type)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305720"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 58 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FStructSchema,NumMembers)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305721"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 59 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FStructSchema,NumRangeTypes)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305722"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 60 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FStructSchema,NumInnerSchemas)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305723"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 61 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FStructSchema,Version)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305724"></a>

## PlainProps::PP_DBGVIS_VERIFY_BITFIELD

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 62 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_BITFIELD(FStructSchema,Inheritance)
```

[Одноимённые определения макроса](macros.md#macro-1643)

<a id="sym-305725"></a>

## PlainProps::PP_DBGVIS_VERIFY_BITFIELD

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 63 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_BITFIELD(FStructSchema,IsDense)
```

[Одноимённые определения макроса](macros.md#macro-1643)

<a id="sym-305726"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 64 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FStructSchema,Footer)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305727"></a>

## PlainProps::PP_DBGVIS_VERIFY_TYPE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 66 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_TYPE(FEnumSchema)
```

[Одноимённые определения макроса](macros.md#macro-1646)

<a id="sym-305728"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 67 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FEnumSchema,Type)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305729"></a>

## PlainProps::PP_DBGVIS_VERIFY_BITFIELD

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 68 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_BITFIELD(FEnumSchema,FlagMode)
```

[Одноимённые определения макроса](macros.md#macro-1643)

<a id="sym-305730"></a>

## PlainProps::PP_DBGVIS_VERIFY_BITFIELD

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 69 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_BITFIELD(FEnumSchema,ExplicitConstants)
```

[Одноимённые определения макроса](macros.md#macro-1643)

<a id="sym-305731"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 70 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FEnumSchema,Width)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305732"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 71 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FEnumSchema,Num)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305733"></a>

## PlainProps::PP_DBGVIS_VERIFY_MEMBER

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 72 · prototype

```
PlainProps::PP_DBGVIS_VERIFY_MEMBER(FEnumSchema,Footer)
```

[Одноимённые определения макроса](macros.md#macro-1645)

<a id="sym-305734"></a>

## PlainProps::DbgVis::FIdScope::AssignDebuggingState

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 95 · function

```
void PlainProps::DbgVis::FIdScope::AssignDebuggingState()
```

AST · строки 95–99

```
97 Записывает в FIdScope::Global значение &Current
98 Операция — (void)::UE::Core::FVisualizerDebuggingState::Assign(GIdVisualizerGuid, Global)
```

<a id="sym-305735"></a>

## PlainProps::DbgVis::FIdScope::~FIdScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 101 · function

```
PlainProps::DbgVis::FIdScope::~FIdScope()
```

AST · строки 101–105

```
103 Записывает в FIdScope::Global значение Previous
104 Операция — (void)::UE::Core::FVisualizerDebuggingState::Assign(GIdVisualizerGuid, Global)
```

<a id="sym-305736"></a>

## PlainProps::DbgVis::AssignReadSchemasDebuggingState

Plugins/Experimental/PlainProps/Source/Private/PlainPropsVisualize.cpp, строка 107 · function

```
void PlainProps::DbgVis::AssignReadSchemasDebuggingState(FSchemaBatch ** Slots)
```

AST · строки 107–110

```
109 Операция — (void)::UE::Core::FVisualizerDebuggingState::Assign(GBatchVisualizerGuid, Slots)
```

<a id="sym-305737"></a>

## PlainProps::FWriteIds::FWriteIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 21 · prototype

```
PlainProps::FWriteIds::FWriteIds(const FIdIndexerBase & DeclaredIds,const IDeclarations & Decls,const FBuiltSchemas & Schemas,ESchemaFormat Format)
```

[Разбор связанной реализации](symbols-0306.md#sym-305765)

<a id="sym-305738"></a>

## PlainProps::FWriteIds::HasStableNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 23 · function

```
bool PlainProps::FWriteIds::HasStableNames() const
```

AST · строки 23–23

```
23 Возвращает !Names.IsEmpty()
```

<a id="sym-305739"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 42 · function

```
FNameId PlainProps::FWriteIds::Remap(FNameId Old) const
```

AST · строки 42–42

```
42 Возвращает Names[Old.Idx].Get()
```

<a id="sym-305740"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 43 · function

```
FMemberId PlainProps::FWriteIds::Remap(FMemberId Old) const
```

AST · строки 43–43

```
43 Возвращает { Remap(Old.Id) }
```

<a id="sym-305741"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 44 · function

```
FFlatScopeId PlainProps::FWriteIds::Remap(FFlatScopeId Old) const
```

AST · строки 44–44

```
44 Возвращает { Remap(Old.Name) }
```

<a id="sym-305742"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 45 · function

```
FNestedScopeId PlainProps::FWriteIds::Remap(FNestedScopeId Old) const
```

AST · строки 45–45

```
45 Возвращает NestedScopes[Old.Idx].Get()
```

<a id="sym-305743"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 46 · function

```
FScopeId PlainProps::FWriteIds::Remap(FScopeId Old) const
```

AST · строки 46–46

```
46 Возвращает Old.IsFlat() ? FScopeId(Remap(Old.AsFlat())) : Old ? FScopeId(Remap(Old.AsNested())) : Old
```

<a id="sym-305744"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 47 · function

```
FConcreteTypenameId PlainProps::FWriteIds::Remap(FConcreteTypenameId Old) const
```

AST · строки 47–47

```
47 Возвращает { Remap(Old.Id) }
```

<a id="sym-305745"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 48 · function

```
FParametricTypeId PlainProps::FWriteIds::Remap(FParametricTypeId Old) const
```

AST · строки 48–48

```
48 Возвращает ParametricTypes[Old.Idx].Get()
```

<a id="sym-305746"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 49 · function

```
FTypenameId PlainProps::FWriteIds::Remap(FTypenameId Old) const
```

AST · строки 49–49

```
49 Возвращает Old.IsConcrete() ? FTypenameId(Remap(Old.AsConcrete())) : FTypenameId(Remap(Old.AsParametric()))
```

<a id="sym-305747"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 50 · function

```
FType PlainProps::FWriteIds::Remap(FType Old) const
```

AST · строки 50–50

```
50 Возвращает { Remap(Old.Scope), Remap(Old.Name) }
```

<a id="sym-305748"></a>

## PlainProps::FWriteIds::RemapStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 51 · prototype

```
FStructSchemaId PlainProps::FWriteIds::RemapStruct(FStructId Old) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305766)

<a id="sym-305749"></a>

## PlainProps::FWriteIds::RemapEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 52 · function

```
FEnumSchemaId PlainProps::FWriteIds::RemapEnum(FEnumId Old) const
```

AST · строки 52–52

```
52 Возвращает Enums[Old.Idx].Get()
```

<a id="sym-305750"></a>

## PlainProps::FWriteIds::Remap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 55 · function

```
TOptionalId<T> PlainProps::FWriteIds::Remap(TOptionalId<T> Old) const
```

AST · строки 55–55

```
55 Возвращает Old ? ToOptional(Remap(Old.Get())) : Old
```

<a id="sym-305751"></a>

## PlainProps::GetUsedNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 58 · function

```
TConstArrayView<FNameId> PlainProps::GetUsedNames(const FBuiltStructSchema & Used)
```

AST · строки 58–62

```
60 Операция — static_assert(sizeof(FMemberId) == sizeof(FNameId));
61 Возвращает reinterpret_cast<const TArray<FNameId>&>(Used.MemberNames)
```

<a id="sym-305752"></a>

## PlainProps::GetUsedNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 64 · function

```
TConstArrayView<FNameId> PlainProps::GetUsedNames(const FBuiltEnumSchema & Used)
```

AST · строки 64–67

```
66 Возвращает Used.Names
```

<a id="sym-305753"></a>

## PlainProps::FUsedIds::FUsedIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 80 · function

```
PlainProps::FUsedIds::FUsedIds(const FIdIndexerBase & InIds)
```

AST · строки 80–89

```
81 Инициализирует — : Ids(InIds) , Names(false, Ids.NumNames()) , NestedScopes(false, Ids.GetNestedScopes().Num()) , ParametricTypes(false, Ids.GetParametricTypes().Num())
86 Вызывает KeptNames.Reserve(16 * (Ids.NumEnums() + Ids.NumStructs()))
87 Вызывает KeptNestedScopes.Reserve(Ids.GetNestedScopes().Num())
88 Вызывает KeptParametricTypes.Reserve(Ids.GetParametricTypes().Num())
```

<a id="sym-305754"></a>

## PlainProps::FUsedIds::DetectUsage

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 92 · function

```
void PlainProps::FUsedIds::DetectUsage(const TArray<PartialSchemaType> & Schemas)
```

AST · строки 92–103

```
94 Перебор — for (const PartialSchemaType& Schema : Schemas)
96   Вызывает MarkUsed(Schema.Type)
98   Перебор — for (FNameId Name : GetUsedNames(Schema))
100     Вызывает MarkUsed(Name)
```

<a id="sym-305755"></a>

## PlainProps::FUsedIds::MarkUsed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 105 · function

```
void PlainProps::FUsedIds::MarkUsed(FNameId Name)
```

AST · строки 105–113

```
107 Объявляет — FBitReference Used = Names[Name.Idx];
108 Если (!Used)
110   Записывает в Used значение true
111   Вызывает KeptNames.Add(Name)
```

<a id="sym-305756"></a>

## PlainProps::FUsedIds::MarkUsed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 115 · function

```
void PlainProps::FUsedIds::MarkUsed(FOptionalConcreteTypenameId Name)
```

AST · строки 115–121

```
117 Если (Name)
119   Вызывает MarkUsed(Name.Get().Id)
```

<a id="sym-305757"></a>

## PlainProps::FUsedIds::MarkUsed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 123 · function

```
void PlainProps::FUsedIds::MarkUsed(FType Type)
```

AST · строки 123–127

```
125 Вызывает MarkUsed(Type.Scope)
126 Вызывает MarkUsed(Type.Name)
```

<a id="sym-305758"></a>

## PlainProps::FUsedIds::MarkUsed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 129 · function

```
void PlainProps::FUsedIds::MarkUsed(FScopeId Scope)
```

AST · строки 129–148

```
131 Если (Scope.IsFlat())
133   Вызывает MarkUsed(Scope.AsFlat().Name)
135 Иначе
135   Если (Scope)
137     Объявляет — FBitReference Used = NestedScopes[Scope.AsNested().Idx];
138     Если (!Used)
140       Записывает в Used значение true
141       Вызывает KeptNestedScopes.Add(Scope.AsNested())
143       Объявляет — FNestedScope Nested = Ids.Resolve(Scope.AsNested());
144       Вызывает MarkUsed(Nested.Outer)
145       Вызывает MarkUsed(Nested.Inner.Name)
```

<a id="sym-305759"></a>

## PlainProps::FUsedIds::MarkUsed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 150 · function

```
void PlainProps::FUsedIds::MarkUsed(FTypenameId Typename)
```

AST · строки 150–172

```
152 Если (Typename.IsConcrete())
154   Вызывает MarkUsed(Typename.AsConcrete().Id)
156 Иначе
158   Объявляет — FBitReference Used = ParametricTypes[Typename.AsParametric().Idx];
159   Если (!Used)
161     Записывает в Used значение true
163     Объявляет — FParametricTypeView ParametricType = Ids.Resolve(Typename.AsParametric());
164     Вызывает MarkUsed(ParametricType.Name)
165     Перебор — for (FType Parameter : ParametricType.GetParameters())
167       Вызывает MarkUsed(Parameter)
169     Вызывает KeptParametricTypes.Add(Typename.AsParametric())
```

<a id="sym-305760"></a>

## PlainProps::MakeIdRemapping

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 176 · function

```
void PlainProps::MakeIdRemapping(TArray<TOptionalId<IdType>> & Out,const TArray<IdType> & Kept,int32 NumDeclared)
```

AST · строки 176–184

```
178 Объявляет — uint32 Idx = 0;
179 Вызывает Out.SetNum(NumDeclared)
180 Перебор — for (IdType Id : Kept)
182   Записывает в Out[Id.Idx] значение FromIdx<IdType>(Idx++)
```

<a id="sym-305761"></a>

## PlainProps::MakeIdRemapping

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 186 · function

```
uint32 PlainProps::MakeIdRemapping(TArray<FOptionalParametricTypeId> & Out,const TArray<FParametricTypeId> & Kept,const FParametricTypeIndexer & Declared)
```

AST · строки 186–201

```
191 Объявляет — uint32 SumParameters = 0;
192 Объявляет — uint32 Idx = 0;
193 Вызывает Out.SetNum(Declared.Num())
194 Перебор — for (FParametricTypeId Id : Kept)
196   Объявляет — uint8 NumParameters = static_cast<uint8>(Declared.At(Id.Idx).Parameters.NumParameters);
197   Записывает в Out[Id.Idx] значение FParametricTypeId(NumParameters, Idx++)
198   Обновляет SumParameters операцией += с NumParameters
200 Возвращает SumParameters
```

<a id="sym-305762"></a>

## PlainProps::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 204 · function

```
FNestedScope PlainProps::Resolve(FNestedScopeId Id,const FNestedScopeIndexer & Indexer)
```

Возвращает результат Indexer.Resolve с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Indexer.Resolve(Id)
```

<a id="sym-305763"></a>

## PlainProps::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 209 · function

```
FParametricType PlainProps::Resolve(FParametricTypeId Id,const FParametricTypeIndexer & Indexer)
```

Возвращает результат Indexer.At с аргументами Id.Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Indexer.At(Id.Idx)
```

<a id="sym-305764"></a>

## PlainProps::CopyUsed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 215 · function

```
void PlainProps::CopyUsed(TArray<ItemType> & Out,const TArray<IdType> & Kept,IndexerType && Indexer)
```

AST · строки 215–223

```
217 Объявляет — uint32 Idx = 0;
218 Вызывает Out.SetNumUninitialized(Kept.Num())
219 Перебор — for (IdType Id : Kept)
221   Записывает в Out[Idx++] значение Resolve(Id, Indexer)
```

<a id="sym-305765"></a>

## PlainProps::FWriteIds::FWriteIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 225 · function

```
PlainProps::FWriteIds::FWriteIds(const FIdIndexerBase & Ids,const IDeclarations & Decls,const FBuiltSchemas & Schemas,ESchemaFormat Format)
```

AST · строки 225–291

```
226 Инициализирует — : Declarations(Decls) , Debug(Ids)
229 Вызывает Structs.Init(NoId, Ids.NumStructs())
230 Вызывает Enums.Init(NoId, Ids.NumEnums())
233 Объявляет — uint32 NewSchemaIdx = 0;
234 Перебор — for (const FBuiltStructSchema& Struct : Schemas.Structs)
236   Записывает в Structs[Struct.Id.Idx] значение FStructSchemaId{NewSchemaIdx++}
238 Записывает в NumKeptStructSchemas значение NewSchemaIdx
239 Перебор — for (const FBuiltEnumSchema& Enum : Schemas.Enums)
241   Записывает в Enums[Enum.Id.Idx] значение FEnumSchemaId{NewSchemaIdx++}
243 Записывает в NumKeptSchemas значение NewSchemaIdx
245 Если (Format == ESchemaFormat::StableNames)
249   Объявляет — FUsedIds Used(Ids);
250   Вызывает Used.DetectUsage(Schemas.Structs)
251   Вызывает Used.DetectUsage(Schemas.Enums)
254   Вызывает MakeIdRemapping(/* out */ Names, Used.KeptNames, Ids.NumNames())
255   Записывает в KeptNames значение MoveTemp(Used.KeptNames)
258   Вызывает MakeIdRemapping(/* out */ NestedScopes, Used.KeptNestedScopes, Ids.GetNestedScopes().Num())
259   Вызывает CopyUsed(/* out */ KeptScopes, Used.KeptNestedScopes, Ids.GetNestedScopes())
262   Перебор — for (FNestedScope& KeptScope : KeptScopes)
264     Записывает в KeptScope.Inner значение Remap(KeptScope.Inner)
265     Записывает в KeptScope.Outer значение Remap(KeptScope.Outer)
269   Объявляет — uint32 SumParams = MakeIdRemapping(/*out*/ ParametricTypes, Used.KeptParametricTypes, Ids.GetParametricTypes());
270   Вызывает CopyUsed(/* out */ KeptParametrics, Used.KeptParametricTypes, Ids.GetParametricTypes())
273   Объявляет — TConstArrayView<FType> AllParameters = Ids.GetParametricTypes().GetAllParameters();
274   Вызывает KeptParameters.Reserve(SumParams)
275   Перебор — for (FParametricType& KeptType : KeptParametrics)
277     Объявляет — FParameterIndexRange OldParameters = KeptType.Parameters;
278     Записывает в KeptType.Name значение Remap(KeptType.Name)
279     Записывает в KeptType.Parameters.Idx значение KeptParameters.Num()
280     Вызывает KeptParameters.Append(AllParameters.Slice(OldParameters.Idx, OldParameters.NumParameters))
284   Перебор — for (FType& KeptParameter : KeptParameters)
286     Записывает в KeptParameter значение Remap(KeptParameter)
290 Вызывает check(HasStableNames() == (Format == ESchemaFormat::StableNames))
```

<a id="sym-305766"></a>

## PlainProps::FWriteIds::RemapStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 293 · function

```
FStructSchemaId PlainProps::FWriteIds::RemapStruct(FStructId OldId) const
```

AST · строки 293–303

```
295 Если (FOptionalStructSchemaId WriteDeclId = Structs[OldId.Idx])
297   Возвращает WriteDeclId.Get()
301 Объявляет — FDeclId OldDeclId = Declarations.Lower(FBindId(OldId));
302 Возвращает Structs[OldDeclId.Idx].Get()
```

<a id="sym-305767"></a>

## PlainProps::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 307 · function

```
TArray<FMemberType> PlainProps::GetMemberTypes(const FBuiltStructSchema & Struct)
```

AST · строки 307–316

```
309 Объявляет — TArray<FMemberType> Out;
310 Вызывает Out.Reserve(Struct.MemberSchemas.Num())
311 Перебор — for (const FMemberSchema* Schema : Struct.MemberSchemas)
313   Вызывает Out.Add(Schema->Type)
315 Возвращает Out
```

<a id="sym-305768"></a>

## PlainProps::GetInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 318 · function

```
TArray<FMemberType> PlainProps::GetInnerRangeTypes(const FBuiltStructSchema & Struct)
```

AST · строки 318–326

```
320 Объявляет — TArray<FMemberType> Out;
321 Перебор — for (const FMemberSchema* Schema : Struct.MemberSchemas)
323   Вызывает Out.Append(Schema->GetInnerRangeTypes())
325 Возвращает Out
```

<a id="sym-305769"></a>

## PlainProps::GetStaticInnerSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 328 · function

```
FOptionalSchemaId PlainProps::GetStaticInnerSchema(const FMemberSchema & Schema,const FWriteIds & NewIds)
```

AST · строки 328–344

```
330 Если (FOptionalInnerId InnerSchema = Schema.InnerSchema)
332   Объявляет — FMemberType InnermostType = Schema.GetInnermostType();
333   Вызывает check(IsStructOrEnum(InnermostType))
334   Если (InnermostType.IsLeaf())
336     Возвращает { NewIds.RemapEnum(InnerSchema.Get().AsEnum()) }
338   Иначе
338     Если (!InnermostType.AsStruct().IsDynamic)
340       Возвращает { NewIds.RemapStruct(InnerSchema.Get().AsStructBindId()) }
343 Возвращает {}
```

<a id="sym-305770"></a>

## PlainProps::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 346 · function

```
TArray<FSchemaId> PlainProps::GetInnerSchemas(const FBuiltStructSchema & Struct,const FWriteIds & NewIds,ESuper Inheritance)
```

AST · строки 346–362

```
348 Объявляет — TArray<FSchemaId> Out;
349 Если (Inheritance != ESuper::No && Inheritance != ESuper::Reused)
351   Вызывает Out.Add(NewIds.RemapStruct(FBindId(Struct.Super.Get())))
354 Перебор — for (const FMemberSchema* Schema : Struct.MemberSchemas)
356   Если (FOptionalSchemaId InnerSchema = GetStaticInnerSchema(*Schema, NewIds))
358     Вызывает Out.Add(InnerSchema.Get())
361 Возвращает Out
```

<a id="sym-305771"></a>

## PlainProps::RemapIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 365 · function

```
TArray<IdType> PlainProps::RemapIds(const FWriteIds & NewIds,const TArray<IdType> & Names)
```

AST · строки 365–373

```
367 Объявляет — TArray<IdType> Out = Names;
368 Перебор — for (IdType& Name : Out)
370   Записывает в Name значение NewIds.Remap(Name)
372 Возвращает Out
```

<a id="sym-305772"></a>

## PlainProps::GetInheritance

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 375 · function

```
ESuper PlainProps::GetInheritance(FOptionalStructId Super,TConstArrayView<const FMemberSchema * > Members)
```

AST · строки 375–394

```
377 Если (Super)
379   Если (Members.IsEmpty() || !IsSuper(Members[0]->Type))
381     Возвращает ESuper::Unused
384   Если (Super != ToOptionalStruct(Members[0]->InnerSchema))
386     Возвращает ESuper::Used
389   Вызывает check(!Members[0]->Type.AsStruct().IsDynamic)
390   Возвращает ESuper::Reused
393 Возвращает ESuper::No
```

<a id="sym-305773"></a>

## PlainProps::WriteSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 396 · function

```
void PlainProps::WriteSchema(TArray64<uint8> & Out,const FBuiltStructSchema & Struct,const FWriteIds & NewIds)
```

AST · строки 396–427

```
398 Объявляет — ESuper Inheritance = GetInheritance(Struct.Super, Struct.MemberSchemas);
399 Объявляет — TArray<FMemberType> MemberTypes = GetMemberTypes(Struct);
400 Объявляет — TArray<FMemberType> InnerRangeTypes = GetInnerRangeTypes(Struct);
401 Объявляет — TArray<FMemberId> MemberNames = NewIds.HasStableNames() ? RemapIds(NewIds, Struct.MemberNames) : Struct.MemberNames;
402 Объявляет — TArray<FSchemaId> InnerSchemas = GetInnerSchemas(Struct, NewIds, Inheritance);
404 Вызывает checkf(MemberNames.Num() + UsesSuper(Inheritance) == MemberTypes.Num(), TEXT("'%s' has %d member names and %d unnamed super but %d types"), *NewIds.Debug.Print(Struct.Type), MemberNames.Num(), UsesSuper(Inheritance), MemberTypes.Num())
409 Объявляет — alignas(FStructSchema) uint8 HeaderData[offsetof(FStructSchema, Footer)] = {};
410 Объявляет — FStructSchema& BinaryHeader = *reinterpret_cast<FStructSchema*>(HeaderData);
411 Записывает в BinaryHeader.Type значение NewIds.HasStableNames() ? NewIds.Remap(Struct.Type) : Struct.Type
412 Записывает в BinaryHeader.Inheritance значение Inheritance
413 Записывает в BinaryHeader.IsDense значение Struct.bDense
414 Записывает в BinaryHeader.NumMembers значение IntCastChecked<uint16>(MemberTypes.Num())
415 Записывает в BinaryHeader.NumRangeTypes значение IntCastChecked<uint16>(InnerRangeTypes.Num())
416 Записывает в BinaryHeader.NumInnerSchemas значение IntCastChecked<uint16>(InnerSchemas.Num())
418 Объявляет — const int64 HeaderPos = Out.Num();
418 Операция — (void)HeaderPos
419 Вызывает check(IsAligned(HeaderPos, alignof(FStructSchema)))
420 Вызывает WriteData(Out, HeaderData, sizeof(HeaderData))
421 Вызывает WriteArray(Out, MemberTypes)
422 Вызывает WriteArray(Out, InnerRangeTypes)
423 Вызывает WriteAlignedArray(Out, MakeArrayView(MemberNames))
424 Вызывает WriteAlignedArray(Out, MakeArrayView(InnerSchemas))
425 Вызывает check(IsAligned(Out.Num(), alignof(FStructSchema)))
426 Вызывает check(Out.Num() - HeaderPos == CalculateSize(*reinterpret_cast<FStructSchema*>(&Out[HeaderPos])))
```

<a id="sym-305774"></a>

## PlainProps::IsFlatSequence

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 429 · function

```
bool PlainProps::IsFlatSequence(TConstArrayView<uint64> Constants)
```

AST · строки 429–441

```
431 Объявляет — uint64 Expected = 0;
432 Перебор — for (uint64 Constant : Constants)
434   Если (Constant != Expected)
436     Возвращает false
438   Операция — ++Expected
440 Возвращает true
```

<a id="sym-305775"></a>

## PlainProps::IsFlagSequence

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 442 · function

```
bool PlainProps::IsFlagSequence(TConstArrayView<uint64> Constants)
```

AST · строки 442–455

```
444 Вызывает check(Constants.Num() <= 64)
445 Объявляет — uint64 Expected = 1;
446 Перебор — for (uint64 Constant : Constants)
448   Если (Constant != Expected)
450     Возвращает false
452   Обновляет Expected операцией <<= с 1
454 Возвращает true
```

<a id="sym-305776"></a>

## PlainProps::WriteEnumConstantsAs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 458 · function

```
void PlainProps::WriteEnumConstantsAs(TArray64<uint8> & Out,TConstArrayView<uint64> Constants)
```

AST · строки 458–466

```
460 Объявляет — TArray<IntType, TInlineAllocator<64>> Tmp;
461 Перебор — for (uint64 Constant : Constants)
463   Вызывает Tmp.Add(IntCastChecked<IntType>(Constant))
465 Вызывает WriteArray(Out, Tmp)
```

<a id="sym-305777"></a>

## PlainProps::WriteEnumConstants

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 468 · function

```
void PlainProps::WriteEnumConstants(TArray64<uint8> & Out,ELeafWidth Width,TConstArrayView<uint64> Constants)
```

AST · строки 468–477

```
470 Выбор ветви — switch (Width)
472   Ветка ELeafWidth::B8
472     Вызывает WriteEnumConstantsAs<uint8 >(Out, Constants)
472     Выходит из ближайшего цикла или switch — break;
473   Ветка ELeafWidth::B16
473     Вызывает WriteEnumConstantsAs<uint16>(Out, Constants)
473     Выходит из ближайшего цикла или switch — break;
474   Ветка ELeafWidth::B32
474     Вызывает WriteEnumConstantsAs<uint32>(Out, Constants)
474     Выходит из ближайшего цикла или switch — break;
475   Ветка ELeafWidth::B64
475     Вызывает WriteArray(Out, Constants)
475     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305778"></a>

## PlainProps::WriteSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 479 · function

```
void PlainProps::WriteSchema(TArray64<uint8> & Out,const FBuiltEnumSchema & Enum,const FWriteIds & NewIds)
```

AST · строки 479–500

```
481 Объявляет — bool bIsSequence = Enum.Mode == EEnumMode::Flag ? IsFlagSequence(Enum.Constants) : IsFlatSequence(Enum.Constants);
482 Объявляет — TArray<FNameId> Names = NewIds.HasStableNames() ? RemapIds(NewIds, Enum.Names) : Enum.Names;
484 Объявляет — FEnumSchema BinaryHeader = { NewIds.HasStableNames() ? NewIds.Remap(Enum.Type) : Enum.Type };
485 Записывает в BinaryHeader.FlagMode значение Enum.Mode == EEnumMode::Flag
486 Записывает в BinaryHeader.ExplicitConstants значение !bIsSequence
487 Записывает в BinaryHeader.Width значение Enum.Width
488 Записывает в BinaryHeader.Num значение IntCastChecked<uint16>(Names.Num())
490 Объявляет — const int64 HeaderPos = Out.Num();
490 Операция — (void)HeaderPos
491 Вызывает check(IsAligned(HeaderPos, alignof(FEnumSchema)))
492 Вызывает WriteData(Out, &BinaryHeader, sizeof(BinaryHeader))
493 Вызывает WriteArray(Out, Names)
494 Если (BinaryHeader.ExplicitConstants)
496   Вызывает WriteEnumConstants(Out, Enum.Width, Enum.Constants)
498 Вызывает WriteAlignmentPadding<FEnumSchema>(Out)
499 Вызывает check(Out.Num() - HeaderPos == CalculateSize(*reinterpret_cast<FEnumSchema*>(&Out[HeaderPos])))
```

<a id="sym-305779"></a>

## PlainProps::AppendBinary

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 503 · function

```
void PlainProps::AppendBinary(TArray64<uint8> & Dst,const TArray<T> & Src)
```

AST · строки 503–510

```
505 Если (uint32 NumBytes = Src.Num() * sizeof(T))
507   Вызывает Dst.AddUninitialized(NumBytes)
508   Вызывает FMemory::Memcpy(Dst.GetData() + Dst.Num() - NumBytes, Src.GetData(), NumBytes)
```

<a id="sym-305780"></a>

## PlainProps::WriteSchemasImpl

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 512 · function

```
void PlainProps::WriteSchemasImpl(TArray64<uint8> & Out,const FBuiltSchemas & Schemas,const FWriteIds & NewIds)
```

AST · строки 512–552

```
516 Вызывает WriteAlignmentPadding<uint32>(Out)
517 Объявляет — const int64 HeaderPos = Out.Num();
518 Объявляет — const uint32 NumSchemas = NewIds.NumKeptSchemas;
519 Вызывает Out.AddUninitialized(sizeof(FSchemaBatch) + NumSchemas * sizeof(uint32))
521 Объявляет — TArray<uint32> SchemaOffsets;
522 Вызывает SchemaOffsets.Reserve(NumSchemas)
523 Объявляет — auto WritePartialSchemas = [&Out, &SchemaOffsets, HeaderPos, &NewIds](auto& PartialSchemas) { for (auto& PartialSchema : PartialSchemas) { SchemaOffsets.Add(IntCastChecked<uint32>(Out.Num() - HeaderPos)); WriteSchema(Out, PartialSchema, NewIds); } };
532 Вызывает WritePartialSchemas(Schemas.Structs)
533 Вызывает WritePartialSchemas(Schemas.Enums)
534 Вызывает check(SchemaOffsets.Num() == NumSchemas)
537 Объявляет — const int64 NestedScopePos = Out.Num();
538 Объявляет — FSchemaBatch Header{0};
539 Записывает в Header.NumNestedScopes значение NewIds.KeptScopes.Num()
540 Записывает в Header.NestedScopesOffset значение IntCastChecked<uint32>(NestedScopePos - HeaderPos)
541 Записывает в Header.NumParametricTypes значение NewIds.KeptParametrics.Num()
542 Записывает в Header.NumSchemas значение NewIds.NumKeptSchemas
543 Записывает в Header.NumStructSchemas значение NewIds.NumKeptStructSchemas
544 Вызывает FMemory::Memcpy(&Out[HeaderPos], &Header, sizeof(FSchemaBatch))
547 Вызывает FMemory::Memcpy(&Out[HeaderPos] + sizeof(FSchemaBatch), SchemaOffsets.GetData(), NumSchemas * sizeof(uint32))
549 Вызывает AppendBinary(Out, NewIds.KeptScopes)
550 Вызывает AppendBinary(Out, NewIds.KeptParametrics)
551 Вызывает AppendBinary(Out, NewIds.KeptParameters)
```

<a id="sym-305781"></a>

## PlainProps::WriteSchemasImpl::__anon85db92580102

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 524 · function

```
PlainProps::WriteSchemasImpl::__anon85db92580102(auto& PartialSchemas)
```

Лямбда AST · строки 524–530

```
523 Захват лямбды — [&Out, &SchemaOffsets, HeaderPos, &NewIds]
525 Перебор — for (auto& PartialSchema : PartialSchemas)
527   Вызывает SchemaOffsets.Add(IntCastChecked<uint32>(Out.Num() - HeaderPos))
528   Вызывает WriteSchema(Out, PartialSchema, NewIds)
```

<a id="sym-305782"></a>

## PlainProps::WriteSkippableSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 556 · function

```
uint64 PlainProps::WriteSkippableSlice(TArray64<uint8> & Out,TConstArrayView64<uint8> Slice)
```

AST · строки 556–570

```
558 Если (uint64 Num = IntCastChecked<uint64>(Slice.Num()))
560   Объявляет — uint32 VarIntBytes = MeasureVarUInt(Num);
561   Объявляет — int64 VarIntPos = Out.AddUninitialized(VarIntBytes + Slice.Num());
562   Вызывает WriteVarUInt(Num, &Out[VarIntPos])
563   Вызывает FMemory::Memcpy(&Out[VarIntPos + VarIntBytes], Slice.GetData(), Slice.Num())
564   Возвращает VarIntBytes + Num
567 Объявляет — constexpr uint8 ZeroVarUInt = 0;
568 Вызывает Out.Add(ZeroVarUInt)
569 Возвращает 1
```

<a id="sym-305783"></a>

## PlainProps::FBitCacheWriter::DoFlush

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 584 · function

```
void PlainProps::FBitCacheWriter::DoFlush()
```

AST · строки 584–590

```
586 Если (DestIdx >= 0)
588   Записывает в Dest[DestIdx] значение Bits
```

<a id="sym-305784"></a>

## PlainProps::FBitCacheWriter::FBitCacheWriter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 593 · function

```
PlainProps::FBitCacheWriter::FBitCacheWriter(TArray64<uint8> & Out)
```

AST · строки 593–593

```
593 Инициализирует — : Dest(Out)
593 Пустое тело функции.
```

<a id="sym-305785"></a>

## PlainProps::FBitCacheWriter::~FBitCacheWriter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 594 · function

```
PlainProps::FBitCacheWriter::~FBitCacheWriter()
```

Передаёт управление check с аргументами DestIdx == Finished. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает check(DestIdx == Finished)
```

<a id="sym-305786"></a>

## PlainProps::FBitCacheWriter::WriteBit

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 599 · function

```
void PlainProps::FBitCacheWriter::WriteBit(bool Bit)
```

AST · строки 599–617

```
601 Если (NumLeft == 0)
603   Вызывает check(DestIdx != Finished)
604   Вызывает DoFlush()
606   Записывает в DestIdx значение Dest.Num()
607   Вызывает Dest.Add(0)
609   Записывает в Bits значение Bit
610   Записывает в NumLeft значение 7
612 Иначе
614   Обновляет Bits операцией |= с uint8(Bit) << (8 - NumLeft)
615   Операция — --NumLeft
```

<a id="sym-305787"></a>

## PlainProps::FBitCacheWriter::Flush

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 619 · function

```
void PlainProps::FBitCacheWriter::Flush()
```

AST · строки 619–624

```
621 Вызывает DoFlush()
622 Записывает в NumLeft значение 0
623 Записывает в DestIdx значение Finished
```

<a id="sym-305788"></a>

## PlainProps::FMemberWriter::FMemberWriter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 632 · function

```
PlainProps::FMemberWriter::FMemberWriter(TArray64<uint8> & Out,const FBuiltSchemas & InSchemas,const FWriteIds & InNewIds,const FDebugIds & InDebug)
```

AST · строки 632–638

```
633 Инициализирует — : Bytes(Out) , Bits(Out) , Schemas(InSchemas) , NewIds(InNewIds) , Debug(InDebug)
638 Пустое тело функции.
```

<a id="sym-305789"></a>

## PlainProps::FMemberWriter::WriteMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 640 · function

```
FStructSchemaId PlainProps::FMemberWriter::WriteMembers(FStructId BuiltId,const FBuiltStruct & Struct)
```

AST · строки 640–689

```
642 Объявляет — FStructSchemaId WriteId = NewIds.RemapStruct(FBindId(BuiltId));
643 Объявляет — const FBuiltStructSchema& Schema = Schemas.Structs[WriteId.Idx];
644 Объявляет — const TArray<FMemberId>& Order = Schema.MemberNames;
645 Объявляет — const int32 NumSuper = Schema.MemberSchemas.Num() - Schema.MemberNames.Num();
646 Вызывает check(NumSuper == 0 || NumSuper == 1 && IsSuper(Schema.MemberSchemas[0]->Type))
647 Вызывает check(Struct.NumMembers <= Schema.MemberSchemas.Num())
649 Объявляет — int32 Idx = 0;
650 Если (Schema.bDense)
652   Перебор — for (const FBuiltMember& Member : MakeArrayView(Struct.Members, Struct.NumMembers))
654     Вызывает checkf(Member.Name == NoId || Order[Idx - NumSuper] == Member.Name.Get(), TEXT("Member '%s' in '%s' %s %s"), *Debug.Print(Member.Name), *Debug.Print(Schema.Type), Order.Contains(Member.Name) ? TEXT("appeared before missing member") : TEXT("is undeclared"), Order.Contains(Member.Name) ? *Debug.Print(Order[Idx]) : TEXT(""))
659     Вызывает WriteMember(Schema.MemberSchemas[Idx]->GetInnermostType(), Member.Schema, Member.Value)
660     Операция — ++Idx
663 Иначе
665   Перебор — for (const FBuiltMember& Member : MakeArrayView(Struct.Members, Struct.NumMembers))
667     Цикл — for (bool bSkip = true; bSkip; ++Idx)
669       Вызывает checkf(Idx - NumSuper < Order.Num(), TEXT("Member '%s' in '%s' %s"), *Debug.Print(Member.Name), *Debug.Print(Schema.Type), Order.Contains(Member.Name) ? TEXT("appeared in non-declared order") : TEXT("is undeclared"))
672       Записывает в bSkip значение Member.Name && (Idx < NumSuper || Order[Idx - NumSuper] != Member.Name.Get())
673       Вызывает Bits.WriteBit(bSkip)
676     Вызывает WriteMember(Schema.MemberSchemas[Idx - 1]->GetInnermostType(), Member.Schema, Member.Value)
680   Цикл — for (int32 Num = Schema.MemberSchemas.Num(); Idx < Num; ++Idx)
682     Вызывает Bits.WriteBit(true)
686 Вызывает Bits.Flush()
688 Возвращает WriteId
```

<a id="sym-305790"></a>

## PlainProps::FMemberWriter::WriteMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 701 · function

```
void PlainProps::FMemberWriter::WriteMember(FMemberType InnermostType,const FMemberSchema & Schema,const FBuiltValue & Value)
```

AST · строки 701–715

```
703 Если (InnermostType.IsStruct() && InnermostType.AsStruct().IsDynamic)
705   Объявляет — FSchemaId WriteId = NewIds.RemapStruct(FBindId(Schema.InnerSchema.Get().AsStruct()));
706   Вызывает Bytes.Append(reinterpret_cast<uint8*>(&WriteId.Idx), sizeof(WriteId.Idx))
709 Выбор ветви — switch (Schema.Type.GetKind())
711   Ветка EMemberKind::Leaf
711     Вызывает WriteLeaf(Schema.Type.AsLeaf(), Value.Leaf)
711     Выходит из ближайшего цикла или switch — break;
712   Ветка EMemberKind::Range
712     Вызывает WriteRange(Schema.Type.AsRange().MaxSize, Schema.GetInnerRangeTypes(), Schema.InnerSchema, Value.Range)
712     Выходит из ближайшего цикла или switch — break;
713   Ветка EMemberKind::Struct
713     Вызывает WriteStruct(Schema.Type.AsStruct(), Schema.InnerSchema.Get().AsStruct(), *Value.Struct)
713     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305791"></a>

## PlainProps::FMemberWriter::WriteLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 717 · function

```
void PlainProps::FMemberWriter::WriteLeaf(FLeafType Leaf,uint64 LeafValue)
```

AST · строки 717–728

```
719 Если (Leaf.Type == ELeafType::Bool)
721   Вызывает check(LeafValue <= 1)
722   Вызывает Bits.WriteBit(!!LeafValue)
724 Иначе
726   Вызывает WriteUnsigned(LeafValue, SizeOf(Leaf.Width))
```

<a id="sym-305792"></a>

## PlainProps::FMemberWriter::WriteStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 730 · function

```
void PlainProps::FMemberWriter::WriteStruct(FStructType StructType,FStructId Id,const FBuiltStruct & Struct)
```

AST · строки 730–736

```
732 Вызывает Tmp.Reserve(1024)
733 Вызывает FMemberWriter(Tmp, Schemas, NewIds, Debug).WriteMembers(Id, Struct)
734 Вызывает WriteSkippableSlice(Bytes, Tmp)
735 Вызывает Tmp.Reset()
```

<a id="sym-305793"></a>

## PlainProps::FMemberWriter::WriteRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 738 · function

```
void PlainProps::FMemberWriter::WriteRange(ESizeType NumType,TConstArrayView<FMemberType> Types,FOptionalInnerId InnermostSchema,const FBuiltRange * Range)
```

AST · строки 738–765

```
740 Вызывает check(Types.Num() > 0)
741 Вызывает check((Types.Num() > 1) == (Types[0].GetKind() == EMemberKind::Range))
742 Вызывает check(!Range || Range->Num > 0 && Range->Num <= Max(NumType))
745 Объявляет — uint64 Num = Range ? Range->Num : 0;
746 Если (NumType == ESizeType::Uni)
748   Вызывает Bits.WriteBit(Num == 1)
750 Иначе
752   Вызывает WriteUnsigned(Num, SizeOf(NumType))
756 Если (Range)
758   Выбор ветви — switch (Types[0].GetKind())
760     Ветка EMemberKind::Leaf
760       Вызывает WriteLeaves(Types[0].AsLeaf(), *Range)
760       Выходит из ближайшего цикла или switch — break;
761     Ветка EMemberKind::Range
761       Вызывает WriteRanges(Types[0].AsRange().MaxSize, Types.RightChop(1), InnermostSchema, Range->AsRanges())
761       Выходит из ближайшего цикла или switch — break;
762     Ветка EMemberKind::Struct
762       Вызывает WriteStructs(Types[0].AsStruct(), InnermostSchema.Get().AsStruct(), Range->AsStructs())
762       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-305794"></a>

## PlainProps::FMemberWriter::WriteLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 767 · function

```
void PlainProps::FMemberWriter::WriteLeaves(FLeafType Leaf,const FBuiltRange & Range)
```

AST · строки 767–783

```
769 Если (Leaf.Type == ELeafType::Bool)
771   Объявляет — FBitCacheWriter BitArray(/* Out */ Bytes);
772   Перебор — for (uint8 Bool : TConstArrayView64<uint8>(Range.Data, Range.Num))
774     Вызывает check(Bool <= 1)
775     Вызывает BitArray.WriteBit(!!Bool)
777   Вызывает BitArray.Flush()
779 Иначе
781   Вызывает WriteData(Bytes, Range.Data, GetLeafRangeSize(Range.Num, Leaf))
```

<a id="sym-305795"></a>

## PlainProps::FMemberWriter::WriteSkippableItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 786 · function

```
void PlainProps::FMemberWriter::WriteSkippableItems(TConstArrayView64<ItemType> Items,WriteFn WriteItem)
```

AST · строки 786–798

```
788 Вызывает Tmp.Reserve(1024)
789 Объявляет — FMemberWriter NestedWriter(Tmp, Schemas, NewIds, Debug);
790 Перебор — for (const ItemType& Item : Items)
792   Вызывает WriteItem(NestedWriter, Item)
794 Вызывает NestedWriter.Bits.Flush()
796 Вызывает WriteSkippableSlice(/* out */ Bytes, Tmp)
797 Вызывает Tmp.Reset()
```

<a id="sym-305796"></a>

## PlainProps::FMemberWriter::WriteStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 800 · function

```
void PlainProps::FMemberWriter::WriteStructs(FStructType StructType,FStructId BuiltId,TConstArrayView64<const FBuiltStruct * > Structs)
```

AST · строки 800–805

```
802 Объявляет — FStructSchemaId WriteId = NewIds.RemapStruct(BuiltId);
803 Вызывает Bytes.Append(reinterpret_cast<uint8*>(&WriteId.Idx), StructType.IsDynamic * sizeof(WriteId.Idx))
804 Вызывает WriteSkippableItems(Structs, [=](FMemberWriter& Out, const FBuiltStruct* Struct) { Out.WriteStruct(StructType, BuiltId, *Struct); })
```

<a id="sym-305797"></a>

## PlainProps::FMemberWriter::WriteStructs::__anon85db92580202

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 804 · function

```
PlainProps::FMemberWriter::WriteStructs::__anon85db92580202(FMemberWriter& Out, const FBuiltStruct* Struct)
```

Лямбда AST · строки 804–804

```
804 Захват лямбды — [=]
804 Вызывает Out.WriteStruct(StructType, BuiltId, *Struct)
```

<a id="sym-305798"></a>

## PlainProps::FMemberWriter::WriteRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 807 · function

```
void PlainProps::FMemberWriter::WriteRanges(ESizeType NumType,TConstArrayView<FMemberType> Types,FOptionalInnerId InnermostSchema,TConstArrayView64<const FBuiltRange * > Ranges)
```

AST · строки 807–810

```
809 Вызывает WriteSkippableItems(Ranges, [=](FMemberWriter& Out, const FBuiltRange* Range) { Out.WriteRange(NumType, Types, InnermostSchema, Range); })
```

<a id="sym-305799"></a>

## PlainProps::FMemberWriter::WriteRanges::__anon85db92580302

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 809 · function

```
PlainProps::FMemberWriter::WriteRanges::__anon85db92580302(FMemberWriter& Out, const FBuiltRange* Range)
```

Лямбда AST · строки 809–809

```
809 Захват лямбды — [=]
809 Вызывает Out.WriteRange(NumType, Types, InnermostSchema, Range)
```

<a id="sym-305800"></a>

## PlainProps::FMemberWriter::WriteUnsigned

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 812 · function

```
void PlainProps::FMemberWriter::WriteUnsigned(uint64 Value,SIZE_T SizeOf)
```

AST · строки 812–816

```
814 Вызывает check(SizeOf == 8 || (Value >> (SizeOf*8)) == 0)
815 Вызывает Bytes.Append(reinterpret_cast<uint8*>(&Value), SizeOf)
```

<a id="sym-305801"></a>

## PlainProps::FWriter::FWriter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 821 · function

```
PlainProps::FWriter::FWriter(const FIdIndexerBase & AllIds,const IDeclarations & Declarations,const FBuiltSchemas & InSchemas,ESchemaFormat Format)
```

AST · строки 821–825

```
822 Инициализирует — : Schemas(InSchemas) , Debug(AllIds) , NewIds(new FWriteIds(AllIds, Declarations, InSchemas, Format))
825 Пустое тело функции.
```

<a id="sym-305802"></a>

## PlainProps::FWriter::~FWriter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 827 · function

```
PlainProps::FWriter::~FWriter()
```

AST · строки 827–828

```
828 Пустое тело функции.
```

<a id="sym-305803"></a>

## PlainProps::FWriter::GetUsedNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 830 · function

```
TConstArrayView<FNameId> PlainProps::FWriter::GetUsedNames() const
```

AST · строки 830–833

```
832 Возвращает NewIds->KeptNames
```

<a id="sym-305804"></a>

## PlainProps::FWriter::GetWriteId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 835 · function

```
FOptionalStructSchemaId PlainProps::FWriter::GetWriteId(FStructId BuiltId) const
```

AST · строки 835–838

```
837 Возвращает static_cast<FOptionalStructSchemaId>(NewIds->Structs[BuiltId.Idx])
```

<a id="sym-305805"></a>

## PlainProps::FWriter::WriteSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 840 · function

```
void PlainProps::FWriter::WriteSchemas(TArray64<uint8> & Out) const
```

Передаёт управление WriteSchemasImpl с аргументами Out, Schemas, *NewIds. Сам вызов записан как отдельная инструкция.

AST · строки 840–843

```
842 Вызывает WriteSchemasImpl(Out, Schemas, *NewIds)
```

<a id="sym-305806"></a>

## PlainProps::FWriter::WriteMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsWrite.cpp, строка 845 · function

```
FStructSchemaId PlainProps::FWriter::WriteMembers(TArray64<uint8> & Out,FStructId BuiltId,const FBuiltStruct & Struct) const
```

AST · строки 845–848

```
847 Возвращает FMemberWriter(Out, Schemas, *NewIds, Debug).WriteMembers(BuiltId, Struct)
```

<a id="sym-305807"></a>

## PlainProps::ToLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 38 · function

```
ELeafBindType PlainProps::ToLeafBindType(ELeafType Type)
```

AST · строки 38–41

```
40 Возвращает static_cast<ELeafBindType>(static_cast<uint8>(Type))
```

<a id="sym-305808"></a>

## PlainProps::ToLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 43 · function

```
ELeafType PlainProps::ToLeafType(ELeafBindType Type)
```

AST · строки 43–46

```
45 Возвращает Type == ELeafBindType::BitfieldBool ? ELeafType::Bool : static_cast<ELeafType>(static_cast<uint8>(Type))
```

<a id="sym-305809"></a>

## PlainProps::FLeafBindType::FLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 65 · function

```
PlainProps::FLeafBindType::FLeafBindType(ELeafBindType BasicType,ELeafWidth Width)
```

AST · строки 65–65

```
65 Инициализирует — : Basic({EMemberKind::Leaf, BasicType, Width})
65 Пустое тело функции.
```

<a id="sym-305810"></a>

## PlainProps::FLeafBindType::FLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 66 · function

```
PlainProps::FLeafBindType::FLeafBindType(FUnpackedLeafType In)
```

AST · строки 66–66

```
66 Инициализирует — : Basic({EMemberKind::Leaf, ToLeafBindType(In.Type), In.Width})
66 Пустое тело функции.
```

<a id="sym-305811"></a>

## PlainProps::FLeafBindType::FLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 67 · function

```
PlainProps::FLeafBindType::FLeafBindType(FLeafType In)
```

AST · строки 67–67

```
67 Инициализирует — : FLeafBindType(FUnpackedLeafType(In))
67 Пустое тело функции.
```

<a id="sym-305812"></a>

## PlainProps::FLeafBindType::FLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 68 · function

```
PlainProps::FLeafBindType::FLeafBindType(FBitfieldBoolBindType In)
```

AST · строки 68–68

```
68 Инициализирует — : Bitfield({EMemberKind::Leaf, ELeafBindType::BitfieldBool, In.Idx})
68 Пустое тело функции.
```

<a id="sym-305813"></a>

## PlainProps::FLeafBindType::FLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 69 · function

```
PlainProps::FLeafBindType::FLeafBindType(uint8 BitfieldIdx)
```

AST · строки 69–69

```
69 Инициализирует — : Bitfield({EMemberKind::Leaf, ELeafBindType::BitfieldBool, BitfieldIdx})
69 Пустое тело функции.
```

<a id="sym-305814"></a>

## PlainProps::ToLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 81 · function

```
FLeafType PlainProps::ToLeafType(FLeafBindType Leaf)
```

AST · строки 81–89

```
83 Если (Leaf.Bind.Type == ELeafBindType::BitfieldBool)
85   Возвращает { EMemberKind::Leaf, ELeafWidth::B8, ELeafType::Bool }
88 Возвращает { EMemberKind::Leaf, Leaf.Basic.Width, ToLeafType(Leaf.Bind.Type) }
```

<a id="sym-305815"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 97 · function

```
PlainProps::FMemberBindType::FMemberBindType(FLeafType In)
```

AST · строки 97–97

```
97 Инициализирует — : Leaf(In)
97 Пустое тело функции.
```

<a id="sym-305816"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 98 · function

```
PlainProps::FMemberBindType::FMemberBindType(FUnpackedLeafType In)
```

AST · строки 98–98

```
98 Инициализирует — : Leaf(In)
98 Пустое тело функции.
```

<a id="sym-305817"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 99 · function

```
PlainProps::FMemberBindType::FMemberBindType(FLeafBindType In)
```

AST · строки 99–99

```
99 Инициализирует — : Leaf(In)
99 Пустое тело функции.
```

<a id="sym-305818"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 100 · function

```
PlainProps::FMemberBindType::FMemberBindType(FBitfieldBoolBindType In)
```

AST · строки 100–100

```
100 Инициализирует — : Leaf(In)
100 Пустое тело функции.
```

<a id="sym-305819"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 101 · function

```
PlainProps::FMemberBindType::FMemberBindType(FRangeType In)
```

AST · строки 101–101

```
101 Инициализирует — : Range(In)
101 Пустое тело функции.
```

<a id="sym-305820"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 102 · function

```
PlainProps::FMemberBindType::FMemberBindType(ESizeType MaxSize)
```

AST · строки 102–102

```
102 Инициализирует — : Range({EMemberKind::Range, MaxSize})
102 Пустое тело функции.
```

<a id="sym-305821"></a>

## PlainProps::FMemberBindType::FMemberBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 103 · function

```
PlainProps::FMemberBindType::FMemberBindType(FStructType In)
```

AST · строки 103–103

```
103 Инициализирует — : Struct(In)
103 Пустое тело функции.
```

<a id="sym-305822"></a>

## PlainProps::FMemberBindType::IsLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 105 · function

```
bool PlainProps::FMemberBindType::IsLeaf() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда EMemberKind::Leaf.

AST · строки 105–105

```
105 Возвращает Kind == EMemberKind::Leaf
```

<a id="sym-305823"></a>

## PlainProps::FMemberBindType::IsRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 106 · function

```
bool PlainProps::FMemberBindType::IsRange() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда EMemberKind::Range.

AST · строки 106–106

```
106 Возвращает Kind == EMemberKind::Range
```

<a id="sym-305824"></a>

## PlainProps::FMemberBindType::IsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 107 · function

```
bool PlainProps::FMemberBindType::IsStruct() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда EMemberKind::Struct.

AST · строки 107–107

```
107 Возвращает Kind == EMemberKind::Struct
```

<a id="sym-305825"></a>

## PlainProps::FMemberBindType::GetKind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 108 · function

```
EMemberKind PlainProps::FMemberBindType::GetKind() const
```

AST · строки 108–108

```
108 Возвращает Kind
```

<a id="sym-305826"></a>

## PlainProps::FMemberBindType::AsLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 110 · function

```
FLeafBindType PlainProps::FMemberBindType::AsLeaf() const
```

AST · строки 110–110

```
110 Вызывает checkSlow(IsLeaf())
110 Возвращает Leaf
```

<a id="sym-305827"></a>

## PlainProps::FMemberBindType::AsRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 111 · function

```
FRangeBindType PlainProps::FMemberBindType::AsRange() const
```

AST · строки 111–111

```
111 Вызывает checkSlow(IsRange())
111 Возвращает Range
```

<a id="sym-305828"></a>

## PlainProps::FMemberBindType::AsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 112 · function

```
FStructBindType PlainProps::FMemberBindType::AsStruct() const
```

AST · строки 112–112

```
112 Вызывает checkSlow(IsStruct())
112 Возвращает Struct
```

<a id="sym-305829"></a>

## PlainProps::FMemberBindType::AsByte

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 113 · function

```
uint8 PlainProps::FMemberBindType::AsByte() const
```

AST · строки 113–113

```
113 Возвращает BitCast<uint8>(*this)
```

<a id="sym-305830"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 115 · function

```
bool PlainProps::operator ==(FMemberBindType A,FMemberBindType B)
```

AST · строки 115–115

```
115 Возвращает A.AsByte() == B.AsByte()
```

<a id="sym-305831"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 116 · function

```
uint32 PlainProps::GetTypeHash(FMemberBindType In)
```

Возвращает результат In.AsByte без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает In.AsByte()
```

<a id="sym-305832"></a>

## PlainProps::FSchemaBinding::GetInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 137 · function

```
const FMemberBindType * PlainProps::FSchemaBinding::GetInnerRangeTypes() const
```

AST · строки 137–137

```
137 Возвращает Members + NumMembers
```

<a id="sym-305833"></a>

## PlainProps::FSchemaBinding::GetOffsets

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 138 · function

```
const uint32 * PlainProps::FSchemaBinding::GetOffsets() const
```

AST · строки 138–138

```
138 Возвращает AlignPtr<uint32>(GetInnerRangeTypes() + NumInnerRanges)
```

<a id="sym-305834"></a>

## PlainProps::FSchemaBinding::GetInnerIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 139 · function

```
const FInnerId * PlainProps::FSchemaBinding::GetInnerIds() const
```

AST · строки 139–139

```
139 Возвращает AlignPtr<FInnerId>(GetOffsets() + NumMembers)
```

<a id="sym-305835"></a>

## PlainProps::FSchemaBinding::GetRangeBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 140 · function

```
const FRangeBinding * PlainProps::FSchemaBinding::GetRangeBindings() const
```

AST · строки 140–140

```
140 Возвращает AlignPtr<FRangeBinding>(GetInnerIds() + NumInnerIds)
```

<a id="sym-305836"></a>

## PlainProps::FSchemaBinding::CalculateSize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 141 · prototype

```
uint32 PlainProps::FSchemaBinding::CalculateSize() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304286)

<a id="sym-305837"></a>

## PlainProps::FSchemaBinding::HasSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 142 · function

```
bool PlainProps::FSchemaBinding::HasSuper() const
```

AST · строки 142–142

```
142 Возвращает NumInnerIds > 0 && Members[0].IsStruct() && Members[0].AsStruct().IsSuper
```

<a id="sym-305838"></a>

## PlainProps::FUnpackedLeafBindType::FUnpackedLeafBindType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 156 · function

```
PlainProps::FUnpackedLeafBindType::FUnpackedLeafBindType(FLeafBindType In)
```

AST · строки 156–167

```
157 Инициализирует — : Type(In.Bind.Type)
159 Если (Type != ELeafBindType::BitfieldBool)
161   Записывает в Width значение In.Basic.Width
163 Иначе
165   Записывает в BitfieldIdx значение In.Bitfield.Idx
```

<a id="sym-305839"></a>

## PlainProps::FUnpackedLeafBindType::Pack

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 169 · function

```
FMemberBindType PlainProps::FUnpackedLeafBindType::Pack() const
```

AST · строки 169–172

```
171 Возвращает FMemberBindType(Type == ELeafBindType::BitfieldBool ? FLeafBindType(BitfieldIdx) : FLeafBindType(Type, Width))
```

<a id="sym-305840"></a>

## PlainProps::ToUnpackedLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 175 · function

```
FUnpackedLeafType PlainProps::ToUnpackedLeafType(FUnpackedLeafBindType Leaf)
```

AST · строки 175–183

```
177 Если (Leaf.Type == ELeafBindType::BitfieldBool)
179   Возвращает { ELeafType::Bool, ELeafWidth::B8 }
182 Возвращает { ToLeafType(Leaf.Type), Leaf.Width }
```

<a id="sym-305841"></a>

## PlainProps::UnpackNonBitfield

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 186 · function

```
FUnpackedLeafType PlainProps::UnpackNonBitfield(FLeafBindType Packed)
```

AST · строки 186–190

```
188 Объявляет — FUnpackedLeafBindType Unpacked(Packed);
189 Возвращает { ToLeafType(Unpacked.Type), Unpacked.Width }
```

<a id="sym-305842"></a>

## PlainProps::GetInnerRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 215 · prototype

```
FRangeMemberBinding PlainProps::GetInnerRange(FRangeMemberBinding In)
```

[Разбор связанной реализации](symbols-0305.md#sym-304303)

<a id="sym-305843"></a>

## PlainProps::FBothStructId::IsLowered

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 224 · function

```
bool PlainProps::FBothStructId::IsLowered() const
```

Результат определяет оператор != для левого операнда BindId и правого операнда DeclId.

AST · строки 224–224

```
224 Возвращает BindId != DeclId
```

<a id="sym-305844"></a>

## PlainProps::FDualStructId::FDualStructId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 230 · function

```
PlainProps::FDualStructId::FDualStructId(FStructId In)
```

AST · строки 230–230

```
230 Инициализирует — : FStructId(In)
230 Пустое тело функции.
```

<a id="sym-305845"></a>

## PlainProps::FDualStructId::operator FBindId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 232 · function

```
PlainProps::FDualStructId::operator FBindId() const
```

Границы Ctags · строки 232–232

```
232 Возвращает {Idx}
```

<a id="sym-305846"></a>

## PlainProps::FDualStructId::operator FDeclId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 233 · function

```
PlainProps::FDualStructId::operator FDeclId() const
```

Границы Ctags · строки 233–233

```
233 Возвращает {Idx}
```

<a id="sym-305847"></a>

## PlainProps::ICustomBinding::~ICustomBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 256 · function

```
PlainProps::ICustomBinding::~ICustomBinding()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-305848"></a>

## PlainProps::ICustomBinding::SaveCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 257 · prototype

```
void PlainProps::ICustomBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305849"></a>

## PlainProps::ICustomBinding::LoadCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 258 · prototype

```
void PlainProps::ICustomBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305850"></a>

## PlainProps::ICustomBinding::DiffCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 259 · prototype

```
bool PlainProps::ICustomBinding::DiffCustom(const void * StructA,const void * StructB,const FBindContext & Ctx) const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305851"></a>

## PlainProps::ICustomBinding::PlanCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 262 · function

```
void PlainProps::ICustomBinding::PlanCustom(FMemcpyLoadPlan & Out) const
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-305852"></a>

## PlainProps::ICustomBinding::DiffCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 265 · prototype

```
bool PlainProps::ICustomBinding::DiffCustom(const void * StructA,const void * StructB,FDiffContext & Ctx) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304287)

Комментарий исходника

```
Overload to track the first or all diffing members, see FDiffTree
```

<a id="sym-305853"></a>

## PlainProps::FCustomBindingMap::UE_NONCOPYABLE

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 284 · prototype

```
PlainProps::FCustomBindingMap::UE_NONCOPYABLE(FCustomBindingMap)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-305854"></a>

## PlainProps::FCustomBindingMap::FCustomBindingMap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 285 · prototype

```
PlainProps::FCustomBindingMap::FCustomBindingMap(FDebugIds Dbg)
```

[Разбор связанной реализации](symbols-0305.md#sym-304312)

<a id="sym-305855"></a>

## PlainProps::FCustomBindingMap::~FCustomBindingMap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 286 · prototype

```
PlainProps::FCustomBindingMap::~FCustomBindingMap()
```

[Разбор связанной реализации](symbols-0305.md#sym-304313)

<a id="sym-305856"></a>

## PlainProps::FCustomBindingMap::Bind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 288 · prototype

```
void PlainProps::FCustomBindingMap::Bind(FBindId Id,ICustomBinding & Binding,FStructDeclarationPtr && Declaration,FInnersHandle LoweredInners)
```

[Разбор связанной реализации](symbols-0305.md#sym-304314)

<a id="sym-305857"></a>

## PlainProps::FCustomBindingMap::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 289 · prototype

```
FCustomBindingHandle PlainProps::FCustomBindingMap::Find(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304315)

<a id="sym-305858"></a>

## PlainProps::FCustomBindingMap::Drop

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 290 · prototype

```
void PlainProps::FCustomBindingMap::Drop(FBindId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304316)

<a id="sym-305859"></a>

## PlainProps::FCustomBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 304 · prototype

```
void PlainProps::FCustomBindings::BindStruct(FBindId Id,ICustomBinding & Binding,FStructDeclarationPtr && Declaration,TConstArrayView<FInnerStruct> LoweredInners)
```

[Разбор связанной реализации](symbols-0305.md#sym-304324)

Комментарий исходника

```
@param Binding must outlive this or call DropStruct()
```

<a id="sym-305860"></a>

## PlainProps::FCustomBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 305 · prototype

```
void PlainProps::FCustomBindings::BindStruct(FBindId Id,ICustomBinding & Binding,const FStructSpec & DeclSpec,TConstArrayView<FInnerStruct> LoweredInners)
```

[Разбор связанной реализации](symbols-0305.md#sym-304325)

<a id="sym-305861"></a>

## PlainProps::FCustomBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 306 · prototype

```
const ICustomBinding * PlainProps::FCustomBindings::FindStruct(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304326)

<a id="sym-305862"></a>

## PlainProps::FCustomBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 307 · prototype

```
const ICustomBinding * PlainProps::FCustomBindings::FindStruct(FBindId Id,TConstArrayView<FInnerStruct> & OutLoweredInners) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304327)

<a id="sym-305863"></a>

## PlainProps::FCustomBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 308 · prototype

```
const ICustomBinding * PlainProps::FCustomBindings::FindStruct(FBindId Id,const FStructDeclaration * & OutDeclaration) const
```

Реализация для этой записи пока не установлена.

<a id="sym-305864"></a>

## PlainProps::FCustomBindings::FindStructToSave

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 309 · prototype

```
ICustomBinding * PlainProps::FCustomBindings::FindStructToSave(FBindId Id,const FStructDeclaration * & OutDeclaration) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304328)

<a id="sym-305865"></a>

## PlainProps::FCustomBindings::FindDeclaration

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 310 · prototype

```
const FStructDeclaration * PlainProps::FCustomBindings::FindDeclaration(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304329)

<a id="sym-305866"></a>

## PlainProps::FCustomBindings::DropStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 311 · prototype

```
void PlainProps::FCustomBindings::DropStruct(FBindId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304330)

<a id="sym-305867"></a>

## PlainProps::FCustomBindings::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 313 · prototype

```
FCustomBindingHandle PlainProps::FCustomBindings::Find(FBindId Id) const
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305868"></a>

## PlainProps::FCustomBindings::FCustomBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 315 · prototype

```
PlainProps::FCustomBindings::FCustomBindings(TArray<FInnerStruct> & Inners,FDebugIds Dbg)
```

[Разбор связанной реализации](symbols-0305.md#sym-304321)

<a id="sym-305869"></a>

## PlainProps::FCustomBindings::FCustomBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 316 · prototype

```
PlainProps::FCustomBindings::FCustomBindings(const FCustomBindings * Under)
```

[Разбор связанной реализации](symbols-0305.md#sym-304322)

<a id="sym-305870"></a>

## PlainProps::FCustomBindings::~FCustomBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 317 · prototype

```
PlainProps::FCustomBindings::~FCustomBindings()
```

[Разбор связанной реализации](symbols-0305.md#sym-304323)

<a id="sym-305871"></a>

## PlainProps::FCustomBindingsBottom::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 326 · prototype

```
FCustomBindingHandle PlainProps::FCustomBindingsBottom::Find(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304331)

<a id="sym-305872"></a>

## PlainProps::FCustomBindingsBottom::FCustomBindingsBottom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 328 · function

```
PlainProps::FCustomBindingsBottom::FCustomBindingsBottom(FDebugIds Dbg)
```

AST · строки 328–328

```
328 Инициализирует — : FCustomBindings(/* unconstructed */ AllInners, Dbg)
328 Пустое тело функции.
```

<a id="sym-305873"></a>

## PlainProps::FCustomBindingsOverlay::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 334 · prototype

```
FCustomBindingHandle PlainProps::FCustomBindingsOverlay::Find(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304332)

<a id="sym-305874"></a>

## PlainProps::FCustomBindingsOverlay::FCustomBindingsOverlay

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 336 · function

```
PlainProps::FCustomBindingsOverlay::FCustomBindingsOverlay(const FCustomBindings & Under)
```

AST · строки 336–336

```
336 Инициализирует — : FCustomBindings(&Under), Underlay(Under)
336 Пустое тело функции.
```

<a id="sym-305875"></a>

## PlainProps::FConstructionRequest::FConstructionRequest

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 350 · function

```
PlainProps::FConstructionRequest::FConstructionRequest(void * InRange,uint64 InNum)
```

AST · строки 350–350

```
350 Инициализирует — : Range(InRange), Num(InNum)
350 Пустое тело функции.
```

<a id="sym-305876"></a>

## PlainProps::FConstructionRequest::GetRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 354 · function

```
T & PlainProps::FConstructionRequest::GetRange() const
```

Границы Ctags · строки 354–354

```
354 Возвращает *reinterpret_cast<T*>(Range)
```

<a id="sym-305877"></a>

## PlainProps::FConstructionRequest::NumTotal

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 355 · function

```
uint64 PlainProps::FConstructionRequest::NumTotal() const
```

AST · строки 355–355

```
355 Возвращает Num
```

<a id="sym-305878"></a>

## PlainProps::FConstructionRequest::NumMore

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 356 · function

```
uint64 PlainProps::FConstructionRequest::NumMore() const
```

AST · строки 356–356

```
356 Возвращает Num - Index
```

<a id="sym-305879"></a>

## PlainProps::FConstructionRequest::GetIndex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 357 · function

```
uint64 PlainProps::FConstructionRequest::GetIndex() const
```

AST · строки 357–357

```
357 Возвращает Index
```

<a id="sym-305880"></a>

## PlainProps::FConstructionRequest::IsFirstCall

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 358 · function

```
bool PlainProps::FConstructionRequest::IsFirstCall() const
```

Результат определяет оператор == для левого операнда Index и правого операнда 0.

AST · строки 358–358

```
358 Возвращает Index == 0
```

<a id="sym-305881"></a>

## PlainProps::FConstructionRequest::IsFinalCall

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 359 · function

```
bool PlainProps::FConstructionRequest::IsFinalCall() const
```

Результат определяет оператор == для левого операнда Index и правого операнда Num.

AST · строки 359–359

```
359 Возвращает Index == Num
```

<a id="sym-305882"></a>

## PlainProps::FConstructedItems::RequestFinalCall

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 370 · function

```
void PlainProps::FConstructedItems::RequestFinalCall()
```

Выполняет присваивание bNeedFinalize из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в bNeedFinalize значение true
```

<a id="sym-305883"></a>

## PlainProps::FConstructedItems::SetUnconstructed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 372 · function

```
void PlainProps::FConstructedItems::SetUnconstructed()
```

Выполняет присваивание bUnconstructed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в bUnconstructed значение true
```

<a id="sym-305884"></a>

## PlainProps::FConstructedItems::Set

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 376 · function

```
void PlainProps::FConstructedItems::Set(ItemType * Items,uint64 NumItems)
```

AST · строки 376–379

```
378 Вызывает Set(Items, NumItems, sizeof(ItemType))
```

<a id="sym-305885"></a>

## PlainProps::FConstructedItems::Set

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 381 · function

```
void PlainProps::FConstructedItems::Set(void * Items,uint64 NumItems,uint32 ItemSize)
```

AST · строки 381–387

```
383 Вызывает check(NumItems == 0 || Items != Data)
384 Записывает в Data значение reinterpret_cast<uint8*>(Items)
385 Записывает в Num значение NumItems
386 Записывает в Size значение ItemSize
```

<a id="sym-305886"></a>

## PlainProps::FConstructedItems::UpdateNum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 389 · function

```
void PlainProps::FConstructedItems::UpdateNum(uint64 NumItems)
```

AST · строки 389–393

```
391 Вызывает check(Data)
392 Записывает в Num значение NumItems
```

<a id="sym-305887"></a>

## PlainProps::FConstructedItems::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 396 · function

```
TArrayView<ItemType> PlainProps::FConstructedItems::Get()
```

AST · строки 396–399

```
398 Возвращает MakeArrayView(reinterpret_cast<ItemType*>(Data), Num)
```

<a id="sym-305888"></a>

## PlainProps::FConstructedItems::GetData

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 401 · function

```
uint8 * PlainProps::FConstructedItems::GetData()
```

AST · строки 401–401

```
401 Возвращает Data
```

<a id="sym-305889"></a>

## PlainProps::FConstructedItems::GetDataEnd

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 402 · function

```
uint8 * PlainProps::FConstructedItems::GetDataEnd()
```

AST · строки 402–402

```
402 Возвращает Data + NumBytes()
```

<a id="sym-305890"></a>

## PlainProps::FConstructedItems::NumBytes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 412 · function

```
uint64 PlainProps::FConstructedItems::NumBytes() const
```

AST · строки 412–412

```
412 Возвращает Num * Size
```

<a id="sym-305891"></a>

## PlainProps::FGetItemsRequest::GetRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 426 · function

```
const T & PlainProps::FGetItemsRequest::GetRange() const
```

Границы Ctags · строки 426–426

```
426 Возвращает *reinterpret_cast<const T*>(Range)
```

<a id="sym-305892"></a>

## PlainProps::FGetItemsRequest::IsFirstCall

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 428 · function

```
bool PlainProps::FGetItemsRequest::IsFirstCall() const
```

Результат определяет оператор == для левого операнда NumRead и правого операнда 0.

AST · строки 428–428

```
428 Возвращает NumRead == 0
```

<a id="sym-305893"></a>

## PlainProps::FExistingItemSlice::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 439 · function

```
PlainProps::FExistingItemSlice::operator bool() const
```

Границы Ctags · строки 439–439

```
439 Возвращает !!Num
```

<a id="sym-305894"></a>

## PlainProps::FExistingItemSlice::At

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 441 · function

```
const uint8 * PlainProps::FExistingItemSlice::At(uint64 Idx,uint32 Stride) const
```

AST · строки 441–445

```
443 Вызывает check(Idx < Num)
444 Возвращает reinterpret_cast<const uint8*>(Data) + Idx * Stride
```

<a id="sym-305895"></a>

## PlainProps::FExistingItems::SetAll

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 454 · function

```
void PlainProps::FExistingItems::SetAll(const void * Items,uint64 Num,uint32 InStride)
```

AST · строки 454–459

```
456 Записывает в NumTotal значение Num
457 Записывает в Stride значение InStride
458 Записывает в Slice значение { Items, Num }
```

<a id="sym-305896"></a>

## PlainProps::FExistingItems::SetAll

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 462 · function

```
void PlainProps::FExistingItems::SetAll(const ItemType * Items,uint64 Num)
```

AST · строки 462–465

```
464 Вызывает SetAll(Items, Num, sizeof(ItemType))
```

<a id="sym-305897"></a>

## PlainProps::IItemRangeBinding::ReadItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 477 · prototype

```
void PlainProps::IItemRangeBinding::ReadItems(FSaveRangeContext & Ctx) const
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305898"></a>

## PlainProps::IItemRangeBinding::MakeItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 478 · prototype

```
void PlainProps::IItemRangeBinding::MakeItems(FLoadRangeContext & Ctx) const
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305899"></a>

## PlainProps::IItemRangeBinding::IItemRangeBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 481 · function

```
PlainProps::IItemRangeBinding::IItemRangeBinding(FConcreteTypenameId RangeBindName)
```

AST · строки 481–481

```
481 Инициализирует — : BindName(RangeBindName)
481 Пустое тело функции.
```

<a id="sym-305900"></a>

## PlainProps::FLeafRangeAllocator::Allocate

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 494 · prototype

```
void * PlainProps::FLeafRangeAllocator::Allocate(uint64 Num,SIZE_T LeafSize)
```

[Разбор связанной реализации](symbols-0305.md#sym-304304)

<a id="sym-305901"></a>

## PlainProps::FLeafRangeAllocator::FLeafRangeAllocator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 497 · function

```
PlainProps::FLeafRangeAllocator::FLeafRangeAllocator(FScratchAllocator & InScratch,FUnpackedLeafType InExpected)
```

AST · строки 497–497

```
497 Инициализирует — : Scratch(InScratch), Expected(InExpected)
497 Пустое тело функции.
```

<a id="sym-305902"></a>

## PlainProps::FLeafRangeAllocator::AllocateRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 500 · function

```
T * PlainProps::FLeafRangeAllocator::AllocateRange(SizeType Num)
```

AST · строки 500–504

```
502 Вызывает check(ReflectArithmetic<T> == Expected)
503 Возвращает Num ? static_cast<T*>(Allocate(static_cast<uint64>(Num), sizeof(T))) : nullptr
```

<a id="sym-305903"></a>

## PlainProps::FLeafRangeAllocator::AllocateNonEmptyRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 507 · function

```
void * PlainProps::FLeafRangeAllocator::AllocateNonEmptyRange(SizeType Num,ELeafWidth Width)
```

AST · строки 507–512

```
509 Вызывает check(Num > 0)
510 Вызывает check(Width == Expected.Width)
511 Возвращает Allocate(static_cast<uint64>(Num), SizeOf(Width))
```

<a id="sym-305904"></a>

## PlainProps::FLeafRangeAllocator::GetAllocatedRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 514 · function

```
FBuiltRange * PlainProps::FLeafRangeAllocator::GetAllocatedRange()
```

AST · строки 514–514

```
514 Возвращает Range
```

<a id="sym-305905"></a>

## PlainProps::ILeafRangeBinding::SaveLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 521 · prototype

```
void PlainProps::ILeafRangeBinding::SaveLeaves(const void * Range,FLeafRangeAllocator & Out) const
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305906"></a>

## PlainProps::ILeafRangeBinding::LoadLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 522 · prototype

```
void PlainProps::ILeafRangeBinding::LoadLeaves(void * Range,FLeafRangeLoadView Leaves) const
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305907"></a>

## PlainProps::ILeafRangeBinding::DiffLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 523 · prototype

```
bool PlainProps::ILeafRangeBinding::DiffLeaves(const void * RangeA,const void * RangeB) const
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305908"></a>

## PlainProps::ILeafRangeBinding::ILeafRangeBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 525 · function

```
PlainProps::ILeafRangeBinding::ILeafRangeBinding(FConcreteTypenameId RangeBindName)
```

AST · строки 525–525

```
525 Инициализирует — : BindName(RangeBindName)
525 Пустое тело функции.
```

<a id="sym-305909"></a>

## PlainProps::ILeafRangeBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 529 · function

```
bool PlainProps::ILeafRangeBinding::Diff(SizeType NumA,SizeType NumB,const void * A,const void * B,SIZE_T ItemSize)
```

AST · строки 529–532

```
531 Возвращает NumA != NumB || (NumA > 0 && FMemory::Memcmp(A, B, static_cast<uint64>(NumA) * ItemSize) != 0)
```

<a id="sym-305910"></a>

## PlainProps::FRangeBinding::FRangeBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 545 · prototype

```
PlainProps::FRangeBinding::FRangeBinding(const IItemRangeBinding & Binding,ESizeType SizeType)
```

[Разбор связанной реализации](symbols-0305.md#sym-304301)

<a id="sym-305911"></a>

## PlainProps::FRangeBinding::FRangeBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 546 · prototype

```
PlainProps::FRangeBinding::FRangeBinding(const ILeafRangeBinding & Binding,ESizeType SizeType)
```

[Разбор связанной реализации](symbols-0305.md#sym-304302)

<a id="sym-305912"></a>

## PlainProps::FRangeBinding::IsLeafBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 548 · function

```
bool PlainProps::FRangeBinding::IsLeafBinding() const
```

AST · строки 548–548

```
548 Возвращает !!(LeafMask & Handle)
```

<a id="sym-305913"></a>

## PlainProps::FRangeBinding::AsItemBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 549 · function

```
const IItemRangeBinding & PlainProps::FRangeBinding::AsItemBinding() const
```

Границы Ctags · строки 549–549

```
549 Вызывает check(!IsLeafBinding())
549 Возвращает *reinterpret_cast<IItemRangeBinding*>(Handle & BindMask)
```

<a id="sym-305914"></a>

## PlainProps::FRangeBinding::AsLeafBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 550 · function

```
const ILeafRangeBinding & PlainProps::FRangeBinding::AsLeafBinding() const
```

Границы Ctags · строки 550–550

```
550 Вызывает check( IsLeafBinding())
550 Возвращает *reinterpret_cast<ILeafRangeBinding*>(Handle & BindMask)
```

<a id="sym-305915"></a>

## PlainProps::FRangeBinding::GetSizeType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 551 · function

```
ESizeType PlainProps::FRangeBinding::GetSizeType() const
```

AST · строки 551–551

```
551 Возвращает static_cast<ESizeType>(Handle & SizeMask)
```

<a id="sym-305916"></a>

## PlainProps::FRangeBinding::GetBindName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 552 · function

```
FConcreteTypenameId PlainProps::FRangeBinding::GetBindName() const
```

AST · строки 552–552

```
552 Возвращает IsLeafBinding() ? AsLeafBinding().BindName : AsItemBinding().BindName
```

<a id="sym-305917"></a>

## PlainProps::FRangeBinding::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 553 · function

```
bool PlainProps::FRangeBinding::operator ==(FRangeBinding O) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда O.Handle.

AST · строки 553–553

```
553 Возвращает Handle == O.Handle
```

<a id="sym-305918"></a>

## PlainProps::FBothType::IsLowered

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 563 · function

```
bool PlainProps::FBothType::IsLowered() const
```

Результат определяет оператор != для левого операнда BindType и правого операнда DeclType.

AST · строки 563–563

```
563 Возвращает BindType != DeclType
```

<a id="sym-305919"></a>

## PlainProps::FMemberBinding::FMemberBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 570 · function

```
PlainProps::FMemberBinding::FMemberBinding(uint64 InOffset=0)
```

AST · строки 570–573

```
571 Инициализирует — : Offset(InOffset) , InnermostType(FLeafBindType(ELeafBindType::Bool, ELeafWidth::B8))
573 Пустое тело функции.
```

<a id="sym-305920"></a>

## PlainProps::FMemberBinding::IndexParameterName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 581 · prototype

```
FBothType PlainProps::FMemberBinding::IndexParameterName(FIdIndexerBase & Ids) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304334)

Комментарий исходника

```
@pre InnermostId isn't type-erased / lowered
```

<a id="sym-305921"></a>

## PlainProps::FSchemaBindings::UE_NONCOPYABLE

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 587 · prototype

```
PlainProps::FSchemaBindings::UE_NONCOPYABLE(FSchemaBindings)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-305922"></a>

## PlainProps::FSchemaBindings::FSchemaBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 588 · prototype

```
PlainProps::FSchemaBindings::FSchemaBindings(FDebugIds In)
```

[Разбор связанной реализации](symbols-0305.md#sym-304335)

<a id="sym-305923"></a>

## PlainProps::FSchemaBindings::~FSchemaBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 589 · prototype

```
PlainProps::FSchemaBindings::~FSchemaBindings()
```

[Разбор связанной реализации](symbols-0305.md#sym-304336)

<a id="sym-305924"></a>

## PlainProps::FSchemaBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 591 · prototype

```
void PlainProps::FSchemaBindings::BindStruct(FBindId Id,TConstArrayView<FMemberBinding> Members,FStructSpec Decl)
```

[Разбор связанной реализации](symbols-0305.md#sym-304347)

<a id="sym-305925"></a>

## PlainProps::FSchemaBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 592 · prototype

```
void PlainProps::FSchemaBindings::BindStruct(FBindId Id,TConstArrayView<FMemberBinding> Members,FStructDeclarationPtr && Decl)
```

[Разбор связанной реализации](symbols-0305.md#sym-304348)

<a id="sym-305926"></a>

## PlainProps::FSchemaBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 593 · prototype

```
const FSchemaBinding * PlainProps::FSchemaBindings::FindStruct(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304349)

<a id="sym-305927"></a>

## PlainProps::FSchemaBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 594 · prototype

```
const FSchemaBinding * PlainProps::FSchemaBindings::FindStruct(FBindId Id,const FStructDeclaration * & OutDeclaration) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304350)

<a id="sym-305928"></a>

## PlainProps::FSchemaBindings::GetStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 595 · prototype

```
const FSchemaBinding & PlainProps::FSchemaBindings::GetStruct(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304351)

<a id="sym-305929"></a>

## PlainProps::FSchemaBindings::GetStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 596 · prototype

```
const FSchemaBinding & PlainProps::FSchemaBindings::GetStruct(FBindId Id,const FStructDeclaration * & OutDecl) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304352)

<a id="sym-305930"></a>

## PlainProps::FSchemaBindings::DropStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 597 · prototype

```
void PlainProps::FSchemaBindings::DropStruct(FBindId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304355)

<a id="sym-305931"></a>

## PlainProps::FSchemaBindings::Lower

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 599 · prototype

```
FDeclId PlainProps::FSchemaBindings::Lower(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304356)

<a id="sym-305932"></a>

## PlainProps::FSchemaBindings::GetDeclaration

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 600 · prototype

```
const FStructDeclaration & PlainProps::FSchemaBindings::GetDeclaration(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304353)

<a id="sym-305933"></a>

## PlainProps::FSchemaBindings::FindDeclaration

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 601 · prototype

```
const FStructDeclaration * PlainProps::FSchemaBindings::FindDeclaration(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304354)

<a id="sym-305934"></a>

## PlainProps::FSchemaBindings::GetDebug

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 602 · function

```
FDebugIds PlainProps::FSchemaBindings::GetDebug() const
```

AST · строки 602–602

```
602 Возвращает Debug
```

<a id="sym-305935"></a>

## PlainProps::FSchemaBindings::Bind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 609 · prototype

```
FSchemaBinding * PlainProps::FSchemaBindings::Bind(FBindId Id,TConstArrayView<FMemberBinding> Members,FDeclId DeclId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304345)

<a id="sym-305936"></a>

## PlainProps::FSchemaBindings::At

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 610 · prototype

```
FStructDeclarationPtr & PlainProps::FSchemaBindings::At(FDeclId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304346)

<a id="sym-305937"></a>

## PlainProps::IDefaultStructs::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 618 · prototype

```
const void * PlainProps::IDefaultStructs::Get(FBindId Id)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-305938"></a>

## PlainProps::FBindContext::GetDeclaration

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 628 · prototype

```
const FStructDeclaration & PlainProps::FBindContext::GetDeclaration(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304357)

<a id="sym-305939"></a>

## PlainProps::FBindDeclarations::FBindDeclarations

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 633 · function

```
PlainProps::FBindDeclarations::FBindDeclarations(const FEnumDeclarations & E,const FCustomBindings & C,const FSchemaBindings & S)
```

AST · строки 633–633

```
633 Инициализирует — : Enums(E), Customs(C), Schemas(S)
633 Пустое тело функции.
```

<a id="sym-305940"></a>

## PlainProps::FBindDeclarations::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 639 · prototype

```
const FEnumDeclaration * PlainProps::FBindDeclarations::Find(FEnumId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304358)

<a id="sym-305941"></a>

## PlainProps::FBindDeclarations::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 640 · prototype

```
const FStructDeclaration * PlainProps::FBindDeclarations::Find(FStructId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304359)

<a id="sym-305942"></a>

## PlainProps::FBindDeclarations::Lower

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 641 · prototype

```
FDeclId PlainProps::FBindDeclarations::Lower(FBindId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304360)

<a id="sym-305943"></a>

## PlainProps::IndexStructRuntimeIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 647 · prototype

```
TArray<FStructId> PlainProps::IndexStructRuntimeIds(const FSchemaBatch & Schemas,FIdIndexerBase & Indexer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304362)

Комментарий исходника

```
Save -> load struct ids for ESchemaFormat::InMemoryNames, alternative to side-channel with ExtractRuntimeIds()
```

<a id="sym-305944"></a>

## PlainProps::IndexAllRuntimeIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 648 · prototype

```
TArray<FInnerId> PlainProps::IndexAllRuntimeIds(const FSchemaBatch & Schemas,FIdIndexerBase & Indexer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304361)

Комментарий исходника

```
Save -> load struct ids for ESchemaFormat::InMemoryNames, alternative to side-channel with ExtractRuntimeIds()
```

<a id="sym-305945"></a>

## PlainProps::GetStructRuntimeIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 649 · prototype

```
TConstArrayView<FStructId> PlainProps::GetStructRuntimeIds(TConstArrayView<FInnerId> AllIds,uint32 NumStructSchemas)
```

Комментарий исходника

```
Save -> load struct ids for ESchemaFormat::InMemoryNames, alternative to side-channel with ExtractRuntimeIds()
```

<a id="sym-305946"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 659 · function

```
FNameId PlainProps::FIdBinding::Remap(FNameId Old) const
```

Возвращает результат индексирования Names значением Old.Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Names.

AST · строки 659–659

```
659 Возвращает Names[Old.Idx]
```

<a id="sym-305947"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 660 · function

```
FMemberId PlainProps::FIdBinding::Remap(FMemberId Old) const
```

AST · строки 660–660

```
660 Возвращает { Remap(Old.Id) }
```

<a id="sym-305948"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 661 · function

```
FFlatScopeId PlainProps::FIdBinding::Remap(FFlatScopeId Old) const
```

AST · строки 661–661

```
661 Возвращает { Remap(Old.Name) }
```

<a id="sym-305949"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 662 · function

```
FNestedScopeId PlainProps::FIdBinding::Remap(FNestedScopeId Old) const
```

Возвращает результат индексирования NestedScopes значением Old.Idx. Проверка допустимости индекса внутри оператора [] зависит от типа NestedScopes.

AST · строки 662–662

```
662 Возвращает NestedScopes[Old.Idx]
```

<a id="sym-305950"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 663 · function

```
FScopeId PlainProps::FIdBinding::Remap(FScopeId Old) const
```

AST · строки 663–663

```
663 Возвращает Old.IsFlat() ? FScopeId(Remap(Old.AsFlat())) : Old ? FScopeId(Remap(Old.AsNested())) : Old
```

<a id="sym-305951"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 664 · function

```
FConcreteTypenameId PlainProps::FIdBinding::Remap(FConcreteTypenameId Old) const
```

AST · строки 664–664

```
664 Возвращает { Remap(Old.Id) }
```

<a id="sym-305952"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 665 · function

```
FParametricTypeId PlainProps::FIdBinding::Remap(FParametricTypeId Old) const
```

Возвращает результат индексирования ParametricTypes значением Old.Idx. Проверка допустимости индекса внутри оператора [] зависит от типа ParametricTypes.

AST · строки 665–665

```
665 Возвращает ParametricTypes[Old.Idx]
```

<a id="sym-305953"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 666 · function

```
FTypenameId PlainProps::FIdBinding::Remap(FTypenameId Old) const
```

AST · строки 666–666

```
666 Возвращает Old.IsConcrete() ? FTypenameId(Remap(Old.AsConcrete())) : FTypenameId(Remap(Old.AsParametric()))
```

<a id="sym-305954"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 667 · function

```
FType PlainProps::FIdBinding::Remap(FType Old) const
```

AST · строки 667–667

```
667 Возвращает { Remap(Old.Scope), Remap(Old.Name) }
```

<a id="sym-305955"></a>

## PlainProps::FIdBinding::Remap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 670 · function

```
TOptionalId<T> PlainProps::FIdBinding::Remap(TOptionalId<T> Old) const
```

AST · строки 670–670

```
670 Возвращает Old ? ToOptional(Remap(Old.Get())) : Old
```

<a id="sym-305956"></a>

## PlainProps::FIdBinding::GetStructIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 672 · function

```
TConstArrayView<FStructId> PlainProps::FIdBinding::GetStructIds(int32 NumStructs) const
```

AST · строки 672–677

```
675 Вызывает check(NumStructs <= Schemas.Num())
676 Возвращает MakeArrayView(reinterpret_cast<const FStructId*>(Schemas.GetData()), NumStructs)
```

<a id="sym-305957"></a>

## PlainProps::FIdTranslatorBase::CalculateTranslationSize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 682 · prototype

```
uint32 PlainProps::FIdTranslatorBase::CalculateTranslationSize(int32 NumSavedNames,const FSchemaBatch & Batch)
```

[Разбор связанной реализации](symbols-0305.md#sym-304363)

<a id="sym-305958"></a>

## PlainProps::FIdTranslatorBase::TranslateIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 683 · prototype

```
FIdBinding PlainProps::FIdTranslatorBase::TranslateIds(FMutableMemoryView To,FIdIndexerBase & Indexer,TConstArrayView<FNameId> TranslatedNames,const FSchemaBatch & From)
```

[Разбор связанной реализации](symbols-0305.md#sym-304368)

<a id="sym-305959"></a>

## PlainProps::FIdTranslator::FIdTranslator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 690 · function

```
PlainProps::FIdTranslator::FIdTranslator(TIdIndexer<NameType> & Indexer,TConstArrayView<NameType> SavedNames,const FSchemaBatch & Batch)
```

AST · строки 690–704

```
692 Вызывает Allocator.SetNumUninitialized(CalculateTranslationSize(SavedNames.Num(), Batch))
695 Объявляет — TArrayView<FNameId> NewNames(reinterpret_cast<FNameId*>(&Allocator[0]), SavedNames.Num());
696 Объявляет — FNameId* NameIt = NewNames.GetData();
697 Перебор — for (const NameType& SavedName : SavedNames)
699   Записывает в (*NameIt++) значение Indexer.MakeName(SavedName)
702 Объявляет — FMutableMemoryView OtherIds(NameIt, Allocator.Num() - NewNames.Num() * sizeof(FNameId));
703 Записывает в Translation значение TranslateIds(/* out */ OtherIds, Indexer, NewNames, Batch)
```

<a id="sym-305960"></a>

## PlainProps::CreateTranslatedSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 710 · prototype

```
FSchemaBatch * PlainProps::CreateTranslatedSchemas(const FSchemaBatch & Schemas,FIdBinding NewIds)
```

[Разбор связанной реализации](symbols-0305.md#sym-304370)

<a id="sym-305961"></a>

## PlainProps::DestroyTranslatedSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBind.h, строка 711 · prototype

```
void PlainProps::DestroyTranslatedSchemas(const FSchemaBatch * Schemas)
```

[Разбор связанной реализации](symbols-0305.md#sym-304371)

<a id="sym-305962"></a>

## PlainProps::ToAnsiView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 16 · function

```
FAnsiStringView PlainProps::ToAnsiView(std::string_view Str)
```

AST · строки 16–16

```
16 Возвращает FAnsiStringView(Str.data(), Str.length())
```

<a id="sym-305963"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 55 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 55–58

```
57 Возвращает NoId
```

<a id="sym-305964"></a>

## PlainProps::IndexScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 61 · function

```
FScopeId PlainProps::IndexScope()
```

AST · строки 61–66

```
65 Возвращает GetOuterScope<Ids, Typename>()
```

<a id="sym-305965"></a>

## PlainProps::IndexScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 69 · function

```
FScopeId PlainProps::IndexScope()
```

AST · строки 69–74

```
71 Объявляет — FScopeId Outer = GetOuterScope<Ids, Typename>();
72 Объявляет — FFlatScopeId Namespace = Ids::IndexScope(ToAnsiView(Typename::Namespace));
73 Возвращает Outer ? Ids::GetIndexer().NestFlatScope(Outer, Namespace) : FScopeId(Namespace)
```

<a id="sym-305966"></a>

## PlainProps::SelectStructName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 77 · function

```
std::string_view PlainProps::SelectStructName()
```

AST · строки 77–87

```
79 Если (Kind == ETypename::Bind && ExplicitBindName<Typename>)
81   Возвращает Typename::BindName
83 Иначе
85   Возвращает Typename::DeclName
```

<a id="sym-305967"></a>

## PlainProps::IndexStructName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 90 · function

```
FType PlainProps::IndexStructName()
```

AST · строки 90–103

```
92 Объявляет — FType BaseName = { IndexScope<Ids, Typename>(), FTypenameId(Ids::IndexTypename(ToAnsiView(SelectStructName<Kind, Typename>()))) };
95 Если (ParametricName<Typename>)
97   Возвращает IndexParametricType<Ids, Kind>(BaseName, (typename Typename::Parameters*)nullptr)
99 Иначе
101   Возвращает BaseName
```

<a id="sym-305968"></a>

## PlainProps::GetStructDeclId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 129 · function

```
FDeclId PlainProps::GetStructDeclId()
```

AST · строки 129–133

```
131 Объявляет — static FDeclId Id = FDeclId(Ids::IndexStruct(IndexStructName<Ids, ETypename::Decl, TTypename<Struct>>()));
132 Возвращает Id
```

<a id="sym-305969"></a>

## PlainProps::GetStructBindId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 137 · function

```
FBindId PlainProps::GetStructBindId()
```

AST · строки 137–141

```
139 Объявляет — static FBindId Id = FBindId(Ids::IndexStruct(IndexStructName<Ids, ETypename::Bind, TTypename<Struct>>()));
140 Возвращает Id
```

<a id="sym-305970"></a>

## PlainProps::GetStructBothId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 145 · function

```
FBothStructId PlainProps::GetStructBothId()
```

AST · строки 145–149

```
147 Объявляет — static FBothStructId Id = IndexStructBothId<Ids, TTypename<Struct>>();
148 Возвращает Id
```

<a id="sym-305971"></a>

## PlainProps::GetStructDualId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 153 · function

```
FDualStructId PlainProps::GetStructDualId()
```

AST · строки 153–157

```
155 Объявляет — static FDualStructId Id = IndexStructDualId<Ids, TTypename<Struct>>();
156 Возвращает Id
```

<a id="sym-305972"></a>

## PlainProps::IndexEnumName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 160 · function

```
FType PlainProps::IndexEnumName()
```

AST · строки 160–164

```
162 Операция — using Typename = TTypename<Enum>;
163 Возвращает { IndexScope<Ids, Typename>(), FTypenameId(Ids::IndexTypename(ToAnsiView(Typename::DeclName))) }
```

<a id="sym-305973"></a>

## PlainProps::GetEnumId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 168 · function

```
FEnumId PlainProps::GetEnumId()
```

AST · строки 168–172

```
170 Объявляет — static FEnumId Id = Ids::IndexEnum(IndexEnumName<Ids, Enum>());
171 Возвращает Id
```

<a id="sym-305974"></a>

## PlainProps::IndexArithmeticName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 175 · function

```
FType PlainProps::IndexArithmeticName()
```

AST · строки 175–179

```
177 Объявляет — static constexpr FUnpackedLeafType Leaf = ReflectArithmetic<T>;
178 Возвращает { NoId, FTypenameId(Ids::IndexTypename(ToAnsiView(ArithmeticName<Leaf.Type, Leaf.Width>))) }
```

<a id="sym-305975"></a>

## PlainProps::IndexParameterName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 182 · function

```
FType PlainProps::IndexParameterName()
```

AST · строки 182–185

```
184 Возвращает IndexArithmeticName<Ids, Leaf>()
```

<a id="sym-305976"></a>

## PlainProps::IndexParameterName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 188 · function

```
FType PlainProps::IndexParameterName()
```

AST · строки 188–191

```
190 Возвращает IndexEnumName<Ids, Enum>()
```

<a id="sym-305977"></a>

## PlainProps::IndexParameterName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 194 · function

```
FType PlainProps::IndexParameterName()
```

AST с фрагментами · строки 194–218

```
196 Операция — using RangeBinding = RangeBind<T>;
197 Если (std::is_void_v<RangeBinding>)
199   Возвращает IndexStructName<Ids, Kind, TTypename<T>>()
201 Иначе
203   Объявляет — FType ItemParam = IndexParameterName<Ids, Kind, typename RangeBinding::ItemType>();
204   Объявляет — FType SizeParam = Ids::GetIndexer().MakeRangeParameter(RangeSizeOf(typename RangeBinding::SizeType{}));
206   Если (Kind == ETypename::Decl)
209     Возвращает Ids::GetIndexer().MakeAnonymousParametricType({ItemParam, SizeParam})
211   Иначе
213     Операция — using Typename = TTypename<T>;
214     Объявляет — FType RangeBindName = { IndexScope<Ids, Typename>(), FTypenameId(Ids::IndexTypename(ToAnsiView(RangeBinding::BindName))) };
215     Возвращает Ids::GetIndexer().MakeParametricType(RangeBindName, {ItemParam, SizeParam})
```

<a id="sym-305978"></a>

## PlainProps::IndexParametricType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 221 · function

```
FType PlainProps::IndexParametricType(FType TemplatedType,const std::tuple<Ts...> *)
```

AST · строки 221–225

```
223 Объявляет — FType Parameters[] = { (IndexParameterName<Ids, Kind, Ts>())... };
224 Возвращает Ids::GetIndexer().MakeParametricType(TemplatedType, Parameters)
```

<a id="sym-305979"></a>

## PlainProps::FCustomInit::UE_NONCOPYABLE

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 237 · prototype

```
PlainProps::FCustomInit::UE_NONCOPYABLE(FCustomInit)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-305980"></a>

## PlainProps::FCustomInit::FCustomInit

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 238 · prototype

```
PlainProps::FCustomInit::FCustomInit()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-305981"></a>

## PlainProps::FCustomInit::RegisterInnerStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 243 · function

```
void PlainProps::FCustomInit::RegisterInnerStruct(FBothStructId InnerId,TConstArrayView<FMemberId> Names)
```

AST · строки 243–252

```
245 Если (InnerId.IsLowered())
247   Перебор — for (FMemberId Name : Names)
249     Вызывает LoweredInners.Add({Name, InnerId.BindId})
```

<a id="sym-305982"></a>

## PlainProps::TCustomSpecifier::SetMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 270 · function

```
void PlainProps::TCustomSpecifier::SetMembers(Ts &&...Specs)
```

AST · строки 270–274

```
272 Объявляет — FMemberSpec* It = &Members[0];
273 Операция — ((*It++ = FMemberSpec(Forward<Ts>(Specs))), ...)
```

<a id="sym-305983"></a>

## PlainProps::TCustomSpecifier::FillMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 276 · function

```
void PlainProps::TCustomSpecifier::FillMembers(FMemberSpec Same)
```

AST · строки 276–282

```
278 Перебор — for (FMemberSpec& Member : Members)
280   Записывает в Member значение Same
```

<a id="sym-305984"></a>

## PlainProps::TScopedStructBinding::CustomBinding::Plan

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 302 · prototype

```
PlainProps::TScopedStructBinding::CustomBinding::Plan(O)
```

Реализация для этой записи пока не установлена.

<a id="sym-305985"></a>

## PlainProps::TScopedStructBinding::TScopedStructBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 308 · function

```
PlainProps::TScopedStructBinding::TScopedStructBinding(FDualStructId Dual)
```

AST · строки 308–310

```
309 Инициализирует — : TScopedStructBinding(FBothStructId{Dual, Dual})
310 Пустое тело функции.
```

<a id="sym-305986"></a>

## PlainProps::TScopedStructBinding::TScopedStructBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 312 · function

```
PlainProps::TScopedStructBinding::TScopedStructBinding(FBothStructId Both)
```

AST · строки 312–314

```
313 Инициализирует — : TScopedStructBinding(Both, TCustomSpecifier<Ids, N>())
314 Пустое тело функции.
```

<a id="sym-305987"></a>

## PlainProps::TScopedStructBinding::TScopedStructBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 316 · function

```
PlainProps::TScopedStructBinding::TScopedStructBinding(FBothStructId Both,TCustomSpecifier<Ids,N> && Init)
```

AST · строки 316–325

```
317 Инициализирует — : FBothStructId(Both) , CustomBinding(/* out */ Init)
320 Вызывает checkf(N > 0 && CustomBinding::MemberIds[N - 1] != FMemberId{}, TEXT("Invalid members in custom binding for '%s' (Num=%u)"), *FDebugIds(Ids::GetIndexer()).Print(Both.BindId), N)
323 Объявляет — FStructSpec Decl = { DeclId, Init.Super, Init.Version, TOccupancyOf<T>::Value, CustomBinding::MemberIds, Init.Members };
324 Вызывает Runtime::GetCustoms().BindStruct(BindId, *this, Decl, Init.LoweredInners)
```

<a id="sym-305988"></a>

## PlainProps::TScopedStructBinding::~TScopedStructBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 327 · function

```
PlainProps::TScopedStructBinding::~TScopedStructBinding()
```

AST · строки 327–330

```
329 Вызывает Runtime::GetCustoms().DropStruct(BindId)
```

<a id="sym-305989"></a>

## PlainProps::TScopedStructBinding::SaveCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 332 · function

```
void PlainProps::TScopedStructBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,TDependent<Ids>::Baseline Base,const FSaveContext & Ctx)
```

AST · строки 332–336

```
334 Объявляет — const void* Default = Base.Get();
335 Вызывает CustomBinding::Save(Dst, *static_cast<const T*>(Src), static_cast<const T*>(Default), Ctx)
```

<a id="sym-305990"></a>

## PlainProps::TScopedStructBinding::LoadCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 338 · function

```
void PlainProps::TScopedStructBinding::LoadCustom(void * Dst,TDependent<Ids>::StructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 338–348

```
340 Если (bFastLoad)
342   Вызывает unimplemented()
344 Иначе
346   Вызывает CustomBinding::Load(*static_cast<T*>(Dst), Src, Method)
```

<a id="sym-305991"></a>

## PlainProps::TScopedStructBinding::DiffCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 350 · function

```
bool PlainProps::TScopedStructBinding::DiffCustom(const void * A,const void * B,const FBindContext & Ctx) const
```

AST · строки 350–353

```
352 Возвращает CustomBinding::Diff(*static_cast<const T*>(A), *static_cast<const T*>(B), Ctx)
```

<a id="sym-305992"></a>

## PlainProps::TScopedStructBinding::DiffCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 355 · function

```
bool PlainProps::TScopedStructBinding::DiffCustom(const void * A,const void * B,FDiffContext & Ctx) const
```

AST · строки 355–358

```
357 Возвращает CustomBinding::Diff(*static_cast<const T*>(A), *static_cast<const T*>(B), Ctx)
```

<a id="sym-305993"></a>

## PlainProps::TScopedStructBinding::PlanCustom

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 360 · function

```
void PlainProps::TScopedStructBinding::PlanCustom(FMemcpyLoadPlan & Out) const
```

AST · строки 360–366

```
362 Если (bFastLoad)
364   Вызывает CustomBinding::Plan(Out)
```

<a id="sym-305994"></a>

## PlainProps::TScopedStructBinding::TScopedStructBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 376 · function

```
PlainProps::TScopedStructBinding::TScopedStructBinding(FDualStructId Dual)
```

AST · строки 376–378

```
377 Инициализирует — : TScopedStructBinding(FBothStructId{Dual, Dual})
378 Пустое тело функции.
```

<a id="sym-305995"></a>

## PlainProps::TScopedStructBinding::Runtime::GetSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 383 · prototype

```
BindNativeStruct<CttiOf<T>,Runtime> (,Both,TOccupancyOf<T>::Value) PlainProps::TScopedStructBinding::Runtime::GetSchemas()
```

Реализация для этой записи пока не установлена.

<a id="sym-305996"></a>

## PlainProps::TScopedStructBinding::~TScopedStructBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 386 · function

```
PlainProps::TScopedStructBinding::~TScopedStructBinding()
```

AST · строки 386–389

```
388 Вызывает Runtime::GetSchemas().DropStruct(BindId)
```

<a id="sym-305997"></a>

## PlainProps::TScopedEnumDeclaration::TScopedEnumDeclaration

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 398 · function

```
PlainProps::TScopedEnumDeclaration::TScopedEnumDeclaration()
```

AST · строки 398–398

```
398 Инициализирует — : Id(DeclareNativeEnum<Enum, Mode, Ids>(Runtime::GetEnums(), LeafWidth<sizeof(Enum)>))
398 Пустое тело функции.
```

<a id="sym-305998"></a>

## PlainProps::TScopedEnumDeclaration::~TScopedEnumDeclaration

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 399 · function

```
PlainProps::TScopedEnumDeclaration::~TScopedEnumDeclaration()
```

AST · строки 399–399

```
399 Вызывает Runtime::GetEnums().Drop(Id)
```

<a id="sym-305999"></a>

## PlainProps::BindCustomStructOnce

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 403 · function

```
FBothStructId PlainProps::BindCustomStructOnce()
```

AST · строки 403–407

```
405 Объявляет — static TScopedStructBinding<Struct, Runtime, CustomBinding> Instance;
406 Возвращает Instance
```

<a id="sym-306000"></a>

## PlainProps::BindInnerStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 414 · function

```
FMemberBindType PlainProps::BindInnerStruct(FOptionalInnerId & OutBindId,FMemberSpec & OutSpec,FBothStructId Both)
```

AST · строки 414–419

```
416 Записывает в OutBindId значение FInnerId(Both.BindId)
417 Записывает в OutSpec значение FMemberSpec(Both.DeclId)
418 Возвращает DefaultStructBindType
```

