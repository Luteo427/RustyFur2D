# Записи 692001–693000

[По модулям](README.md) · [Предыдущий том](symbols-0692.md) · [Следующий том](symbols-0694.md)

<a id="sym-692001"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 43 · function

```
FText Metasound::MetasoundMapRangeNodePrivate::FIntRange::GetNodeName()
```

AST · строки 43–46

```
45 Возвращает METASOUND_LOCTEXT("MapRange_Int32Name", "Map Range (Int32)")
```

<a id="sym-692002"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 48 · function

```
FVertexInterface Metasound::MetasoundMapRangeNodePrivate::FIntRange::GetVertexInterface()
```

AST · строки 48–64

```
50 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValueName)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInRangeAName), 0), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInRangeBName), 100), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOutRangeAName), 0), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOutRangeBName), 100), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputClampedName), true) ), FOutputVertexInterface( TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValueName)) ) );
63 Возвращает DefaultInterface
```

<a id="sym-692003"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::FIntRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 66 · function

```
Metasound::MetasoundMapRangeNodePrivate::FIntRange::FIntRange(const FOperatorSettings & OperatorSettings,const FInputVertexInterfaceData & InInputData)
```

AST · строки 66–75

```
67 Инициализирует — : Value(InInputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputValueName), OperatorSettings)) , InRangeA(InInputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputInRangeAName), OperatorSettings)) , InRangeB(InInputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputInRangeBName), OperatorSettings)) , OutRangeA(InInputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputOutRangeAName), OperatorSettings)) , OutRangeB(InInputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputOutRangeBName), OperatorSettings)) , bClamped(InInputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputClampedName), OperatorSettings)) , OutputValue(TDataWriteReferenceFactory<int32>::CreateAny(OperatorSettings))
74 Пустое тело функции.
```

<a id="sym-692004"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 77 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FIntRange::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 77–85

```
79 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValueName), Value)
80 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInRangeAName), InRangeA)
81 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInRangeBName), InRangeB)
82 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOutRangeAName), OutRangeA)
83 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOutRangeBName), OutRangeB)
84 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputClampedName), bClamped)
```

<a id="sym-692005"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 87 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FIntRange::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 87–90

```
89 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValueName), OutputValue)
```

<a id="sym-692006"></a>

## Metasound::MetasoundMapRangeNodePrivate::FIntRange::DoMapping

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 92 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FIntRange::DoMapping()
```

AST · строки 92–102

```
94 Если (*bClamped)
96   Записывает в *OutputValue значение (int32)FMath::GetMappedRangeValueClamped(FVector2f{ (float)*InRangeA, (float)*InRangeB }, FVector2f{ (float)*OutRangeA, (float)*OutRangeB }, (float)*Value)
98 Иначе
100   Записывает в *OutputValue значение (int32)FMath::GetMappedRangeValueUnclamped(FVector2f{ (float)*InRangeA, (float)*InRangeB }, FVector2f{ (float)*OutRangeA, (float)*OutRangeB }, (float)*Value)
```

<a id="sym-692007"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 117 · function

```
FName Metasound::MetasoundMapRangeNodePrivate::FFloatRange::GetDataTypeName()
```

Возвращает результат TEXT с аргументами "Float". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает TEXT("Float")
```

<a id="sym-692008"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 122 · function

```
FText Metasound::MetasoundMapRangeNodePrivate::FFloatRange::GetNodeName()
```

AST · строки 122–125

```
124 Возвращает METASOUND_LOCTEXT("MapRange_FloatName", "Map Range (Float)")
```

<a id="sym-692009"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 127 · function

```
FVertexInterface Metasound::MetasoundMapRangeNodePrivate::FFloatRange::GetVertexInterface()
```

AST · строки 127–143

```
129 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValueName)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInRangeAName), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInRangeBName), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOutRangeAName), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOutRangeBName), 1.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputClampedName), true) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValueName)) ) );
142 Возвращает DefaultInterface
```

<a id="sym-692010"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::FFloatRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 145 · function

```
Metasound::MetasoundMapRangeNodePrivate::FFloatRange::FFloatRange(const FOperatorSettings & OperatorSettings,const FInputVertexInterfaceData & InInputData)
```

AST · строки 145–154

```
146 Инициализирует — : Value(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputValueName), OperatorSettings)) , InRangeA(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputInRangeAName), OperatorSettings)) , InRangeB(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputInRangeBName), OperatorSettings)) , OutRangeA(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputOutRangeAName), OperatorSettings)) , OutRangeB(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputOutRangeBName), OperatorSettings)) , bClamped(InInputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputClampedName), OperatorSettings)) , OutputValue(TDataWriteReferenceFactory<float>::CreateAny(OperatorSettings))
153 Пустое тело функции.
```

<a id="sym-692011"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 156 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FFloatRange::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 156–164

```
158 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValueName),Value)
159 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInRangeAName), InRangeA)
160 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInRangeBName), InRangeB)
161 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOutRangeAName), OutRangeA)
162 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOutRangeBName), OutRangeB)
163 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputClampedName), bClamped)
```

<a id="sym-692012"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 166 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FFloatRange::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 166–169

```
168 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValueName), OutputValue)
```

<a id="sym-692013"></a>

## Metasound::MetasoundMapRangeNodePrivate::FFloatRange::DoMapping

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 172 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FFloatRange::DoMapping()
```

AST · строки 172–182

```
174 Если (*bClamped)
176   Записывает в *OutputValue значение FMath::GetMappedRangeValueClamped(FVector2f{ *InRangeA, *InRangeB }, FVector2f{ *OutRangeA, *OutRangeB }, *Value)
178 Иначе
180   Записывает в *OutputValue значение FMath::GetMappedRangeValueUnclamped(FVector2f{ *InRangeA, *InRangeB }, FVector2f{ *OutRangeA, *OutRangeB }, *Value)
```

<a id="sym-692014"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 197 · function

```
FName Metasound::MetasoundMapRangeNodePrivate::FAudioRange::GetDataTypeName()
```

Возвращает результат TEXT с аргументами "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает TEXT("Audio")
```

<a id="sym-692015"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 202 · function

```
FText Metasound::MetasoundMapRangeNodePrivate::FAudioRange::GetNodeName()
```

AST · строки 202–205

```
204 Возвращает METASOUND_LOCTEXT("MapRange_AudioName", "Map Range (Audio)")
```

<a id="sym-692016"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 207 · function

```
FVertexInterface Metasound::MetasoundMapRangeNodePrivate::FAudioRange::GetVertexInterface()
```

AST · строки 207–224

```
209 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValueName)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInRangeAName), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInRangeBName), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOutRangeAName), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOutRangeBName), 1.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputClampedName), true) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValueName)) ) );
223 Возвращает DefaultInterface
```

<a id="sym-692017"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::FAudioRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 226 · function

```
Metasound::MetasoundMapRangeNodePrivate::FAudioRange::FAudioRange(const FOperatorSettings & OperatorSettings,const FInputVertexInterfaceData & InInputData)
```

AST · строки 226–235

```
227 Инициализирует — : Value(InInputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputValueName), OperatorSettings)) , InRangeA(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputInRangeAName), OperatorSettings)) , InRangeB(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputInRangeBName), OperatorSettings)) , OutRangeA(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputOutRangeAName), OperatorSettings)) , OutRangeB(InInputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputOutRangeBName), OperatorSettings)) , bClamped(InInputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputClampedName), OperatorSettings)) , OutputValue(TDataWriteReferenceFactory<FAudioBuffer>::CreateAny(OperatorSettings))
234 Пустое тело функции.
```

<a id="sym-692018"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 238 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FAudioRange::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 238–246

```
240 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValueName), Value)
241 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInRangeAName), InRangeA)
242 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInRangeBName), InRangeB)
243 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOutRangeAName), OutRangeA)
244 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOutRangeBName), OutRangeB)
245 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputClampedName), bClamped)
```

<a id="sym-692019"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 248 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FAudioRange::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 248–251

```
250 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValueName), OutputValue)
```

<a id="sym-692020"></a>

## Metasound::MetasoundMapRangeNodePrivate::FAudioRange::DoMapping

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 254 · function

```
void Metasound::MetasoundMapRangeNodePrivate::FAudioRange::DoMapping()
```

AST · строки 254–270

```
256 Объявляет — FAudioBuffer& OutBuffer = *OutputValue;
257 Объявляет — float* OutBufferPtr = OutBuffer.GetData();
258 Объявляет — const FAudioBuffer& InBuffer = *Value;
259 Объявляет — const float* InBufferPtr = InBuffer.GetData();
260 Объявляет — int32 NumSamples = InBuffer.Num();
262 Объявляет — FVector2f InputRange = { *InRangeA, *InRangeB };
263 Объявляет — FVector2f OutputRange = { *OutRangeA, *OutRangeB };
266 Цикл — for (int32 i = 0; i < NumSamples; ++i)
268   Записывает в OutBufferPtr[i] значение FMath::GetMappedRangeValueClamped(InputRange, OutputRange, InBufferPtr[i])
```

<a id="sym-692021"></a>

## Metasound::TMapRangeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 287 · function

```
const FNodeClassMetadata & Metasound::TMapRangeOperator::GetNodeInfo()
```

Границы Ctags · строки 287–314

```
289 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FName OperatorName = TEXT("MapRange"); const FText NodeDescription = METASOUND_LOCTEXT("MapRangeDescription", "Maps an input value in the given input range to the given output range."); FVertexInterface NodeInterface = FMappingClass::GetVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { "MapRange", OperatorName, FMappingClass::GetDataTypeName() }, 1, // Major Version 0, // Minor Version FMappingClass::GetNodeName(), NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Math }, { }, FNodeDisplayStyle() }; return Metadata; };
312 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
313 Возвращает Metadata
```

<a id="sym-692022"></a>

## Metasound::TMapRangeOperator::GetNodeInfo::__anon1edccbed0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 290 · function

```
FNodeClassMetadata Metasound::TMapRangeOperator::GetNodeInfo::__anon1edccbed0102()
```

Лямбда AST · строки 290–310

```
289 Захват лямбды — []
291 Объявляет — FName OperatorName = TEXT("MapRange");
292 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("MapRangeDescription", "Maps an input value in the given input range to the given output range.");
293 Объявляет — FVertexInterface NodeInterface = FMappingClass::GetVertexInterface();
295 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "MapRange", OperatorName, FMappingClass::GetDataTypeName() }, 1, // Major Version 0, // Minor Version FMappingClass::GetNodeName(), NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Math }, { }, FNodeDisplayStyle() };
309 Возвращает Metadata
```

<a id="sym-692023"></a>

## Metasound::TMapRangeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 316 · function

```
TUniquePtr<IOperator> Metasound::TMapRangeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 316–321

```
318 Объявляет — FMappingClass MappingObject(InParams.OperatorSettings, InParams.InputData);
320 Возвращает MakeUnique<TMapRangeOperator<FMappingClass>>(MappingObject)
```

<a id="sym-692024"></a>

## Metasound::TMapRangeOperator::TMapRangeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 324 · function

```
Metasound::TMapRangeOperator::TMapRangeOperator(const FMappingClass & InMappingObject)
```

AST · строки 324–328

```
325 Инициализирует — : MappingObject(InMappingObject)
327 Вызывает MappingObject.DoMapping()
```

<a id="sym-692025"></a>

## Metasound::TMapRangeOperator::~TMapRangeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 330 · prototype

```
Metasound::TMapRangeOperator::~TMapRangeOperator()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692026"></a>

## Metasound::TMapRangeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 333 · function

```
void Metasound::TMapRangeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление MappingObject.BindInputs с аргументами InOutVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает MappingObject.BindInputs(InOutVertexData)
```

<a id="sym-692027"></a>

## Metasound::TMapRangeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 338 · function

```
void Metasound::TMapRangeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление MappingObject.BindOutputs с аргументами InOutVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает MappingObject.BindOutputs(InOutVertexData)
```

<a id="sym-692028"></a>

## Metasound::TMapRangeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 343 · function

```
void Metasound::TMapRangeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление MappingObject.DoMapping без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает MappingObject.DoMapping()
```

<a id="sym-692029"></a>

## Metasound::TMapRangeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMapRangeNode.cpp, строка 348 · function

```
void Metasound::TMapRangeOperator::Execute()
```

Передаёт управление MappingObject.DoMapping без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает MappingObject.DoMapping()
```

<a id="sym-692030"></a>

## Metasound::MathOpNames::GetAddDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 78 · function

```
const FText Metasound::MathOpNames::GetAddDisplayName()
```

AST · строки 78–82

```
80 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("AddNodeDisplayNamePattern1", "Add ({0})", GetMetasoundDataTypeDisplayText<DataType>());
81 Возвращает DisplayName
```

<a id="sym-692031"></a>

## Metasound::MathOpNames::GetAddDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 85 · function

```
const FText Metasound::MathOpNames::GetAddDisplayName()
```

AST · строки 85–92

```
87 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("AddNodeDisplayNamePattern2", "Add ({0} to {1})", GetMetasoundDataTypeDisplayText<OperandDataType>(), GetMetasoundDataTypeDisplayText<DataType>());
91 Возвращает DisplayName
```

<a id="sym-692032"></a>

## Metasound::MathOpNames::GetSubtractDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 95 · function

```
const FText Metasound::MathOpNames::GetSubtractDisplayName()
```

AST · строки 95–99

```
97 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("SubtractNodeDisplayNamePattern", "Subtract ({0})", GetMetasoundDataTypeDisplayText<DataType>());
98 Возвращает DisplayName
```

<a id="sym-692033"></a>

## Metasound::MathOpNames::GetSubtractDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 102 · function

```
const FText Metasound::MathOpNames::GetSubtractDisplayName()
```

AST · строки 102–109

```
104 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("SubtractNodeOperandTypedDisplayNamePattern", "Subtract ({0} from {1})", GetMetasoundDataTypeDisplayText<OperandDataType>(), GetMetasoundDataTypeDisplayText<DataType>());
108 Возвращает DisplayName
```

<a id="sym-692034"></a>

## Metasound::MathOpNames::GetMultiplyDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 112 · function

```
const FText Metasound::MathOpNames::GetMultiplyDisplayName()
```

AST · строки 112–116

```
114 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("MultiplyNodeDisplayNamePattern", "Multiply ({0})", GetMetasoundDataTypeDisplayText<DataType>());
115 Возвращает DisplayName
```

<a id="sym-692035"></a>

## Metasound::MathOpNames::GetMultiplyDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 119 · function

```
const FText Metasound::MathOpNames::GetMultiplyDisplayName()
```

AST · строки 119–126

```
121 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("MultiplyNodeOperandTypedDisplayNamePattern", "Multiply ({0} by {1})", GetMetasoundDataTypeDisplayText<DataType>(), GetMetasoundDataTypeDisplayText<OperandDataType>());
125 Возвращает DisplayName
```

<a id="sym-692036"></a>

## Metasound::MathOpNames::GetDivideDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 129 · function

```
const FText Metasound::MathOpNames::GetDivideDisplayName()
```

AST · строки 129–133

```
131 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("DivideNodeDisplayNamePattern", "Divide ({0})", GetMetasoundDataTypeDisplayText<DataType>());
132 Возвращает DisplayName
```

<a id="sym-692037"></a>

## Metasound::MathOpNames::GetDivideDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 136 · function

```
const FText Metasound::MathOpNames::GetDivideDisplayName()
```

AST · строки 136–143

```
138 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("DivideNodeOperandTypedDisplayNamePattern", "Divide ({0} by {1})", GetMetasoundDataTypeDisplayText<DataType>(), GetMetasoundDataTypeDisplayText<OperandDataType>());
142 Возвращает DisplayName
```

<a id="sym-692038"></a>

## Metasound::MathOpNames::GetModuloDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 146 · function

```
const FText Metasound::MathOpNames::GetModuloDisplayName()
```

AST · строки 146–150

```
148 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("ModuloNodeDisplayNamePattern", "Modulo ({0})", GetMetasoundDataTypeDisplayText<DataType>());
149 Возвращает DisplayName
```

<a id="sym-692039"></a>

## Metasound::MathOpNames::GetModuloDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 153 · function

```
const FText Metasound::MathOpNames::GetModuloDisplayName()
```

AST · строки 153–160

```
155 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("ModuloNodeOperandTypedDisplayNamePattern", "Modulo ({0} by {1})", GetMetasoundDataTypeDisplayText<DataType>(), GetMetasoundDataTypeDisplayText<OperandDataType>());
159 Возвращает DisplayName
```

<a id="sym-692040"></a>

## Metasound::MathOpNames::GetPowerDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 163 · function

```
const FText Metasound::MathOpNames::GetPowerDisplayName()
```

AST · строки 163–167

```
165 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("PowerNodeDisplayNamePattern", "Power ({0})", GetMetasoundDataTypeDisplayText<DataType>());
166 Возвращает DisplayName
```

<a id="sym-692041"></a>

## Metasound::MathOpNames::GetPowerDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 170 · function

```
const FText Metasound::MathOpNames::GetPowerDisplayName()
```

AST · строки 170–177

```
172 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("PowerNodeOperandTypedDisplayNamePattern", "Power ({0} to the power of {1})", GetMetasoundDataTypeDisplayText<DataType>(), GetMetasoundDataTypeDisplayText<OperandDataType>());
176 Возвращает DisplayName
```

<a id="sym-692042"></a>

## Metasound::MathOpNames::GetLogarithmDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 180 · function

```
const FText Metasound::MathOpNames::GetLogarithmDisplayName()
```

AST · строки 180–184

```
182 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("LogNodeDisplayNamePattern", "Log ({0})", GetMetasoundDataTypeDisplayText<DataType>());
183 Возвращает DisplayName
```

<a id="sym-692043"></a>

## Metasound::MathOpNames::GetLogarithmDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 187 · function

```
const FText Metasound::MathOpNames::GetLogarithmDisplayName()
```

AST · строки 187–194

```
189 Объявляет — static const FText DisplayName = METASOUND_LOCTEXT_FORMAT("LogarithmNodeOperandTypedDisplayNamePattern", "Log ({0}-Base logarithm of {1})", GetMetasoundDataTypeDisplayText<DataType>(), GetMetasoundDataTypeDisplayText<OperandDataType>());
193 Возвращает DisplayName
```

<a id="sym-692044"></a>

## Metasound::TMathOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 212 · function

```
const FNodeClassMetadata & Metasound::TMathOperator::GetNodeInfo()
```

Границы Ctags · строки 212–240

```
214 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeDisplayStyle DisplayStyle; DisplayStyle.ImageName = TDerivedClass::GetImageName(); DisplayStyle.bShowName = false; DisplayStyle.bShowInputNames = false; DisplayStyle.bShowOutputNames = false; FNodeClassMetadata Info; Info.ClassName = TDerivedClass::GetClassName(); Info.MajorVersion = 1; Info.MinorVersion = 1; Info.DisplayName = TDerivedClass::GetDisplayName(); Info.Description = TDerivedClass::GetDescription(); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = TMathOpClass::GetVertexInterface(); Info.DisplayStyle = DisplayStyle; Info.CategoryHierarchy = { NodeCategories::Math }; Info.Keywords = TDerivedClass::GetKeywords(); return Info; };
238 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
239 Возвращает Info
```

<a id="sym-692045"></a>

## Metasound::TMathOperator::GetNodeInfo::__anon77a9fcff0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 215 · function

```
FNodeClassMetadata Metasound::TMathOperator::GetNodeInfo::__anon77a9fcff0102()
```

Лямбда AST · строки 215–236

```
214 Захват лямбды — []
216 Объявляет — FNodeDisplayStyle DisplayStyle;
217 Записывает в DisplayStyle.ImageName значение TDerivedClass::GetImageName()
218 Записывает в DisplayStyle.bShowName значение false
219 Записывает в DisplayStyle.bShowInputNames значение false
220 Записывает в DisplayStyle.bShowOutputNames значение false
222 Объявляет — FNodeClassMetadata Info;
223 Записывает в Info.ClassName значение TDerivedClass::GetClassName()
224 Записывает в Info.MajorVersion значение 1
225 Записывает в Info.MinorVersion значение 1
226 Записывает в Info.DisplayName значение TDerivedClass::GetDisplayName()
227 Записывает в Info.Description значение TDerivedClass::GetDescription()
228 Записывает в Info.Author значение PluginAuthor
229 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
230 Записывает в Info.DefaultInterface значение TMathOpClass::GetVertexInterface()
231 Записывает в Info.DisplayStyle значение DisplayStyle
232 Записывает в Info.CategoryHierarchy значение { NodeCategories::Math }
233 Записывает в Info.Keywords значение TDerivedClass::GetKeywords()
235 Возвращает Info
```

<a id="sym-692046"></a>

## Metasound::TMathOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 243 · function

```
void Metasound::TMathOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление TMathOpClass::Reset с аргументами InstanceData, PrimaryOperandRef, AdditionalOperandRefs, ValueRef. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает TMathOpClass::Reset(InstanceData, PrimaryOperandRef, AdditionalOperandRefs, ValueRef)
```

<a id="sym-692047"></a>

## Metasound::TMathOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 248 · function

```
void Metasound::TMathOperator::Execute()
```

Передаёт управление TMathOpClass::Calculate с аргументами InstanceData, PrimaryOperandRef, AdditionalOperandRefs, ValueRef. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает TMathOpClass::Calculate(InstanceData, PrimaryOperandRef, AdditionalOperandRefs, ValueRef)
```

<a id="sym-692048"></a>

## Metasound::TMathOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 253 · function

```
TUniquePtr<IOperator> Metasound::TMathOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 253–266

```
255 Объявляет — using namespace MathOpNames;
257 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
259 Объявляет — TDataClassReadRef PrimaryOperand = InputData.GetOrCreateDefaultDataReadReference<TDataClass>(METASOUND_GET_PARAM_NAME(PrimaryOperand), InParams.OperatorSettings);
262 Объявляет — TOperandDataClassReadRef Op1 = InputData.GetOrCreateDefaultDataReadReference<TOperandDataClass>(METASOUND_GET_PARAM_NAME(AdditionalOperands), InParams.OperatorSettings);
263 Объявляет — TArray<TOperandDataClassReadRef> AdditionalOperandRefs = { Op1 };
265 Возвращает MakeUnique<TMathOperator>(InParams, PrimaryOperand, AdditionalOperandRefs)
```

<a id="sym-692049"></a>

## Metasound::TMathOperator::TMathOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 268 · function

```
Metasound::TMathOperator::TMathOperator(const FBuildOperatorParams & InParams,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands)
```

AST · строки 268–274

```
269 Инициализирует — : PrimaryOperandRef(InPrimaryOperand) , AdditionalOperandRefs(InAdditionalOperands) , ValueRef(TDataWriteReferenceFactory<TDataClass>::CreateAny(InParams.OperatorSettings))
273 Вызывает Reset(InParams)
```

<a id="sym-692050"></a>

## Metasound::TMathOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 276 · function

```
void Metasound::TMathOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 276–282

```
278 Объявляет — using namespace MathOpNames;
280 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandRef)
281 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandRefs[0])
```

<a id="sym-692051"></a>

## Metasound::TMathOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 284 · function

```
void Metasound::TMathOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 284–289

```
286 Объявляет — using namespace MathOpNames;
288 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutMath), ValueRef)
```

<a id="sym-692052"></a>

## Metasound::TMathOpAdd::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 304 · function

```
const FVertexInterface & Metasound::TMathOpAdd::GetVertexInterface()
```

Границы Ctags · строки 304–337

```
306 Объявляет — using namespace MathOpNames;
308 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpAddNode_InitialTooltip", "Initial addend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
314 Объявляет — static const FDataVertexMetadata AdditionalAddendsMetadata { METASOUND_LOCTEXT("MathOpAddNode_AddendsTooltip", "Additional addend(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
320 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpAddNode_OutTooltip", "Math operation result") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
326 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, static_cast<TDataClass>(0)), TInputDataVertex<TOperandDataClass>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalAddendsMetadata, static_cast<TOperandDataClass>(0)) ), FOutputVertexInterface( TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
336 Возвращает Interface
```

<a id="sym-692053"></a>

## Metasound::TMathOpAdd::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 339 · function

```
void Metasound::TMathOpAdd::Reset(TMathOpAdd<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692054"></a>

## Metasound::TMathOpAdd::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 344 · function

```
void Metasound::TMathOpAdd::Calculate(TMathOpAdd<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 344–356

```
346 Если (!ensure(!InAdditionalOperands.IsEmpty()))
348   Завершает вызов без значения
351 Записывает в *OutResult значение *InPrimaryOperand
352 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
354   Обновляет *OutResult операцией += с *InAdditionalOperands[i]
```

<a id="sym-692055"></a>

## Metasound::TMathOpSubtract::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 368 · function

```
const FVertexInterface & Metasound::TMathOpSubtract::GetVertexInterface()
```

Границы Ctags · строки 368–401

```
370 Объявляет — using namespace MathOpNames;
372 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpSubtractNode_MinuendTooltip", "Minuend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
378 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpSubtractNode_SubtrahendsTooltip", "Subtrahend(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
384 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpSubtractNode_OutTooltip", "Subtraction result") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
390 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, static_cast<TDataClass>(0)), TInputDataVertex<TOperandDataClass>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, static_cast<TOperandDataClass>(0)) ), FOutputVertexInterface( TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
400 Возвращает Interface
```

<a id="sym-692056"></a>

## Metasound::TMathOpSubtract::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 403 · function

```
void Metasound::TMathOpSubtract::Reset(TMathOpSubtract<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692057"></a>

## Metasound::TMathOpSubtract::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 408 · function

```
void Metasound::TMathOpSubtract::Calculate(TMathOpSubtract<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 408–420

```
410 Если (!ensure(!InAdditionalOperands.IsEmpty()))
412   Завершает вызов без значения
415 Записывает в *OutResult значение *InPrimaryOperand
416 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
418   Обновляет *OutResult операцией -= с *InAdditionalOperands[i]
```

<a id="sym-692058"></a>

## Metasound::TMathOpMultiply::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 432 · function

```
const FVertexInterface & Metasound::TMathOpMultiply::GetVertexInterface()
```

Границы Ctags · строки 432–465

```
434 Объявляет — using namespace MathOpNames;
436 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpMultiplyNode_InitMultiplicandTooltip", "Initial multiplicand.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
442 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpMultiplyNode_MultiplicandsTooltip", "Additional multiplicand(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
448 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpMultiplyNode_ResultTooltip", "Multiplication result") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
454 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, static_cast<TDataClass>(1)), TInputDataVertex<TOperandDataClass>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, static_cast<TOperandDataClass>(1)) ), FOutputVertexInterface( TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
464 Возвращает Interface
```

<a id="sym-692059"></a>

## Metasound::TMathOpMultiply::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 467 · function

```
void Metasound::TMathOpMultiply::Reset(TMathOpMultiply<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692060"></a>

## Metasound::TMathOpMultiply::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 472 · function

```
void Metasound::TMathOpMultiply::Calculate(TMathOpMultiply<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 472–484

```
474 Если (!ensure(!InAdditionalOperands.IsEmpty()))
476   Завершает вызов без значения
479 Записывает в *OutResult значение *InPrimaryOperand
480 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
482   Обновляет *OutResult операцией *= с *InAdditionalOperands[i]
```

<a id="sym-692061"></a>

## Metasound::TMathOpDivide::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 496 · function

```
const FVertexInterface & Metasound::TMathOpDivide::GetVertexInterface()
```

Границы Ctags · строки 496–529

```
498 Объявляет — using namespace MathOpNames;
500 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpDivideNode_DividendTooltip", "Dividend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
506 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpDivideNode_DivisorsTooltip", "Divisor(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
512 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpDivideNode_OutTooltip", "Division result") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
518 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, static_cast<TDataClass>(1)), TInputDataVertex<TOperandDataClass>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, static_cast<TOperandDataClass>(1)) ), FOutputVertexInterface( TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
528 Возвращает Interface
```

<a id="sym-692062"></a>

## Metasound::TMathOpDivide::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 531 · function

```
void Metasound::TMathOpDivide::Reset(TMathOpDivide<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692063"></a>

## Metasound::TMathOpDivide::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 536 · function

```
void Metasound::TMathOpDivide::Calculate(TMathOpDivide & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 536–555

```
538 Если (!ensure(!InAdditionalOperands.IsEmpty()))
540   Завершает вызов без значения
543 Записывает в *OutResult значение *InPrimaryOperand
544 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
546   Объявляет — const TDataClass& OperandValue = *InAdditionalOperands[i];
547   Если (OperandValue == static_cast<TDataClass>(0))
550     Завершает вызов без значения
553   Обновляет *OutResult операцией /= с OperandValue
```

<a id="sym-692064"></a>

## Metasound::TMathOpModulo::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 567 · function

```
const FVertexInterface & Metasound::TMathOpModulo::GetVertexInterface()
```

Границы Ctags · строки 567–600

```
569 Объявляет — using namespace MathOpNames;
571 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpModuloNode_DividendTooltip", "Dividend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
577 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpModuloNode_DivisorsTooltip", "Divisor(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
583 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpModuloNode_OutTooltip", "Modulo result") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
589 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, static_cast<TDataClass>(1)), TInputDataVertex<TOperandDataClass>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, static_cast<TOperandDataClass>(1)) ), FOutputVertexInterface( TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
599 Возвращает Interface
```

<a id="sym-692065"></a>

## Metasound::TMathOpModulo::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 602 · function

```
void Metasound::TMathOpModulo::Reset(TMathOpModulo<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692066"></a>

## Metasound::TMathOpModulo::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 607 · function

```
void Metasound::TMathOpModulo::Calculate(TMathOpModulo & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 607–628

```
609 Если (!ensure(!InAdditionalOperands.IsEmpty()))
611   Завершает вызов без значения
614 Записывает в *OutResult значение *InPrimaryOperand
617 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
619   Объявляет — const TDataClass& OperandValue = *InAdditionalOperands[i];
620   Если (OperandValue == static_cast<TDataClass>(0))
623     Завершает вызов без значения
626   Обновляет *OutResult операцией %= с OperandValue
```

<a id="sym-692067"></a>

## Metasound::TMathOpPower::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 640 · function

```
const FVertexInterface & Metasound::TMathOpPower::GetVertexInterface()
```

Границы Ctags · строки 640–673

```
642 Объявляет — using namespace MathOpNames;
644 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpPowerNode_Base", "The base of the power") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
650 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpPowerNode_Exponent", "The exponent to take the base to the power of") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
656 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpPowerNode_Result", "Returns Base to the Exponent power") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
662 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
672 Возвращает DefaultInterface
```

<a id="sym-692068"></a>

## Metasound::TMathOpPower::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 675 · function

```
void Metasound::TMathOpPower::Reset(TMathOpPower<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692069"></a>

## Metasound::TMathOpPower::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 680 · function

```
void Metasound::TMathOpPower::Calculate(TMathOpPower & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 680–695

```
682 Если (!ensure(!InAdditionalOperands.IsEmpty()))
684   Завершает вызов без значения
687 Записывает в *OutResult значение *InPrimaryOperand
689 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
691   Объявляет — const TDataClass& OperandValue = *InAdditionalOperands[i];
693   Записывает в *OutResult значение FMath::Pow(*OutResult, OperandValue)
```

<a id="sym-692070"></a>

## Metasound::TMathOpLogarithm::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 707 · function

```
const FVertexInterface & Metasound::TMathOpLogarithm::GetVertexInterface()
```

Границы Ctags · строки 707–740

```
709 Объявляет — using namespace MathOpNames;
711 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpLogarithmNode_Base", "The base of the logarithm") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
717 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpLogarithmNode_Value", "The value to find the logarithm of") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
723 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpLogarithmNode_Result", "The logarithm of the inputted value") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
729 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
739 Возвращает DefaultInterface
```

<a id="sym-692071"></a>

## Metasound::TMathOpLogarithm::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 742 · function

```
void Metasound::TMathOpLogarithm::Reset(TMathOpLogarithm<TDataClass,TOperandDataClass> & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 742–745

```
744 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692072"></a>

## Metasound::TMathOpLogarithm::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 747 · function

```
void Metasound::TMathOpLogarithm::Calculate(TMathOpLogarithm & InInstanceData,const TDataClassReadRef & InPrimaryOperand,const TArray<TOperandDataClassReadRef> & InAdditionalOperands,TDataClassWriteRef & OutResult)
```

AST · строки 747–763

```
749 Если (!ensure(!InAdditionalOperands.IsEmpty()))
751   Завершает вызов без значения
754 Записывает в *OutResult значение *InPrimaryOperand
757 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
759   Объявляет — const TDataClass& OperandValue = *InAdditionalOperands[i];
761   Записывает в *OutResult значение FMath::LogX(FMath::Max(SMALL_NUMBER, *OutResult), FMath::Max(SMALL_NUMBER, OperandValue))
```

<a id="sym-692073"></a>

## Metasound::TMathOpAdd::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 771 · function

```
const FVertexInterface & Metasound::TMathOpAdd::GetVertexInterface()
```

Границы Ctags · строки 771–798

```
773 Объявляет — using namespace MathOpNames;
775 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpAddAudioBufferNameTooltip", "First addend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
781 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpAddAudioBufferAdditionalTooltip", "Additional addends.") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
787 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
797 Возвращает Interface
```

<a id="sym-692074"></a>

## Metasound::TMathOpAdd::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 800 · function

```
void Metasound::TMathOpAdd::Calculate(TMathOpAdd<FAudioBuffer> & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FAudioBufferReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

AST · строки 800–842

```
802 Если (!ensure(!InAdditionalOperands.IsEmpty()))
804   Вызывает OutResult->Zero()
805   Завершает вызов без значения
808 Объявляет — const int32 NumSamples = InAdditionalOperands[0]->Num();
809 Если (!ensure(NumSamples == OutResult->Num()))
812   Вызывает OutResult->Zero()
813   Завершает вызов без значения
816 Вызывает FMemory::Memcpy(OutResult->GetData(), InPrimaryOperand->GetData(), sizeof(float) * NumSamples)
818 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
820   Объявляет — const FAudioBuffer& Operand = *InAdditionalOperands[i];
821   Если (!ensure(NumSamples == Operand.Num()))
824     Вызывает OutResult->Zero()
825     Завершает вызов без значения
828   Объявляет — TArrayView<const float> OperandDataView(InAdditionalOperands[i]->GetData(), NumSamples);
829   Объявляет — TArrayView<float> OutDataView(OutResult->GetData(), NumSamples);
831   Если (NumSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
833     Вызывает Audio::ArrayMixIn(OperandDataView, OutDataView)
835   Иначе
837     Объявляет — const float StartGain = 1.0f;
838     Объявляет — const float EndGain = 1.0f;
839     Вызывает Audio::ArrayMixIn(OperandDataView, OutDataView, StartGain, EndGain)
```

<a id="sym-692075"></a>

## Metasound::TMathOpAdd::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 844 · function

```
void Metasound::TMathOpAdd::Reset(TMathOpAdd<FAudioBuffer> & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FAudioBufferReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 844–847

```
846 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692076"></a>

## Metasound::TMathOpAdd::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 855 · function

```
const FVertexInterface & Metasound::TMathOpAdd::GetVertexInterface()
```

Границы Ctags · строки 855–888

```
857 Объявляет — using namespace MathOpNames;
859 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpAddTimeTooltip", "First addend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
865 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpAddTimeAdditionalalTooltip", "Additional addends.") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
871 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpOutTooltip", "Math operation result") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
877 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, 0.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, 0.0f) ), FOutputVertexInterface( TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
887 Возвращает Interface
```

<a id="sym-692077"></a>

## Metasound::TMathOpAdd::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 890 · function

```
void Metasound::TMathOpAdd::Calculate(TMathOpAdd & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FTimeReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

AST · строки 890–902

```
892 Если (!ensure(!InAdditionalOperands.IsEmpty()))
894   Завершает вызов без значения
897 Записывает в *OutResult значение *InPrimaryOperand
898 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
900   Обновляет *OutResult операцией += с *InAdditionalOperands[i]
```

<a id="sym-692078"></a>

## Metasound::TMathOpAdd::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 904 · function

```
void Metasound::TMathOpAdd::Reset(TMathOpAdd & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FTimeReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 904–907

```
906 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692079"></a>

## Metasound::TMathOpAdd::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 915 · function

```
const FVertexInterface & Metasound::TMathOpAdd::GetVertexInterface()
```

Границы Ctags · строки 915–942

```
917 Объявляет — using namespace MathOpNames;
919 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpAddAudioTooltip", "Audio Buffer to add offset(s) to.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
925 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpAddAdditionalTooltip", "Float addends of which to offset buffer samples.") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
931 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, 0.0f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
941 Возвращает Interface
```

<a id="sym-692080"></a>

## Metasound::TMathOpAdd::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 944 · function

```
void Metasound::TMathOpAdd::Calculate(TMathOpAdd & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

AST · строки 944–954

```
946 Вызывает FMemory::Memcpy(OutResult->GetData(), InPrimaryOperand->GetData(), sizeof(float) * OutResult->Num())
948 Объявляет — TArrayView<float> OutResultView(OutResult->GetData(), OutResult->Num());
950 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
952   Вызывает Audio::ArrayAddConstantInplace(OutResultView, *InAdditionalOperands[i])
```

<a id="sym-692081"></a>

## Metasound::TMathOpAdd::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 956 · function

```
void Metasound::TMathOpAdd::Reset(TMathOpAdd & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 956–959

```
958 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692082"></a>

## Metasound::TMathOpSubtract::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 967 · function

```
const FVertexInterface & Metasound::TMathOpSubtract::GetVertexInterface()
```

Границы Ctags · строки 967–994

```
969 Объявляет — using namespace MathOpNames;
971 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpBuffersMinuendTooltip", "Initial buffer to act as minuend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
977 Объявляет — static const FDataVertexMetadata AdditionalAddendsMetadata { METASOUND_LOCTEXT("MathOpSubtractBuffersSubtrahendsTooltip", "Additional buffers to act as subtrahend(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
983 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalAddendsMetadata) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
993 Возвращает Interface
```

<a id="sym-692083"></a>

## Metasound::TMathOpSubtract::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 996 · function

```
void Metasound::TMathOpSubtract::Calculate(TMathOpSubtract & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FAudioBufferReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

AST · строки 996–1029

```
998 Если (!ensure(!InAdditionalOperands.IsEmpty()))
1000   Вызывает OutResult->Zero()
1001   Завершает вызов без значения
1004 Объявляет — const int32 NumSamples = InAdditionalOperands[0]->Num();
1005 Если (!ensure(NumSamples == OutResult->Num()))
1008   Вызывает OutResult->Zero()
1009   Завершает вызов без значения
1012 Вызывает FMemory::Memcpy(OutResult->GetData(), InPrimaryOperand->GetData(), sizeof(float) * NumSamples)
1014 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
1016   Объявляет — const FAudioBuffer& Operand = *InAdditionalOperands[i];
1017   Если (!ensure(NumSamples == Operand.Num()))
1020     Вызывает OutResult->Zero()
1021     Завершает вызов без значения
1024   Объявляет — TArrayView<const float> OperandDataView(InAdditionalOperands[i]->GetData(), NumSamples);
1025   Объявляет — TArrayView<float> OutDataView(OutResult->GetData(), NumSamples);
1027   Вызывает Audio::ArraySubtractInPlace2(OutDataView, OperandDataView)
```

<a id="sym-692084"></a>

## Metasound::TMathOpSubtract::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1031 · function

```
void Metasound::TMathOpSubtract::Reset(TMathOpSubtract & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FAudioBufferReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 1031–1034

```
1033 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692085"></a>

## Metasound::TMathOpSubtract::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1042 · function

```
const FVertexInterface & Metasound::TMathOpSubtract::GetVertexInterface()
```

Границы Ctags · строки 1042–1075

```
1044 Объявляет — using namespace MathOpNames;
1046 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpTimeNode_MinuendTooltip", "Time minuend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
1052 Объявляет — static const FDataVertexMetadata AdditionalAddendsMetadata { METASOUND_LOCTEXT("MathOpTimeNode_SubtrahendsTooltip", "Time subtrahends.") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
1058 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpTimeNode_SubtractOutTooltip", "Resulting time value") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
1064 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, 0.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalAddendsMetadata, 0.0f) ), FOutputVertexInterface( TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
1074 Возвращает Interface
```

<a id="sym-692086"></a>

## Metasound::TMathOpSubtract::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1077 · function

```
void Metasound::TMathOpSubtract::Calculate(TMathOpSubtract & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FTimeReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

AST · строки 1077–1089

```
1079 Если (!ensure(!InAdditionalOperands.IsEmpty()))
1081   Завершает вызов без значения
1084 Записывает в *OutResult значение *InPrimaryOperand
1085 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
1087   Обновляет *OutResult операцией -= с *InAdditionalOperands[i]
```

<a id="sym-692087"></a>

## Metasound::TMathOpSubtract::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1091 · function

```
void Metasound::TMathOpSubtract::Reset(TMathOpSubtract & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FTimeReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 1091–1094

```
1093 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692088"></a>

## Metasound::TMathOpMultiply::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1102 · function

```
const FVertexInterface & Metasound::TMathOpMultiply::GetVertexInterface()
```

Границы Ctags · строки 1102–1129

```
1104 Объявляет — using namespace MathOpNames;
1106 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpAudioMultiplyNode_InitMultiplicandTooltip", "Initial audio to multiply.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
1112 Объявляет — static const FDataVertexMetadata AdditionalAddendsMetadata { METASOUND_LOCTEXT("MathOpAudioMultiplyNode_MultiplicandsTooltip", "Additional audio to multiply sample-by-sample.") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
1118 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalAddendsMetadata) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
1128 Возвращает Interface
```

<a id="sym-692089"></a>

## Metasound::TMathOpMultiply::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1131 · function

```
void Metasound::TMathOpMultiply::Calculate(TMathOpMultiply & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FAudioBufferReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

AST · строки 1131–1183

```
1133 Если (!ensure(!InAdditionalOperands.IsEmpty()))
1135   Вызывает OutResult->Zero()
1136   Завершает вызов без значения
1139 Объявляет — const int32 NumSamples = InPrimaryOperand->Num();
1140 Если (!ensure(NumSamples == OutResult->Num()))
1143   Вызывает OutResult->Zero()
1144   Завершает вызов без значения
1147 Если (InAdditionalOperands.Num() > 0)
1149   Объявляет — const FAudioBuffer& Operand = *InAdditionalOperands[0];
1150   Если (!ensure(NumSamples == Operand.Num()))
1153     Вызывает OutResult->Zero()
1154     Завершает вызов без значения
1157   Объявляет — TArrayView<const float> OperandADataView(InPrimaryOperand->GetData(), NumSamples);
1158   Объявляет — TArrayView<const float> OperandBDataView(Operand.GetData(), NumSamples);
1159   Объявляет — TArrayView<float> OutDataView(OutResult->GetData(), NumSamples);
1161   Вызывает Audio::ArrayMultiply(OperandADataView, OperandBDataView, OutDataView)
1163 Иначе
1165   Вызывает FMemory::Memcpy(OutResult->GetData(), InPrimaryOperand->GetData(), sizeof(float) * NumSamples)
1168 Цикл — for (int32 i = 1; i < InAdditionalOperands.Num(); ++i)
1170   Объявляет — const FAudioBuffer& Operand = *InAdditionalOperands[i];
1171   Если (!ensure(NumSamples == Operand.Num()))
1174     Вызывает OutResult->Zero()
1175     Завершает вызов без значения
1178   Объявляет — TArrayView<const float> OperandDataView(InAdditionalOperands[i]->GetData(), NumSamples);
1179   Объявляет — TArrayView<float> OutDataView(OutResult->GetData(), NumSamples);
1181   Вызывает Audio::ArrayMultiplyInPlace(OperandDataView, OutDataView)
```

<a id="sym-692090"></a>

## Metasound::TMathOpMultiply::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1185 · function

```
void Metasound::TMathOpMultiply::Reset(TMathOpMultiply & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FAudioBufferReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 1185–1188

```
1187 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692091"></a>

## Metasound::TMathOpMultiply::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1199 · function

```
const FVertexInterface & Metasound::TMathOpMultiply::GetVertexInterface()
```

Границы Ctags · строки 1199–1226

```
1201 Объявляет — using namespace MathOpNames;
1203 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpAudioFloatMultiplyNode_FloatTooltip", "Audio multiplicand.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
1209 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpAudioFloatMultiplyNode_MultiplicandTooltip", "Float multiplicand to apply sample-by-sample to audio. Interpolates over buffer size on value change.") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
1215 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
1225 Возвращает Interface
```

<a id="sym-692092"></a>

## Metasound::TMathOpMultiply::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1228 · function

```
void Metasound::TMathOpMultiply::Calculate(TMathOpMultiply & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

AST · строки 1228–1257

```
1230 Объявляет — constexpr float MaxGain = TNumericLimits<float>::Max() / 1024.f;
1231 Объявляет — constexpr float MinGain = -MaxGain;
1233 Если (!InInstanceData.bInit)
1235   Записывает в InInstanceData.bInit значение true
1236   Записывает в InInstanceData.LastGain значение 1.0f
1238   Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
1240     Обновляет InInstanceData.LastGain операцией *= с FMath::Clamp(*InAdditionalOperands[i], MinGain, MaxGain)
1244 Вызывает FMemory::Memcpy(OutResult->GetData(), InPrimaryOperand->GetData(), sizeof(float) * InPrimaryOperand->Num())
1246 Объявляет — float NewGain = 1.0f;
1247 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
1249   Объявляет — const float Gain = FMath::Clamp(*InAdditionalOperands[i], MinGain, MaxGain);
1251   Вызывает Audio::ArrayFade(*OutResult, InInstanceData.LastGain, Gain)
1253   Обновляет NewGain операцией *= с Gain
1256 Записывает в InInstanceData.LastGain значение NewGain
```

<a id="sym-692093"></a>

## Metasound::TMathOpMultiply::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1259 · function

```
void Metasound::TMathOpMultiply::Reset(TMathOpMultiply & InInstanceData,const FAudioBufferReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FAudioBufferWriteRef & OutResult)
```

AST · строки 1259–1263

```
1261 Записывает в InInstanceData.bInit значение false
1262 Вызывает OutResult->Zero()
```

<a id="sym-692094"></a>

## Metasound::TMathOpMultiply::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1271 · function

```
const FVertexInterface & Metasound::TMathOpMultiply::GetVertexInterface()
```

Границы Ctags · строки 1271–1304

```
1273 Объявляет — using namespace MathOpNames;
1275 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpTimeFloatMultiplyNode_MultiplyFloatTooltip", "Time multiplicand.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
1281 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpTimeFloatMultiplyNode_MultiplicandsTooltip", "Float multiplicand(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
1287 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpTimeFloatMultiplyNode_OutTooltip", "Time float multiplication output") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
1293 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
1303 Возвращает Interface
```

<a id="sym-692095"></a>

## Metasound::TMathOpMultiply::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1306 · function

```
void Metasound::TMathOpMultiply::Calculate(TMathOpMultiply & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

AST · строки 1306–1320

```
1308 Записывает в *OutResult значение *InPrimaryOperand
1310 Если (!ensure(!InAdditionalOperands.IsEmpty()))
1312   Завершает вызов без значения
1315 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
1317   Объявляет — const float OperandValue = *InAdditionalOperands[i];
1318   Обновляет *OutResult операцией *= с OperandValue
```

<a id="sym-692096"></a>

## Metasound::TMathOpMultiply::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1322 · function

```
void Metasound::TMathOpMultiply::Reset(TMathOpMultiply & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 1322–1325

```
1324 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692097"></a>

## Metasound::TMathOpDivide::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1333 · function

```
const FVertexInterface & Metasound::TMathOpDivide::GetVertexInterface()
```

Границы Ctags · строки 1333–1366

```
1335 Объявляет — using namespace MathOpNames;
1337 Объявляет — static const FDataVertexMetadata PrimaryOperandMetadata { METASOUND_LOCTEXT("MathOpTimeFloatDivideNode_DividendFloatTooltip", "Time dividend.") // description , METASOUND_GET_PARAM_DISPLAYNAME(PrimaryOperand) // display name };
1343 Объявляет — static const FDataVertexMetadata AdditionalOperandsMetadata { METASOUND_LOCTEXT("MathOpTimeFloatDivideNode_DivisorsTooltip", "Float divisor(s).") // description , METASOUND_GET_PARAM_DISPLAYNAME(AdditionalOperands) // display name };
1349 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("MathOpTimeFloatDivideNode_OutTooltip", "Time divide-by-float output") // description , METASOUND_GET_PARAM_DISPLAYNAME(OutMath) // display name };
1355 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(PrimaryOperand), PrimaryOperandMetadata, 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(AdditionalOperands), AdditionalOperandsMetadata, 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(OutMath), OutputMetadata) ) );
1365 Возвращает Interface
```

<a id="sym-692098"></a>

## Metasound::TMathOpDivide::Calculate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1368 · function

```
void Metasound::TMathOpDivide::Calculate(TMathOpDivide & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

AST · строки 1368–1388

```
1370 Записывает в *OutResult значение *InPrimaryOperand
1372 Если (!ensure(!InAdditionalOperands.IsEmpty()))
1374   Завершает вызов без значения
1377 Цикл — for (int32 i = 0; i < InAdditionalOperands.Num(); ++i)
1379   Объявляет — const float OperandValue = *InAdditionalOperands[i];
1380   Если (OperandValue == 0.0f)
1383     Переходит к следующей итерации — continue;
1386   Обновляет *OutResult операцией /= с OperandValue
```

<a id="sym-692099"></a>

## Metasound::TMathOpDivide::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMathNodes.cpp, строка 1390 · function

```
void Metasound::TMathOpDivide::Reset(TMathOpDivide & InInstanceData,const FTimeReadRef & InPrimaryOperand,const TArray<FFloatReadRef> & InAdditionalOperands,FTimeWriteRef & OutResult)
```

Передаёт управление Calculate с аргументами InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 1390–1393

```
1392 Вызывает Calculate(InInstanceData, InPrimaryOperand, InAdditionalOperands, OutResult)
```

<a id="sym-692100"></a>

## Metasound::MetasoundMaxNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 27 · function

```
FNodeClassMetadata Metasound::MetasoundMaxNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 27–45

```
29 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "Max", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Math }, { }, FNodeDisplayStyle{} };
44 Возвращает Metadata
```

<a id="sym-692101"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::GetMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 56 · function

```
void Metasound::MetasoundMaxNodePrivate::TMax::GetMax(int32 InA,int32 InB,int32 & OutMax)
```

AST · строки 56–59

```
58 Записывает в OutMax значение FMath::Max(InA, InB)
```

<a id="sym-692102"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefA

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 61 · function

```
TDataReadReference<int32> Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefA(const FBuildOperatorParams & InParams)
```

AST · строки 61–66

```
63 Объявляет — using namespace MaxVertexNames;
64 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
65 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputAValue), InParams.OperatorSettings)
```

<a id="sym-692103"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefB

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 68 · function

```
TDataReadReference<int32> Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefB(const FBuildOperatorParams & InParams)
```

AST · строки 68–73

```
70 Объявляет — using namespace MaxVertexNames;
71 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
72 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputBValue), InParams.OperatorSettings)
```

<a id="sym-692104"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::GetMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 80 · function

```
void Metasound::MetasoundMaxNodePrivate::TMax::GetMax(float InA,float InB,float & OutMax)
```

AST · строки 80–83

```
82 Записывает в OutMax значение FMath::Max(InA, InB)
```

<a id="sym-692105"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefA

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 85 · function

```
TDataReadReference<float> Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefA(const FBuildOperatorParams & InParams)
```

AST · строки 85–90

```
87 Объявляет — using namespace MaxVertexNames;
88 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
89 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputAValue), InParams.OperatorSettings)
```

<a id="sym-692106"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefB

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 92 · function

```
TDataReadReference<float> Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefB(const FBuildOperatorParams & InParams)
```

AST · строки 92–97

```
94 Объявляет — using namespace MaxVertexNames;
95 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
96 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputBValue), InParams.OperatorSettings)
```

<a id="sym-692107"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::IsAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 99 · function

```
bool Metasound::MetasoundMaxNodePrivate::TMax::IsAudioBuffer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-692108"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::GetMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 105 · function

```
void Metasound::MetasoundMaxNodePrivate::TMax::GetMax(const FAudioBuffer & InA,const FAudioBuffer & InB,FAudioBuffer & OutMax)
```

AST · строки 105–115

```
107 Объявляет — float* OutMaxBufferPtr = OutMax.GetData();
108 Объявляет — const float* APtr = InA.GetData();
109 Объявляет — const float* BPtr = InB.GetData();
110 Объявляет — int32 NumSamples = InA.Num();
111 Цикл — for (int32 i = 0; i < NumSamples; ++i)
113   Записывает в OutMaxBufferPtr[i] значение FMath::Max(APtr[i], BPtr[i])
```

<a id="sym-692109"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefA

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 117 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefA(const FBuildOperatorParams & InParams)
```

AST · строки 117–122

```
119 Объявляет — using namespace MaxVertexNames;
120 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
121 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAValue), InParams.OperatorSettings)
```

<a id="sym-692110"></a>

## Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefB

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 124 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundMaxNodePrivate::TMax::CreateInRefB(const FBuildOperatorParams & InParams)
```

AST · строки 124–129

```
126 Объявляет — using namespace MaxVertexNames;
127 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
128 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputBValue), InParams.OperatorSettings)
```

<a id="sym-692111"></a>

## Metasound::TMaxNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 137 · function

```
const FVertexInterface & Metasound::TMaxNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 137–153

```
139 Объявляет — using namespace MaxVertexNames;
140 Объявляет — using namespace MetasoundMaxNodePrivate;
142 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAValue)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputBValue)) ), FOutputVertexInterface( TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
152 Возвращает DefaultInterface
```

<a id="sym-692112"></a>

## Metasound::TMaxNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 155 · function

```
const FNodeClassMetadata & Metasound::TMaxNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 155–170

```
157 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = TEXT("Max"); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("MaxDisplayNamePattern", "Max ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("MaxDesc", "Returns the max of A and B."); const FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundMaxNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
168 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
169 Возвращает Metadata
```

<a id="sym-692113"></a>

## Metasound::TMaxNodeOperator::GetNodeInfo::__anon8398c9a80102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 158 · function

```
FNodeClassMetadata Metasound::TMaxNodeOperator::GetNodeInfo::__anon8398c9a80102()
```

Лямбда AST · строки 158–166

```
157 Захват лямбды — []
159 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
160 Объявляет — const FName OperatorName = TEXT("Max");
161 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("MaxDisplayNamePattern", "Max ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
162 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("MaxDesc", "Returns the max of A and B.");
163 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
165 Возвращает MetasoundMaxNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692114"></a>

## Metasound::TMaxNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 172 · function

```
TUniquePtr<IOperator> Metasound::TMaxNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 172–181

```
174 Объявляет — using namespace MaxVertexNames;
175 Объявляет — using namespace MetasoundMaxNodePrivate;
177 Объявляет — TDataReadReference<ValueType> InputA = TMax<ValueType>::CreateInRefA(InParams);
178 Объявляет — TDataReadReference<ValueType> InputB = TMax<ValueType>::CreateInRefB(InParams);
180 Возвращает MakeUnique<TMaxNodeOperator<ValueType>>(InParams.OperatorSettings, InputA, InputB)
```

<a id="sym-692115"></a>

## Metasound::TMaxNodeOperator::TMaxNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 184 · function

```
Metasound::TMaxNodeOperator::TMaxNodeOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InInputA,const TDataReadReference<ValueType> & InInputB)
```

AST · строки 184–192

```
187 Инициализирует — : InputA(InInputA) , InputB(InInputB) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings))
191 Вызывает GetMax()
```

<a id="sym-692116"></a>

## Metasound::TMaxNodeOperator::~TMaxNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 194 · prototype

```
Metasound::TMaxNodeOperator::~TMaxNodeOperator()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692117"></a>

## Metasound::TMaxNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 196 · function

```
void Metasound::TMaxNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 196–202

```
198 Объявляет — using namespace MaxVertexNames;
200 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAValue), InputA)
201 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputBValue), InputB)
```

<a id="sym-692118"></a>

## Metasound::TMaxNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 204 · function

```
void Metasound::TMaxNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 204–209

```
206 Объявляет — using namespace MaxVertexNames;
208 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-692119"></a>

## Metasound::TMaxNodeOperator::GetMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 211 · function

```
void Metasound::TMaxNodeOperator::GetMax()
```

AST · строки 211–216

```
213 Объявляет — using namespace MetasoundMaxNodePrivate;
215 Вызывает TMax<ValueType>::GetMax(*InputA, *InputB, *OutputValue)
```

<a id="sym-692120"></a>

## Metasound::TMaxNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 218 · function

```
void Metasound::TMaxNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление GetMax без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает GetMax()
```

<a id="sym-692121"></a>

## Metasound::TMaxNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMaxNode.cpp, строка 223 · function

```
void Metasound::TMaxNodeOperator::Execute()
```

Передаёт управление GetMax без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает GetMax()
```

<a id="sym-692122"></a>

## Metasound::FMidSideEncodeOperator::FMidSideEncodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 37 · function

```
Metasound::FMidSideEncodeOperator::FMidSideEncodeOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InLeftAudioInput,const FAudioBufferReadRef & InRightAudioInput,const FFloatReadRef & InSpreadAmount,const FBoolReadRef & InEqualPower)
```

AST · строки 37–56

```
42 Инициализирует — : AudioInputLeft(InLeftAudioInput) , AudioInputRight(InRightAudioInput) , SpreadAmount(InSpreadAmount) , bEqualPower(InEqualPower) , AudioOutputMid(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , AudioOutputSide(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , MidScale(0.0f) , SideScale(0.0f) , PrevMidScale(0.0f) , PrevSideScale(0.0f) , PrevSpreadAmount(*SpreadAmount) , bPrevEqualPower(*bEqualPower)
55 Вызывает Reset(InParams)
```

<a id="sym-692123"></a>

## Metasound::FMidSideEncodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 58 · function

```
const FNodeClassMetadata & Metasound::FMidSideEncodeOperator::GetNodeInfo()
```

Границы Ctags · строки 58–86

```
60 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { // This node needs to maintain this node-class-name in order to avoid breaking linkage. // Note that the class name is "Mid-Side Decode" when this is in fact the "Encoder". FNodeClassName { StandardNodes::Namespace, "Mid-Side Decode", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("MidSideEncodeDisplayName", "Mid-Side Encode"), METASOUND_LOCTEXT("MidSideEncodeDesc", "Converts a stereo audio signal from Left and Right to Mid and Side channels."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Spatialization}, { }, FNodeDisplayStyle{} }; return Metadata; };
84 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
85 Возвращает Metadata
```

<a id="sym-692124"></a>

## Metasound::FMidSideEncodeOperator::GetNodeInfo::__anonbd3b71740102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 61 · function

```
FNodeClassMetadata Metasound::FMidSideEncodeOperator::GetNodeInfo::__anonbd3b71740102()
```

Лямбда AST · строки 61–82

```
60 Захват лямбды — []
62 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
64 Объявляет — FNodeClassMetadata Metadata { // This node needs to maintain this node-class-name in order to avoid breaking linkage. // Note that the class name is "Mid-Side Decode" when this is in fact the "Encoder". FNodeClassName { StandardNodes::Namespace, "Mid-Side Decode", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("MidSideEncodeDisplayName", "Mid-Side Encode"), METASOUND_LOCTEXT("MidSideEncodeDesc", "Converts a stereo audio signal from Left and Right to Mid and Side channels."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Spatialization}, { }, FNodeDisplayStyle{} };
81 Возвращает Metadata
```

<a id="sym-692125"></a>

## Metasound::FMidSideEncodeOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 88 · function

```
const FVertexInterface & Metasound::FMidSideEncodeOperator::DeclareVertexInterface()
```

Границы Ctags · строки 88–106

```
90 Объявляет — using namespace MidSideEncodeVertexNames;
92 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudioLeft)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudioRight)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSpreadAmount), 0.5f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEqualPower), false) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioMid)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSide)) ) );
105 Возвращает Interface
```

<a id="sym-692126"></a>

## Metasound::FMidSideEncodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 108 · function

```
void Metasound::FMidSideEncodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 108–116

```
110 Объявляет — using namespace MidSideEncodeVertexNames;
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudioLeft), AudioInputLeft)
113 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudioRight), AudioInputRight)
114 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSpreadAmount), SpreadAmount)
115 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEqualPower), bEqualPower)
```

<a id="sym-692127"></a>

## Metasound::FMidSideEncodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 118 · function

```
void Metasound::FMidSideEncodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 118–124

```
120 Объявляет — using namespace MidSideEncodeVertexNames;
122 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioMid), AudioOutputMid)
123 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioSide), AudioOutputSide)
```

<a id="sym-692128"></a>

## Metasound::FMidSideEncodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 126 · function

```
TUniquePtr<IOperator> Metasound::FMidSideEncodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 126–138

```
128 Объявляет — using namespace MidSideEncodeVertexNames;
130 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
132 Объявляет — FAudioBufferReadRef LeftAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudioLeft), InParams.OperatorSettings);
133 Объявляет — FAudioBufferReadRef RightAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudioRight), InParams.OperatorSettings);
134 Объявляет — FFloatReadRef SpreadAmountIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputSpreadAmount), InParams.OperatorSettings);
135 Объявляет — FBoolReadRef bEqualPowerIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputEqualPower), InParams.OperatorSettings);
137 Возвращает MakeUnique<FMidSideEncodeOperator>(InParams, LeftAudioIn, RightAudioIn, SpreadAmountIn, bEqualPowerIn)
```

<a id="sym-692129"></a>

## Metasound::FMidSideEncodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 140 · function

```
void Metasound::FMidSideEncodeOperator::Execute()
```

AST · строки 140–174

```
143 Объявляет — const float ClampedSpread = FMath::Clamp(*SpreadAmount, 0.0f, 1.0f);
144 Объявляет — const float bNeedsUpdate = !FMath::IsNearlyEqual(ClampedSpread, PrevSpreadAmount) || bPrevEqualPower != *bEqualPower;
146 Если (bNeedsUpdate)
148   Вызывает UpdateScale(ClampedSpread)
149   Записывает в PrevSpreadAmount значение ClampedSpread
150   Записывает в bPrevEqualPower значение *bEqualPower
156 Вызывает Audio::EncodeMidSide(*AudioInputLeft, *AudioInputRight, *AudioOutputMid, *AudioOutputSide)
161 Если (FMath::IsNearlyEqual(PrevMidScale, MidScale))
163   Вызывает Audio::ArrayMultiplyByConstantInPlace(*AudioOutputMid, MidScale)
164   Вызывает Audio::ArrayMultiplyByConstantInPlace(*AudioOutputSide, SideScale)
166 Иначе
168   Вызывает Audio::ArrayFade(*AudioOutputMid, PrevMidScale, MidScale)
169   Вызывает Audio::ArrayFade(*AudioOutputSide, PrevSideScale, SideScale)
171   Записывает в PrevMidScale значение MidScale
172   Записывает в PrevSideScale значение SideScale
```

<a id="sym-692130"></a>

## Metasound::FMidSideEncodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 176 · function

```
void Metasound::FMidSideEncodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 176–189

```
178 Объявляет — const float ClampedSpread = FMath::Clamp(*SpreadAmount, 0.0f, 1.0f);
179 Вызывает UpdateScale(ClampedSpread)
181 Записывает в PrevSpreadAmount значение ClampedSpread
182 Записывает в PrevMidScale значение MidScale
183 Записывает в PrevSideScale значение SideScale
186 Вызывает Audio::EncodeMidSide(*AudioInputLeft, *AudioInputRight, *AudioOutputMid, *AudioOutputSide)
187 Вызывает Audio::ArrayMultiplyByConstantInPlace(*AudioOutputMid, MidScale)
188 Вызывает Audio::ArrayMultiplyByConstantInPlace(*AudioOutputSide, SideScale)
```

<a id="sym-692131"></a>

## Metasound::FMidSideEncodeOperator::UpdateScale

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 193 · function

```
void Metasound::FMidSideEncodeOperator::UpdateScale(float InSpread)
```

AST · строки 193–212

```
196 Объявляет — const float SpreadScale = InSpread * 0.5f * PI;
199 Вызывает FMath::SinCos(&SideScale, &MidScale, SpreadScale)
202 Объявляет — const float NormalizingFactor = UE_SQRT_2;
203 Обновляет MidScale операцией *= с NormalizingFactor
204 Обновляет SideScale операцией *= с NormalizingFactor
207 Если (!*bEqualPower)
209   Записывает в MidScale значение FMath::Clamp(MidScale, 0.0f, 1.0f)
210   Записывает в SideScale значение FMath::Clamp(SideScale, 0.0f, 1.0f)
```

<a id="sym-692132"></a>

## Metasound::FMidSideDecodeOperator::FMidSideDecodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 268 · function

```
Metasound::FMidSideDecodeOperator::FMidSideDecodeOperator(const FBuildOperatorParams & InParams,const FAudioBufferReadRef & InLeftAudioInput,const FAudioBufferReadRef & InRightAudioInput,const FFloatReadRef & InSpreadAmount,const FBoolReadRef & InEqualPower)
```

AST · строки 268–293

```
273 Инициализирует — : AudioInputMid(InLeftAudioInput) , AudioInputSide(InRightAudioInput) , SpreadAmount(InSpreadAmount) , bEqualPower(InEqualPower) , AudioOutputLeft(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , AudioOutputRight(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings)) , MidScale(0.0f) , SideScale(0.0f) , PrevMidScale(0.0f) , PrevSideScale(0.0f) , PrevSpreadAmount(*SpreadAmount) , bPrevEqualPower(*bEqualPower)
286 Вызывает MidInBuffer.AddUninitialized(InParams.OperatorSettings.GetNumFramesPerBlock())
287 Вызывает FMemory::Memset(MidInBuffer.GetData(), 0, sizeof(float) * MidInBuffer.Num())
289 Вызывает SideInBuffer.AddUninitialized(InParams.OperatorSettings.GetNumFramesPerBlock())
290 Вызывает FMemory::Memset(SideInBuffer.GetData(), 0, sizeof(float) * SideInBuffer.Num())
292 Вызывает Reset(InParams)
```

<a id="sym-692133"></a>

## Metasound::FMidSideDecodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 295 · function

```
const FNodeClassMetadata & Metasound::FMidSideDecodeOperator::GetNodeInfo()
```

Границы Ctags · строки 295–323

```
297 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { // This node needs to maintain this node-class-name in order to avoid breaking linkage. // Note that the class name is "Mid-Side Encode" when this is in fact the "Decoder". FNodeClassName { StandardNodes::Namespace, "Mid-Side Encode", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("MidSideDecodeDisplayName", "Mid-Side Decode"), METASOUND_LOCTEXT("MidSideDecodeDesc", "Decodes a stereo signal with Mid and Side channels to Left and Right channels."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Spatialization }, { }, FNodeDisplayStyle() }; return Metadata; };
321 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
322 Возвращает Metadata
```

<a id="sym-692134"></a>

## Metasound::FMidSideDecodeOperator::GetNodeInfo::__anonbd3b71740202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 298 · function

```
FNodeClassMetadata Metasound::FMidSideDecodeOperator::GetNodeInfo::__anonbd3b71740202()
```

Лямбда AST · строки 298–319

```
297 Захват лямбды — []
299 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
301 Объявляет — FNodeClassMetadata Metadata { // This node needs to maintain this node-class-name in order to avoid breaking linkage. // Note that the class name is "Mid-Side Encode" when this is in fact the "Decoder". FNodeClassName { StandardNodes::Namespace, "Mid-Side Encode", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("MidSideDecodeDisplayName", "Mid-Side Decode"), METASOUND_LOCTEXT("MidSideDecodeDesc", "Decodes a stereo signal with Mid and Side channels to Left and Right channels."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Spatialization }, { }, FNodeDisplayStyle() };
318 Возвращает Metadata
```

<a id="sym-692135"></a>

## Metasound::FMidSideDecodeOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 325 · function

```
const FVertexInterface & Metasound::FMidSideDecodeOperator::DeclareVertexInterface()
```

Границы Ctags · строки 325–343

```
327 Объявляет — using namespace MidSideDecodeVertexNames;
329 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudioMid)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudioSide)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSpreadAmount), 0.5f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEqualPower), false) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioRight)) ) );
342 Возвращает Interface
```

<a id="sym-692136"></a>

## Metasound::FMidSideDecodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 345 · function

```
void Metasound::FMidSideDecodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 345–353

```
347 Объявляет — using namespace MidSideDecodeVertexNames;
349 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudioMid), AudioInputMid)
350 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudioSide), AudioInputSide)
351 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSpreadAmount), SpreadAmount)
352 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEqualPower), bEqualPower)
```

<a id="sym-692137"></a>

## Metasound::FMidSideDecodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 355 · function

```
void Metasound::FMidSideDecodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 355–361

```
357 Объявляет — using namespace MidSideDecodeVertexNames;
359 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioLeft), AudioOutputLeft)
360 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioRight), AudioOutputRight)
```

<a id="sym-692138"></a>

## Metasound::FMidSideDecodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 363 · function

```
TUniquePtr<IOperator> Metasound::FMidSideDecodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 363–375

```
365 Объявляет — using namespace MidSideDecodeVertexNames;
367 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
369 Объявляет — FAudioBufferReadRef MidAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudioMid), InParams.OperatorSettings);
370 Объявляет — FAudioBufferReadRef SideAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudioSide), InParams.OperatorSettings);
371 Объявляет — FFloatReadRef SpreadAmountIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputSpreadAmount), InParams.OperatorSettings);
372 Объявляет — FBoolReadRef bEqualPowerIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputEqualPower), InParams.OperatorSettings);
374 Возвращает MakeUnique<FMidSideDecodeOperator>(InParams, MidAudioIn, SideAudioIn, SpreadAmountIn, bEqualPowerIn)
```

<a id="sym-692139"></a>

## Metasound::FMidSideDecodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 377 · function

```
void Metasound::FMidSideDecodeOperator::Execute()
```

AST · строки 377–411

```
380 Объявляет — const float ClampedSpread = FMath::Clamp(*SpreadAmount, 0.0f, 1.0f);
381 Объявляет — const float bNeedsUpdate = !FMath::IsNearlyEqual(ClampedSpread, PrevSpreadAmount) || bPrevEqualPower != *bEqualPower;
383 Если (bNeedsUpdate)
385   Вызывает UpdateScale(ClampedSpread)
386   Записывает в PrevSpreadAmount значение ClampedSpread
387   Записывает в bPrevEqualPower значение *bEqualPower
393 Если (FMath::IsNearlyEqual(PrevMidScale, MidScale))
395   Вызывает Audio::ArrayMultiplyByConstant(*AudioInputMid, MidScale, MidInBuffer)
396   Вызывает Audio::ArrayMultiplyByConstant(*AudioInputSide, SideScale, SideInBuffer)
398 Иначе
400   Записывает в MidInBuffer значение *AudioInputMid
401   Вызывает Audio::ArrayFade(MidInBuffer, PrevMidScale, MidScale)
402   Записывает в PrevMidScale значение MidScale
404   Записывает в SideInBuffer значение *AudioInputSide
405   Вызывает Audio::ArrayFade(SideInBuffer, PrevSideScale, SideScale)
406   Записывает в PrevSideScale значение SideScale
410 Вызывает Audio::DecodeMidSide(MidInBuffer, SideInBuffer, *AudioOutputLeft, *AudioOutputRight)
```

<a id="sym-692140"></a>

## Metasound::FMidSideDecodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 413 · function

```
void Metasound::FMidSideDecodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 413–424

```
415 Вызывает AudioOutputLeft->Zero()
416 Вызывает AudioOutputRight->Zero()
418 Объявляет — const float ClampedSpread = FMath::Clamp(*SpreadAmount, 0.0f, 1.0f);
419 Вызывает UpdateScale(ClampedSpread)
420 Записывает в PrevSpreadAmount значение ClampedSpread
422 Записывает в PrevMidScale значение MidScale
423 Записывает в PrevSideScale значение SideScale
```

<a id="sym-692141"></a>

## Metasound::FMidSideDecodeOperator::UpdateScale

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidSideNodes.cpp, строка 428 · function

```
void Metasound::FMidSideDecodeOperator::UpdateScale(float InSpread)
```

AST · строки 428–447

```
431 Объявляет — const float SpreadScale = InSpread * 0.5f * PI;
434 Вызывает FMath::SinCos(&SideScale, &MidScale, SpreadScale)
437 Объявляет — constexpr float NormalizingFactor = UE_SQRT_2;
438 Обновляет MidScale операцией *= с NormalizingFactor
439 Обновляет SideScale операцией *= с NormalizingFactor
442 Если (!*bEqualPower)
444   Записывает в MidScale значение FMath::Clamp(MidScale, 0.0f, 1.0f)
445   Записывает в SideScale значение FMath::Clamp(SideScale, 0.0f, 1.0f)
```

<a id="sym-692142"></a>

## Metasound::FMidiNoteQuantizerOperator::FMidiNoteQuantizerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 52 · prototype

```
Metasound::FMidiNoteQuantizerOperator::FMidiNoteQuantizerOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InMidiNoteIn,const FFloatReadRef & InRootNote,const FArrayScaleDegreeReadRef & InScale,const FFloatReadRef & InScaleRange)
```

[Разбор связанной реализации](symbols-0693.md#sym-692150)

Комментарий исходника

```
ctor
```

<a id="sym-692143"></a>

## Metasound::FMidiNoteQuantizerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 61 · prototype

```
const FNodeClassMetadata & Metasound::FMidiNoteQuantizerOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692151)

Комментарий исходника

```
node interface
```

<a id="sym-692144"></a>

## Metasound::FMidiNoteQuantizerOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 62 · prototype

```
FVertexInterface Metasound::FMidiNoteQuantizerOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692153)

<a id="sym-692145"></a>

## Metasound::FMidiNoteQuantizerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 63 · prototype

```
TUniquePtr<IOperator> Metasound::FMidiNoteQuantizerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692154)

<a id="sym-692146"></a>

## Metasound::FMidiNoteQuantizerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 65 · prototype

```
void Metasound::FMidiNoteQuantizerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692155)

<a id="sym-692147"></a>

## Metasound::FMidiNoteQuantizerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 66 · prototype

```
void Metasound::FMidiNoteQuantizerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692156)

<a id="sym-692148"></a>

## Metasound::FMidiNoteQuantizerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 67 · prototype

```
void Metasound::FMidiNoteQuantizerOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692157)

<a id="sym-692149"></a>

## Metasound::FMidiNoteQuantizerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 68 · prototype

```
void Metasound::FMidiNoteQuantizerOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692158)

<a id="sym-692150"></a>

## Metasound::FMidiNoteQuantizerOperator::FMidiNoteQuantizerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 100 · function

```
Metasound::FMidiNoteQuantizerOperator::FMidiNoteQuantizerOperator(const FBuildOperatorParams & InParams,const FFloatReadRef & InMidiNoteIn,const FFloatReadRef & InRootNote,const FArrayScaleDegreeReadRef & InScale,const FFloatReadRef & InScaleRange)
```

AST · строки 100–114

```
107 Инициализирует — : MidiNoteIn(InMidiNoteIn) , RootNote(InRootNote) , Scale(InScale) , ScaleRange(InScaleRange) , MidiNoteOut(FFloatWriteRef::CreateNew())
113 Вызывает Reset(InParams)
```

<a id="sym-692151"></a>

## Metasound::FMidiNoteQuantizerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 117 · function

```
const FNodeClassMetadata & Metasound::FMidiNoteQuantizerOperator::GetNodeInfo()
```

Границы Ctags · строки 117–139

```
119 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("MIDI Note Quantizer"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_MIDI_Note_Quantizer_NodeDisplayName", "MIDI Note Quantizer"); Info.Description = METASOUND_LOCTEXT("MidiNoteQuantizer_NodeDescription", "Quantizes a MIDI note to the nearset note that matches provided criteria"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Music); Info.Keywords.Add(METASOUND_LOCTEXT("QuantizerPitchKeyword", "Pitch")); return Info; };
136 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
138 Возвращает Info
```

<a id="sym-692152"></a>

## Metasound::FMidiNoteQuantizerOperator::GetNodeInfo::__anon17542f5e0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 120 · function

```
FNodeClassMetadata Metasound::FMidiNoteQuantizerOperator::GetNodeInfo::__anon17542f5e0102()
```

Лямбда AST · строки 120–134

```
119 Захват лямбды — []
121 Объявляет — FNodeClassMetadata Info;
122 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("MIDI Note Quantizer"), StandardNodes::AudioVariant }
123 Записывает в Info.MajorVersion значение 1
124 Записывает в Info.MinorVersion значение 0
125 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_MIDI_Note_Quantizer_NodeDisplayName", "MIDI Note Quantizer")
126 Записывает в Info.Description значение METASOUND_LOCTEXT("MidiNoteQuantizer_NodeDescription", "Quantizes a MIDI note to the nearset note that matches provided criteria")
127 Записывает в Info.Author значение PluginAuthor
128 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
129 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
130 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Music)
131 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("QuantizerPitchKeyword", "Pitch"))
133 Возвращает Info
```

<a id="sym-692153"></a>

## Metasound::FMidiNoteQuantizerOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 142 · function

```
FVertexInterface Metasound::FMidiNoteQuantizerOperator::DeclareVertexInterface()
```

AST · строки 142–157

```
144 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamNoteIn), 60.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamRootNote), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamScaleRange), 12.0f), TInputDataVertex<ScaleDegreeArrayType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamScaleDegrees)) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamNoteOutput)) ) );
156 Возвращает Interface
```

<a id="sym-692154"></a>

## Metasound::FMidiNoteQuantizerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 160 · function

```
TUniquePtr<IOperator> Metasound::FMidiNoteQuantizerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 160–177

```
162 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
165 Объявляет — FFloatReadRef MidiNoteIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamNoteIn), InParams.OperatorSettings);
166 Объявляет — FFloatReadRef RootNoteIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamRootNote), InParams.OperatorSettings);
167 Объявляет — FArrayScaleDegreeReadRef InScaleArray = InputData.GetOrCreateDefaultDataReadReference<ScaleDegreeArrayType>(METASOUND_GET_PARAM_NAME(ParamScaleDegrees), InParams.OperatorSettings);
168 Объявляет — FFloatReadRef ScaleRangeIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(ParamScaleRange), InParams.OperatorSettings);
170 Возвращает MakeUnique <FMidiNoteQuantizerOperator>( InParams , MidiNoteIn , RootNoteIn , InScaleArray , ScaleRangeIn )
```

<a id="sym-692155"></a>

## Metasound::FMidiNoteQuantizerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 179 · function

```
void Metasound::FMidiNoteQuantizerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 179–185

```
181 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamNoteIn), MidiNoteIn)
182 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamRootNote), RootNote)
183 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamScaleRange), ScaleRange)
184 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamScaleDegrees), Scale)
```

<a id="sym-692156"></a>

## Metasound::FMidiNoteQuantizerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 187 · function

```
void Metasound::FMidiNoteQuantizerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 187–190

```
189 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamNoteOutput), MidiNoteOut)
```

<a id="sym-692157"></a>

## Metasound::FMidiNoteQuantizerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 192 · function

```
void Metasound::FMidiNoteQuantizerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 192–209

```
194 Записывает в PreviousNoteIn значение FMath::Clamp(*MidiNoteIn, MinNote, MaxNote)
195 Записывает в PreviousRoot значение FMath::Clamp(*RootNote, MinRoot, MaxRoot)
196 Записывает в PreviousScale значение *Scale
197 Записывает в PreviousScaleRange значение FMath::Max(*ScaleRange, 1.0f)
199 Если (PreviousScale.IsEmpty())
201   Записывает в PreviousNoteOut значение PreviousNoteIn
203 Иначе
205   Вызывает PreviousScale.Sort()
206   Записывает в PreviousNoteOut значение Audio::FMidiNoteQuantizer::QuantizeMidiNote(PreviousNoteIn, PreviousRoot, PreviousScale, PreviousScaleRange)
208 Записывает в *MidiNoteOut значение PreviousNoteOut
```

<a id="sym-692158"></a>

## Metasound::FMidiNoteQuantizerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 211 · function

```
void Metasound::FMidiNoteQuantizerOperator::Execute()
```

AST · строки 211–241

```
213 Если ((*Scale).IsEmpty())
215   Записывает в *MidiNoteOut значение *MidiNoteIn
216   Завершает вызов без значения
220 Объявляет — const float CurrentNote = FMath::Clamp(*MidiNoteIn, MinNote, MaxNote);
221 Объявляет — const float CurrentRoot = FMath::Clamp(*RootNote, MinRoot, MaxRoot);
222 Объявляет — const float CurrentScaleRange = FMath::Max(*ScaleRange, 1.0f);
222 Операция — ;
223 Если (!FMath::IsNearlyEqual(PreviousNoteIn, CurrentNote) || !FMath::IsNearlyEqual(PreviousRoot, CurrentRoot) || PreviousScale != *Scale || !FMath::IsNearlyEqual(PreviousScaleRange, CurrentScaleRange) )
230   Записывает в PreviousNoteIn значение CurrentNote
231   Записывает в PreviousRoot значение CurrentRoot
232   Записывает в PreviousScale значение *Scale
233   Записывает в PreviousScaleRange значение CurrentScaleRange
235   Вызывает PreviousScale.Sort()
236   Записывает в PreviousNoteOut значение Audio::FMidiNoteQuantizer::QuantizeMidiNote(PreviousNoteIn, PreviousRoot, PreviousScale, PreviousScaleRange)
240 Записывает в *MidiNoteOut значение PreviousNoteOut
```

<a id="sym-692159"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiNoteQuantizerNode.cpp, строка 252 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FMidiNoteQuantizerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692160"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::FMusicalScaleToNoteArrayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 91 · prototype

```
Metasound::FMusicalScaleToNoteArrayOperator::FMusicalScaleToNoteArrayOperator(const FBuildOperatorParams & InParams,const FEnumMusicalScaleReadRef & InScale,const FBoolReadRef & InChordTonesOnly)
```

[Разбор связанной реализации](symbols-0693.md#sym-692168)

Комментарий исходника

```
ctor
```

<a id="sym-692161"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 98 · prototype

```
const FNodeClassMetadata & Metasound::FMusicalScaleToNoteArrayOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692169)

Комментарий исходника

```
node interface
```

<a id="sym-692162"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 99 · prototype

```
FVertexInterface Metasound::FMusicalScaleToNoteArrayOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692171)

<a id="sym-692163"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 100 · prototype

```
TUniquePtr<IOperator> Metasound::FMusicalScaleToNoteArrayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692172)

<a id="sym-692164"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 101 · prototype

```
void Metasound::FMusicalScaleToNoteArrayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692173)

<a id="sym-692165"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 102 · prototype

```
void Metasound::FMusicalScaleToNoteArrayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692174)

<a id="sym-692166"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 103 · prototype

```
void Metasound::FMusicalScaleToNoteArrayOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692175)

<a id="sym-692167"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 104 · prototype

```
void Metasound::FMusicalScaleToNoteArrayOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692176)

<a id="sym-692168"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::FMusicalScaleToNoteArrayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 126 · function

```
Metasound::FMusicalScaleToNoteArrayOperator::FMusicalScaleToNoteArrayOperator(const FBuildOperatorParams & InParams,const FEnumMusicalScaleReadRef & InScale,const FBoolReadRef & InChordTonesOnly)
```

AST · строки 126–137

```
131 Инициализирует — : Scale(InScale) , bChordTonesOnly(InChordTonesOnly) , ScaleArrayOutput(FArrayScaleDegreeWriteRef::CreateNew())
136 Вызывает Reset(InParams)
```

<a id="sym-692169"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 140 · function

```
const FNodeClassMetadata & Metasound::FMusicalScaleToNoteArrayOperator::GetNodeInfo()
```

Границы Ctags · строки 140–163

```
142 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Musical Scale To Note Array"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_ScaleToNoteArray_NodeDisplayName", "Scale to Note Array"); Info.Description = METASOUND_LOCTEXT("MusicalScaleToNoteArray_NodeDescription", "Returns an array represeting the selected scale"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Music); Info.Keywords.Add(METASOUND_LOCTEXT("ScaleToArrayPitchKeyword", "Pitch")); Info.Keywords.Add(METASOUND_LOCTEXT("ScaleToArrayMIDIKeyword", "MIDI")); return Info; };
160 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
162 Возвращает Info
```

<a id="sym-692170"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::GetNodeInfo::__anond1e35bef0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 143 · function

```
FNodeClassMetadata Metasound::FMusicalScaleToNoteArrayOperator::GetNodeInfo::__anond1e35bef0102()
```

Лямбда AST · строки 143–158

```
142 Захват лямбды — []
144 Объявляет — FNodeClassMetadata Info;
145 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Musical Scale To Note Array"), StandardNodes::AudioVariant }
146 Записывает в Info.MajorVersion значение 1
147 Записывает в Info.MinorVersion значение 0
148 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_ScaleToNoteArray_NodeDisplayName", "Scale to Note Array")
149 Записывает в Info.Description значение METASOUND_LOCTEXT("MusicalScaleToNoteArray_NodeDescription", "Returns an array represeting the selected scale")
150 Записывает в Info.Author значение PluginAuthor
151 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
152 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
153 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Music)
154 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("ScaleToArrayPitchKeyword", "Pitch"))
155 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("ScaleToArrayMIDIKeyword", "MIDI"))
157 Возвращает Info
```

<a id="sym-692171"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 166 · function

```
FVertexInterface Metasound::FMusicalScaleToNoteArrayOperator::DeclareVertexInterface()
```

AST · строки 166–179

```
168 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FEnumEMusicalScale>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamScaleDegreesPreset), (int32)Audio::EMusicalScale::Scale::Major), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamChordTonesOnly), false) ), FOutputVertexInterface( TOutputDataVertex<ScaleDegreeArrayType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamNoteArrayOutput)) ) );
178 Возвращает Interface
```

<a id="sym-692172"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 182 · function

```
TUniquePtr<IOperator> Metasound::FMusicalScaleToNoteArrayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 182–195

```
184 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
187 Объявляет — FEnumMusicalScaleReadRef Scale = InputData.GetOrCreateDefaultDataReadReference<FEnumEMusicalScale>(METASOUND_GET_PARAM_NAME(ParamScaleDegreesPreset), InParams.OperatorSettings);
188 Объявляет — FBoolReadRef ChordTonesOnly = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(ParamChordTonesOnly), InParams.OperatorSettings);
190 Возвращает MakeUnique <FMusicalScaleToNoteArrayOperator>( InParams , Scale , ChordTonesOnly )
```

<a id="sym-692173"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 197 · function

```
void Metasound::FMusicalScaleToNoteArrayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 197–201

```
199 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamScaleDegreesPreset), Scale)
200 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamChordTonesOnly), bChordTonesOnly)
```

<a id="sym-692174"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 203 · function

```
void Metasound::FMusicalScaleToNoteArrayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 203–206

```
205 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamNoteArrayOutput), ScaleArrayOutput)
```

<a id="sym-692175"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 208 · function

```
void Metasound::FMusicalScaleToNoteArrayOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 208–214

```
210 Записывает в PreviousScale значение *Scale
211 Записывает в bPreviousChordTones значение *bChordTonesOnly
213 Записывает в *ScaleArrayOutput значение Audio::FMidiNoteQuantizer::ScaleDegreeSetMap[PreviousScale].GetScaleDegreeSet(bPreviousChordTones)
```

<a id="sym-692176"></a>

## Metasound::FMusicalScaleToNoteArrayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 216 · function

```
void Metasound::FMusicalScaleToNoteArrayOperator::Execute()
```

AST · строки 216–227

```
219 Если ((PreviousScale != *Scale) || (bPreviousChordTones != *bChordTonesOnly))
222   Записывает в PreviousScale значение *Scale
223   Записывает в bPreviousChordTones значение *bChordTonesOnly
225   Записывает в *ScaleArrayOutput значение Audio::FMidiNoteQuantizer::ScaleDegreeSetMap[PreviousScale].GetScaleDegreeSet(bPreviousChordTones)
```

<a id="sym-692177"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMidiScaleToArrayNode.cpp, строка 238 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FMusicalScaleToNoteArrayNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692178"></a>

## Metasound::MetasoundMinNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 27 · function

```
FNodeClassMetadata Metasound::MetasoundMinNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 27–45

```
29 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "Min", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Math }, { }, FNodeDisplayStyle() };
44 Возвращает Metadata
```

<a id="sym-692179"></a>

## Metasound::MetasoundMinNodePrivate::TMin::GetMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 56 · function

```
void Metasound::MetasoundMinNodePrivate::TMin::GetMin(int32 InA,int32 InB,int32 & OutMin)
```

AST · строки 56–59

```
58 Записывает в OutMin значение FMath::Min(InA, InB)
```

<a id="sym-692180"></a>

## Metasound::MetasoundMinNodePrivate::TMin::CreateInRefA

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 61 · function

```
TDataReadReference<int32> Metasound::MetasoundMinNodePrivate::TMin::CreateInRefA(const FBuildOperatorParams & InParams)
```

AST · строки 61–66

```
63 Объявляет — using namespace MinVertexNames;
64 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
65 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputAValue), InParams.OperatorSettings)
```

<a id="sym-692181"></a>

## Metasound::MetasoundMinNodePrivate::TMin::CreateInRefB

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 68 · function

```
TDataReadReference<int32> Metasound::MetasoundMinNodePrivate::TMin::CreateInRefB(const FBuildOperatorParams & InParams)
```

AST · строки 68–73

```
70 Объявляет — using namespace MinVertexNames;
71 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
72 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputBValue), InParams.OperatorSettings)
```

<a id="sym-692182"></a>

## Metasound::MetasoundMinNodePrivate::TMin::GetMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 80 · function

```
void Metasound::MetasoundMinNodePrivate::TMin::GetMin(float InA,float InB,float & OutMin)
```

AST · строки 80–83

```
82 Записывает в OutMin значение FMath::Min(InA, InB)
```

<a id="sym-692183"></a>

## Metasound::MetasoundMinNodePrivate::TMin::CreateInRefA

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 85 · function

```
TDataReadReference<float> Metasound::MetasoundMinNodePrivate::TMin::CreateInRefA(const FBuildOperatorParams & InParams)
```

AST · строки 85–90

```
87 Объявляет — using namespace MinVertexNames;
88 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
89 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputAValue), InParams.OperatorSettings)
```

<a id="sym-692184"></a>

## Metasound::MetasoundMinNodePrivate::TMin::CreateInRefB

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 92 · function

```
TDataReadReference<float> Metasound::MetasoundMinNodePrivate::TMin::CreateInRefB(const FBuildOperatorParams & InParams)
```

AST · строки 92–97

```
94 Объявляет — using namespace MinVertexNames;
95 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
96 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputBValue), InParams.OperatorSettings)
```

<a id="sym-692185"></a>

## Metasound::MetasoundMinNodePrivate::TMin::GetMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 104 · function

```
void Metasound::MetasoundMinNodePrivate::TMin::GetMin(const FAudioBuffer & InA,const FAudioBuffer & InB,FAudioBuffer & OutMax)
```

AST · строки 104–113

```
106 Объявляет — float* OutMaxBufferPtr = OutMax.GetData();
107 Объявляет — const float* APtr = InA.GetData();
108 Объявляет — const float* BPtr = InB.GetData();
109 Цикл — for (int32 i = 0; i < InA.Num(); ++i)
111   Записывает в OutMaxBufferPtr[i] значение FMath::Min(APtr[i], BPtr[i])
```

<a id="sym-692186"></a>

## Metasound::MetasoundMinNodePrivate::TMin::CreateInRefA

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 115 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundMinNodePrivate::TMin::CreateInRefA(const FBuildOperatorParams & InParams)
```

AST · строки 115–120

```
117 Объявляет — using namespace MinVertexNames;
118 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
119 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAValue), InParams.OperatorSettings)
```

<a id="sym-692187"></a>

## Metasound::MetasoundMinNodePrivate::TMin::CreateInRefB

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 122 · function

```
TDataReadReference<FAudioBuffer> Metasound::MetasoundMinNodePrivate::TMin::CreateInRefB(const FBuildOperatorParams & InParams)
```

AST · строки 122–127

```
124 Объявляет — using namespace MinVertexNames;
125 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
126 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputBValue), InParams.OperatorSettings)
```

<a id="sym-692188"></a>

## Metasound::TMinNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 136 · function

```
const FVertexInterface & Metasound::TMinNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 136–152

```
138 Объявляет — using namespace MinVertexNames;
139 Объявляет — using namespace MetasoundMinNodePrivate;
141 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAValue)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputBValue)) ), FOutputVertexInterface( TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
151 Возвращает DefaultInterface
```

<a id="sym-692189"></a>

## Metasound::TMinNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 154 · function

```
const FNodeClassMetadata & Metasound::TMinNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 154–169

```
156 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = TEXT("Min"); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("MinDisplayNamePattern", "Min ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("MinDesc", "Returns the min of A and B."); const FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundMinNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
167 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
168 Возвращает Metadata
```

<a id="sym-692190"></a>

## Metasound::TMinNodeOperator::GetNodeInfo::__anon1710e8a60102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 157 · function

```
FNodeClassMetadata Metasound::TMinNodeOperator::GetNodeInfo::__anon1710e8a60102()
```

Лямбда AST · строки 157–165

```
156 Захват лямбды — []
158 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
159 Объявляет — const FName OperatorName = TEXT("Min");
160 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("MinDisplayNamePattern", "Min ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
161 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("MinDesc", "Returns the min of A and B.");
162 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
164 Возвращает MetasoundMinNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692191"></a>

## Metasound::TMinNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 171 · function

```
TUniquePtr<IOperator> Metasound::TMinNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 171–177

```
173 Объявляет — TDataReadReference<ValueType> InputA = MetasoundMinNodePrivate::TMin<ValueType>::CreateInRefA(InParams);
174 Объявляет — TDataReadReference<ValueType> InputB = MetasoundMinNodePrivate::TMin<ValueType>::CreateInRefB(InParams);
176 Возвращает MakeUnique<TMinNodeOperator<ValueType>>(InParams.OperatorSettings, InputA, InputB)
```

<a id="sym-692192"></a>

## Metasound::TMinNodeOperator::TMinNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 180 · function

```
Metasound::TMinNodeOperator::TMinNodeOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InInputA,const TDataReadReference<ValueType> & InInputB)
```

AST · строки 180–188

```
183 Инициализирует — : InputA(InInputA) , InputB(InInputB) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings))
187 Вызывает GetMin()
```

<a id="sym-692193"></a>

## Metasound::TMinNodeOperator::~TMinNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 190 · prototype

```
Metasound::TMinNodeOperator::~TMinNodeOperator()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692194"></a>

## Metasound::TMinNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 192 · function

```
void Metasound::TMinNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 192–198

```
194 Объявляет — using namespace MinVertexNames;
196 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAValue), InputA)
197 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputBValue), InputB)
```

<a id="sym-692195"></a>

## Metasound::TMinNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 200 · function

```
void Metasound::TMinNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 200–205

```
202 Объявляет — using namespace MinVertexNames;
204 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-692196"></a>

## Metasound::TMinNodeOperator::GetMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 207 · function

```
void Metasound::TMinNodeOperator::GetMin()
```

AST · строки 207–212

```
209 Объявляет — using namespace MetasoundMinNodePrivate;
211 Вызывает TMin<ValueType>::GetMin(*InputA, *InputB, *OutputValue)
```

<a id="sym-692197"></a>

## Metasound::TMinNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 214 · function

```
void Metasound::TMinNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление GetMin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает GetMin()
```

<a id="sym-692198"></a>

## Metasound::TMinNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMinNode.cpp, строка 219 · function

```
void Metasound::TMinNodeOperator::Execute()
```

Передаёт управление GetMin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает GetMin()
```

<a id="sym-692199"></a>

## Metasound::TAudioMixerNodeOperator::TAudioMixerNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 27 · function

```
Metasound::TAudioMixerNodeOperator::TAudioMixerNodeOperator(const FBuildOperatorParams & InParams,const TArray<TOptional<FAudioBufferReadRef>> & InInputBuffers,const TArray<FFloatReadRef> & InGainValues)
```

AST · строки 27–42

```
28 Инициализирует — : Gains(InGainValues) , Inputs (InInputBuffers)
32 Цикл — for (uint32 Index = 0; Index < NumChannels; ++Index)
34   Вызывает Outputs.Add(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
38 Вызывает PrevGains.Reset()
39 Вызывает PrevGains.AddUninitialized(NumInputs)
41 Вызывает Reset(InParams)
```

<a id="sym-692200"></a>

## Metasound::TAudioMixerNodeOperator::~TAudioMixerNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 45 · prototype

```
Metasound::TAudioMixerNodeOperator::~TAudioMixerNodeOperator()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692201"></a>

## Metasound::TAudioMixerNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 47 · function

```
const FVertexInterface & Metasound::TAudioMixerNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 47–106

```
49 Объявляет — auto CreateDefaultInterface = []()-> FVertexInterface { // inputs FInputVertexInterface InputInterface; for (uint32 InputIndex = 0; InputIndex < NumInputs; ++InputIndex) { // audio channels for (uint32 ChanIndex = 0; ChanIndex < NumChannels; ++ChanIndex) { #if WITH_EDITOR const FDataVertexMetadata AudioInputMetadata { GetAudioInputDescription(InputIndex, ChanIndex), GetAudioInputDisplayName(InputIndex, ChanIndex) }; #else const FDataVertexMetadata AudioInputMetadata; #endif // WITH_EDITOR InputInterface.Add(TInputDataVertex<FAudioBuffer>(GetAudioInputName(InputIndex, ChanIndex), AudioInputMetadata)); } // gain scalar #if WITH_EDITOR FDataVertexMetadata GainPinMetaData { GetGainInputDescription(InputIndex), GetGainInputDisplayName(InputIndex) }; #else FDataVertexMetadata GainPinMetaData; #endif // WITH_EDITOR TInputDataVertex<float>GainVertexModel(GainInputNames[InputIndex], GainPinMetaData, 1.0f); InputInterface.Add(GainVertexModel); } // outputs FOutputVertexInterface OutputInterface; for (uint32 i = 0; i < NumChannels; ++i) { #if WITH_EDITOR const FDataVertexMetadata AudioOutputMetadata { GetAudioOutputDescription(i), GetAudioOutputDisplayName(i) }; #else const FDataVertexMetadata AudioOutputMetadata; #endif // WITH_EDITOR OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(AudioOutputNames[i], AudioOutputMetadata)); } return FVertexInterface(InputInterface, OutputInterface); };
104 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
105 Возвращает DefaultInterface
```

<a id="sym-692202"></a>

## Metasound::TAudioMixerNodeOperator::GetDefaultInterface::__anon410999670102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 50 · function

```
FVertexInterface Metasound::TAudioMixerNodeOperator::GetDefaultInterface::__anon410999670102()
```

Лямбда AST · строки 50–102

```
49 Захват лямбды — []
52 Объявляет — FInputVertexInterface InputInterface;
53 Цикл — for (uint32 InputIndex = 0; InputIndex < NumInputs; ++InputIndex)
56   Цикл — for (uint32 ChanIndex = 0; ChanIndex < NumChannels; ++ChanIndex)
58     Ветка препроцессора — #if WITH_EDITOR
59       Объявляет — const FDataVertexMetadata AudioInputMetadata { GetAudioInputDescription(InputIndex, ChanIndex), GetAudioInputDisplayName(InputIndex, ChanIndex) };
64       Ветка препроцессора — #else
65         Объявляет — const FDataVertexMetadata AudioInputMetadata;
67     Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(GetAudioInputName(InputIndex, ChanIndex), AudioInputMetadata))
71   Ветка препроцессора — #if WITH_EDITOR
72     Объявляет — FDataVertexMetadata GainPinMetaData { GetGainInputDescription(InputIndex), GetGainInputDisplayName(InputIndex) };
77     Ветка препроцессора — #else
78       Объявляет — FDataVertexMetadata GainPinMetaData;
80   Объявляет — TInputDataVertex<float>GainVertexModel(GainInputNames[InputIndex], GainPinMetaData, 1.0f);
82   Вызывает InputInterface.Add(GainVertexModel)
86 Объявляет — FOutputVertexInterface OutputInterface;
87 Цикл — for (uint32 i = 0; i < NumChannels; ++i)
89   Ветка препроцессора — #if WITH_EDITOR
90     Объявляет — const FDataVertexMetadata AudioOutputMetadata { GetAudioOutputDescription(i), GetAudioOutputDisplayName(i) };
95     Ветка препроцессора — #else
96       Объявляет — const FDataVertexMetadata AudioOutputMetadata;
98   Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(AudioOutputNames[i], AudioOutputMetadata))
101 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692203"></a>

## Metasound::TAudioMixerNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 108 · function

```
const FNodeClassMetadata & Metasound::TAudioMixerNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 108–146

```
111 Объявляет — auto CreateNodeClassMetadataMono = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Audio Mixer (Mono, %d)"), NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("MonoMixer", "Mono Mixer ({0})", NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("MixerDescription1", "Will scale input channels by their corresponding gain value and sum them together."); FVertexInterface NodeInterface = GetDefaultInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
122 Объявляет — auto CreateNodeClassMetadataStereo = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Audio Mixer (Stereo, %d)"), NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("StereoMixer", "Stereo Mixer ({0})", NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("MixerDescription2", "Will scale input channels by their corresponding gain value and sum them together."); FVertexInterface NodeInterface = GetDefaultInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
133 Объявляет — auto CreateNodeClassMetadataMultiChan = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Audio Mixer (%d-Channel, %d)"), NumChannels, NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("NChannelMixer", "{0}-channel Mixer ({1})", NumChannels, NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("MixerDescription3", "Will scale input audio by their corresponding gain value and sum them together."); FVertexInterface NodeInterface = GetDefaultInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
143 Объявляет — static const FNodeClassMetadata Metadata = (NumChannels == 1)? CreateNodeClassMetadataMono() : (NumChannels == 2)? CreateNodeClassMetadataStereo() : CreateNodeClassMetadataMultiChan();
145 Возвращает Metadata
```

<a id="sym-692204"></a>

## Metasound::TAudioMixerNodeOperator::GetNodeInfo::__anon410999670202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 112 · function

```
FNodeClassMetadata Metasound::TAudioMixerNodeOperator::GetNodeInfo::__anon410999670202()
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — []
113 Объявляет — FName OperatorName = *FString::Printf(TEXT("Audio Mixer (Mono, %d)"), NumInputs);
114 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("MonoMixer", "Mono Mixer ({0})", NumInputs);
115 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("MixerDescription1", "Will scale input channels by their corresponding gain value and sum them together.");
116 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
118 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692205"></a>

## Metasound::TAudioMixerNodeOperator::GetNodeInfo::__anon410999670302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 123 · function

```
FNodeClassMetadata Metasound::TAudioMixerNodeOperator::GetNodeInfo::__anon410999670302()
```

Лямбда AST · строки 123–130

```
122 Захват лямбды — []
124 Объявляет — FName OperatorName = *FString::Printf(TEXT("Audio Mixer (Stereo, %d)"), NumInputs);
125 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("StereoMixer", "Stereo Mixer ({0})", NumInputs);
126 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("MixerDescription2", "Will scale input channels by their corresponding gain value and sum them together.");
127 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
129 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692206"></a>

## Metasound::TAudioMixerNodeOperator::GetNodeInfo::__anon410999670402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 134 · function

```
FNodeClassMetadata Metasound::TAudioMixerNodeOperator::GetNodeInfo::__anon410999670402()
```

Лямбда AST · строки 134–141

```
133 Захват лямбды — []
135 Объявляет — FName OperatorName = *FString::Printf(TEXT("Audio Mixer (%d-Channel, %d)"), NumChannels, NumInputs);
136 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("NChannelMixer", "{0}-channel Mixer ({1})", NumChannels, NumInputs);
137 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("MixerDescription3", "Will scale input audio by their corresponding gain value and sum them together.");
138 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
140 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692207"></a>

## Metasound::TAudioMixerNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 148 · function

```
TUniquePtr<IOperator> Metasound::TAudioMixerNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 148–174

```
150 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
152 Объявляет — TArray<TOptional<FAudioBufferReadRef>> InputBuffers;
153 Объявляет — TArray<FFloatReadRef> InputGains;
155 Цикл — for (uint32 InputIndex = 0; InputIndex < NumInputs; ++InputIndex)
157   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
159     Объявляет — const FVertexName& AudioInputName = GetAudioInputName(InputIndex, ChannelIndex);
160     Если (InputData.IsVertexBound(AudioInputName))
162       Вызывает InputBuffers.Add(InputData.GetDataReadReference<FAudioBuffer>(AudioInputName))
164     Иначе
166       Вызывает InputBuffers.AddDefaulted()
170   Вызывает InputGains.Add(InputData.GetOrCreateDefaultDataReadReference<float>(GainInputNames[InputIndex], InParams.OperatorSettings))
173 Возвращает MakeUnique<TAudioMixerNodeOperator<NumInputs, NumChannels>>(InParams, MoveTemp(InputBuffers), MoveTemp(InputGains))
```

<a id="sym-692208"></a>

## Metasound::TAudioMixerNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 176 · function

```
void Metasound::TAudioMixerNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 176–196

```
178 Цикл — for (uint32 InputIndex = 0; InputIndex < NumInputs; ++InputIndex)
180   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
182     Объявляет — const FVertexName& AudioInputName = GetAudioInputName(InputIndex, ChannelIndex);
183     Объявляет — int32 InputBufferIndex = InputIndex * NumChannels + ChannelIndex;
184     Если (FAudioBufferReadRef* InputPtr = Inputs[InputBufferIndex].GetPtrOrNull())
186       Вызывает InOutVertexData.BindReadVertex(AudioInputName, *InputPtr)
188     Иначе
188       Если (InOutVertexData.IsVertexBound(AudioInputName))
190         Записывает в Inputs[InputBufferIndex] значение InOutVertexData.GetDataReadReference<FAudioBuffer>(AudioInputName)
194   Вызывает InOutVertexData.BindReadVertex(GainInputNames[InputIndex], Gains[InputIndex])
```

<a id="sym-692209"></a>

## Metasound::TAudioMixerNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 198 · function

```
void Metasound::TAudioMixerNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 198–204

```
200 Цикл — for (uint32 i = 0; i < NumChannels; ++i)
202   Вызывает InOutVertexData.BindReadVertex(AudioOutputNames[i], Outputs[i])
```

<a id="sym-692210"></a>

## Metasound::TAudioMixerNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 206 · function

```
void Metasound::TAudioMixerNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 206–214

```
208 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
210   Записывает в PrevGains[i] значение *Gains[i]
213 Вызывает Execute()
```

<a id="sym-692211"></a>

## Metasound::TAudioMixerNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 216 · function

```
void Metasound::TAudioMixerNodeOperator::Execute()
```

AST · строки 216–258

```
219 Объявляет — float NextGain = *Gains[0];
220 Объявляет — float PrevGain = PrevGains[0];
223 Цикл — for (uint32 Idx = 0; Idx < NumChannels; ++Idx)
225   Объявляет — TArrayView<float> OutputView = *Outputs[Idx];
226   Если (const FAudioBufferReadRef *InputPtr = Inputs[Idx].GetPtrOrNull())
228     Объявляет — TArrayView<const float> InputView = **InputPtr;
229     Вызывает check(InputView.Num() == OutputView.Num())
230     Вызывает Audio::ArrayFade(InputView, PrevGain, NextGain, OutputView)
232   Иначе
234     Вызывает FMemory::Memzero(OutputView.GetData(), OutputView.Num() * sizeof(float))
238 Записывает в PrevGains[0] значение NextGain
241 Цикл — for (uint32 InputIndex = 1; InputIndex < NumInputs; ++InputIndex)
243   Записывает в NextGain значение *Gains[InputIndex]
244   Записывает в PrevGain значение PrevGains[InputIndex]
247   Цикл — for (uint32 ChanIndex = 0; ChanIndex < NumChannels; ++ChanIndex)
249     Объявляет — int32 InputBufferIndex = InputIndex * NumChannels + ChanIndex;
250     Если (const FAudioBufferReadRef* InputPtr = Inputs[InputBufferIndex].GetPtrOrNull())
252       Вызывает Audio::ArrayMixIn(**InputPtr, *Outputs[ChanIndex], PrevGain, NextGain)
256   Записывает в PrevGains[InputIndex] значение NextGain
```

<a id="sym-692212"></a>

## Metasound::TAudioMixerNodeOperator::InitializeAudioInputNames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 262 · function

```
TArray<FVertexName> Metasound::TAudioMixerNodeOperator::InitializeAudioInputNames()
```

AST · строки 262–292

```
264 Объявляет — TStringBuilder<32> InputNameStr;
265 Объявляет — TArray<FVertexName> Names;
266 Вызывает Names.AddUninitialized(NumInputs * NumChannels)
268 Цикл — for (int InputIndex = 0; InputIndex < NumInputs; ++InputIndex)
270   Цикл — for (int ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
272     Операция — InputNameStr << "In " << InputIndex
274     Если (NumChannels == 1)
277     Иначе
277       Если (NumChannels == 2)
279         Операция — InputNameStr << ' ' << ((!ChannelIndex)? 'L' : 'R')
281       Иначе
283         Операция — InputNameStr << ", " << ChannelIndex
286     Записывает в Names[InputIndex * NumChannels + ChannelIndex] значение *InputNameStr
287     Вызывает InputNameStr.Reset()
291 Возвращает Names
```

<a id="sym-692213"></a>

## Metasound::TAudioMixerNodeOperator::InitializeAudioOutputNames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 294 · function

```
TArray<FVertexName> Metasound::TAudioMixerNodeOperator::InitializeAudioOutputNames()
```

AST · строки 294–321

```
296 Объявляет — TStringBuilder<32> AudioOutNameStr;
297 Объявляет — TArray<FVertexName> Names;
298 Вызывает Names.AddUninitialized(NumChannels)
300 Цикл — for (int ChanIndex = 0; ChanIndex < NumChannels; ++ChanIndex)
302   Операция — AudioOutNameStr << "Out"
304   Если (NumChannels == 1)
307   Иначе
307     Если (NumChannels == 2)
309       Операция — AudioOutNameStr << ' ' << ((!ChanIndex)? 'L' : 'R')
311     Иначе
313       Операция — AudioOutNameStr << ' ' << ChanIndex
316   Записывает в Names[ChanIndex] значение *AudioOutNameStr
317   Вызывает AudioOutNameStr.Reset()
320 Возвращает Names
```

<a id="sym-692214"></a>

## Metasound::TAudioMixerNodeOperator::InitializeGainInputNames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 323 · function

```
TArray<FVertexName> Metasound::TAudioMixerNodeOperator::InitializeGainInputNames()
```

AST · строки 323–338

```
325 Объявляет — TStringBuilder<32> GainNameStr;
326 Объявляет — TArray<FVertexName> Names;
327 Вызывает Names.AddUninitialized(NumInputs)
329 Цикл — for (int GainIndex = 0; GainIndex < NumInputs; ++GainIndex)
331   Операция — GainNameStr << "Gain " << GainIndex
332   Записывает в Names[GainIndex] значение * GainNameStr
334   Вызывает GainNameStr.Reset()
337 Возвращает Names
```

<a id="sym-692215"></a>

## Metasound::TAudioMixerNodeOperator::GetAudioInputName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 340 · function

```
const FVertexName & Metasound::TAudioMixerNodeOperator::GetAudioInputName(uint32 InputIndex,uint32 ChannelIndex)
```

Границы Ctags · строки 340–343

```
342 Возвращает AudioInputNames[InputIndex * NumChannels + ChannelIndex]
```

<a id="sym-692216"></a>

## Metasound::TAudioMixerNodeOperator::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 356 · function

```
FNodeClassMetadata Metasound::TAudioMixerNodeOperator::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 356–374

```
358 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "AudioMixer", InOperatorName, FName() }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Mix }, { METASOUND_LOCTEXT("Metasound_AudioMixerKeyword", "Mixer") }, FNodeDisplayStyle{} };
373 Возвращает Metadata
```

<a id="sym-692217"></a>

## Metasound::TAudioMixerNodeOperator::GetAudioInputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 378 · function

```
const FText Metasound::TAudioMixerNodeOperator::GetAudioInputDescription(uint32 InputIndex,uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioMixerAudioInputDescription", "Audio Input #: {0}, Channel: {1}", InputIndex, ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioInputDescription", "Audio Input #: {0}, Channel: {1}", InputIndex, ChannelIndex)
```

<a id="sym-692218"></a>

## Metasound::TAudioMixerNodeOperator::GetAudioInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 383 · function

```
const FText Metasound::TAudioMixerNodeOperator::GetAudioInputDisplayName(uint32 InputIndex,uint32 ChannelIndex)
```

AST · строки 383–401

```
385 Если (NumChannels == 1)
387   Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioInput1In", "In {0}", InputIndex)
389 Иначе
389   Если (NumChannels == 2)
391     Если (ChannelIndex == 0)
393       Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioInput2InL", "In {0} L", InputIndex)
395     Иначе
397       Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioInput2InR", "In {0} R", InputIndex)
400 Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioInputIn", "In {0}, {0}", InputIndex, ChannelIndex)
```

<a id="sym-692219"></a>

## Metasound::TAudioMixerNodeOperator::GetGainInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 403 · function

```
const FText Metasound::TAudioMixerNodeOperator::GetGainInputDisplayName(uint32 InputIndex)
```

AST · строки 403–406

```
405 Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerGainInputDisplayName", "Gain {0} (Lin)", InputIndex)
```

<a id="sym-692220"></a>

## Metasound::TAudioMixerNodeOperator::GetGainInputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 408 · function

```
const FText Metasound::TAudioMixerNodeOperator::GetGainInputDescription(uint32 InputIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioMixerGainInputDescription", "Gain Input #: {0}", InputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerGainInputDescription", "Gain Input #: {0}", InputIndex)
```

<a id="sym-692221"></a>

## Metasound::TAudioMixerNodeOperator::GetAudioOutputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 413 · function

```
const FText Metasound::TAudioMixerNodeOperator::GetAudioOutputDisplayName(uint32 ChannelIndex)
```

AST · строки 413–431

```
415 Если (NumChannels == 1)
417   Возвращает METASOUND_LOCTEXT("AudioMixerAudioOutput1Out", "Out")
419 Иначе
419   Если (NumChannels == 2)
421     Если (ChannelIndex == 0)
423       Возвращает METASOUND_LOCTEXT("AudioMixerAudioOutput2OutL", "Out L")
425     Иначе
427       Возвращает METASOUND_LOCTEXT("AudioMixerAudioOutput2OutR", "Out R")
430 Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioOutputOut", "Out {0}", ChannelIndex)
```

<a id="sym-692222"></a>

## Metasound::TAudioMixerNodeOperator::GetAudioOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundMixerNode.cpp, строка 433 · function

```
const FText Metasound::TAudioMixerNodeOperator::GetAudioOutputDescription(uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioMixerAudioOutputDescription", "Summed output for channel: {0}", ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает METASOUND_LOCTEXT_FORMAT("AudioMixerAudioOutputDescription", "Summed output for channel: {0}", ChannelIndex)
```

<a id="sym-692223"></a>

## Metasound::FNoiseOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 49 · prototype

```
TUniquePtr<IOperator> Metasound::FNoiseOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692258)

<a id="sym-692224"></a>

## Metasound::FNoiseOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 50 · prototype

```
const FNodeClassMetadata & Metasound::FNoiseOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692252)

<a id="sym-692225"></a>

## Metasound::FNoiseOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 51 · prototype

```
FVertexInterface Metasound::FNoiseOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692251)

<a id="sym-692226"></a>

## Metasound::FNoiseOperator::FNoiseOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 53 · prototype

```
Metasound::FNoiseOperator::FNoiseOperator(const FOperatorSettings & InSettings,FInt32ReadRef && InSeedReadRef,FEnumNoiseTypeReadRef && InNoiseTypeReadRef)
```

[Разбор связанной реализации](symbols-0693.md#sym-692248)

<a id="sym-692227"></a>

## Metasound::FNoiseOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 54 · prototype

```
void Metasound::FNoiseOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692249)

<a id="sym-692228"></a>

## Metasound::FNoiseOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 55 · prototype

```
void Metasound::FNoiseOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692250)

<a id="sym-692229"></a>

## Metasound::FNoiseOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 57 · function

```
IOperator::FPostExecuteFunction Metasound::FNoiseOperator::GetPostExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-692230"></a>

## Metasound::FNoiseOperator::MakeGenerator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 66 · function

```
T Metasound::FNoiseOperator::MakeGenerator(int32 InSeed)
```

AST · строки 66–77

```
69 Если (InSeed == DefaultSeed)
71   Возвращает T{}
73 Иначе
75   Возвращает T{ InSeed }
```

<a id="sym-692231"></a>

## Metasound::FNoiseOperator::ResetNoiseOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 80 · function

```
void Metasound::FNoiseOperator::ResetNoiseOperator(T & InOutGenerator)
```

AST · строки 80–84

```
82 Записывает в InOutGenerator значение MakeGenerator<T>(*Seed)
83 Записывает в OldSeed значение *Seed
```

<a id="sym-692232"></a>

## Metasound::FNoiseOperator::CheckAndReseed

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 87 · function

```
void Metasound::FNoiseOperator::CheckAndReseed(T & InOutGenerator)
```

AST · строки 87–96

```
90 Объявляет — int32 NewSeed = *Seed;
91 Если (OldSeed != NewSeed)
93   Записывает в InOutGenerator значение MakeGenerator<T>(NewSeed)
94   Записывает в OldSeed значение NewSeed
```

<a id="sym-692233"></a>

## Metasound::FNoiseOperator::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 99 · function

```
void Metasound::FNoiseOperator::Generate(T & InGenerator)
```

AST · строки 99–106

```
101 Объявляет — float* WritePtr = Out->GetData();
102 Цикл — for (int32 i = Out->Num(); i > 0; --i)
104   Записывает в *WritePtr++ значение InGenerator.Generate()
```

<a id="sym-692234"></a>

## Metasound::FNoiseOperator_White::FNoiseOperator_White

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 113 · function

```
Metasound::FNoiseOperator_White::FNoiseOperator_White(const FOperatorSettings & InSettings,FInt32ReadRef && InSeed,FEnumNoiseTypeReadRef && InNoiseTypeReadRef)
```

AST · строки 113–116

```
114 Инициализирует — : FNoiseOperator{ InSettings, MoveTemp(InSeed), MoveTemp(InNoiseTypeReadRef) } , Generator{ MakeGenerator<Audio::FWhiteNoise>(*Seed) }
116 Пустое тело функции.
```

<a id="sym-692235"></a>

## Metasound::FNoiseOperator_White::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 118 · function

```
void Metasound::FNoiseOperator_White::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 118–122

```
120 Вызывает ResetNoiseOperator(Generator)
121 Вызывает Out->Zero()
```

<a id="sym-692236"></a>

## Metasound::FNoiseOperator_White::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 124 · function

```
void Metasound::FNoiseOperator_White::Execute()
```

AST · строки 124–131

```
127 Вызывает CheckAndReseed(Generator)
130 Вызывает Generate(Generator)
```

<a id="sym-692237"></a>

## Metasound::FNoiseOperator_White::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 133 · function

```
FResetFunction Metasound::FNoiseOperator_White::GetResetFunction()
```

Применяет унарный оператор & к FNoiseOperator_White::ResetFunction и возвращает результат.

AST · строки 133–133

```
133 Возвращает &FNoiseOperator_White::ResetFunction
```

<a id="sym-692238"></a>

## Metasound::FNoiseOperator_White::ResetFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 134 · function

```
void Metasound::FNoiseOperator_White::ResetFunction(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 134–134

```
134 Вызывает static_cast<FNoiseOperator_White*>(InOperator)->Reset(InParams)
```

<a id="sym-692239"></a>

## Metasound::FNoiseOperator_White::ExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 136 · function

```
void Metasound::FNoiseOperator_White::ExecuteFunction(IOperator * InOperator)
```

AST · строки 136–136

```
136 Вызывает static_cast<FNoiseOperator_White*>(InOperator)->Execute()
```

<a id="sym-692240"></a>

## Metasound::FNoiseOperator_White::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 137 · function

```
FExecuteFunction Metasound::FNoiseOperator_White::GetExecuteFunction()
```

Применяет унарный оператор & к FNoiseOperator_White::ExecuteFunction и возвращает результат.

AST · строки 137–137

```
137 Возвращает &FNoiseOperator_White::ExecuteFunction
```

<a id="sym-692241"></a>

## Metasound::FNoiseOperator_Pink::FNoiseOperator_Pink

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 146 · function

```
Metasound::FNoiseOperator_Pink::FNoiseOperator_Pink(const FOperatorSettings & InSettings,FInt32ReadRef && InSeed,FEnumNoiseTypeReadRef && InNoiseTypeReadRef)
```

AST · строки 146–149

```
147 Инициализирует — : FNoiseOperator{ InSettings, MoveTemp(InSeed), MoveTemp(InNoiseTypeReadRef) } , Generator{ MakeGenerator<Audio::FPinkNoise>(*Seed) }
149 Пустое тело функции.
```

<a id="sym-692242"></a>

## Metasound::FNoiseOperator_Pink::ExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 151 · function

```
void Metasound::FNoiseOperator_Pink::ExecuteFunction(IOperator * InOperator)
```

AST · строки 151–151

```
151 Вызывает static_cast<FNoiseOperator_Pink*>(InOperator)->Execute()
```

<a id="sym-692243"></a>

## Metasound::FNoiseOperator_Pink::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 152 · function

```
FExecuteFunction Metasound::FNoiseOperator_Pink::GetExecuteFunction()
```

Применяет унарный оператор & к FNoiseOperator_Pink::ExecuteFunction и возвращает результат.

AST · строки 152–152

```
152 Возвращает &FNoiseOperator_Pink::ExecuteFunction
```

<a id="sym-692244"></a>

## Metasound::FNoiseOperator_Pink::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 154 · function

```
FResetFunction Metasound::FNoiseOperator_Pink::GetResetFunction()
```

Применяет унарный оператор & к FNoiseOperator_Pink::ResetFunction и возвращает результат.

AST · строки 154–154

```
154 Возвращает &FNoiseOperator_Pink::ResetFunction
```

<a id="sym-692245"></a>

## Metasound::FNoiseOperator_Pink::ResetFunction

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 155 · function

```
void Metasound::FNoiseOperator_Pink::ResetFunction(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 155–155

```
155 Вызывает static_cast<FNoiseOperator_Pink*>(InOperator)->Reset(InParams)
```

<a id="sym-692246"></a>

## Metasound::FNoiseOperator_Pink::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 157 · function

```
void Metasound::FNoiseOperator_Pink::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 157–161

```
159 Вызывает ResetNoiseOperator(Generator)
160 Вызывает Out->Zero()
```

<a id="sym-692247"></a>

## Metasound::FNoiseOperator_Pink::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 163 · function

```
void Metasound::FNoiseOperator_Pink::Execute()
```

AST · строки 163–170

```
166 Вызывает CheckAndReseed(Generator)
169 Вызывает Generate(Generator)
```

<a id="sym-692248"></a>

## Metasound::FNoiseOperator::FNoiseOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 173 · function

```
Metasound::FNoiseOperator::FNoiseOperator(const FOperatorSettings & InSettings,FInt32ReadRef && InSeedReadRef,FEnumNoiseTypeReadRef && InNoiseTypeReadRef)
```

AST · строки 173–178

```
174 Инициализирует — : Seed{ MoveTemp(InSeedReadRef) } , NoiseType{ MoveTemp(InNoiseTypeReadRef) } , Out{ FAudioBufferWriteRef::CreateNew(InSettings) } , OldSeed(*Seed)
178 Пустое тело функции.
```

<a id="sym-692249"></a>

## Metasound::FNoiseOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 181 · function

```
void Metasound::FNoiseOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 181–186

```
183 Объявляет — using namespace NoiseGeneratorVertexNames;
184 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSeed), Seed)
185 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputType), NoiseType)
```

<a id="sym-692250"></a>

## Metasound::FNoiseOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 188 · function

```
void Metasound::FNoiseOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 188–192

```
190 Объявляет — using namespace NoiseGeneratorVertexNames;
191 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutAudio), Out)
```

<a id="sym-692251"></a>

## Metasound::FNoiseOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 194 · function

```
FVertexInterface Metasound::FNoiseOperator::DeclareVertexInterface()
```

AST · строки 194–208

```
196 Объявляет — using namespace NoiseGeneratorVertexNames;
198 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSeed), FNoiseOperator::DefaultSeed), TInputDataVertex<FEnumNoiseType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputType), (int32)ENoiseType::Pink) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
207 Возвращает Interface
```

<a id="sym-692252"></a>

## Metasound::FNoiseOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 210 · function

```
const FNodeClassMetadata & Metasound::FNoiseOperator::GetNodeInfo()
```

Границы Ctags · строки 210–228

```
212 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Noise"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_NoiseNodeDisplayNameX", "Noise"); Info.Description = METASOUND_LOCTEXT("Metasound_NoiseNodeDescription", "Noise Generator that produces different types of noise"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); return Info; };
226 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
227 Возвращает Info
```

<a id="sym-692253"></a>

## Metasound::FNoiseOperator::GetNodeInfo::__anon2aba03210102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 213 · function

```
FNodeClassMetadata Metasound::FNoiseOperator::GetNodeInfo::__anon2aba03210102()
```

Лямбда AST · строки 213–225

```
212 Захват лямбды — []
214 Объявляет — FNodeClassMetadata Info;
215 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Noise"), StandardNodes::AudioVariant }
216 Записывает в Info.MajorVersion значение 1
217 Записывает в Info.MinorVersion значение 0
218 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_NoiseNodeDisplayNameX", "Noise")
219 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_NoiseNodeDescription", "Noise Generator that produces different types of noise")
220 Записывает в Info.Author значение PluginAuthor
221 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
222 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
223 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
224 Возвращает Info
```

<a id="sym-692254"></a>

## Metasound::FNoiseNode::FNoiseNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 230 · function

```
Metasound::FNoiseNode::FNoiseNode(const FVertexName & InName,const FGuid & InInstanceID,int32)
```

AST · строки 230–232

```
231 Инициализирует — : FNoiseNode(FNodeInitData{InName, InInstanceID})
232 Пустое тело функции.
```

<a id="sym-692255"></a>

## Metasound::FNoiseNode::FNoiseNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 234 · function

```
Metasound::FNoiseNode::FNoiseNode(const FNodeInitData & InInitData)
```

AST · строки 234–236

```
235 Инициализирует — : FNoiseNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, FNoiseOperator::GetNodeInfo().DefaultInterface), MakeShared<const FNodeClassMetadata>(FNoiseOperator::GetNodeInfo()))
236 Пустое тело функции.
```

<a id="sym-692256"></a>

## Metasound::FNoiseNode::FNoiseNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 238 · function

```
Metasound::FNoiseNode::FNoiseNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 238–241

```
239 Инициализирует — : FNodeFacade(MoveTemp(InNodeData), MoveTemp(InClassMetadata), TFacadeOperatorClass<FNoiseOperator>())
240 Пустое тело функции.
```

<a id="sym-692257"></a>

## Metasound::FNoiseNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 243 · function

```
FNodeClassMetadata Metasound::FNoiseNode::CreateNodeClassMetadata()
```

Возвращает результат FNoiseOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает FNoiseOperator::GetNodeInfo()
```

<a id="sym-692258"></a>

## Metasound::FNoiseOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 248 · function

```
TUniquePtr<IOperator> Metasound::FNoiseOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 248–269

```
250 Объявляет — using namespace NoiseGeneratorVertexNames;
252 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
253 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
256 Объявляет — FEnumNoiseTypeReadRef Type = InputData.GetOrCreateDefaultDataReadReference<FEnumNoiseType>(METASOUND_GET_PARAM_NAME(InputType), Settings);
259 Объявляет — FInt32ReadRef Seed = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputSeed), Settings);
261 Выбор ветви — switch (*Type)
263   Ветка default
264   Ветка ENoiseType::White
265     Возвращает MakeUnique<FNoiseOperator_White>(InParams.OperatorSettings, MoveTemp(Seed), MoveTemp(Type))
266   Ветка ENoiseType::Pink
267     Возвращает MakeUnique<FNoiseOperator_Pink>(InParams.OperatorSettings, MoveTemp(Seed), MoveTemp(Type))
```

<a id="sym-692259"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundNoiseGenerator.cpp, строка 271 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FNoiseNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692260"></a>

## Metasound::FOscilatorFactoryBase::GetCommmonVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 46 · function

```
FVertexInterface Metasound::FOscilatorFactoryBase::GetCommmonVertexInterface()
```

AST · строки 46–66

```
48 Объявляет — using namespace OscillatorCommonVertexNames;
50 Объявляет — static const FVertexInterface Interface { FInputVertexInterface{ TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(EnabledPin), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(BiPolarPin), true), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OscBaseFrequencyPin), 440.f), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(FrequencyModPin)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OscPhaseResetPin)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(PhaseOffsetPin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(GlideFactorPin), 0.f) }, FOutputVertexInterface{ TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(AudioOutPin)) } };
65 Возвращает Interface
```

<a id="sym-692261"></a>

## Metasound::TOscillatorOperatorBase::TOscillatorOperatorBase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 87 · function

```
Metasound::TOscillatorOperatorBase::TOscillatorOperatorBase(const FOscillatorOperatorConstructParams & InConstructParams)
```

AST · строки 87–100

```
88 Инициализирует — : Generator{*InConstructParams.PhaseOffset} , SampleRate(InConstructParams.Settings.GetSampleRate()) , Nyquist(InConstructParams.Settings.GetSampleRate() / 2.0f) , Enabled(InConstructParams.Enabled) , BaseFrequency(InConstructParams.BaseFrequency) , PhaseReset(InConstructParams.PhaseReset) , PhaseOffset(InConstructParams.PhaseOffset) , GlideFactor(InConstructParams.GlideFactor) , BiPolar(InConstructParams.BiPolar) , AudioBuffer(FAudioBufferWriteRef::CreateNew(InConstructParams.Settings))
99 Вызывает check(AudioBuffer->Num() == InConstructParams.Settings.GetNumFramesPerBlock())
```

<a id="sym-692262"></a>

## Metasound::TOscillatorOperatorBase::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 103 · function

```
void Metasound::TOscillatorOperatorBase::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 103–113

```
105 Объявляет — using namespace OscillatorCommonVertexNames;
107 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(EnabledPin), Enabled)
108 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OscBaseFrequencyPin), BaseFrequency)
109 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), PhaseOffset)
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OscPhaseResetPin), PhaseReset)
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(GlideFactorPin), GlideFactor)
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(BiPolarPin), BiPolar)
```

<a id="sym-692263"></a>

## Metasound::TOscillatorOperatorBase::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 115 · function

```
void Metasound::TOscillatorOperatorBase::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 115–120

```
117 Объявляет — using namespace OscillatorCommonVertexNames;
119 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AudioOutPin), AudioBuffer)
```

<a id="sym-692264"></a>

## Metasound::TOscillatorOperatorBase::ResetPhase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 122 · function

```
void Metasound::TOscillatorOperatorBase::ResetPhase(float InPhaseInDegrees)
```

AST · строки 122–128

```
124 Объявляет — float LinearPhase = FMath::Clamp(InPhaseInDegrees, 0.f, 360.f) / 360.f;
127 Записывает в Generator значение GeneratorPolicy{ LinearPhase }
```

<a id="sym-692265"></a>

## Metasound::TOscillatorOperatorBase::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 130 · function

```
void Metasound::TOscillatorOperatorBase::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 130–134

```
132 Вызывает ResetPhase(*PhaseOffset)
133 Вызывает AudioBuffer->Zero()
```

<a id="sym-692266"></a>

## Metasound::TOscillatorOperatorBase::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 136 · function

```
void Metasound::TOscillatorOperatorBase::Execute()
```

AST · строки 136–156

```
139 Объявляет — const float ClampedFreq = FMath::Clamp(*BaseFrequency, -Nyquist, Nyquist);
140 Объявляет — const float ClampedGlideEase = Audio::GetLogFrequencyClamped(*GlideFactor, { 0.0f, 1.0f }, { 1.0f, 0.0001f });
141 Вызывает AudioBuffer->Zero()
143 Объявляет — Derived* Self = static_cast<Derived*>(this);
144 Вызывает PhaseReset->ExecuteBlock ( [Self, ClampedFreq, ClampedGlideEase](int32 InFrameStart, int32 InFrameEnd) { Self->Generate(InFrameStart, InFrameEnd, ClampedFreq, ClampedGlideEase); }, [Self, ClampedFreq, ClampedGlideEase](int32 InFrameStart, int32 InFrameEnd) { Self->ResetPhase(*Self->PhaseOffset); Self->Generate(InFrameStart, InFrameEnd, ClampedFreq, ClampedGlideEase); } )
```

<a id="sym-692267"></a>

## Metasound::TOscillatorOperatorBase::Execute::__anon7a3c1e710102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 147 · function

```
Metasound::TOscillatorOperatorBase::Execute::__anon7a3c1e710102(int32 InFrameStart, int32 InFrameEnd)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [Self, ClampedFreq, ClampedGlideEase]
148 Вызывает Self->Generate(InFrameStart, InFrameEnd, ClampedFreq, ClampedGlideEase)
```

<a id="sym-692268"></a>

## Metasound::TOscillatorOperatorBase::Execute::__anon7a3c1e710202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 151 · function

```
Metasound::TOscillatorOperatorBase::Execute::__anon7a3c1e710202(int32 InFrameStart, int32 InFrameEnd)
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — [Self, ClampedFreq, ClampedGlideEase]
152 Вызывает Self->ResetPhase(*Self->PhaseOffset)
153 Вызывает Self->Generate(InFrameStart, InFrameEnd, ClampedFreq, ClampedGlideEase)
```

<a id="sym-692269"></a>

## Metasound::TOscillatorOperator::TOscillatorOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 179 · function

```
Metasound::TOscillatorOperator::TOscillatorOperator(const FOscillatorOperatorConstructParams & InConstructParams,const TGeneratorEnumReadRefType & InGeneratorType)
```

AST · строки 179–182

```
180 Инициализирует — : Super(InConstructParams) , GeneratorType(InGeneratorType)
182 Пустое тело функции.
```

<a id="sym-692270"></a>

## Metasound::TOscillatorOperator::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 184 · function

```
void Metasound::TOscillatorOperator::Generate(int32 InStartFrame,int32 InEndFrame,float InClampedFreq,float InClampedGlideEase)
```

AST · строки 184–200

```
186 Объявляет — int32 NumFrames = InEndFrame - InStartFrame;
188 Если (*this->Enabled && NumFrames > 0)
190   Вызывает this->Generator( { this->SampleRate, InClampedFreq, InClampedGlideEase, 0.f, *this->BiPolar, MakeArrayView(this->AudioBuffer->GetData() + InStartFrame, NumFrames), // Not aligned. })
```

<a id="sym-692271"></a>

## Metasound::TOscillatorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 202 · function

```
void Metasound::TOscillatorOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 202–207

```
204 Объявляет — using namespace OscillatorCommonVertexNames;
205 Вызывает Super::BindInputs(InOutVertexData)
206 Вызывает InOutVertexData.BindReadVertex(TypePinName, GeneratorType)
```

<a id="sym-692272"></a>

## Metasound::TOscillatorOperatorFM::TOscillatorOperatorFM

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 219 · function

```
Metasound::TOscillatorOperatorFM::TOscillatorOperatorFM(const FOscillatorOperatorConstructParams & InCommonParams,const FAudioBufferReadRef & InFmData,const TGeneratorEnumReadRefType & InGeneratorType)
```

AST · строки 219–223

```
220 Инициализирует — : Super(InCommonParams) , Fm(InFmData) , GeneratorType(InGeneratorType)
223 Пустое тело функции.
```

<a id="sym-692273"></a>

## Metasound::TOscillatorOperatorFM::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 226 · function

```
void Metasound::TOscillatorOperatorFM::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 226–232

```
228 Объявляет — using namespace OscillatorCommonVertexNames;
229 Вызывает Super::BindInputs(InOutVertexData)
230 Вызывает InOutVertexData.BindReadVertex(TypePinName, GeneratorType)
231 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FrequencyModPin), Fm)
```

<a id="sym-692274"></a>

## Metasound::TOscillatorOperatorFM::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 234 · function

```
void Metasound::TOscillatorOperatorFM::Generate(int32 InStartFrame,int32 InEndFrame,float InClampedFreq,float InClampedGlideEase)
```

AST · строки 234–250

```
236 Объявляет — int32 NumFrames = InEndFrame - InStartFrame;
237 Если (*this->Enabled && NumFrames > 0)
239   Вызывает this->Generator( { this->SampleRate, InClampedFreq, InClampedGlideEase, 0.f, *this->BiPolar, MakeArrayView(this->AudioBuffer->GetData() + InStartFrame, NumFrames), // Not aligned. MakeArrayView(this->Fm->GetData() + InStartFrame, NumFrames) // Not aligned. })
```

<a id="sym-692275"></a>

## Metasound::FOscilatorNodeBase::FOscilatorNodeBase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 257 · function

```
Metasound::FOscilatorNodeBase::FOscilatorNodeBase(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FNodeClassMetadata & InInfo,const TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> & InFactory,float InDefaultFrequency,float InDefaultGlideFactor,bool bInDefaultEnablement)
```

AST · строки 257–263

```
258 Инициализирует — : FBasicNode(FNodeData(InInstanceName, InInstanceID, InInfo.DefaultInterface), MakeShared<FNodeClassMetadata>(InInfo)) , Factory(InFactory) , DefaultFrequency(InDefaultFrequency) , DefaultGlideFactor(InDefaultGlideFactor) , bDefaultEnablement(bInDefaultEnablement)
263 Пустое тело функции.
```

<a id="sym-692276"></a>

## Metasound::FOscilatorNodeBase::FOscilatorNodeBase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 265 · function

```
Metasound::FOscilatorNodeBase::FOscilatorNodeBase(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata,TSharedRef<IOperatorFactory> InFactory)
```

AST · строки 265–269

```
266 Инициализирует — : FBasicNode(MoveTemp(InNodeData), MoveTemp(InClassMetadata)) , Factory(MoveTemp(InFactory))
268 Пустое тело функции.
```

<a id="sym-692277"></a>

## Metasound::FSineOscilatorNode::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 301 · prototype

```
Metasound::FSineOscilatorNode::FFactory::FFactory()
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692278"></a>

## Metasound::FSineOscilatorNode::FFactory::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 303 · function

```
const FNodeClassMetadata & Metasound::FSineOscilatorNode::FFactory::GetNodeInfo()
```

Границы Ctags · строки 303–322

```
305 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Sine"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("Metasound_SineNodeDisplayName", "Sine"); Info.Description = METASOUND_LOCTEXT("Metasound_SineNodeDescription", "Emits an audio signal of a sinusoid."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = { METASOUND_LOCTEXT("OscSineKeyword", "Osc"), METASOUND_LOCTEXT("FMSineKeyword", "FM"), METASOUND_LOCTEXT("SineSynthesisKeyword", "Synthesis") }; return Info; };
320 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
321 Возвращает Info
```

<a id="sym-692279"></a>

## Metasound::FSineOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 306 · function

```
FNodeClassMetadata Metasound::FSineOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710302()
```

Лямбда AST · строки 306–319

```
305 Захват лямбды — []
307 Объявляет — FNodeClassMetadata Info;
308 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Sine"), StandardNodes::AudioVariant }
309 Записывает в Info.MajorVersion значение 1
310 Записывает в Info.MinorVersion значение 1
311 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_SineNodeDisplayName", "Sine")
312 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_SineNodeDescription", "Emits an audio signal of a sinusoid.")
313 Записывает в Info.Author значение PluginAuthor
314 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
315 Записывает в Info.DefaultInterface значение GetVertexInterface()
316 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
317 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("OscSineKeyword", "Osc"), METASOUND_LOCTEXT("FMSineKeyword", "FM"), METASOUND_LOCTEXT("SineSynthesisKeyword", "Synthesis") }
318 Возвращает Info
```

<a id="sym-692280"></a>

## Metasound::FSineOscilatorNode::FFactory::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 324 · function

```
const FVertexInterface & Metasound::FSineOscilatorNode::FFactory::GetVertexInterface()
```

Границы Ctags · строки 324–338

```
326 Объявляет — using namespace SineOscilatorVertexNames;
328 Объявляет — auto MakeInterface = []() -> FVertexInterface { FVertexInterface Interface = GetCommmonVertexInterface(); Interface.GetInputInterface().Add( TInputDataVertex<FEnumSineGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(SineType), static_cast<int32>(ESineGenerationType::Wavetable)) ); return Interface; };
336 Объявляет — static const FVertexInterface Interface = MakeInterface();
337 Возвращает Interface
```

<a id="sym-692281"></a>

## Metasound::FSineOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 329 · function

```
FVertexInterface Metasound::FSineOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710402()
```

Лямбда AST · строки 329–335

```
328 Захват лямбды — []
330 Объявляет — FVertexInterface Interface = GetCommmonVertexInterface();
331 Вызывает Interface.GetInputInterface().Add( TInputDataVertex<FEnumSineGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(SineType), static_cast<int32>(ESineGenerationType::Wavetable)) )
334 Возвращает Interface
```

<a id="sym-692282"></a>

## Metasound::FSineOscilatorNode::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 340 · function

```
TUniquePtr<IOperator> Metasound::FSineOscilatorNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 340–389

```
342 Объявляет — const FSineOscilatorNode& SineNode = static_cast<const FSineOscilatorNode&>(InParams.Node);
343 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
344 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
345 Объявляет — using namespace Generators;
346 Объявляет — using namespace OscillatorCommonVertexNames;
347 Объявляет — using namespace SineOscilatorVertexNames;
349 Объявляет — FOscillatorOperatorConstructParams OpParams { Settings, InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(EnabledPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(OscBaseFrequencyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(OscPhaseResetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(GlideFactorPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(BiPolarPin), Settings) };
363 Объявляет — bool bHasFM = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(FrequencyModPin));
364 Объявляет — FEnumSineGenerationTypeReadRef Type = InputData.GetOrCreateDefaultDataReadReference<FEnumSineGenerationType>(METASOUND_GET_PARAM_NAME(SineType), Settings);
365 Если (bHasFM)
369   Объявляет — FAudioBufferReadRef FmBuffer = InputData.GetDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(FrequencyModPin));
370   Выбор ветви — switch (*Type)
372     Ветка default
373     Ветка ESineGenerationType::Sinf
373       Возвращает MakeUnique<TOscillatorOperatorFM<FSinfWithFm, FEnumSineGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
374     Ветка ESineGenerationType::Bhaskara
374       Возвращает MakeUnique<TOscillatorOperatorFM<FBhaskaraWithFm, FEnumSineGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
375     Ветка ESineGenerationType::Wavetable
375       Возвращает MakeUnique<TOscillatorOperatorFM<FSineWaveTableWithFm, FEnumSineGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
378 Иначе
380   Выбор ветви — switch (*Type)
382     Ветка default
383     Ветка ESineGenerationType::Sinf
383       Возвращает MakeUnique<TOscillatorOperator<FSinf, FEnumSineGenerationTypeReadRef>>(OpParams, Type)
384     Ветка ESineGenerationType::Rotation
384       Возвращает MakeUnique<TOscillatorOperator<F2DRotatorGenerateBlock, FEnumSineGenerationTypeReadRef>>(OpParams, Type)
385     Ветка ESineGenerationType::Bhaskara
385       Возвращает MakeUnique<TOscillatorOperator<FBhaskara, FEnumSineGenerationTypeReadRef>>(OpParams, Type)
386     Ветка ESineGenerationType::Wavetable
386       Возвращает MakeUnique<TOscillatorOperator<FSineWaveTable, FEnumSineGenerationTypeReadRef>>(OpParams, Type)
```

<a id="sym-692283"></a>

## Metasound::FSineOscilatorNode::FSineOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 392 · function

```
Metasound::FSineOscilatorNode::FSineOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefautlGlideFactor,bool bInDefaultEnablement)
```

AST · строки 392–394

```
393 Инициализирует — : FOscilatorNodeBase(InInstanceName, InInstanceID, FFactory::GetNodeInfo(), MakeShared<FFactory, ESPMode::ThreadSafe>(), InDefaultFrequency, InDefautlGlideFactor, bInDefaultEnablement )
394 Пустое тело функции.
```

<a id="sym-692284"></a>

## Metasound::FSineOscilatorNode::FSineOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 396 · function

```
Metasound::FSineOscilatorNode::FSineOscilatorNode(const FNodeInitData & InInitData)
```

AST · строки 396–398

```
397 Инициализирует — : FSineOscilatorNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, FFactory::GetNodeInfo().DefaultInterface), MakeShared<const FNodeClassMetadata>(FFactory::GetNodeInfo()))
398 Пустое тело функции.
```

<a id="sym-692285"></a>

## Metasound::FSineOscilatorNode::FSineOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 400 · function

```
Metasound::FSineOscilatorNode::FSineOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 400–403

```
401 Инициализирует — : FOscilatorNodeBase(MoveTemp(InNodeData), MoveTemp(InMetadata), MakeShared<FFactory>())
402 Пустое тело функции.
```

<a id="sym-692286"></a>

## Metasound::FSineOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 405 · function

```
FNodeClassMetadata Metasound::FSineOscilatorNode::CreateNodeClassMetadata()
```

Возвращает результат FFactory::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает FFactory::GetNodeInfo()
```

<a id="sym-692287"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 410 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FSineOscilatorNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692288"></a>

## Metasound::FSawOscilatorNode::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 440 · prototype

```
Metasound::FSawOscilatorNode::FFactory::FFactory()
```

Явное объявление · строки 440–440

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692289"></a>

## Metasound::FSawOscilatorNode::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 442 · prototype

```
TUniquePtr<IOperator> Metasound::FSawOscilatorNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Реализация для этой записи пока не установлена.

<a id="sym-692290"></a>

## Metasound::FSawOscilatorNode::FFactory::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 444 · function

```
const FNodeClassMetadata & Metasound::FSawOscilatorNode::FFactory::GetNodeInfo()
```

Границы Ctags · строки 444–463

```
446 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Saw"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_SawNodeDisplayName", "Saw"); Info.Description = METASOUND_LOCTEXT("Metasound_SawNodeDescription", "Emits a Saw wave"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = { METASOUND_LOCTEXT("OscSawKeyword", "Osc"), METASOUND_LOCTEXT("FMSawKeyword", "FM"), METASOUND_LOCTEXT("SawSynthesisKeyword", "Synthesis") }; return Info; };
461 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
462 Возвращает Info
```

<a id="sym-692291"></a>

## Metasound::FSawOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 447 · function

```
FNodeClassMetadata Metasound::FSawOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710502()
```

Лямбда AST · строки 447–460

```
446 Захват лямбды — []
448 Объявляет — FNodeClassMetadata Info;
449 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Saw"), StandardNodes::AudioVariant }
450 Записывает в Info.MajorVersion значение 1
451 Записывает в Info.MinorVersion значение 0
452 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_SawNodeDisplayName", "Saw")
453 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_SawNodeDescription", "Emits a Saw wave")
454 Записывает в Info.Author значение PluginAuthor
455 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
456 Записывает в Info.DefaultInterface значение GetVertexInterface()
457 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
458 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("OscSawKeyword", "Osc"), METASOUND_LOCTEXT("FMSawKeyword", "FM"), METASOUND_LOCTEXT("SawSynthesisKeyword", "Synthesis") }
459 Возвращает Info
```

<a id="sym-692292"></a>

## Metasound::FSawOscilatorNode::FFactory::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 465 · function

```
const FVertexInterface & Metasound::FSawOscilatorNode::FFactory::GetVertexInterface()
```

Границы Ctags · строки 465–479

```
467 Объявляет — using namespace SawOscilatorVertexNames;
469 Объявляет — auto MakeInterface = []() -> FVertexInterface { FVertexInterface Interface = GetCommmonVertexInterface(); Interface.GetInputInterface().Add( TInputDataVertex<FEnumSawGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(SawType)) ); return Interface; };
477 Объявляет — static const FVertexInterface Interface = MakeInterface();
478 Возвращает Interface
```

<a id="sym-692293"></a>

## Metasound::FSawOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710602

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 470 · function

```
FVertexInterface Metasound::FSawOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710602()
```

Лямбда AST · строки 470–476

```
469 Захват лямбды — []
471 Объявляет — FVertexInterface Interface = GetCommmonVertexInterface();
472 Вызывает Interface.GetInputInterface().Add( TInputDataVertex<FEnumSawGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(SawType)) )
475 Возвращает Interface
```

<a id="sym-692294"></a>

## Metasound::FSawOscilatorNode::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 482 · function

```
TUniquePtr<Metasound::IOperator> Metasound::FSawOscilatorNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Границы Ctags · строки 482–525

```
484 Объявляет — const FSawOscilatorNode& Node = static_cast<const FSawOscilatorNode&>(InParams.Node);
485 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
486 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
487 Объявляет — using namespace Generators;
488 Объявляет — using namespace OscillatorCommonVertexNames;
489 Объявляет — using namespace SawOscilatorVertexNames;
491 Объявляет — FSawGenerationTypeReadRef Type = InputData.GetOrCreateDefaultDataReadReference<FEnumSawGenerationType>(METASOUND_GET_PARAM_NAME(SawType), Settings);
493 Объявляет — FOscillatorOperatorConstructParams OpParams { Settings, InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(EnabledPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(OscBaseFrequencyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(OscPhaseResetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(GlideFactorPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(BiPolarPin), Settings) };
504 Объявляет — bool bHasFM = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(FrequencyModPin));
506 Если (bHasFM)
508   Объявляет — FAudioBufferReadRef FmBuffer = InputData.GetDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(FrequencyModPin));
509   Выбор ветви — switch (*Type)
511     Ветка default
512     Ветка ESawGenerationType::Trivial
512       Возвращает MakeUnique<TOscillatorOperatorFM<FSawWithFm, FSawGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
513     Ветка ESawGenerationType::PolySmooth
513       Возвращает MakeUnique<TOscillatorOperatorFM<FSawPolysmoothWithFm, FSawGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
516 Иначе
518   Выбор ветви — switch (*Type)
520     Ветка default
521     Ветка ESawGenerationType::Trivial
521       Возвращает MakeUnique<TOscillatorOperator<FSaw, FSawGenerationTypeReadRef>>(OpParams, Type)
522     Ветка ESawGenerationType::PolySmooth
522       Возвращает MakeUnique<TOscillatorOperator<FSawPolysmooth, FSawGenerationTypeReadRef>>(OpParams, Type)
```

<a id="sym-692295"></a>

## Metasound::FSawOscilatorNode::FSawOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 527 · function

```
Metasound::FSawOscilatorNode::FSawOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefaultGlideFactor,bool bInDefaultEnablement)
```

AST · строки 527–529

```
528 Инициализирует — : FOscilatorNodeBase(InInstanceName, InInstanceID, FFactory::GetNodeInfo(), MakeShared<FFactory, ESPMode::ThreadSafe>(), InDefaultFrequency, InDefaultGlideFactor, bInDefaultEnablement)
529 Пустое тело функции.
```

<a id="sym-692296"></a>

## Metasound::FSawOscilatorNode::FSawOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 531 · function

```
Metasound::FSawOscilatorNode::FSawOscilatorNode(const FNodeInitData & InInitData)
```

AST · строки 531–533

```
532 Инициализирует — : FSawOscilatorNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, FFactory::GetNodeInfo().DefaultInterface), MakeShared<FNodeClassMetadata>(FFactory::GetNodeInfo()))
533 Пустое тело функции.
```

<a id="sym-692297"></a>

## Metasound::FSawOscilatorNode::FSawOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 535 · function

```
Metasound::FSawOscilatorNode::FSawOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 535–538

```
536 Инициализирует — : FOscilatorNodeBase(MoveTemp(InNodeData), MoveTemp(InMetadata), MakeShared<FFactory>())
537 Пустое тело функции.
```

<a id="sym-692298"></a>

## Metasound::FSawOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 540 · function

```
FNodeClassMetadata Metasound::FSawOscilatorNode::CreateNodeClassMetadata()
```

Возвращает результат FFactory::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает FFactory::GetNodeInfo()
```

<a id="sym-692299"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 545 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FSawOscilatorNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692300"></a>

## Metasound::FSquareOperator::FSquareOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 578 · function

```
Metasound::FSquareOperator::FSquareOperator(const FOscillatorOperatorConstructParams & InConstructParams,const FFloatReadRef & InPulseWidth,const FSquareGenerationTypeReadRef & InGeneratorType)
```

AST · строки 578–582

```
579 Инициализирует — : Super(InConstructParams) , PulseWidth(InPulseWidth) , GeneratorType(InGeneratorType)
582 Пустое тело функции.
```

<a id="sym-692301"></a>

## Metasound::FSquareOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 584 · function

```
void Metasound::FSquareOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 584–592

```
586 Объявляет — using namespace SquareOscillatorVertexNames;
587 Объявляет — using namespace OscillatorCommonVertexNames;
589 Вызывает Super::BindInputs(InOutVertexData)
590 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(SquarePulseWidthPin), PulseWidth)
591 Вызывает InOutVertexData.BindReadVertex(TypePinName, GeneratorType)
```

<a id="sym-692302"></a>

## Metasound::FSquareOperator::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 594 · function

```
void Metasound::FSquareOperator::Generate(int32 InStartFrame,int32 InEndFrame,float InClampedFreq,float InClampedGlideEase)
```

AST · строки 594–610

```
596 Объявляет — int32 NumFrames = InEndFrame - InStartFrame;
597 Объявляет — float ClampedPulseWidth = FMath::Clamp(*PulseWidth, 0.0f, 1.0f);
598 Если (*this->Enabled && NumFrames > 0)
600   Вызывает this->Generator( { this->SampleRate, InClampedFreq, InClampedGlideEase, ClampedPulseWidth, *this->BiPolar, MakeArrayView(this->AudioBuffer->GetData() + InStartFrame, NumFrames), // Not aligned. })
```

<a id="sym-692303"></a>

## Metasound::FSquareOperatorFM::FSquareOperatorFM

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 622 · function

```
Metasound::FSquareOperatorFM::FSquareOperatorFM(const FOscillatorOperatorConstructParams & InConstructParams,const FFloatReadRef & InPulseWidth,const FAudioBufferReadRef & InFm,const FSquareGenerationTypeReadRef & InGeneratorType)
```

AST · строки 622–630

```
623 Инициализирует — : Super(InConstructParams) , PulseWidth(InPulseWidth) , FM(InFm) , GeneratorType(InGeneratorType)
628 Вызывает check(InFm->GetData())
629 Вызывает check(InConstructParams.Settings.GetNumFramesPerBlock() == InFm->Num())
```

<a id="sym-692304"></a>

## Metasound::FSquareOperatorFM::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 631 · function

```
void Metasound::FSquareOperatorFM::Generate(int32 InStartFrame,int32 InEndFrame,float InClampedFreq,float InClampedGlideEase)
```

AST · строки 631–648

```
633 Объявляет — int32 NumFrames = InEndFrame - InStartFrame;
634 Объявляет — float ClampedPulseWidth = FMath::Clamp(*PulseWidth, 0.0f, 1.0f);
635 Если (*this->Enabled && NumFrames > 0)
637   Вызывает this->Generator( { this->SampleRate, InClampedFreq, InClampedGlideEase, ClampedPulseWidth, *this->BiPolar, MakeArrayView(this->AudioBuffer->GetData() + InStartFrame, NumFrames), // Not aligned. MakeArrayView(this->FM->GetData() + InStartFrame, NumFrames), // Not aligned. })
```

<a id="sym-692305"></a>

## Metasound::FSquareOperatorFM::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 650 · function

```
void Metasound::FSquareOperatorFM::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 650–659

```
652 Объявляет — using namespace SquareOscillatorVertexNames;
653 Объявляет — using namespace OscillatorCommonVertexNames;
655 Вызывает Super::BindInputs(InOutVertexData)
656 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(SquarePulseWidthPin), PulseWidth)
657 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FrequencyModPin), FM)
658 Вызывает InOutVertexData.BindReadVertex(TypePinName, GeneratorType)
```

<a id="sym-692306"></a>

## Metasound::FSquareOscilatorNode::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 671 · prototype

```
Metasound::FSquareOscilatorNode::FFactory::FFactory()
```

Явное объявление · строки 671–671

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692307"></a>

## Metasound::FSquareOscilatorNode::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 673 · function

```
TUniquePtr<IOperator> Metasound::FSquareOscilatorNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 673–718

```
675 Объявляет — using namespace SquareOscillatorVertexNames;
677 Объявляет — const FSquareOscilatorNode& Node = static_cast<const FSquareOscilatorNode&>(InParams.Node);
678 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
679 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
680 Объявляет — using namespace Generators;
681 Объявляет — using namespace OscillatorCommonVertexNames;
683 Объявляет — FOscillatorOperatorConstructParams OpParams { Settings, InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(EnabledPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(OscBaseFrequencyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(OscPhaseResetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(GlideFactorPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(BiPolarPin), Settings) };
694 Объявляет — FSquareGenerationTypeReadRef Type = InputData.GetOrCreateDefaultDataReadReference<FEnumSquareGenerationType>(METASOUND_GET_PARAM_NAME(SquareTypePin), Settings);
696 Объявляет — bool bHasFM = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(FrequencyModPin));
697 Объявляет — FFloatReadRef PulseWidth = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(SquarePulseWidthPin), Settings);
699 Если (bHasFM)
701   Объявляет — FAudioBufferReadRef FmBuffer = InputData.GetDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(FrequencyModPin));
702   Выбор ветви — switch (*Type)
704     Ветка default
705     Ветка ESquareGenerationType::Trivial
705       Возвращает MakeUnique<FSquareOperatorFM<FSquareWithFm>>(OpParams, PulseWidth, FmBuffer, Type)
706     Ветка ESquareGenerationType::PolySmooth
706       Возвращает MakeUnique<FSquareOperatorFM<FSquarePolysmoothWithFm>>(OpParams, PulseWidth, FmBuffer, Type)
709 Иначе
711   Выбор ветви — switch (*Type)
713     Ветка default
714     Ветка ESquareGenerationType::Trivial
714       Возвращает MakeUnique<FSquareOperator<FSquare>>(OpParams, PulseWidth, Type)
715     Ветка ESquareGenerationType::PolySmooth
715       Возвращает MakeUnique<FSquareOperator<FSquarePolysmooth>>(OpParams, PulseWidth, Type)
```

<a id="sym-692308"></a>

## Metasound::FSquareOscilatorNode::FFactory::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 720 · function

```
const FNodeClassMetadata & Metasound::FSquareOscilatorNode::FFactory::GetNodeInfo()
```

Границы Ctags · строки 720–739

```
722 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Square"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_SquareNodeDisplayName", "Square"); Info.Description = METASOUND_LOCTEXT("Metasound_SquareNodeDescription", "Emits a Square wave"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = { METASOUND_LOCTEXT("OscSquareKeyword", "Osc"), METASOUND_LOCTEXT("FMSquareKeyword", "FM"), METASOUND_LOCTEXT("SquareSynthesisKeyword", "Synthesis") }; return Info; };
737 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
738 Возвращает Info
```

<a id="sym-692309"></a>

## Metasound::FSquareOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710702

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 723 · function

```
FNodeClassMetadata Metasound::FSquareOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710702()
```

Лямбда AST · строки 723–736

```
722 Захват лямбды — []
724 Объявляет — FNodeClassMetadata Info;
725 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Square"), StandardNodes::AudioVariant }
726 Записывает в Info.MajorVersion значение 1
727 Записывает в Info.MinorVersion значение 0
728 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_SquareNodeDisplayName", "Square")
729 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_SquareNodeDescription", "Emits a Square wave")
730 Записывает в Info.Author значение PluginAuthor
731 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
732 Записывает в Info.DefaultInterface значение GetVertexInterface()
733 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
734 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("OscSquareKeyword", "Osc"), METASOUND_LOCTEXT("FMSquareKeyword", "FM"), METASOUND_LOCTEXT("SquareSynthesisKeyword", "Synthesis") }
735 Возвращает Info
```

<a id="sym-692310"></a>

## Metasound::FSquareOscilatorNode::FFactory::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 740 · function

```
const FVertexInterface & Metasound::FSquareOscilatorNode::FFactory::GetVertexInterface()
```

Границы Ctags · строки 740–753

```
742 Объявляет — using namespace SquareOscillatorVertexNames;
744 Объявляет — auto MakeInterface = []() -> FVertexInterface { FVertexInterface Interface = GetCommmonVertexInterface(); Interface.GetInputInterface().Add(TInputDataVertex<FEnumSquareGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(SquareTypePin))); Interface.GetInputInterface().Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(SquarePulseWidthPin), 0.5f)); return Interface; };
751 Объявляет — static const FVertexInterface Interface = MakeInterface();
752 Возвращает Interface
```

<a id="sym-692311"></a>

## Metasound::FSquareOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710802

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 745 · function

```
FVertexInterface Metasound::FSquareOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710802()
```

Лямбда AST · строки 745–750

```
744 Захват лямбды — []
746 Объявляет — FVertexInterface Interface = GetCommmonVertexInterface();
747 Вызывает Interface.GetInputInterface().Add(TInputDataVertex<FEnumSquareGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(SquareTypePin)))
748 Вызывает Interface.GetInputInterface().Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(SquarePulseWidthPin), 0.5f))
749 Возвращает Interface
```

<a id="sym-692312"></a>

## Metasound::FSquareOscilatorNode::FSquareOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 757 · function

```
Metasound::FSquareOscilatorNode::FSquareOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefaultGlideFactor,bool bInDefaultEnablement)
```

AST · строки 757–759

```
758 Инициализирует — : FOscilatorNodeBase(InInstanceName, InInstanceID, FFactory::GetNodeInfo(), MakeShared<FFactory, ESPMode::ThreadSafe>(), InDefaultFrequency, InDefaultGlideFactor, bInDefaultEnablement)
759 Пустое тело функции.
```

<a id="sym-692313"></a>

## Metasound::FSquareOscilatorNode::FSquareOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 761 · function

```
Metasound::FSquareOscilatorNode::FSquareOscilatorNode(const FNodeInitData & InInitData)
```

AST · строки 761–763

```
762 Инициализирует — : FSquareOscilatorNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, FFactory::GetNodeInfo().DefaultInterface), MakeShared<FNodeClassMetadata>(FFactory::GetNodeInfo()))
763 Пустое тело функции.
```

<a id="sym-692314"></a>

## Metasound::FSquareOscilatorNode::FSquareOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 765 · function

```
Metasound::FSquareOscilatorNode::FSquareOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 765–768

```
766 Инициализирует — : FOscilatorNodeBase(MoveTemp(InNodeData), MoveTemp(InMetadata), MakeShared<FFactory>())
767 Пустое тело функции.
```

<a id="sym-692315"></a>

## Metasound::FSquareOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 770 · function

```
FNodeClassMetadata Metasound::FSquareOscilatorNode::CreateNodeClassMetadata()
```

Возвращает результат FFactory::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает FFactory::GetNodeInfo()
```

<a id="sym-692316"></a>

## Metasound::FTriangleOscilatorNode::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 804 · prototype

```
Metasound::FTriangleOscilatorNode::FFactory::FFactory()
```

Явное объявление · строки 804–804

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692317"></a>

## Metasound::FTriangleOscilatorNode::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 806 · function

```
TUniquePtr<IOperator> Metasound::FTriangleOscilatorNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 806–849

```
808 Объявляет — const FTriangleOscilatorNode& Node = static_cast<const FTriangleOscilatorNode&>(InParams.Node);
809 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
810 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
811 Объявляет — using namespace Generators;
812 Объявляет — using namespace OscillatorCommonVertexNames;
813 Объявляет — using namespace TriangleOscilatorVertexNames;
815 Объявляет — FTriangleGenerationTypeReadRef Type = InputData.GetOrCreateDefaultDataReadReference<FEnumTriangleGenerationType>(METASOUND_GET_PARAM_NAME(TriangeTypePin), Settings);
817 Объявляет — FOscillatorOperatorConstructParams OpParams { Settings, InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(EnabledPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(OscBaseFrequencyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(OscPhaseResetPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(GlideFactorPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(BiPolarPin), Settings) };
828 Объявляет — bool bHasFM = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(FrequencyModPin));
830 Если (bHasFM)
832   Объявляет — FAudioBufferReadRef FmBuffer = InputData.GetDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(FrequencyModPin));
833   Выбор ветви — switch (*Type)
835     Ветка default
836     Ветка ETriangleGenerationType::PolySmooth
836       Возвращает MakeUnique<TOscillatorOperatorFM<FTrianglePolysmoothWithFm, FTriangleGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
837     Ветка ETriangleGenerationType::Trivial
837       Возвращает MakeUnique<TOscillatorOperatorFM<FTriangleWithFm, FTriangleGenerationTypeReadRef>>(OpParams, FmBuffer, Type)
840 Иначе
842   Выбор ветви — switch (*Type)
844     Ветка default
845     Ветка ETriangleGenerationType::PolySmooth
845       Возвращает MakeUnique<TOscillatorOperator<FTrianglePolysmooth, FTriangleGenerationTypeReadRef>>(OpParams, Type)
846     Ветка ETriangleGenerationType::Trivial
846       Возвращает MakeUnique<TOscillatorOperator<FTriangle, FTriangleGenerationTypeReadRef>>(OpParams, Type)
```

<a id="sym-692318"></a>

## Metasound::FTriangleOscilatorNode::FFactory::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 851 · function

```
const FNodeClassMetadata & Metasound::FTriangleOscilatorNode::FFactory::GetNodeInfo()
```

Границы Ctags · строки 851–870

```
853 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Triangle"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriangleNodeDisplayName", "Triangle"); Info.Description = METASOUND_LOCTEXT("Metasound_TriangleNodeDescription", "Emits a Triangle wave"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = {METASOUND_LOCTEXT("OscTriKeyword", "Osc"), METASOUND_LOCTEXT("FMTriKeyword", "FM"), METASOUND_LOCTEXT("TriSynthesisKeyword", "Synthesis") }; return Info; };
868 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
869 Возвращает Info
```

<a id="sym-692319"></a>

## Metasound::FTriangleOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710902

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 854 · function

```
FNodeClassMetadata Metasound::FTriangleOscilatorNode::FFactory::GetNodeInfo::__anon7a3c1e710902()
```

Лямбда AST · строки 854–867

```
853 Захват лямбды — []
855 Объявляет — FNodeClassMetadata Info;
856 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Triangle"), StandardNodes::AudioVariant }
857 Записывает в Info.MajorVersion значение 1
858 Записывает в Info.MinorVersion значение 0
859 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriangleNodeDisplayName", "Triangle")
860 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriangleNodeDescription", "Emits a Triangle wave")
861 Записывает в Info.Author значение PluginAuthor
862 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
863 Записывает в Info.DefaultInterface значение GetVertexInterface()
864 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
865 Записывает в Info.Keywords значение {METASOUND_LOCTEXT("OscTriKeyword", "Osc"), METASOUND_LOCTEXT("FMTriKeyword", "FM"), METASOUND_LOCTEXT("TriSynthesisKeyword", "Synthesis") }
866 Возвращает Info
```

<a id="sym-692320"></a>

## Metasound::FTriangleOscilatorNode::FFactory::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 872 · function

```
const FVertexInterface & Metasound::FTriangleOscilatorNode::FFactory::GetVertexInterface()
```

Границы Ctags · строки 872–886

```
874 Объявляет — using namespace TriangleOscilatorVertexNames;
876 Объявляет — auto MakeInterface = []() -> FVertexInterface { FVertexInterface Interface = GetCommmonVertexInterface(); Interface.GetInputInterface().Add( TInputDataVertex<FEnumTriangleGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(TriangeTypePin)) ); return Interface; };
884 Объявляет — static const FVertexInterface Interface = MakeInterface();
885 Возвращает Interface
```

<a id="sym-692321"></a>

## Metasound::FTriangleOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710a02

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 877 · function

```
FVertexInterface Metasound::FTriangleOscilatorNode::FFactory::GetVertexInterface::__anon7a3c1e710a02()
```

Лямбда AST · строки 877–883

```
876 Захват лямбды — []
878 Объявляет — FVertexInterface Interface = GetCommmonVertexInterface();
879 Вызывает Interface.GetInputInterface().Add( TInputDataVertex<FEnumTriangleGenerationType>(METASOUND_GET_PARAM_NAME_AND_METADATA(TriangeTypePin)) )
882 Возвращает Interface
```

<a id="sym-692322"></a>

## Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 889 · function

```
Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefaultGlideFactor,bool bInDefaultEnablement)
```

AST · строки 889–893

```
890 Инициализирует — : FOscilatorNodeBase(InInstanceName, InInstanceID, FFactory::GetNodeInfo(), MakeShared<FFactory, ESPMode::ThreadSafe>(), InDefaultFrequency, InDefaultGlideFactor, bInDefaultEnablement)
891 Пустое тело функции.
```

<a id="sym-692323"></a>

## Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 895 · function

```
Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode(const FNodeInitData & InInitData)
```

AST · строки 895–897

```
896 Инициализирует — : FTriangleOscilatorNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, FFactory::GetNodeInfo().DefaultInterface), MakeShared<FNodeClassMetadata>(FFactory::GetNodeInfo()))
897 Пустое тело функции.
```

<a id="sym-692324"></a>

## Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 899 · function

```
Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 899–902

```
900 Инициализирует — : FOscilatorNodeBase(MoveTemp(InNodeData), MoveTemp(InMetadata), MakeShared<FFactory>())
901 Пустое тело функции.
```

<a id="sym-692325"></a>

## Metasound::FTriangleOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 904 · function

```
FNodeClassMetadata Metasound::FTriangleOscilatorNode::CreateNodeClassMetadata()
```

Возвращает результат FFactory::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает FFactory::GetNodeInfo()
```

<a id="sym-692326"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 909 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FTriangleOscilatorNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692327"></a>

## Metasound::FLfoOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 941 · function

```
const FVertexInterface & Metasound::FLfoOperator::GetVertexInterface()
```

Границы Ctags · строки 941–961

```
943 Объявляет — using namespace LfoVertexNames;
945 Объявляет — static const FVertexInterface Interface { FInputVertexInterface{ TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(LfoBaseFrequencyPin), 5.f), TInputDataVertex<FEnumLfoWaveshapeType>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveshapePin), (int32)ELfoWaveshapeType::Sine), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MinOutputValuePin), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MaxOutputValuePin), 1.0f), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(LfoPhaseResetPin)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(PhaseOffsetPin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(LfoPulseWidthPin), 0.5f) }, FOutputVertexInterface{ TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(LfoOutPin)) } };
960 Возвращает Interface
```

<a id="sym-692328"></a>

## Metasound::FLfoOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 963 · function

```
const FNodeClassMetadata & Metasound::FLfoOperator::GetNodeInfo()
```

Границы Ctags · строки 963–982

```
965 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("LFO"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_LfoNodeDisplayName", "LFO"); Info.Description = METASOUND_LOCTEXT("Metasound_LfoNodeDescription", "Low frequency oscillator < blockrate"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = LFOKeywords; return Info; };
980 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
981 Возвращает Info
```

<a id="sym-692329"></a>

## Metasound::FLfoOperator::GetNodeInfo::__anon7a3c1e710b02

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 966 · function

```
FNodeClassMetadata Metasound::FLfoOperator::GetNodeInfo::__anon7a3c1e710b02()
```

Лямбда AST · строки 966–979

```
965 Захват лямбды — []
967 Объявляет — FNodeClassMetadata Info;
968 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("LFO"), StandardNodes::AudioVariant }
969 Записывает в Info.MajorVersion значение 1
970 Записывает в Info.MinorVersion значение 0
971 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_LfoNodeDisplayName", "LFO")
972 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_LfoNodeDescription", "Low frequency oscillator < blockrate")
973 Записывает в Info.Author значение PluginAuthor
974 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
975 Записывает в Info.DefaultInterface значение GetVertexInterface()
976 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
977 Записывает в Info.Keywords значение LFOKeywords
978 Возвращает Info
```

<a id="sym-692330"></a>

## Metasound::FLfoOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 984 · function

```
TUniquePtr<IOperator> Metasound::FLfoOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 984–1002

```
986 Объявляет — const FLfoNode& Node = static_cast<const FLfoNode&>(InParams.Node);
987 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
988 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
990 Объявляет — using namespace LfoVertexNames;
992 Возвращает MakeUnique<FLfoOperator>( Settings , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(LfoBaseFrequencyPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<FEnumLfoWaveshapeType>(METASOUND_GET_PARAM_NAME(WaveshapePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MinOutputValuePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MaxOutputValuePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(LfoPhaseResetPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(LfoPulseWidthPin), Settings) )
```

<a id="sym-692331"></a>

## Metasound::FLfoOperator::FLfoOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1004 · function

```
Metasound::FLfoOperator::FLfoOperator(const FOperatorSettings & InSettings,FFloatReadRef && InFrequency,FEnumLfoWaveshapeTypeReadRef && InType,FFloatReadRef && InMinValue,FFloatReadRef && InMaxValue,FTriggerReadRef && InPhaseReset,FFloatReadRef && InPhaseOffset,FFloatReadRef && InPulseWidth)
```

AST · строки 1004–1018

```
1006 Инициализирует — : BlockRate{InSettings.GetActualBlockRate()} , Phase{0.0f} , Frequency{MoveTemp(InFrequency)} , Waveshape{MoveTemp(InType)} , MinValue{MoveTemp(InMinValue)} , MaxValue{MoveTemp(InMaxValue)} , PhaseReset{MoveTemp(InPhaseReset)} , PhaseOffset{MoveTemp(InPhaseOffset)} , PulseWidth{MoveTemp(InPulseWidth)} , Output{FFloatWriteRef::CreateNew(0.f)}
1017 Вызывает ResetPhase()
```

<a id="sym-692332"></a>

## Metasound::FLfoOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1020 · function

```
void Metasound::FLfoOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 1020–1031

```
1022 Объявляет — using namespace LfoVertexNames;
1024 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LfoBaseFrequencyPin), Frequency)
1025 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(WaveshapePin), Waveshape)
1026 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MinOutputValuePin), MinValue)
1027 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MaxOutputValuePin), MaxValue)
1028 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(PhaseOffsetPin), PhaseOffset)
1029 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LfoPhaseResetPin), PhaseReset)
1030 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LfoPulseWidthPin), PulseWidth)
```

<a id="sym-692333"></a>

## Metasound::FLfoOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1033 · function

```
void Metasound::FLfoOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 1033–1038

```
1035 Объявляет — using namespace LfoVertexNames;
1037 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LfoOutPin), Output)
```

<a id="sym-692334"></a>

## Metasound::FLfoOperator::ResetPhase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1040 · function

```
void Metasound::FLfoOperator::ResetPhase()
```

AST · строки 1040–1044

```
1042 Объявляет — float ClampedDegrees = FMath::Clamp(*PhaseOffset, 0.f, 360.f);
1043 Записывает в Phase значение ClampedDegrees / 360.f
```

<a id="sym-692335"></a>

## Metasound::FLfoOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1046 · function

```
void Metasound::FLfoOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 1046–1050

```
1048 Вызывает ResetPhase()
1049 Записывает в *Output значение 0.f
```

<a id="sym-692336"></a>

## Metasound::FLfoOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1052 · function

```
void Metasound::FLfoOperator::Execute()
```

AST · строки 1052–1108

```
1054 Объявляет — using namespace Generators;
1057 Объявляет — const float Nyquist = BlockRate / 2.f;
1058 Объявляет — const float ClampedFreq = FMath::Clamp(*Frequency, 0.f, Nyquist);
1059 Объявляет — const float DeltaPhase = ClampedFreq * (1.f / BlockRate);
1060 Объявляет — const float ClampPulseWidth = FMath::Clamp(*PulseWidth, 0.f, 1.f);
1062 Объявляет — FGeneratorArgs Args{ BlockRate, ClampedFreq, 0.0f, ClampPulseWidth };
1065 Если (PhaseReset->IsTriggeredInBlock())
1067   Вызывает ResetPhase()
1071 Вызывает Wrap(Phase)
1073 Объявляет — float Value = 0.f;
1074 Выбор ветви — switch (*Waveshape)
1076   Ветка ELfoWaveshapeType::Sine
1078     Записывает в Value значение SineGenerator(Phase, DeltaPhase, Args)
1079     Выходит из ближайшего цикла или switch — break;
1081   Ветка ELfoWaveshapeType::Saw
1083     Записывает в Value значение SawGenerator(Phase, DeltaPhase, Args)
1084     Выходит из ближайшего цикла или switch — break;
1086   Ветка ELfoWaveshapeType::Triangle
1088     Записывает в Value значение TriangleGenerator(Phase, DeltaPhase, Args)
1089     Выходит из ближайшего цикла или switch — break;
1091   Ветка ELfoWaveshapeType::Square
1093     Записывает в Value значение SquareGenerator(Phase, DeltaPhase, Args)
1094     Выходит из ближайшего цикла или switch — break;
1096   Ветка default
1098     Вызывает checkNoEntry()
1099     Выходит из ближайшего цикла или switch — break;
1103 Записывает в Value значение FMath::GetMappedRangeValueClamped(FVector2f{ -1.0f, 1.0f }, FVector2f{ *MinValue, *MaxValue }, Value)
1105 Записывает в *Output значение Value
1107 Обновляет Phase операцией += с DeltaPhase
```

<a id="sym-692337"></a>

## Metasound::FLfoNode::FLfoNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1130 · function

```
Metasound::FLfoNode::FLfoNode(const FNodeInitData & InInitData)
```

AST · строки 1130–1132

```
1131 Инициализирует — : FNodeFacade(InInitData.InstanceName, InInitData.InstanceID, TFacadeOperatorClass<FLfoOperator>())
1132 Пустое тело функции.
```

<a id="sym-692338"></a>

## Metasound::FLfoNode::FLfoNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1134 · function

```
Metasound::FLfoNode::FLfoNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 1134–1137

```
1135 Инициализирует — : FNodeFacade(MoveTemp(InNodeData), MoveTemp(InMetadata), TFacadeOperatorClass<FLfoOperator>())
1136 Пустое тело функции.
```

<a id="sym-692339"></a>

## Metasound::FLfoNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1139 · function

```
FNodeClassMetadata Metasound::FLfoNode::CreateNodeClassMetadata()
```

Возвращает результат FLfoOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1142

```
1141 Возвращает FLfoOperator::GetNodeInfo()
```

<a id="sym-692340"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillatorNodes.cpp, строка 1144 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FLfoNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692341"></a>

## Metasound::Generators::FWrapPhase::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 44 · function

```
void Metasound::Generators::FWrapPhase::operator ()(float & InPhase) const
```

AST · строки 44–55

```
46 Если (InPhase >= 1.f)
48   Обновляет InPhase операцией -= с FMath::TruncToFloat(InPhase)
51 Если (InPhase < 0.0f)
53   Обновляет InPhase операцией -= с FMath::TruncToFloat(InPhase) + 1.f
```

<a id="sym-692342"></a>

## Metasound::Generators::FPhaseLetClimb::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 61 · function

```
void Metasound::Generators::FPhaseLetClimb::operator ()(const float &) const
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-692343"></a>

## Metasound::Generators::PolySmoothSaw

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 67 · function

```
float Metasound::Generators::PolySmoothSaw(const float InPhase,const float InPhaseDelta)
```

AST · строки 67–87

```
69 Объявляет — float Output = 0.0f;
70 Объявляет — float AbsolutePhaseDelta = FMath::Abs(InPhaseDelta);
73 Если (InPhase > 1.0f - AbsolutePhaseDelta)
75   Объявляет — const float Dist = (InPhase - 1.0f) / AbsolutePhaseDelta;
76   Записывает в Output значение -Dist * Dist - 2.0f * Dist - 1.0f
79 Иначе
79   Если (InPhase < AbsolutePhaseDelta)
82     Объявляет — const float Dist = InPhase / AbsolutePhaseDelta;
83     Записывает в Output значение Dist * Dist - 2.0f * Dist + 1.0f
86 Возвращает Output
```

<a id="sym-692344"></a>

## Metasound::Generators::TGenerateBlock::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 102 · function

```
void Metasound::Generators::TGenerateBlock::operator ()(const FGeneratorArgs & InArgs)
```

AST · строки 102–189

```
104 Объявляет — int32 RemainingSamplesInBlock = InArgs.AlignedBuffer.Num();
105 Объявляет — float* Out = InArgs.AlignedBuffer.GetData();
106 Объявляет — const float OneOverSampleRate = 1.f / InArgs.SampleRate;
109 Если (InArgs.BiPolar)
112   Если (FMath::IsNearlyEqual(InArgs.FrequencyHz, CurrentFreq) || CurrentFreq < 0.f || FMath::IsNearlyEqual(InArgs.GlideEaseFactor, 1.0f))
114     Записывает в CurrentFreq значение InArgs.FrequencyHz
115     Объявляет — const float DeltaPhase = InArgs.FrequencyHz * OneOverSampleRate;
116     Цикл с условием — while (RemainingSamplesInBlock > 0)
118       Вызывает Wrap(Phase)
120       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
121       Записывает в *Out++ значение Output
123       Обновляет Phase операцией += с DeltaPhase
125       Операция — RemainingSamplesInBlock--
128   Иначе
130     Цикл с условием — while (RemainingSamplesInBlock > 0)
132       Вызывает Wrap(Phase)
134       Объявляет — const float DeltaPhase = CurrentFreq * OneOverSampleRate;
136       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
137       Записывает в *Out++ значение Output
139       Обновляет Phase операцией += с DeltaPhase
142       Записывает в CurrentFreq значение CurrentFreq + InArgs.GlideEaseFactor * (InArgs.FrequencyHz - CurrentFreq)
144       Операция — RemainingSamplesInBlock--
148 Иначе
151   Если (FMath::IsNearlyEqual(InArgs.FrequencyHz, CurrentFreq) || CurrentFreq < 0.f || FMath::IsNearlyEqual(InArgs.GlideEaseFactor, 1.0f))
153     Записывает в CurrentFreq значение InArgs.FrequencyHz
154     Объявляет — const float DeltaPhase = InArgs.FrequencyHz * OneOverSampleRate;
155     Цикл с условием — while (RemainingSamplesInBlock > 0)
157       Вызывает Wrap(Phase)
159       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
160       Записывает в Output значение Audio::GetUnipolar(Output)
161       Записывает в *Out++ значение Output
163       Обновляет Phase операцией += с DeltaPhase
165       Операция — RemainingSamplesInBlock--
168   Иначе
170     Цикл с условием — while (RemainingSamplesInBlock > 0)
172       Вызывает Wrap(Phase)
174       Объявляет — const float DeltaPhase = CurrentFreq * OneOverSampleRate;
176       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
177       Записывает в Output значение Audio::GetUnipolar(Output)
178       Записывает в *Out++ значение Output
180       Обновляет Phase операцией += с DeltaPhase
183       Записывает в CurrentFreq значение CurrentFreq + InArgs.GlideEaseFactor * (InArgs.FrequencyHz - CurrentFreq)
185       Операция — RemainingSamplesInBlock--
```

<a id="sym-692345"></a>

## Metasound::Generators::TGenerateBlockFM::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 206 · function

```
void Metasound::Generators::TGenerateBlockFM::operator ()(const FGeneratorArgs & InArgs)
```

AST · строки 206–303

```
208 Объявляет — float Nyquist = InArgs.SampleRate / 2.0f;
209 Объявляет — int32 RemainingSamplesInBlock = InArgs.AlignedBuffer.Num();
210 Объявляет — float* Out = InArgs.AlignedBuffer.GetData();
211 Объявляет — const float* FM = InArgs.FM.GetData();
212 Объявляет — const float OneOverSampleRate = 1.f / InArgs.SampleRate;
215 Если (InArgs.BiPolar)
218   Если (FMath::IsNearlyEqual(InArgs.FrequencyHz, CurrentFreq) || CurrentFreq < 0.f || FMath::IsNearlyEqual(InArgs.GlideEaseFactor, 1.0f))
220     Цикл с условием — while (RemainingSamplesInBlock > 0)
222       Объявляет — const float PerSampleFreq = FMath::Clamp(InArgs.FrequencyHz + *FM++, -Nyquist, Nyquist);
223       Объявляет — const float DeltaPhase = PerSampleFreq * OneOverSampleRate;
225       Вызывает Wrap(Phase)
227       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
228       Записывает в *Out++ значение Output
230       Обновляет Phase операцией += с DeltaPhase
232       Операция — RemainingSamplesInBlock--
235     Записывает в CurrentFreq значение InArgs.FrequencyHz
237   Иначе
239     Цикл с условием — while (RemainingSamplesInBlock > 0)
241       Объявляет — const float ModulatedFreqSum = FMath::Clamp(CurrentFreq + *FM++, -Nyquist, Nyquist);
242       Объявляет — const float DeltaPhase = ModulatedFreqSum * OneOverSampleRate;
244       Вызывает Wrap(Phase)
246       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
247       Записывает в *Out++ значение Output
249       Обновляет Phase операцией += с DeltaPhase
252       Записывает в CurrentFreq значение CurrentFreq + InArgs.GlideEaseFactor * (InArgs.FrequencyHz - CurrentFreq)
254       Операция — RemainingSamplesInBlock--
258 Иначе
261   Если (FMath::IsNearlyEqual(InArgs.FrequencyHz, CurrentFreq) || CurrentFreq < 0.f || FMath::IsNearlyEqual(InArgs.GlideEaseFactor, 1.0f))
263     Цикл с условием — while (RemainingSamplesInBlock > 0)
265       Объявляет — const float PerSampleFreq = InArgs.FrequencyHz + *FM++;
266       Объявляет — const float DeltaPhase = PerSampleFreq * OneOverSampleRate;
268       Вызывает Wrap(Phase)
270       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
271       Записывает в Output значение Audio::GetUnipolar(Output)
272       Записывает в *Out++ значение Output
274       Обновляет Phase операцией += с DeltaPhase
276       Операция — RemainingSamplesInBlock--
279     Записывает в CurrentFreq значение InArgs.FrequencyHz
281   Иначе
283     Цикл с условием — while (RemainingSamplesInBlock > 0)
285       Объявляет — const float ModulatedFreqSum = CurrentFreq + *FM++;
286       Объявляет — const float DeltaPhase = ModulatedFreqSum * OneOverSampleRate;
288       Вызывает Wrap(Phase)
290       Объявляет — float Output = Osc(Phase, DeltaPhase, InArgs);
291       Записывает в Output значение Audio::GetUnipolar(Output)
292       Записывает в *Out++ значение Output
294       Обновляет Phase операцией += с DeltaPhase
297       Записывает в CurrentFreq значение CurrentFreq + InArgs.GlideEaseFactor * (InArgs.FrequencyHz - CurrentFreq)
299       Операция — RemainingSamplesInBlock--
```

<a id="sym-692346"></a>

## Metasound::Generators::FSinfGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 309 · function

```
float Metasound::Generators::FSinfGenerator::operator ()(float InPhase,float,const FGeneratorArgs &)
```

Возвращает результат FMath::Sin с аргументами InPhase * UE_TWO_PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает FMath::Sin(InPhase * UE_TWO_PI)
```

<a id="sym-692347"></a>

## Metasound::Generators::FBhaskaraGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 316 · function

```
float Metasound::Generators::FBhaskaraGenerator::operator ()(float InPhase,float,const FGeneratorArgs &) const
```

AST · строки 316–322

```
318 Объявляет — const float PhaseRadians = InPhase * UE_TWO_PI;
320 Объявляет — float InBhaskaraDomain = (PhaseRadians < 0) ? PhaseRadians + UE_PI : PhaseRadians - UE_PI;
321 Возвращает Audio::FastSin3(InBhaskaraDomain)
```

<a id="sym-692348"></a>

## Metasound::Generators::FSineWaveTableGenerator::GetWaveTable

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 326 · function

```
const TArray<float> & Metasound::Generators::FSineWaveTableGenerator::GetWaveTable()
```

Границы Ctags · строки 326–345

```
328 Объявляет — auto MakeSineTable = []() -> const TArray<float> { int32 TableSize = 4096; // Generate the table TArray<float> WaveTable; WaveTable.AddUninitialized(TableSize); float* WaveTableData = WaveTable.GetData(); for (int32 i = 0; i < TableSize; ++i) { float Phase = (float)i / TableSize; WaveTableData[i] = FMath::Sin(Phase * UE_TWO_PI); } return WaveTable; };
343 Объявляет — static const TArray<float> SineWaveTable = MakeSineTable();
344 Возвращает SineWaveTable
```

<a id="sym-692349"></a>

## Metasound::Generators::FSineWaveTableGenerator::GetWaveTable::__anonce22b6900102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 329 · function

```
const TArray<float> Metasound::Generators::FSineWaveTableGenerator::GetWaveTable::__anonce22b6900102()
```

Лямбда AST · строки 329–341

```
328 Захват лямбды — []
330 Объявляет — int32 TableSize = 4096;
332 Объявляет — TArray<float> WaveTable;
333 Вызывает WaveTable.AddUninitialized(TableSize)
334 Объявляет — float* WaveTableData = WaveTable.GetData();
335 Цикл — for (int32 i = 0; i < TableSize; ++i)
337   Объявляет — float Phase = (float)i / TableSize;
338   Записывает в WaveTableData[i] значение FMath::Sin(Phase * UE_TWO_PI)
340 Возвращает WaveTable
```

<a id="sym-692350"></a>

## Metasound::Generators::FSineWaveTableGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 347 · function

```
float Metasound::Generators::FSineWaveTableGenerator::operator ()(float InPhase,float,const FGeneratorArgs &) const
```

AST · строки 347–358

```
349 Объявляет — const TArray<float>& WaveTable = GetWaveTable();
350 Объявляет — int32 NumEntries = WaveTable.Num();
351 Объявляет — float FractionalPhase = FMath::Wrap(InPhase, 0.0f, 1.0f);
352 Объявляет — int32 TableIndex = (int32)(FractionalPhase * NumEntries + 0.5f);
353 Если (TableIndex >= NumEntries)
355   Записывает в TableIndex значение 0
357 Возвращает WaveTable[TableIndex]
```

<a id="sym-692351"></a>

## Metasound::Generators::F2DRotatorGenerateBlock::F2DRotatorGenerateBlock

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 364 · function

```
Metasound::Generators::F2DRotatorGenerateBlock::F2DRotatorGenerateBlock(float InStartingLinearPhase)
```

AST · строки 364–366

```
365 Инициализирует — : Rotator{ UE_TWO_PI * InStartingLinearPhase }
366 Пустое тело функции.
```

<a id="sym-692352"></a>

## Metasound::Generators::F2DRotatorGenerateBlock::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 367 · function

```
void Metasound::Generators::F2DRotatorGenerateBlock::operator ()(const FGeneratorArgs & Args)
```

AST · строки 367–374

```
369 Вызывает Rotator.GenerateBuffer(Args.SampleRate, Args.FrequencyHz, Args.AlignedBuffer.GetData(), Args.AlignedBuffer.Num())
370 Если (!Args.BiPolar)
372   Вызывает Audio::ConvertBipolarBufferToUnipolar(Args.AlignedBuffer.GetData(), Args.AlignedBuffer.Num())
```

<a id="sym-692353"></a>

## Metasound::Generators::FSawGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 389 · function

```
float Metasound::Generators::FSawGenerator::operator ()(float InPhase,float,const FGeneratorArgs &)
```

AST · строки 389–392

```
391 Возвращает -1.f + (2.f * InPhase)
```

<a id="sym-692354"></a>

## Metasound::Generators::FSawPolySmoothGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 396 · function

```
float Metasound::Generators::FSawPolySmoothGenerator::operator ()(float InPhase,float InPhaseDelta,const FGeneratorArgs &)
```

AST · строки 396–404

```
399 Объявляет — constexpr float OneOverTanhOnePointFive = 1.10479139f;
400 Объявляет — float Output = Audio::GetBipolar(InPhase);
401 Записывает в Output значение Audio::FastTanh(1.5f * Output) * OneOverTanhOnePointFive
402 Обновляет Output операцией += с PolySmoothSaw(InPhase, InPhaseDelta)
403 Возвращает Output
```

<a id="sym-692355"></a>

## Metasound::Generators::FSquareGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 416 · function

```
float Metasound::Generators::FSquareGenerator::operator ()(float InPhase,float InPhaseDelta,const FGeneratorArgs & InArgs)
```

AST · строки 416–421

```
418 Объявляет — const float PulseWidthToUse = (InPhaseDelta >= 0) ? InArgs.PulseWidth : 1 - InArgs.PulseWidth;
420 Возвращает InPhase >= PulseWidthToUse ? 1.f : -1.f
```

<a id="sym-692356"></a>

## Metasound::Generators::FSquarePolysmoothGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 425 · function

```
float Metasound::Generators::FSquarePolysmoothGenerator::operator ()(float InPhase,float InPhaseDelta,const FGeneratorArgs & InArgs)
```

AST · строки 425–468

```
431 Объявляет — float SquareSaw1 = Audio::GetBipolar(InPhase);
432 Обновляет SquareSaw1 операцией += с PolySmoothSaw(InPhase, InPhaseDelta)
435 Объявляет — float NewPhase = 0.0f;
436 Если (InPhaseDelta > 0.0f)
438   Записывает в NewPhase значение InPhase + InArgs.PulseWidth
439   Если (NewPhase >= 1.0f)
441     Обновляет NewPhase операцией -= с 1.0f
444 Иначе
446   Записывает в NewPhase значение InPhase - InArgs.PulseWidth
447   Если (NewPhase <= 0.0f)
449     Обновляет NewPhase операцией += с 1.0f
453 Объявляет — float SquareSaw2 = Audio::GetBipolar(NewPhase);
454 Обновляет SquareSaw2 операцией += с PolySmoothSaw(NewPhase, InPhaseDelta)
460 Если (InPhaseDelta > 0.0)
462   Возвращает SquareSaw1 - SquareSaw2 + 2.0f * (InArgs.PulseWidth - 0.5f)
464 Иначе
466   Возвращает SquareSaw1 - SquareSaw2 + 2.0f * (0.5f - InArgs.PulseWidth)
```

<a id="sym-692357"></a>

## Metasound::Generators::FTriangleGenerator::operator ()

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundOscillators.h, строка 480 · function

```
float Metasound::Generators::FTriangleGenerator::operator ()(float InPhase,float InPhaseDelta,const FGeneratorArgs & InArgs)
```

AST · строки 480–485

```
482 Объявляет — constexpr float OneOverFastAsinHalfPi = 1.f / 1.5707963050f;
483 Объявляет — const float PhaseRadians = (InPhase * UE_TWO_PI);
484 Возвращает FMath::FastAsin(Audio::FastSin3(PhaseRadians - UE_PI)) * OneOverFastAsinHalfPi
```

<a id="sym-692358"></a>

## Metasound::SanitizeFloatInput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 39 · function

```
float Metasound::SanitizeFloatInput(const float In,const float InMaxMultiple)
```

Возвращает результат FMath::Clamp с аргументами In, FLT_MIN / InMaxMultiple, FLT_MAX / InMaxMultiple. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FMath::Clamp(In, FLT_MIN / InMaxMultiple, FLT_MAX / InMaxMultiple)
```

<a id="sym-692359"></a>

## Metasound::TBasePerlinNoiseOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 53 · function

```
const FVertexInterface & Metasound::TBasePerlinNoiseOperator::GetVertexInterface()
```

Границы Ctags · строки 53–74

```
55 Объявляет — using namespace PerlinNoiseVertexNames;
57 Объявляет — static const FVertexInterface Interface { FInputVertexInterface { TInputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME_AND_METADATA(XPin)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(OctavesPin), 1), TInputConstructorVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OffsetPin), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MinValuePin), -1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MaxValuePin), 1.0f), }, FOutputVertexInterface { TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputScaledPin)), TOutputDataVertex<TDataClass>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputNormalizedPin)), } };
73 Возвращает Interface
```

<a id="sym-692360"></a>

## Metasound::TBasePerlinNoiseOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 76 · function

```
const FNodeClassMetadata & Metasound::TBasePerlinNoiseOperator::GetNodeInfo()
```

Границы Ctags · строки 76–95

```
79 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = TThisType::CreateNodeInfo(); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.CategoryHierarchy.Emplace(NodeCategories::RandomUtils); Info.Keywords.Emplace(METASOUND_LOCTEXT("Metasound_PerlinNoiseNodeKeywordRandom", "Random")); Info.Keywords.Emplace(METASOUND_LOCTEXT("Metasound_PerlinNoiseNodeKeywordRand", "Rand")); return Info; };
93 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
94 Возвращает Info
```

<a id="sym-692361"></a>

## Metasound::TBasePerlinNoiseOperator::GetNodeInfo::__anoncb1e1d6a0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 80 · function

```
FNodeClassMetadata Metasound::TBasePerlinNoiseOperator::GetNodeInfo::__anoncb1e1d6a0102()
```

Лямбда AST · строки 80–92

```
79 Захват лямбды — []
81 Объявляет — FNodeClassMetadata Info = TThisType::CreateNodeInfo();
82 Записывает в Info.MajorVersion значение 1
83 Записывает в Info.MinorVersion значение 0
84 Записывает в Info.Author значение PluginAuthor
85 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
86 Записывает в Info.DefaultInterface значение GetVertexInterface()
87 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
88 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::RandomUtils)
89 Вызывает Info.Keywords.Emplace(METASOUND_LOCTEXT("Metasound_PerlinNoiseNodeKeywordRandom", "Random"))
90 Вызывает Info.Keywords.Emplace(METASOUND_LOCTEXT("Metasound_PerlinNoiseNodeKeywordRand", "Rand"))
91 Возвращает Info
```

<a id="sym-692362"></a>

## Metasound::TBasePerlinNoiseOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 107 · function

```
TUniquePtr<IOperator> Metasound::TBasePerlinNoiseOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 107–124

```
109 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
110 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
112 Объявляет — using namespace PerlinNoiseVertexNames;
113 Объявляет — FPinReadRefs Pins { InputData.GetOrCreateDefaultDataReadReference<TDataClass>(METASOUND_GET_PARAM_NAME(XPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(OctavesPin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MinValuePin), Settings) , InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MaxValuePin), Settings) , InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(XPin)) , InputData.GetOrCreateDefaultValue<float>(METASOUND_GET_PARAM_NAME(OffsetPin), Settings) };
123 Возвращает MakeUnique<TThisType>(InParams, MoveTemp(Pins))
```

<a id="sym-692363"></a>

## Metasound::TBasePerlinNoiseOperator::TBasePerlinNoiseOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 126 · function

```
Metasound::TBasePerlinNoiseOperator::TBasePerlinNoiseOperator(const FBuildOperatorParams & InParams,FPinReadRefs && InPins)
```

AST · строки 126–132

```
127 Инициализирует — : Pins{ MoveTemp(InPins) } , OutputScaled{ TThisType::CreateOutputWriteRef(InParams.OperatorSettings) } , OutputNormalized{ TThisType::CreateOutputWriteRef(InParams.OperatorSettings) }
131 Вызывает Reset(InParams)
```

<a id="sym-692364"></a>

## Metasound::TBasePerlinNoiseOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 134 · function

```
void Metasound::TBasePerlinNoiseOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 134–150

```
137 Если (FMath::IsNearlyEqual(Pins.Offset, -1.f))
139   Записывает в Pins.Offset значение FMath::FRand()
142 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
143 Записывает в NumFramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
145 Вызывает check(SampleRate > 0)
146 Вызывает check(NumFramesPerBlock > 0)
148 Вызывает TThisType::ResetOutputWriteRef(OutputScaled)
149 Вызывает TThisType::ResetOutputWriteRef(OutputNormalized)
```

<a id="sym-692365"></a>

## Metasound::TBasePerlinNoiseOperator::Bind

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 152 · function

```
void Metasound::TBasePerlinNoiseOperator::Bind(FVertexInterfaceData & InVertexData) const
```

AST · строки 152–156

```
155 Объявляет — FOutputVertexInterfaceData& Outputs = InVertexData.GetOutputs();
```

<a id="sym-692366"></a>

## Metasound::TBasePerlinNoiseOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 158 · function

```
void Metasound::TBasePerlinNoiseOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 158–166

```
160 Объявляет — using namespace PerlinNoiseVertexNames;
161 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(XPin), Pins.X)
162 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(OffsetPin), Pins.Offset)
163 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OctavesPin), Pins.Octaves)
164 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MinValuePin), Pins.MinValue)
165 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MaxValuePin), Pins.MaxValue)
```

<a id="sym-692367"></a>

## Metasound::TBasePerlinNoiseOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 168 · function

```
void Metasound::TBasePerlinNoiseOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 168–173

```
170 Объявляет — using namespace PerlinNoiseVertexNames;
171 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputScaledPin), OutputScaled)
172 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputNormalizedPin), OutputNormalized)
```

<a id="sym-692368"></a>

## Metasound::TBasePerlinNoiseOperator::AccumulateTime

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 175 · function

```
void Metasound::TBasePerlinNoiseOperator::AccumulateTime()
```

AST · строки 175–178

```
177 Обновляет NumFramesElapsed операцией += с NumFramesPerBlock
```

<a id="sym-692369"></a>

## Metasound::TBasePerlinNoiseOperator::GetElapsedTimeInSeconds

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 179 · function

```
float Metasound::TBasePerlinNoiseOperator::GetElapsedTimeInSeconds() const
```

AST · строки 179–182

```
181 Возвращает static_cast<float>(NumFramesElapsed / SampleRate)
```

<a id="sym-692370"></a>

## Metasound::FPerlinControlRate::CreateOutputWriteRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 200 · function

```
FFloatWriteRef Metasound::FPerlinControlRate::CreateOutputWriteRef(const FOperatorSettings & InSettings)
```

Возвращает результат FFloatWriteRef::CreateNew с аргументами 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает FFloatWriteRef::CreateNew(0.f)
```

<a id="sym-692371"></a>

## Metasound::FPerlinControlRate::ResetOutputWriteRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 201 · function

```
void Metasound::FPerlinControlRate::ResetOutputWriteRef(FFloatWriteRef & WriteRef)
```

AST · строки 201–201

```
201 Записывает в *WriteRef значение 0
```

<a id="sym-692372"></a>

## Metasound::FPerlinControlRate::CreateNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 203 · function

```
FNodeClassMetadata Metasound::FPerlinControlRate::CreateNodeInfo()
```

AST · строки 203–210

```
205 Объявляет — FNodeClassMetadata Info;
206 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Perlin Noise (float)"), StandardNodes::AudioVariant }
207 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_PerlinNoiseFloatNodeDisplayName", "Perlin Noise (float)")
208 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_PerlinNoiseFloatNodeDescription", "Generates 1D Perlin \"Value noise\" at control rate")
209 Возвращает Info
```

<a id="sym-692373"></a>

## Metasound::FPerlinControlRate::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 212 · function

```
void Metasound::FPerlinControlRate::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление BaseClass::Reset с аргументами InParams. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает BaseClass::Reset(InParams)
```

<a id="sym-692374"></a>

## Metasound::FPerlinControlRate::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 217 · function

```
void Metasound::FPerlinControlRate::Execute()
```

AST · строки 217–249

```
220 Объявляет — const float X = Pins.bXConnected ? *Pins.X : GetElapsedTimeInSeconds();
225 Объявляет — int32 OctavesClamped = FMath::Clamp(*Pins.Octaves, 1, MaxOctaves);
228 Объявляет — float OffsetClamped = SanitizeFloatInput(Pins.Offset, 2.f);
229 Объявляет — float XClamped = SanitizeFloatInput(X, 2.f);
232 Объявляет — float MaxFreq = (float)(1UL << OctavesClamped);
233 Объявляет — float Sum = OffsetClamped + XClamped;
234 Объявляет — float SumClamped = SanitizeFloatInput(Sum, MaxFreq);
237 Объявляет — const float ValueNoise = Audio::PerlinValueNoise1D(SumClamped, OctavesClamped);
240 Объявляет — const float ScaledValue = FMath::GetMappedRangeValueClamped( FVector2f{ -1.0f, 1.0f }, FVector2f{ *Pins.MinValue, *Pins.MaxValue }, ValueNoise);
245 Записывает в *OutputScaled значение ScaledValue
246 Записывает в *OutputNormalized значение ValueNoise
248 Вызывает AccumulateTime()
```

<a id="sym-692375"></a>

## Metasound::FPerlinAudioRate::CreateOutputWriteRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 258 · function

```
FAudioBufferWriteRef Metasound::FPerlinAudioRate::CreateOutputWriteRef(const FOperatorSettings & InSettings)
```

Возвращает результат FAudioBufferWriteRef::CreateNew с аргументами InSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает FAudioBufferWriteRef::CreateNew(InSettings)
```

<a id="sym-692376"></a>

## Metasound::FPerlinAudioRate::ResetOutputWriteRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 259 · function

```
void Metasound::FPerlinAudioRate::ResetOutputWriteRef(FAudioBufferWriteRef & WriteRef)
```

Передаёт управление WriteRef->Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает WriteRef->Zero()
```

<a id="sym-692377"></a>

## Metasound::FPerlinAudioRate::CreateNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 261 · function

```
FNodeClassMetadata Metasound::FPerlinAudioRate::CreateNodeInfo()
```

AST · строки 261–268

```
263 Объявляет — FNodeClassMetadata Info;
264 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Perlin Noise (audio)"), StandardNodes::AudioVariant }
265 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_PerlinNoiseAudioNodeDisplayName", "Perlin Noise (audio)")
266 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_PerlinNoiseAudioNodeDescription", "Generates 1D Perlin \"Value noise\" at audio rate")
267 Возвращает Info
```

<a id="sym-692378"></a>

## Metasound::FPerlinAudioRate::FPerlinAudioRate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 270 · function

```
Metasound::FPerlinAudioRate::FPerlinAudioRate(const FBuildOperatorParams & InParams,FPinReadRefs && InPins)
```

AST · строки 270–274

```
271 Инициализирует — : BaseClass{ InParams, MoveTemp(InPins) } , TimeBuffer{ InPins.bXConnected ? 0 : InParams.OperatorSettings.GetNumFramesPerBlock() }
273 Пустое тело функции.
```

<a id="sym-692379"></a>

## Metasound::FPerlinAudioRate::GenerateTimeArray

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 276 · function

```
void Metasound::FPerlinAudioRate::GenerateTimeArray()
```

AST · строки 276–286

```
279 Объявляет — float* TimePtr = TimeBuffer.GetData();
280 Объявляет — const float SampleRateReciprocal = 1.f / SampleRate;
281 Объявляет — const int32 StopTime = NumFramesElapsed + NumFramesPerBlock;
282 Цикл — for (int32 i = NumFramesElapsed; i < StopTime; ++i)
284   Записывает в *TimePtr++ значение static_cast<float>(i * SampleRateReciprocal)
```

<a id="sym-692380"></a>

## Metasound::FPerlinAudioRate::GenerateScaledOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 288 · function

```
void Metasound::FPerlinAudioRate::GenerateScaledOutput()
```

AST · строки 288–300

```
290 Объявляет — float* ScaledPtr = OutputScaled->GetData();
291 Объявляет — const float* NormalizedPtr = OutputNormalized->GetData();
292 Объявляет — const FVector2f MinMax{ *Pins.MinValue, *Pins.MaxValue };
293 Объявляет — const FVector2f NormRange{ -1.0f, 1.0f };
295 Цикл — for (int32 i = 0; i < NumFramesPerBlock; ++i)
298   Записывает в *ScaledPtr++ значение FMath::GetMappedRangeValueClamped(NormRange, MinMax, *NormalizedPtr++)
```

<a id="sym-692381"></a>

## Metasound::FPerlinAudioRate::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 302 · function

```
void Metasound::FPerlinAudioRate::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление BaseClass::Reset с аргументами InParams. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает BaseClass::Reset(InParams)
```

<a id="sym-692382"></a>

## Metasound::FPerlinAudioRate::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 307 · function

```
void Metasound::FPerlinAudioRate::Execute()
```

AST · строки 307–328

```
310 Объявляет — const FAudioBuffer* XBuffer = Pins.X.Get();
311 Если (!Pins.bXConnected)
313   Вызывает GenerateTimeArray()
314   Записывает в XBuffer значение &TimeBuffer
317 Объявляет — int32 OctavesClamped = FMath::Clamp(*Pins.Octaves,1,MaxOctaves);
319 Вызывает Audio::PerlinValueNoise1DBuffer( *XBuffer, Pins.Offset, OctavesClamped, *OutputNormalized )
326 Вызывает GenerateScaledOutput()
327 Вызывает AccumulateTime()
```

<a id="sym-692383"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 337 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FControlRatePerlinNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692384"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPerlinNoiseNode.cpp, строка 338 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FAudioRatePerlinNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692385"></a>

## Metasound::FPlateReverbOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 68 · function

```
const FNodeClassMetadata & Metasound::FPlateReverbOperator::GetNodeInfo()
```

Границы Ctags · строки 68–92

```
70 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Plate Reverb", "Stereo" }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("PlateReverbStereoDisplayName", "Plate Reverb (Stereo)"), METASOUND_LOCTEXT("PlateReverbDesc", "Plate reverb with configurable early and late reflections."), PluginAuthor, PluginNodeMissingPrompt, GetVertexInterface(), { NodeCategories::Reverbs }, {}, FNodeDisplayStyle() }; return Metadata; };
90 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
91 Возвращает Metadata
```

<a id="sym-692386"></a>

## Metasound::FPlateReverbOperator::GetNodeInfo::__anone804e3be0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 71 · function

```
FNodeClassMetadata Metasound::FPlateReverbOperator::GetNodeInfo::__anone804e3be0102()
```

Лямбда AST · строки 71–88

```
70 Захват лямбды — []
72 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "Plate Reverb", "Stereo" }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("PlateReverbStereoDisplayName", "Plate Reverb (Stereo)"), METASOUND_LOCTEXT("PlateReverbDesc", "Plate reverb with configurable early and late reflections."), PluginAuthor, PluginNodeMissingPrompt, GetVertexInterface(), { NodeCategories::Reverbs }, {}, FNodeDisplayStyle() };
87 Возвращает Metadata
```

<a id="sym-692387"></a>

## Metasound::FPlateReverbOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 94 · function

```
const FVertexInterface & Metasound::FPlateReverbOperator::GetVertexInterface()
```

Границы Ctags · строки 94–123

```
96 Объявляет — static const Audio::FLateReflectionsFastSettings Defaults;
98 Объявляет — static const FVertexInterface Interface { FInputVertexInterface { TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Inputs::Bypass), false), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Inputs::InAudioLeft)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Inputs::InAudioRight)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Inputs::DryLevel), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Inputs::WetLevel), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsDelay), Defaults.LateDelayMsec), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsGainDb), Defaults.LateGainDB), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsBandwidth), Defaults.Bandwidth), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsDiffusion), Defaults.Diffusion), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsDampening), Defaults.Dampening), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsDecay), Defaults.Decay), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(PlateReverb::Inputs::LateReflectionsDensity), Defaults.Density) }, FOutputVertexInterface { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Outputs::OutAudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(PlateReverb::Outputs::OutAudioRight)) } };
122 Возвращает Interface
```

<a id="sym-692388"></a>

## Metasound::FPlateReverbOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 125 · function

```
TUniquePtr<IOperator> Metasound::FPlateReverbOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 125–144

```
127 Объявляет — FInputs Inputs { InParams.InputData.GetOrCreateDefaultDataReadReference<bool>(PlateReverb::Inputs::BypassName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(PlateReverb::Inputs::InAudioLeftName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(PlateReverb::Inputs::InAudioRightName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::DryLevelName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::WetLevelName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsDelayName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsGainDbName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsBandwidthName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsDiffusionName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsDampeningName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsDecayName, InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(PlateReverb::Inputs::LateReflectionsDensityName, InParams.OperatorSettings) };
143 Возвращает MakeUnique<FPlateReverbOperator>(InParams, MoveTemp(Inputs))
```

<a id="sym-692389"></a>

## Metasound::FPlateReverbOperator::FPlateReverbOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 148 · function

```
Metasound::FPlateReverbOperator::FPlateReverbOperator(const FBuildOperatorParams & BuildParams,FInputs && Inputs)
```

AST · строки 148–154

```
149 Инициализирует — : Inputs(MoveTemp(Inputs)) , Outputs({ FAudioBufferWriteRef::CreateNew(BuildParams.OperatorSettings), FAudioBufferWriteRef::CreateNew(BuildParams.OperatorSettings) }) , Reverb(BuildParams.OperatorSettings.GetSampleRate(), MaxReverbBufferSize)
153 Вызывает Reset(BuildParams)
```

<a id="sym-692390"></a>

## Metasound::FPlateReverbOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 156 · function

```
void Metasound::FPlateReverbOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 156–170

```
158 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::BypassName, Inputs.Bypass)
159 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::InAudioLeftName, Inputs.AudioLeft)
160 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::InAudioRightName, Inputs.AudioRight)
161 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::DryLevelName, Inputs.DryLevel)
162 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::WetLevelName, Inputs.WetLevel)
163 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsDelayName, Inputs.LateReflectionsDelay)
164 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsGainDbName, Inputs.LateReflectionsGainDb)
165 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsBandwidthName, Inputs.LateReflectionsBandwidth)
166 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsDiffusionName, Inputs.LateReflectionsDiffusion)
167 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsDampeningName, Inputs.LateReflectionsDampening)
168 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsDecayName, Inputs.LateReflectionsDecay)
169 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Inputs::LateReflectionsDensityName, Inputs.LateReflectionsDensity)
```

<a id="sym-692391"></a>

## Metasound::FPlateReverbOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 172 · function

```
void Metasound::FPlateReverbOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 172–176

```
174 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Outputs::OutAudioLeftName, Outputs.AudioLeft)
175 Вызывает InOutVertexData.BindReadVertex(PlateReverb::Outputs::OutAudioRightName, Outputs.AudioRight)
```

<a id="sym-692392"></a>

## Metasound::FPlateReverbOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 178 · function

```
void Metasound::FPlateReverbOperator::Reset(const FResetParams & Params)
```

AST · строки 178–182

```
180 Вызывает WorkBuffer.SetNumUninitialized(Params.OperatorSettings.GetNumFramesPerBlock())
181 Вызывает Reverb.FlushAudio()
```

<a id="sym-692393"></a>

## Metasound::FPlateReverbOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 184 · function

```
void Metasound::FPlateReverbOperator::Execute()
```

AST · строки 184–236

```
186 Если (*Inputs.Bypass != WasBypassed)
189   Если (*Inputs.Bypass)
191     Вызывает Reverb.FlushAudio()
194   Записывает в WasBypassed значение *Inputs.Bypass
198 Если (*Inputs.Bypass)
200   Вызывает FMemory::Memcpy(Outputs.AudioLeft->GetData(), Inputs.AudioLeft->GetData(), Inputs.AudioLeft->Num() * sizeof(float))
201   Вызывает FMemory::Memcpy(Outputs.AudioRight->GetData(), Inputs.AudioRight->GetData(), Inputs.AudioRight->Num() * sizeof(float))
202   Завершает вызов без значения
207 Вызывает Audio::ArraySum(*Inputs.AudioLeft, *Inputs.AudioRight, WorkBuffer)
209 Объявляет — const float CurrentWetLevel = FMath::Clamp(*Inputs.WetLevel, 0.0f, 1.0f);
213 Если (LastWetLevel >= 0.0f && !FMath::IsNearlyEqual(CurrentWetLevel, LastWetLevel))
215   Объявляет — const float From = LastWetLevel * 0.5f;
216   Объявляет — const float To = CurrentWetLevel * 0.5f;
217   Вызывает Audio::ArrayFade(WorkBuffer, From, To)
219 Иначе
221   Вызывает Audio::ArrayMultiplyByConstantInPlace(WorkBuffer, CurrentWetLevel * 0.5f)
224 Записывает в LastWetLevel значение CurrentWetLevel
227 Вызывает UpdateSettingsIfChanged()
230 Вызывает Reverb.ProcessAudio(WorkBuffer, 1, *Outputs.AudioLeft, *Outputs.AudioRight)
233 Объявляет — const float DryLevel = FMath::Clamp(*Inputs.DryLevel, 0.0f, 1.0f);
234 Вызывает Audio::ArrayMixIn(*Inputs.AudioLeft, *Outputs.AudioLeft, DryLevel)
235 Вызывает Audio::ArrayMixIn(*Inputs.AudioRight, *Outputs.AudioRight, DryLevel)
```

<a id="sym-692394"></a>

## Metasound::FPlateReverbOperator::UpdateSettingsIfChanged

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundPlateReverbNode.cpp, строка 239 · function

```
void Metasound::FPlateReverbOperator::UpdateSettingsIfChanged()
```

AST · строки 239–283

```
241 Объявляет — bool SettingsChanged = false;
243 Если (*Inputs.LateReflectionsDelay != CurrentSettings.LateDelayMsec)
245   Записывает в CurrentSettings.LateDelayMsec значение *Inputs.LateReflectionsDelay
246   Записывает в SettingsChanged значение true
248 Если (*Inputs.LateReflectionsGainDb != CurrentSettings.LateGainDB)
250   Записывает в CurrentSettings.LateGainDB значение *Inputs.LateReflectionsGainDb
251   Записывает в SettingsChanged значение true
253 Если (*Inputs.LateReflectionsBandwidth != CurrentSettings.Bandwidth)
255   Записывает в CurrentSettings.Bandwidth значение *Inputs.LateReflectionsBandwidth
256   Записывает в SettingsChanged значение true
258 Если (*Inputs.LateReflectionsDiffusion != CurrentSettings.Diffusion)
260   Записывает в CurrentSettings.Diffusion значение *Inputs.LateReflectionsDiffusion
261   Записывает в SettingsChanged значение true
263 Если (*Inputs.LateReflectionsDampening != CurrentSettings.Dampening)
265   Записывает в CurrentSettings.Dampening значение *Inputs.LateReflectionsDampening
266   Записывает в SettingsChanged значение true
268 Если (*Inputs.LateReflectionsDecay != CurrentSettings.Decay)
270   Записывает в CurrentSettings.Decay значение *Inputs.LateReflectionsDecay
271   Записывает в SettingsChanged значение true
273 Если (*Inputs.LateReflectionsDensity != CurrentSettings.Density)
275   Записывает в CurrentSettings.Density значение *Inputs.LateReflectionsDensity
276   Записывает в SettingsChanged значение true
279 Если (SettingsChanged)
281   Вызывает Reverb.SetSettings(CurrentSettings)
```

<a id="sym-692395"></a>

## Metasound::FRingModOperator::FRingModOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 32 · function

```
Metasound::FRingModOperator::FRingModOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InputAudioCarrier,const FAudioBufferReadRef & InputAudioModulator)
```

AST · строки 32–40

```
35 Инициализирует — : AudioInputCarrier(InputAudioCarrier) , AudioInputModulator(InputAudioModulator) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings))
39 Вызывает AudioOutput->Zero()
```

<a id="sym-692396"></a>

## Metasound::FRingModOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 42 · function

```
const FNodeClassMetadata & Metasound::FRingModOperator::GetNodeInfo()
```

Границы Ctags · строки 42–68

```
44 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = DeclareVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "RingMod", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("RingModDisplayName2", "Ring Modulator"), METASOUND_LOCTEXT("RingModDesc", "Modulates a carrier signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle{} }; return Metadata; };
66 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
67 Возвращает Metadata
```

<a id="sym-692397"></a>

## Metasound::FRingModOperator::GetNodeInfo::__anon921d35320102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 45 · function

```
FNodeClassMetadata Metasound::FRingModOperator::GetNodeInfo::__anon921d35320102()
```

Лямбда AST · строки 45–64

```
44 Захват лямбды — []
46 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
48 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, "RingMod", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("RingModDisplayName2", "Ring Modulator"), METASOUND_LOCTEXT("RingModDesc", "Modulates a carrier signal."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle{} };
63 Возвращает Metadata
```

<a id="sym-692398"></a>

## Metasound::FRingModOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 70 · function

```
const FVertexInterface & Metasound::FRingModOperator::DeclareVertexInterface()
```

Границы Ctags · строки 70–85

```
72 Объявляет — using namespace RingModVertexNames;
74 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudioCarrier)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudioModulator)) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
84 Возвращает Interface
```

<a id="sym-692399"></a>

## Metasound::FRingModOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 88 · function

```
void Metasound::FRingModOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 88–94

```
90 Объявляет — using namespace RingModVertexNames;
92 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudioCarrier), AudioInputCarrier)
93 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudioModulator), AudioInputModulator)
```

<a id="sym-692400"></a>

## Metasound::FRingModOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 96 · function

```
void Metasound::FRingModOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 96–101

```
98 Объявляет — using namespace RingModVertexNames;
100 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
```

<a id="sym-692401"></a>

## Metasound::FRingModOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 103 · function

```
TUniquePtr<IOperator> Metasound::FRingModOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 103–112

```
105 Объявляет — using namespace RingModVertexNames;
106 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
108 Объявляет — FAudioBufferReadRef CarrierAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudioCarrier), InParams.OperatorSettings);
109 Объявляет — FAudioBufferReadRef ModulatorAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudioModulator), InParams.OperatorSettings);
111 Возвращает MakeUnique<FRingModOperator>(InParams.OperatorSettings, CarrierAudioIn, ModulatorAudioIn)
```

<a id="sym-692402"></a>

## Metasound::FRingModOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 114 · function

```
void Metasound::FRingModOperator::Execute()
```

AST · строки 114–120

```
116 Записывает в *AudioOutput значение *AudioInputCarrier
119 Вызывает Audio::ArrayMultiplyInPlace(*AudioInputModulator, *AudioOutput)
```

<a id="sym-692403"></a>

## Metasound::FRingModOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundRingModNode.cpp, строка 122 · function

```
void Metasound::FRingModOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление AudioOutput->Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает AudioOutput->Zero()
```

<a id="sym-692404"></a>

## Metasound::FSampleAndHoldOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 33 · function

```
const FNodeClassMetadata & Metasound::FSampleAndHoldOperator::GetNodeInfo()
```

Границы Ctags · строки 33–59

```
35 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FVertexInterface NodeInterface = GetVertexInterface(); FNodeClassMetadata Metadata { FNodeClassName { "SampleAndHold", "Sample And Hold", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("SampleAndHoldDisplayName", "Sample And Hold"), METASOUND_LOCTEXT("SampleAndHoldDesc", "Will output a single value of the input audio signal when triggered."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle() }; return Metadata; };
57 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
58 Возвращает Metadata
```

<a id="sym-692405"></a>

## Metasound::FSampleAndHoldOperator::GetNodeInfo::__anonf0643e1e0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 36 · function

```
FNodeClassMetadata Metasound::FSampleAndHoldOperator::GetNodeInfo::__anonf0643e1e0102()
```

Лямбда AST · строки 36–55

```
35 Захват лямбды — []
37 Объявляет — FVertexInterface NodeInterface = GetVertexInterface();
39 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "SampleAndHold", "Sample And Hold", StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version METASOUND_LOCTEXT("SampleAndHoldDisplayName", "Sample And Hold"), METASOUND_LOCTEXT("SampleAndHoldDesc", "Will output a single value of the input audio signal when triggered."), PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Filters }, { }, FNodeDisplayStyle() };
54 Возвращает Metadata
```

<a id="sym-692406"></a>

## Metasound::FSampleAndHoldOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 61 · function

```
const FVertexInterface & Metasound::FSampleAndHoldOperator::GetVertexInterface()
```

Границы Ctags · строки 61–77

```
63 Объявляет — using namespace SampleAndHoldVertexNames;
65 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerSampleAndHold)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSampleAndHold)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
76 Возвращает Interface
```

<a id="sym-692407"></a>

## Metasound::FSampleAndHoldOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 79 · function

```
TUniquePtr<IOperator> Metasound::FSampleAndHoldOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 79–88

```
81 Объявляет — using namespace SampleAndHoldVertexNames;
82 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
84 Объявляет — FTriggerReadRef InputTriggerSampleAndHold = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerSampleAndHold), InParams.OperatorSettings);
85 Объявляет — FAudioBufferReadRef InputAudio = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
87 Возвращает MakeUnique<FSampleAndHoldOperator>(InParams, InputTriggerSampleAndHold, InputAudio)
```

<a id="sym-692408"></a>

## Metasound::FSampleAndHoldOperator::FSampleAndHoldOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 90 · function

```
Metasound::FSampleAndHoldOperator::FSampleAndHoldOperator(const FBuildOperatorParams & InParams,const FTriggerReadRef & InTriggerSampleAndHold,const FAudioBufferReadRef & InAudioInput)
```

AST · строки 90–96

```
91 Инициализирует — : AudioInput(InAudioInput) , TriggerSampleAndHold(InTriggerSampleAndHold) , AudioOutput(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
95 Вызывает Reset(InParams)
```

<a id="sym-692409"></a>

## Metasound::FSampleAndHoldOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 98 · function

```
void Metasound::FSampleAndHoldOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 98–104

```
100 Объявляет — using namespace SampleAndHoldVertexNames;
102 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
103 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerSampleAndHold), TriggerSampleAndHold)
```

<a id="sym-692410"></a>

## Metasound::FSampleAndHoldOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 106 · function

```
void Metasound::FSampleAndHoldOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 106–112

```
108 Объявляет — using namespace SampleAndHoldVertexNames;
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnSampleAndHold), TriggerSampleAndHold)
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOutput)
```

<a id="sym-692411"></a>

## Metasound::FSampleAndHoldOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 114 · function

```
void Metasound::FSampleAndHoldOperator::Execute()
```

AST · строки 114–130

```
116 Вызывает TriggerSampleAndHold->ExecuteBlock( // On Pre-Trigger, continue outputting the held value [this](int32 StartFrame, int32 EndFrame) { SetToHold(StartFrame, EndFrame); }, // On Trigger, get a new hold value, then output for the rest of the block [this](int32 StartFrame, int32 EndFrame) { // Get a new value to sample and hold HoldValue = AudioInput->GetData()[StartFrame]; SetToHold(StartFrame, EndFrame); } )
```

<a id="sym-692412"></a>

## Metasound::FSampleAndHoldOperator::Execute::__anonf0643e1e0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 119 · function

```
Metasound::FSampleAndHoldOperator::Execute::__anonf0643e1e0202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Вызывает SetToHold(StartFrame, EndFrame)
```

<a id="sym-692413"></a>

## Metasound::FSampleAndHoldOperator::Execute::__anonf0643e1e0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 124 · function

```
Metasound::FSampleAndHoldOperator::Execute::__anonf0643e1e0302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 124–128

```
123 Захват лямбды — [this]
126 Записывает в HoldValue значение AudioInput->GetData()[StartFrame]
127 Вызывает SetToHold(StartFrame, EndFrame)
```

<a id="sym-692414"></a>

## Metasound::FSampleAndHoldOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 132 · function

```
void Metasound::FSampleAndHoldOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 132–136

```
134 Записывает в HoldValue значение AudioInput->GetData()[0]
135 Вызывает SetToHold(0, AudioOutput->Num())
```

<a id="sym-692415"></a>

## Metasound::FSampleAndHoldOperator::SetToHold

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSampleAndHoldNode.cpp, строка 140 · function

```
void Metasound::FSampleAndHoldOperator::SetToHold(int32 StartFrame,int32 EndFrame)
```

AST · строки 140–153

```
142 Вызывает check(AudioOutput->Num() >= EndFrame)
143 Объявляет — float* OutputBufferPtr = AudioOutput->GetData();
144 Объявляет — float* CurrOutputPtr = &OutputBufferPtr[StartFrame];
146 Объявляет — const int32 NumSamples = EndFrame - StartFrame;
149 Цикл — for (int32 i = 0; i < NumSamples; ++i)
151   Записывает в CurrOutputPtr[i] значение HoldValue
```

<a id="sym-692416"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 31 · prototype

```
const FNodeClassMetadata & Metasound::FSemitoneToFrequencyMultiplierOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692430)

<a id="sym-692417"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 32 · prototype

```
const FVertexInterface & Metasound::FSemitoneToFrequencyMultiplierOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692429)

<a id="sym-692418"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 33 · prototype

```
TUniquePtr<IOperator> Metasound::FSemitoneToFrequencyMultiplierOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692432)

<a id="sym-692419"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::FSemitoneToFrequencyMultiplierOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 35 · prototype

```
Metasound::FSemitoneToFrequencyMultiplierOperator::FSemitoneToFrequencyMultiplierOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InSemitone)
```

[Разбор связанной реализации](symbols-0693.md#sym-692424)

<a id="sym-692420"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 37 · prototype

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692425)

<a id="sym-692421"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 38 · prototype

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692426)

<a id="sym-692422"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 39 · prototype

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692427)

<a id="sym-692423"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 40 · prototype

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692428)

<a id="sym-692424"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::FSemitoneToFrequencyMultiplierOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 53 · function

```
Metasound::FSemitoneToFrequencyMultiplierOperator::FSemitoneToFrequencyMultiplierOperator(const FOperatorSettings & InSettings,const FFloatReadRef & InSemitone)
```

AST · строки 53–58

```
54 Инициализирует — : SemitoneInput(InSemitone) , FrequencyMultiplierOutput(FFloatWriteRef::CreateNew(Audio::GetFrequencyMultiplier(*InSemitone))) , PrevSemitone(*InSemitone)
57 Пустое тело функции.
```

<a id="sym-692425"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 61 · function

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 61–66

```
63 Объявляет — using namespace SemitoneToFrequencyMultiplierVertexNames;
65 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSemitone), SemitoneInput)
```

<a id="sym-692426"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 68 · function

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 68–73

```
70 Объявляет — using namespace SemitoneToFrequencyMultiplierVertexNames;
72 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputFrequencyMultiplier), FrequencyMultiplierOutput)
```

<a id="sym-692427"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 75 · function

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::Execute()
```

AST · строки 75–85

```
77 Объявляет — const float CurrSemitone = *SemitoneInput;
80 Если (!FMath::IsNearlyEqual(CurrSemitone, PrevSemitone))
82   Записывает в PrevSemitone значение CurrSemitone
83   Записывает в *FrequencyMultiplierOutput значение Audio::GetFrequencyMultiplier(CurrSemitone)
```

<a id="sym-692428"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 87 · function

```
void Metasound::FSemitoneToFrequencyMultiplierOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 87–91

```
89 Записывает в *FrequencyMultiplierOutput значение Audio::GetFrequencyMultiplier(*SemitoneInput)
90 Записывает в PrevSemitone значение *SemitoneInput
```

<a id="sym-692429"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 93 · function

```
const FVertexInterface & Metasound::FSemitoneToFrequencyMultiplierOperator::GetVertexInterface()
```

Границы Ctags · строки 93–107

```
95 Объявляет — using namespace SemitoneToFrequencyMultiplierVertexNames;
97 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSemitone), 0.0f) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputFrequencyMultiplier)) ) );
106 Возвращает Interface
```

<a id="sym-692430"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 109 · function

```
const FNodeClassMetadata & Metasound::FSemitoneToFrequencyMultiplierOperator::GetNodeInfo()
```

Границы Ctags · строки 109–135

```
111 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<float>(); const FName OperatorName = TEXT("Semitone to Frequency Multiplier"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_SemitoneToFrequencyMultiplierName", "Semitone to Frequency Multiplier"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_SemitoneToFrequencyMultiplierDescription", "Converts a number of semitones to the corresponding frequency multiplier."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Conversions); return Info; };
132 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
134 Возвращает Info
```

<a id="sym-692431"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::GetNodeInfo::__anoncb618a7e0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 112 · function

```
FNodeClassMetadata Metasound::FSemitoneToFrequencyMultiplierOperator::GetNodeInfo::__anoncb618a7e0102()
```

Лямбда AST · строки 112–130

```
111 Захват лямбды — []
113 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<float>();
114 Объявляет — const FName OperatorName = TEXT("Semitone to Frequency Multiplier");
115 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_SemitoneToFrequencyMultiplierName", "Semitone to Frequency Multiplier");
116 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_SemitoneToFrequencyMultiplierDescription", "Converts a number of semitones to the corresponding frequency multiplier.");
118 Объявляет — FNodeClassMetadata Info;
119 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, DataTypeName }
120 Записывает в Info.MajorVersion значение 1
121 Записывает в Info.MinorVersion значение 0
122 Записывает в Info.DisplayName значение NodeDisplayName
123 Записывает в Info.Description значение NodeDescription
124 Записывает в Info.Author значение PluginAuthor
125 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
126 Записывает в Info.DefaultInterface значение GetVertexInterface()
127 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Conversions)
129 Возвращает Info
```

<a id="sym-692432"></a>

## Metasound::FSemitoneToFrequencyMultiplierOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSemitoneToFreqMultiplierNode.cpp, строка 137 · function

```
TUniquePtr<IOperator> Metasound::FSemitoneToFrequencyMultiplierOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 137–146

```
139 Объявляет — using namespace SemitoneToFrequencyMultiplierVertexNames;
141 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
143 Объявляет — FFloatReadRef InSemitone = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputSemitone), InParams.OperatorSettings);
145 Возвращает MakeUnique<FSemitoneToFrequencyMultiplierOperator>(InParams.OperatorSettings, InSemitone)
```

<a id="sym-692433"></a>

## Metasound::FMetasoundStandardNodesModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStandardNodesModule.cpp, строка 25 · function

```
void Metasound::FMetasoundStandardNodesModule::StartupModule()
```

AST с фрагментами · строки 25–54

```
27 Объявляет — using namespace Frontend;
28 Операция — METASOUND_REGISTER_ITEMS_IN_MODULE
30 Ветка препроцессора — #if 0
32   Объявляет — INodeClassRegistry& NodeRegistry = INodeClassRegistry::GetChecked();
33   Вызывает NodeRegistry.RegisterNodeMigration( FNodeMigrationInfo { "5.7", FNodeClassName {"Dummy", "Dummy", "Dummy"}, 1, 0, UE_STRINGIZE(METASOUND_PLUGIN), UE_STRINGIZE(METASOUND_MODULE), "MetasoundExperimental", "MetasoundRuntime" })
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Объявляет — INodeClassRegistry& NodeRegistry = INodeClassRegistry::GetChecked();
49   Вызывает NodeRegistry.RegisterCustomNodeUpdateTransform( StandardNodesModulePrivate::BiquadFilterName, /*Version*/ 1, MakeShared<FMaintainDefaultsNodeUpdateTransform>(StandardNodesModulePrivate::BiquadFilter_2_0_Key) )
```

<a id="sym-692434"></a>

## Metasound::FMetasoundStandardNodesModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStandardNodesModule.cpp, строка 56 · function

```
void Metasound::FMetasoundStandardNodesModule::ShutdownModule()
```

AST с фрагментами · строки 56–83

```
58 Объявляет — using namespace Frontend;
59 Операция — METASOUND_UNREGISTER_ITEMS_IN_MODULE
62 Ветка препроцессора — #if 0
64   Объявляет — INodeClassRegistry& NodeRegistry = INodeClassRegistry::GetChecked();
65   Вызывает NodeRegistry.UnregisterNodeMigration( FNodeMigrationInfo { "5.7", FNodeClassName {"Dummy", "Dummy", "Dummy"}, 1, 0, UE_STRINGIZE(METASOUND_PLUGIN), UE_STRINGIZE(METASOUND_MODULE), "MetasoundExperimental", "MetasoundRuntime" })
78 Ветка препроцессора — #if WITH_EDITORONLY_DATA
80   Объявляет — INodeClassRegistry& NodeRegistry = INodeClassRegistry::GetChecked();
81   Вызывает NodeRegistry.UnregisterCustomNodeUpdateTransform(StandardNodesModulePrivate::BiquadFilterName, /*Version*/1)
```

<a id="sym-692435"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStandardNodesModule.cpp, строка 88 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(Metasound::FMetasoundStandardNodesModule,MetasoundStandardNodes)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-692436"></a>

## Metasound::FStereoDelayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 62 · prototype

```
const FNodeClassMetadata & Metasound::FStereoDelayOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692456)

<a id="sym-692437"></a>

## Metasound::FStereoDelayOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 63 · prototype

```
const FVertexInterface & Metasound::FStereoDelayOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692455)

<a id="sym-692438"></a>

## Metasound::FStereoDelayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 64 · prototype

```
TUniquePtr<IOperator> Metasound::FStereoDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692458)

<a id="sym-692439"></a>

## Metasound::FStereoDelayOperator::FStereoDelayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 66 · prototype

```
Metasound::FStereoDelayOperator::FStereoDelayOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InLeftAudioInput,const FAudioBufferReadRef & InRightAudioInput,const FStereoDelayModeReadRef & InStereoDelayMode,const FTimeReadRef & InDelayTime,const FFloatReadRef & InDelayRatio,const FFloatReadRef & InDryLevel,const FFloatReadRef & InWetLevel,const FFloatReadRef & InFeedback,float InMaxDelayTimeSeconds,const FTriggerReadRef & InTriggerReset)
```

[Разбор связанной реализации](symbols-0693.md#sym-692446)

<a id="sym-692440"></a>

## Metasound::FStereoDelayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 80 · prototype

```
void Metasound::FStereoDelayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692447)

<a id="sym-692441"></a>

## Metasound::FStereoDelayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 81 · prototype

```
void Metasound::FStereoDelayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692448)

<a id="sym-692442"></a>

## Metasound::FStereoDelayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 82 · prototype

```
void Metasound::FStereoDelayOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692451)

<a id="sym-692443"></a>

## Metasound::FStereoDelayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 83 · prototype

```
void Metasound::FStereoDelayOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692454)

<a id="sym-692444"></a>

## Metasound::FStereoDelayOperator::GetInputDelayTimeMsecClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 86 · prototype

```
float Metasound::FStereoDelayOperator::GetInputDelayTimeMsecClamped() const
```

[Разбор связанной реализации](symbols-0693.md#sym-692449)

<a id="sym-692445"></a>

## Metasound::FStereoDelayOperator::GetInputDelayRatioClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 87 · prototype

```
float Metasound::FStereoDelayOperator::GetInputDelayRatioClamped() const
```

[Разбор связанной реализации](symbols-0693.md#sym-692450)

<a id="sym-692446"></a>

## Metasound::FStereoDelayOperator::FStereoDelayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 130 · function

```
Metasound::FStereoDelayOperator::FStereoDelayOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InLeftAudioInput,const FAudioBufferReadRef & InRightAudioInput,const FStereoDelayModeReadRef & InStereoDelayMode,const FTimeReadRef & InDelayTime,const FFloatReadRef & InDelayRatio,const FFloatReadRef & InDryLevel,const FFloatReadRef & InWetLevel,const FFloatReadRef & InFeedback,float InMaxDelayTimeSeconds,const FTriggerReadRef & InTriggerReset)
```

AST · строки 130–165

```
143 Инициализирует — : LeftAudioInput(InLeftAudioInput) , RightAudioInput(InRightAudioInput) , StereoDelayMode(InStereoDelayMode) , DelayTime(InDelayTime) , DelayRatio(InDelayRatio) , DryLevel(InDryLevel) , WetLevel(InWetLevel) , Feedback(InFeedback) , LeftAudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , RightAudioOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , PrevDelayTimeMsec(0.0f) , PrevDelayRatio(GetInputDelayRatioClamped()) , MaxDelayTimeSeconds(FMath::Clamp(InMaxDelayTimeSeconds, StereoDelay::MinDelaySeconds, StereoDelay::MaxDelaySeconds)) , TriggerReset(InTriggerReset)
159 Записывает в PrevDelayTimeMsec значение GetInputDelayTimeMsecClamped()
161 Вызывает LeftDelayBuffer.Init(InSettings.GetSampleRate(), MaxDelayTimeSeconds)
162 Вызывает LeftDelayBuffer.SetDelayMsec(PrevDelayTimeMsec * (1.0f + PrevDelayRatio))
163 Вызывает RightDelayBuffer.Init(InSettings.GetSampleRate(), MaxDelayTimeSeconds)
164 Вызывает RightDelayBuffer.SetDelayMsec(PrevDelayTimeMsec * (1.0f - PrevDelayRatio))
```

<a id="sym-692447"></a>

## Metasound::FStereoDelayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 168 · function

```
void Metasound::FStereoDelayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 168–182

```
170 Объявляет — using namespace StereoDelay;
172 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InAudioInputLeft), LeftAudioInput)
173 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InAudioInputRight), RightAudioInput)
174 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InDelayMode), StereoDelayMode)
175 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InDelayTime), DelayTime)
176 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InDelayRatio), DelayRatio)
177 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InDryLevel), DryLevel)
178 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InWetLevel), WetLevel)
179 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InFeedbackAmount), Feedback)
180 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(InParamMaxDelayTime), FTime::FromSeconds(MaxDelayTimeSeconds))
181 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetDelay), TriggerReset)
```

<a id="sym-692448"></a>

## Metasound::FStereoDelayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 184 · function

```
void Metasound::FStereoDelayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 184–190

```
186 Объявляет — using namespace StereoDelay;
188 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutAudioLeft), LeftAudioOutput)
189 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutAudioRight), RightAudioOutput)
```

<a id="sym-692449"></a>

## Metasound::FStereoDelayOperator::GetInputDelayTimeMsecClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 192 · function

```
float Metasound::FStereoDelayOperator::GetInputDelayTimeMsecClamped() const
```

AST · строки 192–196

```
195 Возвращает 1000.0f * FMath::Clamp((float)DelayTime->GetSeconds(), 0.0f, MaxDelayTimeSeconds)
```

<a id="sym-692450"></a>

## Metasound::FStereoDelayOperator::GetInputDelayRatioClamped

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 198 · function

```
float Metasound::FStereoDelayOperator::GetInputDelayRatioClamped() const
```

Возвращает результат FMath::Clamp с аргументами *DelayRatio, -1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FMath::Clamp(*DelayRatio, -1.0f, 1.0f)
```

<a id="sym-692451"></a>

## Metasound::FStereoDelayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 203 · function

```
void Metasound::FStereoDelayOperator::Execute()
```

AST · строки 203–318

```
205 Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { LeftDelayBuffer.Reset(); RightDelayBuffer.Reset(); } )
217 Объявляет — float CurrentInputDelayTime = GetInputDelayTimeMsecClamped();
218 Объявляет — float CurrentDelayRatio = GetInputDelayRatioClamped();
221 Если (!FMath::IsNearlyEqual(PrevDelayTimeMsec, CurrentInputDelayTime) || !FMath::IsNearlyEqual(PrevDelayRatio, CurrentDelayRatio))
223   Записывает в PrevDelayTimeMsec значение CurrentInputDelayTime
224   Записывает в PrevDelayRatio значение CurrentDelayRatio
225   Вызывает LeftDelayBuffer.SetEasedDelayMsec(PrevDelayTimeMsec * (1.0f + PrevDelayRatio))
226   Вызывает RightDelayBuffer.SetEasedDelayMsec(PrevDelayTimeMsec * (1.0f - PrevDelayRatio))
229 Объявляет — const float* LeftInput = LeftAudioInput->GetData();
230 Объявляет — const float* RightInput = RightAudioInput->GetData();
232 Объявляет — float* LeftOutput = LeftAudioOutput->GetData();
233 Объявляет — float* RightOutput = RightAudioOutput->GetData();
235 Объявляет — int32 NumFrames = LeftAudioInput->Num();
238 Объявляет — float FeedbackAmount = FMath::Clamp(*Feedback, 0.0f, 1.0f - SMALL_NUMBER);
239 Объявляет — float CurrentDryLevel = FMath::Clamp(*DryLevel, 0.0f, 1.0f);
240 Объявляет — float CurrentWetLevel = FMath::Clamp(*WetLevel, 0.0f, 1.0f);
242 Если (FMath::IsNearlyZero(FeedbackAmount))
245   Выбор ветви — switch (*StereoDelayMode)
248     Ветка EStereoDelayMode::Normal
250       Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
252         Записывает в LeftOutput[FrameIndex] значение CurrentWetLevel * LeftDelayBuffer.ProcessAudioSample(LeftInput[FrameIndex]) + CurrentDryLevel * LeftInput[FrameIndex]
253         Записывает в RightOutput[FrameIndex] значение CurrentWetLevel * RightDelayBuffer.ProcessAudioSample(RightInput[FrameIndex]) + CurrentDryLevel * RightInput[FrameIndex]
256       Выходит из ближайшего цикла или switch — break;
259     Ветка EStereoDelayMode::Cross
260     Ветка EStereoDelayMode::PingPong
262       Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
265         Записывает в LeftOutput[FrameIndex] значение CurrentWetLevel * LeftDelayBuffer.ProcessAudioSample(RightInput[FrameIndex]) + CurrentDryLevel * LeftInput[FrameIndex]
266         Записывает в RightOutput[FrameIndex] значение CurrentWetLevel * RightDelayBuffer.ProcessAudioSample(LeftInput[FrameIndex]) + CurrentDryLevel * RightInput[FrameIndex]
269       Выходит из ближайшего цикла или switch — break;
272 Иначе
275   Выбор ветви — switch (*StereoDelayMode)
277     Ветка EStereoDelayMode::Normal
280       Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
282         Объявляет — float LeftDelayIn = LeftInput[FrameIndex] + FeedbackAmount * LeftDelayBuffer.Read();
283         Объявляет — float RightDelayIn = RightInput[FrameIndex] + FeedbackAmount * RightDelayBuffer.Read();
285         Записывает в LeftOutput[FrameIndex] значение CurrentWetLevel * LeftDelayBuffer.ProcessAudioSample(LeftDelayIn) + CurrentDryLevel * LeftInput[FrameIndex]
286         Записывает в RightOutput[FrameIndex] значение CurrentWetLevel * RightDelayBuffer.ProcessAudioSample(RightDelayIn) + CurrentDryLevel * RightInput[FrameIndex]
289       Выходит из ближайшего цикла или switch — break;
291     Ветка EStereoDelayMode::Cross
293       Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
295         Объявляет — float LeftDelayIn = RightInput[FrameIndex] + FeedbackAmount * LeftDelayBuffer.Read();
296         Объявляет — float RightDelayIn = LeftInput[FrameIndex] + FeedbackAmount * RightDelayBuffer.Read();
298         Записывает в LeftOutput[FrameIndex] значение CurrentWetLevel * LeftDelayBuffer.ProcessAudioSample(LeftDelayIn) + CurrentDryLevel * LeftInput[FrameIndex]
299         Записывает в RightOutput[FrameIndex] значение CurrentWetLevel * RightDelayBuffer.ProcessAudioSample(RightDelayIn) + CurrentDryLevel * RightInput[FrameIndex]
302       Выходит из ближайшего цикла или switch — break;
304     Ветка EStereoDelayMode::PingPong
306       Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
308         Объявляет — float LeftDelayIn = RightInput[FrameIndex] + FeedbackAmount * RightDelayBuffer.Read();
309         Объявляет — float RightDelayIn = LeftInput[FrameIndex] + FeedbackAmount * LeftDelayBuffer.Read();
311         Записывает в LeftOutput[FrameIndex] значение CurrentWetLevel * LeftDelayBuffer.ProcessAudioSample(LeftDelayIn) + CurrentDryLevel * LeftInput[FrameIndex]
312         Записывает в RightOutput[FrameIndex] значение CurrentWetLevel * RightDelayBuffer.ProcessAudioSample(RightDelayIn) + CurrentDryLevel * RightInput[FrameIndex]
315       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-692452"></a>

## Metasound::FStereoDelayOperator::Execute::__anonb122f6a30102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 207 · function

```
Metasound::FStereoDelayOperator::Execute::__anonb122f6a30102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 207–208

```
206 Захват лямбды — [&]
207 Пустое тело функции.
```

<a id="sym-692453"></a>

## Metasound::FStereoDelayOperator::Execute::__anonb122f6a30202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 210 · function

```
Metasound::FStereoDelayOperator::Execute::__anonb122f6a30202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [this]
211 Вызывает LeftDelayBuffer.Reset()
212 Вызывает RightDelayBuffer.Reset()
```

<a id="sym-692454"></a>

## Metasound::FStereoDelayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 320 · function

```
void Metasound::FStereoDelayOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 320–332

```
322 Вызывает LeftAudioOutput->Zero()
323 Вызывает RightAudioOutput->Zero()
325 Записывает в PrevDelayTimeMsec значение GetInputDelayTimeMsecClamped()
326 Записывает в PrevDelayRatio значение GetInputDelayRatioClamped()
328 Вызывает LeftDelayBuffer.Reset()
329 Вызывает LeftDelayBuffer.SetDelayMsec(PrevDelayTimeMsec * (1.0f + PrevDelayRatio))
330 Вызывает RightDelayBuffer.Reset()
331 Вызывает RightDelayBuffer.SetDelayMsec(PrevDelayTimeMsec * (1.0f - PrevDelayRatio))
```

<a id="sym-692455"></a>

## Metasound::FStereoDelayOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 334 · function

```
const FVertexInterface & Metasound::FStereoDelayOperator::GetVertexInterface()
```

Границы Ctags · строки 334–361

```
336 Объявляет — using namespace StereoDelay;
338 Объявляет — FDataVertexMetadata MaxDelayTimeMetadata = METASOUND_GET_PARAM_METADATA(InParamMaxDelayTime);
339 Записывает в MaxDelayTimeMetadata.bIsAdvancedDisplay значение true
341 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InAudioInputLeft)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InAudioInputRight)), TInputDataVertex<FEnumStereoDelayMode>(METASOUND_GET_PARAM_NAME_AND_METADATA(InDelayMode), (int32)EStereoDelayMode::PingPong), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InDelayTime), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InDelayRatio), 0.1f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InDryLevel), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InWetLevel), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InFeedbackAmount), 0.0f), TInputConstructorVertex<FTime>(METASOUND_GET_PARAM_NAME(InParamMaxDelayTime), MaxDelayTimeMetadata, DefaultMaxDelaySeconds), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetDelay)) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudioRight)) ) );
360 Возвращает Interface
```

<a id="sym-692456"></a>

## Metasound::FStereoDelayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 363 · function

```
const FNodeClassMetadata & Metasound::FStereoDelayOperator::GetNodeInfo()
```

Границы Ctags · строки 363–383

```
365 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Stereo Delay"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_StereoDelayDisplayName", "Stereo Delay"); Info.Description = METASOUND_LOCTEXT("Metasound_StereoDelayNodeDescription", "Delays a stereo audio buffer by the specified amount."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Delays); return Info; };
380 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
382 Возвращает Info
```

<a id="sym-692457"></a>

## Metasound::FStereoDelayOperator::GetNodeInfo::__anonb122f6a30302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 366 · function

```
FNodeClassMetadata Metasound::FStereoDelayOperator::GetNodeInfo::__anonb122f6a30302()
```

Лямбда AST · строки 366–378

```
365 Захват лямбды — []
367 Объявляет — FNodeClassMetadata Info;
368 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Stereo Delay"), StandardNodes::AudioVariant }
369 Записывает в Info.MajorVersion значение 1
370 Записывает в Info.MinorVersion значение 0
371 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_StereoDelayDisplayName", "Stereo Delay")
372 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_StereoDelayNodeDescription", "Delays a stereo audio buffer by the specified amount.")
373 Записывает в Info.Author значение PluginAuthor
374 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
375 Записывает в Info.DefaultInterface значение GetVertexInterface()
376 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Delays)
377 Возвращает Info
```

<a id="sym-692458"></a>

## Metasound::FStereoDelayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoDelayNode.cpp, строка 385 · function

```
TUniquePtr<IOperator> Metasound::FStereoDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 385–402

```
387 Объявляет — using namespace StereoDelay;
388 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
390 Объявляет — FAudioBufferReadRef LeftAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InAudioInputLeft), InParams.OperatorSettings);
391 Объявляет — FAudioBufferReadRef RightAudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InAudioInputRight), InParams.OperatorSettings);
392 Объявляет — FStereoDelayModeReadRef StereoDelayMode = InputData.GetOrCreateDefaultDataReadReference<FEnumStereoDelayMode>(METASOUND_GET_PARAM_NAME(InDelayMode), InParams.OperatorSettings);
393 Объявляет — FTimeReadRef DelayTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InDelayTime), InParams.OperatorSettings);
394 Объявляет — FFloatReadRef DelayRatio = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InDelayRatio), InParams.OperatorSettings);
395 Объявляет — FFloatReadRef DryLevel = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InDryLevel), InParams.OperatorSettings);
396 Объявляет — FFloatReadRef WetLevel = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InWetLevel), InParams.OperatorSettings);
397 Объявляет — FFloatReadRef Feedback = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InFeedbackAmount), InParams.OperatorSettings);
398 Объявляет — FTime MaxDelayTime = InputData.GetOrCreateDefaultValue<FTime>(METASOUND_GET_PARAM_NAME(InParamMaxDelayTime), InParams.OperatorSettings);
399 Объявляет — FTriggerReadRef TriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputResetDelay), InParams.OperatorSettings);
401 Возвращает MakeUnique<FStereoDelayOperator>(InParams.OperatorSettings, LeftAudioIn, RightAudioIn, StereoDelayMode, DelayTime, DelayRatio, DryLevel, WetLevel, Feedback, MaxDelayTime.GetSeconds(), TriggerReset)
```

<a id="sym-692459"></a>

## Metasound::FStereoPannerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 51 · prototype

```
const FNodeClassMetadata & Metasound::FStereoPannerOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692476)

<a id="sym-692460"></a>

## Metasound::FStereoPannerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 52 · prototype

```
const FVertexInterface & Metasound::FStereoPannerOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692475)

<a id="sym-692461"></a>

## Metasound::FStereoPannerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 53 · prototype

```
TUniquePtr<IOperator> Metasound::FStereoPannerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692478)

<a id="sym-692462"></a>

## Metasound::FStereoPannerOperator::FStereoPannerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 55 · prototype

```
Metasound::FStereoPannerOperator::FStereoPannerOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InPanningAmount,const FPanningLawReadRef & InPanningLaw)
```

[Разбор связанной реализации](symbols-0693.md#sym-692469)

<a id="sym-692463"></a>

## Metasound::FStereoPannerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 61 · prototype

```
void Metasound::FStereoPannerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692470)

<a id="sym-692464"></a>

## Metasound::FStereoPannerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 62 · prototype

```
void Metasound::FStereoPannerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692471)

<a id="sym-692465"></a>

## Metasound::FStereoPannerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 63 · prototype

```
void Metasound::FStereoPannerOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692473)

<a id="sym-692466"></a>

## Metasound::FStereoPannerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 64 · prototype

```
void Metasound::FStereoPannerOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692474)

<a id="sym-692467"></a>

## Metasound::FStereoPannerOperator::GetInputDelayTimeMsec

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 67 · prototype

```
float Metasound::FStereoPannerOperator::GetInputDelayTimeMsec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-692468"></a>

## Metasound::FStereoPannerOperator::ComputePanGains

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 68 · prototype

```
void Metasound::FStereoPannerOperator::ComputePanGains(float InPanningAmmount,float & OutLeftGain,float & OutRightGain) const
```

[Разбор связанной реализации](symbols-0693.md#sym-692472)

<a id="sym-692469"></a>

## Metasound::FStereoPannerOperator::FStereoPannerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 88 · function

```
Metasound::FStereoPannerOperator::FStereoPannerOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InPanningAmount,const FPanningLawReadRef & InPanningLaw)
```

AST · строки 88–101

```
92 Инициализирует — : AudioInput(InAudioInput) , PanningAmount(InPanningAmount) , PanningLaw(InPanningLaw) , AudioLeftOutput(FAudioBufferWriteRef::CreateNew(InSettings)) , AudioRightOutput(FAudioBufferWriteRef::CreateNew(InSettings))
98 Записывает в PrevPanningAmount значение FMath::Clamp(*PanningAmount, -1.0f, 1.0f)
100 Вызывает ComputePanGains(PrevPanningAmount, PrevLeftPan, PrevRightPan)
```

<a id="sym-692470"></a>

## Metasound::FStereoPannerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 104 · function

```
void Metasound::FStereoPannerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 104–111

```
106 Объявляет — using namespace StereoPannerVertexNames;
108 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioInput)
109 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPanAmount), PanningAmount)
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPanningLaw), PanningLaw)
```

<a id="sym-692471"></a>

## Metasound::FStereoPannerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 113 · function

```
void Metasound::FStereoPannerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 113–119

```
115 Объявляет — using namespace StereoPannerVertexNames;
117 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioLeft), AudioLeftOutput)
118 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudioRight), AudioRightOutput)
```

<a id="sym-692472"></a>

## Metasound::FStereoPannerOperator::ComputePanGains

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 121 · function

```
void Metasound::FStereoPannerOperator::ComputePanGains(float InPanningAmmount,float & OutLeftGain,float & OutRightGain) const
```

AST · строки 121–136

```
124 Объявляет — float Fraction = 0.5f * (InPanningAmmount + 1.0f);
126 Если (*PanningLaw == EPanningLaw::EqualPower)
129   Вызывает FMath::SinCos(&OutRightGain, &OutLeftGain, 0.5f * PI * Fraction)
131 Иначе
133   Записывает в OutLeftGain значение Fraction
134   Записывает в OutRightGain значение 1.0f - Fraction
```

<a id="sym-692473"></a>

## Metasound::FStereoPannerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 139 · function

```
void Metasound::FStereoPannerOperator::Execute()
```

AST · строки 139–177

```
141 Объявляет — float CurrentPanningAmount = FMath::Clamp(*PanningAmount, -1.0f, 1.0f);
143 Объявляет — const float* InputBufferPtr = AudioInput->GetData();
144 Объявляет — int32 InputSampleCount = AudioInput->Num();
145 Объявляет — float* OutputLeftBufferPtr = AudioLeftOutput->GetData();
146 Объявляет — float* OutputRightBufferPtr = AudioRightOutput->GetData();
148 Объявляет — TArrayView<const float> InputBufferView(AudioInput->GetData(), InputSampleCount);
149 Объявляет — TArrayView<float> OutputLeftBufferView(AudioLeftOutput->GetData(), InputSampleCount);
150 Объявляет — TArrayView<float> OutputRightBufferView(AudioRightOutput->GetData(), InputSampleCount);
152 Если (FMath::IsNearlyEqual(PrevPanningAmount, CurrentPanningAmount))
154   Вызывает Audio::ArrayMultiplyByConstant(InputBufferView, PrevLeftPan, OutputLeftBufferView)
155   Вызывает Audio::ArrayMultiplyByConstant(InputBufferView, PrevRightPan, OutputRightBufferView)
157 Иначе
160   Объявляет — float CurrentLeftPan;
161   Объявляет — float CurrentRightPan;
162   Вызывает ComputePanGains(CurrentPanningAmount, CurrentLeftPan, CurrentRightPan)
165   Вызывает FMemory::Memcpy(OutputLeftBufferPtr, InputBufferPtr, InputSampleCount * sizeof(float))
166   Вызывает FMemory::Memcpy(OutputRightBufferPtr, InputBufferPtr, InputSampleCount * sizeof(float))
169   Вызывает Audio::ArrayFade(OutputLeftBufferView, PrevLeftPan, CurrentLeftPan)
170   Вызывает Audio::ArrayFade(OutputRightBufferView, PrevRightPan, CurrentRightPan)
173   Записывает в PrevPanningAmount значение *PanningAmount
174   Записывает в PrevLeftPan значение CurrentLeftPan
175   Записывает в PrevRightPan значение CurrentRightPan
```

<a id="sym-692474"></a>

## Metasound::FStereoPannerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 179 · function

```
void Metasound::FStereoPannerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 179–186

```
181 Вызывает AudioLeftOutput->Zero()
182 Вызывает AudioRightOutput->Zero()
184 Записывает в PrevPanningAmount значение FMath::Clamp(*PanningAmount, -1.0f, 1.0f)
185 Вызывает ComputePanGains(PrevPanningAmount, PrevLeftPan, PrevRightPan)
```

<a id="sym-692475"></a>

## Metasound::FStereoPannerOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 188 · function

```
const FVertexInterface & Metasound::FStereoPannerOperator::GetVertexInterface()
```

Границы Ctags · строки 188–205

```
190 Объявляет — using namespace StereoPannerVertexNames;
192 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPanAmount), 0.0f), TInputDataVertex<FEnumPanningLaw>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPanningLaw), (int32)EPanningLaw::EqualPower) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioRight)) ) );
204 Возвращает Interface
```

<a id="sym-692476"></a>

## Metasound::FStereoPannerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 207 · function

```
const FNodeClassMetadata & Metasound::FStereoPannerOperator::GetNodeInfo()
```

Границы Ctags · строки 207–227

```
209 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Stereo Panner"), TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_StereoPannerDisplayName", "Stereo Panner"); Info.Description = METASOUND_LOCTEXT("Metasound_StereoPannerNodeDescription", "Pans an input audio signal to left and right outputs."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Spatialization); return Info; };
224 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
226 Возвращает Info
```

<a id="sym-692477"></a>

## Metasound::FStereoPannerOperator::GetNodeInfo::__anon7305d4980102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 210 · function

```
FNodeClassMetadata Metasound::FStereoPannerOperator::GetNodeInfo::__anon7305d4980102()
```

Лямбда AST · строки 210–222

```
209 Захват лямбды — []
211 Объявляет — FNodeClassMetadata Info;
212 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Stereo Panner"), TEXT("") }
213 Записывает в Info.MajorVersion значение 1
214 Записывает в Info.MinorVersion значение 0
215 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_StereoPannerDisplayName", "Stereo Panner")
216 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_StereoPannerNodeDescription", "Pans an input audio signal to left and right outputs.")
217 Записывает в Info.Author значение PluginAuthor
218 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
219 Записывает в Info.DefaultInterface значение GetVertexInterface()
220 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Spatialization)
221 Возвращает Info
```

<a id="sym-692478"></a>

## Metasound::FStereoPannerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundStereoPannerNode.cpp, строка 229 · function

```
TUniquePtr<IOperator> Metasound::FStereoPannerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 229–240

```
231 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
233 Объявляет — using namespace StereoPannerVertexNames;
235 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
236 Объявляет — FFloatReadRef PanningAmount = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputPanAmount), InParams.OperatorSettings);
237 Объявляет — FPanningLawReadRef PanningLaw = InputData.GetOrCreateDefaultDataReadReference<FEnumPanningLaw>(METASOUND_GET_PARAM_NAME(InputPanningLaw), InParams.OperatorSettings);
239 Возвращает MakeUnique<FStereoPannerOperator>(InParams.OperatorSettings, AudioIn, PanningAmount, PanningLaw)
```

<a id="sym-692479"></a>

## Metasound::SubharmonizerNodePrivate::FSubharmonizer::Process

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 41 · prototype

```
void Metasound::SubharmonizerNodePrivate::FSubharmonizer::Process(const float * InBuffer,const int32 NumFrames,float * BufferOut)
```

[Разбор связанной реализации](symbols-0693.md#sym-692495)

Комментарий исходника

```
Audio processor
```

<a id="sym-692480"></a>

## Metasound::SubharmonizerNodePrivate::FSubharmonizer::Update

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 44 · prototype

```
void Metasound::SubharmonizerNodePrivate::FSubharmonizer::Update(const int32 InSubharmonic,const bool bOctaverModeIn)
```

[Разбор связанной реализации](symbols-0693.md#sym-692496)

Комментарий исходника

```
Parameter update
```

<a id="sym-692481"></a>

## Metasound::SubharmonizerNodePrivate::FSubharmonizer::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 47 · prototype

```
void Metasound::SubharmonizerNodePrivate::FSubharmonizer::Reset()
```

[Разбор связанной реализации](symbols-0693.md#sym-692497)

Комментарий исходника

```
Reset processor
```

<a id="sym-692482"></a>

## Metasound::FSubharmonizerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 77 · prototype

```
const FNodeClassMetadata & Metasound::FSubharmonizerOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692498)

<a id="sym-692483"></a>

## Metasound::FSubharmonizerOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 78 · prototype

```
const FVertexInterface & Metasound::FSubharmonizerOperator::GetDefaultInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692493)

<a id="sym-692484"></a>

## Metasound::FSubharmonizerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 79 · prototype

```
TUniquePtr<IOperator> Metasound::FSubharmonizerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692500)

<a id="sym-692485"></a>

## Metasound::FSubharmonizerOperator::FSubharmonizerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 81 · prototype

```
Metasound::FSubharmonizerOperator::FSubharmonizerOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioIn,const FFloatReadRef & InFrequencyIn,const FFloatReadRef & InGainDBIn,const FInt32ReadRef & InSubharmonicIn,const FBoolReadRef & InOctaverModeIn)
```

[Разбор связанной реализации](symbols-0693.md#sym-692501)

<a id="sym-692486"></a>

## Metasound::FSubharmonizerOperator::~FSubharmonizerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 89 · prototype

```
Metasound::FSubharmonizerOperator::~FSubharmonizerOperator()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692487"></a>

## Metasound::FSubharmonizerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 91 · prototype

```
void Metasound::FSubharmonizerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692502)

<a id="sym-692488"></a>

## Metasound::FSubharmonizerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 93 · prototype

```
void Metasound::FSubharmonizerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692503)

<a id="sym-692489"></a>

## Metasound::FSubharmonizerOperator::UpdateParams

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 95 · prototype

```
void Metasound::FSubharmonizerOperator::UpdateParams()
```

[Разбор связанной реализации](symbols-0693.md#sym-692504)

<a id="sym-692490"></a>

## Metasound::FSubharmonizerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 97 · prototype

```
void Metasound::FSubharmonizerOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692505)

<a id="sym-692491"></a>

## Metasound::FSubharmonizerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 99 · prototype

```
void Metasound::FSubharmonizerOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692507)

<a id="sym-692492"></a>

## Metasound::FSubharmonizerOperator::InternalReset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 103 · prototype

```
void Metasound::FSubharmonizerOperator::InternalReset()
```

[Разбор связанной реализации](symbols-0693.md#sym-692506)

Комментарий исходника

```
Internal reset function
```

<a id="sym-692493"></a>

## Metasound::FSubharmonizerOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 170 · function

```
const FVertexInterface & Metasound::FSubharmonizerOperator::GetDefaultInterface()
```

Границы Ctags · строки 170–192

```
172 Объявляет — using namespace SubharmonizerVertexNames;
174 Объявляет — auto CreateDefaultInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio))); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFrequency), 80.0f)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLinearGain), 1.f)); InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputSubharmonic), 1)); InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputOctaverMode), false)); FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio))); return FVertexInterface(InputInterface, OutputInterface); };
189 Объявляет — static const FVertexInterface Interface = CreateDefaultInterface();
191 Возвращает Interface
```

<a id="sym-692494"></a>

## Metasound::FSubharmonizerOperator::GetDefaultInterface::__anondad31d8b0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 175 · function

```
FVertexInterface Metasound::FSubharmonizerOperator::GetDefaultInterface::__anondad31d8b0102()
```

Лямбда AST · строки 175–187

```
174 Захват лямбды — []
176 Объявляет — FInputVertexInterface InputInterface;
177 Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)))
178 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputFrequency), 80.0f))
179 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLinearGain), 1.f))
180 Вызывает InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputSubharmonic), 1))
181 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputOctaverMode), false))
183 Объявляет — FOutputVertexInterface OutputInterface;
184 Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)))
186 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692495"></a>

## Metasound::SubharmonizerNodePrivate::FSubharmonizer::Process

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 194 · function

```
void Metasound::SubharmonizerNodePrivate::FSubharmonizer::Process(const float * InBuffer,const int32 NumFrames,float * BufferOut)
```

Границы Ctags · строки 194–255

```
197 Если (bOctaverMode)
200   Объявляет — const int32 SubharmonicBaseMask = SubharmonicBase - 1;
203   Цикл — for (int32 i = 0; i < NumFrames; ++i)
206     Объявляет — const bool bNewSign = InBuffer[i] > 0.f;
209     Если (bLastSign != bNewSign)
212       Операция — ++CurrentSignState
214       Записывает в CurrentSignState значение CurrentSignState & SubharmonicBaseMask
218     Записывает в BufferOut[i] значение ((CurrentSignState & SubharmonicBitmask) ? 1.f : -1.f)
221     Записывает в bLastSign значение bNewSign
225 Иначе
228   Цикл — for (int32 i = 0; i < NumFrames; ++i)
231     Объявляет — const bool bNewSign = InBuffer[i] > 0.f;
234     Если (bLastSign != bNewSign)
237       Записывает в CurrentSignState значение FMath::Modulo(++CurrentSignState, SubharmonicBase)
240       Если (CurrentSignState == 0)
242         Записывает в bPolarity значение !bPolarity
247     Записывает в BufferOut[i] значение bPolarity ? 1.f : -1.f
250     Записывает в bLastSign значение bNewSign
```

<a id="sym-692496"></a>

## Metasound::SubharmonizerNodePrivate::FSubharmonizer::Update

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 257 · function

```
void Metasound::SubharmonizerNodePrivate::FSubharmonizer::Update(const int32 InSubharmonic,const bool bOctaverModeIn)
```

Границы Ctags · строки 257–276

```
260 Записывает в Subharmonic значение InSubharmonic
261 Записывает в bOctaverMode значение bOctaverModeIn
264 Записывает в SubharmonicBitmask значение 1 << Subharmonic
267 Если (bOctaverMode)
269   Записывает в SubharmonicBase значение 1 << FMath::Min(Subharmonic + 1, 7)
271 Иначе
273   Записывает в SubharmonicBase значение FMath::Min(Subharmonic + 1, 7)
```

<a id="sym-692497"></a>

## Metasound::SubharmonizerNodePrivate::FSubharmonizer::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 278 · function

```
void Metasound::SubharmonizerNodePrivate::FSubharmonizer::Reset()
```

Границы Ctags · строки 278–285

```
281 Записывает в Subharmonic значение 2
282 Записывает в bLastSign значение false
283 Записывает в CurrentSignState значение 0
284 Записывает в bOctaverMode значение false
```

<a id="sym-692498"></a>

## Metasound::FSubharmonizerOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 287 · function

```
const FNodeClassMetadata & Metasound::FSubharmonizerOperator::GetNodeInfo()
```

Границы Ctags · строки 287–319

```
289 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Subharmonizer")); FText NodeDisplayName = METASOUND_LOCTEXT("SubharmonizerDisplayNamePattern", "Subharmonizer"); const FText NodeDescription = METASOUND_LOCTEXT("SubharmonizerDescription", "Generates a subharmonic of the input audio signal."); TArray<const FText> NodeKeywords { METASOUND_LOCTEXT("SubharmonizerKeyword_Subharmonic", "Subharmonic"), METASOUND_LOCTEXT("SubharmonizerKeyword_Octaver", "Octaver"), METASOUND_LOCTEXT("SubharmonizerKeyword_Bass", "Bass") }; FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetDefaultInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords.Append(NodeKeywords); return Info; };
316 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
318 Возвращает Info
```

<a id="sym-692499"></a>

## Metasound::FSubharmonizerOperator::GetNodeInfo::__anondad31d8b0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 290 · function

```
FNodeClassMetadata Metasound::FSubharmonizerOperator::GetNodeInfo::__anondad31d8b0202()
```

Лямбда AST · строки 290–314

```
289 Захват лямбды — []
291 Объявляет — FName OperatorName = *FString::Printf(TEXT("Subharmonizer"));
292 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT("SubharmonizerDisplayNamePattern", "Subharmonizer");
293 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("SubharmonizerDescription", "Generates a subharmonic of the input audio signal.");
294 Объявляет — TArray<const FText> NodeKeywords { METASOUND_LOCTEXT("SubharmonizerKeyword_Subharmonic", "Subharmonic"), METASOUND_LOCTEXT("SubharmonizerKeyword_Octaver", "Octaver"), METASOUND_LOCTEXT("SubharmonizerKeyword_Bass", "Bass") };
301 Объявляет — FNodeClassMetadata Info;
302 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, TEXT("") }
303 Записывает в Info.MajorVersion значение 1
304 Записывает в Info.MinorVersion значение 0
305 Записывает в Info.DisplayName значение NodeDisplayName
306 Записывает в Info.Description значение NodeDescription
307 Записывает в Info.Author значение PluginAuthor
308 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
309 Записывает в Info.DefaultInterface значение GetDefaultInterface()
310 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
311 Вызывает Info.Keywords.Append(NodeKeywords)
313 Возвращает Info
```

<a id="sym-692500"></a>

## Metasound::FSubharmonizerOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 321 · function

```
TUniquePtr<IOperator> Metasound::FSubharmonizerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 321–341

```
324 Объявляет — using namespace SubharmonizerVertexNames;
326 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
328 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
329 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputFrequency), InParams.OperatorSettings);
330 Объявляет — FFloatReadRef LinearGainIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputLinearGain), InParams.OperatorSettings);
331 Объявляет — FInt32ReadRef SubharmonicIn = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputSubharmonic), InParams.OperatorSettings);
332 Объявляет — FBoolReadRef OctaverModeIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputOctaverMode), InParams.OperatorSettings);
334 Возвращает MakeUnique<FSubharmonizerOperator>(InParams.OperatorSettings, AudioIn, FrequencyIn, LinearGainIn, SubharmonicIn, OctaverModeIn )
```

<a id="sym-692501"></a>

## Metasound::FSubharmonizerOperator::FSubharmonizerOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 343 · function

```
Metasound::FSubharmonizerOperator::FSubharmonizerOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioIn,const FFloatReadRef & InFrequencyIn,const FFloatReadRef & InLinearGainIn,const FInt32ReadRef & InSubharmonicIn,const FBoolReadRef & InOctaverModeIn)
```

AST · строки 343–361

```
350 Инициализирует — : AudioIn(InAudioIn) , FrequencyIn(InFrequencyIn) , LinearGainIn(InLinearGainIn) , SubharmonicIn(InSubharmonicIn) , OctaverModeIn(InOctaverModeIn) , AudioOut(TDataWriteReferenceFactory<FAudioBuffer>::CreateExplicitArgs(InSettings))
357 Записывает в NumFramesPerBlock значение InSettings.GetNumFramesPerBlock()
358 Записывает в SampleRate значение InSettings.GetSampleRate()
360 Вызывает InternalReset()
```

<a id="sym-692502"></a>

## Metasound::FSubharmonizerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 363 · function

```
void Metasound::FSubharmonizerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 363–372

```
365 Объявляет — using namespace SubharmonizerVertexNames;
367 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioIn)
368 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFrequency), FrequencyIn)
369 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLinearGain), LinearGainIn)
370 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSubharmonic), SubharmonicIn)
371 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOctaverMode), OctaverModeIn)
```

<a id="sym-692503"></a>

## Metasound::FSubharmonizerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 374 · function

```
void Metasound::FSubharmonizerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 374–379

```
376 Объявляет — using namespace SubharmonizerVertexNames;
378 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOut)
```

<a id="sym-692504"></a>

## Metasound::FSubharmonizerOperator::UpdateParams

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 381 · function

```
void Metasound::FSubharmonizerOperator::UpdateParams()
```

AST · строки 381–426

```
384 Записывает в LPFFilterFrequency значение FMath::Clamp(*FrequencyIn, MinFilterFrequency, MaxFilterFrequency)
385 Записывает в HPFFilterFrequency значение FMath::Max(MinFilterFrequency, LPFFilterFrequency * 0.5)
386 Записывает в InputSubharmonic значение FMath::Clamp(*SubharmonicIn,MinInputSubharmonic, MaxInputSubharmonic)
387 Записывает в LinearGain значение FMath::Max(*LinearGainIn, 0.f)
390 Если (!FMath::IsNearlyEqual(PreviouisFilterFrequency, LPFFilterFrequency))
392   Вызывает InputLowPassFilter.SetFrequency(LPFFilterFrequency)
393   Вызывает OutputLowPassFilter.SetFrequency(LPFFilterFrequency / FMath::Pow(2.f, *SubharmonicIn))
394   Вызывает OutputHighPassFilter.SetFrequency(HPFFilterFrequency / FMath::Pow(2.f, *SubharmonicIn))
396   Записывает в PreviouisFilterFrequency значение LPFFilterFrequency
400 Если (!FMath::IsNearlyEqual(LinearGain, *LinearGainIn))
402   Записывает в LinearGain значение FMath::Max(*LinearGainIn, 0.f)
406 Если (PreviousInputSubharmonic != InputSubharmonic || bOctaverMode != *OctaverModeIn)
408   Записывает в bOctaverMode значение *OctaverModeIn
409   Вызывает Subharmonizer.Update(InputSubharmonic, bOctaverMode)
412   Если (bOctaverMode)
414     Вызывает OutputLowPassFilter.SetFrequency(LPFFilterFrequency / FMath::Pow(2.f, InputSubharmonic))
415     Вызывает OutputHighPassFilter.SetFrequency(HPFFilterFrequency / FMath::Pow(2.f, InputSubharmonic))
417   Иначе
419     Вызывает OutputLowPassFilter.SetFrequency(LPFFilterFrequency / FMath::Max(InputSubharmonic, 1))
420     Вызывает OutputLowPassFilter.SetFrequency(LPFFilterFrequency / FMath::Max(InputSubharmonic + 1, 1))
424   Записывает в PreviousInputSubharmonic значение InputSubharmonic
```

<a id="sym-692505"></a>

## Metasound::FSubharmonizerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 428 · function

```
void Metasound::FSubharmonizerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 428–435

```
431 Записывает в NumFramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
432 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
434 Вызывает InternalReset()
```

<a id="sym-692506"></a>

## Metasound::FSubharmonizerOperator::InternalReset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 437 · function

```
void Metasound::FSubharmonizerOperator::InternalReset()
```

AST · строки 437–499

```
440 Записывает в MaxFilterFrequency значение SampleRate * 0.5
443 Вызывает ScratchBufferA.Init(0.f,NumFramesPerBlock)
444 Вызывает ScratchBufferB.Init(0.f,NumFramesPerBlock)
445 Вызывает EnvelopeBuffer.Init(0.f, NumFramesPerBlock)
446 Вызывает GainInterpolationBuffer.Init(0.f, NumFramesPerBlock)
449 Записывает в LinearGain значение FMath::Max(*LinearGainIn, 0.f)
452 Записывает в PreviousLinearGain значение LinearGain
455 Вызывает Subharmonizer.Reset()
458 Записывает в InputSubharmonic значение FMath::Clamp(*SubharmonicIn, MinInputSubharmonic, MaxInputSubharmonic)
459 Записывает в PreviousInputSubharmonic значение InputSubharmonic
462 Записывает в bOctaverMode значение *OctaverModeIn
463 Вызывает Subharmonizer.Update(InputSubharmonic, bOctaverMode)
466 Записывает в LPFFilterFrequency значение FMath::Clamp(*FrequencyIn, MinFilterFrequency, MaxFilterFrequency)
469 Записывает в HPFFilterFrequency значение FMath::Max(MinFilterFrequency, LPFFilterFrequency * 0.5)
470 Записывает в PreviouisFilterFrequency значение LPFFilterFrequency
473 Вызывает InputLowPassFilter.Init(SampleRate, 1, Audio::EBiquadFilter::ButterworthLowPass, LPFFilterFrequency)
476 Вызывает OutputLowPassFilter.Init(SampleRate, 1, Audio::EBiquadFilter::ButterworthLowPass, LPFFilterFrequency / FMath::Pow(2.f, *SubharmonicIn))
479 Вызывает OutputHighPassFilter.Init(SampleRate, 1, Audio::EBiquadFilter::ButterworthHighPass, HPFFilterFrequency / FMath::Pow(2.f, *SubharmonicIn))
482 Вызывает AudioOut->Zero()
485 Объявляет — const Audio::FEnvelopeFollowerInitParams EnvelopeFollowerInitParams( SampleRate, 1, 10.f, 100.f, Audio::EPeakMode::Peak, true, 300.f);
495 Вызывает EnvelopeFollower.Init(EnvelopeFollowerInitParams)
498 Вызывает UpdateParams()
```

<a id="sym-692507"></a>

## Metasound::FSubharmonizerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 501 · function

```
void Metasound::FSubharmonizerOperator::Execute()
```

AST · строки 501–530

```
503 Вызывает UpdateParams()
505 Объявляет — const int32 Frames = AudioIn->Num();
508 Вызывает EnvelopeFollower.ProcessAudio(AudioIn->GetData(), Frames, EnvelopeBuffer.GetData())
511 Вызывает InputLowPassFilter.ProcessAudio(AudioIn->GetData(), Frames, ScratchBufferA.GetData())
514 Вызывает Subharmonizer.Process(ScratchBufferA.GetData(), Frames, ScratchBufferB.GetData())
517 Вызывает OutputLowPassFilter.ProcessAudio(ScratchBufferB.GetData(), Frames, ScratchBufferA.GetData())
520 Вызывает OutputHighPassFilter.ProcessAudio(ScratchBufferA.GetData(), Frames, ScratchBufferB.GetData())
523 Вызывает Audio::ArrayMultiply(ScratchBufferB, EnvelopeBuffer, ScratchBufferA)
526 Вызывает Audio::ArrayFade(ScratchBufferA, PreviousLinearGain, LinearGain, *AudioOut)
529 Записывает в PreviousLinearGain значение LinearGain
```

<a id="sym-692508"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSubharmonizerNode.cpp, строка 534 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FSubharmonizerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692509"></a>

## Metasound::Generators::TVoiceGenerator::TVoiceGenerator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 67 · prototype

```
Metasound::Generators::TVoiceGenerator::TVoiceGenerator()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692510"></a>

## Metasound::Generators::TVoiceGenerator::TVoiceGenerator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 69 · function

```
Metasound::Generators::TVoiceGenerator::TVoiceGenerator(const FVoiceGeneratorInitArgs & InitArgs)
```

AST · строки 69–75

```
70 Инициализирует — : DetuneRatio(InitArgs.DetuneRatio) , PanRatio(InitArgs.PanRatio) , EntropyTarget(InitArgs.Entropy)
74 Записывает в Generator.Phase значение InitArgs.Phase
```

<a id="sym-692511"></a>

## Metasound::Generators::TVoiceGenerator::Process

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 77 · function

```
void Metasound::Generators::TVoiceGenerator::Process(const FVoiceGeneratorArgs & InArgs)
```

AST · строки 77–95

```
79 Объявляет — const float Entropy = 1.f + InArgs.Entropy * EntropyTarget;
80 Объявляет — const float FreqOffset = FMath::Pow(FMath::Pow(InArgs.DetuneMultiplier, Entropy), DetuneRatio);
81 Объявляет — const float TargetFreq = InArgs.FrequencyHz * FreqOffset;
83 Объявляет — FGeneratorArgs Args = { InArgs.SampleRate, TargetFreq, InArgs.GlideEaseFactor, InArgs.PulseWidth, true, InArgs.AlignedBuffer, InArgs.Fm };
94 Вызывает Generator(Args)
```

<a id="sym-692512"></a>

## Metasound::Generators::FillGeneratorsArray

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 107 · function

```
void Metasound::Generators::FillGeneratorsArray(FGeneratorArray & GeneratorArray,const int32 NumVoicesToInit,const float SampleRate)
```

AST · строки 107–155

```
109 Вызывает GeneratorArray.Reset(NumVoicesToInit)
111 Объявляет — TArray<FVoiceGeneratorInitArgs, TInlineAllocator<MAX_SUPEROSCILLATOR_VOICES>> VoiceArgs;
113 Вызывает VoiceArgs.Add({ SampleRate })
116 Объявляет — const float NumOffSetsNeeded = FMath::CeilToInt32((float)NumVoicesToInit * 0.5f);
117 Цикл — for (int32 OffsetIdx = 0; OffsetIdx < NumOffSetsNeeded; OffsetIdx++)
119   Объявляет — const float Offset = (NumOffSetsNeeded - OffsetIdx) / NumOffSetsNeeded;
122   Объявляет — const float PanSign = (OffsetIdx % 2 == 0) ? 1.f : -1.f;
124   Объявляет — FVoiceGeneratorInitArgs PosArgs = { SampleRate, Offset, Offset, Offset * PanSign, FMath::FRandRange(-1.f, 1.f) };
133   Вызывает VoiceArgs.Add(PosArgs)
135   Объявляет — FVoiceGeneratorInitArgs NegArgs = { SampleRate, Offset + 0.5f, -Offset, -Offset * PanSign, FMath::FRandRange(-1.f, 1.f) };
144   Вызывает VoiceArgs.Add(NegArgs)
147 Вызывает check(VoiceArgs.Num() >= NumVoicesToInit)
149 Цикл — for (int32 VoiceIdx = 0; VoiceIdx < NumVoicesToInit; VoiceIdx++)
151   Объявляет — FSuperOsc Osc = FSuperOsc(TInPlaceType<OscillatorType>(), VoiceArgs[VoiceIdx]);
153   Вызывает GeneratorArray.Add(Osc)
```

<a id="sym-692513"></a>

## Metasound::FSuperOscillatorOperator::FSuperOscillatorOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 199 · function

```
Metasound::FSuperOscillatorOperator::FSuperOscillatorOperator(const FSuperOscillatorOperatorConstructParams & InConstructParams)
```

AST · строки 199–219

```
200 Инициализирует — : SampleRate(InConstructParams.Settings.GetSampleRate()) , Nyquist(InConstructParams.Settings.GetSampleRate() / 2.0f) , bEnabled(InConstructParams.Enabled) , bLimit(InConstructParams.Limiter) , NumVoices(FMath::Clamp(InConstructParams.NumVoices, 1, 16)) , BaseFrequency(InConstructParams.BaseFrequency) , MaxDetune(InConstructParams.MaxDetuneSemitones) , Entropy(InConstructParams.Entropy) , DetuneDb(InConstructParams.DetunedVoiceVolumeDb) , GlideFactor(InConstructParams.GlideFactor) , PulseWidth(InConstructParams.PulseWidth) , bUseModulation(InConstructParams.bUseModulation) , Fm(InConstructParams.Fm) , OscType(InConstructParams.OscType)
216 Вызывает ScratchBuffer.SetNumZeroed(InConstructParams.Settings.GetNumFramesPerBlock())
218 Вызывает InitializeGenerators()
```

<a id="sym-692514"></a>

## Metasound::FSuperOscillatorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 221 · function

```
void Metasound::FSuperOscillatorOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 221–236

```
223 Объявляет — using namespace SuperOscillatorVertexNames;
225 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(EnabledPin), bEnabled)
226 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(LimitOutputPin), bLimit)
227 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(BaseFrequencyPin), BaseFrequency)
228 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(NumVoicesPin), NumVoices)
229 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(MaxDetunePin), MaxDetune)
230 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(DetuneVolumePin), DetuneDb)
231 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(GlideFactorPin), GlideFactor)
232 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(PulseWidthPin), PulseWidth)
233 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(FrequencyModPin), Fm)
234 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(EntropyPin), Entropy)
235 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(WaveTypePin), OscType)
```

<a id="sym-692515"></a>

## Metasound::FSuperOscillatorOperator::FillOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 238 · function

```
void Metasound::FSuperOscillatorOperator::FillOutputs(const float Gain=1.f,const float LinearPan=0.f)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-692516"></a>

## Metasound::FSuperOscillatorOperator::ZeroOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 239 · function

```
void Metasound::FSuperOscillatorOperator::ZeroOutputs()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-692517"></a>

## Metasound::FSuperOscillatorOperator::GetStereoWidth

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 240 · function

```
float Metasound::FSuperOscillatorOperator::GetStereoWidth() const
```

AST · строки 240–240

```
240 Возвращает 0.f
```

<a id="sym-692518"></a>

## Metasound::FSuperOscillatorOperator::ResetLimiters

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 241 · prototype

```
void Metasound::FSuperOscillatorOperator::ResetLimiters()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-692519"></a>

## Metasound::FSuperOscillatorOperator::SetLimiterSettings

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 243 · function

```
void Metasound::FSuperOscillatorOperator::SetLimiterSettings(Audio::FDynamicsProcessor & InLimiter) const
```

AST · строки 243–255

```
245 Вызывает InLimiter.Init(SampleRate, 1)
246 Вызывает InLimiter.SetLookaheadMsec(5.0f)
247 Вызывает InLimiter.SetAttackTime(20.0f)
248 Вызывает InLimiter.SetReleaseTime(200.0f)
249 Вызывает InLimiter.SetThreshold(-6.0f)
250 Вызывает InLimiter.SetRatio(10.f)
251 Вызывает InLimiter.SetOutputGain(0.0f)
252 Вызывает InLimiter.SetAnalogMode(true)
253 Вызывает InLimiter.SetPeakMode(Audio::EPeakMode::Peak)
254 Вызывает InLimiter.SetProcessingMode(Audio::EDynamicsProcessingMode::Compressor)
```

<a id="sym-692520"></a>

## Metasound::FSuperOscillatorOperator::LimitOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 257 · function

```
void Metasound::FSuperOscillatorOperator::LimitOutput()
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-692521"></a>

## Metasound::FSuperOscillatorOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 259 · function

```
void Metasound::FSuperOscillatorOperator::Execute()
```

AST · строки 259–322

```
261 Объявляет — using namespace Generators;
263 Если (Generators.IsEmpty())
265   Завершает вызов без значения
268 Объявляет — const float ClampedFreq = FMath::Clamp(*BaseFrequency, -Nyquist, Nyquist);
269 Объявляет — const float ClampedEntropy = FMath::Clamp(*Entropy, 0.f, 1.f);
270 Объявляет — const float ClampedGlideEase = Audio::GetLogFrequencyClamped(*GlideFactor, { 0.0f, 1.0f }, { 1.0f, 0.0001f });
273 Объявляет — constexpr float DetuneClamp = 12.f * 4.f;
274 Объявляет — const float DetuneRatio = Audio::GetFrequencyMultiplier(FMath::Clamp(*MaxDetune, -DetuneClamp, DetuneClamp));
275 Объявляет — const float DetuneChannelGain = Audio::ConvertToLinear(FMath::Clamp(*DetuneDb, MIN_VOLUME_DECIBELS, 24.f));
276 Объявляет — const float ClampedPulsueWidth = FMath::Clamp(*PulseWidth, 0.01f, 0.99f);
278 Объявляет — const int32 NumFrames = ScratchBuffer.Num();
279 Вызывает ScratchBuffer.SetNumZeroed(ScratchBuffer.Num())
281 Вызывает ZeroOutputs()
283 Если (*bEnabled && NumFrames > 0)
285   Объявляет — const FVoiceGeneratorArgs Args = { SampleRate, ClampedFreq, DetuneRatio, ClampedEntropy, ClampedGlideEase, ClampedPulsueWidth, DetuneChannelGain, GetStereoWidth(), MakeArrayView(ScratchBuffer.GetData(), NumFrames), MakeArrayView(Fm->GetData(), NumFrames) };
299   Объявляет — const auto GenerateFunc = [&Args](auto& Osc) -> float { Osc.Process(Args); return Osc.PanRatio; };
305   Объявляет — bool bFirstVoiceProcessed = false;
307   Перебор — for (FSuperOsc& Generator : Generators)
309     Объявляет — const float Gain = bFirstVoiceProcessed ? Args.BlendGain : 1.f;
310     Объявляет — const float PanRatio = Visit(GenerateFunc, Generator);
312     Вызывает FillOutputs(Gain, PanRatio * Args.StereoWidth)
314     Записывает в bFirstVoiceProcessed значение true
317   Если (*bLimit)
319     Вызывает LimitOutput()
```

<a id="sym-692522"></a>

## Metasound::FSuperOscillatorOperator::Execute::__anon7c63f78d0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 300 · function

```
float Metasound::FSuperOscillatorOperator::Execute::__anon7c63f78d0102(auto& Osc)
```

Лямбда AST · строки 300–303

```
299 Захват лямбды — [&Args]
301 Вызывает Osc.Process(Args)
302 Возвращает Osc.PanRatio
```

<a id="sym-692523"></a>

## Metasound::FSuperOscillatorOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 324 · function

```
void Metasound::FSuperOscillatorOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 324–330

```
326 Вызывает ZeroOutputs()
327 Вызывает ResetLimiters()
329 Вызывает InitializeGenerators()
```

<a id="sym-692524"></a>

## Metasound::FSuperOscillatorOperator::InitializeGenerators

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 334 · function

```
void Metasound::FSuperOscillatorOperator::InitializeGenerators()
```

AST · строки 334–382

```
336 Объявляет — using namespace Generators;
338 Если (bUseModulation)
341   Выбор ветви — switch (OscType)
343     Ветка ELfoWaveshapeType::Sine
344       Вызывает FillGeneratorsArray<TVoiceGenerator<FSineWaveTableWithFm>>(Generators, NumVoices, SampleRate)
345       Выходит из ближайшего цикла или switch — break;
346     Ветка ELfoWaveshapeType::Triangle
347       Вызывает FillGeneratorsArray<TVoiceGenerator<FTrianglePolysmoothWithFm>>(Generators, NumVoices, SampleRate)
348       Выходит из ближайшего цикла или switch — break;
349     Ветка ELfoWaveshapeType::Square
350       Вызывает FillGeneratorsArray<TVoiceGenerator<FSquarePolysmoothWithFm>>(Generators, NumVoices, SampleRate)
351       Выходит из ближайшего цикла или switch — break;
352     Ветка ELfoWaveshapeType::Saw
353       Вызывает FillGeneratorsArray<TVoiceGenerator<FSawPolysmoothWithFm>>(Generators, NumVoices, SampleRate)
354       Выходит из ближайшего цикла или switch — break;
355     Ветка default
356       Вызывает check(!"Unsupported Wave Shape in FSuperOscillatorOperator")
357       Завершает вызов без значения
360 Иначе
363   Выбор ветви — switch (OscType)
365     Ветка ELfoWaveshapeType::Sine
366       Вызывает FillGeneratorsArray<TVoiceGenerator<FSineWaveTable>>(Generators, NumVoices, SampleRate)
367       Выходит из ближайшего цикла или switch — break;
368     Ветка ELfoWaveshapeType::Triangle
369       Вызывает FillGeneratorsArray<TVoiceGenerator<FTrianglePolysmooth>>(Generators, NumVoices, SampleRate)
370       Выходит из ближайшего цикла или switch — break;
371     Ветка ELfoWaveshapeType::Square
372       Вызывает FillGeneratorsArray<TVoiceGenerator<FSquarePolysmooth>>(Generators, NumVoices, SampleRate)
373       Выходит из ближайшего цикла или switch — break;
374     Ветка ELfoWaveshapeType::Saw
375       Вызывает FillGeneratorsArray<TVoiceGenerator<FSawPolysmooth>>(Generators, NumVoices, SampleRate)
376       Выходит из ближайшего цикла или switch — break;
377     Ветка default
378       Вызывает check(!"Unsupported Wave Shape in FSuperOscillatorOperator")
379       Завершает вызов без значения
```

<a id="sym-692525"></a>

## Metasound::FSuperOscillatorOperatorMono::FSuperOscillatorOperatorMono

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 413 · function

```
Metasound::FSuperOscillatorOperatorMono::FSuperOscillatorOperatorMono(const FSuperOscillatorOperatorConstructParams & InConstructParams)
```

AST · строки 413–418

```
414 Инициализирует — : FSuperOscillatorOperator(InConstructParams) , AudioBuffer(FAudioBufferWriteRef::CreateNew(InConstructParams.Settings))
417 Вызывает SetLimiterSettings(Limiter)
```

<a id="sym-692526"></a>

## Metasound::FSuperOscillatorOperatorMono::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 420 · function

```
const FNodeClassMetadata & Metasound::FSuperOscillatorOperatorMono::GetNodeInfo()
```

Границы Ctags · строки 420–439

```
422 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { StandardNodes::Namespace, TEXT("SuperOscillatorMono"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_SuperOscillatorMonoNodeDisplayName", "SuperOscillator (Mono)"); Info.Description = METASOUND_LOCTEXT("Metasound_SuperOscillatorNodeDescription", "Generates audio using multiple internal oscillators."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = { METASOUND_LOCTEXT("OscKeyword", "Osc"), METASOUND_LOCTEXT("FMKeyword", "FM"), METASOUND_LOCTEXT("SynthesisKeyword", "Synthesis") }; return Info; };
437 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
438 Возвращает Info
```

<a id="sym-692527"></a>

## Metasound::FSuperOscillatorOperatorMono::GetNodeInfo::__anon7c63f78d0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 423 · function

```
FNodeClassMetadata Metasound::FSuperOscillatorOperatorMono::GetNodeInfo::__anon7c63f78d0202()
```

Лямбда AST · строки 423–436

```
422 Захват лямбды — []
424 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
425 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("SuperOscillatorMono"), StandardNodes::AudioVariant }
426 Записывает в Info.MajorVersion значение 1
427 Записывает в Info.MinorVersion значение 0
428 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_SuperOscillatorMonoNodeDisplayName", "SuperOscillator (Mono)")
429 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_SuperOscillatorNodeDescription", "Generates audio using multiple internal oscillators.")
430 Записывает в Info.Author значение PluginAuthor
431 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
432 Записывает в Info.DefaultInterface значение GetVertexInterface()
433 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
434 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("OscKeyword", "Osc"), METASOUND_LOCTEXT("FMKeyword", "FM"), METASOUND_LOCTEXT("SynthesisKeyword", "Synthesis") }
435 Возвращает Info
```

<a id="sym-692528"></a>

## Metasound::FSuperOscillatorOperatorMono::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 441 · function

```
const FVertexInterface & Metasound::FSuperOscillatorOperatorMono::GetVertexInterface()
```

Границы Ctags · строки 441–466

```
443 Объявляет — using namespace SuperOscillatorVertexNames;
445 Объявляет — static const FVertexInterface Interface { FInputVertexInterface{ TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(EnabledPin), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(LimitOutputPin), true), TInputConstructorVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(NumVoicesPin), 3), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(BaseFrequencyPin), 440.f), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(FrequencyModPin)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MaxDetunePin), -0.25f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(EntropyPin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(DetuneVolumePin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(GlideFactorPin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(PulseWidthPin), 0.5f), TInputConstructorVertex<FEnumLfoWaveshapeType>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTypePin)) }, FOutputVertexInterface{ TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(AudioOutPin)) } };
465 Возвращает Interface
```

<a id="sym-692529"></a>

## Metasound::FSuperOscillatorOperatorMono::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 468 · function

```
TUniquePtr<IOperator> Metasound::FSuperOscillatorOperatorMono::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 468–493

```
470 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
472 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
474 Объявляет — using namespace SuperOscillatorVertexNames;
475 Объявляет — FSuperOscillatorOperatorConstructParams OpParams { Settings, InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(EnabledPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(LimitOutputPin), Settings), InputData.GetOrCreateDefaultValue<int32>(METASOUND_GET_PARAM_NAME(NumVoicesPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(BaseFrequencyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(DetuneVolumePin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MaxDetunePin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(EntropyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(GlideFactorPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PulseWidthPin), Settings), InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(FrequencyModPin)), InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(FrequencyModPin), Settings), InputData.GetOrCreateDefaultValue<FEnumLfoWaveshapeType>(METASOUND_GET_PARAM_NAME(WaveTypePin), Settings) };
492 Возвращает MakeUnique<FSuperOscillatorOperatorMono>(OpParams)
```

<a id="sym-692530"></a>

## Metasound::FSuperOscillatorOperatorMono::ZeroOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 495 · function

```
void Metasound::FSuperOscillatorOperatorMono::ZeroOutputs()
```

Передаёт управление AudioBuffer->Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает AudioBuffer->Zero()
```

<a id="sym-692531"></a>

## Metasound::FSuperOscillatorOperatorMono::FillOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 500 · function

```
void Metasound::FSuperOscillatorOperatorMono::FillOutputs(const float Gain=1.f,const float LinearPan=0.f)
```

Передаёт управление Audio::ArrayMixIn с аргументами ScratchBuffer, *AudioBuffer, Gain * PreLimiterGain. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает Audio::ArrayMixIn(ScratchBuffer, *AudioBuffer, Gain * PreLimiterGain)
```

<a id="sym-692532"></a>

## Metasound::FSuperOscillatorOperatorMono::LimitOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 505 · function

```
void Metasound::FSuperOscillatorOperatorMono::LimitOutput()
```

AST · строки 505–508

```
507 Вызывает Limiter.ProcessAudio(AudioBuffer->GetData(), AudioBuffer->Num(), AudioBuffer->GetData())
```

<a id="sym-692533"></a>

## Metasound::FSuperOscillatorOperatorMono::ResetLimiters

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 510 · function

```
void Metasound::FSuperOscillatorOperatorMono::ResetLimiters()
```

Передаёт управление SetLimiterSettings с аргументами Limiter. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает SetLimiterSettings(Limiter)
```

<a id="sym-692534"></a>

## Metasound::FSuperOscillatorOperatorMono::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 515 · function

```
void Metasound::FSuperOscillatorOperatorMono::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление Super::BindInputs с аргументами InOutVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает Super::BindInputs(InOutVertexData)
```

<a id="sym-692535"></a>

## Metasound::FSuperOscillatorOperatorMono::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 520 · function

```
void Metasound::FSuperOscillatorOperatorMono::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 520–524

```
522 Объявляет — using namespace SuperOscillatorVertexNames;
523 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AudioOutPin), AudioBuffer)
```

<a id="sym-692536"></a>

## Metasound::FSuperOscillatorOperatorStereo::FSuperOscillatorOperatorStereo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 535 · function

```
Metasound::FSuperOscillatorOperatorStereo::FSuperOscillatorOperatorStereo(const FSuperOscillatorOperatorConstructParams & InConstructParams,FFloatReadRef InStereoWidth)
```

AST · строки 535–543

```
536 Инициализирует — : FSuperOscillatorOperator(InConstructParams) , StereoWidth(InStereoWidth) , AudioLeft(FAudioBufferWriteRef::CreateNew(InConstructParams.Settings)) , AudioRight(FAudioBufferWriteRef::CreateNew(InConstructParams.Settings))
541 Вызывает SetLimiterSettings(LimiterLeft)
542 Вызывает SetLimiterSettings(LimiterRight)
```

<a id="sym-692537"></a>

## Metasound::FSuperOscillatorOperatorStereo::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 545 · function

```
const FNodeClassMetadata & Metasound::FSuperOscillatorOperatorStereo::GetNodeInfo()
```

Границы Ctags · строки 545–564

```
547 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { StandardNodes::Namespace, TEXT("SuperOscillatorStereo"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_SuperOscillatorNodeStereoDisplayName", "SuperOscillator (Stereo)"); Info.Description = METASOUND_LOCTEXT("Metasound_SuperOscillatorNodeDescription", "Generates audio using multiple internal oscillators."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Generators); Info.Keywords = { METASOUND_LOCTEXT("OscKeyword", "Osc"), METASOUND_LOCTEXT("FMKeyword", "FM"), METASOUND_LOCTEXT("SynthesisKeyword", "Synthesis") }; return Info; };
562 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
563 Возвращает Info
```

<a id="sym-692538"></a>

## Metasound::FSuperOscillatorOperatorStereo::GetNodeInfo::__anon7c63f78d0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 548 · function

```
FNodeClassMetadata Metasound::FSuperOscillatorOperatorStereo::GetNodeInfo::__anon7c63f78d0302()
```

Лямбда AST · строки 548–561

```
547 Захват лямбды — []
549 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
550 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("SuperOscillatorStereo"), StandardNodes::AudioVariant }
551 Записывает в Info.MajorVersion значение 1
552 Записывает в Info.MinorVersion значение 0
553 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_SuperOscillatorNodeStereoDisplayName", "SuperOscillator (Stereo)")
554 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_SuperOscillatorNodeDescription", "Generates audio using multiple internal oscillators.")
555 Записывает в Info.Author значение PluginAuthor
556 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
557 Записывает в Info.DefaultInterface значение GetVertexInterface()
558 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Generators)
559 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("OscKeyword", "Osc"), METASOUND_LOCTEXT("FMKeyword", "FM"), METASOUND_LOCTEXT("SynthesisKeyword", "Synthesis") }
560 Возвращает Info
```

<a id="sym-692539"></a>

## Metasound::FSuperOscillatorOperatorStereo::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 566 · function

```
const FVertexInterface & Metasound::FSuperOscillatorOperatorStereo::GetVertexInterface()
```

Границы Ctags · строки 566–593

```
568 Объявляет — using namespace SuperOscillatorVertexNames;
570 Объявляет — static const FVertexInterface Interface { FInputVertexInterface{ TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(EnabledPin), true), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(LimitOutputPin), true), TInputConstructorVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(NumVoicesPin), 3), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(BaseFrequencyPin), 440.f), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(FrequencyModPin)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(MaxDetunePin), -0.25f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(EntropyPin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(DetuneVolumePin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(GlideFactorPin), 0.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(PulseWidthPin), 0.5f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(StereoWidthPin), 0.5f), TInputConstructorVertex<FEnumLfoWaveshapeType>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTypePin)) }, FOutputVertexInterface{ TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(AudioLeftPin)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(AudioRightPin)) } };
592 Возвращает Interface
```

<a id="sym-692540"></a>

## Metasound::FSuperOscillatorOperatorStereo::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 595 · function

```
TUniquePtr<IOperator> Metasound::FSuperOscillatorOperatorStereo::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 595–622

```
597 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
599 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
601 Объявляет — using namespace SuperOscillatorVertexNames;
602 Объявляет — FSuperOscillatorOperatorConstructParams OpParams { Settings, InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(EnabledPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(LimitOutputPin), Settings), InputData.GetOrCreateDefaultValue<int32>(METASOUND_GET_PARAM_NAME(NumVoicesPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(BaseFrequencyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(DetuneVolumePin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(MaxDetunePin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(EntropyPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(GlideFactorPin), Settings), InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(PulseWidthPin), Settings), InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(FrequencyModPin)), InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(FrequencyModPin), Settings), InputData.GetOrCreateDefaultValue<FEnumLfoWaveshapeType>(METASOUND_GET_PARAM_NAME(WaveTypePin), Settings) };
619 Объявляет — FFloatReadRef StereoWidthInput = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(StereoWidthPin), Settings);
621 Возвращает MakeUnique<FSuperOscillatorOperatorStereo>(OpParams, StereoWidthInput)
```

<a id="sym-692541"></a>

## Metasound::FSuperOscillatorOperatorStereo::ZeroOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 624 · function

```
void Metasound::FSuperOscillatorOperatorStereo::ZeroOutputs()
```

AST · строки 624–628

```
626 Вызывает AudioLeft->Zero()
627 Вызывает AudioRight->Zero()
```

<a id="sym-692542"></a>

## Metasound::FSuperOscillatorOperatorStereo::GetStereoWidth

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 630 · function

```
float Metasound::FSuperOscillatorOperatorStereo::GetStereoWidth() const
```

Возвращает результат FMath::Clamp с аргументами *StereoWidth, 0.f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает FMath::Clamp(*StereoWidth, 0.f, 1.f)
```

<a id="sym-692543"></a>

## Metasound::FSuperOscillatorOperatorStereo::FillOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 632 · function

```
void Metasound::FSuperOscillatorOperatorStereo::FillOutputs(const float Gain=1.f,const float LinearPan=0.f)
```

AST · строки 632–641

```
634 Объявляет — float PanLeftGain;
635 Объявляет — float PanRightGain;
637 Вызывает Audio::GetStereoPan(LinearPan, PanLeftGain, PanRightGain)
639 Вызывает Audio::ArrayMixIn(ScratchBuffer, *AudioLeft, Gain * PanLeftGain * PreLimiterGain)
640 Вызывает Audio::ArrayMixIn(ScratchBuffer, *AudioRight, Gain * PanRightGain * PreLimiterGain)
```

<a id="sym-692544"></a>

## Metasound::FSuperOscillatorOperatorStereo::ResetLimiters

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 643 · function

```
void Metasound::FSuperOscillatorOperatorStereo::ResetLimiters()
```

AST · строки 643–647

```
645 Вызывает SetLimiterSettings(LimiterLeft)
646 Вызывает SetLimiterSettings(LimiterRight)
```

<a id="sym-692545"></a>

## Metasound::FSuperOscillatorOperatorStereo::LimitOutput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 649 · function

```
void Metasound::FSuperOscillatorOperatorStereo::LimitOutput()
```

AST · строки 649–653

```
651 Вызывает LimiterLeft.ProcessAudio(AudioLeft->GetData(), AudioLeft->Num(), AudioLeft->GetData())
652 Вызывает LimiterRight.ProcessAudio(AudioRight->GetData(), AudioRight->Num(), AudioRight->GetData())
```

<a id="sym-692546"></a>

## Metasound::FSuperOscillatorOperatorStereo::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 655 · function

```
void Metasound::FSuperOscillatorOperatorStereo::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 655–661

```
657 Вызывает Super::BindInputs(InOutVertexData)
659 Объявляет — using namespace SuperOscillatorVertexNames;
660 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(StereoWidthPin), StereoWidth)
```

<a id="sym-692547"></a>

## Metasound::FSuperOscillatorOperatorStereo::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 663 · function

```
void Metasound::FSuperOscillatorOperatorStereo::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 663–669

```
665 Объявляет — using namespace SuperOscillatorVertexNames;
667 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AudioLeftPin), AudioLeft)
668 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AudioRightPin), AudioRight)
```

<a id="sym-692548"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 684 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FSuperOscillatorNodeMono)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692549"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSuperOscillatorNode.cpp, строка 685 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FSuperOscillatorNodeStereo)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692550"></a>

## Metasound::FSwitchAndRampOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 34 · function

```
const FNodeClassMetadata & Metasound::FSwitchAndRampOperator::GetNodeInfo()
```

Границы Ctags · строки 34–58

```
36 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName OperatorName = TEXT("SwitchAndRamp"); const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_SwitchAndRampNodeDisplayName", "Switch And Ramp"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_SwitchAndRampNodeDescription", "Uses the switch-and-ramp technique to smooth out pops in audio, when triggered at the moment that a pop would occur."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.CategoryHierarchy = { NodeCategories::Filters }; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
56 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
57 Возвращает Info
```

<a id="sym-692551"></a>

## Metasound::FSwitchAndRampOperator::GetNodeInfo::__anon83f742f70102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 37 · function

```
FNodeClassMetadata Metasound::FSwitchAndRampOperator::GetNodeInfo::__anon83f742f70102()
```

Лямбда AST · строки 37–54

```
36 Захват лямбды — []
38 Объявляет — const FName OperatorName = TEXT("SwitchAndRamp");
39 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_SwitchAndRampNodeDisplayName", "Switch And Ramp");
40 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_SwitchAndRampNodeDescription", "Uses the switch-and-ramp technique to smooth out pops in audio, when triggered at the moment that a pop would occur.");
42 Объявляет — FNodeClassMetadata Info;
43 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, TEXT("") }
44 Записывает в Info.MajorVersion значение 1
45 Записывает в Info.MinorVersion значение 0
46 Записывает в Info.DisplayName значение NodeDisplayName
47 Записывает в Info.Description значение NodeDescription
48 Записывает в Info.Author значение PluginAuthor
49 Записывает в Info.CategoryHierarchy значение { NodeCategories::Filters }
50 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
51 Записывает в Info.DefaultInterface значение GetVertexInterface()
53 Возвращает Info
```

<a id="sym-692552"></a>

## Metasound::FSwitchAndRampOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 60 · function

```
const FVertexInterface & Metasound::FSwitchAndRampOperator::GetVertexInterface()
```

Границы Ctags · строки 60–76

```
62 Объявляет — using namespace SwitchAndRampVertexNames;
64 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)), TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSmoothTime), 0.01f) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudio)) ) );
75 Возвращает Interface
```

<a id="sym-692553"></a>

## Metasound::FSwitchAndRampOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 78 · function

```
TUniquePtr<IOperator> Metasound::FSwitchAndRampOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 78–88

```
80 Объявляет — using namespace SwitchAndRampVertexNames;
81 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
83 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
84 Объявляет — FAudioBufferReadRef AudioInput = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
85 Объявляет — FTimeReadRef SmoothTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputSmoothTime), InParams.OperatorSettings);
87 Возвращает MakeUnique<FSwitchAndRampOperator>(InParams.OperatorSettings, TriggerIn, AudioInput, SmoothTime)
```

<a id="sym-692554"></a>

## Metasound::FSwitchAndRampOperator::FSwitchAndRampOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 90 · function

```
Metasound::FSwitchAndRampOperator::FSwitchAndRampOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerIn,const FAudioBufferReadRef & InAudioInput,const FTimeReadRef & InputSmoothTime)
```

AST · строки 90–101

```
95 Инициализирует — : TriggerIn(InTriggerIn) , AudioIn(InAudioInput) , SmoothTime(InputSmoothTime) , AudioOut(FAudioBufferWriteRef::CreateNew(InSettings)) , SampleRate(InSettings.GetSampleRate())
100 Пустое тело функции.
```

<a id="sym-692555"></a>

## Metasound::FSwitchAndRampOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 104 · function

```
void Metasound::FSwitchAndRampOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 104–111

```
106 Объявляет — using namespace SwitchAndRampVertexNames;
108 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), TriggerIn)
109 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio), AudioIn)
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSmoothTime), SmoothTime)
```

<a id="sym-692556"></a>

## Metasound::FSwitchAndRampOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 113 · function

```
void Metasound::FSwitchAndRampOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 113–118

```
115 Объявляет — using namespace SwitchAndRampVertexNames;
117 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputAudio), AudioOut)
```

<a id="sym-692557"></a>

## Metasound::FSwitchAndRampOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 120 · function

```
void Metasound::FSwitchAndRampOperator::Execute()
```

AST · строки 120–175

```
123 Объявляет — auto RunRampLambda = [this](int32 StartFrame, int32 EndFrame) { const float* InputAudio = AudioIn->GetData(); float* OutputAudio = AudioOut->GetData(); //apply the ramp offset, if it's still running int32 RampSamplesLeft = NumRampSamples - RampSampleIndex; int32 LastRampFrame = FMath::Min(StartFrame + RampSamplesLeft, EndFrame); for (int32 i = StartFrame; i < LastRampFrame; ++i) { float Adjustment = 0; if (RampSampleIndex < NumRampSamples) { float RampFraction = (float)RampSampleIndex / NumRampSamples; Adjustment = (1 - RampFraction) * DiscontinuityAmount; ++RampSampleIndex; } OutputAudio[i] = InputAudio[i] + Adjustment; } //copy the rest of the audio as passthrough int32 StartCopyFrame = FMath::Max(StartFrame, LastRampFrame); if (StartCopyFrame < EndFrame) { FMemory::Memcpy(&OutputAudio[StartCopyFrame], &InputAudio[StartCopyFrame], sizeof(float) * (EndFrame - StartCopyFrame)); } MostRecentOutputValue = OutputAudio[EndFrame - 1]; };
153 Вызывает TriggerIn->ExecuteBlock( RunRampLambda, // OnTrigger [this, &RunRampLambda](int32 StartFrame, int32 EndFrame) { // Only run ramp if there are samples to render out. Multiple triggers // on a single frame result empty frame ranges (e.g. StartFrame == EndFrame) // and the underlying DSP expects at least 1 renderable audio frame. if (EndFrame > StartFrame) { float RampFromValue = MostRecentOutputValue; float RampToValue = AudioIn->GetData()[StartFrame]; DiscontinuityAmount = RampFromValue - RampToValue; float SmoothTimeSeconds = SmoothTime->GetSeconds(); NumRampSamples = FMath::Max(1, SampleRate * SmoothTimeSeconds); RampSampleIndex = 0; RunRampLambda(StartFrame, EndFrame); } } )
```

<a id="sym-692558"></a>

## Metasound::FSwitchAndRampOperator::Execute::__anon83f742f70202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 124 · function

```
Metasound::FSwitchAndRampOperator::Execute::__anon83f742f70202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 124–151

```
123 Захват лямбды — [this]
125 Объявляет — const float* InputAudio = AudioIn->GetData();
126 Объявляет — float* OutputAudio = AudioOut->GetData();
129 Объявляет — int32 RampSamplesLeft = NumRampSamples - RampSampleIndex;
130 Объявляет — int32 LastRampFrame = FMath::Min(StartFrame + RampSamplesLeft, EndFrame);
131 Цикл — for (int32 i = StartFrame; i < LastRampFrame; ++i)
133   Объявляет — float Adjustment = 0;
134   Если (RampSampleIndex < NumRampSamples)
136     Объявляет — float RampFraction = (float)RampSampleIndex / NumRampSamples;
137     Записывает в Adjustment значение (1 - RampFraction) * DiscontinuityAmount
138     Операция — ++RampSampleIndex
140   Записывает в OutputAudio[i] значение InputAudio[i] + Adjustment
144 Объявляет — int32 StartCopyFrame = FMath::Max(StartFrame, LastRampFrame);
145 Если (StartCopyFrame < EndFrame)
147   Вызывает FMemory::Memcpy(&OutputAudio[StartCopyFrame], &InputAudio[StartCopyFrame], sizeof(float) * (EndFrame - StartCopyFrame))
150 Записывает в MostRecentOutputValue значение OutputAudio[EndFrame - 1]
```

<a id="sym-692559"></a>

## Metasound::FSwitchAndRampOperator::Execute::__anon83f742f70302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 157 · function

```
Metasound::FSwitchAndRampOperator::Execute::__anon83f742f70302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 157–173

```
156 Захват лямбды — [this, &RunRampLambda]
161 Если (EndFrame > StartFrame)
163   Объявляет — float RampFromValue = MostRecentOutputValue;
164   Объявляет — float RampToValue = AudioIn->GetData()[StartFrame];
165   Записывает в DiscontinuityAmount значение RampFromValue - RampToValue
167   Объявляет — float SmoothTimeSeconds = SmoothTime->GetSeconds();
168   Записывает в NumRampSamples значение FMath::Max(1, SampleRate * SmoothTimeSeconds)
169   Записывает в RampSampleIndex значение 0
171   Вызывает RunRampLambda(StartFrame, EndFrame)
```

<a id="sym-692560"></a>

## Metasound::FSwitchAndRampOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundSwitchAndRampNode.cpp, строка 177 · function

```
void Metasound::FSwitchAndRampOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 177–184

```
179 Вызывает AudioOut->Zero()
180 Записывает в MostRecentOutputValue значение 0.0f
181 Записывает в DiscontinuityAmount значение 0.0f
182 Записывает в NumRampSamples значение 0
183 Записывает в RampSampleIndex значение 0
```

<a id="sym-692561"></a>

## Metasound::MetasoundTriggerAccumulatorNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAccumulatorNode.cpp, строка 20 · function

```
FNodeClassMetadata Metasound::MetasoundTriggerAccumulatorNodePrivate::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 20–38

```
22 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "TriggerAccumulator", InOperatorName, FName() }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Trigger }, { }, FNodeDisplayStyle() };
37 Возвращает Metadata
```

<a id="sym-692562"></a>

## Metasound::MetasoundTriggerAnyNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 24 · function

```
FNodeClassMetadata Metasound::MetasoundTriggerAnyNodePrivate::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 24–42

```
26 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "TriggerAny", InOperatorName, FName() }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Trigger }, { }, FNodeDisplayStyle{} };
41 Возвращает Metadata
```

<a id="sym-692563"></a>

## Metasound::TriggerAnyVertexNames::GetInputTriggerName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 49 · function

```
METASOUND_PARAM (OutputTrigger,"Out","Triggered when any of the input triggers have been triggered. ")const FVertexName Metasound::TriggerAnyVertexNames::GetInputTriggerName(uint32 InIndex)
```

AST · строки 49–52

```
51 Возвращает *FString::Format(TEXT("In {0}"), { InIndex })
```

<a id="sym-692564"></a>

## Metasound::TriggerAnyVertexNames::GetInputTriggerDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 54 · function

```
const FText Metasound::TriggerAnyVertexNames::GetInputTriggerDescription(uint32 InIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "TriggerAnyInputTriggerDesc", "Trigger {0} input. The output trigger is hit when any of the input triggers are hit.", InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает METASOUND_LOCTEXT_FORMAT("TriggerAnyInputTriggerDesc", "Trigger {0} input. The output trigger is hit when any of the input triggers are hit.", InIndex)
```

<a id="sym-692565"></a>

## Metasound::TriggerAnyVertexNames::GetInputTriggerDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 59 · function

```
const FText Metasound::TriggerAnyVertexNames::GetInputTriggerDisplayName(uint32 InIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "TriggerAnyInputTriggerDisplayName", "In {0}", InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает METASOUND_LOCTEXT_FORMAT("TriggerAnyInputTriggerDisplayName", "In {0}", InIndex)
```

<a id="sym-692566"></a>

## Metasound::TTriggerAnyOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 69 · function

```
const FVertexInterface & Metasound::TTriggerAnyOperator::GetDefaultInterface()
```

Границы Ctags · строки 69–96

```
71 Объявляет — using namespace TriggerAnyVertexNames;
73 Объявляет — auto CreateDefaultInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; for (uint32 i = 0; i < NumInputs; ++i) { const FDataVertexMetadata InputTriggerMetadata { GetInputTriggerDescription(i) // description , GetInputTriggerDisplayName(i) // display name }; InputInterface.Add(TInputDataVertex<FTrigger>(GetInputTriggerName(i), InputTriggerMetadata)); } FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger))); return FVertexInterface(InputInterface, OutputInterface); };
94 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
95 Возвращает DefaultInterface
```

<a id="sym-692567"></a>

## Metasound::TTriggerAnyOperator::GetDefaultInterface::__anonce92f9fe0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 74 · function

```
FVertexInterface Metasound::TTriggerAnyOperator::GetDefaultInterface::__anonce92f9fe0102()
```

Лямбда AST · строки 74–92

```
73 Захват лямбды — []
75 Объявляет — FInputVertexInterface InputInterface;
77 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
79   Объявляет — const FDataVertexMetadata InputTriggerMetadata { GetInputTriggerDescription(i) // description , GetInputTriggerDisplayName(i) // display name };
85   Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(GetInputTriggerName(i), InputTriggerMetadata))
88 Объявляет — FOutputVertexInterface OutputInterface;
89 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger)))
91 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692568"></a>

## Metasound::TTriggerAnyOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 98 · function

```
const FNodeClassMetadata & Metasound::TTriggerAnyOperator::GetNodeInfo()
```

Границы Ctags · строки 98–112

```
100 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Trigger Any (%d)"), NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerAnyDisplayNamePattern", "Trigger Any ({0})", NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("TriggerAnyDescription", "Will trigger output on any of the input triggers."); FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundTriggerAnyNodePrivate::CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
110 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
111 Возвращает Metadata
```

<a id="sym-692569"></a>

## Metasound::TTriggerAnyOperator::GetNodeInfo::__anonce92f9fe0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 101 · function

```
FNodeClassMetadata Metasound::TTriggerAnyOperator::GetNodeInfo::__anonce92f9fe0202()
```

Лямбда AST · строки 101–108

```
100 Захват лямбды — []
102 Объявляет — FName OperatorName = *FString::Printf(TEXT("Trigger Any (%d)"), NumInputs);
103 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerAnyDisplayNamePattern", "Trigger Any ({0})", NumInputs);
104 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerAnyDescription", "Will trigger output on any of the input triggers.");
105 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
107 Возвращает MetasoundTriggerAnyNodePrivate::CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692570"></a>

## Metasound::TTriggerAnyOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 114 · function

```
TUniquePtr<IOperator> Metasound::TTriggerAnyOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 114–128

```
116 Объявляет — using namespace TriggerAnyVertexNames;
118 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
120 Объявляет — TArray<FTriggerReadRef> InputTriggers;
122 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
124   Вызывает InputTriggers.Add(InputData.GetOrCreateDefaultDataReadReference<FTrigger>(GetInputTriggerName(i), InParams.OperatorSettings))
127 Возвращает MakeUnique<TTriggerAnyOperator<NumInputs>>(InParams.OperatorSettings, MoveTemp(InputTriggers))
```

<a id="sym-692571"></a>

## Metasound::TTriggerAnyOperator::TTriggerAnyOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 130 · function

```
Metasound::TTriggerAnyOperator::TTriggerAnyOperator(const FOperatorSettings & InSettings,const TArray<FTriggerReadRef> && InInputTriggers)
```

AST · строки 130–134

```
131 Инициализирует — : InputTriggers(InInputTriggers) , OutputTrigger(FTriggerWriteRef::CreateNew(InSettings))
133 Пустое тело функции.
```

<a id="sym-692572"></a>

## Metasound::TTriggerAnyOperator::~TTriggerAnyOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 136 · prototype

```
Metasound::TTriggerAnyOperator::~TTriggerAnyOperator()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692573"></a>

## Metasound::TTriggerAnyOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 139 · function

```
void Metasound::TTriggerAnyOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 139–146

```
141 Объявляет — using namespace TriggerAnyVertexNames;
142 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
144   Вызывает InOutVertexData.BindReadVertex(GetInputTriggerName(i), InputTriggers[i])
```

<a id="sym-692574"></a>

## Metasound::TTriggerAnyOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 148 · function

```
void Metasound::TTriggerAnyOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 148–152

```
150 Объявляет — using namespace TriggerAnyVertexNames;
151 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTrigger), OutputTrigger)
```

<a id="sym-692575"></a>

## Metasound::TTriggerAnyOperator::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 154 · function

```
FDataReferenceCollection Metasound::TTriggerAnyOperator::GetInputs() const
```

AST · строки 154–160

```
158 Вызывает checkNoEntry()
159 Возвращает {}
```

<a id="sym-692576"></a>

## Metasound::TTriggerAnyOperator::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 162 · function

```
FDataReferenceCollection Metasound::TTriggerAnyOperator::GetOutputs() const
```

AST · строки 162–168

```
166 Вызывает checkNoEntry()
167 Возвращает {}
```

<a id="sym-692577"></a>

## Metasound::TTriggerAnyOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 170 · function

```
void Metasound::TTriggerAnyOperator::Execute()
```

AST · строки 170–186

```
172 Вызывает OutputTrigger->AdvanceBlock()
174 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
176   Вызывает InputTriggers[i]->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this, i](int32 StartFrame, int32 EndFrame) { OutputTrigger->TriggerFrame(StartFrame); } )
```

<a id="sym-692578"></a>

## Metasound::TTriggerAnyOperator::Execute::__anonce92f9fe0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 178 · function

```
Metasound::TTriggerAnyOperator::Execute::__anonce92f9fe0302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 178–179

```
177 Захват лямбды — [&]
178 Пустое тело функции.
```

<a id="sym-692579"></a>

## Metasound::TTriggerAnyOperator::Execute::__anonce92f9fe0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 181 · function

```
Metasound::TTriggerAnyOperator::Execute::__anonce92f9fe0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [this, i]
182 Вызывает OutputTrigger->TriggerFrame(StartFrame)
```

<a id="sym-692580"></a>

## Metasound::TTriggerAnyOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerAnyNode.cpp, строка 188 · function

```
void Metasound::TTriggerAnyOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление OutputTrigger->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает OutputTrigger->Reset()
```

<a id="sym-692581"></a>

## Metasound::FTriggerCoinOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 36 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerCoinOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692601)

<a id="sym-692582"></a>

## Metasound::FTriggerCoinOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 37 · prototype

```
const FVertexInterface & Metasound::FTriggerCoinOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692600)

<a id="sym-692583"></a>

## Metasound::FTriggerCoinOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 38 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerCoinOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692599)

<a id="sym-692584"></a>

## Metasound::FTriggerCoinOperator::FTriggerCoinOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 40 · prototype

```
Metasound::FTriggerCoinOperator::FTriggerCoinOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTrigger,const FTriggerReadRef & InTriggerReset,const FInt32ReadRef & InSeed,const FFloatReadRef & InProbability)
```

[Разбор связанной реализации](symbols-0693.md#sym-692590)

<a id="sym-692585"></a>

## Metasound::FTriggerCoinOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 46 · prototype

```
void Metasound::FTriggerCoinOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692591)

<a id="sym-692586"></a>

## Metasound::FTriggerCoinOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 47 · prototype

```
void Metasound::FTriggerCoinOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692592)

<a id="sym-692587"></a>

## Metasound::FTriggerCoinOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 49 · prototype

```
void Metasound::FTriggerCoinOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692593)

<a id="sym-692588"></a>

## Metasound::FTriggerCoinOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 50 · prototype

```
void Metasound::FTriggerCoinOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692598)

<a id="sym-692589"></a>

## Metasound::FTriggerCoinOperator::EvaluateSeedChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 73 · prototype

```
void Metasound::FTriggerCoinOperator::EvaluateSeedChanges()
```

[Разбор связанной реализации](symbols-0693.md#sym-692603)

Комментарий исходника

```
Handle situations where the seed is changed
```

<a id="sym-692590"></a>

## Metasound::FTriggerCoinOperator::FTriggerCoinOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 77 · function

```
Metasound::FTriggerCoinOperator::FTriggerCoinOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTrigger,const FTriggerReadRef & InTriggerReset,const FInt32ReadRef & InSeed,const FFloatReadRef & InProbability)
```

AST · строки 77–93

```
82 Инициализирует — : TriggerInput(InTrigger) , TriggerResetInput(InTriggerReset) , SeedInput(InSeed) , ProbabilityInput(InProbability) , TriggerTrueOutput(FTriggerWriteRef::CreateNew(InSettings)) , TriggerFalseOutput(FTriggerWriteRef::CreateNew(InSettings)) , bIsDefaultSeeded(*SeedInput == -1) , bIsRandomStreamInitialized(false)
91 Вызывает EvaluateSeedChanges()
92 Вызывает RandomStream.Reset()
```

<a id="sym-692591"></a>

## Metasound::FTriggerCoinOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 96 · function

```
void Metasound::FTriggerCoinOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 96–103

```
98 Объявляет — using namespace TriggerCoinVertexNames;
99 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), TriggerInput)
100 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReset), TriggerResetInput)
101 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSeed), SeedInput)
102 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputProbability), ProbabilityInput)
```

<a id="sym-692592"></a>

## Metasound::FTriggerCoinOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 105 · function

```
void Metasound::FTriggerCoinOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 105–110

```
107 Объявляет — using namespace TriggerCoinVertexNames;
108 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTrueTrigger), TriggerTrueOutput)
109 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputFalseTrigger), TriggerFalseOutput)
```

<a id="sym-692593"></a>

## Metasound::FTriggerCoinOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 112 · function

```
void Metasound::FTriggerCoinOperator::Execute()
```

AST · строки 112–151

```
114 Вызывает TriggerTrueOutput->AdvanceBlock()
115 Вызывает TriggerFalseOutput->AdvanceBlock()
118 Вызывает TriggerResetInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { EvaluateSeedChanges(); RandomStream.Reset(); } )
130 Вызывает TriggerInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { // Use min float so that 0 never triggers output const float val = RandomStream.FRandRange(TNumericLimits<float>::Min(), 1.0f); // If number < probability threshold, send output trigger. if (val <= *ProbabilityInput) { TriggerTrueOutput->TriggerFrame(StartFrame); } else { TriggerFalseOutput->TriggerFrame(StartFrame); } } )
```

<a id="sym-692594"></a>

## Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 120 · function

```
Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0102(int32, int32)
```

Лямбда AST · строки 120–121

```
119 Захват лямбды — []
120 Пустое тело функции.
```

<a id="sym-692595"></a>

## Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 123 · function

```
Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this]
124 Вызывает EvaluateSeedChanges()
125 Вызывает RandomStream.Reset()
```

<a id="sym-692596"></a>

## Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 132 · function

```
Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0302(int32, int32)
```

Лямбда AST · строки 132–133

```
131 Захват лямбды — []
132 Пустое тело функции.
```

<a id="sym-692597"></a>

## Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 135 · function

```
Metasound::FTriggerCoinOperator::Execute::__anonb2cfb73f0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 135–148

```
134 Захват лямбды — [this]
137 Объявляет — const float val = RandomStream.FRandRange(TNumericLimits<float>::Min(), 1.0f);
140 Если (val <= *ProbabilityInput)
142   Вызывает TriggerTrueOutput->TriggerFrame(StartFrame)
144 Иначе
146   Вызывает TriggerFalseOutput->TriggerFrame(StartFrame)
```

<a id="sym-692598"></a>

## Metasound::FTriggerCoinOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 153 · function

```
void Metasound::FTriggerCoinOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 153–163

```
156 Вызывает TriggerTrueOutput->Reset()
157 Вызывает TriggerFalseOutput->Reset()
159 Записывает в bIsDefaultSeeded значение false
160 Записывает в bIsRandomStreamInitialized значение false
161 Вызывает EvaluateSeedChanges()
162 Вызывает RandomStream.Reset()
```

<a id="sym-692599"></a>

## Metasound::FTriggerCoinOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 165 · function

```
TUniquePtr<IOperator> Metasound::FTriggerCoinOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 165–177

```
167 Объявляет — using namespace TriggerCoinVertexNames;
169 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
171 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
172 Объявляет — FTriggerReadRef TriggerResetIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReset), InParams.OperatorSettings);
173 Объявляет — FInt32ReadRef SeedIn = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputSeed), InParams.OperatorSettings);
174 Объявляет — FFloatReadRef ProbabilityIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputProbability), InParams.OperatorSettings);
176 Возвращает MakeUnique<FTriggerCoinOperator>(InParams.OperatorSettings, TriggerIn, TriggerResetIn, SeedIn, ProbabilityIn)
```

<a id="sym-692600"></a>

## Metasound::FTriggerCoinOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 179 · function

```
const FVertexInterface & Metasound::FTriggerCoinOperator::GetVertexInterface()
```

Границы Ctags · строки 179–197

```
181 Объявляет — using namespace TriggerCoinVertexNames;
183 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputReset)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputSeed), -1), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputProbability), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrueTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(OutputFalseTrigger)) ) );
196 Возвращает Interface
```

<a id="sym-692601"></a>

## Metasound::FTriggerCoinOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 199 · function

```
const FNodeClassMetadata & Metasound::FTriggerCoinOperator::GetNodeInfo()
```

Границы Ctags · строки 199–227

```
201 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("Trigger Filter"), TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerCoinNodeDisplayName", "Trigger Chance"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerCoinNodeDescription", "When triggered, Heads has the given probability chance to trigger, otherwise it's Tail."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); Info.Keywords = { METASOUND_LOCTEXT("TriggerFilterRandomKeyword", "Random"), METASOUND_LOCTEXT("TriggerFilterProbabilityKeyword", "Probability"), METASOUND_LOCTEXT("TriggerFilterChanceKeyword", "Chance"), METASOUND_LOCTEXT("TriggerFilterCoinKeyword", "Coin"), METASOUND_LOCTEXT("TriggerFilterBernoulliKeyword", "Bernoulli Gate") }; return Info; };
224 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
226 Возвращает Info
```

<a id="sym-692602"></a>

## Metasound::FTriggerCoinOperator::GetNodeInfo::__anonb2cfb73f0502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 202 · function

```
FNodeClassMetadata Metasound::FTriggerCoinOperator::GetNodeInfo::__anonb2cfb73f0502()
```

Лямбда AST · строки 202–222

```
201 Захват лямбды — []
203 Объявляет — FNodeClassMetadata Info;
204 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("Trigger Filter"), TEXT("") }
205 Записывает в Info.MajorVersion значение 1
206 Записывает в Info.MinorVersion значение 0
207 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerCoinNodeDisplayName", "Trigger Chance")
208 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerCoinNodeDescription", "When triggered, Heads has the given probability chance to trigger, otherwise it's Tail.")
209 Записывает в Info.Author значение PluginAuthor
210 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
211 Записывает в Info.DefaultInterface значение GetVertexInterface()
212 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
213 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("TriggerFilterRandomKeyword", "Random"), METASOUND_LOCTEXT("TriggerFilterProbabilityKeyword", "Probability"), METASOUND_LOCTEXT("TriggerFilterChanceKeyword", "Chance"), METASOUND_LOCTEXT("TriggerFilterCoinKeyword", "Coin"), METASOUND_LOCTEXT("TriggerFilterBernoulliKeyword", "Bernoulli Gate") }
221 Возвращает Info
```

<a id="sym-692603"></a>

## Metasound::FTriggerCoinOperator::EvaluateSeedChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCoinNode.cpp, строка 229 · function

```
void Metasound::FTriggerCoinOperator::EvaluateSeedChanges()
```

AST · строки 229–249

```
232 Если (*SeedInput != -1)
235   Если (bIsDefaultSeeded || !bIsRandomStreamInitialized || *SeedInput != RandomStream.GetInitialSeed())
237     Записывает в bIsRandomStreamInitialized значение true
238     Записывает в bIsDefaultSeeded значение false
239     Вызывает RandomStream.Initialize(*SeedInput)
243 Иначе
243   Если (!bIsDefaultSeeded || !bIsRandomStreamInitialized)
245     Записывает в bIsRandomStreamInitialized значение true
246     Записывает в bIsDefaultSeeded значение true
247     Вызывает RandomStream.Initialize(FPlatformTime::Cycles())
```

<a id="sym-692604"></a>

## Metasound::MetasoundTriggerCompareNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCompareNode.cpp, строка 11 · function

```
FNodeClassMetadata Metasound::MetasoundTriggerCompareNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 11–37

```
13 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "TriggerCompare", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Trigger }, { METASOUND_LOCTEXT("EqualsKeyword", "="), METASOUND_LOCTEXT("NotEqualsKeyword", "!="), METASOUND_LOCTEXT("LessThanKeyword", "<"), METASOUND_LOCTEXT("GreaterThanKeyword", ">"), METASOUND_LOCTEXT("LessEqualsKeyword", "<="), METASOUND_LOCTEXT("GreaterEqualsKeyword", ">="), METASOUND_LOCTEXT("EqualsTextKeyword", "equal"), METASOUND_LOCTEXT("InequalsKeyword", "inequal"), METASOUND_LOCTEXT("NotKeyword", "not"), METASOUND_LOCTEXT("LessThanTextKeyword", "less"), METASOUND_LOCTEXT("GreatThanTextKeyword", "greater"), METASOUND_LOCTEXT("IfKeyword", "if"), METASOUND_LOCTEXT("BranchKeyword", "branch")}, FNodeDisplayStyle() };
36 Возвращает Metadata
```

<a id="sym-692605"></a>

## Metasound::FTriggerControlOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 37 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerControlOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692628)

<a id="sym-692606"></a>

## Metasound::FTriggerControlOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 38 · prototype

```
const FVertexInterface & Metasound::FTriggerControlOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692627)

<a id="sym-692607"></a>

## Metasound::FTriggerControlOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 39 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerControlOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692626)

<a id="sym-692608"></a>

## Metasound::FTriggerControlOperator::FTriggerControlOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 41 · prototype

```
Metasound::FTriggerControlOperator::FTriggerControlOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerEnter,const FTriggerReadRef & InTriggerOpen,const FTriggerReadRef & InTriggerClose,const FTriggerReadRef & InTriggerToggle,const FBoolReadRef & InStartClosed)
```

[Разбор связанной реализации](symbols-0693.md#sym-692613)

<a id="sym-692609"></a>

## Metasound::FTriggerControlOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 48 · prototype

```
void Metasound::FTriggerControlOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692614)

<a id="sym-692610"></a>

## Metasound::FTriggerControlOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 50 · prototype

```
void Metasound::FTriggerControlOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692615)

<a id="sym-692611"></a>

## Metasound::FTriggerControlOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 52 · prototype

```
void Metasound::FTriggerControlOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692616)

<a id="sym-692612"></a>

## Metasound::FTriggerControlOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 53 · prototype

```
void Metasound::FTriggerControlOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692625)

<a id="sym-692613"></a>

## Metasound::FTriggerControlOperator::FTriggerControlOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 74 · function

```
Metasound::FTriggerControlOperator::FTriggerControlOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerEnter,const FTriggerReadRef & InTriggerOpen,const FTriggerReadRef & InTriggerClose,const FTriggerReadRef & InTriggerToggle,const FBoolReadRef & InStartClosed)
```

AST · строки 74–88

```
80 Инициализирует — : TriggerEnterInput(InTriggerEnter) , TriggerOpenInput(InTriggerOpen) , TriggerCloseInput(InTriggerClose) , TriggerToggleInput(InTriggerToggle) , bStartClosedInput(InStartClosed) , TriggerExitOutput(FTriggerWriteRef::CreateNew(InSettings)) , bIsGateOpen(!*bStartClosedInput)
87 Пустое тело функции.
```

<a id="sym-692614"></a>

## Metasound::FTriggerControlOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 90 · function

```
void Metasound::FTriggerControlOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 90–98

```
92 Объявляет — using namespace TriggerControlVertexNames;
93 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEnter), TriggerEnterInput)
94 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOpen), TriggerOpenInput)
95 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputClose), TriggerCloseInput)
96 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputToggle), TriggerToggleInput)
97 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartClosed), bStartClosedInput)
```

<a id="sym-692615"></a>

## Metasound::FTriggerControlOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 100 · function

```
void Metasound::FTriggerControlOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 100–104

```
102 Объявляет — using namespace TriggerControlVertexNames;
103 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputExit), TriggerExitOutput)
```

<a id="sym-692616"></a>

## Metasound::FTriggerControlOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 106 · function

```
void Metasound::FTriggerControlOperator::Execute()
```

AST · строки 106–154

```
108 Вызывает TriggerExitOutput->AdvanceBlock()
111 Вызывает TriggerOpenInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { bIsGateOpen = true; } )
121 Вызывает TriggerCloseInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { bIsGateOpen = false; } )
131 Вызывает TriggerToggleInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { bIsGateOpen = !bIsGateOpen; } )
142 Вызывает TriggerEnterInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { if (bIsGateOpen) { TriggerExitOutput->TriggerFrame(StartFrame); } } )
```

<a id="sym-692617"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 113 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70102(int32, int32)
```

Лямбда AST · строки 113–114

```
112 Захват лямбды — []
113 Пустое тело функции.
```

<a id="sym-692618"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 116 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this]
117 Записывает в bIsGateOpen значение true
```

<a id="sym-692619"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 123 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70302(int32, int32)
```

Лямбда AST · строки 123–124

```
122 Захват лямбды — []
123 Пустое тело функции.
```

<a id="sym-692620"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 126 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [this]
127 Записывает в bIsGateOpen значение false
```

<a id="sym-692621"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 133 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70502(int32, int32)
```

Лямбда AST · строки 133–134

```
132 Захват лямбды — []
133 Пустое тело функции.
```

<a id="sym-692622"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70602

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 136 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70602(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Записывает в bIsGateOpen значение !bIsGateOpen
```

<a id="sym-692623"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70702

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 144 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70702(int32, int32)
```

Лямбда AST · строки 144–145

```
143 Захват лямбды — []
144 Пустое тело функции.
```

<a id="sym-692624"></a>

## Metasound::FTriggerControlOperator::Execute::__anonc37232b70802

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 147 · function

```
Metasound::FTriggerControlOperator::Execute::__anonc37232b70802(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — [this]
148 Если (bIsGateOpen)
150   Вызывает TriggerExitOutput->TriggerFrame(StartFrame)
```

<a id="sym-692625"></a>

## Metasound::FTriggerControlOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 156 · function

```
void Metasound::FTriggerControlOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 156–160

```
158 Вызывает TriggerExitOutput->Reset()
159 Записывает в bIsGateOpen значение !(*bStartClosedInput)
```

<a id="sym-692626"></a>

## Metasound::FTriggerControlOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 162 · function

```
TUniquePtr<IOperator> Metasound::FTriggerControlOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 162–175

```
164 Объявляет — using namespace TriggerControlVertexNames;
166 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
168 Объявляет — FTriggerReadRef TriggerEnterIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputEnter), InParams.OperatorSettings);
169 Объявляет — FTriggerReadRef TriggerOpenIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputOpen), InParams.OperatorSettings);
170 Объявляет — FTriggerReadRef TriggerCloseIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputClose), InParams.OperatorSettings);
171 Объявляет — FTriggerReadRef TriggerToggleIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputToggle), InParams.OperatorSettings);
172 Объявляет — FBoolReadRef bStartClosedIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputStartClosed), InParams.OperatorSettings);
174 Возвращает MakeUnique<FTriggerControlOperator>(InParams.OperatorSettings, TriggerEnterIn, TriggerOpenIn, TriggerCloseIn, TriggerToggleIn, bStartClosedIn)
```

<a id="sym-692627"></a>

## Metasound::FTriggerControlOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 177 · function

```
const FVertexInterface & Metasound::FTriggerControlOperator::GetVertexInterface()
```

Границы Ctags · строки 177–195

```
179 Объявляет — using namespace TriggerControlVertexNames;
181 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEnter)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOpen)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputClose)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputToggle)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStartClosed), true) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputExit)) ) );
194 Возвращает Interface
```

<a id="sym-692628"></a>

## Metasound::FTriggerControlOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 197 · function

```
const FNodeClassMetadata & Metasound::FTriggerControlOperator::GetNodeInfo()
```

Границы Ctags · строки 197–219

```
199 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { Metasound::StandardNodes::Namespace, "Trigger Control", FName() }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerControlNodeDisplayName", "Trigger Control"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerControlNodeDescription", "Control whether input triggers are passed through."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); Info.Keywords = { METASOUND_LOCTEXT("TriggerControlGateKeyword", "Gate") }; return Info; };
216 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
218 Возвращает Info
```

<a id="sym-692629"></a>

## Metasound::FTriggerControlOperator::GetNodeInfo::__anonc37232b70902

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerControlNode.cpp, строка 200 · function

```
FNodeClassMetadata Metasound::FTriggerControlOperator::GetNodeInfo::__anonc37232b70902()
```

Лямбда AST · строки 200–214

```
199 Захват лямбды — []
201 Объявляет — FNodeClassMetadata Info;
202 Записывает в Info.ClassName значение { Metasound::StandardNodes::Namespace, "Trigger Control", FName() }
203 Записывает в Info.MajorVersion значение 1
204 Записывает в Info.MinorVersion значение 0
205 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerControlNodeDisplayName", "Trigger Control")
206 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerControlNodeDescription", "Control whether input triggers are passed through.")
207 Записывает в Info.Author значение PluginAuthor
208 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
209 Записывает в Info.DefaultInterface значение GetVertexInterface()
210 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
211 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("TriggerControlGateKeyword", "Gate") }
213 Возвращает Info
```

<a id="sym-692630"></a>

## Metasound::FTriggerCounterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 38 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerCounterOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692649)

<a id="sym-692631"></a>

## Metasound::FTriggerCounterOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 39 · prototype

```
const FVertexInterface & Metasound::FTriggerCounterOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692648)

<a id="sym-692632"></a>

## Metasound::FTriggerCounterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 40 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerCounterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692647)

<a id="sym-692633"></a>

## Metasound::FTriggerCounterOperator::FTriggerCounterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 42 · prototype

```
Metasound::FTriggerCounterOperator::FTriggerCounterOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerIn,const FTriggerReadRef & InTriggerReset,const FFloatReadRef & InStartValue,const FFloatReadRef & InStepSize,const FInt32ReadRef & InAutoResetCount)
```

[Разбор связанной реализации](symbols-0693.md#sym-692638)

<a id="sym-692634"></a>

## Metasound::FTriggerCounterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 49 · prototype

```
void Metasound::FTriggerCounterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692639)

<a id="sym-692635"></a>

## Metasound::FTriggerCounterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 50 · prototype

```
void Metasound::FTriggerCounterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692640)

<a id="sym-692636"></a>

## Metasound::FTriggerCounterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 52 · prototype

```
void Metasound::FTriggerCounterOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692641)

<a id="sym-692637"></a>

## Metasound::FTriggerCounterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 53 · prototype

```
void Metasound::FTriggerCounterOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692646)

<a id="sym-692638"></a>

## Metasound::FTriggerCounterOperator::FTriggerCounterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 74 · function

```
Metasound::FTriggerCounterOperator::FTriggerCounterOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerIn,const FTriggerReadRef & InTriggerReset,const FFloatReadRef & InStartValue,const FFloatReadRef & InStepSize,const FInt32ReadRef & InAutoResetCount)
```

AST · строки 74–91

```
80 Инициализирует — : TriggerIn(InTriggerIn) , TriggerReset(InTriggerReset) , StartValue(InStartValue) , StepSize(InStepSize) , AutoResetCount(InAutoResetCount) , TriggerOut(FTriggerWriteRef::CreateNew(InSettings)) , TriggerOnReset(FTriggerWriteRef::CreateNew(InSettings)) , OutValue(FFloatWriteRef::CreateNew(*StartValue)) , OutCount(FInt32WriteRef::CreateNew(0))
90 Записывает в CurrentAutoResetCount значение FMath::Max(0, *AutoResetCount)
```

<a id="sym-692639"></a>

## Metasound::FTriggerCounterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 93 · function

```
void Metasound::FTriggerCounterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 93–103

```
95 Объявляет — using namespace TriggerCounterVertexNames;
97 Объявляет — FDataReferenceCollection InputDataReferences;
98 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInTrigger), TriggerIn)
99 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReset), TriggerReset)
100 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartValue), StartValue)
101 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStepSize), StepSize)
102 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAutoResetCount), AutoResetCount)
```

<a id="sym-692640"></a>

## Metasound::FTriggerCounterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 105 · function

```
void Metasound::FTriggerCounterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 105–114

```
107 Объявляет — using namespace TriggerCounterVertexNames;
109 Объявляет — FDataReferenceCollection OutputDataReferences;
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnTrigger), TriggerOut)
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnReset), TriggerOnReset)
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputCount), OutCount)
113 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutValue)
```

<a id="sym-692641"></a>

## Metasound::FTriggerCounterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 116 · function

```
void Metasound::FTriggerCounterOperator::Execute()
```

AST · строки 116–169

```
118 Вызывает TriggerOnReset->AdvanceBlock()
119 Вызывает TriggerOut->AdvanceBlock()
122 Записывает в CurrentAutoResetCount значение FMath::Max(0, *AutoResetCount)
124 Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { *OutCount = CurrentTriggerCount = 0; *OutValue = *StartValue; bIsFirstTrigger = true; TriggerOnReset->TriggerFrame(StartFrame); } )
139 Вызывает TriggerIn->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { ++CurrentTriggerCount; if (bIsFirstTrigger) { CurrentTriggerCount = 1; *OutValue = *StartValue; bIsFirstTrigger = false; } else if (CurrentAutoResetCount > 0 && CurrentTriggerCount > CurrentAutoResetCount) { CurrentTriggerCount = 1; *OutValue = *StartValue; TriggerOnReset->TriggerFrame(StartFrame); } else { *OutValue += *StepSize; } *OutCount = CurrentTriggerCount; TriggerOut->TriggerFrame(StartFrame); } )
```

<a id="sym-692642"></a>

## Metasound::FTriggerCounterOperator::Execute::__anon6691aa360102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 126 · function

```
Metasound::FTriggerCounterOperator::Execute::__anon6691aa360102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 126–127

```
125 Захват лямбды — [&]
126 Пустое тело функции.
```

<a id="sym-692643"></a>

## Metasound::FTriggerCounterOperator::Execute::__anon6691aa360202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 129 · function

```
Metasound::FTriggerCounterOperator::Execute::__anon6691aa360202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 129–136

```
128 Захват лямбды — [this]
130 Записывает в *OutCount значение CurrentTriggerCount = 0
131 Записывает в *OutValue значение *StartValue
133 Записывает в bIsFirstTrigger значение true
135 Вызывает TriggerOnReset->TriggerFrame(StartFrame)
```

<a id="sym-692644"></a>

## Metasound::FTriggerCounterOperator::Execute::__anon6691aa360302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 141 · function

```
Metasound::FTriggerCounterOperator::Execute::__anon6691aa360302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 141–142

```
140 Захват лямбды — [&]
141 Пустое тело функции.
```

<a id="sym-692645"></a>

## Metasound::FTriggerCounterOperator::Execute::__anon6691aa360402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 144 · function

```
Metasound::FTriggerCounterOperator::Execute::__anon6691aa360402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 144–166

```
143 Захват лямбды — [this]
145 Операция — ++CurrentTriggerCount
147 Если (bIsFirstTrigger)
149   Записывает в CurrentTriggerCount значение 1
150   Записывает в *OutValue значение *StartValue
151   Записывает в bIsFirstTrigger значение false
153 Иначе
153   Если (CurrentAutoResetCount > 0 && CurrentTriggerCount > CurrentAutoResetCount)
155     Записывает в CurrentTriggerCount значение 1
156     Записывает в *OutValue значение *StartValue
157     Вызывает TriggerOnReset->TriggerFrame(StartFrame)
159   Иначе
161     Обновляет *OutValue операцией += с *StepSize
164 Записывает в *OutCount значение CurrentTriggerCount
165 Вызывает TriggerOut->TriggerFrame(StartFrame)
```

<a id="sym-692646"></a>

## Metasound::FTriggerCounterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 171 · function

```
void Metasound::FTriggerCounterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 171–182

```
173 Вызывает TriggerOut->Reset()
174 Вызывает TriggerOnReset->Reset()
175 Записывает в *OutValue значение *StartValue
176 Записывает в *OutCount значение 0
178 Записывает в CurrentAutoResetCount значение FMath::Max(0, *AutoResetCount)
179 Записывает в CurrentTriggerCount значение 0
180 Записывает в CurrentValue значение 0.0f
181 Записывает в bIsFirstTrigger значение true
```

<a id="sym-692647"></a>

## Metasound::FTriggerCounterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 184 · function

```
TUniquePtr<IOperator> Metasound::FTriggerCounterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 184–196

```
186 Объявляет — using namespace TriggerCounterVertexNames;
188 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
189 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputInTrigger), InParams.OperatorSettings);
190 Объявляет — FTriggerReadRef TriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReset), InParams.OperatorSettings);
191 Объявляет — FFloatReadRef StartValue = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputStartValue), InParams.OperatorSettings);
192 Объявляет — FFloatReadRef StepSize = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputStepSize), InParams.OperatorSettings);
193 Объявляет — FInt32ReadRef AutoResetCount = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputAutoResetCount), InParams.OperatorSettings);
195 Возвращает MakeUnique<FTriggerCounterOperator>(InParams.OperatorSettings, TriggerIn, TriggerReset, StartValue, StepSize, AutoResetCount)
```

<a id="sym-692648"></a>

## Metasound::FTriggerCounterOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 198 · function

```
const FVertexInterface & Metasound::FTriggerCounterOperator::GetVertexInterface()
```

Границы Ctags · строки 198–219

```
200 Объявляет — using namespace TriggerCounterVertexNames;
202 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReset)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStartValue), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStepSize), 1.0f), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAutoResetCount), 0) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnReset)), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputCount)), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
218 Возвращает Interface
```

<a id="sym-692649"></a>

## Metasound::FTriggerCounterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 221 · function

```
const FNodeClassMetadata & Metasound::FTriggerCounterOperator::GetNodeInfo()
```

Границы Ctags · строки 221–241

```
223 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = {StandardNodes::Namespace, TEXT("Trigger Counter"), TEXT("")}; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerCounterNodeDisplayName", "Trigger Counter"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerCounterNodeDescription", "Counts the trigger inputs. Supports a start count value, counting by a step size, and auto resetting back to the start count."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
239 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
240 Возвращает Info
```

<a id="sym-692650"></a>

## Metasound::FTriggerCounterOperator::GetNodeInfo::__anon6691aa360502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerCounterNode.cpp, строка 224 · function

```
FNodeClassMetadata Metasound::FTriggerCounterOperator::GetNodeInfo::__anon6691aa360502()
```

Лямбда AST · строки 224–237

```
223 Захват лямбды — []
225 Объявляет — FNodeClassMetadata Info;
226 Записывает в Info.ClassName значение {StandardNodes::Namespace, TEXT("Trigger Counter"), TEXT("")}
227 Записывает в Info.MajorVersion значение 1
228 Записывает в Info.MinorVersion значение 0
229 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerCounterNodeDisplayName", "Trigger Counter")
230 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerCounterNodeDescription", "Counts the trigger inputs. Supports a start count value, counting by a step size, and auto resetting back to the start count.")
231 Записывает в Info.Author значение PluginAuthor
232 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
233 Записывает в Info.DefaultInterface значение GetVertexInterface()
234 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
236 Возвращает Info
```

<a id="sym-692651"></a>

## Metasound::FTriggerDelayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 33 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerDelayOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692670)

<a id="sym-692652"></a>

## Metasound::FTriggerDelayOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 34 · prototype

```
const FVertexInterface & Metasound::FTriggerDelayOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692669)

<a id="sym-692653"></a>

## Metasound::FTriggerDelayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 35 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692668)

<a id="sym-692654"></a>

## Metasound::FTriggerDelayOperator::FTriggerDelayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 37 · prototype

```
Metasound::FTriggerDelayOperator::FTriggerDelayOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerReset,const FTriggerReadRef & InTriggerIn,const FTimeReadRef & InDelay)
```

[Разбор связанной реализации](symbols-0693.md#sym-692659)

<a id="sym-692655"></a>

## Metasound::FTriggerDelayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 39 · prototype

```
void Metasound::FTriggerDelayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692660)

<a id="sym-692656"></a>

## Metasound::FTriggerDelayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 40 · prototype

```
void Metasound::FTriggerDelayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692661)

<a id="sym-692657"></a>

## Metasound::FTriggerDelayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 42 · prototype

```
void Metasound::FTriggerDelayOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692662)

<a id="sym-692658"></a>

## Metasound::FTriggerDelayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 43 · prototype

```
void Metasound::FTriggerDelayOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692667)

<a id="sym-692659"></a>

## Metasound::FTriggerDelayOperator::FTriggerDelayOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 54 · function

```
Metasound::FTriggerDelayOperator::FTriggerDelayOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerReset,const FTriggerReadRef & InTriggerIn,const FTimeReadRef & InTimeDelay)
```

AST · строки 54–61

```
55 Инициализирует — : SampleRate(InSettings.GetSampleRate()) , TriggerIn(InTriggerIn) , TriggerReset(InTriggerReset) , TriggerOut(FTriggerWriteRef::CreateNew(InSettings)) , DelayTime(InTimeDelay)
60 Пустое тело функции.
```

<a id="sym-692660"></a>

## Metasound::FTriggerDelayOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 63 · function

```
void Metasound::FTriggerDelayOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 63–69

```
65 Объявляет — using namespace TriggerDelayVertexNames;
66 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInTriggerDelay), TriggerIn)
67 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetDelay), TriggerReset)
68 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDelayTime), DelayTime)
```

<a id="sym-692661"></a>

## Metasound::FTriggerDelayOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 71 · function

```
void Metasound::FTriggerDelayOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 71–75

```
73 Объявляет — using namespace TriggerDelayVertexNames;
74 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnTrigger), TriggerOut)
```

<a id="sym-692662"></a>

## Metasound::FTriggerDelayOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 77 · function

```
void Metasound::FTriggerDelayOperator::Execute()
```

AST · строки 77–108

```
80 Вызывает TriggerOut->AdvanceBlock()
82 Вызывает TriggerIn->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { // Static cast to int32 to ensure that values are cast to int32 // before going into FMath::Max(...). This protects us from overflow issues // when converting between int64->int32. On some platforms, int64->int32 // can result in surprising outcomes when the int64 is out of range // of the int32. const int32 FrameToTrigger = FMath::Max(static_cast<int32>(0), static_cast<int32>(FMath::RoundToInt(DelayTime->GetSeconds() * SampleRate))) + StartFrame; TriggerOut->RemoveAfter(StartFrame); TriggerOut->TriggerFrame(FrameToTrigger); } )
99 Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { TriggerOut->RemoveAfter(StartFrame); } )
```

<a id="sym-692663"></a>

## Metasound::FTriggerDelayOperator::Execute::__anon3accbe850102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 84 · function

```
Metasound::FTriggerDelayOperator::Execute::__anon3accbe850102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 84–85

```
83 Захват лямбды — [&]
84 Пустое тело функции.
```

<a id="sym-692664"></a>

## Metasound::FTriggerDelayOperator::Execute::__anon3accbe850202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 87 · function

```
Metasound::FTriggerDelayOperator::Execute::__anon3accbe850202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — [this]
93 Объявляет — const int32 FrameToTrigger = FMath::Max(static_cast<int32>(0), static_cast<int32>(FMath::RoundToInt(DelayTime->GetSeconds() * SampleRate))) + StartFrame;
94 Вызывает TriggerOut->RemoveAfter(StartFrame)
95 Вызывает TriggerOut->TriggerFrame(FrameToTrigger)
```

<a id="sym-692665"></a>

## Metasound::FTriggerDelayOperator::Execute::__anon3accbe850302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 101 · function

```
Metasound::FTriggerDelayOperator::Execute::__anon3accbe850302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 101–102

```
100 Захват лямбды — [&]
101 Пустое тело функции.
```

<a id="sym-692666"></a>

## Metasound::FTriggerDelayOperator::Execute::__anon3accbe850402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 104 · function

```
Metasound::FTriggerDelayOperator::Execute::__anon3accbe850402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Вызывает TriggerOut->RemoveAfter(StartFrame)
```

<a id="sym-692667"></a>

## Metasound::FTriggerDelayOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 110 · function

```
void Metasound::FTriggerDelayOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление TriggerOut->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает TriggerOut->Reset()
```

<a id="sym-692668"></a>

## Metasound::FTriggerDelayOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 115 · function

```
TUniquePtr<IOperator> Metasound::FTriggerDelayOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 115–127

```
117 Объявляет — using namespace TriggerDelayVertexNames;
119 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
121 Объявляет — FTimeReadRef Delay = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputDelayTime), InParams.OperatorSettings);
123 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputInTriggerDelay), InParams.OperatorSettings);
124 Объявляет — FTriggerReadRef TriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputResetDelay), InParams.OperatorSettings);
126 Возвращает MakeUnique<FTriggerDelayOperator>(InParams.OperatorSettings, TriggerReset, TriggerIn, Delay)
```

<a id="sym-692669"></a>

## Metasound::FTriggerDelayOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 129 · function

```
const FVertexInterface & Metasound::FTriggerDelayOperator::GetVertexInterface()
```

Границы Ctags · строки 129–145

```
131 Объявляет — using namespace TriggerDelayVertexNames;
133 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInTriggerDelay)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetDelay)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDelayTime), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnTrigger)) ) );
144 Возвращает Interface
```

<a id="sym-692670"></a>

## Metasound::FTriggerDelayOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 147 · function

```
const FNodeClassMetadata & Metasound::FTriggerDelayOperator::GetNodeInfo()
```

Границы Ctags · строки 147–167

```
149 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = {StandardNodes::Namespace, TEXT("Trigger Delay"), TEXT("")}; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerDelayNodeDisplayName", "Trigger Delay"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerDelayNodeDescription", "Executes output trigger after the given delay time from the most recent execution of the input trigger ."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
165 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
166 Возвращает Info
```

<a id="sym-692671"></a>

## Metasound::FTriggerDelayOperator::GetNodeInfo::__anon3accbe850502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerDelayNode.cpp, строка 150 · function

```
FNodeClassMetadata Metasound::FTriggerDelayOperator::GetNodeInfo::__anon3accbe850502()
```

Лямбда AST · строки 150–163

```
149 Захват лямбды — []
151 Объявляет — FNodeClassMetadata Info;
152 Записывает в Info.ClassName значение {StandardNodes::Namespace, TEXT("Trigger Delay"), TEXT("")}
153 Записывает в Info.MajorVersion значение 1
154 Записывает в Info.MinorVersion значение 0
155 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerDelayNodeDisplayName", "Trigger Delay")
156 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerDelayNodeDescription", "Executes output trigger after the given delay time from the most recent execution of the input trigger .")
157 Записывает в Info.Author значение PluginAuthor
158 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
159 Записывает в Info.DefaultInterface значение GetVertexInterface()
160 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
162 Возвращает Info
```

<a id="sym-692672"></a>

## Metasound::TTriggerOnThresholdHelper::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 56 · function

```
void Metasound::TTriggerOnThresholdHelper::Generate(const PREDICATE & ValueTester,const ValueType & InputValue,const ThresholdType & Threshold,ValueType & LastSample,FTriggerWriteRef & Out)
```

AST · строки 56–66

```
59 Если (!ValueTester(LastSample, Threshold) && ValueTester(InputValue, Threshold))
61   Вызывает Out->TriggerFrame(0)
65 Записывает в LastSample значение InputValue
```

<a id="sym-692673"></a>

## Metasound::TTriggerOnThresholdHelper::GenerateAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 69 · function

```
void Metasound::TTriggerOnThresholdHelper::GenerateAbs(const ValueType & InputValue,const ThresholdType & Threshold,bool & bTriggered,FTriggerWriteRef & Out)
```

AST · строки 69–85

```
71 Объявляет — const float ThresholdSqr = Threshold * Threshold;
72 Объявляет — const float CurrentSqr = InputValue * InputValue;
75 Если (CurrentSqr > ThresholdSqr && !bTriggered)
77   Записывает в bTriggered значение true
78   Вызывает Out->TriggerFrame(0)
81 Иначе
81   Если (CurrentSqr < ThresholdSqr && bTriggered)
83     Записывает в bTriggered значение false
```

<a id="sym-692674"></a>

## Metasound::TTriggerOnThresholdHelper::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 90 · function

```
const FVertexInterface Metasound::TTriggerOnThresholdHelper::DeclareVertexInterface(const float & DefaultThreshold)
```

AST · строки 90–105

```
92 Объявляет — using namespace TriggerOnThresholdVertexNames;
94 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InPin), static_cast<ValueType>(0)), TInputDataVertex<ThresholdType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InThresholdPin), DefaultThreshold), TInputDataVertex<FEnumBufferTriggerType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InTriggerType), (int32)EBufferTriggerType::RisingEdge) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutPin)) ) );
104 Возвращает Interface
```

<a id="sym-692675"></a>

## Metasound::TTriggerOnThresholdHelper::CreateInput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 108 · function

```
TDataReadReference<ValueType> Metasound::TTriggerOnThresholdHelper::CreateInput(const FBuildOperatorParams & InParams)
```

AST · строки 108–115

```
110 Объявляет — using namespace TriggerOnThresholdVertexNames;
111 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
112 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
114 Возвращает InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InPin), Settings)
```

<a id="sym-692676"></a>

## Metasound::TTriggerOnThresholdHelper::Generate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 126 · function

```
void Metasound::TTriggerOnThresholdHelper::Generate(const PREDICATE & ValueTester,const FAudioBuffer & Input,const float & Threshold,float & LastSample,FTriggerWriteRef & Out)
```

AST · строки 126–148

```
128 Объявляет — const float* InputBuffer = Input.GetData();
129 Объявляет — const int32 NumFrames = Input.Num();
131 Объявляет — float Previous = LastSample;
132 Цикл — for (int32 i = 0; i < NumFrames; ++i)
134   Объявляет — const float Current = *InputBuffer;
137   Если (!ValueTester(Previous, Threshold) && ValueTester(Current, Threshold))
139     Вызывает Out->TriggerFrame(i)
142   Записывает в Previous значение Current
143   Операция — ++InputBuffer
147 Записывает в LastSample значение Previous
```

<a id="sym-692677"></a>

## Metasound::TTriggerOnThresholdHelper::GenerateAbs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 150 · function

```
void Metasound::TTriggerOnThresholdHelper::GenerateAbs(const FAudioBuffer & Input,const float & Threshold,bool & bTriggered,FTriggerWriteRef & Out)
```

AST · строки 150–174

```
152 Объявляет — const float* InputBuffer = Input.GetData();
153 Объявляет — const int32 NumFrames = Input.Num();
154 Объявляет — const float ThresholdSqr = Threshold * Threshold;
156 Цикл — for (int32 i = 0; i < NumFrames; ++i)
158   Объявляет — const float Current = *InputBuffer;
159   Объявляет — const float CurrentSqr = Current * Current;
162   Если (CurrentSqr > ThresholdSqr && !bTriggered)
164     Записывает в bTriggered значение true
165     Вызывает Out->TriggerFrame(i)
167   Иначе
167     Если (CurrentSqr < ThresholdSqr && bTriggered)
169       Записывает в bTriggered значение false
172   Операция — ++InputBuffer
```

<a id="sym-692678"></a>

## Metasound::TTriggerOnThresholdHelper::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 176 · function

```
const FVertexInterface Metasound::TTriggerOnThresholdHelper::DeclareVertexInterface(const float & DefaultThreshold)
```

AST · строки 176–191

```
178 Объявляет — using namespace TriggerOnThresholdVertexNames;
180 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InPin)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InThresholdPin), DefaultThreshold), TInputDataVertex<FEnumBufferTriggerType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InTriggerType)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutPin)) ) );
190 Возвращает Interface
```

<a id="sym-692679"></a>

## Metasound::TTriggerOnThresholdHelper::CreateInput

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 193 · function

```
FAudioBufferReadRef Metasound::TTriggerOnThresholdHelper::CreateInput(const FBuildOperatorParams & InParams)
```

AST · строки 193–201

```
195 Объявляет — using namespace TriggerOnThresholdVertexNames;
197 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
198 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
200 Возвращает InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InPin), Settings)
```

<a id="sym-692680"></a>

## Metasound::TTriggerOnThresholdOperator::TTriggerOnThresholdOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 211 · function

```
Metasound::TTriggerOnThresholdOperator::TTriggerOnThresholdOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InBuffer,const TDataReadReference<ThresholdType> & InThreshold,const FBufferTriggerTypeReadRef & InTriggerType)
```

AST · строки 211–216

```
212 Инициализирует — : In(InBuffer) , Threshold(InThreshold) , TriggerType(InTriggerType) , Out(FTriggerWriteRef::CreateNew(InSettings))
216 Пустое тело функции.
```

<a id="sym-692681"></a>

## Metasound::TTriggerOnThresholdOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 218 · function

```
void Metasound::TTriggerOnThresholdOperator::Execute()
```

AST · строки 218–235

```
220 Вызывает Out->AdvanceBlock()
222 Выбор ветви — switch (*TriggerType)
224   Ветка EBufferTriggerType::RisingEdge
225   Ветка default
226     Вызывает TTriggerOnThresholdHelper<ValueType, ThresholdType>::Generate(TGreater<ThresholdType> {}, *In, *Threshold, LastSample, Out)
227     Выходит из ближайшего цикла или switch — break;
228   Ветка EBufferTriggerType::FallingEdge
229     Вызывает TTriggerOnThresholdHelper<ValueType, ThresholdType>::Generate(TLess<ThresholdType> {}, *In, *Threshold, LastSample, Out)
230     Выходит из ближайшего цикла или switch — break;
231   Ветка EBufferTriggerType::AbsThreshold
232     Вызывает TTriggerOnThresholdHelper<ValueType, ThresholdType>::GenerateAbs(*In, *Threshold, bTriggered, Out)
233     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-692682"></a>

## Metasound::TTriggerOnThresholdOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 237 · function

```
void Metasound::TTriggerOnThresholdOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 237–242

```
239 Вызывает Out->Reset()
240 Записывает в bTriggered значение false
241 Записывает в LastSample значение 0
```

<a id="sym-692683"></a>

## Metasound::TTriggerOnThresholdOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 244 · function

```
void Metasound::TTriggerOnThresholdOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 244–250

```
246 Объявляет — using namespace TriggerOnThresholdVertexNames;
247 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InThresholdPin), Threshold)
248 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InPin), In)
249 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InTriggerType), TriggerType)
```

<a id="sym-692684"></a>

## Metasound::TTriggerOnThresholdOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 252 · function

```
void Metasound::TTriggerOnThresholdOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 252–256

```
254 Объявляет — using namespace TriggerOnThresholdVertexNames;
255 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutPin), Out)
```

<a id="sym-692685"></a>

## Metasound::TTriggerOnThresholdOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 257 · function

```
const FVertexInterface Metasound::TTriggerOnThresholdOperator::DeclareVertexInterface()
```

AST · строки 257–260

```
259 Возвращает TTriggerOnThresholdHelper<ValueType, ThresholdType>::DeclareVertexInterface(DefaultThreshold)
```

<a id="sym-692686"></a>

## Metasound::TTriggerOnThresholdOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 262 · function

```
const FNodeClassMetadata & Metasound::TTriggerOnThresholdOperator::GetNodeInfo()
```

Границы Ctags · строки 262–283

```
264 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerOnThreshold_DisplayNamePattern", "Trigger On Threshold ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("TriggerOnThreshold"), GetMetasoundDataTypeName<ValueType>() }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = METASOUND_LOCTEXT("TriggerOnThresholdNode_Description", "Trigger when input passes a given threshold."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
281 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
282 Возвращает Info
```

<a id="sym-692687"></a>

## Metasound::TTriggerOnThresholdOperator::GetNodeInfo::__anon28a4a8200102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 265 · function

```
FNodeClassMetadata Metasound::TTriggerOnThresholdOperator::GetNodeInfo::__anon28a4a8200102()
```

Лямбда AST · строки 265–280

```
264 Захват лямбды — []
266 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerOnThreshold_DisplayNamePattern", "Trigger On Threshold ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
268 Объявляет — FNodeClassMetadata Info;
269 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("TriggerOnThreshold"), GetMetasoundDataTypeName<ValueType>() }
270 Записывает в Info.MajorVersion значение 1
271 Записывает в Info.MinorVersion значение 0
272 Записывает в Info.DisplayName значение NodeDisplayName
273 Записывает в Info.Description значение METASOUND_LOCTEXT("TriggerOnThresholdNode_Description", "Trigger when input passes a given threshold.")
274 Записывает в Info.Author значение PluginAuthor
275 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
276 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
277 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
279 Возвращает Info
```

<a id="sym-692688"></a>

## Metasound::TTriggerOnThresholdOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 285 · function

```
TUniquePtr<IOperator> Metasound::TTriggerOnThresholdOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 285–297

```
287 Объявляет — using namespace TriggerOnThresholdVertexNames;
289 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
290 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
292 Объявляет — FBufferTriggerTypeReadRef Type = InputData.GetOrCreateDefaultDataReadReference<FEnumBufferTriggerType>(METASOUND_GET_PARAM_NAME(InTriggerType), Settings);
293 Объявляет — TDataReadReference<ValueType> Input = TTriggerOnThresholdHelper<ValueType>::CreateInput(InParams);
294 Объявляет — TDataReadReference<ThresholdType> Threshold = InputData.GetOrCreateDefaultDataReadReference<ThresholdType>(METASOUND_GET_PARAM_NAME(InThresholdPin), Settings);
296 Возвращает MakeUnique<TTriggerOnThresholdOperator<ValueType, ThresholdType>>(InParams.OperatorSettings, Input, Threshold, Type)
```

<a id="sym-692689"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 324 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FTriggerOnThresholdAudioNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692690"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 327 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FTriggerOnThresholdFloatNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692691"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnThresholdNode.cpp, строка 330 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FTriggerOnThresholdInt32Node)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-692692"></a>

## Metasound::TriggerOnValueChangePrivate::IsValueEqual

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 33 · function

```
bool Metasound::TriggerOnValueChangePrivate::IsValueEqual(ValueType InValueA,ValueType InValueB)
```

Результат определяет оператор == для левого операнда InValueA и правого операнда InValueB.

AST · строки 33–36

```
35 Возвращает InValueA == InValueB
```

<a id="sym-692693"></a>

## Metasound::TriggerOnValueChangePrivate::IsValueEqual

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 38 · function

```
bool Metasound::TriggerOnValueChangePrivate::IsValueEqual(float InValueA,float InValueB)
```

Возвращает результат FMath::IsNearlyEqual с аргументами InValueA, InValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FMath::IsNearlyEqual(InValueA, InValueB)
```

<a id="sym-692694"></a>

## Metasound::TTriggerOnValueChangeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 49 · prototype

```
const FNodeClassMetadata & Metasound::TTriggerOnValueChangeOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692709)

<a id="sym-692695"></a>

## Metasound::TTriggerOnValueChangeOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 50 · prototype

```
const FVertexInterface & Metasound::TTriggerOnValueChangeOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692708)

<a id="sym-692696"></a>

## Metasound::TTriggerOnValueChangeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 51 · prototype

```
TUniquePtr<IOperator> Metasound::TTriggerOnValueChangeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692707)

<a id="sym-692697"></a>

## Metasound::TTriggerOnValueChangeOperator::TTriggerOnValueChangeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 53 · prototype

```
Metasound::TTriggerOnValueChangeOperator::TTriggerOnValueChangeOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InValue)
```

[Разбор связанной реализации](symbols-0693.md#sym-692702)

<a id="sym-692698"></a>

## Metasound::TTriggerOnValueChangeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 55 · prototype

```
void Metasound::TTriggerOnValueChangeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692703)

<a id="sym-692699"></a>

## Metasound::TTriggerOnValueChangeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 57 · prototype

```
void Metasound::TTriggerOnValueChangeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692704)

<a id="sym-692700"></a>

## Metasound::TTriggerOnValueChangeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 59 · prototype

```
void Metasound::TTriggerOnValueChangeOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692705)

<a id="sym-692701"></a>

## Metasound::TTriggerOnValueChangeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 60 · prototype

```
void Metasound::TTriggerOnValueChangeOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692706)

<a id="sym-692702"></a>

## Metasound::TTriggerOnValueChangeOperator::TTriggerOnValueChangeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 74 · function

```
Metasound::TTriggerOnValueChangeOperator::TTriggerOnValueChangeOperator(const FOperatorSettings & InSettings,const TDataReadReference<ValueType> & InValue)
```

AST · строки 74–79

```
75 Инициализирует — : ValueInput(InValue) , TriggerOnChangeOutput(FTriggerWriteRef::CreateNew(InSettings)) , PrevValue(*InValue)
78 Пустое тело функции.
```

<a id="sym-692703"></a>

## Metasound::TTriggerOnValueChangeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 82 · function

```
void Metasound::TTriggerOnValueChangeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 82–86

```
84 Объявляет — using namespace TriggerOnValueChangeVertexNames;
85 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), ValueInput)
```

<a id="sym-692704"></a>

## Metasound::TTriggerOnValueChangeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 89 · function

```
void Metasound::TTriggerOnValueChangeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 89–93

```
91 Объявляет — using namespace TriggerOnValueChangeVertexNames;
92 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnChange), TriggerOnChangeOutput)
```

<a id="sym-692705"></a>

## Metasound::TTriggerOnValueChangeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 96 · function

```
void Metasound::TTriggerOnValueChangeOperator::Execute()
```

AST · строки 96–109

```
98 Объявляет — using namespace TriggerOnValueChangePrivate;
100 Вызывает TriggerOnChangeOutput->AdvanceBlock()
103 Если (!IsValueEqual(*ValueInput, PrevValue))
105   Записывает в PrevValue значение *ValueInput
106   Вызывает TriggerOnChangeOutput->TriggerFrame(0)
```

<a id="sym-692706"></a>

## Metasound::TTriggerOnValueChangeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 111 · function

```
void Metasound::TTriggerOnValueChangeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 111–115

```
113 Вызывает TriggerOnChangeOutput->Reset()
114 Записывает в PrevValue значение *ValueInput
```

<a id="sym-692707"></a>

## Metasound::TTriggerOnValueChangeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 118 · function

```
TUniquePtr<IOperator> Metasound::TTriggerOnValueChangeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 118–127

```
120 Объявляет — using namespace TriggerOnValueChangeVertexNames;
122 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
124 Объявляет — TDataReadReference<ValueType> ValueIn = InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings);
126 Возвращает MakeUnique<TTriggerOnValueChangeOperator>(InParams.OperatorSettings, ValueIn)
```

<a id="sym-692708"></a>

## Metasound::TTriggerOnValueChangeOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 130 · function

```
const FVertexInterface & Metasound::TTriggerOnValueChangeOperator::GetVertexInterface()
```

Границы Ctags · строки 130–144

```
132 Объявляет — using namespace TriggerOnValueChangeVertexNames;
134 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputValue), static_cast<ValueType>(1)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnChange)) ) );
143 Возвращает Interface
```

<a id="sym-692709"></a>

## Metasound::TTriggerOnValueChangeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 147 · function

```
const FNodeClassMetadata & Metasound::TTriggerOnValueChangeOperator::GetNodeInfo()
```

Границы Ctags · строки 147–173

```
149 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = TEXT("Trigger On Value Change"); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerOnValueChangeName", "Trigger On Value Change ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("TriggerOnValueChangeNameDesc", "Triggers when a given value changes."); FNodeClassMetadata Info; Info.ClassName = { Metasound::StandardNodes::Namespace, OperatorName, DataTypeName }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
170 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
172 Возвращает Info
```

<a id="sym-692710"></a>

## Metasound::TTriggerOnValueChangeOperator::GetNodeInfo::__anon9160d9b60102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnValueChangeNode.cpp, строка 150 · function

```
FNodeClassMetadata Metasound::TTriggerOnValueChangeOperator::GetNodeInfo::__anon9160d9b60102()
```

Лямбда AST · строки 150–168

```
149 Захват лямбды — []
151 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
152 Объявляет — const FName OperatorName = TEXT("Trigger On Value Change");
153 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerOnValueChangeName", "Trigger On Value Change ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
154 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerOnValueChangeNameDesc", "Triggers when a given value changes.");
156 Объявляет — FNodeClassMetadata Info;
157 Записывает в Info.ClassName значение { Metasound::StandardNodes::Namespace, OperatorName, DataTypeName }
158 Записывает в Info.MajorVersion значение 1
159 Записывает в Info.MinorVersion значение 0
160 Записывает в Info.DisplayName значение NodeDisplayName
161 Записывает в Info.Description значение NodeDescription
162 Записывает в Info.Author значение PluginAuthor
163 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
164 Записывает в Info.DefaultInterface значение GetVertexInterface()
165 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
167 Возвращает Info
```

<a id="sym-692711"></a>

## Metasound::FTriggerOnceOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 35 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerOnceOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692730)

<a id="sym-692712"></a>

## Metasound::FTriggerOnceOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 36 · prototype

```
const FVertexInterface & Metasound::FTriggerOnceOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692729)

<a id="sym-692713"></a>

## Metasound::FTriggerOnceOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 37 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerOnceOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692728)

<a id="sym-692714"></a>

## Metasound::FTriggerOnceOperator::FTriggerOnceOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 39 · prototype

```
Metasound::FTriggerOnceOperator::FTriggerOnceOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerEnter,const FTriggerReadRef & InTriggerReset,const FBoolReadRef & InStartClosed)
```

[Разбор связанной реализации](symbols-0693.md#sym-692719)

<a id="sym-692715"></a>

## Metasound::FTriggerOnceOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 44 · prototype

```
void Metasound::FTriggerOnceOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692720)

<a id="sym-692716"></a>

## Metasound::FTriggerOnceOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 45 · prototype

```
void Metasound::FTriggerOnceOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692721)

<a id="sym-692717"></a>

## Metasound::FTriggerOnceOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 46 · prototype

```
void Metasound::FTriggerOnceOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692722)

<a id="sym-692718"></a>

## Metasound::FTriggerOnceOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 47 · prototype

```
void Metasound::FTriggerOnceOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692727)

<a id="sym-692719"></a>

## Metasound::FTriggerOnceOperator::FTriggerOnceOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 64 · function

```
Metasound::FTriggerOnceOperator::FTriggerOnceOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerEnter,const FTriggerReadRef & InTriggerReset,const FBoolReadRef & InStartClosed)
```

AST · строки 64–74

```
68 Инициализирует — : TriggerEnterInput(InTriggerEnter) , TriggerResetInput(InTriggerReset) , bStartClosedInput(InStartClosed) , TriggerExitOutput(FTriggerWriteRef::CreateNew(InSettings)) , bIsGateOpen(!*bStartClosedInput)
73 Пустое тело функции.
```

<a id="sym-692720"></a>

## Metasound::FTriggerOnceOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 77 · function

```
void Metasound::FTriggerOnceOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 77–83

```
79 Объявляет — using namespace TriggerOnceVertexNames;
80 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEnter), TriggerEnterInput)
81 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReset), TriggerResetInput)
82 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartClosed), bStartClosedInput)
```

<a id="sym-692721"></a>

## Metasound::FTriggerOnceOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 85 · function

```
void Metasound::FTriggerOnceOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 85–89

```
87 Объявляет — using namespace TriggerOnceVertexNames;
88 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputExit), TriggerExitOutput)
```

<a id="sym-692722"></a>

## Metasound::FTriggerOnceOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 91 · function

```
void Metasound::FTriggerOnceOperator::Execute()
```

AST · строки 91–120

```
93 Вызывает TriggerExitOutput->AdvanceBlock()
96 Вызывает TriggerEnterInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { if (bIsGateOpen) { bIsGateOpen = false; TriggerExitOutput->TriggerFrame(StartFrame); } } )
110 Вызывает TriggerResetInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { bIsGateOpen = true; } )
```

<a id="sym-692723"></a>

## Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 98 · function

```
Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0102(int32, int32)
```

Лямбда AST · строки 98–99

```
97 Захват лямбды — []
98 Пустое тело функции.
```

<a id="sym-692724"></a>

## Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 101 · function

```
Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 101–107

```
100 Захват лямбды — [this]
102 Если (bIsGateOpen)
104   Записывает в bIsGateOpen значение false
105   Вызывает TriggerExitOutput->TriggerFrame(StartFrame)
```

<a id="sym-692725"></a>

## Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 112 · function

```
Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0302(int32, int32)
```

Лямбда AST · строки 112–113

```
111 Захват лямбды — []
112 Пустое тело функции.
```

<a id="sym-692726"></a>

## Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 115 · function

```
Metasound::FTriggerOnceOperator::Execute::__anon483c02bb0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Записывает в bIsGateOpen значение true
```

<a id="sym-692727"></a>

## Metasound::FTriggerOnceOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 122 · function

```
void Metasound::FTriggerOnceOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 122–126

```
124 Вызывает TriggerExitOutput->Reset()
125 Записывает в bIsGateOpen значение !(*bStartClosedInput)
```

<a id="sym-692728"></a>

## Metasound::FTriggerOnceOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 128 · function

```
TUniquePtr<IOperator> Metasound::FTriggerOnceOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 128–139

```
130 Объявляет — using namespace TriggerOnceVertexNames;
132 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
134 Объявляет — FTriggerReadRef TriggerEnterIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputEnter), InParams.OperatorSettings);
135 Объявляет — FTriggerReadRef TriggerResetIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReset), InParams.OperatorSettings);
136 Объявляет — FBoolReadRef bStartClosedIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputStartClosed), InParams.OperatorSettings);
138 Возвращает MakeUnique<FTriggerOnceOperator>(InParams.OperatorSettings, TriggerEnterIn, TriggerResetIn, bStartClosedIn)
```

<a id="sym-692729"></a>

## Metasound::FTriggerOnceOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 141 · function

```
const FVertexInterface & Metasound::FTriggerOnceOperator::GetVertexInterface()
```

Границы Ctags · строки 141–157

```
143 Объявляет — using namespace TriggerOnceVertexNames;
145 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEnter)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReset)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStartClosed), false) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputExit)) ) );
156 Возвращает Interface
```

<a id="sym-692730"></a>

## Metasound::FTriggerOnceOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 159 · function

```
const FNodeClassMetadata & Metasound::FTriggerOnceOperator::GetNodeInfo()
```

Границы Ctags · строки 159–180

```
161 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { Metasound::StandardNodes::Namespace, "Trigger Once", FName() }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerOnceNodeDisplayName", "Trigger Once"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerOnceNodeDescription", "Sends an output trigger the first time the node is triggered, and ignores all others (can be re-opened)."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
177 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
179 Возвращает Info
```

<a id="sym-692731"></a>

## Metasound::FTriggerOnceOperator::GetNodeInfo::__anon483c02bb0502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerOnceNode.cpp, строка 162 · function

```
FNodeClassMetadata Metasound::FTriggerOnceOperator::GetNodeInfo::__anon483c02bb0502()
```

Лямбда AST · строки 162–175

```
161 Захват лямбды — []
163 Объявляет — FNodeClassMetadata Info;
164 Записывает в Info.ClassName значение { Metasound::StandardNodes::Namespace, "Trigger Once", FName() }
165 Записывает в Info.MajorVersion значение 1
166 Записывает в Info.MinorVersion значение 0
167 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerOnceNodeDisplayName", "Trigger Once")
168 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerOnceNodeDescription", "Sends an output trigger the first time the node is triggered, and ignores all others (can be re-opened).")
169 Записывает в Info.Author значение PluginAuthor
170 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
171 Записывает в Info.DefaultInterface значение GetVertexInterface()
172 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
174 Возвращает Info
```

<a id="sym-692732"></a>

## Metasound::FTriggerPipeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 35 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerPipeOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692751)

<a id="sym-692733"></a>

## Metasound::FTriggerPipeOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 36 · prototype

```
const FVertexInterface & Metasound::FTriggerPipeOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692750)

<a id="sym-692734"></a>

## Metasound::FTriggerPipeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 37 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerPipeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692749)

<a id="sym-692735"></a>

## Metasound::FTriggerPipeOperator::FTriggerPipeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 39 · prototype

```
Metasound::FTriggerPipeOperator::FTriggerPipeOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerReset,const FTriggerReadRef & InTriggerIn,const FTimeReadRef & InDelay)
```

[Разбор связанной реализации](symbols-0693.md#sym-692740)

<a id="sym-692736"></a>

## Metasound::FTriggerPipeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 41 · prototype

```
void Metasound::FTriggerPipeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692741)

<a id="sym-692737"></a>

## Metasound::FTriggerPipeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 42 · prototype

```
void Metasound::FTriggerPipeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692742)

<a id="sym-692738"></a>

## Metasound::FTriggerPipeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 43 · prototype

```
void Metasound::FTriggerPipeOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692743)

<a id="sym-692739"></a>

## Metasound::FTriggerPipeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 44 · prototype

```
void Metasound::FTriggerPipeOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692748)

<a id="sym-692740"></a>

## Metasound::FTriggerPipeOperator::FTriggerPipeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 59 · function

```
Metasound::FTriggerPipeOperator::FTriggerPipeOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerReset,const FTriggerReadRef & InTriggerIn,const FTimeReadRef & InDelayTime)
```

AST · строки 59–67

```
60 Инициализирует — : TriggerIn(InTriggerIn) , TriggerReset(InTriggerReset) , TriggerOut(FTriggerWriteRef::CreateNew(InSettings)) , DelayTime(InDelayTime) , FramesPerBlock(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate())
66 Пустое тело функции.
```

<a id="sym-692741"></a>

## Metasound::FTriggerPipeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 69 · function

```
void Metasound::FTriggerPipeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 69–75

```
71 Объявляет — using namespace TriggerPipeVertexNames;
72 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInTrigger), TriggerIn)
73 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReset), TriggerReset)
74 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDelayTime), DelayTime)
```

<a id="sym-692742"></a>

## Metasound::FTriggerPipeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 77 · function

```
void Metasound::FTriggerPipeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 77–81

```
79 Объявляет — using namespace TriggerPipeVertexNames;
80 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOutTrigger), TriggerOut)
```

<a id="sym-692743"></a>

## Metasound::FTriggerPipeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 83 · function

```
void Metasound::FTriggerPipeOperator::Execute()
```

AST · строки 83–130

```
86 Вызывает TriggerOut->AdvanceBlock()
88 Вызывает TriggerIn->ExecuteBlock( [](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { SamplesUntilTrigger.AddUnique(StartFrame + FMath::Max(DelayTime->GetSeconds(), 0.0) * SampleRate); } )
98 Вызывает TriggerReset->ExecuteBlock( [](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { // Iterate backward and only remove delayed triggers that occur // after the reset trigger's start frame. for (FSampleCount i = SamplesUntilTrigger.Num() - 1; i >= 0; --i) { const FSampleCount SamplesRemaining = SamplesUntilTrigger[i] - FramesPerBlock; if (SamplesRemaining >= StartFrame) { SamplesUntilTrigger.RemoveAtSwap(i); } } } )
117 Цикл — for (FSampleCount i = SamplesUntilTrigger.Num() - 1; i >= 0; --i)
119   Объявляет — const FSampleCount SamplesRemaining = SamplesUntilTrigger[i] - FramesPerBlock;
120   Если (SamplesRemaining >= 0)
122     Обновляет SamplesUntilTrigger[i] операцией -= с FramesPerBlock
124   Иначе
126     Вызывает TriggerOut->TriggerFrame(SamplesRemaining + static_cast<FSampleCount>(FramesPerBlock))
127     Вызывает SamplesUntilTrigger.RemoveAtSwap(i)
```

<a id="sym-692744"></a>

## Metasound::FTriggerPipeOperator::Execute::__anon12e934840102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 90 · function

```
Metasound::FTriggerPipeOperator::Execute::__anon12e934840102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 90–91

```
89 Захват лямбды — []
90 Пустое тело функции.
```

<a id="sym-692745"></a>

## Metasound::FTriggerPipeOperator::Execute::__anon12e934840202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 93 · function

```
Metasound::FTriggerPipeOperator::Execute::__anon12e934840202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this]
94 Вызывает SamplesUntilTrigger.AddUnique(StartFrame + FMath::Max(DelayTime->GetSeconds(), 0.0) * SampleRate)
```

<a id="sym-692746"></a>

## Metasound::FTriggerPipeOperator::Execute::__anon12e934840302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 100 · function

```
Metasound::FTriggerPipeOperator::Execute::__anon12e934840302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 100–101

```
99 Захват лямбды — []
100 Пустое тело функции.
```

<a id="sym-692747"></a>

## Metasound::FTriggerPipeOperator::Execute::__anon12e934840402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 103 · function

```
Metasound::FTriggerPipeOperator::Execute::__anon12e934840402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 103–114

```
102 Захват лямбды — [this]
106 Цикл — for (FSampleCount i = SamplesUntilTrigger.Num() - 1; i >= 0; --i)
108   Объявляет — const FSampleCount SamplesRemaining = SamplesUntilTrigger[i] - FramesPerBlock;
109   Если (SamplesRemaining >= StartFrame)
111     Вызывает SamplesUntilTrigger.RemoveAtSwap(i)
```

<a id="sym-692748"></a>

## Metasound::FTriggerPipeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 132 · function

```
void Metasound::FTriggerPipeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 132–136

```
134 Вызывает SamplesUntilTrigger.Reset()
135 Вызывает TriggerOut->Reset()
```

<a id="sym-692749"></a>

## Metasound::FTriggerPipeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 138 · function

```
TUniquePtr<IOperator> Metasound::FTriggerPipeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 138–148

```
140 Объявляет — using namespace TriggerPipeVertexNames;
141 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
143 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputInTrigger), InParams.OperatorSettings);
144 Объявляет — FTriggerReadRef TriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReset), InParams.OperatorSettings);
145 Объявляет — FTimeReadRef DelayTime = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputDelayTime), InParams.OperatorSettings);
147 Возвращает MakeUnique<FTriggerPipeOperator>(InParams.OperatorSettings, TriggerReset, TriggerIn, DelayTime)
```

<a id="sym-692750"></a>

## Metasound::FTriggerPipeOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 150 · function

```
const FVertexInterface & Metasound::FTriggerPipeOperator::GetVertexInterface()
```

Границы Ctags · строки 150–166

```
152 Объявляет — using namespace TriggerPipeVertexNames;
154 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReset)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDelayTime), 1.0f) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOutTrigger)) ) );
165 Возвращает Interface
```

<a id="sym-692751"></a>

## Metasound::FTriggerPipeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 168 · function

```
const FNodeClassMetadata & Metasound::FTriggerPipeOperator::GetNodeInfo()
```

Границы Ctags · строки 168–188

```
170 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = FNodeClassName(StandardNodes::Namespace, "Pipe", ""); Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("PipeTriggerNode_NodeDisplayName", "Trigger Pipe"); Info.Description = METASOUND_LOCTEXT("Metasound_DelayNodeDescription", "Delays execution of the input trigger(s) by the given delay for all input trigger executions."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
186 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
187 Возвращает Info
```

<a id="sym-692752"></a>

## Metasound::FTriggerPipeOperator::GetNodeInfo::__anon12e934840502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerPipeNode.cpp, строка 171 · function

```
FNodeClassMetadata Metasound::FTriggerPipeOperator::GetNodeInfo::__anon12e934840502()
```

Лямбда AST · строки 171–184

```
170 Захват лямбды — []
172 Объявляет — FNodeClassMetadata Info;
173 Записывает в Info.ClassName значение FNodeClassName(StandardNodes::Namespace, "Pipe", "")
174 Записывает в Info.MajorVersion значение 1
175 Записывает в Info.MinorVersion значение 0
176 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("PipeTriggerNode_NodeDisplayName", "Trigger Pipe")
177 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_DelayNodeDescription", "Delays execution of the input trigger(s) by the given delay for all input trigger executions.")
178 Записывает в Info.Author значение PluginAuthor
179 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
180 Записывает в Info.DefaultInterface значение GetVertexInterface()
181 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
183 Возвращает Info
```

<a id="sym-692753"></a>

## Metasound::FTriggerRepeatOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 39 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerRepeatOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692772)

<a id="sym-692754"></a>

## Metasound::FTriggerRepeatOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 40 · prototype

```
const FVertexInterface & Metasound::FTriggerRepeatOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692771)

<a id="sym-692755"></a>

## Metasound::FTriggerRepeatOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 41 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerRepeatOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692770)

<a id="sym-692756"></a>

## Metasound::FTriggerRepeatOperator::FTriggerRepeatOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 43 · prototype

```
Metasound::FTriggerRepeatOperator::FTriggerRepeatOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerEnable,const FTriggerReadRef & InTriggerDisable,const FTimeReadRef & InPeriod,const FInt32ReadRef & InNumRepeats)
```

[Разбор связанной реализации](symbols-0693.md#sym-692761)

<a id="sym-692757"></a>

## Metasound::FTriggerRepeatOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 46 · prototype

```
void Metasound::FTriggerRepeatOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692762)

<a id="sym-692758"></a>

## Metasound::FTriggerRepeatOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 48 · prototype

```
void Metasound::FTriggerRepeatOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692763)

<a id="sym-692759"></a>

## Metasound::FTriggerRepeatOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 50 · prototype

```
void Metasound::FTriggerRepeatOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692764)

<a id="sym-692760"></a>

## Metasound::FTriggerRepeatOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 51 · prototype

```
void Metasound::FTriggerRepeatOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692769)

<a id="sym-692761"></a>

## Metasound::FTriggerRepeatOperator::FTriggerRepeatOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 73 · function

```
Metasound::FTriggerRepeatOperator::FTriggerRepeatOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerEnable,const FTriggerReadRef & InTriggerDisable,const FTimeReadRef & InPeriod,const FInt32ReadRef & InNumRepeats)
```

AST · строки 73–84

```
74 Инициализирует — : bEnabled(false) , TriggerOut(FTriggerWriteRef::CreateNew(InSettings)) , TriggerEnable(InTriggerEnable) , TriggerDisable(InTriggerDisable) , Period(InPeriod) , NumRepeats(InNumRepeats) , BlockSize(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate()) , SampleCounter(0.0)
83 Пустое тело функции.
```

<a id="sym-692762"></a>

## Metasound::FTriggerRepeatOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 87 · function

```
void Metasound::FTriggerRepeatOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 87–95

```
89 Объявляет — using namespace TriggerRepeatVertexNames;
90 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStart), TriggerEnable)
91 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStop), TriggerDisable)
92 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPeriod), Period)
93 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputNumRepeats), NumRepeats)
```

<a id="sym-692763"></a>

## Metasound::FTriggerRepeatOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 97 · function

```
void Metasound::FTriggerRepeatOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 97–101

```
99 Объявляет — using namespace TriggerRepeatVertexNames;
100 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(RepeatOutputOnTrigger), TriggerOut)
```

<a id="sym-692764"></a>

## Metasound::FTriggerRepeatOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 103 · function

```
void Metasound::FTriggerRepeatOperator::Execute()
```

AST · строки 103–154

```
105 Вызывает TriggerEnable->ExecuteBlock([](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { bEnabled = true; SampleCounter = 0.0; //Reset current number of repeats if we get another play command CurrentRepeats = 0; } )
116 Вызывает TriggerDisable->ExecuteBlock([](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { bEnabled = false; } )
124 Вызывает TriggerOut->AdvanceBlock()
126 Если (bEnabled)
128   Объявляет — double PeriodInSamples = (FTime::ToMilliseconds(*Period) / 1000.0) * SampleRate;
129   Объявляет — double BlockSizeDouble = static_cast<double>(BlockSize);
132   Записывает в PeriodInSamples значение FMath::Max(1.0, PeriodInSamples)
133   Цикл с условием — while (SampleCounter <= BlockSizeDouble)
136     Объявляет — bool bShouldRepeat = (*NumRepeats == 0) || (CurrentRepeats < *NumRepeats);
138     Если (!bShouldRepeat)
141       Записывает в bEnabled значение false
142       Выходит из ближайшего цикла или switch — break;
145     Объявляет — const int32 StartOffset = FMath::RoundToInt32(SampleCounter);
146     Вызывает TriggerOut->TriggerFrame(StartOffset)
147     Обновляет SampleCounter операцией += с PeriodInSamples
149     Операция — ++CurrentRepeats
152   Обновляет SampleCounter операцией -= с BlockSizeDouble
```

<a id="sym-692765"></a>

## Metasound::FTriggerRepeatOperator::Execute::__anon70582af70102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 105 · function

```
Metasound::FTriggerRepeatOperator::Execute::__anon70582af70102(int32, int32)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Пустое тело функции.
```

<a id="sym-692766"></a>

## Metasound::FTriggerRepeatOperator::Execute::__anon70582af70202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 107 · function

```
Metasound::FTriggerRepeatOperator::Execute::__anon70582af70202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — [this]
108 Записывает в bEnabled значение true
109 Записывает в SampleCounter значение 0.0
112 Записывает в CurrentRepeats значение 0
```

<a id="sym-692767"></a>

## Metasound::FTriggerRepeatOperator::Execute::__anon70582af70302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 116 · function

```
Metasound::FTriggerRepeatOperator::Execute::__anon70582af70302(int32, int32)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Пустое тело функции.
```

<a id="sym-692768"></a>

## Metasound::FTriggerRepeatOperator::Execute::__anon70582af70402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 118 · function

```
Metasound::FTriggerRepeatOperator::Execute::__anon70582af70402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this]
119 Записывает в bEnabled значение false
```

<a id="sym-692769"></a>

## Metasound::FTriggerRepeatOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 156 · function

```
void Metasound::FTriggerRepeatOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 156–163

```
158 Записывает в bEnabled значение false
160 Вызывает TriggerOut->Reset()
161 Записывает в SampleCounter значение 0
162 Записывает в CurrentRepeats значение 0
```

<a id="sym-692770"></a>

## Metasound::FTriggerRepeatOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 165 · function

```
TUniquePtr<IOperator> Metasound::FTriggerRepeatOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 165–178

```
167 Объявляет — using namespace TriggerRepeatVertexNames;
169 Объявляет — const FTriggerRepeatNode& PeriodicTriggerNode = static_cast<const FTriggerRepeatNode&>(InParams.Node);
170 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
172 Объявляет — FTriggerReadRef TriggerEnable = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputStart), InParams.OperatorSettings);
173 Объявляет — FTriggerReadRef TriggerDisable = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputStop), InParams.OperatorSettings);
174 Объявляет — FTimeReadRef Period = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputPeriod), InParams.OperatorSettings);
175 Объявляет — FInt32ReadRef NumRepeats = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputNumRepeats), InParams.OperatorSettings);
177 Возвращает MakeUnique<FTriggerRepeatOperator>(InParams.OperatorSettings, TriggerEnable, TriggerDisable, Period, NumRepeats)
```

<a id="sym-692771"></a>

## Metasound::FTriggerRepeatOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 180 · function

```
const FVertexInterface & Metasound::FTriggerRepeatOperator::GetVertexInterface()
```

Границы Ctags · строки 180–197

```
182 Объявляет — using namespace TriggerRepeatVertexNames;
184 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStart)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStop)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPeriod), 0.2f), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputNumRepeats), 0) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(RepeatOutputOnTrigger)) ) );
196 Возвращает Interface
```

<a id="sym-692772"></a>

## Metasound::FTriggerRepeatOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 199 · function

```
const FNodeClassMetadata & Metasound::FTriggerRepeatOperator::GetNodeInfo()
```

Границы Ctags · строки 199–221

```
201 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("TriggerRepeat"), TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_PeriodicTriggerNodeDisplayName", "Trigger Repeat"); Info.Description = METASOUND_LOCTEXT("Metasound_PeriodicTriggerNodeDescription", "Emits a trigger periodically based on the period duration given."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); Info.Keywords.Add(METASOUND_LOCTEXT("TriggerRepeatLoopKeyword", "Loop")); return Info; };
218 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
220 Возвращает Info
```

<a id="sym-692773"></a>

## Metasound::FTriggerRepeatOperator::GetNodeInfo::__anon70582af70502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 202 · function

```
FNodeClassMetadata Metasound::FTriggerRepeatOperator::GetNodeInfo::__anon70582af70502()
```

Лямбда AST · строки 202–216

```
201 Захват лямбды — []
203 Объявляет — FNodeClassMetadata Info;
204 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("TriggerRepeat"), TEXT("") }
205 Записывает в Info.MajorVersion значение 1
206 Записывает в Info.MinorVersion значение 0
207 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_PeriodicTriggerNodeDisplayName", "Trigger Repeat")
208 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_PeriodicTriggerNodeDescription", "Emits a trigger periodically based on the period duration given.")
209 Записывает в Info.Author значение PluginAuthor
210 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
211 Записывает в Info.DefaultInterface значение GetVertexInterface()
212 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
213 Вызывает Info.Keywords.Add(METASOUND_LOCTEXT("TriggerRepeatLoopKeyword", "Loop"))
215 Возвращает Info
```

<a id="sym-692774"></a>

## Metasound::FTriggerRepeatNode::FTriggerRepeatNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 223 · function

```
Metasound::FTriggerRepeatNode::FTriggerRepeatNode(const FNodeInitData & InInitData)
```

AST · строки 223–226

```
224 Инициализирует — : FNodeFacade(InInitData.InstanceName, InInitData.InstanceID, TFacadeOperatorClass<FTriggerRepeatOperator>())
225 Пустое тело функции.
```

<a id="sym-692775"></a>

## Metasound::FTriggerRepeatNode::FTriggerRepeatNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 228 · function

```
Metasound::FTriggerRepeatNode::FTriggerRepeatNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 228–231

```
229 Инициализирует — : FNodeFacade(MoveTemp(InNodeData), MoveTemp(InMetadata), TFacadeOperatorClass<FTriggerRepeatOperator>())
230 Пустое тело функции.
```

<a id="sym-692776"></a>

## Metasound::FTriggerRepeatNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRepeatNode.cpp, строка 233 · function

```
FNodeClassMetadata Metasound::FTriggerRepeatNode::CreateNodeClassMetadata()
```

Возвращает результат FTriggerRepeatOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FTriggerRepeatOperator::GetNodeInfo()
```

<a id="sym-692777"></a>

## Metasound::TriggerRouteVertexNames::GetInputTriggerName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 32 · function

```
Metasound::TriggerRouteVertexNames::GetInputTriggerName(uint32 InIndex)
```

AST · строки 32–35

```
34 Возвращает *FString::Format(TEXT("Set {0}"), { InIndex })
```

<a id="sym-692778"></a>

## Metasound::TriggerRouteVertexNames::GetInputTriggerDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 37 · function

```
const FText Metasound::TriggerRouteVertexNames::GetInputTriggerDisplayName(uint32 InIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "InputTriggerDisplayName", "Set {0}", InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает METASOUND_LOCTEXT_FORMAT("InputTriggerDisplayName", "Set {0}", InIndex)
```

<a id="sym-692779"></a>

## Metasound::TriggerRouteVertexNames::GetInputTriggerDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 42 · function

```
const FText Metasound::TriggerRouteVertexNames::GetInputTriggerDescription(uint32 InIndex)
```

AST · строки 42–49

```
44 Если (InIndex == 0)
46   Возвращает METASOUND_LOCTEXT_FORMAT("TriggerRouteInputTriggerDescInit", "The input trigger {0} to cause the corresponding input value to route to the output value. This trigger is the default output.", InIndex)
48 Возвращает METASOUND_LOCTEXT_FORMAT("TriggerRouteInputTriggerDesc", "The input trigger {0} to cause the corresponding input value to route to the output value.", InIndex)
```

<a id="sym-692780"></a>

## Metasound::TriggerRouteVertexNames::GetInputValueName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 51 · function

```
const FVertexName Metasound::TriggerRouteVertexNames::GetInputValueName(uint32 InIndex)
```

AST · строки 51–54

```
53 Возвращает *FString::Format(TEXT("Value {0}"), { InIndex })
```

<a id="sym-692781"></a>

## Metasound::TriggerRouteVertexNames::GetInputValueDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 56 · function

```
const FText Metasound::TriggerRouteVertexNames::GetInputValueDescription(uint32 InIndex)
```

AST · строки 56–59

```
58 Возвращает METASOUND_LOCTEXT_FORMAT("TriggerRouteValueDesc", "The input value ({0}) to route to the output when triggered by Set {0}.", InIndex)
```

<a id="sym-692782"></a>

## Metasound::TriggerRouteVertexNames::GetInputValueDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 61 · function

```
const FText Metasound::TriggerRouteVertexNames::GetInputValueDisplayName(uint32 InIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "InputValueDisplayName", "Value {0}", InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает METASOUND_LOCTEXT_FORMAT("InputValueDisplayName", "Value {0}", InIndex)
```

<a id="sym-692783"></a>

## Metasound::MetasoundTriggerRouteNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 70 · function

```
FNodeClassMetadata Metasound::MetasoundTriggerRouteNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 70–88

```
72 Объявляет — FNodeClassMetadata Metadata { FNodeClassName{ "TriggerRoute", InOperatorName, InDataTypeName}, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Trigger }, { METASOUND_LOCTEXT("TriggerRouteKeyword_Select", "select") }, FNodeDisplayStyle() };
87 Возвращает Metadata
```

<a id="sym-692784"></a>

## Metasound::TTriggerRouteOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 95 · function

```
const FVertexInterface & Metasound::TTriggerRouteOperator::GetDefaultInterface()
```

Границы Ctags · строки 95–128

```
97 Объявляет — using namespace TriggerRouteVertexNames;
99 Объявляет — auto CreateDefaultInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; for (uint32 i = 0; i < NumInputs; ++i) { const FDataVertexMetadata InputTriggerMetadata { GetInputTriggerDescription(i) // description , GetInputTriggerDisplayName(i) // display name }; const FDataVertexMetadata InputValueMetadata { GetInputValueDescription(i) // description , GetInputValueDisplayName(i) // display name }; InputInterface.Add(TInputDataVertex<FTrigger>(GetInputTriggerName(i), InputTriggerMetadata)); InputInterface.Add(TInputDataVertex<ValueType>(GetInputValueName(i), InputValueMetadata)); } FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger))); OutputInterface.Add(TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue))); return FVertexInterface(InputInterface, OutputInterface); };
126 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
127 Возвращает DefaultInterface
```

<a id="sym-692785"></a>

## Metasound::TTriggerRouteOperator::GetDefaultInterface::__anon5ed33a050102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 100 · function

```
FVertexInterface Metasound::TTriggerRouteOperator::GetDefaultInterface::__anon5ed33a050102()
```

Лямбда AST · строки 100–124

```
99 Захват лямбды — []
101 Объявляет — FInputVertexInterface InputInterface;
102 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
104   Объявляет — const FDataVertexMetadata InputTriggerMetadata { GetInputTriggerDescription(i) // description , GetInputTriggerDisplayName(i) // display name };
110   Объявляет — const FDataVertexMetadata InputValueMetadata { GetInputValueDescription(i) // description , GetInputValueDisplayName(i) // display name };
116   Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(GetInputTriggerName(i), InputTriggerMetadata))
117   Вызывает InputInterface.Add(TInputDataVertex<ValueType>(GetInputValueName(i), InputValueMetadata))
120 Объявляет — FOutputVertexInterface OutputInterface;
121 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger)))
122 Вызывает OutputInterface.Add(TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)))
123 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692786"></a>

## Metasound::TTriggerRouteOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 130 · function

```
const FNodeClassMetadata & Metasound::TTriggerRouteOperator::GetNodeInfo()
```

Границы Ctags · строки 130–145

```
132 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); FName OperatorName = *FString::Printf(TEXT("Trigger Route (%s, %d)"), *DataTypeName.ToString(), NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerRouteDisplayNamePattern", "Trigger Route ({0}, {1})", GetMetasoundDataTypeDisplayText<ValueType>(), NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("TriggerRouteDescription", "Allows routing different values to the same output pin depending on trigger inputs."); FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundTriggerRouteNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
143 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
144 Возвращает Metadata
```

<a id="sym-692787"></a>

## Metasound::TTriggerRouteOperator::GetNodeInfo::__anon5ed33a050202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 133 · function

```
FNodeClassMetadata Metasound::TTriggerRouteOperator::GetNodeInfo::__anon5ed33a050202()
```

Лямбда AST · строки 133–141

```
132 Захват лямбды — []
134 Объявляет — FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
135 Объявляет — FName OperatorName = *FString::Printf(TEXT("Trigger Route (%s, %d)"), *DataTypeName.ToString(), NumInputs);
136 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerRouteDisplayNamePattern", "Trigger Route ({0}, {1})", GetMetasoundDataTypeDisplayText<ValueType>(), NumInputs);
137 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerRouteDescription", "Allows routing different values to the same output pin depending on trigger inputs.");
138 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
140 Возвращает MetasoundTriggerRouteNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692788"></a>

## Metasound::TTriggerRouteOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 147 · function

```
TUniquePtr<IOperator> Metasound::TTriggerRouteOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 147–163

```
149 Объявляет — using namespace TriggerRouteVertexNames;
151 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
153 Объявляет — TArray<FTriggerReadRef> InputTriggers;
154 Объявляет — TArray<TDataReadReference<ValueType>> InputValues;
156 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
158   Вызывает InputTriggers.Add(InputData.GetOrCreateDefaultDataReadReference<FTrigger>(GetInputTriggerName(i), InParams.OperatorSettings))
159   Вызывает InputValues.Add(InputData.GetOrCreateDefaultDataReadReference<ValueType>(GetInputValueName(i), InParams.OperatorSettings))
162 Возвращает MakeUnique<TTriggerRouteOperator<ValueType, NumInputs>>(InParams, MoveTemp(InputTriggers), MoveTemp(InputValues))
```

<a id="sym-692789"></a>

## Metasound::TTriggerRouteOperator::TTriggerRouteOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 165 · function

```
Metasound::TTriggerRouteOperator::TTriggerRouteOperator(const FBuildOperatorParams & InParams,TArray<FTriggerReadRef> && InInputTriggers,TArray<TDataReadReference<ValueType>> && InInputValues)
```

AST · строки 165–176

```
166 Инициализирует — : InputTriggers(MoveTemp(InInputTriggers)) , InputValues(MoveTemp(InInputValues)) , OutputTrigger(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InParams.OperatorSettings))
171 Вызывает check(InputValues.Num() > 0)
175 Вызывает Update()
```

<a id="sym-692790"></a>

## Metasound::TTriggerRouteOperator::~TTriggerRouteOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 178 · prototype

```
Metasound::TTriggerRouteOperator::~TTriggerRouteOperator()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692791"></a>

## Metasound::TTriggerRouteOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 180 · function

```
void Metasound::TTriggerRouteOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 180–188

```
182 Объявляет — using namespace TriggerRouteVertexNames;
183 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
185   Вызывает InOutVertexData.BindReadVertex(GetInputTriggerName(i), InputTriggers[i])
186   Вызывает InOutVertexData.BindReadVertex(GetInputValueName(i), InputValues[i])
```

<a id="sym-692792"></a>

## Metasound::TTriggerRouteOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 190 · function

```
void Metasound::TTriggerRouteOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 190–195

```
192 Объявляет — using namespace TriggerRouteVertexNames;
193 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTrigger), OutputTrigger)
194 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-692793"></a>

## Metasound::TTriggerRouteOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 197 · function

```
void Metasound::TTriggerRouteOperator::Execute()
```

AST · строки 197–201

```
199 Вызывает OutputTrigger->AdvanceBlock()
200 Вызывает Update()
```

<a id="sym-692794"></a>

## Metasound::TTriggerRouteOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 203 · function

```
void Metasound::TTriggerRouteOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 203–208

```
205 Вызывает OutputTrigger->Reset()
206 Записывает в CurrentIndex значение 0
207 Вызывает Update()
```

<a id="sym-692795"></a>

## Metasound::TTriggerRouteOperator::Update

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 212 · function

```
void Metasound::TTriggerRouteOperator::Update()
```

AST · строки 212–229

```
214 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
216   Вызывает InputTriggers[i]->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this, i](int32 StartFrame, int32 EndFrame) { CurrentIndex = i; OutputTrigger->TriggerFrame(StartFrame); } )
228 Записывает в *OutputValue значение *InputValues[CurrentIndex]
```

<a id="sym-692796"></a>

## Metasound::TTriggerRouteOperator::Update::__anon5ed33a050302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 218 · function

```
Metasound::TTriggerRouteOperator::Update::__anon5ed33a050302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 218–219

```
217 Захват лямбды — [&]
218 Пустое тело функции.
```

<a id="sym-692797"></a>

## Metasound::TTriggerRouteOperator::Update::__anon5ed33a050402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerRouteNode.cpp, строка 221 · function

```
Metasound::TTriggerRouteOperator::Update::__anon5ed33a050402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — [this, i]
222 Записывает в CurrentIndex значение i
223 Вызывает OutputTrigger->TriggerFrame(StartFrame)
```

<a id="sym-692798"></a>

## Metasound::TTriggerSelectOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 39 · prototype

```
const FNodeClassMetadata & Metasound::TTriggerSelectOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692816)

<a id="sym-692799"></a>

## Metasound::TTriggerSelectOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 40 · prototype

```
const FVertexInterface & Metasound::TTriggerSelectOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692814)

<a id="sym-692800"></a>

## Metasound::TTriggerSelectOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 41 · prototype

```
TUniquePtr<IOperator> Metasound::TTriggerSelectOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692813)

<a id="sym-692801"></a>

## Metasound::TTriggerSelectOperator::TTriggerSelectOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 43 · prototype

```
Metasound::TTriggerSelectOperator::TTriggerSelectOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTrigger,const FInt32ReadRef & InIndex)
```

[Разбор связанной реализации](symbols-0693.md#sym-692806)

<a id="sym-692802"></a>

## Metasound::TTriggerSelectOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 47 · prototype

```
void Metasound::TTriggerSelectOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692807)

<a id="sym-692803"></a>

## Metasound::TTriggerSelectOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 48 · prototype

```
void Metasound::TTriggerSelectOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692808)

<a id="sym-692804"></a>

## Metasound::TTriggerSelectOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 49 · prototype

```
void Metasound::TTriggerSelectOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692809)

<a id="sym-692805"></a>

## Metasound::TTriggerSelectOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 50 · prototype

```
void Metasound::TTriggerSelectOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692812)

<a id="sym-692806"></a>

## Metasound::TTriggerSelectOperator::TTriggerSelectOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 60 · function

```
Metasound::TTriggerSelectOperator::TTriggerSelectOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTrigger,const FInt32ReadRef & InIndex)
```

AST · строки 60–70

```
63 Инициализирует — : TriggerInput(InTrigger) , IndexInput(InIndex)
66 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
68   Вызывает TriggerOutputs.Add(FTriggerWriteRef::CreateNew(InSettings))
```

<a id="sym-692807"></a>

## Metasound::TTriggerSelectOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 73 · function

```
void Metasound::TTriggerSelectOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 73–78

```
75 Объявляет — using namespace TriggerSelectVertexNames;
76 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), TriggerInput)
77 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIndex), IndexInput)
```

<a id="sym-692808"></a>

## Metasound::TTriggerSelectOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 81 · function

```
void Metasound::TTriggerSelectOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 81–88

```
83 Объявляет — using namespace TriggerSelectVertexNames;
84 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
86   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(OutputTrigger, i), TriggerOutputs[i])
```

<a id="sym-692809"></a>

## Metasound::TTriggerSelectOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 91 · function

```
void Metasound::TTriggerSelectOperator::Execute()
```

AST · строки 91–113

```
94 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
96   Вызывает TriggerOutputs[i]->AdvanceBlock()
100 Вызывает TriggerInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { if (FMath::IsWithin(*IndexInput, 0, static_cast<int32>(NumOutputs))) { // Send Trigger Out TriggerOutputs[*IndexInput]->TriggerFrame(StartFrame); } } )
```

<a id="sym-692810"></a>

## Metasound::TTriggerSelectOperator::Execute::__anonefe011560102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 102 · function

```
Metasound::TTriggerSelectOperator::Execute::__anonefe011560102(int32, int32)
```

Лямбда AST · строки 102–103

```
101 Захват лямбды — []
102 Пустое тело функции.
```

<a id="sym-692811"></a>

## Metasound::TTriggerSelectOperator::Execute::__anonefe011560202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 105 · function

```
Metasound::TTriggerSelectOperator::Execute::__anonefe011560202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — [this]
106 Если (FMath::IsWithin(*IndexInput, 0, static_cast<int32>(NumOutputs)))
109   Вызывает TriggerOutputs[*IndexInput]->TriggerFrame(StartFrame)
```

<a id="sym-692812"></a>

## Metasound::TTriggerSelectOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 116 · function

```
void Metasound::TTriggerSelectOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 116–122

```
118 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
120   Вызывает TriggerOutputs[i]->Reset()
```

<a id="sym-692813"></a>

## Metasound::TTriggerSelectOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 125 · function

```
TUniquePtr<IOperator> Metasound::TTriggerSelectOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 125–135

```
127 Объявляет — using namespace TriggerSelectVertexNames;
129 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
131 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
132 Объявляет — FInt32ReadRef InputIn = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputIndex), InParams.OperatorSettings);
134 Возвращает MakeUnique<TTriggerSelectOperator>(InParams.OperatorSettings, TriggerIn, InputIn)
```

<a id="sym-692814"></a>

## Metasound::TTriggerSelectOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 138 · function

```
const FVertexInterface & Metasound::TTriggerSelectOperator::GetVertexInterface()
```

Границы Ctags · строки 138–158

```
140 Объявляет — using namespace TriggerSelectVertexNames;
142 Объявляет — auto CreateVertexInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger))); InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIndex), 1)); FOutputVertexInterface OutputInterface; for (uint32 i = 0; i < NumOutputs; ++i) { OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(OutputTrigger, i))); } return FVertexInterface(InputInterface, OutputInterface); };
156 Объявляет — static const FVertexInterface Interface = CreateVertexInterface();
157 Возвращает Interface
```

<a id="sym-692815"></a>

## Metasound::TTriggerSelectOperator::GetVertexInterface::__anonefe011560302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 143 · function

```
FVertexInterface Metasound::TTriggerSelectOperator::GetVertexInterface::__anonefe011560302()
```

Лямбда AST · строки 143–154

```
142 Захват лямбды — []
144 Объявляет — FInputVertexInterface InputInterface;
145 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)))
146 Вызывает InputInterface.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIndex), 1))
148 Объявляет — FOutputVertexInterface OutputInterface;
149 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
151   Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(OutputTrigger, i)))
153 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692816"></a>

## Metasound::TTriggerSelectOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 161 · function

```
const FNodeClassMetadata & Metasound::TTriggerSelectOperator::GetNodeInfo()
```

Границы Ctags · строки 161–186

```
163 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Trigger Select (%d)"), NumOutputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerSequenceDisplayNamePattern", "Trigger Select ({0})", NumOutputs); const FText NodeDescription = METASOUND_LOCTEXT("TriggerSequenceDescription", "Passes triggers through to the currently selected output trigger."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
183 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
185 Возвращает Info
```

<a id="sym-692817"></a>

## Metasound::TTriggerSelectOperator::GetNodeInfo::__anonefe011560402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSelectNode.cpp, строка 164 · function

```
FNodeClassMetadata Metasound::TTriggerSelectOperator::GetNodeInfo::__anonefe011560402()
```

Лямбда AST · строки 164–181

```
163 Захват лямбды — []
165 Объявляет — FName OperatorName = *FString::Printf(TEXT("Trigger Select (%d)"), NumOutputs);
166 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerSequenceDisplayNamePattern", "Trigger Select ({0})", NumOutputs);
167 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerSequenceDescription", "Passes triggers through to the currently selected output trigger.");
169 Объявляет — FNodeClassMetadata Info;
170 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, TEXT("") }
171 Записывает в Info.MajorVersion значение 1
172 Записывает в Info.MinorVersion значение 0
173 Записывает в Info.DisplayName значение NodeDisplayName
174 Записывает в Info.Description значение NodeDescription
175 Записывает в Info.Author значение PluginAuthor
176 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
177 Записывает в Info.DefaultInterface значение GetVertexInterface()
178 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
180 Возвращает Info
```

<a id="sym-692818"></a>

## Metasound::TTriggerSequenceOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 41 · prototype

```
const FNodeClassMetadata & Metasound::TTriggerSequenceOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692838)

<a id="sym-692819"></a>

## Metasound::TTriggerSequenceOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 42 · prototype

```
const FVertexInterface & Metasound::TTriggerSequenceOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692836)

<a id="sym-692820"></a>

## Metasound::TTriggerSequenceOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 43 · prototype

```
TUniquePtr<IOperator> Metasound::TTriggerSequenceOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692835)

<a id="sym-692821"></a>

## Metasound::TTriggerSequenceOperator::TTriggerSequenceOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 45 · prototype

```
Metasound::TTriggerSequenceOperator::TTriggerSequenceOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTrigger,const FTriggerReadRef & InReset,const FBoolReadRef & bInLoop)
```

[Разбор связанной реализации](symbols-0693.md#sym-692826)

<a id="sym-692822"></a>

## Metasound::TTriggerSequenceOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 50 · prototype

```
void Metasound::TTriggerSequenceOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692827)

<a id="sym-692823"></a>

## Metasound::TTriggerSequenceOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 51 · prototype

```
void Metasound::TTriggerSequenceOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692828)

<a id="sym-692824"></a>

## Metasound::TTriggerSequenceOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 52 · prototype

```
void Metasound::TTriggerSequenceOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692829)

<a id="sym-692825"></a>

## Metasound::TTriggerSequenceOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 53 · prototype

```
void Metasound::TTriggerSequenceOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692834)

<a id="sym-692826"></a>

## Metasound::TTriggerSequenceOperator::TTriggerSequenceOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 67 · function

```
Metasound::TTriggerSequenceOperator::TTriggerSequenceOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTrigger,const FTriggerReadRef & InReset,const FBoolReadRef & bInLoop)
```

AST · строки 67–79

```
71 Инициализирует — : TriggerInput(InTrigger) , TriggerResetInput(InReset) , bLoopInput(bInLoop)
75 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
77   Вызывает TriggerOutputs.Add(FTriggerWriteRef::CreateNew(InSettings))
```

<a id="sym-692827"></a>

## Metasound::TTriggerSequenceOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 82 · function

```
void Metasound::TTriggerSequenceOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 82–88

```
84 Объявляет — using namespace TriggerSequenceVertexNames;
85 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), TriggerInput)
86 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReset), TriggerResetInput)
87 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLoop), bLoopInput)
```

<a id="sym-692828"></a>

## Metasound::TTriggerSequenceOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 91 · function

```
void Metasound::TTriggerSequenceOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 91–98

```
93 Объявляет — using namespace TriggerSequenceVertexNames;
94 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
96   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(OutputTrigger, i), TriggerOutputs[i])
```

<a id="sym-692829"></a>

## Metasound::TTriggerSequenceOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 101 · function

```
void Metasound::TTriggerSequenceOperator::Execute()
```

AST · строки 101–141

```
104 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
106   Вызывает TriggerOutputs[i]->AdvanceBlock()
110 Вызывает TriggerResetInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { CurrentIndex = 0; } )
121 Вызывает TriggerInput->ExecuteBlock( [](int32, int32) { }, [this](int32 StartFrame, int32 EndFrame) { if (CurrentIndex < NumOutputs) { // Send Trigger Out TriggerOutputs[CurrentIndex]->TriggerFrame(StartFrame); // Update index (wrap if necessary) ++CurrentIndex; } if (*bLoopInput && CurrentIndex >= NumOutputs) { CurrentIndex = 0; } } )
```

<a id="sym-692830"></a>

## Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 112 · function

```
Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0102(int32, int32)
```

Лямбда AST · строки 112–113

```
111 Захват лямбды — []
112 Пустое тело функции.
```

<a id="sym-692831"></a>

## Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 115 · function

```
Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Записывает в CurrentIndex значение 0
```

<a id="sym-692832"></a>

## Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 123 · function

```
Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0302(int32, int32)
```

Лямбда AST · строки 123–124

```
122 Захват лямбды — []
123 Пустое тело функции.
```

<a id="sym-692833"></a>

## Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 126 · function

```
Metasound::TTriggerSequenceOperator::Execute::__anonc22bedaf0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 126–139

```
125 Захват лямбды — [this]
127 Если (CurrentIndex < NumOutputs)
130   Вызывает TriggerOutputs[CurrentIndex]->TriggerFrame(StartFrame)
133   Операция — ++CurrentIndex
135 Если (*bLoopInput && CurrentIndex >= NumOutputs)
137   Записывает в CurrentIndex значение 0
```

<a id="sym-692834"></a>

## Metasound::TTriggerSequenceOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 144 · function

```
void Metasound::TTriggerSequenceOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 144–151

```
146 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
148   Вызывает TriggerOutputs[i]->Reset()
150 Записывает в CurrentIndex значение 0
```

<a id="sym-692835"></a>

## Metasound::TTriggerSequenceOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 154 · function

```
TUniquePtr<IOperator> Metasound::TTriggerSequenceOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 154–165

```
156 Объявляет — using namespace TriggerSequenceVertexNames;
158 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
160 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
161 Объявляет — FTriggerReadRef TriggerResetIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReset), InParams.OperatorSettings);
162 Объявляет — FBoolReadRef bLoopIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputLoop), InParams.OperatorSettings);
164 Возвращает MakeUnique<TTriggerSequenceOperator>(InParams.OperatorSettings, TriggerIn, TriggerResetIn, bLoopIn)
```

<a id="sym-692836"></a>

## Metasound::TTriggerSequenceOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 168 · function

```
const FVertexInterface & Metasound::TTriggerSequenceOperator::GetVertexInterface()
```

Границы Ctags · строки 168–189

```
170 Объявляет — using namespace TriggerSequenceVertexNames;
172 Объявляет — auto CreateVertexInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger))); InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReset))); InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLoop), true)); FOutputVertexInterface OutputInterface; for (uint32 i = 0; i < NumOutputs; ++i) { OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(OutputTrigger, i))); } return FVertexInterface(InputInterface, OutputInterface); };
187 Объявляет — static const FVertexInterface Interface = CreateVertexInterface();
188 Возвращает Interface
```

<a id="sym-692837"></a>

## Metasound::TTriggerSequenceOperator::GetVertexInterface::__anonc22bedaf0502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 173 · function

```
FVertexInterface Metasound::TTriggerSequenceOperator::GetVertexInterface::__anonc22bedaf0502()
```

Лямбда AST · строки 173–185

```
172 Захват лямбды — []
174 Объявляет — FInputVertexInterface InputInterface;
175 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)))
176 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReset)))
177 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLoop), true))
179 Объявляет — FOutputVertexInterface OutputInterface;
180 Цикл — for (uint32 i = 0; i < NumOutputs; ++i)
182   Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(OutputTrigger, i)))
184 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692838"></a>

## Metasound::TTriggerSequenceOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 192 · function

```
const FNodeClassMetadata & Metasound::TTriggerSequenceOperator::GetNodeInfo()
```

Границы Ctags · строки 192–217

```
194 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Trigger Sequence (%d)"), NumOutputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerSequenceDisplayNamePattern", "Trigger Sequence ({0})", NumOutputs); const FText NodeDescription = METASOUND_LOCTEXT("TriggerSequenceDescription", "Each time this node is triggered, it sends the next output trigger in the sequence."); FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = NodeDescription; Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
214 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
216 Возвращает Info
```

<a id="sym-692839"></a>

## Metasound::TTriggerSequenceOperator::GetNodeInfo::__anonc22bedaf0602

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerSequenceNode.cpp, строка 195 · function

```
FNodeClassMetadata Metasound::TTriggerSequenceOperator::GetNodeInfo::__anonc22bedaf0602()
```

Лямбда AST · строки 195–212

```
194 Захват лямбды — []
196 Объявляет — FName OperatorName = *FString::Printf(TEXT("Trigger Sequence (%d)"), NumOutputs);
197 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerSequenceDisplayNamePattern", "Trigger Sequence ({0})", NumOutputs);
198 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerSequenceDescription", "Each time this node is triggered, it sends the next output trigger in the sequence.");
200 Объявляет — FNodeClassMetadata Info;
201 Записывает в Info.ClassName значение { StandardNodes::Namespace, OperatorName, TEXT("") }
202 Записывает в Info.MajorVersion значение 1
203 Записывает в Info.MinorVersion значение 0
204 Записывает в Info.DisplayName значение NodeDisplayName
205 Записывает в Info.Description значение NodeDescription
206 Записывает в Info.Author значение PluginAuthor
207 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
208 Записывает в Info.DefaultInterface значение GetVertexInterface()
209 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
211 Возвращает Info
```

<a id="sym-692840"></a>

## Metasound::FTriggerToggleOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 36 · prototype

```
const FNodeClassMetadata & Metasound::FTriggerToggleOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692859)

<a id="sym-692841"></a>

## Metasound::FTriggerToggleOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 37 · prototype

```
const FVertexInterface & Metasound::FTriggerToggleOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692858)

<a id="sym-692842"></a>

## Metasound::FTriggerToggleOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 38 · prototype

```
TUniquePtr<IOperator> Metasound::FTriggerToggleOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692857)

<a id="sym-692843"></a>

## Metasound::FTriggerToggleOperator::FTriggerToggleOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 40 · prototype

```
Metasound::FTriggerToggleOperator::FTriggerToggleOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerOn,const FTriggerReadRef & InTriggerOff,const FBoolReadRef & InInitValue)
```

[Разбор связанной реализации](symbols-0693.md#sym-692848)

<a id="sym-692844"></a>

## Metasound::FTriggerToggleOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 42 · prototype

```
void Metasound::FTriggerToggleOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692849)

<a id="sym-692845"></a>

## Metasound::FTriggerToggleOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 43 · prototype

```
void Metasound::FTriggerToggleOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692850)

<a id="sym-692846"></a>

## Metasound::FTriggerToggleOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 45 · prototype

```
void Metasound::FTriggerToggleOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692851)

<a id="sym-692847"></a>

## Metasound::FTriggerToggleOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 46 · prototype

```
void Metasound::FTriggerToggleOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692856)

<a id="sym-692848"></a>

## Metasound::FTriggerToggleOperator::FTriggerToggleOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 57 · function

```
Metasound::FTriggerToggleOperator::FTriggerToggleOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InTriggerOn,const FTriggerReadRef & InTriggerOff,const FBoolReadRef & InInitValue)
```

AST · строки 57–64

```
58 Инициализирует — : TriggerOn(InTriggerOn) , TriggerOff(InTriggerOff) , InitValue(InInitValue) , TriggerOutput(FTriggerWriteRef::CreateNew(InSettings)) , ValueOutput(FBoolWriteRef::CreateNew(*InInitValue))
63 Пустое тело функции.
```

<a id="sym-692849"></a>

## Metasound::FTriggerToggleOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 66 · function

```
void Metasound::FTriggerToggleOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 66–72

```
68 Объявляет — using namespace TriggerToggle;
69 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOnTrigger), TriggerOn)
70 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOffTrigger), TriggerOff)
71 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInit), InitValue)
```

<a id="sym-692850"></a>

## Metasound::FTriggerToggleOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 74 · function

```
void Metasound::FTriggerToggleOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 74–79

```
76 Объявляет — using namespace TriggerToggle;
77 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTrigger), TriggerOutput)
78 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), ValueOutput)
```

<a id="sym-692851"></a>

## Metasound::FTriggerToggleOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 81 · function

```
void Metasound::FTriggerToggleOperator::Execute()
```

AST · строки 81–106

```
83 Вызывает TriggerOutput->AdvanceBlock()
85 Вызывает TriggerOn->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { *ValueOutput = true; TriggerOutput->TriggerFrame(StartFrame); } )
96 Вызывает TriggerOff->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { *ValueOutput = false; TriggerOutput->TriggerFrame(StartFrame); } )
```

<a id="sym-692852"></a>

## Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 87 · function

```
Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 87–88

```
86 Захват лямбды — [&]
87 Пустое тело функции.
```

<a id="sym-692853"></a>

## Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 90 · function

```
Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [this]
91 Записывает в *ValueOutput значение true
92 Вызывает TriggerOutput->TriggerFrame(StartFrame)
```

<a id="sym-692854"></a>

## Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 98 · function

```
Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 98–99

```
97 Захват лямбды — [&]
98 Пустое тело функции.
```

<a id="sym-692855"></a>

## Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 101 · function

```
Metasound::FTriggerToggleOperator::Execute::__anonabe3bcb80402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [this]
102 Записывает в *ValueOutput значение false
103 Вызывает TriggerOutput->TriggerFrame(StartFrame)
```

<a id="sym-692856"></a>

## Metasound::FTriggerToggleOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 108 · function

```
void Metasound::FTriggerToggleOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 108–112

```
110 Вызывает TriggerOutput->Reset()
111 Записывает в *ValueOutput значение *InitValue
```

<a id="sym-692857"></a>

## Metasound::FTriggerToggleOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 114 · function

```
TUniquePtr<IOperator> Metasound::FTriggerToggleOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 114–124

```
116 Объявляет — using namespace TriggerToggle;
118 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
119 Объявляет — FTriggerReadRef InTriggerOn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputOnTrigger), InParams.OperatorSettings);
120 Объявляет — FTriggerReadRef InTriggerOff = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputOffTrigger), InParams.OperatorSettings);
121 Объявляет — FBoolReadRef InInitValue = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputInit), InParams.OperatorSettings);
123 Возвращает MakeUnique<FTriggerToggleOperator>(InParams.OperatorSettings, InTriggerOn, InTriggerOff, InInitValue)
```

<a id="sym-692858"></a>

## Metasound::FTriggerToggleOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 126 · function

```
const FVertexInterface & Metasound::FTriggerToggleOperator::GetVertexInterface()
```

Границы Ctags · строки 126–143

```
128 Объявляет — using namespace TriggerToggle;
130 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOnTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputOffTrigger)), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInit)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTrigger)), TOutputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
142 Возвращает Interface
```

<a id="sym-692859"></a>

## Metasound::FTriggerToggleOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 145 · function

```
const FNodeClassMetadata & Metasound::FTriggerToggleOperator::GetNodeInfo()
```

Границы Ctags · строки 145–165

```
147 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = {StandardNodes::Namespace, TEXT("Trigger Toggle"), TEXT("")}; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_TriggerToggleNodeDisplayName", "Trigger Toggle"); Info.Description = METASOUND_LOCTEXT("Metasound_TriggerToggleNodeDescription", "Toggles a boolean value on or off."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Trigger); return Info; };
163 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
164 Возвращает Info
```

<a id="sym-692860"></a>

## Metasound::FTriggerToggleOperator::GetNodeInfo::__anonabe3bcb80502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 148 · function

```
FNodeClassMetadata Metasound::FTriggerToggleOperator::GetNodeInfo::__anonabe3bcb80502()
```

Лямбда AST · строки 148–161

```
147 Захват лямбды — []
149 Объявляет — FNodeClassMetadata Info;
150 Записывает в Info.ClassName значение {StandardNodes::Namespace, TEXT("Trigger Toggle"), TEXT("")}
151 Записывает в Info.MajorVersion значение 1
152 Записывает в Info.MinorVersion значение 0
153 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_TriggerToggleNodeDisplayName", "Trigger Toggle")
154 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_TriggerToggleNodeDescription", "Toggles a boolean value on or off.")
155 Записывает в Info.Author значение PluginAuthor
156 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
157 Записывает в Info.DefaultInterface значение GetVertexInterface()
158 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Trigger)
160 Возвращает Info
```

<a id="sym-692861"></a>

## Metasound::FTriggerToggleNode::FTriggerToggleNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 167 · function

```
Metasound::FTriggerToggleNode::FTriggerToggleNode(const FNodeInitData & InInitData)
```

AST · строки 167–170

```
168 Инициализирует — : FNodeFacade(InInitData.InstanceName, InInitData.InstanceID, TFacadeOperatorClass<FTriggerToggleOperator>())
169 Пустое тело функции.
```

<a id="sym-692862"></a>

## Metasound::FTriggerToggleNode::FTriggerToggleNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 172 · function

```
Metasound::FTriggerToggleNode::FTriggerToggleNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

AST · строки 172–175

```
173 Инициализирует — : FNodeFacade(MoveTemp(InNodeData), InMetadata, TFacadeOperatorClass<FTriggerToggleOperator>())
174 Пустое тело функции.
```

<a id="sym-692863"></a>

## Metasound::FTriggerToggleNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundTriggerToggleNode.cpp, строка 177 · function

```
FNodeClassMetadata Metasound::FTriggerToggleNode::CreateNodeClassMetadata()
```

Возвращает результат FTriggerToggleOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FTriggerToggleOperator::GetNodeInfo()
```

<a id="sym-692864"></a>

## Metasound::MetasoundValueNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundValueNode.cpp, строка 13 · function

```
FNodeClassMetadata Metasound::MetasoundValueNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 13–31

```
15 Объявляет — FNodeClassMetadata Metadata { FNodeClassName{ "Value", InOperatorName, InDataTypeName }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { METASOUND_LOCTEXT("ValueCategory", "Value") }, { }, FNodeDisplayStyle{} };
30 Возвращает Metadata
```

<a id="sym-692865"></a>

## Metasound::FWaveShaperOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 46 · prototype

```
const FNodeClassMetadata & Metasound::FWaveShaperOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0693.md#sym-692879)

<a id="sym-692866"></a>

## Metasound::FWaveShaperOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 47 · prototype

```
const FVertexInterface & Metasound::FWaveShaperOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0693.md#sym-692878)

<a id="sym-692867"></a>

## Metasound::FWaveShaperOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 48 · prototype

```
TUniquePtr<IOperator> Metasound::FWaveShaperOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0693.md#sym-692881)

<a id="sym-692868"></a>

## Metasound::FWaveShaperOperator::FWaveShaperOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 50 · prototype

```
Metasound::FWaveShaperOperator::FWaveShaperOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InWaveShapeAmount,const FFloatReadRef & InBias,const FFloatReadRef & InOutputGain,const FEnumWaveShaperReadRef & InType)
```

[Разбор связанной реализации](symbols-0693.md#sym-692873)

<a id="sym-692869"></a>

## Metasound::FWaveShaperOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 57 · prototype

```
void Metasound::FWaveShaperOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692874)

<a id="sym-692870"></a>

## Metasound::FWaveShaperOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 58 · prototype

```
void Metasound::FWaveShaperOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692875)

<a id="sym-692871"></a>

## Metasound::FWaveShaperOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 59 · prototype

```
void Metasound::FWaveShaperOperator::Execute()
```

[Разбор связанной реализации](symbols-0693.md#sym-692876)

<a id="sym-692872"></a>

## Metasound::FWaveShaperOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 60 · prototype

```
void Metasound::FWaveShaperOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0693.md#sym-692877)

<a id="sym-692873"></a>

## Metasound::FWaveShaperOperator::FWaveShaperOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 85 · function

```
Metasound::FWaveShaperOperator::FWaveShaperOperator(const FOperatorSettings & InSettings,const FAudioBufferReadRef & InAudioInput,const FFloatReadRef & InAmount,const FFloatReadRef & InBias,const FFloatReadRef & InOutputGain,const FEnumWaveShaperReadRef & InType)
```

AST · строки 85–99

```
91 Инициализирует — : AudioInput(InAudioInput) , Amount(InAmount) , Bias(InBias) , OutputGain(InOutputGain) , Type(InType) , AudioOutput(FAudioBufferWriteRef::CreateNew(InSettings))
98 Вызывает WaveShaper.Init(InSettings.GetSampleRate())
```

<a id="sym-692874"></a>

## Metasound::FWaveShaperOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 101 · function

```
void Metasound::FWaveShaperOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 101–108

```
103 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InAudioInput), AudioInput)
104 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InWaveShapeAmount), Amount)
105 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InWaveShapeBias), Bias)
106 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InOutputGain), OutputGain)
107 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InType), Type)
```

<a id="sym-692875"></a>

## Metasound::FWaveShaperOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 110 · function

```
void Metasound::FWaveShaperOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 110–113

```
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutAudio), AudioOutput)
```

<a id="sym-692876"></a>

## Metasound::FWaveShaperOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 115 · function

```
void Metasound::FWaveShaperOperator::Execute()
```

AST · строки 115–128

```
117 Объявляет — const float* InputAudio = AudioInput->GetData();
119 Объявляет — float* OutputAudio = AudioOutput->GetData();
120 Объявляет — int32 NumFrames = AudioInput->Num();
122 Вызывает WaveShaper.SetAmount(*Amount)
123 Вызывает WaveShaper.SetBias(*Bias)
124 Вызывает WaveShaper.SetOutputGainLinear(*OutputGain)
125 Вызывает WaveShaper.SetType(*Type)
127 Вызывает WaveShaper.ProcessAudioBuffer(InputAudio, OutputAudio, NumFrames)
```

<a id="sym-692877"></a>

## Metasound::FWaveShaperOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 130 · function

```
void Metasound::FWaveShaperOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 130–134

```
132 Вызывает AudioOutput->Zero()
133 Вызывает WaveShaper.Init(InParams.OperatorSettings.GetSampleRate())
```

<a id="sym-692878"></a>

## Metasound::FWaveShaperOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 136 · function

```
const FVertexInterface & Metasound::FWaveShaperOperator::GetVertexInterface()
```

Границы Ctags · строки 136–152

```
138 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InWaveShapeAmount), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InWaveShapeBias), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InOutputGain), 1.0f), TInputDataVertex<FEnumEWaveShaperType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InType), (int32)Audio::EWaveShaperType::Sin) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutAudio)) ) );
151 Возвращает Interface
```

<a id="sym-692879"></a>

## Metasound::FWaveShaperOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 154 · function

```
const FNodeClassMetadata & Metasound::FWaveShaperOperator::GetNodeInfo()
```

Границы Ctags · строки 154–175

```
156 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TEXT("WaveShaper"), StandardNodes::AudioVariant }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_WaveShaperDisplayName", "WaveShaper"); Info.Description = METASOUND_LOCTEXT("Metasound_WaveShaperNodeDescription", "Applies non-linear shaping to the audio input."); Info.Author = PluginAuthor; Info.CategoryHierarchy = { NodeCategories::Filters }; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
172 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
174 Возвращает Info
```

<a id="sym-692880"></a>

## Metasound::FWaveShaperOperator::GetNodeInfo::__anon65afed780102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 157 · function

```
FNodeClassMetadata Metasound::FWaveShaperOperator::GetNodeInfo::__anon65afed780102()
```

Лямбда AST · строки 157–170

```
156 Захват лямбды — []
158 Объявляет — FNodeClassMetadata Info;
159 Записывает в Info.ClassName значение { StandardNodes::Namespace, TEXT("WaveShaper"), StandardNodes::AudioVariant }
160 Записывает в Info.MajorVersion значение 1
161 Записывает в Info.MinorVersion значение 0
162 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_WaveShaperDisplayName", "WaveShaper")
163 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_WaveShaperNodeDescription", "Applies non-linear shaping to the audio input.")
164 Записывает в Info.Author значение PluginAuthor
165 Записывает в Info.CategoryHierarchy значение { NodeCategories::Filters }
166 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
167 Записывает в Info.DefaultInterface значение GetVertexInterface()
169 Возвращает Info
```

<a id="sym-692881"></a>

## Metasound::FWaveShaperOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveShaperNode.cpp, строка 177 · function

```
TUniquePtr<IOperator> Metasound::FWaveShaperOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 177–188

```
179 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
181 Объявляет — FAudioBufferReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InAudioInput), InParams.OperatorSettings);
182 Объявляет — FFloatReadRef InAmount = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InWaveShapeAmount), InParams.OperatorSettings);
183 Объявляет — FFloatReadRef InBias = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InWaveShapeBias), InParams.OperatorSettings);
184 Объявляет — FFloatReadRef OutGain = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InOutputGain), InParams.OperatorSettings);
185 Объявляет — FEnumWaveShaperReadRef InType = InputData.GetOrCreateDefaultDataReadReference<FEnumEWaveShaperType>(METASOUND_GET_PARAM_NAME(InType), InParams.OperatorSettings);
187 Возвращает MakeUnique<FWaveShaperOperator>(InParams.OperatorSettings, AudioIn, InAmount, InBias, OutGain, InType)
```

<a id="sym-692882"></a>

## Metasound::FFileWriteError::~FFileWriteError

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 38 · prototype

```
Metasound::FFileWriteError::~FFileWriteError()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692883"></a>

## Metasound::FFileWriteError::FFileWriteError

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 40 · function

```
Metasound::FFileWriteError::FFileWriteError(const FNode & InNode,const FString & InFilename)
```

Передаёт управление AddNode с аргументами InNode. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 40–48

```
47 Вызывает AddNode(InNode)
```

<a id="sym-692884"></a>

## Metasound::WaveWriterOperatorPrivate::GetNameCache

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 55 · function

```
TSharedPtr<FNumberedFileCache> Metasound::WaveWriterOperatorPrivate::GetNameCache()
```

AST · строки 55–64

```
57 Объявляет — static const TCHAR* WaveExt = TEXT(".wav");
60 Объявляет — static TSharedPtr<FNumberedFileCache> NumberedFileCacheSP = MakeShared<FNumberedFileCache>( *FPaths::AudioCaptureDir(), WaveExt, IFileManager::Get());
63 Возвращает NumberedFileCacheSP
```

<a id="sym-692885"></a>

## Metasound::WaveWriterOperatorPrivate::GetDefaultFileName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 66 · function

```
const FString Metasound::WaveWriterOperatorPrivate::GetDefaultFileName()
```

AST · строки 66–70

```
68 Объявляет — static const FString DefaultFileName = TEXT("Output");
69 Возвращает DefaultFileName
```

<a id="sym-692886"></a>

## Metasound::TWaveWriterOperator::TWaveWriterOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 80 · function

```
Metasound::TWaveWriterOperator::TWaveWriterOperator(const FOperatorSettings & InSettings,TArray<FAudioBufferReadRef> && InAudioBuffers,FBoolReadRef && InEnabled,const TSharedPtr<FNumberedFileCache,ESPMode::ThreadSafe> & InNumberedFileCache,FStringReadRef && InFilenamePrefix)
```

AST · строки 80–99

```
81 Инициализирует — : AudioInputs{ MoveTemp(InAudioBuffers) } , Enabled{ MoveTemp(InEnabled) } , NumberedFileCacheSP{ InNumberedFileCache } , FileNamePrefix{ MoveTemp(InFilenamePrefix) } , SampleRate{ InSettings.GetSampleRate() }
87 Вызывает check(AudioInputs.Num() == NumInputChannels)
90 Если (NumInputChannels > 1)
92   Вызывает InterleaveBuffer.SetNum(InSettings.GetNumFramesPerBlock() * NumInputChannels)
93   Вызывает AudioInputBufferPtrs.SetNum(NumInputChannels)
94   Цикл — for (int32 i = 0; i < NumInputChannels; ++i)
96     Записывает в AudioInputBufferPtrs[i] значение AudioInputs[i]->GetData()
```

<a id="sym-692887"></a>

## Metasound::TWaveWriterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 102 · function

```
void Metasound::TWaveWriterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 102–112

```
104 Цикл — for (int32 i = 0; i < NumInputChannels; ++i)
106   Вызывает InOutVertexData.BindReadVertex(GetAudioInputName(i), AudioInputs[i])
109 Объявляет — using namespace WaveWriterVertexNames;
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InEnabledPin), Enabled)
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InFilenamePrefixPin), FileNamePrefix)
```

<a id="sym-692888"></a>

## Metasound::TWaveWriterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 114 · function

```
void Metasound::TWaveWriterOperator::BindOutputs(FOutputVertexInterfaceData &)
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-692889"></a>

## Metasound::TWaveWriterOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 118 · function

```
const FVertexInterface & Metasound::TWaveWriterOperator::DeclareVertexInterface()
```

Границы Ctags · строки 118–153

```
120 Объявляет — auto CreateDefaultInterface = []()-> FVertexInterface { using namespace WaveWriterOperatorPrivate; using namespace WaveWriterVertexNames; // inputs FInputVertexInterface InputInterface( TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(InFilenamePrefixPin), GetDefaultFileName()), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InEnabledPin), true) ); // For backwards compatibility with previous (mono) node, in the case of 1 channels, just provide the old interface. for (int32 InputIndex = 0; InputIndex < NumInputChannels; ++InputIndex) { #if WITH_EDITOR const FDataVertexMetadata AudioInputMetadata { GetAudioInputDescription(InputIndex) // description , GetAudioInputDisplayName(InputIndex) // display name }; #else const FDataVertexMetadata AudioInputMetadata; #endif //WITH_EDITOR InputInterface.Add(TInputDataVertex<FAudioBuffer>(GetAudioInputName(InputIndex), AudioInputMetadata)); } FOutputVertexInterface OutputInterface; return FVertexInterface(InputInterface, OutputInterface); };
151 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
152 Возвращает DefaultInterface
```

<a id="sym-692890"></a>

## Metasound::TWaveWriterOperator::DeclareVertexInterface::__anon0974f3120102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 121 · function

```
FVertexInterface Metasound::TWaveWriterOperator::DeclareVertexInterface::__anon0974f3120102()
```

Лямбда AST · строки 121–149

```
120 Захват лямбды — []
122 Объявляет — using namespace WaveWriterOperatorPrivate;
123 Объявляет — using namespace WaveWriterVertexNames;
126 Объявляет — FInputVertexInterface InputInterface( TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(InFilenamePrefixPin), GetDefaultFileName()), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InEnabledPin), true) );
133 Цикл — for (int32 InputIndex = 0; InputIndex < NumInputChannels; ++InputIndex)
135   Ветка препроцессора — #if WITH_EDITOR
136     Объявляет — const FDataVertexMetadata AudioInputMetadata { GetAudioInputDescription(InputIndex) // description , GetAudioInputDisplayName(InputIndex) // display name };
141     Ветка препроцессора — #else
142       Объявляет — const FDataVertexMetadata AudioInputMetadata;
144   Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(GetAudioInputName(InputIndex), AudioInputMetadata))
146 Объявляет — FOutputVertexInterface OutputInterface;
148 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-692891"></a>

## Metasound::TWaveWriterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 155 · function

```
const FNodeClassMetadata & Metasound::TWaveWriterOperator::GetNodeInfo()
```

Границы Ctags · строки 155–194

```
158 Объявляет — auto CreateNodeClassMetadataMono = []() -> FNodeClassMetadata { // For backwards compatibility with previous (mono) WaveWriters keep the node name the same. FName OperatorName = TEXT("WaveWriter"); FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_WaveWriterNodeMonoDisplayName", "Wave Writer (1-channel, Mono)"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_WaveWriterNodeMonoDescription", "Write a mono audio signal to disk"); FVertexInterface NodeInterface = DeclareVertexInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
170 Объявляет — auto CreateNodeClassMetadataStereo = []() -> FNodeClassMetadata { FName OperatorName = TEXT("Wave Writer (Stereo)"); FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_WaveWriterNodeStereoDisplayName", "Wave Writer (2-channel, Stereo)"); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_WaveWriterNodeStereoDescription", "Write a stereo audio signal to disk"); FVertexInterface NodeInterface = DeclareVertexInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
181 Объявляет — auto CreateNodeClassMetadataMultiChan = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Wave Writer (%d-Channel)"), NumInputChannels); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("Metasound_WaveWriterNodeMultiChannelDisplayName", "Wave Writer ({0}-channel)", NumInputChannels); const FText NodeDescription = METASOUND_LOCTEXT("Metasound_WaveWriterNodeMultiDescription", "Write a multi-channel audio signal to disk"); FVertexInterface NodeInterface = DeclareVertexInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
191 Объявляет — static const FNodeClassMetadata Metadata = (NumInputChannels == 1) ? CreateNodeClassMetadataMono() : (NumInputChannels == 2) ? CreateNodeClassMetadataStereo() : CreateNodeClassMetadataMultiChan();
193 Возвращает Metadata
```

<a id="sym-692892"></a>

## Metasound::TWaveWriterOperator::GetNodeInfo::__anon0974f3120202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 159 · function

```
FNodeClassMetadata Metasound::TWaveWriterOperator::GetNodeInfo::__anon0974f3120202()
```

Лямбда AST · строки 159–167

```
158 Захват лямбды — []
161 Объявляет — FName OperatorName = TEXT("WaveWriter");
162 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_WaveWriterNodeMonoDisplayName", "Wave Writer (1-channel, Mono)");
163 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_WaveWriterNodeMonoDescription", "Write a mono audio signal to disk");
164 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
166 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692893"></a>

## Metasound::TWaveWriterOperator::GetNodeInfo::__anon0974f3120302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 171 · function

```
FNodeClassMetadata Metasound::TWaveWriterOperator::GetNodeInfo::__anon0974f3120302()
```

Лямбда AST · строки 171–178

```
170 Захват лямбды — []
172 Объявляет — FName OperatorName = TEXT("Wave Writer (Stereo)");
173 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT("Metasound_WaveWriterNodeStereoDisplayName", "Wave Writer (2-channel, Stereo)");
174 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_WaveWriterNodeStereoDescription", "Write a stereo audio signal to disk");
175 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
177 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692894"></a>

## Metasound::TWaveWriterOperator::GetNodeInfo::__anon0974f3120402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 182 · function

```
FNodeClassMetadata Metasound::TWaveWriterOperator::GetNodeInfo::__anon0974f3120402()
```

Лямбда AST · строки 182–189

```
181 Захват лямбды — []
183 Объявляет — FName OperatorName = *FString::Printf(TEXT("Wave Writer (%d-Channel)"), NumInputChannels);
184 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("Metasound_WaveWriterNodeMultiChannelDisplayName", "Wave Writer ({0}-channel)", NumInputChannels);
185 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("Metasound_WaveWriterNodeMultiDescription", "Write a multi-channel audio signal to disk");
186 Объявляет — FVertexInterface NodeInterface = DeclareVertexInterface();
188 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-692895"></a>

## Metasound::TWaveWriterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 196 · prototype

```
TUniquePtr<IOperator> Metasound::TWaveWriterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Реализация для этой записи пока не установлена.

<a id="sym-692896"></a>

## Metasound::TWaveWriterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 198 · function

```
void Metasound::TWaveWriterOperator::Execute()
```

AST · строки 198–225

```
201 Если (!bIsEnabled && *Enabled)
203   Вызывает Enable()
206 Иначе
206   Если (bIsEnabled && !*Enabled)
208     Вызывает Disable()
212 Если (Writer && *Enabled)
215   Если (NumInputChannels > 1)
217     Вызывает InterleaveChannels(AudioInputBufferPtrs.GetData(), NumInputChannels, AudioInputs[0]->Num(), InterleaveBuffer.GetData())
218     Вызывает Writer->Write(MakeArrayView(InterleaveBuffer.GetData(), InterleaveBuffer.Num()))
220   Иначе
220     Если (NumInputChannels == 1)
222       Вызывает Writer->Write(MakeArrayView(AudioInputs[0]->GetData(), AudioInputs[0]->Num()))
```

<a id="sym-692897"></a>

## Metasound::TWaveWriterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 227 · function

```
void Metasound::TWaveWriterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 227–233

```
229 Если (bIsEnabled)
231   Вызывает Disable()
```

<a id="sym-692898"></a>

## Metasound::TWaveWriterOperator::GetAudioInputName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 236 · function

```
const FVertexName Metasound::TWaveWriterOperator::GetAudioInputName(int32 InInputIndex)
```

AST · строки 236–250

```
238 Если (NumInputChannels == 1)
241   Объявляет — static const FName AudioInputPinName = TEXT("In");
242   Возвращает AudioInputPinName
244 Иначе
244   Если (NumInputChannels == 2)
246     Возвращает *FString::Printf(TEXT("In %d %s"), InInputIndex, (InInputIndex == 0) ? TEXT("L") : TEXT("R"))
249 Возвращает *FString::Printf(TEXT("In %d"), InInputIndex)
```

<a id="sym-692899"></a>

## Metasound::TWaveWriterOperator::GetAudioInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 253 · function

```
const FText Metasound::TWaveWriterOperator::GetAudioInputDisplayName(int32 InInputIndex)
```

AST · строки 253–273

```
255 Если (NumInputChannels == 1)
258   Объявляет — static const FText AudioInputPinName = METASOUND_LOCTEXT("AudioInputPinNameIn", "In");
259   Возвращает AudioInputPinName
261 Иначе
261   Если (NumInputChannels == 2)
263     Если (InInputIndex == 0)
265       Возвращает METASOUND_LOCTEXT_FORMAT("AudioInputIn2ChannelNameL", "In {0} L", InInputIndex)
267     Иначе
269       Возвращает METASOUND_LOCTEXT_FORMAT("AudioInputIn2ChannelNameR", "In {0} R", InInputIndex)
272 Возвращает METASOUND_LOCTEXT_FORMAT("AudioInputInChannelName", "In {0}", InInputIndex)
```

<a id="sym-692900"></a>

## Metasound::TWaveWriterOperator::GetAudioInputDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 275 · function

```
const FText Metasound::TWaveWriterOperator::GetAudioInputDescription(int32 InputIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "WaveWriterAudioInputDescription", "Audio Input #: {0}", InputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает METASOUND_LOCTEXT_FORMAT("WaveWriterAudioInputDescription", "Audio Input #: {0}", InputIndex)
```

<a id="sym-692901"></a>

## Metasound::TWaveWriterOperator::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 281 · function

```
FNodeClassMetadata Metasound::TWaveWriterOperator::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 281–298

```
283 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, InOperatorName, StandardNodes::AudioVariant }, 1, // Major Version 1, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Io }, { METASOUND_LOCTEXT("Metasound_AudioMixerKeyword", "Writer") }, FNodeDisplayStyle{} };
297 Возвращает Metadata
```

<a id="sym-692902"></a>

## Metasound::TWaveWriterOperator::InterleaveChannels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 301 · function

```
void Metasound::TWaveWriterOperator::InterleaveChannels(const float * RESTRICT InMonoChannelsToInterleave[],const int32 InNumChannelsToInterleave,const int32 NumSamplesPerChannel,float * RESTRICT OutInterleavedBuffer)
```

AST · строки 301–310

```
303 Цикл — for (int32 Sample = 0; Sample < NumSamplesPerChannel; ++Sample)
305   Цикл — for (int32 Channel = 0; Channel < InNumChannelsToInterleave; ++Channel)
307     Записывает в *OutInterleavedBuffer++ значение InMonoChannelsToInterleave[Channel][Sample]
```

<a id="sym-692903"></a>

## Metasound::TWaveWriterOperator::Enable

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 312 · function

```
void Metasound::TWaveWriterOperator::Enable()
```

AST · строки 312–324

```
314 Если (ensure(!bIsEnabled))
316   Записывает в bIsEnabled значение true
317   Объявляет — FString Filename = NumberedFileCacheSP->GenerateNextNumberedFilename(*FileNamePrefix);
318   Объявляет — TUniquePtr<FArchive> Stream{ IFileManager::Get().CreateFileWriter(*Filename, IO_WRITE) };
319   Если (Stream.IsValid())
321     Записывает в Writer значение MakeUnique<Audio::FSimpleWaveWriter>(MoveTemp(Stream), SampleRate, NumInputChannels, true)
```

<a id="sym-692904"></a>

## Metasound::TWaveWriterOperator::Disable

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 325 · function

```
void Metasound::TWaveWriterOperator::Disable()
```

AST · строки 325–332

```
327 Если (ensure(bIsEnabled))
329   Записывает в bIsEnabled значение false
330   Вызывает Writer.Reset()
```

<a id="sym-692905"></a>

## Metasound::TWaveWriterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Private/MetasoundWaveWriterNode.cpp, строка 346 · function

```
TUniquePtr<Metasound::IOperator> Metasound::TWaveWriterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 346–380

```
348 Объявляет — using namespace WaveWriterOperatorPrivate;
349 Объявляет — using namespace WaveWriterVertexNames;
351 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
352 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
354 Объявляет — int32 NumConnectedAudioPins = 0;
355 Объявляет — TArray<FAudioBufferReadRef> InputBuffers;
356 Цикл — for (int32 i = 0; i < NumInputChannels; ++i)
358   Объявляет — const FVertexName PinName = GetAudioInputName(i);
359   Если (InputData.IsVertexBound(PinName))
361     Операция — NumConnectedAudioPins++
363   Вызывает InputBuffers.Add(InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(PinName, InParams.OperatorSettings))
367 Если (NumConnectedAudioPins > 0)
369   Возвращает MakeUnique<TWaveWriterOperator>( Settings, MoveTemp(InputBuffers), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InEnabledPin), Settings), GetNameCache(), InputData.GetOrCreateDefaultDataReadReference<FString>(METASOUND_GET_PARAM_NAME(InFilenamePrefixPin), Settings) )
379 Возвращает MakeUnique<FNoOpOperator>()
```

<a id="sym-692906"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 26 · prototype

```
UE_API Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat()
```

[Разбор связанной реализации](symbols-0692.md#sym-691424)

<a id="sym-692907"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 33 · prototype

```
UE_API Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(int32 InNumFrames,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0692.md#sym-691425)

Комментарий исходника

```
FMultichannelAudioFormat Constructor.

@param InNumFrames - The number of frames per an audio buffer.
@param InNumChannels - The number of audio channels.
```

<a id="sym-692908"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 41 · prototype

```
UE_API Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(const FOperatorSettings & InSettings,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0692.md#sym-691426)

Комментарий исходника

```
FMultichannelAudioFormat Constructor used by the metasound frontend.

@param InSettings - Operator Settings passed in on construction.
@param InNumChannels - initial number of audio channels.
```

<a id="sym-692909"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 50 · prototype

```
UE_API Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(TArrayView<const FAudioBufferWriteRef> InWriteRefs)
```

[Разбор связанной реализации](symbols-0692.md#sym-691427)

Комментарий исходника

```
FMultichannelAudioFormat Constructor.

This constructor accepts an array of writable audio buffer references. Each 
buffer in the array must contain equal number of frames. 

@param InWriteRefs - An array of writable audio buffer references.
```

<a id="sym-692910"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 53 · prototype

```
Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(const FMultichannelAudioFormat & InOther)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692911"></a>

## Metasound::FMultichannelAudioFormat::operator =

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 59 · prototype

```
FMultichannelAudioFormat & Metasound::FMultichannelAudioFormat::operator =(const FMultichannelAudioFormat & Other)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-692912"></a>

## Metasound::FMultichannelAudioFormat::GetNumChannels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 65 · function

```
int32 Metasound::FMultichannelAudioFormat::GetNumChannels() const
```

AST · строки 65–65

```
65 Возвращает NumChannels
```

<a id="sym-692913"></a>

## Metasound::FMultichannelAudioFormat::GetMaxNumChannels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 68 · function

```
int32 Metasound::FMultichannelAudioFormat::GetMaxNumChannels() const
```

AST · строки 68–68

```
68 Возвращает NumChannels
```

<a id="sym-692914"></a>

## Metasound::FMultichannelAudioFormat::GetBuffers

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 74 · function

```
const TArrayView<const FAudioBufferReadRef> Metasound::FMultichannelAudioFormat::GetBuffers() const
```

AST · строки 74–74

```
74 Возвращает ReadableBuffers
```

<a id="sym-692915"></a>

## Metasound::FMultichannelAudioFormat::GetBuffers

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 80 · function

```
const TArrayView<const FAudioBufferWriteRef> Metasound::FMultichannelAudioFormat::GetBuffers()
```

AST · строки 80–80

```
80 Возвращает WritableBuffers
```

<a id="sym-692916"></a>

## Metasound::FMultichannelAudioFormat::GetStorage

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 86 · function

```
const TArray<FAudioBufferReadRef> & Metasound::FMultichannelAudioFormat::GetStorage() const
```

Границы Ctags · строки 86–86

```
86 Возвращает ReadableBufferStorage
```

<a id="sym-692917"></a>

## Metasound::FMultichannelAudioFormat::GetStorage

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 92 · function

```
const TArray<FAudioBufferWriteRef> & Metasound::FMultichannelAudioFormat::GetStorage()
```

Границы Ctags · строки 92–92

```
92 Возвращает WritableBufferStorage
```

<a id="sym-692918"></a>

## Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 106 · prototype

```
UE_API Metasound::FMultichannelAudioFormat::FMultichannelAudioFormat(TArrayView<const FAudioBufferReadRef> InReadRefs)
```

[Разбор связанной реализации](symbols-0692.md#sym-691428)

Комментарий исходника

```
Construct a FMultichannelAudioFormat with an array of readable buffers.

This constructor should only be used when it can be assured that the constructed object
will not provide writable access to the passed in audio buffers.
```

<a id="sym-692919"></a>

## Metasound::TStaticChannelAudioFormat::TStaticChannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 137 · function

```
Metasound::TStaticChannelAudioFormat::TStaticChannelAudioFormat(int32 InNumFrames)
```

AST · строки 137–154

```
139 Операция — static_assert(NumChannels > 0, "NumChannels must be greater than zero");
141 Записывает в InNumFrames значение FMath::Max(InNumFrames, 0)
143 Цикл — for (int32 i = 0; i < NumChannels; i++)
145   Объявляет — FAudioBufferWriteRef Audio = FAudioBufferWriteRef::CreateNew(InNumFrames);
146   Вызывает Audio->Zero()
148   Вызывает WritableBufferStorage.Add(Audio)
149   Вызывает ReadableBufferStorage.Add(Audio)
152 Записывает в WritableBuffers значение WritableBufferStorage
153 Записывает в ReadableBuffers значение ReadableBufferStorage
```

<a id="sym-692920"></a>

## Metasound::TStaticChannelAudioFormat::TStaticChannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 156 · function

```
Metasound::TStaticChannelAudioFormat::TStaticChannelAudioFormat(const FOperatorSettings & InOperatorSettings)
```

AST · строки 156–159

```
157 Инициализирует — : TStaticChannelAudioFormat(InOperatorSettings.GetNumFramesPerBlock())
158 Пустое тело функции.
```

<a id="sym-692921"></a>

## Metasound::TStaticChannelAudioFormat::GetNumChannels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 163 · function

```
int32 Metasound::TStaticChannelAudioFormat::GetNumChannels() const
```

AST · строки 163–166

```
165 Возвращает NumChannels
```

<a id="sym-692922"></a>

## Metasound::TStaticChannelAudioFormat::GetMaxNumChannels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 169 · function

```
int32 Metasound::TStaticChannelAudioFormat::GetMaxNumChannels() const
```

AST · строки 169–169

```
169 Возвращает NumChannels
```

<a id="sym-692923"></a>

## Metasound::TStaticChannelAudioFormat::GetBuffer

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 173 · function

```
FAudioBufferReadRef Metasound::TStaticChannelAudioFormat::GetBuffer() const
```

AST · строки 173–179

```
175 Операция — static_assert(ChannelIndex >= 0, "Index must be within range of channels");
176 Операция — static_assert(ChannelIndex < NumChannels, "Index must be within range of channels");
178 Возвращает ReadableBuffers.GetData()[ChannelIndex]
```

<a id="sym-692924"></a>

## Metasound::TStaticChannelAudioFormat::GetBuffer

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 183 · function

```
FAudioBufferWriteRef Metasound::TStaticChannelAudioFormat::GetBuffer()
```

AST · строки 183–189

```
185 Операция — static_assert(ChannelIndex >= 0, "Index must be within range of channels");
186 Операция — static_assert(ChannelIndex < NumChannels, "Index must be within range of channels");
188 Возвращает WritableBuffers.GetData()[ChannelIndex]
```

<a id="sym-692925"></a>

## Metasound::TStaticChannelAudioFormat::GetBuffers

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 195 · function

```
const TArrayView<FAudioBufferReadRef> Metasound::TStaticChannelAudioFormat::GetBuffers() const
```

AST · строки 195–198

```
197 Возвращает ReadableBuffers
```

<a id="sym-692926"></a>

## Metasound::TStaticChannelAudioFormat::GetBuffers

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 204 · function

```
const TArrayView<FAudioBufferWriteRef> Metasound::TStaticChannelAudioFormat::GetBuffers()
```

AST · строки 204–207

```
206 Возвращает WritableBuffers
```

<a id="sym-692927"></a>

## Metasound::TStaticChannelAudioFormat::GetStorage

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 213 · function

```
const TArray<FAudioBufferReadRef> Metasound::TStaticChannelAudioFormat::GetStorage() const
```

AST · строки 213–216

```
215 Возвращает ReadableBufferStorage
```

<a id="sym-692928"></a>

## Metasound::TStaticChannelAudioFormat::GetStorage

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 222 · function

```
const TArray<FAudioBufferWriteRef> Metasound::TStaticChannelAudioFormat::GetStorage()
```

AST · строки 222–225

```
224 Возвращает WritableBufferStorage
```

<a id="sym-692929"></a>

## Metasound::TStaticChannelAudioFormat::TStaticChannelAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 230 · function

```
Metasound::TStaticChannelAudioFormat::TStaticChannelAudioFormat(const FAudioBufferWriteRef (& InBuffers)[NumChannels])
```

AST · строки 230–248

```
232 Объявляет — int32 NumFrames = 0;
233 Если (NumChannels > 0)
235   Записывает в NumFrames значение InBuffers[0]->Num()
238 Цикл — for (int32 i = 0; i < NumChannels; i++)
240   Вызывает checkf(NumFrames == InBuffers[i]->Num(), TEXT("All buffers must have same number of frames (%d != %d)"), NumFrames, InBuffers[i]->Num())
242   Вызывает WritableBufferStorage.Add(InBuffers[i])
243   Вызывает ReadableBufferStorage.Add(InBuffers[i])
246 Записывает в WritableBuffers значение WritableBufferStorage
247 Записывает в ReadableBuffers значение ReadableBufferStorage
```

<a id="sym-692930"></a>

## Metasound::FMonoAudioFormat::FMonoAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 277 · function

```
Metasound::FMonoAudioFormat::FMonoAudioFormat(const FAudioBufferWriteRef & InAudio)
```

AST · строки 277–280

```
278 Инициализирует — : Super({InAudio})
279 Пустое тело функции.
```

<a id="sym-692931"></a>

## Metasound::FMonoAudioFormat::GetCenter

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 283 · function

```
FAudioBufferWriteRef Metasound::FMonoAudioFormat::GetCenter()
```

AST · строки 283–283

```
283 Возвращает GetBuffer<0>()
```

<a id="sym-692932"></a>

## Metasound::FMonoAudioFormat::GetCenter

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 286 · function

```
FAudioBufferReadRef Metasound::FMonoAudioFormat::GetCenter() const
```

AST · строки 286–286

```
286 Возвращает GetBuffer<0>()
```

<a id="sym-692933"></a>

## Metasound::FStereoAudioFormat::FStereoAudioFormat

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 311 · function

```
Metasound::FStereoAudioFormat::FStereoAudioFormat(const FAudioBufferWriteRef & InLeftAudio,const FAudioBufferWriteRef & InRightAudio)
```

AST · строки 311–314

```
312 Инициализирует — : Super({InLeftAudio, InRightAudio})
313 Пустое тело функции.
```

<a id="sym-692934"></a>

## Metasound::FStereoAudioFormat::GetLeft

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 317 · function

```
FAudioBufferWriteRef Metasound::FStereoAudioFormat::GetLeft()
```

AST · строки 317–317

```
317 Возвращает GetBuffer<0>()
```

<a id="sym-692935"></a>

## Metasound::FStereoAudioFormat::GetLeft

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 320 · function

```
FAudioBufferReadRef Metasound::FStereoAudioFormat::GetLeft() const
```

AST · строки 320–320

```
320 Возвращает GetBuffer<0>()
```

<a id="sym-692936"></a>

## Metasound::FStereoAudioFormat::GetRight

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 323 · function

```
FAudioBufferWriteRef Metasound::FStereoAudioFormat::GetRight()
```

AST · строки 323–323

```
323 Возвращает GetBuffer<1>()
```

<a id="sym-692937"></a>

## Metasound::FStereoAudioFormat::GetRight

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundAudioFormats.h, строка 326 · function

```
FAudioBufferReadRef Metasound::FStereoAudioFormat::GetRight() const
```

AST · строки 326–326

```
326 Возвращает GetBuffer<1>()
```

<a id="sym-692938"></a>

## Metasound::FBPMToSecondsNode::FBPMToSecondsNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundBPMToSecondsNode.h, строка 22 · prototype

```
UE_API Metasound::FBPMToSecondsNode::FBPMToSecondsNode(const FNodeInitData & InitData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691494)

Комментарий исходника

```
Constructor used by the Metasound Frontend.
```

<a id="sym-692939"></a>

## Metasound::FBPMToSecondsNode::FBPMToSecondsNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundBPMToSecondsNode.h, строка 24 · prototype

```
UE_API Metasound::FBPMToSecondsNode::FBPMToSecondsNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

[Разбор связанной реализации](symbols-0692.md#sym-691495)

<a id="sym-692940"></a>

## Metasound::FBPMToSecondsNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundBPMToSecondsNode.h, строка 26 · prototype

```
UE_API FNodeClassMetadata Metasound::FBPMToSecondsNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0692.md#sym-691496)

<a id="sym-692941"></a>

## Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundEnvelopeFollowerNode.h, строка 22 · prototype

```
UE_API Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode(const FNodeInitData & InitData)
```

[Разбор связанной реализации](symbols-0692.md#sym-691807)

Комментарий исходника

```
Constructor used by the Metasound Frontend.
```

<a id="sym-692942"></a>

## Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundEnvelopeFollowerNode.h, строка 24 · prototype

```
UE_API Metasound::FEnvelopeFollowerNode::FEnvelopeFollowerNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

[Разбор связанной реализации](symbols-0692.md#sym-691808)

<a id="sym-692943"></a>

## Metasound::FEnvelopeFollowerNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundEnvelopeFollowerNode.h, строка 26 · prototype

```
UE_API FNodeClassMetadata Metasound::FEnvelopeFollowerNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0692.md#sym-691809)

<a id="sym-692944"></a>

## Metasound::FGain::FGain

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 30 · function

```
Metasound::FGain::FGain()
```

AST · строки 30–33

```
31 Инициализирует — : LinearGain(DefaultGain)
32 Пустое тело функции.
```

<a id="sym-692945"></a>

## Metasound::FGain::FGain

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 42 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Metasound::FGain::FGain(float InValue,EGainRepresentation InRep)
```

AST · строки 42–57

```
43 Инициализирует — : LinearGain(DefaultGain)
45 Выбор ветви — switch (InRep)
47   Ветка EGainRepresentation::Decibels
48     Вызывает SetDecibels(InValue)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EGainRepresentation::Linear
51     Вызывает SetLinear(InValue)
52     Выходит из ближайшего цикла или switch — break;
53   Ветка default
54     Вызывает checkNoEntry()
55     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-692946"></a>

## Metasound::FGain::FGain

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 62 · function

```
Metasound::FGain::FGain(float InValue)
```

AST · строки 62–64

```
63 Инициализирует — : FGain(InValue, EGainRepresentation::Linear)
64 Пустое тело функции.
```

<a id="sym-692947"></a>

## Metasound::FGain::operator float

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 68 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS Metasound::FGain::operator float() const
```

Границы Ctags · строки 68–71

```
70 Возвращает LinearGain
```

<a id="sym-692948"></a>

## Metasound::FGain::operator +=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 73 · function

```
FGain & Metasound::FGain::operator +=(const FGain & InOther)
```

Границы Ctags · строки 73–77

```
75 Обновляет LinearGain операцией += с InOther.GetLinear()
76 Возвращает *this
```

<a id="sym-692949"></a>

## Metasound::FGain::operator -=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 79 · function

```
FGain & Metasound::FGain::operator -=(const FGain & InOther)
```

Границы Ctags · строки 79–83

```
81 Обновляет LinearGain операцией -= с InOther.GetLinear()
82 Возвращает *this
```

<a id="sym-692950"></a>

## Metasound::FGain::operator *=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 85 · function

```
FGain & Metasound::FGain::operator *=(const FGain & InOther)
```

Границы Ctags · строки 85–89

```
87 Обновляет LinearGain операцией *= с InOther.GetLinear()
88 Возвращает *this
```

<a id="sym-692951"></a>

## Metasound::FGain::operator /=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 91 · function

```
FGain & Metasound::FGain::operator /=(const FGain & InOther)
```

Границы Ctags · строки 91–95

```
93 Обновляет LinearGain операцией /= с InOther.GetLinear()
94 Возвращает *this
```

<a id="sym-692952"></a>

## Metasound::FGain::SetDecibels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 98 · function

```
void Metasound::FGain::SetDecibels(float InDecibels)
```

AST · строки 98–101

```
100 Записывает в LinearGain значение Audio::ConvertToLinear(InDecibels)
```

<a id="sym-692953"></a>

## Metasound::FGain::GetDecibels

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 104 · function

```
float Metasound::FGain::GetDecibels() const
```

Возвращает результат Audio::ConvertToLinear с аргументами LinearGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Audio::ConvertToLinear(LinearGain)
```

<a id="sym-692954"></a>

## Metasound::FGain::SetLinear

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 110 · function

```
void Metasound::FGain::SetLinear(float InLinearScale)
```

Выполняет присваивание LinearGain из InLinearScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в LinearGain значение InLinearScale
```

<a id="sym-692955"></a>

## Metasound::FGain::GetLinear

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundGain.h, строка 116 · function

```
float Metasound::FGain::GetLinear() const
```

AST · строки 116–119

```
118 Возвращает LinearGain
```

<a id="sym-692956"></a>

## Metasound::FNoiseNode::FNoiseNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundNoiseGenerator.h, строка 16 · prototype

```
UE_API Metasound::FNoiseNode::FNoiseNode(const FVertexName & InName,const FGuid & InInstanceID,int32 InDefaultSeed)
```

[Разбор связанной реализации](symbols-0693.md#sym-692254)

<a id="sym-692957"></a>

## Metasound::FNoiseNode::FNoiseNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundNoiseGenerator.h, строка 17 · prototype

```
UE_API Metasound::FNoiseNode::FNoiseNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692255)

<a id="sym-692958"></a>

## Metasound::FNoiseNode::FNoiseNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundNoiseGenerator.h, строка 18 · prototype

```
UE_API Metasound::FNoiseNode::FNoiseNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692256)

<a id="sym-692959"></a>

## Metasound::FNoiseNode::GetDefaultSeed

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundNoiseGenerator.h, строка 21 · function

```
int32 Metasound::FNoiseNode::GetDefaultSeed() const
```

AST · строки 21–21

```
21 Возвращает INDEX_NONE
```

<a id="sym-692960"></a>

## Metasound::FNoiseNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundNoiseGenerator.h, строка 23 · prototype

```
UE_API FNodeClassMetadata Metasound::FNoiseNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692257)

<a id="sym-692961"></a>

## Metasound::FOscilatorNodeBase::FOscilatorNodeBase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 25 · prototype

```
UE_API Metasound::FOscilatorNodeBase::FOscilatorNodeBase(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FNodeClassMetadata & InInfo,const TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> & InFactory,float InDefaultFrequency,float InDefaultGlideTime,bool bInDefaultEnablement)
```

[Разбор связанной реализации](symbols-0693.md#sym-692275)

<a id="sym-692962"></a>

## Metasound::FOscilatorNodeBase::FOscilatorNodeBase

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 26 · prototype

```
UE_API Metasound::FOscilatorNodeBase::FOscilatorNodeBase(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata,TSharedRef<IOperatorFactory> InFactory)
```

[Разбор связанной реализации](symbols-0693.md#sym-692276)

<a id="sym-692963"></a>

## Metasound::FOscilatorNodeBase::GetDefaultPhaseOffset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 29 · function

```
float Metasound::FOscilatorNodeBase::GetDefaultPhaseOffset() const
```

AST · строки 29–32

```
31 Возвращает DefaultPhaseOffset
```

<a id="sym-692964"></a>

## Metasound::FOscilatorNodeBase::GetDefaultFrequency

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 35 · function

```
float Metasound::FOscilatorNodeBase::GetDefaultFrequency() const
```

AST · строки 35–38

```
37 Возвращает DefaultFrequency
```

<a id="sym-692965"></a>

## Metasound::FOscilatorNodeBase::GetDefaultGlideFactor

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 41 · function

```
float Metasound::FOscilatorNodeBase::GetDefaultGlideFactor() const
```

AST · строки 41–44

```
43 Возвращает DefaultGlideFactor
```

<a id="sym-692966"></a>

## Metasound::FOscilatorNodeBase::GetDefaultEnablement

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 47 · function

```
bool Metasound::FOscilatorNodeBase::GetDefaultEnablement() const
```

AST · строки 47–50

```
49 Возвращает bDefaultEnablement
```

<a id="sym-692967"></a>

## Metasound::FOscilatorNodeBase::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 52 · function

```
FOperatorFactorySharedRef Metasound::FOscilatorNodeBase::GetDefaultOperatorFactory() const
```

AST · строки 52–55

```
54 Возвращает Factory
```

<a id="sym-692968"></a>

## Metasound::FSineOscilatorNode::FSineOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 73 · prototype

```
UE_API Metasound::FSineOscilatorNode::FSineOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefautlGlideTime,bool bInDefaultEnablement)
```

[Разбор связанной реализации](symbols-0693.md#sym-692283)

<a id="sym-692969"></a>

## Metasound::FSineOscilatorNode::FSineOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 75 · prototype

```
UE_API Metasound::FSineOscilatorNode::FSineOscilatorNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692284)

<a id="sym-692970"></a>

## Metasound::FSineOscilatorNode::FSineOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 76 · prototype

```
UE_API Metasound::FSineOscilatorNode::FSineOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692285)

<a id="sym-692971"></a>

## Metasound::FSineOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 78 · prototype

```
UE_API FNodeClassMetadata Metasound::FSineOscilatorNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692286)

<a id="sym-692972"></a>

## Metasound::FSawOscilatorNode::FSawOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 86 · prototype

```
UE_API Metasound::FSawOscilatorNode::FSawOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefautlGlideTime,bool bInDefaultEnablement)
```

[Разбор связанной реализации](symbols-0693.md#sym-692295)

<a id="sym-692973"></a>

## Metasound::FSawOscilatorNode::FSawOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 88 · prototype

```
UE_API Metasound::FSawOscilatorNode::FSawOscilatorNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692296)

<a id="sym-692974"></a>

## Metasound::FSawOscilatorNode::FSawOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 89 · prototype

```
UE_API Metasound::FSawOscilatorNode::FSawOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692297)

<a id="sym-692975"></a>

## Metasound::FSawOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 91 · prototype

```
UE_API FNodeClassMetadata Metasound::FSawOscilatorNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692298)

<a id="sym-692976"></a>

## Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 99 · prototype

```
UE_API Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefautlGlideTime,bool bInDefaultEnablement)
```

[Разбор связанной реализации](symbols-0693.md#sym-692322)

<a id="sym-692977"></a>

## Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 100 · prototype

```
UE_API Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692323)

<a id="sym-692978"></a>

## Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 101 · prototype

```
UE_API Metasound::FTriangleOscilatorNode::FTriangleOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692324)

<a id="sym-692979"></a>

## Metasound::FTriangleOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 103 · prototype

```
UE_API FNodeClassMetadata Metasound::FTriangleOscilatorNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692325)

<a id="sym-692980"></a>

## Metasound::FSquareOscilatorNode::FSquareOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 111 · prototype

```
UE_API Metasound::FSquareOscilatorNode::FSquareOscilatorNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,float InDefaultFrequency,float InDefautlGlideTime,bool bInDefaultEnablement)
```

[Разбор связанной реализации](symbols-0693.md#sym-692312)

<a id="sym-692981"></a>

## Metasound::FSquareOscilatorNode::FSquareOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 112 · prototype

```
UE_API Metasound::FSquareOscilatorNode::FSquareOscilatorNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692313)

<a id="sym-692982"></a>

## Metasound::FSquareOscilatorNode::FSquareOscilatorNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 113 · prototype

```
UE_API Metasound::FSquareOscilatorNode::FSquareOscilatorNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692314)

<a id="sym-692983"></a>

## Metasound::FSquareOscilatorNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 115 · prototype

```
UE_API FNodeClassMetadata Metasound::FSquareOscilatorNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692315)

<a id="sym-692984"></a>

## Metasound::FLfoNode::FLfoNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 121 · prototype

```
UE_API Metasound::FLfoNode::FLfoNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692337)

<a id="sym-692985"></a>

## Metasound::FLfoNode::FLfoNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 122 · prototype

```
UE_API Metasound::FLfoNode::FLfoNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692338)

<a id="sym-692986"></a>

## Metasound::FLfoNode::~FLfoNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 123 · prototype

```
Metasound::FLfoNode::~FLfoNode()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-692987"></a>

## Metasound::FLfoNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundOscillatorNodes.h, строка 125 · prototype

```
UE_API FNodeClassMetadata Metasound::FLfoNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692339)

<a id="sym-692988"></a>

## Metasound::TRandomNodeSpecialization::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 44 · function

```
FName Metasound::TRandomNodeSpecialization::GetClassName()
```

Возвращает результат FName с аргументами "RandomInt32". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FName("RandomInt32")
```

<a id="sym-692989"></a>

## Metasound::TRandomNodeSpecialization::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 49 · function

```
FText Metasound::TRandomNodeSpecialization::GetDisplayName()
```

AST · строки 49–52

```
51 Возвращает METASOUND_LOCTEXT("RandomNode_Int32RandomValueDisplayName", "Random (Int)")
```

<a id="sym-692990"></a>

## Metasound::TRandomNodeSpecialization::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 54 · function

```
FText Metasound::TRandomNodeSpecialization::GetDescription()
```

Возвращает результат METASOUND_LOCTEXT с аргументами "RandomNode_Int32RandomDescription", "Generates a seedable random integer in the given value range.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает METASOUND_LOCTEXT("RandomNode_Int32RandomDescription", "Generates a seedable random integer in the given value range.")
```

<a id="sym-692991"></a>

## Metasound::TRandomNodeSpecialization::HasRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 59 · function

```
bool Metasound::TRandomNodeSpecialization::HasRange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-692992"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 64 · function

```
int32 Metasound::TRandomNodeSpecialization::GetDefaultMin()
```

AST · строки 64–67

```
66 Возвращает 0
```

<a id="sym-692993"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 69 · function

```
int32 Metasound::TRandomNodeSpecialization::GetDefaultMax()
```

AST · строки 69–72

```
71 Возвращает 100
```

<a id="sym-692994"></a>

## Metasound::TRandomNodeSpecialization::GetNextValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 74 · function

```
int32 Metasound::TRandomNodeSpecialization::GetNextValue(FRandomStream & InStream,int32 InMin,int32 InMax)
```

Возвращает результат InStream.RandRange с аргументами InMin, InMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает InStream.RandRange(InMin, InMax)
```

<a id="sym-692995"></a>

## Metasound::TRandomNodeSpecialization::CreateMinValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 79 · function

```
TDataReadReference<int32> Metasound::TRandomNodeSpecialization::CreateMinValueRef(const FInputVertexInterfaceData & InputData,const FOperatorSettings & InOperatorSettings)
```

AST · строки 79–83

```
81 Объявляет — using namespace RandomNodeNames;
82 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputMin), InOperatorSettings)
```

<a id="sym-692996"></a>

## Metasound::TRandomNodeSpecialization::CreateMaxValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 85 · function

```
TDataReadReference<int32> Metasound::TRandomNodeSpecialization::CreateMaxValueRef(const FInputVertexInterfaceData & InputData,const FOperatorSettings & InOperatorSettings)
```

AST · строки 85–89

```
87 Объявляет — using namespace RandomNodeNames;
88 Возвращает InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputMax), InOperatorSettings)
```

<a id="sym-692997"></a>

## Metasound::TRandomNodeSpecialization::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 95 · function

```
FName Metasound::TRandomNodeSpecialization::GetClassName()
```

Возвращает результат FName с аргументами "RandomFloat". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FName("RandomFloat")
```

<a id="sym-692998"></a>

## Metasound::TRandomNodeSpecialization::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 100 · function

```
FText Metasound::TRandomNodeSpecialization::GetDisplayName()
```

AST · строки 100–103

```
102 Возвращает METASOUND_LOCTEXT("RandomNode_FloatRandomValueDisplayName", "Random (Float)")
```

<a id="sym-692999"></a>

## Metasound::TRandomNodeSpecialization::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 105 · function

```
FText Metasound::TRandomNodeSpecialization::GetDescription()
```

Возвращает результат METASOUND_LOCTEXT с аргументами "RandomNode_FloatRandomDescription", "Generates a seedable random float in the given value range.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает METASOUND_LOCTEXT("RandomNode_FloatRandomDescription", "Generates a seedable random float in the given value range.")
```

<a id="sym-693000"></a>

## Metasound::TRandomNodeSpecialization::HasRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 110 · function

```
bool Metasound::TRandomNodeSpecialization::HasRange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–113

```
112 Возвращает true
```

