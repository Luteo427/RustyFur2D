# Записи 682001–683000

[По модулям](README.md) · [Предыдущий том](symbols-0682.md) · [Следующий том](symbols-0684.md)

<a id="sym-682001"></a>

## Metasound::EngineTest::GetSourceEnvironmentForTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 49 · function

```
FMetasoundEnvironment Metasound::EngineTest::GetSourceEnvironmentForTest()
```

AST · строки 49–70

```
51 Объявляет — using namespace Frontend;
53 Объявляет — FMetasoundEnvironment Environment;
55 Вызывает Environment.SetValue<uint64>(CoreInterface::Environment::InstanceID, 0)
56 Вызывает Environment.SetValue<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy, TArray<FGuid>({ FGuid() }))
58 Вызывает Environment.SetValue<uint32>(SourceInterface::Environment::SoundUniqueID, 0)
59 Вызывает Environment.SetValue<bool>(SourceInterface::Environment::IsPreview, false)
60 Вызывает Environment.SetValue<uint64>(SourceInterface::Environment::TransmitterID, 0)
61 Вызывает Environment.SetValue<FString>(SourceInterface::Environment::GraphName, TEXT("ENGINE_TEST_REGISTERED_NODES"))
63 Если (Audio::FMixerDevice* MixerDevice = GetAudioMixerDevice())
65   Вызывает Environment.SetValue<Audio::FDeviceId>(SourceInterface::Environment::DeviceID, MixerDevice->DeviceID)
66   Вызывает Environment.SetValue<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames, MixerDevice->GetNumOutputFrames())
69 Возвращает Environment
```

<a id="sym-682002"></a>

## Metasound::EngineTest::GetPrettyName

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 72 · function

```
FString Metasound::EngineTest::GetPrettyName(const Frontend::FNodeClassRegistryKey & InRegistryKey)
```

AST · строки 72–91

```
74 Объявляет — const FTopLevelAssetPath ObjectPath = Frontend::IMetaSoundAssetManager::GetChecked().FindAssetPath(InRegistryKey);
75 Если (ObjectPath.IsValid())
77   Возвращает ObjectPath.ToString()
80 Объявляет — FMetasoundFrontendRegistryContainer* NodeRegistry = FMetasoundFrontendRegistryContainer::Get();
81 Если (ensure(NodeRegistry))
83   Объявляет — FMetasoundFrontendClass NodeClass;
84   Если (NodeRegistry->FindFrontendClassFromRegistered(InRegistryKey, NodeClass))
86     Возвращает FString::Printf(TEXT("%s %s"), *NodeClass.Metadata.GetClassName().ToString(), *NodeClass.Metadata.GetVersion().ToString())
90 Возвращает TEXT("")
```

<a id="sym-682003"></a>

## Metasound::EngineTest::TTestTypeInfo::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 97 · function

```
FString Metasound::EngineTest::TTestTypeInfo::ToString(const DataType & InData)
```

AST · строки 97–100

```
99 Возвращает ::LexToString(InData)
```

<a id="sym-682004"></a>

## Metasound::EngineTest::TTestTypeInfo::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 106 · function

```
FString Metasound::EngineTest::TTestTypeInfo::ToString(TArrayView<const ElementType> InData)
```

AST · строки 106–109

```
108 Возвращает FString::Printf(TEXT("[%s]"), *FString::JoinBy(InData, TEXT(","), &TTestTypeInfo<ElementType>::ToString))
```

<a id="sym-682005"></a>

## Metasound::EngineTest::TTestTypeInfo::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 121 · function

```
FString Metasound::EngineTest::TTestTypeInfo::ToString(const FTime & InData)
```

AST · строки 121–124

```
123 Возвращает ::LexToString(InData.GetSeconds())
```

<a id="sym-682006"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 131 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsValid(const DataType & InArray)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-682007"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 136 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsEqual(const DataType & InLHS,const DataType & InRHS)
```

Результат определяет оператор == для левого операнда InLHS и правого операнда InRHS.

AST · строки 136–139

```
138 Возвращает InLHS == InRHS
```

<a id="sym-682008"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 146 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsValid(TArrayView<const ElementType> InArray)
```

Возвращает результат Algo::AllOf с аргументами InArray, &TTestTypeAnalysis<ElementType>::IsValid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Algo::AllOf(InArray, &TTestTypeAnalysis<ElementType>::IsValid)
```

<a id="sym-682009"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 151 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsEqual(TArrayView<const ElementType> InLHS,TArrayView<const ElementType> InRHS)
```

AST · строки 151–166

```
153 Объявляет — const int32 Num = InLHS.Num();
154 Если (Num == InRHS.Num())
156   Цикл — for (int32 i = 0; i < Num; i++)
158     Если (InLHS[i] != InRHS[i])
160       Возвращает false
163   Возвращает true
165 Возвращает false
```

<a id="sym-682010"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 179 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsValid(float InValue)
```

AST · строки 179–182

```
181 Возвращает !FMath::IsNaN(InValue)
```

<a id="sym-682011"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 184 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsEqual(float InLHS,float InRHS)
```

Результат определяет оператор == для левого операнда InLHS и правого операнда InRHS.

AST · строки 184–187

```
186 Возвращает InLHS == InRHS
```

<a id="sym-682012"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 194 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsValid(const FTime & InValue)
```

AST · строки 194–197

```
196 Возвращает FMath::IsFinite(InValue.GetSeconds())
```

<a id="sym-682013"></a>

## Metasound::EngineTest::TTestTypeAnalysis::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 199 · function

```
bool Metasound::EngineTest::TTestTypeAnalysis::IsEqual(const FTime & InLHS,const FTime & InRHS)
```

Результат определяет оператор == для левого операнда InLHS и правого операнда InRHS.

AST · строки 199–202

```
201 Возвращает InLHS == InRHS
```

<a id="sym-682014"></a>

## Metasound::EngineTest::TDataReferenceAnalyzer::Copy

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 210 · function

```
FAnyDataReference Metasound::EngineTest::TDataReferenceAnalyzer::Copy(const FAnyDataReference & InDataRef) const
```

AST · строки 210–217

```
212 Если (const DataType* InValue = GetDataOrLogError(InDataRef))
214   Возвращает FAnyDataReference{TDataValueReference<DataType>::CreateNew(*InValue)}
216 Возвращает InDataRef
```

<a id="sym-682015"></a>

## Metasound::EngineTest::TDataReferenceAnalyzer::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 219 · function

```
bool Metasound::EngineTest::TDataReferenceAnalyzer::IsEqual(const FAnyDataReference & InLHS,const FAnyDataReference & InRHS) const
```

AST · строки 219–229

```
221 Если (const DataType* InLHSValue = GetDataOrLogError(InLHS))
223   Если (const DataType* InRHSValue = GetDataOrLogError(InRHS))
225     Возвращает TTestTypeAnalysis<DataType>::IsEqual(*InLHSValue, *InRHSValue)
228 Возвращает false
```

<a id="sym-682016"></a>

## Metasound::EngineTest::TDataReferenceAnalyzer::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 231 · function

```
bool Metasound::EngineTest::TDataReferenceAnalyzer::IsValid(const FAnyDataReference & InDataRef) const
```

AST · строки 231–238

```
233 Если (const DataType* InValue = GetDataOrLogError(InDataRef))
235   Возвращает TTestTypeAnalysis<DataType>::IsValid(*InValue)
237 Возвращает false
```

<a id="sym-682017"></a>

## Metasound::EngineTest::TDataReferenceAnalyzer::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 240 · function

```
FString Metasound::EngineTest::TDataReferenceAnalyzer::ToString(const FAnyDataReference & InDataRef) const
```

AST · строки 240–247

```
242 Если (const DataType* InValue = GetDataOrLogError(InDataRef))
244   Возвращает TTestTypeInfo<DataType>::ToString(*InValue)
246 Возвращает TEXT("")
```

<a id="sym-682018"></a>

## Metasound::EngineTest::TDataReferenceAnalyzer::GetDataOrLogError

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 249 · function

```
const DataType * Metasound::EngineTest::TDataReferenceAnalyzer::GetDataOrLogError(const FAnyDataReference & InDataRef) const
```

AST · строки 249–258

```
251 Объявляет — const DataType* Value = InDataRef.GetValue<DataType>();
252 Если (nullptr == Value)
255   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to get data type value of type %ls", *GetMetasoundDataTypeString<DataType>())
257 Возвращает Value
```

<a id="sym-682019"></a>

## Metasound::EngineTest::AddDataReferenceAnalyzerToMap

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 263 · function

```
void Metasound::EngineTest::AddDataReferenceAnalyzerToMap(TMap<FName,TSharedPtr<const IDataReferenceAnalyzer>> & InMap)
```

AST · строки 263–266

```
265 Вызывает InMap.Add(GetMetasoundDataTypeName<DataType>(), MakeShared<const TDataReferenceAnalyzer<DataType>>())
```

<a id="sym-682020"></a>

## Metasound::EngineTest::GetDataTypeAnalyzerMap

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 269 · function

```
const TMap<FName,TSharedPtr<const IDataReferenceAnalyzer>> & Metasound::EngineTest::GetDataTypeAnalyzerMap()
```

Границы Ctags · строки 269–287

```
271 Объявляет — static TMap<FName, TSharedPtr<const IDataReferenceAnalyzer>> Map;
273 Вызывает AddDataReferenceAnalyzerToMap<bool>(Map)
274 Вызывает AddDataReferenceAnalyzerToMap<int32>(Map)
275 Вызывает AddDataReferenceAnalyzerToMap<float>(Map)
276 Вызывает AddDataReferenceAnalyzerToMap<FString>(Map)
277 Вызывает AddDataReferenceAnalyzerToMap<FTime>(Map)
278 Вызывает AddDataReferenceAnalyzerToMap<FAudioBuffer>(Map)
279 Вызывает AddDataReferenceAnalyzerToMap<FTrigger>(Map)
280 Вызывает AddDataReferenceAnalyzerToMap<TArray<bool>>(Map)
281 Вызывает AddDataReferenceAnalyzerToMap<TArray<int32>>(Map)
282 Вызывает AddDataReferenceAnalyzerToMap<TArray<float>>(Map)
283 Вызывает AddDataReferenceAnalyzerToMap<TArray<FString>>(Map)
284 Вызывает AddDataReferenceAnalyzerToMap<TArray<FTime>>(Map)
286 Возвращает Map
```

<a id="sym-682021"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CaptureValue

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 289 · function

```
void Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CaptureValue()
```

Границы Ctags · строки 289–292

```
291 Записывает в CapturedValue значение DataReferenceAnalyzer->Copy(DataReference)
```

<a id="sym-682022"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 294 · function

```
bool Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceValid() const
```

Возвращает результат DataReferenceAnalyzer->IsValid с аргументами DataReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 294–297

```
296 Возвращает DataReferenceAnalyzer->IsValid(DataReference)
```

<a id="sym-682023"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceEqualToCapturedValue

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 299 · function

```
bool Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceEqualToCapturedValue() const
```

Возвращает результат DataReferenceAnalyzer->IsEqual с аргументами CapturedValue, DataReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–302

```
301 Возвращает DataReferenceAnalyzer->IsEqual(CapturedValue, DataReference)
```

<a id="sym-682024"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::DataReferenceToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 304 · function

```
FString Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::DataReferenceToString() const
```

Возвращает результат DataReferenceAnalyzer->ToString с аргументами DataReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–307

```
306 Возвращает DataReferenceAnalyzer->ToString(DataReference)
```

<a id="sym-682025"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CapturedValueToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 309 · function

```
FString Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CapturedValueToString() const
```

Возвращает результат DataReferenceAnalyzer->ToString с аргументами CapturedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 309–312

```
311 Возвращает DataReferenceAnalyzer->ToString(CapturedValue)
```

<a id="sym-682026"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FOutputVertexDataTestController

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 314 · function

```
Metasound::EngineTest::FOutputVertexDataTestController::FOutputVertexDataTestController(const FOutputVertexInterface & InOutputInterface,const FOutputVertexInterfaceData & InOutputData)
```

AST · строки 314–328

```
316 Объявляет — const TMap<FName, TSharedPtr<const IDataReferenceAnalyzer>>& AnalyzerMap = GetDataTypeAnalyzerMap();
318 Перебор — for (const FOutputDataVertex& Vertex : InOutputInterface)
320   Если (AnalyzerMap.Contains(Vertex.DataTypeName))
322     Если (const FAnyDataReference* Ref = InOutputData.FindDataReference(Vertex.VertexName))
324       Вызывает AnalyzableOutputs.Add(FAnalyzableOutput{*Ref, *Ref, Vertex.VertexName, AnalyzerMap[Vertex.DataTypeName]})
```

<a id="sym-682027"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::GetNumAnalyzableOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 330 · function

```
int32 Metasound::EngineTest::FOutputVertexDataTestController::GetNumAnalyzableOutputs() const
```

Возвращает результат AnalyzableOutputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает AnalyzableOutputs.Num()
```

<a id="sym-682028"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::AreAllAnalyzableOutputsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 335 · function

```
bool Metasound::EngineTest::FOutputVertexDataTestController::AreAllAnalyzableOutputsValid() const
```

AST · строки 335–347

```
337 Объявляет — bool bAllAreValid = true;
338 Перебор — for (const FAnalyzableOutput& AnalyzableOutput : AnalyzableOutputs)
340   Если (!AnalyzableOutput.IsDataReferenceValid())
342     Вызывает UE_LOGF(LogMetaSound, Warning, "Invalid output encountered %ls %ls", *AnalyzableOutput.VertexName.ToString(), *AnalyzableOutput.DataReferenceToString())
343     Записывает в bAllAreValid значение false
346 Возвращает bAllAreValid
```

<a id="sym-682029"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::CaptureCurrentOutputValues

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 349 · function

```
void Metasound::EngineTest::FOutputVertexDataTestController::CaptureCurrentOutputValues()
```

AST · строки 349–355

```
351 Перебор — for (FAnalyzableOutput& AnalyzableOutput : AnalyzableOutputs)
353   Вызывает AnalyzableOutput.CaptureValue()
```

<a id="sym-682030"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::AreAllOutputValuesEqualToCapturedValues

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 357 · function

```
bool Metasound::EngineTest::FOutputVertexDataTestController::AreAllOutputValuesEqualToCapturedValues() const
```

AST · строки 357–369

```
359 Объявляет — bool bAllAreEqual = true;
360 Перебор — for (const FAnalyzableOutput& AnalyzableOutput : AnalyzableOutputs)
362   Если (!AnalyzableOutput.IsDataReferenceEqualToCapturedValue())
364     Вызывает UE_LOGF(LogMetaSound, Warning, "Unequal output encountered %ls found: %ls expected: %ls", *AnalyzableOutput.VertexName.ToString(), *AnalyzableOutput.DataReferenceToString(), *AnalyzableOutput.CapturedValueToString())
365     Записывает в bAllAreEqual значение false
368 Возвращает bAllAreEqual
```

<a id="sym-682031"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 382 · function

```
TArray<ElementType> Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

AST · строки 382–385

```
384 Возвращает TArray<ElementType>({TTestTypeValues<ElementType>::Min(InSettings)})
```

<a id="sym-682032"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 387 · function

```
TArray<ElementType> Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

AST · строки 387–390

```
389 Возвращает TArray<ElementType>({TTestTypeValues<ElementType>::Max(InSettings)})
```

<a id="sym-682033"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 392 · function

```
TArray<ElementType> Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

AST · строки 392–395

```
394 Возвращает TArray<ElementType>({TTestTypeValues<ElementType>::Default(InSettings)})
```

<a id="sym-682034"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 397 · function

```
TArray<ElementType> Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

AST · строки 397–400

```
399 Возвращает TArray<ElementType>({TTestTypeValues<ElementType>::Random(InSettings)})
```

<a id="sym-682035"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 406 · function

```
bool Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 406–406

```
406 Возвращает false
```

<a id="sym-682036"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 407 · function

```
bool Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 407–407

```
407 Возвращает true
```

<a id="sym-682037"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 408 · function

```
bool Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 408–408

```
408 Возвращает true
```

<a id="sym-682038"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 409 · function

```
bool Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

AST · строки 409–409

```
409 Возвращает FMath::RandRange(0.f, 1.f) > 0.5
```

<a id="sym-682039"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 415 · function

```
int32 Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

AST · строки 415–415

```
415 Возвращает TNumericLimits<int32>::Min()
```

<a id="sym-682040"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 416 · function

```
int32 Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

AST · строки 416–416

```
416 Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-682041"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 417 · function

```
int32 Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

AST · строки 417–417

```
417 Возвращает 0
```

<a id="sym-682042"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 418 · function

```
int32 Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

AST · строки 418–418

```
418 Возвращает FMath::RandRange(TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max())
```

<a id="sym-682043"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 424 · function

```
float Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

AST · строки 424–424

```
424 Возвращает TNumericLimits<float>::Min()
```

<a id="sym-682044"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 425 · function

```
float Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

AST · строки 425–425

```
425 Возвращает TNumericLimits<float>::Max()
```

<a id="sym-682045"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 426 · function

```
float Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

AST · строки 426–426

```
426 Возвращает 0.f
```

<a id="sym-682046"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 427 · function

```
float Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

AST · строки 427–427

```
427 Возвращает FMath::RandRange(TNumericLimits<float>::Min(), TNumericLimits<float>::Max())
```

<a id="sym-682047"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 433 · function

```
FTime Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

AST · строки 433–433

```
433 Возвращает FTime{TNumericLimits<float>::Min()}
```

<a id="sym-682048"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 434 · function

```
FTime Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

AST · строки 434–434

```
434 Возвращает FTime{TNumericLimits<float>::Max()}
```

<a id="sym-682049"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 435 · function

```
FTime Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

AST · строки 435–435

```
435 Возвращает FTime{0.f}
```

<a id="sym-682050"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 436 · function

```
FTime Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

AST · строки 436–436

```
436 Возвращает FTime{FMath::RandRange(TNumericLimits<float>::Min(), TNumericLimits<float>::Max())}
```

<a id="sym-682051"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 442 · function

```
FTrigger Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

AST · строки 442–442

```
442 Возвращает FTrigger{InSettings, false}
```

<a id="sym-682052"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 443 · function

```
FTrigger Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

AST · строки 443–451

```
445 Объявляет — FTrigger Trigger{InSettings, false};
446 Цикл — for (int32 i = 0; i < InSettings.GetNumFramesPerBlock(); i++)
448   Вызывает Trigger.TriggerFrame(i)
450 Возвращает Trigger
```

<a id="sym-682053"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 453 · function

```
FTrigger Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

AST · строки 453–453

```
453 Возвращает FTrigger{InSettings, true}
```

<a id="sym-682054"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 454 · function

```
FTrigger Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

AST · строки 454–464

```
456 Объявляет — FTrigger Trigger{InSettings, false};
457 Объявляет — int32 NumTriggers = FMath::RandRange(0, InSettings.GetNumFramesPerBlock());
458 Цикл с условием — while (NumTriggers > 0)
460   Вызывает Trigger.TriggerFrame(FMath::RandRange(0, InSettings.GetNumFramesPerBlock()))
461   Операция — NumTriggers--
463 Возвращает Trigger
```

<a id="sym-682055"></a>

## Metasound::EngineTest::TTestTypeValues::Min

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 470 · function

```
FString Metasound::EngineTest::TTestTypeValues::Min(const FOperatorSettings & InSettings)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает TEXT("")
```

<a id="sym-682056"></a>

## Metasound::EngineTest::TTestTypeValues::Max

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 471 · function

```
FString Metasound::EngineTest::TTestTypeValues::Max(const FOperatorSettings & InSettings)
```

Возвращает результат TEXT с аргументами "THIS IS SUPPOSED TO REPRESENT A MAXIMUM STRING BUT THERE IS NO SUCH THING SO?". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает TEXT("THIS IS SUPPOSED TO REPRESENT A MAXIMUM STRING BUT THERE IS NO SUCH THING SO?")
```

<a id="sym-682057"></a>

## Metasound::EngineTest::TTestTypeValues::Default

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 472 · function

```
FString Metasound::EngineTest::TTestTypeValues::Default(const FOperatorSettings & InSettings)
```

Возвращает результат TEXT с аргументами "TestString". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–472

```
472 Возвращает TEXT("TestString")
```

<a id="sym-682058"></a>

## Metasound::EngineTest::TTestTypeValues::Random

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 473 · function

```
FString Metasound::EngineTest::TTestTypeValues::Random(const FOperatorSettings & InSettings)
```

Возвращает результат TEXT с аргументами "We should probably implement a random string.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает TEXT("We should probably implement a random string.")
```

<a id="sym-682059"></a>

## Metasound::EngineTest::TDataReferenceMutator::SetDefault

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 479 · function

```
void Metasound::EngineTest::TDataReferenceMutator::SetDefault(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

AST · строки 479–482

```
481 Записывает в *InDataRef.GetDataWriteReference<DataType>() значение TTestTypeValues<DataType>::Default(InSettings)
```

<a id="sym-682060"></a>

## Metasound::EngineTest::TDataReferenceMutator::SetMax

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 484 · function

```
void Metasound::EngineTest::TDataReferenceMutator::SetMax(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

AST · строки 484–487

```
486 Записывает в *InDataRef.GetDataWriteReference<DataType>() значение TTestTypeValues<DataType>::Max(InSettings)
```

<a id="sym-682061"></a>

## Metasound::EngineTest::TDataReferenceMutator::SetMin

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 489 · function

```
void Metasound::EngineTest::TDataReferenceMutator::SetMin(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

AST · строки 489–492

```
491 Записывает в *InDataRef.GetDataWriteReference<DataType>() значение TTestTypeValues<DataType>::Min(InSettings)
```

<a id="sym-682062"></a>

## Metasound::EngineTest::TDataReferenceMutator::SetRandom

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 494 · function

```
void Metasound::EngineTest::TDataReferenceMutator::SetRandom(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

AST · строки 494–497

```
496 Записывает в *InDataRef.GetDataWriteReference<DataType>() значение TTestTypeValues<DataType>::Random(InSettings)
```

<a id="sym-682063"></a>

## Metasound::EngineTest::TDataReferenceMutator::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 499 · function

```
FString Metasound::EngineTest::TDataReferenceMutator::ToString(const FAnyDataReference & InDataRef) const
```

AST · строки 499–511

```
501 Если (const DataType* Data = InDataRef.GetValue<DataType>())
503   Возвращает FString::Printf(TEXT("%s:%s"), *GetMetasoundDataTypeString<DataType>(), *TTestTypeInfo<DataType>::ToString(*Data))
505 Иначе
508   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to get data type value of type %ls", *GetMetasoundDataTypeString<DataType>())
509   Возвращает TEXT("")
```

<a id="sym-682064"></a>

## Metasound::EngineTest::TDataReferenceMutator::SetValue

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 513 · function

```
void Metasound::EngineTest::TDataReferenceMutator::SetValue(const FAnyDataReference & InSrcDataRef,const FAnyDataReference & InDstDataRef) const
```

AST · строки 513–516

```
515 Записывает в *InDstDataRef.GetDataWriteReference<DataType>() значение *InSrcDataRef.GetValue<DataType>()
```

<a id="sym-682065"></a>

## Metasound::EngineTest::TDataReferenceMutator::Copy

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 518 · function

```
FAnyDataReference Metasound::EngineTest::TDataReferenceMutator::Copy(const FAnyDataReference & InDataRef) const
```

AST · строки 518–530

```
520 Если (const DataType* Data = InDataRef.GetValue<DataType>())
522   Возвращает FAnyDataReference{TDataValueReference<DataType>::CreateNew(*Data)}
524 Иначе
527   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to get data type value of type %ls", *GetMetasoundDataTypeString<DataType>())
528   Возвращает FAnyDataReference{TDataValueReference<int32>::CreateNew()}
```

<a id="sym-682066"></a>

## Metasound::EngineTest::AddDataReferenceMutatorEntryToMap

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 534 · function

```
void Metasound::EngineTest::AddDataReferenceMutatorEntryToMap(TMap<FName,TSharedPtr<const IDataReferenceMutator>> & InMap)
```

AST · строки 534–537

```
536 Вызывает InMap.Add(GetMetasoundDataTypeName<DataType>(), MakeShared<TDataReferenceMutator<DataType>>())
```

<a id="sym-682067"></a>

## Metasound::EngineTest::GetDataTypeGeneratorMap

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 540 · function

```
const TMap<FName,TSharedPtr<const IDataReferenceMutator>> & Metasound::EngineTest::GetDataTypeGeneratorMap()
```

Границы Ctags · строки 540–558

```
542 Объявляет — static TMap<FName, TSharedPtr<const IDataReferenceMutator>> Map;
544 Вызывает AddDataReferenceMutatorEntryToMap<bool>(Map)
545 Вызывает AddDataReferenceMutatorEntryToMap<int32>(Map)
546 Вызывает AddDataReferenceMutatorEntryToMap<float>(Map)
547 Вызывает AddDataReferenceMutatorEntryToMap<FString>(Map)
548 Вызывает AddDataReferenceMutatorEntryToMap<FTime>(Map)
549 Вызывает AddDataReferenceMutatorEntryToMap<FTrigger>(Map)
550 Вызывает AddDataReferenceMutatorEntryToMap<TArray<bool>>(Map)
551 Вызывает AddDataReferenceMutatorEntryToMap<TArray<int32>>(Map)
552 Вызывает AddDataReferenceMutatorEntryToMap<TArray<float>>(Map)
553 Вызывает AddDataReferenceMutatorEntryToMap<TArray<FString>>(Map)
554 Вызывает AddDataReferenceMutatorEntryToMap<TArray<FTime>>(Map)
555 Вызывает AddDataReferenceMutatorEntryToMap<TArray<FTrigger>>(Map)
557 Возвращает Map
```

<a id="sym-682068"></a>

## Metasound::EngineTest::FInputVertexDataTestController::FInputVertexDataTestController

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 561 · function

```
Metasound::EngineTest::FInputVertexDataTestController::FInputVertexDataTestController(const FOperatorSettings & InSettings,const FInputVertexInterface & InInputInterface,const FInputVertexInterfaceData & InInputData)
```

AST · строки 561–579

```
562 Инициализирует — : Settings(InSettings)
564 Объявляет — const TMap<FName, TSharedPtr<const IDataReferenceMutator>>& GeneratorMap = GetDataTypeGeneratorMap();
566 Перебор — for (const FInputDataVertex& Vertex : InInputInterface)
568   Если (GeneratorMap.Contains(Vertex.DataTypeName))
570     Если (const FAnyDataReference* Ref = InInputData.FindDataReference(Vertex.VertexName))
572       Если (EDataReferenceAccessType::Write == Ref->GetAccessType())
574         Вызывает MutableInputs.Add(FMutableInput{*Ref, Vertex.VertexName, GeneratorMap[Vertex.DataTypeName]})
```

<a id="sym-682069"></a>

## Metasound::EngineTest::FInputVertexDataTestController::GetNumMutableInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 581 · function

```
int32 Metasound::EngineTest::FInputVertexDataTestController::GetNumMutableInputs() const
```

Возвращает результат MutableInputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает MutableInputs.Num()
```

<a id="sym-682070"></a>

## Metasound::EngineTest::FInputVertexDataTestController::GetInterfaceState

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 586 · function

```
FInterfaceState Metasound::EngineTest::FInputVertexDataTestController::GetInterfaceState() const
```

AST · строки 586–594

```
588 Объявляет — FInterfaceState State;
589 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
591   Вызывает State.Add(MutableInput.VertexName, MutableInput.DataReferenceMutator->Copy(MutableInput.DataReference))
593 Возвращает State
```

<a id="sym-682071"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToState

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 596 · function

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToState(const FInterfaceState & InState)
```

AST · строки 596–606

```
598 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
600   Если (const FAnyDataReference* Value = InState.Find(MutableInput.VertexName))
602     Вызывает MutableInput.DataReferenceMutator->SetValue(*Value, MutableInput.DataReference)
605 Вызывает UE_LOGF(LogMetaSound, Verbose, "Setting operator input values:%ls%ls", LINE_TERMINATOR, *FString::Join(GetInputValueStrings(), LINE_TERMINATOR))
```

<a id="sym-682072"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMin

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 608 · function

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMin()
```

AST · строки 608–615

```
610 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
612   Вызывает MutableInput.DataReferenceMutator->SetMin(Settings, MutableInput.DataReference)
614 Вызывает UE_LOGF(LogMetaSound, Verbose, "Setting operator input values:%ls%ls", LINE_TERMINATOR, *FString::Join(GetInputValueStrings(), LINE_TERMINATOR))
```

<a id="sym-682073"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMax

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 617 · function

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMax()
```

AST · строки 617–624

```
619 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
621   Вызывает MutableInput.DataReferenceMutator->SetMax(Settings, MutableInput.DataReference)
623 Вызывает UE_LOGF(LogMetaSound, Verbose, "Setting operator input values:%ls%ls", LINE_TERMINATOR, *FString::Join(GetInputValueStrings(), LINE_TERMINATOR))
```

<a id="sym-682074"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToDefault

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 626 · function

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToDefault()
```

AST · строки 626–633

```
628 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
630   Вызывает MutableInput.DataReferenceMutator->SetDefault(Settings, MutableInput.DataReference)
632 Вызывает UE_LOGF(LogMetaSound, Verbose, "Setting operator input values:%ls%ls", LINE_TERMINATOR, *FString::Join(GetInputValueStrings(), LINE_TERMINATOR))
```

<a id="sym-682075"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToRandom

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 635 · function

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToRandom()
```

AST · строки 635–642

```
637 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
639   Вызывает MutableInput.DataReferenceMutator->SetRandom(Settings, MutableInput.DataReference)
641 Вызывает UE_LOGF(LogMetaSound, Verbose, "Setting operator input values:%ls%ls", LINE_TERMINATOR, *FString::Join(GetInputValueStrings(), LINE_TERMINATOR))
```

<a id="sym-682076"></a>

## Metasound::EngineTest::FInputVertexDataTestController::GetInputValueStrings

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 644 · function

```
TArray<FString> Metasound::EngineTest::FInputVertexDataTestController::GetInputValueStrings() const
```

AST · строки 644–652

```
646 Объявляет — TArray<FString> ValueStrings;
647 Перебор — for (const FMutableInput& MutableInput : MutableInputs)
649   Вызывает ValueStrings.Add(FString::Printf(TEXT("%s %s"), *MutableInput.VertexName.ToString(), *MutableInput.DataReferenceMutator->ToString(MutableInput.DataReference)))
651 Возвращает ValueStrings
```

<a id="sym-682077"></a>

## Metasound::EngineTest::CreateNodeFromRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 660 · function

```
TUniquePtr<INode> Metasound::EngineTest::CreateNodeFromRegistry(const Frontend::FNodeRegistryKey & InNodeRegistryKey)
```

AST с фрагментами · строки 660–749

```
662 Объявляет — using namespace Frontend;
664 Объявляет — TUniquePtr<INode> Node;
666 Объявляет — FMetasoundFrontendRegistryContainer* NodeRegistry = FMetasoundFrontendRegistryContainer::Get();
667 Вызывает check(nullptr != NodeRegistry)
668 Объявляет — IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
671 Объявляет — FMetasoundFrontendClass NodeClass;
672 Если (!NodeRegistry->FindFrontendClassFromRegistered(InNodeRegistryKey, NodeClass))
674   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find registered class with registry key %ls", *InNodeRegistryKey.ToString())
675   Возвращает MoveTemp(Node)
679 Выбор ветви — switch (NodeClass.Metadata.GetType())
681   Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
682   Ветка EMetasoundFrontendClassType::VariableAccessor
683   Ветка EMetasoundFrontendClassType::VariableMutator
684   Ветка EMetasoundFrontendClassType::External
685   Ветка EMetasoundFrontendClassType::Graph
687     Объявляет — FVertexInterface VertexInterface;
688     Вызывает NodeRegistry->FindDefaultVertexInterface(InNodeRegistryKey, VertexInterface)
689     Записывает в Node значение NodeRegistry->CreateNode(InNodeRegistryKey, FNodeData{ TestNodeName, TestNodeID , VertexInterface })
691     Выходит из ближайшего цикла или switch — break;
693   Ветка EMetasoundFrontendClassType::Input
695     Объявляет — FName DataTypeName = NodeClass.Metadata.GetClassName().Name;
696     Объявляет — TSharedPtr<const FNodeClassMetadata> InputClassMetadata = DataTypeRegistry.GetInputClassMetadata(DataTypeName);
697     Вызывает checkf(InputClassMetadata, TEXT("Input class metadata could not be found from data type registry"))
699     Объявляет — FVertexInterface InputNodeInterface = InputClassMetadata->DefaultInterface;
701     Записывает в InputNodeInterface.GetInputInterface().At(0).VertexName значение TestVertexName
702     Записывает в InputNodeInterface.GetOutputInterface().At(0).VertexName значение TestVertexName
703     Вызывает InputNodeInterface.GetInputInterface().At(0).SetDefaultLiteral(NodeClass.GetDefaultInterface().Inputs[0].FindConstDefaultChecked(Frontend::DefaultPageID).ToLiteral(DataTypeName))
705     Записывает в Node значение DataTypeRegistry.CreateInputNode(DataTypeName, FNodeData{ TestNodeName, TestNodeID, InputNodeInterface })
707     Выходит из ближайшего цикла или switch — break;
709   Ветка EMetasoundFrontendClassType::Variable
711     Объявляет — FName DataTypeName = NodeClass.Metadata.GetClassName().Name;
712     Объявляет — TSharedPtr<const FNodeClassMetadata> VariableMetadata = DataTypeRegistry.GetVariableClassMetadata(DataTypeName);
713     Вызывает checkf(VariableMetadata, TEXT("Variable class metadata could not be found from data type registry"))
714     Записывает в Node значение DataTypeRegistry.CreateVariableNode(DataTypeName, DataTypeRegistry.CreateDefaultLiteral(DataTypeName), FNodeData{ TestNodeName, TestNodeID, VariableMetadata->DefaultInterface })
717     Выходит из ближайшего цикла или switch — break;
719   Ветка EMetasoundFrontendClassType::Literal
721     Объявляет — FName DataTypeName = NodeClass.Metadata.GetClassName().Name;
722     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FDefaultLiteralNodeConstructorParams NodeInitData{TestNodeName, TestNodeID, DataTypeRegistry.CreateDefaultLiteral(DataTypeName)};
724     Записывает в Node значение DataTypeRegistry.CreateLiteralNode(DataTypeName, MoveTemp(NodeInitData))
725     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
727     Выходит из ближайшего цикла или switch — break;
729   Ветка EMetasoundFrontendClassType::Output
731     Объявляет — FName DataTypeName = NodeClass.Metadata.GetClassName().Name;
732     Объявляет — TSharedPtr<const FNodeClassMetadata> OutputClassMetadata = DataTypeRegistry.GetOutputClassMetadata(DataTypeName);
733     Вызывает checkf(OutputClassMetadata, TEXT("Output class metadata could not be found from data type registry"))
735     Объявляет — FVertexInterface OutputNodeInterface = OutputClassMetadata->DefaultInterface;
737     Записывает в OutputNodeInterface.GetInputInterface().At(0).VertexName значение TestVertexName
738     Записывает в OutputNodeInterface.GetOutputInterface().At(0).VertexName значение TestVertexName
739     Записывает в Node значение DataTypeRegistry.CreateOutputNode(DataTypeName, FNodeData{ TestNodeName, TestNodeID, OutputNodeInterface })
741     Выходит из ближайшего цикла или switch — break;
743   Ветка EMetasoundFrontendClassType::Template
744   Ветка default
745   Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missed EMetasoundFrontendClassType case coverage");
748 Возвращает MoveTemp(Node)
```

<a id="sym-682078"></a>

## Metasound::EngineTest::GetAllRegisteredNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 752 · function

```
void Metasound::EngineTest::GetAllRegisteredNodes(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands,bool bInIncludeDeprecatedNodes)
```

AST · строки 752–779

```
754 Объявляет — using namespace Frontend;
757 Объявляет — constexpr bool bIncludeUnloadedAssets = false;
758 Объявляет — ISearchEngine& NodeSearchEngine = ISearchEngine::Get();
759 Объявляет — TArray<FMetaSoundClassInfo> AllClasses = NodeSearchEngine.FindAllClasses(ISearchEngine::EResultVersion::All, bIncludeUnloadedAssets);
761 Перебор — for (const FMetaSoundClassInfo& NodeClass : AllClasses)
764   Если (NodeClass.ClassType == EMetasoundFrontendClassType::Template)
766     Переходит к следующей итерации — continue;
768   Иначе
768     Если (!bInIncludeDeprecatedNodes && EnumHasAnyFlags(NodeClass.AccessFlags, EMetasoundFrontendClassAccessFlags::Deprecated))
771       Переходит к следующей итерации — continue;
774   Вызывает OutBeautifiedNames.Add(FString::Printf(TEXT("%s %s"), *NodeClass.ClassName.ToString(), *NodeClass.Version.ToString()))
777   Вызывает OutTestCommands.Add(NodeClass.ToRegistryKey().ToString())
```

<a id="sym-682079"></a>

## Metasound::EngineTest::GetAllRegisteredNativeNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 781 · function

```
void Metasound::EngineTest::GetAllRegisteredNativeNodes(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands,bool bInIncludeDeprecatedNodes)
```

AST · строки 781–819

```
783 Объявляет — using namespace Frontend;
786 Объявляет — constexpr bool bIncludeUnloadedAssets = false;
787 Объявляет — ISearchEngine& NodeSearchEngine = Frontend::ISearchEngine::Get();
788 Объявляет — TArray<FMetaSoundClassInfo> AllClasses = NodeSearchEngine.FindAllClasses(Frontend::ISearchEngine::EResultVersion::All, bIncludeUnloadedAssets);
790 Объявляет — FMetasoundFrontendRegistryContainer* NodeRegistry = FMetasoundFrontendRegistryContainer::Get();
791 Вызывает check(nullptr != NodeRegistry)
793 Объявляет — IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get();
794 Перебор — for (const FMetaSoundClassInfo& NodeClass : AllClasses)
797   Если (NodeClass.ClassType == EMetasoundFrontendClassType::Template)
799     Переходит к следующей итерации — continue;
801   Иначе
801     Если (!bInIncludeDeprecatedNodes && EnumHasAnyFlags(NodeClass.AccessFlags, EMetasoundFrontendClassAccessFlags::Deprecated))
804       Переходит к следующей итерации — continue;
808   Объявляет — const FNodeRegistryKey NodeRegistryKey = NodeClass.ToRegistryKey();
809   Если (AssetManager && AssetManager->ContainsKey(NodeRegistryKey))
811     Переходит к следующей итерации — continue;
814   Вызывает OutBeautifiedNames.Add(FString::Printf(TEXT("%s %s"), *NodeClass.ClassName.ToString(), *NodeClass.Version.ToString()))
817   Вызывает OutTestCommands.Add(NodeRegistryKey.ToString())
```

<a id="sym-682080"></a>

## Metasound::EngineTest::CreateVariables

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 821 · function

```
void Metasound::EngineTest::CreateVariables(const FOperatorSettings & InOperatorSettings,FInputVertexInterfaceData & OutVertexData)
```

AST · строки 821–887

```
823 Объявляет — using namespace VertexDataPrivate;
832 Объявляет — Frontend::IDataTypeRegistry& DataTypeRegistry = Frontend::IDataTypeRegistry::Get();
834 Перебор — for (const FInputBinding& Binding : OutVertexData)
836   Объявляет — const FInputDataVertex& InputVertex = Binding.GetVertex();
838   Если (const Frontend::IDataTypeRegistryEntry* VariableEntry = DataTypeRegistry.FindDataTypeRegistryEntry(InputVertex.DataTypeName))
840     Если (VariableEntry->GetDataTypeInfo().bIsVariable)
843       Объявляет — FName UnderlyingDataTypeName = *InputVertex.DataTypeName.ToString().Replace(TEXT(METASOUND_DATA_TYPE_NAME_VARIABLE_TYPE_SPECIFIER), TEXT(""));
845       Если (const Frontend::IDataTypeRegistryEntry* DataTypeEntry = DataTypeRegistry.FindDataTypeRegistryEntry(UnderlyingDataTypeName))
847         Объявляет — TSharedPtr<const FNodeClassMetadata> VariableNodeMetadata = DataTypeEntry->GetVariableClassMetadata();
848         Если (!VariableNodeMetadata)
850           Переходит к следующей итерации — continue;
854         Объявляет — TUniquePtr<INode> VariableNode = DataTypeEntry->CreateVariableNode( DataTypeRegistry.CreateDefaultLiteral(UnderlyingDataTypeName), FNodeData{"VariableNodeName", FGuid::NewGuid(), VariableNodeMetadata->DefaultInterface});
858         Если (VariableNode.IsValid())
861           Объявляет — FInputVertexInterfaceData InputData(VariableNode->GetVertexInterface().GetInputInterface());
862           Объявляет — FBuildOperatorParams BuildParams { *VariableNode, InOperatorSettings, InputData, FMetasoundEnvironment{} };
869           Объявляет — FBuildResults OutResults;
870           Объявляет — TUniquePtr<IOperator> VariableOperator = VariableNode->GetDefaultOperatorFactory()->CreateOperator(BuildParams, OutResults);
872           Если (VariableOperator.IsValid())
875             Объявляет — FOutputVertexInterfaceData OutOperatorData;
876             Вызывает VariableOperator->BindOutputs(OutOperatorData)
877             Если (const FAnyDataReference* VariableRef = OutOperatorData.FindDataReference(METASOUND_GET_PARAM_NAME(VariableNames::OutputVariable)))
879               Вызывает OutVertexData.SetVertex(InputVertex.VertexName, *VariableRef)
```

<a id="sym-682081"></a>

## Metasound::EngineTest::CreateDefaultsAndVariables

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 889 · function

```
void Metasound::EngineTest::CreateDefaultsAndVariables(const FOperatorSettings & InOperatorSettings,FInputVertexInterfaceData & OutVertexData)
```

AST · строки 889–893

```
891 Вызывает Frontend::CreateDefaults(InOperatorSettings, OutVertexData)
892 Вызывает CreateVariables(InOperatorSettings, OutVertexData)
```

<a id="sym-682082"></a>

## Metasound::EngineTest::GetAudioMixerDevice

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 39 · prototype

```
Audio::FMixerDevice * Metasound::EngineTest::GetAudioMixerDevice()
```

[Разбор связанной реализации](symbols-0682.md#sym-682000)

Комментарий исходника

```
Return audio mixer device if one is available
```

<a id="sym-682083"></a>

## Metasound::EngineTest::GetSourceEnvironmentForTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 42 · prototype

```
FMetasoundEnvironment Metasound::EngineTest::GetSourceEnvironmentForTest()
```

[Разбор связанной реализации](symbols-0683.md#sym-682001)

Комментарий исходника

```
Create an example environment that generally exists for a UMetaSoundSoruce
```

<a id="sym-682084"></a>

## Metasound::EngineTest::GetPrettyName

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 45 · prototype

```
FString Metasound::EngineTest::GetPrettyName(const Frontend::FNodeRegistryKey & InRegistryKey)
```

Комментарий исходника

```
Return string for printing test errors
```

<a id="sym-682085"></a>

## Metasound::EngineTest::IDataReferenceAnalyzer::~IDataReferenceAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 50 · prototype

```
Metasound::EngineTest::IDataReferenceAnalyzer::~IDataReferenceAnalyzer()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682086"></a>

## Metasound::EngineTest::IDataReferenceAnalyzer::Copy

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 51 · prototype

```
FAnyDataReference Metasound::EngineTest::IDataReferenceAnalyzer::Copy(const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682087"></a>

## Metasound::EngineTest::IDataReferenceAnalyzer::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 52 · prototype

```
bool Metasound::EngineTest::IDataReferenceAnalyzer::IsEqual(const FAnyDataReference & InLHS,const FAnyDataReference & InRHS) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682088"></a>

## Metasound::EngineTest::IDataReferenceAnalyzer::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 53 · prototype

```
bool Metasound::EngineTest::IDataReferenceAnalyzer::IsValid(const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682089"></a>

## Metasound::EngineTest::IDataReferenceAnalyzer::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 54 · prototype

```
FString Metasound::EngineTest::IDataReferenceAnalyzer::ToString(const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682090"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CaptureValue

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 67 · prototype

```
void Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CaptureValue()
```

[Разбор связанной реализации](symbols-0683.md#sym-682021)

<a id="sym-682091"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 69 · prototype

```
bool Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceValid() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682022)

<a id="sym-682092"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceEqualToCapturedValue

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 71 · prototype

```
bool Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::IsDataReferenceEqualToCapturedValue() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682023)

<a id="sym-682093"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::DataReferenceToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 73 · prototype

```
FString Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::DataReferenceToString() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682024)

<a id="sym-682094"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CapturedValueToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 75 · prototype

```
FString Metasound::EngineTest::FOutputVertexDataTestController::FAnalyzableOutput::CapturedValueToString() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682025)

<a id="sym-682095"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::FOutputVertexDataTestController

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 78 · prototype

```
Metasound::EngineTest::FOutputVertexDataTestController::FOutputVertexDataTestController(const FOutputVertexInterface & InOutputInterface,const FOutputVertexInterfaceData & InOutputData)
```

[Разбор связанной реализации](symbols-0683.md#sym-682026)

<a id="sym-682096"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::GetNumAnalyzableOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 80 · prototype

```
int32 Metasound::EngineTest::FOutputVertexDataTestController::GetNumAnalyzableOutputs() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682027)

<a id="sym-682097"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::AreAllAnalyzableOutputsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 82 · prototype

```
bool Metasound::EngineTest::FOutputVertexDataTestController::AreAllAnalyzableOutputsValid() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682028)

<a id="sym-682098"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::CaptureCurrentOutputValues

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 84 · prototype

```
void Metasound::EngineTest::FOutputVertexDataTestController::CaptureCurrentOutputValues()
```

[Разбор связанной реализации](symbols-0683.md#sym-682029)

<a id="sym-682099"></a>

## Metasound::EngineTest::FOutputVertexDataTestController::AreAllOutputValuesEqualToCapturedValues

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 86 · prototype

```
bool Metasound::EngineTest::FOutputVertexDataTestController::AreAllOutputValuesEqualToCapturedValues() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682030)

<a id="sym-682100"></a>

## Metasound::EngineTest::IDataReferenceMutator::~IDataReferenceMutator

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 96 · prototype

```
Metasound::EngineTest::IDataReferenceMutator::~IDataReferenceMutator()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682101"></a>

## Metasound::EngineTest::IDataReferenceMutator::SetDefault

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 97 · prototype

```
void Metasound::EngineTest::IDataReferenceMutator::SetDefault(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682102"></a>

## Metasound::EngineTest::IDataReferenceMutator::SetMax

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 98 · prototype

```
void Metasound::EngineTest::IDataReferenceMutator::SetMax(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682103"></a>

## Metasound::EngineTest::IDataReferenceMutator::SetMin

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 99 · prototype

```
void Metasound::EngineTest::IDataReferenceMutator::SetMin(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682104"></a>

## Metasound::EngineTest::IDataReferenceMutator::SetRandom

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 100 · prototype

```
void Metasound::EngineTest::IDataReferenceMutator::SetRandom(const FOperatorSettings & InSettings,const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682105"></a>

## Metasound::EngineTest::IDataReferenceMutator::Copy

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 101 · prototype

```
FAnyDataReference Metasound::EngineTest::IDataReferenceMutator::Copy(const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682106"></a>

## Metasound::EngineTest::IDataReferenceMutator::SetValue

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 102 · prototype

```
void Metasound::EngineTest::IDataReferenceMutator::SetValue(const FAnyDataReference & InSrcDataRef,const FAnyDataReference & InDstDataRef) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682107"></a>

## Metasound::EngineTest::IDataReferenceMutator::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 103 · prototype

```
FString Metasound::EngineTest::IDataReferenceMutator::ToString(const FAnyDataReference & InDataRef) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-682108"></a>

## Metasound::EngineTest::FInputVertexDataTestController::FInputVertexDataTestController

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 119 · prototype

```
Metasound::EngineTest::FInputVertexDataTestController::FInputVertexDataTestController(const FOperatorSettings & InSettings,const FInputVertexInterface & InInputInterface,const FInputVertexInterfaceData & InInputData)
```

[Разбор связанной реализации](symbols-0683.md#sym-682068)

<a id="sym-682109"></a>

## Metasound::EngineTest::FInputVertexDataTestController::GetNumMutableInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 121 · prototype

```
int32 Metasound::EngineTest::FInputVertexDataTestController::GetNumMutableInputs() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682069)

<a id="sym-682110"></a>

## Metasound::EngineTest::FInputVertexDataTestController::GetInterfaceState

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 122 · prototype

```
FInterfaceState Metasound::EngineTest::FInputVertexDataTestController::GetInterfaceState() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682070)

<a id="sym-682111"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToState

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 124 · prototype

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToState(const FInterfaceState & InState)
```

[Разбор связанной реализации](symbols-0683.md#sym-682071)

<a id="sym-682112"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMin

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 125 · prototype

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMin()
```

[Разбор связанной реализации](symbols-0683.md#sym-682072)

<a id="sym-682113"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMax

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 126 · prototype

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToMax()
```

[Разбор связанной реализации](symbols-0683.md#sym-682073)

<a id="sym-682114"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToDefault

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 127 · prototype

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToDefault()
```

[Разбор связанной реализации](symbols-0683.md#sym-682074)

<a id="sym-682115"></a>

## Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToRandom

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 128 · prototype

```
void Metasound::EngineTest::FInputVertexDataTestController::SetMutableInputsToRandom()
```

[Разбор связанной реализации](symbols-0683.md#sym-682075)

<a id="sym-682116"></a>

## Metasound::EngineTest::FInputVertexDataTestController::GetInputValueStrings

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 129 · prototype

```
TArray<FString> Metasound::EngineTest::FInputVertexDataTestController::GetInputValueStrings() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682076)

<a id="sym-682117"></a>

## Metasound::EngineTest::CreateNodeFromRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 139 · prototype

```
TUniquePtr<INode> Metasound::EngineTest::CreateNodeFromRegistry(const Frontend::FNodeRegistryKey & InNodeRegistryKey)
```

[Разбор связанной реализации](symbols-0683.md#sym-682077)

Комментарий исходника

```
Create a node from a node registry key
```

<a id="sym-682118"></a>

## Metasound::EngineTest::GetAllRegisteredNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 142 · prototype

```
void Metasound::EngineTest::GetAllRegisteredNodes(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutNodeRegistryKeys,bool bInIncludeDeprecatedNodes)
```

[Разбор связанной реализации](symbols-0683.md#sym-682078)

Комментарий исходника

```
Return an array of all currently registered MetaSound nodes.
```

<a id="sym-682119"></a>

## Metasound::EngineTest::GetAllRegisteredNativeNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 145 · prototype

```
void Metasound::EngineTest::GetAllRegisteredNativeNodes(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutNodeRegistryKeys,bool bInIncludeDeprecatedNodes)
```

[Разбор связанной реализации](symbols-0683.md#sym-682079)

Комментарий исходника

```
Return an array of all currently registered native MetaSound nodes.
```

<a id="sym-682120"></a>

## Metasound::EngineTest::CreateVariables

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 148 · prototype

```
void Metasound::EngineTest::CreateVariables(const FOperatorSettings & InOperatorSettings,FInputVertexInterfaceData & OutVertexData)
```

[Разбор связанной реализации](symbols-0683.md#sym-682080)

Комментарий исходника

```
Create any variables that exist on the vertex interface.
```

<a id="sym-682121"></a>

## Metasound::EngineTest::CreateDefaultsAndVariables

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.h, строка 151 · prototype

```
void Metasound::EngineTest::CreateDefaultsAndVariables(const FOperatorSettings & InOperatorSettings,FInputVertexInterfaceData & OutVertexData)
```

[Разбор связанной реализации](symbols-0683.md#sym-682081)

Комментарий исходника

```
Create default references and variables for the vertex interface data.
```

<a id="sym-682122"></a>

## FMetasoundAutomatedNodeTest_Bind::GetTests

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Bind.cpp, строка 23 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMetasoundAutomatedNodeTest_Bind,"Audio.Metasound.AutomatedNodeTest.Bind",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FMetasoundAutomatedNodeTest_Bind::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 23–30

```
25 Объявляет — using namespace Metasound::EngineTest;
26 Объявляет — constexpr bool bIncludeDeprecatedNodes = false;
27 Вызывает GetAllRegisteredNativeNodes(OutBeautifiedNames, OutTestCommands, bIncludeDeprecatedNodes)
29 Вызывает UE_LOGF(LogMetaSound, Verbose, "Found %d metasound nodes to test", OutTestCommands.Num())
```

<a id="sym-682123"></a>

## FMetasoundAutomatedNodeTest_Bind::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Bind.cpp, строка 32 · function

```
bool FMetasoundAutomatedNodeTest_Bind::RunTest(const FString & InRegistryKeyString)
```

AST · строки 32–182

```
34 Объявляет — using namespace Metasound;
35 Объявляет — using namespace Metasound::EngineTest;
36 Объявляет — using namespace Metasound::Frontend;
38 Объявляет — static const FOperatorSettings OperatorSettings{48000 /* samplerate */, 100.f /* block rate */};
39 Объявляет — static const FMetasoundEnvironment SourceEnvironment = GetSourceEnvironmentForTest();
41 Объявляет — FNodeRegistryKey RegistryKey;
42 Если (!FNodeRegistryKey::Parse(InRegistryKeyString, RegistryKey))
44   Вызывает AddError(FString::Printf(TEXT("Failed to parse registry key string %s"), *InRegistryKeyString))
45   Возвращает false
48 Объявляет — TUniquePtr<INode> Node = CreateNodeFromRegistry(RegistryKey);
49 Если (!Node.IsValid())
51   Вызывает AddError(FString::Printf(TEXT("Failed to create node %s from registry"), *InRegistryKeyString))
52   Возвращает false
56 Объявляет — const FInputVertexInterface InputInterface = Node->GetVertexInterface().GetInputInterface();
57 Объявляет — FInputVertexInterfaceData BuildInputVertexData(InputInterface);
58 Вызывает CreateDefaultsAndVariables(OperatorSettings, BuildInputVertexData)
60 Объявляет — TArray<FVertexDataState> BuildInputVertexDataState;
61 Вызывает GetVertexInterfaceDataState(BuildInputVertexData, BuildInputVertexDataState)
64 Объявляет — FBuildOperatorParams BuildParams { *Node, OperatorSettings, BuildInputVertexData, SourceEnvironment };
73 Объявляет — FBuildResults BuildResults;
74 Объявляет — TUniquePtr<IOperator> Operator = Node->GetDefaultOperatorFactory()->CreateOperator(BuildParams, BuildResults);
75 Если (!Operator.IsValid())
77   Вызывает AddError(FString::Printf(TEXT("Failed to create operator from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey)))
78   Возвращает false
82 Объявляет — FVertexInterfaceData AfterBuildVertexData;
83 Вызывает Operator->BindInputs(AfterBuildVertexData.GetInputs())
84 Вызывает Operator->BindOutputs(AfterBuildVertexData.GetOutputs())
87 Перебор — for (const FInputDataVertex& InputVertex : InputInterface)
89   Объявляет — const bool bIsVertexBoundDuringBuild = BuildInputVertexData.IsVertexBound(InputVertex.VertexName);
90   Объявляет — const bool bIsVertexBoundAfterBuild = AfterBuildVertexData.GetInputs().IsVertexBound(InputVertex.VertexName);
92   Если (bIsVertexBoundDuringBuild && !bIsVertexBoundAfterBuild)
99     Вызывает AddError(FString::Printf(TEXT("Input vertex (%s) of node (%s) does not bind supplied input data. Check that CreateOperator(...) and BindInputs(...) are correctly implemented for the node's operator."), *InputVertex.VertexName.ToString(), *GetPrettyName(RegistryKey)))
101   Иначе
101     Если (bIsVertexBoundDuringBuild && bIsVertexBoundAfterBuild)
107       Если (InputVertex.AccessType != EVertexAccessType::Value)
109         Объявляет — const FAnyDataReference* BuildRef = BuildInputVertexData.FindDataReference(InputVertex.VertexName);
110         Вызывает check(BuildRef)
111         Объявляет — const FDataReferenceID BuildDataRefID = GetDataReferenceID(*BuildRef);
113         Объявляет — const FAnyDataReference* AfterBuildRef = AfterBuildVertexData.GetInputs().FindDataReference(InputVertex.VertexName);
114         Вызывает check(AfterBuildRef)
115         Объявляет — const FDataReferenceID AfterBuildDataRefID = GetDataReferenceID(*AfterBuildRef);
117         Если (BuildDataRefID != AfterBuildDataRefID)
124           Вызывает AddError(FString::Printf(TEXT("Input vertex (%s) of node (%s) binds different data than the supplied at input data. Check that CreateOperator(...) and BindInputs(...) are correctly implemented for the node's operator."), *InputVertex.VertexName.ToString(), *GetPrettyName(RegistryKey)))
131 Объявляет — TArray<FVertexDataState> AfterBuildInputVertexDataState;
132 Вызывает GetVertexInterfaceDataState(AfterBuildVertexData.GetInputs(), AfterBuildInputVertexDataState)
135 Объявляет — FInputVertexInterfaceData UpdateToInputVertexData(Node->GetVertexInterface().GetInputInterface());
136 Вызывает Frontend::CreateDefaults(OperatorSettings, UpdateToInputVertexData)
139 Объявляет — TSortedVertexNameMap<FAnyDataReference> ExpectedUpdates;
140 Вызывает CompareVertexInterfaceDataToPriorState(UpdateToInputVertexData, AfterBuildInputVertexDataState, ExpectedUpdates)
143 Вызывает Operator->BindInputs(UpdateToInputVertexData)
146 Объявляет — FVertexInterfaceData NewVertexData;
147 Вызывает Operator->BindInputs(NewVertexData.GetInputs())
148 Вызывает Operator->BindOutputs(NewVertexData.GetOutputs())
152 Объявляет — TSortedVertexNameMap<FAnyDataReference> ActualUpdates;
153 Вызывает CompareVertexInterfaceDataToPriorState(NewVertexData.GetInputs(), AfterBuildInputVertexDataState, ActualUpdates)
156 Перебор — for (const FInputDataVertex& InputVertex : InputInterface)
158   Объявляет — const bool bIsUpdateExpected = ExpectedUpdates.Contains(InputVertex.VertexName);
159   Объявляет — const bool bIsUpdateActualized = ActualUpdates.Contains(InputVertex.VertexName);
161   Если (bIsUpdateExpected && !bIsUpdateActualized)
168     Вызывает AddWarning(FString::Printf(TEXT("Input vertex (%s) of node (%s) does not reflect updated data reference when rebound. This node will not operator as expected in a dynamic graph. Check that CreateOperator(...) and BindInputs(...) are correctly implemented for the node's operator."), *InputVertex.VertexName.ToString(), *GetPrettyName(RegistryKey)))
170   Иначе
170     Если (!bIsUpdateExpected && bIsUpdateActualized)
177       Вызывает AddWarning(FString::Printf(TEXT("Input vertex (%s) of node (%s) reflects unintended updated of data reference when rebound. This node will not operator as expected in a dynamic graph. Check that CreateOperator(...) and BindInputs(...) are correctly implemented for the node's operator."), *InputVertex.VertexName.ToString(), *GetPrettyName(RegistryKey)))
181 Возвращает true
```

<a id="sym-682124"></a>

## FMetasoundAutomatedNodeTest_Reset::GetTests

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Reset.cpp, строка 22 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMetasoundAutomatedNodeTest_Reset,"Audio.Metasound.AutomatedNodeTest.Reset",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FMetasoundAutomatedNodeTest_Reset::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 22–29

```
24 Объявляет — using namespace Metasound::EngineTest;
25 Объявляет — constexpr bool bIncludeDeprecatedNodes = false;
26 Вызывает GetAllRegisteredNativeNodes(OutBeautifiedNames, OutTestCommands, bIncludeDeprecatedNodes)
28 Вызывает UE_LOGF(LogMetaSound, Verbose, "Found %d metasound nodes to test", OutTestCommands.Num())
```

<a id="sym-682125"></a>

## FMetasoundAutomatedNodeTest_Reset::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Reset.cpp, строка 31 · function

```
bool FMetasoundAutomatedNodeTest_Reset::RunTest(const FString & InRegistryKeyString)
```

AST · строки 31–184

```
33 Объявляет — using namespace Metasound;
34 Объявляет — using namespace Metasound::EngineTest;
35 Объявляет — using namespace Metasound::Frontend;
37 Объявляет — static const FOperatorSettings OperatorSettings{48000 /* samplerate */, 100.f /* block rate */};
38 Объявляет — static const FMetasoundEnvironment SourceEnvironment = GetSourceEnvironmentForTest();
40 Объявляет — FNodeRegistryKey RegistryKey;
41 Если (!FNodeRegistryKey::Parse(InRegistryKeyString, RegistryKey))
43   Вызывает AddError(FString::Printf(TEXT("Failed to parse registry key string %s"), *InRegistryKeyString))
44   Возвращает false
47 Объявляет — TUniquePtr<INode> Node = CreateNodeFromRegistry(RegistryKey);
48 Если (!Node.IsValid())
50   Вызывает AddError(FString::Printf(TEXT("Failed to create node %s from registry"), *InRegistryKeyString))
51   Возвращает false
55 Объявляет — FInputVertexInterface InputInterface = Node->GetVertexInterface().GetInputInterface();
56 Объявляет — FInputVertexInterfaceData InputVertexData(InputInterface);
57 Вызывает CreateDefaultsAndVariables(OperatorSettings, InputVertexData)
59 Объявляет — FInputVertexDataTestController InputTester(OperatorSettings, InputInterface, InputVertexData);
62 Объявляет — FBuildOperatorParams BuildParams { *Node, OperatorSettings, InputVertexData, SourceEnvironment };
70 Объявляет — IOperator::FResetParams ResetParams { OperatorSettings, SourceEnvironment };
78 Объявляет — auto RunTestIteration = [&]() { // Create the operator from the node factory FBuildResults BuildResults; TUniquePtr<IOperator> Operator = Node->GetDefaultOperatorFactory()->CreateOperator(BuildParams, BuildResults); if (!Operator.IsValid()) { AddError(FString::Printf(TEXT("Failed to create operator from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey))); return; } // Store a copy of the input values data values so the inputs // can be reset to this value later during the test. FInterfaceState InitialInputState = InputTester.GetInterfaceState(); // Bind to inputs and output data of operator. FVertexInterface VertexInterface = Node->GetVertexInterface(); FVertexInterfaceData VertexInterfaceData{VertexInterface}; Operator->BindInputs(VertexInterfaceData.GetInputs()); Operator->BindOutputs(VertexInterfaceData.GetOutputs()); // Create output tester which will analyzer outputs of operator. FOutputVertexDataTestController OutputTester{VertexInterface.GetOutputInterface(), VertexInterfaceData.GetOutputs()}; // Capture current state of outputs so they can be referenced at a later time. // The captured values are held within the OutputTester. OutputTester.CaptureCurrentOutputValues(); IOperator::FExecuteFunction OpExecFunc = Operator->GetExecuteFunction(); auto ConditionallyCallExecFunc = [&OpExecFunc] (IOperator* Operator) { if (OpExecFunc) { OpExecFunc(Operator); } }; IOperator::FPostExecuteFunction OpPostExecFunc = Operator->GetPostExecuteFunction(); auto ConditionallyCallPostExecFunc = [&OpPostExecFunc] (IOperator* Operator) { if (OpPostExecFunc) { OpPostExecFunc(Operator); } }; IOperator::FResetFunction OpResetFunc = Operator->GetResetFunction(); // Test execute function with input variations if (OpExecFunc || OpPostExecFunc) { ConditionallyCallExecFunc(Operator.Get()); ConditionallyCallPostExecFunc(Operator.Get()); if (InputTester.GetNumMutableInputs() > 0) { InputTester.SetMutableInputsToDefault(); ConditionallyCallExecFunc(Operator.Get()); ConditionallyCallPostExecFunc(Operator.Get()); InputTester.SetMutableInputsToMin(); ConditionallyCallExecFunc(Operator.Get()); ConditionallyCallPostExecFunc(Operator.Get()); InputTester.SetMutableInputsToMax(); ConditionallyCallExecFunc(Operator.Get()); ConditionallyCallPostExecFunc(Operator.Get()); InputTester.SetMutableInputsToRandom(); ConditionallyCallExecFunc(Operator.Get()); ConditionallyCallPostExecFunc(Operator.Get()); } } // Return inputs to initial state. InputTester.SetMutableInputsToState(InitialInputState); if (OpResetFunc) { OpResetFunc(Operator.Get(), ResetParams); } else if (OpExecFunc || OpPostExecFunc) { AddError(FString::Printf(TEXT("Missing Reset(...) function when execute function exists for node %s - %s"), *InRegistryKeyString, *GetPrettyName(RegistryKey))); } // Check that after returning all inputs to their original state and calling // reset on the operator, that all output values have returned to their initail state. if (!OutputTester.AreAllOutputValuesEqualToCapturedValues()) { AddError(FString::Printf(TEXT("Reset(...) function resulted in different starting conditions for node %s - %s"), *InRegistryKeyString, *GetPrettyName(RegistryKey))); } };
170 Вызывает InputTester.SetMutableInputsToDefault()
171 Вызывает RunTestIteration()
173 Если (InputTester.GetNumMutableInputs() > 0)
175   Вызывает InputTester.SetMutableInputsToMin()
176   Вызывает RunTestIteration()
177   Вызывает InputTester.SetMutableInputsToMax()
178   Вызывает RunTestIteration()
179   Вызывает InputTester.SetMutableInputsToRandom()
180   Вызывает RunTestIteration()
183 Возвращает true
```

<a id="sym-682126"></a>

## FMetasoundAutomatedNodeTest_Reset::RunTest::__anon065eefca0102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Reset.cpp, строка 79 · function

```
FMetasoundAutomatedNodeTest_Reset::RunTest::__anon065eefca0102()
```

Лямбда AST · строки 79–166

```
78 Захват лямбды — [&]
81 Объявляет — FBuildResults BuildResults;
82 Объявляет — TUniquePtr<IOperator> Operator = Node->GetDefaultOperatorFactory()->CreateOperator(BuildParams, BuildResults);
84 Если (!Operator.IsValid())
86   Вызывает AddError(FString::Printf(TEXT("Failed to create operator from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey)))
87   Завершает вызов без значения
92 Объявляет — FInterfaceState InitialInputState = InputTester.GetInterfaceState();
95 Объявляет — FVertexInterface VertexInterface = Node->GetVertexInterface();
96 Объявляет — FVertexInterfaceData VertexInterfaceData{VertexInterface};
97 Вызывает Operator->BindInputs(VertexInterfaceData.GetInputs())
98 Вызывает Operator->BindOutputs(VertexInterfaceData.GetOutputs())
101 Объявляет — FOutputVertexDataTestController OutputTester{VertexInterface.GetOutputInterface(), VertexInterfaceData.GetOutputs()};
105 Вызывает OutputTester.CaptureCurrentOutputValues()
107 Объявляет — IOperator::FExecuteFunction OpExecFunc = Operator->GetExecuteFunction();
108 Объявляет — auto ConditionallyCallExecFunc = [&OpExecFunc] (IOperator* Operator) { if (OpExecFunc) { OpExecFunc(Operator); } };
115 Объявляет — IOperator::FPostExecuteFunction OpPostExecFunc = Operator->GetPostExecuteFunction();
116 Объявляет — auto ConditionallyCallPostExecFunc = [&OpPostExecFunc] (IOperator* Operator) { if (OpPostExecFunc) { OpPostExecFunc(Operator); } };
123 Объявляет — IOperator::FResetFunction OpResetFunc = Operator->GetResetFunction();
126 Если (OpExecFunc || OpPostExecFunc)
128   Вызывает ConditionallyCallExecFunc(Operator.Get())
129   Вызывает ConditionallyCallPostExecFunc(Operator.Get())
131   Если (InputTester.GetNumMutableInputs() > 0)
133     Вызывает InputTester.SetMutableInputsToDefault()
134     Вызывает ConditionallyCallExecFunc(Operator.Get())
135     Вызывает ConditionallyCallPostExecFunc(Operator.Get())
136     Вызывает InputTester.SetMutableInputsToMin()
137     Вызывает ConditionallyCallExecFunc(Operator.Get())
138     Вызывает ConditionallyCallPostExecFunc(Operator.Get())
139     Вызывает InputTester.SetMutableInputsToMax()
140     Вызывает ConditionallyCallExecFunc(Operator.Get())
141     Вызывает ConditionallyCallPostExecFunc(Operator.Get())
142     Вызывает InputTester.SetMutableInputsToRandom()
143     Вызывает ConditionallyCallExecFunc(Operator.Get())
144     Вызывает ConditionallyCallPostExecFunc(Operator.Get())
149 Вызывает InputTester.SetMutableInputsToState(InitialInputState)
151 Если (OpResetFunc)
153   Вызывает OpResetFunc(Operator.Get(), ResetParams)
155 Иначе
155   Если (OpExecFunc || OpPostExecFunc)
157     Вызывает AddError(FString::Printf(TEXT("Missing Reset(...) function when execute function exists for node %s - %s"), *InRegistryKeyString, *GetPrettyName(RegistryKey)))
162 Если (!OutputTester.AreAllOutputValuesEqualToCapturedValues())
164   Вызывает AddError(FString::Printf(TEXT("Reset(...) function resulted in different starting conditions for node %s - %s"), *InRegistryKeyString, *GetPrettyName(RegistryKey)))
```

<a id="sym-682127"></a>

## FMetasoundAutomatedNodeTest_Reset::RunTest::__anon065eefca0102::__anon065eefca0202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Reset.cpp, строка 109 · function

```
FMetasoundAutomatedNodeTest_Reset::RunTest::__anon065eefca0102::__anon065eefca0202(IOperator* Operator)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [&OpExecFunc]
110 Если (OpExecFunc)
112   Вызывает OpExecFunc(Operator)
```

<a id="sym-682128"></a>

## FMetasoundAutomatedNodeTest_Reset::RunTest::__anon065eefca0102::__anon065eefca0302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_Reset.cpp, строка 117 · function

```
FMetasoundAutomatedNodeTest_Reset::RunTest::__anon065eefca0102::__anon065eefca0302(IOperator* Operator)
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [&OpPostExecFunc]
118 Если (OpPostExecFunc)
120   Вызывает OpPostExecFunc(Operator)
```

<a id="sym-682129"></a>

## FMetasoundAutomatedNodeTest_ValidOutputs::GetTests

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_ValidOutputs.cpp, строка 22 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMetasoundAutomatedNodeTest_ValidOutputs,"Audio.Metasound.AutomatedNodeTest.ValidOutputs",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FMetasoundAutomatedNodeTest_ValidOutputs::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 22–39

```
24 Объявляет — using namespace Metasound::EngineTest;
25 Объявляет — constexpr bool bIncludeDeprecatedNodes = false;
26 Вызывает GetAllRegisteredNativeNodes(OutBeautifiedNames, OutTestCommands, bIncludeDeprecatedNodes)
28 Объявляет — FAutomationTestFramework& TestFramework = FAutomationTestFramework::Get();
29 Перебор — for (const FString& ComplexTestName : OutBeautifiedNames)
31   Объявляет — bool Registered = TestFramework.RegisterComplexAutomationTestTags(this, ComplexTestName, TEXT("[MustPass]"));
32   Если (!Registered)
34     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to register automation test tags for test %ls", *ComplexTestName)
38 Вызывает UE_LOGF(LogMetaSound, Verbose, "Found %d metasound nodes to test", OutTestCommands.Num())
```

<a id="sym-682130"></a>

## FMetasoundAutomatedNodeTest_ValidOutputs::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_ValidOutputs.cpp, строка 41 · function

```
bool FMetasoundAutomatedNodeTest_ValidOutputs::RunTest(const FString & InRegistryKeyString)
```

AST · строки 41–182

```
43 Объявляет — using namespace Metasound;
44 Объявляет — using namespace Metasound::EngineTest;
45 Объявляет — using namespace Metasound::Frontend;
47 Объявляет — static const FOperatorSettings OperatorSettings{48000 /* samplerate */, 100.f /* block rate */};
48 Объявляет — static const FMetasoundEnvironment SourceEnvironment = GetSourceEnvironmentForTest();
50 Объявляет — FNodeRegistryKey RegistryKey;
51 Если (!FNodeRegistryKey::Parse(InRegistryKeyString, RegistryKey))
53   Вызывает AddError(FString::Printf(TEXT("Failed to parse registry key string %s"), *InRegistryKeyString))
54   Возвращает false
57 Объявляет — TUniquePtr<INode> Node = CreateNodeFromRegistry(RegistryKey);
58 Если (!Node.IsValid())
60   Вызывает AddError(FString::Printf(TEXT("Failed to create node %s from registry"), *InRegistryKeyString))
61   Возвращает false
65 Объявляет — FInputVertexInterface InputInterface = Node->GetVertexInterface().GetInputInterface();
66 Объявляет — FInputVertexInterfaceData InputVertexData(InputInterface);
67 Вызывает CreateDefaultsAndVariables(OperatorSettings, InputVertexData)
69 Объявляет — FInputVertexDataTestController InputTester(OperatorSettings, InputInterface, InputVertexData);
72 Объявляет — FBuildOperatorParams BuildParams { *Node, OperatorSettings, InputVertexData, SourceEnvironment };
80 Объявляет — IOperator::FResetParams ResetParams { OperatorSettings, SourceEnvironment };
88 Объявляет — auto RunTestIteration = [&]() { // Create the operator from the node factory FBuildResults BuildResults; TUniquePtr<IOperator> Operator = Node->GetDefaultOperatorFactory()->CreateOperator(BuildParams, BuildResults); if (!Operator.IsValid()) { AddError(FString::Printf(TEXT("Failed to create operator from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey))); return; } // Store a copy of the input values data values so the inputs // can be reset to this value later during the test. FInterfaceState InitialInputState = InputTester.GetInterfaceState(); // Bind to inputs and output data of operator. FVertexInterface VertexInterface = Node->GetVertexInterface(); FVertexInterfaceData VertexInterfaceData{VertexInterface}; Operator->BindInputs(VertexInterfaceData.GetInputs()); Operator->BindOutputs(VertexInterfaceData.GetOutputs()); // Create output tester which will analyzer outputs of operator. FOutputVertexDataTestController OutputTester{VertexInterface.GetOutputInterface(), VertexInterfaceData.GetOutputs()}; // Convenience method for printing errors if the OutputTester finds an error. auto CheckOutputValuesAreValid = [&]() { if (!OutputTester.AreAllAnalyzableOutputsValid()) { AddError(FString::Printf(TEXT("Invalid output value encountered from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey))); } }; // Initial values should all be valid. CheckOutputValuesAreValid(); // Capture current state of outputs so they can be referenced at a later time. // The captured values are held within the OutputTester. OutputTester.CaptureCurrentOutputValues(); IOperator::FExecuteFunction OpExecFunc = Operator->GetExecuteFunction(); IOperator::FResetFunction OpResetFunc = Operator->GetResetFunction(); // Test execute function with input variations if (OpExecFunc) { OpExecFunc(Operator.Get()); CheckOutputValuesAreValid(); if (InputTester.GetNumMutableInputs() > 0) { InputTester.SetMutableInputsToDefault(); OpExecFunc(Operator.Get()); CheckOutputValuesAreValid(); InputTester.SetMutableInputsToMin(); OpExecFunc(Operator.Get()); CheckOutputValuesAreValid(); InputTester.SetMutableInputsToMax(); OpExecFunc(Operator.Get()); CheckOutputValuesAreValid(); InputTester.SetMutableInputsToRandom(); OpExecFunc(Operator.Get()); CheckOutputValuesAreValid(); } } // Return inputs to initial state. InputTester.SetMutableInputsToState(InitialInputState); if (OpResetFunc) { OpResetFunc(Operator.Get(), ResetParams); CheckOutputValuesAreValid(); } };
168 Вызывает InputTester.SetMutableInputsToDefault()
169 Вызывает RunTestIteration()
171 Если (InputTester.GetNumMutableInputs() > 0)
173   Вызывает InputTester.SetMutableInputsToMin()
174   Вызывает RunTestIteration()
175   Вызывает InputTester.SetMutableInputsToMax()
176   Вызывает RunTestIteration()
177   Вызывает InputTester.SetMutableInputsToRandom()
178   Вызывает RunTestIteration()
181 Возвращает true
```

<a id="sym-682131"></a>

## FMetasoundAutomatedNodeTest_ValidOutputs::RunTest::__anon165d17db0102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_ValidOutputs.cpp, строка 89 · function

```
FMetasoundAutomatedNodeTest_ValidOutputs::RunTest::__anon165d17db0102()
```

Лямбда AST · строки 89–164

```
88 Захват лямбды — [&]
91 Объявляет — FBuildResults BuildResults;
92 Объявляет — TUniquePtr<IOperator> Operator = Node->GetDefaultOperatorFactory()->CreateOperator(BuildParams, BuildResults);
94 Если (!Operator.IsValid())
96   Вызывает AddError(FString::Printf(TEXT("Failed to create operator from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey)))
97   Завершает вызов без значения
103 Объявляет — FInterfaceState InitialInputState = InputTester.GetInterfaceState();
106 Объявляет — FVertexInterface VertexInterface = Node->GetVertexInterface();
107 Объявляет — FVertexInterfaceData VertexInterfaceData{VertexInterface};
108 Вызывает Operator->BindInputs(VertexInterfaceData.GetInputs())
109 Вызывает Operator->BindOutputs(VertexInterfaceData.GetOutputs())
112 Объявляет — FOutputVertexDataTestController OutputTester{VertexInterface.GetOutputInterface(), VertexInterfaceData.GetOutputs()};
114 Объявляет — auto CheckOutputValuesAreValid = [&]() { if (!OutputTester.AreAllAnalyzableOutputsValid()) { AddError(FString::Printf(TEXT("Invalid output value encountered from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey))); } };
122 Вызывает CheckOutputValuesAreValid()
126 Вызывает OutputTester.CaptureCurrentOutputValues()
128 Объявляет — IOperator::FExecuteFunction OpExecFunc = Operator->GetExecuteFunction();
129 Объявляет — IOperator::FResetFunction OpResetFunc = Operator->GetResetFunction();
131 Если (OpExecFunc)
133   Вызывает OpExecFunc(Operator.Get())
134   Вызывает CheckOutputValuesAreValid()
136   Если (InputTester.GetNumMutableInputs() > 0)
138     Вызывает InputTester.SetMutableInputsToDefault()
139     Вызывает OpExecFunc(Operator.Get())
140     Вызывает CheckOutputValuesAreValid()
142     Вызывает InputTester.SetMutableInputsToMin()
143     Вызывает OpExecFunc(Operator.Get())
144     Вызывает CheckOutputValuesAreValid()
146     Вызывает InputTester.SetMutableInputsToMax()
147     Вызывает OpExecFunc(Operator.Get())
148     Вызывает CheckOutputValuesAreValid()
150     Вызывает InputTester.SetMutableInputsToRandom()
151     Вызывает OpExecFunc(Operator.Get())
152     Вызывает CheckOutputValuesAreValid()
157 Вызывает InputTester.SetMutableInputsToState(InitialInputState)
159 Если (OpResetFunc)
161   Вызывает OpResetFunc(Operator.Get(), ResetParams)
162   Вызывает CheckOutputValuesAreValid()
```

<a id="sym-682132"></a>

## FMetasoundAutomatedNodeTest_ValidOutputs::RunTest::__anon165d17db0102::__anon165d17db0202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest_ValidOutputs.cpp, строка 115 · function

```
FMetasoundAutomatedNodeTest_ValidOutputs::RunTest::__anon165d17db0102::__anon165d17db0202()
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [&]
116 Если (!OutputTester.AreAllAnalyzableOutputsValid())
118   Вызывает AddError(FString::Printf(TEXT("Invalid output value encountered from node %s - %s."), *InRegistryKeyString, *GetPrettyName(RegistryKey)))
```

<a id="sym-682133"></a>

## FMetaSoundSourceBuilderDisconnectInputLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 7 · function

```
bool FMetaSoundSourceBuilderDisconnectInputLatentCommand::Update()
```

AST · строки 7–17

```
9 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
10 Если (Builder)
12   Вызывает Builder->DisconnectNodeInput(InputToDisconnect, Result)
13   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to disconnect MetaSound node's input"))
16 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-682134"></a>

## FMetaSoundSourceBuilderSetLiteralLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 19 · function

```
bool FMetaSoundSourceBuilderSetLiteralLatentCommand::Update()
```

AST · строки 19–29

```
21 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
22 Если (Builder)
24   Вызывает Builder->SetNodeInputDefault(NodeInput, NewValue, Result)
25   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to set MetaSound node's input default"))
28 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-682135"></a>

## FMetaSoundSourceBuilderRemoveNodeDefaultLiteralLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 31 · function

```
bool FMetaSoundSourceBuilderRemoveNodeDefaultLiteralLatentCommand::Update()
```

AST · строки 31–41

```
33 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
34 Если (Builder)
36   Вызывает Builder->RemoveNodeInputDefault(NodeInput, Result)
37   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to remove MetaSound node's input default"))
40 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-682136"></a>

## FMetaSoundSourceBuilderCreateAndConnectTriGeneratorNodeLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 43 · function

```
bool FMetaSoundSourceBuilderCreateAndConnectTriGeneratorNodeLatentCommand::Update()
```

AST · строки 43–60

```
45 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
46 Если (Builder)
49   Объявляет — FMetaSoundNodeHandle TriNode = Builder->AddNodeByClassName({ "UE", "Triangle", "Audio" }, Result, 1);
50   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && TriNode.IsSet(), TEXT("Failed to create node by class name 'UE:Triangle:Audio"))
52   Объявляет — FMetaSoundBuilderNodeOutputHandle TriNodeAudioOutput = Builder->FindNodeOutputByName(TriNode, "Audio", Result);
53   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to find Triangle Oscillator node output 'Audio'"))
55   Вызывает Builder->ConnectNodes(TriNodeAudioOutput, AudioOutNodeInput, Result)
56   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to connect 'Audio' Triangle Oscillator output to MetaSound graph's 'Mono Output'"))
59 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-682137"></a>

## FBuilderRemoveFromRootLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 62 · function

```
bool FBuilderRemoveFromRootLatentCommand::Update()
```

AST · строки 62–70

```
64 Если (Builder)
66   Вызывает Builder->RemoveFromRoot()
67   Возвращает true
69 Возвращает false
```

<a id="sym-682138"></a>

## FAudioMetaSoundBuilderInterfaceBindingConnectAndDisconnect::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 76 · function

```
FAudioMetaSoundBuilderInterfaceBindingConnectAndDisconnect::RunTest(const FString & Parameters)
```

AST · строки 76–141

```
78 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
79 Объявляет — using namespace Metasound::Engine;
81 Объявляет — const TArray<FName> InputInterfaces = { InputFormatMonoInterface::GetVersion().Name, InputFormatStereoInterface::GetVersion().Name, InputFormatQuadInterface::GetVersion().Name, InputFormatFiveDotOneInterface::GetVersion().Name, InputFormatSevenDotOneInterface::GetVersion().Name };
89 Объявляет — const TArray<FName> OutputInterfaces = { OutputFormatMonoInterface::GetVersion().Name, OutputFormatStereoInterface::GetVersion().Name, OutputFormatQuadInterface::GetVersion().Name, OutputFormatFiveDotOneInterface::GetVersion().Name, OutputFormatSevenDotOneInterface::GetVersion().Name };
98 Объявляет — auto MakePatchName = [](FName InterfaceName) { return FString::Printf(TEXT("%s Patch"), *InterfaceName.ToString()); };
99 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
100 Перебор — for (const FName& InputInterface : InputInterfaces)
102   Если (UMetaSoundPatch* InputBuilder = CreatePatchFromBuilder(*this, MakePatchName(InputInterface), { InputInterface }))
104     Перебор — for (const FName& OutputInterface : OutputInterfaces)
106       Если (UMetaSoundPatch* OutputBuilder = CreatePatchFromBuilder(*this, MakePatchName(OutputInterface), { OutputInterface }))
108         Объявляет — const FString BindBuilderName = FString::Printf(TEXT("%s to %s Binding"), *OutputInterface.ToString(), *InputInterface.ToString());
109         Объявляет — UMetaSoundPatchBuilder& BindingBuilder = CreatePatchBuilderChecked(*this, *BindBuilderName, { InputInterface, OutputInterface });
110         Объявляет — FMetaSoundNodeHandle InputInterfaceNode = BindingBuilder.AddNode(TScriptInterface<IMetaSoundDocumentInterface>(InputBuilder), Result);
111         Объявляет — FMetaSoundNodeHandle OutputInterfaceNode = BindingBuilder.AddNode(TScriptInterface<IMetaSoundDocumentInterface>(OutputBuilder), Result);
112         Вызывает BindingBuilder.ConnectNodesByInterfaceBindings(OutputInterfaceNode, InputInterfaceNode, Result)
113         Вызывает AddErrorIfFalse( Result == EMetaSoundBuilderResult::Succeeded, FString::Printf(TEXT("Failed to connect nodes via binding with interface '%s' to '%s'"), *OutputInterface.ToString(), *InputInterface.ToString()) )
118         Вызывает BindingBuilder.DisconnectNodesByInterfaceBindings(OutputInterfaceNode, InputInterfaceNode, Result)
119         Вызывает AddErrorIfFalse( Result == EMetaSoundBuilderResult::Succeeded, FString::Printf(TEXT("Failed to disconnect nodes via binding with interface '%s' to '%s'"), *OutputInterface.ToString(), *InputInterface.ToString()) )
124         Вызывает BindingBuilder.ConnectNodeInputsToMatchingGraphInterfaceInputs(InputInterfaceNode, Result)
125         Вызывает AddErrorIfFalse( Result == EMetaSoundBuilderResult::Succeeded, FString::Printf(TEXT("Failed to connect input node with matching graph interface inputs: interface '%s'"), *InputInterface.ToString()) )
130         Вызывает BindingBuilder.ConnectNodeOutputsToMatchingGraphInterfaceOutputs(OutputInterfaceNode, Result)
131         Вызывает AddErrorIfFalse( Result == EMetaSoundBuilderResult::Succeeded, FString::Printf(TEXT("Failed to connect output node with matching graph interface outputs: interface '%s'"), *OutputInterface.ToString()) )
140 Возвращает true
```

<a id="sym-682139"></a>

## FAudioMetaSoundBuilderInterfaceBindingConnectAndDisconnect::RunTest::__anonea8cdb250102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 98 · function

```
FAudioMetaSoundBuilderInterfaceBindingConnectAndDisconnect::RunTest::__anonea8cdb250102(FName InterfaceName)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает FString::Printf(TEXT("%s Patch"), *InterfaceName.ToString())
```

<a id="sym-682140"></a>

## FAudioMetaSoundNodeClassQueryFunctions::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 146 · function

```
FAudioMetaSoundNodeClassQueryFunctions::RunTest(const FString & Parameters)
```

AST · строки 146–222

```
148 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
149 Объявляет — using namespace Metasound;
150 Объявляет — using namespace Metasound::Frontend;
152 Объявляет — constexpr float NodeDefaultFreq = 100.0f;
154 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
155 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "DefaultLiteralAssignment_Test", { });
158 Объявляет — const FMetaSoundNodeHandle OscNode = Builder.AddNodeByClassName({ "UE", "Sine", "Audio" }, Result, 1);
159 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNode.IsSet(), TEXT("Failed to create new MetaSound node by class name"))
162 Объявляет — const FMetaSoundBuilderNodeInputHandle OscNodeFrequencyInput = Builder.FindNodeInputByName(OscNode, "Frequency", Result);
163 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNodeFrequencyInput.IsSet(), TEXT("Failed to find Sine Oscillator node input 'Frequency'"))
165 Объявляет — FMetasoundFrontendLiteral Literal;
166 Вызывает Literal.Set(100.0f)
168 Вызывает Builder.SetNodeInputDefault(OscNodeFrequencyInput, Literal, Result)
169 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to 'SetNodeInputDefault'"))
171 Записывает в Literal значение Builder.GetNodeInputDefault(OscNodeFrequencyInput, Result)
172 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to 'GetNodeInputDefault'"))
174 Объявляет — float Freq = 0.0f;
175 Объявляет — bool bLiteralIsFloat = Literal.TryGet(Freq);
176 Вызывает AddErrorIfFalse(bLiteralIsFloat, TEXT("Failed to retrieve node literal as 'float'"))
177 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(NodeDefaultFreq, Freq), TEXT("'Freq' node default not set to provided default"))
179 Вызывает Builder.RemoveNodeInputDefault(OscNodeFrequencyInput, Result)
180 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to 'RemoveNodeInputDefault'"))
182 Записывает в Literal значение Builder.GetNodeInputClassDefault(OscNodeFrequencyInput, Result)
183 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to 'GetNodeInputClassDefault' on c++ Sin Osc node"))
185 Записывает в bLiteralIsFloat значение Literal.TryGet(Freq)
186 Вызывает AddErrorIfFalse(bLiteralIsFloat, TEXT("Failed to retrieve class input literal as 'float'"))
187 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(440.0f, Freq), TEXT("'Freq' node default not set to expected sin freq default of 440.0f Hz"))
191 Вызывает Literal.Set(123.0f)
192 Объявляет — const FMetaSoundBuilderNodeInputHandle InputTest = Builder.AddGraphOutputNode("Output", GetMetasoundDataTypeName<float>(), Literal, Result);
193 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && InputTest.IsSet(), TEXT("Failed to create new MetaSound graph input"))
195 Записывает в bLiteralIsFloat значение Literal.TryGet(Freq)
196 Вызывает AddErrorIfFalse(bLiteralIsFloat, TEXT("Failed to retrieve class input literal as 'float'"))
197 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(123.0f, Freq), TEXT("'Freq' node default not set to expected sin freq default of 440.0f Hz"))
199 Объявляет — const bool bIsConstructorPin = Builder.GetNodeInputIsConstructorPin(InputTest);
200 Вызывает AddErrorIfFalse(!bIsConstructorPin, TEXT("Pin is not constructor pin but GetNodeInputIsConstructorPin is returning true"))
205 Объявляет — const FMetaSoundBuilderNodeInputHandle CtorTest = Builder.AddGraphOutputNode("CtorOutputTest", GetMetasoundDataTypeName<float>(), Literal, Result, true);
206 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && CtorTest.IsSet(), TEXT("Failed to create new MetaSound graph input"))
208 Объявляет — const bool bIsConstructorPin = Builder.GetNodeInputIsConstructorPin(CtorTest);
209 Вызывает AddErrorIfFalse(bIsConstructorPin, TEXT("Output handle is constructor pin but GetNodeInputIsConstructorPin is returning false"))
214 Объявляет — const FMetaSoundBuilderNodeOutputHandle CtorTest = Builder.AddGraphInputNode("CtorOutput", GetMetasoundDataTypeName<float>(), Literal, Result, true);
215 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && CtorTest.IsSet(), TEXT("Failed to create new MetaSound graph input"))
217 Объявляет — const bool bIsConstructorPin = Builder.GetNodeOutputIsConstructorPin(CtorTest);
218 Вызывает AddErrorIfFalse(bIsConstructorPin, TEXT("Input handle is constructor pin but GetNodeInputIsConstructorPin is returning false"))
221 Возвращает true
```

<a id="sym-682141"></a>

## FAudioMetaSoundInjectTemplateNodes::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 226 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioMetaSoundInjectTemplateNodes,"Audio.Metasound.Builder.InjectInputTemplateNodes",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioMetaSoundInjectTemplateNodes::RunTest(const FString & Parameters)
```

AST · строки 226–280

```
228 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
229 Объявляет — using namespace Metasound;
230 Объявляет — using namespace Metasound::Frontend;
232 Объявляет — constexpr float NodeDefaultFreq = 100.0f;
234 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
235 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "TemplateInputInjection_Test", { });
238 Объявляет — const FMetaSoundNodeHandle OscNode = Builder.AddNodeByClassName({ "UE", "Sine", "Audio" }, Result, 1);
239 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNode.IsSet(), TEXT("Failed to create new MetaSound node by class name"))
241 Объявляет — auto MakeAndConnectSinInputToGraphInput = [&](FName InputName, FName TypeName, const FVector2D* Location, const FMetasoundFrontendLiteral& InLiteral, bool bIsCtorPin) { const FMetaSoundBuilderNodeOutputHandle InputNodeOutputHandle = Builder.AddGraphInputNode(InputName, TypeName, InLiteral, Result, bIsCtorPin); AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && InputNodeOutputHandle.IsSet(), TEXT("Failed to create new MetaSound graph input")); const FMetaSoundBuilderNodeInputHandle OscNodeInput = Builder.FindNodeInputByName(OscNode, InputName, Result); AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNodeInput.IsSet(), TEXT("Failed to find Sine Oscillator node input")); Builder.ConnectNodes(InputNodeOutputHandle, OscNodeInput, Result); AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to connect input node to node input")); #if WITH_EDITOR if (Location) { Builder.SetNodeLocation(FMetaSoundNodeHandle{ InputNodeOutputHandle.NodeID }, *Location, Result); AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to set input node location")); } #endif // WITH_EDITOR };
260 Объявляет — FMetasoundFrontendLiteral Literal;
262 Вызывает Literal.Set(true)
263 Вызывает MakeAndConnectSinInputToGraphInput("Enabled", GetMetasoundDataTypeName<bool>(), nullptr, Literal, true)
265 Вызывает Literal.Set(100.0f)
266 Объявляет — FVector2D FreqLoc(100, 100);
267 Вызывает MakeAndConnectSinInputToGraphInput("Frequency", GetMetasoundDataTypeName<float>(), nullptr, Literal, false)
269 Вызывает Literal.Set(FMetasoundFrontendLiteral::FDefault { })
270 Объявляет — FVector2D SyncLoc(300, 300);
271 Вызывает MakeAndConnectSinInputToGraphInput("Sync", GetMetasoundDataTypeName<FTrigger>(), nullptr, Literal, false)
273 Ветка препроцессора — #if WITH_EDITOR
274   Объявляет — constexpr bool bForceNodeCreation = false;
275   Вызывает Builder.InjectInputTemplateNodes(bForceNodeCreation, Result)
276   Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to inject input template node"))
279 Возвращает true
```

<a id="sym-682142"></a>

## FAudioMetaSoundInjectTemplateNodes::RunTest::__anonea8cdb250202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.cpp, строка 242 · function

```
FAudioMetaSoundInjectTemplateNodes::RunTest::__anonea8cdb250202(FName InputName, FName TypeName, const FVector2D* Location, const FMetasoundFrontendLiteral& InLiteral, bool bIsCtorPin)
```

Лямбда AST · строки 242–259

```
241 Захват лямбды — [&]
243 Объявляет — const FMetaSoundBuilderNodeOutputHandle InputNodeOutputHandle = Builder.AddGraphInputNode(InputName, TypeName, InLiteral, Result, bIsCtorPin);
244 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && InputNodeOutputHandle.IsSet(), TEXT("Failed to create new MetaSound graph input"))
246 Объявляет — const FMetaSoundBuilderNodeInputHandle OscNodeInput = Builder.FindNodeInputByName(OscNode, InputName, Result);
247 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNodeInput.IsSet(), TEXT("Failed to find Sine Oscillator node input"))
249 Вызывает Builder.ConnectNodes(InputNodeOutputHandle, OscNodeInput, Result)
250 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to connect input node to node input"))
252 Ветка препроцессора — #if WITH_EDITOR
253   Если (Location)
255     Вызывает Builder.SetNodeLocation(FMetaSoundNodeHandle{ InputNodeOutputHandle.NodeID }, *Location, Result)
256     Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to set input node location"))
```

<a id="sym-682143"></a>

## EngineTestMetaSoundPatchBuilderPrivate::CreatePatchBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 26 · function

```
UMetaSoundPatchBuilder & EngineTestMetaSoundPatchBuilderPrivate::CreatePatchBuilderChecked(FAutomationTestBase & Test,FName BuilderName,const TArray<FName> & InterfaceNamesToAdd)
```

Границы Ctags · строки 26–40

```
28 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
29 Объявляет — UMetaSoundPatchBuilder* Builder = UMetaSoundBuilderSubsystem::GetChecked().CreatePatchBuilder(BuilderName, Result);
30 Вызывает checkf(Builder, TEXT("Failed to create MetaSoundPatchBuilder '%s', required for all further testing."), *BuilderName.ToString())
31 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Builder created but CreatePatchBuilder did not result in 'Succeeded' state"))
33 Перебор — for (const FName& InterfaceName : InterfaceNamesToAdd)
35   Вызывает Builder->AddInterface(InterfaceName, Result)
36   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, FString::Printf(TEXT("Failed to add initial interface '%s' to MetaSound patch"), *InterfaceName.ToString()))
39 Возвращает *Builder
```

<a id="sym-682144"></a>

## EngineTestMetaSoundPatchBuilderPrivate::CreatePatchFromBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 42 · function

```
UMetaSoundPatch * EngineTestMetaSoundPatchBuilderPrivate::CreatePatchFromBuilder(FAutomationTestBase & Test,const FString & PatchName,const TArray<FName> & InterfaceNamesToAdd)
```

AST · строки 42–49

```
44 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(Test, FName(PatchName + TEXT(" Builder")), InterfaceNamesToAdd);
46 Объявляет — UMetaSoundPatch* InputPatch = CastChecked<UMetaSoundPatch>(Builder.BuildNewMetaSound(FName(PatchName)).GetObject());
47 Вызывает Test.AddErrorIfFalse(InputPatch != nullptr, FString::Printf(TEXT("Failed to build MetaSound patch '%s'"), *PatchName))
48 Возвращает InputPatch
```

<a id="sym-682145"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 53 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FMetaSoundSourceBuilderDisconnectInputLatentCommand,FAutomationTestBase &,Test,UMetaSoundBuilderBase *,Builder,FMetaSoundBuilderNodeInputHandle,InputToDisconnect)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-682146"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 55 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER(FMetaSoundSourceBuilderSetLiteralLatentCommand,FAutomationTestBase &,Test,UMetaSoundBuilderBase *,Builder,FMetaSoundBuilderNodeInputHandle,NodeInput,FMetasoundFrontendLiteral,NewValue)
```

[Одноимённые определения макроса](macros.md#macro-417)

<a id="sym-682147"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 57 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FMetaSoundSourceBuilderRemoveNodeDefaultLiteralLatentCommand,FAutomationTestBase &,Test,UMetaSoundBuilderBase *,Builder,FMetaSoundBuilderNodeInputHandle,NodeInput)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-682148"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 59 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FMetaSoundSourceBuilderCreateAndConnectTriGeneratorNodeLatentCommand,FAutomationTestBase &,Test,UMetaSoundSourceBuilder *,Builder,FMetaSoundBuilderNodeInputHandle,AudioOutNodeInput)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-682149"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundBuilder.h, строка 61 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FBuilderRemoveFromRootLatentCommand,UMetaSoundBuilderBase *,Builder)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-682150"></a>

## EngineTestMetaSoundSourcePrivate::GetPluginContentDirectory

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 35 · function

```
FString EngineTestMetaSoundSourcePrivate::GetPluginContentDirectory()
```

AST · строки 35–43

```
37 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("Metasound"));
38 Если (ensure(Plugin.IsValid()))
40   Возвращает Plugin->GetContentDir()
42 Возвращает FString()
```

<a id="sym-682151"></a>

## EngineTestMetaSoundSourcePrivate::GetPathToTestFilesDir

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 45 · function

```
FString EngineTestMetaSoundSourcePrivate::GetPathToTestFilesDir()
```

AST · строки 45–53

```
47 Объявляет — FString OutPath = FPaths::Combine(GetPluginContentDirectory(), TEXT("Test"));
49 Записывает в OutPath значение FPaths::ConvertRelativePathToFull(OutPath)
50 Вызывает FPaths::NormalizeDirectoryName(OutPath)
52 Возвращает OutPath
```

<a id="sym-682152"></a>

## EngineTestMetaSoundSourcePrivate::GetPathToGeneratedFilesDir

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 55 · function

```
FString EngineTestMetaSoundSourcePrivate::GetPathToGeneratedFilesDir()
```

AST · строки 55–63

```
57 Объявляет — FString OutPath = FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("Metasounds"));
59 Записывает в OutPath значение FPaths::ConvertRelativePathToFull(OutPath)
60 Вызывает FPaths::NormalizeDirectoryName(OutPath)
62 Возвращает OutPath
```

<a id="sym-682153"></a>

## EngineTestMetaSoundSourcePrivate::GetPathToGeneratedAssetsDir

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 65 · function

```
FString EngineTestMetaSoundSourcePrivate::GetPathToGeneratedAssetsDir()
```

AST · строки 65–70

```
67 Объявляет — FString OutPath = TEXT("/Game/Metasound/Generated/");
68 Вызывает FPaths::NormalizeDirectoryName(OutPath)
69 Возвращает OutPath
```

<a id="sym-682154"></a>

## EngineTestMetaSoundSourcePrivate::AddNode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 72 · function

```
Metasound::Frontend::FNodeHandle EngineTestMetaSoundSourcePrivate::AddNode(Metasound::Frontend::IGraphController & InGraph,const Metasound::FNodeClassName & InClassName,int32 InMajorVersion)
```

AST с фрагментами · строки 72–85

```
74 Объявляет — Metasound::Frontend::FNodeHandle Node = Metasound::Frontend::INodeController::GetInvalidHandle();
75 Объявляет — FMetasoundFrontendClass NodeClass;
77 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ensure(Metasound::Frontend::ISearchEngine::Get().FindClassWithHighestMinorVersion(InClassName, InMajorVersion, NodeClass)))
80 Записывает в Node значение InGraph.AddNode(NodeClass.Metadata)
81 Вызывает check(Node->IsValid())
83 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Node;
```

<a id="sym-682155"></a>

## EngineTestMetaSoundSourcePrivate::CreateSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 87 · function

```
UMetaSoundSourceBuilder & EngineTestMetaSoundSourcePrivate::CreateSourceBuilder(FAutomationTestBase & Test,EMetaSoundOutputAudioFormat OutputFormat,bool bIsOneShot,EngineTestMetaSoundSourcePrivate::FInitTestBuilderSourceOutput & Output)
```

Границы Ctags · строки 87–111

```
93 Объявляет — using namespace Audio;
94 Объявляет — using namespace Metasound;
95 Объявляет — using namespace Metasound::Engine;
96 Объявляет — using namespace Metasound::Frontend;
98 Объявляет — EMetaSoundBuilderResult Result;
99 Объявляет — UMetaSoundSourceBuilder* Builder = UMetaSoundBuilderSubsystem::GetChecked().CreateSourceBuilder( "Unit Test Graph Builder", Output.OnPlayOutput, Output.OnFinishedInput, Output.AudioOutNodeInputs, Result, OutputFormat, bIsOneShot);
107 Вызывает checkf(Builder, TEXT("Failed to create MetaSoundSourceBuilder"))
108 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Builder created but CreateSourceBuilder did not result in 'Succeeded' state"))
110 Возвращает *Builder
```

<a id="sym-682156"></a>

## EngineTestMetaSoundSourcePrivate::CreateMonoSourceSinGenBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 113 · function

```
UMetaSoundSourceBuilder & EngineTestMetaSoundSourcePrivate::CreateMonoSourceSinGenBuilder(FAutomationTestBase & Test,FMetaSoundBuilderNodeInputHandle * GenInputNodeFreq=nullptr,FMetaSoundBuilderNodeInputHandle * MonoOutNodeInput=nullptr,float InDefaultFreq=100.f)
```

Границы Ctags · строки 113–176

```
119 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
120 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
121 Объявляет — using namespace Metasound;
122 Объявляет — using namespace Metasound::Engine;
123 Объявляет — using namespace Metasound::Frontend;
125 Объявляет — constexpr EMetaSoundOutputAudioFormat OutputFormat = EMetaSoundOutputAudioFormat::Mono;
126 Объявляет — constexpr bool bIsOneShot = false;
127 Объявляет — FInitTestBuilderSourceOutput Output;
128 Объявляет — UMetaSoundSourceBuilder& Builder = CreateSourceBuilder(Test, OutputFormat, bIsOneShot, Output);
130 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
131 Если (MonoOutNodeInput)
133   Записывает в *MonoOutNodeInput значение { }
137 Объявляет — const FMetaSoundNodeHandle OnPlayOutputNode = Builder.FindGraphInputNode(SourceInterface::Inputs::OnPlay, Result);
138 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OnPlayOutputNode.IsSet(), TEXT("Failed to create MetaSound OnPlay input"))
141 Объявляет — FMetasoundFrontendLiteral DefaultFreq;
142 Вызывает DefaultFreq.Set(InDefaultFreq)
143 Объявляет — const FMetaSoundBuilderNodeOutputHandle FrequencyNodeOutput = Builder.AddGraphInputNode("Frequency", GetMetasoundDataTypeName<float>(), DefaultFreq, Result);
144 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && FrequencyNodeOutput.IsSet(), TEXT("Failed to create new MetaSound graph input"))
147 Объявляет — const FMetaSoundNodeHandle OscNode = Builder.AddNodeByClassName({ "UE", "Sine", "Audio" }, Result, 1);
148 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNode.IsSet(), TEXT("Failed to create new MetaSound node by class name"))
151 Объявляет — const FMetaSoundBuilderNodeInputHandle OscNodeFrequencyInput = Builder.FindNodeInputByName(OscNode, "Frequency", Result);
152 Если (GenInputNodeFreq)
154   Записывает в *GenInputNodeFreq значение OscNodeFrequencyInput
156 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNodeFrequencyInput.IsSet(), TEXT("Failed to find Sine Oscillator node input 'Frequency'"))
158 Объявляет — const FMetaSoundBuilderNodeOutputHandle OscNodeAudioOutput = Builder.FindNodeOutputByName(OscNode, "Audio", Result);
159 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded && OscNodeAudioOutput.IsSet(), TEXT("Failed to find Sine Oscillator node output 'Audio'"))
162 Вызывает Builder.ConnectNodes(FrequencyNodeOutput, OscNodeFrequencyInput, Result)
163 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to connect 'Frequency' input to node input 'Frequency'"))
166 Вызывает Test.AddErrorIfFalse(Output.AudioOutNodeInputs.Num() == 1, TEXT("Should only ever have one output node for mono"))
167 Если (MonoOutNodeInput)
169   Записывает в *MonoOutNodeInput значение Output.AudioOutNodeInputs.Last()
172 Вызывает Builder.ConnectNodes(OscNodeAudioOutput, Output.AudioOutNodeInputs.Last(), Result)
173 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to connect 'Audio' Sine Oscillator output to MetaSound graph's 'Mono Output'"))
175 Возвращает Builder
```

<a id="sym-682157"></a>

## EngineTestMetaSoundSourcePrivate::CreateMonoSourceDocument

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 178 · function

```
FMetasoundFrontendDocument EngineTestMetaSoundSourcePrivate::CreateMonoSourceDocument()
```

AST · строки 178–245

```
180 Объявляет — using namespace Audio;
181 Объявляет — using namespace Metasound;
182 Объявляет — using namespace Metasound::Engine;
183 Объявляет — using namespace Metasound::Frontend;
188 Объявляет — FMetasoundFrontendDocument Document;
189 Записывает в Document.RootGraph.ID значение FGuid::NewGuid()
191 Вызывает FMetaSoundFrontendDocumentBuilder::InitGraphClassMetadata(Document.RootGraph.Metadata)
192 Вызывает Document.RootGraph.InitDefaultGraphPage()
194 Объявляет — FDocumentHandle DocumentHandle = IDocumentController::CreateDocumentHandle(Document);
195 Объявляет — FGraphHandle RootGraph = DocumentHandle->GetRootGraph();
196 Вызывает check(RootGraph->IsValid())
199 Объявляет — FModifyRootGraphInterfaces InterfaceTransform( { }, { SourceInterface::GetVersion(), SourceOneShotInterface::GetVersion(), OutputFormatMonoInterface::GetVersion() });
206 Вызывает InterfaceTransform.Transform(DocumentHandle)
209 Объявляет — FNodeHandle OnPlayOutputNode = RootGraph->GetInputNodeWithName(SourceInterface::Inputs::OnPlay);
210 Вызывает check(OnPlayOutputNode->IsValid())
213 Объявляет — FMetasoundFrontendClassInput FrequencyInput;
214 Записывает в FrequencyInput.Name значение "Frequency"
215 Записывает в FrequencyInput.TypeName значение GetMetasoundDataTypeName<float>()
216 Записывает в FrequencyInput.VertexID значение FGuid::NewGuid()
217 Вызывает FrequencyInput.InitDefault().Set(100.f)
218 Объявляет — FNodeHandle FrequencyInputNode = RootGraph->AddInputVertex(FrequencyInput);
219 Вызывает check(FrequencyInputNode->IsValid())
222 Объявляет — FNodeHandle OnFinishedOutputNode = RootGraph->GetOutputNodeWithName(SourceOneShotInterface::Outputs::OnFinished);
223 Вызывает check(OnFinishedOutputNode->IsValid())
226 Объявляет — FNodeHandle AudioOutputNode = RootGraph->GetOutputNodeWithName(OutputFormatMonoInterface::Outputs::MonoOut);
227 Вызывает check(AudioOutputNode->IsValid())
230 Объявляет — FNodeHandle OscNode = AddNode(*RootGraph, { "UE", "Sine", "Audio" }, 1);
235 Объявляет — FOutputHandle OutputToConnect = FrequencyInputNode->GetOutputWithVertexName("Frequency");
236 Объявляет — FInputHandle InputToConnect = OscNode->GetInputWithVertexName("Frequency");
237 Вызывает ensure(InputToConnect->Connect(*OutputToConnect))
240 Записывает в OutputToConnect значение OscNode->GetOutputWithVertexName("Audio")
241 Записывает в InputToConnect значение AudioOutputNode->GetInputWithVertexName(OutputFormatMonoInterface::Outputs::MonoOut)
242 Вызывает ensure(InputToConnect->Connect(*OutputToConnect))
244 Возвращает Document
```

<a id="sym-682158"></a>

## EngineTestMetaSoundSourcePrivate::CreateTestComponent

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 247 · function

```
UAudioComponent * EngineTestMetaSoundSourcePrivate::CreateTestComponent(FAutomationTestBase & Test,USoundBase * Sound=nullptr,bool bAddToRoot=true)
```

AST · строки 247–275

```
249 Если (FAudioDevice* AudioDevice = GEngine->GetMainAudioDeviceRaw())
251   Объявляет — UAudioComponent* AudioComponent = NewObject<UAudioComponent>();
252   Вызывает Test.AddErrorIfFalse(AudioComponent != nullptr, "Failed to create test audio component")
254   Если (AudioComponent)
256     Записывает в AudioComponent->bAutoActivate значение false
257     Записывает в AudioComponent->bIsUISound значение true
258     Записывает в AudioComponent->AudioDeviceID значение AudioDevice->DeviceID
260     Записывает в AudioComponent->bAllowSpatialization значение false
261     Вызывает AudioComponent->SetVolumeMultiplier(1.0f)
263     Если (bAddToRoot)
265       Вызывает AudioComponent->AddToRoot()
268     Вызывает AudioComponent->SetSound(Sound)
271   Возвращает AudioComponent
274 Возвращает nullptr
```

<a id="sym-682159"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 278 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FAudioComponentPlayLatentCommand,UAudioComponent *,AudioComponent)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-682160"></a>

## FAudioComponentPlayLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 280 · function

```
bool FAudioComponentPlayLatentCommand::Update()
```

AST · строки 280–288

```
282 Если (AudioComponent)
284   Вызывает AudioComponent->Play()
285   Возвращает true
287 Возвращает false
```

<a id="sym-682161"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 290 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FAudioComponentStopLatentCommand,UAudioComponent *,AudioComponent)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-682162"></a>

## FAudioComponentStopLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 292 · function

```
bool FAudioComponentStopLatentCommand::Update()
```

AST · строки 292–300

```
294 Если (AudioComponent)
296   Вызывает AudioComponent->Stop()
297   Возвращает true
299 Возвращает false
```

<a id="sym-682163"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 302 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FMetaSoundSourceLatentSetParamsCommand,UAudioComponent *,AudioComponent,TArray<FAudioParameter>,Params)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-682164"></a>

## FMetaSoundSourceLatentSetParamsCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 304 · function

```
bool FMetaSoundSourceLatentSetParamsCommand::Update()
```

AST · строки 304–313

```
306 Если (AudioComponent)
308   Вызывает AudioComponent->SetParameters(MoveTemp(Params))
309   Возвращает true
312 Возвращает false
```

<a id="sym-682165"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 315 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FMetaSoundSourceBuilderAuditionLatentCommand,UMetaSoundSourceBuilder *,Builder,UAudioComponent *,AudioComponent,bool,bEnableLiveUpdates)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-682166"></a>

## FMetaSoundSourceBuilderAuditionLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 317 · function

```
bool FMetaSoundSourceBuilderAuditionLatentCommand::Update()
```

AST · строки 317–349

```
319 Если (Builder && AudioComponent)
321   Объявляет — auto GetComponentSoundClassName = [this]() -> FName { if (const USoundBase* InitSound = AudioComponent->GetSound()) { const TScriptInterface<const IMetaSoundDocumentInterface> InitMetaSound = InitSound; return InitMetaSound->GetConstDocument().RootGraph.Metadata.GetClassName().GetFullName(); } return { }; };
335   Объявляет — const FName InitClassName = GetComponentSoundClassName();
336   Вызывает Builder->Audition(nullptr, AudioComponent, { }, bEnableLiveUpdates)
337   Объявляет — const FName BuiltClassName = GetComponentSoundClassName();
339   Объявляет — const bool bInitNameGenerated = InitClassName.IsNone() && !BuiltClassName.IsNone();
340   Объявляет — const bool bClassNameMaintained = InitClassName == BuiltClassName;
341   Если (bInitNameGenerated || bClassNameMaintained)
343     Возвращает true
346   Вызывает UE_LOGF(LogMetaSound, Error, "Latent test audition call resulted in generation of a new MetaSound class instead of re-using the existing class name")
348 Возвращает false
```

<a id="sym-682167"></a>

## FMetaSoundSourceBuilderAuditionLatentCommand::Update::__anonb182652f0102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 322 · function

```
FName FMetaSoundSourceBuilderAuditionLatentCommand::Update::__anonb182652f0102()
```

Лямбда AST · строки 322–330

```
321 Захват лямбды — [this]
323 Если (const USoundBase* InitSound = AudioComponent->GetSound())
325   Объявляет — const TScriptInterface<const IMetaSoundDocumentInterface> InitMetaSound = InitSound;
326   Возвращает InitMetaSound->GetConstDocument().RootGraph.Metadata.GetClassName().GetFullName()
329 Возвращает { }
```

<a id="sym-682168"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 351 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FAudioComponentRemoveFromRootLatentCommand,UAudioComponent *,AudioComponent)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-682169"></a>

## FAudioComponentRemoveFromRootLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 353 · function

```
bool FAudioComponentRemoveFromRootLatentCommand::Update()
```

AST · строки 353–361

```
355 Если (AudioComponent)
357   Вызывает AudioComponent->RemoveFromRoot()
358   Возвращает true
360 Возвращает false
```

<a id="sym-682170"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 363 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FMetaSoundSourceBuilderRemoveNodesLatentCommand,FAutomationTestBase &,Test,UMetaSoundSourceBuilder *,Builder,FMetaSoundNodeHandle,Node)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-682171"></a>

## FMetaSoundSourceBuilderRemoveNodesLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 365 · function

```
bool FMetaSoundSourceBuilderRemoveNodesLatentCommand::Update()
```

AST · строки 365–375

```
367 Если (Builder)
369   Объявляет — EMetaSoundBuilderResult Result;
370   Вызывает Builder->RemoveNode(Node, Result)
371   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Failed to remove node from MetaSound graph")
374 Возвращает true
```

<a id="sym-682172"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 377 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER(FMetaSoundSourceBuilderConnectNodesLatentCommand,FAutomationTestBase &,Test,UMetaSoundSourceBuilder *,Builder,FMetaSoundBuilderNodeOutputHandle,Output,FMetaSoundBuilderNodeInputHandle,Input)
```

[Одноимённые определения макроса](macros.md#macro-417)

<a id="sym-682173"></a>

## FMetaSoundSourceBuilderConnectNodesLatentCommand::Update

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 379 · function

```
bool FMetaSoundSourceBuilderConnectNodesLatentCommand::Update()
```

AST · строки 379–389

```
381 Если (Builder)
383   Объявляет — EMetaSoundBuilderResult Result;
384   Вызывает Builder->ConnectNodes(Output, Input, Result)
385   Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to connect MetaSound nodes"))
388 Возвращает true
```

<a id="sym-682174"></a>

## FAudioMetasoundSourceTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 394 · function

```
FAudioMetasoundSourceTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 394–417

```
396 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
398 Объявляет — UMetaSoundSource* MetaSoundSource = NewObject<UMetaSoundSource>(GetTransientPackage(), FName(*LexToString(FGuid::NewGuid())));
398 Операция — ;
399 Если (ensure(nullptr != MetaSoundSource))
402   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MetaSoundSource->GetDocumentChecked() = CreateMonoSourceDocument();
404   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
416 Возвращает true
```

<a id="sym-682175"></a>

## FAudioMetasoundSourceBuilderTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 422 · function

```
FAudioMetasoundSourceBuilderTest::RunTest(const FString & Parameters)
```

AST · строки 422–445

```
424 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
425 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
427 Объявляет — FMetaSoundBuilderNodeInputHandle MonoOutNodeInput;
428 Объявляет — UMetaSoundSourceBuilder& Builder = CreateMonoSourceSinGenBuilder(*this, nullptr, &MonoOutNodeInput);
429 Вызывает Builder.AddToRoot()
431 Если (UAudioComponent* AudioComponent = CreateTestComponent(*this))
433   Объявляет — constexpr bool bEnableLiveUpdate = false;
434   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent, bEnableLiveUpdate))
435   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(2.f))
436   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent))
437   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.5f))
438   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FBuilderRemoveFromRootLatentCommand(&Builder))
439   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentRemoveFromRootLatentCommand(AudioComponent))
441   Возвращает true
444 Возвращает false
```

<a id="sym-682176"></a>

## FAudioMetasoundSourceBuilderTestSpamAudition::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 449 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioMetasoundSourceBuilderTestSpamAudition,"Audio.Metasound.Builder.SpamAuditionMetasoundSource",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioMetasoundSourceBuilderTestSpamAudition::RunTest(const FString & Parameters)
```

AST · строки 449–481

```
451 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
452 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
454 Объявляет — FMetaSoundBuilderNodeInputHandle MonoOutNodeInput;
455 Объявляет — FMetaSoundBuilderNodeInputHandle GenInputNodeFreq;
456 Объявляет — UMetaSoundSourceBuilder& Builder = CreateMonoSourceSinGenBuilder(*this, &GenInputNodeFreq, &MonoOutNodeInput);
457 Вызывает Builder.AddToRoot()
459 Если (UAudioComponent* AudioComponent = CreateTestComponent(*this))
461   Объявляет — constexpr bool bEnableLiveUpdate = false;
462   Объявляет — constexpr int32 NumTrials = 100;
463   Цикл — for (int32 Index = 0; Index < NumTrials; ++Index)
465     Объявляет — FMetasoundFrontendLiteral NewValue;
466     Вызывает NewValue.Set(FMath::RandRange(220.f, 2200.f))
467     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderSetLiteralLatentCommand(*this, &Builder, GenInputNodeFreq, NewValue))
468     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent, bEnableLiveUpdate))
469     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.05f))
472   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent))
473   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.5f))
474   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FBuilderRemoveFromRootLatentCommand(&Builder))
475   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentRemoveFromRootLatentCommand(AudioComponent))
477   Возвращает true
480 Возвращает false
```

<a id="sym-682177"></a>

## FAudioMetasoundSourceBuilderLiveUpdateNode::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 494 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioMetasoundSourceBuilderLiveUpdateNode,"Audio.Metasound.Builder.LiveUpdateMultipleMetaSoundSources",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioMetasoundSourceBuilderLiveUpdateNode::RunTest(const FString & Parameters)
```

AST · строки 494–563

```
496 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
497 Объявляет — using namespace Metasound;
498 Объявляет — using namespace Metasound::Engine;
499 Объявляет — using namespace Metasound::Frontend;
501 Объявляет — FMetaSoundBuilderNodeInputHandle GenInputNodeFreq;
502 Объявляет — FMetaSoundBuilderNodeInputHandle MonoOutNodeInput;
503 Объявляет — UMetaSoundSourceBuilder& Builder = CreateMonoSourceSinGenBuilder(*this, &GenInputNodeFreq, &MonoOutNodeInput, 440.f);
504 Вызывает Builder.AddToRoot()
506 Если (UAudioComponent* AudioComponent = CreateTestComponent(*this))
508   Объявляет — constexpr bool bEnableLiveUpdate = true;
509   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent, bEnableLiveUpdate))
510   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.5f))
514   Если (UAudioComponent* AudioComponent2 = CreateTestComponent(*this))
516     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent2, bEnableLiveUpdate))
517     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.5f))
519     Объявляет — TArray<FAudioParameter> Params { FAudioParameter { "Frequency", 220.0f } };
520     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceLatentSetParamsCommand(AudioComponent2, Params))
521     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(2.f))
525     Объявляет — FMetasoundFrontendLiteral NewFreq;
526     Вызывает NewFreq.Set(880.f)
527     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderSetLiteralLatentCommand(*this, &Builder, GenInputNodeFreq, NewFreq))
528     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.5f))
531     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderDisconnectInputLatentCommand(*this, &Builder, GenInputNodeFreq))
532     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.f))
535     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent2))
536     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentRemoveFromRootLatentCommand(AudioComponent2))
538   Иначе
540     Возвращает false
544   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent))
545   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.f))
548   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent, bEnableLiveUpdate))
549   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.f))
552   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderCreateAndConnectTriGeneratorNodeLatentCommand(*this, &Builder, MonoOutNodeInput))
553   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.f))
555   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent))
556   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentRemoveFromRootLatentCommand(AudioComponent))
557   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FBuilderRemoveFromRootLatentCommand(&Builder))
559   Возвращает true
562 Возвращает false
```

<a id="sym-682178"></a>

## FAudioMetasoundSourceBuilderLiveUpdateLiteral::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 570 · function

```
FAudioMetasoundSourceBuilderLiveUpdateLiteral::RunTest(const FString & Parameters)
```

AST · строки 570–613

```
572 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
573 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
575 Объявляет — FMetaSoundBuilderNodeInputHandle MonoOutNodeInput;
576 Объявляет — FMetaSoundBuilderNodeInputHandle GenNodeFreqInput;
577 Объявляет — UMetaSoundSourceBuilder& Builder = CreateMonoSourceSinGenBuilder(*this, &GenNodeFreqInput , &MonoOutNodeInput, 220.f);
578 Вызывает Builder.AddToRoot()
580 Если (UAudioComponent* AudioComponent = CreateTestComponent(*this))
582   Объявляет — constexpr bool bEnableLiveUpdate = true;
583   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent, bEnableLiveUpdate))
584   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.25f))
588   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderDisconnectInputLatentCommand(*this, &Builder, GenNodeFreqInput))
589   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.25f))
592   Объявляет — FName DataTypeName;
593   Объявляет — FMetasoundFrontendLiteral NewValue = UMetaSoundBuilderSubsystem::GetChecked().CreateFloatMetaSoundLiteral(880.f, DataTypeName);
594   Вызывает AddErrorIfFalse(DataTypeName == Metasound::GetMetasoundDataTypeName<float>(), "Setting MetaSound Float literal returns non-float DataTypeName.")
596   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderSetLiteralLatentCommand(*this, &Builder, GenNodeFreqInput, NewValue))
597   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.25f))
600   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderRemoveNodeDefaultLiteralLatentCommand(*this, &Builder, GenNodeFreqInput))
601   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.25f))
603   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent))
604   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.25f))
606   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentRemoveFromRootLatentCommand(AudioComponent))
607   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FBuilderRemoveFromRootLatentCommand(&Builder))
609   Возвращает true
612 Возвращает false
```

<a id="sym-682179"></a>

## FAudioMetasoundSourceBuilderMutateInterface::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 617 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioMetasoundSourceBuilderMutateInterface,"Audio.Metasound.Builder.MutateInterface",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioMetasoundSourceBuilderMutateInterface::RunTest(const FString & Parameters)
```

AST · строки 617–672

```
619 Объявляет — using namespace Audio;
620 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
621 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
622 Объявляет — using namespace Metasound::Frontend;
624 Объявляет — constexpr EMetaSoundOutputAudioFormat OutputFormat = EMetaSoundOutputAudioFormat::Mono;
625 Объявляет — constexpr bool bIsOneShot = false;
626 Объявляет — FInitTestBuilderSourceOutput Output;
627 Объявляет — UMetaSoundSourceBuilder& Builder = CreateSourceBuilder(*this, OutputFormat, bIsOneShot, Output);
628 Вызывает Builder.AddToRoot()
630 Объявляет — EMetaSoundBuilderResult Result;
633 Вызывает Builder.AddInterface(SourceOneShotInterface::GetVersion().Name, Result)
634 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Returned failed state when adding 'OneShot' Interface to MetaSound using AddInterface Builder API call")
636 Вызывает Builder.FindGraphOutputNode(SourceOneShotInterface::Outputs::OnFinished, Result)
637 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Failed to add 'OnFinished' output to MetaSound using AddInterface Builder API call")
639 Объявляет — bool bIsDeclared = Builder.InterfaceIsDeclared(SourceOneShotInterface::GetVersion().Name);
640 Вызывает AddErrorIfFalse(bIsDeclared, "'OneShot' Interface added but is not member of declaration list on MetaSound asset.")
642 Вызывает Builder.RemoveInterface(SourceOneShotInterface::GetVersion().Name, Result)
643 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Returned failed state when removing 'OneShot' Interface from MetaSound using RemoveInterface Builder API call")
645 Вызывает Builder.FindGraphOutputNode(SourceOneShotInterface::Outputs::OnFinished, Result)
646 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Failed, "Failed to remove 'OnFinished' output to MetaSound using RemoveInterface Builder API call")
648 Записывает в bIsDeclared значение Builder.InterfaceIsDeclared(SourceOneShotInterface::GetVersion().Name)
649 Вызывает AddErrorIfFalse(!bIsDeclared, "'OneShot' Interface removed but remains member of declaration list on MetaSound asset.")
653 Вызывает Builder.AddInterface(AttenuationInterface::Name, Result)
654 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Returned failed state when adding 'Attenuation' Interface to MetaSound using AddInterface Builder API call")
656 Вызывает Builder.FindGraphInputNode(AttenuationInterface::Inputs::Distance, Result)
657 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Failed to add 'Distance' input to MetaSound using AddInterface Builder API call")
659 Записывает в bIsDeclared значение Builder.InterfaceIsDeclared(AttenuationInterface::Name)
660 Вызывает AddErrorIfFalse(bIsDeclared, "'Attenuation' Interface added but is not member of declaration list on MetaSound asset.")
662 Вызывает Builder.RemoveInterface(AttenuationInterface::Name, Result)
663 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Returned failed state when removing 'Attenuation' Interface from MetaSound using RemoveInterface Builder API call")
665 Вызывает Builder.FindGraphInputNode(AttenuationInterface::Inputs::Distance, Result)
666 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Failed, "Failed to remove 'Distance' input to MetaSound using RemoveInterface Builder API call")
668 Записывает в bIsDeclared значение Builder.InterfaceIsDeclared(AttenuationInterface::Name)
669 Вызывает AddErrorIfFalse(!bIsDeclared, "'Attenuation' Interface removed but remains member of declaration list on MetaSound asset.")
671 Возвращает true
```

<a id="sym-682180"></a>

## FAudioMetasoundSourceBuilderAddRemovePagedVariableNodes::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 676 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioMetasoundSourceBuilderAddRemovePagedVariableNodes,"Audio.Metasound.Builder.AddRemovePagedVariableNodes",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioMetasoundSourceBuilderAddRemovePagedVariableNodes::RunTest(const FString & Parameters)
```

AST · строки 676–845

```
678 Объявляет — using namespace Audio;
679 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
680 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
681 Объявляет — using namespace Metasound;
682 Объявляет — using namespace Metasound::Frontend;
684 Объявляет — constexpr EMetaSoundOutputAudioFormat OutputFormat = EMetaSoundOutputAudioFormat::Mono;
685 Объявляет — constexpr bool bIsOneShot = false;
686 Объявляет — FInitTestBuilderSourceOutput Output;
687 Объявляет — UMetaSoundSourceBuilder& Builder = CreateSourceBuilder(*this, OutputFormat, bIsOneShot, Output);
688 Вызывает Builder.AddToRoot()
690 Объявляет — constexpr float SuperNotSpecialNumber = UE_EULERS_NUMBER * UE_GOLDEN_RATIO * UE_PI;
691 Объявляет — FMetasoundFrontendLiteral DefaultValue;
692 Вызывает DefaultValue.Set(SuperNotSpecialNumber)
693 Объявляет — EMetaSoundBuilderResult Result;
695 Объявляет — static const FLazyName VariableName = "MyThing";
697 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetBuilder();
699 Вызывает Builder.AddGraphVariable(VariableName, GetMetasoundDataTypeName<float>(), DefaultValue, Result)
700 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to add graph variable"))
703 Объявляет — const FMetasoundFrontendVariable* Variable = DocBuilder.FindGraphVariable(VariableName);
704 Вызывает AddErrorIfFalse(Variable != nullptr, TEXT("Failed to retrieve frontend variable"))
707 Объявляет — const FMetasoundFrontendLiteral RetrievedDefault = Builder.GetGraphVariableDefault(VariableName, Result);
708 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to retrieve graph variable default"))
710 Вызывает AddErrorIfFalse(RetrievedDefault.IsEqual(DefaultValue), TEXT("Failed to retrieve graph variable default"))
712 Вызывает Builder.GetGraphVariableDefault(VariableName, Result)
713 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to retrieve graph variable default"))
716 Объявляет — const FMetaSoundNodeHandle SetNodeHandle = Builder.AddGraphVariableSetNode(VariableName, Result);
717 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to add graph variable setter node"))
719 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.FindGraphVariableByNodeID(SetNodeHandle.NodeID);
720 Вызывает AddErrorIfFalse(FrontendVariable != nullptr, TEXT("Failed to find FrontendVariable by Setter NodeID"))
724 Объявляет — const FMetaSoundNodeHandle GetNodeHandle = Builder.AddGraphVariableGetNode(VariableName, Result);
725 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to add graph variable getter node"))
727 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.FindGraphVariableByNodeID(GetNodeHandle.NodeID);
728 Вызывает AddErrorIfFalse(FrontendVariable != nullptr, TEXT("Failed to find FrontendVariable by Getter NodeID"))
732 Объявляет — const FMetaSoundNodeHandle GetNodeHandle = Builder.AddGraphVariableGetDelayedNode(VariableName, Result);
733 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to add graph variable delayed getter node"))
735 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.FindGraphVariableByNodeID(GetNodeHandle.NodeID);
736 Вызывает AddErrorIfFalse(FrontendVariable != nullptr, TEXT("Failed to find FrontendVariable by Delayed Getter NodeID"))
739 Ветка препроцессора — #if WITH_EDITORONLY_DATA
740   Объявляет — bool bRanPageTests = false;
743 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
745   Объявляет — const TArray<FMetaSoundPageSettings>& PageSettings = Settings->GetProjectPageSettings();
747   Ветка препроцессора — #if WITH_EDITORONLY_DATA
748     Если (PageSettings.IsEmpty())
750       Вызывает UE_LOGF(LogMetaSound, Display, "Skipping MetaSound Page Variable Tests: Project has no project-specific page settings implemented")
752     Иначе
754       Записывает в bRanPageTests значение true
756       Объявляет — constexpr bool bDuplicateLastGraph = false;
757       Объявляет — constexpr bool bSetAsBuildGraph = true;
758       Объявляет — const FGuid PageID = PageSettings.Last().UniqueId;
759       Вызывает AddErrorIfFalse(PageID != Frontend::DefaultPageID, TEXT("Added PageID cannot be the default page ID"))
760       Вызывает DocBuilder.AddGraphPage(PageID, bDuplicateLastGraph, bSetAsBuildGraph)
762       Объявляет — const FMetasoundFrontendVariable* PagedVariable = DocBuilder.AddGraphVariable(VariableName, GetMetasoundDataTypeName<int32>());
763       Объявляет — int32 IntValue = (int32)(SuperNotSpecialNumber);
764       Вызывает AddErrorIfFalse(PagedVariable && PagedVariable->Literal.TryGet(IntValue) && IntValue == 0, TEXT("Failed to add graph variable or initialize paged variable value to 0"))
766       Цикл — for (int32 Index = 0; Index < 10; ++Index)
768         Вызывает DocBuilder.AddGraphVariableDeferredAccessorNode(VariableName)
769         Вызывает DocBuilder.AddGraphVariableDeferredAccessorNode(VariableName, FGuid::NewGuid(), &Frontend::DefaultPageID)
771         Вызывает DocBuilder.AddGraphVariableAccessorNode(VariableName)
772         Вызывает DocBuilder.AddGraphVariableAccessorNode(VariableName, FGuid::NewGuid(), &Frontend::DefaultPageID)
775       Вызывает AddErrorIfFalse(PagedVariable != nullptr, TEXT("Failed to add paged integer variable with same name as default float variable: Skipping additional page variable tests..."))
777       Если (PagedVariable)
779         Объявляет — const FMetasoundFrontendVariable* Variable = DocBuilder.FindGraphVariable(VariableName, &Frontend::DefaultPageID);
780         Вызывает AddErrorIfFalse(Variable != nullptr, TEXT("Failed to find graph variable getter node from default page (when build page ID is set to other ID"))
782         Если (Variable)
784           Объявляет — auto CheckNodeIDs = [this, &DocBuilder](const TArray<FGuid>& PagedNodeIDs, const TArray<FGuid>& DefaultNodeIDs, EMetasoundFrontendClassType ClassType) { TSet<FGuid> DefaultNodeIDSet; DefaultNodeIDSet.Append(DefaultNodeIDs); const TSet<FGuid> Intersection = DefaultNodeIDSet.Intersect(TSet<FGuid> (PagedNodeIDs)); AddErrorIfFalse(Intersection.IsEmpty(), TEXT("Paged variable added variable node(s) to incorrect graph")); for (const FGuid& NodeID : PagedNodeIDs) { const FMetasoundFrontendClass* PagedVariableDependency = nullptr; if (const FMetasoundFrontendNode* PagedVariableNode = DocBuilder.FindNode(NodeID)) { PagedVariableDependency = DocBuilder.FindDependency(PagedVariableNode->ClassID); } } for (const FGuid& NodeID : DefaultNodeIDs) { const FMetasoundFrontendClass* VariableDependency = nullptr; if (const FMetasoundFrontendNode* VariableNode = DocBuilder.FindNode(NodeID, &Frontend::DefaultPageID)) { VariableDependency = DocBuilder.FindDependency(VariableNode->ClassID); } AddErrorIfFalse(VariableDependency && VariableDependency->Metadata.GetType() == ClassType, FString::Printf( TEXT("MetaSound Class missing/mismatch type (%s) for added variable node"), *FString(LexToString(ClassType)) )); } };
815           Вызывает CheckNodeIDs(PagedVariable->AccessorNodeIDs, Variable->AccessorNodeIDs, EMetasoundFrontendClassType::VariableAccessor)
816           Вызывает CheckNodeIDs(PagedVariable->DeferredAccessorNodeIDs, Variable->DeferredAccessorNodeIDs, EMetasoundFrontendClassType::VariableDeferredAccessor)
817           Вызывает CheckNodeIDs({ PagedVariable->VariableNodeID }, { Variable->VariableNodeID }, EMetasoundFrontendClassType::Variable)
819           Вызывает AddErrorIfFalse(!PagedVariable->MutatorNodeID.IsValid(), TEXT("Paged variable should have invalid mutator node ID as no mutator was added"))
820           Вызывает CheckNodeIDs({ /* PagedVariable->MutatorNodeID // Purposefully never added mutator as negation test */ }, { Variable->MutatorNodeID }, EMetasoundFrontendClassType::VariableMutator)
825     Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
826       Вызывает UE_LOGF(LogMetaSound, Display, "Skipping MetaSound Page Variable Tests: Test is running with editor data not loaded")
830 Вызывает Builder.RemoveGraphVariable(VariableName, Result)
831 Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Failed to remove graph variable"))
833 Ветка препроцессора — #if WITH_EDITORONLY_DATA
834   Если (bRanPageTests)
836     Вызывает DocBuilder.SetBuildPageID(Frontend::DefaultPageID)
838     Объявляет — const FMetasoundFrontendVariable* PageVariable = DocBuilder.FindGraphVariable(VariableName);
839     Вызывает AddErrorIfFalse(PageVariable != nullptr, TEXT("Remove graph request should not have removed default variable as well (as build page ID was set)"))
843 Вызывает Builder.RemoveFromRoot()
844 Возвращает true
```

<a id="sym-682181"></a>

## FAudioMetasoundSourceBuilderAddRemovePagedVariableNodes::RunTest::__anonb182652f0202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 785 · function

```
FAudioMetasoundSourceBuilderAddRemovePagedVariableNodes::RunTest::__anonb182652f0202(const TArray<FGuid>& PagedNodeIDs, const TArray<FGuid>& DefaultNodeIDs, EMetasoundFrontendClassType ClassType)
```

Лямбда AST · строки 785–813

```
784 Захват лямбды — [this, &DocBuilder]
786 Объявляет — TSet<FGuid> DefaultNodeIDSet;
787 Вызывает DefaultNodeIDSet.Append(DefaultNodeIDs)
788 Объявляет — const TSet<FGuid> Intersection = DefaultNodeIDSet.Intersect(TSet<FGuid> (PagedNodeIDs));
789 Вызывает AddErrorIfFalse(Intersection.IsEmpty(), TEXT("Paged variable added variable node(s) to incorrect graph"))
791 Перебор — for (const FGuid& NodeID : PagedNodeIDs)
793   Объявляет — const FMetasoundFrontendClass* PagedVariableDependency = nullptr;
794   Если (const FMetasoundFrontendNode* PagedVariableNode = DocBuilder.FindNode(NodeID))
796     Записывает в PagedVariableDependency значение DocBuilder.FindDependency(PagedVariableNode->ClassID)
800 Перебор — for (const FGuid& NodeID : DefaultNodeIDs)
802   Объявляет — const FMetasoundFrontendClass* VariableDependency = nullptr;
803   Если (const FMetasoundFrontendNode* VariableNode = DocBuilder.FindNode(NodeID, &Frontend::DefaultPageID))
805     Записывает в VariableDependency значение DocBuilder.FindDependency(VariableNode->ClassID)
808   Вызывает AddErrorIfFalse(VariableDependency && VariableDependency->Metadata.GetType() == ClassType, FString::Printf( TEXT("MetaSound Class missing/mismatch type (%s) for added variable node"), *FString(LexToString(ClassType)) ))
```

<a id="sym-682182"></a>

## FAudioMetasoundSourceBuilderAddRemoveNodes::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 850 · function

```
FAudioMetasoundSourceBuilderAddRemoveNodes::RunTest(const FString & Parameters)
```

AST · строки 850–927

```
852 Объявляет — using namespace Audio;
853 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
854 Объявляет — using namespace EngineTestMetaSoundSourcePrivate;
855 Объявляет — using namespace Metasound::Frontend;
857 Объявляет — constexpr EMetaSoundOutputAudioFormat OutputFormat = EMetaSoundOutputAudioFormat::Mono;
858 Объявляет — constexpr bool bIsOneShot = false;
859 Объявляет — FInitTestBuilderSourceOutput Output;
860 Объявляет — UMetaSoundSourceBuilder& Builder = CreateSourceBuilder(*this, OutputFormat, bIsOneShot, Output);
861 Вызывает Builder.AddToRoot()
863 Объявляет — EMetaSoundBuilderResult Result;
865 Если (UAudioComponent* AudioComponent = CreateTestComponent(*this))
867   Объявляет — constexpr bool bEnableLiveUpdate = true;
868   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderAuditionLatentCommand(&Builder, AudioComponent, bEnableLiveUpdate))
870   Объявляет — const FName OscType = "Sine";
871   Объявляет — const TArray<float> ChromaticFreqs { 293.66f, 311.13f, 329.63f, 349.23f, 369.99f, 392.00f, 415.30f, 440.00f };
883   Объявляет — TArray<FMetaSoundNodeHandle> GenNodes;
884   Цикл — for (int32 i = 0; i < 8; ++i)
886     Объявляет — FMetaSoundNodeHandle OscNode = Builder.AddNodeByClassName({ "UE", OscType, "Audio" }, Result, 1);
887     Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, "Failed to add osc node to graph")
889     Если (Result == EMetaSoundBuilderResult::Succeeded)
891       Вызывает GenNodes.Add(MoveTemp(OscNode))
895   Цикл — for (int32 i = 0; i < GenNodes.Num(); ++i)
897     Объявляет — FMetaSoundNodeHandle& OscNode = GenNodes[i];
898     Объявляет — EMetaSoundBuilderResult ConnectResult;
899     Объявляет — const FMetaSoundBuilderNodeOutputHandle OscNodeAudioOutput = Builder.FindNodeOutputByName(OscNode, "Audio", ConnectResult);
900     Вызывает AddErrorIfFalse(ConnectResult == EMetaSoundBuilderResult::Succeeded && OscNodeAudioOutput.IsSet(), TEXT("Failed to find oscillator node output 'Audio'"))
902     Объявляет — FMetaSoundBuilderNodeInputHandle InputHandle = Builder.FindNodeInputByName(OscNode, "Frequency", ConnectResult);
903     Вызывает AddErrorIfFalse(ConnectResult == EMetaSoundBuilderResult::Succeeded && InputHandle.IsSet(), TEXT("Failed to find oscillator node input 'Frequency'"))
905     Объявляет — FMetasoundFrontendLiteral Literal;
906     Вызывает Literal.Set(ChromaticFreqs[i])
907     Вызывает Builder.SetNodeInputDefault(InputHandle, Literal, ConnectResult)
908     Вызывает AddErrorIfFalse(ConnectResult == EMetaSoundBuilderResult::Succeeded && OscNodeAudioOutput.IsSet(), TEXT("Failed to find oscillator node output 'Audio'"))
910     Вызывает Builder.FindGraphOutputNode(SourceOneShotInterface::Outputs::OnFinished, Result)
911     Вызывает AddErrorIfFalse(Result == EMetaSoundBuilderResult::Failed, "Failed to remove 'OnFinished' output to MetaSound using RemoveInterface Builder API call")
913     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderConnectNodesLatentCommand(*this, &Builder, OscNodeAudioOutput, Output.AudioOutNodeInputs.Last()))
914     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.125f))
915     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMetaSoundSourceBuilderRemoveNodesLatentCommand(*this, &Builder, GenNodes[i]))
916     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.125f))
919   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.f))
920   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentStopLatentCommand(AudioComponent))
921   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(0.1f))
922   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FBuilderRemoveFromRootLatentCommand(&Builder))
923   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAudioComponentRemoveFromRootLatentCommand(AudioComponent))
926 Возвращает true
```

<a id="sym-682183"></a>

## FAudioMetaSoundFindAssetClassInfo::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetasoundSource.cpp, строка 932 · function

```
FAudioMetaSoundFindAssetClassInfo::RunTest(const FString & Parameters)
```

AST · строки 932–980

```
934 Ветка препроцессора — #if WITH_EDITOR
935   Объявляет — const FTopLevelAssetPath Path(FName("/Game/Assets/MetaSounds/AssetSubsystem/QueryClassInfoAutomatedTest_Preset"), FName("QueryClassInfoAutomatedTest_Preset"));
937   Объявляет — FMetaSoundDocumentInfo DocInfo;
938   Объявляет — FMetaSoundClassInterfaceInfo ClassInterfaceInfo;
940   Объявляет — UMetaSoundAssetSubsystem* Subsystem = GEngine->GetEngineSubsystem<UMetaSoundAssetSubsystem>();
941   Вызывает AddErrorIfFalse(Subsystem != nullptr, TEXT("MetaSound Asset Subsystem could not be found. Skipping additional class query testing."))
943   Если (Subsystem)
945     Объявляет — const bool bAssetFound = Subsystem->FindAssetClassInfo(Path, DocInfo, ClassInterfaceInfo);
953     Если (bAssetFound)
955       Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface = FSoftObjectPath(Path).TryLoad();
956       Если (DocInterface.GetObject())
958         Вызывает AddErrorIfFalse(DocInfo.bIsPreset, TEXT("MetaSound asset query tags did not return that asset is preset"))
960         Объявляет — const FMetasoundFrontendDocument& Doc = DocInterface->GetConstDocument();
961         Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph;
963         Объявляет — const FText StringDisplayName = GraphClass.Metadata.GetDisplayName();
964         Вызывает AddErrorIfFalse(ClassInterfaceInfo.SearchInfo.ClassDisplayName.EqualTo(StringDisplayName), FString::Format(TEXT("MetaSound display name should have been '{0}'"), { StringDisplayName.ToString() }))
966         Объявляет — const FText StringDesc = GraphClass.Metadata.GetDescription();
967         Вызывает AddErrorIfFalse(ClassInterfaceInfo.SearchInfo.ClassDescription.EqualTo(StringDesc), *FString::Format(TEXT("MetaSound description should have been '{0}'"), { StringDesc.ToString()}))
969         Вызывает AddErrorIfFalse(ClassInterfaceInfo.DefinedInterfaces.Num() == 0, TEXT("Cool! We support declared interfaces now! Update the test!"))
971         Вызывает AddErrorIfFalse(ClassInterfaceInfo.InheritedInterfaces.Num() == Doc.Interfaces.Num(), TEXT("MetaSound asset query tags did not return that asset implements number of interfaces as expected"))
972         Вызывает AddErrorIfFalse(ClassInterfaceInfo.Inputs.Num() == GraphClass.GetDefaultInterface().Inputs.Num(), TEXT("MetaSound asset query tags did not return that asset implements number of inputs expected"))
973         Вызывает AddErrorIfFalse(ClassInterfaceInfo.Outputs.Num() == GraphClass.GetDefaultInterface().Outputs.Num(), TEXT("MetaSound asset query tags did not return that asset implements number of outputs expected"))
979 Возвращает true
```

<a id="sym-682184"></a>

## Metasound::Test::Nodes::EnvelopeFollower::FMetasoundEnvelopeFollowerNodeEnableTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EnvelopeFollowerNodeTests.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundEnvelopeFollowerNodeEnableTest,"Audio.Metasound.Nodes.EnvelopeFollower.Enable",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Nodes::EnvelopeFollower::FMetasoundEnvelopeFollowerNodeEnableTest::RunTest(const FString &)
```

AST · строки 17–114

```
20 Объявляет — TUniquePtr<FMetasoundGenerator> Generator;
22 Объявляет — FNodeTestGraphBuilder Builder;
24 Объявляет — const Frontend::FNodeHandle Oscillator = Builder.AddNode({ StandardNodes::Namespace, TEXT("Sine"), StandardNodes::AudioVariant }, 1);
25 Объявляет — const Frontend::FNodeHandle EnvelopeFollower = Builder.AddNode({StandardNodes::Namespace, TEXT("Envelope Follower"), TEXT("") }, 1);
26 Вызывает FNodeTestGraphBuilder::ConnectNodes(Oscillator, "Audio", EnvelopeFollower, "In")
29 Вызывает Builder.AddAndConnectDataReferenceInput(EnvelopeFollower, "Enable", GetMetasoundDataTypeName<bool>())
32 Вызывает Builder.AddAndConnectDataReferenceOutput(EnvelopeFollower, "Envelope", GetMetasoundDataTypeName<float>())
33 Вызывает Builder.AddAndConnectDataReferenceOutput(EnvelopeFollower, "Audio Envelope", GetMetasoundDataTypeName<FAudioBuffer>())
35 Записывает в Generator значение Builder.BuildGenerator()
37 Вызывает UTEST_NOT_NULL("Created generator", Generator.Get())
40 Объявляет — TOptional<TDataReadReference<float>> FloatEnvelopeOutput = Generator->GetOutputReadReference<float>("Envelope");
41 Вызывает UTEST_TRUE("Got float envelope output", FloatEnvelopeOutput.IsSet())
42 Объявляет — TOptional<TDataReadReference<FAudioBuffer>> AudioEnvelopeOutput = Generator->GetOutputReadReference<FAudioBuffer>("Audio Envelope");
43 Вызывает UTEST_TRUE("Got audio envelope output", AudioEnvelopeOutput.IsSet())
46 Объявляет — const int32 BlockSize = Generator->OperatorSettings.GetNumFramesPerBlock();
47 Объявляет — FAudioBuffer DummyBuffer{ BlockSize };
49 Вызывает Generator->SetInputValue("Enable", true)
51 Объявляет — constexpr int32 NumBlocksToRender = 4;
52 Цикл — for (int32 i = 0; i < NumBlocksToRender; ++i)
54   Вызывает Generator->OnGenerateAudio(DummyBuffer.GetData(), DummyBuffer.Num())
58 Вызывает UTEST_TRUE("Float envelope was non-zero", **FloatEnvelopeOutput > 0.0f)
59 Объявляет — bool HadNonZeroEnvelope = false;
60 Цикл — for (int32 i = 0; i < BlockSize; ++i)
62   Объявляет — const float Value = (*AudioEnvelopeOutput)->GetData()[i];
63   Если (Value > 0.0f)
65     Записывает в HadNonZeroEnvelope значение true
66     Выходит из ближайшего цикла или switch — break;
69 Вызывает UTEST_TRUE("Audio envelope had non-zero output", HadNonZeroEnvelope)
73 Вызывает Generator->SetInputValue("Enable", false)
74 Вызывает Generator->OnGenerateAudio(DummyBuffer.GetData(), DummyBuffer.Num())
77 Вызывает UTEST_EQUAL("Float envelope was zero", **FloatEnvelopeOutput, 0.0f)
78 Объявляет — bool HadNonZeroEnvelope = false;
79 Цикл — for (int32 i = 0; i < BlockSize; ++i)
81   Объявляет — const float Value = (*AudioEnvelopeOutput)->GetData()[i];
82   Если (Value > 0.0f)
84     Записывает в HadNonZeroEnvelope значение true
85     Выходит из ближайшего цикла или switch — break;
88 Вызывает UTEST_FALSE("Audio envelope had zero output", HadNonZeroEnvelope)
92 Вызывает Generator->SetInputValue("Enable", true)
93 Цикл — for (int32 i = 0; i < NumBlocksToRender; ++i)
95   Вызывает Generator->OnGenerateAudio(DummyBuffer.GetData(), DummyBuffer.Num())
99 Вызывает UTEST_TRUE("Float envelope was non-zero", **FloatEnvelopeOutput > 0.0f)
100 Объявляет — bool HadNonZeroEnvelope = false;
101 Цикл — for (int32 i = 0; i < BlockSize; ++i)
103   Объявляет — const float Value = (*AudioEnvelopeOutput)->GetData()[i];
104   Если (Value > 0.0f)
106     Записывает в HadNonZeroEnvelope значение true
107     Выходит из ближайшего цикла или switch — break;
110 Вызывает UTEST_TRUE("Audio envelope had non-zero output", HadNonZeroEnvelope)
113 Возвращает true
```

<a id="sym-682185"></a>

## Metasound::Test::UpdateTestInterface_0_1::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.cpp, строка 16 · function

```
const FMetasoundFrontendVersion & Metasound::Test::UpdateTestInterface_0_1::GetVersion()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 0, 1 } };
19 Возвращает Version
```

<a id="sym-682186"></a>

## Metasound::Test::UpdateTestInterface_0_1::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.cpp, строка 32 · function

```
Audio::FParameterInterfacePtr Metasound::Test::UpdateTestInterface_0_1::CreateInterface(const UClass & InClass)
```

AST · строки 32–69

```
34 Операция — struct FInterface : public Audio::FParameterInterface { FInterface(const FTopLevelAssetPath& InClassPath) : FParameterInterface(UpdateTestInterface_0_1::GetVersion().Name, UpdateTestInterface_0_1::GetVersion().Number.ToInterfaceVersion()) { constexpr bool bIsModifiable = true; constexpr bool bIsDefault = false; UClassOptions = TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }; Inputs = { { LOCTEXT("InputTrigger", "Input Trigger"), LOCTEXT("InputTrigger Description", "A trigger input used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Inputs::InputTrigger } }; Outputs = { { LOCTEXT("OutputTrigger", "Output Trigger"), LOCTEXT("OutputTrigger Description", "A trigger output used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OutputTrigger } }; } }
68 Возвращает MakeShared<FInterface>(InClass.GetClassPathName())
```

<a id="sym-682187"></a>

## Metasound::Test::UpdateTestInterface_0_1::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.cpp, строка 36 · function

```
Metasound::Test::UpdateTestInterface_0_1::CreateInterface::FInterface::FInterface(const FTopLevelAssetPath & InClassPath)
```

AST · строки 36–65

```
37 Инициализирует — : FParameterInterface(UpdateTestInterface_0_1::GetVersion().Name, UpdateTestInterface_0_1::GetVersion().Number.ToInterfaceVersion())
39 Объявляет — constexpr bool bIsModifiable = true;
40 Объявляет — constexpr bool bIsDefault = false;
41 Записывает в UClassOptions значение TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }
46 Записывает в Inputs значение { { LOCTEXT("InputTrigger", "Input Trigger"), LOCTEXT("InputTrigger Description", "A trigger input used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Inputs::InputTrigger } }
56 Записывает в Outputs значение { { LOCTEXT("OutputTrigger", "Output Trigger"), LOCTEXT("OutputTrigger Description", "A trigger output used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OutputTrigger } }
```

<a id="sym-682188"></a>

## Metasound::Test::UpdateTestInterface_0_2::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.cpp, строка 74 · function

```
const FMetasoundFrontendVersion & Metasound::Test::UpdateTestInterface_0_2::GetVersion()
```

Границы Ctags · строки 74–78

```
76 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 0, 2 } };
77 Возвращает Version
```

<a id="sym-682189"></a>

## Metasound::Test::UpdateTestInterface_0_2::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.cpp, строка 92 · function

```
Audio::FParameterInterfacePtr Metasound::Test::UpdateTestInterface_0_2::CreateInterface(const UClass & InClass)
```

AST · строки 92–141

```
94 Операция — struct FInterface : public Audio::FParameterInterface { FInterface(const FTopLevelAssetPath& InClassPath) : FParameterInterface(UpdateTestInterface_0_2::GetVersion().Name, UpdateTestInterface_0_2::GetVersion().Number.ToInterfaceVersion()) { constexpr bool bIsModifiable = true; constexpr bool bIsDefault = false; UClassOptions = TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }; Inputs = { { LOCTEXT("InputTrigger", "Input Trigger"), LOCTEXT("InputTrigger Description", "A trigger input used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Inputs::InputTrigger }, { LOCTEXT("InputFloat", "Input Float"), LOCTEXT("InputFloat Description", "A float input used for testing Metasound Interfaces."), GetMetasoundDataTypeName<float>(), Inputs::InputFloat } }; Outputs = { { LOCTEXT("OutputTrigger", "Output Trigger"), LOCTEXT("OutputTrigger Description", "A trigger output used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OutputTrigger }, { LOCTEXT("OutputFloat", "Output Float"), LOCTEXT("OutputFloat Description", "A float output used for testing Metasound Interfaces."), GetMetasoundDataTypeName<float>(), Outputs::OutputFloat } }; } }
140 Возвращает MakeShared<FInterface>(InClass.GetClassPathName())
```

<a id="sym-682190"></a>

## Metasound::Test::UpdateTestInterface_0_2::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.cpp, строка 96 · function

```
Metasound::Test::UpdateTestInterface_0_2::CreateInterface::FInterface::FInterface(const FTopLevelAssetPath & InClassPath)
```

AST · строки 96–137

```
97 Инициализирует — : FParameterInterface(UpdateTestInterface_0_2::GetVersion().Name, UpdateTestInterface_0_2::GetVersion().Number.ToInterfaceVersion())
99 Объявляет — constexpr bool bIsModifiable = true;
100 Объявляет — constexpr bool bIsDefault = false;
101 Записывает в UClassOptions значение TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }
106 Записывает в Inputs значение { { LOCTEXT("InputTrigger", "Input Trigger"), LOCTEXT("InputTrigger Description", "A trigger input used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Inputs::InputTrigger }, { LOCTEXT("InputFloat", "Input Float"), LOCTEXT("InputFloat Description", "A float input used for testing Metasound Interfaces."), GetMetasoundDataTypeName<float>(), Inputs::InputFloat } }
122 Записывает в Outputs значение { { LOCTEXT("OutputTrigger", "Output Trigger"), LOCTEXT("OutputTrigger Description", "A trigger output used for testing Metasound Interfaces."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OutputTrigger }, { LOCTEXT("OutputFloat", "Output Float"), LOCTEXT("OutputFloat Description", "A float output used for testing Metasound Interfaces."), GetMetasoundDataTypeName<float>(), Outputs::OutputFloat } }
```

<a id="sym-682191"></a>

## Metasound::Test::UpdateTestInterface_0_1::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.h, строка 14 · prototype

```
const FMetasoundFrontendVersion & Metasound::Test::UpdateTestInterface_0_1::GetVersion()
```

[Разбор связанной реализации](symbols-0683.md#sym-682185)

<a id="sym-682192"></a>

## Metasound::Test::UpdateTestInterface_0_1::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.h, строка 26 · prototype

```
Audio::FParameterInterfacePtr Metasound::Test::UpdateTestInterface_0_1::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682186)

<a id="sym-682193"></a>

## Metasound::Test::UpdateTestInterface_0_2::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.h, строка 31 · prototype

```
const FMetasoundFrontendVersion & Metasound::Test::UpdateTestInterface_0_2::GetVersion()
```

[Разбор связанной реализации](symbols-0683.md#sym-682188)

<a id="sym-682194"></a>

## Metasound::Test::UpdateTestInterface_0_2::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/Interfaces/MetasoundTestInterfaces.h, строка 45 · prototype

```
Audio::FParameterInterfacePtr Metasound::Test::UpdateTestInterface_0_2::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682189)

<a id="sym-682195"></a>

## Metasound::Test::Generator::Dynamic::GetAudioOutputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 15 · function

```
TArray<FVertexName> Metasound::Test::Generator::Dynamic::GetAudioOutputVertexNames(const EMetaSoundOutputAudioFormat Format)
```

AST · строки 15–19

```
17 Объявляет — const Engine::FOutputAudioFormatInfo* FormatInfo = Engine::GetOutputAudioFormatInfo().Find(Format);
18 Возвращает FormatInfo != nullptr ? FormatInfo->OutputVertexChannelOrder : TArray<FVertexName>{}
```

<a id="sym-682196"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::FDynamicGeneratorBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 24 · function

```
Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::FDynamicGeneratorBuilder(FSampleRate SampleRate,int32 BlockSize)
```

AST · строки 24–61

```
25 Инициализирует — : OperatorSettings(SampleRate, static_cast<float>(SampleRate) / BlockSize) , Generator(OperatorSettings) , RenderBuffer(BlockSize)
29 Вызывает check(OperatorSettings.GetNumFramesPerBlock() == BlockSize)
35 Вызывает AddInput<FTrigger>(Frontend::SourceInterface::Inputs::OnPlay, FGuid::NewGuid(), {})
36 Вызывает AddOutput<FAudioBuffer>(Engine::OutputFormatMonoInterface::Outputs::MonoOut, FGuid::NewGuid())
39 Объявляет — FOperatorBuilderSettings BuilderSettings = FOperatorBuilderSettings::GetDefaultSettings();
40 Записывает в BuilderSettings.bEnableOperatorRebind значение true
42 Объявляет — FMetasoundEnvironment Environment;
43 Вызывает Environment.SetValue<uint64>(CoreInterface::Environment::InstanceID, 123)
45 Объявляет — FMetasoundDynamicGraphGeneratorInitParams InitParams { FGeneratorInitParams { .OperatorSettings = OperatorSettings, .BuilderSettings = MoveTemp(BuilderSettings), .Graph = MakeShared<FGraph>(Transactor.GetGraph()), .Environment = Environment, .AudioOutputNames = GetAudioOutputVertexNames(EMetaSoundOutputAudioFormat::Mono), .bBuildSynchronous = true, .AssetPath = FTopLevelAssetPath { FName(), FName("TestMetaSoundGenerator") } }, Transactor.CreateTransformQueue(OperatorSettings, Environment, nullptr) // Create transaction queue };
60 Вызывает Generator.Init(MoveTemp(InitParams))
```

<a id="sym-682197"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::AddInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 64 · function

```
bool Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::AddInput(const FVertexName & Name,const FGuid & NodeGuid,const FLiteral & DefaultLiteral)
```

AST · строки 64–104

```
66 Объявляет — TSharedPtr<const FNodeClassMetadata> InputClassMetadata = DataRegistry.GetInputClassMetadata(GetMetasoundDataTypeName<DataType>());
67 Если (!InputClassMetadata)
69   Возвращает false
72 Объявляет — FVertexInterface InputNodeInterface = InputClassMetadata->DefaultInterface;
74 Записывает в InputNodeInterface.GetInputInterface().At(0).VertexName значение Name
75 Записывает в InputNodeInterface.GetOutputInterface().At(0).VertexName значение Name
76 Вызывает InputNodeInterface.GetInputInterface().At(0).SetDefaultLiteral(DefaultLiteral)
78 Объявляет — TUniquePtr<INode> Node = DataRegistry.CreateInputNode(GetMetasoundDataTypeName<DataType>(), FNodeData{ Name, NodeGuid, InputNodeInterface });
80 Если (!Node.IsValid())
82   Возвращает false
85 Вызывает Transactor.AddNode(NodeGuid, MoveTemp(Node))
87 Объявляет — const auto CreateDataReference = []( const FOperatorSettings& InSettings, const FName InDataType, const FLiteral& InLiteral, const EDataReferenceAccessType InAccessType) { const Frontend::IDataTypeRegistry& DataRegistry2 = Frontend::IDataTypeRegistry::Get(); return DataRegistry2.CreateDataReference(InDataType, InAccessType, InLiteral, InSettings); };
97 Вызывает Transactor.AddInputDataDestination( NodeGuid, Name, DefaultLiteral, CreateDataReference)
103 Возвращает true
```

<a id="sym-682198"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::AddInput::__anonce9c85470102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 92 · function

```
Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::AddInput::__anonce9c85470102( const FOperatorSettings& InSettings, const FName InDataType, const FLiteral& InLiteral, const EDataReferenceAccessType InAccessType)
```

Лямбда AST · строки 92–95

```
87 Захват лямбды — []
93 Объявляет — const Frontend::IDataTypeRegistry& DataRegistry2 = Frontend::IDataTypeRegistry::Get();
94 Возвращает DataRegistry2.CreateDataReference(InDataType, InAccessType, InLiteral, InSettings)
```

<a id="sym-682199"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::RemoveInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 106 · function

```
void Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::RemoveInput(const FVertexName & Name,const FGuid & NodeGuid)
```

AST · строки 106–110

```
108 Вызывает Transactor.RemoveInputDataDestination(Name)
109 Вызывает Transactor.RemoveNode(NodeGuid)
```

<a id="sym-682200"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::AddOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 113 · function

```
bool Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::AddOutput(const FVertexName & Name,const FGuid & NodeGuid)
```

AST · строки 113–135

```
115 Объявляет — TSharedPtr<const FNodeClassMetadata> OutputClassMetadata = DataRegistry.GetOutputClassMetadata(GetMetasoundDataTypeName<DataType>());
116 Если (!OutputClassMetadata)
118   Возвращает false
120 Объявляет — FVertexInterface OutputNodeInterface = OutputClassMetadata->DefaultInterface;
122 Записывает в OutputNodeInterface.GetInputInterface().At(0).VertexName значение Name
123 Записывает в OutputNodeInterface.GetOutputInterface().At(0).VertexName значение Name
125 Объявляет — TUniquePtr<INode> Node = DataRegistry.CreateOutputNode(GetMetasoundDataTypeName<DataType>(), FNodeData{ Name, NodeGuid, OutputNodeInterface });
127 Если (!Node.IsValid())
129   Возвращает false
132 Вызывает Transactor.AddNode(NodeGuid, MoveTemp(Node))
133 Вызывает Transactor.AddOutputDataSource(NodeGuid, Name)
134 Возвращает true
```

<a id="sym-682201"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::RemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 137 · function

```
void Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::RemoveOutput(const FVertexName & Name,const FGuid & NodeGuid)
```

AST · строки 137–141

```
139 Вызывает Transactor.RemoveOutputDataSource(Name)
140 Вызывает Transactor.RemoveNode(NodeGuid)
```

<a id="sym-682202"></a>

## Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 143 · function

```
void Metasound::Test::Generator::Dynamic::FDynamicGeneratorBuilder::Execute()
```

AST · строки 143–146

```
145 Вызывает Generator.OnGenerateAudio(RenderBuffer.GetData(), RenderBuffer.Num())
```

<a id="sym-682203"></a>

## Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 162 · function

```
Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest(const FString & Parameters)
```

AST · строки 162–268

```
165 Объявляет — FDynamicGeneratorBuilder GeneratorBuilder{ 48000, 480 };
168 Объявляет — FVertexInterfaceData LatestInterfaceData;
169 Объявляет — TArray<FVertexInterfaceChange> LatestInterfaceChanges;
171 Вызывает GeneratorBuilder.Generator.OnVertexInterfaceDataUpdated.AddLambda([&LatestInterfaceData](FVertexInterfaceData VertexInterfaceData) { LatestInterfaceData = MoveTemp(VertexInterfaceData); })
176 Вызывает GeneratorBuilder.Generator.OnVertexInterfaceDataUpdatedWithChanges.AddLambda([&LatestInterfaceChanges](const TArray<FVertexInterfaceChange>& VertexInterfaceChanges) { LatestInterfaceChanges = VertexInterfaceChanges; })
182 Объявляет — const FVertexName InputName = "SomeInput";
183 Объявляет — const FGuid InputGuid = FGuid::NewGuid();
186 Объявляет — constexpr float DefaultValue = 123.456f;
187 Вызывает UTEST_TRUE("Added input", GeneratorBuilder.AddInput<float>(InputName, InputGuid, DefaultValue))
190 Вызывает GeneratorBuilder.Execute()
193 Объявляет — const FAnyDataReference* InputRef = LatestInterfaceData.GetInputs().FindDataReference(InputName);
194 Вызывает UTEST_NOT_NULL("Vertex data contains input", InputRef)
195 Объявляет — const float* Value = InputRef->GetValue<float>();
196 Вызывает UTEST_NOT_NULL("Value exists", Value)
197 Вызывает UTEST_EQUAL("Value is default", *Value, DefaultValue)
200 Объявляет — const TArray<FVertexInterfaceChange> InputChanges = LatestInterfaceChanges.FilterByPredicate([InputName](const FVertexInterfaceChange& Other) { return Other.VertexName.IsEqual(InputName); });
204 Вызывает UTEST_EQUAL("There is only one expected change with our Input", InputChanges.Num(), 1)
205 Вызывает UTEST_EQUAL("Input addition is for the right Vertex", InputChanges[0].VertexName, InputName)
206 Вызывает UTEST_EQUAL("Input addition is for the right Vertex type", InputChanges[0].VertexType, EMetasoundFrontendClassType::Input)
207 Вызывает UTEST_EQUAL("Input addition is the Added type", InputChanges[0].ChangeType, Metasound::EVertexInterfaceChangeType::Added)
211 Вызывает GeneratorBuilder.RemoveInput(InputName, InputGuid)
214 Вызывает GeneratorBuilder.Execute()
217 Объявляет — const FAnyDataReference* InputRef = LatestInterfaceData.GetInputs().FindDataReference(InputName);
218 Вызывает UTEST_NULL("Vertex data does not contain input", InputRef)
221 Вызывает UTEST_EQUAL("Input removal is present in changes", LatestInterfaceChanges.Num(), 1)
222 Объявляет — const FVertexInterfaceChange LastChange = LatestInterfaceChanges.Last();
223 Вызывает UTEST_EQUAL("Input removal is for the right Vertex", LastChange.VertexName, InputName)
224 Вызывает UTEST_EQUAL("Input removal is for the right Vertex type", LastChange.VertexType, EMetasoundFrontendClassType::Input)
225 Вызывает UTEST_EQUAL("Input removal is the Removed type", LastChange.ChangeType, Metasound::EVertexInterfaceChangeType::Removed)
229 Объявляет — const FVertexName OutputName = "SomeOutput";
230 Объявляет — const FGuid OutputGuid = FGuid::NewGuid();
232 Вызывает UTEST_TRUE("Added output", GeneratorBuilder.AddOutput<int32>(OutputName, OutputGuid))
235 Вызывает GeneratorBuilder.Execute()
238 Объявляет — const FAnyDataReference* OutputRef = LatestInterfaceData.GetOutputs().FindDataReference(OutputName);
239 Вызывает UTEST_NOT_NULL("Vertex data contains output", OutputRef)
242 Вызывает UTEST_EQUAL("Output addition is present in changes", LatestInterfaceChanges.Num(), 1)
243 Объявляет — const FVertexInterfaceChange LastChange = LatestInterfaceChanges.Last();
244 Вызывает UTEST_EQUAL("Output addition is for the right Vertex", LastChange.VertexName, OutputName)
245 Вызывает UTEST_EQUAL("Output addition is for the right Vertex type", LastChange.VertexType, EMetasoundFrontendClassType::Output)
246 Вызывает UTEST_EQUAL("Output addition is the Removed type", LastChange.ChangeType, Metasound::EVertexInterfaceChangeType::Added)
250 Вызывает GeneratorBuilder.RemoveOutput(OutputName, OutputGuid)
253 Вызывает GeneratorBuilder.Execute()
256 Объявляет — const FAnyDataReference* OutputRef = LatestInterfaceData.GetOutputs().FindDataReference(OutputName);
257 Вызывает UTEST_NULL("Vertex data does not contain output", OutputRef)
260 Вызывает UTEST_EQUAL("Output removal is present in changes", LatestInterfaceChanges.Num(), 1)
261 Объявляет — const FVertexInterfaceChange LastChange = LatestInterfaceChanges.Last();
262 Вызывает UTEST_EQUAL("Output removal is for the right Vertex", LastChange.VertexName, OutputName)
263 Вызывает UTEST_EQUAL("Output removal is for the right Vertex type", LastChange.VertexType, EMetasoundFrontendClassType::Output)
264 Вызывает UTEST_EQUAL("Output removal is the Removed type", LastChange.ChangeType, Metasound::EVertexInterfaceChangeType::Removed)
267 Возвращает true
```

<a id="sym-682204"></a>

## Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest::__anonce9c85470202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 172 · function

```
Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest::__anonce9c85470202(FVertexInterfaceData VertexInterfaceData)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&LatestInterfaceData]
173 Записывает в LatestInterfaceData значение MoveTemp(VertexInterfaceData)
```

<a id="sym-682205"></a>

## Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest::__anonce9c85470302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 177 · function

```
Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest::__anonce9c85470302(const TArray<FVertexInterfaceChange>& VertexInterfaceChanges)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [&LatestInterfaceChanges]
178 Записывает в LatestInterfaceChanges значение VertexInterfaceChanges
```

<a id="sym-682206"></a>

## Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest::__anonce9c85470402

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicGeneratorTests.cpp, строка 201 · function

```
Metasound::Test::Generator::Dynamic::FMetasoundGeneratorDynamicVertexInterfaceUpdatedTest::RunTest::__anonce9c85470402(const FVertexInterfaceChange& Other)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [InputName]
202 Возвращает Other.VertexName.IsEqual(InputName)
```

<a id="sym-682207"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::GetExpandedVertexName

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 30 · function

```
FVertexName Metasound::Test::DynamicInterfaceNodeConfigTests::GetExpandedVertexName(const FVertexName & InBaseName,int32 InIndex)
```

AST · строки 30–37

```
32 Если (InIndex == 0)
34   Возвращает InBaseName
36 Возвращает FVertexName(*FString::Printf(TEXT("%s_%d"), *InBaseName.ToString(), InIndex))
```

<a id="sym-682208"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SubInterfaceTestNode::CreateTestClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 51 · function

```
FClassInterface Metasound::Test::DynamicInterfaceNodeConfigTests::SubInterfaceTestNode::CreateTestClassInterface()
```

AST · строки 51–63

```
53 Возвращает CreateClassInterface( TInputDataVertex<float>(GainInputName, FDataVertexMetadata{ INVTEXT("Gain") }), FSubInterfaceDescription{ ChannelsSubInterfaceName, 1, 8, 2 }, FSubInterface( FLazyName(ChannelsSubInterfaceName), TInputDataVertex<float>(AudioInputName, FDataVertexMetadata{ INVTEXT("Audio input") }) ), FSubInterface( FLazyName(ChannelsSubInterfaceName), TOutputDataVertex<float>(AudioOutputName, FDataVertexMetadata{ INVTEXT("Audio output") }) ) )
```

<a id="sym-682209"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::VariantTestNode::CreateTestClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 76 · function

```
FClassInterface Metasound::Test::DynamicInterfaceNodeConfigTests::VariantTestNode::CreateTestClassInterface()
```

AST · строки 76–82

```
78 Возвращает CreateClassInterface( TInputVariantVertex<float, int32>(ValueInputName, ValueVariantName, FDataVertexMetadata{ INVTEXT("Value input") }), TOutputVariantVertex<float, int32>(ValueOutputName, ValueVariantName, FDataVertexMetadata{ INVTEXT("Value output") }) )
```

<a id="sym-682210"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::CombinedTestNode::CreateTestClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 95 · function

```
FClassInterface Metasound::Test::DynamicInterfaceNodeConfigTests::CombinedTestNode::CreateTestClassInterface()
```

AST · строки 95–106

```
97 Возвращает CreateClassInterface( FSubInterfaceDescription{ ChannelsSubInterfaceName, 1, 8, 2 }, FSubInterface( FLazyName(ChannelsSubInterfaceName), TInputVariantVertex<float, int32>(DataInputName, TypeVariantName, FDataVertexMetadata{ INVTEXT("Data input") }) ), FSubInterface( FLazyName(ChannelsSubInterfaceName), TOutputVariantVertex<float, int32>(DataOutputName, TypeVariantName, FDataVertexMetadata{ INVTEXT("Data output") }) ) )
```

<a id="sym-682211"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::CreateTestClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 122 · function

```
FClassInterface Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::CreateTestClassInterface()
```

AST · строки 122–134

```
124 Возвращает CreateClassInterface( TInputDataVertex<float>(GainInputName, FDataVertexMetadata{ INVTEXT("Gain") }), FSubInterfaceDescription{ ChannelsSubInterfaceName, 1, 8, 2 }, FSubInterface( FLazyName(ChannelsSubInterfaceName), TInputDataVertex<FAudioBuffer>(AudioInputName, FDataVertexMetadata{ INVTEXT("Audio input") }) ), FSubInterface( FLazyName(ChannelsSubInterfaceName), TOutputDataVertex<FAudioBuffer>(AudioOutputName, FDataVertexMetadata{ INVTEXT("Audio output") }) ) )
```

<a id="sym-682212"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 147 · function

```
const FNodeClassMetadata & Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::GetNodeInfo()
```

Границы Ctags · строки 147–168

```
149 Объявляет — auto Create = []() -> FNodeClassMetadata { return FNodeClassMetadata { FNodeClassName{ "Test", "SubInterfaceSerialize", "" }, 1, // Major Version 0, // Minor Version INVTEXT("SubInterface Serialize Test"), INVTEXT("Test node for sub-interface document round-trip"), {}, // Author {}, // Prompt if missing CreateTestClassInterface(), {}, // Category {}, // Keywords FNodeDisplayStyle() }; };
166 Объявляет — static const FNodeClassMetadata Info = Create();
167 Возвращает Info
```

<a id="sym-682213"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::GetNodeInfo::__anoncb8cf14d0102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 150 · function

```
FNodeClassMetadata Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::GetNodeInfo::__anoncb8cf14d0102()
```

Лямбда AST · строки 150–165

```
149 Захват лямбды — []
151 Возвращает FNodeClassMetadata { FNodeClassName{ "Test", "SubInterfaceSerialize", "" }, 1, // Major Version 0, // Minor Version INVTEXT("SubInterface Serialize Test"), INVTEXT("Test node for sub-interface document round-trip"), {}, // Author {}, // Prompt if missing CreateTestClassInterface(), {}, // Category {}, // Keywords FNodeDisplayStyle() }
```

<a id="sym-682214"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 170 · function

```
TUniquePtr<IOperator> Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 170–189

```
172 Записывает в LastInputSubInterfaceInstanceCount значение InParams.InputData.GetNumSubInterfaceInstances(ChannelsSubInterfaceName)
174 Объявляет — TUniquePtr<FOperator> Op = MakeUnique<FOperator>();
176 Записывает в Op->GainInput значение InParams.InputData.GetOrCreateDefaultDataReadReference<float>(GainInputName, InParams.OperatorSettings)
177 Записывает в Op->AudioInputBuffers значение InParams.InputData.GetOrCreateDefaultSubInterfaceDataReadReferences<FAudioBuffer>( ChannelsSubInterfaceName, AudioInputName, InParams.OperatorSettings)
182 Объявляет — const uint32 NumInstances = InParams.InputData.GetNumSubInterfaceInstances(ChannelsSubInterfaceName);
183 Цикл — for (uint32 i = 0; i < NumInstances; ++i)
185   Вызывает Op->AudioOutputBuffers.Emplace(TDataWriteReference<FAudioBuffer>::CreateNew(InParams.OperatorSettings))
188 Возвращает Op
```

<a id="sym-682215"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 191 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 191–201

```
193 Если (GainInput.IsSet())
195   Вызывает InOutVertexData.BindReadVertex(GainInputName, GainInput.GetValue())
197 Цикл — for (int32 i = 0; i < AudioInputBuffers.Num(); ++i)
199   Вызывает InOutVertexData.BindReadVertex(GetExpandedVertexName(AudioInputName, i), AudioInputBuffers[i])
```

<a id="sym-682216"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 203 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigTests::SerializeTestNode::FOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 203–209

```
205 Цикл — for (int32 i = 0; i < AudioOutputBuffers.Num(); ++i)
207   Вызывает InOutVertexData.BindVertex(GetExpandedVertexName(AudioOutputName, i), AudioOutputBuffers[i])
```

<a id="sym-682217"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::CreateTestClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 233 · function

```
FClassInterface Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::CreateTestClassInterface()
```

AST · строки 233–245

```
235 Возвращает CreateClassInterface( TInputDataVertex<float>(GainInputName, FDataVertexMetadata{ INVTEXT("Gain") }), FSubInterfaceDescription{ ChannelsSubInterfaceName, 1, 8, 2 }, FSubInterface( FLazyName(ChannelsSubInterfaceName), TInputDataVertex<float>(AudioInputName, FDataVertexMetadata{ INVTEXT("Audio input") }) ), FSubInterface( FLazyName(ChannelsSubInterfaceName), TOutputDataVertex<float>(AudioOutputName, FDataVertexMetadata{ INVTEXT("Audio output") }) ) )
```

<a id="sym-682218"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 254 · function

```
const FNodeClassMetadata & Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::GetNodeInfo()
```

Границы Ctags · строки 254–275

```
256 Объявляет — auto Create = []() -> FNodeClassMetadata { return FNodeClassMetadata { FNodeClassName{ "Test", "ConfigSubInterface", "" }, 1, // Major Version 0, // Minor Version INVTEXT("Config SubInterface Test"), INVTEXT("Test node for sub-interface configuration round-trip"), {}, // Author {}, // Prompt if missing CreateTestClassInterface(), {}, // Category {}, // Keywords FNodeDisplayStyle() }; };
273 Объявляет — static const FNodeClassMetadata Info = Create();
274 Возвращает Info
```

<a id="sym-682219"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::GetNodeInfo::__anoncb8cf14d0202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 257 · function

```
FNodeClassMetadata Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::GetNodeInfo::__anoncb8cf14d0202()
```

Лямбда AST · строки 257–272

```
256 Захват лямбды — []
258 Возвращает FNodeClassMetadata { FNodeClassName{ "Test", "ConfigSubInterface", "" }, 1, // Major Version 0, // Minor Version INVTEXT("Config SubInterface Test"), INVTEXT("Test node for sub-interface configuration round-trip"), {}, // Author {}, // Prompt if missing CreateTestClassInterface(), {}, // Category {}, // Keywords FNodeDisplayStyle() }
```

<a id="sym-682220"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 277 · function

```
TUniquePtr<IOperator> Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 277–292

```
279 Объявляет — TUniquePtr<FOperator> Op = MakeUnique<FOperator>();
281 Записывает в Op->GainInput значение InParams.InputData.GetOrCreateDefaultDataReadReference<float>(GainInputName, InParams.OperatorSettings)
282 Записывает в Op->AudioInputs значение InParams.InputData.GetOrCreateDefaultSubInterfaceDataReadReferences<float>( ChannelsSubInterfaceName, AudioInputName, InParams.OperatorSettings)
285 Объявляет — const uint32 NumInstances = InParams.InputData.GetNumSubInterfaceInstances(ChannelsSubInterfaceName);
286 Цикл — for (uint32 i = 0; i < NumInstances; ++i)
288   Вызывает Op->AudioOutputs.Emplace(TDataWriteReference<float>::CreateNew(0.0f))
291 Возвращает Op
```

<a id="sym-682221"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 294 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 294–304

```
296 Если (GainInput.IsSet())
298   Вызывает InOutVertexData.BindReadVertex(GainInputName, GainInput.GetValue())
300 Цикл — for (int32 i = 0; i < AudioInputs.Num(); ++i)
302   Вызывает InOutVertexData.BindReadVertex(GetExpandedVertexName(AudioInputName, i), AudioInputs[i])
```

<a id="sym-682222"></a>

## Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 306 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigTests::ConfigTestNode::FOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 306–312

```
308 Цикл — for (int32 i = 0; i < AudioOutputs.Num(); ++i)
310   Вызывает InOutVertexData.BindVertex(GetExpandedVertexName(AudioOutputName, i), AudioOutputs[i])
```

<a id="sym-682223"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 331 · function

```
TEST_METHOD(ClassInterface_HasSubInterfaceDescriptions)
```

AST · строки 331–341

```
333 Объявляет — FClassInterface ClassInterface = SubInterfaceTestNode::CreateTestClassInterface();
335 Объявляет — TConstArrayView<FSubInterfaceDescription> Descriptions = ClassInterface.GetSubInterfaceDescriptions();
336 Вызывает ASSERT_THAT(AreEqual(Descriptions.Num(), 1))
337 Вызывает ASSERT_THAT(AreEqual(Descriptions[0].SubInterfaceName, SubInterfaceTestNode::ChannelsSubInterfaceName))
338 Вызывает ASSERT_THAT(AreEqual(Descriptions[0].Min, 1u))
339 Вызывает ASSERT_THAT(AreEqual(Descriptions[0].Max, 8u))
340 Вызывает ASSERT_THAT(AreEqual(Descriptions[0].NumDefault, 2u))
```

<a id="sym-682224"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 344 · function

```
TEST_METHOD(CreateVertexInterface_VariousCounts_HasCorrectVertexCount)
```

AST · строки 344–356

```
346 Объявляет — FClassInterface ClassInterface = SubInterfaceTestNode::CreateTestClassInterface();
349 Перебор — for (const auto& [Num, ExpectedInputs, ExpectedOutputs] : TArray<TTuple<uint32, int32, int32>>{ {1, 2, 1}, {2, 3, 2}, {4, 5, 4}, {8, 9, 8}})
352   Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface({ { SubInterfaceTestNode::ChannelsSubInterfaceName, Num } }, {});
353   Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), ExpectedInputs))
354   Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetOutputInterface().Num(), ExpectedOutputs))
```

<a id="sym-682225"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 360 · function

```
TEST_METHOD(SubInterfaceLayout_ForEachInstance_IteratesCorrectCountWithOneVertexEach)
```

AST · строки 360–385

```
362 Объявляет — FClassInterface ClassInterface = SubInterfaceTestNode::CreateTestClassInterface();
364 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface({ { SubInterfaceTestNode::ChannelsSubInterfaceName, 3 } }, {});
366 Объявляет — int32 InputInstanceCount = 0;
367 Вызывает VertexInterface.GetInputInterface().ForEachSubInterfaceInstance( SubInterfaceTestNode::ChannelsSubInterfaceName, [this, &InputInstanceCount](TConstArrayView<FInputDataVertex> Vertices) { InputInstanceCount++; ASSERT_THAT(AreEqual(Vertices.Num(), 1)); })
374 Вызывает ASSERT_THAT(AreEqual(InputInstanceCount, 3))
376 Объявляет — int32 OutputInstanceCount = 0;
377 Вызывает VertexInterface.GetOutputInterface().ForEachSubInterfaceInstance( SubInterfaceTestNode::ChannelsSubInterfaceName, [this, &OutputInstanceCount](TConstArrayView<FOutputDataVertex> Vertices) { OutputInstanceCount++; ASSERT_THAT(AreEqual(Vertices.Num(), 1)); })
384 Вызывает ASSERT_THAT(AreEqual(OutputInstanceCount, 3))
```

<a id="sym-682226"></a>

## TEST_METHOD::__anoncb8cf14d0302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 370 · function

```
TEST_METHOD::__anoncb8cf14d0302(TConstArrayView<FInputDataVertex> Vertices)
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [this, &InputInstanceCount]
371 Операция — InputInstanceCount++
372 Вызывает ASSERT_THAT(AreEqual(Vertices.Num(), 1))
```

<a id="sym-682227"></a>

## TEST_METHOD::__anoncb8cf14d0402

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 380 · function

```
TEST_METHOD::__anoncb8cf14d0402(TConstArrayView<FOutputDataVertex> Vertices)
```

Лямбда AST · строки 380–383

```
379 Захват лямбды — [this, &OutputInstanceCount]
381 Операция — OutputInstanceCount++
382 Вызывает ASSERT_THAT(AreEqual(Vertices.Num(), 1))
```

<a id="sym-682228"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 397 · function

```
TEST_METHOD(VertexInterfaceData_VariousCounts_GetNumAndBindSucceed)
```

AST · строки 397–437

```
399 Объявляет — FClassInterface ClassInterface = SubInterfaceTestNode::CreateTestClassInterface();
401 Перебор — for (uint32 NumInstances : { 1u, 2u, 4u, 8u })
403   Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface({ { SubInterfaceTestNode::ChannelsSubInterfaceName, NumInstances } }, {});
406   Объявляет — FInputVertexInterfaceData InputData(VertexInterface.GetInputInterface());
407   Вызывает ASSERT_THAT(AreEqual(InputData.GetNumSubInterfaceInstances(SubInterfaceTestNode::ChannelsSubInterfaceName), NumInstances))
409   Объявляет — TArray<TDataWriteReference<float>> InputRefs;
410   Цикл — for (uint32 i = 0; i < NumInstances; ++i)
412     Вызывает InputRefs.Emplace(TDataWriteReference<float>::CreateNew(0.0f))
415   Вызывает InputData.BindSubInterfaceVertices( SubInterfaceTestNode::ChannelsSubInterfaceName, SubInterfaceTestNode::AudioInputName, InputRefs)
419   Вызывает ASSERT_THAT(IsTrue(InputData.IsVertexBound(SubInterfaceTestNode::AudioInputName)))
422   Объявляет — FOutputVertexInterfaceData OutputData(VertexInterface.GetOutputInterface());
423   Вызывает ASSERT_THAT(AreEqual(OutputData.GetNumSubInterfaceInstances(SubInterfaceTestNode::ChannelsSubInterfaceName), NumInstances))
425   Объявляет — TArray<TDataWriteReference<float>> OutputRefs;
426   Цикл — for (uint32 i = 0; i < NumInstances; ++i)
428     Вызывает OutputRefs.Emplace(TDataWriteReference<float>::CreateNew(0.0f))
431   Вызывает OutputData.BindSubInterfaceVertices( SubInterfaceTestNode::ChannelsSubInterfaceName, SubInterfaceTestNode::AudioOutputName, OutputRefs)
435   Вызывает ASSERT_THAT(IsTrue(OutputData.IsVertexBound(SubInterfaceTestNode::AudioOutputName)))
```

<a id="sym-682229"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 447 · function

```
TEST_METHOD(ClassInterface_HasVariantDescriptions)
```

AST · строки 447–455

```
449 Объявляет — FClassInterface ClassInterface = VariantTestNode::CreateTestClassInterface();
451 Объявляет — TConstArrayView<FVariantDescription> Descriptions = ClassInterface.GetVariantDescriptions();
452 Вызывает ASSERT_THAT(AreEqual(Descriptions.Num(), 1))
453 Вызывает ASSERT_THAT(AreEqual(Descriptions[0].VariantName, VariantTestNode::ValueVariantName))
454 Вызывает ASSERT_THAT(AreEqual(Descriptions[0].DataTypes.Num(), 2))
```

<a id="sym-682230"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 457 · function

```
TEST_METHOD(CreateVertexInterface_FloatVariant_HasFloatVertices)
```

AST · строки 457–475

```
459 Объявляет — FClassInterface ClassInterface = VariantTestNode::CreateTestClassInterface();
461 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface({}, { { VariantTestNode::ValueVariantName, GetMetasoundDataTypeName<float>() } });
463 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 1))
464 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetOutputInterface().Num(), 1))
467 Объявляет — const FInputDataVertex* InputVertex = VertexInterface.GetInputInterface().Find(VariantTestNode::ValueInputName);
468 Вызывает ASSERT_THAT(IsNotNull(InputVertex))
469 Вызывает ASSERT_THAT(AreEqual(InputVertex->DataTypeName, GetMetasoundDataTypeName<float>()))
472 Объявляет — const FOutputDataVertex* OutputVertex = VertexInterface.GetOutputInterface().Find(VariantTestNode::ValueOutputName);
473 Вызывает ASSERT_THAT(IsNotNull(OutputVertex))
474 Вызывает ASSERT_THAT(AreEqual(OutputVertex->DataTypeName, GetMetasoundDataTypeName<float>()))
```

<a id="sym-682231"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 477 · function

```
TEST_METHOD(CreateVertexInterface_Int32Variant_HasInt32Vertices)
```

AST · строки 477–490

```
479 Объявляет — FClassInterface ClassInterface = VariantTestNode::CreateTestClassInterface();
481 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface({}, { { VariantTestNode::ValueVariantName, GetMetasoundDataTypeName<int32>() } });
483 Объявляет — const FInputDataVertex* InputVertex = VertexInterface.GetInputInterface().Find(VariantTestNode::ValueInputName);
484 Вызывает ASSERT_THAT(IsNotNull(InputVertex))
485 Вызывает ASSERT_THAT(AreEqual(InputVertex->DataTypeName, GetMetasoundDataTypeName<int32>()))
487 Объявляет — const FOutputDataVertex* OutputVertex = VertexInterface.GetOutputInterface().Find(VariantTestNode::ValueOutputName);
488 Вызывает ASSERT_THAT(IsNotNull(OutputVertex))
489 Вызывает ASSERT_THAT(AreEqual(OutputVertex->DataTypeName, GetMetasoundDataTypeName<int32>()))
```

<a id="sym-682232"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 492 · function

```
TEST_METHOD(CreateVertexInterface_DefaultVariant_HasUnresolvedType)
```

AST · строки 492–503

```
494 Объявляет — FClassInterface ClassInterface = VariantTestNode::CreateTestClassInterface();
498 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface();
500 Объявляет — const FInputDataVertex* InputVertex = VertexInterface.GetInputInterface().Find(VariantTestNode::ValueInputName);
501 Вызывает ASSERT_THAT(IsNotNull(InputVertex))
502 Вызывает ASSERT_THAT(AreEqual(InputVertex->DataTypeName, FName(NAME_None)))
```

<a id="sym-682233"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 505 · function

```
TEST_METHOD(FindVariantDescriptionForInput_FindsCorrectVariant)
```

AST · строки 505–512

```
507 Объявляет — FClassInterface ClassInterface = VariantTestNode::CreateTestClassInterface();
509 Объявляет — const FVariantDescription* Description = ClassInterface.FindVariantDescriptionForInput(VariantTestNode::ValueInputName);
510 Вызывает ASSERT_THAT(IsNotNull(Description))
511 Вызывает ASSERT_THAT(AreEqual(Description->VariantName, VariantTestNode::ValueVariantName))
```

<a id="sym-682234"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 514 · function

```
TEST_METHOD(FindVariantDescriptionForOutput_FindsCorrectVariant)
```

AST · строки 514–521

```
516 Объявляет — FClassInterface ClassInterface = VariantTestNode::CreateTestClassInterface();
518 Объявляет — const FVariantDescription* Description = ClassInterface.FindVariantDescriptionForOutput(VariantTestNode::ValueOutputName);
519 Вызывает ASSERT_THAT(IsNotNull(Description))
520 Вызывает ASSERT_THAT(AreEqual(Description->VariantName, VariantTestNode::ValueVariantName))
```

<a id="sym-682235"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 531 · function

```
TEST_METHOD(CreateVertexInterface_SubInterfaceAndVariant_HasCorrectCounts)
```

AST · строки 531–542

```
533 Объявляет — FClassInterface ClassInterface = CombinedTestNode::CreateTestClassInterface();
535 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 3 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<float>() } });
540 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 3))
541 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetOutputInterface().Num(), 3))
```

<a id="sym-682236"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 544 · function

```
TEST_METHOD(CreateVertexInterface_SubInterfaceAndVariant_VerticesHaveCorrectType)
```

AST · строки 544–563

```
546 Объявляет — FClassInterface ClassInterface = CombinedTestNode::CreateTestClassInterface();
548 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 2 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<int32>() } });
553 Перебор — for (const FInputDataVertex& Vertex : VertexInterface.GetInputInterface())
555   Вызывает ASSERT_THAT(AreEqual(Vertex.DataTypeName, GetMetasoundDataTypeName<int32>()))
559 Перебор — for (const FOutputDataVertex& Vertex : VertexInterface.GetOutputInterface())
561   Вызывает ASSERT_THAT(AreEqual(Vertex.DataTypeName, GetMetasoundDataTypeName<int32>()))
```

<a id="sym-682237"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 565 · function

```
TEST_METHOD(SubInterfaceLayout_WithVariant_ForEachInstanceWorks)
```

AST · строки 565–592

```
567 Объявляет — FClassInterface ClassInterface = CombinedTestNode::CreateTestClassInterface();
569 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 3 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<float>() } });
573 Объявляет — int32 InputInstanceCount = 0;
574 Вызывает VertexInterface.GetInputInterface().ForEachSubInterfaceInstance( CombinedTestNode::ChannelsSubInterfaceName, [&InputInstanceCount](TConstArrayView<FInputDataVertex> Vertices) { InputInstanceCount++; })
581 Вызывает ASSERT_THAT(AreEqual(InputInstanceCount, 3))
583 Объявляет — int32 OutputInstanceCount = 0;
584 Вызывает VertexInterface.GetOutputInterface().ForEachSubInterfaceInstance( CombinedTestNode::ChannelsSubInterfaceName, [&OutputInstanceCount](TConstArrayView<FOutputDataVertex> Vertices) { OutputInstanceCount++; })
591 Вызывает ASSERT_THAT(AreEqual(OutputInstanceCount, 3))
```

<a id="sym-682238"></a>

## TEST_METHOD::__anoncb8cf14d0502

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 577 · function

```
TEST_METHOD::__anoncb8cf14d0502(TConstArrayView<FInputDataVertex> Vertices)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [&InputInstanceCount]
578 Операция — InputInstanceCount++
```

<a id="sym-682239"></a>

## TEST_METHOD::__anoncb8cf14d0602

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 587 · function

```
TEST_METHOD::__anoncb8cf14d0602(TConstArrayView<FOutputDataVertex> Vertices)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [&OutputInstanceCount]
588 Операция — OutputInstanceCount++
```

<a id="sym-682240"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 594 · function

```
TEST_METHOD(VertexInterfaceData_SubInterfaceAndVariant_BindSucceeds)
```

AST · строки 594–617

```
596 Объявляет — FClassInterface ClassInterface = CombinedTestNode::CreateTestClassInterface();
598 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 2 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<float>() } });
601 Объявляет — FInputVertexInterfaceData InputData(VertexInterface.GetInputInterface());
603 Вызывает ASSERT_THAT(AreEqual(InputData.GetNumSubInterfaceInstances(CombinedTestNode::ChannelsSubInterfaceName), 2u))
605 Объявляет — TArray<TDataWriteReference<float>> FloatRefs;
606 Цикл — for (uint32 i = 0; i < 2; ++i)
608   Вызывает FloatRefs.Emplace(TDataWriteReference<float>::CreateNew(0.0f))
611 Вызывает InputData.BindSubInterfaceVertices( CombinedTestNode::ChannelsSubInterfaceName, CombinedTestNode::DataInputName, FloatRefs)
616 Вызывает ASSERT_THAT(IsTrue(InputData.IsVertexBound(CombinedTestNode::DataInputName)))
```

<a id="sym-682241"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 619 · function

```
TEST_METHOD(IndependentConfigChanges_SubInterfaceCountAndVariantType)
```

AST · строки 619–658

```
621 Объявляет — FClassInterface ClassInterface = CombinedTestNode::CreateTestClassInterface();
625 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 2 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<float>() } });
628 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 2))
629 Перебор — for (const FInputDataVertex& Vertex : VertexInterface.GetInputInterface())
631   Вызывает ASSERT_THAT(AreEqual(Vertex.DataTypeName, GetMetasoundDataTypeName<float>()))
637 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 4 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<int32>() } });
640 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 4))
641 Перебор — for (const FInputDataVertex& Vertex : VertexInterface.GetInputInterface())
643   Вызывает ASSERT_THAT(AreEqual(Vertex.DataTypeName, GetMetasoundDataTypeName<int32>()))
649 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface( { { CombinedTestNode::ChannelsSubInterfaceName, 2 } }, { { CombinedTestNode::TypeVariantName, GetMetasoundDataTypeName<int32>() } });
652 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 2))
653 Перебор — for (const FInputDataVertex& Vertex : VertexInterface.GetInputInterface())
655   Вызывает ASSERT_THAT(AreEqual(Vertex.DataTypeName, GetMetasoundDataTypeName<int32>()))
```

<a id="sym-682242"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 672 · function

```
TEST_METHOD(ConstructFromVertexInterface_NoSubInterfacesOrVariants)
```

AST · строки 672–687

```
674 Объявляет — FVertexInterface VertexInterface( FInputVertexInterface(TInputDataVertex<float>("In", FDataVertexMetadata{})), FOutputVertexInterface(TOutputDataVertex<float>("Out", FDataVertexMetadata{})) );
679 Объявляет — FClassInterface ClassInterface(VertexInterface);
681 Вызывает ASSERT_THAT(AreEqual(ClassInterface.GetSubInterfaceDescriptions().Num(), 0))
682 Вызывает ASSERT_THAT(AreEqual(ClassInterface.GetVariantDescriptions().Num(), 0))
685 Объявляет — FVertexInterface RoundTripped = ClassInterface.CreateVertexInterface();
686 Вызывает ASSERT_THAT(IsTrue(RoundTripped == VertexInterface))
```

<a id="sym-682243"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 689 · function

```
TEST_METHOD(ClassInterface_IsCopyable)
```

AST · строки 689–702

```
691 Объявляет — FClassInterface Original = Test::DynamicInterfaceNodeConfigTests::SubInterfaceTestNode::CreateTestClassInterface();
692 Объявляет — FClassInterface Copy(Original);
694 Вызывает ASSERT_THAT(AreEqual(Copy.GetSubInterfaceDescriptions().Num(), 1))
696 Объявляет — FVertexInterface OriginalVI = Original.CreateVertexInterface( { { FName("Channels"), 2u } }, {});
698 Объявляет — FVertexInterface CopyVI = Copy.CreateVertexInterface( { { FName("Channels"), 2u } }, {});
701 Вызывает ASSERT_THAT(IsTrue(OriginalVI == CopyVI))
```

<a id="sym-682244"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 704 · function

```
TEST_METHOD(ExplicitConversion_ProducesDefaultInterface)
```

AST · строки 704–713

```
706 Объявляет — FClassInterface ClassInterface = Test::DynamicInterfaceNodeConfigTests::SubInterfaceTestNode::CreateTestClassInterface();
709 Объявляет — FVertexInterface Implicit = FVertexInterface(ClassInterface);
710 Объявляет — FVertexInterface Explicit = ClassInterface.CreateVertexInterface();
712 Вызывает ASSERT_THAT(IsTrue(Implicit == Explicit))
```

<a id="sym-682245"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 715 · function

```
TEST_METHOD(ClassInterface_WithoutSubInterfaces_ProducesCorrectDefault)
```

AST · строки 715–735

```
720 Объявляет — FClassInterface ClassInterface = CreateClassInterface( TInputDataVertex<float>("In", FDataVertexMetadata{}), TOutputDataVertex<float>("Out", FDataVertexMetadata{}) );
725 Вызывает ASSERT_THAT(AreEqual(ClassInterface.GetSubInterfaceDescriptions().Num(), 0))
726 Вызывает ASSERT_THAT(AreEqual(ClassInterface.GetVariantDescriptions().Num(), 0))
728 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface();
729 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 1))
730 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetOutputInterface().Num(), 1))
732 Объявляет — const FInputDataVertex* InputVertex = VertexInterface.GetInputInterface().Find("In");
733 Вызывает ASSERT_THAT(IsNotNull(InputVertex))
734 Вызывает ASSERT_THAT(AreEqual(InputVertex->DataTypeName, GetMetasoundDataTypeName<float>()))
```

<a id="sym-682246"></a>

## CreateTestSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 757 · function

```
UMetaSoundSourceBuilder & CreateTestSourceBuilder(FMetaSoundBuilderNodeOutputHandle & OutOnPlay,FMetaSoundBuilderNodeInputHandle & OutOnFinished,TArray<FMetaSoundBuilderNodeInputHandle> & OutAudioOuts)
```

Границы Ctags · строки 757–777

```
762 Объявляет — EMetaSoundBuilderResult Result;
763 Объявляет — UMetaSoundSourceBuilder* Builder = UMetaSoundBuilderSubsystem::GetChecked().CreateSourceBuilder( "SubInterfaceSerializeTest", OutOnPlay, OutOnFinished, OutAudioOuts, Result, EMetaSoundOutputAudioFormat::Mono, true);
774 Вызывает ensureAlwaysMsgf(Builder != nullptr, TEXT("CreateSourceBuilder returned null"))
775 Вызывает ensureAlwaysMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("CreateSourceBuilder failed"))
776 Возвращает *Builder
```

<a id="sym-682247"></a>

## BuildGeneratorFromBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 781 · function

```
TUniquePtr<FMetasoundGenerator> BuildGeneratorFromBuilder(UMetaSoundSourceBuilder & Builder)
```

AST · строки 781–820

```
783 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstBuilder().GetConstDocumentChecked();
784 Объявляет — const FTopLevelAssetPath AssetPath(GetTransientPackage()->GetFName(), FName("SerializeTest"));
786 Объявляет — TUniquePtr<FFrontendGraph> Graph = FGraphBuilder::CreateGraph(Document, AssetPath);
787 Если (!Graph)
789   Возвращает nullptr
792 Объявляет — FOperatorBuilderSettings BuilderSettings;
793 Записывает в BuilderSettings.bFailOnAnyError значение true
794 Записывает в BuilderSettings.bPopulateInternalDataReferences значение true
795 Записывает в BuilderSettings.bValidateEdgeDataTypesMatch значение true
796 Записывает в BuilderSettings.bValidateNoCyclesInGraph значение true
797 Записывает в BuilderSettings.bValidateNoDuplicateInputs значение true
798 Записывает в BuilderSettings.bValidateOperatorOutputsAreBound значение true
799 Записывает в BuilderSettings.bValidateVerticesExist значение true
801 Объявляет — constexpr FSampleRate SampleRate = 48000;
802 Объявляет — constexpr int32 SamplesPerBlock = 256;
803 Объявляет — const FOperatorSettings OperatorSettings{ SampleRate, static_cast<float>(SampleRate) / SamplesPerBlock };
805 Объявляет — FMetasoundEnvironment Environment;
806 Вызывает Environment.SetValue<uint64>(CoreInterface::Environment::InstanceID, 123)
808 Объявляет — FGeneratorInitParams GeneratorInitParams { .OperatorSettings = OperatorSettings, .BuilderSettings = MoveTemp(BuilderSettings), .Graph = MakeShared<const FFrontendGraph, ESPMode::ThreadSafe>(*Graph), .Environment = Environment, .AudioOutputNames = { Metasound::Engine::OutputFormatMonoInterface::Outputs::MonoOut }, .bBuildSynchronous = true, .AssetPath = FTopLevelAssetPath(FName(), "TestMetasound") };
819 Возвращает MakeUnique<FMetasoundConstGraphGenerator>(MoveTemp(GeneratorInitParams))
```

<a id="sym-682248"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 822 · function

```
TEST_METHOD(RegisteredNode_BuildsThroughDocument)
```

AST · строки 822–835

```
824 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
825 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
826 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
827 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
829 Объявляет — EMetaSoundBuilderResult Result;
830 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
831 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
833 Объявляет — TUniquePtr<FMetasoundGenerator> Generator = BuildGeneratorFromBuilder(Builder);
834 Вызывает ASSERT_THAT(IsNotNull(Generator.Get()))
```

<a id="sym-682249"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 837 · function

```
TEST_METHOD(DocumentRoundTrip_SubInterfaceInstanceCount_IsPreserved)
```

AST · строки 837–866

```
840 Записывает в SerializeTestNode::FOperator::LastInputSubInterfaceInstanceCount значение 0
842 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
843 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
844 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
845 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
847 Объявляет — EMetaSoundBuilderResult Result;
848 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
849 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
853 Объявляет — FMetaSoundBuilderNodeOutputHandle AudioOutHandle = Builder.FindNodeOutputByName(NodeHandle, SerializeTestNode::AudioOutputName, Result);
854 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
855 Вызывает ASSERT_THAT(IsTrue(AudioOuts.Num() > 0))
856 Вызывает Builder.ConnectNodes(AudioOutHandle, AudioOuts[0], Result)
857 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
859 Объявляет — TUniquePtr<FMetasoundGenerator> Generator = BuildGeneratorFromBuilder(Builder);
860 Вызывает ASSERT_THAT(IsNotNull(Generator.Get()))
865 Вызывает ASSERT_THAT(AreEqual(SerializeTestNode::FOperator::LastInputSubInterfaceInstanceCount, 2u))
```

<a id="sym-682250"></a>

## CreateTestSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 886 · function

```
UMetaSoundSourceBuilder & CreateTestSourceBuilder(FMetaSoundBuilderNodeOutputHandle & OutOnPlay,FMetaSoundBuilderNodeInputHandle & OutOnFinished,TArray<FMetaSoundBuilderNodeInputHandle> & OutAudioOuts)
```

Границы Ctags · строки 886–906

```
891 Объявляет — EMetaSoundBuilderResult Result;
892 Объявляет — UMetaSoundSourceBuilder* Builder = UMetaSoundBuilderSubsystem::GetChecked().CreateSourceBuilder( "ConfigRoundTripTest", OutOnPlay, OutOnFinished, OutAudioOuts, Result, EMetaSoundOutputAudioFormat::Mono, true);
903 Вызывает ensureAlwaysMsgf(Builder != nullptr, TEXT("CreateSourceBuilder returned null"))
904 Вызывает ensureAlwaysMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("CreateSourceBuilder failed"))
905 Возвращает *Builder
```

<a id="sym-682251"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 908 · function

```
TEST_METHOD(AddNodeWithConfig_DefaultCount_DocumentHasCorrectVertexCount)
```

AST · строки 908–926

```
910 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
911 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
912 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
913 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
915 Объявляет — EMetaSoundBuilderResult Result;
916 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(ConfigTestNodeClassName, Result);
917 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
922 Объявляет — const FMetasoundFrontendNode* Node = Builder.GetConstBuilder().FindNode(NodeHandle.NodeID);
923 Вызывает ASSERT_THAT(IsNotNull(Node))
924 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 3))
925 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 2))
```

<a id="sym-682252"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 928 · function

```
TEST_METHOD(SetNodeConfig_NonDefaultCount_DocumentHasCorrectVertexCount)
```

AST · строки 928–952

```
930 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
931 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
932 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
933 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
935 Объявляет — EMetaSoundBuilderResult Result;
936 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(ConfigTestNodeClassName, Result);
937 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
940 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
942 Вызывает NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>().SubInterfaceCounts.Add(ConfigTestNode::ChannelsSubInterfaceName, 4)
944 Объявляет — bool bConfigSet = Builder.GetBuilder().SetNodeConfiguration(NodeHandle.NodeID, MoveTemp(NewConfig));
945 Вызывает ASSERT_THAT(IsTrue(bConfigSet))
948 Объявляет — const FMetasoundFrontendNode* Node = Builder.GetConstBuilder().FindNode(NodeHandle.NodeID);
949 Вызывает ASSERT_THAT(IsNotNull(Node))
950 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 5))
951 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 4))
```

<a id="sym-682253"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 954 · function

```
TEST_METHOD(GraphRoundTrip_NonDefaultSubInterfaceCount_VertexInterfaceHasCorrectInputCount)
```

AST · строки 954–986

```
956 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
957 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
958 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
959 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
961 Объявляет — EMetaSoundBuilderResult Result;
962 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(ConfigTestNodeClassName, Result);
963 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
966 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
968 Вызывает NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>().SubInterfaceCounts.Add(ConfigTestNode::ChannelsSubInterfaceName, 4)
969 Вызывает Builder.GetBuilder().SetNodeConfiguration(NodeHandle.NodeID, MoveTemp(NewConfig))
972 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstBuilder().GetConstDocumentChecked();
973 Объявляет — const FTopLevelAssetPath AssetPath(GetTransientPackage()->GetFName(), FName("ConfigRoundTripTest"));
974 Объявляет — TUniquePtr<FFrontendGraph> Graph = FGraphBuilder::CreateGraph(Document, AssetPath);
975 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
978 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
979 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
981 Объявляет — const FVertexInterface& VertexInterface = GraphNode->GetVertexInterface();
984 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetInputInterface().Num(), 5))
985 Вызывает ASSERT_THAT(AreEqual(VertexInterface.GetOutputInterface().Num(), 4))
```

<a id="sym-682254"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 989 · function

```
TEST_METHOD(GraphRoundTrip_NonDefaultSubInterfaceCount_SubInterfaceLayoutIsPreserved)
```

AST · строки 989–1036

```
991 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
992 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
993 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
994 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
996 Объявляет — EMetaSoundBuilderResult Result;
997 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(ConfigTestNodeClassName, Result);
998 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1001 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
1003 Вызывает NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>().SubInterfaceCounts.Add(ConfigTestNode::ChannelsSubInterfaceName, 4)
1004 Вызывает Builder.GetBuilder().SetNodeConfiguration(NodeHandle.NodeID, MoveTemp(NewConfig))
1007 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstBuilder().GetConstDocumentChecked();
1008 Объявляет — const FTopLevelAssetPath AssetPath(GetTransientPackage()->GetFName(), FName("ConfigRoundTripTest"));
1009 Объявляет — TUniquePtr<FFrontendGraph> Graph = FGraphBuilder::CreateGraph(Document, AssetPath);
1010 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1012 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1013 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1015 Объявляет — const FVertexInterface& VertexInterface = GraphNode->GetVertexInterface();
1018 Объявляет — int32 InputInstanceCount = 0;
1019 Вызывает VertexInterface.GetInputInterface().ForEachSubInterfaceInstance( ConfigTestNode::ChannelsSubInterfaceName, [&InputInstanceCount](TConstArrayView<FInputDataVertex> Vertices) { InputInstanceCount++; })
1025 Вызывает ASSERT_THAT(AreEqual(InputInstanceCount, 4))
1028 Объявляет — int32 OutputInstanceCount = 0;
1029 Вызывает VertexInterface.GetOutputInterface().ForEachSubInterfaceInstance( ConfigTestNode::ChannelsSubInterfaceName, [&OutputInstanceCount](TConstArrayView<FOutputDataVertex> Vertices) { OutputInstanceCount++; })
1035 Вызывает ASSERT_THAT(AreEqual(OutputInstanceCount, 4))
```

<a id="sym-682255"></a>

## TEST_METHOD::__anoncb8cf14d0702

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1022 · function

```
TEST_METHOD::__anoncb8cf14d0702(TConstArrayView<FInputDataVertex> Vertices)
```

Лямбда AST · строки 1022–1024

```
1021 Захват лямбды — [&InputInstanceCount]
1023 Операция — InputInstanceCount++
```

<a id="sym-682256"></a>

## TEST_METHOD::__anoncb8cf14d0802

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1032 · function

```
TEST_METHOD::__anoncb8cf14d0802(TConstArrayView<FOutputDataVertex> Vertices)
```

Лямбда AST · строки 1032–1034

```
1031 Захват лямбды — [&OutputInstanceCount]
1033 Операция — OutputInstanceCount++
```

<a id="sym-682257"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1038 · function

```
TEST_METHOD(GraphRoundTrip_NonDefaultSubInterfaceCount_VertexInterfaceDataHasCorrectInstanceCount)
```

AST · строки 1038–1071

```
1040 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
1041 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
1042 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
1043 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
1045 Объявляет — EMetaSoundBuilderResult Result;
1046 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(ConfigTestNodeClassName, Result);
1047 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1050 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
1052 Вызывает NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>().SubInterfaceCounts.Add(ConfigTestNode::ChannelsSubInterfaceName, 4)
1053 Вызывает Builder.GetBuilder().SetNodeConfiguration(NodeHandle.NodeID, MoveTemp(NewConfig))
1055 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstBuilder().GetConstDocumentChecked();
1056 Объявляет — const FTopLevelAssetPath AssetPath(GetTransientPackage()->GetFName(), FName("ConfigRoundTripTest"));
1057 Объявляет — TUniquePtr<FFrontendGraph> Graph = FGraphBuilder::CreateGraph(Document, AssetPath);
1058 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1060 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1061 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1063 Объявляет — const FVertexInterface& VertexInterface = GraphNode->GetVertexInterface();
1068 Объявляет — FInputVertexInterfaceData InputData(VertexInterface.GetInputInterface());
1069 Объявляет — uint32 NumInstances = InputData.GetNumSubInterfaceInstances(ConfigTestNode::ChannelsSubInterfaceName);
1070 Вызывает ASSERT_THAT(AreEqual(NumInstances, 4u))
```

<a id="sym-682258"></a>

## CreateTestSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1090 · function

```
UMetaSoundSourceBuilder & CreateTestSourceBuilder(FMetaSoundBuilderNodeOutputHandle & OutOnPlay,FMetaSoundBuilderNodeInputHandle & OutOnFinished,TArray<FMetaSoundBuilderNodeInputHandle> & OutAudioOuts)
```

Границы Ctags · строки 1090–1110

```
1095 Объявляет — EMetaSoundBuilderResult Result;
1096 Объявляет — UMetaSoundSourceBuilder* Builder = UMetaSoundBuilderSubsystem::GetChecked().CreateSourceBuilder( "GraphBuilderParityTest", OutOnPlay, OutOnFinished, OutAudioOuts, Result, EMetaSoundOutputAudioFormat::Mono, true);
1107 Вызывает ensureAlwaysMsgf(Builder != nullptr, TEXT("CreateSourceBuilder returned null"))
1108 Вызывает ensureAlwaysMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("CreateSourceBuilder failed"))
1109 Возвращает *Builder
```

<a id="sym-682259"></a>

## BuildGraphFromBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1113 · function

```
TUniquePtr<FFrontendGraph> BuildGraphFromBuilder(UMetaSoundSourceBuilder & Builder)
```

AST · строки 1113–1118

```
1115 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstBuilder().GetConstDocumentChecked();
1116 Объявляет — const FTopLevelAssetPath AssetPath(GetTransientPackage()->GetFName(), FName("GraphBuilderParityTest"));
1117 Возвращает FGraphBuilder::CreateGraph(Document, AssetPath)
```

<a id="sym-682260"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1130 · function

```
TEST_METHOD(REQGB1_AllVertices_HaveCorrectAccessType)
```

AST · строки 1130–1159

```
1132 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
1133 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
1134 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
1135 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
1137 Объявляет — EMetaSoundBuilderResult Result;
1138 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
1139 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1141 Объявляет — TUniquePtr<FFrontendGraph> Graph = BuildGraphFromBuilder(Builder);
1142 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1144 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1145 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1149 Перебор — for (const FInputDataVertex& Vertex : GraphNode->GetVertexInterface().GetInputInterface())
1151   Вызывает ASSERT_THAT(IsTrue(Vertex.AccessType == EVertexAccessType::Reference))
1155 Перебор — for (const FOutputDataVertex& Vertex : GraphNode->GetVertexInterface().GetOutputInterface())
1157   Вызывает ASSERT_THAT(IsTrue(Vertex.AccessType == EVertexAccessType::Reference))
```

<a id="sym-682261"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1169 · function

```
TEST_METHOD(REQGB2_FixedInputVertex_LiteralDefaultIsApplied)
```

AST · строки 1169–1199

```
1171 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
1172 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
1173 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
1174 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
1176 Объявляет — EMetaSoundBuilderResult Result;
1177 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
1178 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1181 Вызывает Builder.SetNodeInputDefault(NodeHandle, SerializeTestNode::GainInputName, 0.75f, Result)
1182 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1184 Объявляет — TUniquePtr<FFrontendGraph> Graph = BuildGraphFromBuilder(Builder);
1185 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1187 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1188 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1191 Объявляет — const FInputDataVertex* GainVertex = GraphNode->GetVertexInterface().GetInputInterface().Find(SerializeTestNode::GainInputName);
1192 Вызывает ASSERT_THAT(IsNotNull(GainVertex))
1195 Объявляет — const FLiteral& Literal = GainVertex->GetDefaultLiteral();
1196 Объявляет — const float* FloatValue = Literal.Value.TryGet<float>();
1197 Вызывает ASSERT_THAT(IsNotNull(FloatValue))
1198 Вызывает ASSERT_THAT(IsNear(*FloatValue, 0.75f, KINDA_SMALL_NUMBER))
```

<a id="sym-682262"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1210 · function

```
TEST_METHOD(REQGB3_ClassInterfacePath_OutputMetadataIsPreserved)
```

AST · строки 1210–1245

```
1222 Объявляет — FClassInterface ClassInterface = SerializeTestNode::CreateTestClassInterface();
1223 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface({ { SerializeTestNode::ChannelsSubInterfaceName, 2 } }, {});
1228 Объявляет — bool bFoundNonEmptyMetadata = false;
1229 Перебор — for (const FOutputDataVertex& Vertex : VertexInterface.GetOutputInterface())
1231   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1232     Если (!Vertex.Metadata.Description.IsEmpty())
1234       Записывает в bFoundNonEmptyMetadata значение true
1235       Выходит из ближайшего цикла или switch — break;
1240 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1243   Вызывает ASSERT_THAT(IsTrue(bFoundNonEmptyMetadata))
```

<a id="sym-682263"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1247 · function

```
TEST_METHOD(REQGB3_GraphBuilder_SubInterfaceNode_OutputMetadataFromPrototype)
```

AST · строки 1247–1283

```
1253 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
1254 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
1255 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
1256 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
1258 Объявляет — EMetaSoundBuilderResult Result;
1259 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
1260 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1262 Объявляет — TUniquePtr<FFrontendGraph> Graph = BuildGraphFromBuilder(Builder);
1263 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1265 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1266 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1268 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1272   Объявляет — bool bFoundNonEmptyMetadata = false;
1273   Перебор — for (const FOutputDataVertex& Vertex : GraphNode->GetVertexInterface().GetOutputInterface())
1275     Если (!Vertex.Metadata.Description.IsEmpty())
1277       Записывает в bFoundNonEmptyMetadata значение true
1278       Выходит из ближайшего цикла или switch — break;
1281   Вызывает ASSERT_THAT(IsTrue(bFoundNonEmptyMetadata))
```

<a id="sym-682264"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1300 · function

```
TEST_METHOD(REQGB4_SubInterfaceNode_EnvironmentMatchesFrontendDocument)
```

AST · строки 1300–1341

```
1302 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
1303 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
1304 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
1305 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
1307 Объявляет — EMetaSoundBuilderResult Result;
1308 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
1309 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1312 Объявляет — const FMetasoundFrontendNode* FrontendNode = Builder.GetConstBuilder().FindNode(NodeHandle.NodeID);
1313 Вызывает ASSERT_THAT(IsNotNull(FrontendNode))
1315 Объявляет — TArray<FName> FrontendEnvNames;
1316 Перебор — for (const FMetasoundFrontendVertex& EnvVertex : FrontendNode->Interface.Environment)
1318   Вызывает FrontendEnvNames.Add(EnvVertex.Name)
1322 Объявляет — TUniquePtr<FFrontendGraph> Graph = BuildGraphFromBuilder(Builder);
1323 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1325 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1326 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1328 Объявляет — const FEnvironmentVertexInterface& EnvInterface = GraphNode->GetVertexInterface().GetEnvironmentInterface();
1332 Вызывает ASSERT_THAT(AreEqual(EnvInterface.Num(), FrontendEnvNames.Num()))
1336 Перебор — for (const FName& EnvName : FrontendEnvNames)
1338   Объявляет — const FEnvironmentVertex* Vertex = EnvInterface.Find(EnvName);
1339   Вызывает ASSERT_THAT(IsNotNull(Vertex))
```

<a id="sym-682265"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigTests.cpp, строка 1352 · function

```
TEST_METHOD(REQGB5_WellFormedDocument_BuildsSuccessfully)
```

AST · строки 1352–1381

```
1354 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlay;
1355 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinished;
1356 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOuts;
1357 Объявляет — UMetaSoundSourceBuilder& Builder = CreateTestSourceBuilder(OnPlay, OnFinished, AudioOuts);
1359 Объявляет — EMetaSoundBuilderResult Result;
1360 Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNodeByClassName(SerializeTestNodeClassName, Result);
1361 Вызывает ASSERT_THAT(IsTrue(Result == EMetaSoundBuilderResult::Succeeded))
1364 Объявляет — const FMetasoundFrontendNode* FrontendNode = Builder.GetConstBuilder().FindNode(NodeHandle.NodeID);
1365 Вызывает ASSERT_THAT(IsNotNull(FrontendNode))
1369 Вызывает ASSERT_THAT(AreEqual(FrontendNode->Interface.Inputs.Num(), 3))
1370 Вызывает ASSERT_THAT(AreEqual(FrontendNode->Interface.Outputs.Num(), 2))
1373 Объявляет — TUniquePtr<FFrontendGraph> Graph = BuildGraphFromBuilder(Builder);
1374 Вызывает ASSERT_THAT(IsNotNull(Graph.Get()))
1377 Объявляет — const INode* GraphNode = Graph->FindNode(NodeHandle.NodeID);
1378 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
1379 Вызывает ASSERT_THAT(AreEqual(GraphNode->GetVertexInterface().GetInputInterface().Num(), 3))
1380 Вызывает ASSERT_THAT(AreEqual(GraphNode->GetVertexInterface().GetOutputInterface().Num(), 2))
```

<a id="sym-682266"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::CreateTestClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 62 · function

```
FClassInterface Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::CreateTestClassInterface()
```

AST · строки 62–73

```
64 Возвращает CreateClassInterface( FSubInterfaceDescription{ ChannelsSubInterfaceName, ChannelsMin, ChannelsMax, ChannelsDefault }, FSubInterface( FLazyName(ChannelsSubInterfaceName), TInputVariantVertex<float, int32>(DataInputName, TypeVariantName, FDataVertexMetadata{ INVTEXT("Data input") }) ), FSubInterface( FLazyName(ChannelsSubInterfaceName), TOutputVariantVertex<float, int32>(DataOutputName, TypeVariantName, FDataVertexMetadata{ INVTEXT("Data output") }) ) )
```

<a id="sym-682267"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 78 · function

```
const FNodeClassMetadata & Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::GetNodeInfo()
```

Границы Ctags · строки 78–99

```
80 Объявляет — auto Create = []() -> FNodeClassMetadata { return FNodeClassMetadata { FNodeClassName{ "Test", "UIConfigNode", "" }, 1, // Major Version 0, // Minor Version INVTEXT("UI Config Test Node"), INVTEXT("Test node for UI configuration round-trip"), {}, // Author {}, // Prompt if missing CreateTestClassInterface(), {}, // Category {}, // Keywords FNodeDisplayStyle() }; };
97 Объявляет — static const FNodeClassMetadata Info = Create();
98 Возвращает Info
```

<a id="sym-682268"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::GetNodeInfo::__anona81c708b0102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 81 · function

```
FNodeClassMetadata Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::GetNodeInfo::__anona81c708b0102()
```

Лямбда AST · строки 81–96

```
80 Захват лямбды — []
82 Возвращает FNodeClassMetadata { FNodeClassName{ "Test", "UIConfigNode", "" }, 1, // Major Version 0, // Minor Version INVTEXT("UI Config Test Node"), INVTEXT("Test node for UI configuration round-trip"), {}, // Author {}, // Prompt if missing CreateTestClassInterface(), {}, // Category {}, // Keywords FNodeDisplayStyle() }
```

<a id="sym-682269"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 101 · function

```
TUniquePtr<IOperator> Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 101–104

```
103 Возвращает MakeUnique<FOperator>()
```

<a id="sym-682270"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 106 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-682271"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 107 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::FOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-682272"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::RegisterTestNode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 113 · function

```
bool Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::RegisterTestNode()
```

AST · строки 113–117

```
115 Возвращает Frontend::RegisterNode<FNode, FMetaSoundDynamicInterfaceNodeConfiguration>( FOperator::GetNodeInfo(), Frontend::FModuleInfo{TEXT("Metasound"), TEXT("MetasoundEngineTest")})
```

<a id="sym-682273"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::UnregisterTestNode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 119 · function

```
bool Metasound::Test::DynamicInterfaceNodeConfigUITests::UITestNode::UnregisterTestNode()
```

AST · строки 119–123

```
121 Возвращает Frontend::UnregisterNode( FOperator::GetNodeInfo(), Frontend::FModuleInfo{TEXT("Metasound"), TEXT("MetasoundEngineTest")})
```

<a id="sym-682274"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::FTestContext::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 151 · function

```
bool Metasound::Test::DynamicInterfaceNodeConfigUITests::FTestContext::IsValid() const
```

AST · строки 151–151

```
151 Возвращает Patch != nullptr && Builder != nullptr && Editor != nullptr
```

<a id="sym-682275"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::FTestContext::HasBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 152 · function

```
bool Metasound::Test::DynamicInterfaceNodeConfigUITests::FTestContext::HasBuilder() const
```

AST · строки 152–152

```
152 Возвращает Builder != nullptr && NodeID.IsValid()
```

<a id="sym-682276"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::FTestContext::Cleanup

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 154 · function

```
void Metasound::Test::DynamicInterfaceNodeConfigUITests::FTestContext::Cleanup()
```

AST · строки 154–177

```
156 Если (Editor)
158   Вызывает Editor->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
159   Записывает в Editor значение nullptr
163 Если (Patch)
165   Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(Patch);
166   Если (Frontend::IDocumentBuilderRegistry* Registry = Frontend::IDocumentBuilderRegistry::Get())
168     Объявляет — const FMetasoundFrontendDocument& Doc = DocInterface->GetConstDocument();
169     Объявляет — const FMetasoundFrontendClassName& ClassName = Doc.RootGraph.Metadata.GetClassName();
170     Вызывает Registry->FinishBuilding(ClassName)
174 Записывает в Patch значение nullptr
175 Записывает в Builder значение nullptr
176 Записывает в AssetPackage значение nullptr
```

<a id="sym-682277"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::CreateBuilderContext

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 182 · function

```
FTestContext Metasound::Test::DynamicInterfaceNodeConfigUITests::CreateBuilderContext()
```

AST · строки 182–204

```
184 Объявляет — FTestContext Context;
186 Объявляет — EMetaSoundBuilderResult Result;
187 Записывает в Context.Builder значение UMetaSoundBuilderSubsystem::GetChecked().CreatePatchBuilder( "BaseNodeConfigUITest", Result)
191 Если (!Context.Builder || Result != EMetaSoundBuilderResult::Succeeded)
193   Возвращает Context
196 Записывает в Context.NodeHandle значение Context.Builder->AddNodeByClassName(UITestNodeClassName, Result)
197 Если (Result != EMetaSoundBuilderResult::Succeeded)
199   Возвращает Context
201 Записывает в Context.NodeID значение Context.NodeHandle.NodeID
203 Возвращает Context
```

<a id="sym-682278"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::CreateTestContext

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 212 · function

```
FTestContext Metasound::Test::DynamicInterfaceNodeConfigUITests::CreateTestContext()
```

AST · строки 212–308

```
214 Объявляет — FTestContext Context;
216 Объявляет — EMetaSoundBuilderResult Result;
217 Записывает в Context.Builder значение UMetaSoundBuilderSubsystem::GetChecked().CreatePatchBuilder( "BaseNodeConfigUITest", Result)
221 Если (!Context.Builder || Result != EMetaSoundBuilderResult::Succeeded)
223   Возвращает Context
227 Записывает в Context.NodeHandle значение Context.Builder->AddNodeByClassName(UITestNodeClassName, Result)
228 Если (Result != EMetaSoundBuilderResult::Succeeded)
230   Возвращает Context
232 Записывает в Context.NodeID значение Context.NodeHandle.NodeID
238 Объявляет — using namespace UITestNode;
239 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Config = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
241 Объявляет — FMetaSoundDynamicInterfaceNodeConfiguration& BaseConfig = Config.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>();
242 Вызывает BaseConfig.SubInterfaceCounts.Add(ChannelsSubInterfaceName, ChannelsDefault)
243 Вызывает BaseConfig.VariantSelections.Add(TypeVariantName, GetMetasoundDataTypeName<float>())
244 Вызывает Context.Builder->GetBuilder().SetNodeConfiguration(Context.NodeID, MoveTemp(Config))
251 Вызывает Context.Builder->SetNodeLocation(Context.NodeHandle, FVector2D(300.0, 200.0), Result)
252 Если (Result != EMetaSoundBuilderResult::Succeeded)
254   Возвращает Context
259 Объявляет — const FString PackagePath = FString::Printf(TEXT("/Temp/BaseNodeConfigUITest_%s"), *FGuid::NewGuid().ToString());
260 Записывает в Context.AssetPackage значение CreatePackage(*PackagePath)
261 Если (!Context.AssetPackage)
263   Возвращает Context
268 Объявляет — const FName AssetName = TEXT("BaseNodeConfigUITestPatch");
269 Записывает в Context.Patch значение NewObject<UMetaSoundPatch>(Context.AssetPackage, AssetName, RF_Public)
270 Если (!Context.Patch)
272   Возвращает Context
276 Объявляет — FMetaSoundBuilderOptions Options;
277 Записывает в Options.Name значение AssetName
278 Записывает в Options.ExistingMetaSound значение Context.Patch
279 Записывает в Options.bForceUniqueClassName значение true
280 Записывает в Options.bAddToRegistry значение true
281 Вызывает Context.Builder->Build(Options)
284 Если (!GEditor)
286   Возвращает Context
288 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
289 Если (AssetEditorSubsystem)
291   Вызывает AssetEditorSubsystem->OpenEditorForAsset(Context.Patch)
293   Объявляет — TArray<IAssetEditorInstance*> Editors = AssetEditorSubsystem->FindEditorsForAsset(Context.Patch);
294   Перебор — for (IAssetEditorInstance* EditorInstance : Editors)
299     Если (EditorInstance->GetEditorName() == FName("MetaSoundEditor"))
301       Записывает в Context.Editor значение static_cast<IMetasoundEditor*>(EditorInstance)
302       Выходит из ближайшего цикла или switch — break;
307 Возвращает Context
```

<a id="sym-682279"></a>

## Metasound::Test::DynamicInterfaceNodeConfigUITests::FindEditorGraphNode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 313 · function

```
UMetasoundEditorGraphNode * Metasound::Test::DynamicInterfaceNodeConfigUITests::FindEditorGraphNode(const FTestContext & Context)
```

AST · строки 313–338

```
315 Если (!Context.Patch)
317   Возвращает nullptr
320 Объявляет — FMetasoundAssetBase* AssetBase = static_cast<FMetasoundAssetBase*>(Context.Patch);
321 Объявляет — UEdGraph* Graph = AssetBase->GetGraph();
322 Если (!Graph)
324   Возвращает nullptr
327 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
329   Если (UMetasoundEditorGraphNode* MSNode = Cast<UMetasoundEditorGraphNode>(Node))
331     Если (MSNode->GetNodeID() == Context.NodeID)
333       Возвращает MSNode
337 Возвращает nullptr
```

<a id="sym-682280"></a>

## BEFORE_EACH

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 364 · function

```
BEFORE_EACH()
```

AST · строки 364–376

```
369 Вызывает UITestNode::RegisterTestNode()
371 Если (!IAutomationDriverModule::Get().IsEnabled())
373   Вызывает IAutomationDriverModule::Get().Enable()
375 Записывает в Driver значение IAutomationDriverModule::Get().CreateDriver().ToSharedPtr()
```

<a id="sym-682281"></a>

## AFTER_EACH

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 378 · function

```
AFTER_EACH()
```

AST · строки 378–388

```
380 Вызывает Driver.Reset()
381 Если (IAutomationDriverModule::Get().IsEnabled())
383   Вызывает IAutomationDriverModule::Get().Disable()
385 Вызывает Context.Cleanup()
387 Вызывает UITestNode::UnregisterTestNode()
```

<a id="sym-682282"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 394 · function

```
TEST_METHOD(TestNode_EditorOpens_Successfully)
```

AST · строки 394–410

```
396 Вызывает TestCommandBuilder .Do(TEXT("Create test context and open editor"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid (asset, builder, editor)"))); }) .Until(TEXT("Wait for editor to be ready"), [this]() { return Context.Editor != nullptr && Context.Editor->GetMetasoundObject() != nullptr; }) .Then(TEXT("Verify editor shows the correct asset"), [this]() { ASSERT_THAT(AreEqual(Context.Editor->GetMetasoundObject(), static_cast<UObject*>(Context.Patch))); })
```

<a id="sym-682283"></a>

## TEST_METHOD::__anona81c708b0202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 398 · function

```
TEST_METHOD::__anona81c708b0202()
```

Лямбда AST · строки 398–401

```
397 Захват лямбды — [this]
399 Записывает в Context значение CreateTestContext()
400 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid (asset, builder, editor)")))
```

<a id="sym-682284"></a>

## TEST_METHOD::__anona81c708b0302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 403 · function

```
TEST_METHOD::__anona81c708b0302()
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [this]
404 Возвращает Context.Editor != nullptr && Context.Editor->GetMetasoundObject() != nullptr
```

<a id="sym-682285"></a>

## TEST_METHOD::__anona81c708b0402

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 407 · function

```
TEST_METHOD::__anona81c708b0402()
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [this]
408 Вызывает ASSERT_THAT(AreEqual(Context.Editor->GetMetasoundObject(), static_cast<UObject*>(Context.Patch)))
```

<a id="sym-682286"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 416 · function

```
TEST_METHOD(TestNode_Selected_SubInterfaceSpinboxAppears)
```

AST · строки 416–444

```
418 Вызывает TestCommandBuilder .Do(TEXT("Create test context"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid"))); }) .Until(TEXT("Wait for editor ready"), [this]() { return Context.Editor != nullptr; }) .Then(TEXT("Select the test node"), [this]() { UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context); ASSERT_THAT(IsNotNull(GraphNode)); Context.Editor->SetSelection({ GraphNode }); }) .Until(TEXT("Wait for sub-interface spinbox to appear"), [this]() { return Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists(); }, FTimespan::FromSeconds(10)) .Then(TEXT("Verify spinbox is visible"), [this]() { ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(ChannelsSpinBoxTag))->IsVisible(), TEXT("SubInterface.Channels spinbox is visible"))); })
```

<a id="sym-682287"></a>

## TEST_METHOD::__anona81c708b0502

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 420 · function

```
TEST_METHOD::__anona81c708b0502()
```

Лямбда AST · строки 420–423

```
419 Захват лямбды — [this]
421 Записывает в Context значение CreateTestContext()
422 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid")))
```

<a id="sym-682288"></a>

## TEST_METHOD::__anona81c708b0602

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 425 · function

```
TEST_METHOD::__anona81c708b0602()
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [this]
426 Возвращает Context.Editor != nullptr
```

<a id="sym-682289"></a>

## TEST_METHOD::__anona81c708b0702

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 429 · function

```
TEST_METHOD::__anona81c708b0702()
```

Лямбда AST · строки 429–433

```
428 Захват лямбды — [this]
430 Объявляет — UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context);
431 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
432 Вызывает Context.Editor->SetSelection({ GraphNode })
```

<a id="sym-682290"></a>

## TEST_METHOD::__anona81c708b0802

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 435 · function

```
TEST_METHOD::__anona81c708b0802()
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [this]
436 Возвращает Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists()
```

<a id="sym-682291"></a>

## TEST_METHOD::__anona81c708b0902

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 439 · function

```
TEST_METHOD::__anona81c708b0902()
```

Лямбда AST · строки 439–443

```
438 Захват лямбды — [this]
440 Вызывает ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(ChannelsSpinBoxTag))->IsVisible(), TEXT("SubInterface.Channels spinbox is visible")))
```

<a id="sym-682292"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 450 · function

```
TEST_METHOD(TestNode_Selected_VariantComboBoxAppears)
```

AST · строки 450–478

```
452 Вызывает TestCommandBuilder .Do(TEXT("Create test context"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid"))); }) .Until(TEXT("Wait for editor ready"), [this]() { return Context.Editor != nullptr; }) .Then(TEXT("Select the test node"), [this]() { UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context); ASSERT_THAT(IsNotNull(GraphNode)); Context.Editor->SetSelection({ GraphNode }); }) .Until(TEXT("Wait for variant combo box to appear"), [this]() { return Driver->FindElement(By::Path(TypeComboBoxTag))->Exists(); }, FTimespan::FromSeconds(10)) .Then(TEXT("Verify combo box is visible"), [this]() { ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(TypeComboBoxTag))->IsVisible(), TEXT("Variant.Type combo box is visible"))); })
```

<a id="sym-682293"></a>

## TEST_METHOD::__anona81c708b0a02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 454 · function

```
TEST_METHOD::__anona81c708b0a02()
```

Лямбда AST · строки 454–457

```
453 Захват лямбды — [this]
455 Записывает в Context значение CreateTestContext()
456 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid")))
```

<a id="sym-682294"></a>

## TEST_METHOD::__anona81c708b0b02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 459 · function

```
TEST_METHOD::__anona81c708b0b02()
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [this]
460 Возвращает Context.Editor != nullptr
```

<a id="sym-682295"></a>

## TEST_METHOD::__anona81c708b0c02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 463 · function

```
TEST_METHOD::__anona81c708b0c02()
```

Лямбда AST · строки 463–467

```
462 Захват лямбды — [this]
464 Объявляет — UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context);
465 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
466 Вызывает Context.Editor->SetSelection({ GraphNode })
```

<a id="sym-682296"></a>

## TEST_METHOD::__anona81c708b0d02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 469 · function

```
TEST_METHOD::__anona81c708b0d02()
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — [this]
470 Возвращает Driver->FindElement(By::Path(TypeComboBoxTag))->Exists()
```

<a id="sym-682297"></a>

## TEST_METHOD::__anona81c708b0e02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 473 · function

```
TEST_METHOD::__anona81c708b0e02()
```

Лямбда AST · строки 473–477

```
472 Захват лямбды — [this]
474 Вызывает ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(TypeComboBoxTag))->IsVisible(), TEXT("Variant.Type combo box is visible")))
```

<a id="sym-682298"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 484 · function

```
TEST_METHOD(DetailsPanel_ShowsBothSubInterfaceAndVariantRows)
```

AST · строки 484–516

```
486 Вызывает TestCommandBuilder .Do(TEXT("Create test context"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid"))); }) .Until(TEXT("Wait for editor ready"), [this]() { return Context.Editor != nullptr; }) .Then(TEXT("Select the test node"), [this]() { UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context); ASSERT_THAT(IsNotNull(GraphNode)); Context.Editor->SetSelection({ GraphNode }); }) .Until(TEXT("Wait for both widgets to appear"), [this]() { return Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists() && Driver->FindElement(By::Path(TypeComboBoxTag))->Exists(); }, FTimespan::FromSeconds(10)) .Then(TEXT("Verify both are visible"), [this]() { ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(ChannelsSpinBoxTag))->IsVisible(), TEXT("SubInterface spinbox is visible"))); ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(TypeComboBoxTag))->IsVisible(), TEXT("Variant combo box is visible"))); })
```

<a id="sym-682299"></a>

## TEST_METHOD::__anona81c708b0f02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 488 · function

```
TEST_METHOD::__anona81c708b0f02()
```

Лямбда AST · строки 488–491

```
487 Захват лямбды — [this]
489 Записывает в Context значение CreateTestContext()
490 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid")))
```

<a id="sym-682300"></a>

## TEST_METHOD::__anona81c708b1002

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 493 · function

```
TEST_METHOD::__anona81c708b1002()
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [this]
494 Возвращает Context.Editor != nullptr
```

<a id="sym-682301"></a>

## TEST_METHOD::__anona81c708b1102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 497 · function

```
TEST_METHOD::__anona81c708b1102()
```

Лямбда AST · строки 497–501

```
496 Захват лямбды — [this]
498 Объявляет — UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context);
499 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
500 Вызывает Context.Editor->SetSelection({ GraphNode })
```

<a id="sym-682302"></a>

## TEST_METHOD::__anona81c708b1202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 503 · function

```
TEST_METHOD::__anona81c708b1202()
```

Лямбда AST · строки 503–506

```
502 Захват лямбды — [this]
504 Возвращает Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists() && Driver->FindElement(By::Path(TypeComboBoxTag))->Exists()
```

<a id="sym-682303"></a>

## TEST_METHOD::__anona81c708b1302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 508 · function

```
TEST_METHOD::__anona81c708b1302()
```

Лямбда AST · строки 508–515

```
507 Захват лямбды — [this]
509 Вызывает ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(ChannelsSpinBoxTag))->IsVisible(), TEXT("SubInterface spinbox is visible")))
512 Вызывает ASSERT_THAT(IsTrue( Driver->FindElement(By::Path(TypeComboBoxTag))->IsVisible(), TEXT("Variant combo box is visible")))
```

<a id="sym-682304"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 522 · function

```
TEST_METHOD(SubInterfaceSpinbox_ShowsDefaultValue)
```

AST · строки 522–551

```
524 Вызывает TestCommandBuilder .Do(TEXT("Create test context"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid"))); }) .Until(TEXT("Wait for editor ready"), [this]() { return Context.Editor != nullptr; }) .Then(TEXT("Select the test node"), [this]() { UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context); ASSERT_THAT(IsNotNull(GraphNode)); Context.Editor->SetSelection({ GraphNode }); }) .Until(TEXT("Wait for spinbox to appear"), [this]() { return Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists(); }, FTimespan::FromSeconds(10)) .Then(TEXT("Verify spinbox shows default value of 2"), [this]() { FText SpinBoxText = Driver->FindElement(By::Path(ChannelsSpinBoxTag))->GetText(); ASSERT_THAT(IsTrue( SpinBoxText.ToString().Contains(TEXT("2")), *FString::Printf(TEXT("Spinbox should show default value 2, got: '%s'"), *SpinBoxText.ToString()))); })
```

<a id="sym-682305"></a>

## TEST_METHOD::__anona81c708b1402

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 526 · function

```
TEST_METHOD::__anona81c708b1402()
```

Лямбда AST · строки 526–529

```
525 Захват лямбды — [this]
527 Записывает в Context значение CreateTestContext()
528 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid")))
```

<a id="sym-682306"></a>

## TEST_METHOD::__anona81c708b1502

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 531 · function

```
TEST_METHOD::__anona81c708b1502()
```

Лямбда AST · строки 531–533

```
530 Захват лямбды — [this]
532 Возвращает Context.Editor != nullptr
```

<a id="sym-682307"></a>

## TEST_METHOD::__anona81c708b1602

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 535 · function

```
TEST_METHOD::__anona81c708b1602()
```

Лямбда AST · строки 535–539

```
534 Захват лямбды — [this]
536 Объявляет — UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context);
537 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
538 Вызывает Context.Editor->SetSelection({ GraphNode })
```

<a id="sym-682308"></a>

## TEST_METHOD::__anona81c708b1702

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 541 · function

```
TEST_METHOD::__anona81c708b1702()
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [this]
542 Возвращает Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists()
```

<a id="sym-682309"></a>

## TEST_METHOD::__anona81c708b1802

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 545 · function

```
TEST_METHOD::__anona81c708b1802()
```

Лямбда AST · строки 545–550

```
544 Захват лямбды — [this]
546 Объявляет — FText SpinBoxText = Driver->FindElement(By::Path(ChannelsSpinBoxTag))->GetText();
547 Вызывает ASSERT_THAT(IsTrue( SpinBoxText.ToString().Contains(TEXT("2")), *FString::Printf(TEXT("Spinbox should show default value 2, got: '%s'"), *SpinBoxText.ToString())))
```

<a id="sym-682310"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 556 · function

```
TEST_METHOD(ConfigurationData_HasCorrectDefaults)
```

AST · строки 556–578

```
558 Вызывает TestCommandBuilder .Do(TEXT("Create builder context"), [this]() { Context = CreateBuilderContext(); ASSERT_THAT(IsTrue(Context.HasBuilder(), TEXT("Builder context is valid"))); }) .Then(TEXT("Verify configuration data"), [this]() { const FMetasoundFrontendNode* Node = Context.Builder->GetConstBuilder().FindNode(Context.NodeID); ASSERT_THAT(IsNotNull(Node)); ASSERT_THAT(IsTrue(Node->Configuration.IsValid(), TEXT("Node has configuration data"))); const FMetaSoundDynamicInterfaceNodeConfiguration* Config = Node->Configuration.GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>(); ASSERT_THAT(IsNotNull(Config)); // Default: 2 instances x 1 input vertex = 2 inputs, 2 outputs ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 2)); ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 2)); })
```

<a id="sym-682311"></a>

## TEST_METHOD::__anona81c708b1902

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 560 · function

```
TEST_METHOD::__anona81c708b1902()
```

Лямбда AST · строки 560–563

```
559 Захват лямбды — [this]
561 Записывает в Context значение CreateBuilderContext()
562 Вызывает ASSERT_THAT(IsTrue(Context.HasBuilder(), TEXT("Builder context is valid")))
```

<a id="sym-682312"></a>

## TEST_METHOD::__anona81c708b1a02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 565 · function

```
TEST_METHOD::__anona81c708b1a02()
```

Лямбда AST · строки 565–577

```
564 Захват лямбды — [this]
566 Объявляет — const FMetasoundFrontendNode* Node = Context.Builder->GetConstBuilder().FindNode(Context.NodeID);
567 Вызывает ASSERT_THAT(IsNotNull(Node))
568 Вызывает ASSERT_THAT(IsTrue(Node->Configuration.IsValid(), TEXT("Node has configuration data")))
570 Объявляет — const FMetaSoundDynamicInterfaceNodeConfiguration* Config = Node->Configuration.GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>();
572 Вызывает ASSERT_THAT(IsNotNull(Config))
575 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 2))
576 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 2))
```

<a id="sym-682313"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 584 · function

```
TEST_METHOD(SetSubInterfaceCount_UpdatesNodeInterface)
```

AST · строки 584–611

```
586 Вызывает TestCommandBuilder .Do(TEXT("Create builder context"), [this]() { Context = CreateBuilderContext(); ASSERT_THAT(IsTrue(Context.HasBuilder(), TEXT("Builder context is valid"))); }) .Then(TEXT("Change sub-interface count to 4"), [this]() { using namespace UITestNode; TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>(); NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>().SubInterfaceCounts.Add(ChannelsSubInterfaceName, 4); bool bConfigSet = Context.Builder->GetBuilder().SetNodeConfiguration(Context.NodeID, MoveTemp(NewConfig)); ASSERT_THAT(IsTrue(bConfigSet, TEXT("SetNodeConfiguration succeeded"))); }) .Then(TEXT("Verify node interface updated to 4 instances"), [this]() { const FMetasoundFrontendNode* Node = Context.Builder->GetConstBuilder().FindNode(Context.NodeID); ASSERT_THAT(IsNotNull(Node)); // 4 instances x 1 input vertex = 4 inputs, 4 outputs ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 4)); ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 4)); })
```

<a id="sym-682314"></a>

## TEST_METHOD::__anona81c708b1b02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 588 · function

```
TEST_METHOD::__anona81c708b1b02()
```

Лямбда AST · строки 588–591

```
587 Захват лямбды — [this]
589 Записывает в Context значение CreateBuilderContext()
590 Вызывает ASSERT_THAT(IsTrue(Context.HasBuilder(), TEXT("Builder context is valid")))
```

<a id="sym-682315"></a>

## TEST_METHOD::__anona81c708b1c02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 593 · function

```
TEST_METHOD::__anona81c708b1c02()
```

Лямбда AST · строки 593–601

```
592 Захват лямбды — [this]
594 Объявляет — using namespace UITestNode;
595 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
597 Вызывает NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>().SubInterfaceCounts.Add(ChannelsSubInterfaceName, 4)
599 Объявляет — bool bConfigSet = Context.Builder->GetBuilder().SetNodeConfiguration(Context.NodeID, MoveTemp(NewConfig));
600 Вызывает ASSERT_THAT(IsTrue(bConfigSet, TEXT("SetNodeConfiguration succeeded")))
```

<a id="sym-682316"></a>

## TEST_METHOD::__anona81c708b1d02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 603 · function

```
TEST_METHOD::__anona81c708b1d02()
```

Лямбда AST · строки 603–610

```
602 Захват лямбды — [this]
604 Объявляет — const FMetasoundFrontendNode* Node = Context.Builder->GetConstBuilder().FindNode(Context.NodeID);
605 Вызывает ASSERT_THAT(IsNotNull(Node))
608 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 4))
609 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 4))
```

<a id="sym-682317"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 617 · function

```
TEST_METHOD(ClassInterface_HasExpectedDescriptions)
```

AST · строки 617–645

```
619 Вызывает TestCommandBuilder .Do(TEXT("Look up test node's FClassInterface from registry"), [this]() { const Metasound::Frontend::FNodeClassRegistryKey RegistryKey( EMetasoundFrontendClassType::External, UITestNodeClassName, FMetasoundFrontendVersionNumber{ 1, 0 }); Metasound::FClassInterface FoundClassInterface; bool bFound = Metasound::Frontend::INodeClassRegistry::Get()->FindClassInterface(RegistryKey, FoundClassInterface); ASSERT_THAT(IsTrue(bFound, TEXT("FClassInterface found in registry"))); // Verify sub-interface descriptions TConstArrayView<Metasound::FSubInterfaceDescription> SubDescs = FoundClassInterface.GetSubInterfaceDescriptions(); ASSERT_THAT(AreEqual(SubDescs.Num(), 1)); ASSERT_THAT(AreEqual(SubDescs[0].SubInterfaceName, UITestNode::ChannelsSubInterfaceName)); ASSERT_THAT(AreEqual(SubDescs[0].Min, UITestNode::ChannelsMin)); ASSERT_THAT(AreEqual(SubDescs[0].Max, UITestNode::ChannelsMax)); ASSERT_THAT(AreEqual(SubDescs[0].NumDefault, UITestNode::ChannelsDefault)); // Verify variant descriptions TConstArrayView<Metasound::FVariantDescription> VariantDescs = FoundClassInterface.GetVariantDescriptions(); ASSERT_THAT(AreEqual(VariantDescs.Num(), 1)); ASSERT_THAT(AreEqual(VariantDescs[0].VariantName, UITestNode::TypeVariantName)); ASSERT_THAT(AreEqual(VariantDescs[0].DataTypes.Num(), 2)); })
```

<a id="sym-682318"></a>

## TEST_METHOD::__anona81c708b1e02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 621 · function

```
TEST_METHOD::__anona81c708b1e02()
```

Лямбда AST · строки 621–644

```
620 Захват лямбды — [this]
622 Объявляет — const Metasound::Frontend::FNodeClassRegistryKey RegistryKey( EMetasoundFrontendClassType::External, UITestNodeClassName, FMetasoundFrontendVersionNumber{ 1, 0 });
627 Объявляет — Metasound::FClassInterface FoundClassInterface;
628 Объявляет — bool bFound = Metasound::Frontend::INodeClassRegistry::Get()->FindClassInterface(RegistryKey, FoundClassInterface);
629 Вызывает ASSERT_THAT(IsTrue(bFound, TEXT("FClassInterface found in registry")))
632 Объявляет — TConstArrayView<Metasound::FSubInterfaceDescription> SubDescs = FoundClassInterface.GetSubInterfaceDescriptions();
633 Вызывает ASSERT_THAT(AreEqual(SubDescs.Num(), 1))
634 Вызывает ASSERT_THAT(AreEqual(SubDescs[0].SubInterfaceName, UITestNode::ChannelsSubInterfaceName))
635 Вызывает ASSERT_THAT(AreEqual(SubDescs[0].Min, UITestNode::ChannelsMin))
636 Вызывает ASSERT_THAT(AreEqual(SubDescs[0].Max, UITestNode::ChannelsMax))
637 Вызывает ASSERT_THAT(AreEqual(SubDescs[0].NumDefault, UITestNode::ChannelsDefault))
640 Объявляет — TConstArrayView<Metasound::FVariantDescription> VariantDescs = FoundClassInterface.GetVariantDescriptions();
641 Вызывает ASSERT_THAT(AreEqual(VariantDescs.Num(), 1))
642 Вызывает ASSERT_THAT(AreEqual(VariantDescs[0].VariantName, UITestNode::TypeVariantName))
643 Вызывает ASSERT_THAT(AreEqual(VariantDescs[0].DataTypes.Num(), 2))
```

<a id="sym-682319"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 651 · function

```
TEST_METHOD(EditorGraphNode_PinCount_MatchesConfiguration)
```

AST · строки 651–686

```
653 Вызывает TestCommandBuilder .Do(TEXT("Create test context"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid"))); }) .Until(TEXT("Wait for editor ready"), [this]() { return Context.Editor != nullptr; }) .Then(TEXT("Verify editor graph node has correct pin count"), [this]() { UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context); ASSERT_THAT(IsNotNull(GraphNode)); int32 InputPinCount = 0; int32 OutputPinCount = 0; for (const UEdGraphPin* Pin : GraphNode->Pins) { if (Pin->Direction == EGPD_Input) { InputPinCount++; } else if (Pin->Direction == EGPD_Output) { OutputPinCount++; } } // Default: 2 instances x 1 input = 2 input pins, 2 output pins ASSERT_THAT(AreEqual(InputPinCount, 2)); ASSERT_THAT(AreEqual(OutputPinCount, 2)); })
```

<a id="sym-682320"></a>

## TEST_METHOD::__anona81c708b1f02

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 655 · function

```
TEST_METHOD::__anona81c708b1f02()
```

Лямбда AST · строки 655–658

```
654 Захват лямбды — [this]
656 Записывает в Context значение CreateTestContext()
657 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid")))
```

<a id="sym-682321"></a>

## TEST_METHOD::__anona81c708b2002

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 660 · function

```
TEST_METHOD::__anona81c708b2002()
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [this]
661 Возвращает Context.Editor != nullptr
```

<a id="sym-682322"></a>

## TEST_METHOD::__anona81c708b2102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 664 · function

```
TEST_METHOD::__anona81c708b2102()
```

Лямбда AST · строки 664–685

```
663 Захват лямбды — [this]
665 Объявляет — UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context);
666 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
668 Объявляет — int32 InputPinCount = 0;
669 Объявляет — int32 OutputPinCount = 0;
670 Перебор — for (const UEdGraphPin* Pin : GraphNode->Pins)
672   Если (Pin->Direction == EGPD_Input)
674     Операция — InputPinCount++
676   Иначе
676     Если (Pin->Direction == EGPD_Output)
678       Операция — OutputPinCount++
683 Вызывает ASSERT_THAT(AreEqual(InputPinCount, 2))
684 Вызывает ASSERT_THAT(AreEqual(OutputPinCount, 2))
```

<a id="sym-682323"></a>

## TEST_METHOD

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 692 · function

```
TEST_METHOD(SpinboxInteraction_UpdatesSubInterfaceCount)
```

AST · строки 692–735

```
694 Вызывает TestCommandBuilder .Do(TEXT("Create test context"), [this]() { Context = CreateTestContext(); ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid"))); }) .Until(TEXT("Wait for editor ready"), [this]() { return Context.Editor != nullptr; }) .Then(TEXT("Select the test node"), [this]() { UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context); ASSERT_THAT(IsNotNull(GraphNode)); Context.Editor->SetSelection({ GraphNode }); }) .Until(TEXT("Wait for spinbox to be visible"), [this]() { return Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists(); }, FTimespan::FromSeconds(10)) .Then(TEXT("Change sub-interface count to 4 via configuration API"), [this]() { // Rather than simulating spinbox keyboard interaction (which hangs // in SSpinBox's modal text editing mode), verify the spinbox exists // then change the value programmatically through the configuration API. using namespace UITestNode; TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>(); FMetaSoundDynamicInterfaceNodeConfiguration& BaseConfig = NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>(); BaseConfig.SubInterfaceCounts.Add(ChannelsSubInterfaceName, 4); BaseConfig.VariantSelections.Add(TypeVariantName, Metasound::GetMetasoundDataTypeName<float>()); bool bConfigSet = Context.Builder->GetBuilder().SetNodeConfiguration(Context.NodeID, MoveTemp(NewConfig)); ASSERT_THAT(IsTrue(bConfigSet, TEXT("SetNodeConfiguration succeeded"))); }) .Then(TEXT("Verify node interface has 4 inputs after changing to 4 instances"), [this]() { const FMetasoundFrontendNode* Node = Context.Builder->GetConstBuilder().FindNode(Context.NodeID); ASSERT_THAT(IsNotNull(Node)); ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 4)); ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 4)); })
```

<a id="sym-682324"></a>

## TEST_METHOD::__anona81c708b2202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 696 · function

```
TEST_METHOD::__anona81c708b2202()
```

Лямбда AST · строки 696–699

```
695 Захват лямбды — [this]
697 Записывает в Context значение CreateTestContext()
698 Вызывает ASSERT_THAT(IsTrue(Context.IsValid(), TEXT("Test context is valid")))
```

<a id="sym-682325"></a>

## TEST_METHOD::__anona81c708b2302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 701 · function

```
TEST_METHOD::__anona81c708b2302()
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [this]
702 Возвращает Context.Editor != nullptr
```

<a id="sym-682326"></a>

## TEST_METHOD::__anona81c708b2402

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 705 · function

```
TEST_METHOD::__anona81c708b2402()
```

Лямбда AST · строки 705–709

```
704 Захват лямбды — [this]
706 Объявляет — UMetasoundEditorGraphNode* GraphNode = FindEditorGraphNode(Context);
707 Вызывает ASSERT_THAT(IsNotNull(GraphNode))
708 Вызывает Context.Editor->SetSelection({ GraphNode })
```

<a id="sym-682327"></a>

## TEST_METHOD::__anona81c708b2502

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 711 · function

```
TEST_METHOD::__anona81c708b2502()
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [this]
712 Возвращает Driver->FindElement(By::Path(ChannelsSpinBoxTag))->Exists()
```

<a id="sym-682328"></a>

## TEST_METHOD::__anona81c708b2602

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 715 · function

```
TEST_METHOD::__anona81c708b2602()
```

Лямбда AST · строки 715–727

```
714 Захват лямбды — [this]
719 Объявляет — using namespace UITestNode;
720 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NewConfig = TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<FMetaSoundDynamicInterfaceNodeConfiguration>();
722 Объявляет — FMetaSoundDynamicInterfaceNodeConfiguration& BaseConfig = NewConfig.GetMutable<FMetaSoundDynamicInterfaceNodeConfiguration>();
723 Вызывает BaseConfig.SubInterfaceCounts.Add(ChannelsSubInterfaceName, 4)
724 Вызывает BaseConfig.VariantSelections.Add(TypeVariantName, Metasound::GetMetasoundDataTypeName<float>())
725 Объявляет — bool bConfigSet = Context.Builder->GetBuilder().SetNodeConfiguration(Context.NodeID, MoveTemp(NewConfig));
726 Вызывает ASSERT_THAT(IsTrue(bConfigSet, TEXT("SetNodeConfiguration succeeded")))
```

<a id="sym-682329"></a>

## TEST_METHOD::__anona81c708b2702

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundDynamicInterfaceNodeConfigUITests.cpp, строка 729 · function

```
TEST_METHOD::__anona81c708b2702()
```

Лямбда AST · строки 729–734

```
728 Захват лямбды — [this]
730 Объявляет — const FMetasoundFrontendNode* Node = Context.Builder->GetConstBuilder().FindNode(Context.NodeID);
731 Вызывает ASSERT_THAT(IsNotNull(Node))
732 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Inputs.Num(), 4))
733 Вызывает ASSERT_THAT(AreEqual(Node->Interface.Outputs.Num(), 4))
```

<a id="sym-682330"></a>

## Metasound::FMetasoundEngineTestModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundEngineTestModule.cpp, строка 17 · function

```
void Metasound::FMetasoundEngineTestModule::StartupModule()
```

AST с фрагментами · строки 17–30

```
19 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundFrontend")
20 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundStandardNodes")
21 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundEngine")
23 Объявляет — METASOUND_REGISTER_ITEMS_IN_MODULE using namespace Metasound::Test;
27 Объявляет — Audio::IAudioParameterInterfaceRegistry& Registry = Audio::IAudioParameterInterfaceRegistry::Get();
28 Вызывает Registry.RegisterInterface(UpdateTestInterface_0_1::CreateInterface(*UMetaSoundSource::StaticClass()))
29 Вызывает Registry.RegisterInterface(UpdateTestInterface_0_2::CreateInterface(*UMetaSoundSource::StaticClass()))
```

<a id="sym-682331"></a>

## Metasound::FMetasoundEngineTestModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundEngineTestModule.cpp, строка 32 · function

```
void Metasound::FMetasoundEngineTestModule::ShutdownModule()
```

Текст тела в диапазоне Ctags · строки 32–35

```
34 Строка реализации — METASOUND_UNREGISTER_ITEMS_IN_MODULE
```

<a id="sym-682332"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundEngineTestModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(Metasound::FMetasoundEngineTestModule,MetasoundEngineTest)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-682333"></a>

## Metasound::Test::Generator::BuildPassthroughGraph

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 17 · function

```
TUniquePtr<FMetasoundGenerator> Metasound::Test::Generator::BuildPassthroughGraph(FAutomationTestBase & Test,const FName & InputName,const FName & OutputName,const FSampleRate SampleRate,const int32 NumSamplesPerBlock,FGuid * OutputGuid=nullptr)
```

AST · строки 17–45

```
25 Объявляет — GraphBuilder Builder;
26 Объявляет — const FNodeHandle InputNode = Builder.AddInput(InputName, Metasound::GetMetasoundDataTypeName<DataType>());
27 Объявляет — const FNodeHandle OutputNode = Builder.AddOutput(OutputName, Metasound::GetMetasoundDataTypeName<DataType>());
28 Объявляет — const FOutputHandle OutputToConnect = InputNode->GetOutputWithVertexName(InputName);
29 Объявляет — const FInputHandle InputToConnect = OutputNode->GetInputWithVertexName(OutputName);
31 Если (!Test.TestTrue("Connected input to output", InputToConnect->Connect(*OutputToConnect)))
33   Возвращает nullptr
36 Если (nullptr != OutputGuid)
38   Записывает в *OutputGuid значение OutputNode->GetID()
42 Вызывает Builder.AddOutput("Audio", Metasound::GetMetasoundDataTypeName<FAudioBuffer>())
44 Возвращает Builder.BuildGenerator(SampleRate, NumSamplesPerBlock)
```

<a id="sym-682334"></a>

## Metasound::Test::Generator::RunSimpleOutputTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 48 · function

```
bool Metasound::Test::Generator::RunSimpleOutputTest(FAutomationTestBase & Test,DataType ExpectedValue)
```

AST · строки 48–96

```
50 Объявляет — const FName InputName = "MyInput";
51 Объявляет — const FName OutputName = "MyOutput";
52 Объявляет — constexpr FSampleRate SampleRate = 48000;
53 Объявляет — constexpr int32 NumSamplesPerBlock = 128;
56 Объявляет — const TUniquePtr<FMetasoundGenerator> Generator = BuildPassthroughGraph<DataType>(Test, InputName, OutputName, SampleRate, NumSamplesPerBlock);
58 Если (!Test.TestNotNull("Generator built", Generator.Get()))
60   Возвращает false
64 Объявляет — const TOptional<TDataWriteReference<DataType>> InputWriteRef = Generator->GetInputWriteReference<DataType>(InputName);
65 Если (!Test.TestTrue("Got the write ref", InputWriteRef.IsSet()))
67   Возвращает false
69 Записывает в *InputWriteRef.GetValue() значение ExpectedValue
73 Объявляет — TArray<float> Buffer;
74 Вызывает Buffer.Reserve(NumSamplesPerBlock)
75 Если (!Test.TestEqual( "Generated the right number of samples.", Generator->OnGenerateAudio(Buffer.GetData(), NumSamplesPerBlock), NumSamplesPerBlock))
80   Возвращает false
85 Объявляет — const TOptional<TDataReadReference<DataType>> OutputReadRef = Generator->GetOutputReadReference<DataType>(OutputName);
86 Если (!Test.TestTrue("Got the read ref", OutputReadRef.IsSet()))
88   Возвращает false
90 Если (!Test.TestEqual("Input was passed through", *OutputReadRef.GetValue(), ExpectedValue))
92   Возвращает false
95 Возвращает true
```

<a id="sym-682335"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOutputSimpleFloatTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 102 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOutputSimpleFloatTest,"Audio.Metasound.Generator.Outputs.Simple.Float",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOutputSimpleFloatTest::RunTest(const FString &)
```

AST · строки 102–105

```
104 Возвращает RunSimpleOutputTest<float>(*this, 123.456f)
```

<a id="sym-682336"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOutputSimpleIntTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 111 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOutputSimpleIntTest,"Audio.Metasound.Generator.Outputs.Simple.Int",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOutputSimpleIntTest::RunTest(const FString &)
```

AST · строки 111–114

```
113 Возвращает RunSimpleOutputTest<int32>(*this, 123456)
```

<a id="sym-682337"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOutputSimpleBoolTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 120 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOutputSimpleBoolTest,"Audio.Metasound.Generator.Outputs.Simple.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOutputSimpleBoolTest::RunTest(const FString &)
```

AST · строки 120–123

```
122 Возвращает RunSimpleOutputTest<bool>(*this, true)
```

<a id="sym-682338"></a>

## Metasound::Test::Generator::RunSetInputTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 126 · function

```
bool Metasound::Test::Generator::RunSetInputTest(FAutomationTestBase & Test,DataType ExpectedValue)
```

AST · строки 126–169

```
128 Объявляет — const FName InputName = "MyInput";
129 Объявляет — const FName OutputName = "MyOutput";
130 Объявляет — constexpr FSampleRate SampleRate = 48000;
131 Объявляет — constexpr int32 NumSamplesPerBlock = 128;
134 Объявляет — const TUniquePtr<FMetasoundGenerator> Generator = BuildPassthroughGraph<DataType>(Test, InputName, OutputName, SampleRate, NumSamplesPerBlock);
136 Если (!Test.TestNotNull("Generator built", Generator.Get()))
138   Возвращает false
142 Вызывает Generator->SetInputValue<DataType>(InputName, ExpectedValue)
146 Объявляет — TArray<float> Buffer;
147 Вызывает Buffer.Reserve(NumSamplesPerBlock)
148 Если (!Test.TestEqual( "Generated the right number of samples.", Generator->OnGenerateAudio(Buffer.GetData(), NumSamplesPerBlock), NumSamplesPerBlock))
153   Возвращает false
158 Объявляет — const TOptional<TDataReadReference<DataType>> OutputReadRef = Generator->GetOutputReadReference<DataType>(OutputName);
159 Если (!Test.TestTrue("Got the read ref", OutputReadRef.IsSet()))
161   Возвращает false
163 Если (!Test.TestEqual("Input was passed through", *OutputReadRef.GetValue(), ExpectedValue))
165   Возвращает false
168 Возвращает true
```

<a id="sym-682339"></a>

## Metasound::Test::Generator::FMetasoundGeneratorSetInputFloatTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 175 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorSetInputFloatTest,"Audio.Metasound.Generator.SetInput.Float",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorSetInputFloatTest::RunTest(const FString &)
```

AST · строки 175–178

```
177 Возвращает RunSetInputTest<float>(*this, 123.456f)
```

<a id="sym-682340"></a>

## Metasound::Test::Generator::FMetasoundGeneratorSetInputIntTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 184 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorSetInputIntTest,"Audio.Metasound.Generator.SetInput.Int",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorSetInputIntTest::RunTest(const FString &)
```

AST · строки 184–187

```
186 Возвращает RunSetInputTest<int32>(*this, 123456)
```

<a id="sym-682341"></a>

## Metasound::Test::Generator::FMetasoundGeneratorSetInputBoolTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 193 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorSetInputBoolTest,"Audio.Metasound.Generator.SetInput.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorSetInputBoolTest::RunTest(const FString &)
```

AST · строки 193–196

```
195 Возвращает RunSetInputTest<bool>(*this, true)
```

<a id="sym-682342"></a>

## Metasound::Test::Generator::RunApplyToInputValueTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 199 · function

```
bool Metasound::Test::Generator::RunApplyToInputValueTest(FAutomationTestBase & Test,TFunctionRef<void (DataType &)> InFunc,DataType ExpectedValue)
```

AST · строки 199–242

```
201 Объявляет — const FName InputName = "MyInput";
202 Объявляет — const FName OutputName = "MyOutput";
203 Объявляет — constexpr FSampleRate SampleRate = 48000;
204 Объявляет — constexpr int32 NumSamplesPerBlock = 128;
207 Объявляет — const TUniquePtr<FMetasoundGenerator> Generator = BuildPassthroughGraph<DataType>(Test, InputName, OutputName, SampleRate, NumSamplesPerBlock);
209 Если (!Test.TestNotNull("Generator built", Generator.Get()))
211   Возвращает false
215 Вызывает Generator->ApplyToInputValue(InputName, InFunc)
219 Объявляет — TArray<float> Buffer;
220 Вызывает Buffer.Reserve(NumSamplesPerBlock)
221 Если (!Test.TestEqual( "Generated the right number of samples.", Generator->OnGenerateAudio(Buffer.GetData(), NumSamplesPerBlock), NumSamplesPerBlock))
226   Возвращает false
231 Объявляет — const TOptional<TDataReadReference<DataType>> OutputReadRef = Generator->GetOutputReadReference<DataType>(OutputName);
232 Если (!Test.TestTrue("Got the read ref", OutputReadRef.IsSet()))
234   Возвращает false
236 Если (!Test.TestEqual("Input was passed through", *OutputReadRef.GetValue(), ExpectedValue))
238   Возвращает false
241 Возвращает true
```

<a id="sym-682343"></a>

## Metasound::Test::Generator::FMetasoundGeneratorApplyToInputFloatTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 248 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorApplyToInputFloatTest,"Audio.Metasound.Generator.ApplyToInput.Float",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorApplyToInputFloatTest::RunTest(const FString &)
```

AST · строки 248–257

```
250 Операция — using DataType = float;
251 Объявляет — constexpr DataType ExpectedValue = 123.456f;
252 Объявляет — const TUniqueFunction<void(DataType&)> Fn = [ExpectedValue](DataType& Value) { Value = ExpectedValue; };
256 Возвращает RunApplyToInputValueTest<DataType>(*this, Fn, ExpectedValue)
```

<a id="sym-682344"></a>

## Metasound::Test::Generator::FMetasoundGeneratorApplyToInputFloatTest::RunTest::__anonb28228c20102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 253 · function

```
Metasound::Test::Generator::FMetasoundGeneratorApplyToInputFloatTest::RunTest::__anonb28228c20102(DataType& Value)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [ExpectedValue]
254 Записывает в Value значение ExpectedValue
```

<a id="sym-682345"></a>

## Metasound::Test::Generator::FMetasoundGeneratorApplyToInputIntTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 263 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorApplyToInputIntTest,"Audio.Metasound.Generator.ApplyToInput.Int",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorApplyToInputIntTest::RunTest(const FString &)
```

AST · строки 263–272

```
265 Операция — using DataType = int32;
266 Объявляет — constexpr DataType ExpectedValue = 123456;
267 Объявляет — const TUniqueFunction<void(DataType&)> Fn = [ExpectedValue](DataType& Value) { Value = ExpectedValue; };
271 Возвращает RunApplyToInputValueTest<DataType>(*this, Fn, ExpectedValue)
```

<a id="sym-682346"></a>

## Metasound::Test::Generator::FMetasoundGeneratorApplyToInputIntTest::RunTest::__anonb28228c20202

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 268 · function

```
Metasound::Test::Generator::FMetasoundGeneratorApplyToInputIntTest::RunTest::__anonb28228c20202(DataType& Value)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [ExpectedValue]
269 Записывает в Value значение ExpectedValue
```

<a id="sym-682347"></a>

## Metasound::Test::Generator::FMetasoundGeneratorApplyToInputBoolTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 278 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorApplyToInputBoolTest,"Audio.Metasound.Generator.ApplyToInput.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorApplyToInputBoolTest::RunTest(const FString &)
```

AST · строки 278–287

```
280 Операция — using DataType = bool;
281 Объявляет — constexpr DataType ExpectedValue = true;
282 Объявляет — const TUniqueFunction<void(DataType&)> Fn = [ExpectedValue](DataType& Value) { Value = ExpectedValue; };
286 Возвращает RunApplyToInputValueTest<DataType>(*this, Fn, ExpectedValue)
```

<a id="sym-682348"></a>

## Metasound::Test::Generator::FMetasoundGeneratorApplyToInputBoolTest::RunTest::__anonb28228c20302

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 283 · function

```
Metasound::Test::Generator::FMetasoundGeneratorApplyToInputBoolTest::RunTest::__anonb28228c20302(DataType& Value)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [ExpectedValue]
284 Записывает в Value значение ExpectedValue
```

<a id="sym-682349"></a>

## Metasound::Test::Generator::RunOutputAnalyzerForwardValueTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 290 · function

```
bool Metasound::Test::Generator::RunOutputAnalyzerForwardValueTest(FAutomationTestBase & Test,DataType ExpectedValue,FName AnalyzerName)
```

AST · строки 290–346

```
292 Объявляет — const FName InputName = "MyInput";
293 Объявляет — const FName OutputName = "MyOutput";
294 Объявляет — constexpr FSampleRate SampleRate = 48000;
295 Объявляет — constexpr int32 NumSamplesPerBlock = 128;
298 Объявляет — FGuid OutputNodeId;
299 Объявляет — const TUniquePtr<FMetasoundGenerator> Generator = BuildPassthroughGraph<DataType>(Test, InputName, OutputName, SampleRate, NumSamplesPerBlock, &OutputNodeId);
301 Если (!Test.TestNotNull("Generator built", Generator.Get()))
303   Возвращает false
307 Объявляет — FAnalyzerAddress AnalyzerAddress;
308 Записывает в AnalyzerAddress.DataType значение GetMetasoundDataTypeName<DataType>()
309 Записывает в AnalyzerAddress.InstanceID значение 1234
310 Записывает в AnalyzerAddress.OutputName значение OutputName
311 Записывает в AnalyzerAddress.AnalyzerName значение AnalyzerName
312 Записывает в AnalyzerAddress.AnalyzerInstanceID значение FGuid::NewGuid()
313 Записывает в AnalyzerAddress.NodeID значение OutputNodeId
314 Вызывает Generator->AddOutputVertexAnalyzer(AnalyzerAddress)
318 Объявляет — FMetasoundAnalyzerView AnalyzerView{ MoveTemp(AnalyzerAddress) };
319 Вызывает AnalyzerView.BindToAllOutputs(Generator->OperatorSettings)
322 Вызывает Generator->SetInputValue(InputName, ExpectedValue)
326 Объявляет — TArray<float> Buffer;
327 Вызывает Buffer.Reserve(NumSamplesPerBlock)
328 Если (!Test.TestEqual( "Generated the right number of samples.", Generator->OnGenerateAudio(Buffer.GetData(), NumSamplesPerBlock), NumSamplesPerBlock))
333   Возвращает false
338 Объявляет — DataType Value;
340 Если (!Test.TestTrue("Got output data.", AnalyzerView.TryGetOutputData("Value", Value)))
342   Возвращает false
345 Возвращает Test.TestEqual("Input was passed through", Value, ExpectedValue)
```

<a id="sym-682350"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueFloatTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 352 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOututAnalyzerForwardValueFloatTest,"Audio.Metasound.Generator.OutputAnalyzer.ForwardValue.Float",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueFloatTest::RunTest(const FString &)
```

AST · строки 352–357

```
354 Операция — using DataType = float;
355 Объявляет — constexpr DataType ExpectedValue = 678.345f;
356 Возвращает RunOutputAnalyzerForwardValueTest<DataType>(*this, ExpectedValue, "UE.Forward.Float")
```

<a id="sym-682351"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueIntTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 363 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOututAnalyzerForwardValueIntTest,"Audio.Metasound.Generator.OutputAnalyzer.ForwardValue.Int",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueIntTest::RunTest(const FString &)
```

AST · строки 363–368

```
365 Операция — using DataType = int32;
366 Объявляет — constexpr DataType ExpectedValue = 678345;
367 Возвращает RunOutputAnalyzerForwardValueTest<DataType>(*this, ExpectedValue, "UE.Forward.Int32")
```

<a id="sym-682352"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueBoolTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 374 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOututAnalyzerForwardValueBoolTest,"Audio.Metasound.Generator.OutputAnalyzer.ForwardValue.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueBoolTest::RunTest(const FString &)
```

AST · строки 374–379

```
376 Операция — using DataType = bool;
377 Объявляет — constexpr DataType ExpectedValue = true;
378 Возвращает RunOutputAnalyzerForwardValueTest<DataType>(*this, ExpectedValue, "UE.Forward.Bool")
```

<a id="sym-682353"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueStringTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 385 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOututAnalyzerForwardValueStringTest,"Audio.Metasound.Generator.OutputAnalyzer.ForwardValue.String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOututAnalyzerForwardValueStringTest::RunTest(const FString &)
```

AST · строки 385–390

```
387 Операция — using FDataType = FString;
388 Объявляет — const FDataType ExpectedValue { "unexpected value" };
389 Возвращает RunOutputAnalyzerForwardValueTest<FDataType>(*this, ExpectedValue, "UE.Forward.String")
```

<a id="sym-682354"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOutputAnalyzerTriggerToTimeTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 396 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGeneratorOutputAnalyzerTriggerToTimeTest,"Audio.Metasound.Generator.OutputAnalyzer.TriggerToTime",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Generator::FMetasoundGeneratorOutputAnalyzerTriggerToTimeTest::RunTest(const FString &)
```

AST · строки 396–485

```
398 Объявляет — const FName InputName = "MyInput";
399 Объявляет — const FName OutputName = "MyOutput";
400 Объявляет — constexpr FSampleRate SampleRate = 48000;
401 Объявляет — constexpr int32 NumSamplesPerBlock = 128;
404 Объявляет — FGuid OutputNodeId;
405 Объявляет — const TUniquePtr<FMetasoundGenerator> Generator = BuildPassthroughGraph<FTrigger>(*this, InputName, OutputName, SampleRate, NumSamplesPerBlock, &OutputNodeId);
407 Вызывает UTEST_NOT_NULL("Generator build", Generator.Get())
410 Объявляет — FAnalyzerAddress AnalyzerAddress;
411 Записывает в AnalyzerAddress.DataType значение GetMetasoundDataTypeName<FTrigger>()
412 Записывает в AnalyzerAddress.InstanceID значение 1234
413 Записывает в AnalyzerAddress.OutputName значение OutputName
414 Записывает в AnalyzerAddress.AnalyzerName значение FVertexAnalyzerTriggerToTime::GetAnalyzerName()
415 Записывает в AnalyzerAddress.AnalyzerInstanceID значение FGuid::NewGuid()
416 Записывает в AnalyzerAddress.AnalyzerMemberName значение FVertexAnalyzerTriggerToTime::FOutputs::GetValue().Name
417 Записывает в AnalyzerAddress.NodeID значение OutputNodeId
418 Вызывает Generator->AddOutputVertexAnalyzer(AnalyzerAddress)
421 Объявляет — constexpr int32 TriggerIntervalSamples = NumSamplesPerBlock / 3 + NumSamplesPerBlock / 2;
422 Объявляет — constexpr double TriggerIntervalSeconds = static_cast<double>(TriggerIntervalSamples) / SampleRate;
423 Объявляет — double NextTriggerReceivedSeconds = 0;
424 Объявляет — bool CallbackSuccess = true;
425 Объявляет — int32 NumTriggersReceived = 0;
428 Вызывает Generator->OnOutputChanged.AddLambda( [this, &NextTriggerReceivedSeconds, &AnalyzerAddress, &CallbackSuccess, &NumTriggersReceived, TriggerIntervalSeconds] (const FName AnalyzerName, const FName OutputName, const FName AnalyzerOutputName, TSharedPtr<IOutputStorage> OutputData) { CallbackSuccess = TestEqual("Data types match", OutputData->GetDataTypeName(), GetMetasoundDataTypeName<FTime>()) && TestEqual("Analyzer names match", AnalyzerName, AnalyzerAddress.AnalyzerName) && TestEqual("Output names match", OutputName, AnalyzerAddress.OutputName) && TestEqual("Analyzer output names match", AnalyzerOutputName, AnalyzerAddress.AnalyzerMemberName); if (!CallbackSuccess) { return; } const FTime Time = static_cast<TOutputStorage<FTime>*>(OutputData.Get())->Get(); CallbackSuccess = TestEqual("Time is as expected", Time.GetSeconds(), NextTriggerReceivedSeconds); NextTriggerReceivedSeconds += TriggerIntervalSeconds; ++NumTriggersReceived; })
449 Объявляет — const TOptional<FTriggerWriteRef> TriggerIn = Generator->GetInputWriteReference<FTrigger>(InputName);
450 Вызывает UTEST_TRUE("Trigger input is valid", TriggerIn.IsSet())
452 Объявляет — int32 NextTriggerBlockOffset = 0;
453 Объявляет — constexpr int32 NumBlocksToTest = 20;
455 Цикл — for (int32 i = 0; i < NumBlocksToTest; ++i)
457   Объявляет — int32 NumTriggersThisBlock = 0;
458   Записывает в NumTriggersReceived значение 0
462   Цикл с условием — while (NextTriggerBlockOffset < NumSamplesPerBlock)
464     Вызывает (*TriggerIn)->TriggerFrame(NextTriggerBlockOffset)
465     Обновляет NextTriggerBlockOffset операцией += с TriggerIntervalSamples
466     Операция — ++NumTriggersThisBlock
468   Обновляет NextTriggerBlockOffset операцией -= с NumSamplesPerBlock
473   Объявляет — TArray<float> Buffer;
474   Вызывает Buffer.Reserve(NumSamplesPerBlock)
475   Вызывает UTEST_EQUAL("Generated the right number of samples.", Generator->OnGenerateAudio(Buffer.GetData(), NumSamplesPerBlock), NumSamplesPerBlock)
480   Вызывает UTEST_TRUE(FString::Printf(TEXT("Callback success on iteration %i"), i), CallbackSuccess)
481   Вызывает UTEST_EQUAL(FString::Printf(TEXT("Correct number of triggers on iteration %i"), i), NumTriggersReceived, NumTriggersThisBlock)
484 Возвращает true
```

<a id="sym-682355"></a>

## Metasound::Test::Generator::FMetasoundGeneratorOutputAnalyzerTriggerToTimeTest::RunTest::__anonb28228c20402

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundGeneratorTests.cpp, строка 431 · function

```
Metasound::Test::Generator::FMetasoundGeneratorOutputAnalyzerTriggerToTimeTest::RunTest::__anonb28228c20402(const FName AnalyzerName, const FName OutputName, const FName AnalyzerOutputName, TSharedPtr<IOutputStorage> OutputData)
```

Лямбда AST · строки 431–446

```
429 Захват лямбды — [this, &NextTriggerReceivedSeconds, &AnalyzerAddress, &CallbackSuccess, &NumTriggersReceived, TriggerIntervalSeconds]
432 Записывает в CallbackSuccess значение TestEqual("Data types match", OutputData->GetDataTypeName(), GetMetasoundDataTypeName<FTime>()) && TestEqual("Analyzer names match", AnalyzerName, AnalyzerAddress.AnalyzerName) && TestEqual("Output names match", OutputName, AnalyzerAddress.OutputName) && TestEqual("Analyzer output names match", AnalyzerOutputName, AnalyzerAddress.AnalyzerMemberName)
437 Если (!CallbackSuccess)
439   Завершает вызов без значения
442 Объявляет — const FTime Time = static_cast<TOutputStorage<FTime>*>(OutputData.Get())->Get();
443 Записывает в CallbackSuccess значение TestEqual("Time is as expected", Time.GetSeconds(), NextTriggerReceivedSeconds)
444 Обновляет NextTriggerReceivedSeconds операцией += с TriggerIntervalSeconds
445 Операция — ++NumTriggersReceived
```

<a id="sym-682356"></a>

## Metasound::Test::InterfaceUpdate::CreateSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundInterfaceUpdateTests.cpp, строка 22 · function

```
UMetaSoundSourceBuilder & Metasound::Test::InterfaceUpdate::CreateSourceBuilder(FAutomationTestBase & Test,EMetaSoundOutputAudioFormat OutputFormat,bool bIsOneShot,FInitTestBuilderSourceOutput & Output)
```

Границы Ctags · строки 22–46

```
28 Объявляет — using namespace Audio;
29 Объявляет — using namespace Metasound;
30 Объявляет — using namespace Metasound::Engine;
31 Объявляет — using namespace Metasound::Frontend;
33 Объявляет — EMetaSoundBuilderResult Result;
34 Объявляет — UMetaSoundSourceBuilder* Builder = UMetaSoundBuilderSubsystem::GetChecked().CreateSourceBuilder( "Unit Test Graph Builder", Output.OnPlayOutput, Output.OnFinishedInput, Output.AudioOutNodeInputs, Result, OutputFormat, bIsOneShot);
42 Вызывает checkf(Builder, TEXT("Failed to create MetaSoundSourceBuilder"))
43 Вызывает Test.AddErrorIfFalse(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Builder created but CreateSourceBuilder did not result in 'Succeeded' state"))
45 Возвращает *Builder
```

<a id="sym-682357"></a>

## Metasound::Test::InterfaceUpdate::FMetasoundInterfaceMinorUpdateTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundInterfaceUpdateTests.cpp, строка 56 · function

```
Metasound::Test::InterfaceUpdate::FMetasoundInterfaceMinorUpdateTest::RunTest(const FString &)
```

AST · строки 56–174

```
58 Объявляет — using namespace Audio;
59 Объявляет — using namespace Metasound::Frontend;
61 Объявляет — FInitTestBuilderSourceOutput BuilderSourceOutput;
62 Объявляет — UMetaSoundSourceBuilder& MetasoundSourceBuilder = CreateSourceBuilder(*this, EMetaSoundOutputAudioFormat::Mono, true, BuilderSourceOutput);
64 Объявляет — FMetaSoundFrontendDocumentBuilder& MetasoundFrontendBuilder = MetasoundSourceBuilder.GetBuilder();
66 Объявляет — TArray<FMetasoundFrontendInterface> TestInterfaceVersions;
68 Вызывает IAudioParameterInterfaceRegistry::Get().IterateInterfaces([&TestInterfaceVersions](FParameterInterfacePtr InterfacePtr) { if (InterfacePtr->GetName() == UpdateTestInterface_0_1::GetVersion().Name) { TestInterfaceVersions.Add(InterfacePtr); } })
76 Вызывает TestEqual(TEXT("There should be two versions of the test interface"), TestInterfaceVersions.Num(), 2)
78 Объявляет — const FMetasoundFrontendInterface TestInterfaceV0_1 = TestInterfaceVersions[0];
79 Объявляет — const FMetasoundFrontendInterface TestInterfaceV0_2 = TestInterfaceVersions[1];
81 Вызывает TestEqual("Test Interface V0.1 version numbers should be correct", TestInterfaceV0_1.Metadata.Version.Number.Major, 0)
82 Вызывает TestEqual("Test Interface V0.1 version numbers should be correct", TestInterfaceV0_1.Metadata.Version.Number.Minor, 1)
83 Вызывает TestEqual("Test Interface V0.2 version numbers should be correct", TestInterfaceV0_2.Metadata.Version.Number.Major, 0)
84 Вызывает TestEqual("Test Interface V0.2 version numbers should be correct", TestInterfaceV0_2.Metadata.Version.Number.Minor, 2)
87 Объявляет — FModifyInterfaceOptions ModifyInterfaceOptions({ }, { TestInterfaceV0_1 });
89 Вызывает MetasoundFrontendBuilder.ModifyInterfaces(MoveTemp(ModifyInterfaceOptions))
92 Объявляет — const bool bHasInterfaceV0_1 = MetasoundFrontendBuilder.IsInterfaceDeclared(TestInterfaceV0_1.Metadata.Version);
94 Вызывает TestTrue("Test Interface V0.1 should be declared at this point", bHasInterfaceV0_1)
96 Объявляет — EMetaSoundBuilderResult BuilderResult{ EMetaSoundBuilderResult::Failed };
99 Если (FMetaSoundNodeHandle SuperOscillatorNodeHandle = MetasoundSourceBuilder.AddNodeByClassName(FMetasoundFrontendClassName(StandardNodes::Namespace, FName("SuperOscillatorMono"), StandardNodes::AudioVariant), BuilderResult); SuperOscillatorNodeHandle.IsSet() && BuilderResult == EMetaSoundBuilderResult::Succeeded)
102   Объявляет — FMetaSoundNodeHandle TriggerToggleNodeHandle = MetasoundSourceBuilder.AddNodeByClassName(FMetasoundFrontendClassName(StandardNodes::Namespace, FName("Trigger Toggle"), ""), BuilderResult);
103   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to add trigger toggle node")
105   Объявляет — FMetaSoundBuilderNodeInputHandle TriggerToggleOnInput = MetasoundSourceBuilder.FindNodeInputByName(TriggerToggleNodeHandle, FName("On"), BuilderResult);
106   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find \"On\" input pin of trigger toggle node")
108   Объявляет — FMetaSoundNodeHandle InterfaceInputNodeHandle = MetasoundSourceBuilder.FindGraphInputNode(UpdateTestInterface_0_1::Inputs::InputTrigger, BuilderResult);
109   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find interface input node")
111   Объявляет — FMetaSoundBuilderNodeOutputHandle InterfaceInputNodeOutputHandle = MetasoundSourceBuilder.FindNodeOutputByName(InterfaceInputNodeHandle, UpdateTestInterface_0_1::Inputs::InputTrigger, BuilderResult);
112   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find interface input node output pin handle")
114   Вызывает MetasoundSourceBuilder.ConnectNodes(InterfaceInputNodeOutputHandle, TriggerToggleOnInput, BuilderResult)
115   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to connect interface trigger input pin to Trigger Toggle Node's \"On\" pin.")
117   Объявляет — FMetaSoundBuilderNodeInputHandle SuperOscEnabledInput = MetasoundSourceBuilder.FindNodeInputByName(SuperOscillatorNodeHandle, FName("Enabled"), BuilderResult);
118   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find \"Enabled\" input pin of SuperOscillator node")
120   Объявляет — FMetaSoundBuilderNodeOutputHandle TriggerToggleValueOutput = MetasoundSourceBuilder.FindNodeOutputByName(TriggerToggleNodeHandle, FName("Value"), BuilderResult);
121   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find \"Value\" output pin of trigger toggle node")
123   Вызывает MetasoundSourceBuilder.ConnectNodes(TriggerToggleValueOutput, SuperOscEnabledInput, BuilderResult)
124   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to connect Trigger Toggle Node's \"Value\" pin to SuperOscillator node's \"Enabled\" pin.")
126   Объявляет — FMetaSoundNodeHandle InterfaceOutputNodeHandle = MetasoundSourceBuilder.FindGraphOutputNode(UpdateTestInterface_0_1::Outputs::OutputTrigger, BuilderResult);
127   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find interface output node")
129   Объявляет — FMetaSoundBuilderNodeInputHandle InterfaceOutputNodeInputHandle = MetasoundSourceBuilder.FindNodeInputByName(InterfaceOutputNodeHandle, UpdateTestInterface_0_1::Outputs::OutputTrigger, BuilderResult);
130   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find interface input node output pin handle")
132   Объявляет — FMetaSoundBuilderNodeOutputHandle TriggerToggleOutOutput = MetasoundSourceBuilder.FindNodeOutputByName(TriggerToggleNodeHandle, FName("Out"), BuilderResult);
133   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to find \"Out\" output pin of trigger toggle node")
135   Вызывает MetasoundSourceBuilder.ConnectNodes(TriggerToggleOutOutput, InterfaceOutputNodeInputHandle, BuilderResult)
136   Вызывает AddErrorIfFalse(BuilderResult == EMetaSoundBuilderResult::Succeeded, "Failed to connect Trigger Toggle Node's \"Out\" pin to graph output pin.")
138 Иначе
140   Вызывает AddError("Failed to add superoscillator node to test graph")
141   Возвращает false
145 Объявляет — const FMetasoundFrontendClassInput* InputTriggerNode = MetasoundFrontendBuilder.FindGraphInput(UpdateTestInterface_0_1::Inputs::InputTrigger);
146 Если (TestNotNull("Graph has the trigger input defined by interface V0.1", InputTriggerNode))
148   Вызывает TestEqual("Input Trigger Node should have FTrigger as type", InputTriggerNode->TypeName, GetMetasoundDataTypeName<FTrigger>())
151 Объявляет — const FMetasoundFrontendClassOutput* OutputTriggerNode = MetasoundFrontendBuilder.FindGraphOutput(UpdateTestInterface_0_1::Outputs::OutputTrigger);
152 Если (TestNotNull("Graph has the trigger output defined by interface V0.1", OutputTriggerNode))
154   Вызывает TestEqual("Output Trigger Node should have FTrigger as type", OutputTriggerNode->TypeName, GetMetasoundDataTypeName<FTrigger>())
158 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> MetasoundSourceInterface = MetasoundSourceBuilder.BuildNewMetaSound(FName("TestMetaSoundSource"));
159 Если (!TestNotNull("Built MetasoundDocumentInterface is null", MetasoundSourceInterface.GetObject()))
161   Возвращает false
164 Объявляет — TObjectPtr<UMetaSoundSource> MetasoundSource = Cast<UMetaSoundSource>(MetasoundSourceInterface.GetObject());
165 Если (!TestNotNull("Cast to Metasound Source failed", MetasoundSource.Get()))
167   Возвращает false
171 Вызывает FVersioningManager::Get().VersionInterfaces(MetasoundFrontendBuilder)
173 Возвращает true
```

<a id="sym-682358"></a>

## Metasound::Test::InterfaceUpdate::FMetasoundInterfaceMinorUpdateTest::RunTest::__anon6843ff0f0102

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundInterfaceUpdateTests.cpp, строка 69 · function

```
Metasound::Test::InterfaceUpdate::FMetasoundInterfaceMinorUpdateTest::RunTest::__anon6843ff0f0102(FParameterInterfacePtr InterfacePtr)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — [&TestInterfaceVersions]
70 Если (InterfacePtr->GetName() == UpdateTestInterface_0_1::GetVersion().Name)
72   Вызывает TestInterfaceVersions.Add(InterfacePtr)
```

<a id="sym-682359"></a>

## Metasound::Test::GeneratorOutput::FMetasoundOutputIsTypeTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 21 · function

```
Metasound::Test::GeneratorOutput::FMetasoundOutputIsTypeTest::RunTest(const FString &)
```

AST · строки 21–62

```
23 Объявляет — FMetaSoundOutput Output;
25 Вызывает Output.Init(float{ 0.0f })
26 Вызывает UTEST_TRUE("float is float", Output.IsType<float>())
27 Вызывает UTEST_FALSE("float is not int32", Output.IsType<int32>())
28 Вызывает UTEST_FALSE("float is not bool", Output.IsType<bool>())
29 Вызывает UTEST_FALSE("float is not FString", Output.IsType<FString>())
30 Вызывает UTEST_FALSE("float is not FTime", Output.IsType<FTime>())
32 Вызывает Output.Init(int32{ 0 })
33 Вызывает UTEST_FALSE("int32 is not float", Output.IsType<float>())
34 Вызывает UTEST_TRUE("int32 is int32", Output.IsType<int32>())
35 Вызывает UTEST_FALSE("int32 is not bool", Output.IsType<bool>())
36 Вызывает UTEST_FALSE("int32 is not FString", Output.IsType<FString>())
37 Вызывает UTEST_FALSE("int32 is not FTime", Output.IsType<FTime>())
39 Вызывает Output.Init(bool{ false })
40 Вызывает UTEST_FALSE("bool is not float", Output.IsType<float>())
41 Вызывает UTEST_FALSE("bool is not int32", Output.IsType<int32>())
42 Вызывает UTEST_TRUE("bool is bool", Output.IsType<bool>())
43 Вызывает UTEST_FALSE("bool is not FString", Output.IsType<FString>())
44 Вызывает UTEST_FALSE("bool is not FTime", Output.IsType<FTime>())
46 Вызывает Output.Init(FString{ "hi!" })
47 Вызывает UTEST_FALSE("FString is not float", Output.IsType<float>())
48 Вызывает UTEST_FALSE("FString is not int32", Output.IsType<int32>())
49 Вызывает UTEST_FALSE("FString is not bool", Output.IsType<bool>())
50 Вызывает UTEST_TRUE("FString is FString", Output.IsType<FString>())
51 Вызывает UTEST_FALSE("FString is not FTime", Output.IsType<FTime>())
53 Объявляет — constexpr float TimeSeconds = 123.456f;
54 Вызывает Output.Init(FTime::FromSeconds(TimeSeconds))
55 Вызывает UTEST_FALSE("FTime is not float", Output.IsType<float>())
56 Вызывает UTEST_FALSE("FTime is not int32", Output.IsType<int32>())
57 Вызывает UTEST_FALSE("FTime is not bool", Output.IsType<bool>())
58 Вызывает UTEST_FALSE("FTime is not FString", Output.IsType<FString>())
59 Вызывает UTEST_TRUE("FTime is FTime", Output.IsType<FTime>())
61 Возвращает true
```

<a id="sym-682360"></a>

## Metasound::Test::GeneratorOutput::RunOutputGetSetTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 65 · function

```
bool Metasound::Test::GeneratorOutput::RunOutputGetSetTest(FAutomationTestBase & Test,const DataType & InitialValue,const DataType & ExpectedValue)
```

AST · строки 65–88

```
67 Объявляет — FMetaSoundOutput Output;
68 Вызывает Output.Init<DataType>(InitialValue)
69 Объявляет — DataType Value;
71 Если (!Test.TestTrue("Got value", Output.Get<DataType>(Value)))
73   Возвращает false
75 Если (!Test.TestEqual("Value equals initial", Value, InitialValue))
77   Возвращает false
79 Если (!Test.TestTrue("Set value", Output.Set<DataType>(ExpectedValue)))
81   Возвращает false
83 Если (!Test.TestTrue("Got value", Output.Get<DataType>(Value)))
85   Возвращает false
87 Возвращает Test.TestEqual("Value equals expected", Value, ExpectedValue)
```

<a id="sym-682361"></a>

## Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetFloatTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 94 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundOutputGetSetFloatTest,"Audio.Metasound.Output.GetSet.Float",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetFloatTest::RunTest(const FString &)
```

AST · строки 94–100

```
96 Операция — using DataType = float;
97 Объявляет — constexpr DataType InitialValue = 321.654f;
98 Объявляет — constexpr DataType ExpectedValue = 123.456f;
99 Возвращает RunOutputGetSetTest<DataType>(*this, InitialValue, ExpectedValue)
```

<a id="sym-682362"></a>

## Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetInt32Test::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 106 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundOutputGetSetInt32Test,"Audio.Metasound.Output.GetSet.Int32",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetInt32Test::RunTest(const FString &)
```

AST · строки 106–112

```
108 Операция — using DataType = int32;
109 Объявляет — constexpr DataType InitialValue = 321654;
110 Объявляет — constexpr DataType ExpectedValue = 123456;
111 Возвращает RunOutputGetSetTest<DataType>(*this, InitialValue, ExpectedValue)
```

<a id="sym-682363"></a>

## Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetBoolTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 118 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundOutputGetSetBoolTest,"Audio.Metasound.Output.GetSet.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetBoolTest::RunTest(const FString &)
```

AST · строки 118–124

```
120 Операция — using DataType = bool;
121 Объявляет — constexpr DataType InitialValue = false;
122 Объявляет — constexpr DataType ExpectedValue = true;
123 Возвращает RunOutputGetSetTest<DataType>(*this, InitialValue, ExpectedValue)
```

<a id="sym-682364"></a>

## Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetStringTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 130 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundOutputGetSetStringTest,"Audio.Metasound.Output.GetSet.String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetStringTest::RunTest(const FString &)
```

AST · строки 130–136

```
132 Операция — using FDataType = FString;
133 Объявляет — const FDataType InitialValue{ "hello" };
134 Объявляет — const FDataType ExpectedValue{ "goodbye" };
135 Возвращает RunOutputGetSetTest<FDataType>(*this, InitialValue, ExpectedValue)
```

<a id="sym-682365"></a>

## Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetFTimeTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/MetasoundOutputTests.cpp, строка 142 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundOutputGetSetFTimeTest,"Audio.Metasound.Output.GetSet.FTime",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::GeneratorOutput::FMetasoundOutputGetSetFTimeTest::RunTest(const FString &)
```

AST · строки 142–148

```
144 Операция — using FDataType = FTime;
145 Объявляет — const FDataType InitialValue{ FTime::FromSeconds(123.456f) };
146 Объявляет — const FDataType ExpectedValue{ FTime::FromSeconds(654.321f) };
147 Возвращает RunOutputGetSetTest<FDataType>(*this, InitialValue, ExpectedValue)
```

<a id="sym-682366"></a>

## Metasound::Test::FNodeTestGraphBuilder::FNodeTestGraphBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 13 · function

```
Metasound::Test::FNodeTestGraphBuilder::FNodeTestGraphBuilder()
```

AST · строки 13–23

```
15 Записывает в Document.RootGraph.ID значение FGuid::NewGuid()
16 Вызывает Document.RootGraph.Metadata.SetClassName({ "Metasound", "TestNodes", *LexToString(FGuid::NewGuid()) })
17 Вызывает Document.RootGraph.Metadata.SetType(EMetasoundFrontendClassType::Graph)
18 Вызывает Document.RootGraph.InitDefaultGraphPage()
20 Записывает в DocumentHandle значение IDocumentController::CreateDocumentHandle(Document)
21 Записывает в RootGraph значение DocumentHandle->GetRootGraph()
22 Вызывает check(RootGraph->IsValid())
```

<a id="sym-682367"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddNode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 25 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddNode(const FNodeClassName & ClassName,int32 MajorVersion) const
```

AST с фрагментами · строки 25–40

```
27 Вызывает check(RootGraph->IsValid())
29 Объявляет — FNodeHandle Node = INodeController::GetInvalidHandle();
30 Объявляет — FMetasoundFrontendClass NodeClass;
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ISearchEngine::Get().FindClassWithHighestMinorVersion(ClassName, MajorVersion, NodeClass))
35 Записывает в Node значение RootGraph->AddNode(NodeClass.Metadata)
37 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Node;
```

<a id="sym-682368"></a>

## Metasound::Test::FNodeTestGraphBuilder::GetInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 43 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::GetInput(const FName & InName) const
```

Возвращает результат RootGraph->GetInputNodeWithName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает RootGraph->GetInputNodeWithName(InName)
```

<a id="sym-682369"></a>

## Metasound::Test::FNodeTestGraphBuilder::GetOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 48 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::GetOutput(const FName & InName) const
```

Возвращает результат RootGraph->GetOutputNodeWithName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает RootGraph->GetOutputNodeWithName(InName)
```

<a id="sym-682370"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 53 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddInput(const FName & InputName,const FName & TypeName,EMetasoundFrontendVertexAccessType AccessType) const
```

AST · строки 53–68

```
58 Вызывает check(RootGraph->IsValid())
60 Объявляет — FMetasoundFrontendClassInput Input;
61 Записывает в Input.Name значение InputName
62 Записывает в Input.TypeName значение TypeName
63 Записывает в Input.AccessType значение AccessType
64 Записывает в Input.VertexID значение FGuid::NewGuid()
65 Вызывает Input.InitDefault()
67 Возвращает RootGraph->AddInputVertex(Input)
```

<a id="sym-682371"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 70 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddOutput(const FName & OutputName,const FName & TypeName)
```

AST · строки 70–87

```
72 Вызывает check(RootGraph->IsValid())
74 Объявляет — FMetasoundFrontendClassOutput Output;
75 Записывает в Output.Name значение OutputName
76 Записывает в Output.TypeName значение TypeName
77 Записывает в Output.VertexID значение FGuid::NewGuid()
78 Объявляет — FNodeHandle NodeHandle = RootGraph->AddOutputVertex(Output);
80 Объявляет — static const FName AudioBufferTypeName = GetMetasoundDataTypeName<FAudioBuffer>();
81 Если (TypeName == AudioBufferTypeName)
83   Вызывает AudioOutputNames.Add(OutputName)
86 Возвращает NodeHandle
```

<a id="sym-682372"></a>

## Metasound::Test::FNodeTestGraphBuilder::BuildGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 89 · function

```
TUniquePtr<FMetasoundGenerator> Metasound::Test::FNodeTestGraphBuilder::BuildGenerator(FSampleRate SampleRate,int32 SamplesPerBlock) const
```

AST · строки 89–128

```
93 Вызывает AddInput(SourceInterface::Inputs::OnPlay, Metasound::GetMetasoundDataTypeName<FTrigger>())
95 Объявляет — UPackage* TransientPackage = GetTransientPackage();
96 Вызывает check(TransientPackage)
97 Объявляет — const FTopLevelAssetPath UnknownAsset(TransientPackage->GetFName(), FName("UnknownAsset"));
98 Если (const TUniquePtr<FFrontendGraph> Graph = Frontend::FGraphBuilder::CreateGraph(Document, UnknownAsset))
100   Объявляет — FOperatorBuilderSettings BuilderSettings;
101   Записывает в BuilderSettings.bFailOnAnyError значение true
102   Записывает в BuilderSettings.bPopulateInternalDataReferences значение true
103   Записывает в BuilderSettings.bValidateEdgeDataTypesMatch значение true
104   Записывает в BuilderSettings.bValidateNoCyclesInGraph значение true
105   Записывает в BuilderSettings.bValidateNoDuplicateInputs значение true
106   Записывает в BuilderSettings.bValidateOperatorOutputsAreBound значение true
107   Записывает в BuilderSettings.bValidateVerticesExist значение true
109   Объявляет — const FOperatorSettings OperatorSettings{SampleRate, static_cast<float>(SampleRate) / SamplesPerBlock};
111   Объявляет — FMetasoundEnvironment Environment;
112   Вызывает Environment.SetValue<uint64>(CoreInterface::Environment::InstanceID, 123)
114   Объявляет — FGeneratorInitParams GeneratorInitParams { .OperatorSettings = OperatorSettings, .BuilderSettings = MoveTemp(BuilderSettings), .Graph = MakeShared<const FFrontendGraph, ESPMode::ThreadSafe>(*Graph), .Environment = Environment, .AudioOutputNames = AudioOutputNames, .bBuildSynchronous = true, // Don't need to wait for latent tasks .AssetPath = FTopLevelAssetPath(FName(), "TestMetasound") };
124   Возвращает MakeUnique<FMetasoundConstGraphGenerator>(MoveTemp(GeneratorInitParams))
127 Возвращает nullptr
```

<a id="sym-682373"></a>

## Metasound::Test::FNodeTestGraphBuilder::MakeSingleNodeGraph

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 130 · function

```
TUniquePtr<FMetasoundGenerator> Metasound::Test::FNodeTestGraphBuilder::MakeSingleNodeGraph(const FNodeClassName & ClassName,const int32 MajorVersion,const FSampleRate SampleRate,const int32 SamplesPerBlock)
```

AST · строки 130–197

```
136 Объявляет — FNodeTestGraphBuilder Builder;
137 Объявляет — FNodeHandle NodeHandle = Builder.AddNode(ClassName, MajorVersion);
139 Если (!NodeHandle->IsValid())
141   Возвращает nullptr
145 Перебор — for (FInputHandle Input : NodeHandle->GetInputs())
147   Объявляет — FNodeHandle InputNode = Builder.AddInput(Input->GetName(), Input->GetDataType(), Input->GetVertexAccessType());
149   Если (!InputNode->IsValid())
151     Возвращает nullptr
154   Объявляет — FOutputHandle OutputToConnect = InputNode->GetOutputWithVertexName(Input->GetName());
155   Объявляет — FInputHandle InputToConnect = NodeHandle->GetInputWithVertexName(Input->GetName());
158   Если (const FMetasoundFrontendLiteral* Default = InputToConnect->GetClassDefaultLiteral(); nullptr != Default)
160     Объявляет — const FGuid InputId = Builder.RootGraph->GetVertexIDForInputVertex(Input->GetName());
161     Вызывает Builder.RootGraph->SetDefaultInput(InputId, *Default, {})
164   Если (!InputToConnect->Connect(*OutputToConnect))
166     Возвращает nullptr
171 Перебор — for (FOutputHandle Output : NodeHandle->GetOutputs())
173   Объявляет — FNodeHandle OutputNode = Builder.AddOutput(Output->GetName(), Output->GetDataType());
175   Если (!OutputNode->IsValid())
177     Возвращает nullptr
180   Объявляет — FOutputHandle OutputToConnect = NodeHandle->GetOutputWithVertexName(Output->GetName());
181   Объявляет — FInputHandle InputToConnect = OutputNode->GetInputWithVertexName(Output->GetName());
183   Если (!InputToConnect->Connect(*OutputToConnect))
185     Возвращает nullptr
190 Если (Builder.AudioOutputNames.IsEmpty())
192   Вызывает Builder.AddOutput("AudioOut", GetMetasoundDataTypeName<FAudioBuffer>())
196 Возвращает Builder.BuildGenerator(SampleRate, SamplesPerBlock)
```

<a id="sym-682374"></a>

## Metasound::Test::FNodeTestGraphBuilder::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 199 · function

```
bool Metasound::Test::FNodeTestGraphBuilder::ConnectNodes(const Frontend::FNodeHandle & LeftNode,const FName & OutputName,const Frontend::FNodeHandle & RightNode,const FName & InputName)
```

AST · строки 199–214

```
201 Если (!LeftNode->IsValid() || !RightNode->IsValid())
203   Возвращает false
206 Объявляет — FOutputHandle OutputToConnect = LeftNode->GetOutputWithVertexName(OutputName);
207 Объявляет — FInputHandle InputToConnect = RightNode->GetInputWithVertexName(InputName);
209 Если (!OutputToConnect->IsValid() || !InputToConnect->IsValid())
211   Возвращает false
213 Возвращает InputToConnect->Connect(*OutputToConnect)
```

<a id="sym-682375"></a>

## Metasound::Test::FNodeTestGraphBuilder::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 216 · function

```
bool Metasound::Test::FNodeTestGraphBuilder::ConnectNodes(const Frontend::FNodeHandle & LeftNode,const Frontend::FNodeHandle & RightNode,const FName & InputOutputName)
```

Возвращает результат ConnectNodes с аргументами LeftNode, InputOutputName, RightNode, InputOutputName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает ConnectNodes(LeftNode, InputOutputName, RightNode, InputOutputName)
```

<a id="sym-682376"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 221 · function

```
bool Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInputs(const Frontend::FNodeHandle & NodeHandle)
```

AST · строки 221–248

```
224 Перебор — for (FInputHandle Input : NodeHandle->GetInputs())
226   Если (Input->GetVertexAccessType() != EMetasoundFrontendVertexAccessType::Reference)
228     Переходит к следующей итерации — continue;
231   Объявляет — FNodeHandle InputNode = AddInput(Input->GetName(), Input->GetDataType(), Input->GetVertexAccessType());
233   Если (!InputNode->IsValid())
235     Возвращает false
238   Объявляет — FOutputHandle OutputToConnect = InputNode->GetOutputWithVertexName(Input->GetName());
239   Объявляет — FInputHandle InputToConnect = NodeHandle->GetInputWithVertexName(Input->GetName());
241   Если (!InputToConnect->Connect(*OutputToConnect))
243     Возвращает false
247 Возвращает true
```

<a id="sym-682377"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 250 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInput(const FNodeHandle & NodeToConnect,const FName & InputName,const FName & TypeName,const FName & NodeName) const
```

AST · строки 250–256

```
252 Объявляет — FName NameToUse = NodeName.IsNone() ? InputName : NodeName;
253 Объявляет — FNodeHandle InputNode = AddInput(NameToUse, TypeName);
254 Вызывает ConnectNodes(InputNode, NameToUse, NodeToConnect, InputName)
255 Возвращает InputNode
```

<a id="sym-682378"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/NodeTestGraphBuilder.cpp, строка 258 · function

```
FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceOutput(const FNodeHandle & NodeToConnect,const FName & OutputName,const FName & TypeName,const FName & NodeName)
```

AST · строки 258–264

```
260 Объявляет — FName NameToUse = NodeName.IsNone() ? OutputName : NodeName;
261 Объявляет — FNodeHandle OutputNode = AddOutput(NameToUse, TypeName);
262 Вызывает ConnectNodes(NodeToConnect, OutputName, OutputNode, NameToUse)
263 Возвращает OutputNode
```

<a id="sym-682379"></a>

## Metasound::Test::FNodeTestGraphBuilder::FNodeTestGraphBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 18 · prototype

```
UE_API Metasound::Test::FNodeTestGraphBuilder::FNodeTestGraphBuilder()
```

[Разбор связанной реализации](symbols-0683.md#sym-682366)

<a id="sym-682380"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddNode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 27 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddNode(const FNodeClassName & ClassName,int32 MajorVersion) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682367)

Комментарий исходника

```
Add a node to the graph 

@param ClassName		Class name of the node to add
@param MajorVersion	Major version of the node to add
@return				NodeHandle of the added node
```

<a id="sym-682381"></a>

## Metasound::Test::FNodeTestGraphBuilder::GetInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 35 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::GetInput(const FName & Name) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682368)

Комментарий исходника

```
Add an input node from the graph by name

@param Name			The name of the input node to get
@return				NodeHandle, which can be invalid if an input with the given name doesn't exist in the graph
```

<a id="sym-682382"></a>

## Metasound::Test::FNodeTestGraphBuilder::GetOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 43 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::GetOutput(const FName & Name) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682369)

Комментарий исходника

```
Add an output node from the graph by name

@param Name			The name of the output node to get
@return				NodeHandle, which can be invalid if an input with the given name doesn't exist in the graph
```

<a id="sym-682383"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 53 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddInput(const FName & InputName,const FName & TypeName,EMetasoundFrontendVertexAccessType AccessType=EMetasoundFrontendVertexAccessType::Reference) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682370)

Комментарий исходника

```
Add an input node from the graph by name, type, and access type

@param InputName		The name of the input node to add
@param TypeName		The type of the node to add (use: GetMetasoundDataTypeName<DataType>());
@param AccessType		Whether the node should be a Value, Reference, or Unset type
@return				NodeHandle of the added node, can be invalid if failed to add
```

<a id="sym-682384"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddConstructorInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 66 · function

```
Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddConstructorInput(const FName & InputName,const DataType & Value) const
```

AST · строки 66–77

```
68 Вызывает check(RootGraph->IsValid())
70 Объявляет — FMetasoundFrontendClassInput Input;
71 Записывает в Input.Name значение InputName
72 Записывает в Input.TypeName значение GetMetasoundDataTypeName<DataType>()
73 Записывает в Input.VertexID значение FGuid::NewGuid()
74 Записывает в Input.AccessType значение EMetasoundFrontendVertexAccessType::Value
75 Вызывает Input.InitDefault().Set(Value)
76 Возвращает RootGraph->AddInputVertex(Input)
```

<a id="sym-682385"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 86 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddOutput(const FName & OutputName,const FName & TypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682371)

Комментарий исходника

```
Add a data reference output node from the graph by name and type

@param InputName		The name of the output node to add
@param TypeName		The type for the node to reference
@return				NodeHandle of the added node, can be invalid if failed to add
```

<a id="sym-682386"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectConstructorInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 98 · function

```
Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddAndConnectConstructorInput(const Frontend::FNodeHandle & NodeToConnect,const FName & InputName,const DataType & Value,const FName & NodeName=NAME_None) const
```

AST · строки 98–104

```
100 Объявляет — FName NameToUse = NodeName.IsNone() ? InputName : NodeName;
101 Объявляет — Frontend::FNodeHandle InputNode = AddConstructorInput<DataType>(NameToUse, Value);
102 Вызывает ConnectNodes(InputNode, NameToUse, NodeToConnect, InputName)
103 Возвращает InputNode
```

<a id="sym-682387"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectConstructorInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 119 · function

```
Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddAndConnectConstructorInput(const Frontend::FNodeHandle & NodeToConnect,const FName & InputName,const LiteralDataType & Value,const FName & NodeName=NAME_None) const
```

AST · строки 119–141

```
125 Вызывает check(RootGraph->IsValid())
127 Объявляет — const FName NameToUse = NodeName.IsNone() ? InputName : NodeName;
129 Объявляет — FMetasoundFrontendClassInput Input;
130 Записывает в Input.Name значение NameToUse
131 Записывает в Input.TypeName значение GetMetasoundDataTypeName<InputDataType>()
132 Записывает в Input.VertexID значение FGuid::NewGuid()
133 Записывает в Input.AccessType значение EMetasoundFrontendVertexAccessType::Value
134 Вызывает Input.InitDefault().Set(Value)
136 Объявляет — Frontend::FNodeHandle InputNode = RootGraph->AddInputVertex(Input);
138 Вызывает ConnectNodes(InputNode, NameToUse, NodeToConnect, InputName)
140 Возвращает InputNode
```

<a id="sym-682388"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInputs

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 149 · prototype

```
UE_API bool Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInputs(const Frontend::FNodeHandle & NodeHandle)
```

[Разбор связанной реализации](symbols-0683.md#sym-682376)

Комментарий исходника

```
Adds data reference input nodes for each input on the NodeHandle and connects them to the inputs of the NodeHandle

@param NodeHandle		The node to connect the input reference nodes to
@return				whether all the nodes were successfully created and connected
```

<a id="sym-682389"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 160 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceInput(const Frontend::FNodeHandle & NodeToConnect,const FName & InputName,const FName & TypeName,const FName & NodeName=NAME_None) const
```

Комментарий исходника

```
Adds a data reference input node with InputName and connects it to the node's input with the same name

@param NodeToConnect	The node to connect the newly added constructor input node to
@param InputName		The name of the input pin to connect the node to, and the name to use for the new node.
@param TypeName		The type name of the data reference
@param NodeName		Optional name to use for the created data reference input node
@return				NodeHandle of the added node, can be invalid if failed to add
```

<a id="sym-682390"></a>

## Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceOutput

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 170 · prototype

```
UE_API Frontend::FNodeHandle Metasound::Test::FNodeTestGraphBuilder::AddAndConnectDataReferenceOutput(const Frontend::FNodeHandle & NodeToConnect,const FName & OutputName,const FName & TypeName,const FName & NodeName=NAME_None)
```

Комментарий исходника

```
Adds a data reference output node with OutputName and connects it to the node's output with the same name
	
@param NodeToConnect	The node to connect the newly added constructor input node to
@param InputName		The name of the output pin to connect the node to, and the name to use for the new node.
@param TypeName		The type name of the data reference
@param NodeName		Optoinal name to use for the created data reference output node
@return				NodeHandle of the added node, can be invalid if failed to add
```

<a id="sym-682391"></a>

## Metasound::Test::FNodeTestGraphBuilder::BuildGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 179 · prototype

```
UE_API TUniquePtr<FMetasoundGenerator> Metasound::Test::FNodeTestGraphBuilder::BuildGenerator(FSampleRate SampleRate=48000,int32 SamplesPerBlock=256) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682372)

Комментарий исходника

```
Call last to create a generator from the graph constructed using the other method. 

@param SampleRate			The Sample Rate the generator should render audio at
@param SamplesPerBlock	The number of samples to render per block
@return					A unique pointer to the Metasound Generator created
```

<a id="sym-682392"></a>

## Metasound::Test::FNodeTestGraphBuilder::MakeSingleNodeGraph

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 190 · prototype

```
UE_API TUniquePtr<FMetasoundGenerator> Metasound::Test::FNodeTestGraphBuilder::MakeSingleNodeGraph(const FNodeClassName & ClassName,int32 MajorVersion,FSampleRate SampleRate=48000,int32 SamplesPerBlock=256)
```

[Разбор связанной реализации](symbols-0683.md#sym-682373)

Комментарий исходника

```
Helper that will add a single node, wire up the node's inputs and outputs, and hand back the graph's operator 

@param ClassName			The class name of the node to add
@param MajorVersion		The version of the node to use
@param SampleRate			The sample rate the generator should render audio at
@param SamplesPerBlock	The number of samples to render per block
@return					A unique pointer to the Metasound Generator created
```

<a id="sym-682393"></a>

## Metasound::Test::FNodeTestGraphBuilder::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 205 · prototype

```
UE_API bool Metasound::Test::FNodeTestGraphBuilder::ConnectNodes(const Frontend::FNodeHandle & LeftNode,const FName & OutputName,const Frontend::FNodeHandle & RightNode,const FName & InputName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682374)

Комментарий исходника

```
Connects an Input (Left) Node's output with name OutputName to another (Right) node's input with name InputName 

@param LeftNode		The "left hand" side node to connect from
@param OutputName		The name of the output pin to connect from the left node
@param RightNode		The "right hand" side node to connect to
@param InputName		The name of the input pin to connect to the right node
@bool					true if able to connect the nodes (ie. all nodes were valid, all input/outputs were valid)
```

<a id="sym-682394"></a>

## Metasound::Test::FNodeTestGraphBuilder::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Public/NodeTestGraphBuilder.h, строка 215 · prototype

```
UE_API bool Metasound::Test::FNodeTestGraphBuilder::ConnectNodes(const Frontend::FNodeHandle & LeftNode,const Frontend::FNodeHandle & RightNode,const FName & InputOutputName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682375)

Комментарий исходника

```
Connects an Input (Left) Node's output with name OutputName to another (Right) node's input with name InputName

@param LeftNode			The "left hand" side node to connect from
@param RightNode			The "right hand" side node to connect to
@param InputOutputName	The name of the input pin to connect to the right node
@bool						true if able to connect the nodes (ie. all nodes were valid, all input/outputs were valid)
```

<a id="sym-682395"></a>

## Metasound::Frontend::FAnalyzerAddress::FAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 14 · function

```
Metasound::Frontend::FAnalyzerAddress::FAnalyzerAddress(const FString & InAddressString)
```

AST · строки 14–27

```
16 Объявляет — TArray<FString> Tokens;
17 Если (ensureAlwaysMsgf(InAddressString.ParseIntoArray(Tokens, METASOUND_ANALYZER_PATH_SEPARATOR) == 7, TEXT("Invalid Analyzer Address String Format")))
19   Записывает в InstanceID значение static_cast<uint64>(FCString::Atoi64(*Tokens[0]))
20   Записывает в NodeID значение FGuid(Tokens[1])
21   Записывает в OutputName значение *Tokens[2]
22   Записывает в DataType значение *Tokens[3]
23   Записывает в AnalyzerName значение *Tokens[4]
24   Записывает в AnalyzerInstanceID значение FGuid(Tokens[5])
25   Записывает в AnalyzerMemberName значение *Tokens[6]
```

<a id="sym-682396"></a>

## Metasound::Frontend::FAnalyzerAddress::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 29 · function

```
FName Metasound::Frontend::FAnalyzerAddress::GetAddressType() const
```

AST · строки 29–32

```
31 Возвращает "Analyzer"
```

<a id="sym-682397"></a>

## Metasound::Frontend::FAnalyzerAddress::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 34 · function

```
FName Metasound::Frontend::FAnalyzerAddress::GetDataType() const
```

AST · строки 34–37

```
36 Возвращает DataType
```

<a id="sym-682398"></a>

## Metasound::Frontend::FAnalyzerAddress::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 39 · function

```
TUniquePtr<FTransmissionAddress> Metasound::Frontend::FAnalyzerAddress::Clone() const
```

AST · строки 39–42

```
41 Возвращает TUniquePtr<FTransmissionAddress>(new FAnalyzerAddress(*this))
```

<a id="sym-682399"></a>

## Metasound::Frontend::FAnalyzerAddress::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 44 · function

```
uint32 Metasound::Frontend::FAnalyzerAddress::GetHash() const
```

AST · строки 44–54

```
46 Объявляет — uint32 AddressHash = HashCombineFast(AnalyzerInstanceID.A, GetTypeHashHelper(AnalyzerMemberName));
47 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(AnalyzerName))
48 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(DataType))
49 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(InstanceID))
50 Записывает в AddressHash значение HashCombineFast(AddressHash, NodeID.A)
51 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(OutputName))
53 Возвращает AddressHash
```

<a id="sym-682400"></a>

## Metasound::Frontend::FAnalyzerAddress::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 56 · function

```
bool Metasound::Frontend::FAnalyzerAddress::IsEqual(const FTransmissionAddress & InOther) const
```

AST · строки 56–71

```
58 Если (InOther.GetAddressType() != GetAddressType())
60   Возвращает false
63 Объявляет — const FAnalyzerAddress& OtherAddr = static_cast<const FAnalyzerAddress&>(InOther);
64 Возвращает OtherAddr.AnalyzerInstanceID == AnalyzerInstanceID && OtherAddr.AnalyzerMemberName == AnalyzerMemberName && OtherAddr.AnalyzerName == AnalyzerName && OtherAddr.DataType == DataType && OtherAddr.InstanceID == InstanceID && OtherAddr.NodeID == NodeID && OtherAddr.OutputName == OutputName
```

<a id="sym-682401"></a>

## Metasound::Frontend::FAnalyzerAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerAddress.cpp, строка 73 · function

```
FString Metasound::Frontend::FAnalyzerAddress::ToString() const
```

AST · строки 73–85

```
75 Возвращает FString::Join(TArray<FString> { *FString::Printf(TEXT("%lld"), InstanceID), *NodeID.ToString(), *OutputName.ToString(), *DataType.ToString(), *AnalyzerName.ToString(), *AnalyzerInstanceID.ToString(), *AnalyzerMemberName.ToString() }, METASOUND_ANALYZER_PATH_SEPARATOR)
```

<a id="sym-682402"></a>

## Metasound::Frontend::FVertexAnalyzerRegistry::RegisterAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerRegistry.cpp, строка 21 · function

```
void Metasound::Frontend::FVertexAnalyzerRegistry::RegisterAnalyzerFactory()
```

AST · строки 21–25

```
23 Объявляет — TUniquePtr<IVertexAnalyzerFactory> Factory(new TAnalyzerFactoryClass());
24 Вызывает AnalyzerFactoryRegistry.Emplace(TAnalyzerFactoryClass::GetAnalyzerName(), MoveTemp(Factory))
```

<a id="sym-682403"></a>

## Metasound::Frontend::FVertexAnalyzerRegistry::FVertexAnalyzerRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerRegistry.cpp, строка 27 · prototype

```
Metasound::Frontend::FVertexAnalyzerRegistry::FVertexAnalyzerRegistry()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682404"></a>

## Metasound::Frontend::FVertexAnalyzerRegistry::~FVertexAnalyzerRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerRegistry.cpp, строка 28 · prototype

```
Metasound::Frontend::FVertexAnalyzerRegistry::~FVertexAnalyzerRegistry()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682405"></a>

## Metasound::Frontend::FVertexAnalyzerRegistry::FindAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerRegistry.cpp, строка 30 · function

```
const IVertexAnalyzerFactory * Metasound::Frontend::FVertexAnalyzerRegistry::FindAnalyzerFactory(FName InAnalyzerName) const
```

AST · строки 30–41

```
32 Объявляет — const TUniquePtr<IVertexAnalyzerFactory>* Factory = AnalyzerFactoryRegistry.Find(InAnalyzerName);
33 Если (nullptr == Factory)
35   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find registered MetaSound Analyzer Factory with name '%ls'", *InAnalyzerName.ToString())
36   Возвращает nullptr
39 Вызывает check(Factory->IsValid())
40 Возвращает Factory->Get()
```

<a id="sym-682406"></a>

## Metasound::Frontend::FVertexAnalyzerRegistry::RegisterAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerRegistry.cpp, строка 43 · function

```
void Metasound::Frontend::FVertexAnalyzerRegistry::RegisterAnalyzerFactory(FName AnalyzerName,TUniquePtr<IVertexAnalyzerFactory> && Factory)
```

AST · строки 43–47

```
45 Вызывает check(!AnalyzerFactoryRegistry.Contains(AnalyzerName))
46 Вызывает AnalyzerFactoryRegistry.Emplace(AnalyzerName, MoveTemp(Factory))
```

<a id="sym-682407"></a>

## Metasound::Frontend::IVertexAnalyzerRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerRegistry.cpp, строка 50 · function

```
IVertexAnalyzerRegistry & Metasound::Frontend::IVertexAnalyzerRegistry::Get()
```

Границы Ctags · строки 50–54

```
52 Объявляет — static FVertexAnalyzerRegistry Registry;
53 Возвращает Registry
```

<a id="sym-682408"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::FMetasoundAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerView.cpp, строка 20 · function

```
Metasound::Frontend::FMetasoundAnalyzerView::FMetasoundAnalyzerView(FAnalyzerAddress && InAnalyzerAddress)
```

AST · строки 20–23

```
21 Инициализирует — : AnalyzerAddress(MoveTemp(InAnalyzerAddress))
22 Пустое тело функции.
```

<a id="sym-682409"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::BindToAllOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerView.cpp, строка 25 · function

```
void Metasound::Frontend::FMetasoundAnalyzerView::BindToAllOutputs(const FOperatorSettings & InOperatorSettings)
```

AST · строки 25–40

```
27 Объявляет — const IVertexAnalyzerFactory* Factory = IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(AnalyzerAddress.AnalyzerName);
28 Если (ensureMsgf(Factory, TEXT("Failed to bind AnalyzerView to all Analyzer outputs: Missing factory definition for analyzer with name '%s'"), *AnalyzerAddress.AnalyzerName.ToString()))
30   Перебор — for (const FAnalyzerOutput& Output : Factory->GetAnalyzerOutputs())
32     Объявляет — FAnalyzerAddress OutputAddress = AnalyzerAddress;
33     Записывает в OutputAddress.AnalyzerMemberName значение Output.Name
34     Записывает в OutputAddress.DataType значение Output.DataType
35     Объявляет — const FReceiverInitParams ReceiverParams { InOperatorSettings };
36     Объявляет — IReceiver* Receiver = FDataTransmissionCenter::Get().RegisterNewReceiver(OutputAddress, ReceiverParams).Release();
37     Вызывает OutputReceivers.Add({ Output.Name, TSharedPtr<IReceiver>(Receiver) })
```

<a id="sym-682410"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::UnbindOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerView.cpp, строка 42 · function

```
bool Metasound::Frontend::FMetasoundAnalyzerView::UnbindOutput(FName InOutputName)
```

AST · строки 42–45

```
44 Возвращает OutputReceivers.Remove(InOutputName) > 0
```

<a id="sym-682411"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::GetBoundOutputDescriptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendAnalyzerView.cpp, строка 47 · function

```
TArray<FMetasoundAnalyzerView::FBoundOutputDescription> Metasound::Frontend::FMetasoundAnalyzerView::GetBoundOutputDescriptions() const
```

AST · строки 47–62

```
49 Объявляет — TArray<FBoundOutputDescription> OutputDescriptions;
51 Перебор — for (auto& Receiver : OutputReceivers)
53   Если (!ensure(Receiver.Value.IsValid()))
55     Переходит к следующей итерации — continue;
58   Вызывает OutputDescriptions.Add({ Receiver.Key, Receiver.Value->GetDataType() })
61 Возвращает OutputDescriptions
```

<a id="sym-682412"></a>

## Metasound::Frontend::FGraphAnalyzer::FGraphAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzer.cpp, строка 15 · function

```
Metasound::Frontend::FGraphAnalyzer::FGraphAnalyzer(const FOperatorSettings & InSettings,uint64 InInstanceID,FNodeVertexDataReferenceMap && InReferences)
```

AST · строки 15–23

```
16 Инициализирует — : OperatorSettings(InSettings) , InstanceID(InInstanceID) , InternalDataReferences(MoveTemp(InReferences))
20 Объявляет — using namespace Frontend;
21 Объявляет — FGraphAnalyzerAddress GraphAddress(InstanceID);
22 Записывает в ActiveAnalyzerReceiver значение FDataTransmissionCenter::Get().RegisterNewReceiver(GraphAddress, FReceiverInitParams { InSettings })
```

<a id="sym-682413"></a>

## Metasound::Frontend::FGraphAnalyzer::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzer.cpp, строка 25 · function

```
void Metasound::Frontend::FGraphAnalyzer::Execute()
```

AST · строки 25–91

```
28 Объявляет — TSet<FAnalyzerAddress> ReceiverAddresses;
29 Объявляет — bool bUpdateReceivers = false;
30 Если (ActiveAnalyzerReceiver.IsValid())
32   Объявляет — TReceiver<TArray<FAnalyzerAddress>>& AnalyzerReceiver = ActiveAnalyzerReceiver->GetAs<TReceiver<TArray<FAnalyzerAddress>>>();
33   Если (AnalyzerReceiver.CanPop())
35     Записывает в bUpdateReceivers значение true
36     Объявляет — TArray<FAnalyzerAddress> AnalyzerAddresses;
37     Вызывает AnalyzerReceiver.Pop(AnalyzerAddresses)
38     Вызывает ReceiverAddresses.Append(AnalyzerAddresses)
43 Если (bUpdateReceivers)
45   Цикл — for (int32 i = Analyzers.Num() - 1; i >= 0; --i)
47     Объявляет — TUniquePtr<IVertexAnalyzer>& Analyzer = Analyzers[i];
48     Вызывает check(Analyzer.IsValid())
49     Объявляет — const FAnalyzerAddress& AnalyzerAddress = Analyzer->GetAnalyzerAddress();
50     Если (ReceiverAddresses.Contains(AnalyzerAddress))
53       Вызывает ReceiverAddresses.Remove(AnalyzerAddress)
56       Переходит к следующей итерации — continue;
59     Вызывает Analyzers.RemoveAtSwap(i, EAllowShrinking::No)
64 Если (bUpdateReceivers)
66   Перебор — for (const FAnalyzerAddress& AnalyzerAddress : ReceiverAddresses)
68     Объявляет — const FDataReferenceCollection* Collection = InternalDataReferences.Find(AnalyzerAddress.NodeID);
71     Если (Collection)
73       Если (const IVertexAnalyzerFactory* Factory = IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(AnalyzerAddress.AnalyzerName))
75         Если (const FAnyDataReference* DataRef = Collection->FindDataReference(AnalyzerAddress.OutputName))
77           Объявляет — FCreateAnalyzerParams Params{ AnalyzerAddress, OperatorSettings, *DataRef };
78           Объявляет — TUniquePtr<IVertexAnalyzer> NewAnalyzer = Factory->CreateAnalyzer(Params);
79           Вызывает Analyzers.Add(MoveTemp(NewAnalyzer))
87 Перебор — for (TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer : Analyzers)
89   Вызывает Analyzer->Execute()
```

<a id="sym-682414"></a>

## Metasound::Frontend::GraphAnalyzerViewPrivate::IterateOutputsSupportingAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 22 · function

```
void Metasound::Frontend::GraphAnalyzerViewPrivate::IterateOutputsSupportingAnalyzer(const FConstGraphHandle & GraphHandle,uint64 InInstanceID,FName InAnalyzerName,bool bInRequiresConnection,FIterateOutputFunctionRef InFunc)
```

AST · строки 22–53

```
24 Объявляет — const IVertexAnalyzerFactory* Factory = IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(InAnalyzerName);
25 Если (!Factory)
27   Завершает вызов без значения
30 Объявляет — const FName AnalyzerDataType = Factory->GetDataType();
31 Вызывает GraphHandle->IterateConstNodes([&](FConstNodeHandle NodeHandle) { if (NodeHandle->GetClassMetadata().GetType() != EMetasoundFrontendClassType::Output) { NodeHandle->IterateConstOutputs([&](FConstOutputHandle OutputHandle) { const bool bInclude = !bInRequiresConnection || (OutputHandle->IsConnected() && bInRequiresConnection); if (bInclude && OutputHandle->GetDataType() == AnalyzerDataType) { FAnalyzerAddress AnalyzerAddress; AnalyzerAddress.DataType = AnalyzerDataType; AnalyzerAddress.InstanceID = InInstanceID; AnalyzerAddress.NodeID = NodeHandle->GetID(); AnalyzerAddress.OutputName = OutputHandle->GetName(); AnalyzerAddress.AnalyzerName = InAnalyzerName; AnalyzerAddress.AnalyzerInstanceID = FGuid::NewGuid(); InFunc(OutputHandle, AnalyzerAddress); } }); } })
```

<a id="sym-682415"></a>

## Metasound::Frontend::GraphAnalyzerViewPrivate::IterateOutputsSupportingAnalyzer::__anone8bbbf980102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 32 · function

```
Metasound::Frontend::GraphAnalyzerViewPrivate::IterateOutputsSupportingAnalyzer::__anone8bbbf980102(FConstNodeHandle NodeHandle)
```

Лямбда AST · строки 32–52

```
31 Захват лямбды — [&]
33 Если (NodeHandle->GetClassMetadata().GetType() != EMetasoundFrontendClassType::Output)
35   Вызывает NodeHandle->IterateConstOutputs([&](FConstOutputHandle OutputHandle) { const bool bInclude = !bInRequiresConnection || (OutputHandle->IsConnected() && bInRequiresConnection); if (bInclude && OutputHandle->GetDataType() == AnalyzerDataType) { FAnalyzerAddress AnalyzerAddress; AnalyzerAddress.DataType = AnalyzerDataType; AnalyzerAddress.InstanceID = InInstanceID; AnalyzerAddress.NodeID = NodeHandle->GetID(); AnalyzerAddress.OutputName = OutputHandle->GetName(); AnalyzerAddress.AnalyzerName = InAnalyzerName; AnalyzerAddress.AnalyzerInstanceID = FGuid::NewGuid(); InFunc(OutputHandle, AnalyzerAddress); } })
```

<a id="sym-682416"></a>

## Metasound::Frontend::GraphAnalyzerViewPrivate::IterateOutputsSupportingAnalyzer::__anone8bbbf980102::__anone8bbbf980202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 36 · function

```
Metasound::Frontend::GraphAnalyzerViewPrivate::IterateOutputsSupportingAnalyzer::__anone8bbbf980102::__anone8bbbf980202(FConstOutputHandle OutputHandle)
```

Лямбда AST · строки 36–50

```
35 Захват лямбды — [&]
37 Объявляет — const bool bInclude = !bInRequiresConnection || (OutputHandle->IsConnected() && bInRequiresConnection);
38 Если (bInclude && OutputHandle->GetDataType() == AnalyzerDataType)
40   Объявляет — FAnalyzerAddress AnalyzerAddress;
41   Записывает в AnalyzerAddress.DataType значение AnalyzerDataType
42   Записывает в AnalyzerAddress.InstanceID значение InInstanceID
43   Записывает в AnalyzerAddress.NodeID значение NodeHandle->GetID()
44   Записывает в AnalyzerAddress.OutputName значение OutputHandle->GetName()
45   Записывает в AnalyzerAddress.AnalyzerName значение InAnalyzerName
46   Записывает в AnalyzerAddress.AnalyzerInstanceID значение FGuid::NewGuid()
48   Вызывает InFunc(OutputHandle, AnalyzerAddress)
```

<a id="sym-682417"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 56 · function

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView(const FMetasoundAssetBase & InAssetBase,uint64 InInstanceID,const FOperatorSettings & InOperatorSettings)
```

AST · строки 56–67

```
57 Инициализирует — : InstanceID(InInstanceID) , MetaSoundAsset(&InAssetBase) , OperatorSettings(InOperatorSettings)
62 Объявляет — const float DelayTimeInSeconds = 0.1f;
63 Объявляет — FSenderInitParams SenderParams { OperatorSettings, DelayTimeInSeconds };
65 Объявляет — const FGraphAnalyzerAddress AnalyzerAddress(InInstanceID);
66 Записывает в ActiveAnalyzerSender значение FDataTransmissionCenter::Get().RegisterNewSender(AnalyzerAddress, SenderParams)
```

<a id="sym-682418"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::~FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 69 · function

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::~FMetasoundGraphAnalyzerView()
```

AST · строки 69–82

```
76 Если (ActiveAnalyzerSender.IsValid())
78   Объявляет — const FGraphAnalyzerAddress AnalyzerAddress(InstanceID);
79   Вызывает ActiveAnalyzerSender.Reset()
80   Вызывает FDataTransmissionCenter::Get().UnregisterDataChannel(AnalyzerAddress)
```

<a id="sym-682419"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForAllSupportedOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 84 · function

```
void Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForAllSupportedOutputs(FName InAnalyzerName,bool bInRequiresConnection)
```

AST · строки 84–114

```
86 Объявляет — using namespace GraphAnalyzerViewPrivate;
88 Объявляет — FConstGraphHandle GraphHandle = GetMetaSoundAssetChecked().GetRootGraphHandle();
89 Объявляет — const IVertexAnalyzerFactory* Factory = IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(InAnalyzerName);
90 Если (!Factory)
92   Завершает вызов без значения
95 Вызывает IterateOutputsSupportingAnalyzer(GraphHandle, InstanceID, InAnalyzerName, bInRequiresConnection, [this, &Factory, &InAnalyzerName](FConstOutputHandle OutputHandle, const FAnalyzerAddress& AnalyzerAddress) { ActiveAnalyzers.Add(AnalyzerAddress); const TArray<FAnalyzerOutput>& AnalyzerOutputs = Factory->GetAnalyzerOutputs(); for (const FAnalyzerOutput& AnalyzerOutput : AnalyzerOutputs) { FAnalyzerAddress OutputReceiverAddress = AnalyzerAddress; OutputReceiverAddress.AnalyzerMemberName = AnalyzerOutput.Name; OutputReceiverAddress.DataType = AnalyzerOutput.DataType; FMetasoundGraphAnalyzerOutputKey OutputKey { AnalyzerAddress.NodeID, AnalyzerAddress.OutputName }; FMetasoundAnalyzerView NewView(MoveTemp(OutputReceiverAddress)); NewView.BindToAllOutputs(OperatorSettings); AnalyzerViews.FindOrAdd(OutputKey).Add(MoveTemp(NewView)); } })
113 Вызывает SendActiveAnalyzers()
```

<a id="sym-682420"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForAllSupportedOutputs::__anone8bbbf980302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 96 · function

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForAllSupportedOutputs::__anone8bbbf980302(FConstOutputHandle OutputHandle, const FAnalyzerAddress& AnalyzerAddress)
```

Лямбда AST · строки 96–111

```
95 Захват лямбды — [this, &Factory, &InAnalyzerName]
97 Вызывает ActiveAnalyzers.Add(AnalyzerAddress)
99 Объявляет — const TArray<FAnalyzerOutput>& AnalyzerOutputs = Factory->GetAnalyzerOutputs();
100 Перебор — for (const FAnalyzerOutput& AnalyzerOutput : AnalyzerOutputs)
102   Объявляет — FAnalyzerAddress OutputReceiverAddress = AnalyzerAddress;
103   Записывает в OutputReceiverAddress.AnalyzerMemberName значение AnalyzerOutput.Name
104   Записывает в OutputReceiverAddress.DataType значение AnalyzerOutput.DataType
106   Объявляет — FMetasoundGraphAnalyzerOutputKey OutputKey { AnalyzerAddress.NodeID, AnalyzerAddress.OutputName };
107   Объявляет — FMetasoundAnalyzerView NewView(MoveTemp(OutputReceiverAddress));
108   Вызывает NewView.BindToAllOutputs(OperatorSettings)
109   Вызывает AnalyzerViews.FindOrAdd(OutputKey).Add(MoveTemp(NewView))
```

<a id="sym-682421"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForSpecifiedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 116 · function

```
FGuid Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForSpecifiedOutput(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName,FName InAnalyzerMemberName)
```

AST · строки 116–150

```
118 Объявляет — const IVertexAnalyzerFactory* Factory = IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(InAnalyzerName);
119 Если (!Factory)
121   Возвращает {}
124 Объявляет — FAnalyzerAddress AnalyzerAddress;
125 Записывает в AnalyzerAddress.DataType значение Factory->GetDataType()
126 Записывает в AnalyzerAddress.InstanceID значение InstanceID
127 Записывает в AnalyzerAddress.NodeID значение InNodeID
128 Записывает в AnalyzerAddress.OutputName значение InOutputName
129 Записывает в AnalyzerAddress.AnalyzerName значение InAnalyzerName
130 Записывает в AnalyzerAddress.AnalyzerInstanceID значение FGuid::NewGuid()
131 Записывает в AnalyzerAddress.AnalyzerMemberName значение InAnalyzerMemberName
132 Вызывает ActiveAnalyzers.Add(AnalyzerAddress)
134 Объявляет — const TArray<FAnalyzerOutput>& AnalyzerOutputs = Factory->GetAnalyzerOutputs();
135 Перебор — for (const FAnalyzerOutput& AnalyzerOutput : AnalyzerOutputs)
137   Объявляет — FAnalyzerAddress OutputReceiverAddress = AnalyzerAddress;
138   Записывает в OutputReceiverAddress.AnalyzerMemberName значение AnalyzerOutput.Name
139   Записывает в OutputReceiverAddress.DataType значение AnalyzerOutput.DataType
141   Объявляет — FMetasoundGraphAnalyzerOutputKey OutputKey{ AnalyzerAddress.NodeID, AnalyzerAddress.OutputName };
142   Объявляет — FMetasoundAnalyzerView NewView(MoveTemp(OutputReceiverAddress));
143   Вызывает NewView.BindToAllOutputs(OperatorSettings)
144   Вызывает AnalyzerViews.FindOrAdd(OutputKey).Add(MoveTemp(NewView))
147 Вызывает SendActiveAnalyzers()
149 Возвращает AnalyzerAddress.AnalyzerInstanceID
```

<a id="sym-682422"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 152 · function

```
TArray<FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews(FName InAnalyzerName)
```

AST · строки 152–168

```
154 Объявляет — TArray<FMetasoundAnalyzerView*> ViewsToReturn;
156 Перебор — for (TPair<FMetasoundGraphAnalyzerOutputKey, TArray<FMetasoundAnalyzerView>>& Pair : AnalyzerViews)
158   Перебор — for (FMetasoundAnalyzerView& View : Pair.Value)
160     Если (View.AnalyzerAddress.AnalyzerName == InAnalyzerName)
162       Вызывает ViewsToReturn.Add(&View)
167 Возвращает ViewsToReturn
```

<a id="sym-682423"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 170 · function

```
TArray<const FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews(FName InAnalyzerName) const
```

AST · строки 170–186

```
172 Объявляет — TArray<const FMetasoundAnalyzerView*> ViewsToReturn;
174 Перебор — for (const TPair<FMetasoundGraphAnalyzerOutputKey, TArray<FMetasoundAnalyzerView>>& Pair : AnalyzerViews)
176   Перебор — for (const FMetasoundAnalyzerView& View : Pair.Value)
178     Если (View.AnalyzerAddress.AnalyzerName == InAnalyzerName)
180       Вызывает ViewsToReturn.Add(&View)
185 Возвращает ViewsToReturn
```

<a id="sym-682424"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 188 · function

```
TArray<FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput(const FGuid & InNodeID,FName InOutputName,FName InAnalyzerName)
```

AST · строки 188–205

```
190 Объявляет — TArray<FMetasoundAnalyzerView*> ViewsToReturn;
192 Объявляет — const FMetasoundGraphAnalyzerOutputKey OutputKey { InNodeID, InOutputName };
193 Если (TArray<FMetasoundAnalyzerView>* OutputAnalyzerViews = AnalyzerViews.Find(OutputKey))
195   Перебор — for (FMetasoundAnalyzerView& View : *OutputAnalyzerViews)
197     Если (View.AnalyzerAddress.AnalyzerName == InAnalyzerName)
199       Вызывает ViewsToReturn.Add(&View)
204 Возвращает ViewsToReturn
```

<a id="sym-682425"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 207 · function

```
TArray<const FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput(const FGuid & InNodeID,FName InOutputName,FName InAnalyzerName) const
```

AST · строки 207–224

```
209 Объявляет — TArray<const FMetasoundAnalyzerView*> ViewsToReturn;
211 Объявляет — const FMetasoundGraphAnalyzerOutputKey OutputKey { InNodeID, InOutputName };
212 Если (const TArray<FMetasoundAnalyzerView>* OutputAnalyzerViews = AnalyzerViews.Find(OutputKey))
214   Перебор — for (const FMetasoundAnalyzerView& View : *OutputAnalyzerViews)
216     Если (View.AnalyzerAddress.AnalyzerName == InAnalyzerName)
218       Вызывает ViewsToReturn.Add(&View)
223 Возвращает ViewsToReturn
```

<a id="sym-682426"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerForAllSupportedOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 226 · function

```
void Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerForAllSupportedOutputs(FName InAnalyzerName)
```

AST · строки 226–259

```
228 Объявляет — TArray<FMetasoundGraphAnalyzerOutputKey> OutputsToRemove;
229 Перебор — for (TPair<FMetasoundGraphAnalyzerOutputKey, TArray<FMetasoundAnalyzerView>>& AnalyzerPair : AnalyzerViews)
231   Объявляет — TArray<FMetasoundAnalyzerView>& Views = AnalyzerPair.Value;
232   Вызывает Views.RemoveAll([InAnalyzerName](const FMetasoundAnalyzerView& View) { return View.AnalyzerAddress.AnalyzerName == InAnalyzerName; })
237   Если (Views.IsEmpty())
239     Вызывает OutputsToRemove.Add(AnalyzerPair.Key)
243 Перебор — for (const FMetasoundGraphAnalyzerOutputKey& Key : OutputsToRemove)
245   Вызывает AnalyzerViews.Remove(Key)
248 Объявляет — TArray<FAnalyzerAddress> AnalyzerAddresses = ActiveAnalyzers.Array();
249 Перебор — for (const FAnalyzerAddress& AnalyzerAddress : AnalyzerAddresses)
251   Если (AnalyzerAddress.AnalyzerName == InAnalyzerName)
253     Вызывает ActiveAnalyzers.Remove(AnalyzerAddress)
254     Выходит из ближайшего цикла или switch — break;
258 Вызывает SendActiveAnalyzers()
```

<a id="sym-682427"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerForAllSupportedOutputs::__anone8bbbf980402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 233 · function

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerForAllSupportedOutputs::__anone8bbbf980402(const FMetasoundAnalyzerView& View)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [InAnalyzerName]
234 Возвращает View.AnalyzerAddress.AnalyzerName == InAnalyzerName
```

<a id="sym-682428"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerInstance

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 261 · function

```
void Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerInstance(FName InAnalyzerName,const FGuid & InAnalyzerInstanceID)
```

AST · строки 261–294

```
263 Объявляет — TArray<FMetasoundGraphAnalyzerOutputKey> OutputsToRemove;
264 Перебор — for (TPair<FMetasoundGraphAnalyzerOutputKey, TArray<FMetasoundAnalyzerView>>& AnalyzerPair : AnalyzerViews)
266   Объявляет — TArray<FMetasoundAnalyzerView>& Views = AnalyzerPair.Value;
267   Вызывает Views.RemoveAll([InAnalyzerName, InAnalyzerInstanceID](const FMetasoundAnalyzerView& View) { return View.AnalyzerAddress.AnalyzerName == InAnalyzerName && View.AnalyzerAddress.AnalyzerInstanceID == InAnalyzerInstanceID; })
272   Если (Views.IsEmpty())
274     Вызывает OutputsToRemove.Add(AnalyzerPair.Key)
278 Перебор — for (const FMetasoundGraphAnalyzerOutputKey& Key : OutputsToRemove)
280   Вызывает AnalyzerViews.Remove(Key)
283 Объявляет — TArray<FAnalyzerAddress> AnalyzerAddresses = ActiveAnalyzers.Array();
284 Перебор — for (const FAnalyzerAddress& AnalyzerAddress : AnalyzerAddresses)
286   Если (AnalyzerAddress.AnalyzerName == InAnalyzerName && AnalyzerAddress.AnalyzerInstanceID == InAnalyzerInstanceID)
288     Вызывает ActiveAnalyzers.Remove(AnalyzerAddress)
289     Выходит из ближайшего цикла или switch — break;
293 Вызывает SendActiveAnalyzers()
```

<a id="sym-682429"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerInstance::__anone8bbbf980502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 268 · function

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerInstance::__anone8bbbf980502(const FMetasoundAnalyzerView& View)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [InAnalyzerName, InAnalyzerInstanceID]
269 Возвращает View.AnalyzerAddress.AnalyzerName == InAnalyzerName && View.AnalyzerAddress.AnalyzerInstanceID == InAnalyzerInstanceID
```

<a id="sym-682430"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::HasAnalyzerInstance

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 296 · function

```
bool Metasound::Frontend::FMetasoundGraphAnalyzerView::HasAnalyzerInstance(FName InAnalyzerName,const FGuid & InAnalyzerInstanceID) const
```

AST · строки 296–307

```
298 Перебор — for (const FAnalyzerAddress& AnalyzerAddress : ActiveAnalyzers)
300   Если (AnalyzerAddress.AnalyzerName == InAnalyzerName && AnalyzerAddress.AnalyzerInstanceID == InAnalyzerInstanceID)
302     Возвращает true
306 Возвращает false
```

<a id="sym-682431"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetMetaSoundAssetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 309 · function

```
const FMetasoundAssetBase & Metasound::Frontend::FMetasoundGraphAnalyzerView::GetMetaSoundAssetChecked() const
```

Границы Ctags · строки 309–313

```
311 Вызывает check(MetaSoundAsset)
312 Возвращает *MetaSoundAsset
```

<a id="sym-682432"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::SendActiveAnalyzers

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 315 · function

```
void Metasound::Frontend::FMetasoundGraphAnalyzerView::SendActiveAnalyzers()
```

AST · строки 315–320

```
317 Объявляет — TArray<FString> ActiveAnalyzerStrings;
318 Вызывает Algo::Transform(ActiveAnalyzers, ActiveAnalyzerStrings, [](const FAnalyzerAddress& Address) { return Address.ToString(); })
319 Вызывает ActiveAnalyzerSender->PushLiteral(MoveTemp(ActiveAnalyzerStrings))
```

<a id="sym-682433"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::SendActiveAnalyzers::__anone8bbbf980602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendGraphAnalyzerView.cpp, строка 318 · function

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::SendActiveAnalyzers::__anone8bbbf980602(const FAnalyzerAddress& Address)
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — []
318 Возвращает Address.ToString()
```

<a id="sym-682434"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.cpp, строка 13 · function

```
const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerAudioBuffer::FOutputs::GetValue()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FAnalyzerOutput Value = { "AudioBuffer", GetMetasoundDataTypeName<FAudioBuffer>() };
16 Возвращает Value
```

<a id="sym-682435"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.cpp, строка 19 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetAnalyzerName()
```

Границы Ctags · строки 19–22

```
21 Объявляет — static const FName AnalyzerName = "UE.Audio.AudioBuffer";
21 Возвращает AnalyzerName
```

<a id="sym-682436"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.cpp, строка 24 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetDataType()
```

Границы Ctags · строки 24–27

```
26 Возвращает GetMetasoundDataTypeName<FAudioBuffer>()
```

<a id="sym-682437"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::FVertexAnalyzerAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.cpp, строка 29 · function

```
Metasound::Frontend::FVertexAnalyzerAudioBuffer::FVertexAnalyzerAudioBuffer(const FCreateAnalyzerParams & InParams)
```

AST · строки 29–34

```
30 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , AudioBuffer(TDataWriteReference<FAudioBuffer>::CreateNew())
33 Вызывает FVertexAnalyzerBase::BindOutputData<FAudioBuffer>(FOutputs::GetValue().Name, InParams.OperatorSettings, FAudioBufferReadRef(AudioBuffer))
```

<a id="sym-682438"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.cpp, строка 36 · function

```
void Metasound::Frontend::FVertexAnalyzerAudioBuffer::Execute()
```

AST · строки 36–40

```
38 Записывает в *AudioBuffer значение GetVertexData<FAudioBuffer>()
39 Вызывает MarkOutputDirty()
```

<a id="sym-682439"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.cpp, строка 15 · function

```
const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FOutputs::GetValue()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FAnalyzerOutput Value = { "EnvelopeValue", GetMetasoundDataTypeName<float>() };
18 Возвращает Value
```

<a id="sym-682440"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.cpp, строка 21 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetAnalyzerName()
```

Границы Ctags · строки 21–24

```
23 Объявляет — static const FName AnalyzerName = "UE.Audio.EnvelopeFollower";
23 Возвращает AnalyzerName
```

<a id="sym-682441"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.cpp, строка 26 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetDataType()
```

Границы Ctags · строки 26–29

```
28 Возвращает GetMetasoundDataTypeName<FAudioBuffer>()
```

<a id="sym-682442"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FVertexAnalyzerEnvelopeFollower

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.cpp, строка 31 · function

```
Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FVertexAnalyzerEnvelopeFollower(const FCreateAnalyzerParams & InParams)
```

AST · строки 31–44

```
32 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , EnvelopeValue(TDataWriteReference<float>::CreateNew())
35 Объявляет — Audio::FEnvelopeFollowerInitParams Params;
36 Записывает в Params.Mode значение Audio::EPeakMode::RootMeanSquared
37 Записывает в Params.SampleRate значение InParams.OperatorSettings.GetSampleRate()
38 Записывает в Params.NumChannels значение 1
39 Записывает в Params.AttackTimeMsec значение 10
40 Записывает в Params.ReleaseTimeMsec значение 10
41 Вызывает EnvelopeFollower.Init(Params)
43 Вызывает FVertexAnalyzerBase::BindOutputData<float>(FOutputs::GetValue().Name, InParams.OperatorSettings, TDataReadReference<float>(EnvelopeValue))
```

<a id="sym-682443"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.cpp, строка 46 · function

```
void Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::Execute()
```

AST · строки 46–55

```
48 Объявляет — const FAudioBuffer& AudioBuffer = GetVertexData<FAudioBuffer>();
49 Вызывает EnvelopeFollower.ProcessAudio(AudioBuffer.GetData(), AudioBuffer.Num())
51 Вызывает check(EnvelopeFollower.GetEnvelopeValues().Num() == 1)
52 Записывает в *EnvelopeValue значение EnvelopeFollower.GetEnvelopeValues().Last()
54 Вызывает MarkOutputDirty()
```

<a id="sym-682444"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.cpp, строка 15 · function

```
const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerTriggerDensity::FOutputs::GetValue()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static const FAnalyzerOutput Value = { "TriggerDensity", GetMetasoundDataTypeName<float>() };
18 Возвращает Value
```

<a id="sym-682445"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.cpp, строка 21 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetAnalyzerName()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FName AnalyzerName = "UE.Trigger.Density";
24 Возвращает AnalyzerName
```

<a id="sym-682446"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.cpp, строка 27 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetDataType()
```

Границы Ctags · строки 27–30

```
29 Возвращает GetMetasoundDataTypeName<FTrigger>()
```

<a id="sym-682447"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::FVertexAnalyzerTriggerDensity

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.cpp, строка 32 · function

```
Metasound::Frontend::FVertexAnalyzerTriggerDensity::FVertexAnalyzerTriggerDensity(const FCreateAnalyzerParams & InParams)
```

AST · строки 32–46

```
33 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , EnvelopeValue(TDataWriteReference<float>::CreateNew()) , NumFramesPerBlock(InParams.OperatorSettings.GetNumFramesPerBlock())
37 Объявляет — Audio::FEnvelopeFollowerInitParams Params;
38 Записывает в Params.Mode значение Audio::EPeakMode::Peak
39 Записывает в Params.SampleRate значение InParams.OperatorSettings.GetSampleRate()
40 Записывает в Params.NumChannels значение 1
41 Записывает в Params.AttackTimeMsec значение 0
42 Записывает в Params.ReleaseTimeMsec значение 120
43 Вызывает EnvelopeFollower.Init(Params)
45 Вызывает FVertexAnalyzerBase::BindOutputData<float>(FOutputs::GetValue().Name, InParams.OperatorSettings, TDataReadReference<float>(EnvelopeValue))
```

<a id="sym-682448"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::~FVertexAnalyzerTriggerDensity

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.cpp, строка 48 · prototype

```
Metasound::Frontend::FVertexAnalyzerTriggerDensity::~FVertexAnalyzerTriggerDensity()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682449"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.cpp, строка 50 · function

```
void Metasound::Frontend::FVertexAnalyzerTriggerDensity::Execute()
```

AST · строки 50–72

```
52 Объявляет — const FTrigger& Trigger = GetVertexData<FTrigger>();
54 Вызывает ScratchBuffer.Reset()
55 Вызывает ScratchBuffer.AddZeroed(NumFramesPerBlock)
56 Цикл — for (int32 i = 0; i < Trigger.Num(); ++i)
58   Объявляет — const int32 TriggerIndex = Trigger[i];
60   Если (TriggerIndex < ScratchBuffer.Num())
62     Записывает в ScratchBuffer[TriggerIndex] значение 1.0f
66 Вызывает EnvelopeFollower.ProcessAudio(ScratchBuffer.GetData(), ScratchBuffer.Num())
68 Вызывает check(EnvelopeFollower.GetEnvelopeValues().Num() == 1)
69 Записывает в *EnvelopeValue значение EnvelopeFollower.GetEnvelopeValues().Last()
71 Вызывает MarkOutputDirty()
```

<a id="sym-682450"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 9 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetAnalyzerName()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static const FName AnalyzerName = "UE.Trigger.ToTime";
12 Возвращает AnalyzerName
```

<a id="sym-682451"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 15 · function

```
const FName & Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetDataType()
```

Границы Ctags · строки 15–18

```
17 Возвращает GetMetasoundDataTypeName<FTrigger>()
```

<a id="sym-682452"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 20 · function

```
const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerTriggerToTime::FOutputs::GetValue()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FAnalyzerOutput Value = { "LastTriggerTime", GetMetasoundDataTypeName<FTime>() };
23 Возвращает Value
```

<a id="sym-682453"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 26 · function

```
const TArray<FAnalyzerOutput> & Metasound::Frontend::FVertexAnalyzerTriggerToTime::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const TArray<FAnalyzerOutput> Outputs { FOutputs::GetValue() };
29 Возвращает Outputs
```

<a id="sym-682454"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::FVertexAnalyzerTriggerToTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 32 · function

```
Metasound::Frontend::FVertexAnalyzerTriggerToTime::FVertexAnalyzerTriggerToTime(const FCreateAnalyzerParams & InParams)
```

AST · строки 32–40

```
33 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , SampleRate(InParams.OperatorSettings.GetSampleRate()) , FramesPerBlock(InParams.OperatorSettings.GetNumFramesPerBlock()) , SecondsPerBlock(static_cast<double>(FramesPerBlock) / SampleRate) , LastTriggerTime(TDataWriteReference<FTime>::CreateNew())
39 Вызывает BindOutputData(FOutputs::GetValue().Name, InParams.OperatorSettings, TDataReadReference{ LastTriggerTime })
```

<a id="sym-682455"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 42 · function

```
void Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute()
```

AST · строки 42–56

```
44 Объявляет — const FTrigger& Triggers = GetVertexData<FTrigger>();
46 Вызывает Triggers.ExecuteBlock( [](int32, int32) {}, [this](const int32 TriggerFrame, int32) { const double OffsetSeconds = static_cast<double>(TriggerFrame) / SampleRate; *LastTriggerTime = FTime::FromSeconds(OffsetSeconds + BlockStartTime); MarkOutputDirty(); })
55 Обновляет BlockStartTime операцией += с SecondsPerBlock
```

<a id="sym-682456"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute::__anon4cfcb9cf0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 47 · function

```
Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute::__anon4cfcb9cf0102(int32, int32)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Пустое тело функции.
```

<a id="sym-682457"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute::__anon4cfcb9cf0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.cpp, строка 49 · function

```
Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute::__anon4cfcb9cf0202(const int32 TriggerFrame, int32)
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [this]
50 Объявляет — const double OffsetSeconds = static_cast<double>(TriggerFrame) / SampleRate;
51 Записывает в *LastTriggerTime значение FTime::FromSeconds(OffsetSeconds + BlockStartTime)
52 Вызывает MarkOutputDirty()
```

<a id="sym-682458"></a>

## FMetaSoundFrontendDocumentTemplate::ConfigureDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 14 · function

```
bool FMetaSoundFrontendDocumentTemplate::ConfigureDocument(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 14–34

```
16 Объявляет — using namespace Metasound::Frontend;
18 Объявляет — TSharedRef<FDocumentModifyDelegates> ModifyDelegates = MakeShared<FDocumentModifyDelegates>(OutBuilder.GetDocumentDelegates());
19 Вызывает OutBuilder.ClearDocument(ModifyDelegates)
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Вызывает OutBuilder.SetIsGraphEditable(false)
28 Объявляет — TArray<FMetasoundFrontendVersion> InitVersions = ISearchEngine::Get().FindUClassDefaultInterfaceVersions(OutBuilder.GetBuilderClassPath());
29 Объявляет — FModifyInterfaceOptions Options({ }, MoveTemp(InitVersions));
30 Объявляет — const bool bInterfacesModified = OutBuilder.ModifyInterfaces(MoveTemp(Options));
31 Вызывает ensureMsgf(bInterfacesModified, TEXT("Failed to apply default interfaces when configuring default MetaSound template"))
33 Возвращает true
```

<a id="sym-682459"></a>

## FMetaSoundFrontendDocumentTemplate::GetPropertyChangedDelegate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 37 · function

```
Metasound::Frontend::FOnConfigPropertyChangedDelegate & FMetaSoundFrontendDocumentTemplate::GetPropertyChangedDelegate() const
```

Границы Ctags · строки 37–40

```
39 Возвращает PropertyChangedDelegate
```

<a id="sym-682460"></a>

## FMetaSoundFrontendDocumentTemplate::FEditorOptions::GetDefaultOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 42 · function

```
const FMetaSoundFrontendDocumentTemplate::FEditorOptions & FMetaSoundFrontendDocumentTemplate::FEditorOptions::GetDefaultOptions()
```

Границы Ctags · строки 42–46

```
44 Объявляет — static const FEditorOptions Default;
45 Возвращает Default
```

<a id="sym-682461"></a>

## FMetaSoundFrontendDocumentTemplate::GetEditorOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 48 · function

```
const FMetaSoundFrontendDocumentTemplate::FEditorOptions & FMetaSoundFrontendDocumentTemplate::GetEditorOptions() const
```

Возвращает результат FEditorOptions::GetDefaultOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–51

```
50 Возвращает FEditorOptions::GetDefaultOptions()
```

<a id="sym-682462"></a>

## FMetaSoundFrontendDocumentTemplate::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 53 · function

```
EDataValidationResult FMetaSoundFrontendDocumentTemplate::IsDataValid(const FMetaSoundFrontendDocumentBuilder & Builder,FDataValidationContext & InOutContext) const
```

AST · строки 53–56

```
55 Возвращает EDataValidationResult::Valid
```

<a id="sym-682463"></a>

## FMetaSoundFrontendDocumentTemplate::OnAssetInitialized

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 58 · function

```
void FMetaSoundFrontendDocumentTemplate::OnAssetInitialized(TArray<UObject * > SelectedObjects,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-682464"></a>

## FMetaSoundFrontendDocumentTemplate::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendDocumentTemplate.cpp, строка 62 · function

```
void FMetaSoundFrontendDocumentTemplate::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Передаёт управление PropertyChangedDelegate.Broadcast с аргументами InEvent. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает PropertyChangedDelegate.Broadcast(InEvent)
```

<a id="sym-682465"></a>

## Metasound::Frontend::PresetDocTemplatePrivate::BroadcastInputInheritanceUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 36 · function

```
void Metasound::Frontend::PresetDocTemplatePrivate::BroadcastInputInheritanceUpdated(const FMetaSoundFrontendDocumentBuilder & Builder,const FGuid & InNodeID)
```

AST · строки 36–42

```
38 Объявляет — auto IsNode = [&InNodeID](const FMetasoundFrontendClassInput& Input) { return Input.NodeID == InNodeID; };
39 Объявляет — const int32 Index = Builder.GetConstDocumentChecked().RootGraph.GetDefaultInterface().Inputs.IndexOfByPredicate(IsNode);
40 Вызывает const_cast<FMetaSoundFrontendDocumentBuilder&>(Builder).GetDocumentDelegates() .InterfaceDelegates.OnInputInheritsDefaultChanged.Broadcast(Index)
```

<a id="sym-682466"></a>

## Metasound::Frontend::PresetDocTemplatePrivate::BroadcastInputInheritanceUpdated::__anon5c6bcb3e0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 38 · function

```
Metasound::Frontend::PresetDocTemplatePrivate::BroadcastInputInheritanceUpdated::__anon5c6bcb3e0102(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [&InNodeID]
38 Возвращает Input.NodeID == InNodeID
```

<a id="sym-682467"></a>

## Metasound::Frontend::PresetDocTemplatePrivate::IsInheritableInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 44 · function

```
bool Metasound::Frontend::PresetDocTemplatePrivate::IsInheritableInputNode(const FMetaSoundFrontendDocumentBuilder & Builder,const FGuid & NodeID)
```

AST · строки 44–81

```
46 Объявляет — const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID);
47 Если (!Node)
49   Возвращает false
52 Объявляет — const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID);
53 Если (!Class)
55   Возвращает false
58 Если (Class->Metadata.GetType() != EMetasoundFrontendClassType::Input)
60   Возвращает false
63 Объявляет — const FMetasoundFrontendClassInput* Input = Builder.FindGraphInput(Node->Name);
64 Если (!Input)
66   Возвращает false
69 Объявляет — auto IsDefaultConstructed = [](const FMetasoundFrontendClassInputDefault& Default) { return Default.Literal.GetType() == EMetasoundFrontendLiteralType::None; };
70 Если (Algo::AnyOf(Input->GetDefaults(), IsDefaultConstructed))
72   Возвращает false
75 Если (Input->TypeName == GetMetasoundDataTypeName<FTrigger>())
77   Возвращает false
80 Возвращает true
```

<a id="sym-682468"></a>

## Metasound::Frontend::PresetDocTemplatePrivate::IsInheritableInputNode::__anon5c6bcb3e0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 69 · function

```
Metasound::Frontend::PresetDocTemplatePrivate::IsInheritableInputNode::__anon5c6bcb3e0202(const FMetasoundFrontendClassInputDefault& Default)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Возвращает Default.Literal.GetType() == EMetasoundFrontendLiteralType::None
```

<a id="sym-682469"></a>

## FMetaSoundFrontendPresetTemplate::ConfigureDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 86 · function

```
bool FMetaSoundFrontendPresetTemplate::ConfigureDocument(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 86–123

```
88 Объявляет — using namespace Metasound::Frontend;
90 Если (UObject* RefObject = Parent.GetObject())
92   Если (RefObject->IsA(&OutBuilder.GetConstDocumentInterfaceChecked().GetBaseMetaSoundUClass()))
94     Объявляет — const FMetaSoundFrontendDocumentBuilder& ParentBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Parent);
97     Если (bEnforcePresetParentReferenceable)
99       Объявляет — const EMetasoundFrontendClassAccessFlags ParentAccessFlags = ParentBuilder.GetConstDocumentChecked().RootGraph.Metadata.GetAccessFlags();
100       Если (!EnumHasAnyFlags(ParentAccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
102         Вызывает UE_LOGF(LogMetaSound, Warning, "Preset '%ls' configuration failed: parent class '%ls' lacks the '%ls' access flag.", *OutBuilder.GetDebugName(), *RefObject->GetName(), *LexToString(EMetasoundFrontendClassAccessFlags::Referenceable))
107         Возвращает Super::ConfigureDocument(OutBuilder)
111     Вызывает OutBuilder.SetIsGraphEditable(false)
114     Объявляет — FRebuildPresetRootGraph RebuildPresetRootGraph(ParentBuilder);
115     Возвращает RebuildPresetRootGraph.Transform(OutBuilder)
122 Возвращает Super::ConfigureDocument(OutBuilder)
```

<a id="sym-682470"></a>

## FMetaSoundFrontendPresetTemplate::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 125 · function

```
EDataValidationResult FMetaSoundFrontendPresetTemplate::IsDataValid(const FMetaSoundFrontendDocumentBuilder & Builder,FDataValidationContext & InOutContext) const
```

AST · строки 125–166

```
127 Объявляет — using namespace Metasound::Frontend;
129 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
130 Если (UObject* RefObject = Parent.GetObject())
132   Если (!RefObject->IsA(&Builder.GetConstDocumentInterfaceChecked().GetBaseMetaSoundUClass()))
134     Записывает в Result значение EDataValidationResult::Invalid
135     Вызывает InOutContext.AddError(FText::Format(LOCTEXT("MetaSoundPreset_InvalidReferenceTypeFormat", "The referenced node type must match the base MetaSound class when converting " "builder '{0}' to a preset (ex. source preset must reference another source)"), FText::FromString(Builder.GetDebugName()) ))
142   Иначе
142     Если (bEnforcePresetParentReferenceable)
144       Если (const IMetaSoundDocumentInterface* ParentDocInterface = Cast<IMetaSoundDocumentInterface>(RefObject))
146         Объявляет — const EMetasoundFrontendClassAccessFlags ParentAccessFlags = ParentDocInterface->GetConstDocument().RootGraph.Metadata.GetAccessFlags();
147         Если (!EnumHasAnyFlags(ParentAccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
149           Записывает в Result значение EDataValidationResult::Invalid
150           Вызывает InOutContext.AddError(FText::Format( LOCTEXT("MetaSoundPreset_ParentNotReferenceableFormat", "Preset '{0}' references parent '{1}' whose class lacks the Referenceable access flag."), FText::FromString(Builder.GetDebugName()), FText::FromString(RefObject->GetName())))
159 Иначе
161   Записывает в Result значение EDataValidationResult::Invalid
162   Вызывает InOutContext.AddError(FText::Format(LOCTEXT("MetaSoundPreset_ReferenceUnsetFormat", "Preset '%s' generation failed: Referenced class not set."), FText::FromString(Builder.GetDebugName())))
165 Возвращает Result
```

<a id="sym-682471"></a>

## FMetaSoundFrontendPresetTemplate::ConstructVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 169 · function

```
TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata> FMetaSoundFrontendPresetTemplate::ConstructVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex) const
```

AST · строки 169–180

```
171 Объявляет — using namespace Metasound::Frontend;
174 Если (PresetDocTemplatePrivate::IsInheritableInputNode(Builder, InVertex.NodeID))
176   Возвращает TInstancedStruct<FPresetVertexMetadata>::Make()
179 Возвращает { }
```

<a id="sym-682472"></a>

## FMetaSoundFrontendPresetTemplate::GetEditorOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 183 · function

```
const FMetaSoundFrontendDocumentTemplate::FEditorOptions & FMetaSoundFrontendPresetTemplate::GetEditorOptions() const
```

Границы Ctags · строки 183–191

```
185 Объявляет — static const FEditorOptions PresetOptions { .bMemberEditingEnabled = true, .bGraphEditorVisible = true };
190 Возвращает PresetOptions
```

<a id="sym-682473"></a>

## FMetaSoundFrontendPresetTemplate::OnAssetInitialized

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 193 · function

```
void FMetaSoundFrontendPresetTemplate::OnAssetInitialized(TArray<UObject * > SelectedObjects,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 193–217

```
195 Объявляет — using namespace Metasound::Frontend;
197 Перебор — for (UObject* SelectedObject : SelectedObjects)
199   Если (SelectedObject)
201     Если (&OutBuilder.GetConstDocumentInterfaceChecked().GetBaseMetaSoundUClass() == SelectedObject->GetClass())
203       Записывает в Parent значение SelectedObject
205       Если (FMetasoundAssetBase* ParentAsset = IMetaSoundAssetManager::GetChecked().GetAsAsset(*SelectedObject))
207         Объявляет — const bool bCanExecute = Metasound::CanEverExecuteGraph();
208         Если (bCanExecute)
210           Вызывает ParentAsset->UpdateAndRegisterForExecution(IMetaSoundAssetManager::GetChecked().GetRegistrationOptions())
213       Завершает вызов без значения
```

<a id="sym-682474"></a>

## FMetaSoundFrontendPresetTemplate::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 219 · function

```
void FMetaSoundFrontendPresetTemplate::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 219–246

```
221 Объявляет — using namespace Metasound::Frontend;
223 Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMetaSoundFrontendPresetTemplate, Parent))
225   Если (UObject* ParentObject = Parent.GetObject())
227     Если (FMetasoundAssetBase* ParentAsset = IMetaSoundAssetManager::GetChecked().GetAsAsset(*ParentObject))
229       Объявляет — const bool bCreatesLoop = OutBuilder.GetMetasoundAsset().AddingReferenceCausesLoop(*ParentAsset);
230       Если (bCreatesLoop)
232         Вызывает UE_LOGF(LogMetaSound, Error, "Parent could not be set to '%ls': Causes reference loop.", *ParentObject->GetFullName())
233         Записывает в Parent значение nullptr
235       Иначе
237         Объявляет — const bool bCanExecute = Metasound::CanEverExecuteGraph();
238         Если (bCanExecute)
240           Вызывает ParentAsset->UpdateAndRegisterForExecution(IMetaSoundAssetManager::GetChecked().GetRegistrationOptions())
```

<a id="sym-682475"></a>

## FMetaSoundFrontendPresetVertexMetadata::IsDefaultEditable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 248 · function

```
bool FMetaSoundFrontendPresetVertexMetadata::IsDefaultEditable() const
```

AST · строки 248–251

```
250 Возвращает bOverrideInheritedDefault
```

<a id="sym-682476"></a>

## FMetaSoundFrontendPresetVertexMetadata::OnDefaultReset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 254 · function

```
void FMetaSoundFrontendPresetVertexMetadata::OnDefaultReset(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

AST · строки 254–260

```
256 Объявляет — using namespace Metasound::Frontend;
258 Записывает в bOverrideInheritedDefault значение false
259 Вызывает PresetDocTemplatePrivate::BroadcastInputInheritanceUpdated(const_cast<FMetaSoundFrontendDocumentBuilder&>(Builder), InVertex.NodeID)
```

<a id="sym-682477"></a>

## FMetaSoundFrontendPresetVertexMetadata::OnDefaultUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendPresetTemplate.cpp, строка 262 · function

```
void FMetaSoundFrontendPresetVertexMetadata::OnDefaultUpdated(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

AST · строки 262–273

```
264 Объявляет — using namespace Metasound::Frontend;
268 Если (!Builder.IsConfiguringDocument())
270   Записывает в bOverrideInheritedDefault значение true
271   Вызывает PresetDocTemplatePrivate::BroadcastInputInheritanceUpdated(const_cast<FMetaSoundFrontendDocumentBuilder&>(Builder), InVertex.NodeID)
```

<a id="sym-682478"></a>

## FMetaSoundFrontendDocumentVertexTemplate::AddVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendVertexTemplate.cpp, строка 13 · function

```
FMetaSoundFrontendDocumentTemplateVertexMetadata * FMetaSoundFrontendDocumentVertexTemplate::AddVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

AST с фрагментами · строки 13–30

```
15 Если (TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata>* Entry = VertexMetadata.Find(InVertex.NodeID))
17   Возвращает Entry->GetMutablePtr()
20 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata> NewMetadata = ConstructVertexMetadata(Builder, InVertex);
22 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS if (NewMetadata.IsValid())
26 Возвращает VertexMetadata.Add(InVertex.NodeID, MoveTemp(NewMetadata)).GetMutablePtr()
29 Возвращает nullptr
```

<a id="sym-682479"></a>

## FMetaSoundFrontendDocumentVertexTemplate::ConstructVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendVertexTemplate.cpp, строка 32 · function

```
TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata> FMetaSoundFrontendDocumentVertexTemplate::ConstructVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex) const
```

AST · строки 32–37

```
36 Возвращает { }
```

<a id="sym-682480"></a>

## FMetaSoundFrontendDocumentVertexTemplate::ContainsVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendVertexTemplate.cpp, строка 39 · function

```
bool FMetaSoundFrontendDocumentVertexTemplate::ContainsVertexMetadata(const FGuid & NodeID) const
```

Возвращает результат VertexMetadata.Contains с аргументами NodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает VertexMetadata.Contains(NodeID)
```

<a id="sym-682481"></a>

## FMetaSoundFrontendDocumentVertexTemplate::RemoveVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/DocumentTemplates/MetasoundFrontendVertexTemplate.cpp, строка 44 · function

```
bool FMetaSoundFrontendDocumentVertexTemplate::RemoveVertexMetadata(const FGuid & NodeID)
```

AST · строки 44–47

```
46 Возвращает VertexMetadata.Remove(NodeID) > 0
```

<a id="sym-682482"></a>

## Metasound::Frontend::InterfacePrivate::IsLessThanVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 14 · function

```
bool Metasound::Frontend::InterfacePrivate::IsLessThanVertex(const FMetasoundFrontendVertex & VertexA,const FMetasoundFrontendVertex & VertexB)
```

AST · строки 14–22

```
17 Если (VertexA.Name == VertexB.Name)
19   Возвращает VertexA.TypeName.FastLess(VertexB.TypeName)
21 Возвращает VertexA.Name.FastLess(VertexB.Name)
```

<a id="sym-682483"></a>

## Metasound::Frontend::InterfacePrivate::IsLessThanEnvironmentVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 24 · function

```
bool Metasound::Frontend::InterfacePrivate::IsLessThanEnvironmentVariable(const FMetasoundFrontendClassEnvironmentVariable & EnvironmentA,const FMetasoundFrontendClassEnvironmentVariable & EnvironmentB)
```

AST · строки 24–32

```
27 Если (EnvironmentA.Name == EnvironmentB.Name)
29   Возвращает EnvironmentA.TypeName.FastLess(EnvironmentB.TypeName)
31 Возвращает EnvironmentA.Name.FastLess(EnvironmentB.Name)
```

<a id="sym-682484"></a>

## Metasound::Frontend::InterfacePrivate::IsEquivalentEnvironmentVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 34 · function

```
bool Metasound::Frontend::InterfacePrivate::IsEquivalentEnvironmentVariable(const FMetasoundFrontendClassEnvironmentVariable & EnvironmentA,const FMetasoundFrontendClassEnvironmentVariable & EnvironmentB)
```

AST · строки 34–38

```
37 Возвращает (EnvironmentA.Name == EnvironmentB.Name) && (EnvironmentA.TypeName == EnvironmentB.TypeName)
```

<a id="sym-682485"></a>

## Metasound::Frontend::InterfacePrivate::MakePointerToArrayElements

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 41 · function

```
TArray<const Type * > Metasound::Frontend::InterfacePrivate::MakePointerToArrayElements(const TArray<Type> & InArray)
```

AST · строки 41–49

```
43 Объявляет — TArray<const Type*> PointerArray;
44 Перебор — for (const Type& Element : InArray)
46   Вызывает PointerArray.Add(&Element)
48 Возвращает PointerArray
```

<a id="sym-682486"></a>

## Metasound::Frontend::InterfacePrivate::SetDifference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 52 · function

```
void Metasound::Frontend::InterfacePrivate::SetDifference(const TArray<FrontendTypeA> & InSetA,const TArray<FrontendTypeB> & InSetB,TArray<const FrontendTypeA * > & OutUniqueA,TArray<const FrontendTypeB * > & OutUniqueB,ComparisonType Compare)
```

AST · строки 52–92

```
54 Объявляет — TArray<const FrontendTypeA*> SortedA = MakePointerToArrayElements(InSetA);
55 Вызывает SortedA.Sort(Compare)
57 Объявляет — TArray<const FrontendTypeB*> SortedB = MakePointerToArrayElements(InSetB);
58 Вызывает SortedB.Sort(Compare)
60 Объявляет — int32 IndexA = 0;
61 Объявляет — int32 IndexB = 0;
63 Цикл с условием — while ((IndexA < SortedA.Num()) && (IndexB < SortedB.Num()))
65   Если (Compare(*SortedA[IndexA], *SortedB[IndexB]))
67     Вызывает OutUniqueA.Add(SortedA[IndexA])
68     Операция — IndexA++
70   Иначе
70     Если (Compare(*SortedB[IndexB], *SortedA[IndexA]))
72       Вызывает OutUniqueB.Add(SortedB[IndexB])
73       Операция — IndexB++
75     Иначе
78       Операция — IndexA++
79       Операция — IndexB++
83 Если (IndexA < SortedA.Num())
85   Вызывает OutUniqueA.Append(&SortedA[IndexA], SortedA.Num() - IndexA)
88 Если (IndexB < SortedB.Num())
90   Вызывает OutUniqueB.Append(&SortedB[IndexB], SortedB.Num() - IndexB)
```

<a id="sym-682487"></a>

## Metasound::Frontend::InterfacePrivate::IsSetEquivalent

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 95 · function

```
bool Metasound::Frontend::InterfacePrivate::IsSetEquivalent(const TArray<FrontendTypeA> & InSetA,const TArray<FrontendTypeB> & InSetB,ComparisonType Compare)
```

AST · строки 95–103

```
97 Объявляет — TArray<const FrontendTypeA*> UniqueA;
98 Объявляет — TArray<const FrontendTypeB*> UniqueB;
100 Вызывает SetDifference(InSetA, InSetB, UniqueA, UniqueB, Compare)
102 Возвращает (UniqueA.Num() == 0) && (UniqueB.Num() == 0)
```

<a id="sym-682488"></a>

## Metasound::Frontend::InterfacePrivate::IsSetIncluded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 106 · function

```
bool Metasound::Frontend::InterfacePrivate::IsSetIncluded(const TArray<FrontendTypeA> & InSubset,const TArray<FrontendTypeB> & InSuperset,ComparisonType Compare)
```

AST · строки 106–114

```
108 Объявляет — TArray<const FrontendTypeA*> UniqueSubset;
109 Объявляет — TArray<const FrontendTypeB*> UniqueSuperset;
111 Вызывает SetDifference(InSubset, InSuperset, UniqueSubset, UniqueSuperset, Compare)
113 Возвращает UniqueSubset.Num() == 0
```

<a id="sym-682489"></a>

## Metasound::Frontend::InterfacePrivate::SetDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 117 · function

```
int32 Metasound::Frontend::InterfacePrivate::SetDifferenceCount(const TArray<FrontendTypeA> & InSetA,const TArray<FrontendTypeB> & InSetB,ComparisonType Compare)
```

AST · строки 117–125

```
119 Объявляет — TArray<const FrontendTypeA*> UniqueA;
120 Объявляет — TArray<const FrontendTypeB*> UniqueB;
122 Вызывает SetDifference(InSetA, InSetB, UniqueA, UniqueB, Compare)
124 Возвращает UniqueA.Num() + UniqueB.Num()
```

<a id="sym-682490"></a>

## Metasound::Frontend::IsSubsetOfInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 128 · function

```
bool Metasound::Frontend::IsSubsetOfInterface(const FMetasoundFrontendInterface & InSubsetInterface,const FMetasoundFrontendInterface & InSupersetInterface)
```

AST · строки 128–139

```
130 Объявляет — using namespace InterfacePrivate;
132 Объявляет — const bool bIsInputSetIncluded = IsSetIncluded(InSubsetInterface.Inputs, InSupersetInterface.Inputs, &IsLessThanVertex);
134 Объявляет — const bool bIsOutputSetIncluded = IsSetIncluded(InSubsetInterface.Outputs, InSupersetInterface.Outputs, &IsLessThanVertex);
136 Объявляет — const bool bIsEnvironmentVariableSetIncluded = IsSetIncluded(InSubsetInterface.Environment, InSupersetInterface.Environment, &IsLessThanEnvironmentVariable);
138 Возвращает bIsInputSetIncluded && bIsOutputSetIncluded && bIsEnvironmentVariableSetIncluded
```

<a id="sym-682491"></a>

## Metasound::Frontend::IsSubsetOfClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 141 · function

```
bool Metasound::Frontend::IsSubsetOfClass(const FMetasoundFrontendInterface & InSubsetInterface,const FMetasoundFrontendClass & InSupersetClass)
```

AST · строки 141–144

```
143 Возвращает IsSubsetOfClassInterface(InSubsetInterface, InSupersetClass.GetDefaultInterface())
```

<a id="sym-682492"></a>

## Metasound::Frontend::IsSubsetOfClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 146 · function

```
bool Metasound::Frontend::IsSubsetOfClassInterface(const FMetasoundFrontendInterface & InSubsetInterface,const FMetasoundFrontendClassInterface & InSupersetClassInterface)
```

AST · строки 146–156

```
150 Объявляет — using namespace InterfacePrivate;
152 Объявляет — const bool bIsInputSetIncluded = IsSetIncluded(InSubsetInterface.Inputs, InSupersetClassInterface.Inputs, &IsLessThanVertex);
153 Объявляет — const bool bIsOutputSetIncluded = IsSetIncluded(InSubsetInterface.Outputs, InSupersetClassInterface.Outputs, &IsLessThanVertex);
155 Возвращает bIsInputSetIncluded && bIsOutputSetIncluded
```

<a id="sym-682493"></a>

## Metasound::Frontend::IsEquivalentInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 158 · function

```
bool Metasound::Frontend::IsEquivalentInterface(const FMetasoundFrontendInterface & InInputInterface,const FMetasoundFrontendInterface & InTargetInterface)
```

AST · строки 158–167

```
160 Объявляет — using namespace InterfacePrivate;
162 Объявляет — const bool bIsInputSetEquivalent = IsSetEquivalent(InTargetInterface.Inputs, InInputInterface.Inputs, &IsLessThanVertex);
163 Объявляет — const bool bIsOutputSetEquivalent = IsSetEquivalent(InTargetInterface.Outputs, InInputInterface.Outputs, &IsLessThanVertex);
164 Объявляет — const bool bIsEnvironmentVariableSetEquivalent = IsSetEquivalent(InTargetInterface.Environment, InInputInterface.Environment, &IsLessThanEnvironmentVariable);
166 Возвращает bIsInputSetEquivalent && bIsOutputSetEquivalent && bIsEnvironmentVariableSetEquivalent
```

<a id="sym-682494"></a>

## Metasound::Frontend::IsEqualInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 169 · function

```
bool Metasound::Frontend::IsEqualInterface(const FMetasoundFrontendInterface & InInputInterface,const FMetasoundFrontendInterface & InTargetInterface)
```

AST · строки 169–180

```
171 Объявляет — const bool bIsMetadataEqual = InInputInterface.Metadata.Version == InTargetInterface.Metadata.Version;
172 Если (bIsMetadataEqual)
176   Возвращает ensure(IsEquivalentInterface(InInputInterface, InTargetInterface))
179 Возвращает false
```

<a id="sym-682495"></a>

## Metasound::Frontend::DeclaredInterfaceVersionsMatch

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 182 · function

```
bool Metasound::Frontend::DeclaredInterfaceVersionsMatch(const FMetasoundFrontendDocument & InDocumentA,const FMetasoundFrontendDocument & InDocumentB)
```

AST · строки 182–190

```
184 Если (InDocumentA.Interfaces.Num() != InDocumentB.Interfaces.Num())
186   Возвращает false
189 Возвращает InDocumentA.Interfaces.Includes(InDocumentB.Interfaces)
```

<a id="sym-682496"></a>

## Metasound::Frontend::InputOutputDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 192 · function

```
int32 Metasound::Frontend::InputOutputDifferenceCount(const FMetasoundFrontendClass & InClass,const FMetasoundFrontendInterface & InInterface)
```

AST · строки 192–195

```
194 Возвращает InputOutputDifferenceCount(InClass.GetDefaultInterface(), InInterface)
```

<a id="sym-682497"></a>

## Metasound::Frontend::InputOutputDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 197 · function

```
int32 Metasound::Frontend::InputOutputDifferenceCount(const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendInterface & InInterface)
```

AST · строки 197–205

```
199 Объявляет — using namespace InterfacePrivate;
201 Объявляет — int32 DiffCount = SetDifferenceCount(InClassInterface.Inputs, InInterface.Inputs, &IsLessThanVertex);
202 Обновляет DiffCount операцией += с SetDifferenceCount(InClassInterface.Outputs, InInterface.Outputs, &IsLessThanVertex)
204 Возвращает DiffCount
```

<a id="sym-682498"></a>

## Metasound::Frontend::InputOutputDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 207 · function

```
int32 Metasound::Frontend::InputOutputDifferenceCount(const FMetasoundFrontendInterface & InInterfaceA,const FMetasoundFrontendInterface & InInterfaceB)
```

AST · строки 207–215

```
209 Объявляет — using namespace InterfacePrivate;
211 Объявляет — int32 DiffCount = SetDifferenceCount(InInterfaceA.Inputs, InInterfaceB.Inputs, &IsLessThanVertex);
212 Обновляет DiffCount операцией += с SetDifferenceCount(InInterfaceA.Outputs, InInterfaceB.Outputs, &IsLessThanVertex)
214 Возвращает DiffCount
```

<a id="sym-682499"></a>

## Metasound::Frontend::GatherRequiredEnvironmentVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 217 · function

```
void Metasound::Frontend::GatherRequiredEnvironmentVariables(const FMetasoundFrontendGraphClass & InRootGraph,const TArray<FMetasoundFrontendClass> & InDependencies,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,TArray<FMetasoundFrontendClassEnvironmentVariable> & OutEnvironmentVariables)
```

AST · строки 217–246

```
219 Объявляет — auto GatherRequiredEnvironmentVariablesFromClass = [&](const FMetasoundFrontendClass& InClass) { using namespace InterfacePrivate; // Environment variables are maintained on the default interface. Changing the environment variables in a // class interface override is not supported. for (const FMetasoundFrontendClassEnvironmentVariable& EnvVar : InClass.GetDefaultInterface().Environment) { if (EnvVar.bIsRequired) { auto IsEquivalentEnvVar = [&](const FMetasoundFrontendClassEnvironmentVariable& OtherEnvVar) { return IsEquivalentEnvironmentVariable(EnvVar, OtherEnvVar); }; // Basically same as TArray::AddUnique except uses the `IsEquivalentEnvironmentVariable` instead of `operator==` to test for uniqueness. if (nullptr == OutEnvironmentVariables.FindByPredicate(IsEquivalentEnvVar)) { OutEnvironmentVariables.Add(EnvVar); } } } };
243 Вызывает GatherRequiredEnvironmentVariablesFromClass(InRootGraph)
244 Вызывает Algo::ForEach(InDependencies, GatherRequiredEnvironmentVariablesFromClass)
245 Вызывает Algo::ForEach(InSubgraphs, GatherRequiredEnvironmentVariablesFromClass)
```

<a id="sym-682500"></a>

## Metasound::Frontend::GatherRequiredEnvironmentVariables::__anonc15cd3960102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 220 · function

```
Metasound::Frontend::GatherRequiredEnvironmentVariables::__anonc15cd3960102(const FMetasoundFrontendClass& InClass)
```

Лямбда AST · строки 220–241

```
219 Захват лямбды — [&]
221 Объявляет — using namespace InterfacePrivate;
225 Перебор — for (const FMetasoundFrontendClassEnvironmentVariable& EnvVar : InClass.GetDefaultInterface().Environment)
227   Если (EnvVar.bIsRequired)
229     Объявляет — auto IsEquivalentEnvVar = [&](const FMetasoundFrontendClassEnvironmentVariable& OtherEnvVar) { return IsEquivalentEnvironmentVariable(EnvVar, OtherEnvVar); };
235     Если (nullptr == OutEnvironmentVariables.FindByPredicate(IsEquivalentEnvVar))
237       Вызывает OutEnvironmentVariables.Add(EnvVar)
```

<a id="sym-682501"></a>

## Metasound::Frontend::GatherRequiredEnvironmentVariables::__anonc15cd3960102::__anonc15cd3960202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 230 · function

```
Metasound::Frontend::GatherRequiredEnvironmentVariables::__anonc15cd3960102::__anonc15cd3960202(const FMetasoundFrontendClassEnvironmentVariable& OtherEnvVar)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [&]
231 Возвращает IsEquivalentEnvironmentVariable(EnvVar, OtherEnvVar)
```

<a id="sym-682502"></a>

## Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 248 · function

```
const FMetasoundFrontendInterface * Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment(const FMetasoundFrontendGraphClass & InRootGraph,const TArray<FMetasoundFrontendClass> & InDependencies,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendInterface> & InCandidateInterfaces)
```

AST · строки 248–281

```
250 Объявляет — using namespace InterfacePrivate;
252 Объявляет — const FMetasoundFrontendInterface* Result = nullptr;
254 Объявляет — TArray<const FMetasoundFrontendInterface*> CandidateInterfaces = MakePointerToArrayElements(InCandidateInterfaces);
256 Объявляет — TArray<FMetasoundFrontendClassEnvironmentVariable> AllEnvironmentVariables;
257 Вызывает GatherRequiredEnvironmentVariables(InRootGraph, InDependencies, InSubgraphs, AllEnvironmentVariables)
260 Объявляет — auto DoesNotProvideAllEnvironmentVariables = [&](const FMetasoundFrontendInterface* CandidateInterface) { return !IsSetIncluded(AllEnvironmentVariables, CandidateInterface->Environment, &IsLessThanEnvironmentVariable); };
265 Вызывает CandidateInterfaces.RemoveAll(DoesNotProvideAllEnvironmentVariables)
268 Объявляет — auto DifferencesFromRootGraph = [&](const FMetasoundFrontendInterface* CandidateInterface) -> int32 { return InputOutputDifferenceCount(InRootGraph.GetDefaultInterface(), *CandidateInterface); };
273 Вызывает Algo::SortBy(CandidateInterfaces, DifferencesFromRootGraph)
275 Если (0 == CandidateInterfaces.Num())
277   Возвращает nullptr
280 Возвращает CandidateInterfaces[0]
```

<a id="sym-682503"></a>

## Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment::__anonc15cd3960302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 261 · function

```
Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment::__anonc15cd3960302(const FMetasoundFrontendInterface* CandidateInterface)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [&]
262 Возвращает !IsSetIncluded(AllEnvironmentVariables, CandidateInterface->Environment, &IsLessThanEnvironmentVariable)
```

<a id="sym-682504"></a>

## Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment::__anonc15cd3960402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 269 · function

```
int32 Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment::__anonc15cd3960402(const FMetasoundFrontendInterface* CandidateInterface)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [&]
270 Возвращает InputOutputDifferenceCount(InRootGraph.GetDefaultInterface(), *CandidateInterface)
```

<a id="sym-682505"></a>

## Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterface.cpp, строка 283 · function

```
const FMetasoundFrontendInterface * Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment(const FMetasoundFrontendDocument & InDocument,const TArray<FMetasoundFrontendInterface> & InCandidateInterfaces)
```

Возвращает результат FindMostSimilarInterfaceSupportingEnvironment с аргументами InDocument.RootGraph, InDocument.Dependencies, InDocument.Subgraphs, InCandidateInterfaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает FindMostSimilarInterfaceSupportingEnvironment(InDocument.RootGraph, InDocument.Dependencies, InDocument.Subgraphs, InCandidateInterfaces)
```

<a id="sym-682506"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::FInterfaceBindingRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 13 · function

```
Metasound::Frontend::FInterfaceBindingRegistryEntry::FInterfaceBindingRegistryEntry(const FMetasoundFrontendInterfaceBinding & InBinding)
```

AST · строки 13–18

```
14 Инициализирует — : OutputInterfaceVersion(InBinding.OutputInterfaceVersion) , VertexBindings(InBinding.VertexBindings) , BindingPriority(InBinding.BindingPriority)
17 Пустое тело функции.
```

<a id="sym-682507"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::GetOutputInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 20 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::FInterfaceBindingRegistryEntry::GetOutputInterfaceVersion() const
```

Границы Ctags · строки 20–23

```
22 Возвращает OutputInterfaceVersion
```

<a id="sym-682508"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::GetVertexBindings

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 25 · function

```
const TArray<FMetasoundFrontendInterfaceVertexBinding> & Metasound::Frontend::FInterfaceBindingRegistryEntry::GetVertexBindings() const
```

Границы Ctags · строки 25–28

```
27 Возвращает VertexBindings
```

<a id="sym-682509"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::GetBindingPriority

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 30 · function

```
int32 Metasound::Frontend::FInterfaceBindingRegistryEntry::GetBindingPriority() const
```

AST · строки 30–33

```
32 Возвращает BindingPriority
```

<a id="sym-682510"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::FindInterfaceBindingEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 35 · function

```
bool Metasound::Frontend::FInterfaceBindingRegistry::FindInterfaceBindingEntries(const FMetasoundFrontendVersion & InInputInterfaceVersion,TArray<const FInterfaceBindingRegistryEntry * > & OutEntries) const
```

AST · строки 35–48

```
37 Объявляет — TArray<const TUniquePtr<FInterfaceBindingRegistryEntry>*> FoundEntries;
38 Вызывает Entries.MultiFindPointer(InInputInterfaceVersion, FoundEntries)
40 Вызывает OutEntries.Reset()
41 Вызывает Algo::Transform(FoundEntries, OutEntries, [](const TUniquePtr<FInterfaceBindingRegistryEntry>* FoundEntry) { const FInterfaceBindingRegistryEntry* EntryPtr = FoundEntry->Get(); return EntryPtr; })
47 Возвращает !OutEntries.IsEmpty()
```

<a id="sym-682511"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::FindInterfaceBindingEntries::__anon061a6a6a0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 42 · function

```
Metasound::Frontend::FInterfaceBindingRegistry::FindInterfaceBindingEntries::__anon061a6a6a0102(const TUniquePtr<FInterfaceBindingRegistryEntry>* FoundEntry)
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — []
43 Объявляет — const FInterfaceBindingRegistryEntry* EntryPtr = FoundEntry->Get();
44 Возвращает EntryPtr
```

<a id="sym-682512"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::RegisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 50 · function

```
void Metasound::Frontend::FInterfaceBindingRegistry::RegisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,TUniquePtr<FInterfaceBindingRegistryEntry> && InEntry)
```

AST · строки 50–53

```
52 Вызывает Entries.Add(InInputInterfaceVersion, MoveTemp(InEntry))
```

<a id="sym-682513"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::UnregisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 55 · function

```
bool Metasound::Frontend::FInterfaceBindingRegistry::UnregisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,const FMetasoundFrontendVersion & InOutputInterfaceVersion)
```

AST · строки 55–74

```
57 Объявляет — TArray<const TUniquePtr<FInterfaceBindingRegistryEntry>*> FoundEntries;
58 Вызывает Entries.MultiFindPointer(InInputInterfaceVersion, FoundEntries)
60 Перебор — for (const TUniquePtr<FInterfaceBindingRegistryEntry>* EntryPtr : FoundEntries)
62   Объявляет — const FInterfaceBindingRegistryEntry* Entry = (*EntryPtr).Get();
63   Вызывает check(Entry)
64   Если (Entry->GetOutputInterfaceVersion() == InOutputInterfaceVersion)
66     Если (Entries.RemoveSingle(InInputInterfaceVersion, *EntryPtr) > 0)
68       Возвращает true
73 Возвращает false
```

<a id="sym-682514"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::UnregisterAllInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 76 · function

```
bool Metasound::Frontend::FInterfaceBindingRegistry::UnregisterAllInterfaceBindings(const FMetasoundFrontendVersion & InInputInterfaceVersion)
```

AST · строки 76–79

```
78 Возвращает Entries.Remove(InInputInterfaceVersion) > 0
```

<a id="sym-682515"></a>

## Metasound::Frontend::IInterfaceBindingRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistry.cpp, строка 81 · function

```
IInterfaceBindingRegistry & Metasound::Frontend::IInterfaceBindingRegistry::Get()
```

Границы Ctags · строки 81–85

```
83 Объявляет — static FInterfaceBindingRegistry Registry;
84 Возвращает Registry
```

<a id="sym-682516"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::FInterfaceBindingRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistryPrivate.h, строка 17 · prototype

```
Metasound::Frontend::FInterfaceBindingRegistry::FInterfaceBindingRegistry()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682517"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::~FInterfaceBindingRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistryPrivate.h, строка 19 · prototype

```
Metasound::Frontend::FInterfaceBindingRegistry::~FInterfaceBindingRegistry()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682518"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::FindInterfaceBindingEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistryPrivate.h, строка 21 · prototype

```
bool Metasound::Frontend::FInterfaceBindingRegistry::FindInterfaceBindingEntries(const FMetasoundFrontendVersion & InInputInterfaceVersion,TArray<const FInterfaceBindingRegistryEntry * > & OutEntries) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682510)

<a id="sym-682519"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::RegisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistryPrivate.h, строка 23 · prototype

```
void Metasound::Frontend::FInterfaceBindingRegistry::RegisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,TUniquePtr<FInterfaceBindingRegistryEntry> && InEntry)
```

[Разбор связанной реализации](symbols-0683.md#sym-682512)

<a id="sym-682520"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::UnregisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistryPrivate.h, строка 25 · prototype

```
bool Metasound::Frontend::FInterfaceBindingRegistry::UnregisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,const FMetasoundFrontendVersion & InOutputInterfaceVersion)
```

[Разбор связанной реализации](symbols-0683.md#sym-682513)

<a id="sym-682521"></a>

## Metasound::Frontend::FInterfaceBindingRegistry::UnregisterAllInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceBindingRegistryPrivate.h, строка 27 · prototype

```
bool Metasound::Frontend::FInterfaceBindingRegistry::UnregisterAllInterfaceBindings(const FMetasoundFrontendVersion & InInputInterfaceVersion)
```

[Разбор связанной реализации](symbols-0683.md#sym-682514)

<a id="sym-682522"></a>

## Metasound::Frontend::FInterfaceRegistry::FInterfaceRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 19 · function

```
Metasound::Frontend::FInterfaceRegistry::FInterfaceRegistry()
```

AST · строки 19–22

```
20 Инициализирует — : TransactionBuffer(MakeShared<TTransactionBuffer<FInterfaceRegistryTransaction>>())
21 Пустое тело функции.
```

<a id="sym-682523"></a>

## Metasound::Frontend::FInterfaceRegistry::RegisterInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 24 · function

```
bool Metasound::Frontend::FInterfaceRegistry::RegisterInterface(TUniquePtr<IInterfaceRegistryEntry> && InEntry)
```

AST · строки 24–80

```
26 Операция — METASOUND_LLM_SCOPE
28 Объявляет — FInterfaceRegistryTransaction::FTimeType TransactionTime = FPlatformTime::Cycles64();
29 Если (InEntry.IsValid())
31   Объявляет — const FMetasoundFrontendVersion& Version = InEntry->GetInterface().Metadata.Version;
32   Если (ContainsInterface(Version))
34     Вызывает UE_LOGF(LogMetaSound, Warning, "Registration of interface overwriting previously registered interface [%ls]", *Version.ToString())
36     Объявляет — FInterfaceRegistryTransaction Transaction { FInterfaceRegistryTransaction::ETransactionType::InterfaceUnregistration, Version, TransactionTime };
37     Вызывает TransactionBuffer->AddTransaction(MoveTemp(Transaction))
40   Ветка препроцессора — #if UE_METASOUND_ENABLE_INTERFACE_VALIDATION
43     Если (!InEntry->IsDeprecated())
45       Объявляет — const FName InterfaceNamespace = InEntry->GetInterface().Version.Name;
46       Объявляет — auto LogIfMismatch = [this, &InterfaceNamespace](FName VertexName) { FName VertexNamespace; if (!IsInterfaceVertexNameValid(InterfaceNamespace, VertexName, &VertexNamespace)) { UE_LOGF(LogMetaSound, Warning, "Interface '%ls' contains vertex '%ls' with mismatched namespace '%ls': " "All interface-defined vertices' must start with matching interface namespace (See AUDIO_PARAMETER_INTERFACE_MEMBER_DEFINE/AUDIO_PARAMETER_INTERFACE_NAMESPACE macro to ensure convention is followed). " "Failing to fix relationship via interface versioning will fail validation/cook in future builds.", *InterfaceNamespace.ToString(), *VertexName.ToString(), *VertexNamespace.ToString()); } };
57       Перебор — for (const FMetasoundFrontendClassVertex& Vertex : InEntry->GetInterface().Inputs)
59         Вызывает LogIfMismatch(Vertex.Name)
62       Перебор — for (const FMetasoundFrontendClassVertex& Vertex : InEntry->GetInterface().Outputs)
64         Вызывает LogIfMismatch(Vertex.Name)
69   Объявляет — FInterfaceRegistryTransaction Transaction{FInterfaceRegistryTransaction::ETransactionType::InterfaceRegistration, Version, TransactionTime};
70   Вызывает TransactionBuffer->AddTransaction(MoveTemp(Transaction))
73   Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
74   Вызывает Entries.Add(Version, MoveTemp(InEntry))
76   Возвращает true
79 Возвращает false
```

<a id="sym-682524"></a>

## Metasound::Frontend::FInterfaceRegistry::RegisterInterface::__anonde21272f0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 47 · function

```
Metasound::Frontend::FInterfaceRegistry::RegisterInterface::__anonde21272f0102(FName VertexName)
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [this, &InterfaceNamespace]
48 Объявляет — FName VertexNamespace;
49 Если (!IsInterfaceVertexNameValid(InterfaceNamespace, VertexName, &VertexNamespace))
51   Вызывает UE_LOGF(LogMetaSound, Warning, "Interface '%ls' contains vertex '%ls' with mismatched namespace '%ls': " "All interface-defined vertices' must start with matching interface namespace (See AUDIO_PARAMETER_INTERFACE_MEMBER_DEFINE/AUDIO_PARAMETER_INTERFACE_NAMESPACE macro to ensure convention is followed). " "Failing to fix relationship via interface versioning will fail validation/cook in future builds.", *InterfaceNamespace.ToString(), *VertexName.ToString(), *VertexNamespace.ToString())
```

<a id="sym-682525"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 82 · function

```
bool Metasound::Frontend::FInterfaceRegistry::ContainsInput(const FMetasoundFrontendVersion & InVersion,const FMetasoundFrontendVertex & InInput) const
```

AST · строки 82–99

```
84 Объявляет — auto IsVertex = [&InInput](const FMetasoundFrontendVertex& InterfaceInput) { return FMetasoundFrontendVertex::IsFunctionalEquivalent(InInput, InterfaceInput); };
90 Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
91 Если (const TUniquePtr<IInterfaceRegistryEntry>* Entry = Entries.Find(InVersion))
93   Вызывает check(Entry)
94   Возвращает (*Entry)->GetInterface().Inputs.ContainsByPredicate(IsVertex)
98 Возвращает false
```

<a id="sym-682526"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsInput::__anonde21272f0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 85 · function

```
Metasound::Frontend::FInterfaceRegistry::ContainsInput::__anonde21272f0202(const FMetasoundFrontendVertex& InterfaceInput)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&InInput]
86 Возвращает FMetasoundFrontendVertex::IsFunctionalEquivalent(InInput, InterfaceInput)
```

<a id="sym-682527"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 101 · function

```
bool Metasound::Frontend::FInterfaceRegistry::ContainsInterface(const FMetasoundFrontendVersion & InVersion) const
```

AST · строки 101–105

```
103 Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
104 Возвращает Entries.Contains(InVersion)
```

<a id="sym-682528"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 107 · function

```
bool Metasound::Frontend::FInterfaceRegistry::ContainsOutput(const FMetasoundFrontendVersion & InVersion,const FMetasoundFrontendVertex & InOutput) const
```

AST · строки 107–124

```
109 Объявляет — auto IsVertex = [&InOutput](const FMetasoundFrontendVertex& InterfaceInput) { return FMetasoundFrontendVertex::IsFunctionalEquivalent(InOutput, InterfaceInput); };
115 Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
116 Если (const TUniquePtr<IInterfaceRegistryEntry>* Entry = Entries.Find(InVersion))
118   Вызывает check(Entry)
119   Возвращает (*Entry)->GetInterface().Outputs.ContainsByPredicate(IsVertex)
123 Возвращает false
```

<a id="sym-682529"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsOutput::__anonde21272f0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 110 · function

```
Metasound::Frontend::FInterfaceRegistry::ContainsOutput::__anonde21272f0302(const FMetasoundFrontendVertex& InterfaceInput)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [&InOutput]
111 Возвращает FMetasoundFrontendVertex::IsFunctionalEquivalent(InOutput, InterfaceInput)
```

<a id="sym-682530"></a>

## Metasound::Frontend::FInterfaceRegistry::FindInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 126 · function

```
bool Metasound::Frontend::FInterfaceRegistry::FindInterface(const FMetasoundFrontendVersion & InVersion,FMetasoundFrontendInterface & OutInterface) const
```

AST · строки 126–136

```
128 Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
129 Если (const TUniquePtr<IInterfaceRegistryEntry>* Entry = Entries.Find(InVersion))
131   Записывает в OutInterface значение Entry->Get()->GetInterface()
132   Возвращает true
135 Возвращает false
```

<a id="sym-682531"></a>

## Metasound::Frontend::FInterfaceRegistry::FindInterfaceRouter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 138 · function

```
bool Metasound::Frontend::FInterfaceRegistry::FindInterfaceRouter(const FMetasoundFrontendVersion & InVersion,FName & OutRouter) const
```

AST · строки 138–148

```
140 Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
141 Если (const TUniquePtr<IInterfaceRegistryEntry>* Entry = Entries.Find(InVersion); Entry && Entry->IsValid())
143   Записывает в OutRouter значение (*Entry)->GetRouterName()
144   Возвращает true
147 Возвращает false
```

<a id="sym-682532"></a>

## Metasound::Frontend::FInterfaceRegistry::FindInterfaceUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 150 · function

```
TSharedPtr<IBuilderVersionTransform> Metasound::Frontend::FInterfaceRegistry::FindInterfaceUpdateTransform(const FMetasoundFrontendVersion & InVersion) const
```

AST · строки 150–159

```
152 Объявляет — UE::TScopeLock Lock(EntriesCriticalSection);
153 Если (const TUniquePtr<IInterfaceRegistryEntry>* Entry = Entries.Find(InVersion); Entry && Entry->IsValid())
155   Возвращает (*Entry)->GetUpdateTransform()
158 Возвращает { }
```

<a id="sym-682533"></a>

## Metasound::Frontend::FInterfaceRegistry::CreateTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 161 · function

```
TUniquePtr<FInterfaceTransactionStream> Metasound::Frontend::FInterfaceRegistry::CreateTransactionStream()
```

AST · строки 161–164

```
163 Возвращает MakeUnique<FInterfaceTransactionStream>(TransactionBuffer)
```

<a id="sym-682534"></a>

## Metasound::Frontend::IsValidInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 166 · function

```
bool Metasound::Frontend::IsValidInterfaceRegistryKey(const FInterfaceRegistryKey & InKey)
```

AST · строки 166–169

```
168 Возвращает !InKey.IsEmpty()
```

<a id="sym-682535"></a>

## Metasound::Frontend::GetInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 171 · function

```
FInterfaceRegistryKey Metasound::Frontend::GetInterfaceRegistryKey(const FMetasoundFrontendVersion & InInterfaceVersion)
```

AST · строки 171–175

```
173 Возвращает FString::Format(TEXT("{0}_{1}.{2}"), { InInterfaceVersion.Name.ToString(), InInterfaceVersion.Number.Major, InInterfaceVersion.Number.Minor })
```

<a id="sym-682536"></a>

## Metasound::Frontend::GetInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 177 · function

```
FInterfaceRegistryKey Metasound::Frontend::GetInterfaceRegistryKey(const FMetasoundFrontendInterface & InInterface)
```

AST с фрагментами · строки 177–182

```
179 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetInterfaceRegistryKey(InInterface.Metadata.Version);
181 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-682537"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 184 · function

```
Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction(ETransactionType InType,const FInterfaceRegistryKey &,const FMetasoundFrontendVersion & InInterfaceVersion,FInterfaceRegistryTransaction::FTimeType InTimestamp)
```

AST · строки 184–189

```
185 Инициализирует — : Type(InType) , InterfaceVersion(InInterfaceVersion) , Timestamp(InTimestamp)
188 Пустое тело функции.
```

<a id="sym-682538"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 191 · function

```
Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction(ETransactionType InType,const FMetasoundFrontendVersion & InInterfaceVersion,FInterfaceRegistryTransaction::FTimeType InTimestamp)
```

AST · строки 191–196

```
192 Инициализирует — : Type(InType) , InterfaceVersion(InInterfaceVersion) , Timestamp(InTimestamp)
195 Пустое тело функции.
```

<a id="sym-682539"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetTransactionType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 198 · function

```
FInterfaceRegistryTransaction::ETransactionType Metasound::Frontend::FInterfaceRegistryTransaction::GetTransactionType() const
```

AST · строки 198–201

```
200 Возвращает Type
```

<a id="sym-682540"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 203 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceVersion() const
```

Границы Ctags · строки 203–206

```
205 Возвращает InterfaceVersion
```

<a id="sym-682541"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 208 · function

```
const FInterfaceRegistryKey & Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceRegistryKey() const
```

Границы Ctags · строки 208–212

```
210 Объявляет — static const FInterfaceRegistryKey InvalidKey;
211 Возвращает InvalidKey
```

<a id="sym-682542"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 214 · function

```
FInterfaceRegistryTransaction::FTimeType Metasound::Frontend::FInterfaceRegistryTransaction::GetTimestamp() const
```

AST · строки 214–217

```
216 Возвращает Timestamp
```

<a id="sym-682543"></a>

## Metasound::Frontend::FInterfaceRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 219 · function

```
FInterfaceRegistry & Metasound::Frontend::FInterfaceRegistry::Get()
```

Границы Ctags · строки 219–223

```
221 Объявляет — static FInterfaceRegistry Registry;
222 Возвращает Registry
```

<a id="sym-682544"></a>

## Metasound::Frontend::FInterfaceRegistry::IsInterfaceVertexNameValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 225 · function

```
bool Metasound::Frontend::FInterfaceRegistry::IsInterfaceVertexNameValid(FName InterfaceNamespace,FName FullVertexName,FName * VertexNamespace) const
```

AST · строки 225–235

```
227 Объявляет — FName Namespace;
228 Объявляет — FName Name;
229 Вызывает Audio::FParameterPath::SplitName(FullVertexName, Namespace, Name)
230 Если (VertexNamespace)
232   Записывает в *VertexNamespace значение Namespace
234 Возвращает InterfaceNamespace == Namespace
```

<a id="sym-682545"></a>

## Metasound::Frontend::IInterfaceRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistry.cpp, строка 237 · function

```
IInterfaceRegistry & Metasound::Frontend::IInterfaceRegistry::Get()
```

Возвращает результат FInterfaceRegistry::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–240

```
239 Возвращает FInterfaceRegistry::Get()
```

<a id="sym-682546"></a>

## Metasound::Frontend::FInterfaceRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 20 · prototype

```
FInterfaceRegistry & Metasound::Frontend::FInterfaceRegistry::Get()
```

[Разбор связанной реализации](symbols-0683.md#sym-682543)

<a id="sym-682547"></a>

## Metasound::Frontend::FInterfaceRegistry::FInterfaceRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 22 · prototype

```
Metasound::Frontend::FInterfaceRegistry::FInterfaceRegistry()
```

[Разбор связанной реализации](symbols-0683.md#sym-682522)

<a id="sym-682548"></a>

## Metasound::Frontend::FInterfaceRegistry::~FInterfaceRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 24 · prototype

```
Metasound::Frontend::FInterfaceRegistry::~FInterfaceRegistry()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682549"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 26 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::ContainsInput(const FMetasoundFrontendVersion & InVersion,const FMetasoundFrontendVertex & InInput) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682525)

<a id="sym-682550"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 27 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::ContainsInterface(const FMetasoundFrontendVersion & InVersion) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682527)

<a id="sym-682551"></a>

## Metasound::Frontend::FInterfaceRegistry::ContainsOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 28 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::ContainsOutput(const FMetasoundFrontendVersion & InVersion,const FMetasoundFrontendVertex & InOutput) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682528)

<a id="sym-682552"></a>

## Metasound::Frontend::FInterfaceRegistry::FindInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 30 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::FindInterface(const FMetasoundFrontendVersion & InVersion,FMetasoundFrontendInterface & OutInterface) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682530)

<a id="sym-682553"></a>

## Metasound::Frontend::FInterfaceRegistry::FindInterfaceRouter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 31 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::FindInterfaceRouter(const FMetasoundFrontendVersion & InVersion,FName & OutRouter) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682531)

<a id="sym-682554"></a>

## Metasound::Frontend::FInterfaceRegistry::FindInterfaceUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 32 · prototype

```
TSharedPtr<IBuilderVersionTransform> Metasound::Frontend::FInterfaceRegistry::FindInterfaceUpdateTransform(const FMetasoundFrontendVersion & InVersion) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682532)

<a id="sym-682555"></a>

## Metasound::Frontend::FInterfaceRegistry::RegisterInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 33 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::RegisterInterface(TUniquePtr<IInterfaceRegistryEntry> && InEntry)
```

[Разбор связанной реализации](symbols-0683.md#sym-682523)

<a id="sym-682556"></a>

## Metasound::Frontend::FInterfaceRegistry::CreateTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 35 · prototype

```
TUniquePtr<FInterfaceTransactionStream> Metasound::Frontend::FInterfaceRegistry::CreateTransactionStream()
```

[Разбор связанной реализации](symbols-0683.md#sym-682533)

<a id="sym-682557"></a>

## Metasound::Frontend::FInterfaceRegistry::IsInterfaceVertexNameValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendInterfaceRegistryPrivate.h, строка 38 · prototype

```
bool Metasound::Frontend::FInterfaceRegistry::IsInterfaceVertexNameValid(FName InterfaceNamespace,FName FullVertexName,FName * VertexNamespace) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682544)

<a id="sym-682558"></a>

## Metasound::Frontend::SourceInterfacePrivate::GetDefaultSourceClassOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 17 · function

```
TArray<Audio::FParameterInterface::FClassOptions> Metasound::Frontend::SourceInterfacePrivate::GetDefaultSourceClassOptions(const FTopLevelAssetPath & InClassPath,bool bIsModifiable)
```

AST · строки 17–24

```
19 Объявляет — constexpr bool bIsDefault = true;
20 Возвращает TArray<Audio::FParameterInterface::FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }
```

<a id="sym-682559"></a>

## Metasound::Frontend::SourceOneShotInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 30 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceOneShotInterface::GetVersion()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
33 Возвращает Version
```

<a id="sym-682560"></a>

## Metasound::Frontend::SourceOneShotInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 41 · function

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceOneShotInterface::CreateInterface(const UClass & InClass)
```

AST · строки 41–69

```
43 Операция — struct FInterface : public Audio::FParameterInterface { FInterface(const FTopLevelAssetPath& InClassPath) : FParameterInterface(SourceOneShotInterface::GetVersion().Name, SourceOneShotInterface::GetVersion().Number.ToInterfaceVersion()) { constexpr bool bIsModifiable = true; UClassOptions = SourceInterfacePrivate::GetDefaultSourceClassOptions(InClassPath, bIsModifiable); Outputs = { { LOCTEXT("OnFinished", "On Finished"), LOCTEXT("OnFinishedDescription", "Trigger executed to initiate stopping the source."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OnFinished, LOCTEXT("OnFinishedWarning", "\"On Finished\" should be connected for OneShot MetaSound sources. For sources with undefined duration (e.g. looping), remove the OneShot interface and use an audio component to avoid leaking the source."), } }; #if WITH_EDITOR Description = LOCTEXT("UE.Source.OneShot.Description", "For MetaSounds that are not looping nor infinite. Provides an output trigger to tell when the MetaSound is finished."); #endif } }
68 Возвращает MakeShared<FInterface>(InClass.GetClassPathName())
```

<a id="sym-682561"></a>

## Metasound::Frontend::SourceOneShotInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 45 · function

```
Metasound::Frontend::SourceOneShotInterface::CreateInterface::FInterface::FInterface(const FTopLevelAssetPath & InClassPath)
```

AST · строки 45–65

```
46 Инициализирует — : FParameterInterface(SourceOneShotInterface::GetVersion().Name, SourceOneShotInterface::GetVersion().Number.ToInterfaceVersion())
48 Объявляет — constexpr bool bIsModifiable = true;
49 Записывает в UClassOptions значение SourceInterfacePrivate::GetDefaultSourceClassOptions(InClassPath, bIsModifiable)
51 Записывает в Outputs значение { { LOCTEXT("OnFinished", "On Finished"), LOCTEXT("OnFinishedDescription", "Trigger executed to initiate stopping the source."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OnFinished, LOCTEXT("OnFinishedWarning", "\"On Finished\" should be connected for OneShot MetaSound sources. For sources with undefined duration (e.g. looping), remove the OneShot interface and use an audio component to avoid leaking the source."), } }
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в Description значение LOCTEXT("UE.Source.OneShot.Description", "For MetaSounds that are not looping nor infinite. Provides an output trigger to tell when the MetaSound is finished.")
```

<a id="sym-682562"></a>

## Metasound::Frontend::SourceStartTimeInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 77 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceStartTimeInterface::GetVersion()
```

Границы Ctags · строки 77–81

```
79 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
80 Возвращает Version
```

<a id="sym-682563"></a>

## Metasound::Frontend::SourceStartTimeInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 88 · function

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceStartTimeInterface::CreateInterface(const UClass & InClass)
```

AST · строки 88–121

```
90 Операция — struct FInterface : public Audio::FParameterInterface { FInterface(const FTopLevelAssetPath& InClassPath) : FParameterInterface(SourceStartTimeInterface::GetVersion().Name, SourceStartTimeInterface::GetVersion().Number.ToInterfaceVersion()) { constexpr bool bIsModifiable = true; constexpr bool bIsDefault = false; UClassOptions = TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }; Inputs = { { .DisplayName = LOCTEXT("StartTime", "Start Time"), .Description = LOCTEXT("StartTime Description", "[0, Duration] The StartTime of the source passed into the MetaSound from the Gameplay API."), .DataType = GetMetasoundDataTypeName<FTime>(), .InitValue = FAudioParameter(Inputs::StartTime, 0.f) } }; #if WITH_EDITOR Description = LOCTEXT("UE.Source.StartTime.Description", "Provides the start time (from 0) to seek into the sound as its played. Works from Gameplay API and Sequencer.\n" "The MetaSound itself will need to determine what to do with this input.\n" "In the simplest case, a MetaSound with a single Wave Player can route StartTime into the Wave Player's StartTime."); #endif } }
120 Возвращает MakeShared<FInterface>(InClass.GetClassPathName())
```

<a id="sym-682564"></a>

## Metasound::Frontend::SourceStartTimeInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 92 · function

```
Metasound::Frontend::SourceStartTimeInterface::CreateInterface::FInterface::FInterface(const FTopLevelAssetPath & InClassPath)
```

AST · строки 92–117

```
93 Инициализирует — : FParameterInterface(SourceStartTimeInterface::GetVersion().Name, SourceStartTimeInterface::GetVersion().Number.ToInterfaceVersion())
95 Объявляет — constexpr bool bIsModifiable = true;
96 Объявляет — constexpr bool bIsDefault = false;
97 Записывает в UClassOptions значение TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }
102 Записывает в Inputs значение { { .DisplayName = LOCTEXT("StartTime", "Start Time"), .Description = LOCTEXT("StartTime Description", "[0, Duration] The StartTime of the source passed into the MetaSound from the Gameplay API."), .DataType = GetMetasoundDataTypeName<FTime>(), .InitValue = FAudioParameter(Inputs::StartTime, 0.f) } }
111 Ветка препроцессора — #if WITH_EDITOR
112   Записывает в Description значение LOCTEXT("UE.Source.StartTime.Description", "Provides the start time (from 0) to seek into the sound as its played. Works from Gameplay API and Sequencer.\n" "The MetaSound itself will need to determine what to do with this input.\n" "In the simplest case, a MetaSound with a single Wave Player can route StartTime into the Wave Player's StartTime.")
```

<a id="sym-682565"></a>

## Metasound::Frontend::SourceInterfaceV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 130 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceInterfaceV1_0::GetVersion()
```

Границы Ctags · строки 130–134

```
132 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
133 Возвращает Version
```

<a id="sym-682566"></a>

## Metasound::Frontend::SourceInterfaceV1_0::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 155 · function

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceInterfaceV1_0::CreateInterface(const UClass & InClass)
```

AST · строки 155–226

```
157 Операция — struct FInterface : public Audio::FParameterInterface { FInterface(const FTopLevelAssetPath& InClassPath) : FParameterInterface(SourceInterfaceV1_0::GetVersion().Name, SourceInterfaceV1_0::GetVersion().Number.ToInterfaceVersion()) { constexpr bool bIsModifiable = false; constexpr bool bIsDefault = false; UClassOptions = TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }; Inputs = { { LOCTEXT("OnPlay", "On Play"), LOCTEXT("OnPlayDescription", "Trigger executed when the source is played."), GetMetasoundDataTypeName<FTrigger>(), { Inputs::OnPlay, false } } }; Outputs = { { LOCTEXT("OnFinished", "On Finished"), LOCTEXT("OnFinishedDescription", "Trigger executed to initiate stopping the source."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OnFinished } }; Environment = { { LOCTEXT("AudioDeviceIDDisplayName", "Audio Device ID"), LOCTEXT("AudioDeviceIDDescription", "ID of AudioDevice source is played from."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::DeviceID }, { LOCTEXT("GraphNameDisplayName", "Graph Name"), LOCTEXT("GraphNameDescription", "Name of source graph (for debugging/logging)."), GetMetasoundDataTypeName<FString>(), Environment::GraphName }, { LOCTEXT("IsPreviewSoundDisplayName", "Is Preview Sound"), LOCTEXT("IsPreviewSoundDescription", "Whether source is being played as a previewed sound."), GetMetasoundDataTypeName<bool>(), Environment::IsPreview }, { LOCTEXT("TransmitterIDDisplayName", "Transmitter ID"), LOCTEXT("TransmitterIDDescription", "ID used by Transmission System to generate a unique send address for each source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint64) Environment::TransmitterID }, { LOCTEXT("SoundUniqueIdDisplayName", "Sound Unique ID"), LOCTEXT("SoundUniqueIdDescription", "ID of unique source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::SoundUniqueID } }; } }
225 Возвращает MakeShared<FInterface>(InClass.GetClassPathName())
```

<a id="sym-682567"></a>

## Metasound::Frontend::SourceInterfaceV1_0::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 159 · function

```
Metasound::Frontend::SourceInterfaceV1_0::CreateInterface::FInterface::FInterface(const FTopLevelAssetPath & InClassPath)
```

AST · строки 159–222

```
160 Инициализирует — : FParameterInterface(SourceInterfaceV1_0::GetVersion().Name, SourceInterfaceV1_0::GetVersion().Number.ToInterfaceVersion())
162 Объявляет — constexpr bool bIsModifiable = false;
163 Объявляет — constexpr bool bIsDefault = false;
164 Записывает в UClassOptions значение TArray<FClassOptions> { { InClassPath, bIsModifiable, bIsDefault } }
169 Записывает в Inputs значение { { LOCTEXT("OnPlay", "On Play"), LOCTEXT("OnPlayDescription", "Trigger executed when the source is played."), GetMetasoundDataTypeName<FTrigger>(), { Inputs::OnPlay, false } } }
179 Записывает в Outputs значение { { LOCTEXT("OnFinished", "On Finished"), LOCTEXT("OnFinishedDescription", "Trigger executed to initiate stopping the source."), GetMetasoundDataTypeName<FTrigger>(), Outputs::OnFinished } }
189 Записывает в Environment значение { { LOCTEXT("AudioDeviceIDDisplayName", "Audio Device ID"), LOCTEXT("AudioDeviceIDDescription", "ID of AudioDevice source is played from."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::DeviceID }, { LOCTEXT("GraphNameDisplayName", "Graph Name"), LOCTEXT("GraphNameDescription", "Name of source graph (for debugging/logging)."), GetMetasoundDataTypeName<FString>(), Environment::GraphName }, { LOCTEXT("IsPreviewSoundDisplayName", "Is Preview Sound"), LOCTEXT("IsPreviewSoundDescription", "Whether source is being played as a previewed sound."), GetMetasoundDataTypeName<bool>(), Environment::IsPreview }, { LOCTEXT("TransmitterIDDisplayName", "Transmitter ID"), LOCTEXT("TransmitterIDDescription", "ID used by Transmission System to generate a unique send address for each source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint64) Environment::TransmitterID }, { LOCTEXT("SoundUniqueIdDisplayName", "Sound Unique ID"), LOCTEXT("SoundUniqueIdDescription", "ID of unique source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::SoundUniqueID } }
```

<a id="sym-682568"></a>

## Metasound::Frontend::SourceInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 231 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceInterface::GetVersion()
```

Границы Ctags · строки 231–235

```
233 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 1 } };
234 Возвращает Version
```

<a id="sym-682569"></a>

## Metasound::Frontend::SourceInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 254 · function

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceInterface::CreateInterface(const UClass & InClass)
```

AST · строки 254–329

```
256 Операция — struct FInterface : public Audio::FParameterInterface { FInterface(const FTopLevelAssetPath& InClassPath) : FParameterInterface(SourceInterface::GetVersion().Name, SourceInterface::GetVersion().Number.ToInterfaceVersion()) { constexpr bool bIsModifiable = false; UClassOptions = SourceInterfacePrivate::GetDefaultSourceClassOptions(InClassPath, bIsModifiable); Inputs = { { LOCTEXT("OnPlay", "On Play"), LOCTEXT("OnPlayDescription", "Trigger executed when the source is played."), GetMetasoundDataTypeName<FTrigger>(), { Inputs::OnPlay, false } } }; Environment = { { LOCTEXT("AudioDeviceIDDisplayName1", "Audio Device ID"), LOCTEXT("AudioDeviceIDDescription2", "ID of AudioDevice source is played from."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::DeviceID }, { LOCTEXT("GraphNameDisplayName", "Graph Name"), LOCTEXT("AudioDeviceIDDescription3", "Name of source graph (for debugging/logging)."), GetMetasoundDataTypeName<FString>(), Environment::GraphName }, { LOCTEXT("IsPreviewSoundDisplayName", "Is Preview Sound"), LOCTEXT("IsPreviewSoundDescription4", "Whether source is being played as a previewed sound."), GetMetasoundDataTypeName<bool>(), Environment::IsPreview }, { LOCTEXT("TransmitterIDDisplayName", "Transmitter ID"), LOCTEXT("TransmitterIDDescription", "ID used by Transmission System to generate a unique send address for each source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint64) Environment::TransmitterID }, { LOCTEXT("SoundUniqueDisplayName", "Sound Unique ID"), LOCTEXT("SoundUniqueDescription", "ID of unique source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::SoundUniqueID }, { LOCTEXT("AudioMixerOutputFramesDisplayName", "Audio Mixer Output Frames"), LOCTEXT("AudioMixerOutputFramesDescription", "The number of output frames rendered per buffer in the audio mixer."), FName(), Environment::AudioMixerNumOutputFrames }, { LOCTEXT("AudioMixerSampleRateDisplayName", "Audio Mixer Sample Rate"), LOCTEXT("AudioMixerSampleRateDescription", "The sample rate of the audio mixer."), FName(), Environment::AudioMixerSampleRate }, { LOCTEXT("SourceFormatNameDisplayName", "Source Format"), LOCTEXT("SourceFormatNameDescription", "The \'Source\' channel agnostic format of the graph"), GetMetasoundDataTypeName<FString>(), // <-- TODO: Metasound can't support FName parameters, so we must pass as a string. Environment::SourceFormatName } }; } }
328 Возвращает MakeShared<FInterface>(InClass.GetClassPathName())
```

<a id="sym-682570"></a>

## Metasound::Frontend::SourceInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 258 · function

```
Metasound::Frontend::SourceInterface::CreateInterface::FInterface::FInterface(const FTopLevelAssetPath & InClassPath)
```

AST · строки 258–325

```
259 Инициализирует — : FParameterInterface(SourceInterface::GetVersion().Name, SourceInterface::GetVersion().Number.ToInterfaceVersion())
261 Объявляет — constexpr bool bIsModifiable = false;
262 Записывает в UClassOptions значение SourceInterfacePrivate::GetDefaultSourceClassOptions(InClassPath, bIsModifiable)
264 Записывает в Inputs значение { { LOCTEXT("OnPlay", "On Play"), LOCTEXT("OnPlayDescription", "Trigger executed when the source is played."), GetMetasoundDataTypeName<FTrigger>(), { Inputs::OnPlay, false } } }
274 Записывает в Environment значение { { LOCTEXT("AudioDeviceIDDisplayName1", "Audio Device ID"), LOCTEXT("AudioDeviceIDDescription2", "ID of AudioDevice source is played from."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::DeviceID }, { LOCTEXT("GraphNameDisplayName", "Graph Name"), LOCTEXT("AudioDeviceIDDescription3", "Name of source graph (for debugging/logging)."), GetMetasoundDataTypeName<FString>(), Environment::GraphName }, { LOCTEXT("IsPreviewSoundDisplayName", "Is Preview Sound"), LOCTEXT("IsPreviewSoundDescription4", "Whether source is being played as a previewed sound."), GetMetasoundDataTypeName<bool>(), Environment::IsPreview }, { LOCTEXT("TransmitterIDDisplayName", "Transmitter ID"), LOCTEXT("TransmitterIDDescription", "ID used by Transmission System to generate a unique send address for each source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint64) Environment::TransmitterID }, { LOCTEXT("SoundUniqueDisplayName", "Sound Unique ID"), LOCTEXT("SoundUniqueDescription", "ID of unique source instance."), FName(), // TODO: Align environment data types with environment (ex. this is actually set/get as a uint32) Environment::SoundUniqueID }, { LOCTEXT("AudioMixerOutputFramesDisplayName", "Audio Mixer Output Frames"), LOCTEXT("AudioMixerOutputFramesDescription", "The number of output frames rendered per buffer in the audio mixer."), FName(), Environment::AudioMixerNumOutputFrames }, { LOCTEXT("AudioMixerSampleRateDisplayName", "Audio Mixer Sample Rate"), LOCTEXT("AudioMixerSampleRateDescription", "The sample rate of the audio mixer."), FName(), Environment::AudioMixerSampleRate }, { LOCTEXT("SourceFormatNameDisplayName", "Source Format"), LOCTEXT("SourceFormatNameDescription", "The \'Source\' channel agnostic format of the graph"), GetMetasoundDataTypeName<FString>(), // <-- TODO: Metasound can't support FName parameters, so we must pass as a string. Environment::SourceFormatName } }
```

<a id="sym-682571"></a>

## Metasound::Frontend::SourceInterface::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 331 · function

```
bool Metasound::Frontend::SourceInterface::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

AST · строки 331–365

```
333 Объявляет — using namespace Frontend;
336 Объявляет — bool bIsOnFinishedConnected = false;
337 Вызывает InDocument->GetRootGraph()->IterateConstNodes([&](Frontend::FConstNodeHandle NodeHandle) { NodeHandle->IterateConstInputs([&](Frontend::FConstInputHandle InputHandle) { if (InputHandle->GetName() == SourceInterfaceV1_0::Outputs::OnFinished) { bIsOnFinishedConnected = InputHandle->IsConnected(); } }); }, EMetasoundFrontendClassType::Output)
348 Объявляет — const TArray<FMetasoundFrontendVersion> InterfacesToRemove { SourceInterfaceV1_0::GetVersion() };
353 Объявляет — TArray<FMetasoundFrontendVersion> InterfacesToAdd { SourceInterface::GetVersion() };
358 Если (bIsOnFinishedConnected)
360   Вызывает InterfacesToAdd.Add(SourceOneShotInterface::GetVersion())
363 Объявляет — Frontend::FModifyRootGraphInterfaces InterfaceTransform(InterfacesToRemove, InterfacesToAdd);
364 Возвращает InterfaceTransform.Transform(InDocument)
```

<a id="sym-682572"></a>

## Metasound::Frontend::SourceInterface::FUpdateInterface::Transform::__anon4945ecc70102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 338 · function

```
Metasound::Frontend::SourceInterface::FUpdateInterface::Transform::__anon4945ecc70102(Frontend::FConstNodeHandle NodeHandle)
```

Лямбда AST · строки 338–346

```
337 Захват лямбды — [&]
339 Вызывает NodeHandle->IterateConstInputs([&](Frontend::FConstInputHandle InputHandle) { if (InputHandle->GetName() == SourceInterfaceV1_0::Outputs::OnFinished) { bIsOnFinishedConnected = InputHandle->IsConnected(); } })
```

<a id="sym-682573"></a>

## Metasound::Frontend::SourceInterface::FUpdateInterface::Transform::__anon4945ecc70102::__anon4945ecc70202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/Interfaces/MetasoundFrontendSourceInterface.cpp, строка 340 · function

```
Metasound::Frontend::SourceInterface::FUpdateInterface::Transform::__anon4945ecc70102::__anon4945ecc70202(Frontend::FConstInputHandle InputHandle)
```

Лямбда AST · строки 340–345

```
339 Захват лямбды — [&]
341 Если (InputHandle->GetName() == SourceInterfaceV1_0::Outputs::OnFinished)
343   Записывает в bIsOnFinishedConnected значение InputHandle->IsConnected()
```

<a id="sym-682574"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 67 · function

```
FNodeClassName Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassName(const FName & InOperatorName,const FName & InDataTypeName)
```

AST · строки 67–70

```
69 Возвращает FNodeClassName{ ArrayNamespace, InOperatorName, InDataTypeName }
```

<a id="sym-682575"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 72 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface,int32 MajorVersion,int32 MinorVersion,bool bIsDeprecated)
```

AST · строки 72–94

```
74 Объявляет — FNodeClassMetadata Metadata { CreateArrayNodeClassName(InOperatorName, InDataTypeName), MajorVersion, MinorVersion, InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { METASOUND_LOCTEXT("ArrayCategory", "Array") }, { METASOUND_LOCTEXT("MetasoundArrayKeyword", "Array") }, };
88 Если (bIsDeprecated)
90   Вызывает EnumAddFlags(Metadata.AccessFlags, ENodeClassAccessFlags::Deprecated)
93 Возвращает Metadata
```

<a id="sym-682576"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNumInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 96 · function

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayNumInterface(const FName & InArrayDataTypeName)
```

AST · строки 96–108

```
98 Объявляет — using namespace ArrayNodeVertexNames;
100 Возвращает FVertexInterface { FInputVertexInterface( FInputDataVertex(METASOUND_GET_PARAM_NAME(InputArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputArray)) ), FOutputVertexInterface( TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputNum)) ) }
```

<a id="sym-682577"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayGetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 110 · function

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayGetInterface(const FName & InArrayDataTypeName,const FName & InDataTypeName)
```

AST · строки 110–123

```
112 Объявляет — using namespace ArrayNodeVertexNames;
113 Возвращает FVertexInterface { FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerGet)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputArray)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIndex)) ), FOutputVertexInterface( FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputValue), InDataTypeName, METASOUND_GET_PARAM_METADATA(OutputValue), EVertexAccessType::Reference) ) }
```

<a id="sym-682578"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 125 · function

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArraySetInterface(const FName & InArrayDataTypeName,const FName & InDataTypeName)
```

AST · строки 125–140

```
127 Объявляет — using namespace ArrayNodeVertexNames;
128 Возвращает FVertexInterface{ FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerSet)), FInputDataVertex(InputInitialArrayName, InArrayDataTypeName, FDataVertexMetadata { InputInitialArrayTooltip, InputInitialArrayDisplayName }), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIndex)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputValue), InDataTypeName, METASOUND_GET_PARAM_METADATA(InputValue)) ), FOutputVertexInterface( FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputArraySet), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(OutputArraySet), EVertexAccessType::Reference) ) }
```

<a id="sym-682579"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 142 · function

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatInterface(const FName & InArrayDataTypeName)
```

AST · строки 142–156

```
144 Объявляет — using namespace ArrayNodeVertexNames;
146 Возвращает FVertexInterface{ FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerGet)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputLeftArray), InArrayDataTypeName,METASOUND_GET_PARAM_METADATA(InputLeftArray)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputRightArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputRightArray)) ), FOutputVertexInterface( FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputArrayConcat), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(OutputArrayConcat), EVertexAccessType::Reference) ) }
```

<a id="sym-682580"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 158 · function

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetInterface(const FName & InArrayDataTypeName)
```

AST · строки 158–176

```
160 Объявляет — using namespace ArrayNodeVertexNames;
162 Возвращает FVertexInterface { FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerGet)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputArray)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStartIndex)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEndIndex)) ), FOutputVertexInterface( FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputArraySubset), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(OutputArraySubset), EVertexAccessType::Reference) ) }
```

<a id="sym-682581"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 178 · function

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexInterface(const FName & InArrayDataTypeName)
```

AST · строки 178–190

```
180 Объявляет — using namespace ArrayNodeVertexNames;
182 Возвращает FVertexInterface { FInputVertexInterface( FInputDataVertex(METASOUND_GET_PARAM_NAME(InputArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputArray)) ), FOutputVertexInterface( TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputLastIndex)) ) }
```

<a id="sym-682582"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 192 · function

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 192–195

```
194 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, CreateArrayNodeClassName(ArrayNumOperatorName, InArrayDataTypeName), ArrayNumNodeMajorVersion, ArrayNumNodeMinorVersion)
```

<a id="sym-682583"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 197 · function

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 197–200

```
199 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, CreateArrayNodeClassName(ArrayGetOperatorName, InArrayDataTypeName), ArrayGetNodeMajorVersion, ArrayGetNodeMinorVersion)
```

<a id="sym-682584"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 202 · function

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 202–205

```
204 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, CreateArrayNodeClassName(ArraySetOperatorName, InArrayDataTypeName), ArraySetNodeMajorVersion, ArraySetNodeMinorVersion)
```

<a id="sym-682585"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 207 · function

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 207–210

```
209 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, CreateArrayNodeClassName(ArraySubsetOperatorName, InArrayDataTypeName), ArraySubsetNodeMajorVersion, ArraySubsetNodeMinorVersion)
```

<a id="sym-682586"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 212 · function

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 212–215

```
214 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, CreateArrayNodeClassName(ArrayConcatOperatorName, InArrayDataTypeName), ArrayConcatNodeMajorVersion, ArrayConcatNodeMinorVersion)
```

<a id="sym-682587"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 217 · function

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 217–220

```
219 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, CreateArrayNodeClassName(ArrayLastIndexOperatorName, InArrayDataTypeName), ArrayLastIndexNodeMajorVersion, ArrayLastIndexNodeMinorVersion)
```

<a id="sym-682588"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 223 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayTypeDisplayText)
```

AST · строки 223–235

```
225 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArrayNumDisplayNamePattern", "Num ({0})", InArrayTypeDisplayText);
226 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArrayNumDescription", "Number of elements in the array");
228 Объявляет — FNodeClassMetadata NodeClassMetadata = MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArrayNumOperatorName, NodeDisplayName, NodeDescription, CreateArrayNumInterface(InArrayDataTypeName), ArrayNumNodeMajorVersion, ArrayNumNodeMinorVersion);
230 Вызывает NodeClassMetadata.Keywords.Append({ METASOUND_LOCTEXT("ArrayNumKeyword_Length", "length"), METASOUND_LOCTEXT("ArrayNumKeyword_Size", "size"), })
234 Возвращает NodeClassMetadata
```

<a id="sym-682589"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 238 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayTypeDisplayText)
```

AST · строки 238–245

```
240 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArrayGetDisplayNamePattern", "Get ({0})", InArrayTypeDisplayText);
241 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArrayGetDescription", "Get element at index in array.");
242 Объявляет — const FVertexInterface NodeInterface = MetasoundArrayNodesPrivate::CreateArrayGetInterface(InArrayDataTypeName, InElementDataTypeName);
244 Возвращает MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArrayGetOperatorName, NodeDisplayName, NodeDescription, NodeInterface, ArrayGetNodeMajorVersion, ArrayGetNodeMinorVersion)
```

<a id="sym-682590"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 248 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayTypeDisplayText)
```

AST · строки 248–255

```
250 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArraySetDisplayNamePattern", "Set ({0})", InArrayTypeDisplayText);
251 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArraySetDescription", "Set element at index in array.");
252 Объявляет — const FVertexInterface NodeInterface = MetasoundArrayNodesPrivate::CreateArraySetInterface(InArrayDataTypeName, InElementDataTypeName);
254 Возвращает MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArraySetOperatorName, NodeDisplayName, NodeDescription, NodeInterface, ArraySetNodeMajorVersion, ArraySetNodeMinorVersion)
```

<a id="sym-682591"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 258 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

AST · строки 258–271

```
260 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArraySubsetDisplayNamePattern", "Subset ({0})", InArrayDataTypeDisplayText);
261 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArraySubsetDescription", "Subset array on trigger.");
262 Объявляет — const FVertexInterface NodeInterface = MetasoundArrayNodesPrivate::CreateArraySubsetInterface(InArrayDataTypeName);
264 Объявляет — FNodeClassMetadata NodeClassMetadata = MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArraySubsetOperatorName, NodeDisplayName, NodeDescription, NodeInterface, ArraySubsetNodeMajorVersion, ArraySubsetNodeMinorVersion);
266 Вызывает NodeClassMetadata.Keywords.Append({ METASOUND_LOCTEXT("ArraySubsetKeyword_Slice", "slice"), })
270 Возвращает NodeClassMetadata
```

<a id="sym-682592"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 273 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

AST · строки 273–286

```
275 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArrayConcatDisplayNamePattern", "Concatenate ({0})", InArrayDataTypeDisplayText);
276 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArrayConcatDescription", "Concatenates two arrays on trigger.");
277 Объявляет — const FVertexInterface NodeInterface = MetasoundArrayNodesPrivate::CreateArrayConcatInterface(InArrayDataTypeName);
279 Объявляет — FNodeClassMetadata NodeClassMetadata = MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArrayConcatOperatorName, NodeDisplayName, NodeDescription, NodeInterface, ArrayConcatNodeMajorVersion, ArrayConcatNodeMinorVersion);
281 Вызывает NodeClassMetadata.Keywords.Append({ METASOUND_LOCTEXT("ArrayConcatKeyword_Append", "append"), })
285 Возвращает NodeClassMetadata
```

<a id="sym-682593"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodes.cpp, строка 288 · function

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

AST · строки 288–294

```
290 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArrayLastIndexDisplayNamePattern", "Get Last Index ({0})", InArrayDataTypeDisplayText);
291 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArrayLastIndexDescription", "Last index of the array");
292 Объявляет — const FVertexInterface NodeInterface = MetasoundArrayNodesPrivate::CreateArrayLastIndexInterface(InArrayDataTypeName);
293 Возвращает MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArrayLastIndexOperatorName, NodeDisplayName, NodeDescription, NodeInterface, ArrayLastIndexNodeMajorVersion, ArrayLastIndexNodeMinorVersion)
```

<a id="sym-682594"></a>

## Metasound::Frontend::UnregisterNodeIfRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodesRegistration.cpp, строка 11 · function

```
bool Metasound::Frontend::UnregisterNodeIfRegistered(INodeClassRegistry & InRegistry,const FNodeClassRegistryKey & InKey)
```

AST · строки 11–18

```
13 Если (InRegistry.IsNodeRegistered(InKey))
15   Возвращает InRegistry.UnregisterNode(InKey)
17 Возвращает true
```

<a id="sym-682595"></a>

## Metasound::Frontend::UnregisterArrayNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayNodesRegistration.cpp, строка 20 · function

```
bool Metasound::Frontend::UnregisterArrayNodes(const FName & InArrayDataTypeName,const FModuleInfo & InModuleInfo)
```

AST · строки 20–38

```
22 Объявляет — using namespace MetasoundArrayNodesPrivate;
24 Объявляет — bool bSuccess = true;
26 Объявляет — INodeClassRegistry& NodeRegistry = INodeClassRegistry::GetChecked();
28 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, CreateArrayNumNodeClassRegistryKey(InArrayDataTypeName))
29 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, CreateArrayGetNodeClassRegistryKey(InArrayDataTypeName))
30 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, CreateArraySetNodeClassRegistryKey(InArrayDataTypeName))
31 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, CreateArraySubsetNodeClassRegistryKey(InArrayDataTypeName))
32 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, CreateArrayConcatNodeClassRegistryKey(InArrayDataTypeName))
33 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassRegistryKey(InArrayDataTypeName))
34 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, ArrayRandomNodePrivate::CreateArrayRandomNodeClassRegistryKey(InArrayDataTypeName))
35 Записывает в bSuccess значение bSuccess && UnregisterNodeIfRegistered(NodeRegistry, CreateArrayLastIndexNodeClassRegistryKey(InArrayDataTypeName))
37 Возвращает bSuccess
```

<a id="sym-682596"></a>

## Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 43 · function

```
Frontend::FNodeClassRegistryKey Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 43–46

```
45 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, MetasoundArrayNodesPrivate::CreateArrayNodeClassName(ArrayRandomOperatorName, InArrayDataTypeName), ArrayRandomNodeMajorVersion, ArrayRandomNodeMinorVersion)
```

<a id="sym-682597"></a>

## Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 48 · function

```
FVertexInterface Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeInterface(const FName & InArrayDataTypeName,const FName & InElementDataTypeName)
```

AST · строки 48–70

```
50 Объявляет — using namespace ArrayNodeRandomGetVertexNames;
52 Возвращает FVertexInterface { FInputVertexInterface{ TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerNextValue)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerResetSeed)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputRandomArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputRandomArray)), TInputDataVertex<TArray<float>>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputWeights)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSeed), -1), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputNoRepeatOrder), 1), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEnableSharedState), false), TInputConstructorVertex<FEnumSharedStateBehaviorType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSharedStateBehavior), (int32)ESharedStateBehaviorType::SameNodeInComposition) }, FOutputVertexInterface{ TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnNext)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnReset)), FOutputDataVertex(METASOUND_GET_PARAM_NAME(ShuffleOutputValue), InElementDataTypeName, METASOUND_GET_PARAM_METADATA(ShuffleOutputValue), EVertexAccessType::Reference), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputIndex)) } }
```

<a id="sym-682598"></a>

## Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 72 · function

```
FNodeClassMetadata Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayDataTypeDisplayText)
```

AST · строки 72–79

```
74 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("RandomArrayGetNode_OpDisplayNamePattern", "Random Get ({0})", InArrayDataTypeDisplayText);
76 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("RandomArrayGetNode_Description", "Randomly retrieve data from input array using the supplied weights.");
78 Возвращает MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArrayRandomOperatorName, NodeDisplayName, NodeDescription, CreateArrayRandomNodeInterface(InArrayDataTypeName, InElementDataTypeName), ArrayRandomNodeMajorVersion, ArrayRandomNodeMinorVersion)
```

<a id="sym-682599"></a>

## Metasound::FArrayRandomGet::FArrayRandomGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 82 · function

```
Metasound::FArrayRandomGet::FArrayRandomGet(int32 InSeed,int32 InMaxIndex,const TArray<float> & InWeights,int32 InNoRepeatOrder)
```

Передаёт управление UpdateState с аргументами InSeed, InMaxIndex, InWeights, InNoRepeatOrder. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает UpdateState(InSeed, InMaxIndex, InWeights, InNoRepeatOrder)
```

<a id="sym-682600"></a>

## Metasound::FArrayRandomGet::Init

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 87 · function

```
void Metasound::FArrayRandomGet::Init(int32 InSeed,int32 InMaxIndex,const TArray<float> & InWeights,int32 InNoRepeatOrder)
```

Передаёт управление UpdateState с аргументами InSeed, InMaxIndex, InWeights, InNoRepeatOrder. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает UpdateState(InSeed, InMaxIndex, InWeights, InNoRepeatOrder)
```

<a id="sym-682601"></a>

## Metasound::FArrayRandomGet::UpdateState

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 92 · function

```
void Metasound::FArrayRandomGet::UpdateState(int32 InSeed,int32 InMaxIndex,const TArray<float> & InWeights,int32 InNoRepeatOrder)
```

AST · строки 92–99

```
94 Вызывает SetSeed(InSeed)
95 Записывает в MaxIndex значение InMaxIndex
96 Вызывает SetNoRepeatOrder(InNoRepeatOrder)
97 Вызывает check(!InNoRepeatOrder || !PreviousIndicesQueue->IsFull())
98 Вызывает SetRandomWeights(InWeights)
```

<a id="sym-682602"></a>

## Metasound::FArrayRandomGet::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 101 · function

```
void Metasound::FArrayRandomGet::SetSeed(int32 InSeed)
```

AST · строки 101–118

```
103 Если (!bRandomStreamInitialized || InSeed != Seed)
105   Записывает в Seed значение InSeed
106   Если (InSeed == INDEX_NONE)
108     Вызывает RandomStream.Initialize(FPlatformTime::Cycles())
110   Иначе
112     Вызывает RandomStream.Initialize(InSeed)
115   Вызывает ResetSeed()
116   Записывает в bRandomStreamInitialized значение true
```

<a id="sym-682603"></a>

## Metasound::FArrayRandomGet::SetNoRepeatOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 120 · function

```
void Metasound::FArrayRandomGet::SetNoRepeatOrder(int32 InNoRepeatOrder)
```

AST · строки 120–149

```
125 Если (MaxIndex > 2)
128   Если (InNoRepeatOrder == -1)
130     Записывает в InNoRepeatOrder значение MaxIndex / 2
132   Иначе
134     Записывает в InNoRepeatOrder значение FMath::Clamp(InNoRepeatOrder, 0, MaxIndex / 2)
137 Иначе
140   Записывает в InNoRepeatOrder значение 0
143 Если (InNoRepeatOrder != NoRepeatOrder)
145   Записывает в PreviousIndicesQueue значение MakeUnique<TCircularQueue<int32>>(InNoRepeatOrder + 2)
146   Вызывает PreviousIndices.Reset()
147   Записывает в NoRepeatOrder значение InNoRepeatOrder
```

<a id="sym-682604"></a>

## Metasound::FArrayRandomGet::SetRandomWeights

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 151 · function

```
void Metasound::FArrayRandomGet::SetRandomWeights(const TArray<float> & InRandomWeights)
```

AST · строки 151–157

```
153 Если (InRandomWeights != RandomWeights)
155   Записывает в RandomWeights значение InRandomWeights
```

<a id="sym-682605"></a>

## Metasound::FArrayRandomGet::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 159 · function

```
void Metasound::FArrayRandomGet::ResetSeed()
```

Передаёт управление RandomStream.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает RandomStream.Reset()
```

<a id="sym-682606"></a>

## Metasound::FArrayRandomGet::ComputeTotalWeight

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 164 · function

```
float Metasound::FArrayRandomGet::ComputeTotalWeight()
```

AST · строки 164–183

```
166 Объявляет — float TotalWeight = 0.0f;
167 Если (RandomWeights.Num() > 0)
169   Цикл — for (int32 i = 0; i < MaxIndex; ++i)
172     Если (PreviousIndices.Contains(i))
174       Переходит к следующей итерации — continue;
179     Обновляет TotalWeight операцией += с RandomWeights[i % RandomWeights.Num()]
182 Возвращает TotalWeight
```

<a id="sym-682607"></a>

## Metasound::FArrayRandomGet::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 186 · function

```
int32 Metasound::FArrayRandomGet::NextValue()
```

AST · строки 186–267

```
189 Объявляет — bool bHasWeights = RandomWeights.Num() > 0;
190 Объявляет — float TotalWeight = 0.0f;
191 Если (bHasWeights)
193   Записывает в TotalWeight значение ComputeTotalWeight()
194   Если (TotalWeight == 0.0f && PreviousIndices.Num() > 0)
196     Вызывает PreviousIndices.Reset()
197     Вызывает PreviousIndicesQueue->Empty()
198     Записывает в TotalWeight значение ComputeTotalWeight()
202   Записывает в bHasWeights значение (TotalWeight > 0.0f)
205 Если (!bHasWeights)
207   Записывает в TotalWeight значение (float)(FMath::Max(MaxIndex - PreviousIndices.Num(), 1))
209 Вызывает check(TotalWeight > 0.0f)
213 Объявляет — float Choice = RandomStream.FRandRange(0.0f, TotalWeight);
215 Записывает в TotalWeight значение 0.0f
216 Объявляет — int32 ChosenIndex = INDEX_NONE;
217 Цикл — for (int32 i = 0; i < MaxIndex; ++i)
219   Если (PreviousIndices.Contains(i))
221     Переходит к следующей итерации — continue;
224   Объявляет — float NextTotalWeight = TotalWeight;
225   Если (bHasWeights)
227     Вызывает check(RandomWeights.Num() > 0)
228     Обновляет NextTotalWeight операцией += с RandomWeights[i % RandomWeights.Num()]
230   Иначе
232     Обновляет NextTotalWeight операцией += с 1.0f
235   Если (Choice >= TotalWeight && Choice < NextTotalWeight)
237     Записывает в ChosenIndex значение i
238     Выходит из ближайшего цикла или switch — break;
240   Записывает в TotalWeight значение NextTotalWeight
242 Вызывает check(ChosenIndex != INDEX_NONE)
245 Если (NoRepeatOrder > 0)
247   Если (PreviousIndices.Num() == NoRepeatOrder)
249     Вызывает check(PreviousIndicesQueue->Count() == PreviousIndices.Num())
250     Объявляет — int32 OldPrevIndex;
251     Вызывает PreviousIndicesQueue->Dequeue(OldPrevIndex)
252     Вызывает PreviousIndices.Remove(OldPrevIndex)
253     Вызывает check(PreviousIndices.Num() == NoRepeatOrder - 1)
256   Вызывает check(PreviousIndices.Num() < NoRepeatOrder)
257   Вызывает check(!PreviousIndicesQueue->IsFull())
259   Объявляет — bool bSuccess = PreviousIndicesQueue->Enqueue(ChosenIndex);
260   Вызывает check(bSuccess)
261   Вызывает check(!PreviousIndices.Contains(ChosenIndex))
262   Вызывает PreviousIndices.Add(ChosenIndex)
263   Вызывает check(PreviousIndicesQueue->Count() == PreviousIndices.Num())
266 Возвращает ChosenIndex
```

<a id="sym-682608"></a>

## Metasound::FSharedStateRandomGetManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 269 · function

```
FSharedStateRandomGetManager & Metasound::FSharedStateRandomGetManager::Get()
```

Границы Ctags · строки 269–273

```
271 Объявляет — static FSharedStateRandomGetManager RGM;
272 Возвращает RGM
```

<a id="sym-682609"></a>

## Metasound::ShouldStompSharedState

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 275 · function

```
bool Metasound::ShouldStompSharedState(const FArrayRandomGet & InRandomGet,const InitSharedStateArgs InArgs)
```

AST · строки 275–281

```
277 Возвращает InArgs.bIsPreviewSound // If it's a preview sound || InRandomGet.GetMaxIndex() != InArgs.NumElements // Size of Array has changed || InRandomGet.GetNoRepeatOrder() != InArgs.NoRepeatOrder
```

<a id="sym-682610"></a>

## Metasound::FSharedStateRandomGetManager::InitSharedState

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 283 · function

```
void Metasound::FSharedStateRandomGetManager::InitSharedState(InitSharedStateArgs & InArgs)
```

AST · строки 283–302

```
285 Объявляет — FScopeLock Lock(&CritSect);
288 Если (const TUniquePtr<FArrayRandomGet>* FoundExisting = RandomGets.Find(InArgs.SharedStateId))
290   Если (FoundExisting && FoundExisting->IsValid())
292     Объявляет — const FArrayRandomGet& Existing = *FoundExisting->Get();
293     Если (!ShouldStompSharedState(Existing, InArgs))
295       Завершает вызов без значения
301 Вызывает RandomGets.Add(InArgs.SharedStateId, MakeUnique<FArrayRandomGet>(InArgs.Seed, InArgs.NumElements, InArgs.Weights, InArgs.NoRepeatOrder))
```

<a id="sym-682611"></a>

## Metasound::FSharedStateRandomGetManager::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 304 · function

```
int32 Metasound::FSharedStateRandomGetManager::NextValue(const FGuid & InSharedStateId)
```

AST · строки 304–309

```
306 Объявляет — FScopeLock Lock(&CritSect);
307 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
308 Возвращает (*RG)->NextValue()
```

<a id="sym-682612"></a>

## Metasound::FSharedStateRandomGetManager::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 311 · function

```
int32 Metasound::FSharedStateRandomGetManager::NextValue(const FGuid & InSharedStateId,InitSharedStateArgs & InStateArgs)
```

AST · строки 311–317

```
313 Объявляет — FScopeLock Lock(&CritSect);
314 Вызывает InitOrUpdate(InStateArgs)
315 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
316 Возвращает (*RG)->NextValue()
```

<a id="sym-682613"></a>

## Metasound::FSharedStateRandomGetManager::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 319 · function

```
void Metasound::FSharedStateRandomGetManager::SetSeed(const FGuid & InSharedStateId,int32 InSeed)
```

AST · строки 319–324

```
321 Объявляет — FScopeLock Lock(&CritSect);
322 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
323 Вызывает (*RG)->SetSeed(InSeed)
```

<a id="sym-682614"></a>

## Metasound::FSharedStateRandomGetManager::SetNoRepeatOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 326 · function

```
void Metasound::FSharedStateRandomGetManager::SetNoRepeatOrder(const FGuid & InSharedStateId,int32 InNoRepeatOrder)
```

AST · строки 326–331

```
328 Объявляет — FScopeLock Lock(&CritSect);
329 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
330 Вызывает (*RG)->SetNoRepeatOrder(InNoRepeatOrder)
```

<a id="sym-682615"></a>

## Metasound::FSharedStateRandomGetManager::SetRandomWeights

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 333 · function

```
void Metasound::FSharedStateRandomGetManager::SetRandomWeights(const FGuid & InSharedStateId,const TArray<float> & InRandomWeights)
```

AST · строки 333–338

```
335 Объявляет — FScopeLock Lock(&CritSect);
336 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
337 Вызывает (*RG)->SetRandomWeights(InRandomWeights)
```

<a id="sym-682616"></a>

## Metasound::FSharedStateRandomGetManager::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 340 · function

```
void Metasound::FSharedStateRandomGetManager::ResetSeed(const FGuid & InSharedStateId)
```

AST · строки 340–345

```
342 Объявляет — FScopeLock Lock(&CritSect);
343 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
344 Вызывает (*RG)->ResetSeed()
```

<a id="sym-682617"></a>

## Metasound::FSharedStateRandomGetManager::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 347 · function

```
void Metasound::FSharedStateRandomGetManager::ResetSeed(const FGuid & InSharedStateId,InitSharedStateArgs & InStateArgs)
```

AST · строки 347–353

```
349 Объявляет — FScopeLock Lock(&CritSect);
350 Вызывает InitOrUpdate(InStateArgs)
351 Объявляет — TUniquePtr<FArrayRandomGet>* RG = RandomGets.Find(InSharedStateId);
352 Вызывает (*RG)->ResetSeed()
```

<a id="sym-682618"></a>

## Metasound::FSharedStateRandomGetManager::InitOrUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayRandomNode.cpp, строка 355 · function

```
void Metasound::FSharedStateRandomGetManager::InitOrUpdate(InitSharedStateArgs & InStateArgs)
```

AST · строки 355–365

```
357 Если (TUniquePtr<FArrayRandomGet>* FoundExisting = RandomGets.Find(InStateArgs.SharedStateId))
359   Вызывает (*FoundExisting)->UpdateState(InStateArgs.Seed, InStateArgs.NumElements, InStateArgs.Weights, InStateArgs.NoRepeatOrder)
361 Иначе
363   Вызывает RandomGets.Add(InStateArgs.SharedStateId, MakeUnique<FArrayRandomGet>(InStateArgs.Seed, InStateArgs.NumElements, InStateArgs.Weights, InStateArgs.NoRepeatOrder))
```

<a id="sym-682619"></a>

## Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 16 · function

```
Frontend::FNodeClassRegistryKey Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

AST · строки 16–19

```
18 Возвращает Frontend::FNodeClassRegistryKey(EMetasoundFrontendClassType::External, MetasoundArrayNodesPrivate::CreateArrayNodeClassName(ArrayShuffleOperatorName, InArrayDataTypeName), ArrayShuffleNodeMajorVersion, ArrayShuffleNodeMinorVersion)
```

<a id="sym-682620"></a>

## Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 21 · function

```
FVertexInterface Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeInterface(const FName & InArrayDataTypeName,const FName & InElementDataTypeName)
```

AST · строки 21–42

```
23 Объявляет — using namespace ArrayNodeShuffleVertexNames;
25 Возвращает FVertexInterface { FInputVertexInterface{ TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerNext)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerShuffle)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerReset)), FInputDataVertex(METASOUND_GET_PARAM_NAME(InputShuffleArray), InArrayDataTypeName, METASOUND_GET_PARAM_METADATA(InputShuffleArray)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputShuffleSeed), -1), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAutoShuffle), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputShuffleEnableSharedState), false) }, FOutputVertexInterface{ TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnNext)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnShuffle)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnResetSeed)), FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputShuffledValue), InElementDataTypeName, METASOUND_GET_PARAM_METADATA(OutputShuffledValue), EVertexAccessType::Reference) } }
```

<a id="sym-682621"></a>

## Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 44 · function

```
FNodeClassMetadata Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayDataTypeDisplayText)
```

AST · строки 44–50

```
46 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ArrayOpArrayShuffleDisplayNamePattern", "Shuffle ({0})", InArrayDataTypeDisplayText);
47 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ArrayOpArrayShuffleDescription", "Output next element of a shuffled array on trigger.");
49 Возвращает MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(InArrayDataTypeName, ArrayShuffleOperatorName, NodeDisplayName, NodeDescription, CreateArrayShuffleNodeInterface(InArrayDataTypeName, InElementDataTypeName), ArrayShuffleNodeMajorVersion, ArrayShuffleNodeMinorVersion)
```

<a id="sym-682622"></a>

## Metasound::FArrayIndexShuffler::FArrayIndexShuffler

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 57 · function

```
Metasound::FArrayIndexShuffler::FArrayIndexShuffler(int32 InSeed,int32 InMaxIndices)
```

Передаёт управление Init с аргументами InSeed, InMaxIndices. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Init(InSeed, InMaxIndices)
```

<a id="sym-682623"></a>

## Metasound::FArrayIndexShuffler::Init

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 62 · function

```
void Metasound::FArrayIndexShuffler::Init(int32 InSeed,int32 InMaxIndices)
```

AST · строки 62–74

```
64 Вызывает SetSeed(InSeed)
65 Если (InMaxIndices > 0)
67   Вызывает ShuffleIndices.AddUninitialized(InMaxIndices)
68   Цикл — for (int32 i = 0; i < ShuffleIndices.Num(); ++i)
70     Записывает в ShuffleIndices[i] значение i
72   Вызывает ShuffleArray()
```

<a id="sym-682624"></a>

## Metasound::FArrayIndexShuffler::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 76 · function

```
void Metasound::FArrayIndexShuffler::SetSeed(int32 InSeed)
```

AST · строки 76–88

```
78 Если (InSeed == INDEX_NONE)
80   Вызывает RandomStream.Initialize(FPlatformTime::Cycles())
82 Иначе
84   Вызывает RandomStream.Initialize(InSeed)
87 Вызывает ResetSeed()
```

<a id="sym-682625"></a>

## Metasound::FArrayIndexShuffler::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 90 · function

```
void Metasound::FArrayIndexShuffler::ResetSeed()
```

Передаёт управление RandomStream.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает RandomStream.Reset()
```

<a id="sym-682626"></a>

## Metasound::FArrayIndexShuffler::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 95 · function

```
bool Metasound::FArrayIndexShuffler::NextValue(bool bAutoShuffle,int32 & OutIndex)
```

AST · строки 95–117

```
97 Объявляет — bool bShuffled = false;
98 Если (CurrentIndex == ShuffleIndices.Num())
100   Если (bAutoShuffle)
102     Вызывает ShuffleArray()
103     Записывает в bShuffled значение true
105   Иначе
107     Записывает в CurrentIndex значение 0
111 Вызывает check(CurrentIndex < ShuffleIndices.Num())
112 Записывает в PrevValue значение ShuffleIndices[CurrentIndex]
113 Записывает в OutIndex значение PrevValue
114 Операция — ++CurrentIndex
116 Возвращает bShuffled
```

<a id="sym-682627"></a>

## Metasound::FArrayIndexShuffler::ShuffleArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 120 · function

```
void Metasound::FArrayIndexShuffler::ShuffleArray()
```

AST · строки 120–136

```
123 Цикл — for (int32 i = 0; i < ShuffleIndices.Num(); ++i)
125   Вызывает RandomSwap(i, 0, ShuffleIndices.Num() - 1)
129 Записывает в CurrentIndex значение 0
132 Если (ShuffleIndices.Num() > 1 && ShuffleIndices[CurrentIndex] == PrevValue)
134   Вызывает RandomSwap(0, 1, ShuffleIndices.Num() - 1)
```

<a id="sym-682628"></a>

## Metasound::FArrayIndexShuffler::RandomSwap

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 138 · function

```
void Metasound::FArrayIndexShuffler::RandomSwap(int32 InCurrentIndex,int32 InStartIndex,int32 InEndIndex)
```

AST · строки 138–144

```
140 Объявляет — int32 ShuffleIndex = RandomStream.RandRange(InStartIndex, InEndIndex);
141 Объявляет — int32 Temp = ShuffleIndices[ShuffleIndex];
142 Записывает в ShuffleIndices[ShuffleIndex] значение ShuffleIndices[InCurrentIndex]
143 Записывает в ShuffleIndices[InCurrentIndex] значение Temp
```

<a id="sym-682629"></a>

## Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetInputNamespaceName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 148 · function

```
const FVertexName & Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetInputNamespaceName()
```

Границы Ctags · строки 148–152

```
150 Объявляет — static const FVertexName Name = TEXT("Namespace");
151 Возвращает Name
```

<a id="sym-682630"></a>

## Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetInputArraySizeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 154 · function

```
const FVertexName & Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetInputArraySizeName()
```

Границы Ctags · строки 154–158

```
156 Объявляет — static const FVertexName Name = TEXT("Array Size");
157 Возвращает Name
```

<a id="sym-682631"></a>

## Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetInputSeedName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 160 · function

```
const FVertexName & Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetInputSeedName()
```

Границы Ctags · строки 160–164

```
162 Объявляет — static const FVertexName Name = TEXT("Seed");
163 Возвращает Name
```

<a id="sym-682632"></a>

## Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetOutputArrayKeyName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundArrayShuffleNode.cpp, строка 166 · function

```
const FVertexName & Metasound::ArrayNodeGetGlobalArrayKeyVertexNames::GetOutputArrayKeyName()
```

Границы Ctags · строки 166–170

```
168 Объявляет — static const FVertexName Name = TEXT("Global Array Key");
169 Возвращает Name
```

<a id="sym-682633"></a>

## Metasound::Frontend::AssetBasePrivate::DepthFirstTraversal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 58 · function

```
void Metasound::Frontend::AssetBasePrivate::DepthFirstTraversal(const FMetasoundAssetBase & InInitAsset,TFunctionRef<TSet<const FMetasoundAssetBase * > (const FMetasoundAssetBase &)> InVisitFunction)
```

AST · строки 58–75

```
61 Объявляет — TArray<const FMetasoundAssetBase*> Stack({ &InInitAsset });
62 Объявляет — TSet<const FMetasoundAssetBase*> Visited;
64 Цикл с условием — while (!Stack.IsEmpty())
66   Объявляет — const FMetasoundAssetBase* CurrentNode = Stack.Pop();
67   Если (!Visited.Contains(CurrentNode))
69     Объявляет — TArray<const FMetasoundAssetBase*> Children = InVisitFunction(*CurrentNode).Array();
70     Вызывает Stack.Append(Children)
72     Вызывает Visited.Add(CurrentNode)
```

<a id="sym-682634"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::FDocumentNodeRegistryEntryForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 84 · function

```
Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::FDocumentNodeRegistryEntryForSerialization(const FMetasoundFrontendDocument & InDocument,const FTopLevelAssetPath & InAssetPath)
```

AST · строки 84–91

```
85 Инициализирует — : Interfaces(InDocument.Interfaces) , FrontendClass(InDocument.RootGraph) , AssetPath(InAssetPath)
90 Вызывает FrontendClass.Metadata.SetType(EMetasoundFrontendClassType::External)
```

<a id="sym-682635"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::FDocumentNodeRegistryEntryForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 93 · prototype

```
Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::FDocumentNodeRegistryEntryForSerialization(const FDocumentNodeRegistryEntryForSerialization & InOther)
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682636"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::~FDocumentNodeRegistryEntryForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 95 · prototype

```
Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::~FDocumentNodeRegistryEntryForSerialization()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682637"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 97 · function

```
TUniquePtr<INode> Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::CreateNode(FNodeData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 97–97

```
97 Возвращает nullptr
```

<a id="sym-682638"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 99 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetFrontendClass() const
```

Границы Ctags · строки 99–102

```
101 Возвращает FrontendClass
```

<a id="sym-682639"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetImplementedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 104 · function

```
const TSet<FMetasoundFrontendVersion> * Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetImplementedInterfaces() const
```

Применяет унарный оператор & к Interfaces и возвращает результат.

AST · строки 104–107

```
106 Возвращает &Interfaces
```

<a id="sym-682640"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 109 · function

```
FVertexInterface Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetDefaultVertexInterface() const
```

AST с фрагментами · строки 109–113

```
111 Вызывает UE_LOGF(LogMetaSound, Warning, "Proxy data is not available for non runtime node %ls only used for serialization, so interface will not include object literals. Please ensure calling this function is intended.", *FrontendClass.Metadata.GetClassName().ToString())
112 Возвращает CreateDefaultVertexInterfaceFromClassNoProxy(FrontendClass)
```

<a id="sym-682641"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 115 · function

```
const FClassInterface & Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::GetClassInterface() const
```

Границы Ctags с фрагментами · строки 115–119

```
117 Вызывает UE_LOGF(LogMetaSound, Error, "ClassInterfaces for assets are not available during cook. Cannot create interface for %ls", *FrontendClass.Metadata.GetClassName().ToString())
118 Возвращает InvalidClassInterface
```

<a id="sym-682642"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 121 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::CreateFrontendNodeConfiguration() const
```

AST · строки 121–125

```
124 Возвращает TInstancedStruct<FMetaSoundFrontendNodeConfiguration>()
```

<a id="sym-682643"></a>

## Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 127 · function

```
bool Metasound::Frontend::AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

AST · строки 127–131

```
130 Возвращает !InNodeConfiguration.IsValid()
```

<a id="sym-682644"></a>

## Metasound::Frontend::__anonec83570d0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 151 · function

```
Metasound::Frontend::__anonec83570d0102(IConsoleVariable* Var)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Вызывает CVarMetaSoundBlockRateChanged.Broadcast(Var)
```

<a id="sym-682645"></a>

## Metasound::Frontend::__anonec83570d0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 160 · function

```
Metasound::Frontend::__anonec83570d0202(IConsoleVariable* Var)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Вызывает CVarMetaSoundSampleRateChanged.Broadcast(Var)
```

<a id="sym-682646"></a>

## Metasound::Frontend::GetBlockRateOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 163 · function

```
float Metasound::Frontend::GetBlockRateOverride()
```

AST · строки 163–173

```
165 Если (AssetBasePrivate::BlockRateOverride > 0)
167   Возвращает FMath::Clamp(AssetBasePrivate::BlockRateOverride, GetBlockRateClampRange().GetLowerBoundValue(), GetBlockRateClampRange().GetUpperBoundValue() )
172 Возвращает AssetBasePrivate::BlockRateOverride
```

<a id="sym-682647"></a>

## Metasound::Frontend::GetBlockRateOverrideChangedDelegate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 175 · function

```
FConsoleVariableMulticastDelegate & Metasound::Frontend::GetBlockRateOverrideChangedDelegate()
```

Границы Ctags · строки 175–178

```
177 Возвращает CVarMetaSoundBlockRateChanged
```

<a id="sym-682648"></a>

## Metasound::Frontend::GetSampleRateOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 180 · function

```
int32 Metasound::Frontend::GetSampleRateOverride()
```

AST · строки 180–190

```
182 Если (AssetBasePrivate::SampleRateOverride > 0)
184   Возвращает FMath::Clamp(AssetBasePrivate::SampleRateOverride, GetSampleRateClampRange().GetLowerBoundValue(), GetSampleRateClampRange().GetUpperBoundValue() )
189 Возвращает AssetBasePrivate::SampleRateOverride
```

<a id="sym-682649"></a>

## Metasound::Frontend::GetSampleRateOverrideChangedDelegate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 192 · function

```
FConsoleVariableMulticastDelegate & Metasound::Frontend::GetSampleRateOverrideChangedDelegate()
```

Границы Ctags · строки 192–195

```
194 Возвращает CVarMetaSoundSampleRateChanged
```

<a id="sym-682650"></a>

## Metasound::Frontend::GetBlockRateClampRange

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 197 · function

```
TRange<float> Metasound::Frontend::GetBlockRateClampRange()
```

AST · строки 197–200

```
199 Возвращает TRange<float>(1.f,1000.f)
```

<a id="sym-682651"></a>

## Metasound::Frontend::GetSampleRateClampRange

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 202 · function

```
TRange<int32> Metasound::Frontend::GetSampleRateClampRange()
```

AST · строки 202–205

```
204 Возвращает TRange<int32>(8000, 96000)
```

<a id="sym-682652"></a>

## FMetasoundAssetBase::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 211 · function

```
TSharedPtr<Audio::IProxyData> FMetasoundAssetBase::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 211–265

```
213 Объявляет — using namespace Metasound::Frontend;
215 Если (!IsRegistered())
217   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot make proxy for MetaSound %ls. Derived classes should ensure that they are registered before calling into FMetasoundAssetBase::CreateProxyData", *GetOwningAssetName())
218   Возвращает nullptr
221 Объявляет — const FGraphRegistryKey& Key = GetGraphRegistryKey();
222 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = GetOwningAsset();
225 Если (Proxy)
227   Если (Proxy->GetGraphRegistryKey() != Key)
229     Записывает в Proxy значение nullptr
234 Если (Proxy)
236   Объявляет — int32 Num = Proxy->GetInterfaces().Num();
237   Если (Num != Proxy->GetInterfaces().Union(DocInterface->GetConstDocument().Interfaces).Num())
239     Записывает в Proxy значение nullptr
244 Если (!Proxy)
246   Если (ensure(Key.IsValid()))
248     Объявляет — FMetasoundAssetProxy::FParameters Args;
249     Записывает в Args.Interfaces значение DocInterface->GetConstDocument().Interfaces
250     Записывает в Args.GraphRegistryKey значение Key
251     Записывает в Proxy значение MakeShared<FMetasoundAssetProxy>(Args)
253   Иначе
255     Объявляет — UObject* Owner = GetOwningAsset();
256     Вызывает check(Owner)
257     Объявляет — const UClass* Class = Owner->GetClass();
258     Вызывает check(Class)
259     Объявляет — const FString ClassName = Class->GetName();
260     Вызывает UE_LOGF(LogMetaSound, Error, "Unable to create proxy data. Failed for MetaSound node class '%ls' of UObject class '%ls'", *GetOwningAssetName(), *ClassName)
264 Возвращает Proxy
```

<a id="sym-682653"></a>

## FMetasoundAssetBase::UpdateAndRegisterForExecution

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 267 · function

```
void FMetasoundAssetBase::UpdateAndRegisterForExecution()
```

AST · строки 267–276

```
271 Объявляет — Metasound::Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
272 Объявляет — TArray<FGuid> PageOrder({Metasound::Frontend::DefaultPageID});
273 Записывает в RegOptions.PageOrder значение PageOrder
275 Вызывает UpdateAndRegisterForExecution(RegOptions)
```

<a id="sym-682654"></a>

## FMetasoundAssetBase::UpdateAndRegisterForExecution

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 278 · function

```
void FMetasoundAssetBase::UpdateAndRegisterForExecution(const Metasound::Frontend::FMetaSoundAssetRegistrationOptions & InRegistrationOptions)
```

AST · строки 278–370

```
280 Объявляет — using namespace Metasound;
281 Объявляет — using namespace Metasound::Frontend;
284 Вызывает checkf(IsInGameThread(), TEXT("MetaSound %s graph can only be registered on the GameThread"), *GetOwningAssetName())
285 Вызывает checkf(Metasound::CanEverExecuteGraph(), TEXT("Cannot generate proxies/runtime graph when graph execution is not enabled."))
287 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSoundAssetBase::UpdateAndRegisterForExecution)
288 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MetaSoundAssetBase::UpdateAndRegisterForExecution  asset %s"), *this->GetOwningAssetName()))
289 Если (!InRegistrationOptions.bForceReregister)
291   Если (IsRegistered())
293     Завершает вызов без значения
297 Ветка препроцессора — #if WITH_EDITOR
298   Объявляет — FMetaSoundFrontendDocumentBuilder* DocBuilder = nullptr;
299   Если (InRegistrationOptions.bRebuildReferencedAssetClasses)
301     Вызывает RebuildReferencedAssetClasses()
305 Если (InRegistrationOptions.bRegisterDependencies)
307   Вызывает RegisterAssetDependencies(InRegistrationOptions)
310 Объявляет — UObject* Owner = GetOwningAsset();
311 Вызывает check(Owner)
316 Вызывает IMetaSoundAssetManager::GetChecked().AddOrUpdateFromObject(*Owner)
319 Если (InRegistrationOptions.bAutoUpdate)
321   Ветка препроцессора — #if WITH_EDITORONLY_DATA
322     Объявляет — bool bDidUpdate = false;
325     Если (Owner->IsAsset())
327       Записывает в DocBuilder значение &IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Owner)
328       Объявляет — FAutoUpdateRootGraph AutoUpdateTransform(GetOwningAssetName(), InRegistrationOptions.bAutoUpdateLogWarningOnDroppedConnection);
329       Записывает в bDidUpdate значение AutoUpdateTransform.Transform(*DocBuilder)
331     Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
332       Объявляет — constexpr bool bDidUpdate = false;
335   Ветка препроцессора — #if WITH_EDITOR
336     Если (bDidUpdate || InRegistrationOptions.bForceViewSynchronization)
338       Вызывает GetModifyContext().SetForceRefreshViews()
342 Иначе
344   Ветка препроцессора — #if WITH_EDITOR
345     Если (InRegistrationOptions.bForceViewSynchronization)
347       Вызывает GetModifyContext().SetForceRefreshViews()
352 Ветка препроцессора — #if WITH_EDITOR
355   Если (DocBuilder)
357     Вызывает DocBuilder->CacheRegistryMetadata()
361 Записывает в GraphRegistryKey значение FNodeClassRegistry::Get().RegisterGraph(Owner, InRegistrationOptions.PageOrder)
362 Если (!GraphRegistryKey.IsValid())
364   Объявляет — UClass* Class = Owner->GetClass();
365   Вызывает check(Class)
366   Объявляет — const FString ClassName = Class->GetName();
367   Объявляет — const FString AssetName = Owner->GetName();
368   Вызывает UE_LOGF(LogMetaSound, Error, "Registration failed for MetaSound node class '%ls' of UObject class '%ls'", *AssetName, *ClassName)
```

<a id="sym-682655"></a>

## FMetasoundAssetBase::UpdateAndRegisterForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 374 · function

```
void FMetasoundAssetBase::UpdateAndRegisterForSerialization(FName InCookPlatformName)
```

AST с фрагментами · строки 374–390

```
376 Объявляет — using namespace Metasound::Frontend;
377 Объявляет — FMetaSoundAssetCookOptions CookOptions{ .bStripUnusedPages = !InCookPlatformName.IsNone() };
379 Если (CookOptions.bStripUnusedPages)
381   Объявляет — const IDocumentBuilderRegistry& DocBuilderRegistry = IDocumentBuilderRegistry::GetChecked();
382   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CookOptions.PagesToTarget = DocBuilderRegistry.GetCookedTargetPages(InCookPlatformName);
384   Записывает в CookOptions.PageOrder значение DocBuilderRegistry.GetCookedPageOrder(InCookPlatformName)
385   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
388 Вызывает UpdateAndRegisterForSerialization(CookOptions)
```

<a id="sym-682656"></a>

## FMetasoundAssetBase::UpdateAndRegisterForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 391 · function

```
void FMetasoundAssetBase::UpdateAndRegisterForSerialization(const Metasound::Frontend::FMetaSoundAssetCookOptions & InCookOptions)
```

AST · строки 391–474

```
393 Объявляет — using namespace Metasound;
394 Объявляет — using namespace Metasound::Frontend;
396 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSoundAssetBase::UpdateAndRegisterForSerialization)
399 Если (IsRegistered())
401   Завершает вызов без значения
404 Объявляет — FDocumentIDGenerator::FScopeDeterminism DeterminismScope(true);
405 Вызывает UpdateAndRegisterReferencesForSerialization(InCookOptions)
407 Объявляет — UObject* Owner = GetOwningAsset();
408 Вызывает check(Owner)
410 Вызывает IMetaSoundAssetManager::GetChecked().AddOrUpdateFromObject(*Owner)
412 Объявляет — bool bDidUpdate = false;
414 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Owner);
416 Если (InCookOptions.bStripUnusedPages)
418   Обновляет bDidUpdate операцией |= с StripUnusedPages(DocBuilder, InCookOptions.PagesToTarget, InCookOptions.PageOrder)
422 Ветка препроцессора — #if WITH_EDITORONLY_DATA
423   Объявляет — constexpr bool bAutoUpdateLogWarningOnDroppedConnection = true;
424   Объявляет — FAutoUpdateRootGraph AutoUpdateTransform(GetOwningAssetName(), bAutoUpdateLogWarningOnDroppedConnection);
425   Обновляет bDidUpdate операцией |= с AutoUpdateTransform.Transform(DocBuilder)
428 Ветка препроцессора — #if WITH_EDITOR
429   Если (bDidUpdate)
431     Вызывает GetModifyContext().SetForceRefreshViews()
435 Ветка препроцессора — #if WITH_EDITOR
438   Вызывает DocBuilder.CacheRegistryMetadata()
443 Объявляет — const bool bContainsTemplateDependency = DocBuilder.ContainsDependencyOfType(EMetasoundFrontendClassType::Template);
444 Если (bContainsTemplateDependency)
446   Вызывает DocBuilder.TransformTemplateNodes()
449 Если (GraphRegistryKey.IsValid())
451   Вызывает FNodeClassRegistry::Get().UnregisterNode(GraphRegistryKey.NodeKey)
452   Записывает в GraphRegistryKey значение { }
458 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(Owner);
459 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
460 Объявляет — const FTopLevelAssetPath AssetPath = DocInterface->GetAssetPathChecked();
461 Объявляет — TUniquePtr<INodeClassRegistryEntry> RegistryEntry = MakeUnique<AssetBasePrivate::FDocumentNodeRegistryEntryForSerialization>(Document, AssetPath);
463 Объявляет — const FNodeClassRegistryKey NodeKey = FNodeClassRegistry::Get().RegisterNode(MoveTemp(RegistryEntry));
464 Записывает в GraphRegistryKey значение FGraphRegistryKey { NodeKey, AssetPath, Owner->GetUniqueID()}
467 Если (!GraphRegistryKey.IsValid())
469   Объявляет — const UClass* Class = Owner->GetClass();
470   Вызывает check(Class)
471   Объявляет — const FString ClassName = Class->GetName();
472   Вызывает UE_LOGF(LogMetaSound, Error, "Presave failed for MetaSound node class '%ls' of UObject class '%ls'", *GetOwningAssetName(), *ClassName)
```

<a id="sym-682657"></a>

## FMetasoundAssetBase::OnNotifyBeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 477 · function

```
void FMetasoundAssetBase::OnNotifyBeginDestroy()
```

AST · строки 477–504

```
479 Объявляет — using namespace Metasound;
480 Объявляет — using namespace Metasound::Frontend;
482 Объявляет — UObject* OwningAsset = GetOwningAsset();
483 Вызывает check(OwningAsset)
487 Если (Metasound::CanEverExecuteGraph())
489   Вызывает UnregisterGraphWithFrontend()
491 Иначе
493   Если (GraphRegistryKey.IsValid())
495     Вызывает FNodeClassRegistry::Get().UnregisterNode(GraphRegistryKey.NodeKey)
496     Записывает в GraphRegistryKey значение { }
500 Если (IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get())
502   Вызывает AssetManager->RemoveAsset(*OwningAsset)
503 Операция — ;
```

<a id="sym-682658"></a>

## FMetasoundAssetBase::UnregisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 506 · function

```
void FMetasoundAssetBase::UnregisterGraphWithFrontend()
```

AST · строки 506–529

```
508 Объявляет — using namespace Metasound;
509 Объявляет — using namespace Metasound::Frontend;
510 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSoundAssetBase::UnregisterGraphWithFrontend)
512 Вызывает check(IsInGameThread())
513 Вызывает checkf(Metasound::CanEverExecuteGraph(), TEXT("If execution is not supported, UnregisterNode must be called directly to avoid async attempt at destroying runtime graph that does not exist."))
515 Если (GraphRegistryKey.IsValid())
517   Объявляет — UObject* OwningAsset = GetOwningAsset();
518   Если (ensureAlways(OwningAsset))
520     Объявляет — const bool bSuccess = FNodeClassRegistry::Get().UnregisterGraph(GraphRegistryKey, OwningAsset);
521     Если (!bSuccess)
523       Вызывает UE_LOGF(LogMetaSound, Verbose, "Failed to unregister node with key %ls for asset %ls. No registry entry exists with that key.", *GraphRegistryKey.ToString(), *GetOwningAssetName())
527   Записывает в GraphRegistryKey значение { }
```

<a id="sym-682659"></a>

## FMetasoundAssetBase::IsInterfaceDeclared

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 531 · function

```
bool FMetasoundAssetBase::IsInterfaceDeclared(const FMetasoundFrontendVersion & InVersion) const
```

AST · строки 531–536

```
533 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = GetOwningAsset();
534 Вызывает check(DocInterface.GetObject())
535 Возвращает DocInterface->GetConstDocument().Interfaces.Contains(InVersion)
```

<a id="sym-682660"></a>

## FMetasoundAssetBase::VersionAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 539 · function

```
bool FMetasoundAssetBase::VersionAsset(FMetaSoundFrontendDocumentBuilder & Builder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–542

```
541 Возвращает false
```

<a id="sym-682661"></a>

## FMetasoundAssetBase::CacheRegistryMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 546 · function

```
void FMetasoundAssetBase::CacheRegistryMetadata()
```

AST · строки 546–556

```
548 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSoundAssetBase::CacheRegistryMetadata)
550 Объявляет — using namespace Metasound::Frontend;
552 Объявляет — UObject* Owner = GetOwningAsset();
553 Вызывает check(Owner)
554 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Owner);
555 Вызывает DocBuilder.CacheRegistryMetadata()
```

<a id="sym-682662"></a>

## FMetasoundAssetBase::GetModifyContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 558 · function

```
FMetasoundFrontendDocumentModifyContext & FMetasoundAssetBase::GetModifyContext()
```

Границы Ctags · строки 558–565

```
562 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = GetOwningAsset();
563 Вызывает check(DocInterface.GetObject())
564 Возвращает DocInterface->GetConstDocument().Metadata.ModifyContext
```

<a id="sym-682663"></a>

## FMetasoundAssetBase::GetConstModifyContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 567 · function

```
const FMetasoundFrontendDocumentModifyContext & FMetasoundAssetBase::GetConstModifyContext() const
```

Границы Ctags · строки 567–572

```
569 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = GetOwningAsset();
570 Вызывает check(DocInterface.GetObject())
571 Возвращает DocInterface->GetConstDocument().Metadata.ModifyContext
```

<a id="sym-682664"></a>

## FMetasoundAssetBase::IsRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 576 · function

```
bool FMetasoundAssetBase::IsRegistered() const
```

AST · строки 576–581

```
578 Объявляет — using namespace Metasound::Frontend;
580 Возвращает GraphRegistryKey.IsValid()
```

<a id="sym-682665"></a>

## FMetasoundAssetBase::IsReferencedAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 583 · function

```
bool FMetasoundAssetBase::IsReferencedAsset(const FMetasoundAssetBase & InAsset) const
```

AST · строки 583–617

```
585 Объявляет — using namespace Metasound::Frontend;
587 Объявляет — bool bIsReferenced = false;
588 Объявляет — const FString InAssetKey = InAsset.GetGraphRegistryKey().NodeKey.ToString();
589 Вызывает AssetBasePrivate::DepthFirstTraversal(*this, [&](const FMetasoundAssetBase& ChildAsset) { TSet<const FMetasoundAssetBase*> Children; if (&ChildAsset == &InAsset) { bIsReferenced = true; return Children; } // It's possible the referenced asset has been unloaded, // but is in the process of being reloaded, // so the asset may not be registered in the asset manager yet // but the class key can still be checked const TSet<FString>& AssetClassKeys = ChildAsset.GetReferencedAssetClassKeys(); if (AssetClassKeys.Contains(InAssetKey)) { bIsReferenced = true; return Children; } TArray<FMetasoundAssetBase*> ChildRefs; ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(ChildAsset, ChildRefs)); Algo::Transform(ChildRefs, Children, [](FMetasoundAssetBase* Child) { return Child; }); return Children; })
616 Возвращает bIsReferenced
```

<a id="sym-682666"></a>

## FMetasoundAssetBase::IsReferencedAsset::__anonec83570d0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 590 · function

```
FMetasoundAssetBase::IsReferencedAsset::__anonec83570d0302(const FMetasoundAssetBase& ChildAsset)
```

Лямбда AST · строки 590–614

```
589 Захват лямбды — [&]
591 Объявляет — TSet<const FMetasoundAssetBase*> Children;
592 Если (&ChildAsset == &InAsset)
594   Записывает в bIsReferenced значение true
595   Возвращает Children
602 Объявляет — const TSet<FString>& AssetClassKeys = ChildAsset.GetReferencedAssetClassKeys();
603 Если (AssetClassKeys.Contains(InAssetKey))
605   Записывает в bIsReferenced значение true
606   Возвращает Children
609 Объявляет — TArray<FMetasoundAssetBase*> ChildRefs;
610 Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(ChildAsset, ChildRefs))
612 Вызывает Algo::Transform(ChildRefs, Children, [](FMetasoundAssetBase* Child) { return Child; })
613 Возвращает Children
```

<a id="sym-682667"></a>

## FMetasoundAssetBase::IsReferencedAsset::__anonec83570d0302::__anonec83570d0402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 612 · function

```
FMetasoundAssetBase::IsReferencedAsset::__anonec83570d0302::__anonec83570d0402(FMetasoundAssetBase* Child)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — []
612 Возвращает Child
```

<a id="sym-682668"></a>

## FMetasoundAssetBase::AddingReferenceCausesLoop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 619 · function

```
bool FMetasoundAssetBase::AddingReferenceCausesLoop(const FMetasoundAssetBase & InMetaSound) const
```

AST · строки 619–641

```
621 Объявляет — using namespace Metasound::Frontend;
623 Объявляет — bool bCausesLoop = false;
624 Объявляет — const FMetasoundAssetBase* Parent = this;
625 Вызывает AssetBasePrivate::DepthFirstTraversal(InMetaSound, [&](const FMetasoundAssetBase& ChildAsset) { TSet<const FMetasoundAssetBase*> Children; if (Parent == &ChildAsset) { bCausesLoop = true; return Children; } TArray<FMetasoundAssetBase*> ChildRefs; ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(ChildAsset, ChildRefs)); Algo::Transform(ChildRefs, Children, [](FMetasoundAssetBase* Child) { return Child; }); return Children; })
640 Возвращает bCausesLoop
```

<a id="sym-682669"></a>

## FMetasoundAssetBase::AddingReferenceCausesLoop::__anonec83570d0502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 626 · function

```
FMetasoundAssetBase::AddingReferenceCausesLoop::__anonec83570d0502(const FMetasoundAssetBase& ChildAsset)
```

Лямбда AST · строки 626–638

```
625 Захват лямбды — [&]
627 Объявляет — TSet<const FMetasoundAssetBase*> Children;
628 Если (Parent == &ChildAsset)
630   Записывает в bCausesLoop значение true
631   Возвращает Children
634 Объявляет — TArray<FMetasoundAssetBase*> ChildRefs;
635 Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(ChildAsset, ChildRefs))
636 Вызывает Algo::Transform(ChildRefs, Children, [](FMetasoundAssetBase* Child) { return Child; })
637 Возвращает Children
```

<a id="sym-682670"></a>

## FMetasoundAssetBase::AddingReferenceCausesLoop::__anonec83570d0502::__anonec83570d0602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 636 · function

```
FMetasoundAssetBase::AddingReferenceCausesLoop::__anonec83570d0502::__anonec83570d0602(FMetasoundAssetBase* Child)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — []
636 Возвращает Child
```

<a id="sym-682671"></a>

## FMetasoundAssetBase::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 644 · function

```
FText FMetasoundAssetBase::GetDisplayName(FString && InTypeName) const
```

AST · строки 644–659

```
646 Объявляет — using namespace Metasound::Frontend;
648 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(GetOwningAsset());
649 Объявляет — TConstStructView<FMetaSoundFrontendDocumentTemplate> Template = DocInterface->GetConstDocument().Template;
650 Если (Template.IsValid())
652   Объявляет — const UScriptStruct* Struct = Template.GetScriptStruct();
653   Вызывает check(Struct)
654   Возвращает FText::Format(LOCTEXT("DocTemplateDisplayNameFormat", "{0} ({1})"), FText::FromString(MoveTemp(InTypeName)), Struct->GetDisplayNameText())
657 Возвращает FText::FromString(MoveTemp(InTypeName))
```

<a id="sym-682672"></a>

## FMetasoundAssetBase::MarkMetasoundDocumentDirty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 662 · function

```
bool FMetasoundAssetBase::MarkMetasoundDocumentDirty() const
```

AST · строки 662–669

```
664 Если (const UObject* OwningAsset = GetOwningAsset())
666   Возвращает OwningAsset->MarkPackageDirty()
668 Возвращает false
```

<a id="sym-682673"></a>

## FMetasoundAssetBase::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 671 · function

```
Metasound::Frontend::FDocumentHandle FMetasoundAssetBase::GetDocumentHandle(bool bReloadBuilder)
```

AST с фрагментами · строки 671–676

```
673 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Metasound::Frontend::IDocumentController::CreateDocumentHandle(GetDocumentAccessPtr(bReloadBuilder), bReloadBuilder);
675 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-682674"></a>

## FMetasoundAssetBase::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 678 · function

```
Metasound::Frontend::FConstDocumentHandle FMetasoundAssetBase::GetDocumentHandle() const
```

AST · строки 678–681

```
680 Возвращает Metasound::Frontend::IDocumentController::CreateDocumentHandle(GetDocumentConstAccessPtr())
```

<a id="sym-682675"></a>

## FMetasoundAssetBase::GetRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 683 · function

```
Metasound::Frontend::FGraphHandle FMetasoundAssetBase::GetRootGraphHandle()
```

AST · строки 683–686

```
685 Возвращает GetDocumentHandle()->GetRootGraph()
```

<a id="sym-682676"></a>

## FMetasoundAssetBase::GetRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 688 · function

```
Metasound::Frontend::FConstGraphHandle FMetasoundAssetBase::GetRootGraphHandle() const
```

AST · строки 688–691

```
690 Возвращает GetDocumentHandle()->GetRootGraph()
```

<a id="sym-682677"></a>

## FMetasoundAssetBase::ImportFromJSON

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 693 · function

```
bool FMetasoundAssetBase::ImportFromJSON(const FString & InJSON)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 693–696

```
695 Возвращает false
```

<a id="sym-682678"></a>

## FMetasoundAssetBase::ImportFromJSONAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 698 · function

```
bool FMetasoundAssetBase::ImportFromJSONAsset(const FString & InAbsolutePath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 698–701

```
700 Возвращает false
```

<a id="sym-682679"></a>

## FMetasoundAssetBase::GetConstDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 703 · function

```
const FMetasoundFrontendDocument & FMetasoundAssetBase::GetConstDocumentChecked() const
```

Границы Ctags · строки 703–709

```
705 Объявляет — const UObject* Owner = GetOwningAsset();
706 Вызывает check(Owner)
707 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = Owner;
708 Возвращает DocInterface->GetConstDocument()
```

<a id="sym-682680"></a>

## FMetasoundAssetBase::GetDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 711 · function

```
FMetasoundFrontendDocument & FMetasoundAssetBase::GetDocumentChecked()
```

Границы Ctags с фрагментами · строки 711–719

```
713 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetasoundFrontendDocument* Document = GetDocumentAccessPtr().Get();
715 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check(nullptr != Document);
718 Возвращает *Document
```

<a id="sym-682681"></a>

## FMetasoundAssetBase::GetGraphRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 721 · function

```
const Metasound::Frontend::FGraphRegistryKey & FMetasoundAssetBase::GetGraphRegistryKey() const
```

Границы Ctags · строки 721–724

```
723 Возвращает GraphRegistryKey
```

<a id="sym-682682"></a>

## FMetasoundAssetBase::GetOwningAssetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 726 · function

```
FString FMetasoundAssetBase::GetOwningAssetName() const
```

AST · строки 726–733

```
728 Если (const UObject* OwningAsset = GetOwningAsset())
730   Возвращает OwningAsset->GetPathName()
732 Возвращает FString()
```

<a id="sym-682683"></a>

## FMetasoundAssetBase::RebuildReferencedAssetClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 736 · function

```
void FMetasoundAssetBase::RebuildReferencedAssetClasses()
```

AST · строки 736–744

```
738 Объявляет — using namespace Metasound::Frontend;
740 Объявляет — IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
741 Вызывает AssetManager.AddAssetReferences(*this)
742 Объявляет — TSet<IMetaSoundAssetManager::FAssetRef> ReferencedAssetClasses = AssetManager.GetReferencedAssets(*this);
743 Вызывает SetReferencedAssets(MoveTemp(ReferencedAssetClasses))
```

<a id="sym-682684"></a>

## FMetasoundAssetBase::RegisterAssetDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 747 · function

```
void FMetasoundAssetBase::RegisterAssetDependencies(const Metasound::Frontend::FMetaSoundAssetRegistrationOptions & InRegistrationOptions)
```

AST · строки 747–759

```
749 Объявляет — using namespace Metasound::Frontend;
751 Объявляет — TArray<FMetasoundAssetBase*> References = GetReferencedAssets();
752 Перебор — for (FMetasoundAssetBase* Reference : References)
754   Если (InRegistrationOptions.bForceReregister || !Reference->IsRegistered())
756     Вызывает Reference->UpdateAndRegisterForExecution(InRegistrationOptions)
```

<a id="sym-682685"></a>

## FMetasoundAssetBase::UpdateAndRegisterReferencesForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 762 · function

```
void FMetasoundAssetBase::UpdateAndRegisterReferencesForSerialization(const Metasound::Frontend::FMetaSoundAssetCookOptions & InCookOptions)
```

AST · строки 762–774

```
764 Объявляет — using namespace Metasound::Frontend;
766 Объявляет — TArray<FMetasoundAssetBase*> References = GetReferencedAssets();
767 Перебор — for (FMetasoundAssetBase* Reference : References)
769   Если (!Reference->IsRegistered())
771     Вызывает Reference->UpdateAndRegisterForSerialization(InCookOptions)
```

<a id="sym-682686"></a>

## FMetasoundAssetBase::GetVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 776 · function

```
bool FMetasoundAssetBase::GetVersionedOnLoad() const
```

AST · строки 776–779

```
778 Возвращает bVersionedOnLoad
```

<a id="sym-682687"></a>

## FMetasoundAssetBase::ClearVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 781 · function

```
void FMetasoundAssetBase::ClearVersionedOnLoad()
```

Выполняет присваивание bVersionedOnLoad из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 781–784

```
783 Записывает в bVersionedOnLoad значение false
```

<a id="sym-682688"></a>

## FMetasoundAssetBase::SetVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 786 · function

```
void FMetasoundAssetBase::SetVersionedOnLoad()
```

Выполняет присваивание bVersionedOnLoad из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 786–789

```
788 Записывает в bVersionedOnLoad значение true
```

<a id="sym-682689"></a>

## FMetasoundAssetProxy::FMetasoundAssetProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 792 · function

```
FMetasoundAssetProxy::FMetasoundAssetProxy(const FParameters & InParams)
```

AST · строки 792–796

```
794 Записывает в Interfaces значение InParams.Interfaces
795 Записывает в GraphRegistryKey значение InParams.GraphRegistryKey
```

<a id="sym-682690"></a>

## FMetasoundAssetProxy::FMetasoundAssetProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 798 · function

```
FMetasoundAssetProxy::FMetasoundAssetProxy(const FMetasoundAssetProxy & Other)
```

AST · строки 798–802

```
800 Записывает в Interfaces значение Other.Interfaces
801 Записывает в GraphRegistryKey значение Other.GraphRegistryKey
```

<a id="sym-682691"></a>

## FMetasoundAssetProxy::GetGraphRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 804 · function

```
const Metasound::Frontend::FGraphRegistryKey & FMetasoundAssetProxy::GetGraphRegistryKey() const
```

Границы Ctags · строки 804–807

```
806 Возвращает GraphRegistryKey
```

<a id="sym-682692"></a>

## FMetasoundAssetProxy::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 809 · function

```
const Metasound::IGraph * FMetasoundAssetProxy::GetGraph() const
```

AST · строки 809–817

```
811 Объявляет — using namespace Metasound::Frontend;
812 Если (GraphRegistryKey.IsValid())
814   Возвращает INodeClassRegistry::Get()->GetGraph(GraphRegistryKey).Get()
816 Возвращает nullptr
```

<a id="sym-682693"></a>

## FMetasoundAssetProxy::GetInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetBase.cpp, строка 819 · function

```
const TSet<FMetasoundFrontendVersion> & FMetasoundAssetProxy::GetInterfaces() const
```

Границы Ctags · строки 819–822

```
821 Возвращает Interfaces
```

<a id="sym-682694"></a>

## Metasound::Frontend::AssetTagsPrivate::DeserializeTagFromJson

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 35 · function

```
bool Metasound::Frontend::AssetTagsPrivate::DeserializeTagFromJson(const FAssetData & InAssetData,FName TagName,TStructType & OutStruct)
```

AST · строки 35–44

```
37 Объявляет — FString TagString;
38 Объявляет — const bool bTagDataFound = InAssetData.GetTagValue(TagName, TagString);
39 Если (bTagDataFound)
41   Возвращает FJsonObjectConverter::JsonObjectStringToUStruct(TagString, &OutStruct)
43 Возвращает false
```

<a id="sym-682695"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 49 · function

```
FMetaSoundDocumentInfo::FMetaSoundDocumentInfo()
```

AST · строки 49–52

```
50 Инициализирует — : bIsPreset(0)
51 Пустое тело функции.
```

<a id="sym-682696"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 54 · function

```
FMetaSoundDocumentInfo::FMetaSoundDocumentInfo(const IMetaSoundDocumentInterface & InDocInterface)
```

AST · строки 54–83

```
56 Ветка препроцессора — #if WITH_EDITORONLY_DATA
57   Объявляет — using namespace Metasound::Frontend;
59   Объявляет — const FMetasoundFrontendDocument& Document = InDocInterface.GetConstDocument();
60   Объявляет — const FMetasoundFrontendClassMetadata& ClassMetadata = Document.RootGraph.Metadata;
62   Если (!IsRunningCookCommandlet())
64     Записывает в bIsPreset значение (uint8)(Document.Template.GetPtr<FMetaSoundFrontendPresetTemplate>() != nullptr)
65     Записывает в DocumentVersion значение Document.Metadata.Version.Number
68     Объявляет — IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
69     Объявляет — auto IsAssetReference = [&AssetManager](const FMetasoundFrontendClass& Class) { return AssetManager.IsAssetClass(Class.Metadata); };
74     Объявляет — auto GetAssetKey = [](const FMetasoundFrontendClass& Class) { return FMetaSoundAssetKey(Class.Metadata); };
78     Вызывает Algo::TransformIf(Document.Dependencies, ReferencedAssetKeys, IsAssetReference, GetAssetKey)
```

<a id="sym-682697"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo::__anon5d48e56d0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 70 · function

```
FMetaSoundDocumentInfo::FMetaSoundDocumentInfo::__anon5d48e56d0102(const FMetasoundFrontendClass& Class)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&AssetManager]
71 Возвращает AssetManager.IsAssetClass(Class.Metadata)
```

<a id="sym-682698"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo::__anon5d48e56d0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 75 · function

```
FMetaSoundDocumentInfo::FMetaSoundDocumentInfo::__anon5d48e56d0202(const FMetasoundFrontendClass& Class)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает FMetaSoundAssetKey(Class.Metadata)
```

<a id="sym-682699"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 85 · function

```
FMetaSoundDocumentInfo::FMetaSoundDocumentInfo(const FAssetData & InAssetData,bool & bOutIsValid)
```

AST · строки 85–122

```
87 Записывает в bOutIsValid значение true
89 Ветка препроцессора — #if WITH_EDITORONLY_DATA
90   Объявляет — using namespace Metasound::Frontend;
92   Если (!IsRunningCookCommandlet())
95     Объявляет — FString DocVersionStr;
96     Обновляет bOutIsValid операцией &= с InAssetData.GetTagValue(AssetTagsPrivate::DocumentVersion, DocVersionStr)
97     Обновляет bOutIsValid операцией &= с FMetasoundFrontendVersionNumber::Parse(DocVersionStr, DocumentVersion)
101     Объявляет — bool bTagIsPreset = false;
102     Обновляет bOutIsValid операцией &= с InAssetData.GetTagValue(AssetTagsPrivate::IsPreset, bTagIsPreset)
103     Записывает в bIsPreset значение (uint8)bTagIsPreset
108     Объявляет — FMetaSoundAssetTagCollections TagCollections;
109     Объявляет — const bool bTagFound = AssetTagsPrivate::DeserializeTagFromJson(InAssetData, AssetTagsPrivate::AssetCollections, TagCollections);
110     Если (bTagFound)
112       Записывает в ReferencedAssetKeys значение MoveTemp(TagCollections.AssetKeys)
114     Иначе
116       Записывает в bOutIsValid значение false
```

<a id="sym-682700"></a>

## FMetaSoundDocumentInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 124 · function

```
void FMetaSoundDocumentInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

AST · строки 124–144

```
126 Объявляет — using namespace Metasound::Frontend;
128 Операция — using FAssetRegistryTag = UObject::FAssetRegistryTag;
130 Ветка препроцессора — #if WITH_EDITORONLY_DATA
131   Вызывает OutContext.AddTag(FAssetRegistryTag(AssetTagsPrivate::DocumentVersion, DocumentVersion.ToString(), FAssetRegistryTag::TT_Alphabetical))
132   Вызывает OutContext.AddTag(FAssetRegistryTag(AssetTagsPrivate::IsPreset, FString(bIsPreset ? TEXT("1") : TEXT("0")), FAssetRegistryTag::TT_Numerical))
134   Объявляет — auto SerializeTagToJson = []<typename TStructType>(const TStructType& InStruct) { FString JsonString; FJsonObjectConverter::UStructToJsonObjectString(InStruct, JsonString); return JsonString; };
141   Объявляет — const FMetaSoundAssetTagCollections TagCollections { .AssetKeys = ReferencedAssetKeys };
142   Вызывает OutContext.AddTag(FAssetRegistryTag(AssetTagsPrivate::AssetCollections, SerializeTagToJson(TagCollections), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-682701"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 148 · function

```
Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo(const IMetaSoundDocumentInterface & InDocInterface)
```

AST · строки 148–152

```
149 Инициализирует — : FMetaSoundClassInfo(EMetasoundFrontendClassType::External)
151 Вызывает InitFromDocument(InDocInterface)
```

<a id="sym-682702"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 154 · function

```
Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo(const FAssetData & InAssetData)
```

AST · строки 154–182

```
155 Инициализирует — : FMetaSoundClassInfo(InAssetData)
157 Объявляет — using namespace Frontend;
159 Если (InAssetData.IsAssetLoaded())
161   Объявляет — UObject* MetaSound = InAssetData.GetAsset();
162   Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(MetaSound);
164   Вызывает check(DocInterface.GetObject())
165   Вызывает InitFromDocument(*DocInterface.GetInterface())
166   Завершает вызов без значения
169 Объявляет — FString AssetClassID;
170 Объявляет — bool bSuccess = TryGetAssetClassTag(InAssetData, AssetClassID);
172 Записывает в ClassName значение FMetasoundFrontendClassName(FName(), FName(*AssetClassID))
175 Ветка препроцессора — #if WITH_EDITORONLY_DATA
176   Записывает в DocInfo значение FMetaSoundDocumentInfo(InAssetData, bSuccess)
179 Записывает в AssetPath значение FTopLevelAssetPath(InAssetData.PackageName, InAssetData.AssetName)
181 Записывает в bIsValid значение bIsValid & (int8)(bSuccess)
```

<a id="sym-682703"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 184 · function

```
void Metasound::Frontend::FMetaSoundAssetClassInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

AST · строки 184–197

```
186 Операция — using FAssetRegistryTag = UObject::FAssetRegistryTag;
188 Вызывает FMetaSoundClassInfo::ExportToContext(OutContext)
192 Вызывает OutContext.AddTag(FAssetRegistryTag(AssetTagsPrivate::AssetClassID, ClassName.Name.ToString(), FAssetRegistryTag::TT_Alphabetical))
194 Ветка препроцессора — #if WITH_EDITORONLY_DATA
195   Вызывает DocInfo.ExportToContext(OutContext)
```

<a id="sym-682704"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::InitFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 199 · function

```
void Metasound::Frontend::FMetaSoundAssetClassInfo::InitFromDocument(const IMetaSoundDocumentInterface & InDocInterface)
```

AST · строки 199–208

```
201 Вызывает FMetaSoundClassInfo::InitFromDocument(InDocInterface)
203 Записывает в AssetPath значение InDocInterface.GetAssetPathChecked()
205 Ветка препроцессора — #if WITH_EDITORONLY_DATA
206   Записывает в DocInfo значение FMetaSoundDocumentInfo(InDocInterface)
```

<a id="sym-682705"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 210 · function

```
bool Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetKey(const FAssetData & InAssetData,FMetaSoundAssetKey & OutKey)
```

AST · строки 210–234

```
212 Если (InAssetData.IsAssetLoaded())
214   Если (const UObject* Object = InAssetData.GetAsset())
216     Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(Object);
217     Если (DocInterface.GetObject())
219       Записывает в OutKey значение FMetaSoundAssetKey(DocInterface->GetConstDocument().RootGraph)
220       Возвращает true
225 Объявляет — bool bSuccess = true;
227 Объявляет — FString AssetClassID;
228 Обновляет bSuccess операцией &= с InAssetData.GetTagValue(AssetTagsPrivate::AssetClassID, AssetClassID)
229 Записывает в OutKey.ClassName значение FMetasoundFrontendClassName(FName(), FName(*AssetClassID))
232 Записывает в bSuccess значение TryGetClassVersion(InAssetData, OutKey.Version)
233 Возвращает bSuccess
```

<a id="sym-682706"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 236 · function

```
bool Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassName(const FAssetData & InAssetData,FMetasoundFrontendClassName & OutClassName)
```

AST · строки 236–259

```
238 Если (InAssetData.IsAssetLoaded())
240   Если (const UObject* Object = InAssetData.GetAsset())
242     Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(Object);
243     Если (DocInterface.GetObject())
245       Записывает в OutClassName значение DocInterface->GetConstDocument().RootGraph.Metadata.GetClassName()
246       Возвращает true
251 Объявляет — bool bSuccess = true;
253 Объявляет — FString AssetClassID;
254 Обновляет bSuccess операцией &= с TryGetAssetClassTag(InAssetData, AssetClassID)
255 Записывает в OutClassName значение FMetasoundFrontendClassName(FName(), FName(*AssetClassID))
258 Возвращает bSuccess
```

<a id="sym-682707"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassTag

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 261 · function

```
bool Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassTag(const FAssetData & InAssetData,FString & OutClassIDString)
```

Возвращает результат InAssetData.GetTagValue с аргументами AssetTagsPrivate::AssetClassID, OutClassIDString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает InAssetData.GetTagValue(AssetTagsPrivate::AssetClassID, OutClassIDString)
```

<a id="sym-682708"></a>

## Metasound::Frontend::IMetaSoundAssetManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 266 · function

```
IMetaSoundAssetManager * Metasound::Frontend::IMetaSoundAssetManager::Get()
```

Возвращает результат AssetManagerPrivate::Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает AssetManagerPrivate::Instance.Get()
```

<a id="sym-682709"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 271 · function

```
IMetaSoundAssetManager & Metasound::Frontend::IMetaSoundAssetManager::GetChecked()
```

Границы Ctags · строки 271–275

```
273 Вызывает check(AssetManagerPrivate::Instance.IsValid())
274 Возвращает *AssetManagerPrivate::Instance
```

<a id="sym-682710"></a>

## Metasound::Frontend::IMetaSoundAssetManager::Deinitialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 277 · function

```
void Metasound::Frontend::IMetaSoundAssetManager::Deinitialize()
```

AST · строки 277–283

```
279 Если (AssetManagerPrivate::Instance.IsValid())
281   Вызывает AssetManagerPrivate::Instance.Reset()
```

<a id="sym-682711"></a>

## Metasound::Frontend::IMetaSoundAssetManager::Initialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 285 · function

```
void Metasound::Frontend::IMetaSoundAssetManager::Initialize(TUniquePtr<IMetaSoundAssetManager> && InInterface)
```

AST · строки 285–289

```
287 Вызывает check(!AssetManagerPrivate::Instance.IsValid())
288 Записывает в AssetManagerPrivate::Instance значение MoveTemp(InInterface)
```

<a id="sym-682712"></a>

## Metasound::Frontend::FMetaSoundAssetManagerBase::FMetaSoundAssetManagerBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 291 · function

```
Metasound::Frontend::FMetaSoundAssetManagerBase::FMetaSoundAssetManagerBase()
```

AST · строки 291–294

```
292 Инициализирует — : Transactor(MakeUnique<FAssetManagerTransactor>())
293 Пустое тело функции.
```

<a id="sym-682713"></a>

## Metasound::Frontend::FMetaSoundAssetManagerBase::GetTransactor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 296 · function

```
IMetaSoundAssetTransactor & Metasound::Frontend::FMetaSoundAssetManagerBase::GetTransactor()
```

Границы Ctags · строки 296–300

```
298 Вызывает check(Transactor)
299 Возвращает *Transactor.Get()
```

<a id="sym-682714"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 303 · function

```
FMetaSoundAssetKey::FMetaSoundAssetKey(const FMetasoundFrontendClassName & InClassName,const FMetasoundFrontendVersionNumber & InVersion)
```

AST · строки 303–307

```
304 Инициализирует — : ClassName(InClassName) , Version(InVersion)
306 Пустое тело функции.
```

<a id="sym-682715"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 309 · function

```
FMetaSoundAssetKey::FMetaSoundAssetKey(const Metasound::Frontend::FNodeClassRegistryKey & RegKey)
```

AST · строки 309–319

```
311 Объявляет — using namespace Metasound::Frontend;
313 Если (RegKey.Type != EMetasoundFrontendClassType::Invalid)
315   Вызывает checkf(IsValidType(RegKey.Type), TEXT("Invalid ClassType '%s' for Registry Key"), LexToString(RegKey.Type))
316   Записывает в ClassName значение RegKey.ClassName
317   Записывает в Version значение RegKey.Version
```

<a id="sym-682716"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 321 · function

```
FMetaSoundAssetKey::FMetaSoundAssetKey(const FMetasoundFrontendClassMetadata & InMetadata)
```

AST · строки 321–331

```
323 Объявляет — using namespace Metasound::Frontend;
325 Если (InMetadata.GetType() != EMetasoundFrontendClassType::Invalid)
327   Вызывает checkf(IsValidType(InMetadata.GetType()), TEXT("Invalid ClassType '%s' for Registry Key"), LexToString(InMetadata.GetType()))
328   Записывает в ClassName значение InMetadata.GetClassName()
329   Записывает в Version значение InMetadata.GetVersion()
```

<a id="sym-682717"></a>

## FMetaSoundAssetKey::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 333 · function

```
const FMetaSoundAssetKey & FMetaSoundAssetKey::GetInvalid()
```

Границы Ctags · строки 333–337

```
335 Объявляет — static FMetaSoundAssetKey Invalid;
336 Возвращает Invalid
```

<a id="sym-682718"></a>

## FMetaSoundAssetKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 339 · function

```
bool FMetaSoundAssetKey::IsValid() const
```

AST · строки 339–342

```
341 Возвращает ClassName.IsValid() && Version.IsValid()
```

<a id="sym-682719"></a>

## FMetaSoundAssetKey::IsValidType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 344 · function

```
bool FMetaSoundAssetKey::IsValidType(EMetasoundFrontendClassType ClassType)
```

AST · строки 344–366

```
346 Выбор ветви — switch (ClassType)
348   Ветка EMetasoundFrontendClassType::External
349   Ветка EMetasoundFrontendClassType::Graph
350     Возвращает true
352   Ветка EMetasoundFrontendClassType::Input
353   Ветка EMetasoundFrontendClassType::Literal
354   Ветка EMetasoundFrontendClassType::Output
355   Ветка EMetasoundFrontendClassType::Template
356   Ветка EMetasoundFrontendClassType::Variable
357   Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
358   Ветка EMetasoundFrontendClassType::VariableAccessor
359   Ветка EMetasoundFrontendClassType::VariableMutator
360   Ветка EMetasoundFrontendClassType::Invalid
361   Ветка default
362     Выходит из ближайшего цикла или switch — break;
365 Возвращает false
```

<a id="sym-682720"></a>

## FMetaSoundAssetKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManager.cpp, строка 368 · function

```
FString FMetaSoundAssetKey::ToString() const
```

AST · строки 368–377

```
370 Объявляет — TStringBuilder<128> KeyStringBuilder;
371 Вызывает KeyStringBuilder.Append(ClassName.GetFullName().ToString())
372 Вызывает KeyStringBuilder.AppendChar('_')
373 Вызывает KeyStringBuilder.Append(FString::FromInt(Version.Major))
374 Вызывает KeyStringBuilder.AppendChar('.')
375 Вызывает KeyStringBuilder.Append(FString::FromInt(Version.Minor))
376 Возвращает KeyStringBuilder.ToString()
```

<a id="sym-682721"></a>

## Metasound::Frontend::FAssetManagerTransaction::LexToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 9 · function

```
FString Metasound::Frontend::FAssetManagerTransaction::LexToString(FAssetManagerTransaction::ETransactionType InTransactionType)
```

AST · строки 9–36

```
11 Объявляет — using namespace Metasound;
13 Выбор ветви — switch (InTransactionType)
15   Ветка ETransactionType::AssetRegistration
17     Возвращает TEXT("Asset Registration")
20   Ветка ETransactionType::AssetUnregistration
22     Возвращает TEXT("Asset Unregistration")
25   Ветка ETransactionType::Invalid
27     Возвращает TEXT("Invalid")
30   Ветка default
32     Вызывает checkNoEntry()
33     Возвращает TEXT("")
```

<a id="sym-682722"></a>

## Metasound::Frontend::FAssetManagerTransaction::FAssetManagerTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 38 · function

```
Metasound::Frontend::FAssetManagerTransaction::FAssetManagerTransaction(FAssetManagerTransaction::ETransactionType InType,const FMetaSoundAssetKey & InKey,FAssetManagerTransaction::FTimeType InTimestamp)
```

AST · строки 38–43

```
39 Инициализирует — : Type(InType) , Key(InKey) , Timestamp(InTimestamp)
42 Пустое тело функции.
```

<a id="sym-682723"></a>

## Metasound::Frontend::FAssetManagerTransaction::GetTransactionType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 45 · function

```
FAssetManagerTransaction::ETransactionType Metasound::Frontend::FAssetManagerTransaction::GetTransactionType() const
```

AST · строки 45–48

```
47 Возвращает Type
```

<a id="sym-682724"></a>

## Metasound::Frontend::FAssetManagerTransaction::GetNodeRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 50 · function

```
FNodeClassRegistryKey Metasound::Frontend::FAssetManagerTransaction::GetNodeRegistryKey() const
```

AST · строки 50–53

```
52 Возвращает Key
```

<a id="sym-682725"></a>

## Metasound::Frontend::FAssetManagerTransaction::GetTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 55 · function

```
FAssetManagerTransaction::FTimeType Metasound::Frontend::FAssetManagerTransaction::GetTimestamp() const
```

AST · строки 55–58

```
57 Возвращает Timestamp
```

<a id="sym-682726"></a>

## Metasound::Frontend::FAssetManagerTransactor::FAssetManagerTransactor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 60 · function

```
Metasound::Frontend::FAssetManagerTransactor::FAssetManagerTransactor()
```

AST · строки 60–63

```
61 Инициализирует — : TransactionBuffer(MakeShared<FAssetManagerTransactionBuffer>())
62 Пустое тело функции.
```

<a id="sym-682727"></a>

## Metasound::Frontend::FAssetManagerTransactor::CreateTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 65 · function

```
TUniquePtr<FAssetManagerTransactionStream> Metasound::Frontend::FAssetManagerTransactor::CreateTransactionStream()
```

AST · строки 65–68

```
67 Возвращает MakeUnique<FAssetManagerTransactionStream>(TransactionBuffer)
```

<a id="sym-682728"></a>

## Metasound::Frontend::FAssetManagerTransactor::RegisterAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 70 · function

```
void Metasound::Frontend::FAssetManagerTransactor::RegisterAsset(FMetaSoundAssetKey Key)
```

AST · строки 70–74

```
72 Объявляет — const FAssetManagerTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
73 Вызывает TransactionBuffer->AddTransaction(FAssetManagerTransaction(FAssetManagerTransaction::ETransactionType::AssetRegistration, Key, Timestamp))
```

<a id="sym-682729"></a>

## Metasound::Frontend::FAssetManagerTransactor::UnregisterAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransaction.cpp, строка 76 · function

```
void Metasound::Frontend::FAssetManagerTransactor::UnregisterAsset(FMetaSoundAssetKey Key)
```

AST · строки 76–80

```
78 Объявляет — const FAssetManagerTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
79 Вызывает TransactionBuffer->AddTransaction(FAssetManagerTransaction(FAssetManagerTransaction::ETransactionType::AssetUnregistration, Key, Timestamp))
```

<a id="sym-682730"></a>

## Metasound::Frontend::FAssetManagerTransactor::FAssetManagerTransactor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransactionPrivate.h, строка 17 · prototype

```
Metasound::Frontend::FAssetManagerTransactor::FAssetManagerTransactor()
```

[Разбор связанной реализации](symbols-0683.md#sym-682726)

<a id="sym-682731"></a>

## Metasound::Frontend::FAssetManagerTransactor::CreateTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransactionPrivate.h, строка 19 · prototype

```
TUniquePtr<FAssetManagerTransactionStream> Metasound::Frontend::FAssetManagerTransactor::CreateTransactionStream()
```

[Разбор связанной реализации](symbols-0683.md#sym-682727)

<a id="sym-682732"></a>

## Metasound::Frontend::FAssetManagerTransactor::RegisterAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransactionPrivate.h, строка 20 · prototype

```
void Metasound::Frontend::FAssetManagerTransactor::RegisterAsset(FMetaSoundAssetKey Key)
```

[Разбор связанной реализации](symbols-0683.md#sym-682728)

<a id="sym-682733"></a>

## Metasound::Frontend::FAssetManagerTransactor::UnregisterAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAssetManagerTransactionPrivate.h, строка 21 · prototype

```
void Metasound::Frontend::FAssetManagerTransactor::UnregisterAsset(FMetaSoundAssetKey Key)
```

[Разбор связанной реализации](symbols-0683.md#sym-682729)

<a id="sym-682734"></a>

## Metasound::AutoConverterNodePrivate::GetInputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAutoConverterNode.cpp, строка 14 · function

```
FVertexName Metasound::AutoConverterNodePrivate::GetInputName(const FConvertDataTypeInfo & InInfo)
```

AST · строки 14–17

```
16 Возвращает InInfo.FromDataTypeName
```

<a id="sym-682735"></a>

## Metasound::AutoConverterNodePrivate::GetOutputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAutoConverterNode.cpp, строка 19 · function

```
FVertexName Metasound::AutoConverterNodePrivate::GetOutputName(const FConvertDataTypeInfo & InInfo)
```

AST · строки 19–22

```
21 Возвращает InInfo.ToDataTypeName
```

<a id="sym-682736"></a>

## Metasound::AutoConverterNodePrivate::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAutoConverterNode.cpp, строка 24 · function

```
FVertexInterface Metasound::AutoConverterNodePrivate::CreateVertexInterface(const FConvertDataTypeInfo & InInfo)
```

AST · строки 24–37

```
26 Объявляет — const FText InputDesc = METASOUND_LOCTEXT_FORMAT("AutoConvDisplayNamePatternFrom", "Input {0} value.", InInfo.FromDataTypeText);
27 Объявляет — const FText OutputDesc = METASOUND_LOCTEXT_FORMAT("AutoConvDisplayNamePatternTo", "Output {0} value.", InInfo.ToDataTypeText);
29 Возвращает FVertexInterface( FInputVertexInterface( FInputDataVertex(GetInputName(InInfo), InInfo.FromDataTypeName, FDataVertexMetadata{ InputDesc }, EVertexAccessType::Reference) ), FOutputVertexInterface( FOutputDataVertex(GetOutputName(InInfo), InInfo.ToDataTypeName, FDataVertexMetadata{ OutputDesc }, EVertexAccessType::Reference) ) )
```

<a id="sym-682737"></a>

## Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAutoConverterNode.cpp, строка 39 · function

```
FNodeClassName Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassName(const FName & InFromDataTypeName,const FName & InToDataTypeName)
```

AST · строки 39–42

```
41 Возвращает FNodeClassName{ TEXT("Convert"), InToDataTypeName, InFromDataTypeName }
```

<a id="sym-682738"></a>

## Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAutoConverterNode.cpp, строка 44 · function

```
Frontend::FNodeClassRegistryKey Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassRegistryKey(const FName & InFromDataType,const FName & InToDataType)
```

AST · строки 44–47

```
46 Возвращает Frontend::FNodeClassRegistryKey{EMetasoundFrontendClassType::External, CreateAutoConverterNodeClassName(InFromDataType, InToDataType), AutoConverterNodeMajorVersion, AutoConverterNodeMinorVersion}
```

<a id="sym-682739"></a>

## Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundAutoConverterNode.cpp, строка 49 · function

```
FNodeClassMetadata Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeMetadata(const FConvertDataTypeInfo & InInfo)
```

AST · строки 49–85

```
51 Объявляет — FNodeDisplayStyle DisplayStyle;
52 Записывает в DisplayStyle.bShowName значение false
53 Записывает в DisplayStyle.ImageName значение TEXT("MetasoundEditor.Graph.Node.Conversion")
54 Записывает в DisplayStyle.bShowInputNames значение false
55 Записывает в DisplayStyle.bShowOutputNames значение false
57 Объявляет — const FText FromTypeText = InInfo.FromDataTypeText;
58 Объявляет — const FText ToTypeText = InInfo.ToDataTypeText;
60 Объявляет — FNodeClassMetadata Info;
61 Записывает в Info.ClassName значение CreateAutoConverterNodeClassName(InInfo.FromDataTypeName, InInfo.ToDataTypeName)
62 Записывает в Info.MajorVersion значение AutoConverterNodeMajorVersion
63 Записывает в Info.MinorVersion значение AutoConverterNodeMinorVersion
64 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_AutoConverterNodeDisplayNameFormat", "{0} to {1}", InInfo.FromDataTypeText, InInfo.ToDataTypeText)
65 Записывает в Info.Description значение METASOUND_LOCTEXT_FORMAT("Metasound_AutoConverterNodeDescriptionNameFormat", "Converts from {0} to {1}.", InInfo.FromDataTypeText, InInfo.ToDataTypeText)
66 Записывает в Info.Author значение PluginAuthor
67 Записывает в Info.DisplayStyle значение DisplayStyle
68 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
69 Записывает в Info.DefaultInterface значение CreateVertexInterface(InInfo)
71 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Conversions)
72 Если (InInfo.bIsFromEnum || InInfo.bIsToEnum)
74   Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::EnumConversions)
77 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("MetasoundConvertKeyword", "Convert"), InInfo.FromDataTypeText, InInfo.ToDataTypeText }
84 Возвращает Info
```

<a id="sym-682740"></a>

## Metasound::__anon0b85c7010102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 22 · function

```
Metasound::__anon0b85c7010102
```

Лямбда AST · строки 22–33

```
21 Захват лямбды — []
23 Объявляет — using namespace Metasound::Frontend;
24 Объявляет — TArray<FName> Names;
25 Вызывает IDataTypeRegistry::Get().GetRegisteredDataTypeNames(Names)
26 Перебор — for (FName i : Names)
28   Объявляет — FDataTypeRegistryInfo Info;
29   Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(i, Info)
30   Вызывает UE_LOGF(LogMetaSound, Display, "GetDataTypeInfo: %ls, bIsPolymorphic=%d, bIsAbstract=%d, Base=%ls", *i.ToString(), (int32)Info.bIsPolymorphic,(int32)Info.bIsAbstract, *Info.ParentDataTypeName.ToString() )
```

<a id="sym-682741"></a>

## Metasound::__anon0b85c7010202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 36 · function

```
Metasound::__anon0b85c7010202
```

Лямбда AST · строки 36–47

```
35 Захват лямбды — []
37 Объявляет — using namespace Metasound;
39 Объявляет — TArray<FPolyTypeInfo> All;
40 Вызывает FPolyRegistry::Get().GetAllRegisteredTypes(All)
42 Перебор — for (const FPolyTypeInfo& i : All)
44   Вызывает UE_LOGF(LogMetaSound, Display, "PolyType: %ls, bIsPolymorphic=%d, Base=%ls", *i.TypeName.ToString(), (int32)i.bIsPolymorphic, *i.BaseTypeName.ToString())
```

<a id="sym-682742"></a>

## Metasound::LexFromString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 50 · function

```
TOptional<ESpeakerShortNames> Metasound::LexFromString(const FString & InName)
```

AST · строки 50–62

```
52 Цикл — for (int32 i = static_cast<int32>(ESpeakerShortNames::DefaultChannel); i < static_cast<int32>(ESpeakerShortNames::NumChannels); i++ )
54   Объявляет — const FString SpeakerName = LexToString(static_cast<ESpeakerShortNames>(i));
55   Если (InName.Equals(SpeakerName, ESearchCase::IgnoreCase))
57     Возвращает static_cast<ESpeakerShortNames>(i)
61 Возвращает {}
```

<a id="sym-682743"></a>

## Metasound::MakePrettyString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 64 · function

```
FString Metasound::MakePrettyString(const TArray<Audio::FDiscreteChannelTypeFamily::FSpeaker> & InSpeakers)
```

AST · строки 64–71

```
66 Возвращает FString::JoinBy(InSpeakers,TEXT(", "), [](const Audio::FDiscreteChannelTypeFamily::FSpeaker InSpeaker) -> FString { return FString::Printf(TEXT("[Name=%s,Az=%2.2f, El=%2.2f]"), *InSpeaker.ID.ToString(), InSpeaker.AzimuthDegrees, InSpeaker.ElevationDegrees); })
```

<a id="sym-682744"></a>

## Metasound::MakePrettyString::__anon0b85c7010302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 67 · function

```
FString Metasound::MakePrettyString::__anon0b85c7010302(const Audio::FDiscreteChannelTypeFamily::FSpeaker InSpeaker)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — []
68 Возвращает FString::Printf(TEXT("[Name=%s,Az=%2.2f, El=%2.2f]"), *InSpeaker.ID.ToString(), InSpeaker.AzimuthDegrees, InSpeaker.ElevationDegrees)
```

<a id="sym-682745"></a>

## Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 78 · function

```
TArray<FSpeaker> Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema(const FCatDiscreteDataSchema & InSchema)
```

AST · строки 78–122

```
80 Объявляет — TArray<FSpeaker> Speakers;
81 Перебор — for (const FCatDiscreteChannel& i : InSchema.Speakers)
83   Вызывает Speakers.Emplace( FSpeaker { .ID = i.ID, .AzimuthDegrees = i.AzimuthDegrees, .ElevationDegrees = i.ElevationDegrees, .bIsSpatialized = i.bIsSpatialized, })
94 Объявляет — auto NotConvertableToShortSpeakerName = [](const FSpeaker& i) -> bool { return !NameToShortSpeakerName(i.ID).IsSet(); };
95 Если (InSchema.OrderPolicy == ECatDiscreteOrderPolicy::ChannelEnum && Speakers.FindByPredicate(NotConvertableToShortSpeakerName) == nullptr)
98   Объявляет — auto WavSortOrder = [](const FSpeaker& A,const FSpeaker& B) -> bool { TOptional<ESpeakerShortNames> SpeakerA = NameToShortSpeakerName(A.ID); TOptional<ESpeakerShortNames> SpeakerB = NameToShortSpeakerName(B.ID); ensure(SpeakerA.IsSet()); ensure(SpeakerB.IsSet()); return static_cast<uint32>(*SpeakerA) < static_cast<uint32>(*SpeakerB); };
106   Вызывает Speakers.Sort(WavSortOrder)
108 Иначе
108   Если (InSchema.OrderPolicy == ECatDiscreteOrderPolicy::Explicit)
110     Объявляет — auto IndexOf = [&InSchema](const FName InName) -> int32 { return InSchema.Order.IndexOfByKey(InName); };
111     Объявляет — auto ExplicitSortOrder = [&IndexOf](const FSpeaker& A,const FSpeaker& B) -> bool { return IndexOf(A.ID) < IndexOf(B.ID); };
115     Вызывает Speakers.Sort(ExplicitSortOrder)
117   Иначе
119     Вызывает checkNoEntry()
121 Возвращает Speakers
```

<a id="sym-682746"></a>

## Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 94 · function

```
bool Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010402(const FSpeaker& i)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает !NameToShortSpeakerName(i.ID).IsSet()
```

<a id="sym-682747"></a>

## Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 99 · function

```
bool Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010502(const FSpeaker& A,const FSpeaker& B)
```

Лямбда AST · строки 99–105

```
98 Захват лямбды — []
100 Объявляет — TOptional<ESpeakerShortNames> SpeakerA = NameToShortSpeakerName(A.ID);
101 Объявляет — TOptional<ESpeakerShortNames> SpeakerB = NameToShortSpeakerName(B.ID);
102 Вызывает ensure(SpeakerA.IsSet())
103 Вызывает ensure(SpeakerB.IsSet())
104 Возвращает static_cast<uint32>(*SpeakerA) < static_cast<uint32>(*SpeakerB)
```

<a id="sym-682748"></a>

## Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 110 · function

```
int32 Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010602(const FName InName)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [&InSchema]
110 Возвращает InSchema.Order.IndexOfByKey(InName)
```

<a id="sym-682749"></a>

## Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 112 · function

```
bool Metasound::FMetasoundDiscreteChannelTypeFamily::MakeOrderFromSchema::__anon0b85c7010702(const FSpeaker& A,const FSpeaker& B)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&IndexOf]
113 Возвращает IndexOf(A.ID) < IndexOf(B.ID)
```

<a id="sym-682750"></a>

## Metasound::FMetasoundDiscreteChannelTypeFamily::FMetasoundDiscreteChannelTypeFamily

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 124 · function

```
Metasound::FMetasoundDiscreteChannelTypeFamily::FMetasoundDiscreteChannelTypeFamily(const FCatDiscreteDataSchema & InSchema,Audio::IChannelTypeRegistry & InRegistry)
```

AST · строки 124–135

```
125 Инициализирует — : Super(InSchema.Name, InRegistry.FindChannel(InSchema.BaseType), *InSchema.FriendlyName, MakeOrderFromSchema(InSchema), InSchema.bIsParentsDefault, InSchema.bIsAbstract)
127 Вызывает UE_LOGF(LogMetaSound, Verbose, "Discrete: Unique=%ls\tNumChannels=%d\tParent=%ls\tFriendlyName=%ls\tDefault=%ls\tOrder=[%ls]\tAbstract=%ls", *InSchema.Name.ToString(), Order.Num(), *InSchema.BaseType.ToString(), *InSchema.FriendlyName, ToCStr(LexToString(InSchema.bIsParentsDefault)), *MakePrettyString(Order), ToCStr(LexToString(InSchema.bIsAbstract)))
```

<a id="sym-682751"></a>

## Metasound::FMetasoundSoundfieldChannelTypeFamily::FMetasoundSoundfieldChannelTypeFamily

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 143 · function

```
Metasound::FMetasoundSoundfieldChannelTypeFamily::FMetasoundSoundfieldChannelTypeFamily(const FCatSoundfieldDataSchema & InSchema,Audio::IChannelTypeRegistry & InRegistry)
```

AST · строки 143–153

```
144 Инициализирует — : Super(InSchema.Name, InSchema.NumOrders, InRegistry.FindChannel(InSchema.BaseType), *InSchema.FriendlyName, InSchema.bIsParentsDefault, InSchema.bIsAbstract)
146 Вызывает UE_LOGF(LogMetaSound, Verbose, "Soundfield: Unique=%ls\tParent=%ls\tFriendlyName=%ls\tOrder=%d\tDefault=%ls\tAbstract=%ls", *InSchema.Name.ToString(), *InSchema.BaseType.ToString(), *InSchema.FriendlyName, GetAmbisonicsOrder(), ToCStr(LexToString(InSchema.bIsParentsDefault)), ToCStr(LexToString(InSchema.bIsAbstract)))
```

<a id="sym-682752"></a>

## Metasound::FMetasoundCompositeChannelTypeFamily::FMetasoundCompositeChannelTypeFamily

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 161 · function

```
Metasound::FMetasoundCompositeChannelTypeFamily::FMetasoundCompositeChannelTypeFamily(const FCatCompositeDataSchema & InSchema,Audio::IChannelTypeRegistry & InRegistry)
```

AST · строки 161–170

```
162 Инициализирует — : Super(InSchema.Name,InRegistry.FindChannel(InSchema.BaseType), *InSchema.FriendlyName, InSchema.bIsParentsDefault)
164 Вызывает UE_LOGF(LogMetaSound, Verbose, "Composite: Unique=%ls\tParent=%ls\tFriendlyName=%ls\tDefault=%ls\tAbstract=%ls", *InSchema.Name.ToString(), *InSchema.BaseType.ToString(), *InSchema.FriendlyName, ToCStr(LexToString(InSchema.bIsParentsDefault)), ToCStr(LexToString(InSchema.bIsAbstract)))
```

<a id="sym-682753"></a>

## Metasound::TPolyInputNodeOperatorFactory::CreatePassThroughDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 185 · function

```
FPassThroughDataReference Metasound::TPolyInputNodeOperatorFactory::CreatePassThroughDataReference(const FAnyDataReference & InRef)
```

AST · строки 185–199

```
187 Если (bIsReferenceVertexAccess)
189   Возвращает InRef.GetDataReadReference<DataType>()
191 Иначе
191   Если (bIsValueVertexAccess)
193     Возвращает InRef.GetDataValueReference<DataType>()
195   Иначе
197     Операция — static_assert("Unsupported EVertexAccessType");
```

<a id="sym-682754"></a>

## Metasound::TPolyInputNodeOperatorFactory::TPolyInputNodeOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 202 · function

```
Metasound::TPolyInputNodeOperatorFactory::TPolyInputNodeOperatorFactory(const FVertexName & InVertexName)
```

AST · строки 202–205

```
203 Инициализирует — : VertexName(InVertexName)
204 Пустое тело функции.
```

<a id="sym-682755"></a>

## Metasound::TPolyInputNodeOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 207 · function

```
TUniquePtr<IOperator> Metasound::TPolyInputNodeOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 207–228

```
209 Объявляет — using namespace MetasoundInputNodePrivate;
211 Если (const FAnyDataReference* Ref = InParams.InputData.FindDataReference(VertexName))
213   Если (bIsReferenceVertexAccess)
215     Если (EDataReferenceAccessType::Write == Ref->GetAccessType())
217       Возвращает MakeUnique<TNonOwningInputOperator<DataType, VertexAccess>>(VertexName, Ref->GetDataWriteReference<DataType>())
221   Возвращает MakeUnique<TPassThroughOperator<DataType, VertexAccess>>(VertexName, CreatePassThroughDataReference(*Ref))
223 Иначе
226   Возвращает MakeUnique<TInputOperator<DataType, VertexAccess>>(VertexName, InParams.OperatorSettings, InParams.InputData)
```

<a id="sym-682756"></a>

## Metasound::TPolyInputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 249 · function

```
FNodeClassMetadata Metasound::TPolyInputNode::CreateNodeClassMetadata(const FVertexName & InVertexName,const FName InConcreteTypeName)
```

Возвращает результат FInputNode::CreateNodeClassMetadata с аргументами InVertexName, InConcreteTypeName, VertexAccess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FInputNode::CreateNodeClassMetadata(InVertexName, InConcreteTypeName, VertexAccess)
```

<a id="sym-682757"></a>

## Metasound::TPolyInputNode::TPolyInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 255 · function

```
Metasound::TPolyInputNode::TPolyInputNode(FInputNodeConstructorParams && InParams)
```

AST · строки 255–258

```
256 Инициализирует — : FInputNode(MoveTemp(InParams), InParams.PolymorphicTypeName, VertexAccess, MakeShared<TPolyInputNodeOperatorFactory<DataType, VertexAccess>>(InParams.VertexName))
257 Пустое тело функции.
```

<a id="sym-682758"></a>

## Metasound::TPolyInputNode::TPolyInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 260 · function

```
Metasound::TPolyInputNode::TPolyInputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 260–263

```
261 Инициализирует — : FInputNode(MakeShared<TPolyInputNodeOperatorFactory<DataType, VertexAccess>>(InVertexName), MoveTemp(InNodeData), MoveTemp(InClassMetadata))
262 Пустое тело функции.
```

<a id="sym-682759"></a>

## Metasound::AddCatDataFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 267 · function

```
void Metasound::AddCatDataFormat(const SchemaType & InSchema)
```

AST с фрагментами · строки 267–738

```
269 Объявляет — using namespace Metasound;
270 Объявляет — using namespace Metasound::Frontend;
272 Операция — using FBaseType = CppDataType;
274 Операция — struct FDataDrivenEntry : IDataTypeRegistryEntry { static FDataTypeRegistryInfo MakeInfo(const SchemaType& InSchema) { FDataTypeRegistryInfo Info; Info.DataTypeName = InSchema.Name; // The preferred constructor argument type for creating instances of the data type. Info.PreferredLiteralType = ELiteralType::String; // Constructor argument support in TDataTypeLiteralFactory<TDataType>; Info.bIsParsable = true; Info.bIsDefaultParsable = false; Info.bIsBoolParsable = false; Info.bIsIntParsable = false; Info.bIsFloatParsable = false; Info.bIsStringParsable = true; Info.bIsProxyParsable = false; Info.bIsUniquePtrProxyParsable_DEPRECATED = false; Info.bIsDefaultArrayParsable = false; Info.bIsBoolArrayParsable = false; Info.bIsIntArrayParsable = false; Info.bIsFloatArrayParsable = false; Info.bIsStringArrayParsable = false; Info.bIsProxyArrayParsable = false; Info.bIsUniquePtrProxyArrayParsable_DEPRECATED = false; // Is a TEnum wrapped enum Info.bIsEnum = false; // Whether exact types are required Info.bIsExplicit = false; // Determines whether the type can be used with send/receive transmitters Info.bIsTransmittable = false; // Returns if DataType is a Variable type Info.bIsVariable = false; // Returns if DataType can be used for constructor vertices. Info.bIsConstructorType = false; // Returns if DataType represents an array type (ex. TArray<float>, TArray<int32>, etc.). Info.bIsArrayType = false; // Returns if DataType supports array parsing and passing array of base type to constructor. Info.bIsArrayParseable = false; // If provided in registration call, UClass this datatype was registered with. Info.ProxyGeneratorClass = nullptr; // If this type is polymorphic. Info.bIsPolymorphic = true; Info.bIsAbstract = InSchema.bIsAbstract; // If this type is polymorphic, what is its parent. Info.ParentDataTypeName = InSchema.BaseType; return Info; } void InitNodeClasses() { const FName DataTypeName = Info.DataTypeName; const FName UnnamedVertex; if (Info.bIsParsable) { const FNodeClassMetadata InputMeta = FInputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Reference); const FNodeClassMetadata OutputMeta = FOutputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Reference); const FNodeClassMetadata LiteralMeta = FLiteralNode::GetNodeMetadata(DataTypeName, EVertexAccessType::Reference); using namespace Metasound::VariableNames; // Variable. FNodeClassMetadata VarMeta = TVariableNode<FBaseType>::CreateNodeClassMetadata(); VarMeta.ClassName = GetVariableNodeClassName(DataTypeName); // Mutator. FNodeClassMetadata MutMeta = MetasoundVariableNodesPrivate::TVariableMutatorOperator<FBaseType>::GetNodeInfo(); MutMeta.ClassName = GetVariableMutatorNodeClassName(DataTypeName); // Variable accessor FNodeClassMetadata AccMeta = MetasoundVariableNodesPrivate::TVariableAccessorOperator<FBaseType>::GetNodeInfo(); AccMeta.ClassName = GetVariableAccessorNodeClassName(DataTypeName); // Deffered. FNodeClassMetadata DefMeta = MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator<FBaseType>::GetNodeInfo(); DefMeta.ClassName = GetVariableDeferredAccessorNodeClassName(DataTypeName); InitNodeClassesBase(InputMeta, OutputMeta, LiteralMeta, VarMeta, MutMeta, AccMeta, DefMeta); } if (Info.bIsConstructorType) { InitNodeClassesBaseConstructor( FInputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Value), FOutputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Value) ); } } void InitRawAssignmentFunction() { if constexpr (TIsCopyable<CppDataType>::Value) { this->RawAssignmentFunction = [](const void* Src, void* Dest) { *(static_cast<FBaseType*>(Dest)) = *(static_cast<const FBaseType*>(Src)); }; } } void InitLiteralAssignmentFunction() { if constexpr (TIsCopyable<CppDataType>::Value) { if (Info.bIsParsable) { this->LiteralAssignmentFunction = [](const FOperatorSettings& InOperatorSettings, const FLiteral& InLiteral, const FAnyDataReference& OutDataRef) { *OutDataRef.GetWritableValue<FBaseType>() = TDataTypeLiteralFactory<FBaseType>::CreateExplicitArgs(InOperatorSettings, InLiteral); }; } } } void InitPolymorphicInterface(const SchemaType& InSchema) { this->PolymorphicInterface = MakeShared<FPolymorphicDataTypeBase>(InSchema.Name, InSchema.BaseType); } FDataDrivenEntry(const SchemaType& InSchema) : Info(MakeInfo(InSchema)) { InitNodeClasses(); InitRawAssignmentFunction(); InitLiteralAssignmentFunction(); InitPolymorphicInterface(InSchema); } virtual ~FDataDrivenEntry() override = default; virtual TUniquePtr<IDataTypeRegistryEntry> Clone() const override { // The outer reference is cloned, this type is non-copyable. checkNoEntry(); return {}; } virtual const FDataTypeRegistryInfo& GetDataTypeInfo() const override { return Info; } virtual TSharedPtr<const IEnumDataTypeInterface> GetEnumInterface() const override { return {}; } virtual TSharedPtr<IPolymorphicDataTypeInterface> GetPolymorphicInterface() const override { return PolymorphicInterface;; } virtual const FMetasoundFrontendClass& GetFrontendInputClass() const override { return InputClass; } virtual TSharedPtr<const Metasound::FNodeClassMetadata> GetInputClassMetadata() const override { return InputClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendConstructorInputClass() const override { return ConstructorInputClass; } virtual TSharedPtr<const Metasound::FNodeClassMetadata> GetConstructorInputClassMetadata() const override { return ConstructorInputClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendLiteralClass() const override { return LiteralClass; } virtual const FMetasoundFrontendClass& GetFrontendOutputClass() const override { return OutputClass; } virtual TSharedPtr<const FNodeClassMetadata> GetOutputClassMetadata() const override { return OutputClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendConstructorOutputClass() const override { return ConstructorOutputClass; } virtual TSharedPtr<const FNodeClassMetadata> GetConstructorOutputClassMetadata() const override { return ConstructorOutputClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendVariableClass() const override { return VariableClass; } virtual TSharedPtr<const FNodeClassMetadata> GetVariableClassMetadata() const override { return VariableClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendVariableMutatorClass() const override { return VariableMutatorClass; } virtual TSharedPtr<const FNodeClassMetadata> GetVariableMutatorClassMetadata() const override { return VariableMutatorClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendVariableAccessorClass() const override { return VariableAccessorClass; } virtual TSharedPtr<const FNodeClassMetadata> GetVariableAccessorClassMetadata() const override { return VariableAccessorClassMetadata; } virtual const FMetasoundFrontendClass& GetFrontendVariableDeferredAccessorClass() const override { return VariableDeferredAccessorClass; } virtual TSharedPtr<const FNodeClassMetadata> GetVariableDeferredAccessorClassMetadata() const override { return VariableDeferredAccessorClassMetadata; } virtual const IParameterAssignmentFunction& GetRawAssignmentFunction() const override { return RawAssignmentFunction; } virtual FLiteralAssignmentFunction GetLiteralAssignmentFunction() const override { return LiteralAssignmentFunction; } virtual TUniquePtr<INode> CreateOutputNode(FNodeData InNodeData) const override { if (OutputClassMetadata) { const FOutputVertexInterface& Outputs = InNodeData.Interface.GetOutputInterface(); if (ensure(Outputs.Num() == 1)) { const FVertexName& VertexName = Outputs.At(0).VertexName; return MakeUnique<FOutputNode>(VertexName, MoveTemp(InNodeData), OutputClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } virtual TUniquePtr<INode> CreateConstructorOutputNode(FNodeData InNodeData) const override { if (ConstructorOutputClassMetadata) { const FOutputVertexInterface& Outputs = InNodeData.Interface.GetOutputInterface(); if (ensure(Outputs.Num() == 1)) { const FVertexName& VertexName = Outputs.At(0).VertexName; return MakeUnique<FOutputNode>(VertexName, MoveTemp(InNodeData), ConstructorOutputClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } FORCENOINLINE void InitNodeClassesBase( const FNodeClassMetadata& InInputClassMetadata, const FNodeClassMetadata& InOutputClassMetadata, const FNodeClassMetadata& InLiteralPrototypeMetadata, const FNodeClassMetadata& InVariableClassMetadata, const FNodeClassMetadata& InVariableMutatorClassMetadata, const FNodeClassMetadata& InVariableAccessorClassMetadata, const FNodeClassMetadata& InVariableDeferredAccessorClassMetadata ) { this->InputClassMetadata = MakeShared<FNodeClassMetadata>(InInputClassMetadata); this->InputClass = GenerateClass(*this->InputClassMetadata, EMetasoundFrontendClassType::Input); this->OutputClassMetadata = MakeShared<Metasound::FNodeClassMetadata>(InOutputClassMetadata); this->OutputClass = GenerateClass(*this->OutputClassMetadata, EMetasoundFrontendClassType::Output); this->LiteralClass = GenerateClass(InLiteralPrototypeMetadata, EMetasoundFrontendClassType::Literal); this->VariableClassMetadata = MakeShared<FNodeClassMetadata>(InVariableClassMetadata); this->VariableClass = GenerateClass(*this->VariableClassMetadata, EMetasoundFrontendClassType::Variable); this->VariableMutatorClassMetadata = MakeShared<FNodeClassMetadata>(InVariableMutatorClassMetadata); this->VariableMutatorClass = GenerateClass(*this->VariableMutatorClassMetadata, EMetasoundFrontendClassType::VariableMutator); this->VariableAccessorClassMetadata = MakeShared<FNodeClassMetadata>(InVariableAccessorClassMetadata); this->VariableAccessorClass = GenerateClass(*this->VariableAccessorClassMetadata, EMetasoundFrontendClassType::VariableAccessor); this->VariableDeferredAccessorClassMetadata = MakeShared<FNodeClassMetadata>(InVariableDeferredAccessorClassMetadata); this->VariableDeferredAccessorClass = GenerateClass(*this->VariableDeferredAccessorClassMetadata, EMetasoundFrontendClassType::VariableDeferredAccessor); } FORCENOINLINE void InitNodeClassesBaseConstructor( const FNodeClassMetadata& InConstructorInputClassMetadata, const FNodeClassMetadata& InConstructorOutputClassMetadata ) { this->ConstructorInputClassMetadata = MakeShared<Metasound::FNodeClassMetadata>(InConstructorInputClassMetadata); this->ConstructorInputClass = Metasound::Frontend::GenerateClass(*this->ConstructorInputClassMetadata, EMetasoundFrontendClassType::Input); this->ConstructorOutputClassMetadata = MakeShared<Metasound::FNodeClassMetadata>(InConstructorOutputClassMetadata); this->ConstructorOutputClass = Metasound::Frontend::GenerateClass(*this->ConstructorOutputClassMetadata, EMetasoundFrontendClassType::Output); } virtual TUniquePtr<INode> CreateInputNode(Metasound::FNodeData InNodeData) const override { if (InputClassMetadata) { const FInputVertexInterface& Inputs = InNodeData.Interface.GetInputInterface(); if (ensure(Inputs.Num() == 1)) { const FVertexName& VertexName = Inputs.At(0).VertexName; return MakeUnique<TPolyInputNode<FBaseType, EVertexAccessType::Reference>>(VertexName, MoveTemp(InNodeData), InputClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } using TDataType = FBaseType; virtual TUniquePtr<INode> CreateConstructorInputNode(FNodeData InNodeData) const override { if (Info.bIsParsable && Info.bIsConstructorType) { if (ConstructorInputClassMetadata) { const FInputVertexInterface& Inputs = InNodeData.Interface.GetInputInterface(); if (ensure(Inputs.Num() == 1)) { const FVertexName& VertexName = Inputs.At(0).VertexName; return MakeUnique<TPolyInputNode<TDataType, EVertexAccessType::Value>>( VertexName, MoveTemp(InNodeData), ConstructorInputClassMetadata.ToSharedRef()); } } } return TUniquePtr<INode>(nullptr); } virtual TUniquePtr<INode> CreateVariableNode(FLiteral InLiteral, FNodeData InNodeData) const override { if (Info.bIsParsable) { if (VariableClassMetadata) { return MakeUnique<TVariableNode<TDataType>>(MoveTemp(InLiteral), MoveTemp(InNodeData), VariableClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } virtual TUniquePtr<INode> CreateVariableMutatorNode(FNodeData InNodeData) const override { if (Info.bIsParsable) { if (VariableMutatorClassMetadata) { return MakeUnique<TVariableMutatorNode<TDataType>>(MoveTemp(InNodeData), VariableMutatorClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } virtual TUniquePtr<INode> CreateVariableAccessorNode(FNodeData InNodeData) const override { if (Info.bIsParsable) { if (VariableAccessorClassMetadata) { return MakeUnique<TVariableAccessorNode<TDataType>>(MoveTemp(InNodeData), VariableAccessorClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } virtual TUniquePtr<INode> CreateVariableDeferredAccessorNode(FNodeData InNodeData) const override { if (Info.bIsParsable) { if (VariableDeferredAccessorClassMetadata) { return MakeUnique<TVariableDeferredAccessorNode<TDataType>>(MoveTemp(InNodeData), VariableDeferredAccessorClassMetadata.ToSharedRef()); } } return TUniquePtr<INode>(nullptr); } virtual TOptional<FAnyDataReference> CreateDataReference(EDataReferenceAccessType InAccessType, const FLiteral& InLiteral, const FOperatorSettings& InOperatorSettings) const override { using enum EDataReferenceAccessType;; switch (InAccessType) { case Read: return FAnyDataReference(TDataReadReference<CppDataType>::CreateNew(InOperatorSettings, Info.DataTypeName)); case Write: return FAnyDataReference(TDataWriteReference<CppDataType>::CreateNew(InOperatorSettings, Info.DataTypeName)); case Value: return FAnyDataReference(TDataValueReference<CppDataType>::CreateNew(InOperatorSettings, Info.DataTypeName)); default: checkNoEntry(); } return {}; } virtual TSharedPtr<Audio::IProxyData> CreateProxy(UObject* InObject) const override { return {}; } virtual TSharedPtr<IDataChannel, ESPMode::ThreadSafe> CreateDataChannel(const Metasound::FOperatorSettings&) const override { return {}; } // Stubbed deprecated methods still required by interface virtual TUniquePtr<INode> CreateLiteralNode(Metasound::FLiteralNodeConstructorParams&&) const override { return {}; } virtual TUniquePtr<INode> CreateReceiveNode(const Metasound::FNodeInitData&) const override { return {}; } FDataTypeRegistryInfo Info; FMetasoundFrontendClass InputClass; TSharedPtr<const FNodeClassMetadata> InputClassMetadata; FMetasoundFrontendClass ConstructorInputClass; TSharedPtr<const FNodeClassMetadata> ConstructorInputClassMetadata; FMetasoundFrontendClass OutputClass; TSharedPtr<const FNodeClassMetadata> OutputClassMetadata; FMetasoundFrontendClass ConstructorOutputClass; TSharedPtr<const FNodeClassMetadata> ConstructorOutputClassMetadata; FMetasoundFrontendClass LiteralClass; FMetasoundFrontendClass VariableClass; TSharedPtr<const FNodeClassMetadata> VariableClassMetadata; FMetasoundFrontendClass VariableMutatorClass; TSharedPtr<const FNodeClassMetadata> VariableMutatorClassMetadata; FMetasoundFrontendClass VariableAccessorClass; TSharedPtr<const FNodeClassMetadata> VariableAccessorClassMetadata; FMetasoundFrontendClass VariableDeferredAccessorClass; TSharedPtr<const FNodeClassMetadata> VariableDeferredAccessorClassMetadata; TSharedPtr<IEnumDataTypeInterface> EnumInterface; TSharedPtr<IPolymorphicDataTypeInterface> PolymorphicInterface; IParameterAssignmentFunction RawAssignmentFunction; FLiteralAssignmentFunction LiteralAssignmentFunction = nullptr; }
736 Вызывает ensure(Audio::GetChannelRegistry().RegisterType(InSchema.Name, MakeUnique<CppChannelType>(InSchema, Audio::GetChannelRegistry())))
737 Вызывает ensure(IDataTypeRegistry::Get().RegisterDataType(MakeUnique<FDataDrivenEntry>(InSchema)))
```

<a id="sym-682760"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::MakeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 276 · function

```
FDataTypeRegistryInfo Metasound::AddCatDataFormat::FDataDrivenEntry::MakeInfo(const SchemaType & InSchema)
```

AST · строки 276–334

```
278 Объявляет — FDataTypeRegistryInfo Info;
280 Записывает в Info.DataTypeName значение InSchema.Name
283 Записывает в Info.PreferredLiteralType значение ELiteralType::String
286 Записывает в Info.bIsParsable значение true
287 Записывает в Info.bIsDefaultParsable значение false
288 Записывает в Info.bIsBoolParsable значение false
289 Записывает в Info.bIsIntParsable значение false
290 Записывает в Info.bIsFloatParsable значение false
291 Записывает в Info.bIsStringParsable значение true
292 Записывает в Info.bIsProxyParsable значение false
293 Записывает в Info.bIsUniquePtrProxyParsable_DEPRECATED значение false
294 Записывает в Info.bIsDefaultArrayParsable значение false
295 Записывает в Info.bIsBoolArrayParsable значение false
296 Записывает в Info.bIsIntArrayParsable значение false
297 Записывает в Info.bIsFloatArrayParsable значение false
298 Записывает в Info.bIsStringArrayParsable значение false
299 Записывает в Info.bIsProxyArrayParsable значение false
300 Записывает в Info.bIsUniquePtrProxyArrayParsable_DEPRECATED значение false
303 Записывает в Info.bIsEnum значение false
306 Записывает в Info.bIsExplicit значение false
309 Записывает в Info.bIsTransmittable значение false
312 Записывает в Info.bIsVariable значение false
315 Записывает в Info.bIsConstructorType значение false
318 Записывает в Info.bIsArrayType значение false
321 Записывает в Info.bIsArrayParseable значение false
324 Записывает в Info.ProxyGeneratorClass значение nullptr
327 Записывает в Info.bIsPolymorphic значение true
328 Записывает в Info.bIsAbstract значение InSchema.bIsAbstract
331 Записывает в Info.ParentDataTypeName значение InSchema.BaseType
333 Возвращает Info
```

<a id="sym-682761"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitNodeClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 336 · function

```
void Metasound::AddCatDataFormat::FDataDrivenEntry::InitNodeClasses()
```

AST · строки 336–374

```
338 Объявляет — const FName DataTypeName = Info.DataTypeName;
339 Объявляет — const FName UnnamedVertex;
341 Если (Info.bIsParsable)
343   Объявляет — const FNodeClassMetadata InputMeta = FInputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Reference);
344   Объявляет — const FNodeClassMetadata OutputMeta = FOutputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Reference);
345   Объявляет — const FNodeClassMetadata LiteralMeta = FLiteralNode::GetNodeMetadata(DataTypeName, EVertexAccessType::Reference);
347   Объявляет — using namespace Metasound::VariableNames;
350   Объявляет — FNodeClassMetadata VarMeta = TVariableNode<FBaseType>::CreateNodeClassMetadata();
351   Записывает в VarMeta.ClassName значение GetVariableNodeClassName(DataTypeName)
354   Объявляет — FNodeClassMetadata MutMeta = MetasoundVariableNodesPrivate::TVariableMutatorOperator<FBaseType>::GetNodeInfo();
355   Записывает в MutMeta.ClassName значение GetVariableMutatorNodeClassName(DataTypeName)
358   Объявляет — FNodeClassMetadata AccMeta = MetasoundVariableNodesPrivate::TVariableAccessorOperator<FBaseType>::GetNodeInfo();
359   Записывает в AccMeta.ClassName значение GetVariableAccessorNodeClassName(DataTypeName)
362   Объявляет — FNodeClassMetadata DefMeta = MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator<FBaseType>::GetNodeInfo();
363   Записывает в DefMeta.ClassName значение GetVariableDeferredAccessorNodeClassName(DataTypeName)
364   Вызывает InitNodeClassesBase(InputMeta, OutputMeta, LiteralMeta, VarMeta, MutMeta, AccMeta, DefMeta)
367 Если (Info.bIsConstructorType)
369   Вызывает InitNodeClassesBaseConstructor( FInputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Value), FOutputNode::CreateNodeClassMetadata(UnnamedVertex, DataTypeName, EVertexAccessType::Value) )
```

<a id="sym-682762"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitRawAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 376 · function

```
void Metasound::AddCatDataFormat::FDataDrivenEntry::InitRawAssignmentFunction()
```

AST · строки 376–385

```
378 Если (TIsCopyable<CppDataType>::Value)
380   Записывает в this->RawAssignmentFunction значение [](const void* Src, void* Dest) { *(static_cast<FBaseType*>(Dest)) = *(static_cast<const FBaseType*>(Src)); }
```

<a id="sym-682763"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitRawAssignmentFunction::__anon0b85c7010802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 381 · function

```
Metasound::AddCatDataFormat::FDataDrivenEntry::InitRawAssignmentFunction::__anon0b85c7010802(const void* Src, void* Dest)
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — []
382 Записывает в *(static_cast<FBaseType*>(Dest)) значение *(static_cast<const FBaseType*>(Src))
```

<a id="sym-682764"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitLiteralAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 387 · function

```
void Metasound::AddCatDataFormat::FDataDrivenEntry::InitLiteralAssignmentFunction()
```

AST · строки 387–399

```
389 Если (TIsCopyable<CppDataType>::Value)
391   Если (Info.bIsParsable)
393     Записывает в this->LiteralAssignmentFunction значение [](const FOperatorSettings& InOperatorSettings, const FLiteral& InLiteral, const FAnyDataReference& OutDataRef) { *OutDataRef.GetWritableValue<FBaseType>() = TDataTypeLiteralFactory<FBaseType>::CreateExplicitArgs(InOperatorSettings, InLiteral); }
```

<a id="sym-682765"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitLiteralAssignmentFunction::__anon0b85c7010902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 394 · function

```
Metasound::AddCatDataFormat::FDataDrivenEntry::InitLiteralAssignmentFunction::__anon0b85c7010902(const FOperatorSettings& InOperatorSettings, const FLiteral& InLiteral, const FAnyDataReference& OutDataRef)
```

Лямбда AST · строки 394–396

```
393 Захват лямбды — []
395 Записывает в *OutDataRef.GetWritableValue<FBaseType>() значение TDataTypeLiteralFactory<FBaseType>::CreateExplicitArgs(InOperatorSettings, InLiteral)
```

<a id="sym-682766"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitPolymorphicInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 401 · function

```
void Metasound::AddCatDataFormat::FDataDrivenEntry::InitPolymorphicInterface(const SchemaType & InSchema)
```

AST · строки 401–404

```
403 Записывает в this->PolymorphicInterface значение MakeShared<FPolymorphicDataTypeBase>(InSchema.Name, InSchema.BaseType)
```

<a id="sym-682767"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::FDataDrivenEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 407 · function

```
Metasound::AddCatDataFormat::FDataDrivenEntry::FDataDrivenEntry(const SchemaType & InSchema)
```

AST · строки 407–414

```
408 Инициализирует — : Info(MakeInfo(InSchema))
410 Вызывает InitNodeClasses()
411 Вызывает InitRawAssignmentFunction()
412 Вызывает InitLiteralAssignmentFunction()
413 Вызывает InitPolymorphicInterface(InSchema)
```

<a id="sym-682768"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::~FDataDrivenEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 416 · prototype

```
Metasound::AddCatDataFormat::FDataDrivenEntry::~FDataDrivenEntry()
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682769"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 418 · function

```
TUniquePtr<IDataTypeRegistryEntry> Metasound::AddCatDataFormat::FDataDrivenEntry::Clone() const
```

AST · строки 418–423

```
421 Вызывает checkNoEntry()
422 Возвращает {}
```

<a id="sym-682770"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 425 · function

```
const FDataTypeRegistryInfo & Metasound::AddCatDataFormat::FDataDrivenEntry::GetDataTypeInfo() const
```

Границы Ctags · строки 425–428

```
427 Возвращает Info
```

<a id="sym-682771"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetEnumInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 429 · function

```
TSharedPtr<const IEnumDataTypeInterface> Metasound::AddCatDataFormat::FDataDrivenEntry::GetEnumInterface() const
```

AST · строки 429–432

```
431 Возвращает {}
```

<a id="sym-682772"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetPolymorphicInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 433 · function

```
TSharedPtr<IPolymorphicDataTypeInterface> Metasound::AddCatDataFormat::FDataDrivenEntry::GetPolymorphicInterface() const
```

AST · строки 433–436

```
435 Возвращает PolymorphicInterface
435 Операция — ;
```

<a id="sym-682773"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 438 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendInputClass() const
```

Границы Ctags · строки 438–441

```
440 Возвращает InputClass
```

<a id="sym-682774"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetInputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 443 · function

```
TSharedPtr<const Metasound::FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetInputClassMetadata() const
```

AST · строки 443–446

```
445 Возвращает InputClassMetadata
```

<a id="sym-682775"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendConstructorInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 448 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendConstructorInputClass() const
```

Границы Ctags · строки 448–451

```
450 Возвращает ConstructorInputClass
```

<a id="sym-682776"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetConstructorInputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 453 · function

```
TSharedPtr<const Metasound::FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetConstructorInputClassMetadata() const
```

AST · строки 453–456

```
455 Возвращает ConstructorInputClassMetadata
```

<a id="sym-682777"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendLiteralClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 458 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendLiteralClass() const
```

Границы Ctags · строки 458–461

```
460 Возвращает LiteralClass
```

<a id="sym-682778"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 463 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendOutputClass() const
```

Границы Ctags · строки 463–466

```
465 Возвращает OutputClass
```

<a id="sym-682779"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetOutputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 468 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetOutputClassMetadata() const
```

AST · строки 468–471

```
470 Возвращает OutputClassMetadata
```

<a id="sym-682780"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendConstructorOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 473 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendConstructorOutputClass() const
```

Границы Ctags · строки 473–476

```
475 Возвращает ConstructorOutputClass
```

<a id="sym-682781"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetConstructorOutputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 478 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetConstructorOutputClassMetadata() const
```

AST · строки 478–481

```
480 Возвращает ConstructorOutputClassMetadata
```

<a id="sym-682782"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 483 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableClass() const
```

Границы Ctags · строки 483–486

```
485 Возвращает VariableClass
```

<a id="sym-682783"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 488 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableClassMetadata() const
```

AST · строки 488–491

```
490 Возвращает VariableClassMetadata
```

<a id="sym-682784"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableMutatorClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 493 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableMutatorClass() const
```

Границы Ctags · строки 493–496

```
495 Возвращает VariableMutatorClass
```

<a id="sym-682785"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableMutatorClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 498 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableMutatorClassMetadata() const
```

AST · строки 498–501

```
500 Возвращает VariableMutatorClassMetadata
```

<a id="sym-682786"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableAccessorClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 503 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableAccessorClass() const
```

Границы Ctags · строки 503–506

```
505 Возвращает VariableAccessorClass
```

<a id="sym-682787"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableAccessorClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 508 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableAccessorClassMetadata() const
```

AST · строки 508–511

```
510 Возвращает VariableAccessorClassMetadata
```

<a id="sym-682788"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableDeferredAccessorClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 513 · function

```
const FMetasoundFrontendClass & Metasound::AddCatDataFormat::FDataDrivenEntry::GetFrontendVariableDeferredAccessorClass() const
```

Границы Ctags · строки 513–516

```
515 Возвращает VariableDeferredAccessorClass
```

<a id="sym-682789"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableDeferredAccessorClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 518 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::AddCatDataFormat::FDataDrivenEntry::GetVariableDeferredAccessorClassMetadata() const
```

AST · строки 518–521

```
520 Возвращает VariableDeferredAccessorClassMetadata
```

<a id="sym-682790"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetRawAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 523 · function

```
const IParameterAssignmentFunction & Metasound::AddCatDataFormat::FDataDrivenEntry::GetRawAssignmentFunction() const
```

Границы Ctags · строки 523–526

```
525 Возвращает RawAssignmentFunction
```

<a id="sym-682791"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::GetLiteralAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 528 · function

```
FLiteralAssignmentFunction Metasound::AddCatDataFormat::FDataDrivenEntry::GetLiteralAssignmentFunction() const
```

AST · строки 528–531

```
530 Возвращает LiteralAssignmentFunction
```

<a id="sym-682792"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 533 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateOutputNode(FNodeData InNodeData) const
```

AST · строки 533–546

```
535 Если (OutputClassMetadata)
537   Объявляет — const FOutputVertexInterface& Outputs = InNodeData.Interface.GetOutputInterface();
538   Если (ensure(Outputs.Num() == 1))
540     Объявляет — const FVertexName& VertexName = Outputs.At(0).VertexName;
541     Возвращает MakeUnique<FOutputNode>(VertexName, MoveTemp(InNodeData), OutputClassMetadata.ToSharedRef())
545 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682793"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateConstructorOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 548 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateConstructorOutputNode(FNodeData InNodeData) const
```

AST · строки 548–560

```
550 Если (ConstructorOutputClassMetadata)
552   Объявляет — const FOutputVertexInterface& Outputs = InNodeData.Interface.GetOutputInterface();
553   Если (ensure(Outputs.Num() == 1))
555     Объявляет — const FVertexName& VertexName = Outputs.At(0).VertexName;
556     Возвращает MakeUnique<FOutputNode>(VertexName, MoveTemp(InNodeData), ConstructorOutputClassMetadata.ToSharedRef())
559 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682794"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitNodeClassesBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 562 · function

```
FORCENOINLINE void Metasound::AddCatDataFormat::FDataDrivenEntry::InitNodeClassesBase(const FNodeClassMetadata & InInputClassMetadata,const FNodeClassMetadata & InOutputClassMetadata,const FNodeClassMetadata & InLiteralPrototypeMetadata,const FNodeClassMetadata & InVariableClassMetadata,const FNodeClassMetadata & InVariableMutatorClassMetadata,const FNodeClassMetadata & InVariableAccessorClassMetadata,const FNodeClassMetadata & InVariableDeferredAccessorClassMetadata)
```

AST · строки 562–591

```
572 Записывает в this->InputClassMetadata значение MakeShared<FNodeClassMetadata>(InInputClassMetadata)
573 Записывает в this->InputClass значение GenerateClass(*this->InputClassMetadata, EMetasoundFrontendClassType::Input)
575 Записывает в this->OutputClassMetadata значение MakeShared<Metasound::FNodeClassMetadata>(InOutputClassMetadata)
576 Записывает в this->OutputClass значение GenerateClass(*this->OutputClassMetadata, EMetasoundFrontendClassType::Output)
578 Записывает в this->LiteralClass значение GenerateClass(InLiteralPrototypeMetadata, EMetasoundFrontendClassType::Literal)
580 Записывает в this->VariableClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableClassMetadata)
581 Записывает в this->VariableClass значение GenerateClass(*this->VariableClassMetadata, EMetasoundFrontendClassType::Variable)
583 Записывает в this->VariableMutatorClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableMutatorClassMetadata)
584 Записывает в this->VariableMutatorClass значение GenerateClass(*this->VariableMutatorClassMetadata, EMetasoundFrontendClassType::VariableMutator)
586 Записывает в this->VariableAccessorClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableAccessorClassMetadata)
587 Записывает в this->VariableAccessorClass значение GenerateClass(*this->VariableAccessorClassMetadata, EMetasoundFrontendClassType::VariableAccessor)
589 Записывает в this->VariableDeferredAccessorClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableDeferredAccessorClassMetadata)
590 Записывает в this->VariableDeferredAccessorClass значение GenerateClass(*this->VariableDeferredAccessorClassMetadata, EMetasoundFrontendClassType::VariableDeferredAccessor)
```

<a id="sym-682795"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::InitNodeClassesBaseConstructor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 593 · function

```
FORCENOINLINE void Metasound::AddCatDataFormat::FDataDrivenEntry::InitNodeClassesBaseConstructor(const FNodeClassMetadata & InConstructorInputClassMetadata,const FNodeClassMetadata & InConstructorOutputClassMetadata)
```

AST · строки 593–602

```
598 Записывает в this->ConstructorInputClassMetadata значение MakeShared<Metasound::FNodeClassMetadata>(InConstructorInputClassMetadata)
599 Записывает в this->ConstructorInputClass значение Metasound::Frontend::GenerateClass(*this->ConstructorInputClassMetadata, EMetasoundFrontendClassType::Input)
600 Записывает в this->ConstructorOutputClassMetadata значение MakeShared<Metasound::FNodeClassMetadata>(InConstructorOutputClassMetadata)
601 Записывает в this->ConstructorOutputClass значение Metasound::Frontend::GenerateClass(*this->ConstructorOutputClassMetadata, EMetasoundFrontendClassType::Output)
```

<a id="sym-682796"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 605 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateInputNode(Metasound::FNodeData InNodeData) const
```

AST · строки 605–617

```
607 Если (InputClassMetadata)
609   Объявляет — const FInputVertexInterface& Inputs = InNodeData.Interface.GetInputInterface();
610   Если (ensure(Inputs.Num() == 1))
612     Объявляет — const FVertexName& VertexName = Inputs.At(0).VertexName;
613     Возвращает MakeUnique<TPolyInputNode<FBaseType, EVertexAccessType::Reference>>(VertexName, MoveTemp(InNodeData), InputClassMetadata.ToSharedRef())
616 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682797"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateConstructorInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 621 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateConstructorInputNode(FNodeData InNodeData) const
```

AST · строки 621–637

```
623 Если (Info.bIsParsable && Info.bIsConstructorType)
625   Если (ConstructorInputClassMetadata)
627     Объявляет — const FInputVertexInterface& Inputs = InNodeData.Interface.GetInputInterface();
628     Если (ensure(Inputs.Num() == 1))
630       Объявляет — const FVertexName& VertexName = Inputs.At(0).VertexName;
631       Возвращает MakeUnique<TPolyInputNode<TDataType, EVertexAccessType::Value>>( VertexName, MoveTemp(InNodeData), ConstructorInputClassMetadata.ToSharedRef())
636 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682798"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 639 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableNode(FLiteral InLiteral,FNodeData InNodeData) const
```

AST · строки 639–649

```
641 Если (Info.bIsParsable)
643   Если (VariableClassMetadata)
645     Возвращает MakeUnique<TVariableNode<TDataType>>(MoveTemp(InLiteral), MoveTemp(InNodeData), VariableClassMetadata.ToSharedRef())
648 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682799"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 651 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableMutatorNode(FNodeData InNodeData) const
```

AST · строки 651–661

```
653 Если (Info.bIsParsable)
655   Если (VariableMutatorClassMetadata)
657     Возвращает MakeUnique<TVariableMutatorNode<TDataType>>(MoveTemp(InNodeData), VariableMutatorClassMetadata.ToSharedRef())
660 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682800"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 663 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableAccessorNode(FNodeData InNodeData) const
```

AST · строки 663–673

```
665 Если (Info.bIsParsable)
667   Если (VariableAccessorClassMetadata)
669     Возвращает MakeUnique<TVariableAccessorNode<TDataType>>(MoveTemp(InNodeData), VariableAccessorClassMetadata.ToSharedRef())
672 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682801"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 675 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateVariableDeferredAccessorNode(FNodeData InNodeData) const
```

AST · строки 675–685

```
677 Если (Info.bIsParsable)
679   Если (VariableDeferredAccessorClassMetadata)
681     Возвращает MakeUnique<TVariableDeferredAccessorNode<TDataType>>(MoveTemp(InNodeData), VariableDeferredAccessorClassMetadata.ToSharedRef())
684 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682802"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 687 · function

```
TOptional<FAnyDataReference> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateDataReference(EDataReferenceAccessType InAccessType,const FLiteral & InLiteral,const FOperatorSettings & InOperatorSettings) const
```

AST · строки 687–700

```
690 Объявляет — using enum EDataReferenceAccessType;
690 Операция — ;
691 Выбор ветви — switch (InAccessType)
693   Ветка Read
693     Возвращает FAnyDataReference(TDataReadReference<CppDataType>::CreateNew(InOperatorSettings, Info.DataTypeName))
694   Ветка Write
694     Возвращает FAnyDataReference(TDataWriteReference<CppDataType>::CreateNew(InOperatorSettings, Info.DataTypeName))
695   Ветка Value
695     Возвращает FAnyDataReference(TDataValueReference<CppDataType>::CreateNew(InOperatorSettings, Info.DataTypeName))
696   Ветка default
697     Вызывает checkNoEntry()
699 Возвращает {}
```

<a id="sym-682803"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 703 · function

```
TSharedPtr<Audio::IProxyData> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateProxy(UObject * InObject) const
```

AST · строки 703–703

```
703 Возвращает {}
```

<a id="sym-682804"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 704 · function

```
TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateDataChannel(const Metasound::FOperatorSettings &) const
```

AST · строки 704–704

```
704 Возвращает {}
```

<a id="sym-682805"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateLiteralNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 707 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateLiteralNode(Metasound::FLiteralNodeConstructorParams &&) const
```

AST · строки 707–707

```
707 Возвращает {}
```

<a id="sym-682806"></a>

## Metasound::AddCatDataFormat::FDataDrivenEntry::CreateReceiveNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 708 · function

```
TUniquePtr<INode> Metasound::AddCatDataFormat::FDataDrivenEntry::CreateReceiveNode(const Metasound::FNodeInitData &) const
```

AST · строки 708–708

```
708 Возвращает {}
```

<a id="sym-682807"></a>

## Metasound::BuildSchemaLoadOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 741 · function

```
bool Metasound::BuildSchemaLoadOrder(const TMap<FName,SchemaType> & InSchemas,TArray<FName> & OutLoadOrder,FName & OutProblemNode,FName & OutProblemParent,TArray<FName> & OutCyclicNodes)
```

AST · строки 741–827

```
744 Вызывает OutLoadOrder.Reset()
745 Вызывает OutCyclicNodes.Reset()
746 Записывает в OutProblemNode значение {}
747 Записывает в OutProblemParent значение {}
749 Объявляет — TMap<FName, TArray<FName>> ChildrenMap;
750 Объявляет — TMap<FName, int32> Degree;
751 Вызывает ChildrenMap.Reserve(InSchemas.Num())
752 Вызывает Degree.Reserve(InSchemas.Num())
754 Перебор — for (auto i : InSchemas)
756   Вызывает Degree.Add(i.Key, 0)
757   Вызывает ChildrenMap.FindOrAdd(i.Key)
759 Перебор — for (auto i : InSchemas)
761   Объявляет — const FName Child = i.Key;
762   Объявляет — const FName Parent = i.Value.BaseType;
765   Если (Parent.IsNone())
767     Переходит к следующей итерации — continue;
770   Иначе
770     Если (InSchemas.Contains(Parent))
772       Вызывает ChildrenMap.FindOrAdd(Parent).Add(Child)
773       Операция — ++Degree.FindChecked(Child)
776     Иначе
776       Если (!Audio::GetChannelRegistry().FindChannel(Parent))
778         Записывает в OutProblemNode значение Child
779         Записывает в OutProblemParent значение Parent
780         Возвращает false
784 Объявляет — TArray<FName> Ready;
785 Вызывает Ready.Reserve(InSchemas.Num())
786 Перебор — for (auto i : Degree)
789   Если (i.Value == 0)
791     Вызывает Ready.Add(i.Key)
795 Цикл с условием — while (Ready.Num() > 0)
797   Объявляет — const FName Current = Ready.Pop();
798   Вызывает OutLoadOrder.Add(Current)
799   Если (const TArray<FName>* Children = ChildrenMap.Find(Current))
801     Перебор — for (const FName Child : *Children)
803       Если (int32& Deg = Degree.FindChecked(Child); !--Deg)
805         Вызывает Ready.Add(Child)
811 Если (OutLoadOrder.Num() != InSchemas.Num())
813   Перебор — for (auto i : Degree)
815     Если (i.Value > 0)
817       Вызывает OutCyclicNodes.Add(i.Key)
822   Возвращает false
826 Возвращает true
```

<a id="sym-682808"></a>

## Metasound::LoadSchemas

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 830 · function

```
TArray<FName> Metasound::LoadSchemas(const FString & Path)
```

AST · строки 830–895

```
832 Объявляет — TArray<FString> SchemasFiles;
833 Вызывает IFileManager::Get().FindFiles(SchemasFiles, *Path, TEXT(".json"))
835 Объявляет — TMap<FName, SchemaType> Schemas;
836 Цикл — for (int32 i = 0; i < SchemasFiles.Num(); i++)
838   Объявляет — const FString File = Path / SchemasFiles[i];
839   Если (TUniquePtr<FArchive> Reader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*File)))
841     Объявляет — TJsonStructDeserializerBackend<DefaultCharType> Backend(*Reader);
842     Объявляет — SchemaType Schema;
843     Вызывает FStructDeserializer::Deserialize(Schema, Backend)
844     Если (ensureMsgf(Schema.FamilyType == CppChannelType::GetFamilyTypeName(), TEXT("Failed load schema. File=%s, LastError=%s"), *File, *Backend.GetLastErrorMessage()))
847       Записывает в Schema.Name значение AddCatNamespaceToName(Schema.Name)
848       Записывает в Schema.BaseType значение AddCatNamespaceToName(Schema.BaseType)
849       Вызывает ensure(Schemas.Find(Schema.Name) == nullptr)
850       Вызывает Schemas.Add(Schema.Name, Schema)
855 Объявляет — TArray<FName> Order;
856 Объявляет — TArray<FName> CyclicNodes;
857 Если (FName ProblemNode, ProblemParent; !BuildSchemaLoadOrder(Schemas, Order, ProblemNode, ProblemParent, CyclicNodes))
859   Ветка препроцессора — #if !NO_LOGGING
860     Вызывает UE_CLOGF(!ProblemNode.IsNone(), LogMetaSound, Display, "LoadChannelAgosticDataSchemas: Error failed to find parent '%ls' in schema '%ls'", *ProblemParent.ToString(), *ProblemNode.ToString())
864     Если (CyclicNodes.Num() > 0)
866       Объявляет — auto WalkCycle = [&Schemas](FName Node) -> TArray<FName> { TArray<FName> Cycles; TSet<FName> Seen; while (!Seen.Contains(Node)) { Cycles.Add(Node); Seen.Add(Node); Node = Schemas[Node].BaseType; } return Cycles; };
878       Перебор — for (FName i : CyclicNodes)
880         Объявляет — TArray<FName> Cyclic = WalkCycle(i);
881         Вызывает UE_LOGF(LogMetaSound, Error, "LoadChannelAgosticDataSchemas: Found cyclic loop in data schema '%ls'", *FString::JoinBy(Cyclic, TEXT(" -> "), [](const FName Name){ return Name.ToString(); }))
887   Возвращает {}
889 Перебор — for (const FName i : Order)
891   Вызывает AddCatDataFormat<SchemaType,CppChannelType, CppDataType>(*Schemas.Find(i))
894 Возвращает Order
```

<a id="sym-682809"></a>

## Metasound::LoadSchemas::__anon0b85c7010a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 867 · function

```
TArray<FName> Metasound::LoadSchemas::__anon0b85c7010a02(FName Node)
```

Лямбда AST · строки 867–877

```
866 Захват лямбды — [&Schemas]
868 Объявляет — TArray<FName> Cycles;
869 Объявляет — TSet<FName> Seen;
870 Цикл с условием — while (!Seen.Contains(Node))
872   Вызывает Cycles.Add(Node)
873   Вызывает Seen.Add(Node)
874   Записывает в Node значение Schemas[Node].BaseType
876 Возвращает Cycles
```

<a id="sym-682810"></a>

## Metasound::LoadSchemas::__anon0b85c7010b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 882 · function

```
Metasound::LoadSchemas::__anon0b85c7010b02(const FName Name)
```

Лямбда AST · строки 882–882

```
882 Захват лямбды — []
882 Возвращает Name.ToString()
```

<a id="sym-682811"></a>

## Metasound::LoadChannelAgnosticDataSchemas

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 897 · function

```
TArray<FName> Metasound::LoadChannelAgnosticDataSchemas(const FString & InContentPath)
```

AST · строки 897–907

```
899 Объявляет — TArray<FName> LoadedSchemas;
900 Объявляет — const FString SchemaPath = InContentPath / TEXT("Schemas") / TEXT("ChannelAgnostic");
901 Вызывает LoadedSchemas.Append(LoadSchemas<FCatDiscreteDataSchema, FMetasoundDiscreteChannelTypeFamily, FDiscreteChannelAgnosticType>( SchemaPath / TEXT("Discrete")))
902 Вызывает LoadedSchemas.Append(LoadSchemas<FCatSoundfieldDataSchema, FMetasoundSoundfieldChannelTypeFamily, FSoundfieldChannelAgnosticType>( SchemaPath / TEXT("Soundfield")))
903 Вызывает LoadedSchemas.Append(LoadSchemas<FCatCompositeDataSchema, FMetasoundCompositeChannelTypeFamily, FCompositeChannelAgnosticType>( SchemaPath / TEXT("Composite")))
904 Вызывает UE_LOGF(LogMetaSound, Display, "LoadChannelAgosticDataSchemas: Loaded %d schemas from [%ls]",LoadedSchemas.Num(), *SchemaPath)
906 Возвращает LoadedSchemas
```

<a id="sym-682812"></a>

## Metasound::UnloadChannelAgnosticDataSchemas

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 909 · function

```
void Metasound::UnloadChannelAgnosticDataSchemas(const TArray<FName> & InSchemas)
```

AST · строки 909–916

```
911 Перебор — for (const FName i : InSchemas)
913   Вызывает Frontend::IDataTypeRegistry::Get().UnregisterDataType(i)
914   Вызывает Audio::GetChannelRegistry().UnregisterType(i)
```

<a id="sym-682813"></a>

## Metasound::AddNamespaceToName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 919 · function

```
FName Metasound::AddNamespaceToName(const FName InDatatype,const FName InNamespace)
```

AST · строки 919–926

```
921 Если (InNamespace != InDatatype && !InDatatype.ToString().StartsWith(InNamespace.ToString()))
923   Возвращает *FString::Printf(TEXT("%s%s"), *InNamespace.ToString(), *InDatatype.ToString())
925 Возвращает InDatatype
```

<a id="sym-682814"></a>

## Metasound::AddCatNamespaceToName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticDataSchemas.cpp, строка 928 · function

```
FName Metasound::AddCatNamespaceToName(const FName InDatatype)
```

AST · строки 928–932

```
930 Объявляет — static const FName Cat(TEXT("Cat:"));
931 Возвращает AddNamespaceToName(InDatatype, Cat)
```

<a id="sym-682815"></a>

## Metasound::ChannelAgnosticTypePrivate::EnsureDefaultTypesRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 13 · prototype

```
void Metasound::ChannelAgnosticTypePrivate::EnsureDefaultTypesRegistered()
```

[Разбор связанной реализации](symbols-0683.md#sym-682832)

<a id="sym-682816"></a>

## Metasound::FChannelAgnosticType::GetCatDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 20 · function

```
FName Metasound::FChannelAgnosticType::GetCatDefaultCatFormat()
```

Возвращает результат FDiscreteChannelAgnosticType::GetDefaultCatFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FDiscreteChannelAgnosticType::GetDefaultCatFormat()
```

<a id="sym-682817"></a>

## Metasound::FChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 26 · function

```
TSharedRef<FChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 26–41

```
29 Объявляет — using namespace Audio;
30 Объявляет — auto& Type = GetChannelRegistry().FindConcreteChannelChecked(InDerivedType);
31 Если (Type.Cast<FCompositeChannelTypeFamily>())
33   Возвращает FCompositeChannelAgnosticType::CreateNew(InSettings, InDerivedType)
35 Если (Type.Cast<FSoundfieldChannelTypeFamily>())
37   Возвращает FSoundfieldChannelAgnosticType::CreateNew(InSettings, InDerivedType)
39 Вызывает check(Type.Cast<FDiscreteChannelTypeFamily>())
40 Возвращает FDiscreteChannelAgnosticType::CreateNew(InSettings, InDerivedType)
```

<a id="sym-682818"></a>

## Metasound::FDiscreteChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 42 · function

```
TSharedRef<FDiscreteChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FDiscreteChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 42–45

```
44 Возвращает MakeShared<FDiscreteChannelAgnosticType, ESPMode::NotThreadSafe>(InSettings, InDerivedType)
```

<a id="sym-682819"></a>

## Metasound::FCompositeChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 46 · function

```
TSharedRef<FCompositeChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FCompositeChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 46–49

```
48 Возвращает MakeShared<FCompositeChannelAgnosticType, ESPMode::NotThreadSafe>(InSettings, InDerivedType)
```

<a id="sym-682820"></a>

## Metasound::FSoundfieldChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 50 · function

```
TSharedRef<FSoundfieldChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FSoundfieldChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 50–53

```
52 Возвращает MakeShared<FSoundfieldChannelAgnosticType, ESPMode::NotThreadSafe>(InSettings, InDerivedType)
```

<a id="sym-682821"></a>

## Metasound::FSoundfieldChannelAgnosticType::GetDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 55 · function

```
FName Metasound::FSoundfieldChannelAgnosticType::GetDefaultCatFormat()
```

AST · строки 55–59

```
57 Объявляет — static const FName DefaultFormat(TEXT("Cat:AmbisonicsOrder2"));
58 Возвращает DefaultFormat
```

<a id="sym-682822"></a>

## Metasound::FCompositeChannelAgnosticType::GetDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 61 · function

```
FName Metasound::FCompositeChannelAgnosticType::GetDefaultCatFormat()
```

AST · строки 61–65

```
63 Объявляет — static const FName DefaultFormat(TEXT("Cat:CompositePlaceholder"));
64 Возвращает DefaultFormat
```

<a id="sym-682823"></a>

## Metasound::FDiscreteChannelAgnosticType::GetDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 67 · function

```
FName Metasound::FDiscreteChannelAgnosticType::GetDefaultCatFormat()
```

AST · строки 67–76

```
69 Объявляет — static const FName DefaultFormat(TEXT("Cat:Mono1Dot0"));
70 Если (Audio::GetChannelRegistry().FindConcreteChannel(DefaultFormat) == nullptr)
72   Вызывает UE_LOGF(LogMetaSound, Warning, "The default channel type '%ls' is not registered. Calling EnsureDefaultTypesRegistered() ", *DefaultFormat.ToString())
73   Вызывает ChannelAgnosticTypePrivate::EnsureDefaultTypesRegistered()
75 Возвращает DefaultFormat
```

<a id="sym-682824"></a>

## Metasound::FChannelAgnosticType::CreateWriteReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 79 · function

```
TOptional<TDataWriteReference<FChannelAgnosticType>> Metasound::FChannelAgnosticType::CreateWriteReference(const FName InDerivedType,const FOperatorSettings & InOpSettings)
```

AST · строки 79–94

```
81 Объявляет — using namespace Frontend;
82 Объявляет — const FLiteral Literal(InDerivedType.ToString());
83 Если (FDataTypeRegistryInfo Info; IDataTypeRegistry::Get().GetDataTypeInfo(InDerivedType, Info) && Info.bIsAbstract && Info.bIsPolymorphic)
86   Возвращает {}
88 Объявляет — const TOptional<FAnyDataReference> Ref = IDataTypeRegistry::Get().CreateDataReference(InDerivedType, EDataReferenceAccessType::Write, Literal, InOpSettings);
89 Если (Ref.IsSet())
91   Возвращает Ref->GetAs<TDataWriteReference<FChannelAgnosticType>>()
93 Возвращает {}
```

<a id="sym-682825"></a>

## Metasound::FChannelAgnosticType::FChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 99 · function

```
Metasound::FChannelAgnosticType::FChannelAgnosticType(const FOperatorSettings & InSettings,const FName & InChannelTypeName)
```

AST · строки 99–101

```
100 Инициализирует — : FChannelAgnosticType(InSettings.GetNumFramesPerBlock(), InChannelTypeName)
101 Пустое тело функции.
```

<a id="sym-682826"></a>

## Metasound::FDiscreteChannelAgnosticType::CreateWriteReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 103 · function

```
TOptional<TDataWriteReference<FDiscreteChannelAgnosticType>> Metasound::FDiscreteChannelAgnosticType::CreateWriteReference(const FName InDerivedType,const FOperatorSettings & InOpSettings)
```

AST · строки 103–118

```
105 Объявляет — using namespace Frontend;
106 Объявляет — const FLiteral Literal(InDerivedType.ToString());
107 Если (FDataTypeRegistryInfo Info; IDataTypeRegistry::Get().GetDataTypeInfo(InDerivedType, Info) && Info.bIsAbstract && Info.bIsPolymorphic)
110   Возвращает {}
112 Объявляет — const TOptional<FAnyDataReference> Ref = IDataTypeRegistry::Get().CreateDataReference(InDerivedType, EDataReferenceAccessType::Write, Literal, InOpSettings);
113 Если (Ref.IsSet())
115   Возвращает Ref->GetAs<TDataWriteReference<FDiscreteChannelAgnosticType>>()
117 Возвращает {}
```

<a id="sym-682827"></a>

## Metasound::FChannelAgnosticType::FChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 120 · function

```
Metasound::FChannelAgnosticType::FChannelAgnosticType(const int32 InNumFramesPerBlock,const FName & InChannelTypeName)
```

AST · строки 120–122

```
121 Инициализирует — : Super(Audio::GetChannelRegistry().FindConcreteChannelChecked(InChannelTypeName), InNumFramesPerBlock)
122 Пустое тело функции.
```

<a id="sym-682828"></a>

## Metasound::REGISTER_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 143 · prototype

```
Metasound::REGISTER_METASOUND_POLY_TYPE(FChannelAgnosticType)
```

[Одноимённые определения макроса](macros.md#macro-1722)

<a id="sym-682829"></a>

## Metasound::REGISTER_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 152 · prototype

```
Metasound::REGISTER_METASOUND_POLY_TYPE(FCompositeChannelAgnosticType)
```

[Одноимённые определения макроса](macros.md#macro-1722)

<a id="sym-682830"></a>

## Metasound::REGISTER_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 157 · prototype

```
Metasound::REGISTER_METASOUND_POLY_TYPE(FDiscreteChannelAgnosticType)
```

[Одноимённые определения макроса](macros.md#macro-1722)

<a id="sym-682831"></a>

## Metasound::REGISTER_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 162 · prototype

```
Metasound::REGISTER_METASOUND_POLY_TYPE(FSoundfieldChannelAgnosticType)
```

[Одноимённые определения макроса](macros.md#macro-1722)

<a id="sym-682832"></a>

## Metasound::ChannelAgnosticTypePrivate::EnsureDefaultTypesRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 166 · function

```
void Metasound::ChannelAgnosticTypePrivate::EnsureDefaultTypesRegistered()
```

AST · строки 166–213

```
168 Объявляет — using namespace Audio;
170 Объявляет — IChannelTypeRegistry& Registry = GetChannelRegistry();
172 Если (!Registry.FindChannel(NAME_Discrete))
174   Вызывает RegisterCatBaseClassesWithChannelRegistry()
177 Если (!Registry.FindChannel(NAME_Mono))
180   Вызывает Registry.RegisterType( NAME_Mono, MakeUnique<FDiscreteChannelTypeFamily>( NAME_Mono, Registry.FindChannel(NAME_Discrete), TEXT("Mono"), TArray<FDiscreteChannelTypeFamily::FSpeaker>(), true, // Parents default true))
191 Если (!Registry.FindChannel(NAME_Mono1Dot0))
194   Вызывает Registry.RegisterType( NAME_Mono1Dot0, MakeUnique<FDiscreteChannelTypeFamily>( NAME_Mono1Dot0, Registry.FindChannel(NAME_Mono), TEXT("Mono (1.0)"), TArray { FDiscreteChannelTypeFamily::FSpeaker { .ID =TEXT("FL"), // Note use of FL (but azimuth of center). .AzimuthDegrees = 0, .ElevationDegrees = 0, .bIsSpatialized = true } }, true, // Parents default. false))
```

<a id="sym-682833"></a>

## Metasound::IsExperimentalPluginEnabled

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundChannelAgnosticType.cpp, строка 216 · function

```
bool Metasound::IsExperimentalPluginEnabled()
```

AST · строки 216–220

```
218 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindEnabledPlugin(TEXT("MetasoundExperimental"));
219 Возвращает Plugin.IsValid()
```

<a id="sym-682834"></a>

## Metasound::RegisterAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundConverterNodeRegistrationMacro.cpp, строка 10 · function

```
bool Metasound::RegisterAutoConverterNode(const AutoConverterNodePrivate::FConvertDataTypeInfo & InConvertInfo)
```

AST · строки 10–25

```
12 Объявляет — using namespace AutoConverterNodePrivate;
13 Объявляет — using namespace Frontend;
15 Объявляет — FConverterNodeRegistryKey RegistryKey = { InConvertInfo.FromDataTypeName, InConvertInfo.ToDataTypeName };
17 Объявляет — FConverterNodeInfo ConverterNodeInfo = { GetInputName(InConvertInfo), GetOutputName(InConvertInfo), CreateAutoConverterNodeClassRegistryKey(InConvertInfo.FromDataTypeName, InConvertInfo.ToDataTypeName) };
24 Возвращает INodeClassRegistry::GetChecked().RegisterConversionNode(RegistryKey, ConverterNodeInfo)
```

<a id="sym-682835"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterSendAndReceiveNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 9 · function

```
void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterSendAndReceiveNodes(const FName & InDataTypeName,const FModuleInfo & InModuleInfo)
```

AST · строки 9–13

```
11 Вызывает UnregisterNode(SendNodePrivate::CreateNodeClassRegistryKey(InDataTypeName), InModuleInfo)
12 Вызывает UnregisterNode(ReceiveNodePrivate::CreateNodeClassRegistryKey(InDataTypeName), InModuleInfo)
```

<a id="sym-682836"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 15 · function

```
void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNode(INodeClassRegistry & InRegistry,const FName & InFromDataTypeName,const FName & InToDataTypeName,const FModuleInfo & InModuleInfo)
```

AST · строки 15–24

```
17 Объявляет — const Metasound::Frontend::FNodeClassRegistryKey Key = AutoConverterNodePrivate::CreateAutoConverterNodeClassRegistryKey(InFromDataTypeName, InToDataTypeName);
19 Если (InRegistry.IsNodeRegistered(Key))
21   Вызывает UnregisterNode(Key, InModuleInfo)
23 Вызывает InRegistry.UnregisterConversionNode(FConverterNodeClassRegistryKey{InFromDataTypeName, InToDataTypeName}, Key)
```

<a id="sym-682837"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 26 · function

```
void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNodes(const FName & InDataTypeName,const FModuleInfo & InModuleInfo)
```

AST · строки 26–40

```
28 Объявляет — INodeClassRegistry& Registry = INodeClassRegistry::GetChecked();
30 Вызывает UnregisterAutoConverterNode(Registry, GetMetasoundDataTypeName<bool>(), InDataTypeName, InModuleInfo)
31 Вызывает UnregisterAutoConverterNode(Registry, GetMetasoundDataTypeName<int32>(), InDataTypeName, InModuleInfo)
32 Вызывает UnregisterAutoConverterNode(Registry, GetMetasoundDataTypeName<float>(), InDataTypeName, InModuleInfo)
33 Вызывает UnregisterAutoConverterNode(Registry, GetMetasoundDataTypeName<FString>(), InDataTypeName, InModuleInfo)
36 Вызывает UnregisterAutoConverterNode(Registry, InDataTypeName, GetMetasoundDataTypeName<bool>(), InModuleInfo)
37 Вызывает UnregisterAutoConverterNode(Registry, InDataTypeName, GetMetasoundDataTypeName<int32>(), InModuleInfo)
38 Вызывает UnregisterAutoConverterNode(Registry, InDataTypeName, GetMetasoundDataTypeName<float>(), InModuleInfo)
39 Вызывает UnregisterAutoConverterNode(Registry, InDataTypeName, GetMetasoundDataTypeName<FString>(), InModuleInfo)
```

<a id="sym-682838"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::FDataTypeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 43 · function

```
Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::FDataTypeRegistryEntryBase(const Frontend::FDataTypeRegistryInfo & Info,const TSharedPtr<Frontend::IEnumDataTypeInterface> & EnumInterface)
```

AST · строки 43–46

```
44 Инициализирует — : Info(Info), EnumInterface(EnumInterface)
45 Пустое тело функции.
```

<a id="sym-682839"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::~FDataTypeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 48 · function

```
Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::~FDataTypeRegistryEntryBase()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-682840"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 50 · function

```
const Frontend::FDataTypeRegistryInfo & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetDataTypeInfo() const
```

Границы Ctags · строки 50–53

```
52 Возвращает Info
```

<a id="sym-682841"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetEnumInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 55 · function

```
TSharedPtr<const Frontend::IEnumDataTypeInterface> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetEnumInterface() const
```

AST · строки 55–58

```
57 Возвращает EnumInterface
```

<a id="sym-682842"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetPolymorphicInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 60 · function

```
TSharedPtr<IPolymorphicDataTypeInterface> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetPolymorphicInterface() const
```

AST · строки 60–63

```
62 Возвращает PolymorphicInterface
```

<a id="sym-682843"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 65 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendInputClass() const
```

Границы Ctags · строки 65–68

```
67 Возвращает InputClass
```

<a id="sym-682844"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetInputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 70 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetInputClassMetadata() const
```

AST · строки 70–73

```
72 Возвращает InputClassMetadata
```

<a id="sym-682845"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendConstructorInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 75 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendConstructorInputClass() const
```

Границы Ctags · строки 75–78

```
77 Возвращает ConstructorInputClass
```

<a id="sym-682846"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetConstructorInputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 80 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetConstructorInputClassMetadata() const
```

AST · строки 80–83

```
82 Возвращает ConstructorInputClassMetadata
```

<a id="sym-682847"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendLiteralClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 85 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendLiteralClass() const
```

Границы Ctags · строки 85–88

```
87 Возвращает LiteralClass
```

<a id="sym-682848"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 90 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendOutputClass() const
```

Границы Ctags · строки 90–93

```
92 Возвращает OutputClass
```

<a id="sym-682849"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetOutputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 95 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetOutputClassMetadata() const
```

AST · строки 95–98

```
97 Возвращает OutputClassMetadata
```

<a id="sym-682850"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendConstructorOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 100 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendConstructorOutputClass() const
```

Границы Ctags · строки 100–103

```
102 Возвращает ConstructorOutputClass
```

<a id="sym-682851"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetConstructorOutputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 105 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetConstructorOutputClassMetadata() const
```

AST · строки 105–108

```
107 Возвращает ConstructorOutputClassMetadata
```

<a id="sym-682852"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 110 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableClass() const
```

Границы Ctags · строки 110–113

```
112 Возвращает VariableClass
```

<a id="sym-682853"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 115 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableClassMetadata() const
```

AST · строки 115–118

```
117 Возвращает VariableClassMetadata
```

<a id="sym-682854"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableMutatorClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 120 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableMutatorClass() const
```

Границы Ctags · строки 120–123

```
122 Возвращает VariableMutatorClass
```

<a id="sym-682855"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableMutatorClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 125 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableMutatorClassMetadata() const
```

AST · строки 125–128

```
127 Возвращает VariableMutatorClassMetadata
```

<a id="sym-682856"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableAccessorClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 130 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableAccessorClass() const
```

Границы Ctags · строки 130–133

```
132 Возвращает VariableAccessorClass
```

<a id="sym-682857"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableAccessorClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 135 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableAccessorClassMetadata() const
```

AST · строки 135–138

```
137 Возвращает VariableAccessorClassMetadata
```

<a id="sym-682858"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableDeferredAccessorClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 140 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendVariableDeferredAccessorClass() const
```

Границы Ctags · строки 140–143

```
142 Возвращает VariableDeferredAccessorClass
```

<a id="sym-682859"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableDeferredAccessorClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 145 · function

```
TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetVariableDeferredAccessorClassMetadata() const
```

AST · строки 145–148

```
147 Возвращает VariableDeferredAccessorClassMetadata
```

<a id="sym-682860"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetRawAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 150 · function

```
const Frontend::IParameterAssignmentFunction & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetRawAssignmentFunction() const
```

Границы Ctags · строки 150–153

```
152 Возвращает RawAssignmentFunction
```

<a id="sym-682861"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetLiteralAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 155 · function

```
Frontend::FLiteralAssignmentFunction Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetLiteralAssignmentFunction() const
```

AST · строки 155–158

```
157 Возвращает LiteralAssignmentFunction
```

<a id="sym-682862"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::CreateOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 160 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::CreateOutputNode(FNodeData InNodeData) const
```

AST · строки 160–173

```
162 Если (OutputClassMetadata)
164   Объявляет — const FOutputVertexInterface& Outputs = InNodeData.Interface.GetOutputInterface();
165   Если (ensure(Outputs.Num() == 1))
167     Объявляет — const FVertexName& VertexName = Outputs.At(0).VertexName;
168     Возвращает MakeUnique<FOutputNode>(VertexName, MoveTemp(InNodeData), OutputClassMetadata.ToSharedRef())
172 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682863"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::CreateConstructorOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 175 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::CreateConstructorOutputNode(FNodeData InNodeData) const
```

AST · строки 175–187

```
177 Если (ConstructorOutputClassMetadata)
179   Объявляет — const FOutputVertexInterface& Outputs = InNodeData.Interface.GetOutputInterface();
180   Если (ensure(Outputs.Num() == 1))
182     Объявляет — const FVertexName& VertexName = Outputs.At(0).VertexName;
183     Возвращает MakeUnique<FOutputNode>(VertexName, MoveTemp(InNodeData), ConstructorOutputClassMetadata.ToSharedRef())
186 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-682864"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::InitNodeClassesBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 189 · function

```
FORCENOINLINE void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::InitNodeClassesBase(const FNodeClassMetadata & InInputClassMetadata,const FNodeClassMetadata & InOutputClassMetadata,const FNodeClassMetadata & InLiteralPrototypeMetadata,const FNodeClassMetadata & InVariableClassMetadata,const FNodeClassMetadata & InVariableMutatorClassMetadata,const FNodeClassMetadata & InVariableAccessorClassMetadata,const FNodeClassMetadata & InVariableDeferredAccessorClassMetadata)
```

AST · строки 189–218

```
199 Записывает в this->InputClassMetadata значение MakeShared<FNodeClassMetadata>(InInputClassMetadata)
200 Записывает в this->InputClass значение Metasound::Frontend::GenerateClass(*this->InputClassMetadata, EMetasoundFrontendClassType::Input)
202 Записывает в this->OutputClassMetadata значение MakeShared<FNodeClassMetadata>(InOutputClassMetadata)
203 Записывает в this->OutputClass значение Metasound::Frontend::GenerateClass(*this->OutputClassMetadata, EMetasoundFrontendClassType::Output)
205 Записывает в this->LiteralClass значение Metasound::Frontend::GenerateClass(InLiteralPrototypeMetadata, EMetasoundFrontendClassType::Literal)
207 Записывает в this->VariableClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableClassMetadata)
208 Записывает в this->VariableClass значение Metasound::Frontend::GenerateClass(*this->VariableClassMetadata, EMetasoundFrontendClassType::Variable)
210 Записывает в this->VariableMutatorClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableMutatorClassMetadata)
211 Записывает в this->VariableMutatorClass значение Metasound::Frontend::GenerateClass(*this->VariableMutatorClassMetadata, EMetasoundFrontendClassType::VariableMutator)
213 Записывает в this->VariableAccessorClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableAccessorClassMetadata)
214 Записывает в this->VariableAccessorClass значение Metasound::Frontend::GenerateClass(*this->VariableAccessorClassMetadata, EMetasoundFrontendClassType::VariableAccessor)
216 Записывает в this->VariableDeferredAccessorClassMetadata значение MakeShared<FNodeClassMetadata>(InVariableDeferredAccessorClassMetadata)
217 Записывает в this->VariableDeferredAccessorClass значение Metasound::Frontend::GenerateClass(*this->VariableDeferredAccessorClassMetadata, EMetasoundFrontendClassType::VariableDeferredAccessor)
```

<a id="sym-682865"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::InitNodeClassesBaseConstructor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 220 · function

```
FORCENOINLINE void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::InitNodeClassesBaseConstructor(const FNodeClassMetadata & InConstructorInputClassMetadata,const FNodeClassMetadata & InConstructorOutputClassMetadata)
```

AST · строки 220–229

```
225 Записывает в this->ConstructorInputClassMetadata значение MakeShared<FNodeClassMetadata>(InConstructorInputClassMetadata)
226 Записывает в this->ConstructorInputClass значение Metasound::Frontend::GenerateClass(*this->ConstructorInputClassMetadata, EMetasoundFrontendClassType::Input)
227 Записывает в this->ConstructorOutputClassMetadata значение MakeShared<FNodeClassMetadata>(InConstructorOutputClassMetadata)
228 Записывает в this->ConstructorOutputClass значение Metasound::Frontend::GenerateClass(*this->ConstructorOutputClassMetadata, EMetasoundFrontendClassType::Output)
```

<a id="sym-682866"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterDataTypeWithFrontendInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDataTypeRegistrationMacro.cpp, строка 231 · function

```
bool Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterDataTypeWithFrontendInternal(const FName & InDataTypeName,const FModuleInfo & InModuleInfo)
```

AST · строки 231–236

```
233 Вызывает UnregisterSendAndReceiveNodes(InDataTypeName, InModuleInfo)
234 Вызывает UnregisterAutoConverterNodes(InDataTypeName, InModuleInfo)
235 Возвращает Frontend::IDataTypeRegistry::Get().UnregisterDataType(InDataTypeName)
```

<a id="sym-682867"></a>

## FMetaSoundDynamicInterfaceNodeConfiguration::OverrideDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDynamicInterfaceNodeConfiguration.cpp, строка 9 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundDynamicInterfaceNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 9–37

```
11 Объявляет — using namespace Metasound;
12 Объявляет — using namespace Metasound::Frontend;
14 Объявляет — const FNodeClassRegistryKey NodeClassKey(InNodeClass.Metadata);
17 Объявляет — FClassInterface ClassInterface;
18 Объявляет — bool bFound = INodeClassRegistry::GetChecked().FindClassInterface(NodeClassKey, ClassInterface);
20 Если (!bFound)
22   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Failed to find interface for node class %s while attempting to configure interface."), *NodeClassKey.ToString())
23   Возвращает {}
26 Если (ClassInterface.ContainsSubInterfaces() || ClassInterface.ContainsVariants())
28   Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface(SubInterfaceCounts, VariantSelections);
29   Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(VertexInterface))
35 Вызывает UE_LOG(LogMetaSound, Warning, TEXT("FMetaSoundDynamicInterfaceNodeConfiguration attached to node class %s which has no sub-interfaces or variants. Configuration will have no effect."), *NodeClassKey.ToString())
36 Возвращает {}
```

<a id="sym-682868"></a>

## FMetaSoundDynamicInterfaceNodeConfiguration::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundDynamicInterfaceNodeConfiguration.cpp, строка 39 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundDynamicInterfaceNodeConfiguration::GetOperatorData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–44

```
43 Возвращает nullptr
```

<a id="sym-682869"></a>

## Metasound::Frontend::GenerateClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 40 · function

```
FMetasoundFrontendClass Metasound::Frontend::GenerateClass(const FNodeClassMetadata & InNodeMetadata,EMetasoundFrontendClassType ClassType)
```

AST · строки 40–51

```
42 Объявляет — FMetasoundFrontendClass ClassDescription;
44 Записывает в ClassDescription.Metadata значение FMetasoundFrontendClassMetadata::GenerateClassMetadata(InNodeMetadata, ClassType)
45 Вызывает ClassDescription.SetDefaultInterface(FMetasoundFrontendClassInterface::GenerateClassInterface(InNodeMetadata.DefaultInterface.CreateVertexInterface()))
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
47   Записывает в ClassDescription.Style значение FMetasoundFrontendClassStyle::GenerateClassStyle(InNodeMetadata.DisplayStyle)
50 Возвращает ClassDescription
```

<a id="sym-682870"></a>

## Metasound::Frontend::GenerateClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 53 · function

```
FMetasoundFrontendClass Metasound::Frontend::GenerateClass(const FNodeRegistryKey & InKey)
```

AST · строки 53–66

```
55 Объявляет — FMetasoundFrontendClass OutClass;
57 Объявляет — FMetasoundFrontendRegistryContainer* Registry = FMetasoundFrontendRegistryContainer::Get();
59 Если (ensure(nullptr != Registry))
61   Объявляет — bool bSuccess = Registry->FindFrontendClassFromRegistered(InKey, OutClass);
62   Вызывает ensureAlwaysMsgf(bSuccess, TEXT("Cannot generate description of unregistered node [RegistryKey:%s]"), *InKey.ToString())
65 Возвращает OutClass
```

<a id="sym-682871"></a>

## Metasound::Frontend::ImportJSONToMetasound

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 68 · function

```
bool Metasound::Frontend::ImportJSONToMetasound(const FString & InJSON,FMetasoundFrontendDocument & OutMetasoundDocument)
```

AST · строки 68–80

```
70 Объявляет — TArray<uint8> ReadBuffer;
71 Вызывает ReadBuffer.SetNumUninitialized(InJSON.Len() * sizeof(ANSICHAR))
72 Вызывает FMemory::Memcpy(ReadBuffer.GetData(), StringCast<ANSICHAR>(*InJSON).Get(), InJSON.Len() * sizeof(ANSICHAR))
73 Объявляет — FMemoryReader MemReader(ReadBuffer);
75 Объявляет — TJsonStructDeserializerBackend<DefaultCharType> Backend(MemReader);
76 Объявляет — bool DeserializeResult = FStructDeserializer::Deserialize(OutMetasoundDocument, Backend);
78 Вызывает MemReader.Close()
79 Возвращает DeserializeResult && !MemReader.IsError()
```

<a id="sym-682872"></a>

## Metasound::Frontend::ImportJSONAssetToMetasound

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 82 · function

```
bool Metasound::Frontend::ImportJSONAssetToMetasound(const FString & InPath,FMetasoundFrontendDocument & OutMetasoundDocument)
```

AST · строки 82–94

```
84 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*InPath)))
86   Объявляет — TJsonStructDeserializerBackend<DefaultCharType> Backend(*FileReader);
87   Объявляет — bool DeserializeResult = FStructDeserializer::Deserialize(OutMetasoundDocument, Backend);
89   Вызывает FileReader->Close()
90   Возвращает DeserializeResult && !FileReader->IsError()
93 Возвращает false
```

<a id="sym-682873"></a>

## Metasound::Frontend::CreateVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 100 · function

```
FDataVertexMetadata Metasound::Frontend::CreateVertexMetadata(const FMetasoundFrontendClassVertex & InClassVertex)
```

AST · строки 100–107

```
102 Ветка препроцессора — #if WITH_EDITORONLY_DATA
103   Возвращает FDataVertexMetadata{ InClassVertex.Metadata.GetDescription(), InClassVertex.Metadata.GetDisplayName(), InClassVertex.Metadata.bIsAdvancedDisplay }
104   Ветка препроцессора — #else
105     Возвращает {}
```

<a id="sym-682874"></a>

## Metasound::Frontend::CreateDefaultVertexInterfaceFromClassInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 109 · function

```
FVertexInterface Metasound::Frontend::CreateDefaultVertexInterfaceFromClassInternal(const FMetasoundFrontendClass & InNodeClass,const bool bCreateProxies,const FProxyDataCache * InProxyDataCache=nullptr)
```

AST · строки 109–177

```
111 Объявляет — FVertexInterface Interface;
113 Объявляет — FInputVertexInterface& Inputs = Interface.GetInputInterface();
114 Перебор — for (const FMetasoundFrontendClassInput& ClassInput : InNodeClass.GetDefaultInterface().Inputs)
116   Объявляет — const FMetasoundFrontendLiteral* DefaultLiteral = ClassInput.FindConstDefault(DefaultPageID);
117   Если (DefaultLiteral)
119     Объявляет — EMetasoundFrontendLiteralType LiteralType = DefaultLiteral->GetType();
120     Если (!bCreateProxies && ((EMetasoundFrontendLiteralType::UObject == LiteralType) || (EMetasoundFrontendLiteralType::UObjectArray == LiteralType)))
123       Вызывает UE_LOGF(LogMetaSound, Warning, "Ignoring default literal set on vertex %ls of node %ls. Please update construct of node to use FNodeData", *ClassInput.Name.ToString(), *InNodeClass.Metadata.GetClassName().ToString())
124       Записывает в DefaultLiteral значение nullptr
128   Если (DefaultLiteral)
130     Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
131     Объявляет — FLiteral Literal = DefaultLiteral->ToLiteral(ClassInput.TypeName, &DataTypeRegistry, InProxyDataCache);
133     Вызывает Inputs.Add( FInputDataVertex { ClassInput.Name, ClassInput.TypeName, CreateVertexMetadata(ClassInput), FrontendVertexAccessTypeToCoreVertexAccessType(ClassInput.AccessType), Literal })
143   Иначе
146     Вызывает Inputs.Add( FInputDataVertex { ClassInput.Name, ClassInput.TypeName, CreateVertexMetadata(ClassInput), FrontendVertexAccessTypeToCoreVertexAccessType(ClassInput.AccessType) })
157 Объявляет — FOutputVertexInterface& Outputs = Interface.GetOutputInterface();
158 Перебор — for (const FMetasoundFrontendClassOutput& ClassOutput : InNodeClass.GetDefaultInterface().Outputs)
160   Вызывает Outputs.Add( FOutputDataVertex { ClassOutput.Name, ClassOutput.TypeName, CreateVertexMetadata(ClassOutput), FrontendVertexAccessTypeToCoreVertexAccessType(ClassOutput.AccessType) })
170 Объявляет — FEnvironmentVertexInterface& Environments = Interface.GetEnvironmentInterface();
171 Перебор — for (const FMetasoundFrontendClassEnvironmentVariable& ClassEnvironment : InNodeClass.GetDefaultInterface().Environment)
173   Вызывает Environments.Add(FEnvironmentVertex{ ClassEnvironment.Name, FText::GetEmpty() })
176 Возвращает Interface
```

<a id="sym-682875"></a>

## Metasound::Frontend::CreateDefaultVertexInterfaceFromClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 179 · function

```
FVertexInterface Metasound::Frontend::CreateDefaultVertexInterfaceFromClass(const FMetasoundFrontendClass & InNodeClass,const Metasound::Frontend::FProxyDataCache * InProxyDataCache)
```

AST с фрагментами · строки 179–183

```
181 Вызывает checkf(InProxyDataCache || IsInGameThread(), TEXT("Vertex interface creation without proxy data cache must occur on game thread to safely create UObject proxies. Populate the proxy data cache on the game thread before calling this or use CreateVertexInterfaceFromClassNoProxy."))
182 Возвращает CreateDefaultVertexInterfaceFromClassInternal(InNodeClass, /*bCreateProxies=*/true, InProxyDataCache)
```

<a id="sym-682876"></a>

## Metasound::Frontend::CreateDefaultVertexInterfaceFromClassNoProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 185 · function

```
FVertexInterface Metasound::Frontend::CreateDefaultVertexInterfaceFromClassNoProxy(const FMetasoundFrontendClass & InNodeClass)
```

Возвращает результат CreateDefaultVertexInterfaceFromClassInternal с аргументами InNodeClass, /*bCreateProxies=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает CreateDefaultVertexInterfaceFromClassInternal(InNodeClass, /*bCreateProxies=*/false)
```

<a id="sym-682877"></a>

## FMetasoundFrontendModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 194 · function

```
void FMetasoundFrontendModule::StartupModule()
```

AST с фрагментами · строки 194–222

```
196 Объявляет — using namespace Metasound;
197 Объявляет — using namespace Metasound::Frontend;
199 Вызывает RegisterNodeTemplate(MakeUnique<FAudioAnalyzerNodeTemplate>())
200 Вызывает RegisterNodeTemplate(MakeUnique<FInputNodeTemplate>())
201 Вызывает RegisterNodeTemplate(MakeUnique<FRerouteNodeTemplate>())
202 Операция — METASOUND_REGISTER_ITEMS_IN_MODULE
204 Ветка препроцессора — #if WITH_EDITORONLY_DATA
205   Вызывает FVersioningManager::Initialize()
208 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>("AudioChannelAgnosticCore")
209 Записывает в OnPluginUnmountedHandle значение IPluginManager::Get().OnPluginUnmounted().AddLambda([](IPlugin& Plugin) { FNodeClassRegistry::Get().NotifyPluginUnmounted(Plugin); })
215 Если (IsExperimentalPluginEnabled())
217   Вызывает RegisterDataType<FChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
218   Вызывает RegisterDataType<FCompositeChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
219   Вызывает RegisterDataType<FDiscreteChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
220   Вызывает RegisterDataType<FSoundfieldChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
```

<a id="sym-682878"></a>

## FMetasoundFrontendModule::StartupModule::__anon48eaf2720102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 210 · function

```
FMetasoundFrontendModule::StartupModule::__anon48eaf2720102(IPlugin& Plugin)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — []
211 Вызывает FNodeClassRegistry::Get().NotifyPluginUnmounted(Plugin)
```

<a id="sym-682879"></a>

## FMetasoundFrontendModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 224 · function

```
void FMetasoundFrontendModule::ShutdownModule()
```

AST · строки 224–248

```
226 Объявляет — using namespace Metasound;
227 Объявляет — using namespace Metasound::Frontend;
229 Вызывает IPluginManager::Get().OnPluginUnmounted().Remove(OnPluginUnmountedHandle)
231 Ветка препроцессора — #if WITH_EDITORONLY_DATA
232   Вызывает FVersioningManager::Shutdown()
235 Объявляет — METASOUND_UNREGISTER_ITEMS_IN_MODULE UnregisterNodeTemplate(FAudioAnalyzerNodeTemplate::ClassName, FAudioAnalyzerNodeTemplate::VersionNumber);
237 Вызывает UnregisterNodeTemplate(FInputNodeTemplate::ClassName, FInputNodeTemplate::VersionNumber)
238 Вызывает UnregisterNodeTemplate(FRerouteNodeTemplate::ClassName, FRerouteNodeTemplate::VersionNumber)
241 Если (IsExperimentalPluginEnabled())
243   Вызывает UnregisterDataType<FChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
244   Вызывает UnregisterDataType<FCompositeChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
245   Вызывает UnregisterDataType<FDiscreteChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
246   Вызывает UnregisterDataType<FSoundfieldChannelAgnosticType>(METASOUND_GET_MODULE_LIST_INFO)
```

<a id="sym-682880"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontend.cpp, строка 255 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(FMetasoundFrontendModule,MetasoundFrontend)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-682881"></a>

## Metasound::Frontend::ControllerPrivate::IsRerouteClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 20 · function

```
bool Metasound::Frontend::ControllerPrivate::IsRerouteClass(const FMetasoundFrontendClassName & ClassName)
```

AST · строки 20–23

```
22 Возвращает ClassName == FRerouteNodeTemplate::ClassName || ClassName == FInputNodeTemplate::ClassName
```

<a id="sym-682882"></a>

## Metasound::Frontend::IOutputController::GetInvalidHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 26 · function

```
FOutputHandle Metasound::Frontend::IOutputController::GetInvalidHandle()
```

AST · строки 26–30

```
28 Объявляет — static FOutputHandle Invalid = MakeShared<FInvalidOutputController>();
29 Возвращает Invalid
```

<a id="sym-682883"></a>

## Metasound::Frontend::IInputController::GetInvalidHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 32 · function

```
FInputHandle Metasound::Frontend::IInputController::GetInvalidHandle()
```

AST · строки 32–36

```
34 Объявляет — static FInputHandle Invalid = MakeShared<FInvalidInputController>();
35 Возвращает Invalid
```

<a id="sym-682884"></a>

## Metasound::Frontend::IVariableController::GetInvalidHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 38 · function

```
FVariableHandle Metasound::Frontend::IVariableController::GetInvalidHandle()
```

AST · строки 38–42

```
40 Объявляет — static FVariableHandle Invalid = MakeShared<FInvalidVariableController>();
41 Возвращает Invalid
```

<a id="sym-682885"></a>

## Metasound::Frontend::INodeController::GetInvalidHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 44 · function

```
FNodeHandle Metasound::Frontend::INodeController::GetInvalidHandle()
```

AST · строки 44–48

```
46 Объявляет — static FNodeHandle Invalid = MakeShared<FInvalidNodeController>();
47 Возвращает Invalid
```

<a id="sym-682886"></a>

## Metasound::Frontend::IGraphController::GetGraphPresetOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 50 · function

```
const FMetasoundFrontendGraphClassPresetOptions & Metasound::Frontend::IGraphController::GetGraphPresetOptions() const
```

Границы Ctags с фрагментами · строки 50–55

```
52 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Invalid::GetInvalidGraphClassPresetOptions();
54 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-682887"></a>

## Metasound::Frontend::IGraphController::SetGraphPresetOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 57 · function

```
void Metasound::Frontend::IGraphController::SetGraphPresetOptions(const FMetasoundFrontendGraphClassPresetOptions & InPresetOptions)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-682888"></a>

## Metasound::Frontend::IGraphController::GetInputsInheritingDefault

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 61 · function

```
const TSet<FName> & Metasound::Frontend::IGraphController::GetInputsInheritingDefault() const
```

Возвращает результат Invalid::GetInvalidNameSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает Invalid::GetInvalidNameSet()
```

<a id="sym-682889"></a>

## Metasound::Frontend::IGraphController::SetInputInheritsDefault

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 66 · function

```
bool Metasound::Frontend::IGraphController::SetInputInheritsDefault(FName InName,bool bDefaultIsInherited)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-682890"></a>

## Metasound::Frontend::IGraphController::SetInputsInheritingDefault

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 71 · function

```
void Metasound::Frontend::IGraphController::SetInputsInheritingDefault(TSet<FName> && InNames)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-682891"></a>

## Metasound::Frontend::IGraphController::GetInvalidHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 75 · function

```
FGraphHandle Metasound::Frontend::IGraphController::GetInvalidHandle()
```

AST · строки 75–79

```
77 Объявляет — static FGraphHandle Invalid = MakeShared<FInvalidGraphController>();
78 Возвращает Invalid
```

<a id="sym-682892"></a>

## Metasound::Frontend::IDocumentController::GetInvalidHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 81 · function

```
FDocumentHandle Metasound::Frontend::IDocumentController::GetInvalidHandle()
```

AST · строки 81–85

```
83 Объявляет — static FDocumentHandle Invalid = MakeShared<FInvalidDocumentController>();
84 Возвращает Invalid
```

<a id="sym-682893"></a>

## Metasound::Frontend::IDocumentController::CreateDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 87 · function

```
FDocumentHandle Metasound::Frontend::IDocumentController::CreateDocumentHandle(FDocumentAccessPtr InDocument,bool bReloadBuilder)
```

Возвращает результат FDocumentController::CreateDocumentHandle с аргументами InDocument, bReloadBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–91

```
90 Возвращает FDocumentController::CreateDocumentHandle(InDocument, bReloadBuilder)
```

<a id="sym-682894"></a>

## Metasound::Frontend::IDocumentController::CreateDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 93 · function

```
FDocumentHandle Metasound::Frontend::IDocumentController::CreateDocumentHandle(FMetasoundFrontendDocument & InDocument)
```

AST · строки 93–96

```
95 Возвращает CreateDocumentHandle(MakeAccessPtr<FDocumentAccessPtr>(InDocument.AccessPoint, InDocument))
```

<a id="sym-682895"></a>

## Metasound::Frontend::IDocumentController::CreateDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 98 · function

```
FConstDocumentHandle Metasound::Frontend::IDocumentController::CreateDocumentHandle(FConstDocumentAccessPtr InDocument)
```

Возвращает результат FDocumentController::CreateDocumentHandle с аргументами InDocument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–102

```
101 Возвращает FDocumentController::CreateDocumentHandle(InDocument)
```

<a id="sym-682896"></a>

## Metasound::Frontend::IDocumentController::CreateDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 104 · function

```
FConstDocumentHandle Metasound::Frontend::IDocumentController::CreateDocumentHandle(const FMetasoundFrontendDocument & InDocument)
```

AST · строки 104–107

```
106 Возвращает CreateDocumentHandle(MakeAccessPtr<FConstDocumentAccessPtr>(InDocument.AccessPoint, InDocument))
```

<a id="sym-682897"></a>

## Metasound::Frontend::IDocumentAccessor::GetSharedAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 109 · function

```
FDocumentAccess Metasound::Frontend::IDocumentAccessor::GetSharedAccess(IDocumentAccessor & InDocumentAccessor)
```

Возвращает результат InDocumentAccessor.ShareAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает InDocumentAccessor.ShareAccess()
```

<a id="sym-682898"></a>

## Metasound::Frontend::IDocumentAccessor::GetSharedAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 114 · function

```
FConstDocumentAccess Metasound::Frontend::IDocumentAccessor::GetSharedAccess(const IDocumentAccessor & InDocumentAccessor)
```

Возвращает результат InDocumentAccessor.ShareAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает InDocumentAccessor.ShareAccess()
```

<a id="sym-682899"></a>

## Metasound::Frontend::FindReroutedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 119 · function

```
FConstOutputHandle Metasound::Frontend::FindReroutedOutput(FConstOutputHandle InOutputHandle)
```

AST · строки 119–144

```
121 Если (InOutputHandle->IsValid())
123   Объявляет — FConstNodeHandle NodeHandle = InOutputHandle->GetOwningNode();
124   Если (NodeHandle->IsValid())
126     Объявляет — const FMetasoundFrontendClassName& ClassName = NodeHandle->GetClassMetadata().GetClassName();
127     Если (ControllerPrivate::IsRerouteClass(ClassName))
129       Объявляет — TArray<FConstInputHandle> Inputs = NodeHandle->GetConstInputs();
130       Если (!Inputs.IsEmpty())
132         Объявляет — FConstInputHandle RerouteInputHandle = Inputs.Last();
133         Если (RerouteInputHandle->IsValid())
135           Объявляет — FConstOutputHandle ConnectedOutputHandle = RerouteInputHandle->GetConnectedOutput();
136           Возвращает FindReroutedOutput(ConnectedOutputHandle)
143 Возвращает InOutputHandle
```

<a id="sym-682900"></a>

## Metasound::Frontend::FindReroutedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 146 · function

```
void Metasound::Frontend::FindReroutedInputs(FConstInputHandle InHandleToCheck,TArray<FConstInputHandle> & InOutInputHandles)
```

AST · строки 146–174

```
148 Объявляет — using namespace ControllerPrivate;
150 Если (InHandleToCheck->IsValid())
152   Объявляет — FConstNodeHandle NodeHandle = InHandleToCheck->GetOwningNode();
153   Если (NodeHandle->IsValid())
155     Если (ControllerPrivate::IsRerouteClass(NodeHandle->GetClassMetadata().GetClassName()))
157       Объявляет — TArray<FConstOutputHandle> Outputs = NodeHandle->GetConstOutputs();
158       Перебор — for (FConstOutputHandle& OutputHandle : Outputs)
160         Объявляет — TArray<FConstInputHandle> LinkedInputs = OutputHandle->GetConstConnectedInputs();
161         Перебор — for (FConstInputHandle LinkedInput : LinkedInputs)
163           Вызывает FindReroutedInputs(LinkedInput, InOutInputHandles)
167       Завершает вызов без значения
170     Вызывает InOutInputHandles.Add(InHandleToCheck)
```

<a id="sym-682901"></a>

## Metasound::Frontend::IterateReroutedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendController.cpp, строка 176 · function

```
void Metasound::Frontend::IterateReroutedInputs(FConstInputHandle InHandleToCheck,TFunctionRef<void (FConstInputHandle)> Func)
```

AST · строки 176–202

```
178 Если (InHandleToCheck->IsValid())
180   Объявляет — FConstNodeHandle NodeHandle = InHandleToCheck->GetOwningNode();
181   Если (NodeHandle->IsValid())
183     Если (ControllerPrivate::IsRerouteClass(NodeHandle->GetClassMetadata().GetClassName()))
185       Объявляет — TArray<FConstOutputHandle> Outputs = NodeHandle->GetConstOutputs();
186       Перебор — for (FConstOutputHandle& OutputHandle : Outputs)
188         Объявляет — TArray<FConstInputHandle> LinkedInputs = OutputHandle->GetConstConnectedInputs();
189         Перебор — for (FConstInputHandle LinkedInput : LinkedInputs)
191           Вызывает IterateReroutedInputs(LinkedInput, Func)
195       Завершает вызов без значения
198     Вызывает Func(InHandleToCheck)
```

<a id="sym-682902"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::GetMostDescriptiveLiteralForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 52 · function

```
ELiteralType Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::GetMostDescriptiveLiteralForDataType(const FDataTypeRegistryInfo & InDataTypeInfo)
```

AST · строки 52–113

```
54 Если (InDataTypeInfo.bIsProxyArrayParsable)
56   Возвращает ELiteralType::UObjectProxyArray
58 Иначе
58   Если (InDataTypeInfo.bIsProxyParsable)
60     Возвращает ELiteralType::UObjectProxy
62   Иначе
62     Если (InDataTypeInfo.bIsEnum && InDataTypeInfo.bIsIntParsable)
64       Возвращает ELiteralType::Integer
66     Иначе
66       Если (InDataTypeInfo.bIsStringArrayParsable)
68         Возвращает ELiteralType::StringArray
70       Иначе
70         Если (InDataTypeInfo.bIsFloatArrayParsable)
72           Возвращает ELiteralType::FloatArray
74         Иначе
74           Если (InDataTypeInfo.bIsIntArrayParsable)
76             Возвращает ELiteralType::IntegerArray
78           Иначе
78             Если (InDataTypeInfo.bIsBoolArrayParsable)
80               Возвращает ELiteralType::BooleanArray
82             Иначе
82               Если (InDataTypeInfo.bIsStringParsable)
84                 Возвращает ELiteralType::String
86               Иначе
86                 Если (InDataTypeInfo.bIsFloatParsable)
88                   Возвращает ELiteralType::Float
90                 Иначе
90                   Если (InDataTypeInfo.bIsIntParsable)
92                     Возвращает ELiteralType::Integer
94                   Иначе
94                     Если (InDataTypeInfo.bIsBoolParsable)
96                       Возвращает ELiteralType::Boolean
98                     Иначе
98                       Если (InDataTypeInfo.bIsDefaultArrayParsable)
100                         Возвращает ELiteralType::NoneArray
102                       Иначе
102                         Если (InDataTypeInfo.bIsDefaultParsable)
104                           Возвращает ELiteralType::None
106                         Иначе
110                           Вызывает checkNoEntry()
111                           Возвращает ELiteralType::Invalid
```

<a id="sym-682903"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::FDataTypeNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 121 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::FDataTypeNodeRegistryEntry()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682904"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::~FDataTypeNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 123 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::~FDataTypeNodeRegistryEntry()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682905"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::GetImplementedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 125 · function

```
const TSet<FMetasoundFrontendVersion> * Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::GetImplementedInterfaces() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 125–128

```
127 Возвращает nullptr
```

<a id="sym-682906"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 130 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::GetDefaultVertexInterface() const
```

Возвращает результат FVertexInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FVertexInterface()
```

<a id="sym-682907"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 135 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 135–138

```
137 Возвращает EmptyClassInterface
```

<a id="sym-682908"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 140 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::CreateFrontendNodeConfiguration() const
```

AST · строки 140–144

```
143 Возвращает TInstancedStruct<FMetaSoundFrontendNodeConfiguration>()
```

<a id="sym-682909"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 146 · function

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeNodeRegistryEntry::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

AST · строки 146–150

```
149 Возвращает !InNodeConfiguration.IsValid()
```

<a id="sym-682910"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::FInputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 157 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::FInputNodeRegistryEntry()
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682911"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::FInputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 159 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::FInputNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 159–162

```
160 Инициализирует — : DataTypeEntry(InDataTypeEntry)
161 Пустое тело функции.
```

<a id="sym-682912"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::~FInputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 164 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::~FInputNodeRegistryEntry()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682913"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 166 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendInputClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–169

```
168 Возвращает DataTypeEntry->GetFrontendInputClass()
```

<a id="sym-682914"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 171 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 171–174

```
173 Возвращает DataTypeEntry->CreateInputNode(MoveTemp(InNodeData))
```

<a id="sym-682915"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 176 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 176–184

```
178 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetInputClassMetadata();
179 Если (ensure(NodeClassMetadata))
181   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
183 Возвращает FVertexInterface()
```

<a id="sym-682916"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 186 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FInputNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 186–194

```
188 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetInputClassMetadata();
189 Если (ensure(NodeClassMetadata))
191   Возвращает NodeClassMetadata->DefaultInterface
193 Возвращает EmptyClassInterface
```

<a id="sym-682917"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::FConstructorInputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 205 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::FConstructorInputNodeRegistryEntry()
```

Явное объявление · строки 205–205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682918"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::FConstructorInputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 207 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::FConstructorInputNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 207–210

```
208 Инициализирует — : DataTypeEntry(InDataTypeEntry)
209 Пустое тело функции.
```

<a id="sym-682919"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::~FConstructorInputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 212 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::~FConstructorInputNodeRegistryEntry()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682920"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 214 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendConstructorInputClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–217

```
216 Возвращает DataTypeEntry->GetFrontendConstructorInputClass()
```

<a id="sym-682921"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 219 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 219–222

```
221 Возвращает DataTypeEntry->CreateConstructorInputNode(MoveTemp(InNodeData))
```

<a id="sym-682922"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 224 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 224–232

```
226 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetConstructorInputClassMetadata();
227 Если (ensure(NodeClassMetadata))
229   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
231 Возвращает FVertexInterface()
```

<a id="sym-682923"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 234 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorInputNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 234–242

```
236 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetConstructorInputClassMetadata();
237 Если (ensure(NodeClassMetadata))
239   Возвращает NodeClassMetadata->DefaultInterface
241 Возвращает EmptyClassInterface
```

<a id="sym-682924"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::FOutputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 253 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::FOutputNodeRegistryEntry()
```

Явное объявление · строки 253–253

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682925"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::FOutputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 255 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::FOutputNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 255–258

```
256 Инициализирует — : DataTypeEntry(InDataTypeEntry)
257 Пустое тело функции.
```

<a id="sym-682926"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::~FOutputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 260 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::~FOutputNodeRegistryEntry()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682927"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 262 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendOutputClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–265

```
264 Возвращает DataTypeEntry->GetFrontendOutputClass()
```

<a id="sym-682928"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 267 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 267–270

```
269 Возвращает DataTypeEntry->CreateOutputNode(MoveTemp(InNodeData))
```

<a id="sym-682929"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 272 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 272–280

```
274 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetOutputClassMetadata();
275 Если (ensure(NodeClassMetadata))
277   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
279 Возвращает FVertexInterface()
```

<a id="sym-682930"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 282 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FOutputNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 282–290

```
284 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetOutputClassMetadata();
285 Если (ensure(NodeClassMetadata))
287   Возвращает NodeClassMetadata->DefaultInterface
289 Возвращает EmptyClassInterface
```

<a id="sym-682931"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::FConstructorOutputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 301 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::FConstructorOutputNodeRegistryEntry()
```

Явное объявление · строки 301–301

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682932"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::FConstructorOutputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 303 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::FConstructorOutputNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 303–306

```
304 Инициализирует — : DataTypeEntry(InDataTypeEntry)
305 Пустое тело функции.
```

<a id="sym-682933"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::~FConstructorOutputNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 308 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::~FConstructorOutputNodeRegistryEntry()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682934"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 310 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendConstructorOutputClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 310–313

```
312 Возвращает DataTypeEntry->GetFrontendConstructorOutputClass()
```

<a id="sym-682935"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 315 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 315–318

```
317 Возвращает DataTypeEntry->CreateConstructorOutputNode(MoveTemp(InNodeData))
```

<a id="sym-682936"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 320 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 320–328

```
322 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetConstructorOutputClassMetadata();
323 Если (ensure(NodeClassMetadata))
325   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
327 Возвращает FVertexInterface()
```

<a id="sym-682937"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 330 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FConstructorOutputNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 330–338

```
332 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetConstructorOutputClassMetadata();
333 Если (ensure(NodeClassMetadata))
335   Возвращает NodeClassMetadata->DefaultInterface
337 Возвращает EmptyClassInterface
```

<a id="sym-682938"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::FLiteralNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 350 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::FLiteralNodeRegistryEntry()
```

Явное объявление · строки 350–350

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682939"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::FLiteralNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 352 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::FLiteralNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 352–355

```
353 Инициализирует — : DataTypeEntry(InDataTypeEntry)
354 Пустое тело функции.
```

<a id="sym-682940"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::~FLiteralNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 357 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::~FLiteralNodeRegistryEntry()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682941"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 359 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendLiteralClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 359–362

```
361 Возвращает DataTypeEntry->GetFrontendLiteralClass()
```

<a id="sym-682942"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 366 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FLiteralNodeRegistryEntry::CreateNode(FNodeData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 366–372

```
371 Возвращает nullptr
```

<a id="sym-682943"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::FVariableNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 384 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::FVariableNodeRegistryEntry()
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682944"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::FVariableNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 386 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::FVariableNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 386–389

```
387 Инициализирует — : DataTypeEntry(InDataTypeEntry)
388 Пустое тело функции.
```

<a id="sym-682945"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::~FVariableNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 391 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::~FVariableNodeRegistryEntry()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682946"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 393 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendVariableClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–396

```
395 Возвращает DataTypeEntry->GetFrontendVariableClass()
```

<a id="sym-682947"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 400 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::CreateNode(FNodeData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 400–405

```
404 Возвращает nullptr
```

<a id="sym-682948"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 407 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 407–415

```
409 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableClassMetadata();
410 Если (ensure(NodeClassMetadata))
412   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
414 Возвращает FVertexInterface()
```

<a id="sym-682949"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 417 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 417–425

```
419 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableClassMetadata();
420 Если (ensure(NodeClassMetadata))
422   Возвращает NodeClassMetadata->DefaultInterface
424 Возвращает EmptyClassInterface
```

<a id="sym-682950"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::FVariableMutatorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 436 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::FVariableMutatorNodeRegistryEntry()
```

Явное объявление · строки 436–436

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682951"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::FVariableMutatorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 438 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::FVariableMutatorNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 438–441

```
439 Инициализирует — : DataTypeEntry(InDataTypeEntry)
440 Пустое тело функции.
```

<a id="sym-682952"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::~FVariableMutatorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 443 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::~FVariableMutatorNodeRegistryEntry()
```

Явное объявление · строки 443–443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682953"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 445 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendVariableMutatorClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 445–448

```
447 Возвращает DataTypeEntry->GetFrontendVariableMutatorClass()
```

<a id="sym-682954"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 450 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 450–453

```
452 Возвращает DataTypeEntry->CreateVariableMutatorNode(MoveTemp(InNodeData))
```

<a id="sym-682955"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 455 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 455–463

```
457 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableMutatorClassMetadata();
458 Если (ensure(NodeClassMetadata))
460   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
462 Возвращает FVertexInterface()
```

<a id="sym-682956"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 465 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableMutatorNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 465–473

```
467 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableMutatorClassMetadata();
468 Если (ensure(NodeClassMetadata))
470   Возвращает NodeClassMetadata->DefaultInterface
472 Возвращает EmptyClassInterface
```

<a id="sym-682957"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::FVariableAccessorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 484 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::FVariableAccessorNodeRegistryEntry()
```

Явное объявление · строки 484–484

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682958"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::FVariableAccessorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 486 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::FVariableAccessorNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 486–489

```
487 Инициализирует — : DataTypeEntry(InDataTypeEntry)
488 Пустое тело функции.
```

<a id="sym-682959"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::~FVariableAccessorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 491 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::~FVariableAccessorNodeRegistryEntry()
```

Явное объявление · строки 491–491

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682960"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 493 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendVariableAccessorClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 493–496

```
495 Возвращает DataTypeEntry->GetFrontendVariableAccessorClass()
```

<a id="sym-682961"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 498 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 498–501

```
500 Возвращает DataTypeEntry->CreateVariableAccessorNode(MoveTemp(InNodeData))
```

<a id="sym-682962"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 503 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 503–511

```
505 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableAccessorClassMetadata();
506 Если (ensure(NodeClassMetadata))
508   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
510 Возвращает FVertexInterface()
```

<a id="sym-682963"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 513 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableAccessorNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 513–521

```
515 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableAccessorClassMetadata();
516 Если (ensure(NodeClassMetadata))
518   Возвращает NodeClassMetadata->DefaultInterface
520 Возвращает EmptyClassInterface
```

<a id="sym-682964"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::FVariableDeferredAccessorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 532 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::FVariableDeferredAccessorNodeRegistryEntry()
```

Явное объявление · строки 532–532

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-682965"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::FVariableDeferredAccessorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 534 · function

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::FVariableDeferredAccessorNodeRegistryEntry(const TSharedRef<IDataTypeRegistryEntry,ESPMode::ThreadSafe> & InDataTypeEntry)
```

AST · строки 534–537

```
535 Инициализирует — : DataTypeEntry(InDataTypeEntry)
536 Пустое тело функции.
```

<a id="sym-682966"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::~FVariableDeferredAccessorNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 539 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::~FVariableDeferredAccessorNodeRegistryEntry()
```

Явное объявление · строки 539–539

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682967"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 541 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::GetFrontendClass() const
```

Возвращает результат DataTypeEntry->GetFrontendVariableDeferredAccessorClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 541–544

```
543 Возвращает DataTypeEntry->GetFrontendVariableDeferredAccessorClass()
```

<a id="sym-682968"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 546 · function

```
TUniquePtr<INode> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 546–549

```
548 Возвращает DataTypeEntry->CreateVariableDeferredAccessorNode(MoveTemp(InNodeData))
```

<a id="sym-682969"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 551 · function

```
FVertexInterface Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 551–559

```
553 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableDeferredAccessorClassMetadata();
554 Если (ensure(NodeClassMetadata))
556   Возвращает FVertexInterface(NodeClassMetadata->DefaultInterface)
558 Возвращает FVertexInterface()
```

<a id="sym-682970"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 561 · function

```
const FClassInterface & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FVariableDeferredAccessorNodeRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 561–569

```
563 Объявляет — TSharedPtr<const FNodeClassMetadata> NodeClassMetadata = DataTypeEntry->GetVariableDeferredAccessorClassMetadata();
564 Если (ensure(NodeClassMetadata))
566   Возвращает NodeClassMetadata->DefaultInterface
568 Возвращает EmptyClassInterface
```

<a id="sym-682971"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::~FDataTypeRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 579 · prototype

```
Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::~FDataTypeRegistry()
```

Явное объявление · строки 579–579

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-682972"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::RegisterDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 582 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::RegisterDataType(TUniquePtr<IDataTypeRegistryEntry> && InEntry)
```

[Разбор связанной реализации](symbols-0684.md#sym-683024)

<a id="sym-682973"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::UnregisterDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 583 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::UnregisterDataType(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0684.md#sym-683025)

<a id="sym-682974"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetRegisteredDataTypeNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 585 · prototype

```
void Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetRegisteredDataTypeNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683026)

<a id="sym-682975"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::FindDataTypeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 587 · prototype

```
const IDataTypeRegistryEntry * Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::FindDataTypeRegistryEntry(const FName & InDataTypeName) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683027)

<a id="sym-682976"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 588 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDataTypeInfo(const UObject * InObject,FDataTypeRegistryInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683028)

<a id="sym-682977"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 589 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDataTypeInfo(UClass * InClass,FDataTypeRegistryInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683029)

<a id="sym-682978"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 590 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDataTypeInfo(const FName & InDataType,FDataTypeRegistryInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683030)

<a id="sym-682979"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IterateDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 592 · prototype

```
void Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IterateDataTypeInfo(TFunctionRef<void (const FDataTypeRegistryInfo &)> InFunction) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683031)

<a id="sym-682980"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetEnumInterfaceForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 596 · prototype

```
TSharedPtr<const IEnumDataTypeInterface> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetEnumInterfaceForDataType(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683033)

Комментарий исходника

```
Return the enum interface for a data type. If the data type does not have
an enum interface, returns a nullptr.
```

<a id="sym-682981"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDesiredLiteralType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 598 · prototype

```
ELiteralType Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetDesiredLiteralType(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683034)

<a id="sym-682982"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 600 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsRegistered(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683032)

<a id="sym-682983"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsLiteralTypeSupported

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 602 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsLiteralTypeSupported(const FName & InDataType,ELiteralType InLiteralType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683035)

<a id="sym-682984"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsLiteralTypeSupported

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 603 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsLiteralTypeSupported(const FName & InDataType,EMetasoundFrontendLiteralType InLiteralType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683036)

<a id="sym-682985"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetUClassForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 605 · prototype

```
UClass * Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetUClassForDataType(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683037)

<a id="sym-682986"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsUObjectProxyFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 607 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsUObjectProxyFactory(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683039)

<a id="sym-682987"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateProxyFromUObject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 608 · prototype

```
TSharedPtr<Audio::IProxyData> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateProxyFromUObject(const FName & InDataType,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683040)

<a id="sym-682988"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsValidUObjectForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 609 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::IsValidUObjectForDataType(const FName & InDataTypeName,const UObject * InUObject) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683041)

<a id="sym-682989"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 611 · prototype

```
FLiteral Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateDefaultLiteral(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683038)

<a id="sym-682990"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateLiteralFromUObject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 612 · prototype

```
FLiteral Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateLiteralFromUObject(const FName & InDataType,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683042)

<a id="sym-682991"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateLiteralFromUObjectArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 613 · prototype

```
FLiteral Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateLiteralFromUObjectArray(const FName & InDataType,const TArray<UObject * > & InObjectArray) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683043)

<a id="sym-682992"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 615 · prototype

```
TOptional<FAnyDataReference> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateDataReference(const FName & InDataType,EDataReferenceAccessType InAccessType,const FLiteral & InLiteral,const FOperatorSettings & InOperatorSettings) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683044)

<a id="sym-682993"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 616 · prototype

```
TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::CreateDataChannel(const FName & InDataType,const FOperatorSettings & InOperatorSettings) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683045)

<a id="sym-682994"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetRawAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 618 · prototype

```
const IParameterAssignmentFunction & Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetRawAssignmentFunction(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683046)

<a id="sym-682995"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetLiteralAssignmentFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 619 · prototype

```
FLiteralAssignmentFunction Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetLiteralAssignmentFunction(const FName & InDataType) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683047)

<a id="sym-682996"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 621 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendInputClass(const FName & InDataType,FMetasoundFrontendClass & OutClass) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683048)

<a id="sym-682997"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendConstructorInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 622 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendConstructorInputClass(const FName & InDataType,FMetasoundFrontendClass & OutClass) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683049)

<a id="sym-682998"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendLiteralClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 623 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendLiteralClass(const FName & InDataType,FMetasoundFrontendClass & OutClass) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683050)

<a id="sym-682999"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 624 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendOutputClass(const FName & InDataType,FMetasoundFrontendClass & OutClass) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683051)

<a id="sym-683000"></a>

## Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendConstructorOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDataTypeRegistry.cpp, строка 625 · prototype

```
bool Metasound::Frontend::MetasoundFrontendDataTypeRegistryPrivate::FDataTypeRegistry::GetFrontendConstructorOutputClass(const FName & InDataType,FMetasoundFrontendClass & OutClass) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683052)

