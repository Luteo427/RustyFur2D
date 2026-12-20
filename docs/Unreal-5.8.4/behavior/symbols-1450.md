# Записи 1449001–1450000

[По модулям](README.md) · [Предыдущий том](symbols-1449.md) · [Следующий том](symbols-1451.md)

<a id="sym-1449001"></a>

## FJsonSerializerReader::WriteIdentifierPrefix

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 318 · function

```
void FJsonSerializerReader::WriteIdentifierPrefix(FStringView Name)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 318–322

```
321 Вызывает check(false)
```

<a id="sym-1449002"></a>

## FJsonSerializerReader::WriteRawJSONValue

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 324 · function

```
void FJsonSerializerReader::WriteRawJSONValue(FStringView Value)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 324–328

```
327 Вызывает check(false)
```

<a id="sym-1449003"></a>

## FJsonSerializerReader::WriteRawJSONValue

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 330 · function

```
void FJsonSerializerReader::WriteRawJSONValue(FUtf8StringView Value)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 330–334

```
333 Вызывает check(false)
```

<a id="sym-1449004"></a>

## __anond8af2d110102

Source/Runtime/Json/Private/Tests/JsonConversionTests.cpp, строка 41 · function

```
__anond8af2d110102(const TSharedPtr<FJsonObject>& JsonObjectA, const UE::Json::FDocument& RapidJsonDocument)
```

Лямбда AST · строки 41–154

```
40 Захват лямбды — [&]
42 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(RapidJsonDocument);
43 Вызывает REQUIRE(RootObject.IsSet())
45 Объявляет — TSharedPtr<FJsonObject> JsonObjectB = UE::Json::ConvertRapidJsonToSharedJsonObject(*RootObject);
46 Вызывает REQUIRE(JsonObjectB)
48 Объявляет — TSharedPtr<FJsonValue> IntValueA = JsonObjectA->TryGetField(TEXT("int"));
49 Объявляет — TSharedPtr<FJsonValue> IntValueB = JsonObjectB->TryGetField(TEXT("int"));
50 Вызывает REQUIRE(IntValueA)
51 Вызывает REQUIRE(IntValueB)
52 Вызывает REQUIRE(IntValueA->Type == EJson::Number)
53 Вызывает REQUIRE(IntValueB->Type == EJson::Number)
54 Вызывает REQUIRE(IntValueA->AsNumber() == IntValueB->AsNumber())
56 Объявляет — TSharedPtr<FJsonValue> RoundDownValueA = JsonObjectA->TryGetField(TEXT("round_down"));
57 Объявляет — TSharedPtr<FJsonValue> RoundDownValueB = JsonObjectB->TryGetField(TEXT("round_down"));
58 Вызывает REQUIRE(RoundDownValueA)
59 Вызывает REQUIRE(RoundDownValueB)
60 Вызывает REQUIRE(RoundDownValueA->Type == EJson::Number)
61 Вызывает REQUIRE(RoundDownValueB->Type == EJson::Number)
62 Вызывает REQUIRE(RoundDownValueA->AsNumber() == RoundDownValueB->AsNumber())
64 Объявляет — int32 RoundDownA = 0;
65 Объявляет — int32 RoundDownB = 0;
66 Вызывает REQUIRE(RoundDownValueA->TryGetNumber(RoundDownA))
67 Вызывает REQUIRE(RoundDownValueB->TryGetNumber(RoundDownB))
68 Вызывает REQUIRE(RoundDownA == RoundDownB)
70 Объявляет — TSharedPtr<FJsonValue> RoundUpValueA = JsonObjectA->TryGetField(TEXT("round_down"));
71 Объявляет — TSharedPtr<FJsonValue> RoundUpValueB = JsonObjectB->TryGetField(TEXT("round_down"));
72 Вызывает REQUIRE(RoundUpValueA)
73 Вызывает REQUIRE(RoundUpValueB)
74 Вызывает REQUIRE(RoundUpValueA->Type == EJson::Number)
75 Вызывает REQUIRE(RoundUpValueB->Type == EJson::Number)
76 Вызывает REQUIRE(RoundUpValueA->AsNumber() == RoundUpValueB->AsNumber())
78 Объявляет — int32 RoundUpA = 0;
79 Объявляет — int32 RoundUpB = 0;
80 Вызывает REQUIRE(RoundUpValueA->TryGetNumber(RoundUpA))
81 Вызывает REQUIRE(RoundUpValueB->TryGetNumber(RoundUpB))
82 Вызывает REQUIRE(RoundUpA == RoundUpB)
84 Объявляет — TSharedPtr<FJsonValue> StringValueA = JsonObjectA->TryGetField(TEXT("string"));
85 Объявляет — TSharedPtr<FJsonValue> StringValueB = JsonObjectB->TryGetField(TEXT("string"));
86 Вызывает REQUIRE(StringValueA)
87 Вызывает REQUIRE(StringValueB)
88 Вызывает REQUIRE(StringValueA->Type == EJson::String)
89 Вызывает REQUIRE(StringValueB->Type == EJson::String)
90 Вызывает REQUIRE(StringValueA->AsString() == StringValueB->AsString())
92 Объявляет — TSharedPtr<FJsonValue> OnValueA = JsonObjectA->TryGetField(TEXT("on"));
93 Объявляет — TSharedPtr<FJsonValue> OnValueB = JsonObjectB->TryGetField(TEXT("on"));
94 Вызывает REQUIRE(OnValueA)
95 Вызывает REQUIRE(OnValueB)
96 Вызывает REQUIRE(OnValueA->Type == EJson::Boolean)
97 Вызывает REQUIRE(OnValueB->Type == EJson::Boolean)
98 Вызывает REQUIRE(OnValueA->AsBool() == OnValueB->AsBool())
100 Объявляет — TSharedPtr<FJsonValue> OffValueA = JsonObjectA->TryGetField(TEXT("off"));
101 Объявляет — TSharedPtr<FJsonValue> OffValueB = JsonObjectB->TryGetField(TEXT("off"));
102 Вызывает REQUIRE(OffValueA)
103 Вызывает REQUIRE(OffValueB)
104 Вызывает REQUIRE(OffValueA->Type == EJson::Boolean)
105 Вызывает REQUIRE(OffValueB->Type == EJson::Boolean)
106 Вызывает REQUIRE(OffValueA->AsBool() == OffValueB->AsBool())
108 Объявляет — TSharedPtr<FJsonValue> ObjectValueA = JsonObjectA->TryGetField(TEXT("object"));
109 Объявляет — TSharedPtr<FJsonValue> ObjectValueB = JsonObjectB->TryGetField(TEXT("object"));
110 Вызывает REQUIRE(ObjectValueA)
111 Вызывает REQUIRE(ObjectValueB)
112 Вызывает REQUIRE(ObjectValueA->Type == EJson::Object)
113 Вызывает REQUIRE(ObjectValueB->Type == EJson::Object)
115 Объявляет — TSharedPtr<FJsonObject> ObjectA = ObjectValueA->AsObject();
116 Объявляет — TSharedPtr<FJsonObject> ObjectB = ObjectValueB->AsObject();
117 Вызывает REQUIRE(ObjectA)
118 Вызывает REQUIRE(ObjectB)
120 Объявляет — TSharedPtr<FJsonValue> ObjectFieldA = ObjectA->TryGetField(TEXT("value"));
121 Объявляет — TSharedPtr<FJsonValue> ObjectFieldB = ObjectB->TryGetField(TEXT("value"));
122 Вызывает REQUIRE(ObjectFieldA)
123 Вызывает REQUIRE(ObjectFieldB)
124 Вызывает REQUIRE(ObjectFieldA->Type == EJson::Number)
125 Вызывает REQUIRE(ObjectFieldB->Type == EJson::Number)
126 Вызывает REQUIRE(ObjectFieldA->AsNumber() == ObjectFieldB->AsNumber())
128 Объявляет — TSharedPtr<FJsonValue> ArrayValueA = JsonObjectA->TryGetField(TEXT("array"));
129 Объявляет — TSharedPtr<FJsonValue> ArrayValueB = JsonObjectB->TryGetField(TEXT("array"));
130 Вызывает REQUIRE(ArrayValueA)
131 Вызывает REQUIRE(ArrayValueB)
132 Вызывает REQUIRE(ArrayValueA->Type == EJson::Array)
133 Вызывает REQUIRE(ArrayValueB->Type == EJson::Array)
135 Объявляет — TArray<TSharedPtr<FJsonValue>> ArrayA = ArrayValueA->AsArray();
136 Объявляет — TArray<TSharedPtr<FJsonValue>> ArrayB = ArrayValueB->AsArray();
138 Вызывает REQUIRE(!ArrayA.IsEmpty())
139 Вызывает REQUIRE(!ArrayB.IsEmpty())
141 Вызывает REQUIRE(ArrayA.Num() == ArrayB.Num())
143 Цикл — for (int32 Idx = 0; Idx < ArrayA.Num(); ++Idx)
145   Объявляет — const TSharedPtr<FJsonValue>& ItemA = ArrayA[Idx];
146   Объявляет — const TSharedPtr<FJsonValue>& ItemB = ArrayB[Idx];
148   Вызывает REQUIRE(ItemA)
149   Вызывает REQUIRE(ItemB)
150   Вызывает REQUIRE(ItemA->Type == EJson::String)
151   Вызывает REQUIRE(ItemB->Type == EJson::String)
152   Вызывает REQUIRE(ItemA->AsString() == ItemB->AsString())
```

<a id="sym-1449005"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonConversionTests.cpp, строка 159 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (Reader,DefaultLoadedJson))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449006"></a>

## END_DEFINE_SPEC

Source/Runtime/Json/Private/Tests/JsonPointer.spec.cpp, строка 12 · function

```
END_DEFINE_SPEC(FJsonPointerSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-1449007"></a>

## END_DEFINE_SPEC::__anon587abc320402

Source/Runtime/Json/Private/Tests/JsonPointer.spec.cpp, строка 17 · function

```
END_DEFINE_SPEC::__anon587abc320402
```

Лямбда AST · строки 17–35

```
16 Захват лямбды — [this]
18 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
		{
		    "someNumber": 42,
			"someObject": {
				"someNestedNumber": 24
			},
			"someArray": [
				5,
				3,
				22,
				2,
				44
			]
		})_JSON");
33 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(ExampleJson);
34 Возвращает FJsonSerializer::Deserialize(JsonReader, JsonObject)
```

<a id="sym-1449008"></a>

## END_DEFINE_SPEC::__anon587abc320502

Source/Runtime/Json/Private/Tests/JsonPointer.spec.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anon587abc320502
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1449008)

<a id="sym-1449009"></a>

## END_DEFINE_SPEC::__anon587abc320502::__anon587abc320602

Source/Runtime/Json/Private/Tests/JsonPointer.spec.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anon587abc320502::__anon587abc320602
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1449009)

<a id="sym-1449010"></a>

## FJsonSerializer::Deserialize

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 39 · prototype

```
REQUIRE (==false) FJsonSerializer::Deserialize(Reader,Object)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 34](symbols-1450.md#sym-1449007)

<a id="sym-1449011"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 49 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (Reader,Object))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449012"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 64 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (Reader,Array))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449013"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 69 · prototype

```
REQUIRE(FJsonSerializer::Serialize (Array,Writer))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449014"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 79 · prototype

```
REQUIRE(FJsonSerializer::Serialize (EmptyValuesArray,FString (),JsonWriter))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449015"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 90 · prototype

```
REQUIRE(FJsonSerializer::Serialize (FooValue,FString (),JsonWriter,false))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449016"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 111 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449017"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 121 · prototype

```
REQUIRE(FJsonSerializer::Serialize (Array,Writer))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449018"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 147 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449019"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 167 · prototype

```
REQUIRE(FJsonSerializer::Serialize (Array,Writer))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449020"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 240 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_1,TypedObject_1))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449021"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 244 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_2,TypedObject_2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449022"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 327 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_1,TypedObject_1))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449023"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 331 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_2,TypedObject_2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449024"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 418 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_1,TypedObject_1))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449025"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 422 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_2,TypedObject_2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449026"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 503 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_1,TypedObject_1))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449027"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 507 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (TypeReader_2,TypedObject_2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449028"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 539 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449029"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 560 · prototype

```
REQUIRE(FJsonSerializer::Serialize (Array,Writer))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449030"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 580 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449031"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 601 · prototype

```
REQUIRE(FJsonSerializer::Serialize (Array,Writer))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449032"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 629 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449033"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 667 · prototype

```
REQUIRE(FJsonSerializer::Serialize (Array,Writer))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449034"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 683 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449035"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 687 · prototype

```
REQUIRE(Value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449036"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 716 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449037"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 756 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449038"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 837 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449039"></a>

## __anon4ceb2aeb0102

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 869 · function

```
__anon4ceb2aeb0102(FJsonSerializer::EFlags Flags)
```

Лямбда AST · строки 869–934

```
869 Захват лямбды — [&]
870 Объявляет — const FString TestNanInd = FString::Printf(TEXT("%.17g"), std::numeric_limits<double>::quiet_NaN());
871 Вызывает CHECK(TestNanInd == TEXT("nan"))
873 Объявляет — const FString InputString = TEXT( "{" "\"Value0\":nan," "\"Value1\":NaN," "\"Value2\":-nan," "\"Value3\":-nan(ind)" "}" );
882 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create( InputString );
884 Объявляет — TSharedPtr<FJsonObject> Object;
885 Объявляет — bool bSuccessful = FJsonSerializer::Deserialize(Reader, Object, Flags);
886 Вызывает REQUIRE(bSuccessful)
887 Вызывает REQUIRE(Object.IsValid())
889 Объявляет — const TSharedPtr<FJsonValue> Value0 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 0));
890 Объявляет — const TSharedPtr<FJsonValue> Value1 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 1));
891 Объявляет — const TSharedPtr<FJsonValue> Value2 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 2));
892 Объявляет — const TSharedPtr<FJsonValue> Value3 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 3));
893 Объявляет — const double Number0 = Value0->AsNumber();
894 Объявляет — const double Number1 = Value1->AsNumber();
895 Объявляет — const double Number2 = Value2->AsNumber();
896 Объявляет — const double Number3 = Value3->AsNumber();
897 Вызывает REQUIRE(FMath::IsNaN(Number0))
898 Вызывает REQUIRE(FMath::IsNaN(Number1))
899 Вызывает REQUIRE(FMath::IsNaN(Number2))
900 Вызывает REQUIRE(FMath::IsNaN(Number3))
902 Объявляет — FString OutputString;
903 Объявляет — TSharedRef< FCondensedJsonStringWriter > Writer = FCondensedJsonStringWriterFactory::Create( &OutputString );
904 Вызывает REQUIRE(FJsonSerializer::Serialize( Object.ToSharedRef(), Writer ))
906 Объявляет — FString TestOutput;
907 Если (Flags == FJsonSerializer::EFlags::StoreNumbersAsStrings)
909   Записывает в TestOutput значение TEXT( "{" "\"Value0\":nan," "\"Value1\":NaN," "\"Value2\":-nan," "\"Value3\":-nan(ind)" "}" )
919 Иначе
922   Записывает в TestOutput значение FString::Printf( TEXT( "{" "\"Value0\":%.17g," "\"Value1\":%.17g," "\"Value2\":%.17g," "\"Value3\":%.17g" "}" ), std::numeric_limits<double>::quiet_NaN(), std::numeric_limits<double>::quiet_NaN(), -std::numeric_limits<double>::quiet_NaN(), -std::numeric_limits<double>::quiet_NaN())
933 Вызывает REQUIRE(OutputString == TestOutput)
```

<a id="sym-1449040"></a>

## TestNaN

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 935 · prototype

```
TestNaN(FJsonSerializer::EFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1449041"></a>

## TestNaN

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 936 · prototype

```
TestNaN(FJsonSerializer::EFlags::StoreNumbersAsStrings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1449042"></a>

## __anon4ceb2aeb0202

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 939 · function

```
__anon4ceb2aeb0202(FJsonSerializer::EFlags Flags)
```

Лямбда AST · строки 939–1004

```
939 Захват лямбды — [&]
940 Объявляет — const FString TestNanInd = FString::Printf(TEXT("%.17g"), std::numeric_limits<double>::infinity());
941 Вызывает CHECK(TestNanInd == TEXT("inf"))
943 Объявляет — const FString InputString = TEXT( "{" "\"Value0\":inf," "\"Value1\":Inf," "\"Value2\":-inf," "\"Value3\":-Inf" "}" );
952 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(InputString);
954 Объявляет — TSharedPtr<FJsonObject> Object;
955 Объявляет — bool bSuccessful = FJsonSerializer::Deserialize(Reader, Object, Flags);
956 Вызывает REQUIRE(bSuccessful)
957 Вызывает REQUIRE(Object.IsValid())
959 Объявляет — const TSharedPtr<FJsonValue> Value0 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 0));
960 Объявляет — const TSharedPtr<FJsonValue> Value1 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 1));
961 Объявляет — const TSharedPtr<FJsonValue> Value2 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 2));
962 Объявляет — const TSharedPtr<FJsonValue> Value3 = Object->GetFieldUntyped(FString::Printf(TEXT("Value%i"), 3));
963 Объявляет — const double Number0 = Value0->AsNumber();
964 Объявляет — const double Number1 = Value1->AsNumber();
965 Объявляет — const double Number2 = Value2->AsNumber();
966 Объявляет — const double Number3 = Value3->AsNumber();
967 Вызывает REQUIRE(Number0 == std::numeric_limits<double>::infinity())
968 Вызывает REQUIRE(Number1 == std::numeric_limits<double>::infinity())
969 Вызывает REQUIRE(Number2 == -std::numeric_limits<double>::infinity())
970 Вызывает REQUIRE(Number3 == -std::numeric_limits<double>::infinity())
972 Объявляет — FString OutputString;
973 Объявляет — TSharedRef< FCondensedJsonStringWriter > Writer = FCondensedJsonStringWriterFactory::Create(&OutputString);
974 Вызывает REQUIRE(FJsonSerializer::Serialize(Object.ToSharedRef(), Writer))
976 Объявляет — FString TestOutput;
977 Если (Flags == FJsonSerializer::EFlags::StoreNumbersAsStrings)
979   Записывает в TestOutput значение TEXT( "{" "\"Value0\":inf," "\"Value1\":Inf," "\"Value2\":-inf," "\"Value3\":-Inf" "}" )
989 Иначе
992   Записывает в TestOutput значение FString::Printf( TEXT( "{" "\"Value0\":%.17g," "\"Value1\":%.17g," "\"Value2\":%.17g," "\"Value3\":%.17g" "}" ), std::numeric_limits<double>::infinity(), std::numeric_limits<double>::infinity(), -std::numeric_limits<double>::infinity(), -std::numeric_limits<double>::infinity())
1003 Вызывает REQUIRE(OutputString == TestOutput)
```

<a id="sym-1449043"></a>

## TestInf

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1005 · prototype

```
TestInf(FJsonSerializer::EFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1449044"></a>

## TestInf

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1006 · prototype

```
TestInf(FJsonSerializer::EFlags::StoreNumbersAsStrings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1449045"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1024 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449046"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1031 · prototype

```
REQUIRE(Value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449047"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1092 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449048"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1122 · prototype

```
REQUIRE(Bool)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449049"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1152 · prototype

```
REQUIRE(bSuccessful)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449050"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1220 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (Reader,Object))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449051"></a>

## FJsonSerializer::Deserialize

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1385 · prototype

```
REQUIRE (==false) FJsonSerializer::Deserialize(Reader,Object)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 34](symbols-1450.md#sym-1449007)

<a id="sym-1449052"></a>

## __anon4ceb2aeb0302

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1392 · function

```
bool __anon4ceb2aeb0302(double Val, int64& OutVal)
```

Лямбда AST · строки 1392–1395

```
1391 Захват лямбды — []
1393 Объявляет — FJsonValueNumber JsonVal(Val);
1394 Возвращает ((FJsonValue&)JsonVal).TryGetNumber(OutVal)
```

<a id="sym-1449053"></a>

## __anon4ceb2aeb0402

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1398 · function

```
bool __anon4ceb2aeb0402(double Val, int32& OutVal)
```

Лямбда AST · строки 1398–1401

```
1397 Захват лямбды — []
1399 Объявляет — FJsonValueNumber JsonVal(Val);
1400 Возвращает ((FJsonValue&)JsonVal).TryGetNumber(OutVal)
```

<a id="sym-1449054"></a>

## __anon4ceb2aeb0502

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1404 · function

```
bool __anon4ceb2aeb0502(double Val, uint32& OutVal)
```

Лямбда AST · строки 1404–1407

```
1403 Захват лямбды — []
1405 Объявляет — FJsonValueNumber JsonVal(Val);
1406 Возвращает ((FJsonValue&)JsonVal).TryGetNumber(OutVal)
```

<a id="sym-1449055"></a>

## FJsonStruct::FSubJsonStruct::FSubJsonStruct

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1573 · function

```
FJsonStruct::FSubJsonStruct::FSubJsonStruct(int32 InSubVarInt=0,FStringView InSubVarString=TEXTVIEW (""))
```

AST · строки 1573–1577

```
1574 Инициализирует — : SubVarInt(InSubVarInt) , SubVarString(InSubVarString)
1576 Пустое тело функции.
```

<a id="sym-1449056"></a>

## FJsonStruct::JSON_SERIALIZE_MEMBERS_OF

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1590 · prototype

```
FJsonStruct::JSON_SERIALIZE_MEMBERS_OF(VarSerializable)
```

[Одноимённые определения макроса](macros.md#macro-715)

<a id="sym-1449057"></a>

## FromJson

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1597 · prototype

```
JsonStructTarget. FromJson(SourceJsonString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1449058"></a>

## FJsonStruct::FSubJsonStruct::FSubJsonStruct

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1616 · function

```
FJsonStruct::FSubJsonStruct::FSubJsonStruct(int32 InSubVarInt=0,FStringView InSubVarString=TEXTVIEW (""))
```

AST · строки 1616–1620

```
1617 Инициализирует — : SubVarInt(InSubVarInt) , SubVarString(InSubVarString)
1619 Пустое тело функции.
```

<a id="sym-1449059"></a>

## FromJson

Source/Runtime/Json/Private/Tests/JsonTests.cpp, строка 1640 · prototype

```
JsonStructTarget. FromJson(SourceJsonString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1449060"></a>

## REQUIRE

Source/Runtime/Json/Private/Tests/RapidJsonUtilsTests.cpp, строка 117 · prototype

```
REQUIRE(HasNullField (* Root,TEXT ("null")))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 43](symbols-1450.md#sym-1449004) · [строка 886](symbols-1450.md#sym-1449039) · [строка 956](symbols-1450.md#sym-1449042)

<a id="sym-1449061"></a>

## UE::JSON::Private::FJsonStringSet::Place

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 62 · prototype

```
UE::FSharedString UE::JSON::Private::FJsonStringSet::Place(FStringView Text)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448752)

<a id="sym-1449062"></a>

## UE::JSON::Private::FJsonStringSet::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 63 · prototype

```
SIZE_T UE::JSON::Private::FJsonStringSet::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448753)

<a id="sym-1449063"></a>

## UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::GetSetKey

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 68 · function

```
const UE::FSharedString & UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::GetSetKey(const UE::FSharedString & Element)
```

Границы Ctags · строки 68–71

```
70 Возвращает Element
```

<a id="sym-1449064"></a>

## UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::Matches

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 72 · function

```
bool UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::Matches(const UE::FSharedString & A,const UE::FSharedString & B)
```

AST · строки 72–75

```
74 Возвращает A.ToView().Equals(B.ToView(), ESearchCase::CaseSensitive)
```

<a id="sym-1449065"></a>

## UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::GetKeyHash

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 76 · prototype

```
uint32 UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::GetKeyHash(const UE::FSharedString & Key)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448754)

<a id="sym-1449066"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::GetOrAddStringSet

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 89 · function

```
TSharedPtr<UE::JSON::Private::FJsonStringSet> UE::JSON::Private::FJsonObjectSharedStringStorage::GetOrAddStringSet()
```

AST · строки 89–96

```
91 Если (!StringSet)
93   Записывает в StringSet значение MakeShared<UE::JSON::Private::FJsonStringSet>()
95 Возвращает StringSet
```

<a id="sym-1449067"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::FJsonObjectSharedStringStorage

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 102 · prototype

```
UE::JSON::Private::FJsonObjectSharedStringStorage::FJsonObjectSharedStringStorage()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449068"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::FJsonObjectSharedStringStorage

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 105 · prototype

```
UE::JSON::Private::FJsonObjectSharedStringStorage::FJsonObjectSharedStringStorage(TSharedPtr<UE::JSON::Private::FJsonStringSet> StringSet)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448755)

Комментарий исходника

```
Constructor taking a shared stringset that's shared with other json objects.
```

<a id="sym-1449069"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::GetStringSet

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 110 · function

```
TSharedPtr<UE::JSON::Private::FJsonStringSet> UE::JSON::Private::FJsonObjectSharedStringStorage::GetStringSet() const
```

AST · строки 110–113

```
112 Возвращает StringSet
```

<a id="sym-1449070"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 118 · function

```
SIZE_T UE::JSON::Private::FJsonObjectSharedStringStorage::GetMemoryFootprint() const
```

AST · строки 118–121

```
120 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1449071"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 124 · prototype

```
SIZE_T UE::JSON::Private::FJsonObjectSharedStringStorage::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448756)

Комментарий исходника

```
Helper to calculate allocated size of the Values map and its contents
```

<a id="sym-1449072"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 131 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetField(FStringView FieldName,const TSharedPtr<FJsonValue> & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448757)

Комментарий исходника

```
Sets the generic json value of the field with the specified name.
@param FieldName The name of the field to set.
@param Value The value to set.
```

<a id="sym-1449073"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 132 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetField(const ANSICHAR * FieldName,const TSharedPtr<FJsonValue> & Value)
```

AST · строки 132–135

```
134 Вызывает SetField(FString(FieldName), Value)
```

<a id="sym-1449074"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 142 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetNumberField(FStringView FieldName,double Number)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448758)

Комментарий исходника

```
Sets the number value of the field with the specified name.
@param FieldName The name of the field to set.
@param Value The value to set.
```

<a id="sym-1449075"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 143 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetNumberField(const ANSICHAR * FieldName,double Number)
```

AST · строки 143–146

```
145 Вызывает SetNumberField(FString(FieldName), Number)
```

<a id="sym-1449076"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 153 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const ANSICHAR * StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448759)

Комментарий исходника

```
Sets the string value of the field with the specified name.
@param FieldName The name of the field to set.
@param Value The value to set.
```

<a id="sym-1449077"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 154 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const TCHAR * StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448760)

<a id="sym-1449078"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 155 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const UTF8CHAR * StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448761)

<a id="sym-1449079"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 156 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,FString && StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448762)

<a id="sym-1449080"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 157 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const FString & StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448763)

<a id="sym-1449081"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 158 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,FUtf8String && StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448764)

<a id="sym-1449082"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 159 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const FUtf8String & StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448765)

<a id="sym-1449083"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 160 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const UE::FSharedString & StringValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448766)

<a id="sym-1449084"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 161 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,const ANSICHAR * StringValue)
```

AST · строки 161–164

```
163 Вызывает SetStringField(FString(FieldName), StringValue)
```

<a id="sym-1449085"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 165 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,const TCHAR * StringValue)
```

AST · строки 165–168

```
167 Вызывает SetStringField(FString(FieldName), StringValue)
```

<a id="sym-1449086"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 169 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,const UTF8CHAR * StringValue)
```

AST · строки 169–172

```
171 Вызывает SetStringField(FString(FieldName), StringValue)
```

<a id="sym-1449087"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 173 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,FString && StringValue)
```

AST · строки 173–176

```
175 Вызывает SetStringField(FString(FieldName), MoveTemp(StringValue))
```

<a id="sym-1449088"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 177 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,const FString & StringValue)
```

AST · строки 177–180

```
179 Вызывает SetStringField(FString(FieldName), CopyTemp(StringValue))
```

<a id="sym-1449089"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 181 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,FUtf8String && StringValue)
```

AST · строки 181–184

```
183 Вызывает SetStringField(FString(FieldName), MoveTemp(StringValue))
```

<a id="sym-1449090"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 185 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,const FUtf8String & StringValue)
```

AST · строки 185–188

```
187 Вызывает SetStringField(FString(FieldName), CopyTemp(StringValue))
```

<a id="sym-1449091"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 189 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(const ANSICHAR * FieldName,const UE::FSharedString & StringValue)
```

AST · строки 189–192

```
191 Вызывает SetStringField(FString(FieldName), CopyTemp(StringValue))
```

<a id="sym-1449092"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetBoolField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 199 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetBoolField(FStringView FieldName,bool InValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448767)

Комментарий исходника

```
Sets the bool value of the field with the specified name.
@param FieldName The name of the field to set.
@param Value The value to set.
```

<a id="sym-1449093"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetBoolField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 200 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetBoolField(const ANSICHAR * FieldName,bool InValue)
```

AST · строки 200–203

```
202 Вызывает SetBoolField(FString(FieldName), InValue)
```

<a id="sym-1449094"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 210 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField(FStringView FieldName,TArray<TSharedPtr<FJsonValue>> && Array)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448768)

Комментарий исходника

```
Sets the array value of the field with the specified name.
@param FieldName The name of the field to set.
@param Value The value to set.
```

<a id="sym-1449095"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 211 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField(FStringView FieldName,const TArray<TSharedPtr<FJsonValue>> & Array)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448769)

<a id="sym-1449096"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 212 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField(const ANSICHAR * FieldName,TArray<TSharedPtr<FJsonValue>> && Array)
```

AST · строки 212–215

```
214 Вызывает SetArrayField(FString(FieldName), MoveTemp(Array))
```

<a id="sym-1449097"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 216 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField(const ANSICHAR * FieldName,const TArray<TSharedPtr<FJsonValue>> & Array)
```

AST · строки 216–219

```
218 Вызывает SetArrayField(FString(FieldName), CopyTemp(Array))
```

<a id="sym-1449098"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 226 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField(FStringView FieldName,TSharedPtr<FJsonObject> && JsonObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448770)

Комментарий исходника

```
Sets the object value of the field with the specified name.
@param FieldName The name of the field to set.
@param Value The value to set.
```

<a id="sym-1449099"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 227 · prototype

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField(FStringView FieldName,const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448771)

<a id="sym-1449100"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 228 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField(const ANSICHAR * FieldName,TSharedPtr<FJsonObject> && JsonObject)
```

AST · строки 228–231

```
230 Вызывает SetObjectField(FString(FieldName), MoveTemp(JsonObject))
```

<a id="sym-1449101"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 232 · function

```
UE_REWRITE void UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField(const ANSICHAR * FieldName,const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 232–235

```
234 Вызывает SetObjectField(FString(FieldName), CopyTemp(JsonObject))
```

<a id="sym-1449102"></a>

## FJsonObject::GetField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 337 · function

```
TSharedPtr<FJsonValue> FJsonObject::GetField(FStringView FieldName) const
```

Возвращает результат GetField с аргументами FieldName, JsonType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает GetField(FieldName, JsonType)
```

<a id="sym-1449103"></a>

## FJsonObject::GetField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 341 · prototype

```
TSharedPtr<FJsonValue> FJsonObject::GetField(FStringView FieldName,EJson JsonType) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448773)

<a id="sym-1449104"></a>

## FJsonObject::GetFieldUntyped

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 346 · prototype

```
const TSharedPtr<FJsonValue> FJsonObject::GetFieldUntyped(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448772)

Комментарий исходника

```
Gets a shared pointer to a field by name, if it exists.
```

<a id="sym-1449105"></a>

## FJsonObject::TryGetField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 354 · prototype

```
TSharedPtr<FJsonValue> FJsonObject::TryGetField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448774)

Комментарий исходника

```
Attempts to get the field with the specified name.

@param FieldName The name of the field to get.
@return A pointer to the field, or nullptr if the field doesn't exist.
```

<a id="sym-1449106"></a>

## FJsonObject::HasField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 362 · prototype

```
bool FJsonObject::HasField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448775)

Комментарий исходника

```
Checks whether a field with the specified name exists in the object.

@param FieldName The name of the field to check.
@return true if the field exists, false otherwise.
```

<a id="sym-1449107"></a>

## FJsonObject::HasTypedField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 372 · function

```
bool FJsonObject::HasTypedField(FStringView FieldName) const
```

Возвращает результат HasTypedField с аргументами FieldName, JsonType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает HasTypedField(FieldName, JsonType)
```

<a id="sym-1449108"></a>

## FJsonObject::HasTypedField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 384 · prototype

```
bool FJsonObject::HasTypedField(FStringView FieldName,EJson JsonType) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448776)

Комментарий исходника

```
Checks whether a field with the specified name and type exists in the object.

@param JsonType The type of the field to check.
@param FieldName The name of the field to check.
@return true if the field exists, false otherwise.
```

<a id="sym-1449109"></a>

## FJsonObject::RemoveField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 391 · prototype

```
void FJsonObject::RemoveField(FStringView FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448777)

Комментарий исходника

```
Removes the field with the specified name.

@param FieldName The name of the field to remove.
```

<a id="sym-1449110"></a>

## FJsonObject::RemoveIf

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 396 · prototype

```
void FJsonObject::RemoveIf(TFunctionRef<bool (const FStringType &,TSharedPtr<const FJsonValue>)> Predicate)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448778)

Комментарий исходника

```
Removes all fields the predicate returns true for.
```

<a id="sym-1449111"></a>

## FJsonObject::GetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 406 · prototype

```
double FJsonObject::GetNumberField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448779)

Комментарий исходника

```
Gets the field with the specified name as a number.

Ensures that the field is present and is of type Json number.

@param FieldName The name of the field to get.
@return The field's value as a number.
```

<a id="sym-1449112"></a>

## FJsonObject::GetIntegerField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 411 · prototype

```
int32 FJsonObject::GetIntegerField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448780)

Комментарий исходника

```
Gets a numeric field and casts to an int32
```

<a id="sym-1449113"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 414 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,float & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448781)

Комментарий исходника

```
Get the field named FieldName as a number. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449114"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 417 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,double & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448782)

Комментарий исходника

```
Get the field named FieldName as a number. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449115"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 420 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int8 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448783)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within int8 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449116"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 423 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int16 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448784)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within int16 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449117"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 426 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int32 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448785)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within int32 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449118"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 429 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int64 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448786)

Комментарий исходника

```
Get the field named FieldName as a number. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449119"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 432 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint8 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448787)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within uint8 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449120"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 435 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint16 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448788)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within uint16 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449121"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 438 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint32 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448789)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within uint32 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449122"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 441 · prototype

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint64 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448790)

Комментарий исходника

```
Get the field named FieldName as a number, and makes sure it's within uint64 range. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449123"></a>

## FJsonObject::GetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 444 · prototype

```
FString FJsonObject::GetStringField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448791)

Комментарий исходника

```
Get the field named FieldName as a string.
```

<a id="sym-1449124"></a>

## FJsonObject::GetUtf8StringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 447 · prototype

```
FUtf8String FJsonObject::GetUtf8StringField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448792)

Комментарий исходника

```
Get the field named FieldName as a UTF8 string.
```

<a id="sym-1449125"></a>

## FJsonObject::TryGetStringField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 450 · prototype

```
bool FJsonObject::TryGetStringField(FStringView FieldName,FString & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448793)

Комментарий исходника

```
Get the field named FieldName as a string. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449126"></a>

## FJsonObject::TryGetStringArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 453 · prototype

```
bool FJsonObject::TryGetStringArrayField(FStringView FieldName,TArray<FString> & OutArray) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448794)

Комментарий исходника

```
Get the field named FieldName as an array of strings. Returns false if it doesn't exist or any member cannot be converted.
```

<a id="sym-1449127"></a>

## FJsonObject::TryGetEnumArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 457 · function

```
bool FJsonObject::TryGetEnumArrayField(FStringView FieldName,TArray<TEnum> & OutArray) const
```

AST · строки 457–475

```
459 Объявляет — TArray<FString> Strings;
460 Если (!TryGetStringArrayField(FieldName, Strings))
462   Возвращает false
465 Вызывает OutArray.Empty()
466 Перебор — for (const FString& String : Strings)
468   Объявляет — TEnum Value;
469   Если (LexTryParseString(Value, *String))
471     Вызывает OutArray.Add(Value)
474 Возвращает true
```

<a id="sym-1449128"></a>

## FJsonObject::GetBoolField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 485 · prototype

```
bool FJsonObject::GetBoolField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448795)

Комментарий исходника

```
Gets the field with the specified name as a boolean.

Ensures that the field is present and is of type Json number.

@param FieldName The name of the field to get.
@return The field's value as a boolean.
```

<a id="sym-1449129"></a>

## FJsonObject::TryGetBoolField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 488 · prototype

```
bool FJsonObject::TryGetBoolField(FStringView FieldName,bool & OutBool) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448796)

Комментарий исходника

```
Get the field named FieldName as a string. Returns false if it doesn't exist or cannot be converted.
```

<a id="sym-1449130"></a>

## FJsonObject::GetArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 491 · prototype

```
const TArray<TSharedPtr<FJsonValue>> & FJsonObject::GetArrayField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448797)

Комментарий исходника

```
Get the field named FieldName as an array.
```

<a id="sym-1449131"></a>

## FJsonObject::TryGetArrayField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 494 · prototype

```
bool FJsonObject::TryGetArrayField(FStringView FieldName,const TArray<TSharedPtr<FJsonValue>> * & OutArray) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448798)

Комментарий исходника

```
Try to get the field named FieldName as an array, or return false if it's another type
```

<a id="sym-1449132"></a>

## FJsonObject::GetObjectField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 504 · prototype

```
const TSharedPtr<FJsonObject> & FJsonObject::GetObjectField(FStringView FieldName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448799)

Комментарий исходника

```
Gets the field with the specified name as a Json object.

Ensures that the field is present and is of type Json object.

@param FieldName The name of the field to get.
@return The field's value as a Json object.
```

<a id="sym-1449133"></a>

## FJsonObject::TryGetObjectField

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 507 · prototype

```
bool FJsonObject::TryGetObjectField(FStringView FieldName,const TSharedPtr<FJsonObject> * & OutObject) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448800)

Комментарий исходника

```
Try to get the field named FieldName as an object, or return false if it's another type
```

<a id="sym-1449134"></a>

## FJsonObject::Duplicate

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 509 · prototype

```
void FJsonObject::Duplicate(const TSharedPtr<const FJsonObject> & Source,const TSharedPtr<FJsonObject> & Dest)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448801)

<a id="sym-1449135"></a>

## FJsonObject::Duplicate

Source/Runtime/Json/Public/Dom/JsonObject.h, строка 510 · prototype

```
void FJsonObject::Duplicate(const TSharedPtr<FJsonObject> & Source,TSharedPtr<FJsonObject> & Dest)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448802)

<a id="sym-1449136"></a>

## FJsonValue::AsNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 26 · prototype

```
double FJsonValue::AsNumber() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448805)

Комментарий исходника

```
Returns this value as a double, logging an error and returning zero if this is not an Json Number
```

<a id="sym-1449137"></a>

## FJsonValue::AsString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 29 · prototype

```
FString FJsonValue::AsString() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448806)

Комментарий исходника

```
Returns this value as a string, logging an error and returning an empty string if not possible
```

<a id="sym-1449138"></a>

## FJsonValue::AsUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 32 · prototype

```
FUtf8String FJsonValue::AsUtf8String() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448807)

Комментарий исходника

```
Returns this value as a utf8 string, logging an error and returning an empty string if not possible
```

<a id="sym-1449139"></a>

## FJsonValue::AsBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 35 · prototype

```
bool FJsonValue::AsBool() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448808)

Комментарий исходника

```
Returns this value as a boolean, logging an error and returning false if not possible
```

<a id="sym-1449140"></a>

## FJsonValue::AsArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 38 · prototype

```
const TArray<TSharedPtr<FJsonValue>> & FJsonValue::AsArray() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448809)

Комментарий исходника

```
Returns this value as an array, logging an error and returning an empty array reference if not possible
```

<a id="sym-1449141"></a>

## FJsonValue::AsObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 41 · prototype

```
const TSharedPtr<FJsonObject> & FJsonValue::AsObject() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448810)

Комментарий исходника

```
Returns this value as an object, throwing an error if this is not an Json Object
```

<a id="sym-1449142"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 44 · prototype

```
bool FJsonValue::TryGetNumber(double & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448814)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449143"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 47 · prototype

```
bool FJsonValue::TryGetNumber(float & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448815)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449144"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 50 · prototype

```
bool FJsonValue::TryGetNumber(int8 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448820)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449145"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 53 · prototype

```
bool FJsonValue::TryGetNumber(int16 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448821)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449146"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 56 · prototype

```
bool FJsonValue::TryGetNumber(int32 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448822)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449147"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 59 · prototype

```
bool FJsonValue::TryGetNumber(int64 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448823)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449148"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 62 · prototype

```
bool FJsonValue::TryGetNumber(uint8 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448816)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449149"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 65 · prototype

```
bool FJsonValue::TryGetNumber(uint16 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448817)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449150"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 68 · prototype

```
bool FJsonValue::TryGetNumber(uint32 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448818)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449151"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 71 · prototype

```
bool FJsonValue::TryGetNumber(uint64 & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448819)

Комментарий исходника

```
Tries to convert this value to a number, returning false if not possible
```

<a id="sym-1449152"></a>

## FJsonValue::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 74 · prototype

```
bool FJsonValue::TryGetString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448824)

Комментарий исходника

```
Tries to convert this value to a string, returning false if not possible
```

<a id="sym-1449153"></a>

## FJsonValue::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 77 · prototype

```
bool FJsonValue::TryGetUtf8String(FUtf8String & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448825)

Комментарий исходника

```
Tries to convert this value to a utf8 string, returning false if not possible
```

<a id="sym-1449154"></a>

## FJsonValue::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 80 · prototype

```
bool FJsonValue::TryGetBool(bool & OutBool) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448826)

Комментарий исходника

```
Tries to convert this value to a bool, returning false if not possible
```

<a id="sym-1449155"></a>

## FJsonValue::TryGetArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 83 · prototype

```
bool FJsonValue::TryGetArray(const TArray<TSharedPtr<FJsonValue>> * & OutArray) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448827)

Комментарий исходника

```
Tries to convert this value to an array, returning false if not possible
```

<a id="sym-1449156"></a>

## FJsonValue::TryGetArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 86 · prototype

```
bool FJsonValue::TryGetArray(TArray<TSharedPtr<FJsonValue>> * & OutArray)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448828)

Комментарий исходника

```
Tries to convert this value to an array, returning false if not possible
```

<a id="sym-1449157"></a>

## FJsonValue::TryGetObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 89 · prototype

```
bool FJsonValue::TryGetObject(const TSharedPtr<FJsonObject> * & Object) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448829)

Комментарий исходника

```
Tries to convert this value to an object, returning false if not possible
```

<a id="sym-1449158"></a>

## FJsonValue::TryGetObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 92 · prototype

```
bool FJsonValue::TryGetObject(TSharedPtr<FJsonObject> * & Object)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448830)

Комментарий исходника

```
Tries to convert this value to an object, returning false if not possible
```

<a id="sym-1449159"></a>

## FJsonValue::PreferStringRepresentation

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 95 · prototype

```
bool FJsonValue::PreferStringRepresentation() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448831)

Комментарий исходника

```
Returns whether or not a caller should prefer a string representation of the value, rather than the natural JSON type
```

<a id="sym-1449160"></a>

## FJsonValue::IsNull

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 98 · function

```
bool FJsonValue::IsNull() const
```

AST · строки 98–101

```
100 Возвращает Type == EJson::Null || Type == EJson::None
```

<a id="sym-1449161"></a>

## FJsonValue::AsArgumentType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 104 · function

```
void FJsonValue::AsArgumentType(double & Value)
```

AST · строки 104–107

```
106 Записывает в Value значение AsNumber()
```

<a id="sym-1449162"></a>

## FJsonValue::AsArgumentType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 109 · function

```
void FJsonValue::AsArgumentType(FString & Value)
```

AST · строки 109–112

```
111 Записывает в Value значение AsString()
```

<a id="sym-1449163"></a>

## FJsonValue::AsArgumentType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 114 · function

```
void FJsonValue::AsArgumentType(bool & Value)
```

AST · строки 114–117

```
116 Записывает в Value значение AsBool()
```

<a id="sym-1449164"></a>

## FJsonValue::AsArgumentType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 119 · function

```
void FJsonValue::AsArgumentType(TArray<TSharedPtr<FJsonValue>> & Value)
```

AST · строки 119–122

```
121 Записывает в Value значение AsArray()
```

<a id="sym-1449165"></a>

## FJsonValue::AsArgumentType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 123 · function

```
void FJsonValue::AsArgumentType(TSharedPtr<FJsonObject> & Value)
```

AST · строки 123–126

```
125 Записывает в Value значение AsObject()
```

<a id="sym-1449166"></a>

## FJsonValue::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 132 · prototype

```
SIZE_T FJsonValue::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448832)

Комментарий исходника

```
Returns the memory footprint for this object in Bytes, including sizeof(*this) and allocated memory.
All children should implement this so their memory layout is properly accounted for
```

<a id="sym-1449167"></a>

## FJsonValue::Duplicate

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 136 · prototype

```
TSharedPtr<FJsonValue> FJsonValue::Duplicate(const TSharedPtr<const FJsonValue> & Src)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448835)

<a id="sym-1449168"></a>

## FJsonValue::Duplicate

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 137 · prototype

```
TSharedPtr<FJsonValue> FJsonValue::Duplicate(const TSharedPtr<FJsonValue> & Src)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448836)

<a id="sym-1449169"></a>

## FJsonValue::CompareEqual

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 139 · prototype

```
bool FJsonValue::CompareEqual(const FJsonValue & Lhs,const FJsonValue & Rhs)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448833)

<a id="sym-1449170"></a>

## FJsonValue::FJsonValue

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 144 · prototype

```
FJsonValue FJsonValue::FJsonValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1449171"></a>

## FJsonValue::~FJsonValue

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 145 · prototype

```
FJsonValue::~FJsonValue()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448804)

<a id="sym-1449172"></a>

## FJsonValue::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 147 · prototype

```
FString FJsonValue::GetType() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449173"></a>

## FJsonValue::ErrorMessage

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 149 · prototype

```
void FJsonValue::ErrorMessage(const FString & InType) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448837)

<a id="sym-1449174"></a>

## operator ==

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 151 · function

```
bool operator ==(const FJsonValue & Lhs,const FJsonValue & Rhs)
```

Возвращает результат FJsonValue::CompareEqual с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FJsonValue::CompareEqual(Lhs, Rhs)
```

<a id="sym-1449175"></a>

## operator !=

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 156 · function

```
bool operator !=(const FJsonValue & Lhs,const FJsonValue & Rhs)
```

AST · строки 156–159

```
158 Возвращает !FJsonValue::CompareEqual(Lhs, Rhs)
```

<a id="sym-1449176"></a>

## TJsonValueString::TJsonValueString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 167 · prototype

```
TJsonValueString::TJsonValueString(const TString<CharType> & InString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449257)

<a id="sym-1449177"></a>

## TJsonValueString::TJsonValueString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 168 · prototype

```
TJsonValueString::TJsonValueString(TString<CharType> && InString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449258)

<a id="sym-1449178"></a>

## TJsonValueString::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 170 · prototype

```
bool TJsonValueString::TryGetString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449259)

<a id="sym-1449179"></a>

## TJsonValueString::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 171 · prototype

```
bool TJsonValueString::TryGetUtf8String(FUtf8String & OutString) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449260)

<a id="sym-1449180"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 172 · prototype

```
bool TJsonValueString::TryGetNumber(double & OutDouble) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449261)

<a id="sym-1449181"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 173 · prototype

```
bool TJsonValueString::TryGetNumber(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449262)

<a id="sym-1449182"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 174 · prototype

```
bool TJsonValueString::TryGetNumber(uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449263)

<a id="sym-1449183"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 175 · prototype

```
bool TJsonValueString::TryGetNumber(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449264)

<a id="sym-1449184"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 176 · prototype

```
bool TJsonValueString::TryGetNumber(uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449265)

<a id="sym-1449185"></a>

## TJsonValueString::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 177 · prototype

```
bool TJsonValueString::TryGetBool(bool & OutBool) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449266)

<a id="sym-1449186"></a>

## TJsonValueString::IsEmpty

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 180 · function

```
bool TJsonValueString::IsEmpty() const
```

Возвращает результат Value.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает Value.IsEmpty()
```

<a id="sym-1449187"></a>

## TJsonValueString::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 185 · prototype

```
SIZE_T TJsonValueString::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449267)

<a id="sym-1449188"></a>

## TJsonValueString::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 190 · prototype

```
FString TJsonValueString::GetType() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449268)

<a id="sym-1449189"></a>

## TJsonValueString::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 193 · prototype

```
SIZE_T TJsonValueString::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449269)

Комментарий исходника

```
Helper to calculate allocated size of the Value string
```

<a id="sym-1449190"></a>

## FJsonValueNumber::FJsonValueNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 202 · prototype

```
FJsonValueNumber::FJsonValueNumber(double InNumber)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448838)

<a id="sym-1449191"></a>

## FJsonValueNumber::~FJsonValueNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 203 · prototype

```
FJsonValueNumber::~FJsonValueNumber()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448839)

<a id="sym-1449192"></a>

## FJsonValueNumber::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 205 · prototype

```
bool FJsonValueNumber::TryGetNumber(double & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448840)

<a id="sym-1449193"></a>

## FJsonValueNumber::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 206 · prototype

```
bool FJsonValueNumber::TryGetBool(bool & OutBool) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448841)

<a id="sym-1449194"></a>

## FJsonValueNumber::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 207 · prototype

```
bool FJsonValueNumber::TryGetString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448842)

<a id="sym-1449195"></a>

## FJsonValueNumber::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 208 · prototype

```
bool FJsonValueNumber::TryGetUtf8String(FUtf8String & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448843)

<a id="sym-1449196"></a>

## FJsonValueNumber::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 209 · prototype

```
SIZE_T FJsonValueNumber::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448844)

<a id="sym-1449197"></a>

## FJsonValueNumber::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 214 · prototype

```
FString FJsonValueNumber::GetType() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448845)

<a id="sym-1449198"></a>

## TJsonValueNumberString::TJsonValueNumberString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 222 · prototype

```
TJsonValueNumberString::TJsonValueNumberString(const TString<CharType> & InString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449272)

<a id="sym-1449199"></a>

## TJsonValueNumberString::TJsonValueNumberString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 223 · prototype

```
TJsonValueNumberString::TJsonValueNumberString(TString<CharType> && InString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449273)

<a id="sym-1449200"></a>

## TJsonValueNumberString::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 225 · prototype

```
bool TJsonValueNumberString::TryGetString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449274)

<a id="sym-1449201"></a>

## TJsonValueNumberString::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 226 · prototype

```
bool TJsonValueNumberString::TryGetUtf8String(FUtf8String & OutString) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449275)

<a id="sym-1449202"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 227 · prototype

```
bool TJsonValueNumberString::TryGetNumber(double & OutDouble) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449276)

<a id="sym-1449203"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 228 · prototype

```
bool TJsonValueNumberString::TryGetNumber(float & OutDouble) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449277)

<a id="sym-1449204"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 229 · prototype

```
bool TJsonValueNumberString::TryGetNumber(int8 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449278)

<a id="sym-1449205"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 230 · prototype

```
bool TJsonValueNumberString::TryGetNumber(int16 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449279)

<a id="sym-1449206"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 231 · prototype

```
bool TJsonValueNumberString::TryGetNumber(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449280)

<a id="sym-1449207"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 232 · prototype

```
bool TJsonValueNumberString::TryGetNumber(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449281)

<a id="sym-1449208"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 233 · prototype

```
bool TJsonValueNumberString::TryGetNumber(uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449282)

<a id="sym-1449209"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 234 · prototype

```
bool TJsonValueNumberString::TryGetNumber(uint16 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449283)

<a id="sym-1449210"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 235 · prototype

```
bool TJsonValueNumberString::TryGetNumber(uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449284)

<a id="sym-1449211"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 236 · prototype

```
bool TJsonValueNumberString::TryGetNumber(uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449285)

<a id="sym-1449212"></a>

## TJsonValueNumberString::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 237 · prototype

```
bool TJsonValueNumberString::TryGetBool(bool & OutBool) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449286)

<a id="sym-1449213"></a>

## TJsonValueNumberString::PreferStringRepresentation

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 238 · prototype

```
bool TJsonValueNumberString::PreferStringRepresentation() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449287)

<a id="sym-1449214"></a>

## TJsonValueNumberString::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 239 · prototype

```
SIZE_T TJsonValueNumberString::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449288)

<a id="sym-1449215"></a>

## TJsonValueNumberString::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 244 · prototype

```
FString TJsonValueNumberString::GetType() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449289)

<a id="sym-1449216"></a>

## TJsonValueNumberString::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 247 · prototype

```
SIZE_T TJsonValueNumberString::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449290)

Комментарий исходника

```
Helper to calculate allocated size of the Value string
```

<a id="sym-1449217"></a>

## FJsonValueBoolean::FJsonValueBoolean

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 256 · prototype

```
FJsonValueBoolean::FJsonValueBoolean(bool InBool)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448846)

<a id="sym-1449218"></a>

## FJsonValueBoolean::~FJsonValueBoolean

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 257 · prototype

```
FJsonValueBoolean::~FJsonValueBoolean()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448847)

<a id="sym-1449219"></a>

## FJsonValueBoolean::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 259 · prototype

```
bool FJsonValueBoolean::TryGetNumber(double & OutNumber) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448848)

<a id="sym-1449220"></a>

## FJsonValueBoolean::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 260 · prototype

```
bool FJsonValueBoolean::TryGetBool(bool & OutBool) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448849)

<a id="sym-1449221"></a>

## FJsonValueBoolean::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 261 · prototype

```
bool FJsonValueBoolean::TryGetString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448850)

<a id="sym-1449222"></a>

## FJsonValueBoolean::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 262 · prototype

```
bool FJsonValueBoolean::TryGetUtf8String(FUtf8String & OutString) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448851)

<a id="sym-1449223"></a>

## FJsonValueBoolean::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 263 · prototype

```
SIZE_T FJsonValueBoolean::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448852)

<a id="sym-1449224"></a>

## FJsonValueBoolean::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 268 · prototype

```
FString FJsonValueBoolean::GetType() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448853)

<a id="sym-1449225"></a>

## FJsonValueArray::FJsonValueArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 275 · prototype

```
FJsonValueArray::FJsonValueArray(const TArray<TSharedPtr<FJsonValue>> & InArray)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448854)

<a id="sym-1449226"></a>

## FJsonValueArray::FJsonValueArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 276 · prototype

```
FJsonValueArray::FJsonValueArray(TArray<TSharedPtr<FJsonValue>> && InArray)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448855)

<a id="sym-1449227"></a>

## FJsonValueArray::~FJsonValueArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 277 · prototype

```
FJsonValueArray::~FJsonValueArray()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448856)

<a id="sym-1449228"></a>

## FJsonValueArray::TryGetArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 279 · prototype

```
bool FJsonValueArray::TryGetArray(const TArray<TSharedPtr<FJsonValue>> * & OutArray) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448857)

<a id="sym-1449229"></a>

## FJsonValueArray::TryGetArray

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 280 · prototype

```
bool FJsonValueArray::TryGetArray(TArray<TSharedPtr<FJsonValue>> * & OutArray)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448858)

<a id="sym-1449230"></a>

## FJsonValueArray::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 281 · prototype

```
SIZE_T FJsonValueArray::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448859)

<a id="sym-1449231"></a>

## FJsonValueArray::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 286 · prototype

```
FString FJsonValueArray::GetType() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448861)

<a id="sym-1449232"></a>

## FJsonValueArray::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 288 · prototype

```
SIZE_T FJsonValueArray::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448860)

Комментарий исходника

```
Helper to calculate allocated size of the Value array and its contents
```

<a id="sym-1449233"></a>

## FJsonValueObject::FJsonValueObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 296 · prototype

```
FJsonValueObject::FJsonValueObject(TSharedPtr<FJsonObject> InObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448862)

<a id="sym-1449234"></a>

## FJsonValueObject::~FJsonValueObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 297 · prototype

```
FJsonValueObject::~FJsonValueObject()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448863)

<a id="sym-1449235"></a>

## FJsonValueObject::TryGetObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 299 · prototype

```
bool FJsonValueObject::TryGetObject(const TSharedPtr<FJsonObject> * & OutObject) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448864)

<a id="sym-1449236"></a>

## FJsonValueObject::TryGetObject

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 300 · prototype

```
bool FJsonValueObject::TryGetObject(TSharedPtr<FJsonObject> * & OutObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448865)

<a id="sym-1449237"></a>

## FJsonValueObject::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 301 · prototype

```
SIZE_T FJsonValueObject::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448866)

<a id="sym-1449238"></a>

## FJsonValueObject::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 305 · prototype

```
FString FJsonValueObject::GetType() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448868)

<a id="sym-1449239"></a>

## FJsonValueObject::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 307 · prototype

```
SIZE_T FJsonValueObject::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448867)

Комментарий исходника

```
Helper to calculate allocated size of the Value object and its contents
```

<a id="sym-1449240"></a>

## FJsonValueNull::FJsonValueNull

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 315 · prototype

```
FJsonValueNull::FJsonValueNull()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448869)

<a id="sym-1449241"></a>

## FJsonValueNull::~FJsonValueNull

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 316 · prototype

```
FJsonValueNull::~FJsonValueNull()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448870)

<a id="sym-1449242"></a>

## FJsonValueNull::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 318 · prototype

```
SIZE_T FJsonValueNull::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448871)

<a id="sym-1449243"></a>

## FJsonValueNull::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 321 · prototype

```
FString FJsonValueNull::GetType() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448872)

<a id="sym-1449244"></a>

## UE::Json::ToSimpleJsonVariant

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 328 · function

```
JsonSimpleValueVariant UE::Json::ToSimpleJsonVariant(const T & InSimpleValue)
```

AST · строки 328–339

```
330 Операция — using InSimpleValueType = std::decay_t<decltype(InSimpleValue)>;
331 Если (std::is_same_v<InSimpleValueType, bool> || std::is_same_v<InSimpleValueType, FString>)
333   Возвращает JsonSimpleValueVariant(TInPlaceType<T>(), InSimpleValue)
335 Иначе
337   Возвращает JsonSimpleValueVariant(TInPlaceType<JsonNumberValueVariants>(), JsonNumberValueVariants(TInPlaceType<T>(), InSimpleValue))
```

<a id="sym-1449245"></a>

## UE::Json::ToSimpleJsonVariant

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 341 · prototype

```
JsonSimpleValueVariant UE::Json::ToSimpleJsonVariant(const FJsonValue & InJsonValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448873)

<a id="sym-1449246"></a>

## ToString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 345 · prototype

```
FString ToString(const JsonNumberValueVariants & InNumberVariant)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448876)

<a id="sym-1449247"></a>

## operator ==

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 348 · prototype

```
bool operator ==(const JsonSimpleValueVariant & Lhs,const JsonSimpleValueVariant & Rhs)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448880)

Комментарий исходника

```
Global operators
```

<a id="sym-1449248"></a>

## operator ==

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 349 · prototype

```
bool operator ==(const JsonNumberValueVariants & Lhs,const JsonNumberValueVariants & Rhs)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448878)

<a id="sym-1449249"></a>

## operator ==

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 350 · prototype

```
bool operator ==(const JsonNumberValueVariants & Lhs,const FString & Rhs)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448874)

<a id="sym-1449250"></a>

## operator ==

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 355 · function

```
bool operator ==(const FString & Lhs,const JsonNumberValueVariants & Rhs)
```

Результат определяет оператор == для левого операнда Rhs и правого операнда Lhs.

AST · строки 355–358

```
357 Возвращает Rhs == Lhs
```

<a id="sym-1449251"></a>

## operator !=

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 360 · function

```
bool operator !=(const JsonNumberValueVariants & Lhs,const FString & Rhs)
```

AST · строки 360–363

```
362 Возвращает !(Lhs == Rhs)
```

<a id="sym-1449252"></a>

## operator !=

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 365 · function

```
bool operator !=(const FString & Lhs,const JsonNumberValueVariants & Rhs)
```

AST · строки 365–368

```
367 Возвращает !(Lhs == Rhs)
```

<a id="sym-1449253"></a>

## operator !=

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 370 · function

```
bool operator !=(const JsonNumberValueVariants & Lhs,const JsonNumberValueVariants & Rhs)
```

AST · строки 370–373

```
372 Возвращает !(Lhs == Rhs)
```

<a id="sym-1449254"></a>

## operator !=

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 375 · function

```
bool operator !=(const JsonSimpleValueVariant & Lhs,const JsonSimpleValueVariant & Rhs)
```

AST · строки 375–378

```
377 Возвращает !(Lhs == Rhs)
```

<a id="sym-1449255"></a>

## __anon319db32b0111::TJsonValueStringType::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 392 · function

```
FString __anon319db32b0111::TJsonValueStringType::GetType()
```

Возвращает результат TEXT с аргументами "String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает TEXT("String")
```

<a id="sym-1449256"></a>

## __anon319db32b0111::TJsonValueStringType::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 401 · function

```
FString __anon319db32b0111::TJsonValueStringType::GetType()
```

Возвращает результат TEXT с аргументами "Utf8String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает TEXT("Utf8String")
```

<a id="sym-1449257"></a>

## TJsonValueString::TJsonValueString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 409 · function

```
TJsonValueString::TJsonValueString(const TString<CharType> & InString)
```

AST · строки 409–413

```
410 Инициализирует — : Value(InString)
412 Записывает в Type значение EJson::String
```

<a id="sym-1449258"></a>

## TJsonValueString::TJsonValueString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 416 · function

```
TJsonValueString::TJsonValueString(TString<CharType> && InString)
```

AST · строки 416–420

```
417 Инициализирует — : Value(MoveTemp(InString))
419 Записывает в Type значение EJson::String
```

<a id="sym-1449259"></a>

## TJsonValueString::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 423 · function

```
bool TJsonValueString::TryGetString(FString & OutString) const
```

AST · строки 423–434

```
425 Если (std::is_same_v<FString, TString<CharType>>)
427   Записывает в OutString значение Value
429 Иначе
431   Записывает в OutString значение FString(Value)
433 Возвращает true
```

<a id="sym-1449260"></a>

## TJsonValueString::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 437 · function

```
bool TJsonValueString::TryGetUtf8String(FUtf8String & OutString) const
```

AST · строки 437–448

```
439 Если (std::is_same_v<FUtf8String, TString<CharType>>)
441   Записывает в OutString значение Value
443 Иначе
445   Записывает в OutString значение FUtf8String(Value)
447 Возвращает true
```

<a id="sym-1449261"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 451 · function

```
bool TJsonValueString::TryGetNumber(double & OutDouble) const
```

AST · строки 451–462

```
453 Если (Value.IsNumeric())
455   Записывает в OutDouble значение TCString<CharType>::Atod(*Value)
456   Возвращает true
458 Иначе
460   Возвращает false
```

<a id="sym-1449262"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 465 · function

```
bool TJsonValueString::TryGetNumber(int32 & OutValue) const
```

AST · строки 465–469

```
467 Вызывает LexFromString(OutValue, *Value)
468 Возвращает true
```

<a id="sym-1449263"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 472 · function

```
bool TJsonValueString::TryGetNumber(uint32 & OutValue) const
```

AST · строки 472–476

```
474 Вызывает LexFromString(OutValue, *Value)
475 Возвращает true
```

<a id="sym-1449264"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 479 · function

```
bool TJsonValueString::TryGetNumber(int64 & OutValue) const
```

AST · строки 479–483

```
481 Вызывает LexFromString(OutValue, *Value)
482 Возвращает true
```

<a id="sym-1449265"></a>

## TJsonValueString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 486 · function

```
bool TJsonValueString::TryGetNumber(uint64 & OutValue) const
```

AST · строки 486–490

```
488 Вызывает LexFromString(OutValue, *Value)
489 Возвращает true
```

<a id="sym-1449266"></a>

## TJsonValueString::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 493 · function

```
bool TJsonValueString::TryGetBool(bool & OutBool) const
```

AST · строки 493–497

```
495 Записывает в OutBool значение Value.ToBool()
496 Возвращает true
```

<a id="sym-1449267"></a>

## TJsonValueString::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 500 · function

```
SIZE_T TJsonValueString::GetMemoryFootprint() const
```

AST · строки 500–503

```
502 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1449268"></a>

## TJsonValueString::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 506 · function

```
FString TJsonValueString::GetType() const
```

AST · строки 506–509

```
508 Возвращает TJsonValueStringType<CharType>::GetType()
```

<a id="sym-1449269"></a>

## TJsonValueString::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 512 · function

```
SIZE_T TJsonValueString::GetAllocatedSize() const
```

Возвращает результат Value.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает Value.GetAllocatedSize()
```

<a id="sym-1449270"></a>

## __anon319db32b0211::TJsonValueNumberType::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 528 · function

```
FString __anon319db32b0211::TJsonValueNumberType::GetType()
```

Возвращает результат TEXT с аргументами "NumberString". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает TEXT("NumberString")
```

<a id="sym-1449271"></a>

## __anon319db32b0211::TJsonValueNumberType::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 537 · function

```
FString __anon319db32b0211::TJsonValueNumberType::GetType()
```

Возвращает результат TEXT с аргументами "Utf8NumberString". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает TEXT("Utf8NumberString")
```

<a id="sym-1449272"></a>

## TJsonValueNumberString::TJsonValueNumberString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 545 · function

```
TJsonValueNumberString::TJsonValueNumberString(const TString<CharType> & InString)
```

AST · строки 545–549

```
546 Инициализирует — : Value(InString)
548 Записывает в Type значение EJson::Number
```

<a id="sym-1449273"></a>

## TJsonValueNumberString::TJsonValueNumberString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 552 · function

```
TJsonValueNumberString::TJsonValueNumberString(TString<CharType> && InString)
```

AST · строки 552–556

```
553 Инициализирует — : Value(MoveTemp(InString))
555 Записывает в Type значение EJson::Number
```

<a id="sym-1449274"></a>

## TJsonValueNumberString::TryGetString

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 559 · function

```
bool TJsonValueNumberString::TryGetString(FString & OutString) const
```

AST · строки 559–570

```
561 Если (std::is_same_v<FString, TString<CharType>>)
563   Записывает в OutString значение Value
565 Иначе
567   Записывает в OutString значение FString(Value)
569 Возвращает true
```

<a id="sym-1449275"></a>

## TJsonValueNumberString::TryGetUtf8String

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 573 · function

```
bool TJsonValueNumberString::TryGetUtf8String(FUtf8String & OutString) const
```

AST · строки 573–584

```
575 Если (std::is_same_v<FUtf8String, TString<CharType>>)
577   Записывает в OutString значение Value
579 Иначе
581   Записывает в OutString значение FUtf8String(Value)
583 Возвращает true
```

<a id="sym-1449276"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 587 · function

```
bool TJsonValueNumberString::TryGetNumber(double & OutDouble) const
```

Возвращает результат LexTryParseString с аргументами OutDouble, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает LexTryParseString(OutDouble, *Value)
```

<a id="sym-1449277"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 593 · function

```
bool TJsonValueNumberString::TryGetNumber(float & OutDouble) const
```

Возвращает результат LexTryParseString с аргументами OutDouble, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает LexTryParseString(OutDouble, *Value)
```

<a id="sym-1449278"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 599 · function

```
bool TJsonValueNumberString::TryGetNumber(int8 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449279"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 605 · function

```
bool TJsonValueNumberString::TryGetNumber(int16 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449280"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 611 · function

```
bool TJsonValueNumberString::TryGetNumber(int32 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449281"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 617 · function

```
bool TJsonValueNumberString::TryGetNumber(int64 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449282"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 623 · function

```
bool TJsonValueNumberString::TryGetNumber(uint8 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449283"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 629 · function

```
bool TJsonValueNumberString::TryGetNumber(uint16 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449284"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 635 · function

```
bool TJsonValueNumberString::TryGetNumber(uint32 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449285"></a>

## TJsonValueNumberString::TryGetNumber

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 641 · function

```
bool TJsonValueNumberString::TryGetNumber(uint64 & OutValue) const
```

Возвращает результат LexTryParseString с аргументами OutValue, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает LexTryParseString(OutValue, *Value)
```

<a id="sym-1449286"></a>

## TJsonValueNumberString::TryGetBool

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 647 · function

```
bool TJsonValueNumberString::TryGetBool(bool & OutBool) const
```

AST · строки 647–651

```
649 Записывает в OutBool значение Value.ToBool()
650 Возвращает true
```

<a id="sym-1449287"></a>

## TJsonValueNumberString::PreferStringRepresentation

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 654 · function

```
bool TJsonValueNumberString::PreferStringRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 654–657

```
656 Возвращает true
```

<a id="sym-1449288"></a>

## TJsonValueNumberString::GetMemoryFootprint

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 660 · function

```
SIZE_T TJsonValueNumberString::GetMemoryFootprint() const
```

AST · строки 660–663

```
662 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1449289"></a>

## TJsonValueNumberString::GetType

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 666 · function

```
FString TJsonValueNumberString::GetType() const
```

AST · строки 666–669

```
668 Возвращает TJsonValueNumberType<CharType>::GetType()
```

<a id="sym-1449290"></a>

## TJsonValueNumberString::GetAllocatedSize

Source/Runtime/Json/Public/Dom/JsonValue.h, строка 672 · function

```
SIZE_T TJsonValueNumberString::GetAllocatedSize() const
```

Возвращает результат Value.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает Value.GetAllocatedSize()
```

<a id="sym-1449291"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Json/Public/JsonGlobals.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogJson,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1449292"></a>

## UE::Json::ConvertRapidJsonToSharedJsonValue

Source/Runtime/Json/Public/JsonUtils/JsonConversion.h, строка 17 · prototype

```
TSharedPtr<FJsonValue> UE::Json::ConvertRapidJsonToSharedJsonValue(const FValue & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448889)

Комментарий исходника

```
Converts from a RapidJSON value to a shared json value
```

<a id="sym-1449293"></a>

## UE::Json::ConvertRapidJsonToSharedJsonObject

Source/Runtime/Json/Public/JsonUtils/JsonConversion.h, строка 22 · prototype

```
TSharedPtr<FJsonObject> UE::Json::ConvertRapidJsonToSharedJsonObject(FConstObject Object)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448890)

Комментарий исходника

```
Converts from a RapidJSON object to a shared json object
```

<a id="sym-1449294"></a>

## UE::Json::ConvertSharedJsonToRapidJsonDocument

Source/Runtime/Json/Public/JsonUtils/JsonConversion.h, строка 27 · prototype

```
TOptional<FDocument> UE::Json::ConvertSharedJsonToRapidJsonDocument(const FJsonObject & SrcObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448891)

Комментарий исходника

```
Converts from shared JSON object to a RapidJSON Document.
```

<a id="sym-1449295"></a>

## FJsonObjectArrayUpdater::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Json/Public/JsonUtils/JsonObjectArrayUpdater.h, строка 22 · prototype

```
FJsonObjectArrayUpdater::DECLARE_DELEGATE_RetVal_OneParam(KeyType,FGetElementKey,const ElementType &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (KeyType,FGetElementKey,const ElementType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1449296"></a>

## FJsonObjectArrayUpdater::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Json/Public/JsonUtils/JsonObjectArrayUpdater.h, строка 24 · prototype

```
FJsonObjectArrayUpdater::DECLARE_DELEGATE_RetVal_TwoParams(bool,FTryGetJsonObjectKey,const FJsonObject &,KeyType &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTryGetJsonObjectKey,const FJsonObject &,KeyType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1449297"></a>

## FJsonObjectArrayUpdater::DECLARE_DELEGATE_TwoParams

Source/Runtime/Json/Public/JsonUtils/JsonObjectArrayUpdater.h, строка 26 · prototype

```
FJsonObjectArrayUpdater::DECLARE_DELEGATE_TwoParams(FUpdateJsonObject,const ElementType &,FJsonObject &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateJsonObject,const ElementType &,FJsonObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1449298"></a>

## FJsonObjectArrayUpdater::DECLARE_DELEGATE_OneParam

Source/Runtime/Json/Public/JsonUtils/JsonObjectArrayUpdater.h, строка 28 · prototype

```
FJsonObjectArrayUpdater::DECLARE_DELEGATE_OneParam(FSortArray,TArray<TSharedPtr<FJsonValue>> &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FSortArray,TArray<TSharedPtr<FJsonValue>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1449299"></a>

## FJsonObjectArrayUpdater::Execute

Source/Runtime/Json/Public/JsonUtils/JsonObjectArrayUpdater.h, строка 30 · function

```
void FJsonObjectArrayUpdater::Execute(FJsonObject & JsonObject,const FString & ArrayName,const TArray<ElementType> & SourceArray,FGetElementKey GetElementKey,FTryGetJsonObjectKey TryGetJsonObjectKey,FUpdateJsonObject UpdateJsonObject,FSortArray SortJsonArray=FSortArray ())
```

AST · строки 30–97

```
32 Если (SourceArray.Num() > 0)
34   Объявляет — TArray<TSharedPtr<FJsonValue>> NewJsonValues;
36   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ExistingJsonValues;
37   Если (JsonObject.TryGetArrayField(ArrayName, ExistingJsonValues))
40     Объявляет — TMap<KeyType, const ElementType*> ElementsMap;
41     Перебор — for (const ElementType& Element : SourceArray)
43       Вызывает ElementsMap.Add(GetElementKey.Execute(Element), &Element)
47     Перебор — for (TSharedPtr<FJsonValue> ExistingJsonValue : *ExistingJsonValues)
49       Объявляет — const TSharedPtr<FJsonObject>* ExistingJsonValueAsObject;
50       Если (ExistingJsonValue->TryGetObject(ExistingJsonValueAsObject))
52         Объявляет — KeyType ElementKey;
53         Если (TryGetJsonObjectKey.Execute(**ExistingJsonValueAsObject, ElementKey))
55           Если (const ElementType** ElementPtr = ElementsMap.Find(ElementKey))
57             Вызывает UpdateJsonObject.Execute(**ElementPtr, **ExistingJsonValueAsObject)
58             Вызывает NewJsonValues.Add(ExistingJsonValue)
59             Вызывает ElementsMap.Remove(ElementKey)
66     Цикл — for (auto It = ElementsMap.CreateConstIterator(); It; ++It)
68       Объявляет — TSharedPtr<FJsonObject> NewJsonObject = MakeShareable(new FJsonObject);
69       Вызывает UpdateJsonObject.Execute(*It.Value(), *NewJsonObject.Get())
70       Вызывает NewJsonValues.Add(MakeShareable(new FJsonValueObject(NewJsonObject)))
73   Иначе
76     Перебор — for (const ElementType& Element : SourceArray)
78       Объявляет — TSharedPtr<FJsonObject> NewJsonObject = MakeShareable(new FJsonObject);
79       Вызывает UpdateJsonObject.Execute(Element, *NewJsonObject.Get())
80       Вызывает NewJsonValues.Add(MakeShareable(new FJsonValueObject(NewJsonObject)))
87   Вызывает SortJsonArray.ExecuteIfBound(NewJsonValues)
90   Вызывает JsonObject.SetArrayField(ArrayName, NewJsonValues)
92 Иначе
95   Вызывает JsonObject.RemoveField(ArrayName)
```

<a id="sym-1449300"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 27 · prototype

```
UE::Json::FJsonPointer::FJsonPointer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449301"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 28 · prototype

```
UE::Json::FJsonPointer::FJsonPointer(FStringView Path)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448892)

<a id="sym-1449302"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 29 · prototype

```
UE::Json::FJsonPointer::FJsonPointer(const FJsonPointer & Other)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448893)

<a id="sym-1449303"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 30 · prototype

```
UE::Json::FJsonPointer::FJsonPointer(FJsonPointer && Other)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448894)

<a id="sym-1449304"></a>

## UE::Json::FJsonPointer::TryGet

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 33 · prototype

```
bool UE::Json::FJsonPointer::TryGet(const TSharedPtr<FJsonObject> & RootObject,TSharedPtr<FJsonValue> & OutValue) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448896)

Комментарий исходника

```
Attempt to retrieve the value specified by this Json Pointer from the provided Json Value.
```

<a id="sym-1449305"></a>

## UE::Json::FJsonPointer::TryGet

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 36 · prototype

```
bool UE::Json::FJsonPointer::TryGet(const TSharedPtr<FJsonValue> & RootValue,TSharedPtr<FJsonValue> & OutValue) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448897)

Комментарий исходника

```
Attempt to retrieve the value specified by this Json Pointer from the provided Json Object.
```

<a id="sym-1449306"></a>

## UE::Json::FJsonPointer::TryGet

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 39 · prototype

```
bool UE::Json::FJsonPointer::TryGet(const TArray<TSharedPtr<FJsonValue>> & RootValues,TSharedPtr<FJsonValue> & OutValue) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448898)

Комментарий исходника

```
Attempt to retrieve the value specified by this Json Pointer from the provided Json Array.
```

<a id="sym-1449307"></a>

## UE::Json::FJsonPointer::IsValid

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 42 · function

```
bool UE::Json::FJsonPointer::IsValid() const
```

AST · строки 42–45

```
44 Возвращает Length() > 0
```

<a id="sym-1449308"></a>

## UE::Json::FJsonPointer::Length

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 48 · function

```
int32 UE::Json::FJsonPointer::Length() const
```

Возвращает результат PathParts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает PathParts.Num()
```

<a id="sym-1449309"></a>

## UE::Json::FJsonPointer::Append

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 54 · prototype

```
void UE::Json::FJsonPointer::Append(FStringView Part)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448900)

Комментарий исходника

```
Appends the given part to the path
```

<a id="sym-1449310"></a>

## UE::Json::FJsonPointer::SetArrayIndex

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 57 · prototype

```
void UE::Json::FJsonPointer::SetArrayIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448901)

Комментарий исходника

```
Sets the last path part to the given array index.
```

<a id="sym-1449311"></a>

## UE::Json::FJsonPointer::GetSubPath

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 60 · prototype

```
FJsonPointer UE::Json::FJsonPointer::GetSubPath(int32 NumParts) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448902)

Комментарий исходника

```
Gets the sub-path up to the given part length.
```

<a id="sym-1449312"></a>

## UE::Json::FJsonPointer::ToString

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 63 · prototype

```
FString UE::Json::FJsonPointer::ToString() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448903)

Комментарий исходника

```
Get the JsonPointer's string representation.
```

<a id="sym-1449313"></a>

## UE::Json::FJsonPointer::operator []

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 66 · function

```
const FString & UE::Json::FJsonPointer::operator [](int32 Idx) const
```

Возвращает результат индексирования PathParts значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа PathParts.

Границы Ctags · строки 66–69

```
68 Возвращает PathParts[Idx]
```

<a id="sym-1449314"></a>

## UE::Json::FJsonPointer::GetAll

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 72 · function

```
const TArray<FString> & UE::Json::FJsonPointer::GetAll() const
```

Границы Ctags · строки 72–75

```
74 Возвращает PathParts
```

<a id="sym-1449315"></a>

## UE::Json::FJsonPointer::EscapePart

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 78 · prototype

```
FString UE::Json::FJsonPointer::EscapePart(const FString & Part)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448904)

Комментарий исходника

```
Substitutes characters in the provided Part with their escaped counterparts (as per the spec).
```

<a id="sym-1449316"></a>

## UE::Json::FJsonPointer::UnescapePart

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 81 · prototype

```
FString UE::Json::FJsonPointer::UnescapePart(const FString & Part)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448905)

Комментарий исходника

```
Substitutes escaped characters in the Provided path with their original character (as per the spec).
```

<a id="sym-1449317"></a>

## UE::Json::FJsonPointer::ParsePath

Source/Runtime/Json/Public/JsonUtils/JsonPointer.h, строка 85 · prototype

```
bool UE::Json::FJsonPointer::ParsePath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448899)

Комментарий исходника

```
Parses the provided path, populating PathParts and validating the result.
```

<a id="sym-1449318"></a>

## UE::Json::Private::FAllocatorImpl::Malloc

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 24 · function

```
void * UE::Json::Private::FAllocatorImpl::Malloc(size_t Count)
```

Возвращает результат FMemory::Malloc с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FMemory::Malloc(Count)
```

<a id="sym-1449319"></a>

## UE::Json::Private::FAllocatorImpl::Realloc

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 29 · function

```
void * UE::Json::Private::FAllocatorImpl::Realloc(void * Original,size_t,size_t Count)
```

AST · строки 29–37

```
31 Если (Count == 0)
33   Вызывает FMemory::Free(Original)
34   Возвращает nullptr
36 Возвращает FMemory::Realloc(Original, Count)
```

<a id="sym-1449320"></a>

## UE::Json::Private::FAllocatorImpl::Free

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 39 · function

```
void UE::Json::Private::FAllocatorImpl::Free(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1449321"></a>

## UE::Json::Private::FAllocatorImpl::operator ==

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 44 · function

```
bool UE::Json::Private::FAllocatorImpl::operator ==(const FAllocatorImpl &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-1449322"></a>

## UE::Json::Private::FAllocatorImpl::operator !=

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 49 · function

```
bool UE::Json::Private::FAllocatorImpl::operator !=(const FAllocatorImpl &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-1449323"></a>

## UE::Json::MakeStringRef

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 79 · function

```
FStringRef UE::Json::MakeStringRef(FStringView Str)
```

AST · строки 79–82

```
81 Возвращает FStringRef(Str.GetData(), Str.Len())
```

<a id="sym-1449324"></a>

## UE::Json::MakeStringValue

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 87 · function

```
FValue UE::Json::MakeStringValue(FStringView Str,FAllocator & Allocator)
```

AST · строки 87–90

```
89 Возвращает FValue(Str.GetData(), Str.Len(), Allocator)
```

<a id="sym-1449325"></a>

## UE::Json::ValueAsStringView

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 96 · function

```
FStringView UE::Json::ValueAsStringView(const FValue & Value)
```

AST · строки 96–100

```
98 Вызывает check(Value.IsString())
99 Возвращает FStringView(Value.GetString(), Value.GetStringLength())
```

<a id="sym-1449326"></a>

## UE::Json::GetStringValue

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 107 · prototype

```
TOptional<FStringView> UE::Json::GetStringValue(const FValue & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448906)

Комментарий исходника

```
Attempts to read a string from the specified value.

Returns the value, if it matches the type explicitly
```

<a id="sym-1449327"></a>

## UE::Json::GetBoolField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 114 · prototype

```
TOptional<bool> UE::Json::GetBoolField(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448907)

Комментарий исходника

```
Attempts to read a boolean with a specified name.

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449328"></a>

## UE::Json::GetInt32Field

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 121 · prototype

```
TOptional<int32> UE::Json::GetInt32Field(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448908)

Комментарий исходника

```
Attempts to read an int32 with a specified name.

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449329"></a>

## UE::Json::GetUint32Field

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 128 · prototype

```
TOptional<uint32> UE::Json::GetUint32Field(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448909)

Комментарий исходника

```
Attempts to read an uint32 with a specified name.

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449330"></a>

## UE::Json::GetInt64Field

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 135 · prototype

```
TOptional<int64> UE::Json::GetInt64Field(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448910)

Комментарий исходника

```
Attempts to read an int64 with a specified name.

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449331"></a>

## UE::Json::GetUint64Field

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 142 · prototype

```
TOptional<uint64> UE::Json::GetUint64Field(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448911)

Комментарий исходника

```
Attempts to read an uint64 with a specified name.

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449332"></a>

## UE::Json::GetDoubleField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 149 · prototype

```
TOptional<double> UE::Json::GetDoubleField(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448912)

Комментарий исходника

```
Attempts to read an double with a specified name.

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449333"></a>

## UE::Json::GetStringField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 156 · prototype

```
TOptional<FStringView> UE::Json::GetStringField(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448913)

Комментарий исходника

```
Attempts to read a string with a specified name

Returns the value, if found and matches the type explicitly
```

<a id="sym-1449334"></a>

## UE::Json::GetEnumField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 164 · function

```
TOptional<TEnum> UE::Json::GetEnumField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 164–175

```
166 Объявляет — TEnum Value;
167 Объявляет — TOptional<FStringView> StringView = GetStringField(Object, FieldName);
169 Если (StringView.IsSet() && LexTryParseString(Value, *StringView))
171   Возвращает Value
174 Возвращает {}
```

<a id="sym-1449335"></a>

## UE::Json::GetObjectField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 182 · prototype

```
TOptional<FConstObject> UE::Json::GetObjectField(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448916)

Комментарий исходника

```
Attempts to find an object with the specified name

Returns a valid object ref if the field was found and it matches an object.
```

<a id="sym-1449336"></a>

## UE::Json::GetArrayField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 189 · prototype

```
TOptional<FConstArray> UE::Json::GetArrayField(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448918)

Комментарий исходника

```
Attempts to find an array with the specified name

Returns a valid array ref if the field was found and it matches an array
```

<a id="sym-1449337"></a>

## UE::Json::HasNullField

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 194 · prototype

```
bool UE::Json::HasNullField(FConstObject Object,const TCHAR * FieldName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448915)

Комментарий исходника

```
Returns true if a field exists that is a null type
```

<a id="sym-1449338"></a>

## UE::Json::GetRootObject

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 199 · prototype

```
TOptional<FConstObject> UE::Json::GetRootObject(const FDocument & Document)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448917)

Комментарий исходника

```
Returns the root object, if that was the root type for the document
```

<a id="sym-1449339"></a>

## UE::Json::FParseError::CreateMessage

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 209 · prototype

```
FString UE::Json::FParseError::CreateMessage(const FStringView JsonText) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448921)

Комментарий исходника

```
Create a user-readable error message. Takes the source text parameter to find the line number from the offset
```

<a id="sym-1449340"></a>

## UE::Json::Parse

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 215 · prototype

```
TValueOrError<FDocument,FParseError> UE::Json::Parse(const FStringView JsonText)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448922)

Комментарий исходника

```
Parse RapidJSON with default flags
```

<a id="sym-1449341"></a>

## UE::Json::ParseInPlace

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 222 · prototype

```
TValueOrError<FDocument,FParseError> UE::Json::ParseInPlace(TArrayView<TCHAR> JsonText)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448930)

Комментарий исходника

```
Parse RapidJSON with default flags, into destructible memory, to reduce allocation counts.

JsonText must be a zero terminated string per the rapidjson documentation
```

<a id="sym-1449342"></a>

## UE::Json::WriteCompact

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 227 · prototype

```
FString UE::Json::WriteCompact(const FDocument & Document)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448931)

Комментарий исходника

```
Write a RapidJSON document as a compact string with default flags.
```

<a id="sym-1449343"></a>

## UE::Json::WritePretty

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 232 · prototype

```
FString UE::Json::WritePretty(const FDocument & Document)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448932)

Комментарий исходника

```
Write a RapidJSON document as a pretty string with default flags and tab indentation.
```

<a id="sym-1449344"></a>

## UE::Json::GetValueTypeName

Source/Runtime/Json/Public/JsonUtils/RapidJsonUtils.h, строка 237 · prototype

```
const TCHAR * UE::Json::GetValueTypeName(const FValue & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448933)

Комментарий исходника

```
Return a string representation of type name, for debug logging purposes
```

<a id="sym-1449345"></a>

## TCondensedJsonPrintPolicy::WriteLineTerminator

Source/Runtime/Json/Public/Policies/CondensedJsonPrintPolicy.h, строка 17 · function

```
void TCondensedJsonPrintPolicy::WriteLineTerminator(FArchive * Stream)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1449346"></a>

## TCondensedJsonPrintPolicy::WriteTabs

Source/Runtime/Json/Public/Policies/CondensedJsonPrintPolicy.h, строка 18 · function

```
void TCondensedJsonPrintPolicy::WriteTabs(FArchive * Stream,int32 Count)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1449347"></a>

## TCondensedJsonPrintPolicy::WriteSpace

Source/Runtime/Json/Public/Policies/CondensedJsonPrintPolicy.h, строка 19 · function

```
void TCondensedJsonPrintPolicy::WriteSpace(FArchive * Stream)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1449348"></a>

## TJsonPrintPolicy::WriteChar

Source/Runtime/Json/Public/Policies/JsonPrintPolicy.h, строка 24 · function

```
void TJsonPrintPolicy::WriteChar(FArchive * Stream,CharType Char)
```

AST · строки 24–27

```
26 Вызывает Stream->Serialize(&Char, sizeof(CharType))
```

<a id="sym-1449349"></a>

## TJsonPrintPolicy::WriteString

Source/Runtime/Json/Public/Policies/JsonPrintPolicy.h, строка 35 · function

```
void TJsonPrintPolicy::WriteString(FArchive * Stream,FStringView String)
```

AST · строки 35–39

```
37 Объявляет — auto Conv = StringCast<CharType>(String.GetData(), String.Len());
38 Вызывает Stream->Serialize((void*)Conv.Get(), Conv.Length() * sizeof(CharType))
```

<a id="sym-1449350"></a>

## TJsonPrintPolicy::WriteString

Source/Runtime/Json/Public/Policies/JsonPrintPolicy.h, строка 47 · function

```
void TJsonPrintPolicy::WriteString(FArchive * Stream,FUtf8StringView String)
```

AST · строки 47–51

```
49 Объявляет — auto Conv = StringCast<CharType>(String.GetData(), String.Len());
50 Вызывает Stream->Serialize((void*)Conv.Get(), Conv.Length() * sizeof(CharType))
```

<a id="sym-1449351"></a>

## TJsonPrintPolicy::WriteFloat

Source/Runtime/Json/Public/Policies/JsonPrintPolicy.h, строка 59 · function

```
void TJsonPrintPolicy::WriteFloat(FArchive * Stream,float Value)
```

AST · строки 59–62

```
61 Вызывает WriteString(Stream, FString::Printf(TEXT("%g"), Value))
```

<a id="sym-1449352"></a>

## TJsonPrintPolicy::WriteDouble

Source/Runtime/Json/Public/Policies/JsonPrintPolicy.h, строка 70 · function

```
void TJsonPrintPolicy::WriteDouble(FArchive * Stream,double Value)
```

AST · строки 70–75

```
74 Вызывает WriteString(Stream, FString::Printf(TEXT("%.17g"), Value))
```

<a id="sym-1449353"></a>

## TJsonPrintPolicy::WriteString

Source/Runtime/Json/Public/Policies/JsonPrintPolicy.h, строка 85 · function

```
void TJsonPrintPolicy::WriteString(FArchive * Stream,FStringView String)
```

AST · строки 85–91

```
88 Объявляет — FTCHARToUTF16 UTF16String(String.GetData(), String.Len());
90 Вызывает Stream->Serialize((void*)UTF16String.Get(), UTF16String.Length() * sizeof(UTF16CHAR))
```

<a id="sym-1449354"></a>

## TPrettyJsonPrintPolicy::WriteLineTerminator

Source/Runtime/Json/Public/Policies/PrettyJsonPrintPolicy.h, строка 17 · function

```
void TPrettyJsonPrintPolicy::WriteLineTerminator(FArchive * Stream)
```

AST · строки 17–20

```
19 Вызывает TJsonPrintPolicy<CharType>::WriteString(Stream, FStringView(LINE_TERMINATOR))
```

<a id="sym-1449355"></a>

## TPrettyJsonPrintPolicy::WriteTabs

Source/Runtime/Json/Public/Policies/PrettyJsonPrintPolicy.h, строка 22 · function

```
void TPrettyJsonPrintPolicy::WriteTabs(FArchive * Stream,int32 Count)
```

AST · строки 22–30

```
24 Объявляет — CharType Tab = CharType('\t');
26 Цикл — for (int32 i = 0; i < Count; ++i)
28   Вызывает TJsonPrintPolicy<CharType>::WriteChar(Stream, Tab)
```

<a id="sym-1449356"></a>

## TPrettyJsonPrintPolicy::WriteSpace

Source/Runtime/Json/Public/Policies/PrettyJsonPrintPolicy.h, строка 32 · function

```
void TPrettyJsonPrintPolicy::WriteSpace(FArchive * Stream)
```

AST · строки 32–35

```
34 Вызывает TJsonPrintPolicy<CharType>::WriteChar(Stream, CharType(' '))
```

<a id="sym-1449357"></a>

## FJsonDataBag::Serialize

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 15 · prototype

```
void FJsonDataBag::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448934)

<a id="sym-1449358"></a>

## FJsonDataBag::GetDouble

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 17 · prototype

```
double FJsonDataBag::GetDouble(const FString & Key) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448935)

<a id="sym-1449359"></a>

## FJsonDataBag::GetString

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 19 · prototype

```
FString FJsonDataBag::GetString(const FString & Key) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448936)

<a id="sym-1449360"></a>

## FJsonDataBag::GetBool

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 21 · prototype

```
bool FJsonDataBag::GetBool(const FString & Key) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448937)

<a id="sym-1449361"></a>

## FJsonDataBag::GetField

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 23 · prototype

```
TSharedPtr<const FJsonValue> FJsonDataBag::GetField(const FString & Key) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448938)

<a id="sym-1449362"></a>

## FJsonDataBag::SetField

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 26 · function

```
void FJsonDataBag::SetField(const FString & Key,Arg && Value)
```

AST · строки 26–29

```
28 Вызывает SetFieldJson(Key, MakeShared<JSON_TYPE>(Forward<Arg>(Value)))
```

<a id="sym-1449363"></a>

## FJsonDataBag::SetFieldJson

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 31 · prototype

```
void FJsonDataBag::SetFieldJson(const FString & Key,const TSharedPtr<FJsonValue> & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448939)

<a id="sym-1449364"></a>

## TPrettyJsonBag::TPrettyJsonBag

Source/Runtime/Json/Public/Serialization/JsonDataBag.h, строка 42 · function

```
TPrettyJsonBag::TPrettyJsonBag()
```

AST · строки 42–46

```
43 Инициализирует — : FJsonDataBag()
45 Вызывает NumPrintIndents.Emplace(PrintIndentCount)
```

<a id="sym-1449365"></a>

## TJsonReader::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 48 · function

```
TSharedRef<TJsonReader<CharType>> TJsonReader::Create(FArchive * const Stream)
```

AST · строки 48–51

```
50 Возвращает MakeShareable( new TJsonReader<CharType>( Stream ) )
```

<a id="sym-1449366"></a>

## TJsonReader::~TJsonReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 55 · prototype

```
TJsonReader::~TJsonReader()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449367"></a>

## TJsonReader::ReadNext

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 57 · function

```
bool TJsonReader::ReadNext(EJsonNotation & Notation)
```

AST · строки 57–152

```
59 Если (!ErrorMessage.IsEmpty())
61   Записывает в Notation значение EJsonNotation::Error
62   Возвращает false
65 Если (Stream == nullptr)
67   Записывает в Notation значение EJsonNotation::Error
68   Вызывает SetErrorMessage(TEXT("Null Stream"))
69   Возвращает true
72 Объявляет — const bool AtEndOfStream = Stream->AtEnd();
74 Если (AtEndOfStream && !FinishedReadingRootObject)
76   Записывает в Notation значение EJsonNotation::Error
77   Вызывает SetErrorMessage(TEXT("Improperly formatted."))
78   Возвращает true
81 Если (FinishedReadingRootObject && !AtEndOfStream)
83   Записывает в Notation значение EJsonNotation::Error
84   Вызывает SetErrorMessage(TEXT("Unexpected additional input found."))
85   Возвращает true
88 Если (AtEndOfStream)
90   Возвращает false
93 Объявляет — bool ReadWasSuccess = false;
94 Вызывает Identifier.Empty()
96 Тело цикла — do
98   Объявляет — EJson CurrentState = EJson::None;
100   Если (ParseState.Num() > 0)
102     Записывает в CurrentState значение ParseState.Top()
105   Выбор ветви — switch (CurrentState)
107     Ветка EJson::Array
108       Записывает в ReadWasSuccess значение ReadNextArrayValue( /*OUT*/ CurrentToken )
109       Выходит из ближайшего цикла или switch — break;
111     Ветка EJson::Object
112       Записывает в ReadWasSuccess значение ReadNextObjectValue( /*OUT*/ CurrentToken )
113       Выходит из ближайшего цикла или switch — break;
115     Ветка EJson::None
116     Ветка EJson::Null
117     Ветка EJson::String
118     Ветка EJson::Number
119     Ветка EJson::Boolean
120     Ветка default
121       Записывает в ReadWasSuccess значение ReadStart( /*OUT*/ CurrentToken )
122       Выходит из ближайшего цикла или switch — break;
96 Условие продолжения — (ReadWasSuccess && (CurrentToken == EJsonToken::None))
127 Ветка препроцессора — #if WITH_JSON_INLINED_NOTATIONMAP
128   Операция — JSON_NOTATIONMAP_DEF
131 Записывает в Notation значение TokenToNotationTable[(int32)CurrentToken]
132 Записывает в FinishedReadingRootObject значение ParseState.Num() == 0
134 Если (!ReadWasSuccess || (Notation == EJsonNotation::Error))
136   Записывает в Notation значение EJsonNotation::Error
138   Если (ErrorMessage.IsEmpty())
140     Вызывает SetErrorMessage(TEXT("Unknown Error Occurred"))
143   Возвращает true
146 Если (FinishedReadingRootObject && !Stream->AtEnd())
148   Записывает в ReadWasSuccess значение ParseWhiteSpace()
151 Возвращает ReadWasSuccess
```

<a id="sym-1449368"></a>

## TJsonReader::SkipObject

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 154 · function

```
bool TJsonReader::SkipObject()
```

Возвращает результат ReadUntilMatching с аргументами EJsonNotation::ObjectEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает ReadUntilMatching(EJsonNotation::ObjectEnd)
```

<a id="sym-1449369"></a>

## TJsonReader::SkipArray

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 159 · function

```
bool TJsonReader::SkipArray()
```

Возвращает результат ReadUntilMatching с аргументами EJsonNotation::ArrayEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает ReadUntilMatching(EJsonNotation::ArrayEnd)
```

<a id="sym-1449370"></a>

## TJsonReader::GetIdentifier

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 164 · function

```
const FString & TJsonReader::GetIdentifier() const
```

Границы Ctags · строки 164–164

```
164 Возвращает Identifier
```

<a id="sym-1449371"></a>

## TJsonReader::GetValueAsString

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 166 · function

```
ValueAsStringReturnType TJsonReader::GetValueAsString() const
```

AST · строки 166–178

```
168 Вызывает check(CurrentToken == EJsonToken::String)
169 Если (std::is_same_v<StoredStringType, FString>)
171   Возвращает StringValue
173 Иначе
176   Возвращает FString(StringValue)
```

<a id="sym-1449372"></a>

## TJsonReader::GetInternalValueAsString

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 180 · function

```
const StoredStringType & TJsonReader::GetInternalValueAsString() const
```

Границы Ctags · строки 180–184

```
182 Вызывает check(CurrentToken == EJsonToken::String)
183 Возвращает StringValue
```

<a id="sym-1449373"></a>

## TJsonReader::StealInternalValueAsString

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 186 · function

```
StoredStringType TJsonReader::StealInternalValueAsString()
```

AST · строки 186–190

```
188 Вызывает check(CurrentToken == EJsonToken::String)
189 Возвращает MoveTemp(StringValue)
```

<a id="sym-1449374"></a>

## TJsonReader::GetValueAsNumber

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 192 · function

```
double TJsonReader::GetValueAsNumber() const
```

AST · строки 192–196

```
194 Вызывает check(CurrentToken == EJsonToken::Number)
195 Возвращает NumberValue
```

<a id="sym-1449375"></a>

## TJsonReader::GetValueAsNumberString

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 198 · function

```
const StoredStringType & TJsonReader::GetValueAsNumberString() const
```

Границы Ctags · строки 198–202

```
200 Вызывает check(CurrentToken == EJsonToken::Number)
201 Возвращает StringValue
```

<a id="sym-1449376"></a>

## TJsonReader::GetValueAsBoolean

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 204 · function

```
bool TJsonReader::GetValueAsBoolean() const
```

AST · строки 204–208

```
206 Вызывает check((CurrentToken == EJsonToken::True) || (CurrentToken == EJsonToken::False))
207 Возвращает BoolValue
```

<a id="sym-1449377"></a>

## TJsonReader::GetErrorMessage

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 210 · function

```
const FString & TJsonReader::GetErrorMessage() const
```

Границы Ctags · строки 210–213

```
212 Возвращает ErrorMessage
```

<a id="sym-1449378"></a>

## TJsonReader::GetLineNumber

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 215 · function

```
const uint32 TJsonReader::GetLineNumber() const
```

AST · строки 215–218

```
217 Возвращает LineNumber
```

<a id="sym-1449379"></a>

## TJsonReader::GetCharacterNumber

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 220 · function

```
const uint32 TJsonReader::GetCharacterNumber() const
```

AST · строки 220–223

```
222 Возвращает CharacterNumber
```

<a id="sym-1449380"></a>

## TJsonReader::TJsonReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 228 · function

```
TJsonReader::TJsonReader()
```

AST · строки 228–240

```
229 Инициализирует — : ParseState() , CurrentToken( EJsonToken::None ) , Stream( nullptr ) , Identifier() , ErrorMessage() , StringValue() , NumberValue( 0.0f ) , LineNumber( 1 ) , CharacterNumber( 0 ) , BoolValue( false ) , FinishedReadingRootObject( false )
240 Пустое тело функции.
```

<a id="sym-1449381"></a>

## TJsonReader::TJsonReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 247 · function

```
TJsonReader::TJsonReader(FArchive * InStream)
```

AST · строки 247–259

```
248 Инициализирует — : ParseState() , CurrentToken(EJsonToken::None) , Stream(InStream) , Identifier() , ErrorMessage() , StringValue() , NumberValue(0.0f) , LineNumber(1) , CharacterNumber(0) , BoolValue(false) , FinishedReadingRootObject(false)
259 Пустое тело функции.
```

<a id="sym-1449382"></a>

## TJsonReader::SetErrorMessage

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 263 · function

```
void TJsonReader::SetErrorMessage(const FString & Message)
```

AST · строки 263–266

```
265 Записывает в ErrorMessage значение Message + FString::Printf(TEXT(" Line: %u Ch: %u"), LineNumber, CharacterNumber)
```

<a id="sym-1449383"></a>

## TJsonReader::ReadUntilMatching

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 268 · function

```
bool TJsonReader::ReadUntilMatching(const EJsonNotation ExpectedNotation)
```

AST · строки 268–305

```
270 Объявляет — uint32 ScopeCount = 0;
271 Объявляет — EJsonNotation Notation;
273 Цикл с условием — while (ReadNext(Notation))
275   Если ((ScopeCount == 0) && (Notation == ExpectedNotation))
277     Возвращает true
280   Выбор ветви — switch (Notation)
282     Ветка EJsonNotation::ObjectStart
283     Ветка EJsonNotation::ArrayStart
284       Операция — ++ScopeCount
285       Выходит из ближайшего цикла или switch — break;
287     Ветка EJsonNotation::ObjectEnd
288     Ветка EJsonNotation::ArrayEnd
289       Операция — --ScopeCount
290       Выходит из ближайшего цикла или switch — break;
292     Ветка EJsonNotation::Boolean
293     Ветка EJsonNotation::Null
294     Ветка EJsonNotation::Number
295     Ветка EJsonNotation::String
296       Выходит из ближайшего цикла или switch — break;
298     Ветка EJsonNotation::Error
299       Возвращает false
300       Выходит из ближайшего цикла или switch — break;
304 Возвращает !Stream->IsError()
```

<a id="sym-1449384"></a>

## TJsonReader::ReadStart

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 307 · function

```
bool TJsonReader::ReadStart(EJsonToken & Token)
```

AST · строки 307–328

```
309 Если (!ParseWhiteSpace())
311   Возвращает false
314 Записывает в Token значение EJsonToken::None
316 Если (NextToken(Token) == false)
318   Возвращает false
321 Если ((Token != EJsonToken::CurlyOpen) && (Token != EJsonToken::SquareOpen))
323   Вызывает SetErrorMessage(TEXT("Open Curly or Square Brace token expected, but not found."))
324   Возвращает false
327 Возвращает true
```

<a id="sym-1449385"></a>

## TJsonReader::ReadNextObjectValue

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 330 · function

```
bool TJsonReader::ReadNextObjectValue(EJsonToken & Token)
```

AST · строки 330–392

```
332 Объявляет — const bool bCommaPrepend = Token != EJsonToken::CurlyOpen;
333 Записывает в Token значение EJsonToken::None
335 Если (NextToken(Token) == false)
337   Возвращает false
340 Если (Token == EJsonToken::CurlyClose)
342   Возвращает true
344 Иначе
346   Если (bCommaPrepend)
348     Если (Token != EJsonToken::Comma)
350       Вызывает SetErrorMessage( TEXT("Comma token expected, but not found.") )
351       Возвращает false
354     Записывает в Token значение EJsonToken::None
356     Если (!NextToken(Token))
358       Возвращает false
362   Если (Token != EJsonToken::String)
364     Вызывает SetErrorMessage( TEXT("String token expected, but not found.") )
365     Возвращает false
369   Записывает в Identifier значение FString(MoveTemp(StringValue))
370   Записывает в Token значение EJsonToken::None
372   Если (!NextToken(Token))
374     Возвращает false
377   Если (Token != EJsonToken::Colon)
379     Вызывает SetErrorMessage( TEXT("Colon token expected, but not found.") )
380     Возвращает false
383   Записывает в Token значение EJsonToken::None
385   Если (!NextToken(Token))
387     Возвращает false
391 Возвращает true
```

<a id="sym-1449386"></a>

## TJsonReader::ReadNextArrayValue

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 394 · function

```
bool TJsonReader::ReadNextArrayValue(EJsonToken & Token)
```

AST · строки 394–429

```
396 Объявляет — const bool bCommaPrepend = Token != EJsonToken::SquareOpen;
398 Записывает в Token значение EJsonToken::None
400 Если (!NextToken(Token))
402   Возвращает false
405 Если (Token == EJsonToken::SquareClose)
407   Возвращает true
409 Иначе
411   Если (bCommaPrepend)
413     Если (Token != EJsonToken::Comma)
415       Вызывает SetErrorMessage( TEXT("Comma token expected, but not found.") )
416       Возвращает false
419     Записывает в Token значение EJsonToken::None
421     Если (!NextToken(Token))
423       Возвращает false
428 Возвращает true
```

<a id="sym-1449387"></a>

## TJsonReader::NextToken

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 431 · function

```
bool TJsonReader::NextToken(EJsonToken & OutToken)
```

AST · строки 431–625

```
433 Цикл с условием — while (!Stream->AtEnd())
435   Объявляет — CharType Char;
436   Если (!Serialize(&Char, sizeof(CharType)))
438     Возвращает false
440   Операция — ++CharacterNumber
442   Если (Char == CharType('\0'))
444     Выходит из ближайшего цикла или switch — break;
447   Если (IsLineBreak(Char))
449     Операция — ++LineNumber
450     Записывает в CharacterNumber значение 0
453   Если (!IsWhitespace(Char))
455     Если (IsJsonNumber(Char))
457       Объявляет — bool bParseNumberSucceed = ParseNumberToken(Char);
458       Если (!bParseNumberSucceed && Char != '-')
460         Возвращает false
463       Если (bParseNumberSucceed)
465         Записывает в OutToken значение EJsonToken::Number
466         Возвращает true
470     Выбор ветви — switch (Char)
472       Ветка CharType('{')
473         Записывает в OutToken значение EJsonToken::CurlyOpen
473         Вызывает ParseState.Push( EJson::Object )
474         Возвращает true
476       Ветка CharType('}')
478         Записывает в OutToken значение EJsonToken::CurlyClose
479         Если (ParseState.Num())
481           Вызывает ParseState.Pop()
482           Возвращает true
484         Иначе
486           Вызывает SetErrorMessage(TEXT("Unknown state reached while parsing Json token."))
487           Возвращает false
491       Ветка CharType('[')
492         Записывает в OutToken значение EJsonToken::SquareOpen
492         Вызывает ParseState.Push( EJson::Array )
493         Возвращает true
495       Ветка CharType(']')
497         Записывает в OutToken значение EJsonToken::SquareClose
498         Если (ParseState.Num())
500           Вызывает ParseState.Pop()
501           Возвращает true
503         Иначе
505           Вызывает SetErrorMessage(TEXT("Unknown state reached while parsing Json token."))
506           Возвращает false
510       Ветка CharType(':')
511         Записывает в OutToken значение EJsonToken::Colon
512         Возвращает true
514       Ветка CharType(',')
515         Записывает в OutToken значение EJsonToken::Comma
516         Возвращает true
518       Ветка CharType('\"')
520         Если (!ParseStringToken())
522           Возвращает false
525         Записывает в OutToken значение EJsonToken::String
527         Возвращает true
529       Ветка CharType('t')
529       Ветка CharType('T')
530       Ветка CharType('f')
530       Ветка CharType('F')
531       Ветка CharType('i')
531       Ветка CharType('I')
532       Ветка CharType('n')
532       Ветка CharType('N')
533       Ветка CharType('-')
535         Объявляет — StoredStringType Test;
536         Обновляет Test операцией += с Char
538         Цикл с условием — while (!Stream->AtEnd())
540           Если (!Serialize(&Char, sizeof(CharType)))
542             Возвращает false
545           Если (IsAlphaNumber(Char) || Char == '(' || Char == ')')
548             Операция — ++CharacterNumber
549             Обновляет Test операцией += с Char
551           Иначе
554             Вызывает Stream->Seek(Stream->Tell() - sizeof(CharType))
555             Выходит из ближайшего цикла или switch — break;
559         Если (Test == CHARTEXT(CharType, "False"))
561           Записывает в BoolValue значение false
562           Записывает в OutToken значение EJsonToken::False
563           Возвращает true
566         Если (Test == CHARTEXT(CharType, "True"))
568           Записывает в BoolValue значение true
569           Записывает в OutToken значение EJsonToken::True
570           Возвращает true
573         Если (Test == CHARTEXT(CharType, "Null"))
575           Записывает в OutToken значение EJsonToken::Null
576           Возвращает true
579         Если (Test.Compare(CHARTEXT(CharType, "Inf"), ESearchCase::IgnoreCase) == 0)
581           Записывает в StringValue значение Test
582           Записывает в NumberValue значение std::numeric_limits<double>::infinity()
583           Записывает в OutToken значение EJsonToken::Number
584           Возвращает true
587         Если (Test.Compare(CHARTEXT(CharType, "-Inf"), ESearchCase::IgnoreCase) == 0)
589           Записывает в StringValue значение Test
590           Записывает в NumberValue значение -std::numeric_limits<double>::infinity()
591           Записывает в OutToken значение EJsonToken::Number
592           Возвращает true
595         Если (Test.Compare(CHARTEXT(CharType, "NaN"), ESearchCase::IgnoreCase) == 0)
597           Записывает в StringValue значение Test
598           Записывает в NumberValue значение std::numeric_limits<double>::quiet_NaN()
599           Записывает в OutToken значение EJsonToken::Number
600           Возвращает true
603         Если (Test.Compare(TEXT("-NaN"), ESearchCase::IgnoreCase) == 0 || Test.Compare(TEXT("-NaN(ind)"), ESearchCase::IgnoreCase) == 0)
606           Записывает в StringValue значение Test
607           Записывает в NumberValue значение -std::numeric_limits<double>::quiet_NaN()
608           Записывает в OutToken значение EJsonToken::Number
609           Возвращает true
612         Вызывает SetErrorMessage( TEXT("Invalid Json Token. Check that your member names have quotes around them!") )
613         Возвращает false
616       Ветка default
617         Вызывает SetErrorMessage( TEXT("Invalid Json Token.") )
618         Возвращает false
623 Вызывает SetErrorMessage( TEXT("Invalid Json Token.") )
624 Возвращает false
```

<a id="sym-1449388"></a>

## TJsonReader::ParseStringToken

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 627 · function

```
bool TJsonReader::ParseStringToken()
```

AST · строки 627–735

```
629 Объявляет — TStringBuilderWithBuffer<StoredCharType, 512> StringBuffer;
630 Объявляет — TStringBuilderWithBuffer<WIDECHAR, 512> UTF16CodePoints;
633 Объявляет — auto ConditionallyAddCodePoints = [&StringBuffer, &UTF16CodePoints]() -> void { if (UTF16CodePoints.Len() > 0) { // Will convert to StoredCharType encoding if needed StringBuffer.Append(UTF16CodePoints); UTF16CodePoints.Reset(); } };
643 Цикл с условием — while (true)
645   Если (Stream->AtEnd())
647     Вызывает SetErrorMessage( TEXT("String Token Abruptly Ended.") )
648     Возвращает false
651   Объявляет — CharType Char;
652   Если (!Serialize(&Char, sizeof(CharType)))
654     Возвращает false
656   Операция — ++CharacterNumber
658   Если (Char == CharType('\"'))
660     Вызывает ConditionallyAddCodePoints()
661     Выходит из ближайшего цикла или switch — break;
664   Если (Char == CharType('\\'))
666     Если (!Serialize(&Char, sizeof(CharType)))
668       Возвращает false
670     Операция — ++CharacterNumber
672     Если (Char != CharType('u'))
674       Вызывает ConditionallyAddCodePoints()
677     Выбор ветви — switch (Char)
679       Ветка CharType('\"')
679       Ветка CharType('\\')
679       Ветка CharType('/')
679         Вызывает StringBuffer.AppendChar(Char)
679         Выходит из ближайшего цикла или switch — break;
680       Ветка CharType('f')
680         Вызывает StringBuffer.AppendChar(CharType('\f'))
680         Выходит из ближайшего цикла или switch — break;
681       Ветка CharType('r')
681         Вызывает StringBuffer.AppendChar(CharType('\r'))
681         Выходит из ближайшего цикла или switch — break;
682       Ветка CharType('n')
682         Вызывает StringBuffer.AppendChar(CharType('\n'))
682         Выходит из ближайшего цикла или switch — break;
683       Ветка CharType('b')
683         Вызывает StringBuffer.AppendChar(CharType('\b'))
683         Выходит из ближайшего цикла или switch — break;
684       Ветка CharType('t')
684         Вызывает StringBuffer.AppendChar(CharType('\t'))
684         Выходит из ближайшего цикла или switch — break;
685       Ветка CharType('u')
688         Объявляет — int32 HexNum = 0;
690         Цикл — for (int32 Radix = 3; Radix >= 0; --Radix)
692           Если (Stream->AtEnd())
694             Вызывает SetErrorMessage( TEXT("String Token Abruptly Ended.") )
695             Возвращает false
698           Если (!Serialize(&Char, sizeof(CharType)))
700             Возвращает false
702           Операция — ++CharacterNumber
704           Объявляет — int32 HexDigit = FParse::HexDigit(static_cast<TCHAR>(Char));
706           Если ((HexDigit == 0) && (Char != CharType('0')))
708             Вызывает SetErrorMessage( TEXT("Invalid Hexadecimal digit parsed.") )
709             Возвращает false
713           Обновляет HexNum операцией += с HexDigit * (int32)FMath::Pow(16.f, (float)Radix)
716         Вызывает UTF16CodePoints.AppendChar((UTF16CHAR)HexNum)
718         Выходит из ближайшего цикла или switch — break;
720       Ветка default
721         Вызывает SetErrorMessage( TEXT("Bad Json escaped char.") )
722         Возвращает false
725   Иначе
727     Вызывает ConditionallyAddCodePoints()
728     Вызывает StringBuffer.AppendChar(Char)
732 Записывает в StringValue значение StoredStringType(StringBuffer)
734 Возвращает true
```

<a id="sym-1449389"></a>

## TJsonReader::ParseStringToken::__anonbde64a3f0102

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 634 · function

```
void TJsonReader::ParseStringToken::__anonbde64a3f0102()
```

Лямбда AST · строки 634–641

```
633 Захват лямбды — [&StringBuffer, &UTF16CodePoints]
635 Если (UTF16CodePoints.Len() > 0)
638   Вызывает StringBuffer.Append(UTF16CodePoints)
639   Вызывает UTF16CodePoints.Reset()
```

<a id="sym-1449390"></a>

## TJsonReader::ParseNumberToken

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 737 · function

```
bool TJsonReader::ParseNumberToken(CharType FirstChar)
```

AST · строки 737–866

```
739 Объявляет — StoredStringType String;
740 Объявляет — int32 State = 0;
741 Объявляет — bool UseFirstChar = true;
742 Объявляет — bool StateError = false;
744 Цикл с условием — while (true)
746   Если (Stream->AtEnd())
748     Вызывает SetErrorMessage( TEXT("Number Token Abruptly Ended.") )
749     Возвращает false
752   Объявляет — CharType Char;
753   Если (UseFirstChar)
755     Записывает в Char значение FirstChar
756     Записывает в UseFirstChar значение false
758   Иначе
760     Если (!Serialize(&Char, sizeof(CharType)))
762       Возвращает false
764     Операция — ++CharacterNumber
770   Если (IsJsonNumber(Char))
775     Выбор ветви — switch (State)
777       Ветка 0
778         Если (Char == CharType('-'))
778           Записывает в State значение 1
779         Иначе
779           Если (Char == CharType('0'))
779             Записывает в State значение 2
780           Иначе
780             Если (IsNonZeroDigit(Char))
780               Записывает в State значение 3
781             Иначе
781               Записывает в StateError значение true
782         Выходит из ближайшего цикла или switch — break;
784       Ветка 1
785         Если (Char == CharType('0'))
785           Записывает в State значение 2
786         Иначе
786           Если (IsNonZeroDigit(Char))
786             Записывает в State значение 3
787           Иначе
787             Записывает в StateError значение true
788         Выходит из ближайшего цикла или switch — break;
790       Ветка 2
791         Если (Char == CharType('.'))
791           Записывает в State значение 4
792         Иначе
792           Если (Char == CharType('e') || Char == CharType('E'))
792             Записывает в State значение 5
793           Иначе
793             Записывает в StateError значение true
794         Выходит из ближайшего цикла или switch — break;
796       Ветка 3
797         Если (IsDigit(Char))
797           Записывает в State значение 3
798         Иначе
798           Если (Char == CharType('.'))
798             Записывает в State значение 4
799           Иначе
799             Если (Char == CharType('e') || Char == CharType('E'))
799               Записывает в State значение 5
800             Иначе
800               Записывает в StateError значение true
801         Выходит из ближайшего цикла или switch — break;
803       Ветка 4
804         Если (IsDigit(Char))
804           Записывает в State значение 6
805         Иначе
805           Записывает в StateError значение true
806         Выходит из ближайшего цикла или switch — break;
808       Ветка 5
809         Если (Char == CharType('-') ||Char == CharType('+'))
809           Записывает в State значение 7
810         Иначе
810           Если (IsDigit(Char))
810             Записывает в State значение 8
811           Иначе
811             Записывает в StateError значение true
812         Выходит из ближайшего цикла или switch — break;
814       Ветка 6
815         Если (IsDigit(Char))
815           Записывает в State значение 6
816         Иначе
816           Если (Char == CharType('e') || Char == CharType('E'))
816             Записывает в State значение 5
817           Иначе
817             Записывает в StateError значение true
818         Выходит из ближайшего цикла или switch — break;
820       Ветка 7
821         Если (IsDigit(Char))
821           Записывает в State значение 8
822         Иначе
822           Записывает в StateError значение true
823         Выходит из ближайшего цикла или switch — break;
825       Ветка 8
826         Если (IsDigit(Char))
826           Записывает в State значение 8
827         Иначе
827           Записывает в StateError значение true
828         Выходит из ближайшего цикла или switch — break;
830       Ветка default
831         Вызывает SetErrorMessage( TEXT("Unknown state reached in Json Number Token.") )
832         Возвращает false
835     Если (StateError)
837       Выходит из ближайшего цикла или switch — break;
840     Обновляет String операцией += с Char
842   Иначе
845     Вызывает Stream->Seek(Stream->Tell() - sizeof(CharType))
846     Операция — --CharacterNumber
848     Выходит из ближайшего цикла или switch — break;
853 Если (!StateError && ((State == 2) || (State == 3) || (State == 6) || (State == 8)))
855   Записывает в StringValue значение String
856   Записывает в NumberValue значение FPlatformString::Atod(*String)
857   Возвращает true
860 Если (FirstChar != '-')
862   Вызывает SetErrorMessage( TEXT("Poorly formed Json Number Token.") )
865 Возвращает false
```

<a id="sym-1449391"></a>

## TJsonReader::ParseWhiteSpace

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 868 · function

```
bool TJsonReader::ParseWhiteSpace()
```

AST · строки 868–894

```
870 Цикл с условием — while (!Stream->AtEnd())
872   Объявляет — CharType Char;
873   Если (!Serialize(&Char, sizeof(CharType)))
875     Возвращает false
877   Операция — ++CharacterNumber
879   Если (IsLineBreak(Char))
881     Операция — ++LineNumber
882     Записывает в CharacterNumber значение 0
885   Если (!IsWhitespace(Char))
888     Вызывает Stream->Seek(Stream->Tell() - sizeof(CharType))
889     Операция — --CharacterNumber
890     Выходит из ближайшего цикла или switch — break;
893 Возвращает true
```

<a id="sym-1449392"></a>

## TJsonReader::IsLineBreak

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 896 · function

```
bool TJsonReader::IsLineBreak(const CharType & Char)
```

AST · строки 896–899

```
898 Возвращает Char == CharType('\n')
```

<a id="sym-1449393"></a>

## TJsonReader::IsWhitespace

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 902 · function

```
bool TJsonReader::IsWhitespace(const CharType & Char)
```

AST · строки 902–905

```
904 Возвращает Char == CharType(' ') || Char == CharType('\t') || Char == CharType('\n') || Char == CharType('\r')
```

<a id="sym-1449394"></a>

## TJsonReader::IsJsonNumber

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 908 · function

```
bool TJsonReader::IsJsonNumber(const CharType & Char)
```

AST · строки 908–912

```
910 Возвращает ((Char >= CharType('0') && Char <= CharType('9')) || Char == CharType('-') || Char == CharType('.') || Char == CharType('+') || Char == CharType('e') || Char == CharType('E'))
```

<a id="sym-1449395"></a>

## TJsonReader::IsDigit

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 915 · function

```
bool TJsonReader::IsDigit(const CharType & Char)
```

AST · строки 915–918

```
917 Возвращает (Char >= CharType('0') && Char <= CharType('9'))
```

<a id="sym-1449396"></a>

## TJsonReader::IsNonZeroDigit

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 920 · function

```
bool TJsonReader::IsNonZeroDigit(const CharType & Char)
```

AST · строки 920–923

```
922 Возвращает (Char >= CharType('1') && Char <= CharType('9'))
```

<a id="sym-1449397"></a>

## TJsonReader::IsAlphaNumber

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 926 · function

```
bool TJsonReader::IsAlphaNumber(const CharType & Char)
```

AST · строки 926–929

```
928 Возвращает (Char >= CharType('a') && Char <= CharType('z')) || (Char >= CharType('A') && Char <= CharType('Z'))
```

<a id="sym-1449398"></a>

## TJsonReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 932 · function

```
bool TJsonReader::Serialize(void * V,int64 Length)
```

AST · строки 932–941

```
934 Вызывает Stream->Serialize(V, Length)
935 Если (Stream->IsError())
937   Вызывает SetErrorMessage(TEXT("Stream I/O Error"))
938   Возвращает false
940 Возвращает true
```

<a id="sym-1449399"></a>

## TJsonReader::InlineCombineSurrogates

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 945 · function

```
void TJsonReader::InlineCombineSurrogates(Type & String)
```

AST · строки 945–947

```
946 Пустое тело функции.
```

<a id="sym-1449400"></a>

## TJsonStringReader::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 970 · function

```
TSharedRef<TJsonStringReader> TJsonStringReader::Create(const TString<CharType> & JsonString)
```

AST · строки 970–973

```
972 Возвращает MakeShareable(new TJsonStringReader(JsonString))
```

<a id="sym-1449401"></a>

## TJsonStringReader::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 975 · function

```
TSharedRef<TJsonStringReader> TJsonStringReader::Create(TString<CharType> && JsonString)
```

AST · строки 975–978

```
977 Возвращает MakeShareable(new TJsonStringReader(MoveTemp(JsonString)))
```

<a id="sym-1449402"></a>

## TJsonStringReader::GetSourceString

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 980 · function

```
const TString<CharType> & TJsonStringReader::GetSourceString() const
```

Границы Ctags · строки 980–983

```
982 Возвращает Content
```

<a id="sym-1449403"></a>

## TJsonStringReader::~TJsonStringReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 986 · prototype

```
TJsonStringReader::~TJsonStringReader()
```

Явное объявление · строки 986–986

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449404"></a>

## TJsonStringReader::TJsonStringReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 995 · function

```
TJsonStringReader::TJsonStringReader(const TString<CharType> & JsonString)
```

AST · строки 995–1000

```
996 Инициализирует — : Content(JsonString) , Reader(nullptr)
999 Вызывает InitReader()
```

<a id="sym-1449405"></a>

## TJsonStringReader::TJsonStringReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1007 · function

```
TJsonStringReader::TJsonStringReader(TString<CharType> && JsonString)
```

AST · строки 1007–1012

```
1008 Инициализирует — : Content(MoveTemp(JsonString)) , Reader(nullptr)
1011 Вызывает InitReader()
```

<a id="sym-1449406"></a>

## TJsonStringReader::InitReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1014 · function

```
void TJsonStringReader::InitReader()
```

AST · строки 1014–1023

```
1016 Если (Content.IsEmpty())
1018   Завершает вызов без значения
1021 Записывает в Reader значение MakeUnique<FBufferReader>((void*)*Content, Content.Len() * sizeof(CharType), false)
1022 Записывает в this->Stream значение Reader.Get()
```

<a id="sym-1449407"></a>

## TJsonStringViewReader::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1038 · function

```
TSharedRef<TJsonStringViewReader> TJsonStringViewReader::Create(TStringView<CharType> JsonString)
```

AST · строки 1038–1041

```
1040 Возвращает MakeShareable(new TJsonStringViewReader(JsonString))
```

<a id="sym-1449408"></a>

## TJsonStringViewReader::~TJsonStringViewReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1045 · prototype

```
TJsonStringViewReader::~TJsonStringViewReader()
```

Явное объявление · строки 1045–1045

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449409"></a>

## TJsonStringViewReader::TJsonStringViewReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1054 · function

```
TJsonStringViewReader::TJsonStringViewReader(TStringView<CharType> JsonString)
```

AST · строки 1054–1059

```
1055 Инициализирует — : Content(JsonString) , Reader(nullptr)
1058 Вызывает InitReader()
```

<a id="sym-1449410"></a>

## TJsonStringViewReader::InitReader

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1061 · function

```
void TJsonStringViewReader::InitReader()
```

AST · строки 1061–1070

```
1063 Если (Content.IsEmpty())
1065   Завершает вызов без значения
1068 Записывает в Reader значение MakeUnique<FBufferReader>((void*)Content.GetData(), Content.Len() * sizeof(CharType), false)
1069 Записывает в TJsonReader<CharType>::Stream значение Reader.Get()
```

<a id="sym-1449411"></a>

## TJsonReaderFactory::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1083 · function

```
TSharedRef<TJsonReader<TElementType_T<StringType>>> TJsonReaderFactory::Create(StringType && JsonString)
```

AST · строки 1083–1086

```
1085 Возвращает TJsonStringReader<TElementType_T<StringType>>::Create(MoveTemp(JsonString))
```

<a id="sym-1449412"></a>

## TJsonReaderFactory::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1088 · function

```
TSharedRef<TJsonReader<TElementType_T<StringType>>> TJsonReaderFactory::Create(const StringType & JsonString)
```

AST · строки 1088–1091

```
1090 Возвращает TJsonStringReader<TElementType_T<StringType>>::Create(JsonString)
```

<a id="sym-1449413"></a>

## TJsonReaderFactory::Create

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1093 · function

```
TSharedRef<TJsonReader<CharType>> TJsonReaderFactory::Create(FArchive * const Stream)
```

AST · строки 1093–1096

```
1095 Возвращает TJsonReader<CharType>::Create(Stream)
```

<a id="sym-1449414"></a>

## TJsonReaderFactory::CreateFromView

Source/Runtime/Json/Public/Serialization/JsonReader.h, строка 1098 · function

```
TSharedRef<TJsonReader<CharType>> TJsonReaderFactory::CreateFromView(TStringView<CharType> JsonString)
```

AST · строки 1098–1101

```
1100 Возвращает TJsonStringViewReader<CharType>::Create(JsonString)
```

<a id="sym-1449415"></a>

## FJsonSerializable::~FJsonSerializable

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 22 · prototype

```
FJsonSerializable::~FJsonSerializable()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448940)

Комментарий исходника

```
Virtualize destructor as we provide overridable functions
```

<a id="sym-1449416"></a>

## FJsonSerializable::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 29 · prototype

```
const FString FJsonSerializable::ToJson(bool bPrettyPrint=true) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448941)

Комментарий исходника

```
Used to allow serialization of a const ref

@return the corresponding json string
```

<a id="sym-1449417"></a>

## FJsonSerializable::ToJsonUtf8

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 30 · prototype

```
const FUtf8String FJsonSerializable::ToJsonUtf8(bool bPrettyPrint=true) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448942)

<a id="sym-1449418"></a>

## FJsonSerializable::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 38 · prototype

```
const FString FJsonSerializable::ToJson(bool bPrettyPrint=true)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448944)

Комментарий исходника

```
Serializes this object to its JSON string form

@param bPrettyPrint - If true, will use the pretty json formatter
@return the corresponding json string
```

<a id="sym-1449419"></a>

## FJsonSerializable::ToJsonUtf8

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 39 · prototype

```
const FUtf8String FJsonSerializable::ToJsonUtf8(bool bPrettyPrint=true)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448945)

<a id="sym-1449420"></a>

## FJsonSerializable::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 48 · prototype

```
void FJsonSerializable::ToJson(TSharedRef<TJsonWriter<CharType,PrintPolicy>,SPMode> JsonWriter,bool bFlatObject=false) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449431)

Комментарий исходника

```
Serializes this object with a Json Writer

@param JsonWriter - The writer to use
@param bFlatObject if true then no object wrapper is used
```

<a id="sym-1449421"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 55 · prototype

```
bool FJsonSerializable::FromJson(const TCHAR * Json)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448946)

Комментарий исходника

```
Serializes the contents of a JSON string into this object

@param Json the JSON data to serialize from
```

<a id="sym-1449422"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 56 · prototype

```
bool FJsonSerializable::FromJson(const UTF8CHAR * Json)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448947)

<a id="sym-1449423"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 57 · prototype

```
bool FJsonSerializable::FromJson(const FString & Json)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448948)

<a id="sym-1449424"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 58 · prototype

```
bool FJsonSerializable::FromJson(const FUtf8String & Json)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448949)

<a id="sym-1449425"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 65 · prototype

```
bool FJsonSerializable::FromJson(FString && Json)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448950)

Комментарий исходника

```
Serializes the contents of a JSON string into this object

@param Json the JSON data to serialize from
```

<a id="sym-1449426"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 66 · prototype

```
bool FJsonSerializable::FromJson(FUtf8String && Json)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448951)

<a id="sym-1449427"></a>

## FJsonSerializable::FromJsonStringView

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 73 · prototype

```
bool FJsonSerializable::FromJsonStringView(FUtf8StringView JsonStringView)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448953)

Комментарий исходника

```
Serializes the contents of a JSON string into this object using FUtf8StringView

@param JsonStringView the JSON data to serialize from
```

<a id="sym-1449428"></a>

## FJsonSerializable::FromJsonStringView

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 80 · prototype

```
bool FJsonSerializable::FromJsonStringView(FWideStringView JsonStringView)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448954)

Комментарий исходника

```
Serializes the contents of a JSON string into this object using FWideStringView

@param JsonStringView the JSON data to serialize from
```

<a id="sym-1449429"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 82 · prototype

```
bool FJsonSerializable::FromJson(TSharedPtr<FJsonObject> JsonObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448955)

<a id="sym-1449430"></a>

## FJsonSerializable::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 90 · prototype

```
void FJsonSerializable::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449431"></a>

## FJsonSerializable::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 94 · function

```
void FJsonSerializable::ToJson(TSharedRef<TJsonWriter<CharType,PrintPolicy>,SPMode> JsonWriter,bool bFlatObject) const
```

AST · строки 94–98

```
96 Объявляет — FJsonSerializerWriter<CharType, PrintPolicy> Serializer(MoveTemp(JsonWriter));
97 Вызывает const_cast<FJsonSerializable*>(this)->Serialize(Serializer, bFlatObject)
```

<a id="sym-1449432"></a>

## UE::JsonArray::Private::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 107 · function

```
bool UE::JsonArray::Private::FromJson(TArray<T> & OutArray,TStringView<CharType> JsonString)
```

AST · строки 107–137

```
109 Вызывает OutArray.Reset()
111 Объявляет — TArray<TSharedPtr<FJsonValue>> ArrayValues;
112 Объявляет — TSharedRef<TJsonReader<CharType>> JsonReader = TJsonReaderFactory<CharType>::CreateFromView(JsonString);
113 Если (FJsonSerializer::Deserialize(JsonReader, ArrayValues))
115   Перебор — for (const TSharedPtr<FJsonValue>& Value : ArrayValues)
117     Объявляет — TSharedPtr<FJsonObject>* ArrayEntry;
118     Если (Value.IsValid() && Value->TryGetObject(ArrayEntry))
120       Если (ArrayEntry && ArrayEntry->IsValid())
122         Объявляет — FJsonSerializerReader Serializer(*ArrayEntry);
123         Вызывает OutArray.Add_GetRef(T()).Serialize(Serializer, false)
125       Иначе
127         Вызывает UE_LOGF(LogJson, Error, "Failed to parse Json from array")
128         Возвращает false
133   Возвращает true
136 Возвращает false
```

<a id="sym-1449433"></a>

## UE::JsonArray::Private::ToJson_SerializeArrayElements

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 151 · function

```
void UE::JsonArray::Private::ToJson_SerializeArrayElements(TArray<T> & InArray,SerializerArgsT...Args)
```

AST · строки 151–157

```
153 Перебор — for (T& ArrayEntry : InArray)
155   Вызывает ArrayEntry.Serialize(Args...)
```

<a id="sym-1449434"></a>

## UE::JsonArray::Private::ToJson_SerializeArrayElements

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 160 · function

```
void UE::JsonArray::Private::ToJson_SerializeArrayElements(TArray<T * > & InArray,SerializerArgsT...Args)
```

AST · строки 160–166

```
162 Перебор — for (T* ArrayEntry : InArray)
164   Вызывает ArrayEntry->Serialize(Args...)
```

<a id="sym-1449435"></a>

## UE::JsonArray::Private::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 169 · function

```
void UE::JsonArray::Private::ToJson(TArray<T> & InArray,const FToJsonVariantArgs & InArgs)
```

AST · строки 169–220

```
171 Операция — using FPrettySerializerAndWriter = TTuple<FPrettySerializer, FPrettyWriter>;
172 Операция — using FCondensedSerializerAndWriter = TTuple<FCondensedSerializer, FCondensedWriter>;
174 Операция — using FSerializerVariant = TVariant<FPrettySerializerAndWriter, FCondensedSerializerAndWriter>;
176 Объявляет — FSerializerVariant SerializerToUse = ::Visit(UE::Overload( [](const FReturnStringArgs& ReturnStringArgs) { if (ReturnStringArgs.template Get<1>()) { FPrettyWriter NewWriter = TJsonWriterFactory<>::Create(ReturnStringArgs.template Get<0>()); return FSerializerVariant(TInPlaceType<FPrettySerializerAndWriter>(), FPrettySerializer(NewWriter), NewWriter); } else { FCondensedWriter NewWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(ReturnStringArgs.template Get<0>()); return FSerializerVariant(TInPlaceType<FCondensedSerializerAndWriter>(), FCondensedSerializer(NewWriter), NewWriter); } }, [](const FWriterVariants& WriterVariants) { return ::Visit(UE::Overload( [](const FPrettyWriter& PrettyWriter) { return FSerializerVariant(TInPlaceType<FPrettySerializerAndWriter>(), FPrettySerializer(PrettyWriter), PrettyWriter); }, [](const FCondensedWriter& CondensedWriter) { return FSerializerVariant(TInPlaceType<FCondensedSerializerAndWriter>(), FCondensedSerializer(CondensedWriter), CondensedWriter); } ), WriterVariants); } ), InArgs);
205 Объявляет — const bool bCloseWriter = InArgs.IsType<FReturnStringArgs>();
207 Вызывает ::Visit([bCloseWriter, &InArray](auto& StoredSerializer) { StoredSerializer.template Get<0>().StartArray(); ToJson_SerializeArrayElements(InArray, StoredSerializer.template Get<0>(), false); StoredSerializer.template Get<0>().EndArray(); if (bCloseWriter) { StoredSerializer.template Get<1>()->Close(); } }, SerializerToUse)
```

<a id="sym-1449436"></a>

## UE::JsonArray::Private::ToJson::__anon6ae1d3030102

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 178 · function

```
UE::JsonArray::Private::ToJson::__anon6ae1d3030102(const FReturnStringArgs& ReturnStringArgs)
```

Лямбда AST · строки 178–189

```
177 Захват лямбды — []
179 Если (ReturnStringArgs.template Get<1>())
181   Объявляет — FPrettyWriter NewWriter = TJsonWriterFactory<>::Create(ReturnStringArgs.template Get<0>());
182   Возвращает FSerializerVariant(TInPlaceType<FPrettySerializerAndWriter>(), FPrettySerializer(NewWriter), NewWriter)
184 Иначе
186   Объявляет — FCondensedWriter NewWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(ReturnStringArgs.template Get<0>());
187   Возвращает FSerializerVariant(TInPlaceType<FCondensedSerializerAndWriter>(), FCondensedSerializer(NewWriter), NewWriter)
```

<a id="sym-1449437"></a>

## UE::JsonArray::Private::ToJson::__anon6ae1d3030202

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 191 · function

```
UE::JsonArray::Private::ToJson::__anon6ae1d3030202(const FWriterVariants& WriterVariants)
```

Лямбда AST · строки 191–202

```
190 Захват лямбды — []
192 Возвращает ::Visit(UE::Overload( [](const FPrettyWriter& PrettyWriter) { return FSerializerVariant(TInPlaceType<FPrettySerializerAndWriter>(), FPrettySerializer(PrettyWriter), PrettyWriter); }, [](const FCondensedWriter& CondensedWriter) { return FSerializerVariant(TInPlaceType<FCondensedSerializerAndWriter>(), FCondensedSerializer(CondensedWriter), CondensedWriter); } ), WriterVariants)
```

<a id="sym-1449438"></a>

## UE::JsonArray::Private::ToJson::__anon6ae1d3030202::__anon6ae1d3030302

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 194 · function

```
UE::JsonArray::Private::ToJson::__anon6ae1d3030202::__anon6ae1d3030302(const FPrettyWriter& PrettyWriter)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — []
195 Возвращает FSerializerVariant(TInPlaceType<FPrettySerializerAndWriter>(), FPrettySerializer(PrettyWriter), PrettyWriter)
```

<a id="sym-1449439"></a>

## UE::JsonArray::Private::ToJson::__anon6ae1d3030202::__anon6ae1d3030402

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 198 · function

```
UE::JsonArray::Private::ToJson::__anon6ae1d3030202::__anon6ae1d3030402(const FCondensedWriter& CondensedWriter)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — []
199 Возвращает FSerializerVariant(TInPlaceType<FCondensedSerializerAndWriter>(), FCondensedSerializer(CondensedWriter), CondensedWriter)
```

<a id="sym-1449440"></a>

## UE::JsonArray::Private::ToJson::__anon6ae1d3030502

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 208 · function

```
UE::JsonArray::Private::ToJson::__anon6ae1d3030502(auto& StoredSerializer)
```

Лямбда AST · строки 208–219

```
207 Захват лямбды — [bCloseWriter, &InArray]
209 Вызывает StoredSerializer.template Get<0>().StartArray()
211 Вызывает ToJson_SerializeArrayElements(InArray, StoredSerializer.template Get<0>(), false)
213 Вызывает StoredSerializer.template Get<0>().EndArray()
215 Если (bCloseWriter)
217   Вызывает StoredSerializer.template Get<1>()->Close()
```

<a id="sym-1449441"></a>

## UE::JsonArray::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 224 · function

```
bool UE::JsonArray::FromJson(TArray<T> & OutArray,const FString & JsonString)
```

AST · строки 224–227

```
226 Возвращает Private::FromJson(OutArray, FStringView(JsonString))
```

<a id="sym-1449442"></a>

## UE::JsonArray::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 230 · function

```
bool UE::JsonArray::FromJson(TArray<T> & OutArray,FString && JsonString)
```

AST · строки 230–233

```
232 Возвращает Private::FromJson(OutArray, FStringView(MoveTemp(JsonString)))
```

<a id="sym-1449443"></a>

## UE::JsonArray::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 236 · function

```
bool UE::JsonArray::FromJson(TArray<T> & OutArray,FUtf8StringView JsonStringView)
```

Возвращает результат Private::FromJson с аргументами OutArray, JsonStringView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает Private::FromJson(OutArray, JsonStringView)
```

<a id="sym-1449444"></a>

## UE::JsonArray::FromJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 242 · function

```
bool UE::JsonArray::FromJson(TArray<T> & OutArray,FWideStringView JsonStringView)
```

Возвращает результат Private::FromJson с аргументами OutArray, JsonStringView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает Private::FromJson(OutArray, JsonStringView)
```

<a id="sym-1449445"></a>

## UE::JsonArray::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 249 · function

```
const FString UE::JsonArray::ToJson(TArray<T> & InArray,const bool bPrettyPrint=true)
```

AST · строки 249–254

```
251 Объявляет — FString JsonStr;
252 Вызывает Private::ToJson(InArray, Private::FToJsonVariantArgs(TInPlaceType<Private::FReturnStringArgs>(), &JsonStr, bPrettyPrint))
253 Возвращает JsonStr
```

<a id="sym-1449446"></a>

## UE::JsonArray::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 257 · function

```
void UE::JsonArray::ToJson(TArray<T> & InArray,Private::FPrettyWriter & JsonWriter)
```

AST · строки 257–260

```
259 Вызывает Private::ToJson(InArray, Private::FToJsonVariantArgs(TInPlaceType<Private::FWriterVariants>(), Private::FWriterVariants(TInPlaceType<Private::FPrettyWriter>(), JsonWriter)))
```

<a id="sym-1449447"></a>

## UE::JsonArray::ToJson

Source/Runtime/Json/Public/Serialization/JsonSerializable.h, строка 263 · function

```
void UE::JsonArray::ToJson(TArray<T> & InArray,Private::FCondensedWriter & JsonWriter)
```

AST · строки 263–266

```
265 Вызывает Private::ToJson(InArray, Private::FToJsonVariantArgs(TInPlaceType<Private::FWriterVariants>(), Private::FWriterVariants(TInPlaceType<Private::FCondensedWriter>(), JsonWriter)))
```

<a id="sym-1449448"></a>

## FJsonSerializerPolicy_JsonObject::FStackState::FStackState

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 29 · prototype

```
FJsonSerializerPolicy_JsonObject::FStackState::FStackState()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449449"></a>

## FJsonSerializerPolicy_JsonObject::FStackState::FStackState

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 30 · function

```
FJsonSerializerPolicy_JsonObject::FStackState::FStackState(const FGlobalState & GlobalState)
```

Границы Ctags · строки 30–35

```
34 Пустое тело функции.
```

<a id="sym-1449450"></a>

## FJsonSerializerPolicy_JsonObject::FElement::FElement

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 48 · function

```
FJsonSerializerPolicy_JsonObject::FElement::FElement(const FValue & InValue)
```

AST · строки 48–51

```
49 Инициализирует — : Identifier() , Value(InValue)
51 Пустое тело функции.
```

<a id="sym-1449451"></a>

## FJsonSerializerPolicy_JsonObject::FElement::FElement

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 53 · function

```
FJsonSerializerPolicy_JsonObject::FElement::FElement(const FMapOfValues & Object)
```

AST · строки 53–56

```
54 Инициализирует — : Identifier() , Value(MakeShared<FJsonValueObject>(Object))
56 Пустое тело функции.
```

<a id="sym-1449452"></a>

## FJsonSerializerPolicy_JsonObject::FElement::FElement

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 58 · function

```
FJsonSerializerPolicy_JsonObject::FElement::FElement(const FArrayOfValues & Array)
```

AST · строки 58–61

```
59 Инициализирует — : Identifier() , Value(MakeShared<FJsonValueArray>(Array))
61 Пустое тело функции.
```

<a id="sym-1449453"></a>

## FJsonSerializerPolicy_JsonObject::FElement::FElement

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 63 · function

```
FJsonSerializerPolicy_JsonObject::FElement::FElement(const FString & InIdentifier,const FValue & InValue)
```

AST · строки 63–67

```
64 Инициализирует — : Identifier( InIdentifier ) , Value( InValue ) , bIsKeyValuePair( true )
67 Пустое тело функции.
```

<a id="sym-1449454"></a>

## FJsonSerializerPolicy_JsonObject::GetValueFromState

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 75 · prototype

```
bool FJsonSerializerPolicy_JsonObject::GetValueFromState(const FStackState & State,FValue & OutValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448956)

<a id="sym-1449455"></a>

## FJsonSerializerPolicy_JsonObject::GetValueFromState

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 76 · prototype

```
bool FJsonSerializerPolicy_JsonObject::GetValueFromState(const FStackState & State,FArrayOfValues & OutArray)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448957)

<a id="sym-1449456"></a>

## FJsonSerializerPolicy_JsonObject::GetValueFromState

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 77 · prototype

```
bool FJsonSerializerPolicy_JsonObject::GetValueFromState(const FStackState & State,FMapOfValues & OutMap)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448958)

<a id="sym-1449457"></a>

## FJsonSerializerPolicy_JsonObject::ResetValue

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 78 · prototype

```
void FJsonSerializerPolicy_JsonObject::ResetValue(FValue & OutValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448959)

<a id="sym-1449458"></a>

## FJsonSerializerPolicy_JsonObject::ReadObjectStart

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 79 · prototype

```
void FJsonSerializerPolicy_JsonObject::ReadObjectStart(FStackState & State)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448960)

<a id="sym-1449459"></a>

## FJsonSerializerPolicy_JsonObject::ReadObjectEnd

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 80 · prototype

```
void FJsonSerializerPolicy_JsonObject::ReadObjectEnd(FStackState & State,FValue & OutValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448961)

<a id="sym-1449460"></a>

## FJsonSerializerPolicy_JsonObject::ReadArrayStart

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 81 · prototype

```
void FJsonSerializerPolicy_JsonObject::ReadArrayStart(FStackState & State)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448962)

<a id="sym-1449461"></a>

## FJsonSerializerPolicy_JsonObject::ReadArrayEnd

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 82 · prototype

```
void FJsonSerializerPolicy_JsonObject::ReadArrayEnd(FStackState & State,FValue & OutValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448963)

<a id="sym-1449462"></a>

## FJsonSerializerPolicy_JsonObject::ReadBoolean

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 85 · function

```
void FJsonSerializerPolicy_JsonObject::ReadBoolean(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 85–88

```
87 Записывает в OutValue значение MakeShared<FJsonValueBoolean>(Reader.GetValueAsBoolean())
```

<a id="sym-1449463"></a>

## FJsonSerializerPolicy_JsonObject::ReadString

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 91 · function

```
void FJsonSerializerPolicy_JsonObject::ReadString(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 91–95

```
93 Операция — using StoredCharType = typename TJsonReader<CharType>::StoredCharType;
94 Записывает в OutValue значение MakeShared<TJsonValueString<StoredCharType>>(Reader.StealInternalValueAsString())
```

<a id="sym-1449464"></a>

## FJsonSerializerPolicy_JsonObject::ReadNumberAsString

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 98 · function

```
void FJsonSerializerPolicy_JsonObject::ReadNumberAsString(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 98–102

```
100 Операция — using StoredCharType = typename TJsonReader<CharType>::StoredCharType;
101 Записывает в OutValue значение MakeShared<TJsonValueNumberString<StoredCharType>>(Reader.GetValueAsNumberString())
```

<a id="sym-1449465"></a>

## FJsonSerializerPolicy_JsonObject::ReadNumber

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 105 · function

```
void FJsonSerializerPolicy_JsonObject::ReadNumber(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 105–108

```
107 Записывает в OutValue значение MakeShared<FJsonValueNumber>(Reader.GetValueAsNumber())
```

<a id="sym-1449466"></a>

## FJsonSerializerPolicy_JsonObject::ReadNull

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 110 · prototype

```
void FJsonSerializerPolicy_JsonObject::ReadNull(FValue & OutValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448964)

<a id="sym-1449467"></a>

## FJsonSerializerPolicy_JsonObject::AddValueToObject

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 111 · prototype

```
void FJsonSerializerPolicy_JsonObject::AddValueToObject(FStackState & State,const FString & Identifier,FValue & NewValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448965)

<a id="sym-1449468"></a>

## FJsonSerializerPolicy_JsonObject::AddValueToArray

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 112 · prototype

```
void FJsonSerializerPolicy_JsonObject::AddValueToArray(FStackState & State,FValue & NewValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448966)

<a id="sym-1449469"></a>

## FJsonSerializerPolicy_JsonObject::SerializeIfBool

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 115 · function

```
bool FJsonSerializerPolicy_JsonObject::SerializeIfBool(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 115–132

```
117 Если (Element->Value->Type == EJson::Boolean)
119   Если (bWriteValueOnly)
121     Вызывает Writer.WriteValue(Element->Value->AsBool())
123   Иначе
125     Вызывает Writer.WriteValue(Element->Identifier, Element->Value->AsBool())
128   Возвращает true
131 Возвращает false
```

<a id="sym-1449470"></a>

## FJsonSerializerPolicy_JsonObject::SerializeIfNumber

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 135 · function

```
bool FJsonSerializerPolicy_JsonObject::SerializeIfNumber(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 135–166

```
137 Если (Element->Value->Type == EJson::Number)
139   Если (bWriteValueOnly)
141     Если (Element->Value->PreferStringRepresentation())
143       Вызывает Writer.WriteRawJSONValue(Element->Value->AsString())
145     Иначе
147       Вызывает Writer.WriteValue(Element->Value->AsNumber())
150   Иначе
152     Если (Element->Value->PreferStringRepresentation())
154       Вызывает Writer.WriteRawJSONValue(Element->Identifier, Element->Value->AsString())
156     Иначе
158       Вызывает Writer.WriteValue(Element->Identifier, Element->Value->AsNumber())
162   Возвращает true
165 Возвращает false
```

<a id="sym-1449471"></a>

## FJsonSerializerPolicy_JsonObject::SerializeIfString

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 169 · function

```
bool FJsonSerializerPolicy_JsonObject::SerializeIfString(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 169–186

```
171 Если (Element->Value->Type == EJson::String)
173   Если (bWriteValueOnly)
175     Вызывает Writer.WriteValue(Element->Value->AsString())
177   Иначе
179     Вызывает Writer.WriteValue(Element->Identifier, Element->Value->AsString())
182   Возвращает true
185 Возвращает false
```

<a id="sym-1449472"></a>

## FJsonSerializerPolicy_JsonObject::SerializeIfNull

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 189 · function

```
bool FJsonSerializerPolicy_JsonObject::SerializeIfNull(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 189–206

```
191 Если (Element->Value->Type == EJson::Null)
193   Если (bWriteValueOnly)
195     Вызывает Writer.WriteNull()
197   Иначе
199     Вызывает Writer.WriteNull(Element->Identifier)
202   Возвращает true
205 Возвращает false
```

<a id="sym-1449473"></a>

## FJsonSerializerPolicy_JsonObject::SerializeIfArray

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 209 · function

```
bool FJsonSerializerPolicy_JsonObject::SerializeIfArray(TArray<TSharedRef<FElement>> & ElementStack,TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 209–243

```
211 Если (Element->Value->Type == EJson::Array)
213   Если (Element->bHasBeenProcessed)
215     Вызывает Writer.WriteArrayEnd()
217   Иначе
219     Записывает в Element->bHasBeenProcessed значение true
220     Вызывает ElementStack.Push(Element)
222     Если (bWriteValueOnly)
224       Вызывает Writer.WriteArrayStart()
226     Иначе
228       Вызывает Writer.WriteArrayStart(Element->Identifier)
231     Объявляет — FArrayOfValues Values = Element->Value->AsArray();
233     Цикл — for (int Index = Values.Num() - 1; Index >= 0; --Index)
235       Вызывает ElementStack.Push(MakeShared<FElement>(Values[Index]))
239   Возвращает true
242 Возвращает false
```

<a id="sym-1449474"></a>

## FJsonSerializerPolicy_JsonObject::SerializeIfObject

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 246 · function

```
bool FJsonSerializerPolicy_JsonObject::SerializeIfObject(TArray<TSharedRef<FElement>> & ElementStack,TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 246–286

```
248 Если (Element->Value->Type == EJson::Object)
250   Если (Element->bHasBeenProcessed)
252     Вызывает Writer.WriteObjectEnd()
254   Иначе
256     Записывает в Element->bHasBeenProcessed значение true
257     Вызывает ElementStack.Push(Element)
259     Если (bWriteValueOnly)
261       Вызывает Writer.WriteObjectStart()
263     Иначе
265       Вызывает Writer.WriteObjectStart(Element->Identifier)
268     Объявляет — TArray<FJsonObject::FStringType> Keys;
269     Объявляет — FArrayOfValues Values;
270     Объявляет — FMapOfValues ElementObject = Element->Value->AsObject();
271     Вызывает ElementObject->Values.GenerateKeyArray(Keys)
272     Вызывает ElementObject->Values.GenerateValueArray(Values)
274     Вызывает check(Keys.Num() == Values.Num())
276     Цикл — for (int Index = Values.Num() - 1; Index >= 0; --Index)
278       Вызывает ElementStack.Push(MakeShared<FElement>(*Keys[Index], Values[Index]))
282   Возвращает true
285 Возвращает false
```

<a id="sym-1449475"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 301 · function

```
bool TJsonSerializer::Deserialize(const TSharedRef<TJsonReader<CharType>> & Reader,typename Policy::FValue & OutValue,EFlags InOptions=EFlags::None)
```

Возвращает результат Deserialize с аргументами *Reader, OutValue, InOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает Deserialize(*Reader, OutValue, InOptions)
```

<a id="sym-1449476"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 307 · function

```
bool TJsonSerializer::Deserialize(TJsonReader<CharType> & Reader,typename Policy::FValue & OutValue,EFlags InOptions=EFlags::None)
```

AST · строки 307–316

```
309 Объявляет — typename Policy::FStackState State;
310 Если (!Deserialize(Reader, /*OUT*/State, InOptions))
312   Возвращает false
315 Возвращает Policy::GetValueFromState(State, OutValue)
```

<a id="sym-1449477"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 319 · function

```
bool TJsonSerializer::Deserialize(const TSharedRef<TJsonReader<CharType>> & Reader,typename Policy::FArrayOfValues & OutArray,EFlags InOptions=EFlags::None)
```

Возвращает результат Deserialize с аргументами *Reader, OutArray, InOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает Deserialize(*Reader, OutArray, InOptions)
```

<a id="sym-1449478"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 325 · function

```
bool TJsonSerializer::Deserialize(TJsonReader<CharType> & Reader,typename Policy::FArrayOfValues & OutArray,EFlags InOptions=EFlags::None)
```

AST · строки 325–334

```
327 Объявляет — typename Policy::FStackState State;
328 Если (!Deserialize(Reader, /*OUT*/State, InOptions))
330   Возвращает false
333 Возвращает Policy::GetValueFromState(State, OutArray)
```

<a id="sym-1449479"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 337 · function

```
bool TJsonSerializer::Deserialize(const TSharedRef<TJsonReader<CharType>> & Reader,typename Policy::FMapOfValues & OutMap,EFlags InOptions=EFlags::None)
```

Возвращает результат Deserialize с аргументами *Reader, OutMap, InOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает Deserialize(*Reader, OutMap, InOptions)
```

<a id="sym-1449480"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 343 · function

```
bool TJsonSerializer::Deserialize(TJsonReader<CharType> & Reader,typename Policy::FMapOfValues & OutMap,EFlags InOptions=EFlags::None)
```

AST · строки 343–352

```
345 Объявляет — typename Policy::FStackState State;
346 Если (!Deserialize(Reader, /*OUT*/State, InOptions))
348   Возвращает false
351 Возвращает Policy::GetValueFromState(State, OutMap)
```

<a id="sym-1449481"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 377 · function

```
bool TJsonSerializer::Serialize(const typename Policy::FValue & Value,const FString & Identifier,const TSharedRef<TJsonWriter<CharType,PrintPolicy>> & Writer,bool bCloseWriter=true)
```

Возвращает результат Serialize с аргументами Value, Identifier, *Writer, bCloseWriter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает Serialize(Value, Identifier, *Writer, bCloseWriter)
```

<a id="sym-1449482"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 405 · function

```
bool TJsonSerializer::Serialize(const typename Policy::FValue & Value,const FString & Identifier,TJsonWriter<CharType,PrintPolicy> & Writer,bool bCloseWriter=true)
```

AST · строки 405–409

```
407 Объявляет — const TSharedRef<typename Policy::FElement> StartingElement = MakeShared<typename Policy::FElement>(Identifier, Value);
408 Возвращает Serialize<CharType, PrintPolicy>(StartingElement, Writer, bCloseWriter)
```

<a id="sym-1449483"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 426 · function

```
bool TJsonSerializer::Serialize(const typename Policy::FArrayOfValues & Array,const TSharedRef<TJsonWriter<CharType,PrintPolicy>> & Writer,bool bCloseWriter=true)
```

Возвращает результат Serialize с аргументами Array, *Writer, bCloseWriter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает Serialize(Array, *Writer, bCloseWriter)
```

<a id="sym-1449484"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 446 · function

```
bool TJsonSerializer::Serialize(const typename Policy::FArrayOfValues & Array,TJsonWriter<CharType,PrintPolicy> & Writer,bool bCloseWriter=true)
```

AST · строки 446–450

```
448 Объявляет — const TSharedRef<typename Policy::FElement> StartingElement = MakeShared<typename Policy::FElement>(Array);
449 Возвращает Serialize<CharType, PrintPolicy>(StartingElement, Writer, bCloseWriter)
```

<a id="sym-1449485"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 467 · function

```
bool TJsonSerializer::Serialize(const typename Policy::FMapOfValues & Object,const TSharedRef<TJsonWriter<CharType,PrintPolicy>> & Writer,bool bCloseWriter=true)
```

Возвращает результат Serialize с аргументами Object, *Writer, bCloseWriter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает Serialize(Object, *Writer, bCloseWriter)
```

<a id="sym-1449486"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 487 · function

```
bool TJsonSerializer::Serialize(const typename Policy::FMapOfValues & Object,TJsonWriter<CharType,PrintPolicy> & Writer,bool bCloseWriter=true)
```

AST · строки 487–491

```
489 Объявляет — const TSharedRef<typename Policy::FElement> StartingElement = MakeShared<typename Policy::FElement>(Object);
490 Возвращает Serialize<CharType, PrintPolicy>(StartingElement, Writer, bCloseWriter)
```

<a id="sym-1449487"></a>

## TJsonSerializer::Deserialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 495 · function

```
bool TJsonSerializer::Deserialize(TJsonReader<CharType> & Reader,typename Policy::FStackState & OutStackState,EFlags InOptions)
```

AST · строки 495–617

```
497 Объявляет — typename Policy::FGlobalState GlobalState;
498 Объявляет — TArray<TSharedRef<typename Policy::FStackState>> ScopeStack;
499 Объявляет — TSharedPtr<typename Policy::FStackState> CurrentState;
501 Объявляет — typename Policy::FValue NewValue;
502 Объявляет — EJsonNotation Notation;
504 Цикл с условием — while (Reader.ReadNext(Notation))
506   Объявляет — FString Identifier = Reader.GetIdentifier();
508   Вызывает Policy::ResetValue(NewValue)
510   Объявляет — bool bWasValueRead = false;
512   Выбор ветви — switch( Notation )
514     Ветка EJsonNotation::ObjectStart
516       Если (CurrentState.IsValid())
518         Вызывает ScopeStack.Push(CurrentState.ToSharedRef())
521       Записывает в CurrentState значение MakeShared<typename Policy::FStackState>(GlobalState)
522       Записывает в CurrentState->Identifier значение Identifier
523       Вызывает Policy::ReadObjectStart(*CurrentState)
525       Выходит из ближайшего цикла или switch — break;
527     Ветка EJsonNotation::ObjectEnd
529       Если (ScopeStack.Num() > 0)
531         Записывает в Identifier значение CurrentState->Identifier
532         Вызывает Policy::ReadObjectEnd(*CurrentState, NewValue)
533         Записывает в bWasValueRead значение true
534         Записывает в CurrentState значение ScopeStack.Pop()
537       Выходит из ближайшего цикла или switch — break;
539     Ветка EJsonNotation::ArrayStart
541       Если (CurrentState.IsValid())
543         Вызывает ScopeStack.Push(CurrentState.ToSharedRef())
546       Записывает в CurrentState значение MakeShared<typename Policy::FStackState>(GlobalState)
547       Вызывает Policy::ReadArrayStart(*CurrentState)
548       Записывает в CurrentState->Identifier значение Identifier
550       Выходит из ближайшего цикла или switch — break;
552     Ветка EJsonNotation::ArrayEnd
554       Если (ScopeStack.Num() > 0)
556         Записывает в Identifier значение CurrentState->Identifier
557         Вызывает Policy::ReadArrayEnd(*CurrentState, NewValue)
558         Записывает в bWasValueRead значение true
559         Записывает в CurrentState значение ScopeStack.Pop()
562       Выходит из ближайшего цикла или switch — break;
564     Ветка EJsonNotation::Boolean
565       Вызывает Policy::ReadBoolean(Reader, NewValue)
565       Записывает в bWasValueRead значение true
566       Выходит из ближайшего цикла или switch — break;
568     Ветка EJsonNotation::String
569       Вызывает Policy::ReadString(Reader, NewValue)
569       Записывает в bWasValueRead значение true
570       Выходит из ближайшего цикла или switch — break;
572     Ветка EJsonNotation::Number
574       Если (EnumHasAnyFlags(InOptions, EFlags::StoreNumbersAsStrings))
576         Вызывает Policy::ReadNumberAsString(Reader, NewValue)
578       Иначе
580         Вызывает Policy::ReadNumber(Reader, NewValue)
583       Записывает в bWasValueRead значение true
585       Выходит из ближайшего цикла или switch — break;
587     Ветка EJsonNotation::Null
588       Вызывает Policy::ReadNull(NewValue)
588       Записывает в bWasValueRead значение true
589       Выходит из ближайшего цикла или switch — break;
591     Ветка EJsonNotation::Error
592       Возвращает false
593       Выходит из ближайшего цикла или switch — break;
596   Если (bWasValueRead && CurrentState.IsValid())
598     Если (CurrentState->Type == EJson::Object)
600       Вызывает Policy::AddValueToObject(*CurrentState, Identifier, NewValue)
602     Иначе
604       Вызывает Policy::AddValueToArray(*CurrentState, NewValue)
609 Если (!CurrentState.IsValid() || !Reader.GetErrorMessage().IsEmpty())
611   Возвращает false
614 Записывает в OutStackState значение *CurrentState.Get()
616 Возвращает true
```

<a id="sym-1449488"></a>

## TJsonSerializer::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializer.h, строка 620 · function

```
bool TJsonSerializer::Serialize(const TSharedRef<typename Policy::FElement> & StartingElement,TJsonWriter<CharType,PrintPolicy> & Writer,bool bCloseWriter)
```

AST · строки 620–673

```
622 Объявляет — TArray<TSharedRef<typename Policy::FElement>> ElementStack;
623 Вызывает ElementStack.Push(StartingElement)
625 Цикл с условием — while (ElementStack.Num() > 0)
627   Объявляет — TSharedRef<typename Policy::FElement> Element = ElementStack.Pop();
630   Объявляет — const bool bWriteValueOnly = !Element->bIsKeyValuePair || (Element->Identifier.IsEmpty() && Writer.GetCurrentElementType() != EJson::Object);
632   Если (Policy::SerializeIfBool(Element, Writer, bWriteValueOnly))
634     Переходит к следующей итерации — continue;
637   Если (Policy::SerializeIfNumber(Element, Writer, bWriteValueOnly))
639     Переходит к следующей итерации — continue;
642   Если (Policy::SerializeIfString(Element, Writer, bWriteValueOnly))
644     Переходит к следующей итерации — continue;
647   Если (Policy::SerializeIfNull(Element, Writer, bWriteValueOnly))
649     Переходит к следующей итерации — continue;
652   Если (Policy::SerializeIfArray(ElementStack, Element, Writer, bWriteValueOnly))
654     Переходит к следующей итерации — continue;
657   Если (Policy::SerializeIfObject(ElementStack, Element, Writer, bWriteValueOnly))
659     Переходит к следующей итерации — continue;
662   Вызывает UE_LOGF(LogJson, Fatal, "Could not print Json Value, unrecognized type.")
665 Если (bCloseWriter)
667   Возвращает Writer.Close()
669 Иначе
671   Возвращает true
```

<a id="sym-1449489"></a>

## FJsonSerializerBase::IsLoading

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 13 · prototype

```
bool FJsonSerializerBase::IsLoading() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449490"></a>

## FJsonSerializerBase::IsSaving

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 14 · prototype

```
bool FJsonSerializerBase::IsSaving() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449491"></a>

## FJsonSerializerBase::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 15 · prototype

```
void FJsonSerializerBase::StartObject()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449492"></a>

## FJsonSerializerBase::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 16 · prototype

```
void FJsonSerializerBase::StartObject(FStringView Name)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449493"></a>

## FJsonSerializerBase::EndObject

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 17 · prototype

```
void FJsonSerializerBase::EndObject()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449494"></a>

## FJsonSerializerBase::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 18 · prototype

```
void FJsonSerializerBase::StartArray()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449495"></a>

## FJsonSerializerBase::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 19 · prototype

```
void FJsonSerializerBase::StartArray(FStringView Name)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449496"></a>

## FJsonSerializerBase::EndArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 20 · prototype

```
void FJsonSerializerBase::EndArray()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449497"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 21 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,int32 & Value)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449498"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 22 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,uint32 & Value)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449499"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 23 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,int64 & Value)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449500"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 24 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,bool & Value)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449501"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 25 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,FString & Value)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449502"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 26 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,FUtf8String & Value)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449503"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 27 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,FText & Value)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449504"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 28 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,float & Value)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449505"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 29 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,double & Value)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449506"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 30 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,FDateTime & Value)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449507"></a>

## FJsonSerializerBase::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 31 · prototype

```
void FJsonSerializerBase::Serialize(FStringView Name,JsonSimpleValueVariant & InVariant)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449508"></a>

## FJsonSerializerBase::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 32 · prototype

```
void FJsonSerializerBase::SerializeArray(FJsonSerializableArray & Array)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449509"></a>

## FJsonSerializerBase::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 33 · prototype

```
void FJsonSerializerBase::SerializeArray(FStringView Name,FJsonSerializableArray & Value)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449510"></a>

## FJsonSerializerBase::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 34 · prototype

```
void FJsonSerializerBase::SerializeArray(FStringView Name,FJsonSerializableArrayInt & Value)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449511"></a>

## FJsonSerializerBase::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 35 · prototype

```
void FJsonSerializerBase::SerializeArray(FStringView Name,FJsonSerializableArrayFloat & Value)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449512"></a>

## FJsonSerializerBase::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 36 · prototype

```
void FJsonSerializerBase::SerializeMap(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449513"></a>

## FJsonSerializerBase::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 37 · prototype

```
void FJsonSerializerBase::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt & Map)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449514"></a>

## FJsonSerializerBase::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 38 · prototype

```
void FJsonSerializerBase::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapArrayInt & Map)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449515"></a>

## FJsonSerializerBase::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 39 · prototype

```
void FJsonSerializerBase::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt64 & Map)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449516"></a>

## FJsonSerializerBase::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 40 · prototype

```
void FJsonSerializerBase::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapFloat & Map)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449517"></a>

## FJsonSerializerBase::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 41 · prototype

```
void FJsonSerializerBase::SerializeMap(FStringView Name,FJsonSerializableKeySimpleValueVariantMap & Map)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449518"></a>

## FJsonSerializerBase::SerializeSimpleMap

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 42 · prototype

```
void FJsonSerializerBase::SerializeSimpleMap(FJsonSerializableKeyValueMap & Map)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449519"></a>

## FJsonSerializerBase::SerializeMapSafe

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 43 · prototype

```
void FJsonSerializerBase::SerializeMapSafe(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449520"></a>

## FJsonSerializerBase::GetObject

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 44 · prototype

```
TSharedPtr<FJsonObject> FJsonSerializerBase::GetObject()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449521"></a>

## FJsonSerializerBase::WriteIdentifierPrefix

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 45 · prototype

```
void FJsonSerializerBase::WriteIdentifierPrefix(FStringView Name)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449522"></a>

## FJsonSerializerBase::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 46 · prototype

```
void FJsonSerializerBase::WriteRawJSONValue(FStringView Value)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449523"></a>

## FJsonSerializerBase::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 47 · prototype

```
void FJsonSerializerBase::WriteRawJSONValue(FUtf8StringView Value)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449524"></a>

## FJsonSerializerBase::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 52 · function

```
void FJsonSerializerBase::StartObject(FAnsiStringView Name)
```

AST · строки 52–55

```
54 Вызывает StartObject(StringCast<TCHAR>(Name.GetData(), Name.Len()))
```

<a id="sym-1449525"></a>

## FJsonSerializerBase::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerBase.h, строка 58 · function

```
void FJsonSerializerBase::StartArray(FAnsiStringView Name)
```

AST · строки 58–61

```
60 Вызывает StartArray(StringCast<TCHAR>(Name.GetData(), Name.Len()))
```

<a id="sym-1449526"></a>

## FJsonSerializerReader::FJsonSerializerReader

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 19 · prototype

```
FJsonSerializerReader::FJsonSerializerReader(TSharedPtr<FJsonObject> InJsonObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448967)

Комментарий исходника

```
Inits the base JSON object that is being read from

@param InJsonObject the JSON object to serialize from
```

<a id="sym-1449527"></a>

## FJsonSerializerReader::~FJsonSerializerReader

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 21 · prototype

```
FJsonSerializerReader::~FJsonSerializerReader()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448968)

<a id="sym-1449528"></a>

## FJsonSerializerReader::IsLoading

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 24 · prototype

```
bool FJsonSerializerReader::IsLoading() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448969)

Комментарий исходника

```
Is the JSON being read from
```

<a id="sym-1449529"></a>

## FJsonSerializerReader::IsSaving

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 26 · prototype

```
bool FJsonSerializerReader::IsSaving() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448970)

Комментарий исходника

```
Is the JSON being written to
```

<a id="sym-1449530"></a>

## FJsonSerializerReader::GetObject

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 28 · prototype

```
TSharedPtr<FJsonObject> FJsonSerializerReader::GetObject()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448971)

Комментарий исходника

```
Access to the root Json object being read
```

<a id="sym-1449531"></a>

## FJsonSerializerReader::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 31 · prototype

```
void FJsonSerializerReader::StartObject()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448972)

Комментарий исходника

```
Ignored
```

<a id="sym-1449532"></a>

## FJsonSerializerReader::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 33 · prototype

```
void FJsonSerializerReader::StartObject(FStringView Name)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448973)

Комментарий исходника

```
Ignored
```

<a id="sym-1449533"></a>

## FJsonSerializerReader::EndObject

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 35 · prototype

```
void FJsonSerializerReader::EndObject()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448974)

Комментарий исходника

```
Ignored
```

<a id="sym-1449534"></a>

## FJsonSerializerReader::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 37 · prototype

```
void FJsonSerializerReader::StartArray()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448975)

Комментарий исходника

```
Ignored
```

<a id="sym-1449535"></a>

## FJsonSerializerReader::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 39 · prototype

```
void FJsonSerializerReader::StartArray(FStringView Name)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448976)

Комментарий исходника

```
Ignored
```

<a id="sym-1449536"></a>

## FJsonSerializerReader::EndArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 41 · prototype

```
void FJsonSerializerReader::EndArray()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448977)

Комментарий исходника

```
Ignored
```

<a id="sym-1449537"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 48 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,int32 & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448978)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449538"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 55 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,uint32 & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448979)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449539"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 62 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,int64 & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448980)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449540"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 69 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,bool & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448981)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449541"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 76 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,FString & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448982)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449542"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 83 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,FUtf8String & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448983)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449543"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 90 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,FText & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448984)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449544"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 97 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,float & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448985)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449545"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 104 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,double & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448986)

Комментарий исходника

```
If the underlying json object has the field, it is read into the value

@param Name the name of the field to read
@param Value the out value to read the data into
```

<a id="sym-1449546"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 111 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,FDateTime & Value)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448987)

Комментарий исходника

```
Writes the field name and the corresponding value to the JSON data

@param Name the field name to write out
@param Value the value to write out
```

<a id="sym-1449547"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 118 · prototype

```
void FJsonSerializerReader::Serialize(FStringView Name,JsonSimpleValueVariant & InVariant)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448988)

Комментарий исходника

```
Writes the field name and the corresponding value to the JSON data

@param Name the field name to write out
@param Value the value to write out
```

<a id="sym-1449548"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 126 · prototype

```
void FJsonSerializerReader::SerializeArray(FJsonSerializableArray & Array)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448989)

Комментарий исходника

```
Serializes an array of values

@param Name the name of the property to serialize
@param Array the array to serialize
```

<a id="sym-1449549"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 133 · prototype

```
void FJsonSerializerReader::SerializeArray(FStringView Name,FJsonSerializableArray & Array)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448990)

Комментарий исходника

```
Serializes an array of values with an identifier

@param Name the name of the property to serialize
@param Array the array to serialize
```

<a id="sym-1449550"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 140 · prototype

```
void FJsonSerializerReader::SerializeArray(FStringView Name,FJsonSerializableArrayInt & Array)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448991)

Комментарий исходника

```
Serializes an array of values with an identifier

@param Name the name of the property to serialize
@param Array the array to serialize
```

<a id="sym-1449551"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 147 · prototype

```
void FJsonSerializerReader::SerializeArray(FStringView Name,FJsonSerializableArrayFloat & Array)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448992)

Комментарий исходника

```
Serializes an array of values with an identifier

@param Name the name of the property to serialize
@param Array the array to serialize
```

<a id="sym-1449552"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 154 · prototype

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448993)

Комментарий исходника

```
Serializes the keys & values for map

@param Name the name of the property to serialize
@param Map the map to serialize
```

<a id="sym-1449553"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 162 · prototype

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448994)

Комментарий исходника

```
Serializes the keys & values for map

@param Name the name of the property to serialize
@param Map the map to serialize
```

<a id="sym-1449554"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 170 · prototype

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapArrayInt & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448995)

Комментарий исходника

```
Serializes the keys & values for map

@param Name the name of the property to serialize
@param Map the map to serialize
```

<a id="sym-1449555"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 178 · prototype

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt64 & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448996)

Комментарий исходника

```
Serializes the keys & values for map

@param Name the name of the property to serialize
@param Map the map to serialize
```

<a id="sym-1449556"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 186 · prototype

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapFloat & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448997)

Комментарий исходника

```
Serializes the keys & values for map

@param Name the name of the property to serialize
@param Map the map to serialize
```

<a id="sym-1449557"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 194 · prototype

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeySimpleValueVariantMap & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448998)

Комментарий исходника

```
Serializes the keys & values for map

@param Name the name of the property to serialize
@param Map the map to serialize
```

<a id="sym-1449558"></a>

## FJsonSerializerReader::SerializeSimpleMap

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 196 · prototype

```
void FJsonSerializerReader::SerializeSimpleMap(FJsonSerializableKeyValueMap & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448999)

<a id="sym-1449559"></a>

## FJsonSerializerReader::SerializeMapSafe

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 204 · prototype

```
void FJsonSerializerReader::SerializeMapSafe(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

[Разбор связанной реализации](symbols-1449.md#sym-1449000)

Комментарий исходника

```
Deserializes keys and values from an object into a map, but only if the value is trivially convertable to string.

@param Name Name of property to deserialize
@param Map The Map to fill with String values found
```

<a id="sym-1449560"></a>

## FJsonSerializerReader::WriteIdentifierPrefix

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 206 · prototype

```
void FJsonSerializerReader::WriteIdentifierPrefix(FStringView Name)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449001)

<a id="sym-1449561"></a>

## FJsonSerializerReader::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 208 · prototype

```
void FJsonSerializerReader::WriteRawJSONValue(FStringView Value)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449002)

<a id="sym-1449562"></a>

## FJsonSerializerReader::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonSerializerReader.h, строка 210 · prototype

```
void FJsonSerializerReader::WriteRawJSONValue(FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449003)

<a id="sym-1449563"></a>

## FJsonSerializerWriter::FJsonSerializerWriter

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 27 · function

```
FJsonSerializerWriter::FJsonSerializerWriter(TSharedRef<TJsonWriter<CharType,PrintPolicy>> InJsonWriter)
```

AST · строки 27–30

```
27 Инициализирует — : JsonWriter(InJsonWriter)
29 Пустое тело функции.
```

<a id="sym-1449564"></a>

## FJsonSerializerWriter::~FJsonSerializerWriter

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 32 · prototype

```
FJsonSerializerWriter::~FJsonSerializerWriter()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449565"></a>

## FJsonSerializerWriter::IsLoading

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 35 · function

```
bool FJsonSerializerWriter::IsLoading() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1449566"></a>

## FJsonSerializerWriter::IsSaving

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 37 · function

```
bool FJsonSerializerWriter::IsSaving() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1449567"></a>

## FJsonSerializerWriter::GetObject

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 39 · function

```
TSharedPtr<FJsonObject> FJsonSerializerWriter::GetObject()
```

AST · строки 39–39

```
39 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-1449568"></a>

## FJsonSerializerWriter::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 44 · function

```
void FJsonSerializerWriter::StartObject()
```

Передаёт управление JsonWriter->WriteObjectStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает JsonWriter->WriteObjectStart()
```

<a id="sym-1449569"></a>

## FJsonSerializerWriter::StartObject

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 52 · function

```
void FJsonSerializerWriter::StartObject(FStringView Name)
```

Передаёт управление JsonWriter->WriteObjectStart с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает JsonWriter->WriteObjectStart(Name)
```

<a id="sym-1449570"></a>

## FJsonSerializerWriter::EndObject

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 59 · function

```
void FJsonSerializerWriter::EndObject()
```

Передаёт управление JsonWriter->WriteObjectEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449571"></a>

## FJsonSerializerWriter::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 64 · function

```
void FJsonSerializerWriter::StartArray()
```

Передаёт управление JsonWriter->WriteArrayStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает JsonWriter->WriteArrayStart()
```

<a id="sym-1449572"></a>

## FJsonSerializerWriter::StartArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 69 · function

```
void FJsonSerializerWriter::StartArray(FStringView Name)
```

Передаёт управление JsonWriter->WriteArrayStart с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает JsonWriter->WriteArrayStart(Name)
```

<a id="sym-1449573"></a>

## FJsonSerializerWriter::EndArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 74 · function

```
void FJsonSerializerWriter::EndArray()
```

Передаёт управление JsonWriter->WriteArrayEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1449574"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 84 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,int32 & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449575"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 94 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,uint32 & Value)
```

AST · строки 94–97

```
96 Вызывает JsonWriter->WriteValue(Name, static_cast<int64>(Value))
```

<a id="sym-1449576"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 104 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,int64 & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449577"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 114 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,bool & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449578"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 124 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,FString & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449579"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 134 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,FUtf8String & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449580"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 144 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,FText & Value)
```

AST · строки 144–147

```
146 Вызывает JsonWriter->WriteValue(Name, Value.ToString())
```

<a id="sym-1449581"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 154 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,float & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449582"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 164 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,double & Value)
```

Передаёт управление JsonWriter->WriteValue с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает JsonWriter->WriteValue(Name, Value)
```

<a id="sym-1449583"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 174 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,FDateTime & Value)
```

AST · строки 174–180

```
176 Если (Value.GetTicks() > 0)
178   Вызывает JsonWriter->WriteValue(Name, Value.ToIso8601())
```

<a id="sym-1449584"></a>

## FJsonSerializerWriter::Serialize

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 182 · function

```
void FJsonSerializerWriter::Serialize(FStringView Name,JsonSimpleValueVariant & InVariant)
```

AST · строки 182–199

```
184 Вызывает ::Visit([this, &Name](auto& StoredValue) { using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (std::is_same_v<StoredValueType, JsonNumberValueVariants>) { ::Visit([this, &Name](auto& StoredNumberValue) { JsonWriter->WriteValue(Name, StoredNumberValue); }, StoredValue); } else { JsonWriter->WriteValue(Name, StoredValue); } }, InVariant)
```

<a id="sym-1449585"></a>

## FJsonSerializerWriter::Serialize::__anon47bc61230102

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 185 · function

```
FJsonSerializerWriter::Serialize::__anon47bc61230102(auto& StoredValue)
```

Лямбда AST · строки 185–198

```
184 Захват лямбды — [this, &Name]
186 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
187 Если (std::is_same_v<StoredValueType, JsonNumberValueVariants>)
189   Вызывает ::Visit([this, &Name](auto& StoredNumberValue) { JsonWriter->WriteValue(Name, StoredNumberValue); }, StoredValue)
194 Иначе
196   Вызывает JsonWriter->WriteValue(Name, StoredValue)
```

<a id="sym-1449586"></a>

## FJsonSerializerWriter::Serialize::__anon47bc61230102::__anon47bc61230202

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 190 · function

```
FJsonSerializerWriter::Serialize::__anon47bc61230102::__anon47bc61230202(auto& StoredNumberValue)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this, &Name]
191 Вызывает JsonWriter->WriteValue(Name, StoredNumberValue)
```

<a id="sym-1449587"></a>

## FJsonSerializerWriter::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 207 · function

```
void FJsonSerializerWriter::SerializeArray(FJsonSerializableArray & Array)
```

AST · строки 207–216

```
209 Вызывает JsonWriter->WriteArrayStart()
211 Цикл — for (FJsonSerializableArray::TIterator ArrayIt(Array); ArrayIt; ++ArrayIt)
213   Вызывает JsonWriter->WriteValue(*ArrayIt)
215 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1449588"></a>

## FJsonSerializerWriter::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 223 · function

```
void FJsonSerializerWriter::SerializeArray(FStringView Name,FJsonSerializableArray & Array)
```

AST · строки 223–232

```
225 Вызывает JsonWriter->WriteArrayStart(Name)
227 Перебор — for (FJsonSerializableArray::ElementType& Item : Array)
229   Вызывает JsonWriter->WriteValue(Item)
231 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1449589"></a>

## FJsonSerializerWriter::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 239 · function

```
void FJsonSerializerWriter::SerializeArray(FStringView Name,FJsonSerializableArrayInt & Array)
```

AST · строки 239–248

```
241 Вызывает JsonWriter->WriteArrayStart(Name)
243 Перебор — for (FJsonSerializableArrayInt::ElementType& Item : Array)
245   Вызывает JsonWriter->WriteValue(Item)
247 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1449590"></a>

## FJsonSerializerWriter::SerializeArray

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 256 · function

```
void FJsonSerializerWriter::SerializeArray(FStringView Name,FJsonSerializableArrayFloat & Array)
```

AST · строки 256–265

```
258 Вызывает JsonWriter->WriteArrayStart(Name)
260 Перебор — for (FJsonSerializableArrayFloat::ElementType& Item : Array)
262   Вызывает JsonWriter->WriteValue(Item)
264 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1449591"></a>

## FJsonSerializerWriter::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 273 · function

```
void FJsonSerializerWriter::SerializeMap(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

AST · строки 273–282

```
275 Вызывает JsonWriter->WriteObjectStart(Name)
277 Перебор — for (FJsonSerializableKeyValueMap::ElementType& Pair : Map)
279   Вызывает Serialize(*Pair.Key, Pair.Value)
281 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449592"></a>

## FJsonSerializerWriter::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 290 · function

```
void FJsonSerializerWriter::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt & Map)
```

AST · строки 290–299

```
292 Вызывает JsonWriter->WriteObjectStart(Name)
294 Перебор — for (FJsonSerializableKeyValueMapInt::ElementType& Pair : Map)
296   Вызывает Serialize(*Pair.Key, Pair.Value)
298 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449593"></a>

## FJsonSerializerWriter::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 306 · function

```
void FJsonSerializerWriter::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapArrayInt & Map)
```

AST · строки 306–315

```
308 Вызывает JsonWriter->WriteObjectStart(Name)
310 Перебор — for (FJsonSerializableKeyValueMapArrayInt::ElementType& Pair : Map)
312   Вызывает SerializeArray(*Pair.Key, Pair.Value)
314 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449594"></a>

## FJsonSerializerWriter::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 323 · function

```
void FJsonSerializerWriter::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt64 & Map)
```

AST · строки 323–332

```
325 Вызывает JsonWriter->WriteObjectStart(Name)
327 Перебор — for (FJsonSerializableKeyValueMapInt64::ElementType& Pair : Map)
329   Вызывает Serialize(*Pair.Key, Pair.Value)
331 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449595"></a>

## FJsonSerializerWriter::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 340 · function

```
void FJsonSerializerWriter::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapFloat & Map)
```

AST · строки 340–349

```
342 Вызывает JsonWriter->WriteObjectStart(Name)
344 Перебор — for (FJsonSerializableKeyValueMapFloat::ElementType& Pair : Map)
346   Вызывает Serialize(*Pair.Key, Pair.Value)
348 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449596"></a>

## FJsonSerializerWriter::SerializeMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 351 · function

```
void FJsonSerializerWriter::SerializeMap(FStringView Name,FJsonSerializableKeySimpleValueVariantMap & Map)
```

AST · строки 351–374

```
353 Вызывает JsonWriter->WriteObjectStart(Name)
355 Перебор — for (TPair<FString, JsonSimpleValueVariant>& Pair : Map)
357   Вызывает ::Visit([this, &Pair](auto& StoredValue) { using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (std::is_same_v<StoredValueType, JsonNumberValueVariants>) { ::Visit([this, &Pair](auto& StoredNumberValue) { Serialize(*Pair.Key, StoredNumberValue); }, StoredValue); } else { Serialize(*Pair.Key, StoredValue); } }, Pair.Value)
373 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1449597"></a>

## FJsonSerializerWriter::SerializeMap::__anon47bc61230302

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 358 · function

```
FJsonSerializerWriter::SerializeMap::__anon47bc61230302(auto& StoredValue)
```

Лямбда AST · строки 358–371

```
357 Захват лямбды — [this, &Pair]
359 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
360 Если (std::is_same_v<StoredValueType, JsonNumberValueVariants>)
362   Вызывает ::Visit([this, &Pair](auto& StoredNumberValue) { Serialize(*Pair.Key, StoredNumberValue); }, StoredValue)
367 Иначе
369   Вызывает Serialize(*Pair.Key, StoredValue)
```

<a id="sym-1449598"></a>

## FJsonSerializerWriter::SerializeMap::__anon47bc61230302::__anon47bc61230402

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 363 · function

```
FJsonSerializerWriter::SerializeMap::__anon47bc61230302::__anon47bc61230402(auto& StoredNumberValue)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this, &Pair]
364 Вызывает Serialize(*Pair.Key, StoredNumberValue)
```

<a id="sym-1449599"></a>

## FJsonSerializerWriter::SerializeSimpleMap

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 376 · function

```
void FJsonSerializerWriter::SerializeSimpleMap(FJsonSerializableKeyValueMap & Map)
```

AST · строки 376–380

```
377 Пустое тело функции.
```

<a id="sym-1449600"></a>

## FJsonSerializerWriter::SerializeMapSafe

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 388 · function

```
void FJsonSerializerWriter::SerializeMapSafe(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

Передаёт управление SerializeMap с аргументами Name, Map. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает SerializeMap(Name, Map)
```

<a id="sym-1449601"></a>

## FJsonSerializerWriter::WriteIdentifierPrefix

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 393 · function

```
void FJsonSerializerWriter::WriteIdentifierPrefix(FStringView Name)
```

Передаёт управление JsonWriter->WriteIdentifierPrefix с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает JsonWriter->WriteIdentifierPrefix(Name)
```

<a id="sym-1449602"></a>

## FJsonSerializerWriter::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 398 · function

```
void FJsonSerializerWriter::WriteRawJSONValue(FStringView Value)
```

Передаёт управление JsonWriter->WriteRawJSONValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает JsonWriter->WriteRawJSONValue(Value)
```

<a id="sym-1449603"></a>

## FJsonSerializerWriter::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonSerializerWriter.h, строка 403 · function

```
void FJsonSerializerWriter::WriteRawJSONValue(FUtf8StringView Value)
```

Передаёт управление JsonWriter->WriteRawJSONValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает JsonWriter->WriteRawJSONValue(Value)
```

<a id="sym-1449604"></a>

## EJsonToken_IsShortValue

Source/Runtime/Json/Public/Serialization/JsonTypes.h, строка 54 · function

```
bool EJsonToken_IsShortValue(EJsonToken Token)
```

AST · строки 54–57

```
56 Возвращает Token >= EJsonToken::Number && Token <= EJsonToken::Null
```

<a id="sym-1449605"></a>

## HasDestinationJsonStringCharRepresentation

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 18 · function

```
bool HasDestinationJsonStringCharRepresentation(SrcChar Char)
```

AST · строки 18–21

```
20 Возвращает Char >= CHARTEXT(SrcChar, ' ') && (std::is_same_v<DstChar, SrcChar> || !std::is_same_v<DstChar, ANSICHAR> || Char <= (SrcChar)0x7E)
```

<a id="sym-1449606"></a>

## AppendEscapeJsonString

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 33 · function

```
StringType & AppendEscapeJsonString(StringType & AppendTo,const FString & StringVal)
```

Границы Ctags · строки 33–63

```
35 Операция — using CharType = typename StringType::ElementType;
36 Обновляет AppendTo операцией += с TEXT("\"")
37 Цикл — for (const CharType* Char = *StringVal; *Char != CHARTEXT(CharType, '\0'); ++Char)
39   Выбор ветви — switch (*Char)
41     Ветка CHARTEXT(CharType, '\\')
41       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\\\")
41       Выходит из ближайшего цикла или switch — break;
42     Ветка CHARTEXT(CharType, '\n')
42       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\n")
42       Выходит из ближайшего цикла или switch — break;
43     Ветка CHARTEXT(CharType, '\t')
43       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\t")
43       Выходит из ближайшего цикла или switch — break;
44     Ветка CHARTEXT(CharType, '\b')
44       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\b")
44       Выходит из ближайшего цикла или switch — break;
45     Ветка CHARTEXT(CharType, '\f')
45       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\f")
45       Выходит из ближайшего цикла или switch — break;
46     Ветка CHARTEXT(CharType, '\r')
46       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\r")
46       Выходит из ближайшего цикла или switch — break;
47     Ветка CHARTEXT(CharType, '\"')
47       Обновляет AppendTo операцией += с CHARTEXT(CharType, "\\\"")
47       Выходит из ближайшего цикла или switch — break;
48     Ветка default
50       Если (HasDestinationJsonStringCharRepresentation<CharType>(*Char) )
52         Обновляет AppendTo операцией += с *Char
54       Иначе
56         Вызывает AppendTo.Appendf(CHARTEXT(CharType, "\\u%04x"), *Char)
60 Обновляет AppendTo операцией += с CHARTEXT(CharType, "\"")
62 Возвращает AppendTo
```

<a id="sym-1449607"></a>

## EscapeJsonString

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 71 · function

```
FString EscapeJsonString(const FString & StringVal)
```

AST · строки 71–75

```
73 Объявляет — FString Result;
74 Возвращает AppendEscapeJsonString(Result, StringVal)
```

<a id="sym-1449608"></a>

## TJsonWriter::Create

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 88 · function

```
TSharedRef<TJsonWriter> TJsonWriter::Create(FArchive * const Stream,int32 InitialIndentLevel=0)
```

AST · строки 88–91

```
90 Возвращает MakeShareable( new TJsonWriter< CharType, PrintPolicy >( Stream, InitialIndentLevel ) )
```

<a id="sym-1449609"></a>

## TJsonWriter::~TJsonWriter

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 95 · prototype

```
TJsonWriter::~TJsonWriter()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449610"></a>

## TJsonWriter::GetIndentLevel

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 97 · function

```
int32 TJsonWriter::GetIndentLevel() const
```

AST · строки 97–97

```
97 Возвращает IndentLevel
```

<a id="sym-1449611"></a>

## TJsonWriter::CanWriteObjectStart

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 99 · function

```
bool TJsonWriter::CanWriteObjectStart() const
```

Возвращает результат CanWriteObjectWithoutIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает CanWriteObjectWithoutIdentifier()
```

<a id="sym-1449612"></a>

## TJsonWriter::GetCurrentElementType

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 104 · function

```
EJson TJsonWriter::GetCurrentElementType() const
```

AST · строки 104–107

```
106 Возвращает Stack.Num() > 0 ? Stack.Top() : EJson::None
```

<a id="sym-1449613"></a>

## TJsonWriter::WriteObjectStart

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 109 · function

```
void TJsonWriter::WriteObjectStart()
```

AST · строки 109–124

```
111 Вызывает check(CanWriteObjectWithoutIdentifier())
112 Вызывает WriteCommaIfNeeded()
114 Если (PreviousTokenWritten != EJsonToken::None )
116   Вызывает PrintPolicy::WriteLineTerminator(Stream)
117   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
120 Вызывает PrintPolicy::WriteChar(Stream, CharType('{'))
121 Операция — ++IndentLevel
122 Вызывает Stack.Push( EJson::Object )
123 Записывает в PreviousTokenWritten значение EJsonToken::CurlyOpen
```

<a id="sym-1449614"></a>

## TJsonWriter::WriteObjectStart

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 127 · function

```
void TJsonWriter::WriteObjectStart(IdentifierType && Identifier)
```

AST · строки 127–138

```
129 Вызывает check( Stack.Top() == EJson::Object )
130 Вызывает WriteIdentifier(Forward<IdentifierType>(Identifier))
132 Вызывает PrintPolicy::WriteLineTerminator(Stream)
133 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
134 Вызывает PrintPolicy::WriteChar(Stream, CharType('{'))
135 Операция — ++IndentLevel
136 Вызывает Stack.Push( EJson::Object )
137 Записывает в PreviousTokenWritten значение EJsonToken::CurlyOpen
```

<a id="sym-1449615"></a>

## TJsonWriter::WriteObjectEnd

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 140 · function

```
void TJsonWriter::WriteObjectEnd()
```

AST · строки 140–151

```
142 Вызывает check( Stack.Top() == EJson::Object )
144 Вызывает PrintPolicy::WriteLineTerminator(Stream)
146 Операция — --IndentLevel
147 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
148 Вызывает PrintPolicy::WriteChar(Stream, CharType('}'))
149 Вызывает Stack.Pop()
150 Записывает в PreviousTokenWritten значение EJsonToken::CurlyClose
```

<a id="sym-1449616"></a>

## TJsonWriter::WriteArrayStart

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 153 · function

```
void TJsonWriter::WriteArrayStart()
```

AST · строки 153–168

```
155 Вызывает check(CanWriteValueWithoutIdentifier())
156 Вызывает WriteCommaIfNeeded()
158 Если (PreviousTokenWritten != EJsonToken::None )
160   Вызывает PrintPolicy::WriteLineTerminator(Stream)
161   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
164 Вызывает PrintPolicy::WriteChar(Stream, CharType('['))
165 Операция — ++IndentLevel
166 Вызывает Stack.Push( EJson::Array )
167 Записывает в PreviousTokenWritten значение EJsonToken::SquareOpen
```

<a id="sym-1449617"></a>

## TJsonWriter::WriteArrayStart

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 171 · function

```
void TJsonWriter::WriteArrayStart(IdentifierType && Identifier)
```

AST · строки 171–181

```
173 Вызывает check( Stack.Top() == EJson::Object )
174 Вызывает WriteIdentifier(Forward<IdentifierType>(Identifier))
176 Вызывает PrintPolicy::WriteSpace( Stream )
177 Вызывает PrintPolicy::WriteChar(Stream, CharType('['))
178 Операция — ++IndentLevel
179 Вызывает Stack.Push( EJson::Array )
180 Записывает в PreviousTokenWritten значение EJsonToken::SquareOpen
```

<a id="sym-1449618"></a>

## TJsonWriter::WriteArrayEnd

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 183 · function

```
void TJsonWriter::WriteArrayEnd()
```

AST · строки 183–198

```
185 Вызывает check( Stack.Top() == EJson::Array )
187 Операция — --IndentLevel
189 Если (PreviousTokenWritten != EJsonToken::SquareOpen)
191   Вызывает PrintPolicy::WriteLineTerminator(Stream)
192   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
195 Вызывает PrintPolicy::WriteChar(Stream, CharType(']'))
196 Вызывает Stack.Pop()
197 Записывает в PreviousTokenWritten значение EJsonToken::SquareClose
```

<a id="sym-1449619"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 201 · function

```
void TJsonWriter::WriteValue(uint8 Value)
```

AST · строки 201–217

```
203 Вызывает check(CanWriteValueWithoutIdentifier())
204 Вызывает WriteCommaIfNeeded()
206 Если (EJsonToken_IsShortValue(PreviousTokenWritten))
208   Вызывает PrintPolicy::WriteSpace(Stream)
210 Иначе
212   Вызывает PrintPolicy::WriteLineTerminator(Stream)
213   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
216 Записывает в PreviousTokenWritten значение WriteValueOnly(Value)
```

<a id="sym-1449620"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 220 · function

```
void TJsonWriter::WriteValue(FValue && Value)
```

AST · строки 220–236

```
222 Вызывает check(CanWriteValueWithoutIdentifier())
223 Вызывает WriteCommaIfNeeded()
225 Если (EJsonToken_IsShortValue(PreviousTokenWritten))
227   Вызывает PrintPolicy::WriteSpace(Stream)
229 Иначе
231   Вызывает PrintPolicy::WriteLineTerminator(Stream)
232   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
235 Записывает в PreviousTokenWritten значение WriteValueOnly(Forward<FValue>(Value))
```

<a id="sym-1449621"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 238 · function

```
void TJsonWriter::WriteValue(FStringView Value)
```

AST · строки 238–246

```
240 Вызывает check(CanWriteValueWithoutIdentifier())
241 Вызывает WriteCommaIfNeeded()
243 Вызывает PrintPolicy::WriteLineTerminator(Stream)
244 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
245 Записывает в PreviousTokenWritten значение WriteValueOnly(Value)
```

<a id="sym-1449622"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 248 · function

```
void TJsonWriter::WriteValue(const FString & Value)
```

AST · строки 248–256

```
250 Вызывает check(CanWriteValueWithoutIdentifier())
251 Вызывает WriteCommaIfNeeded()
253 Вызывает PrintPolicy::WriteLineTerminator(Stream)
254 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
255 Записывает в PreviousTokenWritten значение WriteValueOnly(Value)
```

<a id="sym-1449623"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 260 · function

```
void TJsonWriter::WriteValue(IdentifierType && Identifier,uint8 Value)
```

AST · строки 260–267

```
262 Вызывает check( Stack.Top() == EJson::Object )
263 Вызывает WriteIdentifier(Forward<IdentifierType>(Identifier))
265 Вызывает PrintPolicy::WriteSpace(Stream)
266 Записывает в PreviousTokenWritten значение WriteValueOnly(Value)
```

<a id="sym-1449624"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 270 · function

```
void TJsonWriter::WriteValue(IdentifierType && Identifier,FValue && Value)
```

AST · строки 270–277

```
272 Вызывает check( Stack.Top() == EJson::Object )
273 Вызывает WriteIdentifier(Forward<IdentifierType>(Identifier))
275 Вызывает PrintPolicy::WriteSpace(Stream)
276 Записывает в PreviousTokenWritten значение WriteValueOnly(Forward<FValue>(Value))
```

<a id="sym-1449625"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 280 · function

```
void TJsonWriter::WriteValue(IdentifierType && Identifier,const TArray<ElementType> & Array)
```

AST · строки 280–288

```
282 Вызывает WriteArrayStart(Forward<IdentifierType>(Identifier))
283 Цикл — for (int Idx = 0; Idx < Array.Num(); Idx++)
285   Вызывает WriteValue(Array[Idx])
287 Вызывает WriteArrayEnd()
```

<a id="sym-1449626"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 291 · function

```
void TJsonWriter::WriteValue(IdentifierType && Identifier,const TMap<MapIdentifierType,MapElementType> & Map)
```

AST · строки 291–299

```
293 Вызывает WriteObjectStart(Forward<IdentifierType>(Identifier))
294 Перебор — for (const TPair<MapIdentifierType, MapElementType>& Element : Map)
296   Вызывает WriteValue(Element.Key, Element.Value)
298 Вызывает WriteObjectEnd()
```

<a id="sym-1449627"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 302 · function

```
void TJsonWriter::WriteValue(const TMap<MapIdentifierType,MapElementType> & Map)
```

AST · строки 302–310

```
304 Вызывает WriteObjectStart()
305 Перебор — for (const TPair<MapIdentifierType, MapElementType>& Element : Map)
307   Вызывает WriteValue(Element.Key, Element.Value)
309 Вызывает WriteObjectEnd()
```

<a id="sym-1449628"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 312 · function

```
void TJsonWriter::WriteValue(FStringView Identifier,const TCHAR * Value)
```

AST · строки 312–315

```
314 Вызывает WriteValue(Identifier, FStringView(Value))
```

<a id="sym-1449629"></a>

## TJsonWriter::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 319 · function

```
void TJsonWriter::WriteRawJSONValue(FStringView Identifier,FStringView Value)
```

Передаёт управление WriteRawJSONValueImpl с аргументами Identifier, Value. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает WriteRawJSONValueImpl(Identifier, Value)
```

<a id="sym-1449630"></a>

## TJsonWriter::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 326 · function

```
void TJsonWriter::WriteRawJSONValue(FUtf8StringView Identifier,FUtf8StringView Value)
```

Передаёт управление WriteRawJSONValueImpl с аргументами Identifier, Value. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает WriteRawJSONValueImpl(Identifier, Value)
```

<a id="sym-1449631"></a>

## TJsonWriter::WriteNull

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 332 · function

```
void TJsonWriter::WriteNull(IdentifierType && Identifier)
```

AST · строки 332–335

```
334 Вызывает WriteValue(Forward<IdentifierType>(Identifier), nullptr)
```

<a id="sym-1449632"></a>

## TJsonWriter::WriteValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 337 · function

```
void TJsonWriter::WriteValue(const TCHAR * Value)
```

AST · строки 337–340

```
339 Вызывает WriteValue(FStringView(Value))
```

<a id="sym-1449633"></a>

## TJsonWriter::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 344 · function

```
void TJsonWriter::WriteRawJSONValue(FStringView Value)
```

Передаёт управление WriteRawJSONValueImpl с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает WriteRawJSONValueImpl(Value)
```

<a id="sym-1449634"></a>

## TJsonWriter::WriteRawJSONValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 351 · function

```
void TJsonWriter::WriteRawJSONValue(FUtf8StringView Value)
```

Передаёт управление WriteRawJSONValueImpl с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает WriteRawJSONValueImpl(Value)
```

<a id="sym-1449635"></a>

## TJsonWriter::WriteNull

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 356 · function

```
void TJsonWriter::WriteNull()
```

Передаёт управление WriteValue с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает WriteValue(nullptr)
```

<a id="sym-1449636"></a>

## TJsonWriter::Close

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 361 · function

```
bool TJsonWriter::Close()
```

AST · строки 361–367

```
363 Возвращает ( PreviousTokenWritten == EJsonToken::None || PreviousTokenWritten == EJsonToken::CurlyClose || PreviousTokenWritten == EJsonToken::SquareClose ) && Stack.Num() == 0
```

<a id="sym-1449637"></a>

## TJsonWriter::WriteIdentifierPrefix

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 373 · function

```
void TJsonWriter::WriteIdentifierPrefix(IdentifierType && Identifier)
```

AST · строки 373–379

```
375 Вызывает check(Stack.Top() == EJson::Object)
376 Вызывает WriteIdentifier(Forward<IdentifierType>(Identifier))
377 Вызывает PrintPolicy::WriteSpace(Stream)
378 Записывает в PreviousTokenWritten значение EJsonToken::Identifier
```

<a id="sym-1449638"></a>

## TJsonWriter::TJsonWriter

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 389 · function

```
TJsonWriter::TJsonWriter(FArchive * const InStream,int32 InitialIndentLevel)
```

AST · строки 389–394

```
390 Инициализирует — : Stream( InStream ) , Stack() , PreviousTokenWritten(EJsonToken::None) , IndentLevel(InitialIndentLevel)
394 Пустое тело функции.
```

<a id="sym-1449639"></a>

## TJsonWriter::CanWriteValueWithoutIdentifier

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 398 · function

```
bool TJsonWriter::CanWriteValueWithoutIdentifier() const
```

AST · строки 398–401

```
400 Возвращает Stack.Num() <= 0 || Stack.Top() == EJson::Array || PreviousTokenWritten == EJsonToken::Identifier
```

<a id="sym-1449640"></a>

## TJsonWriter::CanWriteObjectWithoutIdentifier

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 403 · function

```
bool TJsonWriter::CanWriteObjectWithoutIdentifier() const
```

AST · строки 403–406

```
405 Возвращает Stack.Num() <= 0 || Stack.Top() == EJson::Array || PreviousTokenWritten == EJsonToken::Identifier || PreviousTokenWritten == EJsonToken::Colon
```

<a id="sym-1449641"></a>

## TJsonWriter::WriteCommaIfNeeded

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 408 · function

```
void TJsonWriter::WriteCommaIfNeeded()
```

AST · строки 408–416

```
410 Если ( PreviousTokenWritten != EJsonToken::CurlyOpen && PreviousTokenWritten != EJsonToken::SquareOpen && PreviousTokenWritten != EJsonToken::Identifier && PreviousTokenWritten != EJsonToken::Comma && PreviousTokenWritten != EJsonToken::None)
412   Вызывает PrintPolicy::WriteChar(Stream, CharType(','))
414   Записывает в PreviousTokenWritten значение EJsonToken::Comma
```

<a id="sym-1449642"></a>

## TJsonWriter::WriteIdentifier

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 419 · function

```
void TJsonWriter::WriteIdentifier(const InCharType * Identifier)
```

AST · строки 419–429

```
421 Вызывает WriteCommaIfNeeded()
422 Вызывает PrintPolicy::WriteLineTerminator(Stream)
424 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
425 Вызывает WriteStringValue(TStringView<InCharType>(Identifier))
426 Вызывает PrintPolicy::WriteChar(Stream, CharType(':'))
428 Записывает в PreviousTokenWritten значение EJsonToken::Identifier
```

<a id="sym-1449643"></a>

## TJsonWriter::WriteIdentifier

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 432 · function

```
void TJsonWriter::WriteIdentifier(TStringView<InCharType> Identifier)
```

AST · строки 432–442

```
434 Вызывает WriteCommaIfNeeded()
435 Вызывает PrintPolicy::WriteLineTerminator(Stream)
437 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
438 Вызывает WriteStringValue(Identifier)
439 Вызывает PrintPolicy::WriteChar(Stream, CharType(':'))
441 Записывает в PreviousTokenWritten значение EJsonToken::Identifier
```

<a id="sym-1449644"></a>

## TJsonWriter::WriteIdentifier

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 444 · function

```
void TJsonWriter::WriteIdentifier(const FText & Identifier)
```

AST · строки 444–447

```
446 Вызывает WriteIdentifier(Identifier.ToString())
```

<a id="sym-1449645"></a>

## TJsonWriter::WriteIdentifier

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 449 · function

```
void TJsonWriter::WriteIdentifier(const FString & Identifier)
```

AST · строки 449–459

```
451 Вызывает WriteCommaIfNeeded()
452 Вызывает PrintPolicy::WriteLineTerminator(Stream)
454 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
455 Вызывает WriteStringValue(FStringView(Identifier))
456 Вызывает PrintPolicy::WriteChar(Stream, CharType(':'))
458 Записывает в PreviousTokenWritten значение EJsonToken::Identifier
```

<a id="sym-1449646"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 461 · function

```
EJsonToken TJsonWriter::WriteValueOnly(bool Value)
```

AST · строки 461–465

```
463 Вызывает PrintPolicy::WriteString(Stream, Value ? TEXTVIEW("true") : TEXTVIEW("false"))
464 Возвращает Value ? EJsonToken::True : EJsonToken::False
```

<a id="sym-1449647"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 467 · function

```
EJsonToken TJsonWriter::WriteValueOnly(float Value)
```

AST · строки 467–471

```
469 Вызывает PrintPolicy::WriteFloat(Stream, Value)
470 Возвращает EJsonToken::Number
```

<a id="sym-1449648"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 473 · function

```
EJsonToken TJsonWriter::WriteValueOnly(double Value)
```

AST · строки 473–479

```
477 Вызывает PrintPolicy::WriteDouble(Stream, Value)
478 Возвращает EJsonToken::Number
```

<a id="sym-1449649"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 481 · function

```
EJsonToken TJsonWriter::WriteValueOnly(int32 Value)
```

AST · строки 481–484

```
483 Возвращает WriteValueOnly((int64)Value)
```

<a id="sym-1449650"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 486 · function

```
EJsonToken TJsonWriter::WriteValueOnly(int64 Value)
```

AST · строки 486–490

```
488 Вызывает PrintPolicy::WriteString(Stream, WriteToString<32>(Value))
489 Возвращает EJsonToken::Number
```

<a id="sym-1449651"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 493 · function

```
EJsonToken TJsonWriter::WriteValueOnly(uint8 Value)
```

AST · строки 493–496

```
495 Возвращает WriteValueOnly((uint64)Value)
```

<a id="sym-1449652"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 498 · function

```
EJsonToken TJsonWriter::WriteValueOnly(uint32 Value)
```

AST · строки 498–501

```
500 Возвращает WriteValueOnly((uint64)Value)
```

<a id="sym-1449653"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 503 · function

```
EJsonToken TJsonWriter::WriteValueOnly(uint64 Value)
```

AST · строки 503–507

```
505 Вызывает PrintPolicy::WriteString(Stream, WriteToString<32>(Value))
506 Возвращает EJsonToken::Number
```

<a id="sym-1449654"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 509 · function

```
EJsonToken TJsonWriter::WriteValueOnly(TYPE_OF_NULLPTR)
```

AST · строки 509–513

```
511 Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("null"))
512 Возвращает EJsonToken::Null
```

<a id="sym-1449655"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 515 · function

```
EJsonToken TJsonWriter::WriteValueOnly(const TCHAR * Value)
```

AST · строки 515–519

```
517 Вызывает WriteStringValue(FStringView(Value))
518 Возвращает EJsonToken::String
```

<a id="sym-1449656"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 521 · function

```
EJsonToken TJsonWriter::WriteValueOnly(FStringView Value)
```

AST · строки 521–525

```
523 Вызывает WriteStringValue(Value)
524 Возвращает EJsonToken::String
```

<a id="sym-1449657"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 527 · function

```
EJsonToken TJsonWriter::WriteValueOnly(FUtf8StringView Value)
```

AST · строки 527–531

```
529 Вызывает WriteStringValue(Value)
530 Возвращает EJsonToken::String
```

<a id="sym-1449658"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 534 · function

```
EJsonToken TJsonWriter::WriteValueOnly(TSharedRef<ValueType> ValueRef)
```

Возвращает результат WriteValueOnly с аргументами *ValueRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает WriteValueOnly(*ValueRef)
```

<a id="sym-1449659"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 540 · function

```
EJsonToken TJsonWriter::WriteValueOnly(TSharedPtr<ValueType> ValuePtr)
```

AST · строки 540–550

```
542 Если (ValuePtr.IsValid())
544   Возвращает WriteValueOnly(*ValuePtr)
546 Иначе
548   Возвращает WriteValueOnly(nullptr)
```

<a id="sym-1449660"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 553 · function

```
EJsonToken TJsonWriter::WriteValueOnly(const TVariant<ValueTypes...> & Variant)
```

AST · строки 553–559

```
555 Возвращает Visit([this](const auto& Value) { return WriteValueOnly(Value); }, Variant)
```

<a id="sym-1449661"></a>

## TJsonWriter::WriteValueOnly::__anon57af55890102

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 556 · function

```
TJsonWriter::WriteValueOnly::__anon57af55890102(const auto& Value)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — [this]
557 Возвращает WriteValueOnly(Value)
```

<a id="sym-1449662"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 562 · function

```
EJsonToken TJsonWriter::WriteValueOnly(const TMap<MapIdentifierType,MapElementType> & Map)
```

AST · строки 562–572

```
564 Вызывает WriteObjectStart()
565 Перебор — for (const TPair<MapIdentifierType, MapElementType>& Element : Map)
567   Вызывает WriteValue(Element.Key, Element.Value)
569 Вызывает WriteObjectEnd()
571 Возвращает PreviousTokenWritten
```

<a id="sym-1449663"></a>

## TJsonWriter::WriteValueOnly

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 575 · function

```
EJsonToken TJsonWriter::WriteValueOnly(const TArray<ArrayElementType> & Array)
```

AST · строки 575–585

```
577 Вызывает WriteArrayStart()
578 Цикл — for (int Idx = 0; Idx < Array.Num(); Idx++)
580   Вызывает WriteValue(Array[Idx])
582 Вызывает WriteArrayEnd()
584 Возвращает PreviousTokenWritten
```

<a id="sym-1449664"></a>

## TJsonWriter::WriteStringValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 587 · function

```
void TJsonWriter::WriteStringValue(FAnsiStringView String)
```

AST · строки 587–592

```
589 Вызывает PrintPolicy::WriteChar(Stream, CharType('"'))
590 Вызывает WriteEscapedString(String)
591 Вызывает PrintPolicy::WriteChar(Stream, CharType('"'))
```

<a id="sym-1449665"></a>

## TJsonWriter::WriteStringValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 594 · function

```
void TJsonWriter::WriteStringValue(FStringView String)
```

AST · строки 594–599

```
596 Вызывает PrintPolicy::WriteChar(Stream, CharType('"'))
597 Вызывает WriteEscapedString(String)
598 Вызывает PrintPolicy::WriteChar(Stream, CharType('"'))
```

<a id="sym-1449666"></a>

## TJsonWriter::WriteStringValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 601 · function

```
void TJsonWriter::WriteStringValue(const FString & String)
```

AST · строки 601–604

```
603 Вызывает TJsonWriter::WriteStringValue(FStringView(String))
```

<a id="sym-1449667"></a>

## TJsonWriter::WriteStringValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 606 · function

```
void TJsonWriter::WriteStringValue(FUtf8StringView String)
```

AST · строки 606–611

```
608 Вызывает PrintPolicy::WriteChar(Stream, CharType('"'))
609 Вызывает WriteEscapedString(String)
610 Вызывает PrintPolicy::WriteChar(Stream, CharType('"'))
```

<a id="sym-1449668"></a>

## TJsonWriter::WriteStringValue

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 613 · function

```
void TJsonWriter::WriteStringValue(const FUtf8String & String)
```

AST · строки 613–616

```
615 Вызывает TJsonWriter::WriteStringValue(FUtf8StringView(String))
```

<a id="sym-1449669"></a>

## TJsonWriter::WriteRawJSONValueImpl

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 621 · function

```
void TJsonWriter::WriteRawJSONValueImpl(FStringView Identifier,TStringView<InCharType> Value)
```

AST · строки 621–629

```
623 Вызывает check(Stack.Top() == EJson::Object)
624 Вызывает WriteIdentifier(Identifier)
626 Вызывает PrintPolicy::WriteSpace(Stream)
627 Вызывает PrintPolicy::WriteString(Stream, Value)
628 Записывает в PreviousTokenWritten значение EJsonToken::String
```

<a id="sym-1449670"></a>

## TJsonWriter::WriteRawJSONValueImpl

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 632 · function

```
void TJsonWriter::WriteRawJSONValueImpl(TStringView<InCharType> Value)
```

AST · строки 632–649

```
634 Вызывает check(CanWriteValueWithoutIdentifier())
635 Вызывает WriteCommaIfNeeded()
637 Если (PreviousTokenWritten != EJsonToken::True && PreviousTokenWritten != EJsonToken::False && PreviousTokenWritten != EJsonToken::SquareOpen)
639   Вызывает PrintPolicy::WriteLineTerminator(Stream)
640   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
642 Иначе
644   Вызывает PrintPolicy::WriteSpace(Stream)
647 Вызывает PrintPolicy::WriteString(Stream, Value)
648 Записывает в PreviousTokenWritten значение EJsonToken::String
```

<a id="sym-1449671"></a>

## TJsonWriter::WriteEscapedString

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 652 · function

```
void TJsonWriter::WriteEscapedString(TStringView<InCharType> InView)
```

AST · строки 652–725

```
654 Объявляет — auto NeedsEscaping = [](InCharType Char) -> bool { switch (Char) { case CHARTEXT(InCharType, '\\'): return true; case CHARTEXT(InCharType, '\n'): return true; case CHARTEXT(InCharType, '\t'): return true; case CHARTEXT(InCharType, '\b'): return true; case CHARTEXT(InCharType, '\f'): return true; case CHARTEXT(InCharType, '\r'): return true; case CHARTEXT(InCharType, '\"'): return true; default: // Must escape control characters or non representable characters if (HasDestinationJsonStringCharRepresentation<CharType>(Char)) { return false; } else { return true; } } };
679 Цикл с условием — while (!InView.IsEmpty())
682   Объявляет — constexpr int32 LongestRun = 2048;
683   Объявляет — int32 EndIndex = 0;
684   Цикл — for (; EndIndex < InView.Len() && EndIndex < LongestRun; ++EndIndex)
686     Если (NeedsEscaping(InView[EndIndex]))
688       Выходит из ближайшего цикла или switch — break;
691   Если (TStringView<InCharType> Blittable = InView.Left(EndIndex); !Blittable.IsEmpty())
693     Вызывает PrintPolicy::WriteString(Stream, Blittable)
695   Вызывает InView.RightChopInline(EndIndex)
696   Цикл — for (EndIndex = 0; EndIndex < InView.Len(); ++EndIndex)
698     Объявляет — InCharType Char = InView[EndIndex];
699     Выбор ветви — switch (Char)
701       Ветка CHARTEXT(InCharType, '\\')
701         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\\\"))
701         Переходит к следующей итерации — continue;
702       Ветка CHARTEXT(InCharType, '\n')
702         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\n"))
702         Переходит к следующей итерации — continue;
703       Ветка CHARTEXT(InCharType, '\t')
703         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\t"))
703         Переходит к следующей итерации — continue;
704       Ветка CHARTEXT(InCharType, '\b')
704         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\b"))
704         Переходит к следующей итерации — continue;
705       Ветка CHARTEXT(InCharType, '\f')
705         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\f"))
705         Переходит к следующей итерации — continue;
706       Ветка CHARTEXT(InCharType, '\r')
706         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\r"))
706         Переходит к следующей итерации — continue;
707       Ветка CHARTEXT(InCharType, '\"')
707         Вызывает PrintPolicy::WriteString(Stream, TEXTVIEW("\\\""))
707         Переходит к следующей итерации — continue;
708       Ветка default
708         Выходит из ближайшего цикла или switch — break;
712     Если (HasDestinationJsonStringCharRepresentation<CharType>(Char))
714       Выходит из ближайшего цикла или switch — break;
716     Иначе
718       Объявляет — TAnsiStringBuilder<8> Builder;
719       Вызывает Builder.Appendf("\\u%04x", Char)
720       Вызывает PrintPolicy::WriteString(Stream, Builder.ToView())
723   Вызывает InView.RightChopInline(EndIndex)
```

<a id="sym-1449672"></a>

## TJsonWriter::WriteEscapedString::__anon57af55890202

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 655 · function

```
bool TJsonWriter::WriteEscapedString::__anon57af55890202(InCharType Char)
```

Лямбда AST · строки 655–676

```
654 Захват лямбды — []
656 Выбор ветви — switch (Char)
658   Ветка CHARTEXT(InCharType, '\\')
658     Возвращает true
659   Ветка CHARTEXT(InCharType, '\n')
659     Возвращает true
660   Ветка CHARTEXT(InCharType, '\t')
660     Возвращает true
661   Ветка CHARTEXT(InCharType, '\b')
661     Возвращает true
662   Ветка CHARTEXT(InCharType, '\f')
662     Возвращает true
663   Ветка CHARTEXT(InCharType, '\r')
663     Возвращает true
664   Ветка CHARTEXT(InCharType, '\"')
664     Возвращает true
665   Ветка default
667     Если (HasDestinationJsonStringCharRepresentation<CharType>(Char))
669       Возвращает false
671     Иначе
673       Возвращает true
```

<a id="sym-1449673"></a>

## TJsonStringWriter::Create

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 742 · function

```
TSharedRef<TJsonStringWriter> TJsonStringWriter::Create(StringType * const InStream,int32 InitialIndent=0)
```

AST · строки 742–745

```
744 Возвращает MakeShareable(new TJsonStringWriter(InStream, InitialIndent))
```

<a id="sym-1449674"></a>

## TJsonStringWriter::~TJsonStringWriter

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 749 · function

```
TJsonStringWriter::~TJsonStringWriter()
```

AST · строки 749–753

```
751 Вызывает check(this->Stream->Close())
752 Операция — delete this->Stream
```

<a id="sym-1449675"></a>

## TJsonStringWriter::Close

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 755 · function

```
bool TJsonStringWriter::Close()
```

AST · строки 755–761

```
758 Вызывает OutString->Reset(Bytes.Num() / sizeof(CharType))
759 Вызывает OutString->AppendChars((const CharType*)Bytes.GetData(), Bytes.Num() / sizeof(CharType))
760 Возвращает TJsonWriter<CharType, PrintPolicy>::Close()
```

<a id="sym-1449676"></a>

## TJsonStringWriter::TJsonStringWriter

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 765 · function

```
TJsonStringWriter::TJsonStringWriter(StringType * const InOutString,int32 InitialIndent)
```

AST · строки 765–769

```
766 Инициализирует — : TJsonWriter<CharType, PrintPolicy>(new FMemoryWriter(Bytes), InitialIndent) , Bytes() , OutString(InOutString)
769 Пустое тело функции.
```

<a id="sym-1449677"></a>

## TJsonWriterFactory::Create

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 783 · function

```
TSharedRef<TJsonWriter<CharType,PrintPolicy>> TJsonWriterFactory::Create(FArchive * const Stream,int32 InitialIndent=0)
```

AST · строки 783–786

```
785 Возвращает TJsonWriter< CharType, PrintPolicy >::Create(Stream, InitialIndent)
```

<a id="sym-1449678"></a>

## TJsonWriterFactory::Create

Source/Runtime/Json/Public/Serialization/JsonWriter.h, строка 788 · function

```
TSharedRef<TJsonWriter<CharType,PrintPolicy>> TJsonWriterFactory::Create(StringType * const Stream,int32 InitialIndent=0)
```

AST · строки 788–791

```
790 Возвращает StaticCastSharedRef<TJsonWriter<CharType, PrintPolicy>>(TJsonStringWriter<PrintPolicy>::Create(Stream, InitialIndent))
```

<a id="sym-1449679"></a>

## FJsonObjectConverter::StandardizeCase

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 26 · function

```
FString FJsonObjectConverter::StandardizeCase(const FString & StringIn)
```

AST · строки 26–31

```
28 Объявляет — FString FixedString = StringIn;
29 Вызывает StandardizeCaseInPlace(FixedString)
30 Возвращает FixedString
```

<a id="sym-1449680"></a>

## FJsonObjectConverter::StandardizeCaseInPlace

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 33 · function

```
void FJsonObjectConverter::StandardizeCaseInPlace(FString & String)
```

AST · строки 33–43

```
35 Если (String.IsEmpty())
37   Завершает вызов без значения
41 Записывает в String[0] значение FChar::ToLower(String[0])
42 Вызывает String.ReplaceInline(TEXT("ID"), TEXT("Id"), ESearchCase::CaseSensitive)
```

<a id="sym-1449681"></a>

## __anon89b695410111::FPropertyToJsonValueWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 52 · prototype

```
TSharedPtr<FJsonValue> __anon89b695410111::FPropertyToJsonValueWithContainer(FProperty * Property,const void * Value,const UObject * Container,TSet<const UObject * > * ExportedObjects,int64 CheckFlags,int64 SkipFlags,const FJsonObjectConverter::CustomExportCallback * ExportCb,FProperty * OuterProperty,EJsonObjectConversionFlags ConversionFlags)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449685)

<a id="sym-1449682"></a>

## __anon89b695410111::UStructToJsonAttributesWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 53 · prototype

```
bool __anon89b695410111::UStructToJsonAttributesWithContainer(const UStruct * StructDefinition,const void * Struct,const UObject * Container,TSet<const UObject * > * ExportedObjects,TSharedRef<FJsonObject> OutJsonObject,int64 CheckFlags,int64 SkipFlags,const FJsonObjectConverter::CustomExportCallback * ExportCb,EJsonObjectConversionFlags ConversionFlags)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449686)

<a id="sym-1449683"></a>

## __anon89b695410111::ShouldExportObjectPropertyByValue

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 55 · function

```
bool __anon89b695410111::ShouldExportObjectPropertyByValue(const FObjectProperty * Property,const UObject * Value,const UObject * Container,const TSet<const UObject * > * ExportedObjects,const FProperty * OuterProperty)
```

AST · строки 55–93

```
58 Если (!Value)
60   Возвращает false
66 Если (Value == Container)
68   Возвращает false
72 Если (ExportedObjects && ExportedObjects->Contains(Value))
75   Возвращает false
79 Если (Property->HasAnyPropertyFlags(CPF_PersistentInstance) || (OuterProperty && OuterProperty->HasAnyPropertyFlags(CPF_PersistentInstance)))
82   Возвращает true
86 Если (Container && Value->IsInOuter(Container))
89   Возвращает true
92 Возвращает false
```

<a id="sym-1449684"></a>

## __anon89b695410111::ConvertScalarFPropertyToJsonValueWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 96 · function

```
TSharedPtr<FJsonValue> __anon89b695410111::ConvertScalarFPropertyToJsonValueWithContainer(FProperty * Property,const void * Value,const UObject * Container,TSet<const UObject * > * ExportedObjects,int64 CheckFlags,int64 SkipFlags,const FJsonObjectConverter::CustomExportCallback * ExportCb,FProperty * OuterProperty,EJsonObjectConversionFlags ConversionFlags)
```

AST с фрагментами · строки 96–387

```
99 Если (ExportCb && ExportCb->IsBound())
101   Объявляет — TSharedPtr<FJsonValue> CustomValue = ExportCb->Execute(Property, Value);
102   Если (CustomValue.IsValid())
104     Возвращает CustomValue
109 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
112   Объявляет — UEnum* EnumDef = EnumProperty->GetEnum();
113   Объявляет — FString StringValue = EnumDef->GetAuthoredNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(Value));
114   Возвращает MakeShared<FJsonValueString>(StringValue)
116 Иначе
116   Если (FNumericProperty *NumericProperty = CastField<FNumericProperty>(Property))
119     Объявляет — UEnum* EnumDef = NumericProperty->GetIntPropertyEnum();
120     Если (EnumDef != NULL)
123       Объявляет — FString StringValue = EnumDef->GetAuthoredNameStringByValue(NumericProperty->GetSignedIntPropertyValue(Value));
124       Возвращает MakeShared<FJsonValueString>(StringValue)
128     Если (NumericProperty->IsFloatingPoint())
130       Возвращает MakeShared<FJsonValueNumber>(NumericProperty->GetFloatingPointPropertyValue(Value))
132     Иначе
132       Если (NumericProperty->IsInteger())
134         Возвращает MakeShared<FJsonValueNumber>(NumericProperty->GetSignedIntPropertyValue(Value))
139   Иначе
139     Если (FBoolProperty *BoolProperty = CastField<FBoolProperty>(Property))
142       Возвращает MakeShared<FJsonValueBoolean>(BoolProperty->GetPropertyValue(Value))
144     Иначе
144       Если (FStrProperty *StringProperty = CastField<FStrProperty>(Property))
146         Возвращает MakeShared<FJsonValueString>(StringProperty->GetPropertyValue(Value))
148       Иначе
148         Если (FTextProperty *TextProperty = CastField<FTextProperty>(Property))
150           Если (EnumHasAnyFlags(ConversionFlags, EJsonObjectConversionFlags::WriteTextAsComplexString))
152             Объявляет — FString TextValueString;
153             Вызывает FTextStringHelper::WriteToBuffer(TextValueString, TextProperty->GetPropertyValue(Value))
155             Возвращает MakeShared<FJsonValueString>(TextValueString)
158           Возвращает MakeShared<FJsonValueString>(TextProperty->GetPropertyValue(Value).ToString())
160         Иначе
160           Если (FArrayProperty *ArrayProperty = CastField<FArrayProperty>(Property))
162             Объявляет — TArray< TSharedPtr<FJsonValue> > Out;
163             Объявляет — FScriptArrayHelper Helper(ArrayProperty, Value);
164             Цикл — for (int32 i=0, n=Helper.Num(); i<n; ++i)
166               Объявляет — TSharedPtr<FJsonValue> Elem = FPropertyToJsonValueWithContainer(ArrayProperty->Inner, Helper.GetRawPtr(i), Container, ExportedObjects, CheckFlags & ( ~CPF_ParmFlags ), SkipFlags, ExportCb, ArrayProperty, ConversionFlags);
167               Если ( Elem.IsValid() )
170                 Вызывает Out.Push(Elem)
173             Возвращает MakeShared<FJsonValueArray>(Out)
175           Иначе
175             Если ( FSetProperty* SetProperty = CastField<FSetProperty>(Property) )
177               Объявляет — TArray< TSharedPtr<FJsonValue> > Out;
178               Объявляет — FScriptSetHelper Helper(SetProperty, Value);
179               Цикл — for (FScriptSetHelper::FIterator It(Helper); It; ++It)
181                 Объявляет — TSharedPtr<FJsonValue> Elem = FPropertyToJsonValueWithContainer(SetProperty->ElementProp, Helper.GetElementPtr(It), Container, ExportedObjects, CheckFlags & (~CPF_ParmFlags), SkipFlags, ExportCb, SetProperty, ConversionFlags);
182                 Если (Elem.IsValid())
185                   Вызывает Out.Push(Elem)
188               Возвращает MakeShared<FJsonValueArray>(Out)
190             Иначе
190               Если ( FMapProperty* MapProperty = CastField<FMapProperty>(Property) )
192                 Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
194                 Объявляет — FScriptMapHelper Helper(MapProperty, Value);
195                 Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
197                   Объявляет — TSharedPtr<FJsonValue> KeyElement = FPropertyToJsonValueWithContainer(MapProperty->KeyProp, Helper.GetKeyPtr(It), Container, ExportedObjects, CheckFlags & (~CPF_ParmFlags), SkipFlags, ExportCb, MapProperty, ConversionFlags);
198                   Объявляет — TSharedPtr<FJsonValue> ValueElement = FPropertyToJsonValueWithContainer(MapProperty->ValueProp, Helper.GetValuePtr(It), Container, ExportedObjects, CheckFlags & (~CPF_ParmFlags), SkipFlags, ExportCb, MapProperty, ConversionFlags);
199                   Если (KeyElement.IsValid() && ValueElement.IsValid())
201                     Объявляет — FString KeyString;
202                     Если (!KeyElement->TryGetString(KeyString))
204                       Вызывает MapProperty->KeyProp->ExportTextItem_Direct(KeyString, Helper.GetKeyPtr(It), nullptr, nullptr, 0)
205                       Если (KeyString.IsEmpty())
207                         Обновляет UE_LOGF(LogJson, Error, "Unable to convert key to string for property %ls.", *MapProperty->GetAuthoredName()) операцией KeyString = с FString::Printf(TEXT("Unparsed Key %d"), It.GetLogicalIndex())
213                     Если (CastField<FEnumProperty>(MapProperty->KeyProp) || CastField<FNameProperty>(MapProperty->KeyProp))
216                       Если (!EnumHasAnyFlags(ConversionFlags, EJsonObjectConversionFlags::SkipStandardizeCase))
218                         Вызывает FJsonObjectConverter::StandardizeCaseInPlace(KeyString)
221                     Вызывает Out->SetField(KeyString, ValueElement)
225                 Возвращает MakeShared<FJsonValueObject>(Out)
227               Иначе
227                 Если (FStructProperty *StructProperty = CastField<FStructProperty>(Property))
230                   Если (StructProperty->Struct != FJsonObjectWrapper::StaticStruct())
232                     Если (const IJsonObjectStructConverter* ConverterInterface = UE::Json::Private::GetStructConverterInterface(StructProperty->Struct))
234                       Объявляет — TSharedPtr<FJsonObject> OutFromConverter = MakeShared<FJsonObject>();
235                       Выбор ветви — switch (ConverterInterface->ConvertToJson(Value, OutFromConverter))
237                         Ветка EJsonObjectConvertResult::UseDefaultConverter
240                           Выходит из ближайшего цикла или switch — break;
242                         Ветка EJsonObjectConvertResult::FailAndAbort
246                           Возвращает TSharedPtr<FJsonValue>()
248                         Ветка EJsonObjectConvertResult::IgnoreAndContinue
251                           Возвращает MakeShared<FJsonValueObject>(MakeShared<FJsonObject>())
253                         Ветка EJsonObjectConvertResult::Converted
255                           Возвращает MakeShared<FJsonValueObject>(OutFromConverter)
257                         Ветка default
259                           Вызывает unimplemented()
260                           Выходит из ближайшего цикла или switch — break;
266                     Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
268                       Объявляет — const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(Value);
269                       Если (!InstancedStruct->IsValid())
271                         Возвращает MakeShared<FJsonValueObject>(MakeShared<FJsonObject>())
273                       Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
274                       Вызывает Out->SetStringField(TEXT("_structType"), InstancedStruct->GetScriptStruct()->GetPathName())
275                       Если (UStructToJsonAttributesWithContainer(InstancedStruct->GetScriptStruct(), InstancedStruct->GetMemory(), Container, ExportedObjects, Out, CheckFlags & (~CPF_ParmFlags), SkipFlags, ExportCb, ConversionFlags))
277                         Возвращает MakeShared<FJsonValueObject>(Out)
279                       Возвращает TSharedPtr<FJsonValue>()
284                     Если (StructProperty->Struct == FInstancedPropertyBag::StaticStruct())
286                       Объявляет — const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(Value);
287                       Если (!Bag->IsValid())
289                         Возвращает MakeShared<FJsonValueObject>(MakeShared<FJsonObject>())
291                       Объявляет — const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct();
292                       Если (!BagStruct)
294                         Возвращает MakeShared<FJsonValueObject>(MakeShared<FJsonObject>())
296                       Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
297                       Если (UStructToJsonAttributesWithContainer(BagStruct, Bag->GetValue().GetMemory(), Container, ExportedObjects, Out, CheckFlags & (~CPF_ParmFlags), SkipFlags, ExportCb, ConversionFlags))
299                         Возвращает MakeShared<FJsonValueObject>(Out)
301                       Возвращает TSharedPtr<FJsonValue>()
305                     Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = StructProperty->Struct->GetCppStructOps();
306                     Если (TheCppStructOps && TheCppStructOps->HasExportTextItem())
308                       Объявляет — FString OutValueStr;
309                       Вызывает TheCppStructOps->ExportTextItem(OutValueStr, Value, nullptr, nullptr, PPF_None, nullptr)
310                       Возвращает MakeShared<FJsonValueString>(OutValueStr)
314                   Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
315                   Если (UStructToJsonAttributesWithContainer(StructProperty->Struct, Value, Container, ExportedObjects, Out, CheckFlags & (~CPF_ParmFlags), SkipFlags, ExportCb, ConversionFlags))
317                     Возвращает MakeShared<FJsonValueObject>(Out)
320                 Иначе
320                   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
323                     Объявляет — UObject* Object = ObjectProperty->GetObjectPropertyValue(Value);
324                     Если (ShouldExportObjectPropertyByValue(ObjectProperty, Object, Container, ExportedObjects, OuterProperty))
326                       Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
327                       Если (!EnumHasAnyFlags(ConversionFlags, EJsonObjectConversionFlags::SuppressClassNameForPersistentObject))
329                         Вызывает Out->SetStringField(ObjectClassNameKey, Object->GetClass()->GetPathName())
333                       Если (ExportedObjects)
335                         Вызывает ExportedObjects->Emplace(Object)
340                       Если (UStructToJsonAttributesWithContainer(Object->GetClass(), Object, Object, ExportedObjects, Out, CheckFlags, SkipFlags, ExportCb, ConversionFlags))
342                         Объявляет — TSharedRef<FJsonValueObject> JsonObject = MakeShared<FJsonValueObject>(Out);
343                         Записывает в JsonObject->Type значение EJson::Object
344                         Возвращает JsonObject
347                     Иначе
349                       Объявляет — FString StringValue;
350                       Вызывает Property->ExportTextItem_Direct(StringValue, Value, nullptr, nullptr, PPF_None)
351                       Возвращает MakeShared<FJsonValueString>(StringValue)
354                   Иначе
354                     Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
356                       Если (const void* InnerValue = OptionalProperty->GetValuePointerForReadIfSet(Value))
358                         Возвращает ConvertScalarFPropertyToJsonValueWithContainer(OptionalProperty->GetValueProperty(), InnerValue, Container, ExportedObjects, CheckFlags, SkipFlags, ExportCb, OptionalProperty, ConversionFlags)
360                       Иначе
362                         Вызывает check(!OptionalProperty->IsSet(Value))
365                         Возвращает MakeShared<FJsonValueNull>()
368                     Иначе
368                       Если (FVerseStringProperty* VerseStringProperty = CastField<FVerseStringProperty>(Property))
370                         Объявляет — const ::Verse::FNativeString* VerseStringValue = VerseStringProperty->GetPropertyValuePtr(Value);
371                         Возвращает MakeShared<FJsonValueString>(FString(*VerseStringValue))
373                       Иначе
373                         Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
375                           Возвращает MakeShared<FJsonValueNumber>(ByteProperty->GetPropertyValue(Value))
377                         Иначе
380                           Объявляет — FString StringValue;
381                           Вызывает Property->ExportTextItem_Direct(StringValue, Value, NULL, NULL, PPF_None)
382                           Возвращает MakeShared<FJsonValueString>(StringValue)
386 Возвращает TSharedPtr<FJsonValue>()
```

<a id="sym-1449685"></a>

## __anon89b695410111::FPropertyToJsonValueWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 389 · function

```
TSharedPtr<FJsonValue> __anon89b695410111::FPropertyToJsonValueWithContainer(FProperty * Property,const void * Value,const UObject * Container,TSet<const UObject * > * ExportedObjects,int64 CheckFlags,int64 SkipFlags,const FJsonObjectConverter::CustomExportCallback * ExportCb,FProperty * OuterProperty,EJsonObjectConversionFlags ConversionFlags)
```

AST · строки 389–402

```
391 Если (Property->ArrayDim == 1)
393   Возвращает ConvertScalarFPropertyToJsonValueWithContainer(Property, Value, Container, ExportedObjects, CheckFlags, SkipFlags, ExportCb, OuterProperty, ConversionFlags)
396 Объявляет — TArray< TSharedPtr<FJsonValue> > Array;
397 Цикл — for (int Index = 0; Index != Property->ArrayDim; ++Index)
399   Вызывает Array.Add(ConvertScalarFPropertyToJsonValueWithContainer(Property, (char*)Value + Index * Property->GetElementSize(), Container, ExportedObjects, CheckFlags, SkipFlags, ExportCb, OuterProperty, ConversionFlags))
401 Возвращает MakeShared<FJsonValueArray>(Array)
```

<a id="sym-1449686"></a>

## __anon89b695410111::UStructToJsonAttributesWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 404 · function

```
bool __anon89b695410111::UStructToJsonAttributesWithContainer(const UStruct * StructDefinition,const void * Struct,const UObject * Container,TSet<const UObject * > * ExportedObjects,TSharedRef<FJsonObject> OutJsonObject,int64 CheckFlags,int64 SkipFlags,const FJsonObjectConverter::CustomExportCallback * ExportCb,EJsonObjectConversionFlags ConversionFlags)
```

AST · строки 404–469

```
406 Если (SkipFlags == 0)
409   Обновляет SkipFlags операцией |= с CPF_Deprecated | CPF_Transient
412 Если (StructDefinition == FJsonObjectWrapper::StaticStruct())
415   Объявляет — const FJsonObjectWrapper* ProxyObject = (const FJsonObjectWrapper*)Struct;
417   Если (ProxyObject->JsonObject.IsValid())
419     Записывает в *OutJsonObject значение *ProxyObject->JsonObject
421   Возвращает true
424 Цикл — for (TFieldIterator<FProperty> It(StructDefinition); It; ++It)
426   Объявляет — FProperty* Property = *It;
429   Если (CheckFlags != 0 && !Property->HasAnyPropertyFlags(CheckFlags))
431     Переходит к следующей итерации — continue;
433   Если (Property->HasAnyPropertyFlags(SkipFlags))
435     Переходит к следующей итерации — continue;
438   Объявляет — const void* Value = Property->ContainerPtrToValuePtr<uint8>(Struct);
441   Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
443     Если (!OptionalProperty->IsSet(Value))
445       Переходит к следующей итерации — continue;
449   Объявляет — FString VariableName = Property->GetAuthoredName();
450   Если (!EnumHasAnyFlags(ConversionFlags, EJsonObjectConversionFlags::SkipStandardizeCase))
452     Вызывает FJsonObjectConverter::StandardizeCaseInPlace(VariableName)
456   Объявляет — TSharedPtr<FJsonValue> JsonValue = FPropertyToJsonValueWithContainer(Property, Value, Container, ExportedObjects, CheckFlags, SkipFlags, ExportCb, nullptr, ConversionFlags);
457   Если (!JsonValue.IsValid())
459     Объявляет — FFieldClass* PropClass = Property->GetClass();
460     Вызывает UE_LOGF(LogJson, Error, "UStructToJsonObject - Unhandled property type '%ls': %ls", *PropClass->GetName(), *Property->GetPathName())
461     Возвращает false
465   Вызывает OutJsonObject->SetField(VariableName, JsonValue)
468 Возвращает true
```

<a id="sym-1449687"></a>

## FJsonObjectConverter::UPropertyToJsonValue

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 472 · function

```
TSharedPtr<FJsonValue> FJsonObjectConverter::UPropertyToJsonValue(FProperty * Property,const void * Value,int64 CheckFlags,int64 SkipFlags,const CustomExportCallback * ExportCb,FProperty * OuterProperty,EJsonObjectConversionFlags ConversionFlags)
```

Возвращает результат FPropertyToJsonValueWithContainer с аргументами Property, Value, nullptr, nullptr, CheckFlags, SkipFlags, ExportCb, OuterProperty, ConversionFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает FPropertyToJsonValueWithContainer(Property, Value, nullptr, nullptr, CheckFlags, SkipFlags, ExportCb, OuterProperty, ConversionFlags)
```

<a id="sym-1449688"></a>

## FJsonObjectConverter::UStructToJsonObject

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 477 · function

```
bool FJsonObjectConverter::UStructToJsonObject(const UStruct * StructDefinition,const void * Struct,TSharedRef<FJsonObject> OutJsonObject,int64 CheckFlags,int64 SkipFlags,const CustomExportCallback * ExportCb,EJsonObjectConversionFlags ConversionFlags)
```

Возвращает результат UStructToJsonAttributes с аргументами StructDefinition, Struct, OutJsonObject, CheckFlags, SkipFlags, ExportCb, ConversionFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает UStructToJsonAttributes(StructDefinition, Struct, OutJsonObject, CheckFlags, SkipFlags, ExportCb, ConversionFlags)
```

<a id="sym-1449689"></a>

## FJsonObjectConverter::UStructToJsonAttributes

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 482 · function

```
bool FJsonObjectConverter::UStructToJsonAttributes(const UStruct * StructDefinition,const void * Struct,TSharedRef<FJsonObject> OutJsonObject,int64 CheckFlags,int64 SkipFlags,const CustomExportCallback * ExportCb,EJsonObjectConversionFlags ConversionFlags)
```

AST · строки 482–492

```
484 Объявляет — const UObject* ContainerObject = nullptr;
485 Если (StructDefinition->IsA<UClass>())
487   Записывает в ContainerObject значение static_cast<const UObject*>(Struct)
490 Объявляет — TSet<const UObject*> ExportedObjects;
491 Возвращает UStructToJsonAttributesWithContainer(StructDefinition, Struct, ContainerObject, &ExportedObjects, OutJsonObject, CheckFlags, SkipFlags, ExportCb, ConversionFlags)
```

<a id="sym-1449690"></a>

## UStructToJsonObjectStringInternal

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 495 · function

```
bool UStructToJsonObjectStringInternal(const TSharedRef<FJsonObject> & JsonObject,FString & OutJsonString,int32 Indent)
```

AST · строки 495–501

```
497 Объявляет — TSharedRef<TJsonWriter<CharType, PrintPolicy> > JsonWriter = TJsonWriterFactory<CharType, PrintPolicy>::Create(&OutJsonString, Indent);
498 Объявляет — bool bSuccess = FJsonSerializer::Serialize(JsonObject, JsonWriter);
499 Вызывает JsonWriter->Close()
500 Возвращает bSuccess
```

<a id="sym-1449691"></a>

## FJsonObjectConverter::UStructToJsonObjectString

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 503 · function

```
bool FJsonObjectConverter::UStructToJsonObjectString(const UStruct * StructDefinition,const void * Struct,FString & OutJsonString,int64 CheckFlags,int64 SkipFlags,int32 Indent,const CustomExportCallback * ExportCb,bool bPrettyPrint)
```

AST · строки 503–528

```
505 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
506 Если (UStructToJsonObject(StructDefinition, Struct, JsonObject, CheckFlags, SkipFlags, ExportCb))
508   Объявляет — bool bSuccess = false;
509   Если (bPrettyPrint)
511     Записывает в bSuccess значение UStructToJsonObjectStringInternal<TCHAR, TPrettyJsonPrintPolicy<TCHAR> >(JsonObject, OutJsonString, Indent)
513   Иначе
515     Записывает в bSuccess значение UStructToJsonObjectStringInternal<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >(JsonObject, OutJsonString, Indent)
517   Если (bSuccess)
519     Возвращает true
521   Иначе
523     Вызывает UE_LOGF(LogJson, Warning, "UStructToJsonObjectString - Unable to write out JSON")
527 Возвращает false
```

<a id="sym-1449692"></a>

## FJsonObjectConverter::GetTextFromObject

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 531 · function

```
bool FJsonObjectConverter::GetTextFromObject(const TSharedRef<FJsonObject> & Obj,FText & TextOut)
```

AST · строки 531–573

```
534 Объявляет — FCultureRef CurrentCulture = FInternationalization::Get().GetCurrentCulture();
535 Объявляет — TArray<FString> CultureList = CurrentCulture->GetPrioritizedParentCultureNames();
538 Объявляет — FString TextString;
539 Перебор — for (const FString& CultureCode : CultureList)
541   Если (Obj->TryGetStringField(CultureCode, TextString))
543     Записывает в TextOut значение FText::FromString(TextString)
544     Возвращает true
549 Перебор — for (const FString& LocaleToMatch : CultureList)
551   Объявляет — int32 SeparatorPos;
553   Если (!LocaleToMatch.FindChar('-', SeparatorPos))
555     Перебор — for (const auto& Pair : Obj->Values)
558       Объявляет — const FStringView KeyView(Pair.Key);
559       Если (KeyView.FindChar('-', SeparatorPos))
561         Если (KeyView.StartsWith(LocaleToMatch))
563           Записывает в TextOut значение FText::FromString(Pair.Value->AsString())
564           Возвращает true
572 Возвращает false
```

<a id="sym-1449693"></a>

## __anon89b695410211::JsonValueToFPropertyWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 578 · prototype

```
bool __anon89b695410211::JsonValueToFPropertyWithContainer(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * OutValue,const UStruct * ContainerStruct,void * Container,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const FJsonObjectConverter::CustomImportCallback * ImportCb)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449696)

<a id="sym-1449694"></a>

## __anon89b695410211::JsonAttributesToUStructWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 579 · prototype

```
bool __anon89b695410211::JsonAttributesToUStructWithContainer(const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & JsonAttributes,const UStruct * StructDefinition,void * OutStruct,const UStruct * ContainerStruct,void * Container,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const FJsonObjectConverter::CustomImportCallback * ImportCb)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449697)

<a id="sym-1449695"></a>

## __anon89b695410211::ConvertScalarJsonValueToFPropertyWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 582 · function

```
bool __anon89b695410211::ConvertScalarJsonValueToFPropertyWithContainer(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * OutValue,const UStruct * ContainerStruct,void * Container,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const FJsonObjectConverter::CustomImportCallback * ImportCb)
```

AST с фрагментами · строки 582–1220

```
584 Если (ImportCb && ImportCb->IsBound())
586   Если (ImportCb->Execute(JsonValue, Property, OutValue))
588     Возвращает true
593 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
595   Если (JsonValue->Type == EJson::String)
598     Объявляет — const UEnum* Enum = EnumProperty->GetEnum();
599     Вызывает check(Enum)
600     Объявляет — FString StrValue = JsonValue->AsString();
601     Объявляет — int64 IntValue = Enum->GetValueByName(FName(*StrValue), EGetByNameFlags::CheckAuthoredName);
602     Если (IntValue == INDEX_NONE)
604       Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import enum %ls from string value %ls for property %ls", *Enum->CppType, *StrValue, *Property->GetAuthoredName())
605       Если (OutFailReason)
607         Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportEnumFromString", "Unable to import enum {0} from string value {1} for property {2}"), FText::FromString(Enum->CppType), FText::FromString(StrValue), FText::FromString(Property->GetAuthoredName()))
609       Возвращает false
611     Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(OutValue, IntValue)
613   Иначе
616     Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(OutValue, (int64)JsonValue->AsNumber())
619 Иначе
619   Если (FNumericProperty *NumericProperty = CastField<FNumericProperty>(Property))
621     Если (NumericProperty->IsEnum() && JsonValue->Type == EJson::String)
624       Объявляет — const UEnum* Enum = NumericProperty->GetIntPropertyEnum();
625       Вызывает check(Enum)
626       Объявляет — FString StrValue = JsonValue->AsString();
627       Объявляет — int64 IntValue = Enum->GetValueByName(FName(*StrValue), EGetByNameFlags::CheckAuthoredName);
628       Если (IntValue == INDEX_NONE)
630         Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import enum %ls from numeric value %ls for property %ls", *Enum->CppType, *StrValue, *Property->GetAuthoredName())
631         Если (OutFailReason)
633           Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportEnumFromNumeric", "Unable to import enum {0} from numeric value {1} for property {2}"), FText::FromString(Enum->CppType), FText::FromString(StrValue), FText::FromString(Property->GetAuthoredName()))
635         Возвращает false
637       Вызывает NumericProperty->SetIntPropertyValue(OutValue, IntValue)
639     Иначе
639       Если (NumericProperty->IsFloatingPoint())
642         Вызывает NumericProperty->SetFloatingPointPropertyValue(OutValue, JsonValue->AsNumber())
644       Иначе
644         Если (NumericProperty->IsInteger())
646           Если (JsonValue->Type == EJson::String)
649             Вызывает NumericProperty->SetIntPropertyValue(OutValue, FCString::Atoi64(*JsonValue->AsString()))
651           Иначе
654             Вызывает NumericProperty->SetIntPropertyValue(OutValue, (int64)JsonValue->AsNumber())
657         Иначе
659           Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import json value into %ls numeric property %ls", *Property->GetClass()->GetName(), *Property->GetAuthoredName())
660           Если (OutFailReason)
662             Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportNumericProperty", "Unable to import json value into {0} numeric property {1}"), FText::FromString(Property->GetClass()->GetName()), FText::FromString(Property->GetAuthoredName()))
664           Возвращает false
667   Иначе
667     Если (FBoolProperty *BoolProperty = CastField<FBoolProperty>(Property))
670       Вызывает BoolProperty->SetPropertyValue(OutValue, JsonValue->AsBool())
672     Иначе
672       Если (FStrProperty *StringProperty = CastField<FStrProperty>(Property))
675         Вызывает StringProperty->SetPropertyValue(OutValue, JsonValue->AsString())
677       Иначе
677         Если (FArrayProperty *ArrayProperty = CastField<FArrayProperty>(Property))
679           Если (JsonValue->Type == EJson::Array)
681             Объявляет — TArray< TSharedPtr<FJsonValue> > ArrayValue = JsonValue->AsArray();
682             Объявляет — int32 ArrLen = ArrayValue.Num();
685             Объявляет — FScriptArrayHelper Helper(ArrayProperty, OutValue);
686             Вызывает Helper.Resize(ArrLen)
689             Цикл — for (int32 i = 0; i < ArrLen; ++i)
691               Объявляет — const TSharedPtr<FJsonValue>& ArrayValueItem = ArrayValue[i];
692               Если (ArrayValueItem.IsValid() && !ArrayValueItem->IsNull())
694                 Если (!JsonValueToFPropertyWithContainer(ArrayValueItem, ArrayProperty->Inner, Helper.GetRawPtr(i), ContainerStruct, Container, CheckFlags & (~CPF_ParmFlags), SkipFlags, bStrictMode, OutFailReason, ImportCb))
696                   Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import Array element %d for property %ls", i, *Property->GetAuthoredName())
697                   Если (OutFailReason)
699                     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportArrayElement", "Unable to import Array element {0} for property {1}\n{2}"), FText::AsNumber(i), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
701                   Возвращает false
706           Иначе
708             Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import non-array JSON value into Array property %ls", *Property->GetAuthoredName())
709             Если (OutFailReason)
711               Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportArray", "Unable to import non-array JSON value into Array property {0}"), FText::FromString(Property->GetAuthoredName()))
713             Возвращает false
716         Иначе
716           Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
718             Если (JsonValue->Type == EJson::Object)
720               Объявляет — TSharedPtr<FJsonObject> ObjectValue = JsonValue->AsObject();
722               Объявляет — FScriptMapHelper Helper(MapProperty, OutValue);
724               Вызывает check(ObjectValue)
726               Объявляет — int32 MapSize = ObjectValue->Values.Num();
727               Вызывает Helper.EmptyValues(MapSize)
729               Операция — ON_SCOPE_EXIT { Helper.Rehash(); }
735               Перебор — for (const auto& Entry : ObjectValue->Values)
737                 Если (Entry.Value.IsValid() && !Entry.Value->IsNull())
739                   Объявляет — int32 NewIndex = Helper.AddDefaultValue_Invalid_NeedsRehash();
741                   Объявляет — TSharedPtr<FJsonValueString> TempKeyValue = MakeShared<FJsonValueString>(FString(Entry.Key));
743                   Если (!JsonValueToFPropertyWithContainer(TempKeyValue, MapProperty->KeyProp, Helper.GetKeyPtr(NewIndex), ContainerStruct, Container, CheckFlags & (~CPF_ParmFlags), SkipFlags, bStrictMode, OutFailReason, ImportCb))
745                     Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import Map element %ls key for property %ls", *Entry.Key, *Property->GetAuthoredName())
746                     Если (OutFailReason)
748                       Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportMapElementKey", "Unable to import Map element {0} key for property {1}\n{2}"), FText::FromString(FString(Entry.Key)), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
750                     Возвращает false
753                   Если (!JsonValueToFPropertyWithContainer(Entry.Value, MapProperty->ValueProp, Helper.GetValuePtr(NewIndex), ContainerStruct, Container, CheckFlags & (~CPF_ParmFlags), SkipFlags, bStrictMode, OutFailReason, ImportCb))
755                     Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import Map element %ls value for property %ls", *Entry.Key, *Property->GetAuthoredName())
756                     Если (OutFailReason)
758                       Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportMapElementValue", "Unable to import Map element {0} value for property {1}\n{2}"), FText::FromString(FString(Entry.Key)), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
760                     Возвращает false
765             Иначе
767               Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import non-object JSON value into Map property %ls", *Property->GetAuthoredName())
768               Если (OutFailReason)
770                 Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportMap", "Unable to import non-object JSON value into Map property {0}"), FText::FromString(Property->GetAuthoredName()))
772               Возвращает false
775           Иначе
775             Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
777               Если (JsonValue->Type == EJson::Array)
779                 Объявляет — TArray< TSharedPtr<FJsonValue> > ArrayValue = JsonValue->AsArray();
780                 Объявляет — int32 ArrLen = ArrayValue.Num();
782                 Объявляет — FScriptSetHelper Helper(SetProperty, OutValue);
783                 Вызывает Helper.EmptyElements(ArrLen)
785                 Операция — ON_SCOPE_EXIT { Helper.Rehash(); }
791                 Цикл — for (int32 i = 0; i < ArrLen; ++i)
793                   Объявляет — const TSharedPtr<FJsonValue>& ArrayValueItem = ArrayValue[i];
794                   Если (ArrayValueItem.IsValid() && !ArrayValueItem->IsNull())
796                     Объявляет — int32 NewIndex = Helper.AddDefaultValue_Invalid_NeedsRehash();
797                     Если (!JsonValueToFPropertyWithContainer(ArrayValueItem, SetProperty->ElementProp, Helper.GetElementPtr(NewIndex), ContainerStruct, Container, CheckFlags & (~CPF_ParmFlags), SkipFlags, bStrictMode, OutFailReason, ImportCb))
799                       Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import Set element %d for property %ls", i, *Property->GetAuthoredName())
800                       Если (OutFailReason)
802                         Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportSetElement", "Unable to import Set element {0} for property {1}\n{2}"), FText::AsNumber(i), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
804                       Возвращает false
809               Иначе
811                 Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import non-array JSON value into Set property %ls", *Property->GetAuthoredName())
812                 Если (OutFailReason)
814                   Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportSet", "Unable to import non-array JSON value into Set property {0}"), FText::FromString(Property->GetAuthoredName()))
816                 Возвращает false
819             Иначе
819               Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
821                 Если (JsonValue->Type == EJson::String)
823                   Объявляет — FString StringValue = JsonValue->AsString();
824                   Объявляет — FText TextValue;
825                   Если (!FTextStringHelper::ReadFromBuffer(*StringValue, TextValue))
827                     Записывает в TextValue значение FText::FromString(StringValue)
831                   Вызывает TextProperty->SetPropertyValue(OutValue, TextValue)
833                 Иначе
833                   Если (JsonValue->Type == EJson::Object)
835                     Объявляет — TSharedPtr<FJsonObject> Obj = JsonValue->AsObject();
836                     Вызывает check(Obj.IsValid())
839                     Объявляет — FText Text;
840                     Если (!FJsonObjectConverter::GetTextFromObject(Obj.ToSharedRef(), Text))
842                       Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object with invalid keys into Text property %ls", *Property->GetAuthoredName())
843                       Если (OutFailReason)
845                         Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportTextFromObject", "Unable to import JSON object with invalid keys into Text property {0}"), FText::FromString(Property->GetAuthoredName()))
847                       Возвращает false
849                     Вызывает TextProperty->SetPropertyValue(OutValue, Text)
851                   Иначе
853                     Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON value that is neither string nor object into Text property %ls", *Property->GetAuthoredName())
854                     Если (OutFailReason)
856                       Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportText", "Unable to import JSON value that is neither string nor object into Text property {0}"), FText::FromString(Property->GetAuthoredName()))
858                     Возвращает false
861               Иначе
861                 Если (FStructProperty *StructProperty = CastField<FStructProperty>(Property))
863                   Если (JsonValue->Type == EJson::Object)
865                     Объявляет — TSharedPtr<FJsonObject> Obj = JsonValue->AsObject();
866                     Вызывает check(Obj.IsValid())
868                     Объявляет — bool bUseDefaultConverter = true;
870                     Если (const IJsonObjectStructConverter* ConverterInterface = UE::Json::Private::GetStructConverterInterface(StructProperty->Struct))
872                       Выбор ветви — switch (ConverterInterface->ConvertFromJson(OutValue, Obj))
874                         Ветка EJsonObjectConvertResult::UseDefaultConverter
876                           Записывает в bUseDefaultConverter значение true
877                           Выходит из ближайшего цикла или switch — break;
879                         Ветка EJsonObjectConvertResult::FailAndAbort
881                           Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to convert JSON object into %ls property %ls while use a IJsonObjectStructConverter", *StructProperty->Struct->GetAuthoredName(), *Property->GetAuthoredName())
882                           Если (OutFailReason)
884                             Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailConvertStructFromObject", "Unable to convert JSON object into {0} property {1}\n{2} while using a IJsonObjectStructConverter"), FText::FromString(StructProperty->Struct->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
886                           Возвращает false
888                         Ветка EJsonObjectConvertResult::IgnoreAndContinue
889                         Ветка EJsonObjectConvertResult::Converted
892                           Записывает в bUseDefaultConverter значение false
893                           Выходит из ближайшего цикла или switch — break;
895                         Ветка default
897                           Вызывает unimplemented()
898                           Выходит из ближайшего цикла или switch — break;
903                     Если (bUseDefaultConverter)
906                       Объявляет — const UScriptStruct* ScriptStruct = nullptr;
910                       Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
912                         Объявляет — FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(OutValue);
913                         Если (!InstancedStruct->IsValid())
915                           Объявляет — FString StructTypePath;
916                           Если (Obj->TryGetStringField(TEXT("_structType"), StructTypePath))
918                             Объявляет — UScriptStruct* FoundStruct = FindObject<UScriptStruct>(nullptr, *StructTypePath);
919                             Если (FoundStruct == nullptr)
921                               Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - _structType '%ls' could not be resolved for %ls property %ls", *StructTypePath, *StructProperty->Struct->GetAuthoredName(), *Property->GetAuthoredName())
923                               Если (OutFailReason)
925                                 Записывает в *OutFailReason значение FText::Format( LOCTEXT("FailImportInstancedStructType", "_structType '{0}' could not be resolved for {1} property {2}"), FText::FromString(StructTypePath), FText::FromString(StructProperty->Struct->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()))
930                               Возвращает false
932                             Вызывает InstancedStruct->InitializeAs(FoundStruct)
935                         Если (InstancedStruct->IsValid())
937                           Записывает в ScriptStruct значение InstancedStruct->GetScriptStruct()
938                           Записывает в OutValue значение InstancedStruct->GetMutableMemory()
940                         Иначе
943                           Возвращает true
947                       Иначе
947                         Если (StructProperty->Struct == FInstancedPropertyBag::StaticStruct())
949                           Объявляет — FInstancedPropertyBag* Bag = static_cast<FInstancedPropertyBag*>(OutValue);
950                           Если (Bag->IsValid())
952                             Объявляет — const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct();
953                             Если (BagStruct)
955                               Записывает в ScriptStruct значение BagStruct
956                               Записывает в OutValue значение Bag->GetMutableValue().GetMemory()
961                         Иначе
963                           Записывает в ScriptStruct значение StructProperty->Struct
966                       Если (!ScriptStruct || !JsonAttributesToUStructWithContainer(Obj->Values, ScriptStruct, OutValue, ContainerStruct, Container, CheckFlags & (~CPF_ParmFlags), SkipFlags, bStrictMode, OutFailReason, ImportCb))
968                         Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object into %ls property %ls", *StructProperty->Struct->GetAuthoredName(), *Property->GetAuthoredName())
969                         Если (OutFailReason)
971                           Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportStructFromObject", "Unable to import JSON object into {0} property {1}\n{2}"), FText::FromString(StructProperty->Struct->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
973                         Возвращает false
977                   Иначе
977                     Если (JsonValue->Type == EJson::String && StructProperty->Struct->GetFName() == NAME_LinearColor)
979                       Объявляет — FLinearColor& ColorOut = *(FLinearColor*)OutValue;
980                       Объявляет — FString ColorString = JsonValue->AsString();
982                       Объявляет — FColor IntermediateColor;
983                       Записывает в IntermediateColor значение FColor::FromHex(ColorString)
985                       Записывает в ColorOut значение IntermediateColor
987                     Иначе
987                       Если (JsonValue->Type == EJson::String && StructProperty->Struct->GetFName() == NAME_Color)
989                         Объявляет — FColor& ColorOut = *(FColor*)OutValue;
990                         Объявляет — FString ColorString = JsonValue->AsString();
992                         Записывает в ColorOut значение FColor::FromHex(ColorString)
994                       Иначе
994                         Если (JsonValue->Type == EJson::String && StructProperty->Struct->GetFName() == NAME_DateTime)
996                           Объявляет — FString DateString = JsonValue->AsString();
997                           Объявляет — FDateTime& DateTimeOut = *(FDateTime*)OutValue;
998                           Если (DateString == TEXT("min"))
1001                             Записывает в DateTimeOut значение FDateTime::MinValue()
1003                           Иначе
1003                             Если (DateString == TEXT("max"))
1006                               Записывает в DateTimeOut значение FDateTime::MaxValue()
1008                             Иначе
1008                               Если (DateString == TEXT("now"))
1011                                 Записывает в DateTimeOut значение FDateTime::UtcNow()
1013                               Иначе
1013                                 Если (FDateTime::ParseIso8601(*DateString, DateTimeOut))
1017                                 Иначе
1017                                   Если (FDateTime::Parse(DateString, DateTimeOut))
1021                                   Иначе
1023                                     Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON string into DateTime property %ls", *Property->GetAuthoredName())
1024                                     Если (OutFailReason)
1026                                       Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportDateTimeFromString", "Unable to import JSON string into DateTime property {0}"), FText::FromString(Property->GetAuthoredName()))
1028                                     Возвращает false
1031                         Иначе
1031                           Если (JsonValue->Type == EJson::String && StructProperty->Struct->GetFName() == NAME_Guid)
1033                             Объявляет — FString GuidString = JsonValue->AsString();
1034                             Объявляет — FGuid& GuidOut = *(FGuid*)OutValue;
1035                             Если (FGuid::Parse(GuidString, GuidOut))
1040                             Иначе
1040                               Если (Property->ImportText_Direct(*GuidString, OutValue, nullptr, PPF_None))
1044                               Иначе
1046                                 Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON string into Guid property %ls", *Property->GetAuthoredName())
1047                                 Если (OutFailReason)
1049                                   Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportGuidFromString", "Unable to import JSON string into Guid property {0}"), FText::FromString(Property->GetAuthoredName()))
1051                                 Возвращает false
1054                           Иначе
1054                             Если (JsonValue->Type == EJson::String && StructProperty->Struct->GetCppStructOps() && StructProperty->Struct->GetCppStructOps()->HasImportTextItem())
1056                               Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = StructProperty->Struct->GetCppStructOps();
1058                               Объявляет — FString ImportTextString = JsonValue->AsString();
1059                               Объявляет — const TCHAR* ImportTextPtr = *ImportTextString;
1060                               Если (!TheCppStructOps->ImportTextItem(ImportTextPtr, OutValue, PPF_None, nullptr, (FOutputDevice*)GWarn))
1063                                 Если (Property->ImportText_Direct(ImportTextPtr, OutValue, nullptr, PPF_None) == nullptr)
1065                                   Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON string into %ls property %ls", *StructProperty->Struct->GetAuthoredName(), *Property->GetAuthoredName())
1066                                   Если (OutFailReason)
1068                                     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportStructFromString", "Unable to import JSON string into {0} property {1}"), FText::FromString(StructProperty->Struct->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()))
1070                                   Возвращает false
1074                             Иначе
1074                               Если (JsonValue->Type == EJson::String)
1076                                 Объявляет — FString ImportTextString = JsonValue->AsString();
1077                                 Объявляет — const TCHAR* ImportTextPtr = *ImportTextString;
1078                                 Если (Property->ImportText_Direct(ImportTextPtr, OutValue, nullptr, PPF_None) == nullptr)
1080                                   Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON string into %ls property %ls", *StructProperty->Struct->GetAuthoredName(), *Property->GetAuthoredName())
1081                                   Если (OutFailReason)
1083                                     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportStructFromString", "Unable to import JSON string into {0} property {1}"), FText::FromString(StructProperty->Struct->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()))
1085                                   Возвращает false
1088                               Иначе
1090                                 Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON value that is neither string nor object into %ls property %ls", *StructProperty->Struct->GetAuthoredName(), *Property->GetAuthoredName())
1091                                 Если (OutFailReason)
1093                                   Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportStruct", "Unable to import JSON value that is neither string nor object into {0} property {1}"), FText::FromString(StructProperty->Struct->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()))
1095                                 Возвращает false
1098                 Иначе
1098                   Если (FObjectProperty *ObjectProperty = CastField<FObjectProperty>(Property))
1100                     Если (JsonValue->Type == EJson::Object)
1102                       Объявляет — UObject* Outer = GetTransientPackage();
1103                       Если (ContainerStruct && ContainerStruct->IsChildOf(UObject::StaticClass()))
1105                         Записывает в Outer значение (UObject*)Container
1108                       Объявляет — TSharedPtr<FJsonObject> Obj = JsonValue->AsObject();
1109                       Объявляет — UClass* PropertyClass = ObjectProperty->PropertyClass;
1111                       Если (!ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference | CPF_PersistentInstance | CPF_ContainsInstancedReference) && !PropertyClass->HasAnyClassFlags(CLASS_DefaultToInstanced))
1113                         Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object into property %ls (property is not instanced)", *Property->GetAuthoredName())
1114                         Если (OutFailReason)
1116                           Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportObjectNotInstanced", "Unable to import JSON object into property {0} (property is not instanced)"), FText::FromString(Property->GetAuthoredName()))
1118                         Возвращает false
1122                       Объявляет — FString ClassString;
1123                       Если (Obj->TryGetStringField(ObjectClassNameKey, ClassString))
1125                         Вызывает Obj->RemoveField(ObjectClassNameKey)
1126                         Если (!ClassString.IsEmpty())
1128                           Объявляет — UClass* FoundClass = FPackageName::IsShortPackageName(ClassString) ? FindFirstObject<UClass>(*ClassString) : LoadClass<UObject>(nullptr, *ClassString);
1129                           Если (FoundClass)
1131                             Если (!FoundClass->IsChildOf(PropertyClass) || FoundClass->HasAnyClassFlags(CLASS_Abstract))
1133                               Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object of type %ls into property %ls of type %ls", *GetNameSafe(FoundClass), *Property->GetAuthoredName(), *GetNameSafe(PropertyClass))
1134                               Если (OutFailReason)
1136                                 Записывает в *OutFailReason значение FText::Format( LOCTEXT("FailImportObjectClass", "Unable to import JSON object of type {0} into property {1} of type {2}"), FText::FromString(GetNameSafe(FoundClass)), FText::FromString(Property->GetAuthoredName()), FText::FromString(GetNameSafe(PropertyClass)))
1142                               Возвращает false
1145                             Записывает в PropertyClass значение FoundClass
1147                           Иначе
1149                             Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object for %ls property %ls. Class %ls was not found.", *PropertyClass->GetAuthoredName(), *Property->GetAuthoredName(), *ClassString)
1150                             Если (OutFailReason)
1152                               Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportObjectClassNotFound", "Unable to import JSON object into {0} property {1}. Class {2} was not found\n{3}"), FText::FromString(PropertyClass->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()), FText::FromString(ClassString), *OutFailReason)
1160                       Если (PropertyClass->HasAnyClassFlags(CLASS_Abstract))
1162                         Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object into %ls property %ls. Class is abstract.", *PropertyClass->GetAuthoredName(), *Property->GetAuthoredName())
1163                         Если (OutFailReason)
1165                           Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportObjectAbstractClass", "Unable to import JSON object into {0} property {1}. Class is abstract\n{2}"), FText::FromString(PropertyClass->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
1167                         Возвращает false
1170                       Объявляет — UObject* createdObj = StaticAllocateObject(PropertyClass, Outer, NAME_None, EObjectFlags::RF_NoFlags, EInternalObjectFlags::None, false);
1171                       Вызывает (*PropertyClass->ClassConstructor)(FObjectInitializer(createdObj, PropertyClass->GetDefaultObject(false), EObjectInitializerOptions::None))
1173                       Вызывает ObjectProperty->SetObjectPropertyValue(OutValue, createdObj)
1175                       Вызывает check(Obj.IsValid())
1176                       Если (!JsonAttributesToUStructWithContainer(Obj->Values, PropertyClass, createdObj, PropertyClass, createdObj, CheckFlags & (~CPF_ParmFlags), SkipFlags, bStrictMode, OutFailReason, ImportCb))
1178                         Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON object into %ls property %ls", *PropertyClass->GetAuthoredName(), *Property->GetAuthoredName())
1179                         Если (OutFailReason)
1181                           Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportObjectFromObject", "Unable to import JSON object into {0} property {1}\n{2}"), FText::FromString(PropertyClass->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()), *OutFailReason)
1183                         Возвращает false
1186                     Иначе
1186                       Если (JsonValue->Type == EJson::String)
1189                         Если (Property->ImportText_Direct(*JsonValue->AsString(), OutValue, nullptr, 0) == nullptr)
1191                           Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON string into %ls property %ls", *ObjectProperty->PropertyClass->GetAuthoredName(), *Property->GetAuthoredName())
1192                           Если (OutFailReason)
1194                             Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportObjectFromString", "Unable to import JSON string into {0} property {1}"), FText::FromString(*ObjectProperty->PropertyClass->GetAuthoredName()), FText::FromString(Property->GetAuthoredName()))
1196                           Возвращает false
1200                   Иначе
1200                     Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
1202                       Объявляет — void* OutValueInner = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(OutValue);
1203                       Возвращает ConvertScalarJsonValueToFPropertyWithContainer(JsonValue, OptionalProperty->GetValueProperty(), OutValueInner, ContainerStruct, Container, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
1205                     Иначе
1208                       Если (Property->ImportText_Direct(*JsonValue->AsString(), OutValue, nullptr, 0) == nullptr)
1210                         Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Unable to import JSON string into property %ls", *Property->GetAuthoredName())
1211                         Если (OutFailReason)
1213                           Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportFromString", "Unable to import JSON string into property {0}"), FText::FromString(Property->GetAuthoredName()))
1215                         Возвращает false
1219 Возвращает true
```

<a id="sym-1449696"></a>

## __anon89b695410211::JsonValueToFPropertyWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1223 · function

```
bool __anon89b695410211::JsonValueToFPropertyWithContainer(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * OutValue,const UStruct * ContainerStruct,void * Container,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const FJsonObjectConverter::CustomImportCallback * ImportCb)
```

AST · строки 1223–1303

```
1225 Если (!JsonValue.IsValid())
1227   Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Invalid JSON value")
1228   Если (OutFailReason)
1230     Записывает в *OutFailReason значение LOCTEXT("InvalidJsonValue", "Invalid JSON value")
1232   Возвращает false
1235 Объявляет — const bool bArrayOrSetProperty = Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>();
1236 Объявляет — const bool bJsonArray = JsonValue->Type == EJson::Array;
1238 Если (!bJsonArray)
1240   Если (bArrayOrSetProperty)
1242     Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Expecting JSON array")
1243     Если (OutFailReason)
1245       Записывает в *OutFailReason значение LOCTEXT("ExpectingJsonArray", "Expecting JSON array")
1247     Возвращает false
1250   Если (Property->ArrayDim != 1)
1252     Если (bStrictMode)
1254       Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - Property %ls is not an array but has %d elements", *Property->GetAuthoredName(), Property->ArrayDim)
1255       Если (OutFailReason)
1257         Записывает в *OutFailReason значение FText::Format(LOCTEXT("InvalidDimensionOfNonArrayProperty", "Property {0} is not an array but has {1} elements"), FText::FromString(Property->GetAuthoredName()), FText::AsNumber(Property->ArrayDim))
1259       Возвращает false
1262     Вызывает UE_LOGF(LogJson, Warning, "Ignoring excess properties when deserializing %ls", *Property->GetAuthoredName())
1265   Возвращает ConvertScalarJsonValueToFPropertyWithContainer(JsonValue, Property, OutValue, ContainerStruct, Container, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
1269 Если (bArrayOrSetProperty && Property->ArrayDim == 1)
1272   Возвращает ConvertScalarJsonValueToFPropertyWithContainer(JsonValue, Property, OutValue, ContainerStruct, Container, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
1276 Объявляет — const auto& ArrayValue = JsonValue->AsArray();
1278 Если (bStrictMode && (Property->ArrayDim != ArrayValue.Num()))
1280   Вызывает UE_LOGF(LogJson, Error, "JsonValueToUProperty - JSON array size is incorrect (has %d elements, but needs %d)", ArrayValue.Num(), Property->ArrayDim)
1281   Если (OutFailReason)
1283     Записывает в *OutFailReason значение FText::Format(LOCTEXT("IncorrectArraySize", "JSON array size is incorrect (has {0} elements, but needs {1})"), FText::AsNumber(ArrayValue.Num()), FText::AsNumber(Property->ArrayDim))
1285   Возвращает false
1288 Если (Property->ArrayDim < ArrayValue.Num())
1290   Вызывает UE_LOGF(LogJson, Warning, "Ignoring excess properties when deserializing %ls", *Property->GetAuthoredName())
1294 Объявляет — const int32 ItemsToRead = FMath::Clamp(ArrayValue.Num(), 0, Property->ArrayDim);
1295 Цикл — for (int Index = 0; Index != ItemsToRead; ++Index)
1297   Если (!ConvertScalarJsonValueToFPropertyWithContainer(ArrayValue[Index], Property, static_cast<char*>(OutValue) + Index * Property->GetElementSize(), ContainerStruct, Container, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb))
1299     Возвращает false
1302 Возвращает true
```

<a id="sym-1449697"></a>

## __anon89b695410211::JsonAttributesToUStructWithContainer

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1305 · function

```
bool __anon89b695410211::JsonAttributesToUStructWithContainer(const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & JsonAttributes,const UStruct * StructDefinition,void * OutStruct,const UStruct * ContainerStruct,void * Container,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const FJsonObjectConverter::CustomImportCallback * ImportCb)
```

AST · строки 1305–1381

```
1307 Если (StructDefinition == FJsonObjectWrapper::StaticStruct())
1310   Объявляет — FJsonObjectWrapper* ProxyObject = (FJsonObjectWrapper*)OutStruct;
1311   Записывает в ProxyObject->JsonObject значение MakeShared<FJsonObject>()
1312   Записывает в ProxyObject->JsonObject->Values значение JsonAttributes
1313   Возвращает true
1316 Объявляет — int32 NumUnclaimedProperties = JsonAttributes.Num();
1317 Если (NumUnclaimedProperties <= 0)
1319   Возвращает true
1323 Цикл — for (TFieldIterator<FProperty> PropIt(StructDefinition); PropIt; ++PropIt)
1325   Объявляет — FProperty* Property = *PropIt;
1328   Если (CheckFlags != 0 && !Property->HasAnyPropertyFlags(CheckFlags))
1330     Переходит к следующей итерации — continue;
1332   Если (Property->HasAnyPropertyFlags(SkipFlags))
1334     Переходит к следующей итерации — continue;
1338   Объявляет — FJsonObject::FStringType PropertyName(StructDefinition->GetAuthoredNameForField(Property));
1339   Объявляет — const TSharedPtr<FJsonValue>* JsonValue = JsonAttributes.Find(PropertyName);
1341   Если (!JsonValue)
1343     Если (bStrictMode)
1345       Вызывает UE_LOGF(LogJson, Error, "JsonObjectToUStruct - Missing JSON value named %ls", *PropertyName)
1346       Если (OutFailReason)
1348         Записывает в *OutFailReason значение FText::Format(LOCTEXT("MissingJsonField", "Missing JSON value named {0}"), FText::FromString(*PropertyName))
1350       Возвращает false
1354     Переходит к следующей итерации — continue;
1357   Если (JsonValue->IsValid() && !(*JsonValue)->IsNull())
1359     Объявляет — void* Value = Property->ContainerPtrToValuePtr<uint8>(OutStruct);
1360     Если (!JsonValueToFPropertyWithContainer(*JsonValue, Property, Value, ContainerStruct, Container, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb))
1362       Вызывает UE_LOGF(LogJson, Error, "JsonObjectToUStruct - Unable to import JSON value into property %ls", *PropertyName)
1363       Если (OutFailReason)
1365         Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailImportValueToProperty", "Unable to import JSON value into property {0}\n{1}"), FText::FromString(*PropertyName), *OutFailReason)
1367       Возвращает false
1371   Если (--NumUnclaimedProperties <= 0)
1376     Выходит из ближайшего цикла или switch — break;
1380 Возвращает true
```

<a id="sym-1449698"></a>

## FJsonObjectConverter::JsonValueToUProperty

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1384 · function

```
bool FJsonObjectConverter::JsonValueToUProperty(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * OutValue,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const CustomImportCallback * ImportCb)
```

Возвращает результат JsonValueToFPropertyWithContainer с аргументами JsonValue, Property, OutValue, nullptr, nullptr, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1384–1387

```
1386 Возвращает JsonValueToFPropertyWithContainer(JsonValue, Property, OutValue, nullptr, nullptr, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
```

<a id="sym-1449699"></a>

## FJsonObjectConverter::JsonObjectToUStruct

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1389 · function

```
bool FJsonObjectConverter::JsonObjectToUStruct(const TSharedRef<FJsonObject> & JsonObject,const UStruct * StructDefinition,void * OutStruct,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const CustomImportCallback * ImportCb)
```

Возвращает результат JsonAttributesToUStruct с аргументами JsonObject->Values, StructDefinition, OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1389–1392

```
1391 Возвращает JsonAttributesToUStruct(JsonObject->Values, StructDefinition, OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
```

<a id="sym-1449700"></a>

## FJsonObjectConverter::JsonAttributesToUStruct

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1394 · function

```
bool FJsonObjectConverter::JsonAttributesToUStruct(const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & JsonAttributes,const UStruct * StructDefinition,void * OutStruct,int64 CheckFlags,int64 SkipFlags,const bool bStrictMode,FText * OutFailReason,const CustomImportCallback * ImportCb)
```

Возвращает результат JsonAttributesToUStructWithContainer с аргументами JsonAttributes, StructDefinition, OutStruct, StructDefinition, OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1394–1397

```
1396 Возвращает JsonAttributesToUStructWithContainer(JsonAttributes, StructDefinition, OutStruct, StructDefinition, OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
```

<a id="sym-1449701"></a>

## FJsonObjectConverter::GetTextFromField

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1400 · function

```
bool FJsonObjectConverter::GetTextFromField(const FString & FieldName,const TSharedPtr<FJsonValue> & FieldValue,FText & TextOut)
```

AST · строки 1400–1459

```
1402 Если (FieldValue.IsValid())
1404   Выбор ветви — switch (FieldValue->Type)
1406     Ветка EJson::Number
1409       Записывает в TextOut значение FText::AsNumber(FieldValue->AsNumber())
1410       Возвращает true
1412     Ветка EJson::String
1414       Если (FieldName.StartsWith(TEXT("date-")))
1416         Объявляет — FDateTime Dte;
1417         Если (FDateTime::ParseIso8601(*FieldValue->AsString(), Dte))
1419           Записывает в TextOut значение FText::AsDate(Dte)
1420           Возвращает true
1423       Иначе
1423         Если (FieldName.StartsWith(TEXT("datetime-")))
1425           Объявляет — FDateTime Dte;
1426           Если (FDateTime::ParseIso8601(*FieldValue->AsString(), Dte))
1428             Записывает в TextOut значение FText::AsDateTime(Dte)
1429             Возвращает true
1432         Иначе
1435           Записывает в TextOut значение FText::FromString(FieldValue->AsString())
1436           Возвращает true
1438       Выходит из ближайшего цикла или switch — break;
1440     Ветка EJson::Object
1443       Если (FJsonObjectConverter::GetTextFromObject(FieldValue->AsObject().ToSharedRef(), TextOut))
1445         Возвращает true
1448       Вызывает UE_LOGF(LogJson, Error, "Unable to apply JSON parameter %ls (could not parse object)", *FieldName)
1449       Выходит из ближайшего цикла или switch — break;
1451     Ветка default
1453       Вызывает UE_LOGF(LogJson, Error, "Unable to apply JSON parameter %ls (bad type)", *FieldName)
1454       Выходит из ближайшего цикла или switch — break;
1458 Возвращает false
```

<a id="sym-1449702"></a>

## FJsonObjectConverter::ParseTextArgumentsFromJson

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1461 · function

```
FFormatNamedArguments FJsonObjectConverter::ParseTextArgumentsFromJson(const TSharedPtr<const FJsonObject> & JsonObject)
```

AST · строки 1461–1477

```
1463 Объявляет — FFormatNamedArguments NamedArgs;
1464 Если (JsonObject.IsValid())
1466   Перебор — for (const auto& It : JsonObject->Values)
1468     Объявляет — FText TextValue;
1469     Объявляет — FString KeyStr(It.Key);
1470     Если (GetTextFromField(KeyStr, It.Value, TextValue))
1472       Вызывает NamedArgs.Emplace(MoveTemp(KeyStr), TextValue)
1476 Возвращает NamedArgs
```

<a id="sym-1449703"></a>

## __anon89b695410302

Source/Runtime/JsonUtilities/Private/JsonObjectConverter.cpp, строка 1482 · function

```
TSharedPtr<FJsonValue> __anon89b695410302(FProperty* Prop, const void* Data)
```

Лямбда AST · строки 1482–1492

```
1481 Захват лямбды — []
1483 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Prop))
1485   Вызывает checkSlow(StructProperty->Struct)
1486   Если (StructProperty->Struct->GetFName() == NAME_DateTime)
1488     Возвращает MakeShared<FJsonValueString>(static_cast<const FDateTime*>(Data)->ToIso8601())
1491 Возвращает {}
```

<a id="sym-1449704"></a>

## FJsonObjectStructInterfaceRegistry::RegisterStructConverter

Source/Runtime/JsonUtilities/Private/JsonObjectStructInterface.cpp, строка 14 · function

```
void FJsonObjectStructInterfaceRegistry::RegisterStructConverter(const UScriptStruct * ScriptStruct,const IJsonObjectStructConverter * ConverterInterface)
```

AST · строки 14–18

```
16 Объявляет — UE::TUniqueLock Lock(JsonObjectStructInterface::GStructConvertersMapCriticalSection);
17 Вызывает JsonObjectStructInterface::GStructConvertersMap.Add(ScriptStruct, ConverterInterface)
```

<a id="sym-1449705"></a>

## FJsonObjectStructInterfaceRegistry::UnregisterStructConverter

Source/Runtime/JsonUtilities/Private/JsonObjectStructInterface.cpp, строка 20 · function

```
void FJsonObjectStructInterfaceRegistry::UnregisterStructConverter(const UScriptStruct * ScriptStruct)
```

AST · строки 20–24

```
22 Объявляет — UE::TUniqueLock Lock(JsonObjectStructInterface::GStructConvertersMapCriticalSection);
23 Вызывает JsonObjectStructInterface::GStructConvertersMap.Remove(ScriptStruct)
```

<a id="sym-1449706"></a>

## FJsonObjectStructInterfaceRegistry::HasStructConverterRegistered

Source/Runtime/JsonUtilities/Private/JsonObjectStructInterface.cpp, строка 26 · function

```
bool FJsonObjectStructInterfaceRegistry::HasStructConverterRegistered(const UScriptStruct * ScriptStruct)
```

AST · строки 26–29

```
28 Возвращает UE::Json::Private::GetStructConverterInterface(ScriptStruct) != nullptr
```

<a id="sym-1449707"></a>

## UE::Json::Private::GetStructConverterInterface

Source/Runtime/JsonUtilities/Private/JsonObjectStructInterface.cpp, строка 33 · function

```
const IJsonObjectStructConverter * UE::Json::Private::GetStructConverterInterface(const UScriptStruct * ScriptStruct)
```

AST · строки 33–37

```
35 Объявляет — UE::TUniqueLock Lock(JsonObjectStructInterface::GStructConvertersMapCriticalSection);
36 Возвращает JsonObjectStructInterface::GStructConvertersMap.FindRef(ScriptStruct)
```

<a id="sym-1449708"></a>

## FJsonObjectWrapper::FJsonObjectWrapper

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 10 · function

```
FJsonObjectWrapper::FJsonObjectWrapper()
```

AST · строки 10–13

```
12 Записывает в JsonObject значение MakeShared<FJsonObject>()
```

<a id="sym-1449709"></a>

## FJsonObjectWrapper::ImportTextItem

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 15 · function

```
bool FJsonObjectWrapper::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 15–59

```
18 Объявляет — FString Json;
19 Если (*Buffer == TCHAR('"'))
21   Объявляет — int32 NumCharsRead = 0;
22   Если (!FParse::QuotedString(Buffer, Json, &NumCharsRead))
24     Если (ErrorText)
26       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FJsonObjectWrapper::ImportTextItem: Bad quoted string: %s\n"), Buffer)
29     Возвращает false
31   Обновляет Buffer операцией += с NumCharsRead
33 Иначе
36   Записывает в Json значение Buffer
37   Обновляет Buffer операцией += с Json.Len()
41 Если (Json.IsEmpty())
43   Вызывает JsonString.Empty()
44   Записывает в JsonObject значение MakeShared<FJsonObject>()
45   Возвращает true
49 Если (!JsonObjectFromString(Json))
51   Если (ErrorText)
53     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FJsonObjectWrapper::ImportTextItem - Unable to parse json: %s\n"), *Json)
55   Возвращает false
57 Записывает в JsonString значение Json
58 Возвращает true
```

<a id="sym-1449710"></a>

## FJsonObjectWrapper::ExportTextItem

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 61 · function

```
bool FJsonObjectWrapper::ExportTextItem(FString & ValueStr,FJsonObjectWrapper const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 61–72

```
64 Если (!JsonObject.IsValid())
66   Вызывает ValueStr.Empty()
67   Возвращает true
71 Возвращает JsonObjectToString(ValueStr)
```

<a id="sym-1449711"></a>

## FJsonObjectWrapper::PostSerialize

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 74 · function

```
void FJsonObjectWrapper::PostSerialize(const FArchive & Ar)
```

AST · строки 74–85

```
76 Если (!JsonString.IsEmpty())
79   Если (!JsonObjectFromString(JsonString))
82     Вызывает JsonString.Empty()
```

<a id="sym-1449712"></a>

## FJsonObjectWrapper::operator bool

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 87 · function

```
FJsonObjectWrapper::operator bool() const
```

Границы Ctags · строки 87–90

```
89 Возвращает JsonObject.IsValid() && !JsonObject->Values.IsEmpty()
```

<a id="sym-1449713"></a>

## FJsonObjectWrapper::JsonObjectToString

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 92 · function

```
bool FJsonObjectWrapper::JsonObjectToString(FString & Str) const
```

AST · строки 92–96

```
94 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Str, 0);
95 Возвращает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter, true)
```

<a id="sym-1449714"></a>

## FJsonObjectWrapper::JsonObjectFromString

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 98 · function

```
bool FJsonObjectWrapper::JsonObjectFromString(const FString & Str)
```

AST · строки 98–102

```
100 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Str);
101 Возвращает FJsonSerializer::Deserialize(JsonReader, JsonObject)
```

<a id="sym-1449715"></a>

## FJsonObjectWrapper::GetAllocatedSize

Source/Runtime/JsonUtilities/Private/JsonObjectWrapper.cpp, строка 104 · function

```
SIZE_T FJsonObjectWrapper::GetAllocatedSize() const
```

AST · строки 104–114

```
106 Объявляет — SIZE_T SizeBytes = 0;
108 Обновляет SizeBytes операцией += с JsonString.GetAllocatedSize()
111 Обновляет SizeBytes операцией += с JsonObject.IsValid() ? JsonObject->GetMemoryFootprint() : 0
113 Возвращает SizeBytes
```

<a id="sym-1449716"></a>

## FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 5 · function

```
FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1449717"></a>

## FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 9 · function

```
FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata(const FJsonSchemaEditorMetadata & Other)
```

AST · строки 9–12

```
11 Записывает в *this значение Other
```

<a id="sym-1449718"></a>

## FJsonSchemaEditorMetadata::operator =

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 14 · function

```
FJsonSchemaEditorMetadata & FJsonSchemaEditorMetadata::operator =(const FJsonSchemaEditorMetadata & Other)
```

Границы Ctags · строки 14–26

```
16 Если (this != &Other)
18   Записывает в RootStructMetadata значение Other.RootStructMetadata
20   Записывает в PropertyMemberPathToPropertyMetadataMap значение Other.PropertyMemberPathToPropertyMetadataMap
22   Записывает в CurrentPropertyMemberPath значение Other.CurrentPropertyMemberPath
25 Возвращает *this
```

<a id="sym-1449719"></a>

## FJsonSchemaEditorMetadata::SetPropertyMetadataForCurrentPropertyMemberPath

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 28 · function

```
void FJsonSchemaEditorMetadata::SetPropertyMetadataForCurrentPropertyMemberPath(const TSharedRef<FJsonObject> & PropertyMetadata)
```

AST · строки 28–31

```
30 Вызывает PropertyMemberPathToPropertyMetadataMap.Add(*CurrentPropertyMemberPath, PropertyMetadata.ToSharedPtr())
```

<a id="sym-1449720"></a>

## FJsonSchemaEditorMetadata::GetPropertyMetadataForCurrentPropertyMemberPath

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 33 · function

```
TSharedPtr<FJsonObject> FJsonSchemaEditorMetadata::GetPropertyMetadataForCurrentPropertyMemberPath()
```

AST · строки 33–43

```
35 Если (TSharedPtr<FJsonObject>* Found = PropertyMemberPathToPropertyMetadataMap.Find(*CurrentPropertyMemberPath))
37   Возвращает *Found
39 Иначе
41   Возвращает nullptr
```

<a id="sym-1449721"></a>

## FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 45 · function

```
const FJsonSchemaEditorMetadata::FJsonSchemaPropertyMemberPathToPropertyMetadataMap & FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap() const
```

Границы Ctags · строки 45–48

```
47 Возвращает PropertyMemberPathToPropertyMetadataMap
```

<a id="sym-1449722"></a>

## FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaEditorMetadata.cpp, строка 50 · function

```
FJsonSchemaEditorMetadata::FJsonSchemaPropertyMemberPathToPropertyMetadataMap & FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap()
```

Границы Ctags · строки 50–53

```
52 Возвращает PropertyMemberPathToPropertyMetadataMap
```

<a id="sym-1449723"></a>

## __anonbf8393640111::JsonObjectToJsonObjectString

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 36 · function

```
FString __anonbf8393640111::JsonObjectToJsonObjectString(const TSharedRef<FJsonObject> & JsonObject,const int32 Indent)
```

AST · строки 36–45

```
38 Объявляет — FString OutString;
40 Объявляет — TSharedRef<TJsonWriter<CharType, PrintPolicy>> JsonWriter = TJsonWriterFactory<CharType, PrintPolicy>::Create(&OutString, Indent);
41 Объявляет — const bool bSuccess = FJsonSerializer::Serialize(JsonObject, JsonWriter);
42 Вызывает JsonWriter->Close()
44 Возвращает (bSuccess ? OutString : TEXT(""))
```

<a id="sym-1449724"></a>

## FJsonSchemaGeneratorVisitor::FJsonSchemaGeneratorVisitor

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 56 · function

```
FJsonSchemaGeneratorVisitor::FJsonSchemaGeneratorVisitor(FJsonSchemaEditorMetadata & InEditorMetadata)
```

AST · строки 56–59

```
56 Инициализирует — : EditorMetadata(InEditorMetadata)
58 Пустое тело функции.
```

<a id="sym-1449725"></a>

## FJsonSchemaGeneratorVisitor::VisitRoot

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 61 · function

```
TSharedPtr<FJsonObject> FJsonSchemaGeneratorVisitor::VisitRoot(const FVisitorTarget & VisitorTarget,const FJsonSchemaMemberPath & MemberPath,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory)
```

AST · строки 61–98

```
65 Объявляет — const EVisitorStackElementFlags Flags = (VisitorTarget.IsType<FValidConstUStruct>() ? EVisitorStackElementFlags::IsRootStruct : EVisitorStackElementFlags::None);
68 Вызывает VisitorStack.Empty()
70 Объявляет — const FVisitorStackElement RootStackElement(VisitorTarget, Flags, MemberPath, PropertyFilter, MakeShared<FJsonObject>(), InstanceMemory);
71 Вызывает VisitorStack.Add(RootStackElement)
73 Цикл с условием — while (!VisitorStack.IsEmpty())
75   Объявляет — const FVisitorStackElement StackElement = VisitorStack.Pop();
77   Если (StackElement.VisitorTarget.IsType<FValidConstUStruct>())
79     Если (!VisitUStruct(StackElement.VisitorTarget.Get<FValidConstUStruct>(), StackElement.OutputSchema.ToSharedRef(), StackElement.MemberPath, StackElement.PropertyFilter, StackElement.Flags, StackElement.InstanceMemory))
83       Возвращает nullptr
86   Иначе
86     Если (StackElement.VisitorTarget.IsType<FValidConstFProperty>())
88       Если (!VisitFProperty(StackElement.VisitorTarget.Get<FValidConstFProperty>(), StackElement.OutputSchema.ToSharedRef(), StackElement.MemberPath, StackElement.PropertyFilter, StackElement.Flags, StackElement.InstanceMemory))
92         Возвращает nullptr
97 Возвращает RootStackElement.OutputSchema
```

<a id="sym-1449726"></a>

## FJsonSchemaGeneratorVisitor::DispatchPropertyType

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 103 · function

```
bool FJsonSchemaGeneratorVisitor::DispatchPropertyType(const FProperty & Property,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const void * InstanceMemory)
```

AST · строки 103–167

```
106 Объявляет — bool ValidProperty = false;
107 Если (PropertyFilter.CustomCb && PropertyFilter.CustomCb->IsBound())
109   Записывает в ValidProperty значение PropertyFilter.CustomCb->Execute(&Property, "", OutputSchema)
112 Если (ValidProperty)
116 Иначе
116   Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(&Property))
118     Записывает в ValidProperty значение BuildJsonForOptionalProperty(*OptionalProperty, PropertyFilter, OutputSchema, InstanceMemory)
120   Иначе
120     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
122       Записывает в ValidProperty значение BuildJsonForStructProperty(*StructProperty, PropertyFilter, OutputSchema, InstanceMemory)
124     Иначе
124       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(&Property))
127         Записывает в ValidProperty значение BuildJsonForObjectProperty(*ObjectProperty, OutputSchema)
129       Иначе
129         Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(&Property))
132           Записывает в ValidProperty значение BuildJsonForObjectProperty(*SoftObjectProperty, OutputSchema)
134         Иначе
134           Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(&Property))
136             Записывает в ValidProperty значение BuildJsonForArrayProperty(*ArrayProperty, PropertyFilter, OutputSchema, InstanceMemory)
138           Иначе
138             Если (const FSetProperty* SetProperty = CastField<FSetProperty>(&Property))
140               Записывает в ValidProperty значение BuildJsonForSetProperty(*SetProperty, PropertyFilter, OutputSchema, InstanceMemory)
142             Иначе
142               Если (const FMapProperty* MapProperty = CastField<FMapProperty>(&Property))
144                 Записывает в ValidProperty значение BuildJsonForMapProperty(*MapProperty, PropertyFilter, OutputSchema, InstanceMemory)
146               Иначе
146                 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(&Property))
148                   Записывает в ValidProperty значение BuildJsonForEnumDefinition(EnumProperty->GetEnum(), OutputSchema)
150                 Иначе
150                   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(&Property))
152                     Записывает в ValidProperty значение BuildJsonForNumericProperty(*NumericProperty, OutputSchema)
154                   Иначе
154                     Если (CastField<FBoolProperty>(&Property))
156                       Записывает в ValidProperty значение BuildJsonForBoolProperty(OutputSchema)
158                     Иначе
158                       Если (CastField<FStrProperty>(&Property) || CastField<FTextProperty>(&Property) || CastField<FNameProperty>(&Property) || CastField<FUtf8StrProperty>(&Property))
163                         Записывает в ValidProperty значение BuildJsonForStringProperty(OutputSchema)
166 Возвращает ValidProperty
```

<a id="sym-1449727"></a>

## FJsonSchemaGeneratorVisitor::VisitFProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 169 · function

```
bool FJsonSchemaGeneratorVisitor::VisitFProperty(const FValidConstFProperty Property,const TSharedRef<FJsonObject> & OutputSchema,const FJsonSchemaMemberPath & MemberPath,const FJsonSchemaPropertyFilter & PropertyFilter,const EVisitorStackElementFlags Flags,const void * InstanceMemory)
```

AST · строки 169–216

```
173 Записывает в EditorMetadata.CurrentPropertyMemberPath значение MemberPath
178 Объявляет — const bool ValidProperty = Property->ArrayDim > 1 ? BuildJsonForStaticArrayProperty(*Property, PropertyFilter, OutputSchema, Flags, InstanceMemory) : DispatchPropertyType(*Property, PropertyFilter, OutputSchema, InstanceMemory);
182 Если (!ValidProperty)
186   Объявляет — const FString Message = FString::Printf(TEXT("Property \"%s\" type %s unhandled during Json schema generation."), *Property->GetName(), *Property->GetCPPType());
188   Если ((static_cast<uint8>(Flags) & static_cast<uint8>(EVisitorStackElementFlags::RequireAllProperties)) == 0)
190     Вызывает UE_LOGF(LogJson, Warning, "%ls", *Message)
191     Возвращает true
193   Иначе
195     Вызывает UE_LOGF(LogJson, Error, "%ls", *Message)
196     Возвращает false
201 Если (const TSharedPtr<FJsonObject> PropertyMetadataJson = EditorMetadata.GetPropertyMetadataForCurrentPropertyMemberPath())
203   Перебор — for (const TTuple<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Tuple : PropertyMetadataJson->Values)
205     Объявляет — const FString JsonMemberName = PropertyFilter.PropertyAuthoredNameToJsonKey(FString(Tuple.Key));
206     Вызывает OutputSchema->SetField(*JsonMemberName, Tuple.Value)
210 Если (static_cast<uint8>(Flags) & static_cast<uint8>(EVisitorStackElementFlags::SkipDescription))
212   Вызывает OutputSchema->RemoveField(TEXT("description"))
215 Возвращает true
```

<a id="sym-1449728"></a>

## FJsonSchemaGeneratorVisitor::VisitUStruct

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 218 · function

```
bool FJsonSchemaGeneratorVisitor::VisitUStruct(const FValidConstUStruct Struct,const TSharedRef<FJsonObject> & OutputSchema,const FJsonSchemaMemberPath & MemberPath,const FJsonSchemaPropertyFilter & PropertyFilter,const EVisitorStackElementFlags Flags,const void * InstanceMemory)
```

AST · строки 218–391

```
222 Записывает в EditorMetadata.CurrentPropertyMemberPath значение MemberPath
224 Объявляет — const bool bUseJsonRpcFormat = Struct->IsA(UFunction::StaticClass());
227 Если (!bUseJsonRpcFormat)
229   Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("object"))
230   Вызывает OutputSchema->SetStringField(TEXT("title"), Struct->GetName())
234 Если (Struct == FJsonObjectWrapper::StaticStruct())
236   Возвращает true
240 Если (EnumHasAnyFlags(Flags, EVisitorStackElementFlags::IsRootStruct) && EditorMetadata.RootStructMetadata)
242   Перебор — for (const TTuple<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Tuple : EditorMetadata.RootStructMetadata->Values)
244     Объявляет — const FString JsonMemberName = PropertyFilter.PropertyAuthoredNameToJsonKey(FString(Tuple.Key));
245     Вызывает OutputSchema->SetField(JsonMemberName, Tuple.Value)
251 Объявляет — auto MaybeIncludeProperty = [this, PropertyFilter, Flags, bUseJsonRpcFormat, InstanceMemory](const FProperty* Property, const TSharedRef<FJsonObject>& PropertiesSchema, TArray<TSharedPtr<FJsonValue>>& RequiredPropertiesArray) -> bool { const FString PropertyName = Property->GetAuthoredName(); UE_JSON_SCHEMA_SCOPED_MEMBER_PATH_PUSH(EditorMetadata.CurrentPropertyMemberPath, PropertyName, !EnumHasAnyFlags(Flags, EVisitorStackElementFlags::IsRootStruct)); if (PropertyFilter.IsPropertyIgnored(Property) || PropertyFilter.IsPropertyMemberPathSkipped(*EditorMetadata.CurrentPropertyMemberPath)) { return false; } // See all NOTE_JSON_SCHEMA_CHECK_FLAGS_NO_PARMS. FJsonSchemaPropertyFilter NewPropertyFilter = PropertyFilter; NewPropertyFilter.CheckFlags &= ~CPF_ParmFlags; const TSharedRef<FJsonObject> PropertySchema = MakeShared<FJsonObject>(); const FString JsonMemberName = PropertyFilter.PropertyAuthoredNameToJsonKey(PropertyName); PropertiesSchema->SetObjectField(JsonMemberName, PropertySchema); const void* PropertyInstanceMemory = InstanceMemory ? static_cast<const uint8*>(InstanceMemory) + Property->GetOffset_ForInternal() : nullptr; VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), Property), bUseJsonRpcFormat ? EVisitorStackElementFlags::RequireAllProperties : EVisitorStackElementFlags::None, EditorMetadata.CurrentPropertyMemberPath, NewPropertyFilter, PropertySchema, PropertyInstanceMemory); const TSharedPtr<FJsonObject> PropertyMetadata = EditorMetadata.GetPropertyMetadataForCurrentPropertyMemberPath(); if (PropertyFilter.IsPropertyMemberPathRequired(*EditorMetadata.CurrentPropertyMemberPath)) { // Property has been explicitly required. RequiredPropertiesArray.Add(MakeShared<FJsonValueString>(JsonMemberName)); } else if (!(PropertyMetadata && PropertyMetadata->HasField(TEXT("default"))) && !Property->IsA<FOptionalProperty>()) { // Property has not been explicitly required. // Only require non-optional properties that don't have default values. RequiredPropertiesArray.Add(MakeShared<FJsonValueString>(JsonMemberName)); } return true; };
307 Если (bUseJsonRpcFormat)
315   Вызывает OutputSchema->SetStringField(TEXT("name"), *(Struct->GetOuter()->GetName() + "." + Struct->GetAuthoredName()))
318   Объявляет — const TSharedRef<FJsonObject> FunctionInputPropertiesSchema = MakeShared<FJsonObject>();
319   Объявляет — TArray<TSharedPtr<FJsonValue>> FunctionInputRequiredPropertiesArray;
320   Объявляет — const TSharedRef<FJsonObject> FunctionOutputPropertiesSchema = MakeShared<FJsonObject>();
321   Объявляет — TArray<TSharedPtr<FJsonValue>> FunctionOutputRequiredPropertiesArray;
322   Перебор — for (const FProperty* Property : TFieldRange<FProperty>(Struct))
324     Если (Property->HasAnyPropertyFlags(CPF_ReturnParm))
326       Вызывает MaybeIncludeProperty(Property, FunctionOutputPropertiesSchema, FunctionOutputRequiredPropertiesArray)
328     Иначе
330       Вызывает MaybeIncludeProperty(Property, FunctionInputPropertiesSchema, FunctionInputRequiredPropertiesArray)
336   Объявляет — const TSharedPtr<FJsonObject> FunctionInputSchema = MakeShared<FJsonObject>();
337   Вызывает FunctionInputSchema->SetStringField(TEXT("type"), TEXT("object"))
338   Вызывает OutputSchema->SetObjectField(TEXT("inputSchema"), FunctionInputSchema)
340   Если (!FunctionInputPropertiesSchema->Values.IsEmpty())
342     Вызывает FunctionInputSchema->SetObjectField(TEXT("properties"), FunctionInputPropertiesSchema)
344     Если (!FunctionInputRequiredPropertiesArray.IsEmpty())
346       Вызывает FunctionInputSchema->SetArrayField(TEXT("required"), FunctionInputRequiredPropertiesArray)
352   Если (!FunctionOutputPropertiesSchema->Values.IsEmpty())
354     Объявляет — const TSharedPtr<FJsonObject> FunctionOutputSchema = MakeShared<FJsonObject>();
355     Вызывает FunctionOutputSchema->SetStringField(TEXT("type"), TEXT("object"))
356     Вызывает OutputSchema->SetObjectField(TEXT("outputSchema"), FunctionOutputSchema)
360     Вызывает FunctionOutputSchema->SetObjectField(TEXT("properties"), FunctionOutputPropertiesSchema)
362     Если (!FunctionOutputRequiredPropertiesArray.IsEmpty())
364       Вызывает FunctionOutputSchema->SetArrayField(TEXT("required"), FunctionOutputRequiredPropertiesArray)
369 Иначе
373   Объявляет — const TSharedRef<FJsonObject> PropertiesSchema = MakeShared<FJsonObject>();
374   Объявляет — TArray<TSharedPtr<FJsonValue>> RequiredPropertiesArray;
375   Перебор — for (const FProperty* Property : TFieldRange<FProperty>(Struct))
377     Вызывает MaybeIncludeProperty(Property, PropertiesSchema, RequiredPropertiesArray)
380   Если (!PropertiesSchema->Values.IsEmpty())
382     Вызывает OutputSchema->SetObjectField(TEXT("properties"), PropertiesSchema)
383     Если (!RequiredPropertiesArray.IsEmpty())
385       Вызывает OutputSchema->SetArrayField(TEXT("required"), RequiredPropertiesArray)
390 Возвращает true
```

<a id="sym-1449729"></a>

## FJsonSchemaGeneratorVisitor::VisitUStruct::__anonbf8393640202

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 253 · function

```
bool FJsonSchemaGeneratorVisitor::VisitUStruct::__anonbf8393640202(const FProperty* Property, const TSharedRef<FJsonObject>& PropertiesSchema, TArray<TSharedPtr<FJsonValue>>& RequiredPropertiesArray)
```

Лямбда AST · строки 253–302

```
251 Захват лямбды — [this, PropertyFilter, Flags, bUseJsonRpcFormat, InstanceMemory]
254 Объявляет — const FString PropertyName = Property->GetAuthoredName();
256 Вызывает UE_JSON_SCHEMA_SCOPED_MEMBER_PATH_PUSH(EditorMetadata.CurrentPropertyMemberPath, PropertyName, !EnumHasAnyFlags(Flags, EVisitorStackElementFlags::IsRootStruct))
259 Если (PropertyFilter.IsPropertyIgnored(Property) || PropertyFilter.IsPropertyMemberPathSkipped(*EditorMetadata.CurrentPropertyMemberPath))
262   Возвращает false
266 Объявляет — FJsonSchemaPropertyFilter NewPropertyFilter = PropertyFilter;
267 Обновляет NewPropertyFilter.CheckFlags операцией &= с ~CPF_ParmFlags
269 Объявляет — const TSharedRef<FJsonObject> PropertySchema = MakeShared<FJsonObject>();
271 Объявляет — const FString JsonMemberName = PropertyFilter.PropertyAuthoredNameToJsonKey(PropertyName);
272 Вызывает PropertiesSchema->SetObjectField(JsonMemberName, PropertySchema)
274 Объявляет — const void* PropertyInstanceMemory = InstanceMemory ? static_cast<const uint8*>(InstanceMemory) + Property->GetOffset_ForInternal() : nullptr;
278 Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), Property), bUseJsonRpcFormat ? EVisitorStackElementFlags::RequireAllProperties : EVisitorStackElementFlags::None, EditorMetadata.CurrentPropertyMemberPath, NewPropertyFilter, PropertySchema, PropertyInstanceMemory)
286 Объявляет — const TSharedPtr<FJsonObject> PropertyMetadata = EditorMetadata.GetPropertyMetadataForCurrentPropertyMemberPath();
288 Если (PropertyFilter.IsPropertyMemberPathRequired(*EditorMetadata.CurrentPropertyMemberPath))
291   Вызывает RequiredPropertiesArray.Add(MakeShared<FJsonValueString>(JsonMemberName))
293 Иначе
293   Если (!(PropertyMetadata && PropertyMetadata->HasField(TEXT("default"))) && !Property->IsA<FOptionalProperty>())
298     Вызывает RequiredPropertiesArray.Add(MakeShared<FJsonValueString>(JsonMemberName))
301 Возвращает true
```

<a id="sym-1449730"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForEnumDefinition

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 395 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForEnumDefinition(const UEnum * EnumDef,const TSharedRef<FJsonObject> & OutputSchema)
```

AST · строки 395–418

```
397 Если (!EnumDef)
399   Возвращает false
402 Объявляет — FJsonDomBuilder::FArray EnumNames;
403 Объявляет — const int32 NumEnum = EnumDef->NumEnums();
404 Цикл — for (int32 EnumIndex = 0; EnumIndex < NumEnum; ++EnumIndex)
406   Объявляет — const FString StringValue = EnumDef->GetAuthoredNameStringByIndex(EnumIndex);
407   Если (StringValue.EndsWith(TEXT("_MAX"), ESearchCase::CaseSensitive))
409     Переходит к следующей итерации — continue;
411   Вызывает EnumNames.Add(StringValue)
414 Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("string"))
415 Вызывает OutputSchema->SetStringField(TEXT("title"), EnumDef->GetName())
416 Вызывает OutputSchema->SetField(TEXT("enum"), EnumNames.AsJsonValue())
417 Возвращает true
```

<a id="sym-1449731"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForOptionalProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 420 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForOptionalProperty(const FOptionalProperty & OptionalProperty,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const void * InstanceMemory)
```

AST · строки 420–440

```
428 Объявляет — const void* InnerInstanceMemory = InstanceMemory ? OptionalProperty.GetValuePointerForReadIfSet(InstanceMemory) : nullptr;
432 Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), OptionalProperty.GetValueProperty()), EVisitorStackElementFlags::None, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, OutputSchema, InnerInstanceMemory)
439 Возвращает true
```

<a id="sym-1449732"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForStructProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 442 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForStructProperty(const FStructProperty & StructProperty,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const void * InstanceMemory)
```

AST · строки 442–515

```
446 Если (StructProperty.Struct == FInstancedStruct::StaticStruct())
449   Если (InstanceMemory)
451     Объявляет — const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(InstanceMemory);
452     Если (InstancedStruct->IsValid())
454       Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), InstancedStruct->GetScriptStruct()), EVisitorStackElementFlags::None, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, OutputSchema, InstancedStruct->GetMemory())
461       Возвращает true
465   Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("object"))
466   Вызывает OutputSchema->SetStringField(TEXT("title"), TEXT("FInstancedStruct"))
467   Вызывает OutputSchema->SetStringField(TEXT("description"), TEXT("Polymorphic struct. Provide _structType with the UScriptStruct path (e.g. /Script/Module.StructName) to create from scratch."))
469   Объявляет — TSharedPtr<FJsonObject> StructTypeSchema = MakeShared<FJsonObject>();
470   Вызывает StructTypeSchema->SetStringField(TEXT("type"), TEXT("string"))
471   Вызывает StructTypeSchema->SetStringField(TEXT("description"), TEXT("UScriptStruct path name for polymorphic type identification (e.g. /Script/Module.StructName)."))
473   Объявляет — TSharedPtr<FJsonObject> Properties = MakeShared<FJsonObject>();
474   Вызывает Properties->SetObjectField(TEXT("_structType"), StructTypeSchema)
475   Вызывает OutputSchema->SetObjectField(TEXT("properties"), Properties)
476   Возвращает true
479 Если (StructProperty.Struct == FInstancedPropertyBag::StaticStruct())
482   Если (InstanceMemory)
484     Объявляет — const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(InstanceMemory);
485     Если (Bag->IsValid())
487       Если (const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct())
489         Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), BagStruct), EVisitorStackElementFlags::None, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, OutputSchema, Bag->GetValue().GetMemory())
496         Возвращает true
501   Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("object"))
502   Вызывает OutputSchema->SetStringField(TEXT("title"), TEXT("FInstancedPropertyBag"))
503   Возвращает true
506 Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), StructProperty.Struct), EVisitorStackElementFlags::None, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, OutputSchema, InstanceMemory)
513 Вызывает OutputSchema->SetStringField(TEXT("title"), StructProperty.Struct->GetName())
514 Возвращает true
```

<a id="sym-1449733"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForArrayProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 517 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForArrayProperty(const FArrayProperty & ArrayProperty,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const void * InstanceMemory)
```

AST · строки 517–547

```
521 Объявляет — const TSharedRef<FJsonObject> ItemsJson = MakeShared<FJsonObject>();
522 Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), ArrayProperty.Inner), EVisitorStackElementFlags::SkipDescription, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, ItemsJson, // No instance memory: a TArray can hold elements of different runtime types (e.g. each // FInstancedStruct element may have a distinct UScriptStruct), so there is no single // representative instance. The element visitor falls back to a static/type-only schema. nullptr)
533 Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("array"))
534 Вызывает OutputSchema->SetObjectField(TEXT("items"), ItemsJson)
536 Если (InstanceMemory && ArrayProperty.HasAnyPropertyFlags(CPF_EditFixedSize))
538   Объявляет — const int32 FixedSize = FScriptArrayHelper(&ArrayProperty, InstanceMemory).Num();
539   Если (FixedSize > 0)
541     Вызывает OutputSchema->SetNumberField(TEXT("minItems"), FixedSize)
542     Вызывает OutputSchema->SetNumberField(TEXT("maxItems"), FixedSize)
546 Возвращает true
```

<a id="sym-1449734"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForStaticArrayProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 549 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForStaticArrayProperty(const FProperty & Property,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const EVisitorStackElementFlags Flags,const void * InstanceMemory)
```

AST · строки 549–575

```
553 Объявляет — const TSharedRef<FJsonObject> ItemsJson = MakeShared<FJsonObject>();
554 Если (!DispatchPropertyType(Property, PropertyFilter, ItemsJson, InstanceMemory))
556   Объявляет — const FString Message = FString::Printf( TEXT("Property \"%s\" element type %s unhandled during Json schema generation for fixed-size array."), *Property.GetName(), *Property.GetCPPType());
559   Если (!EnumHasAnyFlags(Flags, EVisitorStackElementFlags::RequireAllProperties))
561     Вызывает UE_LOG(LogJson, Warning, TEXT("%s"), *Message)
563   Иначе
565     Вызывает UE_LOG(LogJson, Error, TEXT("%s"), *Message)
566     Возвращает false
570 Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("array"))
571 Вызывает OutputSchema->SetObjectField(TEXT("items"), ItemsJson)
572 Вызывает OutputSchema->SetNumberField(TEXT("minItems"), Property.ArrayDim)
573 Вызывает OutputSchema->SetNumberField(TEXT("maxItems"), Property.ArrayDim)
574 Возвращает true
```

<a id="sym-1449735"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForSetProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 577 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForSetProperty(const FSetProperty & SetProperty,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const void * InstanceMemory)
```

AST · строки 577–607

```
581 Объявляет — const TSharedRef<FJsonObject> ItemsJson = MakeShared<FJsonObject>();
582 Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), SetProperty.ElementProp), EVisitorStackElementFlags::SkipDescription, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, ItemsJson, // No instance memory: same reasoning as BuildJsonForArrayProperty - TSet has no // single representative element to drive runtime-typed schema generation. nullptr)
592 Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("array"))
593 Вызывает OutputSchema->SetBoolField(TEXT("uniqueItems"), true)
594 Вызывает OutputSchema->SetObjectField(TEXT("items"), ItemsJson)
596 Если (InstanceMemory && SetProperty.HasAnyPropertyFlags(CPF_EditFixedSize))
598   Объявляет — const int32 FixedSize = FScriptSetHelper(&SetProperty, InstanceMemory).Num();
599   Если (FixedSize > 0)
601     Вызывает OutputSchema->SetNumberField(TEXT("minItems"), FixedSize)
602     Вызывает OutputSchema->SetNumberField(TEXT("maxItems"), FixedSize)
606 Возвращает true
```

<a id="sym-1449736"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForMapProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 609 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForMapProperty(const FMapProperty & MapProperty,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutputSchema,const void * InstanceMemory)
```

AST · строки 609–642

```
613 Если (MapProperty.KeyProp->IsA<FStrProperty>() || MapProperty.KeyProp->IsA<FNameProperty>())
615   Объявляет — const TSharedRef<FJsonObject> MapValuesJson = MakeShared<FJsonObject>();
616   Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), MapProperty.ValueProp), EVisitorStackElementFlags::SkipDescription, EditorMetadata.CurrentPropertyMemberPath, PropertyFilter, MapValuesJson, // No instance memory: same reasoning as BuildJsonForArrayProperty - TMap has no // single representative element to drive runtime-typed schema generation. nullptr)
626   Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("object"))
627   Вызывает OutputSchema->SetObjectField(TEXT("additionalProperties"), MapValuesJson)
629   Если (InstanceMemory && MapProperty.HasAnyPropertyFlags(CPF_EditFixedSize))
631     Объявляет — const int32 FixedSize = FScriptMapHelper(&MapProperty, InstanceMemory).Num();
632     Если (FixedSize > 0)
634       Вызывает OutputSchema->SetNumberField(TEXT("minProperties"), FixedSize)
635       Вызывает OutputSchema->SetNumberField(TEXT("maxProperties"), FixedSize)
639   Возвращает true
641 Возвращает false
```

<a id="sym-1449737"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForObjectProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 644 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForObjectProperty(const FObjectPropertyBase & ObjectProperty,const TSharedRef<FJsonObject> & OutputSchema)
```

AST · строки 644–657

```
647 Если (ObjectProperty.HasAnyPropertyFlags(CPF_PersistentInstance))
649   Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("object"))
651 Иначе
653   Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("string"))
655 Вызывает OutputSchema->SetStringField(TEXT("title"), ObjectProperty.PropertyClass.GetName())
656 Возвращает true
```

<a id="sym-1449738"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForNumericProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 659 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForNumericProperty(const FNumericProperty & NumericProperty,const TSharedRef<FJsonObject> & OutputSchema)
```

AST · строки 659–676

```
661 Если (const UEnum* EnumDef = NumericProperty.GetIntPropertyEnum())
663   Возвращает BuildJsonForEnumDefinition(EnumDef, OutputSchema)
665 Иначе
665   Если (NumericProperty.IsFloatingPoint())
667     Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("number"))
668     Возвращает true
670   Иначе
670     Если (NumericProperty.IsInteger())
672       Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("integer"))
673       Возвращает true
675 Возвращает false
```

<a id="sym-1449739"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForBoolProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 678 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForBoolProperty(const TSharedRef<FJsonObject> & OutputSchema)
```

AST · строки 678–682

```
680 Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("boolean"))
681 Возвращает true
```

<a id="sym-1449740"></a>

## FJsonSchemaGeneratorVisitor::BuildJsonForStringProperty

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 684 · function

```
bool FJsonSchemaGeneratorVisitor::BuildJsonForStringProperty(const TSharedRef<FJsonObject> & OutputSchema)
```

AST · строки 684–688

```
686 Вызывает OutputSchema->SetStringField(TEXT("type"), TEXT("string"))
687 Возвращает true
```

<a id="sym-1449741"></a>

## FJsonSchemaGenerator::FPropertyToJsonSchemaObject

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 705 · function

```
TSharedPtr<FJsonObject> FJsonSchemaGenerator::FPropertyToJsonSchemaObject(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const FJsonSchemaEditorMetadata * CachedEditorMetadata,const void * InstanceMemory)
```

AST · строки 705–726

```
710 Объявляет — FJsonSchemaEditorMetadata EditorMetadata;
711 Если (CachedEditorMetadata)
713   Записывает в EditorMetadata значение *const_cast<FJsonSchemaEditorMetadata*>(CachedEditorMetadata)
715 Иначе
715   Если (IJsonUtilitiesModularFeature* ModuleFeature = IJsonUtilitiesModularFeature::Get())
717     Записывает в EditorMetadata значение ModuleFeature->FPropertyToJsonSchemaMetadata(Property, PropertyFilter, InstanceMemory)
720 Объявляет — FJsonSchemaGeneratorVisitor JsonSchemaGeneratorVisitor(EditorMetadata);
721 Возвращает JsonSchemaGeneratorVisitor.VisitRoot( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), Property), FJsonSchemaMemberPath(*Property->GetAuthoredName()), PropertyFilter, InstanceMemory)
```

<a id="sym-1449742"></a>

## FJsonSchemaGenerator::FPropertyToJsonSchemaString

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 728 · function

```
FString FJsonSchemaGenerator::FPropertyToJsonSchemaString(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const FJsonSchemaEditorMetadata * CachedEditorMetadata,const int32 Indent,const bool bPrettyPrint)
```

AST · строки 728–747

```
732 Объявляет — FString OutputSchemaString;
734 Если (const TSharedPtr<FJsonObject> JsonSchema = FPropertyToJsonSchemaObject(Property, PropertyFilter, CachedEditorMetadata))
736   Если (bPrettyPrint)
738     Записывает в OutputSchemaString значение JsonObjectToJsonObjectString<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>(JsonSchema.ToSharedRef(), Indent)
740   Иначе
742     Записывает в OutputSchemaString значение JsonObjectToJsonObjectString<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>(JsonSchema.ToSharedRef(), Indent)
746 Возвращает OutputSchemaString
```

<a id="sym-1449743"></a>

## FJsonSchemaGenerator::UStructToJsonSchemaObject

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 749 · function

```
TSharedPtr<FJsonObject> FJsonSchemaGenerator::UStructToJsonSchemaObject(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter,const FJsonSchemaEditorMetadata * CachedEditorMetadata,const void * InstanceMemory)
```

AST · строки 749–770

```
754 Объявляет — FJsonSchemaEditorMetadata EditorMetadata;
755 Если (CachedEditorMetadata)
757   Записывает в EditorMetadata значение *const_cast<FJsonSchemaEditorMetadata*>(CachedEditorMetadata)
759 Иначе
759   Если (IJsonUtilitiesModularFeature* ModuleFeature = IJsonUtilitiesModularFeature::Get())
761     Записывает в EditorMetadata значение ModuleFeature->UStructToJsonSchemaMetadata(Struct, PropertyFilter, InstanceMemory)
764 Объявляет — FJsonSchemaGeneratorVisitor JsonSchemaGeneratorVisitor(EditorMetadata);
765 Возвращает JsonSchemaGeneratorVisitor.VisitRoot( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), Struct), FJsonSchemaMemberPath(), PropertyFilter, InstanceMemory)
```

<a id="sym-1449744"></a>

## FJsonSchemaGenerator::UStructToJsonSchemaString

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaGenerator.cpp, строка 772 · function

```
FString FJsonSchemaGenerator::UStructToJsonSchemaString(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter,const FJsonSchemaEditorMetadata * CachedEditorMetadata,const int32 Indent,const bool bPrettyPrint)
```

AST · строки 772–791

```
776 Объявляет — FString OutputSchemaString;
778 Если (const TSharedPtr<FJsonObject> JsonSchema = UStructToJsonSchemaObject(Struct, PropertyFilter, CachedEditorMetadata))
780   Если (bPrettyPrint)
782     Записывает в OutputSchemaString значение JsonObjectToJsonObjectString<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>(JsonSchema.ToSharedRef(), Indent)
784   Иначе
786     Записывает в OutputSchemaString значение JsonObjectToJsonObjectString<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>(JsonSchema.ToSharedRef(), Indent)
790 Возвращает OutputSchemaString
```

<a id="sym-1449745"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 11 · function

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1449746"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 15 · function

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath(const FJsonSchemaMemberPath & InMemberPath)
```

AST · строки 15–18

```
16 Инициализирует — : PathString(InMemberPath.PathString)
17 Пустое тело функции.
```

<a id="sym-1449747"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 20 · function

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath(FStringView InitialString)
```

AST · строки 20–23

```
21 Инициализирует — : PathString(InitialString)
22 Пустое тело функции.
```

<a id="sym-1449748"></a>

## FJsonSchemaMemberPath::operator =

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 25 · function

```
FJsonSchemaMemberPath & FJsonSchemaMemberPath::operator =(const FJsonSchemaMemberPath & Other)
```

Границы Ctags · строки 25–33

```
27 Если (this != &Other)
29   Записывает в PathString значение Other.PathString
32 Возвращает *this
```

<a id="sym-1449749"></a>

## FJsonSchemaMemberPath::Push

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 35 · function

```
bool FJsonSchemaMemberPath::Push(FStringView String)
```

AST · строки 35–45

```
37 Если (String.IsEmpty())
39   Возвращает false
42 Вызывает PathString.Append(String)
44 Возвращает true
```

<a id="sym-1449750"></a>

## FJsonSchemaMemberPath::Pop

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 47 · function

```
bool FJsonSchemaMemberPath::Pop(FStringView String)
```

AST · строки 47–71

```
49 Если (String.IsEmpty())
51   Возвращает false
56 Объявляет — const int32 Offset = Len() - String.Len();
57 Если (!ensureAlways(Offset >= 0))
59   Возвращает false
62 Если (!ensureAlways(String.Equals(GetData() + Offset, ESearchCase::CaseSensitive)))
64   Возвращает false
68 Вызывает PathString.LeftInline(Len() - String.Len())
70 Возвращает true
```

<a id="sym-1449751"></a>

## FJsonSchemaMemberPath::PushSubmember

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 73 · function

```
bool FJsonSchemaMemberPath::PushSubmember(FStringView SubmemberString)
```

AST · строки 73–81

```
75 Если (SubmemberString.IsEmpty())
77   Возвращает false
80 Возвращает (Push(Delimiter) && Push(SubmemberString))
```

<a id="sym-1449752"></a>

## FJsonSchemaMemberPath::PopSubmember

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 83 · function

```
bool FJsonSchemaMemberPath::PopSubmember(FStringView SubmemberString)
```

AST · строки 83–91

```
85 Если (SubmemberString.IsEmpty())
87   Возвращает false
90 Возвращает (Pop(SubmemberString) && Pop(Delimiter))
```

<a id="sym-1449753"></a>

## FJsonSchemaMemberPath::ToText

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaMemberPath.cpp, строка 93 · function

```
FText FJsonSchemaMemberPath::ToText() const
```

Возвращает результат FText::FromString с аргументами PathString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FText::FromString(PathString)
```

<a id="sym-1449754"></a>

## FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaPropertyFilter.cpp, строка 5 · function

```
FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter(const EPropertyFlags InCheckFlags,const EPropertyFlags InSkipFlags,const TOptional<TSet<FString>> & InRequiredPropertyMemberPaths,const TOptional<TSet<FString>> & InSkipPropertyMemberPaths,const EJsonObjectConversionFlags InConversionFlags,CustomCallback * InCustomCb)
```

AST · строки 5–20

```
12 Инициализирует — : CheckFlags(InCheckFlags), SkipFlags(InSkipFlags), RequiredPropertyMemberPaths(InRequiredPropertyMemberPaths), SkipPropertyMemberPaths(InSkipPropertyMemberPaths), ConversionFlags(InConversionFlags), CustomCb(InCustomCb)
19 Пустое тело функции.
```

<a id="sym-1449755"></a>

## FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaPropertyFilter.cpp, строка 22 · function

```
FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter(const FJsonSchemaPropertyFilter & Other)
```

AST · строки 22–30

```
24 Записывает в CheckFlags значение Other.CheckFlags
25 Записывает в SkipFlags значение Other.SkipFlags
26 Записывает в RequiredPropertyMemberPaths значение Other.RequiredPropertyMemberPaths
27 Записывает в SkipPropertyMemberPaths значение Other.SkipPropertyMemberPaths
28 Записывает в ConversionFlags значение Other.ConversionFlags
29 Записывает в CustomCb значение Other.CustomCb
```

<a id="sym-1449756"></a>

## FJsonSchemaPropertyFilter::IsPropertyIgnored

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaPropertyFilter.cpp, строка 32 · function

```
bool FJsonSchemaPropertyFilter::IsPropertyIgnored(TNotNull<const FProperty * > Property) const
```

AST · строки 32–35

```
34 Возвращает (Property->HasAnyPropertyFlags(SkipFlags) || (CheckFlags != CPF_None && !Property->HasAnyPropertyFlags(CheckFlags)))
```

<a id="sym-1449757"></a>

## FJsonSchemaPropertyFilter::IsPropertyMemberPathRequired

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaPropertyFilter.cpp, строка 37 · function

```
bool FJsonSchemaPropertyFilter::IsPropertyMemberPathRequired(const FString & PropertyMemberPath) const
```

AST · строки 37–45

```
39 Если (PropertyMemberPath.IsEmpty())
41   Возвращает false
44 Возвращает (RequiredPropertyMemberPaths.IsSet() && RequiredPropertyMemberPaths->Contains(PropertyMemberPath))
```

<a id="sym-1449758"></a>

## FJsonSchemaPropertyFilter::IsPropertyMemberPathSkipped

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaPropertyFilter.cpp, строка 47 · function

```
bool FJsonSchemaPropertyFilter::IsPropertyMemberPathSkipped(const FString & PropertyMemberPath) const
```

AST · строки 47–55

```
49 Если (PropertyMemberPath.IsEmpty())
51   Возвращает false
54 Возвращает (SkipPropertyMemberPaths.IsSet() && SkipPropertyMemberPaths->Contains(PropertyMemberPath))
```

<a id="sym-1449759"></a>

## FJsonSchemaPropertyFilter::PropertyAuthoredNameToJsonKey

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaPropertyFilter.cpp, строка 57 · function

```
FString FJsonSchemaPropertyFilter::PropertyAuthoredNameToJsonKey(const FString & PropertyAuthoredName) const
```

AST · строки 57–63

```
60 Возвращает (EnumHasAnyFlags(ConversionFlags, EJsonObjectConversionFlags::SkipStandardizeCase) ? PropertyAuthoredName : FJsonObjectConverter::StandardizeCase(PropertyAuthoredName))
```

<a id="sym-1449760"></a>

## UE::JsonSchema::ENUM_CLASS_FLAGS

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaVisitorStack.h, строка 26 · prototype

```
UE::JsonSchema::ENUM_CLASS_FLAGS(EVisitorStackElementFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1449761"></a>

## UE::JsonSchema::FVisitorStackElement::FVisitorStackElement

Source/Runtime/JsonUtilities/Private/JsonSchema/JsonSchemaVisitorStack.h, строка 30 · function

```
UE::JsonSchema::FVisitorStackElement::FVisitorStackElement(const FVisitorTarget & InVisitorTarget,const EVisitorStackElementFlags InFlags,const FJsonSchemaMemberPath & InMemberPath,const FJsonSchemaPropertyFilter & InPropertyFilter,const TSharedPtr<FJsonObject> & InOutputSchema,const void * InInstanceMemory)
```

AST · строки 30–47

```
35 Инициализирует — : VisitorTarget(InVisitorTarget), Flags(InFlags), MemberPath(InMemberPath), PropertyFilter(InPropertyFilter), OutputSchema(InOutputSchema), InstanceMemory(InInstanceMemory)
43 Если (VisitorTarget.IsType<FValidConstFProperty>())
45   Вызывает check(!EnumHasAnyFlags(Flags, EVisitorStackElementFlags::IsRootStruct))
```

<a id="sym-1449762"></a>

## UE::JsonUtilities::FArchiveMD5Generator::FArchiveMD5Generator

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 40 · function

```
UE::JsonUtilities::FArchiveMD5Generator::FArchiveMD5Generator()
```

AST · строки 40–45

```
42 Вызывает SetIsLoading(false)
43 Вызывает SetIsSaving(true)
```

<a id="sym-1449763"></a>

## UE::JsonUtilities::FArchiveMD5Generator::operator <<

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 47 · function

```
FArchive & UE::JsonUtilities::FArchiveMD5Generator::operator <<(FName & Name)
```

Границы Ctags · строки 47–52

```
49 Объявляет — FString SavedString(Name.ToString());
50 Операция — *this << SavedString
51 Возвращает *this
```

<a id="sym-1449764"></a>

## UE::JsonUtilities::FArchiveMD5Generator::Serialize

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 55 · function

```
void UE::JsonUtilities::FArchiveMD5Generator::Serialize(void * Data,int64 Length)
```

AST · строки 55–58

```
57 Вызывает HashBuilder.Update(static_cast<uint8*>(Data), Length)
```

<a id="sym-1449765"></a>

## UE::JsonUtilities::FArchiveMD5Generator::GetArchiveName

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 60 · function

```
FString UE::JsonUtilities::FArchiveMD5Generator::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "UE::JsonUtilities::FArchiveMD5Generator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает TEXT("UE::JsonUtilities::FArchiveMD5Generator")
```

<a id="sym-1449766"></a>

## UE::JsonUtilities::FArchiveMD5Generator::GetMD5

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 63 · function

```
FMD5Hash UE::JsonUtilities::FArchiveMD5Generator::GetMD5()
```

AST · строки 63–68

```
65 Объявляет — FMD5Hash Result;
66 Вызывает Result.Set(HashBuilder)
67 Возвращает Result
```

<a id="sym-1449767"></a>

## UE::JsonUtilities::FJsonUETypeWriter::FJsonUETypeWriter

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 74 · function

```
UE::JsonUtilities::FJsonUETypeWriter::FJsonUETypeWriter(FString * Out)
```

AST · строки 74–76

```
74 Инициализирует — : TJsonStringWriter(Out, 0)
75 Пустое тело функции.
```

<a id="sym-1449768"></a>

## UE::JsonUtilities::WriteSortedObjectHelper

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 81 · function

```
void UE::JsonUtilities::WriteSortedObjectHelper(const TCHAR * PropertyName,const TArray<T> & Array,FJsonUETypeWriter & Writer,GET_NAME_FUNC && GetNameFunc,WRITE_FUNC && WriteFunc)
```

AST · строки 81–110

```
83 Если (Array.IsEmpty())
85   Завершает вызов без значения
88 Вызывает Writer.WriteObjectStart(PropertyName)
90 Объявляет — TMap<FString, int32> NameToIndex;
91 Цикл — for (int32 Index = 0; Index < Array.Num(); ++Index)
93   Вызывает NameToIndex.Add(GetNameFunc(Array[Index]), Index)
96 Объявляет — TArray<FString> Keys;
97 Вызывает NameToIndex.GetKeys(Keys)
98 Вызывает Keys.Sort()
100 Перебор — for (const FString& Key : Keys)
103   Вызывает Writer.WriteObjectStart(Key)
104   Объявляет — const int32 Index = *NameToIndex.Find(Key);
105   Вызывает WriteFunc(Array[Index])
106   Вызывает Writer.WriteObjectEnd()
109 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449769"></a>

## UE::JsonUtilities::UEnumFlagsToString

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 114 · function

```
FString UE::JsonUtilities::UEnumFlagsToString(EnumType Flags)
```

AST · строки 114–146

```
117 Объявляет — FString Result = UEnum::GetValueAsString(Flags);
120 Если (Result.IsEmpty() || Result == TEXT("None"))
122   Цикл — for (int8 Idx = 0; Idx < 64; ++Idx)
124     Объявляет — const EnumType Flag = EnumType(1ull<<Idx);
126     Если (uint64(Flag) & uint64(Flags))
128       Объявляет — const FString FlagValue = UEnum::GetValueAsString(Flag);
130       Если (!FlagValue.IsEmpty())
132         Если (!Result.IsEmpty())
134           Обновляет Result операцией += с TEXT(" | ")
137         Вызывает Result.Append(FlagValue)
143 Вызывает Result.Append(FString::Printf(TEXT(" (0x%llx)"), uint64(Flags)))
145 Возвращает Result
```

<a id="sym-1449770"></a>

## UE::JsonUtilities::FindUsedBits

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 149 · function

```
TArray<int8> UE::JsonUtilities::FindUsedBits(T Flags)
```

AST · строки 149–162

```
151 Объявляет — TArray<int8> Result;
153 Цикл — for (int8 Idx = 0; Idx < 64; ++Idx)
155   Если (uint64(Flags) & (1ull<<Idx))
157     Вызывает Result.Add(Idx)
161 Возвращает Result
```

<a id="sym-1449771"></a>

## UE::JsonUtilities::WriteFScriptSparseArrayLayout

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 164 · function

```
void UE::JsonUtilities::WriteFScriptSparseArrayLayout(const FScriptSparseArrayLayout & SparseArrayLayout,FJsonUETypeWriter & Writer)
```

AST · строки 164–168

```
166 Вызывает Writer.WriteValue(TEXT("Alignment"), SparseArrayLayout.Alignment)
167 Вызывает Writer.WriteValue(TEXT("Size"), SparseArrayLayout.Size)
```

<a id="sym-1449772"></a>

## UE::JsonUtilities::WriteFScriptSetLayout

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 170 · function

```
void UE::JsonUtilities::WriteFScriptSetLayout(const FScriptSetLayout & ScriptSetLayout,FJsonUETypeWriter & Writer)
```

AST · строки 170–184

```
172 Вызывает Writer.WriteValue(TEXT("Size"), ScriptSetLayout.Size)
174 Ветка препроцессора — #if UE_USE_COMPACT_SET_AS_DEFAULT
175   Вызывает Writer.WriteValue(TEXT("Alignment"), ScriptSetLayout.Alignment)
176   Ветка препроцессора — #else
177     Вызывает Writer.WriteValue(TEXT("HashNextIdOffset"), ScriptSetLayout.HashNextIdOffset)
178     Вызывает Writer.WriteValue(TEXT("HashIndexOffset"), ScriptSetLayout.HashIndexOffset)
180     Вызывает Writer.WriteObjectStart(TEXT("SparseArrayLayout"))
181     Вызывает WriteFScriptSparseArrayLayout(ScriptSetLayout.SparseArrayLayout, Writer)
182     Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449773"></a>

## UE::JsonUtilities::WriteFScriptMapLayout

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 186 · function

```
void UE::JsonUtilities::WriteFScriptMapLayout(const FScriptMapLayout & MapLayout,FJsonUETypeWriter & Writer)
```

AST · строки 186–192

```
188 Вызывает Writer.WriteValue(TEXT("ValueOffset"), MapLayout.ValueOffset)
189 Вызывает Writer.WriteObjectStart(TEXT("SetLayout"))
190 Вызывает WriteFScriptSetLayout(MapLayout.SetLayout, Writer)
191 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449774"></a>

## UE::JsonUtilities::WriteVerseVClass

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 198 · function

```
void UE::JsonUtilities::WriteVerseVClass(const TCHAR * Name,const T & Class,FJsonUETypeWriter & Writer)
```

AST · строки 198–201

```
199 Пустое тело функции.
```

<a id="sym-1449775"></a>

## UE::JsonUtilities::WriteVerseVShape

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 204 · function

```
void UE::JsonUtilities::WriteVerseVShape(const TCHAR * Name,const T & Shape,FJsonUETypeWriter & Writer)
```

AST · строки 204–207

```
205 Пустое тело функции.
```

<a id="sym-1449776"></a>

## UE::JsonUtilities::WriteVerseVFunction

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 209 · function

```
void UE::JsonUtilities::WriteVerseVFunction(const TCHAR * Name,const Verse::VFunction & Value,FJsonUETypeWriter & Writer)
```

AST · строки 209–212

```
210 Пустое тело функции.
```

<a id="sym-1449777"></a>

## UE::JsonUtilities::WriteVerseVEnumeration

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 214 · function

```
void UE::JsonUtilities::WriteVerseVEnumeration(const TCHAR * Name,const Verse::VEnumeration & Enumeration,FJsonUETypeWriter & Writer)
```

AST · строки 214–217

```
215 Пустое тело функции.
```

<a id="sym-1449778"></a>

## UE::JsonUtilities::WriteFFieldClass

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 221 · prototype

```
void UE::JsonUtilities::WriteFFieldClass(const FFieldClass & FieldClass,FJsonUETypeWriter & Writer)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449780)

<a id="sym-1449779"></a>

## UE::JsonUtilities::WriteFField

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 223 · function

```
void UE::JsonUtilities::WriteFField(const FField * Field,FJsonUETypeWriter & Writer)
```

AST · строки 223–373

```
225 Объявляет — FArchiveMD5Generator MD5Archive;
226 Вызывает const_cast<FField*>(Field)->Serialize(MD5Archive)
229 Вызывает Writer.WriteValue(TEXT("MD5"), LexToString(MD5Archive.GetMD5()))
231 Вызывает Writer.WriteValue(TEXT("Name"), Field->GetName())
232 Вызывает Writer.WriteValue(TEXT("ClassName"), Field->GetClass()->GetName())
234 Если (const FProperty* Property = CastField<const FProperty>(Field))
236   Вызывает Writer.WriteValue(TEXT("ArrayDim"), Property->ArrayDim)
237   Вызывает Writer.WriteValue(TEXT("ElementSize"), Property->GetElementSize())
238   Вызывает Writer.WriteValue(TEXT("PropertyFlags"), FindUsedBits(Property->PropertyFlags))
239   Вызывает Writer.WriteValue(TEXT("RepIndex"), Property->RepIndex)
240   Вызывает Writer.WriteValue(TEXT("RepNotifyFunc"), Property->RepNotifyFunc.ToString())
241   Вызывает Writer.WriteValue(TEXT("Offset_Internal"), Property->GetOffset_ForDebug())
243   Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
245     Вызывает Writer.WriteValue(TEXT("FieldSize"), BoolProperty->GetBoolFieldSize())
246     Вызывает Writer.WriteValue(TEXT("FieldMask"), BoolProperty->GetFieldMask())
247     Вызывает Writer.WriteValue(TEXT("ByteOffset"), BoolProperty->GetByteOffset())
248     Вызывает Writer.WriteValue(TEXT("ByteMask"), BoolProperty->GetByteMask())
250   Иначе
250     Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property))
252       Если (const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty())
254         Вызывает Writer.WriteObjectStart(TEXT("UnderlyingProperty"))
255         Вызывает WriteFField(UnderlyingProperty, Writer)
256         Вызывает Writer.WriteObjectEnd()
259       Если (const UEnum* Enum = EnumProperty->GetEnum())
261         Вызывает Writer.WriteValue(TEXT("Enum"), Enum->GetPathName())
264     Иначе
264       Если (const FObjectPropertyBase* ObjectPropertyBase = CastField<const FObjectPropertyBase>(Property))
266         Если (ObjectPropertyBase->PropertyClass)
268           Вызывает Writer.WriteValue(TEXT("PropertyClass"), ObjectPropertyBase->PropertyClass->GetName())
271         Если (const FClassProperty* ClassProperty = CastField<const FClassProperty>(ObjectPropertyBase))
273           Если (ClassProperty->MetaClass)
275             Вызывает Writer.WriteValue(TEXT("MetaClass"), ClassProperty->MetaClass->GetName())
278         Иначе
278           Если (const FSoftClassProperty* SoftClassProperty = CastField<const FSoftClassProperty>(ObjectPropertyBase))
280             Если (SoftClassProperty->MetaClass)
282               Вызывает Writer.WriteValue(TEXT("MetaClass"), SoftClassProperty->MetaClass->GetName())
286       Иначе
286         Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
288           Если (StructProperty->Struct)
290             Вызывает Writer.WriteValue(TEXT("Struct"), StructProperty->Struct->GetPathName())
293         Иначе
293           Если (const FMulticastDelegateProperty* MulticastDelegateProperty = CastField<const FMulticastDelegateProperty>(Property))
295             Если (MulticastDelegateProperty->SignatureFunction)
297               Вызывает Writer.WriteValue(TEXT("SignatureFunction"), MulticastDelegateProperty->SignatureFunction->GetPathName())
300           Иначе
300             Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property))
302               Если (ByteProperty->Enum)
304                 Вызывает Writer.WriteValue(TEXT("Enum"), ByteProperty->Enum.GetPathName())
307             Иначе
307               Если (const FMapProperty* MapProperty = CastField<const FMapProperty>(Property))
309                 Если (MapProperty->KeyProp)
311                   Вызывает Writer.WriteObjectStart(TEXT("KeyProp"))
312                   Вызывает WriteFField(MapProperty->KeyProp, Writer)
313                   Вызывает Writer.WriteObjectEnd()
316                 Если (MapProperty->ValueProp)
318                   Вызывает Writer.WriteObjectStart(TEXT("ValueProp"))
319                   Вызывает WriteFField(MapProperty->ValueProp, Writer)
320                   Вызывает Writer.WriteObjectEnd()
323                 Вызывает Writer.WriteValue(TEXT("MapFlags"), FindUsedBits(MapProperty->MapFlags))
325                 Вызывает Writer.WriteObjectStart(TEXT("MapLayout"))
326                 Вызывает WriteFScriptMapLayout(MapProperty->MapLayout, Writer)
327                 Вызывает Writer.WriteObjectEnd()
329               Иначе
329                 Если (const FSetProperty* SetProperty = CastField<const FSetProperty>(Property))
331                   Если (SetProperty->ElementProp)
333                     Вызывает Writer.WriteObjectStart(TEXT("ElementProp"))
334                     Вызывает WriteFField(SetProperty->ElementProp, Writer)
335                     Вызывает Writer.WriteObjectEnd()
338                   Вызывает Writer.WriteObjectStart(TEXT("SetLayout"))
339                   Вызывает WriteFScriptSetLayout(SetProperty->SetLayout, Writer)
340                   Вызывает Writer.WriteObjectEnd()
342                 Иначе
342                   Если (const FDelegateProperty* DelegateProperty = CastField<const FDelegateProperty>(Property))
344                     Если (DelegateProperty->SignatureFunction)
346                       Вызывает Writer.WriteValue(TEXT("SignatureFunction"), DelegateProperty->SignatureFunction->GetPathName())
349                   Иначе
349                     Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(Property))
351                       Вызывает Writer.WriteValue(TEXT("ArrayFlags"), FindUsedBits(ArrayProperty->ArrayFlags))
352                       Если (ArrayProperty->Inner)
354                         Вызывает Writer.WriteObjectStart(TEXT("Inner"))
355                         Вызывает WriteFField(ArrayProperty->Inner, Writer)
356                         Вызывает Writer.WriteObjectEnd()
359                     Иначе
359                       Если (const FOptionalProperty* OptionalProperty = CastField<const FOptionalProperty>(Property))
361                         Вызывает Writer.WriteObjectStart(TEXT("ValueProperty"))
362                         Вызывает WriteFField(OptionalProperty->GetValueProperty(), Writer)
363                         Вызывает Writer.WriteObjectEnd()
365                       Иначе
365                         Если (const FInterfaceProperty* InterfaceProperty = CastField<const FInterfaceProperty>(Property))
367                           Если (InterfaceProperty->InterfaceClass)
369                             Вызывает Writer.WriteValue(TEXT("InterfaceClass"), InterfaceProperty->InterfaceClass->GetPathName())
```

<a id="sym-1449780"></a>

## UE::JsonUtilities::WriteFFieldClass

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 376 · function

```
void UE::JsonUtilities::WriteFFieldClass(const FFieldClass & FieldClass,FJsonUETypeWriter & Writer)
```

AST · строки 376–408

```
378 Вызывает Writer.WriteValue(TEXT("Name"), FieldClass.GetName())
379 Вызывает Writer.WriteValue(TEXT("Id"), FieldClass.GetId())
380 Вызывает Writer.WriteValue(TEXT("CastFlags"), FindUsedBits(FieldClass.GetCastFlags()))
383 Объявляет — EClassFlags ClassFlags = CLASS_None;
384 Цикл — for (int32 Bit = 0; Bit < 32; ++Bit)
386   Объявляет — EClassFlags TestFlag = EClassFlags(1<<Bit);
387   Если (FieldClass.HasAnyClassFlags(TestFlag))
389     Обновляет ClassFlags операцией |= с TestFlag
395 Вызывает Writer.WriteValue(TEXT("ClassFlags"), FindUsedBits(ClassFlags))
397 Если (const FFieldClass* SuperClass = FieldClass.GetSuperClass())
399   Вызывает Writer.WriteValue(TEXT("SuperClass"), SuperClass->GetName())
402 Если (ClassFlags != CLASS_None)
404   Вызывает Writer.WriteObjectStart(TEXT("DefaultObject"))
405   Вызывает WriteFField(const_cast<FFieldClass&>(FieldClass).GetDefaultObject(), Writer)
406   Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449781"></a>

## UE::JsonUtilities::WriteUField

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 410 · function

```
void UE::JsonUtilities::WriteUField(const UField * Field,FJsonUETypeWriter & Writer)
```

AST · строки 410–1010

```
412 Объявляет — FArchiveMD5Generator MD5Archive;
413 Вызывает const_cast<UField*>(Field)->Serialize(MD5Archive)
416 Вызывает Writer.WriteValue(TEXT("MD5"), LexToString(MD5Archive.GetMD5()))
419 Вызывает Writer.WriteObjectStart(TEXT("UObject"))
420 Вызывает Writer.WriteValue(TEXT("Name"), Field->GetName())
421 Вызывает Writer.WriteValue(TEXT("Flags"), LexToString(Field->GetFlags()))
422 Вызывает Writer.WriteObjectEnd()
424 Ветка препроцессора — #if WITH_METADATA
425   Вызывает Writer.WriteObjectStart(TEXT("UField"))
426   Если (const TMap<FName, FString>* MetaData = FMetaData::GetMapForObject(Field))
428     Если (!MetaData->IsEmpty())
430       Вызывает Writer.WriteObjectStart(TEXT("MetaData"))
432       Объявляет — TArray<FName> Keys;
433       Вызывает MetaData->GetKeys(Keys)
434       Вызывает Keys.Sort([](const FName& A, const FName& B){ return A.Compare(B) < 0; })
438       Перебор — for (const FName& Key : Keys)
440         Вызывает Writer.WriteValue(*Key.ToString(), *MetaData->Find(Key))
443       Вызывает Writer.WriteObjectEnd()
446   Вызывает Writer.WriteObjectEnd()
449 Если (const UEnum* Enum = Cast<const UEnum>(Field))
451   Вызывает Writer.WriteObjectStart(TEXT("UEnum"))
453   Вызывает Writer.WriteValue(TEXT("CppType"), Enum->CppType)
454   Вызывает Writer.WriteValue(TEXT("CppForm"), int32(Enum->GetCppForm()))
455   Вызывает Writer.WriteValue(TEXT("EnumFlags_Flags"), Enum->HasAnyEnumFlags(EEnumFlags::Flags))
456   Вызывает Writer.WriteValue(TEXT("EnumFlags_NewerVersionExists"), Enum->HasAnyEnumFlags(EEnumFlags::NewerVersionExists))
458   Объявляет — TArray<TPair<FName, int32>> EnumValues;
459   Цикл — for (int32 Index = 0; Index < Enum->NumEnums(); ++Index)
461     Объявляет — const FName Name = Enum->GetNameByIndex(Index);
462     Если (Name == NAME_None)
464       Переходит к следующей итерации — continue;
467     Объявляет — const int64 Value = Enum->GetValueByIndex(Index);
469     Вызывает EnumValues.Add({Name, Value})
472   Вызывает EnumValues.Sort([](const TPair<FName, int32>& A, const TPair<FName, int32>& B) { return A.Value < B.Value; })
477   Вызывает Writer.WriteObjectStart(TEXT("Names"))
478   Перебор — for (const TPair<FName, int32>& Pair : EnumValues)
480     Вызывает Writer.WriteObjectStart(Pair.Key.ToString())
481     Вызывает Writer.WriteValue(TEXT("Value"), Pair.Value)
483     Вызывает Writer.WriteValue(TEXT("DisplayName"), Enum->GetDisplayNameTextByValue(Pair.Value).ToString())
484     Вызывает Writer.WriteObjectEnd()
486   Вызывает Writer.WriteObjectEnd()
488   Если (const UVerseEnum* VerseEnum = Cast<const UVerseEnum>(Enum))
490     Вызывает Writer.WriteObjectStart(TEXT("UVerseEnum"))
491     Вызывает Writer.WriteValue(TEXT("VerseEnumFlags"), UEnumFlagsToString(VerseEnum->VerseEnumFlags))
492     Вызывает Writer.WriteValue(TEXT("QualifiedName"), VerseEnum->QualifiedName)
494     Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
495       Вызывает WriteVerseVEnumeration(TEXT("Enumeration"), *VerseEnum->Enumeration, Writer)
497     Вызывает Writer.WriteObjectEnd()
500   Вызывает Writer.WriteObjectEnd()
502 Иначе
502   Если (const UStruct* Struct = Cast<const UStruct>(Field))
504     Вызывает Writer.WriteObjectStart(TEXT("UStruct"))
506     Если (UStruct* SuperStruct = Struct->GetSuperStruct())
508       Вызывает Writer.WriteValue(TEXT("SuperStruct"), SuperStruct->GetName())
512     Объявляет — TArray<FString> Children;
513     Цикл — for (const UField* Current = Struct->Children.Get(); Current; Current = Current->Next)
515       Вызывает Children.Add(Current->GetPathName())
517     Вызывает Children.Sort()
519     Вызывает Writer.WriteValue(TEXT("Children"), Children)
523     Объявляет — TArray<const FField*> ChildProperties;
524     Цикл — for (const FField* Current = Struct->ChildProperties; Current; Current = Current->Next)
526       Вызывает ChildProperties.Add(Current)
529     Вызывает WriteSortedObjectHelper( TEXT("ChildProperties"), ChildProperties, Writer, [](const FField* Field) { return Field->GetFullName(); }, [&Writer](const FField* Field) { WriteFField(Field, Writer); } )
544     Вызывает Writer.WriteValue(TEXT("PropertiesSize"), Struct->PropertiesSize)
545     Вызывает Writer.WriteValue(TEXT("MinAlignment"), Struct->MinAlignment)
547     Ветка препроцессора — #if DO_CHECK
552     Объявляет — TArray<FString> PathNames;
553     Цикл — for (const FProperty* Current = Struct->PropertyLink; Current; Current = Current->PropertyLinkNext)
555       Вызывает PathNames.Add(Current->GetFullName())
557     Вызывает PathNames.Sort()
558     Вызывает Writer.WriteValue(TEXT("PropertyLinks"), PathNames)
560     Вызывает PathNames.Reset()
561     Цикл — for (const FProperty* Current = Struct->RefLink; Current; Current = Current->NextRef)
563       Вызывает PathNames.Add(Current->GetFullName())
565     Вызывает PathNames.Sort()
566     Вызывает Writer.WriteValue(TEXT("RefLinks"), PathNames)
568     Вызывает PathNames.Reset()
569     Цикл — for (const FProperty* Current = Struct->DestructorLink; Current; Current = Current->DestructorLinkNext)
571       Вызывает PathNames.Add(Current->GetFullName())
573     Вызывает PathNames.Sort()
574     Вызывает Writer.WriteValue(TEXT("DestructorLinks"), PathNames)
576     Вызывает PathNames.Reset()
577     Цикл — for (const FProperty* Current = Struct->PostConstructLink; Current; Current = Current->PostConstructLinkNext)
579       Вызывает PathNames.Add(Current->GetFullName())
581     Вызывает PathNames.Sort()
582     Вызывает Writer.WriteValue(TEXT("PostConstructLinks"), PathNames)
585     Вызывает PathNames.Reset()
586     Перебор — for (const TObjectPtr<UObject>& Object : Struct->ScriptAndPropertyObjectReferences)
588       Если (Object)
590         Вызывает PathNames.Add(Object->GetPathName())
592       Иначе
594         Вызывает PathNames.Add(TEXT("(null)"))
597     Вызывает PathNames.Sort()
598     Вызывает Writer.WriteValue(TEXT("ScriptAndPropertyObjectReferences"), PathNames)
600     Если (Struct->UnresolvedScriptProperties)
602       Вызывает Writer.WriteArrayStart(TEXT("UnresolvedScriptProperties"))
603       Перебор — for (const TPair<TFieldPath<FField>, int32>& UnresolvedScriptProperty : *Struct->UnresolvedScriptProperties)
605         Вызывает Writer.WriteObjectStart()
606         Вызывает Writer.WriteValue(TEXT("Path"), UnresolvedScriptProperty.Key.ToString())
607         Вызывает Writer.WriteValue(TEXT("Value"), UnresolvedScriptProperty.Value)
608         Вызывает Writer.WriteObjectEnd()
610       Вызывает Writer.WriteArrayEnd()
613     Ветка препроцессора — #if WITH_EDITORONLY_DATA
614       Вызывает PathNames.Reset()
615       Перебор — for (const TObjectPtr<UPropertyWrapper>& PropertyWrapper : Struct->PropertyWrappers)
617         Вызывает PathNames.Add(PropertyWrapper->GetPathName())
619       Вызывает PathNames.Sort()
620       Вызывает Writer.WriteValue(TEXT("PropertyWrappers"), PathNames)
621       Вызывает Writer.WriteValue(TEXT("TotalFieldCount"), Struct->TotalFieldCount)
622       Вызывает Writer.WriteValue(TEXT("HasAssetRegistrySearchableProperties"), Struct->HasAssetRegistrySearchableProperties())
625     Вызывает Writer.WriteObjectEnd()
627     Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(Struct))
629       Вызывает Writer.WriteObjectStart(TEXT("UScriptStruct"))
631       Вызывает Writer.WriteValue(TEXT("StructFlags"), FindUsedBits(ScriptStruct->StructFlags))
632       Вызывает Writer.WriteValue(TEXT("CustomGuid"), ScriptStruct->GetCustomGuid().ToString())
633       Вызывает Writer.WriteValue(TEXT("StructCppName"), ScriptStruct->GetStructCPPName())
635       Если (const UScriptStruct::ICppStructOps* StructOps = ScriptStruct->GetCppStructOps())
637         Вызывает Writer.WriteObjectStart(TEXT("StructOps"))
638         Вызывает Writer.WriteValue(TEXT("Size"), StructOps->GetSize())
639         Вызывает Writer.WriteValue(TEXT("Alignment"), StructOps->GetAlignment())
641         Объявляет — const UScriptStruct::ICppStructOps::FCapabilities Capabilities = StructOps->GetCapabilities();
642         Вызывает Writer.WriteObjectStart(TEXT("Capabilities"))
643         Вызывает Writer.WriteValue(TEXT("ComputedPropertyFlags"), FindUsedBits(Capabilities.ComputedPropertyFlags))
644         Вызывает Writer.WriteValue(TEXT("HasSerializerObjectReferences"), LexToString(Capabilities.HasSerializerObjectReferences))
646         Вызывает Writer.WriteValue(TEXT("HasNoopConstructor"), Capabilities.HasNoopConstructor)
647         Вызывает Writer.WriteValue(TEXT("HasZeroConstructor"), Capabilities.HasZeroConstructor)
648         Вызывает Writer.WriteValue(TEXT("HasDestructor"), Capabilities.HasDestructor)
649         Вызывает Writer.WriteValue(TEXT("HasSerializer"), Capabilities.HasSerializer)
650         Вызывает Writer.WriteValue(TEXT("HasStructuredSerializer"), Capabilities.HasStructuredSerializer)
651         Вызывает Writer.WriteValue(TEXT("HasPostSerialize"), Capabilities.HasPostSerialize)
652         Вызывает Writer.WriteValue(TEXT("HasNetSerializer"), Capabilities.HasNetSerializer)
653         Вызывает Writer.WriteValue(TEXT("HasNetSharedSerialization"), Capabilities.HasNetSharedSerialization)
654         Вызывает Writer.WriteValue(TEXT("HasNetDeltaSerializer"), Capabilities.HasNetDeltaSerializer)
655         Вызывает Writer.WriteValue(TEXT("HasPostScriptConstruct"), Capabilities.HasPostScriptConstruct)
656         Вызывает Writer.WriteValue(TEXT("IsPlainOldData"), Capabilities.IsPlainOldData)
657         Вызывает Writer.WriteValue(TEXT("IsUECoreType"), Capabilities.IsUECoreType)
658         Вызывает Writer.WriteValue(TEXT("IsUECoreVariant"), Capabilities.IsUECoreVariant)
659         Вызывает Writer.WriteValue(TEXT("HasCopy"), Capabilities.HasCopy)
660         Вызывает Writer.WriteValue(TEXT("HasIdentical"), Capabilities.HasIdentical)
661         Вызывает Writer.WriteValue(TEXT("HasExportTextItem"), Capabilities.HasExportTextItem)
662         Вызывает Writer.WriteValue(TEXT("HasImportTextItem"), Capabilities.HasImportTextItem)
663         Вызывает Writer.WriteValue(TEXT("HasAddStructReferencedObjects"), Capabilities.HasAddStructReferencedObjects)
664         Вызывает Writer.WriteValue(TEXT("HasSerializeFromMismatchedTag"), Capabilities.HasSerializeFromMismatchedTag)
665         Вызывает Writer.WriteValue(TEXT("HasStructuredSerializeFromMismatchedTag"), Capabilities.HasStructuredSerializeFromMismatchedTag)
666         Вызывает Writer.WriteValue(TEXT("HasGetTypeHash"), Capabilities.HasGetTypeHash)
667         Вызывает Writer.WriteValue(TEXT("HasIntrusiveUnsetOptionalState"), Capabilities.HasIntrusiveUnsetOptionalState)
668         Вызывает Writer.WriteValue(TEXT("IsAbstract"), Capabilities.IsAbstract)
669         Вызывает Writer.WriteValue(TEXT("HasFindInnerPropertyInstance"), Capabilities.HasFindInnerPropertyInstance)
670         Вызывает Writer.WriteValue(TEXT("ClearOnFinishDestroy"), Capabilities.ClearOnFinishDestroy)
671         Ветка препроцессора — #if WITH_EDITOR
672           Вызывает Writer.WriteValue(TEXT("HasCanEditChange"), Capabilities.HasCanEditChange)
674         Вызывает Writer.WriteValue(TEXT("HasVisitor"), Capabilities.HasVisitor)
676         Вызывает Writer.WriteObjectEnd()
678         Вызывает Writer.WriteObjectEnd()
681       Если (const UVerseStruct* VerseStruct = Cast<const UVerseStruct>(Struct))
683         Вызывает Writer.WriteObjectStart(TEXT("VerseStruct"))
685         Вызывает Writer.WriteValue(TEXT("VerseClassFlags"), FindUsedBits(VerseStruct->VerseClassFlags))
686         Вызывает Writer.WriteValue(TEXT("QualifiedName"), VerseStruct->QualifiedName)
688         Если (VerseStruct->InitFunction)
690           Вызывает Writer.WriteValue(TEXT("InitFunction"), VerseStruct->InitFunction->GetPathName())
693         Если (VerseStruct->ModuleClass)
695           Вызывает Writer.WriteValue(TEXT("ModuleClass"), VerseStruct->ModuleClass->GetPathName())
698         Вызывает Writer.WriteValue(TEXT("Guid"), VerseStruct->Guid.ToString())
700         Если (VerseStruct->FactoryFunction)
702           Вызывает Writer.WriteValue(TEXT("FactoryFunction"), VerseStruct->FactoryFunction->GetPathName())
705         Если (VerseStruct->OverrideFactoryFunction)
707           Вызывает Writer.WriteValue(TEXT("OverrideFactoryFunction"), VerseStruct->OverrideFactoryFunction->GetPathName())
710         Вызывает Writer.WriteValue(TEXT("ConstructorEffects"), UEnumFlagsToString(VerseStruct->ConstructorEffects))
712         Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
713           Вызывает WriteVerseVClass(TEXT("Class"), VerseStruct->Class, Writer)
714           Вызывает WriteVerseVShape(TEXT("Shape"), VerseStruct->Shape, Writer)
717         Вызывает Writer.WriteObjectEnd()
720       Вызывает Writer.WriteObjectEnd()
722     Иначе
722       Если (const UFunction* Function = Cast<const UFunction>(Struct))
724         Вызывает Writer.WriteObjectStart(TEXT("UFunction"))
726         Вызывает Writer.WriteValue(TEXT("FunctionFlags"), FindUsedBits(Function->FunctionFlags))
727         Вызывает Writer.WriteValue(TEXT("NumParms"), Function->NumParms)
728         Вызывает Writer.WriteValue(TEXT("ParmsSize"), Function->ParmsSize)
729         Вызывает Writer.WriteValue(TEXT("ReturnValueOffset"), Function->ReturnValueOffset)
730         Вызывает Writer.WriteValue(TEXT("RPCId"), Function->RPCId)
731         Вызывает Writer.WriteValue(TEXT("RPCResponseId"), Function->RPCResponseId)
733         Если (Function->FirstPropertyToInit)
735           Вызывает Writer.WriteValue(TEXT("FirstPropertyToInit"), Function->GetFullName())
739         Ветка препроцессора — #if UE_BLUEPRINT_EVENTGRAPH_FASTCALLS
740           Если (Function->EventGraphFunction)
742             Вызывает Writer.WriteValue(TEXT("EventGraphFunction"), Function->EventGraphFunction->GetPathName())
744           Вызывает Writer.WriteValue(TEXT("EventGraphCallOffset"), Function->EventGraphCallOffset)
747         Ветка препроцессора — #if WITH_LIVE_CODING
748           Если (Function->SingletonPtr)
751             Вызывает Writer.WriteValue(TEXT("SingletonPtrEqualsThis"), *Function->SingletonPtr == Function)
754         Объявляет — ANSICHAR NativeFuncName[512] = {0};
755         Если (Function->GetNativeFunc() == nullptr)
757           Вызывает Writer.WriteValue(TEXT("NativeFunc"), TEXT("nullptr"))
759         Иначе
761           Если (FPlatformStackWalk::ProgramCounterToHumanReadableString( 0, uint64(Function->GetNativeFunc()), NativeFuncName, 512, nullptr ))
763             Объявляет — FString NativeFuncString(ANSI_TO_TCHAR(NativeFuncName));
764             Объявляет — TArray<FStringView> NamePartStrings;
765             Вызывает UE::String::ParseTokens(NativeFuncString, TEXT(" "), [&NamePartStrings](FStringView Token) { NamePartStrings.Add(Token); })
767             Если (NamePartStrings.Num() > 1)
770               Вызывает Writer.WriteValue(TEXT("NativeFunc"), NamePartStrings[1])
772             Иначе
774               Вызывает Writer.WriteValue(TEXT("NativeFunc"), NativeFuncString)
777           Иначе
779             Вызывает Writer.WriteValue(TEXT("NativeFunc"), TEXT("Unknown Set Function"))
783         Вызывает Writer.WriteObjectEnd()
785         Если (const USparseDelegateFunction* SparseDelegateFunction = Cast<const USparseDelegateFunction>(Function))
787           Вызывает Writer.WriteObjectStart(TEXT("USparseDelegateFunction"))
788           Вызывает Writer.WriteValue(TEXT("OwningClassName"), SparseDelegateFunction->OwningClassName.ToString())
789           Вызывает Writer.WriteValue(TEXT("DelegateName"), SparseDelegateFunction->DelegateName.ToString())
790           Вызывает Writer.WriteObjectEnd()
793         Если (const UVerseFunction* VerseFunction = Cast<const UVerseFunction>(Function))
795           Вызывает Writer.WriteObjectStart(TEXT("UVerseFunction"))
796           Вызывает Writer.WriteValue(TEXT("AlternateName"), VerseFunction->AlternateName.ToString())
797           Вызывает Writer.WriteValue(TEXT("VerseFunctionFlags"), UEnumFlagsToString(VerseFunction->VerseFunctionFlags))
799           Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
800             Вызывает WriteVerseVFunction(TEXT("Callee"), *VerseFunction->Callee, Writer)
803           Вызывает Writer.WriteObjectEnd()
806       Иначе
806         Если (const UClass* Class = Cast<const UClass>(Struct))
808           Вызывает Writer.WriteObjectStart(TEXT("UClass"))
810           Вызывает Writer.WriteValue(TEXT("bCooked"), Class->bCooked)
811           Вызывает Writer.WriteValue(TEXT("bLayoutChanging"), Class->bLayoutChanging)
812           Вызывает Writer.WriteValue(TEXT("ClassFlags"), FindUsedBits(Class->ClassFlags))
813           Вызывает Writer.WriteValue(TEXT("ClassCastFlags"), FindUsedBits(Class->ClassCastFlags))
815           Если (Class->ClassWithin)
817             Вызывает Writer.WriteValue(TEXT("ClassWithin"), Class->ClassWithin->GetPathName())
820           Вызывает Writer.WriteValue(TEXT("ClassConfigName"), Class->ClassConfigName.ToString())
822           Вызывает WriteSortedObjectHelper( TEXT("ClassReps"), Class->ClassReps, Writer, [](const FRepRecord& Record) { return Record.Property->GetFullName(); }, [&Writer](const FRepRecord& Record) { Writer.WriteValue(TEXT("Index"), Record.Index); } )
836           Объявляет — TArray<FString> NetFields;
837           Перебор — for (const UField* NetField : Class->NetFields)
839             Вызывает NetFields.Add(NetField->GetPathName())
842           Вызывает NetFields.Sort()
843           Вызывает Writer.WriteValue(TEXT("NetFields"), NetFields)
845           Если (const UScriptStruct* SparseClassDataStruct = Class->GetSparseClassDataStruct())
847             Вызывает Writer.WriteValue(TEXT("SparseClassDataStruct"), SparseClassDataStruct->GetPathName())
850           Ветка препроцессора — #if WITH_EDITOR
851             Если (const ICppClassTypeInfo* CppTypeInfo = Class->GetCppTypeInfo())
853               Вызывает Writer.WriteObjectStart(TEXT("CppTypeInfo"))
854               Вызывает Writer.WriteValue(TEXT("IsAbstract"), CppTypeInfo->IsAbstract())
855               Вызывает Writer.WriteObjectEnd()
858           Если (const UVerseClass* VerseClass = Cast<const UVerseClass>(Class))
860             Вызывает Writer.WriteObjectStart(TEXT("UVerseClass"))
862             Вызывает Writer.WriteValue(TEXT("SolClassFlags"), FindUsedBits(VerseClass->SolClassFlags))
864             Вызывает Writer.WriteArrayStart(TEXT("TaskClasses"))
865             Перебор — for (const TObjectPtr<UVerseClass>& TaskClass : VerseClass->TaskClasses)
867               Если (TaskClass)
869                 Вызывает Writer.WriteValue(TaskClass->GetPathName())
871               Иначе
873                 Вызывает Writer.WriteValue(TEXT("null"))
876             Вызывает Writer.WriteArrayEnd()
878             Если (VerseClass->InitInstanceFunction)
880               Вызывает Writer.WriteValue(TEXT("InitInstanceFunction"), VerseClass->InitInstanceFunction->GetPathName())
883             Вызывает Writer.WriteArrayStart(TEXT("PersistentVars"))
884             Перебор — for (const FVersePersistentVar& PersistentVar : VerseClass->PersistentVars)
886               Вызывает Writer.WriteObjectStart()
888               Вызывает Writer.WriteValue(TEXT("Path"), PersistentVar.Path)
889               Вызывает Writer.WriteValue(TEXT("RelativePath"), PersistentVar.RelativePath)
890               Вызывает Writer.WriteValue(TEXT("Property"), PersistentVar.Property.ToString())
892               Вызывает Writer.WriteObjectEnd()
894             Вызывает Writer.WriteArrayEnd()
896             Вызывает Writer.WriteArrayStart(TEXT("SessionVars"))
897             Перебор — for (const FVerseSessionVar& SessionVar : VerseClass->SessionVars)
899               Вызывает Writer.WriteValue(SessionVar.Property.ToString())
901             Вызывает Writer.WriteArrayEnd()
903             Вызывает Writer.WriteObjectStart(TEXT("VarAccessors"))
904             Перебор — for (const TPair<FName, FVerseClassVarAccessors>& Pair : VerseClass->VarAccessors)
906               Вызывает Writer.WriteObjectStart(Pair.Key.ToString())
908               Объявляет — auto WriteFVerseClassVarAccessorKeyValue = [&Writer](const TPair<int, FVerseClassVarAccessor>& AccessorPair) { Writer.WriteObjectStart(FString::Printf(TEXT("%d"), AccessorPair.Key)); if (AccessorPair.Value.Func) { Writer.WriteValue(TEXT("Func"), AccessorPair.Value.Func->GetPathName()); } Writer.WriteValue(TEXT("bIsInstanceMember"), AccessorPair.Value.bIsInstanceMember); Writer.WriteValue(TEXT("bIsFallible"), AccessorPair.Value.bIsFallible); Writer.WriteObjectEnd(); };
922               Вызывает Writer.WriteObjectStart(TEXT("Getters"))
923               Перебор — for (const TPair<int, FVerseClassVarAccessor>& Getter : Pair.Value.Getters)
925                 Вызывает WriteFVerseClassVarAccessorKeyValue(Getter)
927               Вызывает Writer.WriteObjectEnd()
929               Вызывает Writer.WriteObjectStart(TEXT("Setters"))
930               Перебор — for (const TPair<int, FVerseClassVarAccessor>& Setter : Pair.Value.Setters)
932                 Вызывает WriteFVerseClassVarAccessorKeyValue(Setter)
934               Вызывает Writer.WriteObjectEnd()
936               Вызывает Writer.WriteObjectEnd()
938             Вызывает Writer.WriteObjectEnd()
940             Вызывает Writer.WriteValue(TEXT("ConstructorEffects"), UEnumFlagsToString(VerseClass->ConstructorEffects))
941             Вызывает Writer.WriteValue(TEXT("MangledPackageVersePath"), VerseClass->MangledPackageVersePath.ToString())
942             Вызывает Writer.WriteValue(TEXT("PackageRelativeVersePath"), VerseClass->PackageRelativeVersePath)
944             Объявляет — auto WriteNameMap = [&Writer](const TCHAR* ObjectName, const TMap<FName, FName>& NameMap) { if (NameMap.IsEmpty()) { return; } Writer.WriteObjectStart(ObjectName); for (const TPair<FName, FName>& Pair : NameMap) { Writer.WriteValue(Pair.Key.ToString(), Pair.Value.ToString()); } Writer.WriteObjectEnd(); };
959             Вызывает WriteNameMap(TEXT("DisplayNameToUENameFunctionMap"), VerseClass->DisplayNameToUENameFunctionMap)
961             Вызывает Writer.WriteArrayStart(TEXT("DirectInterfaces"))
962             Перебор — for (const TObjectPtr<UVerseClass>& DirectInterface : VerseClass->DirectInterfaces)
964               Если (DirectInterface)
966                 Вызывает Writer.WriteValue(DirectInterface->GetPathName())
968               Иначе
970                 Вызывает Writer.WriteValue(TEXT("null"))
973             Вызывает Writer.WriteArrayEnd()
975             Если (!VerseClass->PropertiesWrittenByInitCDO.IsEmpty())
977               Вызывает Writer.WriteArrayStart(TEXT("PropertiesWrittenByInitCDO"))
978               Перебор — for (const TFieldPath<FProperty>& Path : VerseClass->PropertiesWrittenByInitCDO)
980                 Вызывает Writer.WriteValue(Path.ToString())
982               Вызывает Writer.WriteArrayEnd()
985             Вызывает WriteNameMap(TEXT("FunctionMangledNames"), VerseClass->FunctionMangledNames)
987             Если (!VerseClass->PredictsFunctionNames.IsEmpty())
989               Вызывает Writer.WriteArrayStart(TEXT("PredictsFunctionNames"))
990               Перебор — for (FName Name : VerseClass->PredictsFunctionNames)
992                 Вызывает Writer.WriteValue(Name.ToString())
994               Вызывает Writer.WriteArrayEnd()
997             Ветка препроцессора — #if WITH_VERSE_COMPILER && WITH_EDITORONLY_DATA
998               Вызывает Writer.WriteValue(TEXT("PreviousPathName"), VerseClass->PreviousPathName)
1000             Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1001               Вызывает WriteVerseVClass(TEXT("Class"), VerseClass->Class, Writer)
1002               Вызывает WriteVerseVShape(TEXT("Shape"), VerseClass->Shape, Writer)
1004             Вызывает Writer.WriteObjectEnd()
1007           Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449782"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560102

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 434 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560102(const FName& A, const FName& B)
```

Лямбда AST · строки 434–436

```
434 Захват лямбды — []
435 Возвращает A.Compare(B) < 0
```

<a id="sym-1449783"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560202

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 473 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560202(const TPair<FName, int32>& A, const TPair<FName, int32>& B)
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — []
474 Возвращает A.Value < B.Value
```

<a id="sym-1449784"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560302

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 534 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560302(const FField* Field)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — []
535 Возвращает Field->GetFullName()
```

<a id="sym-1449785"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560402

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 538 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560402(const FField* Field)
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [&Writer]
539 Вызывает WriteFField(Field, Writer)
```

<a id="sym-1449786"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560502

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 765 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560502(FStringView Token)
```

Лямбда AST · строки 765–765

```
765 Захват лямбды — [&NamePartStrings]
765 Вызывает NamePartStrings.Add(Token)
```

<a id="sym-1449787"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560602

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 827 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560602(const FRepRecord& Record)
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — []
828 Возвращает Record.Property->GetFullName()
```

<a id="sym-1449788"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560702

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 831 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560702(const FRepRecord& Record)
```

Лямбда AST · строки 831–833

```
830 Захват лямбды — [&Writer]
832 Вызывает Writer.WriteValue(TEXT("Index"), Record.Index)
```

<a id="sym-1449789"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560802

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 909 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560802(const TPair<int, FVerseClassVarAccessor>& AccessorPair)
```

Лямбда AST · строки 909–920

```
908 Захват лямбды — [&Writer]
910 Вызывает Writer.WriteObjectStart(FString::Printf(TEXT("%d"), AccessorPair.Key))
912 Если (AccessorPair.Value.Func)
914   Вызывает Writer.WriteValue(TEXT("Func"), AccessorPair.Value.Func->GetPathName())
916 Вызывает Writer.WriteValue(TEXT("bIsInstanceMember"), AccessorPair.Value.bIsInstanceMember)
917 Вызывает Writer.WriteValue(TEXT("bIsFallible"), AccessorPair.Value.bIsFallible)
919 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449790"></a>

## UE::JsonUtilities::WriteUField::__anonebdf37560902

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 945 · function

```
UE::JsonUtilities::WriteUField::__anonebdf37560902(const TCHAR* ObjectName, const TMap<FName, FName>& NameMap)
```

Лямбда AST · строки 945–957

```
944 Захват лямбды — [&Writer]
946 Если (NameMap.IsEmpty())
948   Завершает вызов без значения
951 Вызывает Writer.WriteObjectStart(ObjectName)
952 Перебор — for (const TPair<FName, FName>& Pair : NameMap)
954   Вызывает Writer.WriteValue(Pair.Key.ToString(), Pair.Value.ToString())
956 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1449791"></a>

## UE::JsonUtilities::DumpUETypeInformation

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 1013 · function

```
void UE::JsonUtilities::DumpUETypeInformation(const FString & Filename,bool bMonolithic,bool bOnlyCompiledIn)
```

AST · строки 1013–1127

```
1015 Объявляет — TMap<UPackage*, TArray<const UField*>> FieldsByPackage;
1016 Цикл — for (TObjectIterator<UField> It; It; ++It)
1018   Вызывает FieldsByPackage.FindOrAdd(It->GetPackage()).Add(*It)
1023 Объявляет — FString MonolithicOutputString;
1026 Объявляет — FJsonUETypeWriter MonolithicWriter(&MonolithicOutputString);
1028 Вызывает MonolithicWriter.WriteObjectStart()
1030 Вызывает MonolithicWriter.WriteObjectStart(TEXT("UFields"))
1032 Перебор — for (TPair<UPackage*, TArray<const UField*>>& Pair : FieldsByPackage)
1034   Если (bOnlyCompiledIn && !Pair.Key->HasAnyPackageFlags(PKG_CompiledIn))
1036     Переходит к следующей итерации — continue;
1039   Объявляет — FString FileOutputString;
1040   Объявляет — FJsonUETypeWriter PackageWriter(&FileOutputString);
1042   Объявляет — FJsonUETypeWriter& Writer = bMonolithic ? MonolithicWriter : PackageWriter;
1044   Если (bMonolithic)
1046     Вызывает Writer.WriteObjectStart(Pair.Key->GetName())
1048   Иначе
1050     Вызывает Writer.WriteObjectStart()
1053   Объявляет — TArray<const UField*>& AllFields = Pair.Value;
1055   Вызывает AllFields.Sort([](const UField& A, const UField& B){ return A.GetPathName().Compare(B.GetPathName()) < 0; })
1059   Перебор — for (const UField* Field : AllFields)
1061     Вызывает Writer.WriteObjectStart(*Field->GetPathName())
1062     Вызывает WriteUField(Field, Writer)
1063     Вызывает Writer.WriteObjectEnd()
1066   Вызывает Writer.WriteObjectEnd()
1068   Если (!bMonolithic)
1070     Вызывает PackageWriter.Close()
1071     Объявляет — FString DumpFilename = FPaths::ProjectSavedDir() / Filename / FString::Printf(TEXT("%s.json"), *Pair.Key->GetPathName());
1072     Вызывает FFileHelper::SaveStringToFile(FileOutputString, *DumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
1076 Вызывает MonolithicWriter.WriteObjectEnd()
1081 Объявляет — FString FileOutputString;
1082 Объявляет — FJsonUETypeWriter SplitWriter(&FileOutputString);
1084 Объявляет — FJsonUETypeWriter& Writer = bMonolithic ? MonolithicWriter : SplitWriter;
1086 Если (bMonolithic)
1088   Вызывает Writer.WriteObjectStart(TEXT("FFieldClasses"))
1090 Иначе
1092   Вызывает Writer.WriteObjectStart()
1095 Объявляет — TArray<FFieldClass*> FieldClasses = FFieldClass::GetAllFieldClasses();
1096 Вызывает FieldClasses.Sort([](FFieldClass& A, FFieldClass& B) { return A.GetName().Compare(B.GetName()) < 0; })
1101 Перебор — for (FFieldClass* FieldClass : FieldClasses)
1103   Вызывает Writer.WriteObjectStart(FieldClass->GetName())
1104   Вызывает WriteFFieldClass(*FieldClass, Writer)
1105   Вызывает Writer.WriteObjectEnd()
1108 Вызывает Writer.WriteObjectEnd()
1110 Если (!bMonolithic)
1112   Вызывает SplitWriter.Close()
1113   Объявляет — FString DumpFilename = FPaths::ProjectSavedDir() / Filename / TEXT("FieldClasses.json");
1114   Вызывает FFileHelper::SaveStringToFile(FileOutputString, *DumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
1118 Вызывает MonolithicWriter.WriteObjectEnd()
1119 Вызывает MonolithicWriter.Close()
1122 Если (bMonolithic)
1124   Объявляет — FString DumpFilename = FPaths::ProjectSavedDir() / Filename;
1125   Вызывает FFileHelper::SaveStringToFile(MonolithicOutputString, *DumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-1449792"></a>

## UE::JsonUtilities::DumpUETypeInformation::__anonebdf37560a02

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 1055 · function

```
UE::JsonUtilities::DumpUETypeInformation::__anonebdf37560a02(const UField& A, const UField& B)
```

Лямбда AST · строки 1055–1057

```
1055 Захват лямбды — []
1056 Возвращает A.GetPathName().Compare(B.GetPathName()) < 0
```

<a id="sym-1449793"></a>

## UE::JsonUtilities::DumpUETypeInformation::__anonebdf37560b02

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 1097 · function

```
UE::JsonUtilities::DumpUETypeInformation::__anonebdf37560b02(FFieldClass& A, FFieldClass& B)
```

Лямбда AST · строки 1097–1099

```
1096 Захват лямбды — []
1098 Возвращает A.GetName().Compare(B.GetName()) < 0
```

<a id="sym-1449794"></a>

## UE::JsonUtilities::__anonebdf37560c02

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 1133 · function

```
UE::JsonUtilities::__anonebdf37560c02(const TArray<FString>& Args )
```

Лямбда AST · строки 1133–1146

```
1132 Захват лямбды — []
1134 Если (Args.Num() == 0)
1136   Завершает вызов без значения
1139 Объявляет — bool bOnlyCompiledIn = false;
1140 Если (Args.Num() > 1)
1142   Вызывает LexFromString(bOnlyCompiledIn, *Args[1])
1145 Вызывает DumpUETypeInformation(Args[0], true, bOnlyCompiledIn)
```

<a id="sym-1449795"></a>

## UE::JsonUtilities::__anonebdf37560d02

Source/Runtime/JsonUtilities/Private/JsonUClassExporter.cpp, строка 1153 · function

```
UE::JsonUtilities::__anonebdf37560d02(const TArray<FString>& Args )
```

Лямбда AST · строки 1153–1166

```
1152 Захват лямбды — []
1154 Если (Args.Num() == 0)
1156   Завершает вызов без значения
1159 Объявляет — bool bOnlyCompiledIn = false;
1160 Если (Args.Num() > 1)
1162   Вызывает LexFromString(bOnlyCompiledIn, *Args[1])
1165 Вызывает DumpUETypeInformation(Args[0], false, bOnlyCompiledIn)
```

<a id="sym-1449796"></a>

## IJsonUtilitiesModularFeature::IJsonUtilitiesModularFeature

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.cpp, строка 7 · function

```
IJsonUtilitiesModularFeature::IJsonUtilitiesModularFeature()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1449797"></a>

## IJsonUtilitiesModularFeature::Get

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.cpp, строка 11 · function

```
IJsonUtilitiesModularFeature * IJsonUtilitiesModularFeature::Get()
```

AST · строки 11–18

```
14 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
15 Возвращает (ModularFeatures.IsModularFeatureAvailable(Name) ? &ModularFeatures.GetModularFeature<IJsonUtilitiesModularFeature>(Name) : nullptr)
```

<a id="sym-1449798"></a>

## IJsonUtilitiesModularFeature::IJsonUtilitiesModularFeature

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.h, строка 21 · prototype

```
IJsonUtilitiesModularFeature::IJsonUtilitiesModularFeature()
```

[Разбор связанной реализации](symbols-1450.md#sym-1449796)

<a id="sym-1449799"></a>

## IJsonUtilitiesModularFeature::~IJsonUtilitiesModularFeature

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.h, строка 22 · prototype

```
IJsonUtilitiesModularFeature::~IJsonUtilitiesModularFeature()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449800"></a>

## IJsonUtilitiesModularFeature::Get

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.h, строка 24 · prototype

```
IJsonUtilitiesModularFeature * IJsonUtilitiesModularFeature::Get()
```

[Разбор связанной реализации](symbols-1450.md#sym-1449797)

<a id="sym-1449801"></a>

## IJsonUtilitiesModularFeature::FPropertyToJsonSchemaMetadata

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.h, строка 27 · prototype

```
FJsonSchemaEditorMetadata IJsonUtilitiesModularFeature::FPropertyToJsonSchemaMetadata(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449802"></a>

## IJsonUtilitiesModularFeature::UStructToJsonSchemaMetadata

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModularFeature.h, строка 30 · prototype

```
FJsonSchemaEditorMetadata IJsonUtilitiesModularFeature::UStructToJsonSchemaMetadata(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449803"></a>

## IMPLEMENT_MODULE

Source/Runtime/JsonUtilities/Private/JsonUtilitiesModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,JsonUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1449804"></a>

## FJsonDomBuilder::FObject::FObject

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 38 · function

```
FJsonDomBuilder::FObject::FObject()
```

AST · строки 38–41

```
39 Инициализирует — : Object(MakeShared<FJsonObject>())
40 Пустое тело функции.
```

<a id="sym-1449805"></a>

## FJsonDomBuilder::FObject::FObject

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 43 · function

```
FJsonDomBuilder::FObject::FObject(TSharedPtr<FJsonObject> InObject)
```

AST · строки 43–46

```
44 Инициализирует — : Object(InObject.ToSharedRef())
45 Пустое тело функции.
```

<a id="sym-1449806"></a>

## FJsonDomBuilder::FObject::FObject

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 48 · function

```
FJsonDomBuilder::FObject::FObject(TSharedRef<FJsonObject> InObject)
```

AST · строки 48–51

```
49 Инициализирует — : Object(InObject)
50 Пустое тело функции.
```

<a id="sym-1449807"></a>

## FJsonDomBuilder::FObject::AsJsonValue

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 53 · function

```
TSharedRef<FJsonValueObject> FJsonDomBuilder::FObject::AsJsonValue() const
```

AST · строки 53–56

```
55 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1449808"></a>

## FJsonDomBuilder::FObject::AsJsonObject

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 58 · function

```
TSharedRef<FJsonObject> FJsonDomBuilder::FObject::AsJsonObject() const
```

AST · строки 58–61

```
60 Возвращает Object
```

<a id="sym-1449809"></a>

## FJsonDomBuilder::FObject::ToString

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 64 · function

```
FString FJsonDomBuilder::FObject::ToString() const
```

AST · строки 64–70

```
66 Объявляет — FString Result;
67 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TPrintPolicy<TCHAR>>::Create(&Result);
68 Вызывает FJsonSerializer::Serialize(Object, JsonWriter)
69 Возвращает Result
```

<a id="sym-1449810"></a>

## FJsonDomBuilder::FObject::ToUtf8String

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 73 · function

```
FUtf8String FJsonDomBuilder::FObject::ToUtf8String() const
```

AST · строки 73–79

```
75 Объявляет — FUtf8String Result;
76 Объявляет — auto JsonWriter = TJsonWriterFactory<UTF8CHAR, TPrintPolicy<UTF8CHAR>>::Create(&Result);
77 Вызывает FJsonSerializer::Serialize(Object, JsonWriter)
78 Возвращает Result
```

<a id="sym-1449811"></a>

## FJsonDomBuilder::FObject::Num

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 81 · function

```
int FJsonDomBuilder::FObject::Num() const
```

Возвращает результат Object->Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Object->Values.Num()
```

<a id="sym-1449812"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 86 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,const FArray & Arr)
```

Границы Ctags · строки 86–86

```
86 Вызывает Object->SetField(Key, Arr.AsJsonValue())
86 Возвращает *this
```

<a id="sym-1449813"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 87 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,const FObject & Obj)
```

Границы Ctags · строки 87–87

```
87 Вызывает Object->SetField(Key, Obj.AsJsonValue())
87 Возвращает *this
```

<a id="sym-1449814"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 91 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,const StringType & Str)
```

Границы Ctags · строки 91–91

```
91 Вызывает Object->SetField(Key, MakeShared<FJsonValueString>(FString(Str)))
91 Возвращает *this
```

<a id="sym-1449815"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 95 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,NumberType Number)
```

Границы Ctags · строки 95–95

```
95 Вызывает Object->SetField(Key, MakeShared<FJsonValueNumber>(Number))
95 Возвращает *this
```

<a id="sym-1449816"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 99 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,BoolType Boolean)
```

Границы Ctags · строки 99–99

```
99 Вызывает Object->SetField(Key, MakeShared<FJsonValueBoolean>(Boolean))
99 Возвращает *this
```

<a id="sym-1449817"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 101 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,TYPE_OF_NULLPTR)
```

Границы Ctags · строки 101–101

```
101 Вызывает Object->SetField(Key, MakeShared<FJsonValueNull>())
101 Возвращает *this
```

<a id="sym-1449818"></a>

## FJsonDomBuilder::FObject::Set

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 103 · function

```
FObject & FJsonDomBuilder::FObject::Set(const FString & Key,TSharedPtr<FJsonValue> Value)
```

Границы Ctags · строки 103–103

```
103 Вызывает Object->SetField(Key, Value ? Value : MakeShared<FJsonValueNull>())
103 Возвращает *this
```

<a id="sym-1449819"></a>

## FJsonDomBuilder::FObject::CopyIf

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 105 · function

```
void FJsonDomBuilder::FObject::CopyIf(const FJsonObject & Src,TFunctionRef<bool (const FJsonObject::FStringType &,const FJsonValue &)> Pred)
```

AST · строки 105–114

```
107 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& KV: Src.Values)
109   Если (ensure(KV.Value) && Pred(KV.Key, *KV.Value))
111     Вызывает Object->SetField(KV.Key, KV.Value)
```

<a id="sym-1449820"></a>

## FJsonDomBuilder::FArray::AsJsonValue

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 123 · function

```
TSharedRef<FJsonValueArray> FJsonDomBuilder::FArray::AsJsonValue() const
```

AST · строки 123–126

```
125 Возвращает MakeShared<FJsonValueArray>(Array)
```

<a id="sym-1449821"></a>

## FJsonDomBuilder::FArray::ToString

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 129 · function

```
FString FJsonDomBuilder::FArray::ToString() const
```

AST · строки 129–135

```
131 Объявляет — FString Result;
132 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TPrintPolicy<TCHAR>>::Create(&Result);
133 Вызывает FJsonSerializer::Serialize(Array, JsonWriter)
134 Возвращает Result
```

<a id="sym-1449822"></a>

## FJsonDomBuilder::FArray::ToUtf8String

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 138 · function

```
FUtf8String FJsonDomBuilder::FArray::ToUtf8String() const
```

AST · строки 138–144

```
140 Объявляет — FUtf8String Result;
141 Объявляет — auto JsonWriter = TJsonWriterFactory<UTF8CHAR, TPrintPolicy<UTF8CHAR>>::Create(&Result);
142 Вызывает FJsonSerializer::Serialize(Array, JsonWriter)
143 Возвращает Result
```

<a id="sym-1449823"></a>

## FJsonDomBuilder::FArray::Num

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 146 · function

```
int FJsonDomBuilder::FArray::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Array.Num()
```

<a id="sym-1449824"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 151 · function

```
FArray & FJsonDomBuilder::FArray::Add(const FArray & Arr)
```

Границы Ctags · строки 151–151

```
151 Вызывает Array.Emplace(Arr.AsJsonValue())
151 Возвращает *this
```

<a id="sym-1449825"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 152 · function

```
FArray & FJsonDomBuilder::FArray::Add(const FObject & Obj)
```

Границы Ctags · строки 152–152

```
152 Вызывает Array.Emplace(Obj.AsJsonValue())
152 Возвращает *this
```

<a id="sym-1449826"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 156 · function

```
FArray & FJsonDomBuilder::FArray::Add(const StringType & Str)
```

Границы Ctags · строки 156–156

```
156 Вызывает Array.Emplace(MakeShared<FJsonValueString>(FString(Str)))
156 Возвращает *this
```

<a id="sym-1449827"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 160 · function

```
FArray & FJsonDomBuilder::FArray::Add(NumberType Number)
```

Границы Ctags · строки 160–160

```
160 Вызывает Array.Emplace(MakeShared<FJsonValueNumber>(Number))
160 Возвращает *this
```

<a id="sym-1449828"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 164 · function

```
FArray & FJsonDomBuilder::FArray::Add(BoolType Boolean)
```

Границы Ctags · строки 164–164

```
164 Вызывает Array.Emplace(MakeShared<FJsonValueBoolean>(Boolean))
164 Возвращает *this
```

<a id="sym-1449829"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 165 · function

```
FArray & FJsonDomBuilder::FArray::Add(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 165–165

```
165 Вызывает Array.Emplace(MakeShared<FJsonValueNull>())
165 Возвращает *this
```

<a id="sym-1449830"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 167 · function

```
FArray & FJsonDomBuilder::FArray::Add(TSharedPtr<FJsonValue> Value)
```

Границы Ctags · строки 167–167

```
167 Вызывает Array.Emplace(Value)
167 Возвращает *this
```

<a id="sym-1449831"></a>

## FJsonDomBuilder::FArray::Add

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 172 · function

```
FArray & FJsonDomBuilder::FArray::Add(ValueType &&...Value)
```

Границы Ctags · строки 172–178

```
175 Объявляет — int Temp[] = {0, (Add(Forward<ValueType>(Value)), 0)...};
176 Операция — (void)Temp
177 Возвращает *this
```

<a id="sym-1449832"></a>

## FJsonDomBuilder::FArray::CopyIf

Source/Runtime/JsonUtilities/Public/JsonDomBuilder.h, строка 180 · function

```
void FJsonDomBuilder::FArray::CopyIf(const TArray<TSharedPtr<FJsonValue>> & Src,TFunctionRef<bool (const FJsonValue &)> Pred)
```

AST · строки 180–189

```
182 Перебор — for (const TSharedPtr<FJsonValue>& Value: Src)
184   Если (ensure(Value) && Pred(*Value))
186     Вызывает Array.Emplace(Value)
```

<a id="sym-1449833"></a>

## FJsonObjectConverter::StandardizeCase

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 63 · prototype

```
FString FJsonObjectConverter::StandardizeCase(const FString & StringIn)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449679)

Комментарий исходника

```
FName case insensitivity can make the casing of UPROPERTIES unpredictable. Attempt to standardize output.
See StandardizeCaseInPlace() for an in-place equivalent.
```

<a id="sym-1449834"></a>

## FJsonObjectConverter::StandardizeCaseInPlace

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 65 · prototype

```
void FJsonObjectConverter::StandardizeCaseInPlace(FString & String)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449680)

<a id="sym-1449835"></a>

## FJsonObjectConverter::GetTextFromObject

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 68 · prototype

```
bool FJsonObjectConverter::GetTextFromObject(const TSharedRef<FJsonObject> & Obj,FText & TextOut)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449692)

Комментарий исходника

```
Parse an FText from a json object (assumed to be of the form where keys are culture codes and values are strings)
```

<a id="sym-1449836"></a>

## FJsonObjectConverter::GetTextFromField

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 71 · prototype

```
bool FJsonObjectConverter::GetTextFromField(const FString & FieldName,const TSharedPtr<FJsonValue> & FieldValue,FText & TextOut)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449701)

Комментарий исходника

```
Convert a Json value to text (takes some hints from the value name)
```

<a id="sym-1449837"></a>

## FJsonObjectConverter::UStructToJsonObject

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 101 · function

```
TSharedPtr<FJsonObject> FJsonObjectConverter::UStructToJsonObject(const InStructType & InStruct,int64 CheckFlags=0,int64 SkipFlags=0,const CustomExportCallback * ExportCb=nullptr)
```

AST · строки 101–109

```
103 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
104 Если (UStructToJsonObject(InStructType::StaticStruct(), &InStruct, JsonObject, CheckFlags, SkipFlags, ExportCb))
106   Возвращает JsonObject
108 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-1449838"></a>

## FJsonObjectConverter::UStructToJsonObject

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 124 · prototype

```
bool FJsonObjectConverter::UStructToJsonObject(const UStruct * StructDefinition,const void * Struct,TSharedRef<FJsonObject> OutJsonObject,int64 CheckFlags=0,int64 SkipFlags=0,const CustomExportCallback * ExportCb=nullptr,EJsonObjectConversionFlags ConversionFlags=EJsonObjectConversionFlags::None)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449688)

Комментарий исходника

```
Converts from a UStruct to a Json Object, using exportText

@param StructDefinition UStruct definition that is looked over for properties
@param Struct The UStruct instance to copy out of
@param OutJsonObject Json Object to be filled in with data from the ustruct
@param CheckFlags Only convert properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags Skip properties that match any of these flags
@param ExportCb Optional callback to override export behavior, if this returns null it will fallback to the default
@param ConversionFlags Bitwise flags to customize the conversion behavior

@return False if any properties failed to write
```

<a id="sym-1449839"></a>

## FJsonObjectConverter::UStructToJsonObjectString

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 140 · prototype

```
bool FJsonObjectConverter::UStructToJsonObjectString(const UStruct * StructDefinition,const void * Struct,FString & OutJsonString,int64 CheckFlags=0,int64 SkipFlags=0,int32 Indent=0,const CustomExportCallback * ExportCb=nullptr,bool bPrettyPrint=true)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449691)

Комментарий исходника

```
Converts from a UStruct to a json string containing an object, using exportText

@param StructDefinition UStruct definition that is looked over for properties
@param Struct The UStruct instance to copy out of
@param JsonObject Json Object to be filled in with data from the ustruct
@param CheckFlags Only convert properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags Skip properties that match any of these flags
@param Indent How many tabs to add to the json serializer
@param ExportCb Optional callback to override export behavior, if this returns null it will fallback to the default
@param bPrettyPrint Option to use pretty print (e.g., adds line endings) or condensed print

@return False if any properties failed to write
```

<a id="sym-1449840"></a>

## FJsonObjectConverter::UStructToJsonObjectString

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 156 · function

```
bool FJsonObjectConverter::UStructToJsonObjectString(const InStructType & InStruct,FString & OutJsonString,int64 CheckFlags=0,int64 SkipFlags=0,int32 Indent=0,const CustomExportCallback * ExportCb=nullptr,bool bPrettyPrint=true)
```

AST · строки 156–166

```
158 Если (TModels<CStaticClassProvider, InStructType>::Value)
160   Возвращает UStructToJsonObjectString(InStructType::StaticClass(), &InStruct, OutJsonString, CheckFlags, SkipFlags, Indent, ExportCb, bPrettyPrint)
162 Иначе
164   Возвращает UStructToJsonObjectString(InStructType::StaticStruct(), &InStruct, OutJsonString, CheckFlags, SkipFlags, Indent, ExportCb, bPrettyPrint)
```

<a id="sym-1449841"></a>

## FJsonObjectConverter::UStructToFormattedJsonObjectString

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 172 · function

```
bool FJsonObjectConverter::UStructToFormattedJsonObjectString(const UStruct * StructDefinition,const void * Struct,FString & OutJsonString,int64 CheckFlags=0,int64 SkipFlags=0,int32 Indent=0,const CustomExportCallback * ExportCb=nullptr,EJsonObjectConversionFlags ConversionFlags=EJsonObjectConversionFlags::None)
```

AST · строки 172–192

```
174 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
175 Если (UStructToJsonObject(StructDefinition, Struct, JsonObject, CheckFlags, SkipFlags, ExportCb, ConversionFlags))
177   Объявляет — TSharedRef<TJsonWriter<CharType, PrintPolicy<CharType>>> JsonWriter = TJsonWriterFactory<CharType, PrintPolicy<CharType>>::Create(&OutJsonString, Indent);
179   Если (FJsonSerializer::Serialize(JsonObject, JsonWriter))
181     Вызывает JsonWriter->Close()
182     Возвращает true
184   Иначе
186     Вызывает UE_LOGF(LogJson, Warning, "UStructToFormattedObjectString - Unable to write out json")
187     Вызывает JsonWriter->Close()
191 Возвращает false
```

<a id="sym-1449842"></a>

## FJsonObjectConverter::UStructToJsonAttributes

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 207 · prototype

```
bool FJsonObjectConverter::UStructToJsonAttributes(const UStruct * StructDefinition,const void * Struct,TSharedRef<FJsonObject> OutJsonObject,int64 CheckFlags=0,int64 SkipFlags=0,const CustomExportCallback * ExportCb=nullptr,EJsonObjectConversionFlags ConversionFlags=EJsonObjectConversionFlags::None)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449689)

Комментарий исходника

```
Converts from a UStruct to a set of json attributes (possibly from within a JsonObject)

@param StructDefinition UStruct definition that is looked over for properties
@param Struct The UStruct instance to copy out of
@param OutJsonAttributes Map of attributes to copy in to
@param CheckFlags Only convert properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags Skip properties that match any of these flags
@param ExportCb Optional callback to override export behavior, if this returns null it will fallback to the default
@param ConversionFlags Bitwise flags to customize the conversion behavior

@return False if any properties failed to write
```

<a id="sym-1449843"></a>

## FJsonObjectConverter::UPropertyToJsonValue

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 221 · prototype

```
TSharedPtr<FJsonValue> FJsonObjectConverter::UPropertyToJsonValue(FProperty * Property,const void * Value,int64 CheckFlags=0,int64 SkipFlags=0,const CustomExportCallback * ExportCb=nullptr,FProperty * OuterProperty=nullptr,EJsonObjectConversionFlags ConversionFlags=EJsonObjectConversionFlags::None)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449687)

Комментарий исходника

```
Converts from a FProperty to a Json Value using exportText

@param Property			The property to export
@param Value				Pointer to the value of the property
@param CheckFlags		Only convert properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags			Skip properties that match any of these flags
@param ExportCb Optional callback to override export behavior, if this returns null it will fallback to the default
@param OuterProperty		If applicable, the Array/Set/Map Property that contains this property
@param ConversionFlags	Bitwise flags to customize the conversion behavior

@return					The constructed JsonValue from the property
```

<a id="sym-1449844"></a>

## FJsonObjectConverter::JsonObjectToUStruct

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 239 · prototype

```
bool FJsonObjectConverter::JsonObjectToUStruct(const TSharedRef<FJsonObject> & JsonObject,const UStruct * StructDefinition,void * OutStruct,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449699)

Комментарий исходника

```
Converts from a Json Object to a UStruct, using importText

@param JsonObject Json Object to copy data out of
@param StructDefinition UStruct definition that is looked over for properties
@param OutStruct The UStruct instance to copy in to
@param CheckFlags Only convert properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags Skip properties that match any of these flags
@param bStrictMode Whether to strictly check the json attributes
@param OutFailReason Reason of the failure if any
@param ImportCb Optional callback to override import behaviour, if this returns false it will fallback to the default

@return False if any properties matched but failed to deserialize
```

<a id="sym-1449845"></a>

## FJsonObjectConverter::JsonObjectToUStruct

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 255 · function

```
bool FJsonObjectConverter::JsonObjectToUStruct(const TSharedRef<FJsonObject> & JsonObject,OutStructType * OutStruct,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

AST · строки 255–265

```
257 Если (TModels<CStaticClassProvider, OutStructType>::Value)
259   Возвращает JsonObjectToUStruct(JsonObject, OutStructType::StaticClass(), OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
261 Иначе
263   Возвращает JsonObjectToUStruct(JsonObject, OutStructType::StaticStruct(), OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb)
```

<a id="sym-1449846"></a>

## FJsonObjectConverter::JsonAttributesToUStruct

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 281 · prototype

```
bool FJsonObjectConverter::JsonAttributesToUStruct(const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & JsonAttributes,const UStruct * StructDefinition,void * OutStruct,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449700)

Комментарий исходника

```
Converts a set of json attributes (possibly from within a JsonObject) to a UStruct, using importText

@param JsonAttributes Json Object to copy data out of
@param StructDefinition UStruct definition that is looked over for properties
@param OutStruct The UStruct instance to copy in to
@param CheckFlags Only convert properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags Skip properties that match any of these flags
@param bStrictMode Whether to strictly check the json attributes
@param OutFailReason Reason of the failure if any
@param ImportCb Optional callback to override import behaviour, if this returns false it will fallback to the default

@return False if any properties matched but failed to deserialize
```

<a id="sym-1449847"></a>

## FJsonObjectConverter::JsonValueToUProperty

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 297 · prototype

```
bool FJsonObjectConverter::JsonValueToUProperty(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * OutValue,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449698)

Комментарий исходника

```
Converts a single JsonValue to the corresponding FProperty (this may recurse if the property is a UStruct for instance).

@param JsonValue The value to assign to this property
@param Property The FProperty definition of the property we're setting.
@param OutValue Pointer to the property instance to be modified.
@param CheckFlags Only convert sub-properties that match at least one of these flags. If 0 check all properties.
@param SkipFlags Skip sub-properties that match any of these flags
@param bStrictMode Whether to strictly check the json attributes
@param OutFailReason Reason of the failure if any
@param ImportCb Optional callback to override import behaviour, if this returns false it will fallback to the default

@return False if the property failed to serialize
```

<a id="sym-1449848"></a>

## FJsonObjectConverter::JsonObjectStringToUStruct

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 313 · function

```
bool FJsonObjectConverter::JsonObjectStringToUStruct(const FString & JsonString,OutStructType * OutStruct,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

AST · строки 313–336

```
315 Объявляет — TSharedPtr<FJsonObject> JsonObject;
316 Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(JsonString);
317 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
319   Вызывает UE_LOGF(LogJson, Warning, "JsonObjectStringToUStruct - Unable to parse. json=[%ls]", *JsonString)
320   Если (OutFailReason)
322     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailJsonObjectDeserialize", "JsonObjectStringToUStruct - Unable to parse. json=[{0}]"), FText::FromString(*JsonString))
324   Возвращает false
326 Если (!FJsonObjectConverter::JsonObjectToUStruct(JsonObject.ToSharedRef(), OutStruct, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb))
328   Вызывает UE_LOGF(LogJson, Warning, "JsonObjectStringToUStruct - Unable to deserialize. json=[%ls]", *JsonString)
329   Если (OutFailReason)
331     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailJsonObjectConversion", "JsonObjectStringToUStruct - Unable to deserialize. json=[{0}]\n{1}"), FText::FromString(*JsonString), *OutFailReason)
333   Возвращает false
335 Возвращает true
```

<a id="sym-1449849"></a>

## FJsonObjectConverter::JsonArrayStringToUStruct

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 352 · function

```
bool FJsonObjectConverter::JsonArrayStringToUStruct(const FString & JsonString,TArray<OutStructType> * OutStructArray,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

AST · строки 352–375

```
354 Объявляет — TArray<TSharedPtr<FJsonValue> > JsonArray;
355 Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(JsonString);
356 Если (!FJsonSerializer::Deserialize(JsonReader, JsonArray))
358   Вызывает UE_LOGF(LogJson, Warning, "JsonArrayStringToUStruct - Unable to parse. json=[%ls]", *JsonString)
359   Если (OutFailReason)
361     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailJsonArrayDeserialize", "JsonArrayStringToUStruct - Unable to parse. json=[{0}]"), FText::FromString(*JsonString))
363   Возвращает false
365 Если (!JsonArrayToUStruct(JsonArray, OutStructArray, CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb))
367   Вызывает UE_LOGF(LogJson, Warning, "JsonArrayStringToUStruct - Error parsing one of the elements. json=[%ls]", *JsonString)
368   Если (OutFailReason)
370     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailJsonArrayConversion", "JsonArrayStringToUStruct - Error parsing one of the elements. json=[{0}]\n{1}"), FText::FromString(*JsonString), *OutFailReason)
372   Возвращает false
374 Возвращает true
```

<a id="sym-1449850"></a>

## FJsonObjectConverter::JsonArrayToUStruct

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 391 · function

```
bool FJsonObjectConverter::JsonArrayToUStruct(const TArray<TSharedPtr<FJsonValue>> & JsonArray,TArray<OutStructType> * OutStructArray,int64 CheckFlags=0,int64 SkipFlags=0,const bool bStrictMode=false,FText * OutFailReason=nullptr,const CustomImportCallback * ImportCb=nullptr)
```

AST · строки 391–417

```
393 Вызывает OutStructArray->SetNum(JsonArray.Num())
394 Цикл — for (int32 i = 0; i < JsonArray.Num(); ++i)
396   Объявляет — const auto& Value = JsonArray[i];
397   Если (Value->Type != EJson::Object)
399     Вызывает UE_LOGF(LogJson, Warning, "JsonArrayToUStruct - Array element [%i] was not an object.", i)
400     Если (OutFailReason)
402       Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailJsonArrayElementObject", "JsonArrayToUStruct - Array element [{0}] was not an object."), i)
404     Возвращает false
406   Если (!FJsonObjectConverter::JsonObjectToUStruct(Value->AsObject().ToSharedRef(), OutStructType::StaticStruct(), &(*OutStructArray)[i], CheckFlags, SkipFlags, bStrictMode, OutFailReason, ImportCb))
408     Вызывает UE_LOGF(LogJson, Warning, "JsonArrayToUStruct - Unable to convert element [%i].", i)
409     Если (OutFailReason)
411       Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailJsonArrayElementConversion", "JsonArrayToUStruct - Unable to convert element [{0}].\n{1}"), i, *OutFailReason)
413     Возвращает false
416 Возвращает true
```

<a id="sym-1449851"></a>

## FJsonObjectConverter::ParseTextArgumentsFromJson

Source/Runtime/JsonUtilities/Public/JsonObjectConverter.h, строка 423 · prototype

```
FFormatNamedArguments FJsonObjectConverter::ParseTextArgumentsFromJson(const TSharedPtr<const FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449702)

Комментарий исходника

```
Parses text arguments from Json into a map
@param JsonObject Object to parse arguments from
```

<a id="sym-1449852"></a>

## FJsonObjectStructInterfaceRegistry::RegisterStructConverter

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 13 · prototype

```
void FJsonObjectStructInterfaceRegistry::RegisterStructConverter(const UScriptStruct * ScriptStruct,const IJsonObjectStructConverter * ConverterInterface)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449704)

<a id="sym-1449853"></a>

## FJsonObjectStructInterfaceRegistry::UnregisterStructConverter

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 14 · prototype

```
void FJsonObjectStructInterfaceRegistry::UnregisterStructConverter(const UScriptStruct * ScriptStruct)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449705)

<a id="sym-1449854"></a>

## FJsonObjectStructInterfaceRegistry::HasStructConverterRegistered

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 17 · prototype

```
bool FJsonObjectStructInterfaceRegistry::HasStructConverterRegistered(const UScriptStruct * ScriptStruct)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449706)

Комментарий исходника

```
Return whether or not a struct converter has been registered for this ScriptStruct
```

<a id="sym-1449855"></a>

## IJsonObjectStructConverter::ConvertToJson

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 48 · prototype

```
EJsonObjectConvertResult IJsonObjectStructConverter::ConvertToJson(const void * StructMemory,TSharedPtr<FJsonObject> & OutJsonObject) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449856"></a>

## IJsonObjectStructConverter::ConvertFromJson

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 56 · prototype

```
EJsonObjectConvertResult IJsonObjectStructConverter::ConvertFromJson(void * StructMemory,const TSharedPtr<FJsonObject> & InJsonObject) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1449857"></a>

## IJsonObjectStructConverter::~IJsonObjectStructConverter

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 60 · prototype

```
IJsonObjectStructConverter::~IJsonObjectStructConverter()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449858"></a>

## TImplementsJsonObjectStructConverter::TImplementsJsonObjectStructConverter

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 83 · function

```
TImplementsJsonObjectStructConverter::TImplementsJsonObjectStructConverter()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1449859"></a>

## TImplementsJsonObjectStructConverter::ConvertToJson

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 85 · function

```
EJsonObjectConvertResult TImplementsJsonObjectStructConverter::ConvertToJson(const void * StructMemory,TSharedPtr<FJsonObject> & OutJsonObject) const
```

AST · строки 85–88

```
87 Возвращает static_cast<const StructType*>(StructMemory)->ConvertToJson(OutJsonObject)
```

<a id="sym-1449860"></a>

## TImplementsJsonObjectStructConverter::ConvertFromJson

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 90 · function

```
EJsonObjectConvertResult TImplementsJsonObjectStructConverter::ConvertFromJson(void * StructMemory,const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 90–93

```
92 Возвращает static_cast<StructType*>(StructMemory)->ConvertFromJson(InJsonObject)
```

<a id="sym-1449861"></a>

## UE::Json::Private::GetStructConverterInterface

Source/Runtime/JsonUtilities/Public/JsonObjectStructInterface.h, строка 99 · prototype

```
const struct IJsonObjectStructConverter * UE::Json::Private::GetStructConverterInterface(const UScriptStruct * ScriptStruct)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449707)

<a id="sym-1449862"></a>

## FJsonObjectWrapper::GENERATED_USTRUCT_BODY

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 24 · prototype

```
FJsonObjectWrapper::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1449863"></a>

## FJsonObjectWrapper::ImportTextItem

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 34 · prototype

```
bool FJsonObjectWrapper::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449709)

<a id="sym-1449864"></a>

## FJsonObjectWrapper::ExportTextItem

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 35 · prototype

```
bool FJsonObjectWrapper::ExportTextItem(FString & ValueStr,FJsonObjectWrapper const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449710)

<a id="sym-1449865"></a>

## FJsonObjectWrapper::PostSerialize

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 36 · prototype

```
void FJsonObjectWrapper::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449711)

<a id="sym-1449866"></a>

## FJsonObjectWrapper::operator bool

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 38 · prototype

```
FJsonObjectWrapper::operator bool() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449712)

<a id="sym-1449867"></a>

## FJsonObjectWrapper::JsonObjectToString

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 40 · prototype

```
bool FJsonObjectWrapper::JsonObjectToString(FString & Str) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449713)

<a id="sym-1449868"></a>

## FJsonObjectWrapper::JsonObjectFromString

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 41 · prototype

```
bool FJsonObjectWrapper::JsonObjectFromString(const FString & Str)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449714)

<a id="sym-1449869"></a>

## FJsonObjectWrapper::GetAllocatedSize

Source/Runtime/JsonUtilities/Public/JsonObjectWrapper.h, строка 46 · prototype

```
SIZE_T FJsonObjectWrapper::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449715)

Комментарий исходника

```
Returns the memory allocated by this object in Bytes, should NOT include sizeof(*this).
```

<a id="sym-1449870"></a>

## FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 18 · prototype

```
FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata()
```

[Разбор связанной реализации](symbols-1450.md#sym-1449716)

<a id="sym-1449871"></a>

## FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 20 · prototype

```
FJsonSchemaEditorMetadata::FJsonSchemaEditorMetadata(const FJsonSchemaEditorMetadata & Other)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449717)

<a id="sym-1449872"></a>

## FJsonSchemaEditorMetadata::operator =

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 22 · prototype

```
FJsonSchemaEditorMetadata & FJsonSchemaEditorMetadata::operator =(const FJsonSchemaEditorMetadata & Other)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449718)

<a id="sym-1449873"></a>

## FJsonSchemaEditorMetadata::SetPropertyMetadataForCurrentPropertyMemberPath

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 33 · prototype

```
void FJsonSchemaEditorMetadata::SetPropertyMetadataForCurrentPropertyMemberPath(const TSharedRef<FJsonObject> & PropertyMetadata)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449719)

Комментарий исходника

```
Adds property metadata for the current property member path.
@param PropertyMetadata Property metadata.
```

<a id="sym-1449874"></a>

## FJsonSchemaEditorMetadata::GetPropertyMetadataForCurrentPropertyMemberPath

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 39 · prototype

```
TSharedPtr<FJsonObject> FJsonSchemaEditorMetadata::GetPropertyMetadataForCurrentPropertyMemberPath()
```

[Разбор связанной реализации](symbols-1450.md#sym-1449720)

Комментарий исходника

```
Gets property metadata for the current property member path.
@return Property metadata for the current property member path.
```

<a id="sym-1449875"></a>

## FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 44 · prototype

```
const FJsonSchemaPropertyMemberPathToPropertyMetadataMap & FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap() const
```

Комментарий исходника

```
Get Property member path -to- property metadata map.
```

<a id="sym-1449876"></a>

## FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaEditorMetadata.h, строка 45 · prototype

```
FJsonSchemaPropertyMemberPathToPropertyMetadataMap & FJsonSchemaEditorMetadata::GetPropertyMemberPathToPropertyMetadataMap()
```

[Разбор связанной реализации](symbols-1450.md#sym-1449722)

<a id="sym-1449877"></a>

## FJsonSchemaGenerator::FPropertyToJsonSchemaObject

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaGenerator.h, строка 51 · prototype

```
TSharedPtr<FJsonObject> FJsonSchemaGenerator::FPropertyToJsonSchemaObject(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter=FJsonSchemaPropertyFilter (),const FJsonSchemaEditorMetadata * CachedEditorMetadata=nullptr,const void * InstanceMemory=nullptr)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449741)

Комментарий исходника

```
Derives a JSON Schema definition for Property's type.

Can be called by a developer directly, but primarily used by UStructToJsonSchemaObject().
Attention -
	- Property name is not part of the returned schema.
	- If calling in Editor context, metadata will be included. Otherwise, it will not. (i.e. default and min/max clamp values.)
	- If Property's owner Struct is a UFunction and calling from an Editor context, metadata will only include default values if UFunction is
	  a Blueprint function.

If Property is a struct or container of structs property etc, the nested types will be
recursed into using UStructToJsonSchemaObject to derive a fully complete schema.  

Importantly, the derived JSON Schema describes the JSON which would be produced by FJsonObjectConverter::UPropertyToJsonValue for a property 
value of this type. And conversely, any JSON adhering to this JSON Schema, may then be deserialized to this property,
using FJsonObjectConverter::JsonValueToUProperty.

e.g:

	FBoolProperty -> { "type": "boolean" }
	FStrProperty & FTextProperty -> { "type": "string" }
	FStructProperty -> { "type": "object", "properties": { ... } }

@param Property The property to build a schema for.
@param PropertyFilter Determines how to filter collected struct and property data.
@param CachedEditorMetadata If valid, use this metadata instead of collecting it. Otherwise, it will be automatically collected
	(if running in Editor context.) This is optional, and used for workflows that have cached metadata from an earlier process.
@param InstanceMemory When set allows specs to be generated from FInstancedStruct and FInstancedPropertyBag.
@return Schema for the FProperty, as a JSON object.
```

<a id="sym-1449878"></a>

## FJsonSchemaGenerator::FPropertyToJsonSchemaString

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaGenerator.h, строка 69 · prototype

```
FString FJsonSchemaGenerator::FPropertyToJsonSchemaString(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter=FJsonSchemaPropertyFilter (),const FJsonSchemaEditorMetadata * CachedEditorMetadata=nullptr,const int32 Indent=0,const bool bPrettyPrint=true)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449742)

Комментарий исходника

```
String output variant of FPropertyToJsonSchemaObject() (see above.)

Provides JSON string instead of JSON object.

@param Property The property to build a schema for.
@param PropertyFilter Determines how to filter collected struct and property data.
@param CachedEditorMetadata If valid, use this metadata instead of collecting it. Otherwise, it will be automatically collected
	(if running in Editor context.) This is optional, and used for workflows that have cached metadata from an earlier process.
@param Indent How many additional tabs to add to the json serializer output.
@param bPrettyPrint Option to use pretty print (e.g., adds line endings), otherwise condensed print.
@return Schema for the property, as a JSON string.
```

<a id="sym-1449879"></a>

## FJsonSchemaGenerator::UStructToJsonSchemaObject

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaGenerator.h, строка 152 · prototype

```
TSharedPtr<FJsonObject> FJsonSchemaGenerator::UStructToJsonSchemaObject(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter=FJsonSchemaPropertyFilter (),const FJsonSchemaEditorMetadata * CachedEditorMetadata=nullptr,const void * InstanceMemory=nullptr)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449743)

Комментарий исходника

```
Recursively walks Struct's property hierarchy to derive a JSON Schema definition for this type.

To be called by a developer directly.
Attention -
	- Struct name is not part of the returned schema.
	- If calling in Editor context, metadata will be included. Otherwise, it will not. (i.e. struct's description)
	- If Struct is a UFunction, and calling from an Editor context, metadata will only include default values for the function parameters if 
	  the function is a Blueprint function.
	- If Struct is a UClass, its UFunctions will not be included in the returned schema. TODO - Need a UClass version of this function? 

Importantly, the derived JSON Schema describes the JSON which would be produced by FJsonObjectConverter::StructToJsonObject for an instance
of the given UStruct. And conversely, any JSON adhering to this JSON Schema, may then be deserialized to an instance of Struct,
using FJsonObjectConverter::JsonObjectToUStruct.

e.g:

	// Details for a person
	USTRUCT()
	struct FPerson
	{
		GENERATED_BODY()

		// Full name
		UPROPERTY()
		FString Name;

		// How old they are
		UPROPERTY(meta = (ClampMin = "1"))
		int32 Age;
	}

	// A family of people
	USTRUCT()
	struct FFamily
	{
		// Members of this family
		UPROPERTY()
		TArray<FPerson> Members; 
	}

	->
	
	{
		"type": "object",
		"properties": {
			"members": {
				"type": "array",
				"description": "Members of this family",
				"items": {
					"type": "object",
					"properties": {
						"name": {
							"type": "string",
							"description": "Full name"
						},
						"age": {
							"type": "integer",
							"description": "How old they are",
							"minimum": 1
						}
					},
					"required": ["name", "age"]
				}
			}
		},
		"required": ["members"]
	}

IMPORTANT - If called while in Editor, schema will include metadata. Otherwise, it will not.

@param Struct The type to build a schema for. Can be either UScriptStruct, UClass or UFunction.
@param PropertyFilter Determines how to filter collected struct and property data.
@param CachedEditorMetadata If valid, use this metadata instead of collecting it. Otherwise, it will be automatically collected
	(if running in Editor context.) This is optional, and used for workflows that have cached metadata from an earlier process.
@param InstanceMemory When set allows specs to be generated from FInstancedStruct and FInstancedPropertyBag.
@return Schema for the UStruct, as a JSON object.
```

<a id="sym-1449880"></a>

## FJsonSchemaGenerator::UStructToJsonSchemaObject

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaGenerator.h, строка 169 · function

```
TSharedPtr<FJsonObject> FJsonSchemaGenerator::UStructToJsonSchemaObject(const FJsonSchemaPropertyFilter & PropertyFilter=FJsonSchemaPropertyFilter (),FJsonSchemaEditorMetadata * CachedEditorMetadata=nullptr)
```

AST · строки 169–182

```
174 Если (TModels<CStaticClassProvider, InStructType>::Value)
176   Возвращает UStructToJsonSchemaObject(InStructType::StaticClass(), PropertyFilter, CachedEditorMetadata)
178 Иначе
180   Возвращает UStructToJsonSchemaObject(InStructType::StaticStruct(), PropertyFilter, CachedEditorMetadata)
```

<a id="sym-1449881"></a>

## FJsonSchemaGenerator::UStructToJsonSchemaString

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaGenerator.h, строка 197 · prototype

```
FString FJsonSchemaGenerator::UStructToJsonSchemaString(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter=FJsonSchemaPropertyFilter (),const FJsonSchemaEditorMetadata * CachedEditorMetadata=nullptr,const int32 Indent=0,const bool bPrettyPrint=true)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449744)

Комментарий исходника

```
String output variant of UStructToJsonSchemaObject() (see above.)

Provides JSON string instead of JSON object.

@param Struct The type to build a schema for. Can be either UScriptStruct, UClass or UFunction.
@param PropertyFilter Determines how to filter collected struct and property data.
@param CachedEditorMetadata If valid, use this metadata instead of collecting it. Otherwise, it will be automatically collected
	(if running in Editor context.) This is optional, and used for workflows that have cached metadata from an earlier process.
@param Indent How many additional tabs to add to the json serializer output.
@param bPrettyPrint Option to use pretty print (e.g., adds line endings), otherwise condensed print.
@return Schema for the UStruct, as a JSON string.
```

<a id="sym-1449882"></a>

## FJsonSchemaGenerator::UStructToJsonSchemaString

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaGenerator.h, строка 216 · function

```
FString FJsonSchemaGenerator::UStructToJsonSchemaString(const FJsonSchemaPropertyFilter & PropertyFilter=FJsonSchemaPropertyFilter (),const FJsonSchemaEditorMetadata * CachedEditorMetadata=nullptr,const int32 Indent=0,const bool bPrettyPrint=true)
```

AST · строки 216–230

```
222 Если (TModels<CStaticClassProvider, InStructType>::Value)
224   Возвращает UStructToJsonSchemaString(*InStructType::StaticClass(), PropertyFilter, CachedEditorMetadata, Indent, bPrettyPrint)
226 Иначе
228   Возвращает UStructToJsonSchemaString(*InStructType::StaticStruct(), PropertyFilter, CachedEditorMetadata, Indent, bPrettyPrint)
```

<a id="sym-1449883"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 19 · prototype

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath()
```

[Разбор связанной реализации](symbols-1450.md#sym-1449745)

<a id="sym-1449884"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 20 · prototype

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath(const FJsonSchemaMemberPath & InMemberPath)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449746)

<a id="sym-1449885"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 21 · prototype

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath(FJsonSchemaMemberPath && Other)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449886"></a>

## FJsonSchemaMemberPath::FJsonSchemaMemberPath

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 22 · prototype

```
FJsonSchemaMemberPath::FJsonSchemaMemberPath(FStringView InitialString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449747)

<a id="sym-1449887"></a>

## FJsonSchemaMemberPath::operator =

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 24 · prototype

```
FJsonSchemaMemberPath & FJsonSchemaMemberPath::operator =(const FJsonSchemaMemberPath & Other)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449748)

<a id="sym-1449888"></a>

## FJsonSchemaMemberPath::operator =

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 25 · prototype

```
FJsonSchemaMemberPath & FJsonSchemaMemberPath::operator =(FJsonSchemaMemberPath && Other)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1449889"></a>

## FJsonSchemaMemberPath::Len

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 30 · function

```
int32 FJsonSchemaMemberPath::Len() const
```

Возвращает результат PathString.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает PathString.Len()
```

<a id="sym-1449890"></a>

## FJsonSchemaMemberPath::GetData

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 33 · function

```
const TCHAR * FJsonSchemaMemberPath::GetData() const
```

AST · строки 33–33

```
33 Возвращает *PathString
```

<a id="sym-1449891"></a>

## FJsonSchemaMemberPath::operator *

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 36 · function

```
const TCHAR * FJsonSchemaMemberPath::operator *() const
```

AST · строки 36–36

```
36 Возвращает *PathString
```

<a id="sym-1449892"></a>

## FJsonSchemaMemberPath::ToView

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 39 · function

```
FStringView FJsonSchemaMemberPath::ToView() const
```

Возвращает результат FStringView с аргументами PathString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FStringView(PathString)
```

<a id="sym-1449893"></a>

## FJsonSchemaMemberPath::Push

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 46 · prototype

```
bool FJsonSchemaMemberPath::Push(FStringView String)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449749)

Комментарий исходника

```
Add a string to the end.
@param String String add to end.
@return Success.
```

<a id="sym-1449894"></a>

## FJsonSchemaMemberPath::Pop

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 53 · prototype

```
bool FJsonSchemaMemberPath::Pop(FStringView String)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449750)

Комментарий исходника

```
Remove a string from the end.
@param String String to remove from end.
@return Success.
```

<a id="sym-1449895"></a>

## FJsonSchemaMemberPath::PushSubmember

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 60 · prototype

```
bool FJsonSchemaMemberPath::PushSubmember(FStringView SubmemberString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449751)

Комментарий исходника

```
Add a string to the end, as a submember: Delimiter + SubmemberText
@param SubmemberString String add to end.
@return Success.
```

<a id="sym-1449896"></a>

## FJsonSchemaMemberPath::PopSubmember

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 67 · prototype

```
bool FJsonSchemaMemberPath::PopSubmember(FStringView SubmemberString)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449752)

Комментарий исходника

```
Remove a string from the end, as a submember: Delimiter + SubmemberText
@param SubmemberString String to remove from end.
@return Success.
```

<a id="sym-1449897"></a>

## FJsonSchemaMemberPath::ToText

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 73 · prototype

```
FText FJsonSchemaMemberPath::ToText() const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449753)

Комментарий исходника

```
Converts path to FText.
@return FText representation of path.
```

<a id="sym-1449898"></a>

## FJsonSchemaScopedMemberPathPush::FJsonSchemaScopedMemberPathPush

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 89 · function

```
FJsonSchemaScopedMemberPathPush FJsonSchemaScopedMemberPathPush::FJsonSchemaScopedMemberPathPush(FJsonSchemaMemberPath & InMemberPath,FStringView InString,const bool bInIsSubmember)
```

AST · строки 89–102

```
89 Инициализирует — : MemberPath(InMemberPath), String(InString), bIsSubmember(bInIsSubmember)
94 Если (bIsSubmember)
96   Вызывает MemberPath.PushSubmember(String)
98 Иначе
100   Вызывает MemberPath.Push(String)
```

<a id="sym-1449899"></a>

## FJsonSchemaScopedMemberPathPush::~FJsonSchemaScopedMemberPathPush

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaMemberPath.h, строка 104 · function

```
FJsonSchemaScopedMemberPathPush::~FJsonSchemaScopedMemberPathPush()
```

AST · строки 104–114

```
106 Если (bIsSubmember)
108   Вызывает MemberPath.PopSubmember(String)
110 Иначе
112   Вызывает MemberPath.Pop(String)
```

<a id="sym-1449900"></a>

## FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaPropertyFilter.h, строка 21 · prototype

```
FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter(const EPropertyFlags InCheckFlags=CPF_None,const EPropertyFlags InSkipFlags=CPF_None,const TOptional<TSet<FString>> & InRequiredPropertyMemberPaths=TOptional<TSet<FString>> (),const TOptional<TSet<FString>> & InSkipPropertyMemberPaths=TOptional<TSet<FString>> (),const EJsonObjectConversionFlags InConversionFlags=EJsonObjectConversionFlags::None,CustomCallback * CustomCb=nullptr)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449754)

<a id="sym-1449901"></a>

## FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaPropertyFilter.h, строка 29 · prototype

```
FJsonSchemaPropertyFilter::FJsonSchemaPropertyFilter(const FJsonSchemaPropertyFilter & Other)
```

[Разбор связанной реализации](symbols-1450.md#sym-1449755)

<a id="sym-1449902"></a>

## FJsonSchemaPropertyFilter::IsPropertyIgnored

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaPropertyFilter.h, строка 73 · prototype

```
bool FJsonSchemaPropertyFilter::IsPropertyIgnored(TNotNull<const FProperty * > Property) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449756)

Комментарий исходника

```
Checks if a property should be ignored, to its flags compared to our check/skip flags.
@param Property The property to test.
@return Whether a property should be ignored.
```

<a id="sym-1449903"></a>

## FJsonSchemaPropertyFilter::IsPropertyMemberPathRequired

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaPropertyFilter.h, строка 80 · prototype

```
bool FJsonSchemaPropertyFilter::IsPropertyMemberPathRequired(const FString & PropertyMemberPath) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449757)

Комментарий исходника

```
Checks if a property is required.
@param PropertyMemberPath 
@return Whether the property path is listed as being required.
```

<a id="sym-1449904"></a>

## FJsonSchemaPropertyFilter::IsPropertyMemberPathSkipped

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaPropertyFilter.h, строка 87 · prototype

```
bool FJsonSchemaPropertyFilter::IsPropertyMemberPathSkipped(const FString & PropertyMemberPath) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449758)

Комментарий исходника

```
Checks if a property should be skipped.
@param PropertyMemberPath 
@return Whether the property path is listed as being skipped.
```

<a id="sym-1449905"></a>

## FJsonSchemaPropertyFilter::PropertyAuthoredNameToJsonKey

Source/Runtime/JsonUtilities/Public/JsonSchema/JsonSchemaPropertyFilter.h, строка 93 · prototype

```
FString FJsonSchemaPropertyFilter::PropertyAuthoredNameToJsonKey(const FString & PropertyAuthoredName) const
```

[Разбор связанной реализации](symbols-1450.md#sym-1449759)

Комментарий исходника

```
Converts a property's authored name into a name that respects the ConversionFlags setting.
@param PropertyAuthoredName The authored name of a property.
```

<a id="sym-1449906"></a>

## AControlPointMeshActor::SetMobility

Source/Runtime/Landscape/Classes/ControlPointMeshActor.h, строка 27 · prototype

```
void AControlPointMeshActor::SetMobility(EComponentMobility::Type InMobility)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451454)

Комментарий исходника

```
Function to change mobility type
```

<a id="sym-1449907"></a>

## AControlPointMeshActor::CheckForErrors

Source/Runtime/Landscape/Classes/ControlPointMeshActor.h, строка 31 · prototype

```
void AControlPointMeshActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451456)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1449908"></a>

## AControlPointMeshActor::GetReferencedContentObjects

Source/Runtime/Landscape/Classes/ControlPointMeshActor.h, строка 32 · prototype

```
bool AControlPointMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451455)

<a id="sym-1449909"></a>

## AControlPointMeshActor::GetDetailedInfoInternal

Source/Runtime/Landscape/Classes/ControlPointMeshActor.h, строка 38 · prototype

```
FString AControlPointMeshActor::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451453)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1449910"></a>

## AControlPointMeshActor::GetControlPointMeshComponent

Source/Runtime/Landscape/Classes/ControlPointMeshActor.h, строка 43 · prototype

```
class:UControlPointMeshComponent * AControlPointMeshActor::GetControlPointMeshComponent() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451457)

Комментарий исходника

```
Returns ControlPointMeshComponent subobject *
```

<a id="sym-1449911"></a>

## UControlPointMeshComponent::ShouldRenderSelected

Source/Runtime/Landscape/Classes/ControlPointMeshComponent.h, строка 32 · function

```
bool UControlPointMeshComponent::ShouldRenderSelected() const
```

AST · строки 32–35

```
34 Возвращает Super::ShouldRenderSelected() || bSelected
```

<a id="sym-1449912"></a>

## UControlPointMeshComponent::IsEditorOnly

Source/Runtime/Landscape/Classes/ControlPointMeshComponent.h, строка 36 · prototype

```
bool UControlPointMeshComponent::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454049)

<a id="sym-1449913"></a>

## UControlPointMeshComponent::GetVirtualTextureMainPassMaxDrawDistance

Source/Runtime/Landscape/Classes/ControlPointMeshComponent.h, строка 38 · function

```
float UControlPointMeshComponent::GetVirtualTextureMainPassMaxDrawDistance() const
```

AST · строки 38–38

```
38 Возвращает VirtualTextureMainPassMaxDrawDistance
```

<a id="sym-1449914"></a>

## UControlPointMeshComponent::IsRelevantForSplinePartitioning

Source/Runtime/Landscape/Classes/ControlPointMeshComponent.h, строка 42 · prototype

```
bool UControlPointMeshComponent::IsRelevantForSplinePartitioning() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454047)

<a id="sym-1449915"></a>

## UControlPointMeshComponent::GetHLODLayerForSplinePartitioning

Source/Runtime/Landscape/Classes/ControlPointMeshComponent.h, строка 43 · prototype

```
UHLODLayer * UControlPointMeshComponent::GetHLODLayerForSplinePartitioning() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454048)

<a id="sym-1449916"></a>

## ILandscapeSplineInterface::GetLandscapeGuid

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 23 · prototype

```
FGuid ILandscapeSplineInterface::GetLandscapeGuid() const
```

Явное объявление · строки 23–23

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449917"></a>

## ILandscapeSplineInterface::GetLandscapeInfo

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 24 · prototype

```
ULandscapeInfo * ILandscapeSplineInterface::GetLandscapeInfo() const
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449918"></a>

## ILandscapeSplineInterface::LandscapeActorToWorld

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 25 · prototype

```
FTransform ILandscapeSplineInterface::LandscapeActorToWorld() const
```

Явное объявление · строки 25–25

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449919"></a>

## ILandscapeSplineInterface::GetSplinesComponent

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 26 · prototype

```
ULandscapeSplinesComponent * ILandscapeSplineInterface::GetSplinesComponent() const
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449920"></a>

## ILandscapeSplineInterface::UpdateSharedProperties

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 27 · prototype

```
void ILandscapeSplineInterface::UpdateSharedProperties(ULandscapeInfo * InLandscapeInfo)
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449921"></a>

## ILandscapeSplineInterface::IsSplineOwnerValid

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 28 · prototype

```
bool ILandscapeSplineInterface::IsSplineOwnerValid() const
```

Явное объявление · строки 28–28

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449922"></a>

## ILandscapeSplineInterface::SupportsForeignSplineMesh

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 31 · prototype

```
bool ILandscapeSplineInterface::SupportsForeignSplineMesh() const
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449923"></a>

## ILandscapeSplineInterface::CreateSplineComponent

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 32 · prototype

```
void ILandscapeSplineInterface::CreateSplineComponent()
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449924"></a>

## ILandscapeSplineInterface::CreateSplineComponent

Source/Runtime/Landscape/Classes/ILandscapeSplineInterface.h, строка 33 · prototype

```
void ILandscapeSplineInterface::CreateSplineComponent(const FVector & Scale3D)
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1449925"></a>

## FLandscapeLayerBrush::FLandscapeLayerBrush

Source/Runtime/Landscape/Classes/Landscape.h, строка 125 · prototype

```
GENERATED_USTRUCT_BODY () FLandscapeLayerBrush::FLandscapeLayerBrush()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449926"></a>

## FLandscapeLayerBrush::FLandscapeLayerBrush

Source/Runtime/Landscape/Classes/Landscape.h, строка 127 · function

```
FLandscapeLayerBrush::FLandscapeLayerBrush(ALandscapeBlueprintBrushBase * InBlueprintBrush)
```

Границы Ctags · строки 127–131

```
131 Пустое тело функции.
```

<a id="sym-1449927"></a>

## FLandscapeLayerBrush::~FLandscapeLayerBrush

Source/Runtime/Landscape/Classes/Landscape.h, строка 133 · prototype

```
FLandscapeLayerBrush::~FLandscapeLayerBrush()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449928"></a>

## FLandscapeLayerBrush::GetBrush

Source/Runtime/Landscape/Classes/Landscape.h, строка 136 · prototype

```
ALandscapeBlueprintBrushBase * FLandscapeLayerBrush::GetBrush() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453122)

<a id="sym-1449929"></a>

## FLandscapeLayerBrush::AffectsHeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 137 · prototype

```
bool FLandscapeLayerBrush::AffectsHeightmap() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453124)

<a id="sym-1449930"></a>

## FLandscapeLayerBrush::AffectsWeightmapLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 138 · prototype

```
bool FLandscapeLayerBrush::AffectsWeightmapLayer(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453125)

<a id="sym-1449931"></a>

## FLandscapeLayerBrush::AffectsVisibilityLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 139 · prototype

```
bool FLandscapeLayerBrush::AffectsVisibilityLayer() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453126)

<a id="sym-1449932"></a>

## FLandscapeLayerBrush::SetOwner

Source/Runtime/Landscape/Classes/Landscape.h, строка 140 · prototype

```
void FLandscapeLayerBrush::SetOwner(ALandscape * InOwner)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453123)

<a id="sym-1449933"></a>

## FLandscapeLayerBrush::GetEditLayerRendererStates

Source/Runtime/Landscape/Classes/Landscape.h, строка 143 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> FLandscapeLayerBrush::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452895)

Комментарий исходника

```
~ Begin UE::Landscape::EditLayers::IEditLayerRendererProvider implementation
```

<a id="sym-1449934"></a>

## FLandscapeLayer::FLandscapeLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 172 · function

```
GENERATED_USTRUCT_BODY () FLandscapeLayer::FLandscapeLayer()
```

AST · строки 172–173

```
173 Пустое тело функции.
```

<a id="sym-1449935"></a>

## FLandscapeLayer::~FLandscapeLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 175 · prototype

```
FLandscapeLayer::~FLandscapeLayer()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1449936"></a>

## FLandscapeLayer::GetEditLayerRendererStates

Source/Runtime/Landscape/Classes/Landscape.h, строка 179 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> FLandscapeLayer::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452894)

Комментарий исходника

```
~ Begin UE::Landscape::EditLayers::IEditLayerRendererProvider implementation
```

<a id="sym-1449937"></a>

## FOnLandscapeEditLayersMergedParams::FOnLandscapeEditLayersMergedParams

Source/Runtime/Landscape/Classes/Landscape.h, строка 227 · function

```
FOnLandscapeEditLayersMergedParams::FOnLandscapeEditLayersMergedParams(UTextureRenderTarget * InRenderTarget,const FIntPoint & InRenderAreaResolution,bool bInIsHeightmapMerge)
```

AST · строки 227–231

```
228 Инициализирует — : RenderTarget(InRenderTarget) , RenderAreaResolution(InRenderAreaResolution) , bIsHeightmapMerge(bInIsHeightmapMerge)
231 Пустое тело функции.
```

<a id="sym-1449938"></a>

## ALandscape::ALandscape

Source/Runtime/Landscape/Classes/Landscape.h, строка 286 · prototype

```
ALandscape::ALandscape(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451517)

<a id="sym-1449939"></a>

## ALandscape::GetLandscapeActor

Source/Runtime/Landscape/Classes/Landscape.h, строка 289 · prototype

```
ALandscape * ALandscape::GetLandscapeActor()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451520)

Комментарий исходника

```
~ Begin ALandscapeProxy Interface
```

<a id="sym-1449940"></a>

## ALandscape::GetLandscapeActor

Source/Runtime/Landscape/Classes/Landscape.h, строка 290 · prototype

```
const ALandscape * ALandscape::GetLandscapeActor() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451519)

<a id="sym-1449941"></a>

## ALandscape::HasAllComponent

Source/Runtime/Landscape/Classes/Landscape.h, строка 296 · prototype

```
bool ALandscape::HasAllComponent()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452273)

<a id="sym-1449942"></a>

## ALandscape::CalcComponentIndicesOverlap

Source/Runtime/Landscape/Classes/Landscape.h, строка 300 · prototype

```
void ALandscape::CalcComponentIndicesOverlap(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const int32 ComponentSizeQuads,int32 & ComponentIndexX1,int32 & ComponentIndexY1,int32 & ComponentIndexX2,int32 & ComponentIndexY2)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452403)

Комментарий исходника

```
Include Components with overlapped vertices
X2/Y2 Coordinates are "inclusive" max values
```

<a id="sym-1449943"></a>

## ALandscape::CalcComponentIndicesNoOverlap

Source/Runtime/Landscape/Classes/Landscape.h, строка 305 · prototype

```
void ALandscape::CalcComponentIndicesNoOverlap(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const int32 ComponentSizeQuads,int32 & ComponentIndexX1,int32 & ComponentIndexY1,int32 & ComponentIndexX2,int32 & ComponentIndexY2)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452404)

Комментарий исходника

```
Exclude Components with overlapped vertices
X2/Y2 Coordinates are "inclusive" max values
```

<a id="sym-1449944"></a>

## ALandscape::SplitHeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 308 · prototype

```
void ALandscape::SplitHeightmap(ULandscapeComponent * Comp,ALandscapeProxy * TargetProxy=nullptr,class FMaterialUpdateContext * InOutUpdateContext=nullptr,TArray<class FComponentRecreateRenderStateContext> * InOutRecreateRenderStateContext=nullptr,bool InReregisterComponent=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452329)

<a id="sym-1449945"></a>

## ALandscape::IsPartitionActorNameAffectedByDataLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 311 · function

```
bool ALandscape::IsPartitionActorNameAffectedByDataLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 311–311

```
311 Возвращает false
```

<a id="sym-1449946"></a>

## ALandscape::PostEditChangeProperty

Source/Runtime/Landscape/Classes/Landscape.h, строка 315 · prototype

```
void ALandscape::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452354)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1449947"></a>

## ALandscape::PostEditMove

Source/Runtime/Landscape/Classes/Landscape.h, строка 316 · prototype

```
void ALandscape::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452300)

<a id="sym-1449948"></a>

## ALandscape::PostEditUndo

Source/Runtime/Landscape/Classes/Landscape.h, строка 317 · prototype

```
void ALandscape::PostEditUndo()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452301)

<a id="sym-1449949"></a>

## ALandscape::UnregisterAllComponents

Source/Runtime/Landscape/Classes/Landscape.h, строка 318 · prototype

```
void ALandscape::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452302)

<a id="sym-1449950"></a>

## ALandscape::PostRegisterAllComponents

Source/Runtime/Landscape/Classes/Landscape.h, строка 319 · prototype

```
void ALandscape::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452303)

<a id="sym-1449951"></a>

## ALandscape::PostActorCreated

Source/Runtime/Landscape/Classes/Landscape.h, строка 320 · prototype

```
void ALandscape::PostActorCreated()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452306)

<a id="sym-1449952"></a>

## ALandscape::ShouldImport

Source/Runtime/Landscape/Classes/Landscape.h, строка 321 · prototype

```
bool ALandscape::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452307)

<a id="sym-1449953"></a>

## ALandscape::PostEditImport

Source/Runtime/Landscape/Classes/Landscape.h, строка 322 · prototype

```
void ALandscape::PostEditImport()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452308)

<a id="sym-1449954"></a>

## ALandscape::PostDuplicate

Source/Runtime/Landscape/Classes/Landscape.h, строка 323 · prototype

```
void ALandscape::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452309)

<a id="sym-1449955"></a>

## ALandscape::CanDeleteSelectedActor

Source/Runtime/Landscape/Classes/Landscape.h, строка 324 · prototype

```
bool ALandscape::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452350)

<a id="sym-1449956"></a>

## ALandscape::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Landscape/Classes/Landscape.h, строка 325 · function

```
bool ALandscape::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–325

```
325 Возвращает false
```

<a id="sym-1449957"></a>

## ALandscape::PostLoad

Source/Runtime/Landscape/Classes/Landscape.h, строка 328 · prototype

```
void ALandscape::PostLoad()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451616)

<a id="sym-1449958"></a>

## ALandscape::GetLoadedBounds

Source/Runtime/Landscape/Classes/Landscape.h, строка 332 · prototype

```
FBox ALandscape::GetLoadedBounds() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451617)

Комментарий исходника

```
Computes & returns bounds containing all currently loaded landscape proxies (if any) or this landscape's bounds otherwise
```

<a id="sym-1449959"></a>

## ALandscape::IsUpToDate

Source/Runtime/Landscape/Classes/Landscape.h, строка 334 · prototype

```
bool ALandscape::IsUpToDate() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453030)

<a id="sym-1449960"></a>

## ALandscape::TickLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 335 · prototype

```
void ALandscape::TickLayers(float DeltaTime)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453015)

<a id="sym-1449961"></a>

## ALandscape::SetLODGroupKey

Source/Runtime/Landscape/Classes/Landscape.h, строка 337 · prototype

```
void ALandscape::SetLODGroupKey(uint32 InLODGroupKey)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451524)

<a id="sym-1449962"></a>

## ALandscape::GetLODGroupKey

Source/Runtime/Landscape/Classes/Landscape.h, строка 338 · prototype

```
uint32 ALandscape::GetLODGroupKey()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451527)

<a id="sym-1449963"></a>

## ALandscape::GetGrassEnabled

Source/Runtime/Landscape/Classes/Landscape.h, строка 341 · function

```
bool ALandscape::GetGrassEnabled() const
```

AST · строки 341–341

```
341 Возвращает bGrassEnabled
```

<a id="sym-1449964"></a>

## ALandscape::SetGrassEnabled

Source/Runtime/Landscape/Classes/Landscape.h, строка 344 · prototype

```
void ALandscape::SetGrassEnabled(bool bEnabled,bool bFlushGrassMaps=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451528)

<a id="sym-1449965"></a>

## ALandscape::RenderHeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 355 · prototype

```
bool ALandscape::RenderHeightmap(FTransform InWorldTransform,FBox2D InExtents,UTextureRenderTarget2D * OutRenderTarget)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451643)

Комментарий исходника

```
Render the final heightmap in the requested top-down window as one -atlased- texture in the provided render target 2D
 Can be called at runtime.
@param InWorldTransform World transform of the area where the texture should be rendered
@param InExtents Extents of the area where the texture should be rendered (local to InWorldTransform). If size is zero, then the entire loaded landscape will be exported.
@param OutRenderTarget Render target in which the texture will be rendered. The size/format of the render target will be respected.
@return false in case of failure (e.g. invalid inputs, incompatible render target format...)
```

<a id="sym-1449966"></a>

## ALandscape::RenderWeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 367 · prototype

```
bool ALandscape::RenderWeightmap(FTransform InWorldTransform,FBox2D InExtents,FName InWeightmapLayerName,UTextureRenderTarget2D * OutRenderTarget)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451644)

Комментарий исходника

```
Render the final weightmap for the requested layer, in the requested top-down window, as one -atlased- texture in the provided render target 2D
 Can be called at runtime.
@param InWorldTransform World transform of the area where the texture should be rendered
@param InExtents Extents of the area where the texture should be rendered (local to InWorldTransform). If size is zero, then the entire loaded landscape will be exported.
@param InWeightmapLayerName Weightmap layer that is being requested to render
@param OutRenderTarget Render target in which the texture will be rendered. The size/format of the render target will be respected.
@return false in case of failure (e.g. invalid inputs, incompatible render target format...)
```

<a id="sym-1449967"></a>

## ALandscape::RenderWeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 381 · prototype

```
bool ALandscape::RenderWeightmaps(FTransform InWorldTransform,FBox2D InExtents,const TArray<FName> & InWeightmapLayerNames,UTextureRenderTarget * OutRenderTarget)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451645)

Комментарий исходника

```
Render the final weightmaps for the requested layers, in the requested top-down window, as one -atlased- texture in the provided render target (2D or 2DArray) 
 Can be called at runtime.
@param InWorldTransform World transform of the area where the texture should be rendered
@param InExtents Extents of the area where the texture should be rendered (local to InWorldTransform). If size is zero, then the entire loaded landscape will be exported.
@param InWeightmapLayerNames List of weightmap layers that are being requested to render
@param OutRenderTarget Render target in which the texture will be rendered. The size/format of the render target will be respected.
 - If a UTextureRenderTarget2D is passed, the requested layers will be packed in the RGBA channels in order (up to the number of channels available with the render target's format).
 - If a UTextureRenderTarget2DArray is passed, the requested layers will be packed in the RGBA channels of each slice (up to the number of channels * slices available with the render target's format and number of slices).
@return false in case of failure (e.g. invalid inputs, incompatible render target format...)
```

<a id="sym-1449968"></a>

## ALandscape::GetTargetLayerNames

Source/Runtime/Landscape/Classes/Landscape.h, строка 389 · prototype

```
TArray<FName> ALandscape::GetTargetLayerNames(bool bInIncludeVisibilityLayer=false) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452389)

Комментарий исходника

```
Retrieves the names of valid paint layers on this landscape (editor-only : returns nothing at runtime) 
@Param bInIncludeVisibilityLayer whether the visibility layer's name should be included in the list or not
@return the list of paint layer names
```

<a id="sym-1449969"></a>

## ALandscape::GetEditLayersBP

Source/Runtime/Landscape/Classes/Landscape.h, строка 395 · prototype

```
const TArray<ULandscapeEditLayerBase * > ALandscape::GetEditLayersBP() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452392)

Комментарий исходника

```
@return the list of edit layers on this landscape (editor-only : returns nothing at runtime)
```

<a id="sym-1449970"></a>

## ALandscape::GetEditLayerByNameBP

Source/Runtime/Landscape/Classes/Landscape.h, строка 401 · prototype

```
const ULandscapeEditLayerBase * ALandscape::GetEditLayerByNameBP(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452393)

Комментарий исходника

```
@return the edit layer whose name matches the parameter on this landscape (editor-only : returns nothing at runtime)
```

<a id="sym-1449971"></a>

## ALandscape::IsValidRenderTargetFormatHeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 403 · prototype

```
bool ALandscape::IsValidRenderTargetFormatHeightmap(EPixelFormat InRenderTargetFormat,bool & bOutCompressHeight)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451638)

<a id="sym-1449972"></a>

## ALandscape::IsValidRenderTargetFormatWeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 404 · prototype

```
bool ALandscape::IsValidRenderTargetFormatWeightmap(EPixelFormat InRenderTargetFormat,int32 & OutNumChannels)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451639)

<a id="sym-1449973"></a>

## ALandscape::GetCompleteBounds

Source/Runtime/Landscape/Classes/Landscape.h, строка 409 · prototype

```
FBox ALandscape::GetCompleteBounds() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451646)

Комментарий исходника

```
Computes & returns bounds containing all landscape proxies (if any) or this landscape's bounds otherwise. Note that in non-WP worlds this will call GetLoadedBounds().
```

<a id="sym-1449974"></a>

## ALandscape::RegisterLandscapeEdMode

Source/Runtime/Landscape/Classes/Landscape.h, строка 410 · function

```
void ALandscape::RegisterLandscapeEdMode(ILandscapeEdModeInterface * InLandscapeEdMode)
```

Выполняет присваивание LandscapeEdMode из InLandscapeEdMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–410

```
410 Записывает в LandscapeEdMode значение InLandscapeEdMode
```

<a id="sym-1449975"></a>

## ALandscape::UnregisterLandscapeEdMode

Source/Runtime/Landscape/Classes/Landscape.h, строка 411 · function

```
void ALandscape::UnregisterLandscapeEdMode()
```

Выполняет присваивание LandscapeEdMode из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–411

```
411 Записывает в LandscapeEdMode значение nullptr
```

<a id="sym-1449976"></a>

## ALandscape::HasLandscapeEdMode

Source/Runtime/Landscape/Classes/Landscape.h, строка 412 · function

```
bool ALandscape::HasLandscapeEdMode() const
```

Результат определяет оператор != для левого операнда LandscapeEdMode и правого операнда nullptr.

AST · строки 412–412

```
412 Возвращает LandscapeEdMode != nullptr
```

<a id="sym-1449977"></a>

## ALandscape::HasLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 414 · prototype

```
bool ALandscape::HasLayersContent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452980)

<a id="sym-1449978"></a>

## ALandscape::UpdateCachedHasLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 416 · prototype

```
void ALandscape::UpdateCachedHasLayersContent(bool bInCheckComponentDataIntegrity)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452981)

<a id="sym-1449979"></a>

## ALandscape::RequestSplineLayerUpdate

Source/Runtime/Landscape/Classes/Landscape.h, строка 417 · prototype

```
void ALandscape::RequestSplineLayerUpdate()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452983)

<a id="sym-1449980"></a>

## ALandscape::RequestLayersInitialization

Source/Runtime/Landscape/Classes/Landscape.h, строка 418 · prototype

```
void ALandscape::RequestLayersInitialization(bool bInRequestContentUpdate=true,bool bInForceLayerResourceReset=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452982)

<a id="sym-1449981"></a>

## ALandscape::RequestLayersContentUpdateForceAll

Source/Runtime/Landscape/Classes/Landscape.h, строка 419 · prototype

```
void ALandscape::RequestLayersContentUpdateForceAll(ELandscapeLayerUpdateMode InModeMask=ELandscapeLayerUpdateMode::Update_All,bool bInUserTriggered=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452985)

<a id="sym-1449982"></a>

## ALandscape::RequestLayersContentUpdate

Source/Runtime/Landscape/Classes/Landscape.h, строка 420 · prototype

```
void ALandscape::RequestLayersContentUpdate(ELandscapeLayerUpdateMode InModeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452984)

<a id="sym-1449983"></a>

## ALandscape::ReorderLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 421 · prototype

```
bool ALandscape::ReorderLayer(int32 InStartingLayerIndex,int32 InDestinationLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453105)

<a id="sym-1449984"></a>

## ALandscape::DuplicateLayerAndMoveBrushes

Source/Runtime/Landscape/Classes/Landscape.h, строка 422 · prototype

```
FLandscapeLayer * ALandscape::DuplicateLayerAndMoveBrushes(const FLandscapeLayer & InOtherLayer)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453099)

<a id="sym-1449985"></a>

## ALandscape::CreateLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 431 · prototype

```
int32 ALandscape::CreateLayer(FName InName=NAME_None,const TSubclassOf<ULandscapeEditLayerBase> & InEditLayerClass=TSubclassOf<ULandscapeEditLayerBase> (),bool bInIgnoreLayerCountLimit=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453100)

Комментарий исходника

```
Creates a new edit layer
@Param InName is the name of the new edit layer
@Param InEditLayerClass is the class of the edit layer to create. Passing null will create a standard layer of type ULandscapeEditLayer
@Param bInIgnoreLayerCountLimit create the layer even if this would exceed MaxNumberOfLayers
@return the index of the newly-created layer
```

<a id="sym-1449986"></a>

## ALandscape::CreateDefaultLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 432 · prototype

```
void ALandscape::CreateDefaultLayer()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453098)

<a id="sym-1449987"></a>

## ALandscape::CopyOldDataToDefaultLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 434 · prototype

```
void ALandscape::CopyOldDataToDefaultLayer()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452845)

<a id="sym-1449988"></a>

## ALandscape::CopyOldDataToDefaultLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 435 · prototype

```
void ALandscape::CopyOldDataToDefaultLayer(ALandscapeProxy * InProxy)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452847)

<a id="sym-1449989"></a>

## ALandscape::CopyDataToEditLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 444 · prototype

```
void ALandscape::CopyDataToEditLayer(ALandscapeProxy * InProxy,const FGuid & InSourceEditLayerGuid=FGuid (),const FGuid & InDestEditLayerGuid=FGuid (),bool bInUseObsoleteLayerData=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452848)

Комментарий исходника

```
Copies edit layer data from each of the InProxy's landscape components to the given edit layer. Overwrites existing data in the destination edit layer
@param InProxy is the Proxy to copy Landscape Component data from
@param InSourceEditLayerGuid is the source edit layer Guid. When valid, copies data from the given edit layer. If invalid, copies each components final merged data
@param InDestEditLayerGuid is the destination edit layer Guid. When valid, must represent a ULandscapeEditLayerPersistent on the ALandscape. If invalid, the default edit layer is used
@param bInUseObsoleteLayerData When true, uses obsolete or duplicated final layer data stored during initial registration. Landscape components only duplicate final data when they have >= 1 obsolete layer on load
```

<a id="sym-1449990"></a>

## ALandscape::AddLayersToProxy

Source/Runtime/Landscape/Classes/Landscape.h, строка 446 · prototype

```
void ALandscape::AddLayersToProxy(ALandscapeProxy * InProxy)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453103)

<a id="sym-1449991"></a>

## ALandscape::ComputeComponentCounts

Source/Runtime/Landscape/Classes/Landscape.h, строка 447 · prototype

```
FIntPoint ALandscape::ComputeComponentCounts() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452843)

<a id="sym-1449992"></a>

## ALandscape::IsLayerNameUnique

Source/Runtime/Landscape/Classes/Landscape.h, строка 448 · prototype

```
bool ALandscape::IsLayerNameUnique(const FName & InName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453031)

<a id="sym-1449993"></a>

## ALandscape::GetLayersConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 451 · prototype

```
TArrayView<const FLandscapeLayer> ALandscape::GetLayersConst() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453036)

Комментарий исходника

```
FLandscapeLayer accessors : only the const version is provided because we don't want to let them be mutated freely without the landscape being aware
```

<a id="sym-1449994"></a>

## ALandscape::GetLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 452 · prototype

```
const FLandscapeLayer * ALandscape::GetLayerConst(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453037)

<a id="sym-1449995"></a>

## ALandscape::GetLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 453 · prototype

```
const FLandscapeLayer * ALandscape::GetLayerConst(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453040)

<a id="sym-1449996"></a>

## ALandscape::GetLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 454 · prototype

```
const FLandscapeLayer * ALandscape::GetLayerConst(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453042)

<a id="sym-1449997"></a>

## ALandscape::FindLayerOfTypeConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 455 · prototype

```
const FLandscapeLayer * ALandscape::FindLayerOfTypeConst(const TSubclassOf<ULandscapeEditLayerBase> & InLayerClass) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453060)

<a id="sym-1449998"></a>

## ALandscape::GetLayersOfTypeConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 456 · prototype

```
TArray<const FLandscapeLayer * > ALandscape::GetLayersOfTypeConst(const TSubclassOf<ULandscapeEditLayerBase> & InLayerClass) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453062)

<a id="sym-1449999"></a>

## ALandscape::GetLayerIndex

Source/Runtime/Landscape/Classes/Landscape.h, строка 457 · prototype

```
int32 ALandscape::GetLayerIndex(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453038)

<a id="sym-1450000"></a>

## ALandscape::GetLayerIndex

Source/Runtime/Landscape/Classes/Landscape.h, строка 458 · prototype

```
int32 ALandscape::GetLayerIndex(FName InLayerName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453056)

