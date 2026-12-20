# Записи 725001–726000

[По модулям](README.md) · [Предыдущий том](symbols-0725.md) · [Следующий том](symbols-0727.md)

<a id="sym-725001"></a>

## UE::Net::TTestNetSerializerFixture::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 99 · prototype

```
bool UE::Net::TTestNetSerializerFixture::TestIsEqual(const SourceType * Values0,const SourceType * Values1,const bool * ExpectedResults,SIZE_T ValueCount,const FNetSerializerConfig & Config,bool bQuantizedCompare)
```

[Разбор связанной реализации](symbols-0726.md#sym-725010)

<a id="sym-725002"></a>

## UE::Net::TTestNetSerializerFixture::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 100 · prototype

```
bool UE::Net::TTestNetSerializerFixture::TestValidate(const SourceType * Values,const bool * ExpectedResults,SIZE_T ValueCount,const FNetSerializerConfig & Config)
```

[Разбор связанной реализации](symbols-0726.md#sym-725012)

<a id="sym-725003"></a>

## UE::Net::TTestNetSerializerFixture::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 101 · prototype

```
bool UE::Net::TTestNetSerializerFixture::TestCloneDynamicState(const SourceType * Values,SIZE_T ValueCount,const FNetSerializerConfig & Config)
```

[Разбор связанной реализации](symbols-0726.md#sym-725014)

<a id="sym-725004"></a>

## UE::Net::TTestNetSerializerFixture::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 105 · function

```
bool UE::Net::TTestNetSerializerFixture::TestQuantize(const SourceType * Values,SIZE_T ValueCount,const FNetSerializerConfig & Config)
```

AST · строки 105–128

```
107 Цикл — for (SIZE_T ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
109   Объявляет — const SourceType* Value = Values + ValueIt;
112   Объявляет — const auto& TestQuantizationWrapper = [this](const FNetSerializerConfig& Config, const SourceType* Value, bool& bOutTestCaseSuccess) -> void { FTestMessage ConfigMessage; bOutTestCaseSuccess = FTestNetSerializerFixture::TestQuantize(Config, NetSerializerValuePointer(Value)); UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Quantization failed with Value: '" << *Value << "' " << ConfigPrinter(ConfigMessage, Config)); };
119   Объявляет — bool bOutTestCaseSuccess = false;
120   Вызывает TestQuantizationWrapper(Config, Value, bOutTestCaseSuccess)
121   Если (!bOutTestCaseSuccess)
123     Возвращает false
127 Возвращает true
```

<a id="sym-725005"></a>

## UE::Net::TTestNetSerializerFixture::TestQuantize::__anon875638fd0202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 113 · function

```
void UE::Net::TTestNetSerializerFixture::TestQuantize::__anon875638fd0202(const FNetSerializerConfig& Config, const SourceType* Value, bool& bOutTestCaseSuccess)
```

Лямбда AST · строки 113–117

```
112 Захват лямбды — [this]
114 Объявляет — FTestMessage ConfigMessage;
115 Записывает в bOutTestCaseSuccess значение FTestNetSerializerFixture::TestQuantize(Config, NetSerializerValuePointer(Value))
116 Вызывает UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Quantization failed with Value: '" << *Value << "' " << ConfigPrinter(ConfigMessage, Config))
```

<a id="sym-725006"></a>

## UE::Net::TTestNetSerializerFixture::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 131 · function

```
bool UE::Net::TTestNetSerializerFixture::TestSerialize(const SourceType * Values,const SourceType * ExpectedValues,SIZE_T ValueCount,const FNetSerializerConfig & Config,bool bQuantizedCompare,TOptional<TFunctionRef<bool (NetSerializerValuePointer,NetSerializerValuePointer)>> CompareFunc)
```

AST · строки 131–155

```
133 Цикл — for (SIZE_T ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
135   Объявляет — const SourceType* Value = Values + ValueIt;
136   Объявляет — const SourceType* ExpectedValue = ExpectedValues + ValueIt;
139   Объявляет — const auto& TestSerializationWrapper = [this](const FNetSerializerConfig& Config, const SourceType* Value, const SourceType* ExpectedValue, bool bQuantizedCompare, TOptional<TFunctionRef<bool (NetSerializerValuePointer, NetSerializerValuePointer)>> CompareFunc, bool& bOutTestCaseSuccess) -> void { FTestMessage ConfigMessage; bOutTestCaseSuccess = FTestNetSerializerFixture::TestSerialize(Config, NetSerializerValuePointer(Value), NetSerializerValuePointer(ExpectedValue), bQuantizedCompare, CompareFunc); UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Serialization failed with Value: '" << *Value << "' and ExpectedValue: '" << *ExpectedValue << "' " << ConfigPrinter(ConfigMessage, Config)); };
146   Объявляет — bool bOutTestCaseSuccess = false;
147   Вызывает TestSerializationWrapper(Config, Value, ExpectedValue, bQuantizedCompare, CompareFunc, bOutTestCaseSuccess)
148   Если (!bOutTestCaseSuccess)
150     Возвращает false
154 Возвращает true
```

<a id="sym-725007"></a>

## UE::Net::TTestNetSerializerFixture::TestSerialize::__anon875638fd0302

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 140 · function

```
void UE::Net::TTestNetSerializerFixture::TestSerialize::__anon875638fd0302(const FNetSerializerConfig& Config, const SourceType* Value, const SourceType* ExpectedValue, bool bQuantizedCompare, TOptional<TFunctionRef<bool (NetSerializerValuePointer, NetSerializerValuePointer)>> CompareFunc, bool& bOutTestCaseSuccess)
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — [this]
141 Объявляет — FTestMessage ConfigMessage;
142 Записывает в bOutTestCaseSuccess значение FTestNetSerializerFixture::TestSerialize(Config, NetSerializerValuePointer(Value), NetSerializerValuePointer(ExpectedValue), bQuantizedCompare, CompareFunc)
143 Вызывает UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Serialization failed with Value: '" << *Value << "' and ExpectedValue: '" << *ExpectedValue << "' " << ConfigPrinter(ConfigMessage, Config))
```

<a id="sym-725008"></a>

## UE::Net::TTestNetSerializerFixture::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 159 · function

```
bool UE::Net::TTestNetSerializerFixture::TestSerializeDelta(const SourceType * Values,SIZE_T ValueCount,const FNetSerializerConfig & Config)
```

AST · строки 159–186

```
161 Цикл — for (SIZE_T ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
163   Объявляет — const SourceType* Value = Values + ValueIt;
164   Цикл — for (SIZE_T PrevValueIt = 0, PrevValueEndIt = ValueCount; PrevValueIt != PrevValueEndIt; ++PrevValueIt)
166     Объявляет — const SourceType* PrevValue = Values + PrevValueIt;
169     Объявляет — const auto& TestSerializeDeltaWrapper = [this](const FNetSerializerConfig& Config, const SourceType* Value, const SourceType* PrevValue, bool& bOutTestCaseSuccess) -> void { FTestMessage ConfigMessage; bOutTestCaseSuccess = FTestNetSerializerFixture::TestSerializeDelta(Config, NetSerializerValuePointer(Value), NetSerializerValuePointer(PrevValue)); UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Delta serialization failed with Value: '" << *Value << "' and PrevValue: '" << *PrevValue << "' " << ConfigPrinter(ConfigMessage, Config)); };
176     Объявляет — bool bOutTestCaseSuccess = false;
177     Вызывает TestSerializeDeltaWrapper(Config, Value, PrevValue, bOutTestCaseSuccess)
178     Если (!bOutTestCaseSuccess)
180       Возвращает false
185 Возвращает true
```

<a id="sym-725009"></a>

## UE::Net::TTestNetSerializerFixture::TestSerializeDelta::__anon875638fd0402

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 170 · function

```
void UE::Net::TTestNetSerializerFixture::TestSerializeDelta::__anon875638fd0402(const FNetSerializerConfig& Config, const SourceType* Value, const SourceType* PrevValue, bool& bOutTestCaseSuccess)
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [this]
171 Объявляет — FTestMessage ConfigMessage;
172 Записывает в bOutTestCaseSuccess значение FTestNetSerializerFixture::TestSerializeDelta(Config, NetSerializerValuePointer(Value), NetSerializerValuePointer(PrevValue))
173 Вызывает UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Delta serialization failed with Value: '" << *Value << "' and PrevValue: '" << *PrevValue << "' " << ConfigPrinter(ConfigMessage, Config))
```

<a id="sym-725010"></a>

## UE::Net::TTestNetSerializerFixture::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 189 · function

```
bool UE::Net::TTestNetSerializerFixture::TestIsEqual(const SourceType * Values0,const SourceType * Values1,const bool * ExpectedResults,SIZE_T ValueCount,const FNetSerializerConfig & Config,bool bQuantizedCompare)
```

AST · строки 189–213

```
191 Цикл — for (SIZE_T ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
194   Объявляет — const auto& TestIsEqualWrapper = [this](const FNetSerializerConfig& Config, const SourceType* Value0, const SourceType* Value1, bool bExpectedResult, bool bQuantizedCompare, bool& bOutTestCaseSuccess) -> void { FTestMessage ConfigMessage; bOutTestCaseSuccess = FTestNetSerializerFixture::TestIsEqual(Config, NetSerializerValuePointer(Value0), NetSerializerValuePointer(Value1), bExpectedResult, bQuantizedCompare); UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "IsEqual failed. Value0: '" << *Value0 << "' Value1: '" << *Value1 << "' " << ConfigPrinter(ConfigMessage, Config) << ". Expected IsEqual to return " << bExpectedResult); };
201   Объявляет — const SourceType* Value0 = Values0 + ValueIt;
202   Объявляет — const SourceType* Value1 = Values1 + ValueIt;
203   Объявляет — const bool bExpectedResult = ExpectedResults[ValueIt];
204   Объявляет — bool bOutTestCaseSuccess = false;
205   Вызывает TestIsEqualWrapper(Config, Value0, Value1, bExpectedResult, bQuantizedCompare, bOutTestCaseSuccess)
206   Если (!bOutTestCaseSuccess)
208     Возвращает false
212 Возвращает true
```

<a id="sym-725011"></a>

## UE::Net::TTestNetSerializerFixture::TestIsEqual::__anon875638fd0502

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 195 · function

```
void UE::Net::TTestNetSerializerFixture::TestIsEqual::__anon875638fd0502(const FNetSerializerConfig& Config, const SourceType* Value0, const SourceType* Value1, bool bExpectedResult, bool bQuantizedCompare, bool& bOutTestCaseSuccess)
```

Лямбда AST · строки 195–199

```
194 Захват лямбды — [this]
196 Объявляет — FTestMessage ConfigMessage;
197 Записывает в bOutTestCaseSuccess значение FTestNetSerializerFixture::TestIsEqual(Config, NetSerializerValuePointer(Value0), NetSerializerValuePointer(Value1), bExpectedResult, bQuantizedCompare)
198 Вызывает UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "IsEqual failed. Value0: '" << *Value0 << "' Value1: '" << *Value1 << "' " << ConfigPrinter(ConfigMessage, Config) << ". Expected IsEqual to return " << bExpectedResult)
```

<a id="sym-725012"></a>

## UE::Net::TTestNetSerializerFixture::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 216 · function

```
bool UE::Net::TTestNetSerializerFixture::TestValidate(const SourceType * Values,const bool * ExpectedResults,SIZE_T ValueCount,const FNetSerializerConfig & Config)
```

AST · строки 216–239

```
218 Цикл — for (SIZE_T ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
221   Объявляет — const auto& TestValidateWrapper = [this](const FNetSerializerConfig& Config, const SourceType* Value, bool bExpectedResult, bool& bOutTestCaseSuccess) -> void { FTestMessage ConfigMessage; bOutTestCaseSuccess = FTestNetSerializerFixture::TestValidate(Config, NetSerializerValuePointer(Value), bExpectedResult); UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Validate failed. Value: '" << *Value << "' " << ConfigPrinter(ConfigMessage, Config) << ". Expected Validate to return " << bExpectedResult); };
228   Объявляет — const SourceType* Value = Values + ValueIt;
229   Объявляет — const bool bExpectedResult = ExpectedResults[ValueIt];
230   Объявляет — bool bOutTestCaseSuccess = false;
231   Вызывает TestValidateWrapper(Config, Value, bExpectedResult, bOutTestCaseSuccess)
232   Если (!bOutTestCaseSuccess)
234     Возвращает false
238 Возвращает true
```

<a id="sym-725013"></a>

## UE::Net::TTestNetSerializerFixture::TestValidate::__anon875638fd0602

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 222 · function

```
void UE::Net::TTestNetSerializerFixture::TestValidate::__anon875638fd0602(const FNetSerializerConfig& Config, const SourceType* Value, bool bExpectedResult, bool& bOutTestCaseSuccess)
```

Лямбда AST · строки 222–226

```
221 Захват лямбды — [this]
223 Объявляет — FTestMessage ConfigMessage;
224 Записывает в bOutTestCaseSuccess значение FTestNetSerializerFixture::TestValidate(Config, NetSerializerValuePointer(Value), bExpectedResult)
225 Вызывает UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "Validate failed. Value: '" << *Value << "' " << ConfigPrinter(ConfigMessage, Config) << ". Expected Validate to return " << bExpectedResult)
```

<a id="sym-725014"></a>

## UE::Net::TTestNetSerializerFixture::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 242 · function

```
bool UE::Net::TTestNetSerializerFixture::TestCloneDynamicState(const SourceType * Values,SIZE_T ValueCount,const FNetSerializerConfig & Config)
```

AST · строки 242–265

```
244 Цикл — for (SIZE_T ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
246   Объявляет — const SourceType* Value = Values + ValueIt;
249   Объявляет — const auto& TestCloneDynamicStateWrapper = [this](const FNetSerializerConfig& Config, const SourceType* Value, bool& bOutTestCaseSuccess) -> void { FTestMessage ConfigMessage; bOutTestCaseSuccess = FTestNetSerializerFixture::TestCloneDynamicState(Config, NetSerializerValuePointer(Value)); UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "CloneDynamicState failed with Value: '" << *Value << "' " << ConfigPrinter(ConfigMessage, Config)); };
256   Объявляет — bool bOutTestCaseSuccess = false;
257   Вызывает TestCloneDynamicStateWrapper(Config, Value, bOutTestCaseSuccess)
258   Если (!bOutTestCaseSuccess)
260     Возвращает false
264 Возвращает true
```

<a id="sym-725015"></a>

## UE::Net::TTestNetSerializerFixture::TestCloneDynamicState::__anon875638fd0702

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerFixture.h, строка 250 · function

```
void UE::Net::TTestNetSerializerFixture::TestCloneDynamicState::__anon875638fd0702(const FNetSerializerConfig& Config, const SourceType* Value, bool& bOutTestCaseSuccess)
```

Лямбда AST · строки 250–254

```
249 Захват лямбды — [this]
251 Объявляет — FTestMessage ConfigMessage;
252 Записывает в bOutTestCaseSuccess значение FTestNetSerializerFixture::TestCloneDynamicState(Config, NetSerializerValuePointer(Value))
253 Вызывает UE_NET_ASSERT_TRUE_MSG(bOutTestCaseSuccess, "CloneDynamicState failed with Value: '" << *Value << "' " << ConfigPrinter(ConfigMessage, Config))
```

<a id="sym-725016"></a>

## UE::Net::Private::FNetSerializerStorageTest::FNetSerializerStorageTest

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 15 · function

```
UE::Net::Private::FNetSerializerStorageTest::FNetSerializerStorageTest()
```

AST · строки 15–18

```
15 Инициализирует — : FNetworkAutomationTestSuiteFixture()
17 Вызывает Context.SetInternalContext(&InternalContext)
```

<a id="sym-725017"></a>

## UE::Net::Private::FNetSerializerStorageTest::InitializeWithTestData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 34 · function

```
void UE::Net::Private::FNetSerializerStorageTest::InitializeWithTestData(T & ArrayStorage,const TestDataType * Data,uint32 Num)
```

AST · строки 34–38

```
36 Вызывает ArrayStorage.AdjustSize(Context, Num)
37 Вызывает FMemory::Memcpy(ArrayStorage.GetData(), Data, sizeof(TestDataType)*Num)
```

<a id="sym-725018"></a>

## UE::Net::Private::FNetSerializerStorageTest::Validate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 41 · function

```
bool UE::Net::Private::FNetSerializerStorageTest::Validate(const T & ArrayStorage,const TestDataType * Data,uint32 Num)
```

AST · строки 41–49

```
43 Если (ArrayStorage.Num() < Num)
45   Возвращает false
48 Возвращает FMemory::Memcmp(ArrayStorage.GetData(), Data, sizeof(TestDataType)*Num) == 0U
```

<a id="sym-725019"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 57 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,DefaultConstructed)
```

AST · строки 57–65

```
59 Объявляет — using namespace UE::Net;
61 Объявляет — TestState State;
63 Вызывает UE_NET_ASSERT_EQ(0U, State.Storage.Num())
64 Вызывает UE_NET_ASSERT_EQ(0U, State.InlinedStorage.Num())
```

<a id="sym-725020"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 67 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,DefaultConstructedInGarbageMemory)
```

AST · строки 67–79

```
69 Объявляет — TTypeCompatibleBytes<TestState> StateData;
72 Вызывает FMemory::Memset(&StateData, uint8(-1), sizeof(TestState))
75 Объявляет — TestState* State = (TestState*)(new (&StateData) TestState);
77 Вызывает UE_NET_ASSERT_EQ(0U, State->Storage.Num())
78 Вызывает UE_NET_ASSERT_EQ(0U, State->InlinedStorage.Num())
```

<a id="sym-725021"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 81 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,ZeroedStateIsValid)
```

AST · строки 81–91

```
83 Объявляет — TTypeCompatibleBytes<TestState> StateData;
86 Вызывает FMemory::Memzero(&StateData, sizeof(TestState))
87 Объявляет — TestState* State = StateData.GetTypedPtr();
89 Вызывает UE_NET_ASSERT_EQ(0U, State->Storage.Num())
90 Вызывает UE_NET_ASSERT_EQ(0U, State->InlinedStorage.Num())
```

<a id="sym-725022"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 93 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,FreeOnZeroedState)
```

AST · строки 93–106

```
95 Объявляет — TTypeCompatibleBytes<TestState> StateData;
98 Вызывает FMemory::Memzero(&StateData, sizeof(TestState))
99 Объявляет — TestState* State = StateData.GetTypedPtr();
101 Вызывает State->Storage.Free(Context)
102 Вызывает UE_NET_ASSERT_EQ(0U, State->Storage.Num())
104 Вызывает State->InlinedStorage.Free(Context)
105 Вызывает UE_NET_ASSERT_EQ(0U, State->InlinedStorage.Num())
```

<a id="sym-725023"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 108 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,FreeOnDefaultConstructed)
```

AST · строки 108–118

```
110 Объявляет — using namespace UE::Net;
112 Объявляет — TestState State;
113 Вызывает State.Storage.Free(Context)
114 Вызывает UE_NET_ASSERT_EQ(0U, State.Storage.Num())
116 Вызывает State.InlinedStorage.Free(Context)
117 Вызывает UE_NET_ASSERT_EQ(0U, State.InlinedStorage.Num())
```

<a id="sym-725024"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 120 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,AdjustSizeGrowPreservesExistingData)
```

AST · строки 120–144

```
122 Объявляет — static const TestDataType TestDataArray[] = {1U, 2U, 3U, 4U, 5U ,6U ,7U ,8U};
124 Объявляет — TestState State;
126 Объявляет — FArrayStorage& Storage = State.Storage;
128 Вызывает Storage.AdjustSize(Context, 3U)
129 Вызывает UE_NET_ASSERT_EQ(3U, Storage.Num())
132 Вызывает InitializeWithTestData(Storage, TestDataArray, 3U)
135 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 3U))
136 Вызывает Storage.AdjustSize(Context, 8U)
137 Вызывает UE_NET_ASSERT_EQ(8U, Storage.Num())
140 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 3U))
143 Вызывает Storage.Free(Context)
```

<a id="sym-725025"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 146 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,AdjustSizeGrowPreservesExistingFromInlinedElements)
```

AST · строки 146–172

```
148 Объявляет — static const TestDataType TestDataArray[] = {1U, 2U, 3U, 4U, 5U ,6U ,7U ,8U};
150 Объявляет — TestState State;
152 Объявляет — FInlinedArrayStorage& Storage = State.InlinedStorage;
154 Вызывает Storage.AdjustSize(Context, 3U)
155 Вызывает UE_NET_ASSERT_EQ(3U, Storage.Num())
158 Вызывает InitializeWithTestData(Storage, TestDataArray, 3U)
161 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 3U))
164 Вызывает Storage.AdjustSize(Context, 8U)
165 Вызывает UE_NET_ASSERT_EQ(8U, Storage.Num())
168 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 3U))
171 Вызывает Storage.Free(Context)
```

<a id="sym-725026"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 174 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,AdjustSizeShrinkPreservesExistingExternalElementsWhenMovingToInlinedStorage)
```

AST · строки 174–200

```
176 Объявляет — static const TestDataType TestDataArray[] = {1U, 2U, 3U, 4U, 5U ,6U ,7U ,8U};
178 Объявляет — TestState State;
180 Объявляет — FInlinedArrayStorage& Storage = State.InlinedStorage;
182 Вызывает Storage.AdjustSize(Context, 8U)
183 Вызывает UE_NET_ASSERT_EQ(8U, Storage.Num())
186 Вызывает InitializeWithTestData(Storage, TestDataArray, 8U)
189 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 8U))
192 Вызывает Storage.AdjustSize(Context, NumInlinedElements)
193 Вызывает UE_NET_ASSERT_EQ(NumInlinedElements, Storage.Num())
196 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, NumInlinedElements))
199 Вызывает Storage.Free(Context)
```

<a id="sym-725027"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 202 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,AdjustSizeShrinkPreservesExistingExternalElements)
```

AST · строки 202–228

```
204 Объявляет — static const TestDataType TestDataArray[] = {1U, 2U, 3U, 4U, 5U ,6U ,7U ,8U};
206 Объявляет — TestState State;
208 Объявляет — FArrayStorage& Storage = State.Storage;
210 Вызывает Storage.AdjustSize(Context, 8U)
211 Вызывает UE_NET_ASSERT_EQ(8U, Storage.Num())
214 Вызывает InitializeWithTestData(Storage, TestDataArray, 8U)
217 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 8U))
220 Вызывает Storage.AdjustSize(Context, 3U)
221 Вызывает UE_NET_ASSERT_EQ(3U, Storage.Num())
224 Вызывает UE_NET_ASSERT_TRUE(Validate(Storage, TestDataArray, 3U))
227 Вызывает Storage.Free(Context)
```

<a id="sym-725028"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 230 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,CloneFromZeroedState)
```

AST · строки 230–249

```
232 Объявляет — using namespace UE::Net;
234 Объявляет — TestState ZeroedState;
235 Вызывает FMemory::Memzero(ZeroedState)
236 Объявляет — TestState TargetState;
239 Вызывает FMemory::Memcpy(TargetState, ZeroedState)
241 Вызывает UE_NET_ASSERT_EQ(0U, ZeroedState.Storage.Num())
242 Вызывает UE_NET_ASSERT_EQ(0U, ZeroedState.InlinedStorage.Num())
244 Вызывает TargetState.Storage.Clone(Context, ZeroedState.Storage)
245 Вызывает TargetState.InlinedStorage.Clone(Context, ZeroedState.InlinedStorage)
247 Вызывает UE_NET_ASSERT_EQ(TargetState.Storage.Num(), ZeroedState.Storage.Num())
248 Вызывает UE_NET_ASSERT_EQ(TargetState.InlinedStorage.Num(), ZeroedState.InlinedStorage.Num())
```

<a id="sym-725029"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 251 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,CloneFromZeroedStateToGarbageState)
```

AST · строки 251–269

```
253 Объявляет — using namespace UE::Net;
255 Объявляет — TestState ZeroedState;
256 Объявляет — TestState TargetState;
258 Вызывает FMemory::Memzero(ZeroedState)
259 Вызывает FMemory::Memset(&TargetState, uint8(-1), sizeof(TestState))
261 Вызывает UE_NET_ASSERT_EQ(0U, ZeroedState.Storage.Num())
262 Вызывает UE_NET_ASSERT_EQ(0U, ZeroedState.InlinedStorage.Num())
264 Вызывает TargetState.Storage.Clone(Context, ZeroedState.Storage)
265 Вызывает TargetState.InlinedStorage.Clone(Context, ZeroedState.InlinedStorage)
267 Вызывает UE_NET_ASSERT_EQ(TargetState.Storage.Num(), ZeroedState.Storage.Num())
268 Вызывает UE_NET_ASSERT_EQ(TargetState.InlinedStorage.Num(), ZeroedState.InlinedStorage.Num())
```

<a id="sym-725030"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 271 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,CloneFromDynamicStorage)
```

AST · строки 271–300

```
273 Объявляет — static const TestDataType TestDataArray[] = {1U, 2U, 3U, 4U, 5U ,6U ,7U ,8U};
275 Объявляет — TestState SourceState;
276 Объявляет — TestState TargetState;
279 Вызывает FMemory::Memcpy(TargetState, SourceState)
281 Объявляет — FArrayStorage& SourceStorage = SourceState.Storage;
282 Объявляет — FArrayStorage& TargetStorage = TargetState.Storage;
284 Вызывает SourceStorage.AdjustSize(Context, 8U)
285 Вызывает InitializeWithTestData(SourceStorage, TestDataArray, 8U)
288 Вызывает TargetStorage.Clone(Context, SourceStorage)
292 Вызывает FMemory::Memset(SourceStorage.GetData(), 0, SourceStorage.Num() * sizeof(TestDataType))
293 Вызывает SourceStorage.Free(Context)
296 Вызывает UE_NET_ASSERT_TRUE(Validate(TargetStorage, TestDataArray, 8U))
299 Вызывает TargetStorage.Free(Context)
```

<a id="sym-725031"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNetSerializerStorage.cpp, строка 302 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetSerializerStorageTest,CloneFromInlinedStorage)
```

AST · строки 302–333

```
304 Объявляет — static const TestDataType TestDataArray[] = {1U, 2U, 3U, 4U, 5U ,6U ,7U ,8U};
306 Объявляет — TestState SourceState;
307 Объявляет — TestState TargetState;
310 Вызывает FMemory::Memcpy(TargetState, SourceState)
312 Объявляет — FArrayStorage& SourceStorage = SourceState.Storage;
313 Объявляет — FArrayStorage& TargetStorage = TargetState.Storage;
315 Вызывает SourceStorage.AdjustSize(Context, NumInlinedElements)
316 Вызывает InitializeWithTestData(SourceStorage, TestDataArray, NumInlinedElements)
319 Вызывает TargetStorage.Clone(Context, SourceStorage)
322 Вызывает UE_NET_ASSERT_TRUE(Validate(TargetStorage, SourceStorage.GetData(), SourceStorage.Num()))
325 Вызывает FMemory::Memset(SourceStorage.GetData(), 0, SourceStorage.Num() * sizeof(TestDataType))
326 Вызывает SourceStorage.Free(Context)
329 Вызывает UE_NET_ASSERT_TRUE(Validate(TargetStorage, TestDataArray, NumInlinedElements))
332 Вызывает TargetStorage.Free(Context)
```

<a id="sym-725032"></a>

## UE::Net::Private::FTestNopNetSerializerFixture::FTestNopNetSerializerFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 13 · function

```
UE::Net::Private::FTestNopNetSerializerFixture::FTestNopNetSerializerFixture()
```

AST · строки 13–13

```
13 Инициализирует — : Serializer(nullptr)
13 Пустое тело функции.
```

<a id="sym-725033"></a>

## UE::Net::Private::FTestNopNetSerializerFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 16 · prototype

```
void UE::Net::Private::FTestNopNetSerializerFixture::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725034)

<a id="sym-725034"></a>

## UE::Net::Private::FTestNopNetSerializerFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 22 · function

```
void UE::Net::Private::FTestNopNetSerializerFixture::SetUp()
```

AST · строки 22–25

```
24 Записывает в Serializer значение &UE_NET_GET_SERIALIZER(FNopNetSerializer)
```

<a id="sym-725035"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 31 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,SerializerIsSetupCorrectly)
```

AST · строки 31–37

```
33 Вызывает UE_NET_ASSERT_EQ(Serializer->QuantizedTypeSize, uint16(0))
34 Вызывает UE_NET_ASSERT_EQ(Serializer->QuantizedTypeAlignment, uint16(1))
36 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Serializer->Traits, ~ENetSerializerTraits::None))
```

<a id="sym-725036"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 39 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,Serialize)
```

AST · строки 39–47

```
41 Объявляет — FNetSerializationContext Context;
43 Объявляет — FNetSerializeArgs Args = {};
44 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
45 Вызывает Serializer->Serialize(Context, Args)
46 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725037"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 49 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,Deserialize)
```

AST · строки 49–57

```
51 Объявляет — FNetSerializationContext Context;
53 Объявляет — FNetDeserializeArgs Args = {};
54 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
55 Вызывает Serializer->Deserialize(Context, Args)
56 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725038"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 59 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,SerializeDelta)
```

AST · строки 59–67

```
61 Объявляет — FNetSerializationContext Context;
63 Объявляет — FNetSerializeDeltaArgs Args = {};
64 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
65 Вызывает Serializer->SerializeDelta(Context, Args)
66 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725039"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 69 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,DeserializeDelta)
```

AST · строки 69–77

```
71 Объявляет — FNetSerializationContext Context;
73 Объявляет — FNetDeserializeDeltaArgs Args = {};
74 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
75 Вызывает Serializer->DeserializeDelta(Context, Args)
76 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725040"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 79 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,Quantize)
```

AST · строки 79–87

```
81 Объявляет — FNetSerializationContext Context;
83 Объявляет — FNetQuantizeArgs Args = {};
84 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
85 Вызывает Serializer->Quantize(Context, Args)
86 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725041"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 89 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,Dequantize)
```

AST · строки 89–97

```
91 Объявляет — FNetSerializationContext Context;
93 Объявляет — FNetDequantizeArgs Args = {};
94 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
95 Вызывает Serializer->Dequantize(Context, Args)
96 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725042"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 99 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,IsEqual)
```

AST · строки 99–108

```
101 Объявляет — FNetSerializationContext Context;
103 Объявляет — FNetIsEqualArgs Args = {};
104 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
105 Объявляет — const bool bIsEqual = Serializer->IsEqual(Context, Args);
106 Вызывает UE_NET_ASSERT_TRUE(bIsEqual)
107 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725043"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 110 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,Validate)
```

AST · строки 110–119

```
112 Объявляет — FNetSerializationContext Context;
114 Объявляет — FNetValidateArgs Args = {};
115 Записывает в Args.NetSerializerConfig значение Serializer->DefaultConfig
116 Объявляет — const bool bIsValid = Serializer->Validate(Context, Args);
117 Вызывает UE_NET_ASSERT_TRUE(bIsValid)
118 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
```

<a id="sym-725044"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 121 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,CloneDynamicState)
```

AST · строки 121–124

```
123 Вызывает UE_NET_ASSERT_EQ(Serializer->CloneDynamicState, NetCloneDynamicStateFunction(nullptr))
```

<a id="sym-725045"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestNopNetSerializer.cpp, строка 126 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestNopNetSerializerFixture,FreeDynamicState)
```

AST · строки 126–129

```
128 Вызывает UE_NET_ASSERT_EQ(Serializer->FreeDynamicState, NetFreeDynamicStateFunction(nullptr))
```

<a id="sym-725046"></a>

## UE::Net::Private::PrintObjectNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 16 · function

```
FTestMessage & UE::Net::Private::PrintObjectNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 16–19

```
18 Возвращает Message
```

<a id="sym-725047"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 21 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestObjectReference)
```

AST · строки 21–60

```
24 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
27 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectD = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
28 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectC = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
29 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectB = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
30 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectA = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
32 Записывает в ObjectA->RawObjectPtrRef значение ObjectB
33 Записывает в ObjectB->RawObjectPtrRef значение ObjectC
36 Записывает в ObjectD->RawObjectPtrRef значение ObjectA
39 Вызывает Server->NetUpdate()
40 Вызывает Server->SendAndDeliverTo(Client, true)
41 Вызывает Server->PostSendUpdate()
45 Объявляет — auto ClientObjectA = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectA->NetRefHandle);
46 Объявляет — auto ClientObjectB = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectB->NetRefHandle);
47 Объявляет — auto ClientObjectC = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectC->NetRefHandle);
48 Объявляет — auto ClientObjectD = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectD->NetRefHandle);
50 Вызывает UE_NET_ASSERT_NE(ClientObjectA, nullptr)
51 Вызывает UE_NET_ASSERT_NE(ClientObjectB, nullptr)
52 Вызывает UE_NET_ASSERT_NE(ClientObjectC, nullptr)
53 Вызывает UE_NET_ASSERT_NE(ClientObjectD, nullptr)
56 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectA->RawObjectPtrRef, (UObject*)ClientObjectB)
57 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectB->RawObjectPtrRef, (UObject*)ClientObjectC)
58 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectC->RawObjectPtrRef, (UObject*)nullptr)
59 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectD->RawObjectPtrRef, (UObject*)ClientObjectA)
```

<a id="sym-725048"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 62 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestCircularReference)
```

AST · строки 62–100

```
65 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
68 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectD = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
69 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectC = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
70 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectB = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
71 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectA = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
73 Записывает в ObjectA->RawObjectPtrRef значение ObjectB
74 Записывает в ObjectB->RawObjectPtrRef значение ObjectC
75 Записывает в ObjectC->RawObjectPtrRef значение ObjectD
76 Записывает в ObjectD->RawObjectPtrRef значение ObjectA
79 Вызывает Server->NetUpdate()
80 Вызывает Server->SendAndDeliverTo(Client, true)
81 Вызывает Server->PostSendUpdate()
85 Объявляет — auto ClientObjectA = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectA->NetRefHandle);
86 Объявляет — auto ClientObjectB = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectB->NetRefHandle);
87 Объявляет — auto ClientObjectC = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectC->NetRefHandle);
88 Объявляет — auto ClientObjectD = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectD->NetRefHandle);
90 Вызывает UE_NET_ASSERT_NE(ClientObjectA, nullptr)
91 Вызывает UE_NET_ASSERT_NE(ClientObjectB, nullptr)
92 Вызывает UE_NET_ASSERT_NE(ClientObjectC, nullptr)
93 Вызывает UE_NET_ASSERT_NE(ClientObjectD, nullptr)
96 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectA->RawObjectPtrRef, (UObject*)ClientObjectB)
97 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectB->RawObjectPtrRef, (UObject*)ClientObjectC)
98 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectC->RawObjectPtrRef, (UObject*)ClientObjectD)
99 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectD->RawObjectPtrRef, (UObject*)ClientObjectA)
```

<a id="sym-725049"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 102 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestCircularReferenceWithLimitedThroughput)
```

AST · строки 102–163

```
105 Вызывает Server->SetMaxSendPacketSize(136U)
108 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
111 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectD = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
112 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectC = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
113 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectB = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
114 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectA = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
116 Записывает в ObjectA->RawObjectPtrRef значение ObjectB
117 Записывает в ObjectB->RawObjectPtrRef значение ObjectC
118 Записывает в ObjectC->RawObjectPtrRef значение ObjectD
119 Записывает в ObjectD->RawObjectPtrRef значение ObjectA
122 Вызывает Server->NetUpdate()
123 Вызывает Server->SendAndDeliverTo(Client, true)
124 Вызывает Server->PostSendUpdate()
127 Вызывает Server->NetUpdate()
128 Вызывает Server->SendAndDeliverTo(Client, true)
129 Вызывает Server->PostSendUpdate()
132 Вызывает Server->NetUpdate()
133 Вызывает Server->SendAndDeliverTo(Client, true)
134 Вызывает Server->PostSendUpdate()
137 Вызывает Server->NetUpdate()
138 Вызывает Server->SendAndDeliverTo(Client, true)
139 Вызывает Server->PostSendUpdate()
142 Вызывает Server->NetUpdate()
143 Вызывает Server->SendAndDeliverTo(Client, true)
144 Вызывает Server->PostSendUpdate()
148 Объявляет — auto ClientObjectA = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectA->NetRefHandle);
149 Объявляет — auto ClientObjectB = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectB->NetRefHandle);
150 Объявляет — auto ClientObjectC = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectC->NetRefHandle);
151 Объявляет — auto ClientObjectD = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectD->NetRefHandle);
153 Вызывает UE_NET_ASSERT_NE(ClientObjectA, nullptr)
154 Вызывает UE_NET_ASSERT_NE(ClientObjectB, nullptr)
155 Вызывает UE_NET_ASSERT_NE(ClientObjectC, nullptr)
156 Вызывает UE_NET_ASSERT_NE(ClientObjectD, nullptr)
159 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectA->RawObjectPtrRef, (UObject*)ClientObjectB)
160 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectB->RawObjectPtrRef, (UObject*)ClientObjectC)
161 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectC->RawObjectPtrRef, (UObject*)ClientObjectD)
162 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectD->RawObjectPtrRef, (UObject*)ClientObjectA)
```

<a id="sym-725050"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 165 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestSoftObjectReferenceToDynamicObject)
```

AST · строки 165–191

```
168 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
171 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectB = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
172 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectA = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
174 Записывает в ObjectA->SoftObjectPtrRef значение ObjectB
177 Вызывает Server->NetUpdate()
178 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
179 Вызывает Server->PostSendUpdate()
183 Объявляет — auto ClientObjectA = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectA->NetRefHandle);
184 Объявляет — auto ClientObjectB = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ObjectB->NetRefHandle);
186 Вызывает UE_NET_ASSERT_NE(ClientObjectA, nullptr)
187 Вызывает UE_NET_ASSERT_NE(ClientObjectB, nullptr)
190 Вызывает UE_NET_ASSERT_EQ((UObject*)ClientObjectA->SoftObjectPtrRef.Get(), (UObject*)ClientObjectB)
```

<a id="sym-725051"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 193 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestGarbageObjectPtrReference)
```

AST · строки 193–223

```
196 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
199 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ObjectA = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
200 Объявляет — UTestReplicatedIrisObject* ObjectB = Server->CreateObject<UTestReplicatedIrisObject>();
202 Объявляет — void* FakeObject = FMemory::Malloc(sizeof(UTestReplicatedIrisObject), alignof(UTestReplicatedIrisObject));
203 Вызывает FMemory::Memcpy(FakeObject, ObjectB, sizeof(UTestReplicatedIrisObject))
204 Объявляет — FObjectPtr TestInvalidObjectPtr_Untyped((UObject*)FakeObject);
205 Объявляет — TObjectPtr<UObject> TestInvalidObjectPtr(TestInvalidObjectPtr_Untyped);
207 Записывает в ObjectA->RawObjectPtrRef значение TestInvalidObjectPtr
210 Вызывает Server->UpdateAndSend({Client})
212 Записывает в ObjectA->RawObjectPtrRef значение ObjectB
215 Вызывает FMemory::Memzero(FakeObject, sizeof(UTestReplicatedIrisObject))
216 Вызывает FMemory::Free(FakeObject)
219 Объявляет — TGuardValue<bool> IsIncrementalReachabilityPending(UE::GC::GIsIncrementalReachabilityPending, true);
222 Вызывает Server->UpdateAndSend({Client})
```

<a id="sym-725052"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectNetSerializer.cpp, строка 225 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestTypedObjectReference)
```

AST · строки 225–266

```
228 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
231 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
234 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ReplicatedIrisObjectWithObjectReference = Server->CreateObject<UTestReplicatedIrisObjectWithObjectReference>();
235 Объявляет — UTestReplicatedIrisObject* ReplicatedIrisObject = Server->CreateObject<UTestReplicatedIrisObject>();
238 Записывает в ServerObject->RawObjectPtrRef значение ReplicatedIrisObject
239 Записывает в ServerObject->WeakObjectPtrObjectRef значение ReplicatedIrisObject
240 Записывает в ServerObject->SoftObjectPtrRef значение ReplicatedIrisObject
244 Записывает в *(TObjectPtr<UTestReplicatedIrisObject>*)(&ServerObject->TypedRawObjectPtrRef) значение ReplicatedIrisObject
245 Записывает в *(TWeakObjectPtr<UTestReplicatedIrisObject>*)(&ServerObject->TypedWeakObjectPtrObjectRef) значение ReplicatedIrisObject
246 Записывает в *(TSoftObjectPtr<UTestReplicatedIrisObject>*)(&ServerObject->TypedSoftObjectPtrRef) значение ReplicatedIrisObject
250 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogIris, ELogVerbosity::Error)
251 Вызывает Server->UpdateAndSend({Client})
254 Объявляет — UTestReplicatedIrisObjectWithObjectReference* ClientObject = Client->GetObjectAs<UTestReplicatedIrisObjectWithObjectReference>(ServerObject->NetRefHandle);
255 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
258 Вызывает UE_NET_ASSERT_NE(ClientObject->RawObjectPtrRef.Get(), nullptr)
259 Вызывает UE_NET_ASSERT_NE(ClientObject->WeakObjectPtrObjectRef.Get(), nullptr)
260 Вызывает UE_NET_ASSERT_NE(ClientObject->SoftObjectPtrRef.Get(), nullptr)
263 Вызывает UE_NET_ASSERT_EQ(ClientObject->TypedRawObjectPtrRef.Get(), nullptr)
264 Вызывает UE_NET_ASSERT_EQ(ClientObject->TypedWeakObjectPtrObjectRef.Get(), nullptr)
265 Вызывает UE_NET_ASSERT_EQ(ClientObject->TypedSoftObjectPtrRef.Get(), nullptr)
```

<a id="sym-725053"></a>

## UTestObjectWithReferencesAsRemote::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectsAsRemoteReferencesSerialization.cpp, строка 9 · function

```
void UTestObjectWithReferencesAsRemote::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление Super::GetLifetimeReplicatedProps с аргументами OutLifetimeProps. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
```

<a id="sym-725054"></a>

## UTestObjectWithReferencesAsRemote::ClientRPCWithRawPointer_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectsAsRemoteReferencesSerialization.cpp, строка 14 · function

```
void UTestObjectWithReferencesAsRemote::ClientRPCWithRawPointer_Implementation(UObject * RawPointer)
```

Выполняет присваивание LastReceivedRawPointer из RawPointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в LastReceivedRawPointer значение RawPointer
```

<a id="sym-725055"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectsAsRemoteReferencesSerialization.cpp, строка 24 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemConfigOverrideRPCTestFixture,TestObjectsAsRemoteReferences)
```

AST · строки 24–69

```
26 Объявляет — FReplicationSystemTestNode::FReplicationSystemParamsOverride Params;
27 Записывает в Params.bUseRemoteObjectReferences значение true
30 Вызывает CreateServer(Params)
33 Объявляет — FReplicationSystemTestClient* Client = CreateClient(Params);
36 Объявляет — UTestObjectWithReferencesAsRemote* TestObject = Server->CreateObject<UTestObjectWithReferencesAsRemote>();
37 Объявляет — UReplicatedTestObject* ReferencedObject = Server->CreateObject<UReplicatedTestObject>();
39 Записывает в TestObject->bIsServerObject значение true
40 Записывает в TestObject->ReplicationSystem значение Server->GetReplicationSystem()
41 Вызывает Server->ReplicationSystem->SetOwningNetConnection(TestObject->NetRefHandle, Client->ConnectionIdOnServer)
43 Записывает в TestObject->ReplicatedTObjectPtr значение ReferencedObject
44 Записывает в TestObject->ReplicatedWeakObjectPtr значение ReferencedObject
45 Вызывает TestObject->ClientRPCWithRawPointer(ReferencedObject)
47 Вызывает Server->NetUpdate()
48 Вызывает Server->SendAndDeliverTo(Client, true)
49 Вызывает Server->PostSendUpdate()
51 Объявляет — UTestObjectWithReferencesAsRemote* ClientTestObject = Client->GetObjectAs<UTestObjectWithReferencesAsRemote>(TestObject->NetRefHandle);
52 Объявляет — UReplicatedTestObject* ClientReferencedObject = Client->GetObjectAs<UReplicatedTestObject>(ReferencedObject->NetRefHandle);
54 Вызывает UE_NET_ASSERT_NE(ClientTestObject, nullptr)
57 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->ReplicatedTObjectPtr)
58 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->ReplicatedWeakObjectPtr.IsValid())
59 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->LastReceivedRawPointer)
63 Вызывает UE_NET_ASSERT_EQ(ClientTestObject->ReplicatedTObjectPtr, ReferencedObject)
64 Вызывает UE_NET_ASSERT_EQ(ClientTestObject->ReplicatedWeakObjectPtr.Get(), ReferencedObject)
68 Вызывает UE_NET_ASSERT_EQ(ClientTestObject->LastReceivedRawPointer, ClientReferencedObject)
```

<a id="sym-725056"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectsAsRemoteReferencesSerialization.cpp, строка 71 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemConfigOverrideRPCTestFixture,TestObjectsAsRemoteReferencePaths)
```

AST · строки 71–134

```
73 Объявляет — FReplicationSystemTestNode::FReplicationSystemParamsOverride Params;
74 Записывает в Params.bUseRemoteObjectReferences значение true
77 Вызывает CreateServer(Params)
80 Объявляет — FReplicationSystemTestClient* Client = CreateClient(Params);
83 Объявляет — FScopedRemoteDelegateOverride ScopedDelegateOverride;
86 Объявляет — UTestObjectWithReferencesAsRemote* TestObject = Server->CreateObject<UTestObjectWithReferencesAsRemote>();
89 Объявляет — UTestNamedObject* ServerReferencedObject = NewObject<UTestNamedObject>(GetTransientPackage(), UTestNamedObject::StaticClass(), "TestNamedObject");
91 Записывает в TestObject->bIsServerObject значение true
92 Записывает в TestObject->ReplicationSystem значение Server->GetReplicationSystem()
93 Вызывает Server->ReplicationSystem->SetOwningNetConnection(TestObject->NetRefHandle, Client->ConnectionIdOnServer)
95 Записывает в TestObject->ReplicatedTObjectPtr значение ServerReferencedObject
96 Записывает в TestObject->ReplicatedWeakObjectPtr значение ServerReferencedObject
97 Вызывает TestObject->ClientRPCWithRawPointer(ServerReferencedObject)
99 Вызывает Server->NetUpdate()
100 Вызывает Server->SendTo(Client)
101 Вызывает Server->PostSendUpdate()
105 Вызывает ServerReferencedObject->MarkAsGarbage()
106 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
107 Записывает в ServerReferencedObject значение nullptr
109 Объявляет — UTestNamedObject* ClientReferencedObject = NewObject<UTestNamedObject>(GetTransientPackage(), UTestNamedObject::StaticClass(), "TestNamedObject");
112 Вызывает Server->DeliverTo(Client, true)
114 Объявляет — UTestObjectWithReferencesAsRemote* ClientTestObject = Client->GetObjectAs<UTestObjectWithReferencesAsRemote>(TestObject->NetRefHandle);
116 Вызывает UE_NET_ASSERT_NE(ClientTestObject, nullptr)
121 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->ReplicatedTObjectPtr)
123 Объявляет — UTestNamedObject* ClientResolvedTObjectProperty = Cast<UTestNamedObject>(ClientTestObject->ReplicatedTObjectPtr);
124 Вызывает UE_NET_ASSERT_EQ(ClientResolvedTObjectProperty, ClientReferencedObject)
127 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->ReplicatedWeakObjectPtr.IsValid())
129 Объявляет — UTestNamedObject* ClientResolvedWeakObjectProperty = Cast<UTestNamedObject>(ClientTestObject->ReplicatedWeakObjectPtr);
130 Вызывает UE_NET_ASSERT_EQ(ClientResolvedWeakObjectProperty, ClientReferencedObject)
133 Вызывает UE_NET_ASSERT_EQ(ClientTestObject->LastReceivedRawPointer, nullptr)
```

<a id="sym-725057"></a>

## UTestObjectWithReferencesAsRemote::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectsAsRemoteReferencesSerialization.h, строка 13 · prototype

```
void UTestObjectWithReferencesAsRemote::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725053)

<a id="sym-725058"></a>

## UTestObjectWithReferencesAsRemote::ClientRPCWithRawPointer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestObjectsAsRemoteReferencesSerialization.h, строка 23 · prototype

```
void UTestObjectWithReferencesAsRemote::ClientRPCWithRawPointer(UObject * RawPointer)
```

Явное объявление · строки 23–23

```
23 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientRPCWithRawPointer_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0726.md#sym-725054)

<a id="sym-725059"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::FTestOptionalPropertyNetSerializerFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 26 · function

```
UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::FTestOptionalPropertyNetSerializerFixture()
```

AST · строки 26–26

```
26 Инициализирует — : FReplicationSystemServerClientTestFixture()
26 Пустое тело функции.
```

<a id="sym-725060"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725108)

<a id="sym-725061"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 30 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725109)

<a id="sym-725062"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 33 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Serialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725110)

Комментарий исходника

```
Composable operations for testing the serializer
```

<a id="sym-725063"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 34 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Deserialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725111)

<a id="sym-725064"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 35 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725112)

<a id="sym-725065"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::DeserializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 36 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::DeserializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725113)

<a id="sym-725066"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 37 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Quantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725114)

<a id="sym-725067"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::QuantizeTwoStates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 38 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::QuantizeTwoStates()
```

[Разбор связанной реализации](symbols-0726.md#sym-725115)

<a id="sym-725068"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 39 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Dequantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725118)

<a id="sym-725069"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 40 · prototype

```
bool UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::IsEqual(bool bQuantized)
```

[Разбор связанной реализации](symbols-0726.md#sym-725119)

<a id="sym-725070"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Clone

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 41 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Clone()
```

[Разбор связанной реализации](symbols-0726.md#sym-725116)

<a id="sym-725071"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Validate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Validate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725120)

<a id="sym-725072"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::FreeQuantizedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 43 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::FreeQuantizedState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725117)

<a id="sym-725073"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetNonDefaultInstanceState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 46 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetNonDefaultInstanceState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725121)

Комментарий исходника

```
Modify some of the optional properties
```

<a id="sym-725074"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetNonDefaultArrayState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 49 · prototype

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetNonDefaultArrayState()
```

Комментарий исходника

```
Adds multiple elements, at least one uninitialized and at least two initialized with at least one modified property
```

<a id="sym-725075"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::AreEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 51 · prototype

```
bool UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::AreEqual(const OptionalPropertyType * Value0,const OptionalPropertyType * Value1)
```

[Разбор связанной реализации](symbols-0726.md#sym-725122)

<a id="sym-725076"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 53 · prototype

```
const FNetSerializer * UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializer() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725123)

<a id="sym-725077"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 54 · prototype

```
const FOptionalPropertyNetSerializerConfig * UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializerConfig() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725124)

<a id="sym-725078"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 79 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestTOptionalCanSetInt)
```

AST · строки 79–100

```
82 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
85 Объявляет — UTestOptionalPropertyNetSerializer_TestObject* ServerObject = Server->CreateObject<UTestOptionalPropertyNetSerializer_TestObject>();
87 Записывает в ServerObject->StructWithOptionals.OptInt значение 1
89 Вызывает Server->UpdateAndSend({Client})
92 Объявляет — UTestOptionalPropertyNetSerializer_TestObject* ClientObject = Client->GetObjectAs<UTestOptionalPropertyNetSerializer_TestObject>(ServerObject->NetRefHandle);
95 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
97 Вызывает UE_NET_ASSERT_TRUE(ServerObject->StructWithOptionals.OptInt == ClientObject->StructWithOptionals.OptInt)
99 Вызывает Server->UpdateAndSend({Client})
```

<a id="sym-725079"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 102 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestTOptionalDoesNotOverwriteNotReplicatedData)
```

AST · строки 102–133

```
105 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
108 Объявляет — UTestOptionalPropertyNetSerializer_TestObject* ServerObject = Server->CreateObject<UTestOptionalPropertyNetSerializer_TestObject>();
110 Вызывает ServerObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct.Emplace(FTestOptionalPropertyNetSerializer_NotFullyReplicatedStruct())
112 Вызывает Server->UpdateAndSend({Client})
115 Объявляет — UTestOptionalPropertyNetSerializer_TestObject* ClientObject = Client->GetObjectAs<UTestOptionalPropertyNetSerializer_TestObject>(ServerObject->NetRefHandle);
118 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
121 Вызывает UE_NET_ASSERT_EQ(ServerObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->NotReplicatedInt, ClientObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->NotReplicatedInt)
124 Операция — ++ServerObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->IntA
126 Записывает в ServerObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->NotReplicatedInt значение 7
128 Вызывает Server->UpdateAndSend({Client})
130 Вызывает UE_NET_ASSERT_EQ(ServerObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->IntA, ClientObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->IntA)
132 Вызывает UE_NET_ASSERT_NE(ServerObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->NotReplicatedInt, ClientObject->StructWithNotFullyReplicatedOptionalStruct.OptStruct->NotReplicatedInt)
```

<a id="sym-725080"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 135 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestTOptionalCanSetStruct)
```

AST · строки 135–157

```
138 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
141 Объявляет — UTestOptionalPropertyNetSerializer_TestObject* ServerObject = Server->CreateObject<UTestOptionalPropertyNetSerializer_TestObject>();
143 Объявляет — FTestOptionalPropertyNetSerializer_SimpleStruct OptStruct;
144 Записывает в OptStruct.IntA значение 1
145 Записывает в ServerObject->StructWithOptionals.OptStruct значение OptStruct
147 Вызывает Server->UpdateAndSend({Client})
150 Объявляет — UTestOptionalPropertyNetSerializer_TestObject* ClientObject = Client->GetObjectAs<UTestOptionalPropertyNetSerializer_TestObject>(ServerObject->NetRefHandle);
153 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
155 Вызывает UE_NET_ASSERT_EQ(ServerObject->StructWithOptionals.OptStruct.IsSet(), ClientObject->StructWithOptionals.OptStruct.IsSet())
156 Вызывает UE_NET_ASSERT_EQ(ServerObject->StructWithOptionals.OptStruct->IntA, ClientObject->StructWithOptionals.OptStruct->IntA)
```

<a id="sym-725081"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 160 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestQuantizeUninitialized)
```

Передаёт управление Quantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Quantize()
```

<a id="sym-725082"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 165 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestQuantizeInitialized)
```

AST · строки 165–169

```
167 Вызывает SetNonDefaultInstanceState()
168 Вызывает Quantize()
```

<a id="sym-725083"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 171 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeUninitialized)
```

AST · строки 171–176

```
173 Вызывает Quantize()
174 Вызывает Dequantize()
175 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725084"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 178 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeInitialized)
```

AST · строки 178–184

```
180 Вызывает SetNonDefaultInstanceState()
181 Вызывает Quantize()
182 Вызывает Dequantize()
183 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725085"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 186 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestSerializeUninitialized)
```

AST · строки 186–190

```
188 Вызывает Quantize()
189 Вызывает Serialize()
```

<a id="sym-725086"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 192 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestSerializeInitialized)
```

AST · строки 192–197

```
194 Вызывает SetNonDefaultInstanceState()
195 Вызывает Quantize()
196 Вызывает Serialize()
```

<a id="sym-725087"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 199 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDeserializeUninitialized)
```

AST · строки 199–205

```
201 Вызывает Quantize()
202 Вызывает Serialize()
203 Вызывает FreeQuantizedState()
204 Вызывает Deserialize()
```

<a id="sym-725088"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 207 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDeserializeInitialized)
```

AST · строки 207–214

```
209 Вызывает SetNonDefaultInstanceState()
210 Вызывает Quantize()
211 Вызывает Serialize()
212 Вызывает FreeQuantizedState()
213 Вызывает Deserialize()
```

<a id="sym-725089"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 216 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeSerializedUninitializedState)
```

AST · строки 216–224

```
218 Вызывает Quantize()
219 Вызывает Serialize()
220 Вызывает FreeQuantizedState()
221 Вызывает Deserialize()
222 Вызывает Dequantize()
223 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725090"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 226 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeSerializedInitializedState)
```

AST · строки 226–235

```
228 Вызывает SetNonDefaultInstanceState()
229 Вызывает Quantize()
230 Вызывает Serialize()
231 Вызывает FreeQuantizedState()
232 Вызывает Deserialize()
233 Вызывает Dequantize()
234 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725091"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 237 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestSerializeDeltaEqualUnsetInstances)
```

AST · строки 237–241

```
239 Вызывает QuantizeTwoStates()
240 Вызывает SerializeDelta()
```

<a id="sym-725092"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 243 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestSerializeDeltaNonEqualStates)
```

AST · строки 243–253

```
245 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
246 Обновляет OptionalProperty0->IntValue операцией += с 4711U
248 Вызывает OptionalProperty1.Emplace()
249 Обновляет OptionalProperty1->IntValue операцией += с 711U
251 Вызывает QuantizeTwoStates()
252 Вызывает SerializeDelta()
```

<a id="sym-725093"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 255 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDeserializeDeltaEqualUnsetInstances)
```

AST · строки 255–260

```
257 Вызывает QuantizeTwoStates()
258 Вызывает SerializeDelta()
259 Вызывает DeserializeDelta()
```

<a id="sym-725094"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 262 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDeserializeDeltaNonEqualStates)
```

AST · строки 262–273

```
264 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
265 Обновляет OptionalProperty0->IntValue операцией += с 4711U
267 Вызывает OptionalProperty1.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
268 Обновляет OptionalProperty1->IntValue операцией += с 711U
270 Вызывает QuantizeTwoStates()
271 Вызывает SerializeDelta()
272 Вызывает DeserializeDelta()
```

<a id="sym-725095"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 275 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeDeltaSerializedUnsetInstances)
```

AST · строки 275–283

```
277 Вызывает QuantizeTwoStates()
278 Вызывает SerializeDelta()
279 Вызывает DeserializeDelta()
280 Вызывает Dequantize()
282 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725096"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 285 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeDeltaSerializedNonEqualStates)
```

AST · строки 285–299

```
287 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
288 Обновляет OptionalProperty0->IntValue операцией += с 4711U
290 Вызывает OptionalProperty1.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
291 Обновляет OptionalProperty1->IntValue операцией += с 711U
293 Вызывает QuantizeTwoStates()
294 Вызывает SerializeDelta()
295 Вызывает DeserializeDelta()
296 Вызывает Dequantize()
298 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725097"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 301 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestCollectReferencesUninitialized)
```

AST · строки 301–314

```
303 Вызывает Quantize()
305 Объявляет — FNetReferenceCollector Collector;
307 Объявляет — FNetCollectReferencesArgs Args = {};
308 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
309 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
310 Записывает в Args.Collector значение NetSerializerValuePointer(&Collector)
311 Вызывает GetOptionalPropertyNetSerializer()->CollectNetReferences(NetSerializationContext, Args)
313 Вызывает UE_NET_ASSERT_EQ(Collector.GetCollectedReferences().Num(), 0)
```

<a id="sym-725098"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 316 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestCollectReferencesNoRef)
```

AST · строки 316–332

```
318 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
320 Вызывает Quantize()
322 Объявляет — FNetReferenceCollector Collector(ENetReferenceCollectorTraits::IncludeInvalidReferences);
324 Объявляет — FNetCollectReferencesArgs Args = {};
325 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
326 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
327 Записывает в Args.Collector значение NetSerializerValuePointer(&Collector)
329 Вызывает GetOptionalPropertyNetSerializer()->CollectNetReferences(NetSerializationContext, Args)
331 Вызывает UE_NET_ASSERT_EQ(Collector.GetCollectedReferences().Num(), 1)
```

<a id="sym-725099"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 334 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestCollectReferencesWithRef)
```

AST · строки 334–351

```
336 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
337 Записывает в OptionalProperty0->ObjectRef значение FTestOptionalPropertyNetSerializer_StructWithOptionals::StaticStruct()
339 Вызывает Quantize()
341 Объявляет — FNetReferenceCollector Collector(ENetReferenceCollectorTraits::IncludeInvalidReferences);
343 Объявляет — FNetCollectReferencesArgs Args = {};
344 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
345 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
346 Записывает в Args.Collector значение NetSerializerValuePointer(&Collector)
348 Вызывает GetOptionalPropertyNetSerializer()->CollectNetReferences(NetSerializationContext, Args)
350 Вызывает UE_NET_ASSERT_GE(Collector.GetCollectedReferences().Num(), 1)
```

<a id="sym-725100"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 353 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestCollectReferencesWithRefAndOptRef)
```

AST · строки 353–372

```
355 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
356 Записывает в OptionalProperty0->ObjectRef значение FTestOptionalPropertyNetSerializer_StructWithOptionals::StaticStruct()
358 Записывает в OptionalProperty0->OptObjectRef значение FTestOptionalPropertyNetSerializer_StructWithOptional::StaticStruct()
360 Вызывает Quantize()
362 Объявляет — FNetReferenceCollector Collector(ENetReferenceCollectorTraits::IncludeInvalidReferences);
364 Объявляет — FNetCollectReferencesArgs Args = {};
365 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
366 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
367 Записывает в Args.Collector значение NetSerializerValuePointer(&Collector)
369 Вызывает GetOptionalPropertyNetSerializer()->CollectNetReferences(NetSerializationContext, Args)
371 Вызывает UE_NET_ASSERT_GE(Collector.GetCollectedReferences().Num(), 2)
```

<a id="sym-725101"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 374 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestIsEqualExternal)
```

AST · строки 374–390

```
376 Объявляет — constexpr bool bUseQuantizedState = false;
379 Вызывает OptionalProperty0.Reset()
380 Вызывает OptionalProperty1.Reset()
381 Вызывает UE_NET_ASSERT_TRUE(IsEqual(bUseQuantizedState))
384 Вызывает SetNonDefaultInstanceState()
385 Вызывает UE_NET_ASSERT_FALSE(IsEqual(bUseQuantizedState))
388 Записывает в OptionalProperty1 значение OptionalProperty0
389 Вызывает UE_NET_ASSERT_TRUE(IsEqual(bUseQuantizedState))
```

<a id="sym-725102"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 392 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestIsEqualQuantized)
```

AST · строки 392–410

```
394 Объявляет — constexpr bool bUseQuantizedState = true;
397 Вызывает OptionalProperty0.Reset()
398 Вызывает Quantize()
399 Вызывает Clone()
400 Вызывает UE_NET_ASSERT_TRUE(IsEqual(bUseQuantizedState))
403 Вызывает SetNonDefaultInstanceState()
404 Вызывает Quantize()
405 Вызывает UE_NET_ASSERT_FALSE(IsEqual(bUseQuantizedState))
408 Вызывает Clone()
409 Вызывает UE_NET_ASSERT_TRUE(IsEqual(bUseQuantizedState))
```

<a id="sym-725103"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 412 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestValidate)
```

Передаёт управление Validate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает Validate()
```

<a id="sym-725104"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 417 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestOptionalPropertyNetSerializerFixture,TestDequantizeSerializedArrayWithOptionals)
```

AST · строки 417–435

```
419 Вызывает SetNonDefaultInstanceState()
422 Вызывает OptionalProperty0->ArrayWithOptionals.SetNum(10)
424 Записывает в OptionalProperty0->ArrayWithOptionals[0] значение 0
425 Записывает в OptionalProperty0->ArrayWithOptionals[3] значение 3
426 Записывает в OptionalProperty0->ArrayWithOptionals[9] значение 9
428 Вызывает Quantize()
429 Вызывает Serialize()
430 Вызывает FreeQuantizedState()
431 Вызывает Deserialize()
432 Вызывает Dequantize()
434 Вызывает UE_NET_ASSERT_TRUE(AreEqual(&OptionalProperty0, &OptionalProperty1))
```

<a id="sym-725105"></a>

## UTestOptionalPropertyNetSerializer_TestObject::UTestOptionalPropertyNetSerializer_TestObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 440 · function

```
UTestOptionalPropertyNetSerializer_TestObject::UTestOptionalPropertyNetSerializer_TestObject()
```

AST · строки 440–443

```
441 Инициализирует — : UReplicatedTestObject()
442 Пустое тело функции.
```

<a id="sym-725106"></a>

## UTestOptionalPropertyNetSerializer_TestObject::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 445 · function

```
void UTestOptionalPropertyNetSerializer_TestObject::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 445–452

```
447 Объявляет — FDoRepLifetimeParams Params;
448 Записывает в Params.bIsPushBased значение false
450 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UTestOptionalPropertyNetSerializer_TestObject, StructWithOptionals, Params)
451 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UTestOptionalPropertyNetSerializer_TestObject, StructWithNotFullyReplicatedOptionalStruct, Params)
```

<a id="sym-725107"></a>

## UTestOptionalPropertyNetSerializer_TestObject::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 454 · function

```
void UTestOptionalPropertyNetSerializer_TestObject::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-725108"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 463 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetUp()
```

AST · строки 463–489

```
465 Вызывает FReplicationSystemServerClientTestFixture::SetUp()
468 Записывает в InternalNetSerializationContext.ReplicationSystem значение Server->ReplicationSystem
470 Объявляет — FInternalNetSerializationContext TempInternalNetSerializationContext;
471 Объявляет — FInternalNetSerializationContext::FInitParameters TempInternalNetSerializationContextInitParams;
472 Записывает в TempInternalNetSerializationContextInitParams.ReplicationSystem значение Server->ReplicationSystem
473 Записывает в TempInternalNetSerializationContextInitParams.ObjectResolveContext.RemoteNetTokenStoreState значение Server->ReplicationSystem->GetNetTokenStore()->GetLocalNetTokenStoreState()
474 Вызывает TempInternalNetSerializationContext.Init(TempInternalNetSerializationContextInitParams)
476 Записывает в InternalNetSerializationContext значение MoveTemp(TempInternalNetSerializationContext)
477 Вызывает NetSerializationContext.SetInternalContext(&InternalNetSerializationContext)
479 Вызывает FMemory::Memzero(QuantizedBuffer, sizeof(QuantizedBuffer))
481 Записывает в bHasQuantizedState значение false
482 Записывает в bHasClonedQuantizedState значение false
484 Если (!StructWithOptionalsNetSerializerConfig.StateDescriptor.IsValid())
486   Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
487   Записывает в StructWithOptionalsNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestOptionalPropertyNetSerializer_StructWithOptional::StaticStruct(), Params)
```

<a id="sym-725109"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 491 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::TearDown()
```

AST · строки 491–499

```
493 Вызывает OptionalProperty0.Reset()
494 Вызывает OptionalProperty1.Reset()
496 Вызывает FreeQuantizedState()
498 Вызывает FReplicationSystemServerClientTestFixture::TearDown()
```

<a id="sym-725110"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 501 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Serialize()
```

AST · строки 501–520

```
504 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
507 Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
508 Объявляет — FNetSerializationContext Context(&Writer);
509 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
511 Объявляет — FNetSerializeArgs Args = {};
512 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
513 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
514 Вызывает GetOptionalPropertyNetSerializer()->Serialize(Context, Args)
516 Вызывает Writer.CommitWrites()
518 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
519 Вызывает UE_NET_ASSERT_GT(Writer.GetPosBits(), 0U)
```

<a id="sym-725111"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 522 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Deserialize()
```

AST · строки 522–542

```
525 Вызывает UE_NET_ASSERT_FALSE(bHasQuantizedState)
526 Вызывает UE_NET_ASSERT_GT(Writer.GetPosBytes(), 0U)
528 Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
530 Объявляет — FNetSerializationContext Context(&Reader);
531 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
533 Объявляет — FNetDeserializeArgs Args = {};
534 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
535 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
536 Вызывает GetOptionalPropertyNetSerializer()->Deserialize(Context, Args)
538 Записывает в bHasQuantizedState значение true
540 Вызывает UE_NET_ASSERT_FALSE(Context.HasErrorOrOverflow())
541 Вызывает UE_NET_ASSERT_GT(Reader.GetPosBits(), 0U)
```

<a id="sym-725112"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 544 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SerializeDelta()
```

AST · строки 544–565

```
547 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
548 Вызывает UE_NET_ASSERT_EQ(QuantizedStateCount, 2U)
551 Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
552 Объявляет — FNetSerializationContext Context(&Writer);
553 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
555 Объявляет — FNetSerializeDeltaArgs Args = {};
556 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
557 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
558 Записывает в Args.Prev значение NetSerializerValuePointer(&QuantizedBuffer[1])
559 Вызывает GetOptionalPropertyNetSerializer()->SerializeDelta(Context, Args)
561 Вызывает Writer.CommitWrites()
563 Вызывает UE_NET_ASSERT_FALSE(Context.HasErrorOrOverflow())
564 Вызывает UE_NET_ASSERT_GT(Writer.GetPosBits(), 0U)
```

<a id="sym-725113"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::DeserializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 567 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::DeserializeDelta()
```

AST · строки 567–588

```
570 Вызывает UE_NET_ASSERT_GT(Writer.GetPosBytes(), 0U)
572 Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
574 Объявляет — FNetSerializationContext Context(&Reader);
575 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
577 Объявляет — FNetDeserializeDeltaArgs Args = {};
578 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
579 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
580 Записывает в Args.Prev значение NetSerializerValuePointer(&QuantizedBuffer[1])
581 Вызывает GetOptionalPropertyNetSerializer()->DeserializeDelta(Context, Args)
583 Записывает в bHasQuantizedState значение true
584 Записывает в QuantizedStateCount значение 1
586 Вызывает UE_NET_ASSERT_FALSE(Context.HasErrorOrOverflow())
587 Вызывает UE_NET_ASSERT_GT(Reader.GetPosBits(), 0U)
```

<a id="sym-725114"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 590 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Quantize()
```

AST · строки 590–602

```
592 Объявляет — FNetQuantizeArgs Args = {};
593 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
594 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
595 Записывает в Args.Source значение NetSerializerValuePointer(&OptionalProperty0)
596 Вызывает GetOptionalPropertyNetSerializer()->Quantize(NetSerializationContext, Args)
598 Записывает в bHasQuantizedState значение true
599 Записывает в QuantizedStateCount значение 1
601 Вызывает UE_NET_ASSERT_FALSE(NetSerializationContext.HasError())
```

<a id="sym-725115"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::QuantizeTwoStates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 604 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::QuantizeTwoStates()
```

AST · строки 604–618

```
606 Вызывает Quantize()
608 Объявляет — FNetQuantizeArgs Args = {};
609 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
610 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[1])
611 Записывает в Args.Source значение NetSerializerValuePointer(&OptionalProperty1)
612 Вызывает GetOptionalPropertyNetSerializer()->Quantize(NetSerializationContext, Args)
614 Записывает в bHasQuantizedState значение true
615 Записывает в QuantizedStateCount значение 2
617 Вызывает UE_NET_ASSERT_FALSE(NetSerializationContext.HasError())
```

<a id="sym-725116"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Clone

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 620 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Clone()
```

AST · строки 620–635

```
623 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
625 Вызывает FMemory::Memcpy(ClonedQuantizedBuffer[0], QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
627 Объявляет — FNetCloneDynamicStateArgs Args = {};
628 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
629 Записывает в Args.Target значение NetSerializerValuePointer(&ClonedQuantizedBuffer[0])
630 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
631 Вызывает GetOptionalPropertyNetSerializer()->CloneDynamicState(NetSerializationContext, Args)
633 Записывает в bHasClonedQuantizedState значение true
634 Записывает в ClonedQuantizedStateCount значение 1
```

<a id="sym-725117"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::FreeQuantizedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 637 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::FreeQuantizedState()
```

AST · строки 637–665

```
639 Объявляет — FNetFreeDynamicStateArgs Args = {};
640 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
642 Если (bHasQuantizedState)
644   Цикл — for (uint32 StateIt = 0, StateEndIt = QuantizedStateCount; StateIt != StateEndIt; ++StateIt)
646     Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[StateIt])
647     Вызывает GetOptionalPropertyNetSerializer()->FreeDynamicState(NetSerializationContext, Args)
649     Вызывает FMemory::Memzero(&QuantizedBuffer[StateIt], sizeof(QuantizedBuffer[StateIt]))
651   Записывает в bHasQuantizedState значение false
654 Если (bHasClonedQuantizedState)
656   Цикл — for (uint32 StateIt = 0, StateEndIt = ClonedQuantizedStateCount; StateIt != StateEndIt; ++StateIt)
658     Записывает в Args.Source значение NetSerializerValuePointer(&ClonedQuantizedBuffer[StateIt])
659     Вызывает GetOptionalPropertyNetSerializer()->FreeDynamicState(NetSerializationContext, Args)
661     Вызывает FMemory::Memzero(&ClonedQuantizedBuffer[StateIt], sizeof(ClonedQuantizedBuffer[StateIt]))
663   Записывает в bHasClonedQuantizedState значение false
```

<a id="sym-725118"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 667 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Dequantize()
```

AST · строки 667–676

```
669 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
671 Объявляет — FNetDequantizeArgs Args = {};
672 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
673 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
674 Записывает в Args.Target значение NetSerializerValuePointer(&OptionalProperty1)
675 Вызывает GetOptionalPropertyNetSerializer()->Dequantize(NetSerializationContext, Args)
```

<a id="sym-725119"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 678 · function

```
bool UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::IsEqual(bool bQuantized)
```

AST · строки 678–709

```
680 Если (bQuantized)
682   Вызывает UE_NET_EXPECT_TRUE(bHasQuantizedState)
683   Если (!bHasQuantizedState)
685     Возвращает false
688   Вызывает UE_NET_EXPECT_TRUE(bHasClonedQuantizedState)
689   Если (!bHasClonedQuantizedState)
691     Возвращает false
695 Объявляет — FNetIsEqualArgs Args = {};
696 Если (bQuantized)
698   Записывает в Args.Source0 значение NetSerializerValuePointer(&QuantizedBuffer[0])
699   Записывает в Args.Source1 значение NetSerializerValuePointer(&ClonedQuantizedBuffer[0])
701 Иначе
703   Записывает в Args.Source0 значение NetSerializerValuePointer(&OptionalProperty0)
704   Записывает в Args.Source1 значение NetSerializerValuePointer(&OptionalProperty1)
706 Записывает в Args.bStateIsQuantized значение bQuantized
707 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
708 Возвращает GetOptionalPropertyNetSerializer()->IsEqual(NetSerializationContext, Args)
```

<a id="sym-725120"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Validate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 711 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::Validate()
```

AST · строки 711–718

```
713 Объявляет — FNetValidateArgs Args = {};
714 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(GetOptionalPropertyNetSerializerConfig())
715 Записывает в Args.Source значение NetSerializerValuePointer(&OptionalProperty0)
717 Вызывает GetOptionalPropertyNetSerializer()->Validate(NetSerializationContext, Args)
```

<a id="sym-725121"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetNonDefaultInstanceState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 720 · function

```
void UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::SetNonDefaultInstanceState()
```

AST · строки 720–724

```
722 Вызывает OptionalProperty0.Emplace(FTestOptionalPropertyNetSerializer_StructWithOptionals())
723 Обновляет OptionalProperty0->IntValue операцией += с 13
```

<a id="sym-725122"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::AreEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 726 · function

```
bool UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::AreEqual(const OptionalPropertyType * Value0,const OptionalPropertyType * Value1)
```

AST · строки 726–731

```
728 Объявляет — const FOptionalPropertyNetSerializerConfig* Config = GetOptionalPropertyNetSerializerConfig();
730 Возвращает Config->Property->Identical(Value0, Value1, 0)
```

<a id="sym-725123"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 733 · function

```
const FNetSerializer * UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializer() const
```

AST · строки 733–741

```
735 Если (const FReplicationStateDescriptor* Desc = StructWithOptionalsNetSerializerConfig.StateDescriptor.GetReference())
737   Возвращает Desc->MemberSerializerDescriptors[0].Serializer
740 Возвращает nullptr
```

<a id="sym-725124"></a>

## UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.cpp, строка 743 · function

```
const FOptionalPropertyNetSerializerConfig * UE::Net::Private::FTestOptionalPropertyNetSerializerFixture::GetOptionalPropertyNetSerializerConfig() const
```

AST · строки 743–751

```
745 Если (const FReplicationStateDescriptor* Desc = StructWithOptionalsNetSerializerConfig.StateDescriptor.GetReference())
747   Возвращает static_cast<const FOptionalPropertyNetSerializerConfig*>(Desc->MemberSerializerDescriptors[0].SerializerConfig)
750 Возвращает nullptr
```

<a id="sym-725125"></a>

## UTestOptionalPropertyNetSerializer_TestObject::UTestOptionalPropertyNetSerializer_TestObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.h, строка 101 · prototype

```
UTestOptionalPropertyNetSerializer_TestObject::UTestOptionalPropertyNetSerializer_TestObject()
```

[Разбор связанной реализации](symbols-0726.md#sym-725105)

<a id="sym-725126"></a>

## UTestOptionalPropertyNetSerializer_TestObject::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestOptionalPropertyNetSerializer.h, строка 103 · prototype

```
void UTestOptionalPropertyNetSerializer_TestObject::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Fragments,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0726.md#sym-725107)

<a id="sym-725127"></a>

## UE::Net::Private::PrintPackedIntNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintPackedIntNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message
```

<a id="sym-725128"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TTestPackedIntNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 21 · function

```
UE::Net::Private::TTestPackedIntNetSerializer::TTestPackedIntNetSerializer(const FNetSerializer & Serializer)
```

AST · строки 21–21

```
21 Инициализирует — : Super(Serializer)
21 Пустое тело функции.
```

<a id="sym-725129"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 23 · prototype

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725135)

<a id="sym-725130"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 24 · prototype

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725136)

<a id="sym-725131"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 25 · prototype

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725137)

<a id="sym-725132"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestSmallValuesArePacked

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestSmallValuesArePacked()
```

[Разбор связанной реализации](symbols-0726.md#sym-725138)

<a id="sym-725133"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_PACKEDINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 66 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_PACKEDINT_NETSERIALIZER_TEST(FTestPackedInt64NetSerializer,FPackedInt64NetSerializer,int64)
```

[Одноимённые определения макроса](macros.md#macro-1962)

<a id="sym-725134"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_PACKEDINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 67 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_PACKEDINT_NETSERIALIZER_TEST(FTestPackedInt32NetSerializer,FPackedInt32NetSerializer,int32)
```

[Одноимённые определения макроса](macros.md#macro-1962)

<a id="sym-725135"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 79 · function

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestIsEqual()
```

AST · строки 79–105

```
81 Объявляет — SourceType CompareValues[2][sizeof(Values)/sizeof(Values[0])];
82 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
83 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
85   Записывает в CompareValues[0][ValueIt] значение Values[ValueIt]
86   Записывает в ExpectedResults[0][ValueIt] значение true
88 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
90   Записывает в CompareValues[1][ValueIt] значение ~Values[ValueIt]
91   Записывает в ExpectedResults[1][ValueIt] значение false
96 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
98   Объявляет — constexpr bool bQuantizedCompare = false;
99   Объявляет — const bool bSuccess = Super::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, Config, bQuantizedCompare);
100   Если (!bSuccess)
102     Завершает вызов без значения
```

<a id="sym-725136"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 108 · function

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestSerialize()
```

AST · строки 108–125

```
110 Объявляет — SourceType ExpectedValues[sizeof(Values) / sizeof(Values[0])];
111 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
113   Записывает в ExpectedValues[ValueIt] значение Values[ValueIt]
116 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
118   Объявляет — constexpr bool bQuantizedCompare = false;
119   Объявляет — const bool bSuccess = Super::TestSerialize(Values, ExpectedValues, ValueCount, Config, bQuantizedCompare);
120   Если (!bSuccess)
122     Завершает вызов без значения
```

<a id="sym-725137"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 128 · function

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestSerializeDelta()
```

Передаёт управление Super::TestSerializeDelta с аргументами Values, ValueCount, Config. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Super::TestSerializeDelta(Values, ValueCount, Config)
```

<a id="sym-725138"></a>

## UE::Net::Private::TTestPackedIntNetSerializer::TestSmallValuesArePacked

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedIntNetSerializer.cpp, строка 134 · function

```
void UE::Net::Private::TTestPackedIntNetSerializer::TestSmallValuesArePacked()
```

AST · строки 134–148

```
136 Объявляет — constexpr SourceType SmallValue = SourceType(0);
137 Объявляет — constexpr SourceType LargeValue = std::numeric_limits<SourceType>::max();
139 Объявляет — const bool bSerializedSmallValue = this->Serialize(Config, NetSerializerValuePointer(&SmallValue));
140 Вызывает UE_NET_ASSERT_TRUE_MSG(bSerializedSmallValue, "Failed serializing " << SmallValue)
141 Объявляет — const uint32 SmallValueBits = this->Writer.GetPosBits();
143 Объявляет — const bool bSerializedLargeValue = this->Serialize(Config, NetSerializerValuePointer(&LargeValue));
144 Вызывает UE_NET_ASSERT_TRUE_MSG(bSerializedLargeValue, "Failed serializing " << LargeValue)
145 Объявляет — const uint32 LargeValueBits = this->Writer.GetPosBits();
147 Вызывает UE_NET_ASSERT_LT_MSG(SmallValueBits, LargeValueBits, "Bits serialized for small value (" << SmallValue << ") should've been less than for large value (" << LargeValue << ")")
```

<a id="sym-725139"></a>

## UE::Net::Private::PrintPackedUintNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintPackedUintNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message
```

<a id="sym-725140"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TTestPackedUintNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 21 · function

```
UE::Net::Private::TTestPackedUintNetSerializer::TTestPackedUintNetSerializer(const FNetSerializer & Serializer)
```

AST · строки 21–21

```
21 Инициализирует — : Super(Serializer)
21 Пустое тело функции.
```

<a id="sym-725141"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 23 · prototype

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725147)

<a id="sym-725142"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 24 · prototype

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725148)

<a id="sym-725143"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 25 · prototype

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725149)

<a id="sym-725144"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestSmallValuesArePacked

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestSmallValuesArePacked()
```

[Разбор связанной реализации](symbols-0726.md#sym-725150)

<a id="sym-725145"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_PACKEDUINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 66 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_PACKEDUINT_NETSERIALIZER_TEST(FTestPackedUint64NetSerializer,FPackedUint64NetSerializer,uint64)
```

[Одноимённые определения макроса](macros.md#macro-1963)

<a id="sym-725146"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_PACKEDUINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 67 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_PACKEDUINT_NETSERIALIZER_TEST(FTestPackedUint32NetSerializer,FPackedUint32NetSerializer,uint32)
```

[Одноимённые определения макроса](macros.md#macro-1963)

<a id="sym-725147"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 79 · function

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestIsEqual()
```

AST · строки 79–105

```
81 Объявляет — SourceType CompareValues[2][sizeof(Values)/sizeof(Values[0])];
82 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
83 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
85   Записывает в CompareValues[0][ValueIt] значение Values[ValueIt]
86   Записывает в ExpectedResults[0][ValueIt] значение true
88 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
90   Записывает в CompareValues[1][ValueIt] значение ~Values[ValueIt]
91   Записывает в ExpectedResults[1][ValueIt] значение false
96 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
98   Объявляет — constexpr bool bQuantizedCompare = false;
99   Объявляет — const bool bSuccess = Super::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, Config, bQuantizedCompare);
100   Если (!bSuccess)
102     Завершает вызов без значения
```

<a id="sym-725148"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 108 · function

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestSerialize()
```

AST · строки 108–125

```
110 Объявляет — SourceType ExpectedValues[sizeof(Values) / sizeof(Values[0])];
111 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
113   Записывает в ExpectedValues[ValueIt] значение Values[ValueIt]
116 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
118   Объявляет — constexpr bool bQuantizedCompare = false;
119   Объявляет — const bool bSuccess = Super::TestSerialize(Values, ExpectedValues, ValueCount, Config, bQuantizedCompare);
120   Если (!bSuccess)
122     Завершает вызов без значения
```

<a id="sym-725149"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 128 · function

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestSerializeDelta()
```

Передаёт управление Super::TestSerializeDelta с аргументами Values, ValueCount, Config. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Super::TestSerializeDelta(Values, ValueCount, Config)
```

<a id="sym-725150"></a>

## UE::Net::Private::TTestPackedUintNetSerializer::TestSmallValuesArePacked

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedUintNetSerializer.cpp, строка 134 · function

```
void UE::Net::Private::TTestPackedUintNetSerializer::TestSmallValuesArePacked()
```

AST · строки 134–148

```
136 Объявляет — constexpr SourceType SmallValue = SourceType(0);
137 Объявляет — constexpr SourceType LargeValue = std::numeric_limits<SourceType>::max();
139 Объявляет — const bool bSerializedSmallValue = this->Serialize(Config, NetSerializerValuePointer(&SmallValue));
140 Вызывает UE_NET_ASSERT_TRUE_MSG(bSerializedSmallValue, "Failed serializing " << SmallValue)
141 Объявляет — const uint32 SmallValueBits = this->Writer.GetPosBits();
143 Объявляет — const bool bSerializedLargeValue = this->Serialize(Config, NetSerializerValuePointer(&LargeValue));
144 Вызывает UE_NET_ASSERT_TRUE_MSG(bSerializedLargeValue, "Failed serializing " << LargeValue)
145 Объявляет — const uint32 LargeValueBits = this->Writer.GetPosBits();
147 Вызывает UE_NET_ASSERT_LT_MSG(SmallValueBits, LargeValueBits, "Bits serialized for small value (" << SmallValue << ") should've been less than for large value (" << LargeValue << ")")
```

<a id="sym-725151"></a>

## UE::Net::Private::PrintPackedVectorNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 11 · function

```
FTestMessage & UE::Net::Private::PrintPackedVectorNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 11–14

```
13 Возвращает Message
```

<a id="sym-725152"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::IsAlmostEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 21 · prototype

```
bool UE::Net::Private::FTestPackedVectorNetSerializerBase::IsAlmostEqual(NetSerializerValuePointer Value0,NetSerializerValuePointer Value1,float MaxAbsDiff,int32 MaxUlpDiff)
```

[Разбор связанной реализации](symbols-0726.md#sym-725190)

<a id="sym-725153"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::FTestPackedVectorNetSerializerBase

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 24 · prototype

```
UE::Net::Private::FTestPackedVectorNetSerializerBase::FTestPackedVectorNetSerializerBase(const FNetSerializer & NetSerializer,const FNetSerializerConfig & NetSerializerConfig)
```

[Разбор связанной реализации](symbols-0726.md#sym-725183)

<a id="sym-725154"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 26 · prototype

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725188)

<a id="sym-725155"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerialize(float MaxAbsDiff,int32 MaxUlpDiff)
```

[Разбор связанной реализации](symbols-0726.md#sym-725184)

<a id="sym-725156"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeBadValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 28 · prototype

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeBadValues()
```

[Разбор связанной реализации](symbols-0726.md#sym-725186)

<a id="sym-725157"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 29 · prototype

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725187)

<a id="sym-725158"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 30 · prototype

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725189)

<a id="sym-725159"></a>

## UE::Net::Private::FTestVectorNetQuantizeNetSerializer::FTestVectorNetQuantizeNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 84 · prototype

```
UE::Net::Private::FTestVectorNetQuantizeNetSerializer::FTestVectorNetQuantizeNetSerializer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725198)

<a id="sym-725160"></a>

## UE::Net::Private::FTestVectorNetQuantize10NetSerializer::FTestVectorNetQuantize10NetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 92 · prototype

```
UE::Net::Private::FTestVectorNetQuantize10NetSerializer::FTestVectorNetQuantize10NetSerializer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725199)

<a id="sym-725161"></a>

## UE::Net::Private::FTestVectorNetQuantize100NetSerializer::FTestVectorNetQuantize100NetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 100 · prototype

```
UE::Net::Private::FTestVectorNetQuantize100NetSerializer::FTestVectorNetQuantize100NetSerializer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725200)

<a id="sym-725162"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::FTestVectorNetQuantizeNormalNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 108 · prototype

```
UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::FTestVectorNetQuantizeNormalNetSerializer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725191)

<a id="sym-725163"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 110 · prototype

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725196)

<a id="sym-725164"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 111 · prototype

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize(float MaxAbsDiff,int32 MaxUlpDiff)
```

[Разбор связанной реализации](symbols-0726.md#sym-725192)

<a id="sym-725165"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 112 · prototype

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725195)

<a id="sym-725166"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 113 · prototype

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725197)

<a id="sym-725167"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 166 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize с аргументами 1.0f, 1. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает TestSerialize(1.0f, 1)
```

<a id="sym-725168"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 177 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает TestSerializeDelta()
```

<a id="sym-725169"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 182 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает TestIsEqual()
```

<a id="sym-725170"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 187 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает TestValidate()
```

<a id="sym-725171"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 193 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize10NetSerializer,TestSerialize)
```

Передаёт управление TestSerialize с аргументами 0.125f, 1. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает TestSerialize(0.125f, 1)
```

<a id="sym-725172"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 198 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize10NetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает TestSerializeDelta()
```

<a id="sym-725173"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 203 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize10NetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает TestIsEqual()
```

<a id="sym-725174"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 208 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize10NetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает TestValidate()
```

<a id="sym-725175"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 214 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize100NetSerializer,TestSerialize)
```

Передаёт управление TestSerialize с аргументами 0.0078125f, 1. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает TestSerialize(0.0078125f, 1)
```

<a id="sym-725176"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 219 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize100NetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает TestSerializeDelta()
```

<a id="sym-725177"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 224 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize100NetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает TestIsEqual()
```

<a id="sym-725178"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 229 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantize100NetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает TestValidate()
```

<a id="sym-725179"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 235 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNormalNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize с аргументами 1.0f/32767.0f, 1. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает TestSerialize(1.0f/32767.0f, 1)
```

<a id="sym-725180"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 240 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNormalNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает TestSerializeDelta()
```

<a id="sym-725181"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 245 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNormalNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает TestIsEqual()
```

<a id="sym-725182"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 250 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetQuantizeNormalNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает TestValidate()
```

<a id="sym-725183"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::FTestPackedVectorNetSerializerBase

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 256 · function

```
UE::Net::Private::FTestPackedVectorNetSerializerBase::FTestPackedVectorNetSerializerBase(const FNetSerializer & NetSerializer,const FNetSerializerConfig & InNetSerializerConfig)
```

AST · строки 256–260

```
257 Инициализирует — : Super(NetSerializer) , NetSerializerConfig(InNetSerializerConfig)
259 Пустое тело функции.
```

<a id="sym-725184"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 262 · function

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerialize(float MaxAbsDiff,int32 MaxUlpDiff)
```

AST · строки 262–275

```
264 Объявляет — const auto& EqualityFunc = [MaxAbsDiff, MaxUlpDiff](NetSerializerValuePointer Value0, NetSerializerValuePointer Value1) -> bool { return IsAlmostEqual(Value0, Value1, MaxAbsDiff, MaxUlpDiff); };
266 Перебор — for (const bool bQuantizedCompare : {false, true})
268   Объявляет — TOptional<TFunctionRef<bool(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)>> CompareFunc;
269   Если (!bQuantizedCompare)
271     Записывает в CompareFunc значение EqualityFunc
273   Вызывает Super::TestSerialize(Values, Values, ValueCount, NetSerializerConfig, bQuantizedCompare, CompareFunc)
```

<a id="sym-725185"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerialize::__anon5888617f0102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 264 · function

```
bool UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerialize::__anon5888617f0102(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [MaxAbsDiff, MaxUlpDiff]
264 Возвращает IsAlmostEqual(Value0, Value1, MaxAbsDiff, MaxUlpDiff)
```

<a id="sym-725186"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeBadValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 277 · function

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeBadValues()
```

AST · строки 277–283

```
279 Перебор — for (const bool bQuantizedCompare : {false, true})
281   Вызывает Super::TestSerialize(reinterpret_cast<const FVector*>(BadValues), reinterpret_cast<const FVector*>(ExpectedBadValues), BadValueCount, NetSerializerConfig, bQuantizedCompare)
```

<a id="sym-725187"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 285 · function

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestSerializeDelta()
```

Передаёт управление Super::TestSerializeDelta с аргументами Values, ValueCount, NetSerializerConfig. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает Super::TestSerializeDelta(Values, ValueCount, NetSerializerConfig)
```

<a id="sym-725188"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 290 · function

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestIsEqual()
```

AST · строки 290–317

```
292 Объявляет — FVector CompareValues[2][sizeof(Values)/sizeof(Values[0])];
293 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
295 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
298   Вызывает FPlatformMemory::Memcpy(&CompareValues[0][ValueIt], &Values[ValueIt], sizeof(FVector))
299   Записывает в ExpectedResults[0][ValueIt] значение true
301 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
304   Вызывает FPlatformMemory::Memcpy(&CompareValues[1][ValueIt], &Values[(ValueIt + 1) % ValueCount], sizeof(FVector))
305   Записывает в ExpectedResults[1][ValueIt] значение false
308 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
310   Объявляет — constexpr bool bQuantizedCompare = true;
311   Объявляет — bool bSuccess = Super::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, NetSerializerConfig, bQuantizedCompare);
312   Если (!bSuccess)
314     Завершает вызов без значения
```

<a id="sym-725189"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 319 · function

```
void UE::Net::Private::FTestPackedVectorNetSerializerBase::TestValidate()
```

AST · строки 319–346

```
323 Операция — static_assert(sizeof(BadValues[0]) == sizeof(FVector), "Expected FVector to have the same size as three floats.");
324 Объявляет — const bool ExpectedResults[BadValueCount] = {};
325 Объявляет — const bool bSuccess = Super::TestValidate(reinterpret_cast<const FVector*>(BadValues), ExpectedResults, BadValueCount, NetSerializerConfig);
326 Если (!bSuccess)
328   Завершает вызов без значения
334 Объявляет — bool ExpectedResults[ValueCount];
335 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
337   Записывает в ExpectedResults[ValueIt] значение true
340 Объявляет — const bool bSuccess = Super::TestValidate(Values, ExpectedResults, ValueCount, NetSerializerConfig);
341 Если (!bSuccess)
343   Завершает вызов без значения
```

<a id="sym-725190"></a>

## UE::Net::Private::FTestPackedVectorNetSerializerBase::IsAlmostEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 348 · function

```
bool UE::Net::Private::FTestPackedVectorNetSerializerBase::IsAlmostEqual(NetSerializerValuePointer Value0,NetSerializerValuePointer Value1,float MaxAbsDiff,int32 MaxUlpDiff)
```

AST · строки 348–366

```
351 Объявляет — const FVector V0 = *reinterpret_cast<FVector*>(Value0);
352 Объявляет — const FVector V1 = *reinterpret_cast<FVector*>(Value1);
353 Объявляет — const ScalarType AbsDiffX = FMath::Abs(V0.X - V1.X);
354 Объявляет — const ScalarType AbsDiffY = FMath::Abs(V0.Y - V1.Y);
355 Объявляет — const ScalarType AbsDiffZ = FMath::Abs(V0.Z - V1.Z);
357 Объявляет — const bool EqualUlpX = FMath::IsNearlyEqualByULP(V0.X, V1.X, MaxUlpDiff);
358 Объявляет — const bool EqualUlpY = FMath::IsNearlyEqualByULP(V0.Y, V1.Y, MaxUlpDiff);
359 Объявляет — const bool EqualUlpZ = FMath::IsNearlyEqualByULP(V0.Z, V1.Z, MaxUlpDiff);
360 Если (((AbsDiffX <= MaxAbsDiff) || EqualUlpX) && ((AbsDiffY <= MaxAbsDiff) || EqualUlpY) && ((AbsDiffZ <= MaxAbsDiff) || EqualUlpZ))
362   Возвращает true
365 Возвращает false
```

<a id="sym-725191"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::FTestVectorNetQuantizeNormalNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 368 · function

```
UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::FTestVectorNetQuantizeNormalNetSerializer()
```

AST · строки 368–372

```
369 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FVectorNetQuantizeNormalNetSerializer)) , NetSerializerConfig(*UE_NET_GET_SERIALIZER(FVectorNetQuantizeNormalNetSerializer).DefaultConfig)
371 Пустое тело функции.
```

<a id="sym-725192"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 374 · function

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize(float MaxAbsDiff,int32 MaxUlpDiff)
```

AST · строки 374–400

```
376 Объявляет — const auto& EqualityFunc = [MaxAbsDiff, MaxUlpDiff](NetSerializerValuePointer Value0, NetSerializerValuePointer Value1) -> bool { return FTestPackedVectorNetSerializerBase::IsAlmostEqual(Value0, Value1, MaxAbsDiff, MaxUlpDiff); };
378 Перебор — for (const bool bQuantizedCompare : {false, true})
380   Объявляет — TOptional<TFunctionRef<bool(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)>> CompareFunc;
381   Если (!bQuantizedCompare)
383     Записывает в CompareFunc значение EqualityFunc
385   Вызывает Super::TestSerialize(Values, Values, ValueCount, NetSerializerConfig, bQuantizedCompare, CompareFunc)
388 Объявляет — const auto& ExactEqualityFunc = [MaxAbsDiff, MaxUlpDiff](NetSerializerValuePointer Value0, NetSerializerValuePointer Value1) -> bool { return *reinterpret_cast<const FVector*>(Value0) == *reinterpret_cast<const FVector*>(Value1); };
391 Перебор — for (const bool bQuantizedCompare : {false, true})
393   Объявляет — TOptional<TFunctionRef<bool(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)>> CompareFunc;
394   Если (!bQuantizedCompare)
396     Записывает в CompareFunc значение ExactEqualityFunc
398   Вызывает Super::TestSerialize(ExactValues, ExactValues, ExactValueCount, NetSerializerConfig, bQuantizedCompare, CompareFunc)
```

<a id="sym-725193"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize::__anon5888617f0202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 376 · function

```
bool UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize::__anon5888617f0202(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [MaxAbsDiff, MaxUlpDiff]
376 Возвращает FTestPackedVectorNetSerializerBase::IsAlmostEqual(Value0, Value1, MaxAbsDiff, MaxUlpDiff)
```

<a id="sym-725194"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize::__anon5888617f0302

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 388 · function

```
bool UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerialize::__anon5888617f0302(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [MaxAbsDiff, MaxUlpDiff]
388 Возвращает *reinterpret_cast<const FVector*>(Value0) == *reinterpret_cast<const FVector*>(Value1)
```

<a id="sym-725195"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 402 · function

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestSerializeDelta()
```

Передаёт управление Super::TestSerializeDelta с аргументами Values, ValueCount, NetSerializerConfig. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает Super::TestSerializeDelta(Values, ValueCount, NetSerializerConfig)
```

<a id="sym-725196"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 407 · function

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestIsEqual()
```

AST · строки 407–444

```
409 Объявляет — TArray<FVector> AllValues;
410 Вызывает AllValues.Reserve(ValueCount + ExactValueCount)
411 Вызывает AllValues.Append(Values, ValueCount)
412 Вызывает AllValues.Append(ExactValues, ExactValueCount)
414 Объявляет — TArray<FVector> CompareValues[2];
415 Объявляет — TArray<bool> ExpectedResults[2];
416 Объявляет — const int32 AllValueCount = AllValues.Num();
420 Вызывает CompareValues[0].SetNumUninitialized(AllValueCount)
421 Вызывает FPlatformMemory::Memcpy(CompareValues[0].GetData(), AllValues.GetData(), AllValueCount*sizeof(FVector))
422 Вызывает ExpectedResults[0].Init(true, AllValueCount)
426 Вызывает CompareValues[1].SetNumUninitialized(AllValueCount)
427 Вызывает ExpectedResults[1].Init(false, AllValueCount)
428 Цикл — for (SIZE_T ValueIt = 0; ValueIt < AllValueCount; ++ValueIt)
431   Вызывает FPlatformMemory::Memcpy(CompareValues[1].GetData() + ValueIt, AllValues.GetData() + ((ValueIt + 1) % AllValueCount), sizeof(FVector))
435 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
437   Объявляет — constexpr bool bQuantizedCompare = true;
438   Объявляет — bool bSuccess = Super::TestIsEqual(AllValues.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), AllValueCount, NetSerializerConfig, bQuantizedCompare);
439   Если (!bSuccess)
441     Завершает вызов без значения
```

<a id="sym-725197"></a>

## UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 446 · function

```
void UE::Net::Private::FTestVectorNetQuantizeNormalNetSerializer::TestValidate()
```

AST · строки 446–489

```
450 Операция — static_assert(sizeof(BadValues[0]) == sizeof(FVector), "Expected FVector to have the same size as three floats.");
451 Объявляет — const bool ExpectedResults[BadValueCount] = {};
452 Объявляет — const bool bSuccess = Super::TestValidate(reinterpret_cast<const FVector*>(BadValues), ExpectedResults, BadValueCount, NetSerializerConfig);
453 Если (!bSuccess)
455   Завершает вызов без значения
462 Объявляет — bool ExpectedResults[ValueCount];
463 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
465   Записывает в ExpectedResults[ValueIt] значение true
468 Объявляет — const bool bSuccess = Super::TestValidate(Values, ExpectedResults, ValueCount, NetSerializerConfig);
469 Если (!bSuccess)
471   Завершает вызов без значения
476 Объявляет — bool ExpectedResults[ExactValueCount];
477 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ExactValueCount; ++ValueIt)
479   Записывает в ExpectedResults[ValueIt] значение true
482 Объявляет — const bool bSuccess = Super::TestValidate(ExactValues, ExpectedResults, ExactValueCount, NetSerializerConfig);
483 Если (!bSuccess)
485   Завершает вызов без значения
```

<a id="sym-725198"></a>

## UE::Net::Private::FTestVectorNetQuantizeNetSerializer::FTestVectorNetQuantizeNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 492 · function

```
UE::Net::Private::FTestVectorNetQuantizeNetSerializer::FTestVectorNetQuantizeNetSerializer()
```

AST · строки 492–495

```
493 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FVectorNetQuantizeNetSerializer), *UE_NET_GET_SERIALIZER(FVectorNetQuantizeNetSerializer).DefaultConfig)
494 Пустое тело функции.
```

<a id="sym-725199"></a>

## UE::Net::Private::FTestVectorNetQuantize10NetSerializer::FTestVectorNetQuantize10NetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 498 · function

```
UE::Net::Private::FTestVectorNetQuantize10NetSerializer::FTestVectorNetQuantize10NetSerializer()
```

AST · строки 498–501

```
499 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FVectorNetQuantize10NetSerializer), *UE_NET_GET_SERIALIZER(FVectorNetQuantize10NetSerializer).DefaultConfig)
500 Пустое тело функции.
```

<a id="sym-725200"></a>

## UE::Net::Private::FTestVectorNetQuantize100NetSerializer::FTestVectorNetQuantize100NetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPackedVectorNetSerializers.cpp, строка 504 · function

```
UE::Net::Private::FTestVectorNetQuantize100NetSerializer::FTestVectorNetQuantize100NetSerializer()
```

AST · строки 504–507

```
505 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FVectorNetQuantize100NetSerializer), *UE_NET_GET_SERIALIZER(FVectorNetQuantize100NetSerializer).DefaultConfig)
506 Пустое тело функции.
```

<a id="sym-725201"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 21 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FExamplePolymorphicArrayStruct & Value)
```

Границы Ctags · строки 21–24

```
23 Возвращает Message << "FExamplePolymorphicArrayStruct of size " << Value.Num()
```

<a id="sym-725202"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 36 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FTestPolymorphicArrayStructNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-725203"></a>

## UE::Net::FTestPolymorphicStructNetSerializer::InitTypeCache

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 42 · function

```
void UE::Net::FTestPolymorphicStructNetSerializer::InitTypeCache()
```

AST · строки 42–45

```
44 Вызывает InternalNetSerializerType::InitTypeCache<FTestPolymorphicStructNetSerializer>()
```

<a id="sym-725204"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 51 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FTestPolymorphicStructNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-725205"></a>

## UE::Net::Private::PrintPolymorphicArrayStructNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 58 · function

```
FTestMessage & UE::Net::Private::PrintPolymorphicArrayStructNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 58–61

```
60 Возвращает Message
```

<a id="sym-725206"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::FTestPolymorphicArrayStructNetSerializerFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 66 · function

```
UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::FTestPolymorphicArrayStructNetSerializerFixture()
```

AST · строки 66–66

```
66 Инициализирует — : FReplicationSystemServerClientTestFixture()
66 Пустое тело функции.
```

<a id="sym-725207"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 69 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725258)

<a id="sym-725208"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 70 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725260)

<a id="sym-725209"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::ValidateExpectedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 71 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::ValidateExpectedState(const FExamplePolymorphicArrayStruct & Struct)
```

[Разбор связанной реализации](symbols-0726.md#sym-725259)

<a id="sym-725210"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetExpectedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 72 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetExpectedState(FExamplePolymorphicArrayStruct & Target)
```

[Разбор связанной реализации](symbols-0726.md#sym-725257)

<a id="sym-725211"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 75 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Serialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725261)

Комментарий исходника

```
Composable operations for testing the serializer
```

<a id="sym-725212"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 76 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Deserialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725262)

<a id="sym-725213"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 77 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725263)

<a id="sym-725214"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::DeserializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 78 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::DeserializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725264)

<a id="sym-725215"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 79 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Quantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725265)

<a id="sym-725216"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::QuantizeTwoStates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 80 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::QuantizeTwoStates()
```

[Разбор связанной реализации](symbols-0726.md#sym-725266)

<a id="sym-725217"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 81 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Dequantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725269)

<a id="sym-725218"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 82 · prototype

```
bool UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::IsEqual(bool bQuantized)
```

[Разбор связанной реализации](symbols-0726.md#sym-725270)

<a id="sym-725219"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Clone

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 83 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Clone()
```

[Разбор связанной реализации](symbols-0726.md#sym-725267)

<a id="sym-725220"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Validate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 84 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Validate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725271)

<a id="sym-725221"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::FreeQuantizedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 85 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::FreeQuantizedState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725268)

<a id="sym-725222"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::RemoveTypeFromCache

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 90 · function

```
int32 UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::RemoveTypeFromCache(FPolymorphicNetSerializerScriptStructCache & Cache,FName StructName)
```

Возвращает результат Cache.RegisteredTypes.Remove с аргументами StructName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Cache.RegisteredTypes.Remove(StructName)
```

<a id="sym-725223"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 138 · function

```
UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture()
```

AST · строки 138–138

```
138 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FTestPolymorphicArrayStructNetSerializer))
138 Пустое тело функции.
```

<a id="sym-725224"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 140 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725274)

<a id="sym-725225"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 141 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725275)

<a id="sym-725226"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetArbitraryState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 143 · prototype

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetArbitraryState(FExamplePolymorphicArrayStruct & Target)
```

[Разбор связанной реализации](symbols-0726.md#sym-725276)

<a id="sym-725227"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 173 · prototype

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0726.md#sym-725232)

<a id="sym-725228"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 174 · prototype

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0726.md#sym-725233)

<a id="sym-725229"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 176 · prototype

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0726.md#sym-725234)

<a id="sym-725230"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 177 · prototype

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0726.md#sym-725235)

<a id="sym-725231"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 179 · prototype

```
bool UE::Net::FExamplePolymorphicStructDNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0726.md#sym-725236)

<a id="sym-725232"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 182 · function

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 182–189

```
184 Объявляет — const uint32 Value = *reinterpret_cast<const uint32*>(Args.Source);
186 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
188 Вызывает Writer->WriteBits(Value, 32U)
```

<a id="sym-725233"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 191 · function

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 191–200

```
193 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
195 Объявляет — const uint32 Value = Reader->ReadBits(32U);
197 Объявляет — uint32& TargetValue = *reinterpret_cast<uint32*>(Args.Target);
199 Записывает в TargetValue значение Value
```

<a id="sym-725234"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 202 · function

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 202–208

```
204 Объявляет — uint32& Target = *reinterpret_cast<uint32*>(Args.Target);
205 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
207 Записывает в Target значение Source.SomeValue
```

<a id="sym-725235"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 210 · function

```
void UE::Net::FExamplePolymorphicStructDNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 210–216

```
212 Объявляет — const uint32& Source = *reinterpret_cast<const uint32*>(Args.Source);
213 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
215 Записывает в Target.SomeValue значение Source
```

<a id="sym-725236"></a>

## UE::Net::FExamplePolymorphicStructDNetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 218 · function

```
bool UE::Net::FExamplePolymorphicStructDNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 218–234

```
220 Если (Args.bStateIsQuantized)
222   Объявляет — const uint32& Value0 = *reinterpret_cast<const uint32*>(Args.Source0);
223   Объявляет — const uint32& Value1 = *reinterpret_cast<const uint32*>(Args.Source1);
225   Возвращает Value0 == Value1
227 Иначе
229   Объявляет — const SourceType Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
230   Объявляет — const SourceType Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
232   Возвращает Value0.SomeValue == Value1.SomeValue
```

<a id="sym-725237"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 236 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FExamplePolymorphicStructDNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-725238"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 244 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ExamplePolymorphicStructD,FExamplePolymorphicStructDNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-725239"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 246 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestPolymorphicStructNetSerializer,FTestPolymorphicStructNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-725240"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 248 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestQuantize)
```

Передаёт управление Quantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Quantize()
```

<a id="sym-725241"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 253 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestDequantize)
```

AST · строки 253–258

```
255 Вызывает Quantize()
256 Вызывает Dequantize()
257 Вызывает ValidateExpectedState(PolymorphicStructInstance1)
```

<a id="sym-725242"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 260 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestSerialize)
```

AST · строки 260–264

```
262 Вызывает Quantize()
263 Вызывает Serialize()
```

<a id="sym-725243"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 266 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestDeserialize)
```

AST · строки 266–272

```
268 Вызывает Quantize()
269 Вызывает Serialize()
270 Вызывает FreeQuantizedState()
271 Вызывает Deserialize()
```

<a id="sym-725244"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 274 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestDequantizeSerializedState)
```

AST · строки 274–282

```
276 Вызывает Quantize()
277 Вызывает Serialize()
278 Вызывает FreeQuantizedState()
279 Вызывает Deserialize()
280 Вызывает Dequantize()
281 Вызывает ValidateExpectedState(PolymorphicStructInstance1)
```

<a id="sym-725245"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 284 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestSerializeDelta)
```

AST · строки 284–288

```
286 Вызывает QuantizeTwoStates()
287 Вызывает SerializeDelta()
```

<a id="sym-725246"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 290 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestDeserializeDelta)
```

AST · строки 290–295

```
292 Вызывает QuantizeTwoStates()
293 Вызывает SerializeDelta()
294 Вызывает DeserializeDelta()
```

<a id="sym-725247"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 297 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestDequantizeDeltaSerializedState)
```

AST · строки 297–304

```
299 Вызывает QuantizeTwoStates()
300 Вызывает SerializeDelta()
301 Вызывает DeserializeDelta()
302 Вызывает Dequantize()
303 Вызывает ValidateExpectedState(PolymorphicStructInstance1)
```

<a id="sym-725248"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 306 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestCollectReferencesNoRef)
```

AST · строки 306–321

```
308 Вызывает Quantize()
310 Объявляет — FNetReferenceCollector Collector;
312 Объявляет — FNetCollectReferencesArgs Args = {};
313 Записывает в Args.Version значение PolymorphicNetSerializer->Version
314 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
315 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
316 Записывает в Args.Collector значение NetSerializerValuePointer(&Collector)
318 Вызывает PolymorphicNetSerializer->CollectNetReferences(NetSerializationContext, Args)
320 Вызывает UE_NET_ASSERT_EQ(0, Collector.GetCollectedReferences().Num())
```

<a id="sym-725249"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 323 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestCollectReferencesRef)
```

AST · строки 323–338

```
325 Вызывает Quantize()
327 Объявляет — FNetReferenceCollector Collector(ENetReferenceCollectorTraits::IncludeInvalidReferences);
329 Объявляет — FNetCollectReferencesArgs Args = {};
330 Записывает в Args.Version значение PolymorphicNetSerializer->Version
331 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
332 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
333 Записывает в Args.Collector значение NetSerializerValuePointer(&Collector)
335 Вызывает PolymorphicNetSerializer->CollectNetReferences(NetSerializationContext, Args)
337 Вызывает UE_NET_ASSERT_EQ(1, Collector.GetCollectedReferences().Num())
```

<a id="sym-725250"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 340 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestIsEqualExternal)
```

AST · строки 340–355

```
342 Объявляет — constexpr bool bUseQuantizedState = false;
343 Вызывает UE_NET_ASSERT_FALSE(IsEqual(bUseQuantizedState))
346 Записывает в PolymorphicStructInstance1 значение PolymorphicStructInstance0
347 Вызывает UE_NET_ASSERT_TRUE(IsEqual(bUseQuantizedState))
352 Вызывает SetExpectedState(PolymorphicStructInstance1)
354 Вызывает UE_NET_ASSERT_FALSE(IsEqual(bUseQuantizedState))
```

<a id="sym-725251"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 357 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestIsEqualQuantized)
```

AST · строки 357–364

```
359 Объявляет — constexpr bool bUseQuantizedState = true;
361 Вызывает Quantize()
362 Вызывает Clone()
363 Вызывает UE_NET_ASSERT_TRUE(IsEqual(bUseQuantizedState))
```

<a id="sym-725252"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 366 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestValidate)
```

Передаёт управление Validate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает Validate()
```

<a id="sym-725253"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 371 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestCacheLookupByName)
```

AST · строки 371–398

```
376 Объявляет — FPolymorphicNetSerializerScriptStructCache CacheA;
377 Объявляет — FPolymorphicNetSerializerScriptStructCache CacheB;
378 Вызывает CacheA.InitForType(FExamplePolymorphicStructBase::StaticStruct())
379 Вызывает CacheB.InitForType(FExamplePolymorphicStructBase::StaticStruct())
381 Объявляет — const FName StructAName = FPolymorphicNetSerializerScriptStructCache::MakeStructName(FExamplePolymorphicStructA::StaticStruct());
382 Вызывает UE_NET_ASSERT_FALSE(StructAName.IsNone())
384 Объявляет — const FPolymorphicNetSerializerScriptStructCache::FTypeInfo* InfoA = CacheA.GetTypeInfo(StructAName);
385 Объявляет — const FPolymorphicNetSerializerScriptStructCache::FTypeInfo* InfoB = CacheB.GetTypeInfo(StructAName);
386 Вызывает UE_NET_ASSERT_NE(InfoA, static_cast<const FPolymorphicNetSerializerScriptStructCache::FTypeInfo*>(nullptr))
387 Вызывает UE_NET_ASSERT_NE(InfoB, static_cast<const FPolymorphicNetSerializerScriptStructCache::FTypeInfo*>(nullptr))
388 Вызывает UE_NET_ASSERT_TRUE(InfoA->ScriptStruct == InfoB->ScriptStruct)
389 Вызывает UE_NET_ASSERT_TRUE(InfoA->ScriptStruct == FExamplePolymorphicStructA::StaticStruct())
392 Вызывает UE_NET_ASSERT_EQ(CacheA.GetTypeInfo(FExamplePolymorphicStructA::StaticStruct()), InfoA)
396 Вызывает UE_NET_ASSERT_EQ(CacheA.GetTypeInfo(FName()), static_cast<const FPolymorphicNetSerializerScriptStructCache::FTypeInfo*>(nullptr))
397 Вызывает UE_NET_ASSERT_EQ(CacheA.GetTypeInfo(FName(TEXT("/Script/UnloadedPlugin.SomeStructThatDoesNotExist"))), static_cast<const FPolymorphicNetSerializerScriptStructCache::FTypeInfo*>(nullptr))
```

<a id="sym-725254"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 400 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestCacheDivergenceMatchingStruct)
```

AST · строки 400–496

```
406 Объявляет — FTestPolymorphicArrayStructNetSerializerConfig ServerConfig;
407 Объявляет — FTestPolymorphicArrayStructNetSerializerConfig ClientConfig;
408 Вызывает ServerConfig.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
409 Вызывает ClientConfig.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
411 Объявляет — const FName StructAName = FPolymorphicNetSerializerScriptStructCache::MakeStructName(FExamplePolymorphicStructA::StaticStruct());
412 Вызывает UE_NET_ASSERT_NE(RemoveTypeFromCache(ClientConfig.RegisteredTypes, StructAName), 0)
414 Объявляет — FExamplePolymorphicArrayStruct ServerArray;
416 Объявляет — FExamplePolymorphicStructB* StructBLocal = new FExamplePolymorphicStructB;
417 Записывает в StructBLocal->SomeFloat значение 7.0f
418 Вызывает ServerArray.Add(StructBLocal)
421 Вызывает FMemory::Memzero(QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
424 Объявляет — FNetQuantizeArgs Args = {};
425 Записывает в Args.Version значение PolymorphicNetSerializer->Version
426 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ServerConfig)
427 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
428 Записывает в Args.Source значение NetSerializerValuePointer(&ServerArray)
429 Вызывает PolymorphicNetSerializer->Quantize(NetSerializationContext, Args)
431 Вызывает UE_NET_ASSERT_FALSE(NetSerializationContext.HasError())
433 Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
435 Объявляет — FNetSerializationContext Context(&Writer);
436 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
438 Объявляет — FNetExportContext::FBatchExports CurrentPacketBatchExports;
439 Объявляет — FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(Context, CurrentPacketBatchExports);
441 Объявляет — FNetSerializeArgs Args = {};
442 Записывает в Args.Version значение PolymorphicNetSerializer->Version
443 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ServerConfig)
444 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
445 Вызывает PolymorphicNetSerializer->Serialize(Context, Args)
446 Вызывает Writer.CommitWrites()
447 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
451 Объявляет — FNetFreeDynamicStateArgs Args = {};
452 Записывает в Args.Version значение PolymorphicNetSerializer->Version
453 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ServerConfig)
454 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
455 Вызывает PolymorphicNetSerializer->FreeDynamicState(NetSerializationContext, Args)
457 Вызывает FMemory::Memzero(QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
459 Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
461 Объявляет — FNetSerializationContext Context(&Reader);
462 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
463 Объявляет — FNetDeserializeArgs Args = {};
464 Записывает в Args.Version значение PolymorphicNetSerializer->Version
465 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ClientConfig)
466 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
467 Вызывает PolymorphicNetSerializer->Deserialize(Context, Args)
468 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
471 Объявляет — FExamplePolymorphicArrayStruct ClientArray;
473 Объявляет — FNetDequantizeArgs Args = {};
474 Записывает в Args.Version значение PolymorphicNetSerializer->Version
475 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ClientConfig)
476 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
477 Записывает в Args.Target значение NetSerializerValuePointer(&ClientArray)
478 Вызывает PolymorphicNetSerializer->Dequantize(NetSerializationContext, Args)
481 Вызывает UE_NET_ASSERT_EQ(ClientArray.Num(), 1)
482 Объявляет — const FExamplePolymorphicStructBase* RoundTrippedBase = ClientArray.Get(0);
483 Вызывает UE_NET_ASSERT_NE(RoundTrippedBase, static_cast<const FExamplePolymorphicStructBase*>(nullptr))
484 Вызывает UE_NET_ASSERT_EQ(RoundTrippedBase->GetScriptStruct(), FExamplePolymorphicStructB::StaticStruct())
485 Объявляет — const FExamplePolymorphicStructB* RoundTripped = static_cast<const FExamplePolymorphicStructB*>(RoundTrippedBase);
486 Вызывает UE_NET_ASSERT_EQ(RoundTripped->SomeFloat, 7.0f)
489 Объявляет — FNetFreeDynamicStateArgs Args = {};
490 Записывает в Args.Version значение PolymorphicNetSerializer->Version
491 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ClientConfig)
492 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
493 Вызывает PolymorphicNetSerializer->FreeDynamicState(NetSerializationContext, Args)
495 Вызывает FMemory::Memzero(QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
```

<a id="sym-725255"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 498 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestCacheDivergenceMissingStruct)
```

AST · строки 498–569

```
503 Объявляет — FTestPolymorphicArrayStructNetSerializerConfig ServerConfig;
504 Объявляет — FTestPolymorphicArrayStructNetSerializerConfig ClientConfig;
505 Вызывает ServerConfig.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
506 Вызывает ClientConfig.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
508 Объявляет — const FName StructAName = FPolymorphicNetSerializerScriptStructCache::MakeStructName(FExamplePolymorphicStructA::StaticStruct());
509 Вызывает UE_NET_ASSERT_NE(RemoveTypeFromCache(ClientConfig.RegisteredTypes, StructAName), 0)
511 Объявляет — FExamplePolymorphicArrayStruct ServerArray;
513 Объявляет — FExamplePolymorphicStructA* StructALocal = new FExamplePolymorphicStructA;
514 Записывает в StructALocal->SomeInt значение 99
515 Вызывает ServerArray.Add(StructALocal)
518 Вызывает FMemory::Memzero(QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
521 Объявляет — FNetQuantizeArgs Args = {};
522 Записывает в Args.Version значение PolymorphicNetSerializer->Version
523 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ServerConfig)
524 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
525 Записывает в Args.Source значение NetSerializerValuePointer(&ServerArray)
526 Вызывает PolymorphicNetSerializer->Quantize(NetSerializationContext, Args)
528 Вызывает UE_NET_ASSERT_FALSE(NetSerializationContext.HasError())
530 Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
532 Объявляет — FNetSerializationContext Context(&Writer);
533 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
535 Объявляет — FNetExportContext::FBatchExports CurrentPacketBatchExports;
536 Объявляет — FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(Context, CurrentPacketBatchExports);
538 Объявляет — FNetSerializeArgs Args = {};
539 Записывает в Args.Version значение PolymorphicNetSerializer->Version
540 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ServerConfig)
541 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
542 Вызывает PolymorphicNetSerializer->Serialize(Context, Args)
543 Вызывает Writer.CommitWrites()
544 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
548 Объявляет — FNetFreeDynamicStateArgs Args = {};
549 Записывает в Args.Version значение PolymorphicNetSerializer->Version
550 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ServerConfig)
551 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
552 Вызывает PolymorphicNetSerializer->FreeDynamicState(NetSerializationContext, Args)
554 Вызывает FMemory::Memzero(QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
556 Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
558 Объявляет — FNetSerializationContext Context(&Reader);
559 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
560 Объявляет — FNetDeserializeArgs Args = {};
561 Записывает в Args.Version значение PolymorphicNetSerializer->Version
562 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&ClientConfig)
563 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
564 Вызывает PolymorphicNetSerializer->Deserialize(Context, Args)
565 Вызывает UE_NET_ASSERT_TRUE(Context.HasError())
566 Вызывает UE_NET_ASSERT_EQ(Context.GetError(), NetError_PolymorphicStructNetSerializer_InvalidStructType)
568 Вызывает FMemory::Memzero(QuantizedBuffer[0], sizeof(QuantizedBuffer[0]))
```

<a id="sym-725256"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 571 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture,TestDeltaSerialization)
```

AST · строки 571–617

```
573 Объявляет — TArray<FExamplePolymorphicArrayStruct> Values;
578 Объявляет — FExamplePolymorphicArrayStruct EmptyArray;
579 Вызывает Values.Emplace(MoveTemp(EmptyArray))
584 Объявляет — FExamplePolymorphicArrayStruct ArbitraryArray;
585 Вызывает SetArbitraryState(ArbitraryArray)
586 Вызывает Values.Emplace(ArbitraryArray)
591 Объявляет — FExamplePolymorphicArrayStruct ArbitraryArrayWithoutFirstElement;
592 Вызывает SetArbitraryState(ArbitraryArrayWithoutFirstElement)
593 Если (ArbitraryArrayWithoutFirstElement.Num() > 0)
595   Вызывает ArbitraryArrayWithoutFirstElement.RemoveAt(0)
597 Вызывает Values.Emplace(MoveTemp(ArbitraryArrayWithoutFirstElement))
602 Объявляет — FExamplePolymorphicArrayStruct ArbitraryArrayWithoutLastElement;
603 Вызывает SetArbitraryState(ArbitraryArrayWithoutLastElement)
604 Если (ArbitraryArrayWithoutLastElement.Num() > 0)
606   Вызывает ArbitraryArrayWithoutLastElement.RemoveAt(ArbitraryArrayWithoutLastElement.Num() - 1)
608 Вызывает Values.Emplace(ArbitraryArrayWithoutLastElement)
613 Объявляет — FNetExportContext::FBatchExports CurrentPacketBatchExports;
614 Объявляет — FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(Context, CurrentPacketBatchExports);
616 Вызывает Super::TestSerializeDelta(Values.GetData(), Values.Num(), Config)
```

<a id="sym-725257"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetExpectedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 621 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetExpectedState(FExamplePolymorphicArrayStruct & Target)
```

AST · строки 621–645

```
623 Записывает в StructA значение new FExamplePolymorphicStructA
624 Записывает в StructA->SomeInt значение 1
625 Записывает в StructB значение new FExamplePolymorphicStructB
626 Записывает в StructB->SomeFloat значение 1.0f
628 Записывает в StructC значение new FExamplePolymorphicStructC
629 Записывает в StructC->SomeObjectRef значение nullptr
630 Записывает в StructC->SomeBool значение false
632 Записывает в StructD значение new FExamplePolymorphicStructD
633 Записывает в StructD->SomeValue значение 0x7E577E57
635 Записывает в StructD_Derived значение new FExamplePolymorphicStructD_Derived
636 Записывает в StructD_Derived->SomeValue значение 0xC0DEC0DE
637 Записывает в StructD_Derived->FloatInD_Derived значение 4711.0f
640 Вызывает Target.Add(StructA)
641 Вызывает Target.Add(StructB)
642 Вызывает Target.Add(StructC)
643 Вызывает Target.Add(StructD)
644 Вызывает Target.Add(StructD_Derived)
```

<a id="sym-725258"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 648 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SetUp()
```

AST · строки 648–683

```
650 Вызывает FReplicationSystemServerClientTestFixture::SetUp()
653 Записывает в InternalNetSerializationContext.ReplicationSystem значение Server->ReplicationSystem
655 Объявляет — FInternalNetSerializationContext TempInternalNetSerializationContext;
656 Объявляет — FInternalNetSerializationContext::FInitParameters TempInternalNetSerializationContextInitParams;
657 Записывает в TempInternalNetSerializationContextInitParams.ReplicationSystem значение Server->ReplicationSystem
658 Записывает в TempInternalNetSerializationContextInitParams.ObjectResolveContext.RemoteNetTokenStoreState значение Server->ReplicationSystem->GetNetTokenStore()->GetLocalNetTokenStoreState()
659 Вызывает TempInternalNetSerializationContext.Init(TempInternalNetSerializationContextInitParams)
661 Записывает в InternalNetSerializationContext значение MoveTemp(TempInternalNetSerializationContext)
662 Вызывает NetSerializationContext.SetInternalContext(&InternalNetSerializationContext)
664 Вызывает FMemory::Memzero(QuantizedBuffer, sizeof(QuantizedBuffer))
666 Вызывает SetExpectedState(PolymorphicStructInstance0)
668 Записывает в bHasQuantizedState значение false
669 Записывает в bHasClonedQuantizedState значение false
672 Если (!bHasRegisteredStructDNetSerializer)
674   Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ExamplePolymorphicStructD)
675   Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestPolymorphicStructNetSerializer)
677   Записывает в bHasRegisteredStructDNetSerializer значение true
681 Вызывает PolymorphicNetSerializerConfig.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
682 Вызывает PolymorphicStructNetSerializerConfig.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
```

<a id="sym-725259"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::ValidateExpectedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 685 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::ValidateExpectedState(const FExamplePolymorphicArrayStruct & StructInstance)
```

AST · строки 685–710

```
687 Вызывает UE_NET_ASSERT_EQ(PolymorphicStructInstance0.Num(), StructInstance.Num())
689 Объявляет — auto AInstance = static_cast<const FExamplePolymorphicStructA*>(StructInstance.Get(0));
690 Объявляет — auto BInstance = static_cast<const FExamplePolymorphicStructB*>(StructInstance.Get(1));
691 Объявляет — auto CInstance = static_cast<const FExamplePolymorphicStructC*>(StructInstance.Get(2));
692 Объявляет — auto DInstance = static_cast<const FExamplePolymorphicStructD*>(StructInstance.Get(3));
693 Объявляет — auto D_DerivedInstance = static_cast<const FExamplePolymorphicStructD_Derived*>(StructInstance.Get(4));
696 Вызывает UE_NET_ASSERT_TRUE(AInstance->GetScriptStruct() == FExamplePolymorphicStructA::StaticStruct())
697 Вызывает UE_NET_ASSERT_TRUE(BInstance->GetScriptStruct() == FExamplePolymorphicStructB::StaticStruct())
698 Вызывает UE_NET_ASSERT_TRUE(CInstance->GetScriptStruct() == FExamplePolymorphicStructC::StaticStruct())
699 Вызывает UE_NET_ASSERT_TRUE(DInstance->GetScriptStruct() == FExamplePolymorphicStructD::StaticStruct())
700 Вызывает UE_NET_ASSERT_TRUE(D_DerivedInstance->GetScriptStruct() == FExamplePolymorphicStructD_Derived::StaticStruct())
703 Вызывает UE_NET_ASSERT_EQ(StructA->SomeInt, AInstance->SomeInt)
704 Вызывает UE_NET_ASSERT_EQ(StructB->SomeFloat, BInstance->SomeFloat)
705 Вызывает UE_NET_ASSERT_EQ(StructC->SomeBool, CInstance->SomeBool)
706 Вызывает UE_NET_ASSERT_EQ(ToRawPtr(StructC->SomeObjectRef), ToRawPtr(CInstance->SomeObjectRef))
707 Вызывает UE_NET_ASSERT_EQ(StructD->SomeValue, DInstance->SomeValue)
708 Вызывает UE_NET_ASSERT_EQ(StructD_Derived->SomeValue, D_DerivedInstance->SomeValue)
709 Вызывает UE_NET_ASSERT_EQ(StructD_Derived->FloatInD_Derived, D_DerivedInstance->FloatInD_Derived)
```

<a id="sym-725260"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 712 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::TearDown()
```

AST · строки 712–720

```
714 Вызывает PolymorphicStructInstance0.Clear()
715 Вызывает PolymorphicStructInstance1.Clear()
717 Вызывает FreeQuantizedState()
719 Вызывает FReplicationSystemServerClientTestFixture::TearDown()
```

<a id="sym-725261"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 722 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Serialize()
```

AST · строки 722–748

```
725 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
729 Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
730 Объявляет — FNetSerializationContext Context(&Writer);
731 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
734 Объявляет — FNetExportContext::FBatchExports CurrentPacketBatchExports;
735 Объявляет — FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(Context, CurrentPacketBatchExports);
737 Объявляет — FNetSerializeArgs Args = {};
738 Записывает в Args.Version значение PolymorphicNetSerializer->Version
739 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
740 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
741 Вызывает PolymorphicNetSerializer->Serialize(Context, Args)
743 Вызывает Writer.CommitWrites()
745 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
746 Вызывает UE_NET_ASSERT_TRUE(Writer.GetPosBits() > 0U)
```

<a id="sym-725262"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 750 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Deserialize()
```

AST · строки 750–768

```
753 Вызывает UE_NET_ASSERT_FALSE(bHasQuantizedState)
754 Вызывает UE_NET_ASSERT_TRUE(Writer.GetPosBytes() > 0U)
756 Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
758 Объявляет — FNetSerializationContext Context(&Reader);
759 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
761 Объявляет — FNetDeserializeArgs Args = {};
762 Записывает в Args.Version значение PolymorphicNetSerializer->Version
763 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
764 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
765 Вызывает PolymorphicNetSerializer->Deserialize(Context, Args)
767 Записывает в bHasQuantizedState значение true
```

<a id="sym-725263"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 770 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::SerializeDelta()
```

AST · строки 770–799

```
773 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
774 Вызывает UE_NET_ASSERT_EQ(QuantizedStateCount, 2U)
778 Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
779 Объявляет — FNetSerializationContext Context(&Writer);
780 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
783 Объявляет — FNetExportContext::FBatchExports CurrentPacketBatchExports;
784 Объявляет — FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(Context, CurrentPacketBatchExports);
786 Объявляет — FNetSerializeDeltaArgs Args = {};
787 Записывает в Args.Version значение PolymorphicNetSerializer->Version
788 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
789 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
790 Записывает в Args.Prev значение NetSerializerValuePointer(&QuantizedBuffer[1])
792 Вызывает PolymorphicNetSerializer->SerializeDelta(Context, Args)
794 Вызывает Writer.CommitWrites()
796 Вызывает UE_NET_ASSERT_FALSE(Context.HasError())
797 Вызывает UE_NET_ASSERT_TRUE(Writer.GetPosBits() > 0U)
```

<a id="sym-725264"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::DeserializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 801 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::DeserializeDelta()
```

AST · строки 801–820

```
804 Вызывает UE_NET_ASSERT_TRUE(Writer.GetPosBytes() > 0U)
806 Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
808 Объявляет — FNetSerializationContext Context(&Reader);
809 Вызывает Context.SetInternalContext(NetSerializationContext.GetInternalContext())
811 Объявляет — FNetDeserializeDeltaArgs Args = {};
812 Записывает в Args.Version значение PolymorphicNetSerializer->Version
813 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
814 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
815 Записывает в Args.Prev значение NetSerializerValuePointer(&QuantizedBuffer[1])
816 Вызывает PolymorphicNetSerializer->DeserializeDelta(Context, Args)
818 Записывает в bHasQuantizedState значение true
819 Записывает в QuantizedStateCount значение 1
```

<a id="sym-725265"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 822 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Quantize()
```

AST · строки 822–833

```
824 Объявляет — FNetQuantizeArgs Args = {};
825 Записывает в Args.Version значение PolymorphicNetSerializer->Version
826 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
827 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[0])
828 Записывает в Args.Source значение NetSerializerValuePointer(&PolymorphicStructInstance0)
829 Вызывает PolymorphicNetSerializer->Quantize(NetSerializationContext, Args)
831 Записывает в bHasQuantizedState значение true
832 Записывает в QuantizedStateCount значение 1
```

<a id="sym-725266"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::QuantizeTwoStates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 835 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::QuantizeTwoStates()
```

AST · строки 835–848

```
837 Вызывает Quantize()
839 Объявляет — FNetQuantizeArgs Args = {};
840 Записывает в Args.Version значение PolymorphicNetSerializer->Version
841 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
842 Записывает в Args.Target значение NetSerializerValuePointer(&QuantizedBuffer[1])
843 Записывает в Args.Source значение NetSerializerValuePointer(&PolymorphicStructInstance1)
844 Вызывает PolymorphicNetSerializer->Quantize(NetSerializationContext, Args)
846 Записывает в bHasQuantizedState значение true
847 Записывает в QuantizedStateCount значение 2
```

<a id="sym-725267"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Clone

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 851 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Clone()
```

AST · строки 851–864

```
854 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
856 Объявляет — FNetCloneDynamicStateArgs Args = {};
857 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
858 Записывает в Args.Target значение NetSerializerValuePointer(&ClonedQuantizedBuffer[0])
859 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
860 Вызывает PolymorphicNetSerializer->CloneDynamicState(NetSerializationContext, Args)
862 Записывает в bHasClonedQuantizedState значение true
863 Записывает в ClonedQuantizedStateCount значение 1
```

<a id="sym-725268"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::FreeQuantizedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 866 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::FreeQuantizedState()
```

AST · строки 866–891

```
868 Объявляет — FNetFreeDynamicStateArgs Args = {};
869 Записывает в Args.Version значение PolymorphicNetSerializer->Version
870 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
872 Если (bHasQuantizedState)
874   Цикл — for (uint32 StateIt = 0, StateEndIt = QuantizedStateCount; StateIt != StateEndIt; ++StateIt)
876     Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[StateIt])
877     Вызывает PolymorphicNetSerializer->FreeDynamicState(NetSerializationContext, Args)
879   Записывает в bHasQuantizedState значение false
882 Если (bHasClonedQuantizedState)
884   Цикл — for (uint32 StateIt = 0, StateEndIt = ClonedQuantizedStateCount; StateIt != StateEndIt; ++StateIt)
886     Записывает в Args.Source значение NetSerializerValuePointer(&ClonedQuantizedBuffer[StateIt])
887     Вызывает PolymorphicNetSerializer->FreeDynamicState(NetSerializationContext, Args)
889   Записывает в bHasClonedQuantizedState значение false
```

<a id="sym-725269"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 893 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Dequantize()
```

AST · строки 893–903

```
895 Вызывает UE_NET_ASSERT_TRUE(bHasQuantizedState)
897 Объявляет — FNetDequantizeArgs Args = {};
898 Записывает в Args.Version значение PolymorphicNetSerializer->Version
899 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
900 Записывает в Args.Source значение NetSerializerValuePointer(&QuantizedBuffer[0])
901 Записывает в Args.Target значение NetSerializerValuePointer(&PolymorphicStructInstance1)
902 Вызывает PolymorphicNetSerializer->Dequantize(NetSerializationContext, Args)
```

<a id="sym-725270"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 905 · function

```
bool UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::IsEqual(bool bQuantized)
```

AST · строки 905–931

```
907 Если (bQuantized)
909   Вызывает UE_NET_EXPECT_TRUE(bHasQuantizedState)
910   Если (!bHasQuantizedState)
912     Возвращает false
915   Вызывает UE_NET_EXPECT_TRUE(bHasClonedQuantizedState)
916   Если (!bHasClonedQuantizedState)
918     Возвращает false
922 Объявляет — FNetSerializationContext Context;
923 Объявляет — FNetIsEqualArgs Args = {};
924 Записывает в Args.Version значение PolymorphicNetSerializer->Version
925 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
926 Записывает в Args.Source0 значение bQuantized ? NetSerializerValuePointer(&QuantizedBuffer[0]) : NetSerializerValuePointer(&PolymorphicStructInstance0)
927 Записывает в Args.Source1 значение bQuantized ? NetSerializerValuePointer(&ClonedQuantizedBuffer[0]) : NetSerializerValuePointer(&PolymorphicStructInstance1)
928 Записывает в Args.bStateIsQuantized значение bQuantized
930 Возвращает PolymorphicNetSerializer->IsEqual(Context, Args)
```

<a id="sym-725271"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Validate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 933 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerFixture::Validate()
```

AST · строки 933–941

```
935 Объявляет — FNetValidateArgs Args = {};
936 Записывает в Args.Version значение PolymorphicNetSerializer->Version
937 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&PolymorphicNetSerializerConfig)
938 Записывает в Args.Source значение NetSerializerValuePointer(&PolymorphicStructInstance0)
940 Вызывает PolymorphicNetSerializer->Validate(NetSerializationContext, Args)
```

<a id="sym-725272"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 943 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestPolymorphicStructNetSerializer_Modify)
```

AST · строки 943–988

```
946 Вызывает FTestPolymorphicStructNetSerializer::InitTypeCache()
949 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
952 Объявляет — UTestPolymorphicStructNetSerializer_TestObject* ServerObject = Server->CreateObject<UTestPolymorphicStructNetSerializer_TestObject>();
954 Вызывает ServerObject->PolyStruct.Raise<FExamplePolymorphicStructB>()
955 Записывает в ServerObject->PolyStruct.GetAs<FExamplePolymorphicStructB>().SomeFloat значение 12.0f
958 Вызывает Server->NetUpdate()
959 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
960 Вызывает Server->PostSendUpdate()
962 Объявляет — auto ClientObject = Client->GetObjectAs<UTestPolymorphicStructNetSerializer_TestObject>(ServerObject->NetRefHandle);
963 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
964 Вызывает CA_ASSUME(ClientObject != nullptr)
965 Вызывает UE_NET_ASSERT_EQ(ClientObject->PolyStruct.GetAs<FExamplePolymorphicStructB>().SomeFloat, 12.0f)
968 Обновляет ServerObject->PolyStruct.GetAs<FExamplePolymorphicStructB>().SomeFloat операцией += с 1.0f
971 Вызывает Server->NetUpdate()
972 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
973 Вызывает Server->PostSendUpdate()
976 Вызывает UE_NET_ASSERT_TRUE(ClientObject->PolyStruct.GetAs<FExamplePolymorphicStructB>().SomeFloat == ServerObject->PolyStruct.GetAs<FExamplePolymorphicStructB>().SomeFloat)
979 Вызывает ServerObject->PolyStruct.Raise<FExamplePolymorphicStructD>()
980 Записывает в ServerObject->PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue значение 100
983 Вызывает Server->NetUpdate()
984 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
985 Вызывает Server->PostSendUpdate()
987 Вызывает UE_NET_ASSERT_TRUE(ClientObject->PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue == ServerObject->PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue)
```

<a id="sym-725273"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 990 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPolymorphicArrayStructNetSerializerFixture,TestPolymorphicStructNetSerializer_ModifyFastArray)
```

AST · строки 990–1050

```
993 Вызывает FTestPolymorphicStructNetSerializer::InitTypeCache()
996 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
999 Объявляет — UTestPolymorphicStructNetSerializer_TestObject* ServerObject = Server->CreateObject<UTestPolymorphicStructNetSerializer_TestObject>();
1002 Объявляет — FExamplePolymorphicStructFastArrayItem Item;
1004 Вызывает Item.PolyStruct.Raise<FExamplePolymorphicStructA>()
1005 Вызывает ServerObject->PolyStructFastArray.Edit().Add(Item)
1007 Вызывает Item.PolyStruct.Raise<FExamplePolymorphicStructB>()
1008 Вызывает ServerObject->PolyStructFastArray.Edit().Add(Item)
1010 Вызывает Item.PolyStruct.Raise<FExamplePolymorphicStructC>()
1011 Вызывает ServerObject->PolyStructFastArray.Edit().Add(Item)
1013 Вызывает Item.PolyStruct.Raise<FExamplePolymorphicStructD>()
1014 Вызывает ServerObject->PolyStructFastArray.Edit().Add(Item)
1015 Записывает в ServerObject->PolyStructFastArray.Edit()[3].PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue значение 100
1018 Вызывает Server->NetUpdate()
1019 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1020 Вызывает Server->PostSendUpdate()
1022 Объявляет — auto ClientObject = Client->GetObjectAs<UTestPolymorphicStructNetSerializer_TestObject>(ServerObject->NetRefHandle);
1023 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1024 Вызывает CA_ASSUME(ClientObject != nullptr)
1025 Вызывает UE_NET_ASSERT_EQ(ClientObject->PolyStructFastArray.GetItemArray().Num(), ServerObject->PolyStructFastArray.GetItemArray().Num())
1026 Вызывает UE_NET_ASSERT_EQ(ClientObject->PolyStructFastArray.GetItemArray()[3].PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue, 100U)
1029 Обновляет ServerObject->PolyStructFastArray.Edit()[3].PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue операцией += с 3
1032 Вызывает Server->NetUpdate()
1033 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1034 Вызывает Server->PostSendUpdate()
1037 Вызывает UE_NET_ASSERT_EQ(ClientObject->PolyStructFastArray.GetItemArray()[3].PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue, 103U)
1040 Вызывает ServerObject->PolyStructFastArray.Edit()[2].PolyStruct.Raise<FExamplePolymorphicStructD>()
1041 Записывает в ServerObject->PolyStructFastArray.Edit()[2].PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue значение 1
1044 Вызывает Server->NetUpdate()
1045 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1046 Вызывает Server->PostSendUpdate()
1049 Вызывает UE_NET_ASSERT_EQ(ClientObject->PolyStructFastArray.GetItemArray()[2].PolyStruct.GetAs<FExamplePolymorphicStructD>().SomeValue, 1U)
```

<a id="sym-725274"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1053 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetUp()
```

AST · строки 1053–1070

```
1055 Вызывает Super::SetUp()
1057 Вызывает Config.RegisteredTypes.InitForType(FExamplePolymorphicStructBase::StaticStruct())
1059 Записывает в Server значение new FReplicationSystemTestServer(GetName())
1062 Объявляет — FInternalNetSerializationContext TempInternalNetSerializationContext;
1063 Объявляет — FInternalNetSerializationContext::FInitParameters TempInternalNetSerializationContextInitParams;
1064 Записывает в TempInternalNetSerializationContextInitParams.ReplicationSystem значение Server->ReplicationSystem
1065 Записывает в TempInternalNetSerializationContextInitParams.ObjectResolveContext.RemoteNetTokenStoreState значение Server->ReplicationSystem->GetNetTokenStore()->GetLocalNetTokenStoreState()
1066 Вызывает TempInternalNetSerializationContext.Init(TempInternalNetSerializationContextInitParams)
1068 Записывает в InternalNetSerializationContext значение MoveTemp(TempInternalNetSerializationContext)
1069 Вызывает Context.SetInternalContext(&InternalNetSerializationContext)
```

<a id="sym-725275"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1072 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::TearDown()
```

AST · строки 1072–1078

```
1074 Операция — delete Server
1075 Записывает в Server значение nullptr
1077 Вызывает Super::TearDown()
```

<a id="sym-725276"></a>

## UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetArbitraryState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1080 · function

```
void UE::Net::Private::FTestPolymorphicArrayStructNetSerializerDeltaSerializationFixture::SetArbitraryState(FExamplePolymorphicArrayStruct & Target)
```

AST · строки 1080–1105

```
1082 Объявляет — FExamplePolymorphicStructA* StructA = new FExamplePolymorphicStructA;
1083 Записывает в StructA->SomeInt значение -29837492
1085 Объявляет — FExamplePolymorphicStructB* StructB = new FExamplePolymorphicStructB;
1086 Записывает в StructB->SomeFloat значение 17.0f
1088 Объявляет — FExamplePolymorphicStructC* StructC = new FExamplePolymorphicStructC;
1089 Записывает в StructC->SomeObjectRef значение nullptr
1090 Записывает в StructC->SomeBool значение false
1092 Объявляет — FExamplePolymorphicStructD* StructD = new FExamplePolymorphicStructD;
1093 Записывает в StructD->SomeValue значение 0xBEEEEEEF
1095 Объявляет — FExamplePolymorphicStructD_Derived* StructD_Derived = new FExamplePolymorphicStructD_Derived;
1096 Записывает в StructD_Derived->SomeValue значение 0xDEEDDEED
1097 Записывает в StructD_Derived->FloatInD_Derived значение 12345.0f
1100 Вызывает Target.Add(StructA)
1101 Вызывает Target.Add(StructB)
1102 Вызывает Target.Add(StructC)
1103 Вызывает Target.Add(StructD_Derived)
1104 Вызывает Target.Add(StructD)
```

<a id="sym-725277"></a>

## FExamplePolymorphicStructFastArrayItem::PostReplicatedAdd

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1109 · function

```
void FExamplePolymorphicStructFastArrayItem::PostReplicatedAdd(const struct FExamplePolymorphicStructFastArraySerializer & InArraySerializer)
```

AST · строки 1109–1112

```
1111 Записывает в const_cast<FExamplePolymorphicStructFastArraySerializer&>(InArraySerializer).bHitReplicatedAdd значение true
```

<a id="sym-725278"></a>

## FExamplePolymorphicStructFastArrayItem::PostReplicatedChange

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1114 · function

```
void FExamplePolymorphicStructFastArrayItem::PostReplicatedChange(const struct FExamplePolymorphicStructFastArraySerializer & InArraySerializer)
```

AST · строки 1114–1117

```
1116 Записывает в const_cast<FExamplePolymorphicStructFastArraySerializer&>(InArraySerializer).bHitReplicatedChange значение true
```

<a id="sym-725279"></a>

## FExamplePolymorphicStructFastArrayItem::PreReplicatedRemove

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1119 · function

```
void FExamplePolymorphicStructFastArrayItem::PreReplicatedRemove(const struct FExamplePolymorphicStructFastArraySerializer & InArraySerializer)
```

AST · строки 1119–1122

```
1121 Записывает в const_cast<FExamplePolymorphicStructFastArraySerializer&>(InArraySerializer).bHitReplicatedRemove значение true
```

<a id="sym-725280"></a>

## UTestPolymorphicStructNetSerializer_TestObject::UTestPolymorphicStructNetSerializer_TestObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1124 · function

```
UTestPolymorphicStructNetSerializer_TestObject::UTestPolymorphicStructNetSerializer_TestObject()
```

AST · строки 1124–1127

```
1125 Инициализирует — : UReplicatedTestObject()
1126 Пустое тело функции.
```

<a id="sym-725281"></a>

## UTestPolymorphicStructNetSerializer_TestObject::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1129 · function

```
void UTestPolymorphicStructNetSerializer_TestObject::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1129–1136

```
1131 Объявляет — FDoRepLifetimeParams Params;
1132 Записывает в Params.bIsPushBased значение false
1134 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UTestPolymorphicStructNetSerializer_TestObject, PolyStruct, Params)
1135 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UTestPolymorphicStructNetSerializer_TestObject, PolyStructFastArray, Params)
```

<a id="sym-725282"></a>

## UTestPolymorphicStructNetSerializer_TestObject::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.cpp, строка 1138 · function

```
void UTestPolymorphicStructNetSerializer_TestObject::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-725283"></a>

## FExamplePolymorphicStructBase::~FExamplePolymorphicStructBase

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 19 · function

```
FExamplePolymorphicStructBase::~FExamplePolymorphicStructBase()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-725284"></a>

## FExamplePolymorphicStructBase::GetScriptStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 22 · function

```
UScriptStruct * FExamplePolymorphicStructBase::GetScriptStruct() const
```

Возвращает результат FExamplePolymorphicStructBase::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FExamplePolymorphicStructBase::StaticStruct()
```

<a id="sym-725285"></a>

## FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 38 · function

```
FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-725286"></a>

## FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 40 · function

```
FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct(FExamplePolymorphicStructBase * DataPtr)
```

AST · строки 40–43

```
42 Вызывает Data.Add(TSharedPtr<FExamplePolymorphicStructBase>(DataPtr))
```

<a id="sym-725287"></a>

## FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 45 · function

```
FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct(FExamplePolymorphicArrayStruct && Other)
```

AST · строки 45–45

```
45 Инициализирует — : Data(MoveTemp(Other.Data))
45 Пустое тело функции.
```

<a id="sym-725288"></a>

## FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 46 · function

```
FExamplePolymorphicArrayStruct::FExamplePolymorphicArrayStruct(const FExamplePolymorphicArrayStruct & Other)
```

AST · строки 46–46

```
46 Инициализирует — : Data(Other.Data)
46 Пустое тело функции.
```

<a id="sym-725289"></a>

## FExamplePolymorphicArrayStruct::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 48 · function

```
FExamplePolymorphicArrayStruct & FExamplePolymorphicArrayStruct::operator =(FExamplePolymorphicArrayStruct && Other)
```

Границы Ctags · строки 48–48

```
48 Записывает в Data значение MoveTemp(Other.Data)
48 Возвращает *this
```

<a id="sym-725290"></a>

## FExamplePolymorphicArrayStruct::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 49 · function

```
FExamplePolymorphicArrayStruct & FExamplePolymorphicArrayStruct::operator =(const FExamplePolymorphicArrayStruct & Other)
```

Границы Ctags · строки 49–49

```
49 Записывает в Data значение Other.Data
49 Возвращает *this
```

<a id="sym-725291"></a>

## FExamplePolymorphicArrayStruct::Clear

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 52 · function

```
void FExamplePolymorphicArrayStruct::Clear()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Data.Reset()
```

<a id="sym-725292"></a>

## FExamplePolymorphicArrayStruct::Num

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 57 · function

```
int32 FExamplePolymorphicArrayStruct::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Data.Num()
```

<a id="sym-725293"></a>

## FExamplePolymorphicArrayStruct::IsValid

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 63 · function

```
bool FExamplePolymorphicArrayStruct::IsValid(int32 Index) const
```

AST · строки 63–66

```
65 Возвращает (Index < Data.Num() && Data[Index].IsValid())
```

<a id="sym-725294"></a>

## FExamplePolymorphicArrayStruct::Get

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 69 · function

```
const FExamplePolymorphicStructBase * FExamplePolymorphicArrayStruct::Get(int32 Index) const
```

AST · строки 69–72

```
71 Возвращает IsValid(Index) ? Data[Index].Get() : nullptr
```

<a id="sym-725295"></a>

## FExamplePolymorphicArrayStruct::Get

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 75 · function

```
FExamplePolymorphicStructBase * FExamplePolymorphicArrayStruct::Get(int32 Index)
```

AST · строки 75–78

```
77 Возвращает IsValid(Index) ? Data[Index].Get() : nullptr
```

<a id="sym-725296"></a>

## FExamplePolymorphicArrayStruct::RemoveAt

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 80 · function

```
void FExamplePolymorphicArrayStruct::RemoveAt(int32 Index)
```

AST · строки 80–86

```
82 Если (Index > 0 && Index < Num())
84   Вызывает Data.RemoveAt(Index)
```

<a id="sym-725297"></a>

## FExamplePolymorphicArrayStruct::Add

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 89 · function

```
void FExamplePolymorphicArrayStruct::Add(FExamplePolymorphicStructBase * DataPtr)
```

AST · строки 89–92

```
91 Вызывает Data.Add(TSharedPtr<FExamplePolymorphicStructBase>(DataPtr))
```

<a id="sym-725298"></a>

## FExamplePolymorphicArrayStruct::Append

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 95 · function

```
void FExamplePolymorphicArrayStruct::Append(const FExamplePolymorphicArrayStruct & OtherHandle)
```

Передаёт управление Data.Append с аргументами OtherHandle.Data. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Data.Append(OtherHandle.Data)
```

<a id="sym-725299"></a>

## FExamplePolymorphicArrayStruct::operator ==

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 101 · function

```
bool FExamplePolymorphicArrayStruct::operator ==(const FExamplePolymorphicArrayStruct & Other) const
```

AST · строки 101–121

```
104 Если (Data.Num() != Other.Data.Num())
106   Возвращает false
109 Цикл — for (int32 It = 0, EndIt = Data.Num(); It < EndIt; ++It)
111   Если (Data[It].IsValid() != Other.Data[It].IsValid())
113     Возвращает false
115   Если (Data[It].Get() != Other.Data[It].Get())
117     Возвращает false
120 Возвращает true
```

<a id="sym-725300"></a>

## FExamplePolymorphicArrayStruct::operator !=

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 124 · function

```
bool FExamplePolymorphicArrayStruct::operator !=(const FExamplePolymorphicArrayStruct & Other) const
```

AST · строки 124–127

```
126 Возвращает !(FExamplePolymorphicArrayStruct::operator==(Other))
```

<a id="sym-725301"></a>

## FExamplePolymorphicArrayStruct::GetArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 130 · function

```
TArrayView<TSharedPtr<FExamplePolymorphicStructBase>> FExamplePolymorphicArrayStruct::GetArray(FExamplePolymorphicArrayStruct & ArrayContainer)
```

Возвращает результат MakeArrayView с аргументами ArrayContainer.Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает MakeArrayView(ArrayContainer.Data)
```

<a id="sym-725302"></a>

## FExamplePolymorphicArrayStruct::SetArrayNum

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 135 · function

```
void FExamplePolymorphicArrayStruct::SetArrayNum(FExamplePolymorphicArrayStruct & ArrayContainer,SIZE_T Num)
```

AST · строки 135–138

```
137 Вызывает ArrayContainer.Data.SetNum(IntCastChecked<int32>(Num))
```

<a id="sym-725303"></a>

## FExamplePolymorphicStruct::FExamplePolymorphicStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 176 · function

```
FExamplePolymorphicStruct::FExamplePolymorphicStruct()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-725304"></a>

## FExamplePolymorphicStruct::FExamplePolymorphicStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 178 · function

```
FExamplePolymorphicStruct::FExamplePolymorphicStruct(const FExamplePolymorphicStruct & Other)
```

AST · строки 178–181

```
180 Записывает в *this значение Other
```

<a id="sym-725305"></a>

## FExamplePolymorphicStruct::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 183 · function

```
FExamplePolymorphicStruct & FExamplePolymorphicStruct::operator =(FExamplePolymorphicStruct && Other)
```

Границы Ctags · строки 183–186

```
185 Записывает в Data значение MoveTemp(Other.Data)
185 Возвращает *this
```

<a id="sym-725306"></a>

## FExamplePolymorphicStruct::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 188 · function

```
FExamplePolymorphicStruct & FExamplePolymorphicStruct::operator =(const FExamplePolymorphicStruct & Other)
```

Границы Ctags · строки 188–220

```
191 Если (this != &Other)
193   Объявляет — const UScriptStruct* DstScriptStruct = Data.IsValid() ? Data->GetScriptStruct() : nullptr;
194   Объявляет — const UScriptStruct* SrcScriptStruct = Other.Data.IsValid() ? Other.Data->GetScriptStruct() : nullptr;
196   Объявляет — const FExamplePolymorphicStructBase* SrcPolymorphicStruct = Other.Data.IsValid() ? Other.Data.Get() : nullptr;
197   Если (SrcPolymorphicStruct)
199     Вызывает CA_ASSUME(SrcScriptStruct != nullptr)
200     Объявляет — FExamplePolymorphicStructBase* const DstPolymorphicStruct = Data.IsValid() ? Data.Get() : nullptr;
201     Если (DstPolymorphicStruct == SrcPolymorphicStruct)
203       Вызывает SrcScriptStruct->CopyScriptStruct(DstPolymorphicStruct, SrcPolymorphicStruct)
205     Иначе
207       Объявляет — FExamplePolymorphicStructBase* NewPolymorphicStruct = static_cast<FExamplePolymorphicStructBase*>(FMemory::Malloc(SrcScriptStruct->GetStructureSize(), SrcScriptStruct->GetMinAlignment()));
208       Вызывает SrcScriptStruct->InitializeStruct(NewPolymorphicStruct)
209       Вызывает SrcScriptStruct->CopyScriptStruct(NewPolymorphicStruct, SrcPolymorphicStruct)
210       Записывает в Data значение MakeShareable(NewPolymorphicStruct)
213   Иначе
215     Вызывает Data.Reset()
219 Возвращает *this
```

<a id="sym-725307"></a>

## FExamplePolymorphicStruct::Reset

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 222 · function

```
void FExamplePolymorphicStruct::Reset()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Data.Reset()
```

<a id="sym-725308"></a>

## FExamplePolymorphicStruct::IsValid

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 227 · function

```
bool FExamplePolymorphicStruct::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Data.IsValid()
```

<a id="sym-725309"></a>

## FExamplePolymorphicStruct::Raise

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 234 · function

```
void FExamplePolymorphicStruct::Raise()
```

AST · строки 234–237

```
236 Записывает в Data значение TSharedPtr<T>(new T)
```

<a id="sym-725310"></a>

## FExamplePolymorphicStruct::GetAs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 241 · function

```
T & FExamplePolymorphicStruct::GetAs()
```

Границы Ctags · строки 241–245

```
243 Вызывает check(Data.Get()->GetScriptStruct() == T::StaticStruct())
244 Возвращает *static_cast<T*>(Data.Get())
```

<a id="sym-725311"></a>

## FExamplePolymorphicStruct::operator ==

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 248 · function

```
bool FExamplePolymorphicStruct::operator ==(const FExamplePolymorphicStruct & Other) const
```

AST · строки 248–271

```
251 Объявляет — const FExamplePolymorphicStructBase* PolymorphicStruct = Data.Get();
252 Объявляет — const FExamplePolymorphicStructBase* OtherPolymorphicStruct = Other.Data.Get();
254 Объявляет — const UScriptStruct* PolymorphicStructScriptStruct = PolymorphicStruct ? PolymorphicStruct->GetScriptStruct() : nullptr;
255 Объявляет — const UScriptStruct* OtherPolymorphicStructScriptStruct = OtherPolymorphicStruct ? OtherPolymorphicStruct->GetScriptStruct() : nullptr;
257 Если (PolymorphicStructScriptStruct != OtherPolymorphicStructScriptStruct)
259   Возвращает false
262 Если (PolymorphicStructScriptStruct)
265   Возвращает PolymorphicStructScriptStruct->CompareScriptStruct(PolymorphicStruct, OtherPolymorphicStruct, 0)
267 Иначе
269   Возвращает false
```

<a id="sym-725312"></a>

## FExamplePolymorphicStruct::operator !=

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 273 · function

```
bool FExamplePolymorphicStruct::operator !=(const FExamplePolymorphicStruct & Other) const
```

AST · строки 273–276

```
275 Возвращает !(FExamplePolymorphicStruct::operator==(Other))
```

<a id="sym-725313"></a>

## FExamplePolymorphicStruct::GetItem

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 278 · function

```
TSharedPtr<FExamplePolymorphicStructBase> & FExamplePolymorphicStruct::GetItem(FExamplePolymorphicStruct & Source)
```

Границы Ctags · строки 278–281

```
280 Возвращает Source.Data
```

<a id="sym-725314"></a>

## FExamplePolymorphicStructFastArrayItem::PostReplicatedAdd

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 322 · prototype

```
void FExamplePolymorphicStructFastArrayItem::PostReplicatedAdd(const struct FExamplePolymorphicStructFastArraySerializer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0726.md#sym-725277)

Комментарий исходника

```
Callbacks
```

<a id="sym-725315"></a>

## FExamplePolymorphicStructFastArrayItem::PostReplicatedChange

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 323 · prototype

```
void FExamplePolymorphicStructFastArrayItem::PostReplicatedChange(const struct FExamplePolymorphicStructFastArraySerializer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0726.md#sym-725278)

<a id="sym-725316"></a>

## FExamplePolymorphicStructFastArrayItem::PreReplicatedRemove

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 324 · prototype

```
void FExamplePolymorphicStructFastArrayItem::PreReplicatedRemove(const struct FExamplePolymorphicStructFastArraySerializer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0726.md#sym-725279)

<a id="sym-725317"></a>

## FExamplePolymorphicStructFastArraySerializer::FExamplePolymorphicStructFastArraySerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 332 · function

```
FExamplePolymorphicStructFastArraySerializer::FExamplePolymorphicStructFastArraySerializer()
```

AST · строки 332–340

```
333 Инициализирует — : FIrisFastArraySerializer() , bHitReplicatedAdd(false) , bHitReplicatedChange(false) , bHitReplicatedRemove(false) , bHitPostReplicatedReceive(false) , bPostReplicatedReceiveWasHitWithUnresolvedReferences(false)
339 Пустое тело функции.
```

<a id="sym-725318"></a>

## FExamplePolymorphicStructFastArraySerializer::GetItemArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 343 · function

```
const ItemArrayType & FExamplePolymorphicStructFastArraySerializer::GetItemArray() const
```

Границы Ctags · строки 343–346

```
345 Возвращает Items
```

<a id="sym-725319"></a>

## FExamplePolymorphicStructFastArraySerializer::GetItemArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 348 · function

```
ItemArrayType & FExamplePolymorphicStructFastArraySerializer::GetItemArray()
```

Границы Ctags · строки 348–351

```
350 Возвращает Items
```

<a id="sym-725320"></a>

## FExamplePolymorphicStructFastArraySerializer::Edit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 354 · function

```
FFastArrayEditor FExamplePolymorphicStructFastArraySerializer::Edit()
```

Возвращает результат FFastArrayEditor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает FFastArrayEditor(*this)
```

<a id="sym-725321"></a>

## FExamplePolymorphicStructFastArraySerializer::PostReplicatedReceive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 359 · function

```
void FExamplePolymorphicStructFastArraySerializer::PostReplicatedReceive(const FFastArraySerializer::FPostReplicatedReceiveParameters & Parameters)
```

AST с фрагментами · строки 359–365

```
361 Записывает в bHitPostReplicatedReceive значение 1U
362 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bPostReplicatedReceiveWasHitWithUnresolvedReferences = Parameters.bHasMoreUnmappedReferences;
364 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-725322"></a>

## FExamplePolymorphicStructA::GetScriptStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 392 · function

```
UScriptStruct * FExamplePolymorphicStructA::GetScriptStruct() const
```

Возвращает результат FExamplePolymorphicStructA::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает FExamplePolymorphicStructA::StaticStruct()
```

<a id="sym-725323"></a>

## FExamplePolymorphicStructB::GetScriptStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 407 · function

```
UScriptStruct * FExamplePolymorphicStructB::GetScriptStruct() const
```

Возвращает результат FExamplePolymorphicStructB::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FExamplePolymorphicStructB::StaticStruct()
```

<a id="sym-725324"></a>

## FExamplePolymorphicStructC::GetScriptStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 425 · function

```
UScriptStruct * FExamplePolymorphicStructC::GetScriptStruct() const
```

Возвращает результат FExamplePolymorphicStructC::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает FExamplePolymorphicStructC::StaticStruct()
```

<a id="sym-725325"></a>

## FExamplePolymorphicStructD::operator ==

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 439 · function

```
bool FExamplePolymorphicStructD::operator ==(const FExamplePolymorphicStructD & Other) const
```

Результат определяет оператор == для левого операнда SomeValue и правого операнда Other.SomeValue.

AST · строки 439–439

```
439 Возвращает SomeValue == Other.SomeValue
```

<a id="sym-725326"></a>

## FExamplePolymorphicStructD::GetScriptStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 444 · function

```
UScriptStruct * FExamplePolymorphicStructD::GetScriptStruct() const
```

Возвращает результат FExamplePolymorphicStructD::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает FExamplePolymorphicStructD::StaticStruct()
```

<a id="sym-725327"></a>

## FExamplePolymorphicStructD_Derived::GetScriptStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 469 · function

```
UScriptStruct * FExamplePolymorphicStructD_Derived::GetScriptStruct() const
```

Возвращает результат FExamplePolymorphicStructD_Derived::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает FExamplePolymorphicStructD_Derived::StaticStruct()
```

<a id="sym-725328"></a>

## UTestPolymorphicStructNetSerializer_TestObject::UTestPolymorphicStructNetSerializer_TestObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 496 · prototype

```
UTestPolymorphicStructNetSerializer_TestObject::UTestPolymorphicStructNetSerializer_TestObject()
```

[Разбор связанной реализации](symbols-0726.md#sym-725280)

<a id="sym-725329"></a>

## UTestPolymorphicStructNetSerializer_TestObject::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestPolymorphicStructNetSerializer.h, строка 498 · prototype

```
void UTestPolymorphicStructNetSerializer_TestObject::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Fragments,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0726.md#sym-725282)

<a id="sym-725330"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 11 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FQuat4f & Value)
```

Границы Ctags · строки 11–14

```
13 Возвращает Message << Value.ToString()
```

<a id="sym-725331"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 16 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FQuat4d & Value)
```

Границы Ctags · строки 16–19

```
18 Возвращает Message << Value.ToString()
```

<a id="sym-725332"></a>

## UE::Net::Private::PrintQuatNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 26 · function

```
FTestMessage & UE::Net::Private::PrintQuatNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 26–29

```
28 Возвращает Message
```

<a id="sym-725333"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::FTestQuatNetSerializerBase

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 40 · prototype

```
UE::Net::Private::FTestQuatNetSerializerBase::FTestQuatNetSerializerBase(const FNetSerializer & NetSerializer,const FNetSerializerConfig & NetSerializerConfig)
```

[Разбор связанной реализации](symbols-0726.md#sym-725350)

<a id="sym-725334"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestQuatNetSerializerBase::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725353)

<a id="sym-725335"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 43 · prototype

```
void UE::Net::Private::FTestQuatNetSerializerBase::TestSerialize(FloatType MaxComponentAbsDiff,int32 MaxComponentUlpDiff)
```

[Разбор связанной реализации](symbols-0726.md#sym-725351)

<a id="sym-725336"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 44 · prototype

```
void UE::Net::Private::FTestQuatNetSerializerBase::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725354)

<a id="sym-725337"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::DegToRad

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 46 · prototype

```
FloatType UE::Net::Private::FTestQuatNetSerializerBase::DegToRad(FloatType Value)
```

[Разбор связанной реализации](symbols-0726.md#sym-725355)

<a id="sym-725338"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::RadToDeg

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 47 · prototype

```
FloatType UE::Net::Private::FTestQuatNetSerializerBase::RadToDeg(FloatType Value)
```

[Разбор связанной реализации](symbols-0726.md#sym-725356)

<a id="sym-725339"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::SignBit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 48 · prototype

```
bool UE::Net::Private::FTestQuatNetSerializerBase::SignBit(FloatType Value)
```

[Разбор связанной реализации](symbols-0726.md#sym-725357)

<a id="sym-725340"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::IsAlmostEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 50 · prototype

```
bool UE::Net::Private::FTestQuatNetSerializerBase::IsAlmostEqual(NetSerializerValuePointer Value0,NetSerializerValuePointer Value1,FloatType MaxComponentAbsDiff,int32 MaxComponentUlpDiff)
```

[Разбор связанной реализации](symbols-0726.md#sym-725358)

<a id="sym-725341"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::InitializeClass

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 52 · prototype

```
void UE::Net::Private::FTestQuatNetSerializerBase::InitializeClass()
```

[Разбор связанной реализации](symbols-0726.md#sym-725359)

<a id="sym-725342"></a>

## UE::Net::Private::FTestUnitQuat4fNetSerializer::FTestUnitQuat4fNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 65 · prototype

```
UE::Net::Private::FTestUnitQuat4fNetSerializer::FTestUnitQuat4fNetSerializer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725360)

<a id="sym-725343"></a>

## UE::Net::Private::FTestUnitQuat4dNetSerializer::FTestUnitQuat4dNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 73 · prototype

```
UE::Net::Private::FTestUnitQuat4dNetSerializer::FTestUnitQuat4dNetSerializer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725361)

<a id="sym-725344"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 77 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestUnitQuat4fNetSerializer,TestSerialize)
```

AST · строки 77–83

```
80 Объявляет — constexpr float MaxValueDiff = 0.0000002f;
81 Объявляет — constexpr int32 MaxUlpDiff = 1;
82 Вызывает TestSerialize(MaxValueDiff, MaxUlpDiff)
```

<a id="sym-725345"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 85 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestUnitQuat4fNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает TestIsEqual()
```

<a id="sym-725346"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 90 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestUnitQuat4fNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает TestValidate()
```

<a id="sym-725347"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 96 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestUnitQuat4dNetSerializer,TestSerialize)
```

AST · строки 96–102

```
99 Объявляет — constexpr double MaxValueDiff = 4E-16;
100 Объявляет — constexpr int32 MaxUlpDiff = 1;
101 Вызывает TestSerialize(MaxValueDiff, MaxUlpDiff)
```

<a id="sym-725348"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 104 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestUnitQuat4dNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает TestIsEqual()
```

<a id="sym-725349"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 109 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestUnitQuat4dNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает TestValidate()
```

<a id="sym-725350"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::FTestQuatNetSerializerBase

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 116 · function

```
UE::Net::Private::FTestQuatNetSerializerBase::FTestQuatNetSerializerBase(const FNetSerializer & NetSerializer,const FNetSerializerConfig & InNetSerializerConfig)
```

AST · строки 116–121

```
117 Инициализирует — : Super(NetSerializer) , NetSerializerConfig(InNetSerializerConfig)
120 Вызывает InitializeClass()
```

<a id="sym-725351"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 124 · function

```
void UE::Net::Private::FTestQuatNetSerializerBase::TestSerialize(FloatType MaxComponentAbsDiff,int32 MaxComponentUlpDiff)
```

AST · строки 124–137

```
126 Объявляет — const auto& EqualityFunc = [MaxComponentAbsDiff, MaxComponentUlpDiff](NetSerializerValuePointer Value0, NetSerializerValuePointer Value1) -> bool { return IsAlmostEqual(Value0, Value1, MaxComponentAbsDiff, MaxComponentUlpDiff); };
128 Перебор — for (const bool bQuantizedCompare : {false, true})
130   Объявляет — TOptional<TFunctionRef<bool(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)>> CompareFunc;
131   Если (!bQuantizedCompare)
133     Записывает в CompareFunc значение EqualityFunc
135   Вызывает Super::TestSerialize(Values.GetData(), Values.GetData(), Values.Num(), NetSerializerConfig, bQuantizedCompare, CompareFunc)
```

<a id="sym-725352"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestSerialize::__anonf4532ddf0102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 126 · function

```
bool UE::Net::Private::FTestQuatNetSerializerBase::TestSerialize::__anonf4532ddf0102(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [MaxComponentAbsDiff, MaxComponentUlpDiff]
126 Возвращает IsAlmostEqual(Value0, Value1, MaxComponentAbsDiff, MaxComponentUlpDiff)
```

<a id="sym-725353"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 140 · function

```
void UE::Net::Private::FTestQuatNetSerializerBase::TestIsEqual()
```

AST · строки 140–172

```
142 Объявляет — TArray<QuatType> CompareValues[2];
143 Объявляет — TArray<bool> ExpectedResults[2];
144 Объявляет — const int32 ValueCount = Values.Num();
148 Вызывает CompareValues[0].SetNumUninitialized(Values.Num())
149 Вызывает FPlatformMemory::Memcpy(CompareValues[0].GetData(), Values.GetData(), Values.Num()*sizeof(QuatType))
150 Вызывает ExpectedResults[0].Init(true, ValueCount)
154 Вызывает CompareValues[1].SetNumUninitialized(ValueCount)
155 Вызывает ExpectedResults[1].Init(false, ValueCount)
156 Цикл — for (int32 ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
159   Вызывает FPlatformMemory::Memcpy(CompareValues[1].GetData() + ValueIt, Values.GetData() + ((ValueIt + 1) % ValueCount), sizeof(QuatType))
163 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
165   Объявляет — constexpr bool bQuantizedCompare = true;
166   Объявляет — bool bSuccess = Super::TestIsEqual(Values.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), ValueCount, NetSerializerConfig, bQuantizedCompare);
167   Если (!bSuccess)
169     Завершает вызов без значения
```

<a id="sym-725354"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 175 · function

```
void UE::Net::Private::FTestQuatNetSerializerBase::TestValidate()
```

AST · строки 175–188

```
179 Объявляет — TArray<bool> ExpectedResults;
180 Вызывает ExpectedResults.Init(true, Values.Num())
182 Объявляет — const bool bSuccess = Super::TestValidate(Values.GetData(), ExpectedResults.GetData(), Values.Num(), NetSerializerConfig);
183 Если (!bSuccess)
185   Завершает вызов без значения
```

<a id="sym-725355"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::DegToRad

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 191 · function

```
FTestQuatNetSerializerBase<QuatType>::FloatType UE::Net::Private::FTestQuatNetSerializerBase::DegToRad(FloatType Value)
```

AST · строки 191–194

```
193 Возвращает Value*PI/180.0f
```

<a id="sym-725356"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::RadToDeg

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 197 · function

```
FTestQuatNetSerializerBase<QuatType>::FloatType UE::Net::Private::FTestQuatNetSerializerBase::RadToDeg(FloatType Value)
```

AST · строки 197–200

```
199 Возвращает Value*180.0f/PI
```

<a id="sym-725357"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::SignBit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 203 · function

```
bool UE::Net::Private::FTestQuatNetSerializerBase::SignBit(FloatType Value)
```

AST · строки 203–214

```
205 Операция — union FFloatAndUint { FloatType Float; UintType Uint; }
211 Объявляет — FFloatAndUint FloatToInt;
212 Записывает в FloatToInt.Float значение Value
213 Возвращает FloatToInt.Uint >> (sizeof(UintType)*8U - 1)
```

<a id="sym-725358"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::IsAlmostEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 217 · function

```
bool UE::Net::Private::FTestQuatNetSerializerBase::IsAlmostEqual(NetSerializerValuePointer Value0,NetSerializerValuePointer Value1,FloatType MaxComponentAbsDiff,int32 MaxComponentUlpDiff)
```

AST · строки 217–238

```
219 Объявляет — const QuatType V0 = *reinterpret_cast<QuatType*>(Value0);
220 Объявляет — const QuatType V1 = *reinterpret_cast<QuatType*>(Value1);
222 Объявляет — const bool bAreUnitQuats = V0.IsNormalized() && V1.IsNormalized();
223 Объявляет — const bool WSignIsEqual = SignBit(V0.W) == SignBit(V1.W);
225 Объявляет — const FloatType AbsDiffX = FMath::Abs(V0.X - V1.X);
226 Объявляет — const FloatType AbsDiffY = FMath::Abs(V0.Y - V1.Y);
227 Объявляет — const FloatType AbsDiffZ = FMath::Abs(V0.Z - V1.Z);
229 Объявляет — const bool EqualUlpX = FMath::IsNearlyEqualByULP(V0.X, V1.X, MaxComponentUlpDiff);
230 Объявляет — const bool EqualUlpY = FMath::IsNearlyEqualByULP(V0.Y, V1.Y, MaxComponentUlpDiff);
231 Объявляет — const bool EqualUlpZ = FMath::IsNearlyEqualByULP(V0.Z, V1.Z, MaxComponentUlpDiff);
232 Если (bAreUnitQuats && WSignIsEqual && ((AbsDiffX <= MaxComponentAbsDiff) || EqualUlpX) && ((AbsDiffY <= MaxComponentAbsDiff) || EqualUlpY) && ((AbsDiffZ <= MaxComponentAbsDiff) || EqualUlpZ))
234   Возвращает true
237 Возвращает false
```

<a id="sym-725359"></a>

## UE::Net::Private::FTestQuatNetSerializerBase::InitializeClass

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 241 · function

```
void UE::Net::Private::FTestQuatNetSerializerBase::InitializeClass()
```

AST · строки 241–285

```
243 Вызывает Values.Reserve(1024)
245 Вызывает Values.Add(QuatType(1.0f, 0.0f, 0.0f, 0.0f))
246 Вызывает Values.Add(QuatType(-1.0f, 0.0f, 0.0f, 0.0f))
247 Вызывает Values.Add(QuatType(0.0f, 1.0f, 0.0f, 0.0f))
248 Вызывает Values.Add(QuatType(0.0f, -1.0f, 0.0f, 0.0f))
249 Вызывает Values.Add(QuatType(0.0f, 0.0f, 1.0f, 0.0f))
250 Вызывает Values.Add(QuatType(0.0f, 0.0f, -1.0f, 0.0f))
251 Вызывает Values.Add(QuatType(0.0f, 0.0f, 0.0f, 1.0f))
252 Вызывает Values.Add(QuatType(0.0f, 0.0f, 0.0f, -1.0f))
255 Объявляет — RotatorType Rotator;
256 Объявляет — const float Angles[] = { 0.0f, 45.0f, 90.0f, 135.0f, 180.0f, 225.0f, 270.0f, 315.0f };
257 Перебор — for (const float Pitch : Angles)
259   Записывает в Rotator.Pitch значение Pitch
260   Перебор — for (const float Yaw : Angles)
262     Записывает в Rotator.Yaw значение Yaw
263     Перебор — for (const float Roll : Angles)
265       Записывает в Rotator.Roll значение Roll
266       Вызывает Values.Add(QuatType(Rotator))
273 Объявляет — RotatorType Rotator;
275 Записывает в Rotator.Pitch значение 1.0f
276 Записывает в Rotator.Yaw значение 2.0f
277 Записывает в Rotator.Roll значение 3.0f
278 Вызывает Values.Add(QuatType(Rotator))
280 Записывает в Rotator.Pitch значение 357.777777f
281 Записывает в Rotator.Yaw значение 358.888888f
282 Записывает в Rotator.Roll значение 359.999999f
283 Вызывает Values.Add(QuatType(Rotator))
```

<a id="sym-725360"></a>

## UE::Net::Private::FTestUnitQuat4fNetSerializer::FTestUnitQuat4fNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 288 · function

```
UE::Net::Private::FTestUnitQuat4fNetSerializer::FTestUnitQuat4fNetSerializer()
```

AST · строки 288–291

```
289 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FUnitQuat4fNetSerializer), *UE_NET_GET_SERIALIZER(FUnitQuat4fNetSerializer).DefaultConfig)
290 Пустое тело функции.
```

<a id="sym-725361"></a>

## UE::Net::Private::FTestUnitQuat4dNetSerializer::FTestUnitQuat4dNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestQuatNetSerializers.cpp, строка 294 · function

```
UE::Net::Private::FTestUnitQuat4dNetSerializer::FTestUnitQuat4dNetSerializer()
```

AST · строки 294–297

```
295 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FUnitQuat4dNetSerializer), *UE_NET_GET_SERIALIZER(FUnitQuat4dNetSerializer).DefaultConfig)
296 Пустое тело функции.
```

<a id="sym-725362"></a>

## UE::Net::Private::PrintRemoteObjectIdNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintRemoteObjectIdNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message
```

<a id="sym-725363"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::FTestRemoteObjectIdNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 18 · function

```
UE::Net::Private::FTestRemoteObjectIdNetSerializer::FTestRemoteObjectIdNetSerializer()
```

AST · строки 18–18

```
18 Инициализирует — : TTestNetSerializerFixture<PrintRemoteObjectIdNetSerializerConfig, FRemoteObjectId>(UE_NET_GET_SERIALIZER(FRemoteObjectIdNetSerializer))
18 Пустое тело функции.
```

<a id="sym-725364"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725379)

<a id="sym-725365"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 21 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725380)

<a id="sym-725366"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 22 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725381)

<a id="sym-725367"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 23 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725382)

<a id="sym-725368"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725376)

<a id="sym-725369"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725377)

<a id="sym-725370"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUpTestValues()
```

[Разбор связанной реализации](symbols-0726.md#sym-725378)

<a id="sym-725371"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 40 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteObjectIdNetSerializer,HasTestValues)
```

AST · строки 40–43

```
42 Вызывает UE_NET_ASSERT_GT_MSG(TestValues.Num(), 0, "No test values found")
```

<a id="sym-725372"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 45 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteObjectIdNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TestIsEqual()
```

<a id="sym-725373"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 50 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteObjectIdNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает TestValidate()
```

<a id="sym-725374"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 55 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteObjectIdNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает TestQuantize()
```

<a id="sym-725375"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 60 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteObjectIdNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает TestSerialize()
```

<a id="sym-725376"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 65 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUp()
```

AST · строки 65–73

```
67 Вызывает Super::SetUp()
69 Если (TestValues.Num() == 0)
71   Вызывает SetUpTestValues()
```

<a id="sym-725377"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 75 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TearDown()
```

AST · строки 75–80

```
77 Вызывает TestValues.Reset()
79 Вызывает Super::TearDown()
```

<a id="sym-725378"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 82 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::SetUpTestValues()
```

AST · строки 82–97

```
84 Вызывает TestValues.Add(FRemoteObjectId())
86 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::FirstValid), 0))
87 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::FirstValid), 1))
88 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::FirstValid), MAX_REMOTE_OBJECT_SERIAL_NUMBER / 2))
89 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::FirstValid), MAX_REMOTE_OBJECT_SERIAL_NUMBER - 1))
90 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::FirstValid), MAX_REMOTE_OBJECT_SERIAL_NUMBER))
92 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Max), 0))
93 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Max), 1))
94 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Max), MAX_REMOTE_OBJECT_SERIAL_NUMBER / 2))
95 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Max), MAX_REMOTE_OBJECT_SERIAL_NUMBER - 1))
96 Вызывает TestValues.Add(FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Max), MAX_REMOTE_OBJECT_SERIAL_NUMBER))
```

<a id="sym-725379"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 99 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestIsEqual()
```

AST · строки 99–130

```
101 Объявляет — const int32 TestValueCount = TestValues.Num();
103 Объявляет — TArray<FRemoteObjectId> CompareValues[2];
104 Объявляет — TArray<bool> ExpectedResults[2];
106 Записывает в CompareValues[0] значение TestValues
107 Вызывает ExpectedResults[0].Init(true, TestValueCount)
109 Цикл — for (int32 ValueIt = 0; ValueIt < TestValueCount; ++ValueIt)
111   Объявляет — const int32 NextValueIndex = (ValueIt + 1U) % TestValueCount;
113   Вызывает CompareValues[1].Add(TestValues[NextValueIndex])
114   Вызывает ExpectedResults[1].Add(TestValues[ValueIt] == TestValues[NextValueIndex])
118 Перебор — for (int32 TestRoundIt : {0, 1})
121   Перебор — for (const bool bQuantizedCompare : {true, false})
123     Объявляет — const bool bSuccess = Super::TestIsEqual(TestValues.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), TestValueCount, SerializerConfig, bQuantizedCompare);
124     Если (!bSuccess)
126       Завершает вызов без значения
```

<a id="sym-725380"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 132 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestValidate()
```

AST · строки 132–138

```
134 Объявляет — TArray<bool> ExpectedResults;
135 Вызывает ExpectedResults.Init(true, TestValues.Num())
137 Вызывает Super::TestValidate(TestValues.GetData(), ExpectedResults.GetData(), TestValues.Num(), SerializerConfig)
```

<a id="sym-725381"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 140 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestQuantize()
```

AST · строки 140–143

```
142 Вызывает Super::TestQuantize(TestValues.GetData(), TestValues.Num(), SerializerConfig)
```

<a id="sym-725382"></a>

## UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectIdNetSerializer.cpp, строка 145 · function

```
void UE::Net::Private::FTestRemoteObjectIdNetSerializer::TestSerialize()
```

AST · строки 145–149

```
147 Объявляет — constexpr bool bQuantizedCompare = false;
148 Вызывает Super::TestSerialize(TestValues.GetData(), TestValues.GetData(), TestValues.Num(), SerializerConfig, bQuantizedCompare)
```

<a id="sym-725383"></a>

## UTestReplicatedObjectWithRemoteReference::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.cpp, строка 12 · function

```
void UTestReplicatedObjectWithRemoteReference::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление Super::GetLifetimeReplicatedProps с аргументами OutLifetimeProps. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
```

<a id="sym-725384"></a>

## UTestReplicatedObjectWithRemoteReference::RemoteRPCWithRemoteReferenceParam_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.cpp, строка 17 · function

```
void UTestReplicatedObjectWithRemoteReference::RemoteRPCWithRemoteReferenceParam_Implementation(FRemoteObjectReference RemoteReference)
```

AST · строки 17–21

```
19 Операция — RemoteRPCWithRemoteReferenceParamCallCount++
20 Записывает в LastReceivedRemoteReference значение RemoteReference
```

<a id="sym-725385"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.cpp, строка 29 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FRPCTestFixture,TestRemoteObjectReference)
```

AST · строки 29–66

```
32 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
35 Объявляет — UTestReplicatedObjectWithRemoteReference* TestObject = Server->CreateObject<UTestReplicatedObjectWithRemoteReference>();
36 Объявляет — UReplicatedTestObject* ReferencedObject = Server->CreateObject<UReplicatedTestObject>();
38 Записывает в TestObject->bIsServerObject значение true
39 Записывает в TestObject->ReplicationSystem значение Server->GetReplicationSystem()
40 Вызывает Server->ReplicationSystem->SetOwningNetConnection(TestObject->NetRefHandle, Client->ConnectionIdOnServer)
42 Записывает в TestObject->RemoteReferenceProperty значение FRemoteObjectReference(ReferencedObject)
43 Вызывает TestObject->RemoteRPCWithRemoteReferenceParam(FRemoteObjectReference(ReferencedObject))
45 Вызывает Server->NetUpdate()
46 Вызывает Server->SendAndDeliverTo(Client, true)
47 Вызывает Server->PostSendUpdate()
49 Объявляет — UTestReplicatedObjectWithRemoteReference* ClientTestObject = Client->GetObjectAs<UTestReplicatedObjectWithRemoteReference>(TestObject->NetRefHandle);
51 Вызывает UE_NET_ASSERT_NE(ClientTestObject, nullptr)
52 Вызывает UE_NET_ASSERT_EQ(ClientTestObject->RemoteRPCWithRemoteReferenceParamCallCount, 1)
55 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->LastReceivedRemoteReference.GetRemoteId().IsValid())
56 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->RemoteReferenceProperty.GetRemoteId().IsValid())
59 Объявляет — UReplicatedTestObject* ResolvedRPCParameter = Cast<UReplicatedTestObject>(ClientTestObject->LastReceivedRemoteReference.Resolve());
60 Объявляет — UReplicatedTestObject* ResolvedProperty = Cast<UReplicatedTestObject>(ClientTestObject->RemoteReferenceProperty.Resolve());
64 Вызывает UE_NET_ASSERT_EQ(ResolvedRPCParameter, ReferencedObject)
65 Вызывает UE_NET_ASSERT_EQ(ResolvedProperty, ReferencedObject)
```

<a id="sym-725386"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.cpp, строка 68 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FRPCTestFixture,TestRemoteObjectReferencePaths)
```

AST · строки 68–118

```
71 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
74 Объявляет — FScopedRemoteDelegateOverride ScopedDelegateOverride;
77 Объявляет — UTestReplicatedObjectWithRemoteReference* TestObject = Server->CreateObject<UTestReplicatedObjectWithRemoteReference>();
80 Объявляет — UTestNamedObject* ServerReferencedObject = NewObject<UTestNamedObject>(GetTransientPackage(), UTestNamedObject::StaticClass(), "TestNamedObject");
82 Записывает в TestObject->bIsServerObject значение true
83 Записывает в TestObject->ReplicationSystem значение Server->GetReplicationSystem()
84 Вызывает Server->ReplicationSystem->SetOwningNetConnection(TestObject->NetRefHandle, Client->ConnectionIdOnServer)
86 Записывает в TestObject->RemoteReferenceProperty значение FRemoteObjectReference(ServerReferencedObject)
87 Вызывает TestObject->RemoteRPCWithRemoteReferenceParam(FRemoteObjectReference(ServerReferencedObject))
89 Вызывает Server->NetUpdate()
90 Вызывает Server->SendTo(Client)
91 Вызывает Server->PostSendUpdate()
95 Вызывает ServerReferencedObject->MarkAsGarbage()
96 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
97 Записывает в ServerReferencedObject значение nullptr
99 Объявляет — UTestNamedObject* ClientReferencedObject = NewObject<UTestNamedObject>(GetTransientPackage(), UTestNamedObject::StaticClass(), "TestNamedObject");
102 Вызывает Server->DeliverTo(Client, true)
104 Объявляет — UTestReplicatedObjectWithRemoteReference* ClientTestObject = Client->GetObjectAs<UTestReplicatedObjectWithRemoteReference>(TestObject->NetRefHandle);
106 Вызывает UE_NET_ASSERT_NE(ClientTestObject, nullptr)
107 Вызывает UE_NET_ASSERT_EQ(ClientTestObject->RemoteRPCWithRemoteReferenceParamCallCount, 1)
110 Вызывает UE_NET_ASSERT_TRUE(ClientTestObject->LastReceivedRemoteReference.GetRemoteId().IsValid())
113 Объявляет — UTestNamedObject* ClientResolvedObjectRPC = Cast<UTestNamedObject>(ClientTestObject->LastReceivedRemoteReference.Resolve());
114 Вызывает UE_NET_ASSERT_EQ(ClientResolvedObjectRPC, ClientReferencedObject)
116 Объявляет — UTestNamedObject* ClientResolvedObjectProperty = Cast<UTestNamedObject>(ClientTestObject->RemoteReferenceProperty.Resolve());
117 Вызывает UE_NET_ASSERT_EQ(ClientResolvedObjectProperty, ClientReferencedObject)
```

<a id="sym-725387"></a>

## UTestReplicatedObjectWithRemoteReference::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.h, строка 21 · prototype

```
void UTestReplicatedObjectWithRemoteReference::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725383)

<a id="sym-725388"></a>

## UTestReplicatedObjectWithRemoteReference::RemoteRPCWithRemoteReferenceParam

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.h, строка 27 · prototype

```
void UTestReplicatedObjectWithRemoteReference::RemoteRPCWithRemoteReferenceParam(FRemoteObjectReference RemoteReference)
```

Явное объявление · строки 27–27

```
27 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется RemoteRPCWithRemoteReferenceParam_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0726.md#sym-725384)

<a id="sym-725389"></a>

## UE::Net::Private::FScopedRemoteDelegateOverride::FScopedRemoteDelegateOverride

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.h, строка 42 · function

```
UE::Net::Private::FScopedRemoteDelegateOverride::FScopedRemoteDelegateOverride()
```

AST · строки 42–48

```
43 Инициализирует — : OldStoreRemoteObjectDataDelegate(UE::RemoteObject::Transfer::StoreRemoteObjectDataDelegate) , OldRestoreRemoteObjectDataDelegate(UE::RemoteObject::Transfer::RestoreRemoteObjectDataDelegate)
46 Вызывает UE::RemoteObject::Transfer::StoreRemoteObjectDataDelegate.BindLambda([](const UE::RemoteObject::Transfer::FMigrateSendParams&) {})
47 Вызывает UE::RemoteObject::Transfer::RestoreRemoteObjectDataDelegate.BindLambda([](const FUObjectMigrationContext&) {})
```

<a id="sym-725390"></a>

## UE::Net::Private::FScopedRemoteDelegateOverride::FScopedRemoteDelegateOverride::__anon4e3048680102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.h, строка 46 · function

```
UE::Net::Private::FScopedRemoteDelegateOverride::FScopedRemoteDelegateOverride::__anon4e3048680102(const UE::RemoteObject::Transfer::FMigrateSendParams&)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Пустое тело функции.
```

<a id="sym-725391"></a>

## UE::Net::Private::FScopedRemoteDelegateOverride::FScopedRemoteDelegateOverride::__anon4e3048680202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.h, строка 47 · function

```
UE::Net::Private::FScopedRemoteDelegateOverride::FScopedRemoteDelegateOverride::__anon4e3048680202(const FUObjectMigrationContext&)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Пустое тело функции.
```

<a id="sym-725392"></a>

## UE::Net::Private::FScopedRemoteDelegateOverride::~FScopedRemoteDelegateOverride

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteObjectReferenceNetSerializer.h, строка 50 · function

```
UE::Net::Private::FScopedRemoteDelegateOverride::~FScopedRemoteDelegateOverride()
```

AST · строки 50–54

```
52 Записывает в UE::RemoteObject::Transfer::StoreRemoteObjectDataDelegate значение OldStoreRemoteObjectDataDelegate
53 Записывает в UE::RemoteObject::Transfer::RestoreRemoteObjectDataDelegate значение OldRestoreRemoteObjectDataDelegate
```

<a id="sym-725393"></a>

## UE::Net::Private::PrintRemoteServerIdNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintRemoteServerIdNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message
```

<a id="sym-725394"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::FTestRemoteServerIdNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 18 · function

```
UE::Net::Private::FTestRemoteServerIdNetSerializer::FTestRemoteServerIdNetSerializer()
```

AST · строки 18–18

```
18 Инициализирует — : TTestNetSerializerFixture<PrintRemoteServerIdNetSerializerConfig, FRemoteServerId>(UE_NET_GET_SERIALIZER(FRemoteServerIdNetSerializer))
18 Пустое тело функции.
```

<a id="sym-725395"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725410)

<a id="sym-725396"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 21 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725411)

<a id="sym-725397"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 22 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725412)

<a id="sym-725398"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 23 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725413)

<a id="sym-725399"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725407)

<a id="sym-725400"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725408)

<a id="sym-725401"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUpTestValues()
```

[Разбор связанной реализации](symbols-0726.md#sym-725409)

<a id="sym-725402"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 40 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteServerIdNetSerializer,HasTestValues)
```

AST · строки 40–43

```
42 Вызывает UE_NET_ASSERT_GT_MSG(TestValues.Num(), 0, "No test values found")
```

<a id="sym-725403"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 45 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteServerIdNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TestIsEqual()
```

<a id="sym-725404"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 50 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteServerIdNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает TestValidate()
```

<a id="sym-725405"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 55 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteServerIdNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает TestQuantize()
```

<a id="sym-725406"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 60 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRemoteServerIdNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает TestSerialize()
```

<a id="sym-725407"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 65 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUp()
```

AST · строки 65–73

```
67 Вызывает Super::SetUp()
69 Если (TestValues.Num() == 0)
71   Вызывает SetUpTestValues()
```

<a id="sym-725408"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 75 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TearDown()
```

AST · строки 75–80

```
77 Вызывает TestValues.Reset()
79 Вызывает Super::TearDown()
```

<a id="sym-725409"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 82 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::SetUpTestValues()
```

AST · строки 82–94

```
84 Вызывает TestValues.Add(FRemoteServerId())
86 Вызывает TestValues.Add(FRemoteServerId(ERemoteServerIdConstants::FirstValid))
87 Вызывает TestValues.Add(FRemoteServerId::FromIdNumber(static_cast<uint32>(ERemoteServerIdConstants::FirstValid) + 1))
88 Вызывает TestValues.Add(FRemoteServerId(ERemoteServerIdConstants::Database))
89 Вызывает TestValues.Add(FRemoteServerId(ERemoteServerIdConstants::Asset))
90 Вызывает TestValues.Add(FRemoteServerId(ERemoteServerIdConstants::Local))
91 Вызывает TestValues.Add(FRemoteServerId::FromIdNumber(static_cast<uint32>(ERemoteServerIdConstants::Max) / 2))
92 Вызывает TestValues.Add(FRemoteServerId::FromIdNumber(static_cast<uint32>(ERemoteServerIdConstants::FirstReserved) - 1))
93 Вызывает TestValues.Add(FRemoteServerId(ERemoteServerIdConstants::FirstReserved))
```

<a id="sym-725410"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 96 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestIsEqual()
```

AST · строки 96–127

```
98 Объявляет — const int32 TestValueCount = TestValues.Num();
100 Объявляет — TArray<FRemoteServerId> CompareValues[2];
101 Объявляет — TArray<bool> ExpectedResults[2];
103 Записывает в CompareValues[0] значение TestValues
104 Вызывает ExpectedResults[0].Init(true, TestValueCount)
106 Цикл — for (int32 ValueIt = 0; ValueIt < TestValueCount; ++ValueIt)
108   Объявляет — const int32 NextValueIndex = (ValueIt + 1U) % TestValueCount;
110   Вызывает CompareValues[1].Add(TestValues[NextValueIndex])
111   Вызывает ExpectedResults[1].Add(TestValues[ValueIt] == TestValues[NextValueIndex])
115 Перебор — for (int32 TestRoundIt : {0, 1})
118   Перебор — for (const bool bQuantizedCompare : {true, false})
120     Объявляет — const bool bSuccess = Super::TestIsEqual(TestValues.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), TestValueCount, SerializerConfig, bQuantizedCompare);
121     Если (!bSuccess)
123       Завершает вызов без значения
```

<a id="sym-725411"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 129 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestValidate()
```

AST · строки 129–135

```
131 Объявляет — TArray<bool> ExpectedResults;
132 Вызывает ExpectedResults.Init(true, TestValues.Num())
134 Вызывает Super::TestValidate(TestValues.GetData(), ExpectedResults.GetData(), TestValues.Num(), SerializerConfig)
```

<a id="sym-725412"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 137 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestQuantize()
```

AST · строки 137–140

```
139 Вызывает Super::TestQuantize(TestValues.GetData(), TestValues.Num(), SerializerConfig)
```

<a id="sym-725413"></a>

## UE::Net::Private::FTestRemoteServerIdNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRemoteServerIdNetSerializer.cpp, строка 142 · function

```
void UE::Net::Private::FTestRemoteServerIdNetSerializer::TestSerialize()
```

AST · строки 142–146

```
144 Объявляет — constexpr bool bQuantizedCompare = false;
145 Вызывает Super::TestSerialize(TestValues.GetData(), TestValues.GetData(), TestValues.Num(), SerializerConfig, bQuantizedCompare)
```

<a id="sym-725414"></a>

## operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 7 · function

```
UE::Net::FTestMessage & operator <<(UE::Net::FTestMessage & Message,const FRepMovement & Value)
```

Границы Ctags · строки 7–23

```
9 Возвращает Message << "LinearVelocity: " << Value.LinearVelocity << '\n' << "AngularVelocity: " << Value.AngularVelocity << '\n' << "Location: " << Value.Location << '\n' << "Rotation: " << Value.Rotation.ToString() << '\n' << "Acceleration: " << Value.Acceleration << '\n' << "bSimulatedPhysicSleep: " << Value.bSimulatedPhysicSleep << '\n' << "bRepPhysics: " << Value.bRepPhysics << '\n' << "bRepAcceleration: " << Value.bRepAcceleration << '\n' << "ServerFrame: " << Value.ServerFrame << '\n' << "ServerPhysicsHandle: " << Value.ServerPhysicsHandle << '\n' << "LocationQuantizationLevel: " << (uint32)Value.LocationQuantizationLevel << '\n' << "VelocityQuantizationLevel: " << (uint32)Value.VelocityQuantizationLevel << '\n' << "RotationQuantizationLevel: " << (uint32)Value.RotationQuantizationLevel
```

<a id="sym-725415"></a>

## UE::Net::Private::PrintRepMovementNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 28 · function

```
FTestMessage & UE::Net::Private::PrintRepMovementNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 28–31

```
30 Возвращает Message
```

<a id="sym-725416"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::FTestRepMovementNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 38 · function

```
UE::Net::Private::FTestRepMovementNetSerializer::FTestRepMovementNetSerializer()
```

AST · строки 38–38

```
38 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FRepMovementNetSerializer))
38 Пустое тело функции.
```

<a id="sym-725417"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 40 · prototype

```
void UE::Net::Private::FTestRepMovementNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725426)

<a id="sym-725418"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 41 · prototype

```
void UE::Net::Private::FTestRepMovementNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725427)

<a id="sym-725419"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestRepMovementNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725428)

<a id="sym-725420"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 45 · prototype

```
void UE::Net::Private::FTestRepMovementNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725425)

<a id="sym-725421"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::OneTimeClassInitialization

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 51 · prototype

```
void UE::Net::Private::FTestRepMovementNetSerializer::OneTimeClassInitialization()
```

[Разбор связанной реализации](symbols-0726.md#sym-725429)

<a id="sym-725422"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 54 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRepMovementNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает TestIsEqual()
```

<a id="sym-725423"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 59 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRepMovementNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает TestSerialize()
```

<a id="sym-725424"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 64 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRepMovementNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает TestSerializeDelta()
```

<a id="sym-725425"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 69 · function

```
void UE::Net::Private::FTestRepMovementNetSerializer::SetUp()
```

AST · строки 69–73

```
71 Вызывает Super::SetUp()
72 Вызывает OneTimeClassInitialization()
```

<a id="sym-725426"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 75 · function

```
void UE::Net::Private::FTestRepMovementNetSerializer::TestIsEqual()
```

AST · строки 75–106

```
77 Объявляет — constexpr int32 TestRoundCount = 2;
78 Объявляет — TArray<FRepMovement> CompareValues[TestRoundCount];
79 Объявляет — TArray<bool> ExpectedResults[TestRoundCount];
81 Объявляет — const int32 ValueCount = Values.Num();
82 Цикл — for (int32 TestRoundIt = 0, TestRoundEndIt = TestRoundCount; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
84   Вызывает CompareValues[TestRoundIt].Reserve(ValueCount)
85   Вызывает ExpectedResults[TestRoundIt].Reserve(ValueCount)
87   Объявляет — const int32 SourceValueItOffset = TestRoundIt;
88   Объявляет — const bool ExpectedResult = (TestRoundIt == 0U);
89   Цикл — for (int32 ValueIt = 0, ValueEndIt = ValueCount; ValueIt < ValueEndIt; ++ValueIt)
91     Вызывает CompareValues[TestRoundIt].Push(Values[(ValueIt + SourceValueItOffset) % ValueEndIt])
92     Вызывает ExpectedResults[TestRoundIt].Push(ExpectedResult)
96 Объявляет — const FRepMovementNetSerializerConfig Config;
97 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = TestRoundCount; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
99   Объявляет — constexpr bool bQuantizedCompare = true;
100   Объявляет — bool bSuccess = Super::TestIsEqual(Values.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), CompareValues[TestRoundIt].Num(), Config, bQuantizedCompare);
101   Если (!bSuccess)
103     Завершает вызов без значения
```

<a id="sym-725427"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 108 · function

```
void UE::Net::Private::FTestRepMovementNetSerializer::TestSerialize()
```

AST · строки 108–113

```
110 Объявляет — const FRepMovementNetSerializerConfig Config;
111 Объявляет — constexpr bool bQuantizedCompare = true;
112 Вызывает Super::TestSerialize(Values.GetData(), Values.GetData(), Values.Num(), Config, bQuantizedCompare)
```

<a id="sym-725428"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 115 · function

```
void UE::Net::Private::FTestRepMovementNetSerializer::TestSerializeDelta()
```

AST · строки 115–119

```
117 Объявляет — const FRepMovementNetSerializerConfig Config;
118 Вызывает Super::TestSerializeDelta(Values.GetData(), Values.Num(), Config)
```

<a id="sym-725429"></a>

## UE::Net::Private::FTestRepMovementNetSerializer::OneTimeClassInitialization

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRepMovementNetSerializer.cpp, строка 121 · function

```
void UE::Net::Private::FTestRepMovementNetSerializer::OneTimeClassInitialization()
```

AST · строки 121–185

```
123 Если (bIsClassInitialized)
125   Завершает вызов без значения
130 Вызывает Values.Emplace()
135 Объявляет — FRepMovement& Value = Values.Emplace_GetRef();
136 Записывает в Value.LinearVelocity значение FVector(10.01, -20.23, 40.05)
137 Записывает в Value.AngularVelocity значение FVector(1000.23, -2000.05, 4000.01)
138 Записывает в Value.Location значение FVector(100000.05, -200000.01, 400000.23)
139 Записывает в Value.Rotation значение FRotator(213.16, 23.75, 109.12)
141 Объявляет — FRepMovement ValueWithServerFrame = Value;
142 Записывает в ValueWithServerFrame.ServerFrame значение 1908246313
143 Вызывает Values.Add(ValueWithServerFrame)
145 Объявляет — FRepMovement ValueWithPhysicsHandle = Value;
146 Записывает в ValueWithPhysicsHandle.ServerPhysicsHandle значение 4711
147 Вызывает Values.Add(ValueWithPhysicsHandle)
152 Объявляет — FRepMovement& Value = Values.Emplace_GetRef();
153 Записывает в Value.LinearVelocity значение FVector(10.01, 40.05, -20.23)
154 Записывает в Value.AngularVelocity значение FVector(-2000.05, 1000.23, 4000.01)
155 Записывает в Value.Location значение FVector(400000.23, 100000.05, -200000.01)
156 Записывает в Value.Rotation значение FRotator(213.16, 23.75, 109.12)
157 Записывает в Value.bRepPhysics значение true
159 Объявляет — FRepMovement ValueWithSimulatedPhysicSleep = Value;
160 Записывает в ValueWithSimulatedPhysicSleep.bSimulatedPhysicSleep значение true
161 Вызывает Values.Add(ValueWithSimulatedPhysicSleep)
166 Объявляет — FRepMovement& Value = Values.Emplace_GetRef();
167 Записывает в Value.LinearVelocity значение FVector(11.33, -50.23, 41.05)
168 Записывает в Value.AngularVelocity значение FVector(599.23, -2001.05, 4010.01)
169 Записывает в Value.Location значение FVector(100342.05, -190200.01, 298000.43)
170 Записывает в Value.Rotation значение FRotator(99.16, 10.75, 0.01)
171 Записывает в Value.bRepAcceleration значение true
172 Записывает в Value.Acceleration значение FVector(1501.11, 1.33, 10.11)
174 Объявляет — FRepMovement ValueWithServerFrame = Value;
175 Записывает в ValueWithServerFrame.ServerFrame значение 1908246315
176 Вызывает Values.Add(ValueWithServerFrame)
178 Объявляет — FRepMovement ValueWithPhysicsHandle = Value;
179 Записывает в ValueWithPhysicsHandle.ServerPhysicsHandle значение 4718
180 Вызывает Values.Add(ValueWithPhysicsHandle)
184 Записывает в bIsClassInitialized значение true
```

<a id="sym-725430"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FRotator3f & Rotator)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message << Rotator.ToString()
```

<a id="sym-725431"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 15 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FRotator3d & Rotator)
```

Границы Ctags · строки 15–18

```
17 Возвращает Message << Rotator.ToString()
```

<a id="sym-725432"></a>

## UE::Net::Private::PrintRotatorNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 25 · function

```
FTestMessage & UE::Net::Private::PrintRotatorNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 25–28

```
27 Возвращает Message
```

<a id="sym-725433"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::FTestRotatorNetSerializerBase

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 37 · function

```
UE::Net::Private::FTestRotatorNetSerializerBase::FTestRotatorNetSerializerBase(const FNetSerializer & Serializer)
```

AST · строки 37–37

```
37 Инициализирует — : Super(Serializer)
37 Пустое тело функции.
```

<a id="sym-725434"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 39 · prototype

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725459)

<a id="sym-725435"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 40 · prototype

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725460)

<a id="sym-725436"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 41 · prototype

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725458)

<a id="sym-725437"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725461)

<a id="sym-725438"></a>

## UE::Net::Private::FTestRotatorAsShortNetSerializer::FTestRotatorAsShortNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 96 · function

```
UE::Net::Private::FTestRotatorAsShortNetSerializer::FTestRotatorAsShortNetSerializer()
```

AST · строки 96–101

```
97 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FRotatorAsShortNetSerializer))
99 Записывает в ValueTolerance значение 1.5f*(360.0f/65536.0f)
100 Записывает в NetSerializerConfig значение UE_NET_GET_SERIALIZER_DEFAULT_CONFIG(FRotatorAsShortNetSerializer)
```

<a id="sym-725439"></a>

## UE::Net::Private::FTestRotatorAsByteNetSerializer::FTestRotatorAsByteNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 110 · function

```
UE::Net::Private::FTestRotatorAsByteNetSerializer::FTestRotatorAsByteNetSerializer()
```

AST · строки 110–115

```
111 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FRotatorAsByteNetSerializer))
113 Записывает в ValueTolerance значение 1.5f*(360.0f/256.0f)
114 Записывает в NetSerializerConfig значение UE_NET_GET_SERIALIZER_DEFAULT_CONFIG(FRotatorAsByteNetSerializer)
```

<a id="sym-725440"></a>

## UE::Net::Private::FTestRotator3fNetSerializer::FTestRotator3fNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 124 · function

```
UE::Net::Private::FTestRotator3fNetSerializer::FTestRotator3fNetSerializer()
```

AST · строки 124–129

```
125 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FRotator3fNetSerializer))
127 Записывает в ValueTolerance значение 1.5f*(360.0f/65536.0f)
128 Записывает в NetSerializerConfig значение UE_NET_GET_SERIALIZER_DEFAULT_CONFIG(FRotator3fNetSerializer)
```

<a id="sym-725441"></a>

## UE::Net::Private::FTestRotator3dNetSerializer::FTestRotator3dNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 138 · function

```
UE::Net::Private::FTestRotator3dNetSerializer::FTestRotator3dNetSerializer()
```

AST · строки 138–143

```
139 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FRotator3dNetSerializer))
141 Записывает в ValueTolerance значение 1.5f*(360.0f/65536.0f)
142 Записывает в NetSerializerConfig значение UE_NET_GET_SERIALIZER_DEFAULT_CONFIG(FRotator3dNetSerializer)
```

<a id="sym-725442"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 147 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsShortNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает TestIsEqual()
```

<a id="sym-725443"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 152 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsShortNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает TestSerialize()
```

<a id="sym-725444"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 157 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsShortNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает TestSerializeDelta()
```

<a id="sym-725445"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 162 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsShortNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает TestValidate()
```

<a id="sym-725446"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 168 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsByteNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает TestIsEqual()
```

<a id="sym-725447"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 173 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsByteNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает TestSerialize()
```

<a id="sym-725448"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 178 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsByteNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает TestSerializeDelta()
```

<a id="sym-725449"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 183 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotatorAsByteNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает TestValidate()
```

<a id="sym-725450"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 189 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3fNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает TestIsEqual()
```

<a id="sym-725451"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 194 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3fNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает TestSerialize()
```

<a id="sym-725452"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 199 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3fNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает TestSerializeDelta()
```

<a id="sym-725453"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 204 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3fNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает TestValidate()
```

<a id="sym-725454"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 210 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3dNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает TestIsEqual()
```

<a id="sym-725455"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 215 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3dNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает TestSerialize()
```

<a id="sym-725456"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 220 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3dNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает TestSerializeDelta()
```

<a id="sym-725457"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 225 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestRotator3dNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает TestValidate()
```

<a id="sym-725458"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 231 · function

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestIsEqual()
```

AST · строки 231–257

```
233 Объявляет — RotatorType CompareValues[2][sizeof(Values)/sizeof(Values[0])];
234 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
236 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
239   Вызывает FPlatformMemory::Memcpy(&CompareValues[0][ValueIt], &Values[ValueIt], sizeof(RotatorType))
240   Записывает в ExpectedResults[0][ValueIt] значение true
242 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
244   Вызывает FPlatformMemory::Memcpy(&CompareValues[1][ValueIt], &Values[(ValueIt + 1) % ValueCount], sizeof(RotatorType))
245   Записывает в ExpectedResults[1][ValueIt] значение false
248 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
250   Объявляет — constexpr bool bQuantizedCompare = true;
251   Объявляет — bool bSuccess = Super::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, *NetSerializerConfig, bQuantizedCompare);
252   Если (!bSuccess)
254     Завершает вызов без значения
```

<a id="sym-725459"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 260 · function

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestSerialize()
```

AST · строки 260–264

```
262 Объявляет — constexpr bool bQuantizedCompare = true;
263 Вызывает Super::TestSerialize(Values, Values, ValueCount, *NetSerializerConfig, bQuantizedCompare)
```

<a id="sym-725460"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 267 · function

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestSerializeDelta()
```

Передаёт управление Super::TestSerializeDelta с аргументами Values, ValueCount, *NetSerializerConfig. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает Super::TestSerializeDelta(Values, ValueCount, *NetSerializerConfig)
```

<a id="sym-725461"></a>

## UE::Net::Private::FTestRotatorNetSerializerBase::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestRotatorNetSerializer.cpp, строка 273 · function

```
void UE::Net::Private::FTestRotatorNetSerializerBase::TestValidate()
```

AST · строки 273–300

```
277 Операция — static_assert(sizeof(BadValues[0]) == sizeof(RotatorType), "BadValues and RotatorType type mismatch.");
278 Объявляет — bool ExpectedResults[BadValueCount] = {};
279 Объявляет — const bool bSuccess = Super::TestValidate(reinterpret_cast<const RotatorType*>(BadValues), ExpectedResults, BadValueCount, *NetSerializerConfig);
280 Если (!bSuccess)
282   Завершает вызов без значения
288 Объявляет — bool ExpectedResults[ValueCount];
289 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
291   Записывает в ExpectedResults[ValueIt] значение true
294 Объявляет — const bool bSuccess = Super::TestValidate(Values, ExpectedResults, ValueCount, *NetSerializerConfig);
295 Если (!bSuccess)
297   Завершает вызов без значения
```

<a id="sym-725462"></a>

## UE::Net::Private::PrintScriptInterfaceNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestScriptInterfaceNetSerializer.cpp, строка 12 · function

```
FTestMessage & UE::Net::Private::PrintScriptInterfaceNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 12–16

```
14 Объявляет — const FScriptInterfaceNetSerializerConfig& Config = static_cast<const FScriptInterfaceNetSerializerConfig&>(InConfig);
15 Возвращает Message << TEXT("Interface: ") << Config.PropertyClass->GetName()
```

<a id="sym-725463"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestScriptInterfaceNetSerializer.cpp, строка 23 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestScriptInterfaceNetSerializer,TestNoScriptInterface)
```

AST · строки 23–43

```
26 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
29 Объявляет — UTestObjectReferencingScriptInterface* Object = Server->CreateObject<UTestObjectReferencingScriptInterface>();
32 Вызывает Server->NetUpdate()
33 Вызывает Server->SendAndDeliverTo(Client, true)
34 Вызывает Server->PostSendUpdate()
37 Объявляет — UTestObjectReferencingScriptInterface* ClientObject = Client->GetObjectAs<UTestObjectReferencingScriptInterface>(Object->NetRefHandle);
38 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
41 Вызывает UE_NET_ASSERT_EQ(Object->InterfaceObject.GetObject(), ClientObject->InterfaceObject.GetObject())
42 Вызывает UE_NET_ASSERT_EQ(Object->InterfaceObject.GetInterface(), ClientObject->InterfaceObject.GetInterface())
```

<a id="sym-725464"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestScriptInterfaceNetSerializer.cpp, строка 45 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestScriptInterfaceNetSerializer,TestInterfaceToReplicatedObject)
```

AST · строки 45–75

```
48 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
51 Объявляет — UTestObjectReferencingScriptInterface* Object = Server->CreateObject<UTestObjectReferencingScriptInterface>();
53 Объявляет — UTestScriptInterfaceReplicatedObject* InterfaceObject = Server->CreateObject<UTestScriptInterfaceReplicatedObject>();
56 Записывает в Object->InterfaceObject значение InterfaceObject
59 Вызывает Server->NetUpdate()
60 Вызывает Server->SendAndDeliverTo(Client, true)
61 Вызывает Server->PostSendUpdate()
64 Объявляет — UTestObjectReferencingScriptInterface* ClientObject = Client->GetObjectAs<UTestObjectReferencingScriptInterface>(Object->NetRefHandle);
65 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
68 Объявляет — UTestScriptInterfaceReplicatedObject* ClientInterfaceObject = Client->GetObjectAs<UTestScriptInterfaceReplicatedObject>(InterfaceObject->NetRefHandle);
69 Вызывает UE_NET_ASSERT_NE(ClientInterfaceObject, nullptr)
72 Объявляет — const TScriptInterface<IIrisTestInterface> ComparisonInterface(ClientInterfaceObject);
73 Вызывает UE_NET_ASSERT_EQ(ClientObject->InterfaceObject.GetObject(), ComparisonInterface.GetObject())
74 Вызывает UE_NET_ASSERT_EQ(ClientObject->InterfaceObject.GetInterface(), ComparisonInterface.GetInterface())
```

<a id="sym-725465"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestScriptInterfaceNetSerializer.cpp, строка 77 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestScriptInterfaceNetSerializer,TestInterfaceToNamedObject)
```

AST · строки 77–107

```
80 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
83 Объявляет — UTestObjectReferencingScriptInterface* Object = Server->CreateObject<UTestObjectReferencingScriptInterface>();
85 Объявляет — UTestScriptInterfaceReplicatedObjectWithDefaultSubobject* ObjectWithInterfaceSubObject = Server->CreateObject<UTestScriptInterfaceReplicatedObjectWithDefaultSubobject>();
88 Записывает в Object->InterfaceObject значение ObjectWithInterfaceSubObject->DefaultSubobjectWithInterface.Get()
91 Вызывает Server->NetUpdate()
92 Вызывает Server->SendAndDeliverTo(Client, true)
93 Вызывает Server->PostSendUpdate()
96 Объявляет — UTestObjectReferencingScriptInterface* ClientObject = Client->GetObjectAs<UTestObjectReferencingScriptInterface>(Object->NetRefHandle);
97 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
100 Объявляет — UTestScriptInterfaceReplicatedObjectWithDefaultSubobject* ClientObjectWithInterfaceSubObject = Client->GetObjectAs<UTestScriptInterfaceReplicatedObjectWithDefaultSubobject>(ObjectWithInterfaceSubObject->NetRefHandle);
101 Вызывает UE_NET_ASSERT_NE(ClientObjectWithInterfaceSubObject, nullptr)
104 Объявляет — const TScriptInterface<IIrisTestInterface> ComparisonInterface(ClientObjectWithInterfaceSubObject->DefaultSubobjectWithInterface.Get());
105 Вызывает UE_NET_ASSERT_EQ(ClientObject->InterfaceObject.GetObject(), ComparisonInterface.GetObject())
106 Вызывает UE_NET_ASSERT_EQ(ClientObject->InterfaceObject.GetInterface(), ComparisonInterface.GetInterface())
```

<a id="sym-725466"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 11 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FSoftClassPath & SoftClassPath)
```

Границы Ctags · строки 11–14

```
13 Возвращает Message << SoftClassPath.ToString()
```

<a id="sym-725467"></a>

## UE::Net::Private::PrintSoftClassPathNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 21 · function

```
FTestMessage & UE::Net::Private::PrintSoftClassPathNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 21–24

```
23 Возвращает Message
```

<a id="sym-725468"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::FTestSoftClassPathNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 29 · function

```
UE::Net::Private::FTestSoftClassPathNetSerializer::FTestSoftClassPathNetSerializer()
```

AST · строки 29–29

```
29 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FSoftClassPathNetSerializer))
29 Пустое тело функции.
```

<a id="sym-725469"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 31 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725486)

<a id="sym-725470"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725485)

<a id="sym-725471"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 33 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725487)

<a id="sym-725472"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 34 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725488)

<a id="sym-725473"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 35 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestCloneDynamicState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725489)

<a id="sym-725474"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 38 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725482)

<a id="sym-725475"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 39 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725483)

<a id="sym-725476"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 41 · prototype

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::SetUpTestValues()
```

[Разбор связанной реализации](symbols-0726.md#sym-725484)

<a id="sym-725477"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 53 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftClassPathNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает TestIsEqual()
```

<a id="sym-725478"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 58 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftClassPathNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает TestValidate()
```

<a id="sym-725479"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 63 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftClassPathNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает TestQuantize()
```

<a id="sym-725480"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 68 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftClassPathNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает TestSerialize()
```

<a id="sym-725481"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 73 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftClassPathNetSerializer,TestCloneDynamicState)
```

Передаёт управление TestCloneDynamicState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает TestCloneDynamicState()
```

<a id="sym-725482"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 78 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::SetUp()
```

AST · строки 78–86

```
80 Вызывает Super::SetUp()
82 Если (TestValues.Num() == 0)
84   Вызывает SetUpTestValues()
```

<a id="sym-725483"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 88 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TearDown()
```

AST · строки 88–93

```
90 Вызывает TestValues.Reset()
92 Вызывает Super::TearDown()
```

<a id="sym-725484"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 95 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::SetUpTestValues()
```

AST · строки 95–101

```
97 Вызывает TestValues.Add(FSoftClassPath())
98 Вызывает TestValues.Add(FSoftClassPath(TEXT("/Script/NonExistingPlugin.NonExistingClass")))
99 Вызывает TestValues.Add(FSoftClassPath(TEXT("/Script/ReplicationSystemTestPlugin.MockDataStream")))
100 Вызывает check(TestValues[TestValues.Num() - 1].ResolveClass() != nullptr)
```

<a id="sym-725485"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 103 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestValidate()
```

AST · строки 103–115

```
106 Объявляет — TArray<bool> ExpectedResults;
107 Вызывает ExpectedResults.Init(true, TestValues.Num())
109 Объявляет — const bool bSuccess = Super::TestValidate(TestValues.GetData(), ExpectedResults.GetData(), TestValues.Num(), SerializerConfig);
110 Если (!bSuccess)
112   Завершает вызов без значения
```

<a id="sym-725486"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 117 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestIsEqual()
```

AST · строки 117–150

```
119 Объявляет — const int32 TestValueCount = TestValues.Num();
121 Объявляет — TArray<FSoftClassPath> CompareValues[2];
122 Объявляет — TArray<bool> ExpectedResults[2];
124 Записывает в CompareValues[0] значение TestValues
125 Вызывает ExpectedResults[0].Init(true, TestValueCount)
127 Вызывает CompareValues[1].Reserve(TestValueCount)
128 Вызывает ExpectedResults[1].Reserve(TestValueCount)
129 Перебор — for (const FSoftClassPath& Value : TestValues)
131   Объявляет — const int32 ValueIndex = static_cast<int32>(&Value - TestValues.GetData());
132   Объявляет — const int32 NextValueIndex = (ValueIndex + 1U) % TestValueCount;
133   Вызывает CompareValues[1].Add(TestValues[NextValueIndex])
134   Вызывает ExpectedResults[1].Add(TestValues[ValueIndex] == TestValues[NextValueIndex])
138 Перебор — for (SIZE_T TestRoundIt : {0, 1})
141   Перебор — for (const bool bQuantizedCompare : {true, false})
143     Объявляет — const bool bSuccess = Super::TestIsEqual(TestValues.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), TestValueCount, SerializerConfig, bQuantizedCompare);
144     Если (!bSuccess)
146       Завершает вызов без значения
```

<a id="sym-725487"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 152 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestQuantize()
```

AST · строки 152–159

```
154 Объявляет — const bool bSuccess = Super::TestQuantize(TestValues.GetData(), TestValues.Num(), SerializerConfig);
155 Если (!bSuccess)
157   Завершает вызов без значения
```

<a id="sym-725488"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 161 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestSerialize()
```

AST · строки 161–169

```
163 Объявляет — constexpr bool bQuantizedCompare = false;
164 Объявляет — const bool bSuccess = Super::TestSerialize(TestValues.GetData(), TestValues.GetData(), TestValues.Num(), SerializerConfig, bQuantizedCompare);
165 Если (!bSuccess)
167   Завершает вызов без значения
```

<a id="sym-725489"></a>

## UE::Net::Private::FTestSoftClassPathNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftClassPathNetSerializer.cpp, строка 171 · function

```
void UE::Net::Private::FTestSoftClassPathNetSerializer::TestCloneDynamicState()
```

AST · строки 171–178

```
173 Объявляет — const bool bSuccess = Super::TestCloneDynamicState(TestValues.GetData(), TestValues.Num(), SerializerConfig);
174 Если (!bSuccess)
176   Завершает вызов без значения
```

<a id="sym-725490"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 12 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FSoftObjectPtr & SoftObjectPtr)
```

Границы Ctags · строки 12–15

```
14 Возвращает Message << SoftObjectPtr.ToString()
```

<a id="sym-725491"></a>

## UE::Net::Private::PrintSoftObjectNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 22 · function

```
FTestMessage & UE::Net::Private::PrintSoftObjectNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 22–25

```
24 Возвращает Message
```

<a id="sym-725492"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::FTestSoftObjectNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 30 · function

```
UE::Net::Private::FTestSoftObjectNetSerializer::FTestSoftObjectNetSerializer()
```

AST · строки 30–30

```
30 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FSoftObjectNetSerializer))
30 Пустое тело функции.
```

<a id="sym-725493"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725510)

<a id="sym-725494"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 33 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725509)

<a id="sym-725495"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 34 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725511)

<a id="sym-725496"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 35 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725512)

<a id="sym-725497"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 36 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestCloneDynamicState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725513)

<a id="sym-725498"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 39 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725506)

<a id="sym-725499"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 40 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725507)

<a id="sym-725500"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestSoftObjectNetSerializer::SetUpTestValues()
```

[Разбор связанной реализации](symbols-0726.md#sym-725508)

<a id="sym-725501"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 55 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает TestIsEqual()
```

<a id="sym-725502"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 60 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает TestValidate()
```

<a id="sym-725503"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 65 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает TestQuantize()
```

<a id="sym-725504"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 70 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает TestSerialize()
```

<a id="sym-725505"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 75 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectNetSerializer,TestCloneDynamicState)
```

Передаёт управление TestCloneDynamicState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает TestCloneDynamicState()
```

<a id="sym-725506"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 80 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::SetUp()
```

AST · строки 80–88

```
82 Вызывает Super::SetUp()
84 Если (TestValues.Num() == 0)
86   Вызывает SetUpTestValues()
```

<a id="sym-725507"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 90 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TearDown()
```

AST · строки 90–96

```
92 Вызывает CreatedObjects.Reset()
93 Вызывает TestValues.Reset()
95 Вызывает Super::TearDown()
```

<a id="sym-725508"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 98 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::SetUpTestValues()
```

AST · строки 98–104

```
100 Вызывает TestValues.Add(FSoftObjectPtr())
101 Вызывает TestValues.Add(FSoftObjectPtr(FSoftObjectPath(TEXT("/Script/NonExistingPlugin.NonExistingClass:NonExistingInstance"))))
```

<a id="sym-725509"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 106 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestValidate()
```

AST · строки 106–118

```
109 Объявляет — TArray<bool> ExpectedResults;
110 Вызывает ExpectedResults.Init(true, TestValues.Num())
112 Объявляет — const bool bSuccess = Super::TestValidate(TestValues.GetData(), ExpectedResults.GetData(), TestValues.Num(), SerializerConfig);
113 Если (!bSuccess)
115   Завершает вызов без значения
```

<a id="sym-725510"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 120 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestIsEqual()
```

AST · строки 120–153

```
122 Объявляет — const int32 TestValueCount = TestValues.Num();
124 Объявляет — TArray<FSoftObjectPtr> CompareValues[2];
125 Объявляет — TArray<bool> ExpectedResults[2];
127 Записывает в CompareValues[0] значение TestValues
128 Вызывает ExpectedResults[0].Init(true, TestValueCount)
130 Вызывает CompareValues[1].Reserve(TestValueCount)
131 Вызывает ExpectedResults[1].Reserve(TestValueCount)
132 Перебор — for (const FSoftObjectPtr& Value : TestValues)
134   Объявляет — const int32 ValueIndex = static_cast<int32>(&Value - TestValues.GetData());
135   Объявляет — const int32 NextValueIndex = (ValueIndex + 1U) % TestValueCount;
136   Вызывает CompareValues[1].Add(TestValues[NextValueIndex])
137   Вызывает ExpectedResults[1].Add(TestValues[ValueIndex] == TestValues[NextValueIndex])
141 Перебор — for (SIZE_T TestRoundIt : {0, 1})
144   Перебор — for (const bool bQuantizedCompare : {true, false})
146     Объявляет — const bool bSuccess = Super::TestIsEqual(TestValues.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), TestValueCount, SerializerConfig, bQuantizedCompare);
147     Если (!bSuccess)
149       Завершает вызов без значения
```

<a id="sym-725511"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 155 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestQuantize()
```

AST · строки 155–162

```
157 Объявляет — const bool bSuccess = Super::TestQuantize(TestValues.GetData(), TestValues.Num(), SerializerConfig);
158 Если (!bSuccess)
160   Завершает вызов без значения
```

<a id="sym-725512"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 164 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestSerialize()
```

AST · строки 164–172

```
166 Объявляет — constexpr bool bQuantizedCompare = false;
167 Объявляет — const bool bSuccess = Super::TestSerialize(TestValues.GetData(), TestValues.GetData(), TestValues.Num(), SerializerConfig, bQuantizedCompare);
168 Если (!bSuccess)
170   Завершает вызов без значения
```

<a id="sym-725513"></a>

## UE::Net::Private::FTestSoftObjectNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectNetSerializer.cpp, строка 174 · function

```
void UE::Net::Private::FTestSoftObjectNetSerializer::TestCloneDynamicState()
```

AST · строки 174–181

```
176 Объявляет — const bool bSuccess = Super::TestCloneDynamicState(TestValues.GetData(), TestValues.Num(), SerializerConfig);
177 Если (!bSuccess)
179   Завершает вызов без значения
```

<a id="sym-725514"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 12 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FSoftObjectPath & SoftObjectPath)
```

Границы Ctags · строки 12–15

```
14 Возвращает Message << SoftObjectPath.ToString()
```

<a id="sym-725515"></a>

## UE::Net::Private::PrintSoftObjectPathNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 22 · function

```
FTestMessage & UE::Net::Private::PrintSoftObjectPathNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 22–25

```
24 Возвращает Message
```

<a id="sym-725516"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::FTestSoftObjectPathNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 30 · function

```
UE::Net::Private::FTestSoftObjectPathNetSerializer::FTestSoftObjectPathNetSerializer()
```

AST · строки 30–30

```
30 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FSoftObjectPathNetSerializer))
30 Пустое тело функции.
```

<a id="sym-725517"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725534)

<a id="sym-725518"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 33 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725533)

<a id="sym-725519"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 34 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725535)

<a id="sym-725520"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 35 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725536)

<a id="sym-725521"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 36 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestCloneDynamicState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725537)

<a id="sym-725522"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 39 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725530)

<a id="sym-725523"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 40 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725531)

<a id="sym-725524"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUpTestValues()
```

[Разбор связанной реализации](symbols-0726.md#sym-725532)

<a id="sym-725525"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 55 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectPathNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает TestIsEqual()
```

<a id="sym-725526"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 60 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectPathNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает TestValidate()
```

<a id="sym-725527"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 65 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectPathNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает TestQuantize()
```

<a id="sym-725528"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 70 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectPathNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает TestSerialize()
```

<a id="sym-725529"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 75 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestSoftObjectPathNetSerializer,TestCloneDynamicState)
```

Передаёт управление TestCloneDynamicState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает TestCloneDynamicState()
```

<a id="sym-725530"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 80 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUp()
```

AST · строки 80–88

```
82 Вызывает Super::SetUp()
84 Если (TestValues.Num() == 0)
86   Вызывает SetUpTestValues()
```

<a id="sym-725531"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 90 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TearDown()
```

AST · строки 90–96

```
92 Вызывает CreatedObjects.Reset()
93 Вызывает TestValues.Reset()
95 Вызывает Super::TearDown()
```

<a id="sym-725532"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUpTestValues

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 98 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::SetUpTestValues()
```

AST · строки 98–111

```
100 Вызывает CreatedObjects.Add(TStrongObjectPtr<UObject>(NewObject<UTestReplicatedIrisObject>()))
101 Вызывает CreatedObjects.Add(TStrongObjectPtr<UObject>(NewObject<UTestReplicatedIrisObject>()))
103 Вызывает TestValues.Add(FSoftObjectPath())
104 Вызывает TestValues.Add(FSoftObjectPath(TEXT("/Script/NonExistingPlugin.NonExistingClass:NonExistingInstance")))
106 Перебор — for (const TStrongObjectPtr<UObject>& Object : CreatedObjects)
108   Вызывает TestValues.Add(FSoftObjectPath(Object.Get()))
109   Вызывает check(TestValues[TestValues.Num() - 1].ResolveObject() != nullptr)
```

<a id="sym-725533"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 113 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestValidate()
```

AST · строки 113–125

```
116 Объявляет — TArray<bool> ExpectedResults;
117 Вызывает ExpectedResults.Init(true, TestValues.Num())
119 Объявляет — const bool bSuccess = Super::TestValidate(TestValues.GetData(), ExpectedResults.GetData(), TestValues.Num(), SerializerConfig);
120 Если (!bSuccess)
122   Завершает вызов без значения
```

<a id="sym-725534"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 127 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestIsEqual()
```

AST · строки 127–160

```
129 Объявляет — const int32 TestValueCount = TestValues.Num();
131 Объявляет — TArray<FSoftObjectPath> CompareValues[2];
132 Объявляет — TArray<bool> ExpectedResults[2];
134 Записывает в CompareValues[0] значение TestValues
135 Вызывает ExpectedResults[0].Init(true, TestValueCount)
137 Вызывает CompareValues[1].Reserve(TestValueCount)
138 Вызывает ExpectedResults[1].Reserve(TestValueCount)
139 Перебор — for (const FSoftObjectPath& Value : TestValues)
141   Объявляет — const int32 ValueIndex = static_cast<int32>(&Value - TestValues.GetData());
142   Объявляет — const int32 NextValueIndex = (ValueIndex + 1U) % TestValueCount;
143   Вызывает CompareValues[1].Add(TestValues[NextValueIndex])
144   Вызывает ExpectedResults[1].Add(TestValues[ValueIndex] == TestValues[NextValueIndex])
148 Перебор — for (SIZE_T TestRoundIt : {0, 1})
151   Перебор — for (const bool bQuantizedCompare : {true, false})
153     Объявляет — const bool bSuccess = Super::TestIsEqual(TestValues.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), TestValueCount, SerializerConfig, bQuantizedCompare);
154     Если (!bSuccess)
156       Завершает вызов без значения
```

<a id="sym-725535"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 162 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestQuantize()
```

AST · строки 162–169

```
164 Объявляет — const bool bSuccess = Super::TestQuantize(TestValues.GetData(), TestValues.Num(), SerializerConfig);
165 Если (!bSuccess)
167   Завершает вызов без значения
```

<a id="sym-725536"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 171 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestSerialize()
```

AST · строки 171–179

```
173 Объявляет — constexpr bool bQuantizedCompare = false;
174 Объявляет — const bool bSuccess = Super::TestSerialize(TestValues.GetData(), TestValues.GetData(), TestValues.Num(), SerializerConfig, bQuantizedCompare);
175 Если (!bSuccess)
177   Завершает вызов без значения
```

<a id="sym-725537"></a>

## UE::Net::Private::FTestSoftObjectPathNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestSoftObjectPathNetSerializer.cpp, строка 181 · function

```
void UE::Net::Private::FTestSoftObjectPathNetSerializer::TestCloneDynamicState()
```

AST · строки 181–188

```
183 Объявляет — const bool bSuccess = Super::TestCloneDynamicState(TestValues.GetData(), TestValues.Num(), SerializerConfig);
184 Если (!bSuccess)
186   Завершает вызов без значения
```

<a id="sym-725538"></a>

## UE::Net::Private::PrintStringNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintStringNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message
```

<a id="sym-725539"></a>

## UE::Net::Private::FTestStringNetSerializer::FTestStringNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 18 · function

```
UE::Net::Private::FTestStringNetSerializer::FTestStringNetSerializer()
```

AST · строки 18–18

```
18 Инициализирует — : Super(UE_NET_GET_SERIALIZER(FStringNetSerializer))
18 Пустое тело функции.
```

<a id="sym-725540"></a>

## UE::Net::Private::FTestStringNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725556)

<a id="sym-725541"></a>

## UE::Net::Private::FTestStringNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 21 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725557)

<a id="sym-725542"></a>

## UE::Net::Private::FTestStringNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 22 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725558)

<a id="sym-725543"></a>

## UE::Net::Private::FTestStringNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 23 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725559)

<a id="sym-725544"></a>

## UE::Net::Private::FTestStringNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 24 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestCloneDynamicState()
```

[Разбор связанной реализации](symbols-0726.md#sym-725560)

<a id="sym-725545"></a>

## UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725561)

<a id="sym-725546"></a>

## UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725562)

<a id="sym-725547"></a>

## UE::Net::Private::FTestStringNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::Private::FTestStringNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725555)

<a id="sym-725548"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 114 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает TestValidate()
```

<a id="sym-725549"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 119 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает TestQuantize()
```

<a id="sym-725550"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 124 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает TestIsEqual()
```

<a id="sym-725551"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 129 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает TestSerialize()
```

<a id="sym-725552"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 134 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestCloneDynamicState)
```

Передаёт управление TestCloneDynamicState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает TestCloneDynamicState()
```

<a id="sym-725553"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 139 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestIllFormedStringIsEqual)
```

Передаёт управление TestIllFormedStringIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает TestIllFormedStringIsEqual()
```

<a id="sym-725554"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 144 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializer,TestIllFormedStringSerialize)
```

Передаёт управление TestIllFormedStringSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает TestIllFormedStringSerialize()
```

<a id="sym-725555"></a>

## UE::Net::Private::FTestStringNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 149 · function

```
void UE::Net::Private::FTestStringNetSerializer::SetUp()
```

AST · строки 149–171

```
151 Вызывает TTestNetSerializerFixture<PrintStringNetSerializerConfig, FString>::SetUp()
153 Объявляет — static bool bAreStringsInitialized = false;
154 Если (!bAreStringsInitialized)
156   Записывает в bAreStringsInitialized значение true
158   Вызывает WellFormedTestStrings.Reserve(UTF8StringCount)
159   Перебор — for (const char* UTF8String : MakeArrayView(UTF8Strings, UTF8StringCount))
161     Вызывает WellFormedTestStrings.Add(FString(FUTF8ToTCHAR(UTF8String).Get()))
165   Вызывает IllFormedTestStrings.Reserve(3)
166   Вызывает IllFormedTestStrings.Add(FString(TEXT("Single low surrogate: '\xD800'.")))
167   Вызывает IllFormedTestStrings.Add(FString(TEXT("Single high surrogate: '\xDC00'.")))
168   Вызывает IllFormedTestStrings.Add(FString(TEXT("Invalid character: '\xFFFF'.")))
```

<a id="sym-725556"></a>

## UE::Net::Private::FTestStringNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 173 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestValidate()
```

AST · строки 173–186

```
177 Объявляет — TArray<bool> ExpectedResults;
178 Вызывает ExpectedResults.Init(true, WellFormedTestStrings.Num())
180 Объявляет — const bool bSuccess = Super::TestValidate(WellFormedTestStrings.GetData(), ExpectedResults.GetData(), WellFormedTestStrings.Num(), SerializerConfig);
181 Если (!bSuccess)
183   Завершает вызов без значения
```

<a id="sym-725557"></a>

## UE::Net::Private::FTestStringNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 188 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestQuantize()
```

AST · строки 188–195

```
190 Объявляет — const bool bSuccess = Super::TestQuantize(WellFormedTestStrings.GetData(), WellFormedTestStrings.Num(), SerializerConfig);
191 Если (!bSuccess)
193   Завершает вызов без значения
```

<a id="sym-725558"></a>

## UE::Net::Private::FTestStringNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 197 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestIsEqual()
```

AST · строки 197–227

```
199 Объявляет — TArray<FString> CompareValues[2];
200 Объявляет — TArray<bool> ExpectedResults[2];
202 Записывает в CompareValues[0] значение WellFormedTestStrings
203 Вызывает ExpectedResults[0].Init(true, WellFormedTestStrings.Num())
205 Вызывает CompareValues[1].Reserve(WellFormedTestStrings.Num())
206 Вызывает ExpectedResults[1].Reserve(WellFormedTestStrings.Num())
207 Цикл — for (int32 ValueIt = 0, ValueEndIt = WellFormedTestStrings.Num(); ValueIt != ValueEndIt; ++ValueIt)
209   Вызывает CompareValues[1].Add(WellFormedTestStrings[(ValueIt + 1) % ValueEndIt])
210   Вызывает ExpectedResults[1].Add(WellFormedTestStrings[ValueIt].Equals(WellFormedTestStrings[(ValueIt + 1) % ValueEndIt]))
214 Перебор — for (SIZE_T TestRoundIt : {0, 1})
217   Перебор — for (SIZE_T CompareIt : {0, 1})
219     Объявляет — bool bQuantizedCompare = CompareIt == 0;
220     Объявляет — const bool bSuccess = Super::TestIsEqual(WellFormedTestStrings.GetData(), CompareValues[TestRoundIt].GetData(), ExpectedResults[TestRoundIt].GetData(), WellFormedTestStrings.Num(), SerializerConfig, bQuantizedCompare);
221     Если (!bSuccess)
223       Завершает вызов без значения
```

<a id="sym-725559"></a>

## UE::Net::Private::FTestStringNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 229 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestSerialize()
```

AST · строки 229–237

```
231 Объявляет — constexpr bool bQuantizedCompare = false;
232 Объявляет — const bool bSuccess = Super::TestSerialize(WellFormedTestStrings.GetData(), WellFormedTestStrings.GetData(), WellFormedTestStrings.Num(), SerializerConfig, bQuantizedCompare);
233 Если (!bSuccess)
235   Завершает вызов без значения
```

<a id="sym-725560"></a>

## UE::Net::Private::FTestStringNetSerializer::TestCloneDynamicState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 239 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestCloneDynamicState()
```

AST · строки 239–246

```
241 Объявляет — const bool bSuccess = Super::TestCloneDynamicState(WellFormedTestStrings.GetData(), WellFormedTestStrings.Num(), SerializerConfig);
242 Если (!bSuccess)
244   Завершает вызов без значения
```

<a id="sym-725561"></a>

## UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 248 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringIsEqual()
```

AST · строки 248–262

```
251 Объявляет — TArray<bool> ExpectedResults;
252 Вызывает ExpectedResults.Init(true, IllFormedTestStrings.Num())
253 Перебор — for (SIZE_T CompareIt : {0, 1})
255   Объявляет — const bool bQuantizedCompare = CompareIt == 0;
256   Объявляет — const bool bSuccess = Super::TestIsEqual(IllFormedTestStrings.GetData(), IllFormedTestStrings.GetData(), ExpectedResults.GetData(), IllFormedTestStrings.Num(), SerializerConfig, bQuantizedCompare);
257   Если (!bSuccess)
259     Завершает вызов без значения
```

<a id="sym-725562"></a>

## UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializer.cpp, строка 264 · function

```
void UE::Net::Private::FTestStringNetSerializer::TestIllFormedStringSerialize()
```

AST · строки 264–333

```
268 Перебор — for (const FString& SourceString : IllFormedTestStrings)
270   Объявляет — alignas(16) uint8 QuantizedStateBuffer[2][128] = {};
271   Объявляет — FString TargetString;
275   Объявляет — FNetQuantizeArgs QuantizeArgs;
276   Записывает в QuantizeArgs.Version значение SerializerVersionOverride
277   Записывает в QuantizeArgs.NetSerializerConfig значение &SerializerConfig
278   Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&SourceString)
279   Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(QuantizedStateBuffer[0])
280   Вызывает Serializer.Quantize(Context, QuantizeArgs)
281   Вызывает UE_NET_ASSERT_FALSE_MSG(Context.HasError(), "Quantize failed.")
286   Вызывает Writer.InitBytes(BitStreamBuffer, sizeof(BitStreamBuffer))
287   Объявляет — FNetSerializeArgs SerializeArgs;
288   Записывает в SerializeArgs.Version значение SerializerVersionOverride
289   Записывает в SerializeArgs.NetSerializerConfig значение &SerializerConfig
290   Записывает в SerializeArgs.Source значение NetSerializerValuePointer(QuantizedStateBuffer[0])
291   Вызывает Serializer.Serialize(Context, SerializeArgs)
292   Вызывает Writer.CommitWrites()
293   Вызывает UE_NET_ASSERT_FALSE_MSG(Context.HasError(), "Serialize() reported an error.")
294   Вызывает UE_NET_ASSERT_FALSE_MSG(Writer.IsOverflown(), "FNetBitStreamWriter overflowed.")
299   Вызывает Reader.InitBits(BitStreamBuffer, Writer.GetPosBits())
300   Объявляет — FNetDeserializeArgs DeserializeArgs;
301   Записывает в DeserializeArgs.Version значение SerializerVersionOverride
302   Записывает в DeserializeArgs.NetSerializerConfig значение &SerializerConfig
303   Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(QuantizedStateBuffer[1])
304   Вызывает Serializer.Deserialize(Context, DeserializeArgs)
305   Вызывает Writer.CommitWrites()
306   Вызывает UE_NET_ASSERT_FALSE_MSG(Context.HasError(), "Deserialize() reported an error.")
307   Вызывает UE_NET_ASSERT_FALSE_MSG(Reader.IsOverflown(), "FNetBitStreamRead overflowed.")
312   Объявляет — FNetDequantizeArgs DequantizeArgs;
313   Записывает в DequantizeArgs.Version значение SerializerVersionOverride
314   Записывает в DequantizeArgs.NetSerializerConfig значение &SerializerConfig
315   Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(QuantizedStateBuffer[1])
316   Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&TargetString)
317   Вызывает Serializer.Dequantize(Context, DequantizeArgs)
324   Объявляет — FNetFreeDynamicStateArgs FreeArgs;
325   Записывает в FreeArgs.Version значение SerializerVersionOverride
326   Записывает в FreeArgs.NetSerializerConfig значение &SerializerConfig
327   Записывает в FreeArgs.Source значение NetSerializerValuePointer(QuantizedStateBuffer[0])
328   Вызывает Serializer.FreeDynamicState(Context, FreeArgs)
329   Записывает в FreeArgs.Source значение NetSerializerValuePointer(QuantizedStateBuffer[1])
330   Вызывает Serializer.FreeDynamicState(Context, FreeArgs)
```

<a id="sym-725563"></a>

## UE::Net::Private::FTestStringNetSerializerUtils::FTestStringNetSerializerUtils

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 14 · prototype

```
UE::Net::Private::FTestStringNetSerializerUtils::FTestStringNetSerializerUtils()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-725564"></a>

## UE::Net::Private::FTestStringNetSerializerUtils::TestEnc32Dec32

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 16 · prototype

```
void UE::Net::Private::FTestStringNetSerializerUtils::TestEnc32Dec32()
```

Реализация для этой записи пока не установлена.

<a id="sym-725565"></a>

## UE::Net::Private::FTestStringNetSerializerUtils::TestEnc16Dec16

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 17 · prototype

```
void UE::Net::Private::FTestStringNetSerializerUtils::TestEnc16Dec16()
```

Реализация для этой записи пока не установлена.

<a id="sym-725566"></a>

## UE::Net::Private::FTestStringNetSerializerUtils::TestEnc16Dec32

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 18 · prototype

```
void UE::Net::Private::FTestStringNetSerializerUtils::TestEnc16Dec32()
```

Реализация для этой записи пока не установлена.

<a id="sym-725567"></a>

## UE::Net::Private::FTestStringNetSerializerUtils::TestEnc32Dec16

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 19 · prototype

```
void UE::Net::Private::FTestStringNetSerializerUtils::TestEnc32Dec16()
```

Реализация для этой записи пока не установлена.

<a id="sym-725568"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 36 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializerUtils,TestEnc32Dec32)
```

AST · строки 36–52

```
39 Объявляет — uint32 EncodedBufferLen = FStringNetSerializerUtils::TStringCodec<char32_t>::GetSafeEncodedBufferLength(TestStringUTF32Len);
40 Объявляет — uint8* EncodingBuffer = static_cast<uint8*>(FMemory_Alloca(EncodedBufferLen));
41 Объявляет — uint32 OutEncodedLen = 0;
42 Вызывает FStringNetSerializerUtils::TStringCodec<char32_t>::Encode(EncodingBuffer, EncodedBufferLen, TestStringUTF32, TestStringUTF32Len, OutEncodedLen)
43 Вызывает UE_NET_ASSERT_GT_MSG(OutEncodedLen, 0U, FString::Printf(TEXT("Test encoding of UTF-32 '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
46 Объявляет — uint32 DecodedBufferLen = FStringNetSerializerUtils::TStringCodec<char32_t>::GetSafeDecodedBufferLength(OutEncodedLen);
47 Объявляет — char32_t* DecodingBuffer = static_cast<char32_t*>(FMemory_Alloca(DecodedBufferLen * sizeof(char32_t)));
48 Объявляет — uint32 OutDecodedLen = 0;
49 Вызывает FStringNetSerializerUtils::TStringCodec<char32_t>::Decode(DecodingBuffer, DecodedBufferLen, EncodingBuffer, OutEncodedLen, OutDecodedLen)
50 Вызывает UE_NET_ASSERT_EQ_MSG(OutDecodedLen, static_cast<uint32>(TestStringUTF32Len), FString::Printf(TEXT("Test UTF-32 decoding of '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
51 Вызывает UE_NET_ASSERT_EQ_MSG(FMemory::Memcmp(DecodingBuffer, TestStringUTF32, TestStringUTF32Len), 0, FString::Printf(TEXT("Test UTF-32 decoding of '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
```

<a id="sym-725569"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 54 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializerUtils,TestEnc16Dec16)
```

AST · строки 54–70

```
57 Объявляет — uint32 EncodedBufferLen = FStringNetSerializerUtils::TStringCodec<char16_t>::GetSafeEncodedBufferLength(TestStringUTF16Len);
58 Объявляет — uint8* EncodingBuffer = static_cast<uint8*>(FMemory_Alloca(EncodedBufferLen));
59 Объявляет — uint32 OutEncodedLen = 0;
60 Вызывает FStringNetSerializerUtils::TStringCodec<char16_t>::Encode(EncodingBuffer, EncodedBufferLen, TestStringUTF16, TestStringUTF16Len, OutEncodedLen)
61 Вызывает UE_NET_ASSERT_GT_MSG(OutEncodedLen, 0U, FString::Printf(TEXT("Test encoding of UTF-16 '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
64 Объявляет — uint32 DecodedBufferLen = FStringNetSerializerUtils::TStringCodec<char16_t>::GetSafeDecodedBufferLength(OutEncodedLen * sizeof(char16_t));
65 Объявляет — char16_t* DecodingBuffer = static_cast<char16_t*>(FMemory_Alloca(DecodedBufferLen));
66 Объявляет — uint32 OutDecodedLen = 0;
67 Вызывает FStringNetSerializerUtils::TStringCodec<char16_t>::Decode(DecodingBuffer, DecodedBufferLen, EncodingBuffer, OutEncodedLen, OutDecodedLen)
68 Вызывает UE_NET_ASSERT_EQ_MSG(OutDecodedLen, static_cast<uint32>(TestStringUTF16Len), FString::Printf(TEXT("Test UTF-16 decoding of '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
69 Вызывает UE_NET_ASSERT_EQ_MSG(FMemory::Memcmp(DecodingBuffer, TestStringUTF16, TestStringUTF16Len), 0, FString::Printf(TEXT("Test UTF-16 decoding of '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
```

<a id="sym-725570"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 72 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializerUtils,TestEnc16Dec32)
```

AST · строки 72–87

```
75 Объявляет — uint32 EncodedBufferLen = FStringNetSerializerUtils::TStringCodec<char16_t>::GetSafeEncodedBufferLength(TestStringUTF16Len);
76 Объявляет — uint8* EncodingBuffer = static_cast<uint8*>(FMemory_Alloca(EncodedBufferLen));
77 Объявляет — uint32 OutEncodedLen = 0;
78 Вызывает FStringNetSerializerUtils::TStringCodec<char16_t>::Encode(EncodingBuffer, EncodedBufferLen, TestStringUTF16, TestStringUTF16Len, OutEncodedLen)
81 Объявляет — uint32 DecodedBufferLen = FStringNetSerializerUtils::TStringCodec<char32_t>::GetSafeDecodedBufferLength(OutEncodedLen);
82 Объявляет — char32_t* DecodingBuffer = static_cast<char32_t*>(FMemory_Alloca(DecodedBufferLen * sizeof(char32_t)));
83 Объявляет — uint32 OutDecodedLen = 0;
84 Вызывает FStringNetSerializerUtils::TStringCodec<char32_t>::Decode(DecodingBuffer, DecodedBufferLen, EncodingBuffer, OutEncodedLen, OutDecodedLen)
85 Вызывает UE_NET_ASSERT_EQ_MSG(OutDecodedLen, static_cast<uint32>(TestStringUTF32Len), FString::Printf(TEXT("Test UTF-32 decoding of UTF-16 '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
86 Вызывает UE_NET_ASSERT_EQ_MSG(FMemory::Memcmp(DecodingBuffer, TestStringUTF32, TestStringUTF32Len), 0, FString::Printf(TEXT("Test UTF-32 decoding of UTF-16 '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
```

<a id="sym-725571"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStringNetSerializerUtils.cpp, строка 89 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStringNetSerializerUtils,TestEnc32Dec16)
```

AST · строки 89–104

```
92 Объявляет — uint32 EncodedBufferLen = FStringNetSerializerUtils::TStringCodec<char32_t>::GetSafeEncodedBufferLength(TestStringUTF32Len);
93 Объявляет — uint8* EncodingBuffer = static_cast<uint8*>(FMemory_Alloca(EncodedBufferLen));
94 Объявляет — uint32 OutEncodedLen = 0;
95 Вызывает FStringNetSerializerUtils::TStringCodec<char32_t>::Encode(EncodingBuffer, EncodedBufferLen, TestStringUTF32, TestStringUTF32Len, OutEncodedLen)
98 Объявляет — uint32 DecodedBufferLen = FStringNetSerializerUtils::TStringCodec<char16_t>::GetSafeDecodedBufferLength(OutEncodedLen);
99 Объявляет — char16_t* DecodingBuffer = static_cast<char16_t*>(FMemory_Alloca(DecodedBufferLen * sizeof(char16_t)));
100 Объявляет — uint32 OutDecodedLen = 0;
101 Вызывает FStringNetSerializerUtils::TStringCodec<char16_t>::Decode(DecodingBuffer, DecodedBufferLen, EncodingBuffer, OutEncodedLen, OutDecodedLen)
102 Вызывает UE_NET_ASSERT_EQ_MSG(OutDecodedLen, static_cast<uint32>(TestStringUTF16Len), FString::Printf(TEXT("Test UTF-16 decoding of UTF-32 '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
103 Вызывает UE_NET_ASSERT_EQ_MSG(FMemory::Memcmp(DecodingBuffer, TestStringUTF16, TestStringUTF16Len), 0, FString::Printf(TEXT("Test UTF-16 decoding of UTF-32 '%s'."), FUTF8ToTCHAR(TestStringUTF8).Get()))
```

<a id="sym-725572"></a>

## UE::Net::Private::FTestStructNetSerializer::FTestStructNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 17 · function

```
UE::Net::Private::FTestStructNetSerializer::FTestStructNetSerializer()
```

AST · строки 17–17

```
17 Инициализирует — : FNetworkAutomationTestSuiteFixture()
17 Пустое тело функции.
```

<a id="sym-725573"></a>

## UE::Net::Private::FTestStructNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::SetUp()
```

[Разбор связанной реализации](symbols-0726.md#sym-725593)

<a id="sym-725574"></a>

## UE::Net::Private::FTestStructNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 21 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TearDown()
```

[Разбор связанной реализации](symbols-0726.md#sym-725594)

<a id="sym-725575"></a>

## UE::Net::Private::FTestStructNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 23 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725595)

<a id="sym-725576"></a>

## UE::Net::Private::FTestStructNetSerializer::TestDeserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 24 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestDeserialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725596)

<a id="sym-725577"></a>

## UE::Net::Private::FTestStructNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 25 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725597)

<a id="sym-725578"></a>

## UE::Net::Private::FTestStructNetSerializer::TestDeserializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestDeserializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725598)

<a id="sym-725579"></a>

## UE::Net::Private::FTestStructNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725599)

<a id="sym-725580"></a>

## UE::Net::Private::FTestStructNetSerializer::TestDequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 28 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestDequantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725600)

<a id="sym-725581"></a>

## UE::Net::Private::FTestStructNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725601)

<a id="sym-725582"></a>

## UE::Net::Private::FTestStructNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 30 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725602)

<a id="sym-725583"></a>

## UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 47 · prototype

```
UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0726.md#sym-725604)

<a id="sym-725584"></a>

## UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 50 · prototype

```
void UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0726.md#sym-725605)

<a id="sym-725585"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 61 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает TestSerialize()
```

<a id="sym-725586"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 66 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestDeserialize)
```

Передаёт управление TestDeserialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает TestDeserialize()
```

<a id="sym-725587"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 71 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestSerializeDelta)
```

Передаёт управление TestSerializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает TestSerializeDelta()
```

<a id="sym-725588"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 76 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestDeserializeDelta)
```

Передаёт управление TestDeserializeDelta без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает TestDeserializeDelta()
```

<a id="sym-725589"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 81 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestQuantize)
```

Передаёт управление TestQuantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает TestQuantize()
```

<a id="sym-725590"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 86 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestDequantize)
```

Передаёт управление TestDequantize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает TestDequantize()
```

<a id="sym-725591"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 91 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает TestIsEqual()
```

<a id="sym-725592"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 96 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestStructNetSerializer,TestValidate)
```

Передаёт управление TestValidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает TestValidate()
```

<a id="sym-725593"></a>

## UE::Net::Private::FTestStructNetSerializer::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 103 · function

```
void UE::Net::Private::FTestStructNetSerializer::SetUp()
```

AST · строки 103–120

```
105 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(StaticStruct<FStructForStructNetSerializerTest>())
106 Объявляет — FReplicationStateDescriptor* Descriptor = const_cast<FReplicationStateDescriptor*>(StructNetSerializerConfig.StateDescriptor.GetReference());
107 Вызывает check(Descriptor->MemberCount == StructMemberCount)
109 Объявляет — const FNetSerializer& MockNetSerializer = UE_NET_GET_SERIALIZER(FMockNetSerializer);
110 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
112   Объявляет — FMockNetSerializerConfig& SerializerConfig = SerializerConfigs[It];
113   Записывает в SerializerConfig.CallCounter значение &MockNetSerializerCallCounter
114   Записывает в SerializerConfig.ReturnValues значение &MockNetSerializerReturnValues[It]
116   Объявляет — FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = const_cast<FReplicationStateMemberSerializerDescriptor&>(Descriptor->MemberSerializerDescriptors[It]);
117   Записывает в MemberSerializerDescriptor.Serializer значение &MockNetSerializer
118   Записывает в MemberSerializerDescriptor.SerializerConfig значение &SerializerConfig
```

<a id="sym-725594"></a>

## UE::Net::Private::FTestStructNetSerializer::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 122 · function

```
void UE::Net::Private::FTestStructNetSerializer::TearDown()
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-725595"></a>

## UE::Net::Private::FTestStructNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 126 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestSerialize()
```

AST · строки 126–137

```
128 Объявляет — FNetBitStreamWriter BitWriter;
129 Объявляет — FNetSerializationContext Context(&BitWriter);
130 Объявляет — FNetSerializeArgs Args = {};
131 Записывает в Args.Version значение StructNetSerializer->Version
132 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
133 Записывает в Args.Source значение NetSerializerValuePointer(&StructInstance0)
134 Вызывает StructNetSerializer->Serialize(Context, Args)
136 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.Serialize, StructMemberCount)
```

<a id="sym-725596"></a>

## UE::Net::Private::FTestStructNetSerializer::TestDeserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 139 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestDeserialize()
```

AST · строки 139–150

```
141 Объявляет — FNetBitStreamReader BitReader;
142 Объявляет — FNetSerializationContext Context(&BitReader);
143 Объявляет — FNetDeserializeArgs Args = {};
144 Записывает в Args.Version значение StructNetSerializer->Version
145 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
146 Записывает в Args.Target значение NetSerializerValuePointer(&StructInstance0)
147 Вызывает StructNetSerializer->Deserialize(Context, Args)
149 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.Deserialize, StructMemberCount)
```

<a id="sym-725597"></a>

## UE::Net::Private::FTestStructNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 152 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestSerializeDelta()
```

AST · строки 152–164

```
154 Объявляет — FNetBitStreamWriter BitWriter;
155 Объявляет — FNetSerializationContext Context(&BitWriter);
156 Объявляет — FNetSerializeDeltaArgs Args = {};
157 Записывает в Args.Version значение StructNetSerializer->Version
158 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
159 Записывает в Args.Source значение NetSerializerValuePointer(&StructInstance0)
160 Записывает в Args.Prev значение NetSerializerValuePointer(&StructInstance1)
161 Вызывает StructNetSerializer->SerializeDelta(Context, Args)
163 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.SerializeDelta, StructMemberCount)
```

<a id="sym-725598"></a>

## UE::Net::Private::FTestStructNetSerializer::TestDeserializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 166 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestDeserializeDelta()
```

AST · строки 166–178

```
168 Объявляет — FNetBitStreamReader BitReader;
169 Объявляет — FNetSerializationContext Context(&BitReader);
170 Объявляет — FNetDeserializeDeltaArgs Args = {};
171 Записывает в Args.Version значение StructNetSerializer->Version
172 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
173 Записывает в Args.Target значение NetSerializerValuePointer(&StructInstance0)
174 Записывает в Args.Prev значение NetSerializerValuePointer(&StructInstance1)
175 Вызывает StructNetSerializer->DeserializeDelta(Context, Args)
177 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.DeserializeDelta, StructMemberCount)
```

<a id="sym-725599"></a>

## UE::Net::Private::FTestStructNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 180 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestQuantize()
```

AST · строки 180–191

```
182 Объявляет — FNetSerializationContext Context;
183 Объявляет — FNetQuantizeArgs Args = {};
184 Записывает в Args.Version значение StructNetSerializer->Version
185 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
186 Записывает в Args.Target значение NetSerializerValuePointer(&StructInstance0)
187 Записывает в Args.Source значение NetSerializerValuePointer(&StructInstance1)
188 Вызывает StructNetSerializer->Quantize(Context, Args)
190 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.Quantize, StructMemberCount)
```

<a id="sym-725600"></a>

## UE::Net::Private::FTestStructNetSerializer::TestDequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 193 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestDequantize()
```

AST · строки 193–204

```
195 Объявляет — FNetSerializationContext Context;
196 Объявляет — FNetDequantizeArgs Args = {};
197 Записывает в Args.Version значение StructNetSerializer->Version
198 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
199 Записывает в Args.Target значение NetSerializerValuePointer(&StructInstance0)
200 Записывает в Args.Source значение NetSerializerValuePointer(&StructInstance1)
201 Вызывает StructNetSerializer->Dequantize(Context, Args)
203 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.Dequantize, StructMemberCount)
```

<a id="sym-725601"></a>

## UE::Net::Private::FTestStructNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 206 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestIsEqual()
```

AST · строки 206–250

```
208 Объявляет — FNetSerializationContext Context;
209 Объявляет — FNetIsEqualArgs Args = {};
210 Записывает в Args.Version значение StructNetSerializer->Version
211 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
212 Записывает в Args.Source0 значение NetSerializerValuePointer(&StructInstance0)
213 Записывает в Args.Source1 значение NetSerializerValuePointer(&StructInstance1)
214 Записывает в Args.bStateIsQuantized значение false
218 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
220   Записывает в MockNetSerializerReturnValues[It].bIsEqual значение true
222 Вызывает StructNetSerializer->IsEqual(Context, Args)
224 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.IsEqual, StructMemberCount)
229 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
231   Записывает в MockNetSerializerReturnValues[It].bIsEqual значение true
233 Записывает в MockNetSerializerReturnValues[0].bIsEqual значение false
234 Вызывает StructNetSerializer->IsEqual(Context, Args)
236 Вызывает UE_NET_ASSERT_GE(MockNetSerializerCallCounter.IsEqual, 1U)
241 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
243   Записывает в MockNetSerializerReturnValues[It].bIsEqual значение true
245 Записывает в MockNetSerializerReturnValues[1].bIsEqual значение false
246 Вызывает StructNetSerializer->IsEqual(Context, Args)
248 Вызывает UE_NET_ASSERT_GE(MockNetSerializerCallCounter.IsEqual, 2U)
```

<a id="sym-725602"></a>

## UE::Net::Private::FTestStructNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 252 · function

```
void UE::Net::Private::FTestStructNetSerializer::TestValidate()
```

AST · строки 252–294

```
254 Объявляет — FNetSerializationContext Context;
255 Объявляет — FNetValidateArgs Args = {};
256 Записывает в Args.Version значение StructNetSerializer->Version
257 Записывает в Args.NetSerializerConfig значение NetSerializerConfigParam(&StructNetSerializerConfig)
258 Записывает в Args.Source значение NetSerializerValuePointer(&StructInstance0)
262 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
264   Записывает в MockNetSerializerReturnValues[It].bValidate значение true
266 Вызывает StructNetSerializer->Validate(Context, Args)
268 Вызывает UE_NET_ASSERT_EQ(MockNetSerializerCallCounter.Validate, StructMemberCount)
273 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
275   Записывает в MockNetSerializerReturnValues[It].bValidate значение true
277 Записывает в MockNetSerializerReturnValues[0].bValidate значение false
278 Вызывает StructNetSerializer->Validate(Context, Args)
280 Вызывает UE_NET_ASSERT_GE(MockNetSerializerCallCounter.Validate, 1U)
285 Цикл — for (uint32 It = 0, EndIt = StructMemberCount; It != EndIt; ++It)
287   Записывает в MockNetSerializerReturnValues[It].bValidate значение true
289 Записывает в MockNetSerializerReturnValues[1].bValidate значение false
290 Вызывает StructNetSerializer->Validate(Context, Args)
292 Вызывает UE_NET_ASSERT_GE(MockNetSerializerCallCounter.Validate, 2U)
```

<a id="sym-725603"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 297 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NAME_StructMemberForStructNetSerializerTest,FMockNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-725604"></a>

## UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 299 · function

```
UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами NAME_StructMemberForStructNetSerializerTest. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 299–302

```
301 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(NAME_StructMemberForStructNetSerializerTest)
```

<a id="sym-725605"></a>

## UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestStructNetSerializer.cpp, строка 304 · function

```
void UE::Net::Private::FTestStructNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами NAME_StructMemberForStructNetSerializerTest. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 304–307

```
306 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NAME_StructMemberForStructNetSerializerTest)
```

<a id="sym-725606"></a>

## UE::Net::Private::PrintUintNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintUintNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–14

```
12 Объявляет — const FUintNetSerializerConfig& Config = static_cast<const FUintNetSerializerConfig&>(InConfig);
13 Возвращает Message << "BitCount: " << Config.BitCount
```

<a id="sym-725607"></a>

## UE::Net::Private::FTestUintNetSerializer::FTestUintNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 22 · function

```
UE::Net::Private::FTestUintNetSerializer::FTestUintNetSerializer(const FNetSerializer & Serializer)
```

AST · строки 22–22

```
22 Инициализирует — : Super(Serializer)
22 Пустое тело функции.
```

<a id="sym-725608"></a>

## UE::Net::Private::FTestUintNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 24 · prototype

```
void UE::Net::Private::FTestUintNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725617)

<a id="sym-725609"></a>

## UE::Net::Private::FTestUintNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 25 · prototype

```
void UE::Net::Private::FTestUintNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725618)

<a id="sym-725610"></a>

## UE::Net::Private::FTestUintNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::Private::FTestUintNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725619)

<a id="sym-725611"></a>

## UE::Net::Private::FTestUintNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestUintNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725621)

<a id="sym-725612"></a>

## UE::Net::Private::FTestUintNetSerializer::TestDefaultConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 28 · prototype

```
void UE::Net::Private::FTestUintNetSerializer::TestDefaultConfig()
```

[Разбор связанной реализации](symbols-0726.md#sym-725622)

<a id="sym-725613"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 72 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST(FTestUint64NetSerializer,FUint64NetSerializer,uint64)
```

[Одноимённые определения макроса](macros.md#macro-1968)

<a id="sym-725614"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 73 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST(FTestUint32NetSerializer,FUint32NetSerializer,uint32)
```

[Одноимённые определения макроса](macros.md#macro-1968)

<a id="sym-725615"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 74 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST(FTestUint16NetSerializer,FUint16NetSerializer,uint16)
```

[Одноимённые определения макроса](macros.md#macro-1968)

<a id="sym-725616"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 75 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINT_NETSERIALIZER_TEST(FTestUint8NetSerializer,FUint8NetSerializer,uint8)
```

[Одноимённые определения макроса](macros.md#macro-1968)

<a id="sym-725617"></a>

## UE::Net::Private::FTestUintNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 87 · function

```
void UE::Net::Private::FTestUintNetSerializer::TestIsEqual()
```

AST · строки 87–122

```
89 Объявляет — const uint8 MinBitCount = 1;
90 Объявляет — const uint8 MaxBitCount = sizeof(SourceType)*8;
92 Объявляет — SourceType CompareValues[2][sizeof(Values)/sizeof(Values[0])];
93 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
94 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
96   Записывает в CompareValues[0][ValueIt] значение Values[ValueIt]
97   Записывает в ExpectedResults[0][ValueIt] значение true
99 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
101   Записывает в CompareValues[1][ValueIt] значение ~Values[ValueIt]
102   Записывает в ExpectedResults[1][ValueIt] значение false
107 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
109   Цикл — for (uint8 BitCount = MinBitCount; BitCount <= MaxBitCount; ++BitCount)
111     Объявляет — FUintNetSerializerConfig Config;
112     Записывает в Config.BitCount значение BitCount
114     Объявляет — constexpr bool bQuantizedCompare = false;
115     Объявляет — const bool bSuccess = Super::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, Config, bQuantizedCompare);
116     Если (!bSuccess)
118       Завершает вызов без значения
```

<a id="sym-725618"></a>

## UE::Net::Private::FTestUintNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 125 · function

```
void UE::Net::Private::FTestUintNetSerializer::TestValidate()
```

AST · строки 125–147

```
127 Объявляет — const uint8 MinBitCount = 1;
128 Объявляет — const uint8 MaxBitCount = sizeof(SourceType)*8;
130 Объявляет — bool ExpectedResults[sizeof(Values)/sizeof(Values[0])];
131 Цикл — for (uint8 BitCount = MinBitCount; BitCount <= MaxBitCount; ++BitCount)
133   Объявляет — const SourceType MaxValue = std::numeric_limits<SourceType>::max() >> (MaxBitCount - BitCount);
134   Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
136     Объявляет — const SourceType Value = Values[ValueIt];
137     Записывает в ExpectedResults[ValueIt] значение FMath::Min(Value, MaxValue) == Value
140   Объявляет — FUintNetSerializerConfig Config(BitCount);
141   Объявляет — const bool bSuccess = Super::TestValidate(Values, ExpectedResults, ValueCount, Config);
142   Если (!bSuccess)
144     Завершает вызов без значения
```

<a id="sym-725619"></a>

## UE::Net::Private::FTestUintNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 150 · function

```
void UE::Net::Private::FTestUintNetSerializer::TestSerialize()
```

AST · строки 150–183

```
152 Объявляет — const uint8 MinBitCount = 1;
153 Объявляет — const uint8 MaxBitCount = sizeof(SourceType)*8;
159 Объявляет — SourceType ExpectedValues[sizeof(Values) / sizeof(Values[0])];
160 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
162   Записывает в ExpectedValues[ValueIt] значение Values[ValueIt]
165 Объявляет — const auto& EqualityFunc = [](NetSerializerValuePointer Value0, NetSerializerValuePointer Value1) -> bool { return *reinterpret_cast<SourceType*>(Value0) == *reinterpret_cast<SourceType*>(Value1); };
167 Цикл — for (uint8 BitCount = MinBitCount; BitCount <= MaxBitCount; ++BitCount)
169   Объявляет — FUintNetSerializerConfig Config(BitCount);
171   Объявляет — constexpr bool bQuantizedCompare = false;
172   Объявляет — TOptional<TFunctionRef<bool(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)>> CompareFunc;
173   Если (BitCount == MaxBitCount)
175     Записывает в CompareFunc значение EqualityFunc
177   Объявляет — const bool bSuccess = Super::TestSerialize(Values, ExpectedValues, ValueCount, Config, bQuantizedCompare, CompareFunc);
178   Если (!bSuccess)
180     Завершает вызов без значения
```

<a id="sym-725620"></a>

## UE::Net::Private::FTestUintNetSerializer::TestSerialize::__anon862bb7510102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 165 · function

```
bool UE::Net::Private::FTestUintNetSerializer::TestSerialize::__anon862bb7510102(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает *reinterpret_cast<SourceType*>(Value0) == *reinterpret_cast<SourceType*>(Value1)
```

<a id="sym-725621"></a>

## UE::Net::Private::FTestUintNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 186 · function

```
void UE::Net::Private::FTestUintNetSerializer::TestSerializeDelta()
```

AST · строки 186–196

```
188 Объявляет — constexpr uint8 MinBitCount = 1;
189 Объявляет — constexpr uint8 MaxBitCount = sizeof(SourceType)*8;
191 Цикл — for (uint8 BitCount = MinBitCount; BitCount <= MaxBitCount; ++BitCount)
193   Объявляет — FUintNetSerializerConfig Config(BitCount);
194   Вызывает Super::TestSerializeDelta(Values, ValueCount, Config)
```

<a id="sym-725622"></a>

## UE::Net::Private::FTestUintNetSerializer::TestDefaultConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintNetSerializer.cpp, строка 199 · function

```
void UE::Net::Private::FTestUintNetSerializer::TestDefaultConfig()
```

AST · строки 199–205

```
201 Объявляет — const FUintNetSerializerConfig* DefaultConfig = static_cast<const FUintNetSerializerConfig*>(FTestNetSerializerFixture::Serializer.DefaultConfig);
202 Вызывает UE_NET_ASSERT_NE(DefaultConfig, nullptr)
204 Вызывает UE_NET_ASSERT_EQ(DefaultConfig->BitCount, static_cast<uint8>(sizeof(SourceType)*8u))
```

<a id="sym-725623"></a>

## UE::Net::Private::PrintUintRangeNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 11 · function

```
FTestMessage & UE::Net::Private::PrintUintRangeNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 11–15

```
13 Объявляет — const SerializerConfig& Config = static_cast<const SerializerConfig&>(InConfig);
14 Возвращает Message << "SmallestValue: " << Config.LowerBound << " LargestValue: " << Config.UpperBound << " BitCount: " << Config.BitCount
```

<a id="sym-725624"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::FTestUintRangeNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 25 · function

```
UE::Net::Private::FTestUintRangeNetSerializer::FTestUintRangeNetSerializer(const FNetSerializer & Serializer)
```

AST · строки 25–25

```
25 Инициализирует — : Super(Serializer)
25 Вызывает SetupConfigs()
```

<a id="sym-725625"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725636)

<a id="sym-725626"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 28 · prototype

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestValidate()
```

[Разбор связанной реализации](symbols-0726.md#sym-725637)

<a id="sym-725627"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestQuantize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725638)

<a id="sym-725628"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 30 · prototype

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725639)

<a id="sym-725629"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 31 · prototype

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestSerializeDelta()
```

[Разбор связанной реализации](symbols-0726.md#sym-725641)

<a id="sym-725630"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::SetupConfigs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 34 · prototype

```
void UE::Net::Private::FTestUintRangeNetSerializer::SetupConfigs()
```

[Разбор связанной реализации](symbols-0726.md#sym-725635)

<a id="sym-725631"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 88 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST(FTestUint8RangeNetSerializer,FUint8RangeNetSerializer,FUint8RangeNetSerializerConfig,uint8)
```

[Одноимённые определения макроса](macros.md#macro-1967)

Комментарий исходника

```
UintRangeNetSerializer tests
```

<a id="sym-725632"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 89 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST(FTestUint16RangeNetSerializer,FUint16RangeNetSerializer,FUint16RangeNetSerializerConfig,uint16)
```

[Одноимённые определения макроса](macros.md#macro-1967)

<a id="sym-725633"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 90 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST(FTestUint32RangeNetSerializer,FUint32RangeNetSerializer,FUint32RangeNetSerializerConfig,uint32)
```

[Одноимённые определения макроса](macros.md#macro-1967)

<a id="sym-725634"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 91 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_UINTRANGE_NETSERIALIZER_TEST(FTestUint64RangeNetSerializer,FUint64RangeNetSerializer,FUint64RangeNetSerializerConfig,uint64)
```

[Одноимённые определения макроса](macros.md#macro-1967)

<a id="sym-725635"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::SetupConfigs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 103 · function

```
void UE::Net::Private::FTestUintRangeNetSerializer::SetupConfigs()
```

AST · строки 103–136

```
107 Операция — static_assert(FullRangeConfigIndex == 0, "Incorrect NetSerializerConfig setup");
108 Объявляет — SerializerConfig& Config = Configs[0];
109 Записывает в Config.LowerBound значение std::numeric_limits<SourceType>::min()
110 Записывает в Config.UpperBound значение std::numeric_limits<SourceType>::max()
111 Записывает в Config.BitCount значение static_cast<uint8>(GetBitsNeededForRange(Config.LowerBound, Config.UpperBound))
116 Объявляет — SerializerConfig& Config = Configs[1];
117 Записывает в Config.LowerBound значение 47
118 Записывает в Config.UpperBound значение 47
119 Записывает в Config.BitCount значение static_cast<uint8>(GetBitsNeededForRange(Config.LowerBound, Config.UpperBound))
124 Объявляет — SerializerConfig& Config = Configs[2];
125 Записывает в Config.LowerBound значение std::numeric_limits<SourceType>::min()/2
126 Записывает в Config.UpperBound значение std::numeric_limits<SourceType>::max()/4
127 Записывает в Config.BitCount значение static_cast<uint8>(GetBitsNeededForRange(Config.LowerBound, Config.UpperBound))
131 Объявляет — SerializerConfig& Config = Configs[3];
132 Записывает в Config.LowerBound значение std::numeric_limits<SourceType>::max()/4
133 Записывает в Config.UpperBound значение std::numeric_limits<SourceType>::max()/2
134 Записывает в Config.BitCount значение static_cast<uint8>(GetBitsNeededForRange(Config.LowerBound, Config.UpperBound))
```

<a id="sym-725636"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 139 · function

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestIsEqual()
```

AST · строки 139–170

```
141 Объявляет — SourceType CompareValues[2][sizeof(Values)/sizeof(Values[0])];
142 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
143 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
145   Записывает в CompareValues[0][ValueIt] значение Values[ValueIt]
146   Записывает в ExpectedResults[0][ValueIt] значение true
150 Цикл — for (SIZE_T ConfigIt = 0; ConfigIt != ConfigCount; ++ConfigIt)
152   Объявляет — const SerializerConfig& Config = Configs[ConfigIt];
154   Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
156     Записывает в CompareValues[1][ValueIt] значение Config.UpperBound
157     Записывает в ExpectedResults[1][ValueIt] значение (FMath::Clamp(CompareValues[1][ValueIt], Config.LowerBound, Config.UpperBound) == (FMath::Clamp(Values[ValueIt], Config.LowerBound, Config.UpperBound)))
160   Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
162     Объявляет — constexpr bool bQuantizedCompare = false;
163     Объявляет — const bool bSuccess = Super::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, Config, bQuantizedCompare);
164     Если (!bSuccess)
166       Завершает вызов без значения
```

<a id="sym-725637"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestValidate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 173 · function

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestValidate()
```

AST · строки 173–195

```
175 Объявляет — bool ExpectedResults[sizeof(Values)/sizeof(Values[0])];
176 Цикл — for (SIZE_T ConfigIt = 0; ConfigIt != ConfigCount; ++ConfigIt)
178   Объявляет — const SerializerConfig& Config = Configs[ConfigIt];
179   Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
181     Объявляет — const SourceType Value = Values[ValueIt];
182     Записывает в ExpectedResults[ValueIt] значение (FMath::Clamp(Value, Config.LowerBound, Config.UpperBound) == Value)
183     Если (ConfigIt == FullRangeConfigIndex)
185       Вызывает UE_NET_ASSERT_TRUE_MSG(ExpectedResults[ValueIt], "Clamping of value with full bit precision resulted in value being clamped. This is unexpected. Make sure no undefined behavior is used in code.")
189   Объявляет — const bool bSuccess = Super::TestValidate(Values, ExpectedResults, ValueCount, Config);
190   Если (!bSuccess)
192     Завершает вызов без значения
```

<a id="sym-725638"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestQuantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 198 · function

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestQuantize()
```

AST · строки 198–210

```
200 Цикл — for (SIZE_T ConfigIt = 0; ConfigIt != ConfigCount; ++ConfigIt)
202   Объявляет — const SerializerConfig& Config = Configs[ConfigIt];
204   Объявляет — const bool bSuccess = Super::TestQuantize(Values, ValueCount, Config);
205   Если (!bSuccess)
207     Завершает вызов без значения
```

<a id="sym-725639"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 213 · function

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestSerialize()
```

AST · строки 213–240

```
215 Объявляет — SourceType ExpectedValues[sizeof(Values) / sizeof(Values[0])];
216 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
218   Записывает в ExpectedValues[ValueIt] значение Values[ValueIt]
221 Объявляет — const auto& EqualityFunc = [](NetSerializerValuePointer Value0, NetSerializerValuePointer Value1) -> bool { return *reinterpret_cast<SourceType*>(Value0) == *reinterpret_cast<SourceType*>(Value1); };
223 Цикл — for (SIZE_T ConfigIt = 0; ConfigIt != ConfigCount; ++ConfigIt)
225   Объявляет — const SerializerConfig& Config = Configs[ConfigIt];
227   Объявляет — constexpr bool bQuantizedCompare = false;
228   Объявляет — TOptional<TFunctionRef<bool(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)>> CompareFunc;
229   Если (ConfigIt == FullRangeConfigIndex)
231     Записывает в CompareFunc значение EqualityFunc
234   Объявляет — const bool bSuccess = Super::TestSerialize(Values, ExpectedValues, ValueCount, Config, bQuantizedCompare, CompareFunc);
235   Если (!bSuccess)
237     Завершает вызов без значения
```

<a id="sym-725640"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestSerialize::__anon7dd731fe0102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 221 · function

```
bool UE::Net::Private::FTestUintRangeNetSerializer::TestSerialize::__anon7dd731fe0102(NetSerializerValuePointer Value0, NetSerializerValuePointer Value1)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — []
221 Возвращает *reinterpret_cast<SourceType*>(Value0) == *reinterpret_cast<SourceType*>(Value1)
```

<a id="sym-725641"></a>

## UE::Net::Private::FTestUintRangeNetSerializer::TestSerializeDelta

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestUintRangeNetSerializer.cpp, строка 243 · function

```
void UE::Net::Private::FTestUintRangeNetSerializer::TestSerializeDelta()
```

AST · строки 243–255

```
245 Цикл — for (SIZE_T ConfigIt = 0; ConfigIt != ConfigCount; ++ConfigIt)
247   Объявляет — const SerializerConfig& Config = Configs[ConfigIt];
249   Объявляет — const bool bSuccess = Super::TestSerializeDelta(Values, ValueCount, Config);
250   Если (!bSuccess)
252     Завершает вызов без значения
```

<a id="sym-725642"></a>

## UE::Net::Private::PrintVectorNetSerializerConfig

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 10 · function

```
FTestMessage & UE::Net::Private::PrintVectorNetSerializerConfig(FTestMessage & Message,const FNetSerializerConfig & InConfig)
```

Границы Ctags · строки 10–13

```
12 Возвращает Message
```

<a id="sym-725643"></a>

## UE::Net::Private::FTestVectorNetSerializer::FTestVectorNetSerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 18 · function

```
UE::Net::Private::FTestVectorNetSerializer::FTestVectorNetSerializer()
```

AST · строки 18–18

```
18 Инициализирует — : TTestNetSerializerFixture<PrintVectorNetSerializerConfig, FVector>(UE_NET_GET_SERIALIZER(FVectorNetSerializer))
18 Пустое тело функции.
```

<a id="sym-725644"></a>

## UE::Net::Private::FTestVectorNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::Private::FTestVectorNetSerializer::TestIsEqual()
```

[Разбор связанной реализации](symbols-0726.md#sym-725648)

<a id="sym-725645"></a>

## UE::Net::Private::FTestVectorNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 21 · prototype

```
void UE::Net::Private::FTestVectorNetSerializer::TestSerialize()
```

[Разбор связанной реализации](symbols-0726.md#sym-725649)

<a id="sym-725646"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 66 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetSerializer,TestIsEqual)
```

Передаёт управление TestIsEqual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает TestIsEqual()
```

<a id="sym-725647"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 71 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestVectorNetSerializer,TestSerialize)
```

Передаёт управление TestSerialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает TestSerialize()
```

<a id="sym-725648"></a>

## UE::Net::Private::FTestVectorNetSerializer::TestIsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 76 · function

```
void UE::Net::Private::FTestVectorNetSerializer::TestIsEqual()
```

AST · строки 76–104

```
78 Объявляет — FVector CompareValues[2][sizeof(Values)/sizeof(Values[0])];
79 Объявляет — bool ExpectedResults[2][sizeof(Values)/sizeof(Values[0])];
81 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
84   Вызывает FPlatformMemory::Memcpy(&CompareValues[0][ValueIt], &Values[ValueIt], sizeof(FVector))
85   Записывает в ExpectedResults[0][ValueIt] значение true
87 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
90   Вызывает FPlatformMemory::Memcpy(&CompareValues[1][ValueIt], &Values[(ValueIt + 1) % ValueCount], sizeof(FVector))
91   Записывает в ExpectedResults[1][ValueIt] значение false
94 Объявляет — const FVectorNetSerializerConfig Config;
95 Цикл — for (SIZE_T TestRoundIt = 0, TestRoundEndIt = 2; TestRoundIt != TestRoundEndIt; ++TestRoundIt)
97   Объявляет — constexpr bool bQuantizedCompare = false;
98   Объявляет — bool bSuccess = TTestNetSerializerFixture<PrintVectorNetSerializerConfig, FVector>::TestIsEqual(Values, CompareValues[TestRoundIt], ExpectedResults[TestRoundIt], ValueCount, Config, bQuantizedCompare);
99   Если (!bSuccess)
101     Завершает вызов без значения
```

<a id="sym-725649"></a>

## UE::Net::Private::FTestVectorNetSerializer::TestSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Serialization/TestVectorNetSerializer.cpp, строка 106 · function

```
void UE::Net::Private::FTestVectorNetSerializer::TestSerialize()
```

AST · строки 106–111

```
108 Объявляет — const FVectorNetSerializerConfig Config;
109 Объявляет — constexpr bool bQuantizedCompare = false;
110 Вызывает TTestNetSerializerFixture<PrintVectorNetSerializerConfig, FVector>::TestSerialize(Values, Values, ValueCount, Config, bQuantizedCompare)
```

<a id="sym-725650"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 11 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestCanUseTestMacro)
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-725651"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 21 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetworkAutomationTestMacrosFixture,TestCanUseTestFixtureMacro)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-725652"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 25 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetworkAutomationTestMacrosFixture,TestCanAccessProtectedMembersInFixture)
```

Выполняет присваивание bTestCanAccessProtectedMembers из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bTestCanAccessProtectedMembers значение true
```

<a id="sym-725653"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 31 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertEQ)
```

AST · строки 31–38

```
33 Вызывает UE_NET_ASSERT_EQ(true, true)
34 Вызывает UE_NET_ASSERT_EQ(false, false)
35 Вызывает UE_NET_ASSERT_EQ(-0.0f, +0.0f)
36 Вызывает UE_NET_ASSERT_EQ(751216, 751216)
37 Вызывает UE_NET_ASSERT_EQ(UINT_MAX, UINT_MAX)
```

<a id="sym-725654"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 40 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertNE)
```

AST · строки 40–44

```
42 Вызывает UE_NET_ASSERT_NE(true, false)
43 Вызывает UE_NET_ASSERT_NE(false, true)
```

<a id="sym-725655"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 46 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertLT)
```

AST · строки 46–51

```
48 Вызывает UE_NET_ASSERT_LT(-1, 2)
49 Вызывает UE_NET_ASSERT_LT(0x80000000U, ~0U)
50 Вызывает UE_NET_ASSERT_LT(-1.0f, 2.0f)
```

<a id="sym-725656"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 53 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertLE)
```

AST · строки 53–62

```
55 Вызывает UE_NET_ASSERT_LE(-1, 2)
56 Вызывает UE_NET_ASSERT_LE(0x80000000U, ~0U)
57 Вызывает UE_NET_ASSERT_LE(-1.0f, 2.0f)
59 Вызывает UE_NET_ASSERT_LE(2, 2)
60 Вызывает UE_NET_ASSERT_LE(~0U, ~0U)
61 Вызывает UE_NET_ASSERT_LE(2.0f, 2.0f)
```

<a id="sym-725657"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 64 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertGT)
```

AST · строки 64–69

```
66 Вызывает UE_NET_ASSERT_GT(2, -1)
67 Вызывает UE_NET_ASSERT_GT(~0U, 0x80000000U)
68 Вызывает UE_NET_ASSERT_GT(2.0f, -1.0f)
```

<a id="sym-725658"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 71 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertGE)
```

AST · строки 71–80

```
73 Вызывает UE_NET_ASSERT_GE(2, -1)
74 Вызывает UE_NET_ASSERT_GE(~0U, 0x80000000U)
75 Вызывает UE_NET_ASSERT_GE(2.0f, -1.0f)
77 Вызывает UE_NET_ASSERT_GE(2, 2)
78 Вызывает UE_NET_ASSERT_GE(~0U, ~0U)
79 Вызывает UE_NET_ASSERT_GE(2.0f, 2.0f)
```

<a id="sym-725659"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 82 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertTrue)
```

Передаёт управление UE_NET_ASSERT_TRUE с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает UE_NET_ASSERT_TRUE(true)
```

<a id="sym-725660"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 87 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestAssertFalse)
```

Передаёт управление UE_NET_ASSERT_FALSE с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает UE_NET_ASSERT_FALSE(false)
```

<a id="sym-725661"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 94 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectEQ)
```

AST · строки 94–106

```
96 Вызывает UE_NET_EXPECT_EQ(true, true)
97 Вызывает UE_NET_EXPECT_EQ(false, false)
98 Вызывает UE_NET_EXPECT_EQ(-0.0f, +0.0f)
99 Вызывает UE_NET_EXPECT_EQ(751216, 751216)
100 Вызывает UE_NET_EXPECT_EQ(UINT_MAX, UINT_MAX)
102 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
103   Вызывает SetSuppressWarningsFromSummary(true)
104   Вызывает UE_NET_EXPECT_EQ_MSG(UINT_MAX, ~UINT_MAX, ExpectedExpectFailureMessage)
```

<a id="sym-725662"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 108 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectNE)
```

AST · строки 108–117

```
110 Вызывает UE_NET_EXPECT_NE(true, false)
111 Вызывает UE_NET_EXPECT_NE(false, true)
113 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
114   Вызывает SetSuppressWarningsFromSummary(true)
115   Вызывает UE_NET_EXPECT_NE_MSG(false, false, ExpectedExpectFailureMessage)
```

<a id="sym-725663"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 119 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectLT)
```

AST · строки 119–129

```
121 Вызывает UE_NET_EXPECT_LT(-1, 2)
122 Вызывает UE_NET_EXPECT_LT(0x80000000U, ~0U)
123 Вызывает UE_NET_EXPECT_LT(-1.0f, 2.0f)
125 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
126   Вызывает SetSuppressWarningsFromSummary(true)
127   Вызывает UE_NET_EXPECT_LT_MSG(-1.0f, -2.0f, ExpectedExpectFailureMessage)
```

<a id="sym-725664"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 131 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectLE)
```

AST · строки 131–145

```
133 Вызывает UE_NET_EXPECT_LE(-1, 2)
134 Вызывает UE_NET_EXPECT_LE(0x80000000U, ~0U)
135 Вызывает UE_NET_EXPECT_LE(-1.0f, 2.0f)
137 Вызывает UE_NET_EXPECT_LE(2, 2)
138 Вызывает UE_NET_EXPECT_LE(~0U, ~0U)
139 Вызывает UE_NET_EXPECT_LE(2.0f, 2.0f)
141 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
142   Вызывает SetSuppressWarningsFromSummary(true)
143   Вызывает UE_NET_EXPECT_LE_MSG(2.0f, 1.0f, ExpectedExpectFailureMessage)
```

<a id="sym-725665"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 147 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectGT)
```

AST · строки 147–157

```
149 Вызывает UE_NET_EXPECT_GT(2, -1)
150 Вызывает UE_NET_EXPECT_GT(~0U, 0x80000000U)
151 Вызывает UE_NET_EXPECT_GT(2.0f, -1.0f)
153 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
154   Вызывает SetSuppressWarningsFromSummary(true)
155   Вызывает UE_NET_EXPECT_GT_MSG(2.0f, 3.0f, ExpectedExpectFailureMessage)
```

<a id="sym-725666"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 159 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectGE)
```

AST · строки 159–173

```
161 Вызывает UE_NET_EXPECT_GE(2, -1)
162 Вызывает UE_NET_EXPECT_GE(~0U, 0x80000000U)
163 Вызывает UE_NET_EXPECT_GE(2.0f, -1.0f)
165 Вызывает UE_NET_EXPECT_GE(2, 2)
166 Вызывает UE_NET_EXPECT_GE(~0U, ~0U)
167 Вызывает UE_NET_EXPECT_GE(2.0f, 2.0f)
169 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
170   Вызывает SetSuppressWarningsFromSummary(true)
171   Вызывает UE_NET_EXPECT_GE_MSG(2.0f, 3.0f, ExpectedExpectFailureMessage)
```

<a id="sym-725667"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 175 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectTrue)
```

AST · строки 175–183

```
177 Вызывает UE_NET_EXPECT_TRUE(true)
179 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
180   Вызывает SetSuppressWarningsFromSummary(true)
181   Вызывает UE_NET_EXPECT_TRUE_MSG(false, ExpectedExpectFailureMessage)
```

<a id="sym-725668"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 185 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestExpectFalse)
```

AST · строки 185–193

```
187 Вызывает UE_NET_EXPECT_FALSE(false)
189 Ветка препроцессора — #if !UE_NET_WITH_LOW_LEVEL_TESTS
190   Вызывает SetSuppressWarningsFromSummary(true)
191   Вызывает UE_NET_EXPECT_FALSE_MSG(true, ExpectedExpectFailureMessage)
```

<a id="sym-725669"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 195 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestLog)
```

AST · строки 195–199

```
197 Вызывает UE_NET_LOG("Testing log functionality without streaming operator.")
198 Операция — UE_NET_LOG("Testing log functionality") << " with streaming operator."
```

<a id="sym-725670"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 201 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestLogPrimitiveTypes)
```

AST · строки 201–232

```
203 Операция — UE_NET_LOG("float ") << MAX_flt
204 Операция — UE_NET_LOG("double ") << MAX_dbl
206 Операция — UE_NET_LOG("bool ") << true
208 Операция — UE_NET_LOG("int8 ") << (int8(1) << 6)
209 Операция — UE_NET_LOG("int16 ") << (int16(1) << 14)
210 Операция — UE_NET_LOG("int32 ") << (int32(1) << 30)
211 Операция — UE_NET_LOG("int64 ") << (int64(1) << 62)
213 Операция — UE_NET_LOG("uint8 ") << (uint8(1) << 7)
214 Операция — UE_NET_LOG("uint16 ") << (uint16(1) << 15)
215 Операция — UE_NET_LOG("uint32 ") << (uint32(1) << 31)
216 Операция — UE_NET_LOG("uint64 ") << (uint64(1) << 63)
218 Операция — UE_NET_LOG("char ") << char('P')
219 Операция — UE_NET_LOG("TCHAR ") << TEXT('\x24C5')
221 Операция — UE_NET_LOG("const char* ") << "a char string"
222 Операция — UE_NET_LOG("const TCHAR* ") << TEXT("a TCHAR string that will last \x221E")
224 Операция — UE_NET_LOG("size_t ") << size_t(1)
226 Операция — UE_NET_LOG("uintptr_t ") << uintptr_t(4919)
228 Операция — UE_NET_LOG("ptrdiff_t ") << ptrdiff_t(-1)
230 Операция — UE_NET_LOG("void* ") << this
231 Операция — UE_NET_LOG("nullptr_t ") << nullptr
```

<a id="sym-725671"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/TestNetworkAutomationTestFramework.cpp, строка 234 · function

```
UE::Net::Private::UE_NET_TEST(NetworkAutomationTest,TestPushModelEnabled)
```

AST · строки 234–243

```
236 Ветка препроцессора — #if !WITH_PUSH_MODEL
237   Вызывает UE_NET_FAIL("Push model support not compiled in.")
240 Объявляет — IConsoleVariable* PushModelCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Net.IsPushModelEnabled"));
241 Вызывает UE_NET_ASSERT_NE(PushModelCVar, nullptr)
242 Вызывает UE_NET_ASSERT_TRUE(PushModelCVar->GetBool())
```

<a id="sym-725672"></a>

## FUserSuppliedArchivePlatformFile::FUserSuppliedArchivePlatformFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 28 · function

```
FUserSuppliedArchivePlatformFile::FUserSuppliedArchivePlatformFile()
```

AST · строки 28–28

```
28 Инициализирует — : LowerLevel(nullptr)
28 Пустое тело функции.
```

<a id="sym-725673"></a>

## FUserSuppliedArchivePlatformFile::FUserSuppliedArchivePlatformFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 30 · prototype

```
FUserSuppliedArchivePlatformFile::FUserSuppliedArchivePlatformFile(FUserSuppliedArchivePlatformFile &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-725674"></a>

## FUserSuppliedArchivePlatformFile::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 31 · prototype

```
FUserSuppliedArchivePlatformFile & FUserSuppliedArchivePlatformFile::operator =(FUserSuppliedArchivePlatformFile &&)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-725675"></a>

## FUserSuppliedArchivePlatformFile::FUserSuppliedArchivePlatformFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 32 · prototype

```
FUserSuppliedArchivePlatformFile::FUserSuppliedArchivePlatformFile(const FUserSuppliedArchivePlatformFile &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-725676"></a>

## FUserSuppliedArchivePlatformFile::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 33 · prototype

```
FUserSuppliedArchivePlatformFile & FUserSuppliedArchivePlatformFile::operator =(const FUserSuppliedArchivePlatformFile &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-725677"></a>

## FUserSuppliedArchivePlatformFile::ShouldBeUsed

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 35 · function

```
bool FUserSuppliedArchivePlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-725678"></a>

## FUserSuppliedArchivePlatformFile::Initialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 36 · function

```
bool FUserSuppliedArchivePlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 36–36

```
36 Записывает в LowerLevel значение Inner
36 Возвращает true
```

<a id="sym-725679"></a>

## FUserSuppliedArchivePlatformFile::GetLowerLevel

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 37 · function

```
IPlatformFile * FUserSuppliedArchivePlatformFile::GetLowerLevel()
```

AST · строки 37–37

```
37 Возвращает LowerLevel
```

<a id="sym-725680"></a>

## FUserSuppliedArchivePlatformFile::SetLowerLevel

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 38 · function

```
void FUserSuppliedArchivePlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-725681"></a>

## FUserSuppliedArchivePlatformFile::GetName

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 39 · function

```
const TCHAR * FUserSuppliedArchivePlatformFile::GetName() const
```

Возвращает результат TEXT с аргументами "UserSuppliedArchivePlatformFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TEXT("UserSuppliedArchivePlatformFile")
```

<a id="sym-725682"></a>

## FUserSuppliedArchivePlatformFile::FileExists

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 41 · prototype

```
bool FUserSuppliedArchivePlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722298)

<a id="sym-725683"></a>

## FUserSuppliedArchivePlatformFile::FileSize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 42 · prototype

```
int64 FUserSuppliedArchivePlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722299)

<a id="sym-725684"></a>

## FUserSuppliedArchivePlatformFile::DeleteFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 43 · prototype

```
bool FUserSuppliedArchivePlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722300)

<a id="sym-725685"></a>

## FUserSuppliedArchivePlatformFile::IsReadOnly

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 44 · prototype

```
bool FUserSuppliedArchivePlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722301)

<a id="sym-725686"></a>

## FUserSuppliedArchivePlatformFile::MoveFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 45 · function

```
bool FUserSuppliedArchivePlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 45–45

```
45 Возвращает LowerLevel ? LowerLevel->MoveFile(To, From) : false
```

<a id="sym-725687"></a>

## FUserSuppliedArchivePlatformFile::SetReadOnly

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 46 · prototype

```
bool FUserSuppliedArchivePlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-0723.md#sym-722302)

<a id="sym-725688"></a>

## FUserSuppliedArchivePlatformFile::GetTimeStamp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 47 · prototype

```
FDateTime FUserSuppliedArchivePlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722303)

<a id="sym-725689"></a>

## FUserSuppliedArchivePlatformFile::SetTimeStamp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 48 · prototype

```
void FUserSuppliedArchivePlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-0723.md#sym-722304)

<a id="sym-725690"></a>

## FUserSuppliedArchivePlatformFile::GetAccessTimeStamp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 49 · prototype

```
FDateTime FUserSuppliedArchivePlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722305)

<a id="sym-725691"></a>

## FUserSuppliedArchivePlatformFile::GetFilenameOnDisk

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 50 · prototype

```
FString FUserSuppliedArchivePlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0723.md#sym-722306)

<a id="sym-725692"></a>

## FUserSuppliedArchivePlatformFile::OpenRead

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 51 · prototype

```
IFileHandle * FUserSuppliedArchivePlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-0723.md#sym-722307)

<a id="sym-725693"></a>

## FUserSuppliedArchivePlatformFile::OpenWrite

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 52 · function

```
IFileHandle * FUserSuppliedArchivePlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

AST · строки 52–52

```
52 Возвращает LowerLevel ? LowerLevel->OpenWrite(Filename, bAppend, bAllowRead) : nullptr
```

<a id="sym-725694"></a>

## FUserSuppliedArchivePlatformFile::DirectoryExists

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 53 · function

```
bool FUserSuppliedArchivePlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 53–53

```
53 Возвращает LowerLevel ? LowerLevel->DirectoryExists(Directory) : false
```

<a id="sym-725695"></a>

## FUserSuppliedArchivePlatformFile::CreateDirectory

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 54 · function

```
bool FUserSuppliedArchivePlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 54–54

```
54 Возвращает LowerLevel ? LowerLevel->CreateDirectory(Directory) : false
```

<a id="sym-725696"></a>

## FUserSuppliedArchivePlatformFile::DeleteDirectory

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 55 · function

```
bool FUserSuppliedArchivePlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 55–55

```
55 Возвращает LowerLevel ? LowerLevel->DeleteDirectory(Directory) : false
```

<a id="sym-725697"></a>

## FUserSuppliedArchivePlatformFile::GetStatData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 56 · prototype

```
FFileStatData FUserSuppliedArchivePlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-0723.md#sym-722308)

<a id="sym-725698"></a>

## FUserSuppliedArchivePlatformFile::IterateDirectory

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 57 · function

```
bool FUserSuppliedArchivePlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 57–57

```
57 Возвращает LowerLevel ? LowerLevel->IterateDirectory(Directory, Visitor) : false
```

<a id="sym-725699"></a>

## FUserSuppliedArchivePlatformFile::IterateDirectoryStat

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 58 · function

```
bool FUserSuppliedArchivePlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 58–58

```
58 Возвращает LowerLevel ? LowerLevel->IterateDirectoryStat(Directory, Visitor) : false
```

<a id="sym-725700"></a>

## FUserSuppliedArchivePlatformFile::AddArchive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 61 · prototype

```
void FUserSuppliedArchivePlatformFile::AddArchive(const TCHAR * Filename,FArchive * Archive)
```

[Разбор связанной реализации](symbols-0723.md#sym-722297)

Комментарий исходника

```
Register a non-owned FArchive under a virtual file path.
```

<a id="sym-725701"></a>

## FUserSuppliedArchivePlatformFile::NormalizePath

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 64 · function

```
FString FUserSuppliedArchivePlatformFile::NormalizePath(const TCHAR * Filename)
```

AST · строки 64–69

```
66 Объявляет — FString Path(Filename);
67 Вызывает FPaths::NormalizeFilename(Path)
68 Возвращает Path
```

<a id="sym-725702"></a>

## FScopedUserSuppliedArchivePlatformFile::FScopedUserSuppliedArchivePlatformFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 85 · function

```
FScopedUserSuppliedArchivePlatformFile::FScopedUserSuppliedArchivePlatformFile()
```

AST · строки 85–90

```
87 Объявляет — IPlatformFile& Current = FPlatformFileManager::Get().GetPlatformFile();
88 Вызывает PlatformFile.Initialize(&Current, TEXT(""))
89 Вызывает FPlatformFileManager::Get().SetPlatformFile(PlatformFile)
```

<a id="sym-725703"></a>

## FScopedUserSuppliedArchivePlatformFile::~FScopedUserSuppliedArchivePlatformFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 92 · function

```
FScopedUserSuppliedArchivePlatformFile::~FScopedUserSuppliedArchivePlatformFile()
```

AST · строки 92–95

```
94 Вызывает FPlatformFileManager::Get().SetPlatformFile(*PlatformFile.GetLowerLevel())
```

<a id="sym-725704"></a>

## FScopedUserSuppliedArchivePlatformFile::AddArchive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.h, строка 97 · function

```
void FScopedUserSuppliedArchivePlatformFile::AddArchive(const TCHAR * Filename,FArchive * Archive)
```

Передаёт управление PlatformFile.AddArchive с аргументами Filename, Archive. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает PlatformFile.AddArchive(Filename, Archive)
```

<a id="sym-725705"></a>

## UE::Net::PrintNetworkAutomationTestSummary

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/NetworkAutomationTest.h, строка 12 · prototype

```
void UE::Net::PrintNetworkAutomationTestSummary()
```

[Разбор связанной реализации](symbols-0723.md#sym-722232)

<a id="sym-725706"></a>

## IReplicationSystemTestPlugin::Get

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/ReplicationSystemTestPlugin.h, строка 24 · function

```
IReplicationSystemTestPlugin & IReplicationSystemTestPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IReplicationSystemTestPlugin >("ReplicationSystemTestPlugin")
```

<a id="sym-725707"></a>

## IReplicationSystemTestPlugin::IsAvailable

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Public/ReplicationSystemTestPlugin/ReplicationSystemTestPlugin.h, строка 34 · function

```
bool IReplicationSystemTestPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("ReplicationSystemTestPlugin")
```

<a id="sym-725708"></a>

## ResonanceAudioUtils::IsResonanceAudioTheCurrentSpatializationPlugin

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 13 · function

```
bool ResonanceAudioUtils::IsResonanceAudioTheCurrentSpatializationPlugin()
```

AST · строки 13–32

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Объявляет — static FString ResonanceDisplayName = FString(TEXT("Resonance Audio"));
17   Возвращает AudioPluginUtilities::GetDesiredPluginName(EAudioPlugin::REVERB).Equals(ResonanceDisplayName)
18   Ветка препроцессора — #else
20     Объявляет — static FString ResonanceDisplayName = FString(TEXT("Resonance Audio"));
21     Объявляет — static bool bCheckedSpatializationPlugin = false;
22     Объявляет — static bool bIsResonanceCurrentSpatiatizationPlugin = false;
24     Если (!bCheckedSpatializationPlugin)
26       Записывает в bIsResonanceCurrentSpatiatizationPlugin значение AudioPluginUtilities::GetDesiredPluginName(EAudioPlugin::REVERB).Equals(ResonanceDisplayName)
27       Записывает в bCheckedSpatializationPlugin значение true
30     Возвращает bIsResonanceCurrentSpatiatizationPlugin
```

<a id="sym-725709"></a>

## ResonanceAudio::FEncoder::ChangeNumChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 46 · function

```
void ResonanceAudio::FEncoder::ChangeNumChannels(int32 NewNumChannels,vraudio::RenderingMode InRenderingMode)
```

AST · строки 46–66

```
48 Вызывает check(ResonanceSystem)
49 Перебор — for (vraudio::SourceId Source : SourceIdArray)
51   Вызывает ResonanceSystem->DestroySource(Source)
54 Вызывает DeinterleavedBuffers.Reset()
56 Если (NewNumChannels > 1)
58   Цикл — for (int32 Index = 0; Index < NewNumChannels; Index++)
60     Вызывает DeinterleavedBuffers.AddDefaulted()
61     Вызывает SourceIdArray.Add(ResonanceSystem->CreateSoundObjectSource(InRenderingMode))
65 Записывает в NumChannels значение NewNumChannels
```

<a id="sym-725710"></a>

## ResonanceAudio::FEncoder::FEncoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 69 · function

```
ResonanceAudio::FEncoder::FEncoder(FResonanceAudioApiSharedPtr InResonanceSystem,int32 InNumChannels,vraudio::RenderingMode InRenderingMode)
```

AST · строки 69–81

```
70 Инициализирует — : ResonanceSystem(InResonanceSystem) , NumChannels(InNumChannels)
73 Вызывает check(ResonanceSystem)
74 Вызывает check(NumChannels > 0)
76 Цикл — for (int32 Index = 0; Index < NumChannels; Index++)
78   Вызывает DeinterleavedBuffers.AddDefaulted()
79   Вызывает SourceIdArray.Add(ResonanceSystem->CreateSoundObjectSource(InRenderingMode))
```

<a id="sym-725711"></a>

## ResonanceAudio::FEncoder::~FEncoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 83 · function

```
ResonanceAudio::FEncoder::~FEncoder()
```

AST · строки 83–90

```
85 Вызывает check(ResonanceSystem)
86 Перебор — for (vraudio::SourceId Source : SourceIdArray)
88   Вызывает ResonanceSystem->DestroySource(Source)
```

<a id="sym-725712"></a>

## ResonanceAudio::FEncoder::Encode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 93 · function

```
void ResonanceAudio::FEncoder::Encode(const FSoundfieldEncoderInputData & InputData,ISoundfieldAudioPacket & OutputData)
```

AST · строки 93–97

```
95 Вызывает OutputData.Reset()
96 Вызывает EncodeAndMixIn(InputData, OutputData)
```

<a id="sym-725713"></a>

## ResonanceAudio::FEncoder::EncodeAndMixIn

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 100 · function

```
void ResonanceAudio::FEncoder::EncodeAndMixIn(const FSoundfieldEncoderInputData & InputData,ISoundfieldAudioPacket & OutputData)
```

AST · строки 100–148

```
102 Вызывает check(ResonanceSystem)
103 Объявляет — FResonancePacket& OutPacket = DowncastSoundfieldRef<FResonancePacket>(OutputData);
104 Вызывает OutPacket.SetResonanceApi(ResonanceSystem.Get())
106 Объявляет — const FResonanceAmbisonicsSettingsProxy& Settings = DowncastSoundfieldRef<const FResonanceAmbisonicsSettingsProxy>(InputData.InputSettings);
108 Если (NumChannels == 1)
110   Вызывает check(SourceIdArray.Num() == 1)
113   Вызывает ResonanceSystem->SetInterleavedBuffer(SourceIdArray[0], InputData.AudioBuffer.GetData(), 1, InputData.AudioBuffer.Num())
115 Иначе
117   Вызывает check(InputData.PositionalData.ChannelPositions)
118   Объявляет — const TArray<Audio::FChannelPositionInfo>& ChannelPositions = *InputData.PositionalData.ChannelPositions;
121   Если (ChannelPositions.Num() != NumChannels)
123     Вызывает ChangeNumChannels(ChannelPositions.Num(), Settings.RenderingMode)
126   Объявляет — const int32 NumFrames = InputData.AudioBuffer.Num() / InputData.NumChannels;
127   Вызывает check(DeinterleavedBuffers.Num() == InputData.NumChannels)
129   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InputData.NumChannels; ChannelIndex++)
132     Объявляет — Audio::AlignedFloatBuffer& DeinterleavedBuffer = DeinterleavedBuffers[ChannelIndex];
133     Вызывает DeinterleavedBuffer.Reset()
134     Вызывает DeinterleavedBuffer.AddUninitialized(NumFrames)
136     Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
138       Записывает в DeinterleavedBuffer[FrameIndex] значение InputData.AudioBuffer[FrameIndex * NumChannels + ChannelIndex]
142     Объявляет — vraudio::SourceId& SourceId = SourceIdArray[ChannelIndex];
143     Объявляет — FVector ResonancePosition = ConvertToResonanceAudioCoordinates(ChannelPositions[ChannelIndex]);
144     Вызывает ResonanceSystem->SetSourcePosition(SourceId, ResonancePosition.X, ResonancePosition.Y, ResonancePosition.Z)
145     Вызывает ResonanceSystem->SetInterleavedBuffer(SourceId, DeinterleavedBuffer.GetData(), 1, NumFrames)
```

<a id="sym-725714"></a>

## ResonanceAudio::FDecoder::FDecoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 158 · function

```
ResonanceAudio::FDecoder::FDecoder(bool bInShouldOutputAudio)
```

AST · строки 158–160

```
159 Инициализирует — : bShouldOutputAudio(bInShouldOutputAudio)
160 Пустое тело функции.
```

<a id="sym-725715"></a>

## ResonanceAudio::FDecoder::FDecoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 162 · prototype

```
ResonanceAudio::FDecoder::FDecoder()
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-725716"></a>

## ResonanceAudio::FDecoder::Decode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 164 · function

```
void ResonanceAudio::FDecoder::Decode(const FSoundfieldDecoderInputData & InputData,FSoundfieldDecoderOutputData & OutputData)
```

Передаёт управление DecodeAndMixIn с аргументами InputData, OutputData. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает DecodeAndMixIn(InputData, OutputData)
```

<a id="sym-725717"></a>

## ResonanceAudio::FDecoder::DecodeAndMixIn

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 170 · function

```
void ResonanceAudio::FDecoder::DecodeAndMixIn(const FSoundfieldDecoderInputData & InputData,FSoundfieldDecoderOutputData & OutputData)
```

AST · строки 170–185

```
173 Если (bShouldOutputAudio)
175   Объявляет — const int32 NumChannels = InputData.PositionalData.NumChannels;
176   Объявляет — const FResonancePacket& Packet = DowncastSoundfieldRef<const FResonancePacket>(InputData.SoundfieldBuffer);
177   Вызывает OutputData.AudioBuffer.Reset()
178   Вызывает OutputData.AudioBuffer.AddZeroed(NumChannels * InputData.NumFrames)
180   Если (vraudio::ResonanceAudioApi* ResonanceSystem = const_cast<vraudio::ResonanceAudioApi*>(Packet.GetResonanceApi()))
182     Вызывает ResonanceSystem->FillInterleavedOutputBuffer(NumChannels, InputData.NumFrames, OutputData.AudioBuffer.GetData())
```

<a id="sym-725718"></a>

## ResonanceAudio::FAmbisonicsTranscoder::ChangeNumChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 199 · function

```
void ResonanceAudio::FAmbisonicsTranscoder::ChangeNumChannels(int32 NewNumChannels)
```

AST · строки 199–206

```
201 Вызывает check(ResonanceSystem)
202 Вызывает ResonanceSystem->DestroySource(AmbisonicsSourceId)
204 Записывает в NumChannels значение NewNumChannels
205 Записывает в AmbisonicsSourceId значение ResonanceSystem->CreateAmbisonicSource(NumChannels)
```

<a id="sym-725719"></a>

## ResonanceAudio::FAmbisonicsTranscoder::FAmbisonicsTranscoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 209 · function

```
ResonanceAudio::FAmbisonicsTranscoder::FAmbisonicsTranscoder(FResonanceAudioApiSharedPtr InResonanceSystem,int32 InNumChannels,bool bInShouldDestroyResonanceSystem)
```

AST · строки 209–215

```
210 Инициализирует — : ResonanceSystem(InResonanceSystem) , NumChannels(InNumChannels)
213 Вызывает check(ResonanceSystem)
214 Записывает в AmbisonicsSourceId значение ResonanceSystem->CreateAmbisonicSource(NumChannels)
```

<a id="sym-725720"></a>

## ResonanceAudio::FAmbisonicsTranscoder::~FAmbisonicsTranscoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 217 · function

```
ResonanceAudio::FAmbisonicsTranscoder::~FAmbisonicsTranscoder()
```

AST · строки 217–221

```
219 Вызывает check(ResonanceSystem)
220 Вызывает ResonanceSystem->DestroySource(AmbisonicsSourceId)
```

<a id="sym-725721"></a>

## ResonanceAudio::FAmbisonicsTranscoder::Transcode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 223 · function

```
void ResonanceAudio::FAmbisonicsTranscoder::Transcode(const ISoundfieldAudioPacket & InputData,const ISoundfieldEncodingSettingsProxy & InputSettings,ISoundfieldAudioPacket & OutputData,const ISoundfieldEncodingSettingsProxy & OutputSettings)
```

Передаёт управление TranscodeAndMixIn с аргументами InputData, InputSettings, OutputData, OutputSettings. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает TranscodeAndMixIn(InputData, InputSettings, OutputData, OutputSettings)
```

<a id="sym-725722"></a>

## ResonanceAudio::FAmbisonicsTranscoder::TranscodeAndMixIn

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 229 · function

```
void ResonanceAudio::FAmbisonicsTranscoder::TranscodeAndMixIn(const ISoundfieldAudioPacket & InputData,const ISoundfieldEncodingSettingsProxy & InputSettings,ISoundfieldAudioPacket & PacketToSumTo,const ISoundfieldEncodingSettingsProxy & OutputSettings)
```

AST · строки 229–247

```
231 Объявляет — const FAmbisonicsSoundfieldBuffer& AmbisonicsBuffer = DowncastSoundfieldRef<const FAmbisonicsSoundfieldBuffer>(InputData);
232 Объявляет — FResonancePacket& OutPacket = DowncastSoundfieldRef<FResonancePacket>(PacketToSumTo);
234 Вызывает check(ResonanceSystem)
236 Если (AmbisonicsBuffer.NumChannels > 0)
238   Если (AmbisonicsBuffer.NumChannels != NumChannels)
240     Вызывает ChangeNumChannels(AmbisonicsBuffer.NumChannels)
243   Вызывает ResonanceSystem->SetInterleavedBuffer(AmbisonicsSourceId, AmbisonicsBuffer.AudioBuffer.GetData(), NumChannels, AmbisonicsBuffer.AudioBuffer.Num() / NumChannels)
246 Вызывает OutPacket.SetResonanceApi(ResonanceSystem.Get())
```

<a id="sym-725723"></a>

## ResonanceAudio::FResonanceMixer::MixTogether

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 255 · function

```
void ResonanceAudio::FResonanceMixer::MixTogether(const FSoundfieldMixerInputData & InputData,ISoundfieldAudioPacket & PacketToSumTo)
```

AST · строки 255–262

```
258 Объявляет — const FResonancePacket& InPacket = DowncastSoundfieldRef<const FResonancePacket>(InputData.InputPacket);
259 Объявляет — FResonancePacket& OutPacket = DowncastSoundfieldRef<FResonancePacket>(PacketToSumTo);
261 Вызывает OutPacket.SetResonanceApi(InPacket.GetResonanceApi())
```

<a id="sym-725724"></a>

## ResonanceAudio::FAmbisonicsFactory::FAmbisonicsFactory

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 266 · function

```
ResonanceAudio::FAmbisonicsFactory::FAmbisonicsFactory()
```

Передаёт управление ISoundfieldFactory::RegisterSoundfieldFormat с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает ISoundfieldFactory::RegisterSoundfieldFormat(this)
```

<a id="sym-725725"></a>

## ResonanceAudio::FAmbisonicsFactory::~FAmbisonicsFactory

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 271 · function

```
ResonanceAudio::FAmbisonicsFactory::~FAmbisonicsFactory()
```

Передаёт управление ISoundfieldFactory::UnregisterSoundfieldFormat с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает ISoundfieldFactory::UnregisterSoundfieldFormat(this)
```

<a id="sym-725726"></a>

## ResonanceAudio::FAmbisonicsFactory::GetSoundfieldFormatName

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 276 · function

```
FName ResonanceAudio::FAmbisonicsFactory::GetSoundfieldFormatName()
```

AST · строки 276–280

```
278 Объявляет — static FName ResonanceSoundfieldFormat = TEXT("Resonance Binaural Spatialization");
279 Возвращает ResonanceSoundfieldFormat
```

<a id="sym-725727"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateEncoderStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 282 · function

```
TUniquePtr<ISoundfieldEncoderStream> ResonanceAudio::FAmbisonicsFactory::CreateEncoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 282–301

```
284 Объявляет — const FResonanceAmbisonicsSettingsProxy& Settings = DowncastSoundfieldRef<const FResonanceAmbisonicsSettingsProxy>(InitialSettings);
285 Объявляет — FAudioDevice* AudioDevice = InitInfo.AudioDevicePtr;
287 Вызывает check(AudioDevice)
289 Объявляет — FResonanceAudioApiSharedPtr ResonanceApi = FResonanceAudioPluginListener::GetResonanceAPIForAudioDevice(AudioDevice);
292 Если (!ResonanceApi.IsValid())
294   Записывает в ResonanceApi значение CreateNewResonanceApiInstance(AudioDevice, InitInfo)
295   Возвращает TUniquePtr<ISoundfieldEncoderStream>(new FEncoder(ResonanceApi, InitInfo.NumOutputChannels, Settings.RenderingMode))
297 Иначе
299   Возвращает TUniquePtr<ISoundfieldEncoderStream>(new FEncoder(ResonanceApi, InitInfo.NumOutputChannels, Settings.RenderingMode))
```

<a id="sym-725728"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateDecoderStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 303 · function

```
TUniquePtr<ISoundfieldDecoderStream> ResonanceAudio::FAmbisonicsFactory::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 303–308

```
305 Объявляет — const bool bShouldOutputResonanceAudioThroughSubmix = !ResonanceAudioUtils::IsResonanceAudioTheCurrentSpatializationPlugin();
306 Вызывает UE_CLOGF(!bShouldOutputResonanceAudioThroughSubmix, LogAudio, Display, "Since Resonance Audio is the currently selected spatialization plugin. The output of this plugin will be sent through the Reverb Plugin submix.")
307 Возвращает TUniquePtr<ISoundfieldDecoderStream>(new FDecoder(bShouldOutputResonanceAudioThroughSubmix))
```

<a id="sym-725729"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateTranscoderStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 310 · function

```
TUniquePtr<ISoundfieldTranscodeStream> ResonanceAudio::FAmbisonicsFactory::CreateTranscoderStream(const FName SourceFormat,const ISoundfieldEncodingSettingsProxy & InitialSourceSettings,const FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & InitialDestinationSettings,const FAudioPluginInitializationParams & InitInfo)
```

AST · строки 310–334

```
312 Вызывает check(SourceFormat == GetUnrealAmbisonicsFormatName())
313 Вызывает check(DestinationFormat == GetSoundfieldFormatName())
315 Объявляет — const FAmbisonicsSoundfieldSettings& SourceSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(InitialSourceSettings);
316 Объявляет — const FResonanceAmbisonicsSettingsProxy& DestinationSettings = DowncastSoundfieldRef<const FResonanceAmbisonicsSettingsProxy>(InitialDestinationSettings);
318 Объявляет — int32 NumChannels = (SourceSettings.Order + 1) * (SourceSettings.Order + 1);
320 Объявляет — FAudioDevice* AudioDevice = InitInfo.AudioDevicePtr;
322 Объявляет — FResonanceAudioApiSharedPtr ResonanceApi = FResonanceAudioPluginListener::GetResonanceAPIForAudioDevice(AudioDevice);
325 Если (!ResonanceApi.IsValid())
327   Записывает в ResonanceApi значение CreateNewResonanceApiInstance(AudioDevice, InitInfo)
328   Возвращает TUniquePtr<ISoundfieldTranscodeStream>(new FAmbisonicsTranscoder(ResonanceApi, NumChannels, true))
330 Иначе
332   Возвращает TUniquePtr<ISoundfieldTranscodeStream>(new FAmbisonicsTranscoder(ResonanceApi, NumChannels, false))
```

<a id="sym-725730"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateMixerStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 336 · function

```
TUniquePtr<ISoundfieldMixerStream> ResonanceAudio::FAmbisonicsFactory::CreateMixerStream(const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 336–339

```
338 Возвращает TUniquePtr<ISoundfieldMixerStream>(new FResonanceMixer())
```

<a id="sym-725731"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateEmptyPacket

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 341 · function

```
TUniquePtr<ISoundfieldAudioPacket> ResonanceAudio::FAmbisonicsFactory::CreateEmptyPacket()
```

AST · строки 341–344

```
343 Возвращает TUniquePtr<ISoundfieldAudioPacket>(new FResonancePacket(nullptr))
```

<a id="sym-725732"></a>

## ResonanceAudio::FAmbisonicsFactory::IsTranscodeRequiredBetweenSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 346 · function

```
bool ResonanceAudio::FAmbisonicsFactory::IsTranscodeRequiredBetweenSettings(const ISoundfieldEncodingSettingsProxy & SourceSettings,const ISoundfieldEncodingSettingsProxy & DestinationSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 346–350

```
349 Возвращает false
```

<a id="sym-725733"></a>

## ResonanceAudio::FAmbisonicsFactory::CanTranscodeFromSoundfieldFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 352 · function

```
bool ResonanceAudio::FAmbisonicsFactory::CanTranscodeFromSoundfieldFormat(FName SourceFormat,const ISoundfieldEncodingSettingsProxy & SourceEncodingSettings)
```

AST · строки 352–363

```
354 Объявляет — FName AmbisonicsSoundfieldFormatName = GetUnrealAmbisonicsFormatName();
355 Если (SourceFormat == AmbisonicsSoundfieldFormatName)
357   Возвращает true
359 Иначе
361   Возвращает false
```

<a id="sym-725734"></a>

## ResonanceAudio::FAmbisonicsFactory::CanTranscodeToSoundfieldFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 365 · function

```
bool ResonanceAudio::FAmbisonicsFactory::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 365–368

```
367 Возвращает false
```

<a id="sym-725735"></a>

## ResonanceAudio::FAmbisonicsFactory::GetCustomEncodingSettingsClass

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 370 · function

```
UClass * ResonanceAudio::FAmbisonicsFactory::GetCustomEncodingSettingsClass() const
```

Возвращает результат UResonanceAudioSoundfieldSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает UResonanceAudioSoundfieldSettings::StaticClass()
```

<a id="sym-725736"></a>

## ResonanceAudio::FAmbisonicsFactory::GetDefaultEncodingSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 375 · function

```
const USoundfieldEncodingSettingsBase * ResonanceAudio::FAmbisonicsFactory::GetDefaultEncodingSettings()
```

AST · строки 375–378

```
377 Возвращает GetDefault<UResonanceAudioSoundfieldSettings>()
```

<a id="sym-725737"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateNewResonanceApiInstance

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 380 · function

```
FResonanceAudioApiSharedPtr ResonanceAudio::FAmbisonicsFactory::CreateNewResonanceApiInstance(FAudioDevice * AudioDevice,const FAudioPluginInitializationParams & InInitInfo)
```

AST · строки 380–392

```
382 Объявляет — const size_t FramesPerBuffer = static_cast<size_t>(AudioDevice->GetBufferLength());
383 Объявляет — const int SampleRate = static_cast<int>(AudioDevice->GetSampleRate());
385 Объявляет — vraudio::ResonanceAudioApi* ApiPtr = CreateResonanceAudioApi(FResonanceAudioModule::GetResonanceAudioDynamicLibraryHandle(), 2 /* num channels */, FramesPerBuffer, SampleRate);
387 Объявляет — FResonanceAudioApiSharedPtr ResonanceApi(ApiPtr);
389 Вызывает FResonanceAudioPluginListener::SetResonanceAPIForAudioDevice(AudioDevice, ResonanceApi)
391 Возвращает ResonanceApi
```

<a id="sym-725738"></a>

## ResonanceAudio::FResonancePacket::Serialize

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 394 · function

```
void ResonanceAudio::FResonancePacket::Serialize(FArchive & Ar)
```

AST · строки 394–398

```
395 Пустое тело функции.
```

<a id="sym-725739"></a>

## ResonanceAudio::FResonancePacket::Duplicate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 400 · function

```
TUniquePtr<ISoundfieldAudioPacket> ResonanceAudio::FResonancePacket::Duplicate() const
```

AST · строки 400–404

```
402 Объявляет — FResonancePacket* Packet = new FResonancePacket(ResonanceSystem);
403 Возвращает TUniquePtr<ISoundfieldAudioPacket>(Packet)
```

<a id="sym-725740"></a>

## ResonanceAudio::FResonancePacket::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.cpp, строка 406 · function

```
void ResonanceAudio::FResonancePacket::Reset()
```

Выполняет присваивание ResonanceSystem из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 406–409

```
408 Записывает в ResonanceSystem значение nullptr
```

<a id="sym-725741"></a>

## ResonanceAudio::FResonancePacket::FResonancePacket

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 16 · function

```
ResonanceAudio::FResonancePacket::FResonancePacket()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-725742"></a>

## ResonanceAudio::FResonancePacket::FResonancePacket

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 21 · function

```
ResonanceAudio::FResonancePacket::FResonancePacket(vraudio::ResonanceAudioApi * InSystem)
```

AST · строки 21–24

```
22 Инициализирует — : ResonanceSystem(InSystem)
23 Пустое тело функции.
```

<a id="sym-725743"></a>

## ResonanceAudio::FResonancePacket::Serialize

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 26 · prototype

```
void ResonanceAudio::FResonancePacket::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0726.md#sym-725738)

<a id="sym-725744"></a>

## ResonanceAudio::FResonancePacket::Duplicate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 27 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> ResonanceAudio::FResonancePacket::Duplicate() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725739)

<a id="sym-725745"></a>

## ResonanceAudio::FResonancePacket::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 28 · prototype

```
void ResonanceAudio::FResonancePacket::Reset()
```

[Разбор связанной реализации](symbols-0726.md#sym-725740)

<a id="sym-725746"></a>

## ResonanceAudio::FResonancePacket::GetResonanceApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 30 · function

```
vraudio::ResonanceAudioApi * ResonanceAudio::FResonancePacket::GetResonanceApi() const
```

AST · строки 30–33

```
32 Возвращает ResonanceSystem
```

<a id="sym-725747"></a>

## ResonanceAudio::FResonancePacket::SetResonanceApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 35 · function

```
void ResonanceAudio::FResonancePacket::SetResonanceApi(vraudio::ResonanceAudioApi * InResonanceSystem)
```

AST · строки 35–39

```
37 Вызывает check(InResonanceSystem)
38 Записывает в ResonanceSystem значение InResonanceSystem
```

<a id="sym-725748"></a>

## ResonanceAudio::FResonancePacket::GetResonanceApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 41 · function

```
vraudio::ResonanceAudioApi * ResonanceAudio::FResonancePacket::GetResonanceApi()
```

AST · строки 41–44

```
43 Возвращает ResonanceSystem
```

<a id="sym-725749"></a>

## ResonanceAudio::FAmbisonicsFactory::FAmbisonicsFactory

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 50 · prototype

```
ResonanceAudio::FAmbisonicsFactory::FAmbisonicsFactory()
```

[Разбор связанной реализации](symbols-0726.md#sym-725724)

<a id="sym-725750"></a>

## ResonanceAudio::FAmbisonicsFactory::~FAmbisonicsFactory

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 51 · prototype

```
ResonanceAudio::FAmbisonicsFactory::~FAmbisonicsFactory()
```

[Разбор связанной реализации](symbols-0726.md#sym-725725)

<a id="sym-725751"></a>

## ResonanceAudio::FAmbisonicsFactory::SetResonanceAudioApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 54 · function

```
void ResonanceAudio::FAmbisonicsFactory::SetResonanceAudioApi(uint32 AudioDeviceID,FResonanceAudioApiSharedPtr InResonanceAudioApi)
```

AST · строки 54–58

```
56 Объявляет — FResonanceAudioApiSharedPtr& ApiPtr = ResonanceAudioAPIMap.FindOrAdd(AudioDeviceID);
57 Записывает в ApiPtr значение InResonanceAudioApi
```

<a id="sym-725752"></a>

## ResonanceAudio::FAmbisonicsFactory::GetSoundfieldFormatName

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 61 · prototype

```
FName ResonanceAudio::FAmbisonicsFactory::GetSoundfieldFormatName()
```

[Разбор связанной реализации](symbols-0726.md#sym-725726)

Комментарий исходника

```
Begin IAmbisonicsMixer
```

<a id="sym-725753"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateEncoderStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 62 · prototype

```
TUniquePtr<ISoundfieldEncoderStream> ResonanceAudio::FAmbisonicsFactory::CreateEncoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0726.md#sym-725727)

<a id="sym-725754"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateDecoderStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 63 · prototype

```
TUniquePtr<ISoundfieldDecoderStream> ResonanceAudio::FAmbisonicsFactory::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0726.md#sym-725728)

<a id="sym-725755"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateTranscoderStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 64 · prototype

```
TUniquePtr<ISoundfieldTranscodeStream> ResonanceAudio::FAmbisonicsFactory::CreateTranscoderStream(const FName SourceFormat,const ISoundfieldEncodingSettingsProxy & InitialSourceSettings,const FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & InitialDestinationSettings,const FAudioPluginInitializationParams & InitInfo)
```

[Разбор связанной реализации](symbols-0726.md#sym-725729)

<a id="sym-725756"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateMixerStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 65 · prototype

```
TUniquePtr<ISoundfieldMixerStream> ResonanceAudio::FAmbisonicsFactory::CreateMixerStream(const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0726.md#sym-725730)

<a id="sym-725757"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateEmptyPacket

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 66 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> ResonanceAudio::FAmbisonicsFactory::CreateEmptyPacket()
```

[Разбор связанной реализации](symbols-0726.md#sym-725731)

<a id="sym-725758"></a>

## ResonanceAudio::FAmbisonicsFactory::IsTranscodeRequiredBetweenSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 67 · prototype

```
bool ResonanceAudio::FAmbisonicsFactory::IsTranscodeRequiredBetweenSettings(const ISoundfieldEncodingSettingsProxy & SourceSettings,const ISoundfieldEncodingSettingsProxy & DestinationSettings)
```

[Разбор связанной реализации](symbols-0726.md#sym-725732)

<a id="sym-725759"></a>

## ResonanceAudio::FAmbisonicsFactory::CanTranscodeFromSoundfieldFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 68 · prototype

```
bool ResonanceAudio::FAmbisonicsFactory::CanTranscodeFromSoundfieldFormat(FName SourceFormat,const ISoundfieldEncodingSettingsProxy & SourceEncodingSettings)
```

[Разбор связанной реализации](symbols-0726.md#sym-725733)

<a id="sym-725760"></a>

## ResonanceAudio::FAmbisonicsFactory::CanTranscodeToSoundfieldFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 69 · prototype

```
bool ResonanceAudio::FAmbisonicsFactory::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

[Разбор связанной реализации](symbols-0726.md#sym-725734)

<a id="sym-725761"></a>

## ResonanceAudio::FAmbisonicsFactory::GetCustomEncodingSettingsClass

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 70 · prototype

```
UClass * ResonanceAudio::FAmbisonicsFactory::GetCustomEncodingSettingsClass() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725735)

<a id="sym-725762"></a>

## ResonanceAudio::FAmbisonicsFactory::GetDefaultEncodingSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 71 · prototype

```
const USoundfieldEncodingSettingsBase * ResonanceAudio::FAmbisonicsFactory::GetDefaultEncodingSettings()
```

[Разбор связанной реализации](symbols-0726.md#sym-725736)

<a id="sym-725763"></a>

## ResonanceAudio::FAmbisonicsFactory::CreateNewResonanceApiInstance

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonics.h, строка 75 · prototype

```
FResonanceAudioApiSharedPtr ResonanceAudio::FAmbisonicsFactory::CreateNewResonanceApiInstance(FAudioDevice * AudioDevice,const FAudioPluginInitializationParams & InInitInfo)
```

[Разбор связанной реализации](symbols-0726.md#sym-725737)

<a id="sym-725764"></a>

## UResonanceAudioSoundfieldSettings::GetProxy

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonicsSettings.cpp, строка 14 · function

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> UResonanceAudioSoundfieldSettings::GetProxy() const
```

AST с фрагментами · строки 14–53

```
16 Объявляет — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE FResonanceAmbisonicsSettingsProxy* Proxy = new FResonanceAmbisonicsSettingsProxy();
19 Выбор ветви — switch (RenderMode)
21   Ветка EResonanceRenderMode::StereoPanning
23     Записывает в Proxy->RenderingMode значение vraudio::kStereoPanning
24     Выходит из ближайшего цикла или switch — break;
26   Ветка EResonanceRenderMode::BinauralLowQuality
28     Записывает в Proxy->RenderingMode значение vraudio::kBinauralLowQuality
29     Выходит из ближайшего цикла или switch — break;
31   Ветка EResonanceRenderMode::BinauralMediumQuality
33     Записывает в Proxy->RenderingMode значение vraudio::kBinauralMediumQuality
34     Выходит из ближайшего цикла или switch — break;
36   Ветка EResonanceRenderMode::BinauralHighQuality
38     Записывает в Proxy->RenderingMode значение vraudio::kBinauralHighQuality
39     Выходит из ближайшего цикла или switch — break;
41   Ветка EResonanceRenderMode::RoomEffectsOnly
43     Записывает в Proxy->RenderingMode значение vraudio::kRoomEffectsOnly
44     Выходит из ближайшего цикла или switch — break;
46   Ветка default
48     Вызывает checkNoEntry()
52 Возвращает TUniquePtr<ISoundfieldEncodingSettingsProxy>(Proxy)
```

<a id="sym-725765"></a>

## FResonanceAmbisonicsSettingsProxy::GetUniqueId

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonicsSettingsProxy.h, строка 18 · function

```
uint32 FResonanceAmbisonicsSettingsProxy::GetUniqueId() const
```

AST · строки 18–21

```
20 Возвращает static_cast<uint32>(RenderingMode)
```

<a id="sym-725766"></a>

## FResonanceAmbisonicsSettingsProxy::Duplicate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioAmbisonicsSettingsProxy.h, строка 23 · function

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> FResonanceAmbisonicsSettingsProxy::Duplicate() const
```

AST с фрагментами · строки 23–29

```
25 Объявляет — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE FResonanceAmbisonicsSettingsProxy* Proxy = new FResonanceAmbisonicsSettingsProxy();
27 Записывает в Proxy->RenderingMode значение RenderingMode
28 Возвращает TUniquePtr<ISoundfieldEncodingSettingsProxy>(Proxy)
```

<a id="sym-725767"></a>

## GetReverbPluginFromAudioDevice

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioBlueprintFunctionLibrary.cpp, строка 13 · function

```
ResonanceAudio::FResonanceAudioReverb * GetReverbPluginFromAudioDevice(FAudioDevice * InDevice)
```

AST · строки 13–16

```
15 Возвращает (ResonanceAudio::FResonanceAudioReverb*) (InDevice->ReverbPluginInterface).Get()
```

<a id="sym-725768"></a>

## UResonanceAudioBlueprintFunctionLibrary::SetGlobalReverbPreset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioBlueprintFunctionLibrary.cpp, строка 18 · function

```
void UResonanceAudioBlueprintFunctionLibrary::SetGlobalReverbPreset(UResonanceAudioReverbPluginPreset * InPreset)
```

AST · строки 18–34

```
21 Объявляет — ResonanceAudio::FResonanceAudioModule* Module = &FModuleManager::GetModuleChecked<ResonanceAudio::FResonanceAudioModule>("ResonanceAudio");
22 Объявляет — TArray<FAudioDevice*>& RegisteredAudioDevices = Module->GetRegisteredAudioDevices();
25 Перебор — for (FAudioDevice* Device : RegisteredAudioDevices)
27   Объявляет — ResonanceAudio::FResonanceAudioReverb* Plugin = GetReverbPluginFromAudioDevice(Device);
29   Если (Plugin != nullptr)
31     Вызывает Plugin->SetGlobalReverbPluginPreset(InPreset)
```

<a id="sym-725769"></a>

## UResonanceAudioBlueprintFunctionLibrary::GetGlobalReverbPreset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioBlueprintFunctionLibrary.cpp, строка 36 · function

```
UResonanceAudioReverbPluginPreset * UResonanceAudioBlueprintFunctionLibrary::GetGlobalReverbPreset()
```

AST · строки 36–57

```
38 Объявляет — UResonanceAudioReverbPluginPreset* GlobalPreset = nullptr;
41 Объявляет — ResonanceAudio::FResonanceAudioModule* Module = &FModuleManager::GetModuleChecked<ResonanceAudio::FResonanceAudioModule>("ResonanceAudio");
42 Объявляет — TArray<FAudioDevice*> const& RegisteredAudioDevices = Module->GetRegisteredAudioDevices();
45 Перебор — for (FAudioDevice* Device : RegisteredAudioDevices)
49   Объявляет — ResonanceAudio::FResonanceAudioReverb* Plugin = GetReverbPluginFromAudioDevice(Device);
51   Если (Plugin != nullptr)
53     Записывает в GlobalPreset значение Plugin->GetGlobalReverbPluginPreset()
56 Возвращает GlobalPreset
```

<a id="sym-725770"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogResonanceAudio)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-725771"></a>

## ResonanceAudio::LoadResonanceAudioDynamicLibrary

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 20 · function

```
void * ResonanceAudio::LoadResonanceAudioDynamicLibrary()
```

AST · строки 20–63

```
22 Объявляет — auto LoadLibrary = [](const FString& FilePath) { FString DynamicLibraryToLoad = FPaths::EngineDir() / TEXT("Source/ThirdParty/ResonanceAudioApi/lib") / FilePath; void* DynamicLibraryHandle = nullptr; UE_LOGF(LogResonanceAudio, Log, "Attempting to load %ls", *DynamicLibraryToLoad); if (FPaths::FileExists(DynamicLibraryToLoad)) { DynamicLibraryHandle = FPlatformProcess::GetDllHandle(*DynamicLibraryToLoad); } else { UE_LOGF(LogResonanceAudio, Log, "File does not exist. %ls", *DynamicLibraryToLoad); } if (!DynamicLibraryHandle) { UE_LOGF(LogResonanceAudio, Log, "Unable to load %ls.", *FPaths::ConvertRelativePathToFull(DynamicLibraryToLoad)); } else { UE_LOGF(LogResonanceAudio, Log, "Loaded %ls.", *DynamicLibraryToLoad); } return DynamicLibraryHandle; };
50 Ветка препроцессора — #if PLATFORM_WINDOWS
51   Возвращает LoadLibrary(TEXT("win_x64/vraudio.dll"))
52   Ветка препроцессора — #elif PLATFORM_MAC
53     Возвращает LoadLibrary(TEXT("darwin/libvraudio.dylib"))
54     Ветка препроцессора — #elif PLATFORM_ANDROID || PLATFORM_IOS
56       Возвращает nullptr
57       Ветка препроцессора — #elif PLATFORM_LINUX
58         Возвращает LoadLibrary(TEXT("linux/libvraudio.so"))
59         Ветка препроцессора — #else
60           Вызывает UE_LOGF(LogResonanceAudio, Error, "Unsupported Platform. Supported platforms are ANDROID, IOS, LINUX, MAC and WINDOWS")
61           Возвращает nullptr
```

<a id="sym-725772"></a>

## ResonanceAudio::LoadResonanceAudioDynamicLibrary::__anonb5c513bb0102

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 23 · function

```
ResonanceAudio::LoadResonanceAudioDynamicLibrary::__anonb5c513bb0102(const FString& FilePath)
```

Лямбда AST · строки 23–48

```
22 Захват лямбды — []
24 Объявляет — FString DynamicLibraryToLoad = FPaths::EngineDir() / TEXT("Source/ThirdParty/ResonanceAudioApi/lib") / FilePath;
25 Объявляет — void* DynamicLibraryHandle = nullptr;
27 Вызывает UE_LOGF(LogResonanceAudio, Log, "Attempting to load %ls", *DynamicLibraryToLoad)
29 Если (FPaths::FileExists(DynamicLibraryToLoad))
31   Записывает в DynamicLibraryHandle значение FPlatformProcess::GetDllHandle(*DynamicLibraryToLoad)
33 Иначе
35   Вызывает UE_LOGF(LogResonanceAudio, Log, "File does not exist. %ls", *DynamicLibraryToLoad)
38 Если (!DynamicLibraryHandle)
40   Вызывает UE_LOGF(LogResonanceAudio, Log, "Unable to load %ls.", *FPaths::ConvertRelativePathToFull(DynamicLibraryToLoad))
42 Иначе
44   Вызывает UE_LOGF(LogResonanceAudio, Log, "Loaded %ls.", *DynamicLibraryToLoad)
47 Возвращает DynamicLibraryHandle
```

<a id="sym-725773"></a>

## ResonanceAudio::CreateResonanceAudioApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 65 · function

```
vraudio::ResonanceAudioApi * ResonanceAudio::CreateResonanceAudioApi(void * DynamicLibraryHandle,size_t NumChannels,size_t NumFrames,int SampleRate)
```

Возвращает результат vraudio::CreateResonanceAudioApi с аргументами NumChannels, NumFrames, SampleRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–69

```
68 Возвращает vraudio::CreateResonanceAudioApi(NumChannels, NumFrames, SampleRate)
```

<a id="sym-725774"></a>

## ResonanceAudio::ConvertToResonanceMaterialName

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 71 · function

```
vraudio::MaterialName ResonanceAudio::ConvertToResonanceMaterialName(ERaMaterialName UnrealMaterialName)
```

AST с фрагментами · строки 71–129

```
75 Выбор ветви — switch (UnrealMaterialName)
77   Ветка ERaMaterialName::TRANSPARENT
78     Возвращает vraudio::MaterialName::kTransparent
79   Ветка ERaMaterialName::ACOUSTIC_CEILING_TILES
80     Возвращает vraudio::MaterialName::kAcousticCeilingTiles
81   Ветка ERaMaterialName::BRICK_BARE
82     Возвращает vraudio::MaterialName::kBrickBare
83   Ветка ERaMaterialName::BRICK_PAINTED
84     Возвращает vraudio::MaterialName::kBrickPainted
85   Ветка ERaMaterialName::CONCRETE_BLOCK_COARSE
86     Возвращает vraudio::MaterialName::kConcreteBlockCoarse
87   Ветка ERaMaterialName::CONCRETE_BLOCK_PAINTED
88     Возвращает vraudio::MaterialName::kConcreteBlockPainted
89   Ветка ERaMaterialName::CURTAIN_HEAVY
90     Возвращает vraudio::MaterialName::kCurtainHeavy
91   Ветка ERaMaterialName::FIBER_GLASS_INSULATION
92     Возвращает vraudio::MaterialName::kFiberGlassInsulation
93   Ветка ERaMaterialName::GLASS_THICK
94     Возвращает vraudio::MaterialName::kGlassThick
95   Ветка ERaMaterialName::GLASS_THIN
96     Возвращает vraudio::MaterialName::kGlassThin
97   Ветка ERaMaterialName::GRASS
98     Возвращает vraudio::MaterialName::kGrass
99   Ветка ERaMaterialName::LINOLEUM_ON_CONCRETE
100     Возвращает vraudio::MaterialName::kLinoleumOnConcrete
101   Ветка ERaMaterialName::MARBLE
102     Возвращает vraudio::MaterialName::kMarble
103   Ветка ERaMaterialName::METAL
104     Возвращает vraudio::MaterialName::kMarble
105   Ветка ERaMaterialName::PARQUET_ONCONCRETE
106     Возвращает vraudio::MaterialName::kParquetOnConcrete
107   Ветка ERaMaterialName::PLASTER_ROUGH
108     Возвращает vraudio::MaterialName::kPlasterRough
109   Ветка ERaMaterialName::PLASTER_SMOOTH
110     Возвращает vraudio::MaterialName::kPlasterSmooth
111   Ветка ERaMaterialName::PLYWOOD_PANEL
112     Возвращает vraudio::MaterialName::kPlywoodPanel
113   Ветка ERaMaterialName::POLISHED_CONCRETE_OR_TILE
114     Возвращает vraudio::MaterialName::kPolishedConcreteOrTile
115   Ветка ERaMaterialName::SHEETROCK
116     Возвращает vraudio::MaterialName::kSheetrock
117   Ветка ERaMaterialName::WATER_OR_ICE_SURFACE
118     Возвращает vraudio::MaterialName::kWaterOrIceSurface
119   Ветка ERaMaterialName::WOOD_CEILING
120     Возвращает vraudio::MaterialName::kWoodCeiling
121   Ветка ERaMaterialName::WOOD_PANEL
122     Возвращает vraudio::MaterialName::kWoodPanel
123   Ветка ERaMaterialName::UNIFORM
124     Возвращает vraudio::MaterialName::kUniform
125   Ветка default
126     Вызывает UE_LOGF(LogResonanceAudio, Error, "Acoustic Material does not exist. Returning Transparent Material.")
127     Возвращает vraudio::MaterialName::kTransparent
```

<a id="sym-725775"></a>

## ResonanceAudio::ConvertToResonanceAudioCoordinates

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 143 · function

```
FVector ResonanceAudio::ConvertToResonanceAudioCoordinates(const FVector & UnrealVector)
```

AST · строки 143–150

```
145 Объявляет — FVector ResonanceAudioVector;
146 Записывает в ResonanceAudioVector.X значение UnrealVector.Y
147 Записывает в ResonanceAudioVector.Y значение UnrealVector.Z
148 Записывает в ResonanceAudioVector.Z значение -UnrealVector.X
149 Возвращает ResonanceAudioVector * SCALE_FACTOR
```

<a id="sym-725776"></a>

## ResonanceAudio::ConvertToResonanceAudioCoordinates

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 153 · function

```
FVector ResonanceAudio::ConvertToResonanceAudioCoordinates(const Audio::FChannelPositionInfo & ChannelPositionInfo)
```

AST · строки 153–161

```
155 Объявляет — FVector ResonanceAudioVector;
156 Записывает в ResonanceAudioVector.X значение ChannelPositionInfo.Radius * FMath::Sin(ChannelPositionInfo.Azimuth) * FMath::Cos(ChannelPositionInfo.Elevation)
157 Записывает в ResonanceAudioVector.Y значение ChannelPositionInfo.Radius * FMath::Sin(ChannelPositionInfo.Azimuth) * FMath::Sin(ChannelPositionInfo.Elevation)
158 Записывает в ResonanceAudioVector.Z значение ChannelPositionInfo.Radius * FMath::Cos(ChannelPositionInfo.Azimuth)
160 Возвращает ResonanceAudioVector * SCALE_FACTOR
```

<a id="sym-725777"></a>

## ResonanceAudio::ConvertToResonanceAudioRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.cpp, строка 163 · function

```
FQuat ResonanceAudio::ConvertToResonanceAudioRotation(const FQuat & UnrealQuat)
```

AST · строки 163–171

```
165 Объявляет — FQuat ResonanceAudioQuat;
166 Записывает в ResonanceAudioQuat.X значение -UnrealQuat.Y
167 Записывает в ResonanceAudioQuat.Y значение -UnrealQuat.Z
168 Записывает в ResonanceAudioQuat.Z значение UnrealQuat.X
169 Записывает в ResonanceAudioQuat.W значение UnrealQuat.W
170 Возвращает ResonanceAudioQuat
```

<a id="sym-725778"></a>

## ResonanceAudio::LoadResonanceAudioDynamicLibrary

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.h, строка 33 · prototype

```
void * ResonanceAudio::LoadResonanceAudioDynamicLibrary()
```

[Разбор связанной реализации](symbols-0726.md#sym-725771)

Комментарий исходника

```
Attempts to load the dynamic library pertaining to the given platform, performing some basic error checking.
Returns handle to dynamic library or nullptr on error.
```

<a id="sym-725779"></a>

## ResonanceAudio::CreateResonanceAudioApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.h, строка 36 · prototype

```
vraudio::ResonanceAudioApi * ResonanceAudio::CreateResonanceAudioApi(void * DynamicLibraryHandle,size_t NumChannels,size_t NumFrames,int SampleRate)
```

[Разбор связанной реализации](symbols-0726.md#sym-725773)

Комментарий исходника

```
Calls the CreateVrAudioApi method either from the given dynamic library or directly in the case of static linkage.
```

<a id="sym-725780"></a>

## ResonanceAudio::ConvertToResonanceMaterialName

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.h, строка 42 · prototype

```
vraudio::MaterialName ResonanceAudio::ConvertToResonanceMaterialName(ERaMaterialName UnrealMaterialName)
```

[Разбор связанной реализации](symbols-0726.md#sym-725774)

Комментарий исходника

```
Converts between Unreal enum and Resonance Audio room surface coefficient.
```

<a id="sym-725781"></a>

## ResonanceAudio::ConvertToResonanceAudioCoordinates

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.h, строка 45 · prototype

```
FVector ResonanceAudio::ConvertToResonanceAudioCoordinates(const FVector & UnrealVector)
```

[Разбор связанной реализации](symbols-0726.md#sym-725775)

Комментарий исходника

```
Converts between Unreal and Resonance Audio position coordinates.
```

<a id="sym-725782"></a>

## ResonanceAudio::ConvertToResonanceAudioCoordinates

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.h, строка 46 · prototype

```
FVector ResonanceAudio::ConvertToResonanceAudioCoordinates(const Audio::FChannelPositionInfo & ChannelPositionInfo)
```

[Разбор связанной реализации](symbols-0726.md#sym-725776)

<a id="sym-725783"></a>

## ResonanceAudio::ConvertToResonanceAudioRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioCommon.h, строка 49 · prototype

```
FQuat ResonanceAudio::ConvertToResonanceAudioRotation(const FQuat & UnrealQuat)
```

[Разбор связанной реализации](symbols-0726.md#sym-725777)

Комментарий исходника

```
Converts between Unreal and Resonance Audio rotation quaternions.
```

<a id="sym-725784"></a>

## AResonanceAudioDirectivityVisualizer::AResonanceAudioDirectivityVisualizer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioDirectivityVisualizer.cpp, строка 12 · function

```
AResonanceAudioDirectivityVisualizer::AResonanceAudioDirectivityVisualizer()
```

AST · строки 12–26

```
13 Инициализирует — : Material(nullptr) , Settings(nullptr)
17 Вызывает Super::SetActorHiddenInGame(true)
19 Ветка препроцессора — #if SUPPORTS_PROCEDURAL_MESH
20   Записывает в Mesh значение CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("VisualizationMesh"))
21   Записывает в RootComponent значение Mesh
24   Вызывает Mesh->ContainsPhysicsTriMeshData(false)
```

<a id="sym-725785"></a>

## AResonanceAudioDirectivityVisualizer::DrawPattern

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioDirectivityVisualizer.cpp, строка 28 · function

```
void AResonanceAudioDirectivityVisualizer::DrawPattern()
```

AST · строки 28–63

```
30 Вызывает Vertices.Empty()
31 Вызывает Triangles.Empty()
32 Вызывает Normals.Empty()
33 Вызывает VertexColors.Empty()
36 Объявляет — const float FINAL_SCALE = 200.0f * Settings->Scale;
37 Объявляет — const FVector NORMAL_VECTOR = FVector(0, 0, 1);
39 Цикл — for (int i = 0; i < CIRCLE_SECTIONS; ++i)
41   Объявляет — const float Angle1 = static_cast<float>(i * 2) * PI / CIRCLE_SECTIONS;
42   Объявляет — const float Angle2 = static_cast<float>((i + 1) * 2) * PI / CIRCLE_SECTIONS;
44   Объявляет — const float Gain1 = FINAL_SCALE * FMath::Pow(FMath::Abs((1.0f - Settings->Pattern) + Settings->Pattern * FMath::Cos(Angle1)), Settings->Sharpness);
45   Объявляет — const float Gain2 = FINAL_SCALE * FMath::Pow(FMath::Abs((1.0f - Settings->Pattern) + Settings->Pattern * FMath::Cos(Angle2)), Settings->Sharpness);
47   Вызывает Vertices.Add(FVector(0.0f, 0.0f, 0.0f))
48   Вызывает Vertices.Add(FVector(Gain1 * FMath::Cos(Angle1), Gain1 * FMath::Sin(Angle1), 0.0f))
49   Вызывает Vertices.Add(FVector(Gain2 * FMath::Cos(Angle2), Gain2 * FMath::Sin(Angle2), 0.0f))
51   Цикл — for (int j = 0; j < 3; ++j)
53     Вызывает Triangles.Add(3 * i + j)
54     Вызывает Normals.Add(NORMAL_VECTOR)
55     Вызывает VertexColors.Add(ResonanceAudio::ASSET_COLOR)
59 Ветка препроцессора — #if SUPPORTS_PROCEDURAL_MESH
60   Вызывает Mesh->CreateMeshSection(0, Vertices, Triangles, Normals, UV0, VertexColors, Tangents, false)
61   Вызывает Mesh->SetMaterial(0, Material)
```

<a id="sym-725786"></a>

## AResonanceAudioDirectivityVisualizer::AResonanceAudioDirectivityVisualizer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioDirectivityVisualizer.h, строка 25 · prototype

```
UE_API AResonanceAudioDirectivityVisualizer::AResonanceAudioDirectivityVisualizer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725784)

Комментарий исходника

```
Sets default values for this actor's properties.
```

<a id="sym-725787"></a>

## AResonanceAudioDirectivityVisualizer::DrawPattern

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioDirectivityVisualizer.h, строка 28 · prototype

```
UE_API void AResonanceAudioDirectivityVisualizer::DrawPattern()
```

[Разбор связанной реализации](symbols-0726.md#sym-725785)

Комментарий исходника

```
Draws given directivity pattern as a 2D mesh based on Settings.
```

<a id="sym-725788"></a>

## AResonanceAudioDirectivityVisualizer::SetSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioDirectivityVisualizer.h, строка 30 · function

```
void AResonanceAudioDirectivityVisualizer::SetSettings(UResonanceAudioSpatializationSourceSettings * InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в Settings значение InSettings
```

<a id="sym-725789"></a>

## AResonanceAudioDirectivityVisualizer::GetSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioDirectivityVisualizer.h, строка 31 · function

```
UResonanceAudioSpatializationSourceSettings * AResonanceAudioDirectivityVisualizer::GetSettings() const
```

AST · строки 31–31

```
31 Возвращает Settings
```

<a id="sym-725790"></a>

## vraudio::__anone97501640111::ComputeRt60Eyring

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 142 · function

```
float vraudio::__anone97501640111::ComputeRt60Eyring(float total_area,float mean_absorption,size_t band,float volume)
```

AST · строки 142–147

```
144 Возвращает kEyringConstant * volume / (-total_area * std::log(1.0f - mean_absorption) + 4.0f * kAirAbsorptionCoefficients[band] * volume)
```

<a id="sym-725791"></a>

## vraudio::__anone97501640111::ComputeShoeBoxSurfaceAreas

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 149 · function

```
std::vector<float> vraudio::__anone97501640111::ComputeShoeBoxSurfaceAreas(const RoomProperties & room_properties)
```

AST · строки 149–159

```
151 Объявляет — const float room_width = room_properties.dimensions[0];
152 Объявляет — const float room_height = room_properties.dimensions[1];
153 Объявляет — const float room_depth = room_properties.dimensions[2];
154 Объявляет — const float left_right_area = room_height * room_depth;
155 Объявляет — const float top_bottom_area = room_width * room_depth;
156 Объявляет — const float front_back_area = room_width * room_height;
157 Возвращает std::vector<float>{left_right_area, left_right_area, top_bottom_area, top_bottom_area, front_back_area, front_back_area}
```

<a id="sym-725792"></a>

## vraudio::__anone97501640111::GenerateReflectionCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 166 · function

```
void vraudio::__anone97501640111::GenerateReflectionCoefficients(const RoomProperties & room_properties,float * coefficients)
```

AST · строки 166–188

```
168 Вызывает DCHECK(coefficients)
171 Цикл — for (size_t surface = 0; surface < kNumRoomSurfaces; ++surface)
172   Объявляет — const size_t material_index = static_cast<size_t>(room_properties.material_names[surface]);
175   Объявляет — const auto& absorption_coefficients = kRoomMaterials[material_index].absorption_coefficients;
178   Объявляет — float average_absorption_coefficient = std::accumulate(std::begin(absorption_coefficients) + kStartingBand, std::begin(absorption_coefficients) + kStartingBand + kNumAveragingBands, 0.0f) / static_cast<float>(kNumAveragingBands);
185   Записывает в coefficients[surface] значение std::min(1.0f, std::sqrt(1.0f - average_absorption_coefficient))
```

<a id="sym-725793"></a>

## vraudio::__anone97501640111::GenerateRt60Values

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 196 · function

```
void vraudio::__anone97501640111::GenerateRt60Values(const RoomProperties & room_properties,float * rt60_values)
```

AST · строки 196–234

```
198 Вызывает DCHECK(rt60_values)
200 Объявляет — const float room_volume = room_properties.dimensions[0] * room_properties.dimensions[1] * room_properties.dimensions[2];
203 Если (room_volume < std::numeric_limits<float>::epsilon())
205   Завершает вызов без значения
209 Объявляет — const std::vector<float> all_surface_areas = ComputeShoeBoxSurfaceAreas(room_properties);
211 Объявляет — const float total_area = std::accumulate(all_surface_areas.begin(), all_surface_areas.end(), 0.0f);
213 Вызывает DCHECK_GT(total_area, 0.0f)
215 Цикл — for (size_t band = 0; band < kNumReverbOctaveBands; ++band)
217   Объявляет — float absorbing_area = 0.0f;
218   Цикл — for (size_t surface = 0; surface < kNumRoomSurfaces; ++surface)
219     Объявляет — const size_t material_index = static_cast<size_t>(room_properties.material_names[surface]);
223     Обновляет absorbing_area операцией += с kRoomMaterials[material_index].absorption_coefficients[band] * all_surface_areas[surface]
227   Вызывает DCHECK_GT(absorbing_area, 0.0f)
228   Объявляет — const float mean_absorption = std::min(absorbing_area / total_area, 1.0f);
231   Записывает в rt60_values[band] значение ComputeRt60Eyring(total_area, mean_absorption, band, room_volume)
```

<a id="sym-725794"></a>

## vraudio::__anone97501640111::ModifyRT60Values

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 238 · function

```
void vraudio::__anone97501640111::ModifyRT60Values(float brightness_modifier,float time_scaler,float * rt60_values)
```

AST · строки 238–249

```
240 Вызывает DCHECK(rt60_values)
241 Цикл — for (size_t band = 0; band < kNumReverbOctaveBands; ++band)
244   Обновляет rt60_values[band] операцией *= с (1.0f + brightness_modifier * static_cast<float>(band + 1) / static_cast<float>(kNumReverbOctaveBands)) * time_scaler
```

<a id="sym-725795"></a>

## vraudio::ComputeReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 253 · function

```
ReflectionProperties vraudio::ComputeReflectionProperties(const RoomProperties & room_properties)
```

AST · строки 253–270

```
255 Объявляет — ReflectionProperties reflection_properties;
256 Вызывает std::copy(std::begin(room_properties.position), std::end(room_properties.position), std::begin(reflection_properties.room_position))
259 Вызывает std::copy(std::begin(room_properties.rotation), std::end(room_properties.rotation), std::begin(reflection_properties.room_rotation))
262 Вызывает std::copy(std::begin(room_properties.dimensions), std::end(room_properties.dimensions), std::begin(reflection_properties.room_dimensions))
265 Записывает в reflection_properties.cutoff_frequency значение kCutoffFrequency
266 Вызывает GenerateReflectionCoefficients(room_properties, reflection_properties.coefficients)
268 Записывает в reflection_properties.gain значение room_properties.reflection_scalar
269 Возвращает reflection_properties
```

<a id="sym-725796"></a>

## vraudio::ComputeReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 272 · function

```
ReverbProperties vraudio::ComputeReverbProperties(const RoomProperties & room_properties)
```

AST · строки 272–280

```
274 Объявляет — ReverbProperties reverb_properties;
275 Вызывает GenerateRt60Values(room_properties, reverb_properties.rt60_values)
276 Вызывает ModifyRT60Values(room_properties.reverb_brightness, room_properties.reverb_time, reverb_properties.rt60_values)
278 Записывает в reverb_properties.gain значение kDefaultReverbGain * room_properties.reverb_gain
279 Возвращает reverb_properties
```

<a id="sym-725797"></a>

## vraudio::ComputeReverbPropertiesFromRT60s

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 282 · function

```
ReverbProperties vraudio::ComputeReverbPropertiesFromRT60s(const float * rt60_values,float brightness_modifier,float time_scalar,float gain_multiplier)
```

AST · строки 282–295

```
286 Вызывает DCHECK(rt60_values)
288 Объявляет — ReverbProperties reverb_properties;
289 Вызывает std::copy_n(rt60_values, kNumReverbOctaveBands, reverb_properties.rt60_values)
291 Вызывает ModifyRT60Values(brightness_modifier, time_scalar, reverb_properties.rt60_values)
293 Записывает в reverb_properties.gain значение kDefaultReverbGain * gain_multiplier
294 Возвращает reverb_properties
```

<a id="sym-725798"></a>

## vraudio::ComputeRoomEffectsGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 297 · function

```
float vraudio::ComputeRoomEffectsGain(const WorldPosition & source_position,const WorldPosition & room_position,const WorldRotation & room_rotation,const WorldPosition & room_dimensions)
```

AST · строки 297–319

```
301 Объявляет — const float room_volume = room_dimensions[0] * room_dimensions[1] * room_dimensions[2];
303 Если (room_volume < std::numeric_limits<float>::epsilon())
305   Возвращает 0.0f
309 Объявляет — WorldPosition relative_source_position;
310 Вызывает GetRelativeDirection(room_position, room_rotation, source_position, &relative_source_position)
312 Объявляет — WorldPosition closest_position_in_room;
313 Вызывает GetClosestPositionInAabb(relative_source_position, room_dimensions, &closest_position_in_room)
316 Объявляет — const float distance_to_room = 1.0f + (relative_source_position - closest_position_in_room).norm();
318 Возвращает 1.0f / (distance_to_room * distance_to_room)
```

<a id="sym-725799"></a>

## vraudio::GetRoomMaterial

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.cc, строка 321 · function

```
RoomMaterial vraudio::GetRoomMaterial(size_t material_index)
```

AST · строки 321–325

```
322 Вызывает DCHECK_LT(material_index, static_cast<size_t>(MaterialName::kNumMaterialNames))
324 Возвращает kRoomMaterials[material_index]
```

<a id="sym-725800"></a>

## vraudio::ComputeReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.h, строка 41 · prototype

```
ReflectionProperties vraudio::ComputeReflectionProperties(const RoomProperties & room_properties)
```

[Разбор связанной реализации](symbols-0726.md#sym-725795)

Комментарий исходника

```
Generates |ReflectionProperties| based on given |room_properties|.

@param room_properties Room properties.
```

<a id="sym-725801"></a>

## vraudio::ComputeReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.h, строка 47 · prototype

```
ReverbProperties vraudio::ComputeReverbProperties(const RoomProperties & room_properties)
```

[Разбор связанной реализации](symbols-0726.md#sym-725796)

Комментарий исходника

```
Generates |ReverbProperties| based on given |room_properties|.

@param room_properties Room properties.
```

<a id="sym-725802"></a>

## vraudio::ComputeReverbPropertiesFromRT60s

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.h, строка 56 · prototype

```
ReverbProperties vraudio::ComputeReverbPropertiesFromRT60s(const float * rt60_values,float brightness_modifier,float time_scalar,float gain_multiplier)
```

[Разбор связанной реализации](symbols-0726.md#sym-725797)

Комментарий исходника

```
Generates |ReverbProperties| by directly setting the RT60 values, subject
to modifications by |brightness_modifier| and |time_scaler|.

@param rt60_values RT60 values.
@param brightness_modifier Modifier adjusting the brightness of reverb.
@param time_scalar Modifier scaling the reverb time.
@param gain_multiplier Modifier scaling the reverb gain.
```

<a id="sym-725803"></a>

## vraudio::ComputeRoomEffectsGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.h, строка 71 · prototype

```
float vraudio::ComputeRoomEffectsGain(const WorldPosition & source_position,const WorldPosition & room_position,const WorldRotation & room_rotation,const WorldPosition & room_dimensions)
```

[Разбор связанной реализации](symbols-0726.md#sym-725798)

Комментарий исходника

```
Calculates the gain value for |source_position| with respect to the given
room properties. The sound level for the room effects will remain the same
inside the room, otherwise, it will decrease with a linear ramp from the
closest point on the room.

@param source_position World position of the source.
@param room_position Center position of the room.
@param room_rotation Orientation of the room.
@param room_dimensions Dimensions of the room..
@return Attenuation (gain) value in range [0.0f, 1.0f].
```

<a id="sym-725804"></a>

## vraudio::GetRoomMaterial

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_effects_utils.h, строка 79 · prototype

```
RoomMaterial vraudio::GetRoomMaterial(size_t material_index)
```

[Разбор связанной реализации](symbols-0726.md#sym-725799)

Комментарий исходника

```
Gets the room material properties from a material index.

@param material_index Index of the material.
```

<a id="sym-725805"></a>

## vraudio::RoomProperties::RoomProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/platforms/common/room_properties.h, строка 72 · function

```
vraudio::RoomProperties::RoomProperties()
```

AST · строки 72–82

```
73 Инициализирует — : position{0.0f, 0.0f, 0.0f}, rotation{0.0f, 0.0f, 0.0f, 1.0f}, dimensions{0.0f, 0.0f, 0.0f}, material_names{MaterialName::kTransparent, MaterialName::kTransparent, MaterialName::kTransparent, MaterialName::kTransparent, MaterialName::kTransparent, MaterialName::kTransparent}, reflection_scalar(1.0f), reverb_gain(1.0f), reverb_time(1.0f), reverb_brightness(0.0f)
82 Пустое тело функции.
```

<a id="sym-725806"></a>

## vraudio::AmbisonicBinauralDecoder::AmbisonicBinauralDecoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_binaural_decoder.cc, строка 25 · function

```
vraudio::AmbisonicBinauralDecoder::AmbisonicBinauralDecoder(const AudioBuffer & sh_hrirs,size_t frames_per_buffer,FftManager * fft_manager)
```

AST · строки 25–43

```
28 Инициализирует — : fft_manager_(fft_manager), freq_input_(kNumMonoChannels, NextPowTwo(frames_per_buffer) * 2), filtered_input_(kNumMonoChannels, frames_per_buffer)
31 Вызывает CHECK(fft_manager_)
32 Вызывает CHECK_NE(frames_per_buffer, 0U)
33 Объявляет — const size_t num_channels = sh_hrirs.num_channels();
34 Объявляет — const size_t filter_size = sh_hrirs.num_frames();
35 Вызывает CHECK_NE(num_channels, 0U)
36 Вызывает CHECK_NE(filter_size, 0U)
37 Вызывает sh_hrir_filters_.reserve(num_channels)
38 Цикл — for (size_t i = 0; i < num_channels; ++i)
39   Вызывает sh_hrir_filters_.emplace_back( new PartitionedFftFilter(filter_size, frames_per_buffer, fft_manager_))
41   Вызывает sh_hrir_filters_[i]->SetTimeDomainKernel(sh_hrirs[i])
```

<a id="sym-725807"></a>

## vraudio::AmbisonicBinauralDecoder::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_binaural_decoder.cc, строка 45 · function

```
void vraudio::AmbisonicBinauralDecoder::Process(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 45–78

```
48 Вызывает DCHECK(output)
49 Вызывает DCHECK_EQ(kNumStereoChannels, output->num_channels())
50 Вызывает DCHECK_EQ(input.num_frames(), output->num_frames())
51 Вызывает DCHECK_EQ(input.num_channels(), sh_hrir_filters_.size())
53 Вызывает output->Clear()
55 Объявляет — AudioBuffer::Channel* freq_input_channel = &freq_input_[0];
56 Объявляет — AudioBuffer::Channel* filtered_input_channel = &filtered_input_[0];
57 Объявляет — AudioBuffer::Channel* output_channel_0 = &(*output)[0];
58 Объявляет — AudioBuffer::Channel* output_channel_1 = &(*output)[1];
59 Цикл — for (size_t channel = 0; channel < input.num_channels(); ++channel)
60   Объявляет — const int degree = GetPeriphonicAmbisonicDegreeForChannel(channel);
61   Вызывает fft_manager_->FreqFromTimeDomain(input[channel], freq_input_channel)
62   Вызывает sh_hrir_filters_[channel]->Filter(*freq_input_channel)
63   Вызывает sh_hrir_filters_[channel]->GetFilteredSignal(filtered_input_channel)
64   Если (degree < 0)
68     Обновляет *output_channel_0 операцией += с *filtered_input_channel
69     Обновляет *output_channel_1 операцией -= с *filtered_input_channel
71   Иначе
74     Обновляет *output_channel_0 операцией += с *filtered_input_channel
75     Обновляет *output_channel_1 операцией += с *filtered_input_channel
```

<a id="sym-725808"></a>

## vraudio::AmbisonicBinauralDecoder::AmbisonicBinauralDecoder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_binaural_decoder.h, строка 44 · prototype

```
vraudio::AmbisonicBinauralDecoder::AmbisonicBinauralDecoder(const AudioBuffer & sh_hrirs,size_t frames_per_buffer,FftManager * fft_manager)
```

[Разбор связанной реализации](symbols-0726.md#sym-725806)

Комментарий исходника

```
Constructs an |AmbisonicBinauralDecoder| from an |AudioBuffer| containing
spherical harmonic representation of HRIRs. The order of spherical
harmonic-encoded HRIRs (hence the number of channels) must match the order
of the Ambisonic sound field input.

@param sh_hrirs |AudioBuffer| containing time-domain spherical harmonic
encoded symmetric HRIRs.
@param frames_per_buffer Number of frames in each input/output buffer.
@param fft_manager Pointer to a manager to perform FFT transformations.
```

<a id="sym-725809"></a>

## vraudio::AmbisonicBinauralDecoder::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_binaural_decoder.h, строка 52 · prototype

```
void vraudio::AmbisonicBinauralDecoder::Process(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725807)

Комментарий исходника

```
Processes an Ambisonic sound field input and outputs a binaurally decoded
stereo buffer.

@param input Input buffer to be processed.
@param output Pointer to a stereo output buffer.
```

<a id="sym-725810"></a>

## vraudio::AmbisonicCodec::~AmbisonicCodec

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 30 · prototype

```
vraudio::AmbisonicCodec::~AmbisonicCodec()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-725811"></a>

## vraudio::AmbisonicCodec::EncodeBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 35 · prototype

```
void vraudio::AmbisonicCodec::EncodeBuffer(const AudioBuffer & input,AudioBuffer * output)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725812"></a>

## vraudio::AmbisonicCodec::DecodeBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 41 · prototype

```
void vraudio::AmbisonicCodec::DecodeBuffer(const AudioBuffer & input,AudioBuffer * output)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725813"></a>

## vraudio::AmbisonicCodec::ambisonic_order

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 44 · prototype

```
int vraudio::AmbisonicCodec::ambisonic_order() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725814"></a>

## vraudio::AmbisonicCodec::num_angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 47 · prototype

```
size_t vraudio::AmbisonicCodec::num_angles() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725815"></a>

## vraudio::AmbisonicCodec::num_spherical_harmonics

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 50 · prototype

```
size_t vraudio::AmbisonicCodec::num_spherical_harmonics() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725816"></a>

## vraudio::AmbisonicCodec::angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 54 · prototype

```
const std::vector<SphericalAngle> & vraudio::AmbisonicCodec::angles() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725817"></a>

## vraudio::AmbisonicCodec::set_angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec.h, строка 57 · prototype

```
void vraudio::AmbisonicCodec::set_angles(const std::vector<SphericalAngle> & angles)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725818"></a>

## vraudio::AmbisonicCodecImpl::AmbisonicCodecImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 59 · prototype

```
vraudio::AmbisonicCodecImpl::AmbisonicCodecImpl(int ambisonic_order,const std::vector<SphericalAngle> & angles)
```

[Разбор связанной реализации](symbols-0726.md#sym-725831)

Комментарий исходника

```
Creates a codec with the given |ambisonic_order| and spherical |angles| to
compute encoder/decoder matrices.
```

<a id="sym-725819"></a>

## vraudio::AmbisonicCodecImpl::EncodeBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 63 · prototype

```
void vraudio::AmbisonicCodecImpl::EncodeBuffer(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725834)

Комментарий исходника

```
Implements |AmbisonicCodec|.
```

<a id="sym-725820"></a>

## vraudio::AmbisonicCodecImpl::DecodeBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 64 · prototype

```
void vraudio::AmbisonicCodecImpl::DecodeBuffer(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725835)

<a id="sym-725821"></a>

## vraudio::AmbisonicCodecImpl::ambisonic_order

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 65 · prototype

```
int vraudio::AmbisonicCodecImpl::ambisonic_order() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725838)

<a id="sym-725822"></a>

## vraudio::AmbisonicCodecImpl::num_angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 66 · prototype

```
size_t vraudio::AmbisonicCodecImpl::num_angles() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725839)

<a id="sym-725823"></a>

## vraudio::AmbisonicCodecImpl::num_spherical_harmonics

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 67 · prototype

```
size_t vraudio::AmbisonicCodecImpl::num_spherical_harmonics() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725840)

<a id="sym-725824"></a>

## vraudio::AmbisonicCodecImpl::angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 68 · prototype

```
const std::vector<SphericalAngle> & vraudio::AmbisonicCodecImpl::angles() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725841)

<a id="sym-725825"></a>

## vraudio::AmbisonicCodecImpl::set_angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 69 · prototype

```
void vraudio::AmbisonicCodecImpl::set_angles(const std::vector<SphericalAngle> & angles)
```

[Разбор связанной реализации](symbols-0726.md#sym-725842)

<a id="sym-725826"></a>

## vraudio::AmbisonicCodecImpl::Encode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 73 · prototype

```
void vraudio::AmbisonicCodecImpl::Encode(const Eigen::Ref<const Eigen::MatrixXf> decoded_vector,Eigen::Ref<Eigen::MatrixXf> encoded_vector)
```

[Разбор связанной реализации](symbols-0726.md#sym-725832)

<a id="sym-725827"></a>

## vraudio::AmbisonicCodecImpl::Decode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 78 · prototype

```
void vraudio::AmbisonicCodecImpl::Decode(const Eigen::Ref<const Eigen::MatrixXf> encoded_vector,Eigen::Ref<Eigen::MatrixXf> decoded_vector)
```

[Разбор связанной реализации](symbols-0726.md#sym-725833)

<a id="sym-725828"></a>

## vraudio::AmbisonicCodecImpl::GetEncoderMatrix

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 82 · prototype

```
const Eigen::Ref<const Eigen::MatrixXf> vraudio::AmbisonicCodecImpl::GetEncoderMatrix()
```

[Разбор связанной реализации](symbols-0726.md#sym-725836)

Комментарий исходника

```
Gets the ambisonic sound field encoder matrix.
```

<a id="sym-725829"></a>

## vraudio::AmbisonicCodecImpl::GetDecoderMatrix

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 85 · prototype

```
const Eigen::Ref<const Eigen::MatrixXf> vraudio::AmbisonicCodecImpl::GetDecoderMatrix()
```

[Разбор связанной реализации](symbols-0726.md#sym-725837)

Комментарий исходника

```
Gets the ambisonic sound field decoder matrix.
```

<a id="sym-725830"></a>

## vraudio::AmbisonicCodecImpl::UnnormalizedSphericalHarmonic

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 93 · prototype

```
float vraudio::AmbisonicCodecImpl::UnnormalizedSphericalHarmonic(int degree,int order,const SphericalAngle & angle) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725843)

Комментарий исходника

```
Returns the unnormalized spherical harmonic
Y_degree^order(azimuth, elevation).
```

<a id="sym-725831"></a>

## vraudio::AmbisonicCodecImpl::AmbisonicCodecImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 120 · function

```
vraudio::AmbisonicCodecImpl::AmbisonicCodecImpl(int ambisonic_order,const std::vector<SphericalAngle> & angles)
```

AST · строки 120–126

```
122 Инициализирует — : ambisonic_order_(ambisonic_order), alp_generator_(ambisonic_order, false, false)
124 Вызывает DCHECK_GE(ambisonic_order_, 0)
125 Вызывает set_angles(angles)
```

<a id="sym-725832"></a>

## vraudio::AmbisonicCodecImpl::Encode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 129 · function

```
void vraudio::AmbisonicCodecImpl::Encode(const Eigen::Ref<const Eigen::MatrixXf> decoded_vector,Eigen::Ref<Eigen::MatrixXf> encoded_vector)
```

AST · строки 129–133

```
132 Записывает в encoded_vector.noalias() значение GetEncoderMatrix() * decoded_vector
```

<a id="sym-725833"></a>

## vraudio::AmbisonicCodecImpl::Decode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 136 · function

```
void vraudio::AmbisonicCodecImpl::Decode(const Eigen::Ref<const Eigen::MatrixXf> encoded_vector,Eigen::Ref<Eigen::MatrixXf> decoded_vector)
```

AST · строки 136–140

```
139 Записывает в decoded_vector.noalias() значение GetDecoderMatrix() * encoded_vector
```

<a id="sym-725834"></a>

## vraudio::AmbisonicCodecImpl::EncodeBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 143 · function

```
void vraudio::AmbisonicCodecImpl::EncodeBuffer(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 143–162

```
145 Вызывает CHECK(output)
146 Вызывает CHECK_EQ(input.num_channels(), num_angles())
147 Вызывает CHECK_EQ(output->num_channels(), num_spherical_harmonics())
148 Вызывает CHECK_EQ(input.num_frames(), output->num_frames())
150 Объявляет — Eigen::Map<const Eigen::Matrix<float, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor>, Eigen::Aligned> unencoded_buffer(&input[0][0], num_angles(), output->GetChannelStride());
155 Объявляет — Eigen::Map< Eigen::Matrix<float, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor>, Eigen::Aligned> encoded_buffer(&(*output)[0][0], num_spherical_harmonics(), input.GetChannelStride());
161 Записывает в encoded_buffer.noalias() значение GetEncoderMatrix() * unencoded_buffer
```

<a id="sym-725835"></a>

## vraudio::AmbisonicCodecImpl::DecodeBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 165 · function

```
void vraudio::AmbisonicCodecImpl::DecodeBuffer(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 165–185

```
167 Вызывает CHECK(output)
168 Вызывает CHECK_EQ(input.num_channels(), num_spherical_harmonics())
169 Вызывает CHECK_EQ(output->num_channels(), num_angles())
170 Вызывает CHECK_EQ(input.num_frames(), output->num_frames())
172 Объявляет — Eigen::Map<const Eigen::Matrix<float, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor>, Eigen::Aligned> encoded_buffer(&input[0][0], num_spherical_harmonics(), input.GetChannelStride());
178 Объявляет — Eigen::Map< Eigen::Matrix<float, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor>, Eigen::Aligned> decoded_buffer(&(*output)[0][0], num_angles(), output->GetChannelStride());
184 Записывает в decoded_buffer.noalias() значение GetDecoderMatrix() * encoded_buffer
```

<a id="sym-725836"></a>

## vraudio::AmbisonicCodecImpl::GetEncoderMatrix

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 189 · function

```
const Eigen::Ref<const Eigen::MatrixXf> vraudio::AmbisonicCodecImpl::GetEncoderMatrix()
```

AST · строки 189–214

```
190 Если (encoder_matrix_invalid_)
191   Записывает в encoder_matrix_ значение EncoderMatrix( GetNumPeriphonicComponents(ambisonic_order_), angles_.size())
193   Цикл — for (int col = 0; col < encoder_matrix_.cols(); col++)
194     Объявляет — const SphericalAngle& angle = angles_[col];
195     Записывает в associated_legendre_polynomials_temp_ значение alp_generator_.Generate(std::sin(angle.elevation()))
198     Цикл — for (int degree = 0; degree <= ambisonic_order_; degree++)
199       Цикл — for (int order = -degree; order <= degree; order++)
200         Объявляет — const int row = AcnSequence(degree, order);
201         Если (row == -1)
203           Переходит к следующей итерации — continue;
205         Записывает в encoder_matrix_(row, col) значение Sn3dNormalization(degree, order) * UnnormalizedSphericalHarmonic(degree, order, angle)
211   Записывает в encoder_matrix_invalid_ значение false
213 Возвращает encoder_matrix_
```

<a id="sym-725837"></a>

## vraudio::AmbisonicCodecImpl::GetDecoderMatrix

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 218 · function

```
const Eigen::Ref<const Eigen::MatrixXf> vraudio::AmbisonicCodecImpl::GetDecoderMatrix()
```

AST · строки 218–235

```
219 Если (decoder_matrix_invalid_)
220   Записывает в decoder_matrix_ значение Pseudoinverse<Eigen::MatrixXf>(GetEncoderMatrix())
223   Объявляет — const float condition_number = static_cast<float>(GetEncoderMatrix().norm() * decoder_matrix_.norm());
225   Объявляет — const float num_rows = static_cast<float>(GetEncoderMatrix().rows());
226   Объявляет — const float num_cols = static_cast<float>(GetEncoderMatrix().cols());
227   Если (condition_number > 1.0f / (std::max(num_rows, num_cols) * kEpsilonFloat))
229     Операция — LOG(WARNING) << "Ambisonic decoding matrix is ill-conditioned. Results " << "may be inaccurate."
232   Записывает в decoder_matrix_invalid_ значение false
234 Возвращает decoder_matrix_
```

<a id="sym-725838"></a>

## vraudio::AmbisonicCodecImpl::ambisonic_order

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 238 · function

```
int vraudio::AmbisonicCodecImpl::ambisonic_order() const
```

AST · строки 238–241

```
240 Возвращает ambisonic_order_
```

<a id="sym-725839"></a>

## vraudio::AmbisonicCodecImpl::num_angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 244 · function

```
size_t vraudio::AmbisonicCodecImpl::num_angles() const
```

Возвращает результат angles_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает angles_.size()
```

<a id="sym-725840"></a>

## vraudio::AmbisonicCodecImpl::num_spherical_harmonics

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 251 · function

```
size_t vraudio::AmbisonicCodecImpl::num_spherical_harmonics() const
```

Возвращает результат GetNumPeriphonicComponents с аргументами ambisonic_order_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–255

```
254 Возвращает GetNumPeriphonicComponents(ambisonic_order_)
```

<a id="sym-725841"></a>

## vraudio::AmbisonicCodecImpl::angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 259 · function

```
const std::vector<SphericalAngle> & vraudio::AmbisonicCodecImpl::angles() const
```

AST · строки 259–261

```
260 Возвращает angles_
```

<a id="sym-725842"></a>

## vraudio::AmbisonicCodecImpl::set_angles

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 264 · function

```
void vraudio::AmbisonicCodecImpl::set_angles(const std::vector<SphericalAngle> & angles)
```

AST · строки 264–270

```
266 Вызывает CHECK_GT(angles.size(), 0)
268 Записывает в angles_ значение angles
269 Записывает в encoder_matrix_invalid_ значение decoder_matrix_invalid_ = true
```

<a id="sym-725843"></a>

## vraudio::AmbisonicCodecImpl::UnnormalizedSphericalHarmonic

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_codec_impl.h, строка 274 · function

```
float vraudio::AmbisonicCodecImpl::UnnormalizedSphericalHarmonic(int degree,int order,const SphericalAngle & angle) const
```

AST · строки 274–282

```
276 Объявляет — const float last_term = (order >= 0) ? std::cos(static_cast<float>(order) * angle.azimuth()) : std::sin(static_cast<float>(-order) * angle.azimuth());
279 Возвращает associated_legendre_polynomials_temp_[alp_generator_.GetIndex( degree, std::abs(order))] * last_term
```

<a id="sym-725844"></a>

## vraudio::__anon4af189a30111::GetEncoderTableIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 58 · function

```
size_t vraudio::__anon4af189a30111::GetEncoderTableIndex(size_t i,size_t j,size_t k,size_t width,size_t depth)
```

AST · строки 58–61

```
60 Возвращает i * width * depth + j * depth + k
```

<a id="sym-725845"></a>

## vraudio::__anon4af189a30111::GetSymmetriesTableIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 63 · function

```
size_t vraudio::__anon4af189a30111::GetSymmetriesTableIndex(size_t i,size_t j,size_t width)
```

AST · строки 63–65

```
64 Возвращает i * width + j
```

<a id="sym-725846"></a>

## vraudio::__anon4af189a30111::EnsureClampElevationIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 67 · function

```
size_t vraudio::__anon4af189a30111::EnsureClampElevationIndex(size_t InIndex,const SphericalAngle & InSourceDirection)
```

AST · строки 67–77

```
71 Если (ensureMsgf((0 <= InIndex ) && (InIndex < kNumElevations), TEXT("Out of bounds elevation index derived from elevation value %f radians"), InSourceDirection.elevation()))
73   Возвращает InIndex
76 Возвращает 0
```

<a id="sym-725847"></a>

## vraudio::__anon4af189a30111::EnsureClampAzimuthIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 79 · function

```
size_t vraudio::__anon4af189a30111::EnsureClampAzimuthIndex(size_t InIndex,const SphericalAngle & InSourceDirection)
```

AST · строки 79–89

```
83 Если (ensureMsgf((0 <= InIndex ) && (InIndex < kNumAzimuths), TEXT("Out of bound azimuth index derived from azimuth value %f radians"), InSourceDirection.azimuth()))
85   Возвращает InIndex
88 Возвращает 0
```

<a id="sym-725848"></a>

## vraudio::__anon4af189a30111::GetSpreadTableIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 91 · function

```
int vraudio::__anon4af189a30111::GetSpreadTableIndex(int ambisonic_order,float source_spread_deg)
```

AST · строки 91–98

```
94 Объявляет — const int num_unique_orders = ambisonic_order + 1;
95 Возвращает kSpreadCoeffOffsets[ambisonic_order] + num_unique_orders * (static_cast<int>(source_spread_deg) - kMinSpreads[ambisonic_order])
```

<a id="sym-725849"></a>

## vraudio::AmbisonicLookupTable::AmbisonicLookupTable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 102 · function

```
vraudio::AmbisonicLookupTable::AmbisonicLookupTable(int max_ambisonic_order)
```

AST · строки 102–112

```
103 Инициализирует — : max_ambisonic_order_(max_ambisonic_order), max_num_coeffs_in_table_( GetNumPeriphonicComponents(max_ambisonic_order_) - 1), encoder_table_(kNumAzimuths * kNumElevations * max_num_coeffs_in_table_), symmetries_table_(kNumAxes * max_num_coeffs_in_table_)
108 Вызывает DCHECK_GE(max_ambisonic_order_, 0)
109 Вызывает DCHECK_LE(max_ambisonic_order_, kMaxSupportedAmbisonicOrder)
110 Вызывает ComputeEncoderTable()
111 Вызывает ComputeSymmetriesTable()
```

<a id="sym-725850"></a>

## vraudio::AmbisonicLookupTable::GetEncodingCoeffs

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 114 · function

```
void vraudio::AmbisonicLookupTable::GetEncodingCoeffs(int ambisonic_order,const SphericalAngle & source_direction,float source_spread_deg,std::vector<float> * encoding_coeffs) const
```

AST · строки 114–188

```
118 Вызывает DCHECK_GE(ambisonic_order, 0)
119 Вызывает DCHECK_LE(ambisonic_order, kMaxSupportedAmbisonicOrder)
120 Вызывает DCHECK_GE(source_spread_deg, 0.0f)
121 Вызывает DCHECK_LE(source_spread_deg, 360.0f)
122 Вызывает DCHECK(encoding_coeffs)
125 Объявляет — const size_t num_raw_coeffs = GetNumPeriphonicComponents(ambisonic_order) - 1;
128 Вызывает DCHECK_EQ(encoding_coeffs->size(), num_raw_coeffs + 1)
129 Вызывает DCHECK_GE(source_direction.azimuth(), -kPi)
130 Вызывает DCHECK_LE(source_direction.azimuth(), kTwoPi)
131 Вызывает DCHECK_GE(source_direction.elevation(), -kHalfPi)
132 Вызывает DCHECK_LE(source_direction.elevation(), kHalfPi)
133 Объявляет — const int azimuth_deg = source_direction.azimuth() < kPi ? static_cast<int>(source_direction.azimuth() * kDegreesFromRadians) : static_cast<int>(source_direction.azimuth() * kDegreesFromRadians) - 360;
138 Объявляет — const int elevation_deg = static_cast<int>(source_direction.elevation() * kDegreesFromRadians);
141 Объявляет — const size_t abs_azimuth_deg = static_cast<size_t>(std::abs(azimuth_deg));
142 Объявляет — const size_t azimuth_idx = EnsureClampAzimuthIndex(abs_azimuth_deg > 90 ? 180 - abs_azimuth_deg : abs_azimuth_deg, source_direction);
143 Объявляет — const size_t elevation_idx = EnsureClampElevationIndex(static_cast<size_t>(std::abs(elevation_deg)), source_direction);
145 Записывает в (*encoding_coeffs)[0] значение 1.0f
146 Цикл — for (size_t raw_coeff_idx = 0; raw_coeff_idx < num_raw_coeffs; ++raw_coeff_idx)
150   Объявляет — float flip = 1.0f;
155   Если (azimuth_deg < 0)
156     Записывает в flip значение symmetries_table_[GetSymmetriesTableIndex( 0, raw_coeff_idx, max_num_coeffs_in_table_)]
159   Если (elevation_deg < 0)
160     Обновляет flip операцией *= с symmetries_table_[GetSymmetriesTableIndex( 1, raw_coeff_idx, max_num_coeffs_in_table_)]
163   Если (abs_azimuth_deg > 90)
164     Обновляет flip операцией *= с symmetries_table_[GetSymmetriesTableIndex( 2, raw_coeff_idx, max_num_coeffs_in_table_)]
167   Объявляет — const size_t encoder_table_idx = GetEncoderTableIndex(azimuth_idx, elevation_idx, raw_coeff_idx, kNumElevations, max_num_coeffs_in_table_);
170   Записывает в (*encoding_coeffs)[raw_coeff_idx + 1] значение encoder_table_[encoder_table_idx] * flip
177 Если (source_spread_deg >= kMinSpreads[ambisonic_order])
178   Объявляет — const int spread_table_idx = GetSpreadTableIndex(ambisonic_order, source_spread_deg);
180   Обновляет (*encoding_coeffs)[0] операцией *= с kSpreadCoeffs[spread_table_idx]
181   Цикл — for (size_t coeff = 1; coeff < encoding_coeffs->size(); ++coeff)
182     Объявляет — const int current_coefficient_degree = GetPeriphonicAmbisonicOrderForChannel(coeff);
184     Обновляет (*encoding_coeffs)[coeff] операцией *= с kSpreadCoeffs[spread_table_idx + current_coefficient_degree]
```

<a id="sym-725851"></a>

## vraudio::AmbisonicLookupTable::ComputeEncoderTable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 190 · function

```
void vraudio::AmbisonicLookupTable::ComputeEncoderTable()
```

AST · строки 190–225

```
193 Объявляет — AssociatedLegendrePolynomialsGenerator alp_generator( max_ambisonic_order_, /*condon_shortley_phase=*/false, /*compute_negative_order=*/false);
197 Объявляет — std::vector<float> temp_associated_legendre_polynomials;
198 Цикл — for (size_t azimuth_idx = 0; azimuth_idx < kNumAzimuths; ++azimuth_idx)
199   Цикл — for (size_t elevation_idx = 0; elevation_idx < kNumElevations; ++elevation_idx)
201     Объявляет — const SphericalAngle angle( static_cast<float>(azimuth_idx) * kRadiansFromDegrees, static_cast<float>(elevation_idx) * kRadiansFromDegrees);
204     Записывает в temp_associated_legendre_polynomials значение alp_generator.Generate(std::sin(angle.elevation()))
208     Цикл — for (int degree = 1; degree <= max_ambisonic_order_; ++degree)
209       Цикл — for (int order = -degree; order <= degree; ++order)
210         Объявляет — const size_t alp_index = alp_generator.GetIndex(degree, std::abs(order));
212         Объявляет — const float alp_value = temp_associated_legendre_polynomials[alp_index];
214         Объявляет — const size_t raw_coeff_idx = AcnSequence(degree, order) - 1;
215         Объявляет — const size_t encoder_table_idx = GetEncoderTableIndex(azimuth_idx, elevation_idx, raw_coeff_idx, kNumElevations, max_num_coeffs_in_table_);
218         Записывает в encoder_table_[encoder_table_idx] значение Sn3dNormalization(degree, order) * UnnormalizedSphericalHarmonic(alp_value, order, angle.azimuth())
```

<a id="sym-725852"></a>

## vraudio::AmbisonicLookupTable::ComputeSymmetriesTable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 227 · function

```
void vraudio::AmbisonicLookupTable::ComputeSymmetriesTable()
```

AST · строки 227–247

```
229 Цикл — for (int degree = 1; degree <= max_ambisonic_order_; ++degree)
230   Цикл — for (int order = -degree; order <= degree; ++order)
231     Объявляет — const size_t raw_coeff_idx = AcnSequence(degree, order) - 1;
233     Записывает в symmetries_table_[GetSymmetriesTableIndex(0, raw_coeff_idx, max_num_coeffs_in_table_)] значение order < 0 ? -1.0f : 1.0f
237     Записывает в symmetries_table_[GetSymmetriesTableIndex(1, raw_coeff_idx, max_num_coeffs_in_table_)] значение static_cast<float>(IntegerPow(-1, degree + order))
241     Записывает в symmetries_table_[GetSymmetriesTableIndex(2, raw_coeff_idx, max_num_coeffs_in_table_)] значение order < 0 ? static_cast<float>(-IntegerPow(-1, std::abs(order))) : static_cast<float>(IntegerPow(-1, order))
```

<a id="sym-725853"></a>

## vraudio::AmbisonicLookupTable::UnnormalizedSphericalHarmonic

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.cc, строка 249 · function

```
float vraudio::AmbisonicLookupTable::UnnormalizedSphericalHarmonic(float alp_value,int order,float azimuth_rad)
```

AST · строки 249–256

```
252 Объявляет — const float horizontal_term = (order >= 0) ? std::cos(static_cast<float>(order) * azimuth_rad) : std::sin(static_cast<float>(-order) * azimuth_rad);
255 Возвращает alp_value * horizontal_term
```

<a id="sym-725854"></a>

## vraudio::AmbisonicLookupTable::AmbisonicLookupTable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.h, строка 34 · prototype

```
vraudio::AmbisonicLookupTable::AmbisonicLookupTable(int max_ambisonic_order)
```

[Разбор связанной реализации](symbols-0726.md#sym-725849)

Комментарий исходника

```
Creates Ambisonic (AmbiX) encoder lookup table given the
|max_ambisonic_order| used by the client. AmbiX convention uses ACN channel
sequencing and SN3D normalization.
```

<a id="sym-725855"></a>

## vraudio::AmbisonicLookupTable::GetEncodingCoeffs

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.h, строка 45 · prototype

```
void vraudio::AmbisonicLookupTable::GetEncodingCoeffs(int ambisonic_order,const SphericalAngle & source_direction,float source_spread_deg,std::vector<float> * encoding_coeffs) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725850)

Комментарий исходника

```
Gets spherical harmonic encoding coefficients for a given order and
writes them to |encoding_coeffs|.

@param ambisonic_order Ambisonic order of the encoded sound source.
@param source_direction Direction of a sound source in spherical
coordinates.
@param source_spread_deg Encoded sound source angular spread in degrees.
@param encoding_coeffs Pointer to a vector of Ambisonic encoding
coefficients.
```

<a id="sym-725856"></a>

## vraudio::AmbisonicLookupTable::ComputeEncoderTable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.h, строка 53 · prototype

```
void vraudio::AmbisonicLookupTable::ComputeEncoderTable()
```

[Разбор связанной реализации](symbols-0726.md#sym-725851)

Комментарий исходника

```
Computes a lookup table of encoding coefficients for one quadrant of the
sphere.
```

<a id="sym-725857"></a>

## vraudio::AmbisonicLookupTable::ComputeSymmetriesTable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.h, строка 60 · prototype

```
void vraudio::AmbisonicLookupTable::ComputeSymmetriesTable()
```

[Разбор связанной реализации](symbols-0726.md#sym-725852)

Комментарий исходника

```
Computes a table of spherical harmonics symmetry information for all
cartesian axes. Value of 1 indicates that the current spherical harmonic is
symmetric with respect to the current axis. Value of -1 indicates that the
current spherical harmonic is anti-symmetric with respect to the current
axis.
```

<a id="sym-725858"></a>

## vraudio::AmbisonicLookupTable::UnnormalizedSphericalHarmonic

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/ambisonic_lookup_table.h, строка 70 · prototype

```
float vraudio::AmbisonicLookupTable::UnnormalizedSphericalHarmonic(float alp_value,int order,float azimuth_rad)
```

[Разбор связанной реализации](symbols-0726.md#sym-725853)

Комментарий исходника

```
Returns the unnormalized spherical harmonic coefficient:
Y_degree^order(azimuth, elevation).

@param alp_value Associated Legendre polynomial for the given degree and
order evaluated at sin elevation angle: P_degree^order(sin(elevation)).
@param order Order of the Associated Legendre polynomial.
@param azimuth_rad Azimuth angle in radians.
@return Unnormalized spherical harmonic coefficient.
```

<a id="sym-725859"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::AssociatedLegendrePolynomialsGenerator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.cc, строка 26 · function

```
vraudio::AssociatedLegendrePolynomialsGenerator::AssociatedLegendrePolynomialsGenerator(int max_degree,bool condon_shortley_phase,bool compute_negative_order)
```

AST · строки 26–32

```
28 Инициализирует — : max_degree_(max_degree), condon_shortley_phase_(condon_shortley_phase), compute_negative_order_(compute_negative_order)
31 Вызывает DCHECK_GE(max_degree_, 0)
```

<a id="sym-725860"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::Generate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.cc, строка 34 · function

```
std::vector<float> vraudio::AssociatedLegendrePolynomialsGenerator::Generate(float x) const
```

AST · строки 34–85

```
36 Объявляет — std::vector<float> values(GetNumValues());
39 Записывает в values[GetIndex(0, 0)] значение ComputeValue(0, 0, x, values)
40 Если (max_degree_ >= 1)
40   Записывает в values[GetIndex(1, 0)] значение ComputeValue(1, 0, x, values)
44 Цикл — for (int degree = 2; degree <= max_degree_; ++degree)
45   Объявляет — const int order = 0;
46   Записывает в values[GetIndex(degree, order)] значение ComputeValue(degree, order, x, values)
49 Цикл — for (int degree = 1; degree <= max_degree_; ++degree)
50   Объявляет — const int order = degree;
51   Записывает в values[GetIndex(degree, order)] значение ComputeValue(degree, order, x, values)
54 Цикл — for (int degree = 2; degree <= max_degree_; ++degree)
55   Объявляет — const int order = degree - 1;
56   Записывает в values[GetIndex(degree, order)] значение ComputeValue(degree, order, x, values)
60 Цикл — for (int degree = 3; degree <= max_degree_; ++degree)
61   Цикл — for (int order = 1; order <= degree - 2; ++order)
62     Записывает в values[GetIndex(degree, order)] значение ComputeValue(degree, order, x, values)
66 Если (compute_negative_order_)
67   Цикл — for (int degree = 1; degree <= max_degree_; ++degree)
68     Цикл — for (int order = 1; order <= degree; ++order)
69       Записывает в values[GetIndex(degree, -order)] значение ComputeValue(degree, -order, x, values)
74 Если (!condon_shortley_phase_)
75   Цикл — for (int degree = 1; degree <= max_degree_; ++degree)
76     Объявляет — const int start_order = compute_negative_order_ ? -degree : 0;
77     Цикл — for (int order = start_order; order <= degree; ++order)
79       Обновляет values[GetIndex(degree, order)] операцией *= с static_cast<float>(std::pow(-1, order))
84 Возвращает values
```

<a id="sym-725861"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::GetNumValues

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.cc, строка 87 · function

```
size_t vraudio::AssociatedLegendrePolynomialsGenerator::GetNumValues() const
```

AST · строки 87–92

```
88 Если (compute_negative_order_)
89   Возвращает (max_degree_ + 1) * (max_degree_ + 1)
90 Иначе
91   Возвращает ((max_degree_ + 1) * (max_degree_ + 2)) / 2
```

<a id="sym-725862"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::GetIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.cc, строка 94 · function

```
size_t vraudio::AssociatedLegendrePolynomialsGenerator::GetIndex(int degree,int order) const
```

AST · строки 94–108

```
96 Вызывает CheckIndexValidity(degree, order)
97 Объявляет — size_t result;
98 Объявляет — const size_t sdegree = static_cast<size_t>(degree);
99 Объявляет — const size_t sorder = static_cast<size_t>(order);
100 Если (compute_negative_order_)
101   Записывает в result значение sdegree * (sdegree + 1) + sorder
102 Иначе
103   Записывает в result значение (sdegree * (sdegree + 1)) / 2 + sorder
105 Вызывает DCHECK_GE(result, 0U)
106 Вызывает DCHECK_LT(result, GetNumValues())
107 Возвращает result
```

<a id="sym-725863"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::ComputeValue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.cc, строка 110 · function

```
float vraudio::AssociatedLegendrePolynomialsGenerator::ComputeValue(int degree,int order,float x,const std::vector<float> & values) const
```

AST · строки 110–135

```
112 Вызывает CheckIndexValidity(degree, order)
113 Если (degree == 0 && order == 0)
114   Возвращает 1
115 Иначе
115   Если (degree == 1 && order == 0)
116     Возвращает x
117   Иначе
117     Если (degree == order)
118       Возвращает std::pow(-1.0f, static_cast<float>(degree)) * DoubleFactorial(2 * degree - 1) * std::pow((1.0f - x * x), 0.5f * static_cast<float>(degree))
121     Иначе
121       Если (order == degree - 1)
122         Возвращает x * static_cast<float>(2 * degree - 1) * values[GetIndex(degree - 1, degree - 1)]
124       Иначе
124         Если (order < 0)
125           Возвращает std::pow(-1.0f, static_cast<float>(order)) * Factorial(degree + order) / Factorial(degree - order) * values[GetIndex(degree, -order)]
128         Иначе
129           Возвращает (static_cast<float>(2 * degree - 1) * x * values[GetIndex(degree - 1, order)] - static_cast<float>(degree - 1 + order) * values[GetIndex(degree - 2, order)]) / static_cast<float>(degree - order)
```

<a id="sym-725864"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::CheckIndexValidity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.cc, строка 137 · function

```
void vraudio::AssociatedLegendrePolynomialsGenerator::CheckIndexValidity(int degree,int order) const
```

AST · строки 137–147

```
139 Вызывает DCHECK_GE(degree, 0)
140 Вызывает DCHECK_LE(degree, max_degree_)
141 Если (compute_negative_order_)
142   Вызывает DCHECK_LE(-degree, order)
143 Иначе
144   Вызывает DCHECK_GE(order, 0)
146 Вызывает DCHECK_LE(order, degree)
```

<a id="sym-725865"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::AssociatedLegendrePolynomialsGenerator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.h, строка 35 · prototype

```
vraudio::AssociatedLegendrePolynomialsGenerator::AssociatedLegendrePolynomialsGenerator(int max_degree,bool condon_shortley_phase,bool compute_negative_order)
```

[Разбор связанной реализации](symbols-0726.md#sym-725859)

Комментарий исходника

```
Constructs a generator for associated Legendre polynomials (ALP).

@param max_degree The maximum ALP degree supported by this generator.
@param condon_shortley_phase Whether the Condon-Shortley phase, (-1)^order,
should be included in the polynomials generated.
@param compute_negative_order Whether this generator should compute
negative-ordered polynomials.
```

<a id="sym-725866"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::Generate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.h, строка 44 · prototype

```
std::vector<float> vraudio::AssociatedLegendrePolynomialsGenerator::Generate(float x) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725860)

Комментарий исходника

```
Generates the associated Legendre polynomials for the given |x|, returning
the computed sequence.

@param x The abscissa (the polynomials' variable).
@return Output vector of computed values.
```

<a id="sym-725867"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::GetNumValues

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.h, строка 50 · prototype

```
size_t vraudio::AssociatedLegendrePolynomialsGenerator::GetNumValues() const
```

[Разбор связанной реализации](symbols-0726.md#sym-725861)

Комментарий исходника

```
Gets the number of associated Legendre polynomials this generator produces.

@return The number of associated Legendre polynomials this generator
produces.
```

<a id="sym-725868"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::GetIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.h, строка 58 · prototype

```
size_t vraudio::AssociatedLegendrePolynomialsGenerator::GetIndex(int degree,int order) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725862)

Комментарий исходника

```
Gets the index into the output vector for the given |degree| and |order|.

@param degree The polynomial's degree.
@param order The polynomial's order.
@return The index into the vector of computed values corresponding to the
specified ALP.
```

<a id="sym-725869"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::ComputeValue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.h, строка 69 · prototype

```
float vraudio::AssociatedLegendrePolynomialsGenerator::ComputeValue(int degree,int order,float x,const std::vector<float> & values) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725863)

Комментарий исходника

```
Computes the ALP for (degree, order) the given |x| using recurrence
relations. It is assumed that the ALPs necessary for each computation are
already computed and stored in |values|.

@param degree The degree of the polynomial being computed.
@param degree The order of the polynomial being computed.
@param values The previously computed values.
@return The computed polynomial.
```

<a id="sym-725870"></a>

## vraudio::AssociatedLegendrePolynomialsGenerator::CheckIndexValidity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/associated_legendre_polynomials_generator.h, строка 76 · prototype

```
void vraudio::AssociatedLegendrePolynomialsGenerator::CheckIndexValidity(int degree,int order) const
```

[Разбор связанной реализации](symbols-0726.md#sym-725864)

Комментарий исходника

```
Checks the validity of the given index.

@param degree The polynomial's degree.
@param order The polynomial's order.
```

<a id="sym-725871"></a>

## vraudio::FoaRotator::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/foa_rotator.cc, строка 30 · function

```
bool vraudio::FoaRotator::Process(const WorldRotation & target_rotation,const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 30–78

```
33 Вызывает DCHECK(output)
34 Вызывает DCHECK_EQ(input.num_channels(), kNumFirstOrderAmbisonicChannels)
35 Вызывает DCHECK_EQ(input.num_channels(), output->num_channels())
36 Вызывает DCHECK_EQ(input.num_frames(), output->num_frames())
38 Объявляет — static const WorldRotation kIdentityRotation;
40 Если (current_rotation_.AngularDifferenceRad(kIdentityRotation) < kRotationQuantizationRad && target_rotation.AngularDifferenceRad(kIdentityRotation) < kRotationQuantizationRad)
44   Возвращает false
47 Если (current_rotation_.AngularDifferenceRad(target_rotation) < kRotationQuantizationRad)
50   Вызывает Rotate(current_rotation_, 0, input.num_frames(), input, output)
51   Возвращает true
58 Объявляет — const size_t kSlerpFrameInterval = 32;
60 Объявляет — WorldRotation slerped_rotation;
64 Цикл — for (size_t i = 0; i < input.num_frames(); i += kSlerpFrameInterval)
65   Объявляет — const size_t duration = std::min(input.num_frames() - i, kSlerpFrameInterval);
67   Объявляет — const float interpolation_factor = static_cast<float>(i + duration) / static_cast<float>(input.num_frames());
69   Записывает в slerped_rotation значение current_rotation_.slerp(interpolation_factor, target_rotation)
72   Вызывает Rotate(slerped_rotation, i, duration, input, output)
75 Записывает в current_rotation_ значение target_rotation
77 Возвращает true
```

<a id="sym-725872"></a>

## vraudio::FoaRotator::Rotate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/foa_rotator.cc, строка 80 · function

```
void vraudio::FoaRotator::Rotate(const WorldRotation & target_rotation,size_t start_location,size_t duration,const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 80–115

```
84 Объявляет — const AudioBuffer::Channel& input_channel_audio_space_w = input[0];
85 Объявляет — const AudioBuffer::Channel& input_channel_audio_space_y = input[1];
86 Объявляет — const AudioBuffer::Channel& input_channel_audio_space_z = input[2];
87 Объявляет — const AudioBuffer::Channel& input_channel_audio_space_x = input[3];
88 Объявляет — AudioBuffer::Channel* output_channel_audio_space_w = &(*output)[0];
89 Объявляет — AudioBuffer::Channel* output_channel_audio_space_y = &(*output)[1];
90 Объявляет — AudioBuffer::Channel* output_channel_audio_space_z = &(*output)[2];
91 Объявляет — AudioBuffer::Channel* output_channel_audio_space_x = &(*output)[3];
93 Цикл — for (size_t frame = start_location; frame < start_location + duration; ++frame)
96   Записывает в temp_audio_position_(0) значение input_channel_audio_space_x[frame]
97   Записывает в temp_audio_position_(1) значение input_channel_audio_space_y[frame]
98   Записывает в temp_audio_position_(2) значение input_channel_audio_space_z[frame]
99   Вызывает ConvertWorldFromAudioPosition(temp_audio_position_, &temp_world_position_)
101   Записывает в temp_rotated_world_position_ значение target_rotation * temp_world_position_
103   Вызывает ConvertAudioFromWorldPosition(temp_rotated_world_position_, &temp_rotated_audio_position_)
105   Записывает в (*output_channel_audio_space_x)[frame] значение temp_rotated_audio_position_(0)
107   Записывает в (*output_channel_audio_space_y)[frame] значение temp_rotated_audio_position_(1)
109   Записывает в (*output_channel_audio_space_z)[frame] значение temp_rotated_audio_position_(2)
113 Вызывает std::copy_n(&input_channel_audio_space_w[start_location], duration, &(*output_channel_audio_space_w)[start_location])
```

<a id="sym-725873"></a>

## vraudio::FoaRotator::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/foa_rotator.h, строка 33 · prototype

```
bool vraudio::FoaRotator::Process(const WorldRotation & target_rotation,const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725871)

Комментарий исходника

```
@param target_rotation Target rotation to be applied to the input buffer.
@param input First order soundfield input buffer to be rotated.
@param output Pointer to output buffer.
@return True if rotation has been applied.
```

<a id="sym-725874"></a>

## vraudio::FoaRotator::Rotate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/foa_rotator.h, строка 45 · prototype

```
void vraudio::FoaRotator::Rotate(const WorldRotation & target_rotation,size_t start_location,size_t duration,const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725872)

Комментарий исходника

```
Method which rotates a specified chunk of data in the AudioBuffer.

@param target_rotation Target rotation to be applied to the soundfield.
@param start_location Sample index in the soundfield where the rotation
should begin.
@param duration Number of samples in soundfield to be rotated.
@param input First order soundfield input buffer to be rotated.
@param output Pointer to output buffer.
```

<a id="sym-725875"></a>

## vraudio::__anon6059fc500111::KroneckerDelta

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 46 · function

```
float vraudio::__anon6059fc500111::KroneckerDelta(int i,int j)
```

AST · строки 46–46

```
46 Возвращает (i == j) ? 1.0f : 0.0f
```

<a id="sym-725876"></a>

## vraudio::__anon6059fc500111::GetCenteredElement

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 54 · function

```
float vraudio::__anon6059fc500111::GetCenteredElement(const Eigen::MatrixXf & r,int i,int j)
```

AST · строки 54–59

```
57 Объявляет — const int offset = (static_cast<int>(r.rows()) - 1) / 2;
58 Возвращает r(i + offset, j + offset)
```

<a id="sym-725877"></a>

## vraudio::__anon6059fc500111::P

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 64 · function

```
float vraudio::__anon6059fc500111::P(int i,int a,int b,int l,const std::vector<Eigen::MatrixXf> & r)
```

AST · строки 64–78

```
65 Если (b == l)
66   Возвращает GetCenteredElement(r[1], i, 1) * GetCenteredElement(r[l - 1], a, l - 1) - GetCenteredElement(r[1], i, -1) * GetCenteredElement(r[l - 1], a, -l + 1)
70 Иначе
70   Если (b == -l)
71     Возвращает GetCenteredElement(r[1], i, 1) * GetCenteredElement(r[l - 1], a, -l + 1) + GetCenteredElement(r[1], i, -1) * GetCenteredElement(r[l - 1], a, l - 1)
75   Иначе
76     Возвращает GetCenteredElement(r[1], i, 0) * GetCenteredElement(r[l - 1], a, b)
```

<a id="sym-725878"></a>

## vraudio::__anon6059fc500111::U

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 86 · function

```
float vraudio::__anon6059fc500111::U(int m,int n,int l,const std::vector<Eigen::MatrixXf> & r)
```

Возвращает результат P с аргументами 0, m, n, l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–90

```
89 Возвращает P(0, m, n, l, r)
```

<a id="sym-725879"></a>

## vraudio::__anon6059fc500111::V

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 92 · function

```
float vraudio::__anon6059fc500111::V(int m,int n,int l,const std::vector<Eigen::MatrixXf> & r)
```

AST · строки 92–109

```
93 Если (m == 0)
94   Возвращает P(1, 1, n, l, r) + P(-1, -1, n, l, r)
95 Иначе
95   Если (m > 0)
96     Объявляет — const float d = KroneckerDelta(m, 1);
97     Возвращает P(1, m - 1, n, l, r) * std::sqrt(1 + d) - P(-1, -m + 1, n, l, r) * (1 - d)
99   Иначе
105     Объявляет — const float d = KroneckerDelta(m, -1);
106     Возвращает P(1, m + 1, n, l, r) * (1 - d) + P(-1, -m - 1, n, l, r) * std::sqrt(1 + d)
```

<a id="sym-725880"></a>

## vraudio::__anon6059fc500111::W

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 111 · function

```
float vraudio::__anon6059fc500111::W(int m,int n,int l,const std::vector<Eigen::MatrixXf> & r)
```

AST · строки 111–120

```
112 Если (m == 0)
114   Возвращает 0.0f
115 Иначе
115   Если (m > 0)
116     Возвращает P(1, m + 1, n, l, r) + P(-1, -m - 1, n, l, r)
117   Иначе
118     Возвращает P(1, m - 1, n, l, r) - P(-1, -m + 1, n, l, r)
```

<a id="sym-725881"></a>

## vraudio::__anon6059fc500111::ComputeUVWCoeff

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 124 · function

```
void vraudio::__anon6059fc500111::ComputeUVWCoeff(int m,int n,int l,float * u,float * v,float * w)
```

AST · строки 124–139

```
125 Объявляет — const float d = KroneckerDelta(m, 0);
126 Объявляет — const float denom = (abs(n) == l ? static_cast<float>(2 * l * (2 * l - 1)) : static_cast<float>((l + n) * (l - n)));
128 Объявляет — const float one_over_denom = 1.0f / denom;
130 Записывает в *u значение std::sqrt(static_cast<float>((l + m) * (l - m)) * one_over_denom)
131 Записывает в *v значение 0.5f * std::sqrt((1.0f + d) * static_cast<float>(l + abs(m) - 1) * (static_cast<float>(l + abs(m))) * one_over_denom) * (1.0f - 2.0f * d)
135 Записывает в *w значение -0.5f * std::sqrt(static_cast<float>(l - abs(m) - 1) * (static_cast<float>(l - abs(m))) * one_over_denom) * (1.0f - d)
```

<a id="sym-725882"></a>

## vraudio::__anon6059fc500111::ComputeBandRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 148 · function

```
void vraudio::__anon6059fc500111::ComputeBandRotation(int l,std::vector<Eigen::MatrixXf> * rotations)
```

AST · строки 148–167

```
151 Объявляет — Eigen::MatrixXf rotation(2 * l + 1, 2 * l + 1);
152 Цикл — for (int m = -l; m <= l; ++m)
153   Цикл — for (int n = -l; n <= l; ++n)
154     Объявляет — float u, v, w;
155     Вызывает ComputeUVWCoeff(m, n, l, &u, &v, &w)
159     Если (std::abs(u) > 0.0f)
159       Обновляет u операцией *= с U(m, n, l, *rotations)
160     Если (std::abs(v) > 0.0f)
160       Обновляет v операцией *= с V(m, n, l, *rotations)
161     Если (std::abs(w) > 0.0f)
161       Обновляет w операцией *= с W(m, n, l, *rotations)
163     Записывает в rotation(m + l, n + l) значение (u + v + w)
166 Записывает в (*rotations)[l] значение rotation
```

<a id="sym-725883"></a>

## vraudio::HoaRotator::HoaRotator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 171 · function

```
vraudio::HoaRotator::HoaRotator(int ambisonic_order)
```

AST · строки 171–193

```
172 Инициализирует — : ambisonic_order_(ambisonic_order), rotation_matrices_(ambisonic_order_ + 1), rotation_matrix_( static_cast<int>(GetNumPeriphonicComponents(ambisonic_order)), static_cast<int>(GetNumPeriphonicComponents(ambisonic_order)))
177 Вызывает DCHECK_GE(ambisonic_order_, 2)
181 Объявляет — Eigen::MatrixXf r(1, 1);
182 Записывает в r(0, 0) значение 1.0f
183 Записывает в rotation_matrices_[0] значение r
186 Цикл — for (int l = 1; l <= ambisonic_order_; ++l)
187   Объявляет — const size_t submatrix_size = GetNumNthOrderPeriphonicComponents(l);
188   Вызывает r.resize(submatrix_size, submatrix_size)
189   Записывает в rotation_matrices_[l] значение r.setIdentity()
192 Вызывает rotation_matrix_.setIdentity()
```

<a id="sym-725884"></a>

## vraudio::HoaRotator::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 195 · function

```
bool vraudio::HoaRotator::Process(const WorldRotation & target_rotation,const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 195–259

```
198 Вызывает DCHECK(output)
199 Вызывает DCHECK_EQ(input.num_channels(), GetNumPeriphonicComponents(ambisonic_order_))
200 Вызывает DCHECK_EQ(input.num_channels(), output->num_channels())
201 Вызывает DCHECK_EQ(input.num_frames(), output->num_frames())
203 Объявляет — static const WorldRotation kIdentityRotation;
205 Если (current_rotation_.AngularDifferenceRad(kIdentityRotation) < kRotationQuantizationRad && target_rotation.AngularDifferenceRad(kIdentityRotation) < kRotationQuantizationRad)
209   Возвращает false
212 Объявляет — const size_t channel_stride = input.GetChannelStride();
214 Операция — typedef Eigen::Matrix<float, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> RowMajorMatrixf;
217 Объявляет — const Eigen::Map<const RowMajorMatrixf, Eigen::Aligned, Eigen::OuterStride<>> input_matrix(input[0].begin(), static_cast<int>(input.num_channels()), static_cast<int>(input.num_frames()), Eigen::OuterStride<>(static_cast<int>(channel_stride)));
222 Объявляет — Eigen::Map<RowMajorMatrixf, Eigen::Aligned, Eigen::OuterStride<>> output_matrix((*output)[0].begin(), static_cast<int>(input.num_channels()), static_cast<int>(input.num_frames()), Eigen::OuterStride<>(static_cast<int>(channel_stride)));
228 Если (current_rotation_.AngularDifferenceRad(target_rotation) < kRotationQuantizationRad)
230   Записывает в output_matrix значение rotation_matrix_ * input_matrix
231   Возвращает true
238 Объявляет — const size_t kSlerpFrameInterval = 32;
240 Объявляет — WorldRotation slerped_rotation;
244 Цикл — for (size_t i = 0; i < input.num_frames(); i += kSlerpFrameInterval)
245   Объявляет — const size_t duration = std::min(input.num_frames() - i, kSlerpFrameInterval);
247   Объявляет — const float interpolation_factor = static_cast<float>(i + duration) / static_cast<float>(input.num_frames());
249   Вызывает UpdateRotationMatrix( current_rotation_.slerp(interpolation_factor, target_rotation))
251   Записывает в output_matrix.block(0 /* first channel */, i, output->num_channels(), duration) значение rotation_matrix_ * input_matrix.block(0 /* first channel */, i, input.num_channels(), duration)
256 Записывает в current_rotation_ значение target_rotation
258 Возвращает true
```

<a id="sym-725885"></a>

## vraudio::HoaRotator::UpdateRotationMatrix

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.cc, строка 261 · function

```
void vraudio::HoaRotator::UpdateRotationMatrix(const WorldRotation & rotation)
```

AST · строки 261–306

```
268 Объявляет — AudioRotation rotation_audio_space;
269 Вызывает ConvertAudioFromWorldRotation(rotation, &rotation_audio_space)
270 Записывает в rotation_matrices_[1] значение rotation_audio_space.toRotationMatrix()
271 Записывает в rotation_matrix_.block(1, 1, 3, 3) значение rotation_matrices_[1]
297 Цикл — for (int current_order = 2; current_order <= ambisonic_order_; ++current_order)
299   Вызывает ComputeBandRotation(current_order, &rotation_matrices_)
300   Объявляет — const int index = current_order * current_order;
301   Объявляет — const int size = static_cast<int>(GetNumNthOrderPeriphonicComponents(current_order));
303   Записывает в rotation_matrix_.block(index, index, size, size) значение rotation_matrices_[current_order]
```

<a id="sym-725886"></a>

## vraudio::HoaRotator::HoaRotator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.h, строка 36 · prototype

```
vraudio::HoaRotator::HoaRotator(int ambisonic_order)
```

[Разбор связанной реализации](symbols-0726.md#sym-725883)

Комментарий исходника

```
Constructs a sound field rotator of an arbitrary ambisonic order.

@param ambisonic_order Order of ambisonic sound field.
```

<a id="sym-725887"></a>

## vraudio::HoaRotator::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.h, строка 45 · prototype

```
bool vraudio::HoaRotator::Process(const WorldRotation & target_rotation,const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725884)

Комментарий исходника

```
Performs a smooth inplace rotation of a sound field buffer from
|current_rotation_| to |target_rotation|.

@param target_rotation Target rotation to be applied to the input buffer.
@param input Higher order sound field input buffer to be rotated.
@param output Pointer to output buffer.
@return True if rotation has been applied.
```

<a id="sym-725888"></a>

## vraudio::HoaRotator::UpdateRotationMatrix

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/hoa_rotator.h, строка 52 · prototype

```
void vraudio::HoaRotator::UpdateRotationMatrix(const WorldRotation & rotation)
```

[Разбор связанной реализации](symbols-0726.md#sym-725885)

Комментарий исходника

```
Updates the rotation matrix with using supplied WorldRotation.

@param rotation World rotation.
```

<a id="sym-725889"></a>

## vraudio::StereoFromSoundfield

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/stereo_from_soundfield_converter.cc, строка 30 · function

```
void vraudio::StereoFromSoundfield(const AudioBuffer & soundfield_input,AudioBuffer * stereo_output)
```

AST · строки 30–50

```
32 Вызывает DCHECK(stereo_output)
33 Вызывает DCHECK_EQ(kNumStereoChannels, stereo_output->num_channels())
34 Вызывает DCHECK_EQ(soundfield_input.num_frames(), stereo_output->num_frames())
35 Вызывает DCHECK_GE(soundfield_input.num_channels(), kNumFirstOrderAmbisonicChannels)
36 Объявляет — const AudioBuffer::Channel& channel_audio_space_w = soundfield_input[0];
37 Объявляет — const AudioBuffer::Channel& channel_audio_space_y = soundfield_input[1];
38 Объявляет — AudioBuffer::Channel* left_channel_output = &(*stereo_output)[0];
39 Объявляет — AudioBuffer::Channel* right_channel_output = &(*stereo_output)[1];
41 Записывает в *left_channel_output значение channel_audio_space_w
42 Обновляет *left_channel_output операцией += с channel_audio_space_y
43 Вызывает ConstantGain(0 /* no offset */, kMidSideChannelGain, *left_channel_output, left_channel_output, false /* accumulate_output */)
46 Записывает в *right_channel_output значение channel_audio_space_w
47 Обновляет *right_channel_output операцией -= с channel_audio_space_y
48 Вызывает ConstantGain(0 /* no offset */, kMidSideChannelGain, *right_channel_output, right_channel_output, false /* accumulate_output */)
```

<a id="sym-725890"></a>

## vraudio::StereoFromSoundfield

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/stereo_from_soundfield_converter.h, строка 30 · prototype

```
void vraudio::StereoFromSoundfield(const AudioBuffer & soundfield_input,AudioBuffer * stereo_output)
```

[Разбор связанной реализации](symbols-0726.md#sym-725889)

Комментарий исходника

```
Performs Ambisonic to stereo decode by performing Mid-Side (M-S) matrixing.
Soundfield format assumed is Ambix (ACN/SN3D). Only first order channels
are used for the stereo decode.

@param soundfield_input Soundfield of arbitrary order.
@param stereo_output Pointer to stereo output buffer.
```

<a id="sym-725891"></a>

## vraudio::AcnSequence

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 29 · function

```
int vraudio::AcnSequence(int degree,int order)
```

AST · строки 29–35

```
30 Вызывает DCHECK_GE(degree, 0)
31 Вызывает DCHECK_LE(-degree, order)
32 Вызывает DCHECK_LE(order, degree)
34 Возвращает degree * degree + degree + order
```

<a id="sym-725892"></a>

## vraudio::Sn3dNormalization

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 39 · function

```
float vraudio::Sn3dNormalization(int degree,int order)
```

AST · строки 39–46

```
40 Вызывает DCHECK_GE(degree, 0)
41 Вызывает DCHECK_LE(-degree, order)
42 Вызывает DCHECK_LE(order, degree)
43 Возвращает std::sqrt((2.0f - ((order == 0) ? 1.0f : 0.0f)) * Factorial(degree - std::abs(order)) / Factorial(degree + std::abs(order)))
```

<a id="sym-725893"></a>

## vraudio::GetNumPeriphonicComponents

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 59 · function

```
size_t vraudio::GetNumPeriphonicComponents(int ambisonic_order)
```

AST · строки 59–62

```
60 Объявляет — const size_t sambisonic_order = static_cast<size_t>(ambisonic_order);
61 Возвращает (sambisonic_order + 1) * (sambisonic_order + 1)
```

<a id="sym-725894"></a>

## vraudio::GetNumNthOrderPeriphonicComponents

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 67 · function

```
size_t vraudio::GetNumNthOrderPeriphonicComponents(int ambisonic_order)
```

AST · строки 67–71

```
68 Если (ambisonic_order == 0)
68   Возвращает 1
69 Возвращает static_cast<size_t>(GetNumPeriphonicComponents(ambisonic_order) - GetNumPeriphonicComponents(ambisonic_order - 1))
```

<a id="sym-725895"></a>

## vraudio::GetPeriphonicAmbisonicOrder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 75 · function

```
int vraudio::GetPeriphonicAmbisonicOrder(size_t num_components)
```

AST · строки 75–82

```
76 Вызывает DCHECK_GT(num_components, 0)
77 Объявляет — const int ambisonic_order = static_cast<int>(std::sqrt(num_components)) - 1;
79 Вызывает DCHECK_EQ((ambisonic_order + 1) * (ambisonic_order + 1), static_cast<int>(num_components))
81 Возвращает ambisonic_order
```

<a id="sym-725896"></a>

## vraudio::GetPeriphonicAmbisonicOrderForChannel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 92 · function

```
int vraudio::GetPeriphonicAmbisonicOrderForChannel(size_t channel)
```

AST · строки 92–94

```
93 Возвращает static_cast<int>(sqrtf(static_cast<float>(channel)))
```

<a id="sym-725897"></a>

## vraudio::GetPeriphonicAmbisonicDegreeForChannel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 103 · function

```
int vraudio::GetPeriphonicAmbisonicDegreeForChannel(size_t channel)
```

AST · строки 103–106

```
104 Объявляет — const int order = GetPeriphonicAmbisonicOrderForChannel(channel);
105 Возвращает static_cast<int>(channel) - order * (order + 1)
```

<a id="sym-725898"></a>

## vraudio::IsValidAmbisonicOrder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/ambisonics/utils.h, строка 110 · function

```
bool vraudio::IsValidAmbisonicOrder(size_t num_channels)
```

AST · строки 110–117

```
111 Если (num_channels == 0)
112   Возвращает false
115 Объявляет — const size_t sqrt_num_channels = static_cast<size_t>(std::sqrt(num_channels));
116 Возвращает num_channels == sqrt_num_channels * sqrt_num_channels
```

<a id="sym-725899"></a>

## vraudio::BinauralSurroundRenderer::Create

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.cc, строка 24 · function

```
BinauralSurroundRenderer * vraudio::BinauralSurroundRenderer::Create(size_t frames_per_buffer,int sample_rate_hz,SurroundFormat surround_format)
```

AST · строки 24–33

```
27 Объявляет — std::unique_ptr<BinauralSurroundRendererImpl> renderer( new BinauralSurroundRendererImpl(frames_per_buffer, sample_rate_hz));
29 Если (!renderer->Init(surround_format))
30   Возвращает nullptr
32 Возвращает renderer.release()
```

<a id="sym-725900"></a>

## vraudio::BinauralSurroundRenderer::~BinauralSurroundRenderer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 109 · prototype

```
vraudio::BinauralSurroundRenderer::~BinauralSurroundRenderer()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-725901"></a>

## vraudio::BinauralSurroundRenderer::Create

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 119 · prototype

```
BinauralSurroundRenderer * vraudio::BinauralSurroundRenderer::Create(size_t frames_per_buffer,int sample_rate_hz,SurroundFormat surround_format)
```

[Разбор связанной реализации](symbols-0726.md#sym-725899)

Комментарий исходника

```
Factory method to create a |BinauralSurroundRenderer| instance. Caller must
take ownership of returned instance and destroy it via operator delete.

@param frames_per_buffer Number of frames in output buffer.
@param sample_rate_hz Sample rate of audio buffers.
@param surround_format Input surround sound format.
@param return |BinauralSurroundRenderer| instance, nullptr if creation
fails.
```

<a id="sym-725902"></a>

## vraudio::BinauralSurroundRenderer::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 130 · prototype

```
void vraudio::BinauralSurroundRenderer::SetStereoSpeakerMode(bool enabled)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725903"></a>

## vraudio::BinauralSurroundRenderer::GetNumAvailableFramesInInputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 135 · prototype

```
size_t vraudio::BinauralSurroundRenderer::GetNumAvailableFramesInInputBuffer() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725904"></a>

## vraudio::BinauralSurroundRenderer::AddInterleavedInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 148 · prototype

```
size_t vraudio::BinauralSurroundRenderer::AddInterleavedInput(const int16 * input_buffer_ptr,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725905"></a>

## vraudio::BinauralSurroundRenderer::AddInterleavedInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 163 · prototype

```
size_t vraudio::BinauralSurroundRenderer::AddInterleavedInput(const float * input_buffer_ptr,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725906"></a>

## vraudio::BinauralSurroundRenderer::AddPlanarInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 178 · prototype

```
size_t vraudio::BinauralSurroundRenderer::AddPlanarInput(const int16 * const * input_buffer_ptrs,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725907"></a>

## vraudio::BinauralSurroundRenderer::AddPlanarInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 192 · prototype

```
size_t vraudio::BinauralSurroundRenderer::AddPlanarInput(const float * const * input_buffer_ptrs,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725908"></a>

## vraudio::BinauralSurroundRenderer::GetAvailableFramesInStereoOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 198 · prototype

```
size_t vraudio::BinauralSurroundRenderer::GetAvailableFramesInStereoOutputBuffer() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725909"></a>

## vraudio::BinauralSurroundRenderer::GetInterleavedStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 205 · prototype

```
size_t vraudio::BinauralSurroundRenderer::GetInterleavedStereoOutput(int16 * output_buffer_ptr,size_t num_frames)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725910"></a>

## vraudio::BinauralSurroundRenderer::GetInterleavedStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 213 · prototype

```
size_t vraudio::BinauralSurroundRenderer::GetInterleavedStereoOutput(float * output_buffer_ptr,size_t num_frames)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725911"></a>

## vraudio::BinauralSurroundRenderer::GetPlanarStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 221 · prototype

```
size_t vraudio::BinauralSurroundRenderer::GetPlanarStereoOutput(int16 ** output_buffer_ptrs,size_t num_frames)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725912"></a>

## vraudio::BinauralSurroundRenderer::GetPlanarStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 229 · prototype

```
size_t vraudio::BinauralSurroundRenderer::GetPlanarStereoOutput(float ** output_buffer_ptrs,size_t num_frames)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725913"></a>

## vraudio::BinauralSurroundRenderer::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 234 · prototype

```
void vraudio::BinauralSurroundRenderer::Clear()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725914"></a>

## vraudio::BinauralSurroundRenderer::TriggerProcessing

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 242 · prototype

```
bool vraudio::BinauralSurroundRenderer::TriggerProcessing()
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725915"></a>

## vraudio::BinauralSurroundRenderer::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/binaural_surround_renderer.h, строка 250 · prototype

```
void vraudio::BinauralSurroundRenderer::SetHeadRotation(float w,float x,float y,float z)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725916"></a>

## vraudio::CreateResonanceAudioApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.cc, строка 24 · function

```
EXPORT_API ResonanceAudioApi * vraudio::CreateResonanceAudioApi(size_t num_channels,size_t frames_per_buffer,int sample_rate_hz)
```

Границы Ctags · строки 24–28

```
26 Возвращает new ResonanceAudioApiImpl(num_channels, frames_per_buffer, sample_rate_hz)
```

<a id="sym-725917"></a>

## vraudio::ReflectionProperties::ReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 75 · function

```
vraudio::ReflectionProperties::ReflectionProperties()
```

AST · строки 75–81

```
76 Инициализирует — : room_position{0.0f, 0.0f, 0.0f}, room_rotation{0.0f, 0.0f, 0.0f, 1.0f}, room_dimensions{0.0f, 0.0f, 0.0f}, cutoff_frequency(0.0f), coefficients{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f}, gain(0.0f)
81 Пустое тело функции.
```

<a id="sym-725918"></a>

## vraudio::ReverbProperties::ReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 113 · function

```
vraudio::ReverbProperties::ReverbProperties()
```

AST · строки 113–115

```
114 Инициализирует — : rt60_values{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f}, gain(0.0f)
115 Пустое тело функции.
```

<a id="sym-725919"></a>

## vraudio::CreateResonanceAudioApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 133 · prototype

```
EXPORT_API ResonanceAudioApi * vraudio::CreateResonanceAudioApi(size_t num_channels,size_t frames_per_buffer,int sample_rate_hz)
```

[Разбор связанной реализации](symbols-0726.md#sym-725916)

Комментарий исходника

```
Factory method to create a |ResonanceAudioApi| instance. Caller must
take ownership of returned instance and destroy it via operator delete.

@param num_channels Number of channels of audio output.
@param frames_per_buffer Number of frames per buffer.
@param sample_rate_hz System sample rate.
```

<a id="sym-725920"></a>

## vraudio::ResonanceAudioApi::~ResonanceAudioApi

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 151 · prototype

```
vraudio::ResonanceAudioApi::~ResonanceAudioApi()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-725921"></a>

## vraudio::ResonanceAudioApi::FillInterleavedOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 159 · prototype

```
bool vraudio::ResonanceAudioApi::FillInterleavedOutputBuffer(size_t num_channels,size_t num_frames,float * buffer_ptr)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725922"></a>

## vraudio::ResonanceAudioApi::FillInterleavedOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 169 · prototype

```
bool vraudio::ResonanceAudioApi::FillInterleavedOutputBuffer(size_t num_channels,size_t num_frames,int16 * buffer_ptr)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725923"></a>

## vraudio::ResonanceAudioApi::FillPlanarOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 180 · prototype

```
bool vraudio::ResonanceAudioApi::FillPlanarOutputBuffer(size_t num_channels,size_t num_frames,float * const * buffer_ptr)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725924"></a>

## vraudio::ResonanceAudioApi::FillPlanarOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 190 · prototype

```
bool vraudio::ResonanceAudioApi::FillPlanarOutputBuffer(size_t num_channels,size_t num_frames,int16 * const * buffer_ptr)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725925"></a>

## vraudio::ResonanceAudioApi::SetHeadPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 198 · prototype

```
void vraudio::ResonanceAudioApi::SetHeadPosition(float x,float y,float z)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725926"></a>

## vraudio::ResonanceAudioApi::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 206 · prototype

```
void vraudio::ResonanceAudioApi::SetHeadRotation(float x,float y,float z,float w)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725927"></a>

## vraudio::ResonanceAudioApi::SetPrimaryVolume

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 212 · prototype

```
void vraudio::ResonanceAudioApi::SetPrimaryVolume(float volume)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725928"></a>

## vraudio::ResonanceAudioApi::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 223 · prototype

```
void vraudio::ResonanceAudioApi::SetStereoSpeakerMode(bool enabled)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725929"></a>

## vraudio::ResonanceAudioApi::CreateAmbisonicSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 229 · prototype

```
SourceId vraudio::ResonanceAudioApi::CreateAmbisonicSource(size_t num_channels)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725930"></a>

## vraudio::ResonanceAudioApi::CreateStereoSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 236 · prototype

```
SourceId vraudio::ResonanceAudioApi::CreateStereoSource(size_t num_channels)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725931"></a>

## vraudio::ResonanceAudioApi::CreateSoundObjectSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 242 · prototype

```
SourceId vraudio::ResonanceAudioApi::CreateSoundObjectSource(RenderingMode rendering_mode)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725932"></a>

## vraudio::ResonanceAudioApi::DestroySource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 247 · prototype

```
void vraudio::ResonanceAudioApi::DestroySource(SourceId id)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725933"></a>

## vraudio::ResonanceAudioApi::SetInterleavedBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 255 · prototype

```
void vraudio::ResonanceAudioApi::SetInterleavedBuffer(SourceId source_id,const float * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725934"></a>

## vraudio::ResonanceAudioApi::SetInterleavedBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 265 · prototype

```
void vraudio::ResonanceAudioApi::SetInterleavedBuffer(SourceId source_id,const int16 * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725935"></a>

## vraudio::ResonanceAudioApi::SetPlanarBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 276 · prototype

```
void vraudio::ResonanceAudioApi::SetPlanarBuffer(SourceId source_id,const float * const * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725936"></a>

## vraudio::ResonanceAudioApi::SetPlanarBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 287 · prototype

```
void vraudio::ResonanceAudioApi::SetPlanarBuffer(SourceId source_id,const int16 * const * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725937"></a>

## vraudio::ResonanceAudioApi::SetSourceDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 297 · prototype

```
void vraudio::ResonanceAudioApi::SetSourceDistanceAttenuation(SourceId source_id,float distance_attenuation)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725938"></a>

## vraudio::ResonanceAudioApi::SetSourceDistanceModel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 308 · prototype

```
void vraudio::ResonanceAudioApi::SetSourceDistanceModel(SourceId source_id,DistanceRolloffModel rolloff,float min_distance,float max_distance)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725939"></a>

## vraudio::ResonanceAudioApi::SetSourcePosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 321 · prototype

```
void vraudio::ResonanceAudioApi::SetSourcePosition(SourceId source_id,float x,float y,float z)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725940"></a>

## vraudio::ResonanceAudioApi::SetSourceRoomEffectsGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 329 · prototype

```
void vraudio::ResonanceAudioApi::SetSourceRoomEffectsGain(SourceId source_id,float room_effects_gain)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725941"></a>

## vraudio::ResonanceAudioApi::SetSourceRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 339 · prototype

```
void vraudio::ResonanceAudioApi::SetSourceRotation(SourceId source_id,float x,float y,float z,float w)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725942"></a>

## vraudio::ResonanceAudioApi::SetSourceVolume

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 347 · prototype

```
void vraudio::ResonanceAudioApi::SetSourceVolume(SourceId source_id,float volume)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725943"></a>

## vraudio::ResonanceAudioApi::SetSoundObjectDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 357 · prototype

```
void vraudio::ResonanceAudioApi::SetSoundObjectDirectivity(SourceId sound_object_source_id,float alpha,float order)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725944"></a>

## vraudio::ResonanceAudioApi::SetSoundObjectListenerDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 371 · prototype

```
void vraudio::ResonanceAudioApi::SetSoundObjectListenerDirectivity(SourceId sound_object_source_id,float alpha,float order)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725945"></a>

## vraudio::ResonanceAudioApi::SetSoundObjectNearFieldEffectGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 379 · prototype

```
void vraudio::ResonanceAudioApi::SetSoundObjectNearFieldEffectGain(SourceId sound_object_source_id,float gain)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725946"></a>

## vraudio::ResonanceAudioApi::SetSoundObjectOcclusionIntensity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 387 · prototype

```
void vraudio::ResonanceAudioApi::SetSoundObjectOcclusionIntensity(SourceId sound_object_source_id,float intensity)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725947"></a>

## vraudio::ResonanceAudioApi::SetSoundObjectSpread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 394 · prototype

```
void vraudio::ResonanceAudioApi::SetSoundObjectSpread(SourceId sound_object_source_id,float spread_deg)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725948"></a>

## vraudio::ResonanceAudioApi::EnableRoomEffects

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 398 · prototype

```
void vraudio::ResonanceAudioApi::EnableRoomEffects(bool enable)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725949"></a>

## vraudio::ResonanceAudioApi::SetReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 403 · prototype

```
void vraudio::ResonanceAudioApi::SetReflectionProperties(const ReflectionProperties & reflection_properties)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725950"></a>

## vraudio::ResonanceAudioApi::SetReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/api/resonance_audio_api.h, строка 409 · prototype

```
void vraudio::ResonanceAudioApi::SetReverbProperties(const ReverbProperties & reverb_properties)
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-725951"></a>

## vraudio::StaticAlignmentCheck

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 44 · function

```
void vraudio::StaticAlignmentCheck()
```

AST · строки 44–51

```
45 Объявляет — const bool alignment_is_power_of_two = !(Alignment == 0) && !(Alignment & (Alignment - 1));
47 Операция — static_assert(alignment_is_power_of_two, "Alignment must be power of two");
49 Объявляет — const bool type_size_is_power_of_two = !(TypeSize & (TypeSize - 1));
50 Операция — static_assert(type_size_is_power_of_two, "Type size must be power of two");
```

<a id="sym-725952"></a>

## vraudio::AllignedMalloc

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 55 · function

```
PointerType vraudio::AllignedMalloc(SizeType size,SizeType alignment)
```

AST · строки 55–69

```
56 Объявляет — const SizeType data_size = size * sizeof(Type);
57 Объявляет — const SizeType offset = alignment - 1 + sizeof(PointerType);
58 Объявляет — void* mem_block_begin = malloc(data_size + offset);
59 Если (mem_block_begin == nullptr)
60   Возвращает nullptr
63 Объявляет — void** mem_block_aligned = reinterpret_cast<void**>( ((reinterpret_cast<SizeType>(mem_block_begin) + offset) & (~(alignment - 1))));
67 Записывает в mem_block_aligned[-1] значение mem_block_begin
68 Возвращает reinterpret_cast<PointerType>(mem_block_aligned)
```

<a id="sym-725953"></a>

## vraudio::AllignedFree

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 73 · function

```
void vraudio::AllignedFree(PointerType mem_block_aligned)
```

AST · строки 73–75

```
74 Вызывает free(*(reinterpret_cast<void**>(mem_block_aligned) - 1))
```

<a id="sym-725954"></a>

## vraudio::AlignedAllocator::AlignedAllocator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 89 · function

```
vraudio::AlignedAllocator::AlignedAllocator()
```

AST · строки 89–89

```
89 Вызывает StaticAlignmentCheck<sizeof(Type), Alignment>()
```

<a id="sym-725955"></a>

## vraudio::AlignedAllocator::allocate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 96 · function

```
Pointer vraudio::AlignedAllocator::allocate(SizeType size)
```

Возвращает результат allocate с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает allocate(size, nullptr)
```

<a id="sym-725956"></a>

## vraudio::AlignedAllocator::allocate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 103 · function

```
Pointer vraudio::AlignedAllocator::allocate(SizeType size,ConstPointer)
```

AST · строки 103–106

```
105 Возвращает AllignedMalloc<Type, SizeType, Pointer>(size, Alignment)
```

<a id="sym-725957"></a>

## vraudio::AlignedAllocator::deallocate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 108 · function

```
void vraudio::AlignedAllocator::deallocate(Pointer mem_block_aligned,size_t size)
```

AST · строки 108–110

```
109 Вызывает AllignedFree<Pointer>(mem_block_aligned)
```

<a id="sym-725958"></a>

## vraudio::AlignedAllocator::AlignedAllocator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/aligned_allocator.h, строка 114 · function

```
vraudio::AlignedAllocator::AlignedAllocator(const AlignedAllocator<U,Alignment> & other)
```

AST · строки 114–115

```
115 Пустое тело функции.
```

<a id="sym-725959"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.cc, строка 21 · function

```
vraudio::AudioBuffer::AudioBuffer()
```

AST · строки 21–21

```
21 Инициализирует — : num_frames_(0), data_size_(0), source_id_(kInvalidSourceId)
21 Пустое тело функции.
```

<a id="sym-725960"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.cc, строка 23 · function

```
vraudio::AudioBuffer::AudioBuffer(size_t num_channels,size_t num_frames)
```

AST · строки 23–27

```
24 Инициализирует — : num_frames_(num_frames), data_size_(0), source_id_(kInvalidSourceId)
26 Вызывает InitChannelViews(num_channels)
```

<a id="sym-725961"></a>

## vraudio::AudioBuffer::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.cc, строка 30 · function

```
AudioBuffer & vraudio::AudioBuffer::operator =(const AudioBuffer & other)
```

Границы Ctags · строки 30–40

```
31 Если (this != &other)
32   Записывает в num_frames_ значение other.num_frames_
33   Записывает в source_id_ значение other.source_id_
34   Вызывает InitChannelViews(other.num_channels())
35   Цикл — for (size_t i = 0; i < num_channels(); ++i)
36     Записывает в channel_views_[i] значение other.channel_views_[i]
39 Возвращает *this
```

<a id="sym-725962"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.cc, строка 42 · function

```
vraudio::AudioBuffer::AudioBuffer(AudioBuffer && other)
```

AST · строки 42–51

```
43 Записывает в num_frames_ значение other.num_frames_
44 Записывает в other.num_frames_ значение 0
45 Записывает в data_ значение std::move(other.data_)
46 Записывает в data_size_ значение other.data_size_
47 Записывает в other.data_size_ значение 0
48 Записывает в channel_views_ значение std::move(other.channel_views_)
49 Записывает в source_id_ значение other.source_id_
50 Записывает в other.source_id_ значение kInvalidSourceId
```

<a id="sym-725963"></a>

## vraudio::AudioBuffer::InitChannelViews

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.cc, строка 53 · function

```
void vraudio::AudioBuffer::InitChannelViews(size_t num_channels)
```

AST · строки 53–72

```
56 Объявляет — const size_t num_frames_to_next_channel = FindNextAlignedArrayIndex( num_frames_, sizeof(float), kMemoryAlignmentBytes);
59 Записывает в data_size_ значение num_channels * num_frames_to_next_channel
60 Вызывает data_.resize(data_size_)
62 Вызывает channel_views_.clear()
63 Вызывает channel_views_.reserve(num_channels)
65 Объявляет — float* itr = data_.data();
67 Цикл — for (size_t i = 0; i < num_channels; ++i)
68   Объявляет — ChannelView new_channel_view(itr, num_frames_);
69   Вызывает channel_views_.push_back(new_channel_view)
70   Обновляет itr операцией += с num_frames_to_next_channel
```

<a id="sym-725964"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 96 · prototype

```
vraudio::AudioBuffer::AudioBuffer()
```

[Разбор связанной реализации](symbols-0726.md#sym-725959)

Комментарий исходника

```
Default constructor initializes an empty |AudioBuffer|.
```

<a id="sym-725965"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 102 · prototype

```
vraudio::AudioBuffer::AudioBuffer(size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0726.md#sym-725960)

Комментарий исходника

```
Constructor.

@param num_channels Number of channels.
@param num_frames Number of frames.
```

<a id="sym-725966"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 105 · prototype

```
vraudio::AudioBuffer::AudioBuffer(AudioBuffer && other)
```

[Разбор связанной реализации](symbols-0726.md#sym-725962)

Комментарий исходника

```
Move constructor.
```

<a id="sym-725967"></a>

## vraudio::AudioBuffer::AudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 109 · prototype

```
vraudio::AudioBuffer::AudioBuffer(const AudioBuffer & other)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-725968"></a>

## vraudio::AudioBuffer::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 112 · prototype

```
AudioBuffer & vraudio::AudioBuffer::operator =(const AudioBuffer & other)
```

[Разбор связанной реализации](symbols-0726.md#sym-725961)

Комментарий исходника

```
Copy assignment from AudioBuffer.
```

<a id="sym-725969"></a>

## vraudio::AudioBuffer::num_channels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 115 · function

```
size_t vraudio::AudioBuffer::num_channels() const
```

Возвращает результат channel_views_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает channel_views_.size()
```

<a id="sym-725970"></a>

## vraudio::AudioBuffer::num_frames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 118 · function

```
size_t vraudio::AudioBuffer::num_frames() const
```

AST · строки 118–118

```
118 Возвращает num_frames_
```

<a id="sym-725971"></a>

## vraudio::AudioBuffer::source_id

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 121 · function

```
SourceId vraudio::AudioBuffer::source_id() const
```

AST · строки 121–121

```
121 Возвращает source_id_
```

<a id="sym-725972"></a>

## vraudio::AudioBuffer::operator []

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 124 · function

```
Channel & vraudio::AudioBuffer::operator [](size_t channel)
```

Границы Ctags · строки 124–127

```
125 Вызывает DCHECK_LT(channel, channel_views_.size())
126 Возвращает channel_views_[channel]
```

<a id="sym-725973"></a>

## vraudio::AudioBuffer::operator []

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 130 · function

```
const Channel & vraudio::AudioBuffer::operator [](size_t channel) const
```

Границы Ctags · строки 130–133

```
131 Вызывает DCHECK_LT(channel, channel_views_.size())
132 Возвращает channel_views_[channel]
```

<a id="sym-725974"></a>

## vraudio::AudioBuffer::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 136 · function

```
AudioBuffer & vraudio::AudioBuffer::operator =(const std::vector<std::vector<float>> & other)
```

Границы Ctags · строки 136–142

```
137 Вызывает DCHECK_EQ(other.size(), channel_views_.size())
138 Цикл — for (size_t channel = 0; channel < channel_views_.size(); ++channel)
139   Записывает в channel_views_[channel] значение other[channel]
141 Возвращает *this
```

<a id="sym-725975"></a>

## vraudio::AudioBuffer::operator +=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 145 · function

```
AudioBuffer & vraudio::AudioBuffer::operator +=(const AudioBuffer & other)
```

Границы Ctags · строки 145–152

```
146 Вызывает DCHECK_EQ(other.num_channels(), num_channels())
147 Вызывает DCHECK_EQ(other.num_frames(), num_frames())
148 Цикл — for (size_t i = 0; i < channel_views_.size(); ++i)
149   Обновляет channel_views_[i] операцией += с other[i]
151 Возвращает *this
```

<a id="sym-725976"></a>

## vraudio::AudioBuffer::operator -=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 155 · function

```
AudioBuffer & vraudio::AudioBuffer::operator -=(const AudioBuffer & other)
```

Границы Ctags · строки 155–162

```
156 Вызывает DCHECK_EQ(other.num_channels(), num_channels())
157 Вызывает DCHECK_EQ(other.num_frames(), num_frames())
158 Цикл — for (size_t i = 0; i < channel_views_.size(); ++i)
159   Обновляет channel_views_[i] операцией -= с other[i]
161 Возвращает *this
```

<a id="sym-725977"></a>

## vraudio::AudioBuffer::begin

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 165 · function

```
std::vector<Channel>::iterator vraudio::AudioBuffer::begin()
```

Возвращает результат channel_views_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает channel_views_.begin()
```

<a id="sym-725978"></a>

## vraudio::AudioBuffer::end

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 168 · function

```
std::vector<Channel>::iterator vraudio::AudioBuffer::end()
```

Возвращает результат channel_views_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает channel_views_.end()
```

<a id="sym-725979"></a>

## vraudio::AudioBuffer::begin

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 171 · function

```
std::vector<Channel>::const_iterator vraudio::AudioBuffer::begin() const
```

Возвращает результат channel_views_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает channel_views_.begin()
```

<a id="sym-725980"></a>

## vraudio::AudioBuffer::end

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 176 · function

```
std::vector<Channel>::const_iterator vraudio::AudioBuffer::end() const
```

Возвращает результат channel_views_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает channel_views_.end()
```

<a id="sym-725981"></a>

## vraudio::AudioBuffer::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 181 · function

```
void vraudio::AudioBuffer::Clear()
```

AST · строки 181–186

```
182 Перебор — for (Channel& channel : channel_views_)
183   Вызывает channel.SetEnabled(true)
184   Вызывает channel.Clear()
```

<a id="sym-725982"></a>

## vraudio::AudioBuffer::GetChannelStride

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 191 · function

```
size_t vraudio::AudioBuffer::GetChannelStride() const
```

AST · строки 191–194

```
192 Возвращает FindNextAlignedArrayIndex(num_frames_, sizeof(float), kMemoryAlignmentBytes)
```

<a id="sym-725983"></a>

## vraudio::AudioBuffer::set_source_id

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 197 · function

```
void vraudio::AudioBuffer::set_source_id(SourceId source_id)
```

Выполняет присваивание source_id_ из source_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–197

```
197 Записывает в source_id_ значение source_id
```

<a id="sym-725984"></a>

## vraudio::AudioBuffer::InitChannelViews

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/audio_buffer.h, строка 201 · prototype

```
void vraudio::AudioBuffer::InitChannelViews(size_t num_channels)
```

[Разбор связанной реализации](symbols-0726.md#sym-725963)

Комментарий исходника

```
Allocates memory and initializes vector of |ChannelView|s.
```

<a id="sym-725985"></a>

## vraudio::ChannelView::operator +=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.cc, строка 23 · function

```
ChannelView & vraudio::ChannelView::operator +=(const ChannelView & other)
```

Границы Ctags · строки 23–30

```
24 Вызывает DCHECK_EQ(other.size(), size_)
25 Вызывает DCHECK(enabled_)
26 Объявляет — float* this_sample = begin();
27 Объявляет — const float* other_sample = other.begin();
28 Вызывает AddPointwise(size_, other_sample, this_sample, this_sample)
29 Возвращает *this
```

<a id="sym-725986"></a>

## vraudio::ChannelView::operator -=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.cc, строка 32 · function

```
ChannelView & vraudio::ChannelView::operator -=(const ChannelView & other)
```

Границы Ctags · строки 32–39

```
33 Вызывает DCHECK_EQ(other.size(), size_)
34 Вызывает DCHECK(enabled_)
35 Объявляет — float* this_sample = begin();
36 Объявляет — const float* other_sample = other.begin();
37 Вызывает SubtractPointwise(size_, other_sample, this_sample, this_sample)
38 Возвращает *this
```

<a id="sym-725987"></a>

## vraudio::ChannelView::operator *=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.cc, строка 41 · function

```
ChannelView & vraudio::ChannelView::operator *=(const ChannelView & other)
```

Границы Ctags · строки 41–48

```
42 Вызывает DCHECK_EQ(other.size(), size_)
43 Вызывает DCHECK(enabled_)
44 Объявляет — float* this_sample = begin();
45 Объявляет — const float* other_sample = other.begin();
46 Вызывает MultiplyPointwise(size_, other_sample, this_sample, this_sample)
47 Возвращает *this
```

<a id="sym-725988"></a>

## vraudio::ChannelView::ChannelView

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 35 · prototype

```
vraudio::ChannelView::ChannelView(const ChannelView &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-725989"></a>

## vraudio::ChannelView::operator []

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 39 · function

```
float & vraudio::ChannelView::operator [](size_t index)
```

Границы Ctags · строки 39–43

```
40 Вызывает DCHECK(enabled_)
41 Вызывает DCHECK_LT(index, size_)
42 Возвращает *(begin() + index)
```

<a id="sym-725990"></a>

## vraudio::ChannelView::operator []

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 46 · function

```
const float & vraudio::ChannelView::operator [](size_t index) const
```

Границы Ctags · строки 46–50

```
47 Вызывает DCHECK(enabled_)
48 Вызывает DCHECK_LT(index, size_)
49 Возвращает *(begin() + index)
```

<a id="sym-725991"></a>

## vraudio::ChannelView::size

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 53 · function

```
size_t vraudio::ChannelView::size() const
```

AST · строки 53–53

```
53 Возвращает size_
```

<a id="sym-725992"></a>

## vraudio::ChannelView::begin

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 56 · function

```
float * vraudio::ChannelView::begin()
```

AST · строки 56–59

```
57 Вызывает DCHECK(enabled_)
58 Возвращает begin_itr_
```

<a id="sym-725993"></a>

## vraudio::ChannelView::end

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 62 · function

```
float * vraudio::ChannelView::end()
```

AST · строки 62–65

```
63 Вызывает DCHECK(enabled_)
64 Возвращает begin_itr_ + size_
```

<a id="sym-725994"></a>

## vraudio::ChannelView::begin

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 68 · function

```
const float * vraudio::ChannelView::begin() const
```

AST · строки 68–71

```
69 Вызывает DCHECK(enabled_)
70 Возвращает begin_itr_
```

<a id="sym-725995"></a>

## vraudio::ChannelView::end

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 74 · function

```
const float * vraudio::ChannelView::end() const
```

AST · строки 74–77

```
75 Вызывает DCHECK(enabled_)
76 Возвращает begin_itr_ + size_
```

<a id="sym-725996"></a>

## vraudio::ChannelView::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 80 · function

```
ChannelView & vraudio::ChannelView::operator =(const std::vector<float> & other)
```

Границы Ctags · строки 80–85

```
81 Вызывает DCHECK(enabled_)
82 Вызывает DCHECK_EQ(other.size(), size_)
83 Вызывает memcpy(begin(), other.data(), sizeof(float) * size_)
84 Возвращает *this
```

<a id="sym-725997"></a>

## vraudio::ChannelView::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 88 · function

```
ChannelView & vraudio::ChannelView::operator =(const ChannelView & other)
```

Границы Ctags · строки 88–95

```
89 Если (this != &other)
90   Вызывает DCHECK(enabled_)
91   Вызывает DCHECK_EQ(other.size(), size_)
92   Вызывает memcpy(begin(), other.begin(), sizeof(float) * size_)
94 Возвращает *this
```

<a id="sym-725998"></a>

## vraudio::ChannelView::operator +=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 98 · prototype

```
ChannelView & vraudio::ChannelView::operator +=(const ChannelView & other)
```

[Разбор связанной реализации](symbols-0726.md#sym-725985)

Комментарий исходника

```
Adds a |ChannelView| to this |ChannelView|.
```

<a id="sym-725999"></a>

## vraudio::ChannelView::operator -=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 101 · prototype

```
ChannelView & vraudio::ChannelView::operator -=(const ChannelView & other)
```

[Разбор связанной реализации](symbols-0726.md#sym-725986)

Комментарий исходника

```
Subtracts a |ChannelView| from this |ChannelView|.
```

<a id="sym-726000"></a>

## vraudio::ChannelView::operator *=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 104 · prototype

```
ChannelView & vraudio::ChannelView::operator *=(const ChannelView & other)
```

[Разбор связанной реализации](symbols-0726.md#sym-725987)

Комментарий исходника

```
Pointwise multiplies a |ChannelView| with this |Channelview|.
```

