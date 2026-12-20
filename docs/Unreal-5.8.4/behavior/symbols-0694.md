# Записи 693001–694000

[По модулям](README.md) · [Предыдущий том](symbols-0693.md) · [Следующий том](symbols-0695.md)

<a id="sym-693001"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 115 · function

```
float Metasound::TRandomNodeSpecialization::GetDefaultMin()
```

AST · строки 115–118

```
117 Возвращает 0.0f
```

<a id="sym-693002"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 120 · function

```
float Metasound::TRandomNodeSpecialization::GetDefaultMax()
```

AST · строки 120–123

```
122 Возвращает 1.0f
```

<a id="sym-693003"></a>

## Metasound::TRandomNodeSpecialization::GetNextValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 125 · function

```
float Metasound::TRandomNodeSpecialization::GetNextValue(FRandomStream & InStream,float InMin,float InMax)
```

Возвращает результат InStream.FRandRange с аргументами InMin, InMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает InStream.FRandRange(InMin, InMax)
```

<a id="sym-693004"></a>

## Metasound::TRandomNodeSpecialization::CreateMinValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 130 · function

```
TDataReadReference<float> Metasound::TRandomNodeSpecialization::CreateMinValueRef(const FInputVertexInterfaceData & InputData,const FOperatorSettings & InOperatorSettings)
```

AST · строки 130–134

```
132 Объявляет — using namespace RandomNodeNames;
133 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputMin), InOperatorSettings)
```

<a id="sym-693005"></a>

## Metasound::TRandomNodeSpecialization::CreateMaxValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 136 · function

```
TDataReadReference<float> Metasound::TRandomNodeSpecialization::CreateMaxValueRef(const FInputVertexInterfaceData & InputData,const FOperatorSettings & InOperatorSettings)
```

AST · строки 136–140

```
138 Объявляет — using namespace RandomNodeNames;
139 Возвращает InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputMax), InOperatorSettings)
```

<a id="sym-693006"></a>

## Metasound::TRandomNodeSpecialization::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 146 · function

```
FName Metasound::TRandomNodeSpecialization::GetClassName()
```

Возвращает результат FName с аргументами "RandomBool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FName("RandomBool")
```

<a id="sym-693007"></a>

## Metasound::TRandomNodeSpecialization::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 151 · function

```
FText Metasound::TRandomNodeSpecialization::GetDisplayName()
```

AST · строки 151–154

```
153 Возвращает METASOUND_LOCTEXT("RandomNode_BoolRandomValueDisplayName", "Random (Bool)")
```

<a id="sym-693008"></a>

## Metasound::TRandomNodeSpecialization::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 156 · function

```
FText Metasound::TRandomNodeSpecialization::GetDescription()
```

Возвращает результат METASOUND_LOCTEXT с аргументами "RandomNode_BoolRandomDiscription", "Generates a random bool value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает METASOUND_LOCTEXT("RandomNode_BoolRandomDiscription", "Generates a random bool value.")
```

<a id="sym-693009"></a>

## Metasound::TRandomNodeSpecialization::HasRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 161 · function

```
bool Metasound::TRandomNodeSpecialization::HasRange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–164

```
163 Возвращает false
```

<a id="sym-693010"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 166 · function

```
bool Metasound::TRandomNodeSpecialization::GetDefaultMin()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–169

```
168 Возвращает false
```

<a id="sym-693011"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 171 · function

```
bool Metasound::TRandomNodeSpecialization::GetDefaultMax()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–174

```
173 Возвращает true
```

<a id="sym-693012"></a>

## Metasound::TRandomNodeSpecialization::GetNextValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 176 · function

```
bool Metasound::TRandomNodeSpecialization::GetNextValue(FRandomStream & InStream,bool,bool)
```

AST · строки 176–179

```
178 Возвращает (bool)InStream.RandRange(0, 1)
```

<a id="sym-693013"></a>

## Metasound::TRandomNodeSpecialization::CreateMinValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 181 · function

```
TDataReadReference<bool> Metasound::TRandomNodeSpecialization::CreateMinValueRef(const FInputVertexInterfaceData &,const FOperatorSettings &)
```

AST · строки 181–184

```
183 Возвращает TDataReadReference<bool>::CreateNew()
```

<a id="sym-693014"></a>

## Metasound::TRandomNodeSpecialization::CreateMaxValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 186 · function

```
TDataReadReference<bool> Metasound::TRandomNodeSpecialization::CreateMaxValueRef(const FInputVertexInterfaceData &,const FOperatorSettings &)
```

AST · строки 186–189

```
188 Возвращает TDataReadReference<bool>::CreateNew()
```

<a id="sym-693015"></a>

## Metasound::TRandomNodeSpecialization::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 195 · function

```
FName Metasound::TRandomNodeSpecialization::GetClassName()
```

Возвращает результат FName с аргументами "RandomTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FName("RandomTime")
```

<a id="sym-693016"></a>

## Metasound::TRandomNodeSpecialization::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 200 · function

```
FText Metasound::TRandomNodeSpecialization::GetDisplayName()
```

AST · строки 200–203

```
202 Возвращает METASOUND_LOCTEXT("RandomNode_TimeRandomValueDisplayName", "Random (Time)")
```

<a id="sym-693017"></a>

## Metasound::TRandomNodeSpecialization::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 205 · function

```
FText Metasound::TRandomNodeSpecialization::GetDescription()
```

Возвращает результат METASOUND_LOCTEXT с аргументами "RandomNode_TimeRandomDiscription", "Generates a random time value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает METASOUND_LOCTEXT("RandomNode_TimeRandomDiscription", "Generates a random time value.")
```

<a id="sym-693018"></a>

## Metasound::TRandomNodeSpecialization::HasRange

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 210 · function

```
bool Metasound::TRandomNodeSpecialization::HasRange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–213

```
212 Возвращает true
```

<a id="sym-693019"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMin

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 215 · function

```
float Metasound::TRandomNodeSpecialization::GetDefaultMin()
```

AST · строки 215–218

```
217 Возвращает 0.0f
```

<a id="sym-693020"></a>

## Metasound::TRandomNodeSpecialization::GetDefaultMax

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 220 · function

```
float Metasound::TRandomNodeSpecialization::GetDefaultMax()
```

AST · строки 220–223

```
222 Возвращает 1.0f
```

<a id="sym-693021"></a>

## Metasound::TRandomNodeSpecialization::GetNextValue

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 226 · function

```
FTime Metasound::TRandomNodeSpecialization::GetNextValue(FRandomStream & InStream,FTime InMin,FTime InMax)
```

AST · строки 226–230

```
228 Объявляет — float Seconds = InStream.FRandRange(InMin.GetSeconds(), InMax.GetSeconds());
229 Возвращает FTime(Seconds)
```

<a id="sym-693022"></a>

## Metasound::TRandomNodeSpecialization::CreateMinValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 232 · function

```
TDataReadReference<FTime> Metasound::TRandomNodeSpecialization::CreateMinValueRef(const FInputVertexInterfaceData & InputData,const FOperatorSettings & InOperatorSettings)
```

AST · строки 232–236

```
234 Объявляет — using namespace RandomNodeNames;
235 Возвращает InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputMin), InOperatorSettings)
```

<a id="sym-693023"></a>

## Metasound::TRandomNodeSpecialization::CreateMaxValueRef

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 238 · function

```
TDataReadReference<FTime> Metasound::TRandomNodeSpecialization::CreateMaxValueRef(const FInputVertexInterfaceData & InputData,const FOperatorSettings & InOperatorSettings)
```

AST · строки 238–242

```
240 Объявляет — using namespace RandomNodeNames;
241 Возвращает InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputMax), InOperatorSettings)
```

<a id="sym-693024"></a>

## Metasound::TRandomNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 253 · function

```
const FVertexInterface & Metasound::TRandomNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 253–293

```
255 Объявляет — using namespace RandomNodeNames;
257 Если (TRandomNodeSpecialization<ValueType>::HasRange())
259   Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputNextTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetTrigger)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSeed), DefaultSeed), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMin), TRandomNodeSpecialization<ValueType>::GetDefaultMin()), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputMax), TRandomNodeSpecialization<ValueType>::GetDefaultMax()) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnNextTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnResetTrigger)), TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
274   Возвращает DefaultInterface
276 Иначе
278   Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputNextTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetTrigger)), TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSeed), DefaultSeed) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnNextTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnResetTrigger)), TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
291   Возвращает DefaultInterface
```

<a id="sym-693025"></a>

## Metasound::TRandomNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 295 · function

```
const FNodeClassMetadata & Metasound::TRandomNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 295–315

```
297 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { StandardNodes::Namespace, TRandomNodeSpecialization<ValueType>::GetClassName(), "" }; Info.MajorVersion = 1; Info.MinorVersion = 1; Info.DisplayName = TRandomNodeSpecialization<ValueType>::GetDisplayName(); Info.Description = METASOUND_LOCTEXT("RandomNode_Description", "Generates a random value."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetDefaultInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::RandomUtils); return Info; };
313 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
314 Возвращает Info
```

<a id="sym-693026"></a>

## Metasound::TRandomNodeOperator::GetNodeInfo::__anon05889dec0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 298 · function

```
FNodeClassMetadata Metasound::TRandomNodeOperator::GetNodeInfo::__anon05889dec0102()
```

Лямбда AST · строки 298–311

```
297 Захват лямбды — []
299 Объявляет — FNodeClassMetadata Info;
300 Записывает в Info.ClassName значение { StandardNodes::Namespace, TRandomNodeSpecialization<ValueType>::GetClassName(), "" }
301 Записывает в Info.MajorVersion значение 1
302 Записывает в Info.MinorVersion значение 1
303 Записывает в Info.DisplayName значение TRandomNodeSpecialization<ValueType>::GetDisplayName()
304 Записывает в Info.Description значение METASOUND_LOCTEXT("RandomNode_Description", "Generates a random value.")
305 Записывает в Info.Author значение PluginAuthor
306 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
307 Записывает в Info.DefaultInterface значение GetDefaultInterface()
308 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::RandomUtils)
310 Возвращает Info
```

<a id="sym-693027"></a>

## Metasound::TRandomNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 317 · function

```
TUniquePtr<IOperator> Metasound::TRandomNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 317–339

```
319 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
321 Объявляет — using namespace RandomNodeNames;
323 Объявляет — FTriggerReadRef InNextTrigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputNextTrigger), InParams.OperatorSettings);
324 Объявляет — FTriggerReadRef InResetTrigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputResetTrigger), InParams.OperatorSettings);
325 Объявляет — FInt32ReadRef InSeedValue = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputSeed), InParams.OperatorSettings);
328 Если (TRandomNodeSpecialization<ValueType>::HasRange())
330   Объявляет — TDataReadReference<ValueType> InMinValue = TRandomNodeSpecialization<ValueType>::CreateMinValueRef(InputData, InParams.OperatorSettings);
331   Объявляет — TDataReadReference<ValueType> InMaxValue = TRandomNodeSpecialization<ValueType>::CreateMaxValueRef(InputData, InParams.OperatorSettings);
333   Возвращает MakeUnique<TRandomNodeOperator<ValueType>>(InParams.OperatorSettings, InNextTrigger, InResetTrigger, InSeedValue, InMinValue, InMaxValue)
335 Иначе
337   Возвращает MakeUnique<TRandomNodeOperator<ValueType>>(InParams.OperatorSettings, InNextTrigger, InResetTrigger, InSeedValue)
```

<a id="sym-693028"></a>

## Metasound::TRandomNodeOperator::TRandomNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 342 · function

```
Metasound::TRandomNodeOperator::TRandomNodeOperator(const FOperatorSettings & InSettings,TDataReadReference<FTrigger> InNextTrigger,TDataReadReference<FTrigger> InResetTrigger,TDataReadReference<int32> InSeedValue,TDataReadReference<ValueType> InMinValue,TDataReadReference<ValueType> InMaxValue)
```

AST · строки 342–360

```
348 Инициализирует — : NextTrigger(InNextTrigger) , ResetTrigger(InResetTrigger) , SeedValue(InSeedValue) , MinValue(InMinValue) , MaxValue(InMaxValue) , TriggerOutOnNext(FTriggerWriteRef::CreateNew(InSettings)) , TriggerOutOnReset(FTriggerWriteRef::CreateNew(InSettings)) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings)) , bIsDefaultSeeded(*SeedValue == DefaultSeed) , bIsRandomStreamInitialized(false)
359 Вызывает ResetInternal()
```

<a id="sym-693029"></a>

## Metasound::TRandomNodeOperator::TRandomNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 362 · function

```
Metasound::TRandomNodeOperator::TRandomNodeOperator(const FOperatorSettings & InSettings,TDataReadReference<FTrigger> InNextTrigger,TDataReadReference<FTrigger> InResetTrigger,TDataReadReference<int32> InSeedValue)
```

AST · строки 362–378

```
366 Инициализирует — : NextTrigger(InNextTrigger) , ResetTrigger(InResetTrigger) , SeedValue(InSeedValue) , MinValue(TDataReadReference<ValueType>::CreateNew()) // Create stub default for no range case , MaxValue(TDataReadReference<ValueType>::CreateNew()) , TriggerOutOnNext(FTriggerWriteRef::CreateNew(InSettings)) , TriggerOutOnReset(FTriggerWriteRef::CreateNew(InSettings)) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings)) , bIsDefaultSeeded(*SeedValue == DefaultSeed) , bIsRandomStreamInitialized(false)
377 Вызывает ResetInternal()
```

<a id="sym-693030"></a>

## Metasound::TRandomNodeOperator::~TRandomNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 380 · prototype

```
Metasound::TRandomNodeOperator::~TRandomNodeOperator()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693031"></a>

## Metasound::TRandomNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 383 · function

```
void Metasound::TRandomNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 383–398

```
385 Объявляет — using namespace RandomNodeNames;
387 Объявляет — FDataReferenceCollection Inputs;
388 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputNextTrigger), NextTrigger)
389 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetTrigger), ResetTrigger)
390 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSeed), SeedValue)
393 Если (TRandomNodeSpecialization<ValueType>::HasRange())
395   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMin), MinValue)
396   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputMax), MaxValue)
```

<a id="sym-693032"></a>

## Metasound::TRandomNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 400 · function

```
void Metasound::TRandomNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 400–406

```
402 Объявляет — using namespace RandomNodeNames;
403 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnNextTrigger), TriggerOutOnNext)
404 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnResetTrigger), TriggerOutOnReset)
405 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-693033"></a>

## Metasound::TRandomNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 408 · function

```
void Metasound::TRandomNodeOperator::Execute()
```

AST · строки 408–438

```
410 Вызывает TriggerOutOnReset->AdvanceBlock()
411 Вызывает TriggerOutOnNext->AdvanceBlock()
413 Вызывает ResetTrigger->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { EvaluateSeedChanges(); RandomStream.Reset(); *OutputValue = TRandomNodeSpecialization<ValueType>::GetNextValue(RandomStream, *MinValue, *MaxValue); TriggerOutOnReset->TriggerFrame(StartFrame); } )
428 Вызывает NextTrigger->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { *OutputValue = TRandomNodeSpecialization<ValueType>::GetNextValue(RandomStream, *MinValue, *MaxValue); TriggerOutOnNext->TriggerFrame(StartFrame); } )
```

<a id="sym-693034"></a>

## Metasound::TRandomNodeOperator::Execute::__anon05889dec0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 415 · function

```
Metasound::TRandomNodeOperator::Execute::__anon05889dec0202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 415–416

```
414 Захват лямбды — [&]
415 Пустое тело функции.
```

<a id="sym-693035"></a>

## Metasound::TRandomNodeOperator::Execute::__anon05889dec0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 418 · function

```
Metasound::TRandomNodeOperator::Execute::__anon05889dec0302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 418–425

```
417 Захват лямбды — [this]
419 Вызывает EvaluateSeedChanges()
420 Вызывает RandomStream.Reset()
422 Записывает в *OutputValue значение TRandomNodeSpecialization<ValueType>::GetNextValue(RandomStream, *MinValue, *MaxValue)
424 Вызывает TriggerOutOnReset->TriggerFrame(StartFrame)
```

<a id="sym-693036"></a>

## Metasound::TRandomNodeOperator::Execute::__anon05889dec0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 430 · function

```
Metasound::TRandomNodeOperator::Execute::__anon05889dec0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 430–431

```
429 Захват лямбды — [&]
430 Пустое тело функции.
```

<a id="sym-693037"></a>

## Metasound::TRandomNodeOperator::Execute::__anon05889dec0502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 433 · function

```
Metasound::TRandomNodeOperator::Execute::__anon05889dec0502(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 433–436

```
432 Захват лямбды — [this]
434 Записывает в *OutputValue значение TRandomNodeSpecialization<ValueType>::GetNextValue(RandomStream, *MinValue, *MaxValue)
435 Вызывает TriggerOutOnNext->TriggerFrame(StartFrame)
```

<a id="sym-693038"></a>

## Metasound::TRandomNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 441 · function

```
void Metasound::TRandomNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление ResetInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает ResetInternal()
```

<a id="sym-693039"></a>

## Metasound::TRandomNodeOperator::ResetInternal

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 447 · function

```
void Metasound::TRandomNodeOperator::ResetInternal()
```

AST · строки 447–459

```
449 Вызывает TriggerOutOnNext->Reset()
450 Вызывает TriggerOutOnReset->Reset()
451 Записывает в bIsDefaultSeeded значение (DefaultSeed == *SeedValue)
452 Записывает в bIsRandomStreamInitialized значение false
454 Вызывает EvaluateSeedChanges()
455 Вызывает RandomStream.Reset()
458 Записывает в *OutputValue значение TRandomNodeSpecialization<ValueType>::GetNextValue(RandomStream, *MinValue, *MaxValue)
```

<a id="sym-693040"></a>

## Metasound::TRandomNodeOperator::EvaluateSeedChanges

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundRandomNode.h, строка 461 · function

```
void Metasound::TRandomNodeOperator::EvaluateSeedChanges()
```

AST · строки 461–481

```
464 Если (*SeedValue != DefaultSeed)
467   Если (bIsDefaultSeeded || !bIsRandomStreamInitialized || *SeedValue != RandomStream.GetInitialSeed())
469     Записывает в bIsRandomStreamInitialized значение true
470     Записывает в bIsDefaultSeeded значение false
471     Вызывает RandomStream.Initialize(*SeedValue)
475 Иначе
475   Если (!bIsDefaultSeeded || !bIsRandomStreamInitialized)
477     Записывает в bIsRandomStreamInitialized значение true
478     Записывает в bIsDefaultSeeded значение true
479     Вызывает RandomStream.Initialize(FPlatformTime::Cycles())
```

<a id="sym-693041"></a>

## Metasound::FSampleCounter::FSampleCounter

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 24 · function

```
Metasound::FSampleCounter::FSampleCounter()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-693042"></a>

## Metasound::FSampleCounter::FSampleCounter

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 28 · function

```
Metasound::FSampleCounter::FSampleCounter(const FSampleCounter & InSampleCounter)
```

AST · строки 28–32

```
29 Инициализирует — : NumSamples(InSampleCounter.NumSamples) , SampleRate(InSampleCounter.SampleRate)
31 Пустое тело функции.
```

<a id="sym-693043"></a>

## Metasound::FSampleCounter::FSampleCounter

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 34 · function

```
Metasound::FSampleCounter::FSampleCounter(FSampleCount InNumSamples,FSampleRate InSampleRate)
```

AST · строки 34–38

```
35 Инициализирует — : NumSamples(InNumSamples) , SampleRate(InSampleRate)
37 Пустое тело функции.
```

<a id="sym-693044"></a>

## Metasound::FSampleCounter::FromTime

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 47 · function

```
FSampleCounter Metasound::FSampleCounter::FromTime(const FTime & InTime,FSampleRate InSampleRate)
```

AST · строки 47–50

```
49 Возвращает { FSampleCount(InTime.GetSeconds() * InSampleRate), InSampleRate }
```

<a id="sym-693045"></a>

## Metasound::FSampleCounter::SetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 56 · function

```
void Metasound::FSampleCounter::SetSampleRate(FSampleRate InSampleRate)
```

AST · строки 56–64

```
58 Если (!ensure(InSampleRate > 0))
60   Записывает в InSampleRate значение 1
63 Записывает в SampleRate значение InSampleRate
```

<a id="sym-693046"></a>

## Metasound::FSampleCounter::GetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 67 · function

```
FSampleRate Metasound::FSampleCounter::GetSampleRate() const
```

AST · строки 67–70

```
69 Возвращает SampleRate
```

<a id="sym-693047"></a>

## Metasound::FSampleCounter::ToTime

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 72 · function

```
FTime Metasound::FSampleCounter::ToTime() const
```

AST · строки 72–75

```
74 Возвращает FTime(static_cast<FTime::TimeType>(NumSamples) / SampleRate)
```

<a id="sym-693048"></a>

## Metasound::FSampleCounter::GetNumSamples

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 78 · function

```
FSampleCount Metasound::FSampleCounter::GetNumSamples() const
```

AST · строки 78–81

```
80 Возвращает NumSamples
```

<a id="sym-693049"></a>

## Metasound::FSampleCounter::GetNumSamples

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 89 · function

```
FSampleCount Metasound::FSampleCounter::GetNumSamples(FSampleRate InOtherSampleRate) const
```

AST · строки 89–97

```
91 Если (InOtherSampleRate == SampleRate)
93   Возвращает NumSamples
96 Возвращает NumSamples * InOtherSampleRate / SampleRate
```

<a id="sym-693050"></a>

## Metasound::FSampleCounter::SetNumSamples

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 102 · function

```
void Metasound::FSampleCounter::SetNumSamples(const FTime & InTime)
```

AST · строки 102–105

```
104 Записывает в NumSamples значение InTime.GetSeconds() * SampleRate
```

<a id="sym-693051"></a>

## Metasound::FSampleCounter::SetNumSamples

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 108 · function

```
void Metasound::FSampleCounter::SetNumSamples(FSampleCount InNumSamples)
```

Выполняет присваивание NumSamples из InNumSamples. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в NumSamples значение InNumSamples
```

<a id="sym-693052"></a>

## Metasound::FSampleCounter::operator =

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 113 · function

```
FSampleCounter & Metasound::FSampleCounter::operator =(const FSampleCounter & InRHS)
```

Границы Ctags · строки 113–118

```
115 Записывает в SampleRate значение InRHS.SampleRate
116 Записывает в NumSamples значение InRHS.NumSamples
117 Возвращает *this
```

<a id="sym-693053"></a>

## Metasound::operator +=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 120 · function

```
FSampleCounter & Metasound::operator +=(FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Границы Ctags · строки 120–124

```
122 Обновляет InLHS.NumSamples операцией += с InRHS.GetNumSamples(InLHS.SampleRate)
123 Возвращает InLHS
```

<a id="sym-693054"></a>

## Metasound::operator +=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 126 · function

```
FSampleCounter & Metasound::operator +=(FSampleCounter & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 126–130

```
128 Обновляет InLHS.NumSamples операцией += с InRHS * InLHS.SampleRate
129 Возвращает InLHS
```

<a id="sym-693055"></a>

## Metasound::operator -=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 132 · function

```
FSampleCounter & Metasound::operator -=(FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Границы Ctags · строки 132–136

```
134 Обновляет InLHS.NumSamples операцией -= с InRHS.GetNumSamples(InLHS.SampleRate)
135 Возвращает InLHS
```

<a id="sym-693056"></a>

## Metasound::operator -=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 138 · function

```
FSampleCounter & Metasound::operator -=(FSampleCounter & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 138–142

```
140 Обновляет InLHS.NumSamples операцией -= с InRHS * InLHS.SampleRate
141 Возвращает InLHS
```

<a id="sym-693057"></a>

## Metasound::operator +

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 144 · function

```
FSampleCounter Metasound::operator +(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

AST · строки 144–147

```
146 Возвращает { InLHS.NumSamples + InRHS.NumSamples, InLHS.SampleRate }
```

<a id="sym-693058"></a>

## Metasound::operator +

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 149 · function

```
FSampleCounter Metasound::operator +(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 149–152

```
151 Возвращает { FSampleCount(InLHS.NumSamples + (InRHS * InLHS.SampleRate)), InLHS.SampleRate }
```

<a id="sym-693059"></a>

## Metasound::operator -

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 154 · function

```
FSampleCounter Metasound::operator -(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

AST · строки 154–157

```
156 Возвращает { FSampleCount(InLHS.NumSamples - InRHS.NumSamples), InLHS.SampleRate }
```

<a id="sym-693060"></a>

## Metasound::operator -

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 159 · function

```
FSampleCounter Metasound::operator -(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 159–162

```
161 Возвращает { FSampleCount(InLHS.NumSamples - (InRHS * InLHS.SampleRate)), InLHS.SampleRate }
```

<a id="sym-693061"></a>

## Metasound::operator +

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 165 · function

```
FSampleCounter Metasound::operator +(const FSampleCounter & InLHS,const IntegralType & InRHS)
```

AST · строки 165–169

```
167 Операция — static_assert(TIsIntegral<IntegralType>::Value, "Right-hand addend type must be integral.");
168 Возвращает FSampleCounter(InLHS.NumSamples + InRHS, InLHS.SampleRate)
```

<a id="sym-693062"></a>

## Metasound::operator -

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 172 · function

```
FSampleCounter Metasound::operator -(const FSampleCounter & InLHS,const IntegralType & InRHS)
```

AST · строки 172–176

```
174 Операция — static_assert(TIsIntegral<IntegralType>::Value, "Subtrahend type must be integral.");
175 Возвращает FSampleCounter(InLHS.NumSamples - InRHS, InLHS.SampleRate)
```

<a id="sym-693063"></a>

## Metasound::operator *

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 179 · function

```
FSampleCounter Metasound::operator *(const FSampleCounter & InLHS,const ArithmeticType & InRHS)
```

AST · строки 179–183

```
181 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Multiplicand type must be arithmetic.");
182 Возвращает FSampleCounter(InLHS.NumSamples * InRHS, InLHS.SampleRate)
```

<a id="sym-693064"></a>

## Metasound::operator *

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 186 · function

```
FSampleCounter Metasound::operator *(const ArithmeticType & InLHS,const FSampleCounter & InRHS)
```

AST · строки 186–190

```
188 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Multiplicand type must be arithmetic.");
189 Возвращает FSampleCounter(InLHS * InLHS.NumSamples, InLHS.SampleRate)
```

<a id="sym-693065"></a>

## Metasound::operator /

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 193 · function

```
FSampleCounter Metasound::operator /(const FSampleCounter & InLHS,ArithmeticType InRHS)
```

AST · строки 193–197

```
195 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Divisor type must be arithmetic.");
196 Возвращает FSampleCounter(InLHS.NumSamples / InRHS, InLHS.SampleRate)
```

<a id="sym-693066"></a>

## Metasound::operator /

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 200 · function

```
ArithmeticType & Metasound::operator /(ArithmeticType InLHS,const FSampleCounter & InRHS)
```

Границы Ctags · строки 200–204

```
202 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Divisor type must be arithmetic.");
203 Возвращает InLHS / InRHS.NumSamples
```

<a id="sym-693067"></a>

## Metasound::operator *=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 207 · function

```
FSampleCounter & Metasound::operator *=(FSampleCounter & InLHS,ArithmeticType InRHS)
```

Границы Ctags · строки 207–212

```
209 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Multiplicand type must be arithmetic.");
210 Обновляет InLHS.NumSamples операцией *= с InRHS
211 Возвращает InLHS
```

<a id="sym-693068"></a>

## Metasound::operator /=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 215 · function

```
FSampleCounter & Metasound::operator /=(FSampleCounter & InLHS,ArithmeticType InRHS)
```

Границы Ctags · строки 215–220

```
217 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Divisor type must be arithmetic.");
218 Обновляет InLHS.NumSamples операцией /= с InRHS
219 Возвращает InLHS
```

<a id="sym-693069"></a>

## Metasound::operator /=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 223 · function

```
ArithmeticType & Metasound::operator /=(ArithmeticType & InLHS,const FSampleCounter & InRHS)
```

Границы Ctags · строки 223–228

```
225 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Divisor type must be arithmetic.");
226 Обновляет InLHS.NumSamples операцией /= с InRHS
227 Возвращает InLHS
```

<a id="sym-693070"></a>

## Metasound::operator +=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 231 · function

```
FSampleCounter Metasound::operator +=(FSampleCounter & InLHS,const IntegralType & InRHS)
```

AST · строки 231–236

```
233 Операция — static_assert(TIsIntegral<IntegralType>::Value, "Addend type must be integral.");
234 Обновляет InLHS.NumSamples операцией += с InRHS
235 Возвращает InLHS
```

<a id="sym-693071"></a>

## Metasound::operator -=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 239 · function

```
FSampleCounter & Metasound::operator -=(FSampleCounter & InLHS,const IntegralType & InRHS)
```

Границы Ctags · строки 239–244

```
241 Операция — static_assert(TIsIntegral<IntegralType>::Value, "Subtrahend type must be integral.");
242 Обновляет InLHS.NumSamples операцией -= с InRHS
243 Возвращает InLHS
```

<a id="sym-693072"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 246 · function

```
bool Metasound::operator <(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 246–249

```
248 Возвращает InLHS.ToTime() < InRHS
```

<a id="sym-693073"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 251 · function

```
bool Metasound::operator <(const FTime & InLHS,const FSampleCounter & InRHS)
```

AST · строки 251–254

```
253 Возвращает InLHS < InRHS.ToTime()
```

<a id="sym-693074"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 256 · function

```
bool Metasound::operator <(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Результат определяет оператор < для левого операнда InLHS.NumSamples и правого операнда InRHS.NumSamples.

AST · строки 256–259

```
258 Возвращает InLHS.NumSamples < InRHS.NumSamples
```

<a id="sym-693075"></a>

## Metasound::operator >

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 261 · function

```
bool Metasound::operator >(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 261–264

```
263 Возвращает InLHS.ToTime() > InRHS
```

<a id="sym-693076"></a>

## Metasound::operator >

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 266 · function

```
bool Metasound::operator >(const FTime & InLHS,const FSampleCounter & InRHS)
```

AST · строки 266–269

```
268 Возвращает InLHS > InRHS.ToTime()
```

<a id="sym-693077"></a>

## Metasound::operator >

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 271 · function

```
bool Metasound::operator >(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Результат определяет оператор > для левого операнда InLHS.NumSamples и правого операнда InRHS.NumSamples.

AST · строки 271–274

```
273 Возвращает InLHS.NumSamples > InRHS.NumSamples
```

<a id="sym-693078"></a>

## Metasound::operator <=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 276 · function

```
bool Metasound::operator <=(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 276–279

```
278 Возвращает InLHS.ToTime() <= InRHS
```

<a id="sym-693079"></a>

## Metasound::operator <=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 281 · function

```
bool Metasound::operator <=(const FTime & InLHS,const FSampleCounter & InRHS)
```

AST · строки 281–284

```
283 Возвращает InLHS <= InRHS.ToTime()
```

<a id="sym-693080"></a>

## Metasound::operator <=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 286 · function

```
bool Metasound::operator <=(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Результат определяет оператор <= для левого операнда InLHS.NumSamples и правого операнда InRHS.NumSamples.

AST · строки 286–289

```
288 Возвращает InLHS.NumSamples <= InRHS.NumSamples
```

<a id="sym-693081"></a>

## Metasound::operator >=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 291 · function

```
bool Metasound::operator >=(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 291–294

```
293 Возвращает InLHS.ToTime() >= InRHS
```

<a id="sym-693082"></a>

## Metasound::operator >=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 296 · function

```
bool Metasound::operator >=(const FTime & InLHS,const FSampleCounter & InRHS)
```

AST · строки 296–299

```
298 Возвращает InLHS >= InRHS.ToTime()
```

<a id="sym-693083"></a>

## Metasound::operator >=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 301 · function

```
bool Metasound::operator >=(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Результат определяет оператор >= для левого операнда InLHS.NumSamples и правого операнда InRHS.NumSamples.

AST · строки 301–304

```
303 Возвращает InLHS.NumSamples >= InRHS.NumSamples
```

<a id="sym-693084"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 306 · function

```
bool Metasound::operator ==(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 306–309

```
308 Возвращает InLHS.ToTime() == InRHS
```

<a id="sym-693085"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 311 · function

```
bool Metasound::operator ==(const FTime & InLHS,const FSampleCounter & InRHS)
```

AST · строки 311–314

```
313 Возвращает InLHS == InRHS.ToTime()
```

<a id="sym-693086"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 316 · function

```
bool Metasound::operator ==(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

AST · строки 316–319

```
318 Возвращает InLHS.NumSamples == InRHS.GetNumSamples(InLHS.SampleRate)
```

<a id="sym-693087"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 321 · function

```
bool Metasound::operator !=(const FSampleCounter & InLHS,const FTime & InRHS)
```

AST · строки 321–324

```
323 Возвращает InLHS.ToTime() != InRHS
```

<a id="sym-693088"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 326 · function

```
bool Metasound::operator !=(const FTime & InLHS,const FSampleCounter & InRHS)
```

AST · строки 326–329

```
328 Возвращает InLHS != InRHS.ToTime()
```

<a id="sym-693089"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundSampleCounter.h, строка 331 · function

```
bool Metasound::operator !=(const FSampleCounter & InLHS,const FSampleCounter & InRHS)
```

Результат определяет оператор != для левого операнда InLHS.NumSamples и правого операнда InRHS.NumSamples.

AST · строки 331–334

```
333 Возвращает InLHS.NumSamples != InRHS.NumSamples
```

<a id="sym-693090"></a>

## Metasound::MetasoundTriggerAccumulatorNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 20 · prototype

```
FNodeClassMetadata Metasound::MetasoundTriggerAccumulatorNodePrivate::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

[Разбор связанной реализации](symbols-0693.md#sym-692561)

<a id="sym-693091"></a>

## Metasound::TTriggerAccumulatorOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 34 · function

```
const FVertexInterface & Metasound::TTriggerAccumulatorOperator::GetDefaultInterface()
```

Границы Ctags · строки 34–57

```
36 Объявляет — using namespace TriggerAccumulatorVertexNames;
38 Объявляет — auto CreateDefaultInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; for (uint32 i = 0; i < NumInputs; ++i) { InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(InputTrigger, i))); } InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAutoReset))); FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(AccumulateOutputOnTrigger))); return FVertexInterface(InputInterface, OutputInterface); };
55 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
56 Возвращает DefaultInterface
```

<a id="sym-693092"></a>

## Metasound::TTriggerAccumulatorOperator::GetDefaultInterface::__anone6adc51f0102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 39 · function

```
FVertexInterface Metasound::TTriggerAccumulatorOperator::GetDefaultInterface::__anone6adc51f0102()
```

Лямбда AST · строки 39–53

```
38 Захват лямбды — []
40 Объявляет — FInputVertexInterface InputInterface;
42 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
44   Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(InputTrigger, i)))
47 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAutoReset)))
49 Объявляет — FOutputVertexInterface OutputInterface;
50 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(AccumulateOutputOnTrigger)))
52 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-693093"></a>

## Metasound::TTriggerAccumulatorOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 59 · function

```
const FNodeClassMetadata & Metasound::TTriggerAccumulatorOperator::GetNodeInfo()
```

Границы Ctags · строки 59–73

```
61 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Trigger Accumulate (%d)") , NumInputs); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerAccumulateDisplayNamePattern", "Trigger Accumulate ({0})", NumInputs); const FText NodeDescription = METASOUND_LOCTEXT("TriggerAccumulateDescription", "Will trigger output once all input triggers have been hit at some point in the past."); FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundTriggerAccumulatorNodePrivate::CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
71 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
72 Возвращает Metadata
```

<a id="sym-693094"></a>

## Metasound::TTriggerAccumulatorOperator::GetNodeInfo::__anone6adc51f0202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 62 · function

```
FNodeClassMetadata Metasound::TTriggerAccumulatorOperator::GetNodeInfo::__anone6adc51f0202()
```

Лямбда AST · строки 62–69

```
61 Захват лямбды — []
63 Объявляет — FName OperatorName = *FString::Printf(TEXT("Trigger Accumulate (%d)") , NumInputs);
64 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerAccumulateDisplayNamePattern", "Trigger Accumulate ({0})", NumInputs);
65 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerAccumulateDescription", "Will trigger output once all input triggers have been hit at some point in the past.");
66 Объявляет — FVertexInterface NodeInterface = GetDefaultInterface();
68 Возвращает MetasoundTriggerAccumulatorNodePrivate::CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-693095"></a>

## Metasound::TTriggerAccumulatorOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 75 · function

```
TUniquePtr<IOperator> Metasound::TTriggerAccumulatorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 75–90

```
77 Объявляет — using namespace TriggerAccumulatorVertexNames;
79 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
81 Объявляет — FBoolReadRef bInAutoReset = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputAutoReset), InParams.OperatorSettings);
82 Объявляет — TArray<FTriggerReadRef> InputTriggers;
84 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
86   Вызывает InputTriggers.Add(InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME_WITH_INDEX(InputTrigger, i), InParams.OperatorSettings))
89 Возвращает MakeUnique<TTriggerAccumulatorOperator<NumInputs>>(InParams.OperatorSettings, bInAutoReset, MoveTemp(InputTriggers))
```

<a id="sym-693096"></a>

## Metasound::TTriggerAccumulatorOperator::TTriggerAccumulatorOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 92 · function

```
Metasound::TTriggerAccumulatorOperator::TTriggerAccumulatorOperator(const FOperatorSettings & InSettings,const FBoolReadRef & bInAutoReset,const TArray<FTriggerReadRef> && InInputTriggers)
```

AST · строки 92–100

```
95 Инициализирует — : bAutoReset(bInAutoReset) , InputTriggers(InInputTriggers) , OutputTrigger(FTriggerWriteRef::CreateNew(InSettings))
99 Вызывает ResetTriggerState()
```

<a id="sym-693097"></a>

## Metasound::TTriggerAccumulatorOperator::~TTriggerAccumulatorOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 102 · prototype

```
Metasound::TTriggerAccumulatorOperator::~TTriggerAccumulatorOperator()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693098"></a>

## Metasound::TTriggerAccumulatorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 105 · function

```
void Metasound::TTriggerAccumulatorOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 105–114

```
107 Объявляет — using namespace TriggerAccumulatorVertexNames;
109 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
111   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(InputTrigger, i), InputTriggers[i])
113 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAutoReset), bAutoReset)
```

<a id="sym-693099"></a>

## Metasound::TTriggerAccumulatorOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 116 · function

```
void Metasound::TTriggerAccumulatorOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–121

```
118 Объявляет — using namespace TriggerAccumulatorVertexNames;
120 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(AccumulateOutputOnTrigger), OutputTrigger)
```

<a id="sym-693100"></a>

## Metasound::TTriggerAccumulatorOperator::TriggerOutputIfReady

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 123 · function

```
void Metasound::TTriggerAccumulatorOperator::TriggerOutputIfReady(int32 InStartFrame)
```

AST · строки 123–143

```
125 Перебор — for (bool WasTriggered : bInputWasTriggered)
127   Если (!WasTriggered)
129     Завершает вызов без значения
133 Если (*bAutoReset)
135   Вызывает ResetTriggerState()
138 Если (!bOutputTriggered)
140   Вызывает OutputTrigger->TriggerFrame(InStartFrame)
141   Записывает в bOutputTriggered значение true
```

<a id="sym-693101"></a>

## Metasound::TTriggerAccumulatorOperator::ResetTriggerState

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 145 · function

```
void Metasound::TTriggerAccumulatorOperator::ResetTriggerState()
```

AST · строки 145–150

```
147 Записывает в bOutputTriggered значение false
148 Вызывает bInputWasTriggered.Reset()
149 Вызывает bInputWasTriggered.AddDefaulted(InputTriggers.Num())
```

<a id="sym-693102"></a>

## Metasound::TTriggerAccumulatorOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 152 · function

```
void Metasound::TTriggerAccumulatorOperator::Execute()
```

AST · строки 152–174

```
154 Вызывает OutputTrigger->AdvanceBlock()
156 Если (bOutputTriggered && !*bAutoReset)
158   Завершает вызов без значения
161 Цикл — for (uint32 i = 0; i < NumInputs; ++i)
163   Вызывает InputTriggers[i]->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this, i](int32 StartFrame, int32 EndFrame) { bInputWasTriggered[i] = true; TriggerOutputIfReady(StartFrame); } )
```

<a id="sym-693103"></a>

## Metasound::TTriggerAccumulatorOperator::Execute::__anone6adc51f0302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 165 · function

```
Metasound::TTriggerAccumulatorOperator::Execute::__anone6adc51f0302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 165–166

```
164 Захват лямбды — [&]
165 Пустое тело функции.
```

<a id="sym-693104"></a>

## Metasound::TTriggerAccumulatorOperator::Execute::__anone6adc51f0402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 168 · function

```
Metasound::TTriggerAccumulatorOperator::Execute::__anone6adc51f0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this, i]
169 Записывает в bInputWasTriggered[i] значение true
170 Вызывает TriggerOutputIfReady(StartFrame)
```

<a id="sym-693105"></a>

## Metasound::TTriggerAccumulatorOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerAccumulatorNode.h, строка 176 · function

```
void Metasound::TTriggerAccumulatorOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 176–180

```
178 Вызывает OutputTrigger->Reset()
179 Вызывает ResetTriggerState()
```

<a id="sym-693106"></a>

## Metasound::MetasoundTriggerCompareNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 37 · prototype

```
FNodeClassMetadata Metasound::MetasoundTriggerCompareNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

[Разбор связанной реализации](symbols-0693.md#sym-692604)

<a id="sym-693107"></a>

## Metasound::TTriggerCompareNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 57 · function

```
const FVertexInterface & Metasound::TTriggerCompareNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 57–76

```
59 Объявляет — using namespace TriggerCompareVertexNames;
60 Объявляет — using namespace MetasoundTriggerCompareNodePrivate;
62 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputCompare)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputParamA)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputParamB)), TInputDataVertex<FEnumTriggerComparisonType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputCompareType), (int32)ETriggerComparisonType::Equals) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnTrue)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnFalse)) ) );
75 Возвращает DefaultInterface
```

<a id="sym-693108"></a>

## Metasound::TTriggerCompareNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 78 · function

```
const FNodeClassMetadata & Metasound::TTriggerCompareNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 78–93

```
80 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = TEXT("Clamp"); const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerCompareDisplayPattern", "Trigger Compare ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("TriggerCompareDisc", "Output triggers (True or False) based on comparing inputs, A and B."); const FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundTriggerCompareNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
91 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
92 Возвращает Metadata
```

<a id="sym-693109"></a>

## Metasound::TTriggerCompareNodeOperator::GetNodeInfo::__anond20517a60102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 81 · function

```
FNodeClassMetadata Metasound::TTriggerCompareNodeOperator::GetNodeInfo::__anond20517a60102()
```

Лямбда AST · строки 81–89

```
80 Захват лямбды — []
82 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
83 Объявляет — const FName OperatorName = TEXT("Clamp");
84 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("TriggerCompareDisplayPattern", "Trigger Compare ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
85 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("TriggerCompareDisc", "Output triggers (True or False) based on comparing inputs, A and B.");
86 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
88 Возвращает MetasoundTriggerCompareNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-693110"></a>

## Metasound::TTriggerCompareNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 95 · function

```
TUniquePtr<IOperator> Metasound::TTriggerCompareNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 95–108

```
97 Объявляет — using namespace TriggerCompareVertexNames;
99 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
101 Объявляет — FTriggerReadRef InOnTriggerCompare = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputCompare), InParams.OperatorSettings);
102 Объявляет — TDataReadReference<ValueType> InValueA = InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InputParamA), InParams.OperatorSettings);
103 Объявляет — TDataReadReference<ValueType> InValueB = InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InputParamB), InParams.OperatorSettings);
104 Объявляет — FEnumTriggerComparisonTypeReadRef InComparison = InputData.GetOrCreateDefaultDataReadReference<FEnumTriggerComparisonType>(METASOUND_GET_PARAM_NAME(InputCompareType), InParams.OperatorSettings);
106 Возвращает MakeUnique<TTriggerCompareNodeOperator<ValueType>>(InParams.OperatorSettings, InOnTriggerCompare, InValueA, InValueB, InComparison)
```

<a id="sym-693111"></a>

## Metasound::TTriggerCompareNodeOperator::TTriggerCompareNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 111 · function

```
Metasound::TTriggerCompareNodeOperator::TTriggerCompareNodeOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InOnCompareTrigger,const TDataReadReference<ValueType> & InValueA,const TDataReadReference<ValueType> & InValueB,const FEnumTriggerComparisonTypeReadRef & InTriggerComparisonType)
```

AST · строки 111–124

```
117 Инициализирует — : OnCompareTrigger(InOnCompareTrigger) , ValueA(InValueA) , ValueB(InValueB) , TriggerComparisonType(InTriggerComparisonType) , TriggerOutOnTrue(FTriggerWriteRef::CreateNew(InSettings)) , TriggerOutOnFalse(FTriggerWriteRef::CreateNew(InSettings))
123 Пустое тело функции.
```

<a id="sym-693112"></a>

## Metasound::TTriggerCompareNodeOperator::~TTriggerCompareNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 126 · prototype

```
Metasound::TTriggerCompareNodeOperator::~TTriggerCompareNodeOperator()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693113"></a>

## Metasound::TTriggerCompareNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 128 · function

```
void Metasound::TTriggerCompareNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 128–136

```
130 Объявляет — using namespace TriggerCompareVertexNames;
132 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputCompare), OnCompareTrigger)
133 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputParamA), ValueA)
134 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputParamB), ValueB)
135 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputCompareType), TriggerComparisonType)
```

<a id="sym-693114"></a>

## Metasound::TTriggerCompareNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 138 · function

```
void Metasound::TTriggerCompareNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 138–144

```
140 Объявляет — using namespace TriggerCompareVertexNames;
142 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnTrue), TriggerOutOnTrue)
143 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnFalse), TriggerOutOnFalse)
```

<a id="sym-693115"></a>

## Metasound::TTriggerCompareNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 146 · function

```
void Metasound::TTriggerCompareNodeOperator::Execute()
```

AST · строки 146–193

```
148 Вызывает TriggerOutOnTrue->AdvanceBlock()
149 Вызывает TriggerOutOnFalse->AdvanceBlock()
151 Вызывает OnCompareTrigger->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { ValueType CurrValA = *ValueA; ValueType CurrValB = *ValueB; bool bIsTrue = false; switch (*TriggerComparisonType) { case ETriggerComparisonType::Equals: bIsTrue = (CurrValA == CurrValB); break; case ETriggerComparisonType::NotEquals: bIsTrue = (CurrValA != CurrValB); break; case ETriggerComparisonType::LessThan: bIsTrue = (CurrValA < CurrValB); break; case ETriggerComparisonType::GreaterThan: bIsTrue = (CurrValA > CurrValB); break; case ETriggerComparisonType::LessThanOrEquals: bIsTrue = (CurrValA <= CurrValB); break; case ETriggerComparisonType::GreaterThanOrEquals: bIsTrue = (CurrValA >= CurrValB); break; } if (bIsTrue) { TriggerOutOnTrue->TriggerFrame(StartFrame); } else { TriggerOutOnFalse->TriggerFrame(StartFrame); } } )
```

<a id="sym-693116"></a>

## Metasound::TTriggerCompareNodeOperator::Execute::__anond20517a60202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 153 · function

```
Metasound::TTriggerCompareNodeOperator::Execute::__anond20517a60202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 153–154

```
152 Захват лямбды — [&]
153 Пустое тело функции.
```

<a id="sym-693117"></a>

## Metasound::TTriggerCompareNodeOperator::Execute::__anond20517a60302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 156 · function

```
Metasound::TTriggerCompareNodeOperator::Execute::__anond20517a60302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 156–191

```
155 Захват лямбды — [this]
157 Объявляет — ValueType CurrValA = *ValueA;
158 Объявляет — ValueType CurrValB = *ValueB;
159 Объявляет — bool bIsTrue = false;
161 Выбор ветви — switch (*TriggerComparisonType)
163   Ветка ETriggerComparisonType::Equals
164     Записывает в bIsTrue значение (CurrValA == CurrValB)
165     Выходит из ближайшего цикла или switch — break;
166   Ветка ETriggerComparisonType::NotEquals
167     Записывает в bIsTrue значение (CurrValA != CurrValB)
168     Выходит из ближайшего цикла или switch — break;
169   Ветка ETriggerComparisonType::LessThan
170     Записывает в bIsTrue значение (CurrValA < CurrValB)
171     Выходит из ближайшего цикла или switch — break;
172   Ветка ETriggerComparisonType::GreaterThan
173     Записывает в bIsTrue значение (CurrValA > CurrValB)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ETriggerComparisonType::LessThanOrEquals
176     Записывает в bIsTrue значение (CurrValA <= CurrValB)
177     Выходит из ближайшего цикла или switch — break;
178   Ветка ETriggerComparisonType::GreaterThanOrEquals
179     Записывает в bIsTrue значение (CurrValA >= CurrValB)
180     Выходит из ближайшего цикла или switch — break;
183 Если (bIsTrue)
185   Вызывает TriggerOutOnTrue->TriggerFrame(StartFrame)
187 Иначе
189   Вызывает TriggerOutOnFalse->TriggerFrame(StartFrame)
```

<a id="sym-693118"></a>

## Metasound::TTriggerCompareNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerCompareNode.h, строка 195 · function

```
void Metasound::TTriggerCompareNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 195–199

```
197 Вызывает TriggerOutOnTrue->Reset()
198 Вызывает TriggerOutOnFalse->Reset()
```

<a id="sym-693119"></a>

## Metasound::FTriggerRepeatNode::FTriggerRepeatNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerRepeatNode.h, строка 24 · prototype

```
UE_API Metasound::FTriggerRepeatNode::FTriggerRepeatNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692774)

<a id="sym-693120"></a>

## Metasound::FTriggerRepeatNode::FTriggerRepeatNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerRepeatNode.h, строка 25 · prototype

```
UE_API Metasound::FTriggerRepeatNode::FTriggerRepeatNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692775)

<a id="sym-693121"></a>

## Metasound::FTriggerRepeatNode::~FTriggerRepeatNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerRepeatNode.h, строка 27 · prototype

```
Metasound::FTriggerRepeatNode::~FTriggerRepeatNode()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693122"></a>

## Metasound::FTriggerRepeatNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerRepeatNode.h, строка 29 · prototype

```
UE_API FNodeClassMetadata Metasound::FTriggerRepeatNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692776)

<a id="sym-693123"></a>

## Metasound::FTriggerToggleNode::FTriggerToggleNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerToggleNode.h, строка 24 · prototype

```
UE_API Metasound::FTriggerToggleNode::FTriggerToggleNode(const FNodeInitData & InInitData)
```

[Разбор связанной реализации](symbols-0693.md#sym-692861)

<a id="sym-693124"></a>

## Metasound::FTriggerToggleNode::FTriggerToggleNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerToggleNode.h, строка 26 · prototype

```
UE_API Metasound::FTriggerToggleNode::FTriggerToggleNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InMetadata)
```

[Разбор связанной реализации](symbols-0693.md#sym-692862)

<a id="sym-693125"></a>

## Metasound::FTriggerToggleNode::~FTriggerToggleNode

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerToggleNode.h, строка 28 · prototype

```
Metasound::FTriggerToggleNode::~FTriggerToggleNode()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693126"></a>

## Metasound::FTriggerToggleNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundTriggerToggleNode.h, строка 30 · prototype

```
UE_API FNodeClassMetadata Metasound::FTriggerToggleNode::CreateNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0693.md#sym-692863)

<a id="sym-693127"></a>

## Metasound::MetasoundValueNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 21 · prototype

```
FNodeClassMetadata Metasound::MetasoundValueNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

[Разбор связанной реализации](symbols-0693.md#sym-692864)

<a id="sym-693128"></a>

## Metasound::TValueOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 39 · function

```
const FVertexInterface & Metasound::TValueOperator::GetDefaultInterface()
```

Границы Ctags · строки 39–58

```
41 Объявляет — using namespace ValueVertexNames;
43 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSetTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetTrigger)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputInitValue)), TInputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTargetValue)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSet)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnReset)), TOutputDataVertex<ValueType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputValue)) ) );
57 Возвращает DefaultInterface
```

<a id="sym-693129"></a>

## Metasound::TValueOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 60 · function

```
const FNodeClassMetadata & Metasound::TValueOperator::GetNodeInfo()
```

Границы Ctags · строки 60–75

```
62 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName DataTypeName = GetMetasoundDataTypeName<ValueType>(); const FName OperatorName = "Value"; const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ValueDisplayNamePattern", "Value ({0})", GetMetasoundDataTypeDisplayText<ValueType>()); const FText NodeDescription = METASOUND_LOCTEXT("ValueDescription", "Allows setting a value to output on trigger."); const FVertexInterface NodeInterface = GetDefaultInterface(); return MetasoundValueNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
73 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
74 Возвращает Metadata
```

<a id="sym-693130"></a>

## Metasound::TValueOperator::GetNodeInfo::__anon8d7ae5c80102

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 63 · function

```
FNodeClassMetadata Metasound::TValueOperator::GetNodeInfo::__anon8d7ae5c80102()
```

Лямбда AST · строки 63–71

```
62 Захват лямбды — []
64 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<ValueType>();
65 Объявляет — const FName OperatorName = "Value";
66 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("ValueDisplayNamePattern", "Value ({0})", GetMetasoundDataTypeDisplayText<ValueType>());
67 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("ValueDescription", "Allows setting a value to output on trigger.");
68 Объявляет — const FVertexInterface NodeInterface = GetDefaultInterface();
70 Возвращает MetasoundValueNodePrivate::CreateNodeClassMetadata(DataTypeName, OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-693131"></a>

## Metasound::TValueOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 77 · function

```
TUniquePtr<IOperator> Metasound::TValueOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 77–89

```
79 Объявляет — using namespace ValueVertexNames;
81 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
83 Объявляет — FTriggerReadRef SetTrigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputSetTrigger), InParams.OperatorSettings);
84 Объявляет — FTriggerReadRef ResetTrigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputResetTrigger), InParams.OperatorSettings);
85 Объявляет — TDataReadReference<ValueType> InitValue = InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InputInitValue), InParams.OperatorSettings);
86 Объявляет — TDataReadReference<ValueType> TargetValue = InputData.GetOrCreateDefaultDataReadReference<ValueType>(METASOUND_GET_PARAM_NAME(InputTargetValue), InParams.OperatorSettings);
88 Возвращает MakeUnique<TValueOperator<ValueType>>(InParams.OperatorSettings, SetTrigger, ResetTrigger, InitValue, TargetValue)
```

<a id="sym-693132"></a>

## Metasound::TValueOperator::TValueOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 92 · function

```
Metasound::TValueOperator::TValueOperator(const FOperatorSettings & InSettings,const FTriggerReadRef & InSetTrigger,const FTriggerReadRef & InResetTrigger,const TDataReadReference<ValueType> & InInitValue,const TDataReadReference<ValueType> & InTargetValue)
```

AST · строки 92–102

```
93 Инициализирует — : SetTrigger(InSetTrigger) , ResetTrigger(InResetTrigger) , InitValue(InInitValue) , TargetValue(InTargetValue) , OutputValue(TDataWriteReferenceFactory<ValueType>::CreateAny(InSettings)) , TriggerOnSet(FTriggerWriteRef::CreateNew(InSettings)) , TriggerOnReset(FTriggerWriteRef::CreateNew(InSettings))
101 Записывает в *OutputValue значение *InitValue
```

<a id="sym-693133"></a>

## Metasound::TValueOperator::~TValueOperator

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 104 · prototype

```
Metasound::TValueOperator::~TValueOperator()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693134"></a>

## Metasound::TValueOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 107 · function

```
void Metasound::TValueOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 107–114

```
109 Объявляет — using namespace ValueVertexNames;
110 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSetTrigger), SetTrigger)
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetTrigger), ResetTrigger)
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputInitValue), InitValue)
113 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTargetValue), TargetValue)
```

<a id="sym-693135"></a>

## Metasound::TValueOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 116 · function

```
void Metasound::TValueOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–122

```
118 Объявляет — using namespace ValueVertexNames;
119 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnSet), TriggerOnSet)
120 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputOnReset), TriggerOnReset)
121 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-693136"></a>

## Metasound::TValueOperator::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 124 · function

```
FDataReferenceCollection Metasound::TValueOperator::GetInputs() const
```

AST · строки 124–130

```
128 Вызывает checkNoEntry()
129 Возвращает {}
```

<a id="sym-693137"></a>

## Metasound::TValueOperator::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 132 · function

```
FDataReferenceCollection Metasound::TValueOperator::GetOutputs() const
```

AST · строки 132–138

```
136 Вызывает checkNoEntry()
137 Возвращает {}
```

<a id="sym-693138"></a>

## Metasound::TValueOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 142 · function

```
void Metasound::TValueOperator::Execute()
```

AST · строки 142–177

```
144 Вызывает TriggerOnReset->AdvanceBlock()
145 Вызывает TriggerOnSet->AdvanceBlock()
147 Если (*ResetTrigger)
149   Записывает в *OutputValue значение *InitValue
152 Если (*SetTrigger)
154   Записывает в *OutputValue значение *TargetValue
157 Вызывает ResetTrigger->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { TriggerOnReset->TriggerFrame(StartFrame); } )
167 Вызывает SetTrigger->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { TriggerOnSet->TriggerFrame(StartFrame); } )
```

<a id="sym-693139"></a>

## Metasound::TValueOperator::Execute::__anon8d7ae5c80202

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 159 · function

```
Metasound::TValueOperator::Execute::__anon8d7ae5c80202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 159–160

```
158 Захват лямбды — [&]
159 Пустое тело функции.
```

<a id="sym-693140"></a>

## Metasound::TValueOperator::Execute::__anon8d7ae5c80302

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 162 · function

```
Metasound::TValueOperator::Execute::__anon8d7ae5c80302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this]
163 Вызывает TriggerOnReset->TriggerFrame(StartFrame)
```

<a id="sym-693141"></a>

## Metasound::TValueOperator::Execute::__anon8d7ae5c80402

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 169 · function

```
Metasound::TValueOperator::Execute::__anon8d7ae5c80402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 169–170

```
168 Захват лямбды — [&]
169 Пустое тело функции.
```

<a id="sym-693142"></a>

## Metasound::TValueOperator::Execute::__anon8d7ae5c80502

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 172 · function

```
Metasound::TValueOperator::Execute::__anon8d7ae5c80502(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this]
173 Вызывает TriggerOnSet->TriggerFrame(StartFrame)
```

<a id="sym-693143"></a>

## Metasound::TValueOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/MetasoundValueNode.h, строка 179 · function

```
void Metasound::TValueOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 179–184

```
181 Вызывает TriggerOnSet->Reset()
182 Вызывает TriggerOnReset->Reset()
183 Записывает в *OutputValue значение *InitValue
```

<a id="sym-693144"></a>

## Metasound::FNumberedFileCache::FNumberedFileCache

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/NumberedFileCache.h, строка 17 · function

```
Metasound::FNumberedFileCache::FNumberedFileCache(const FString & InRootPath,const FString & InExt,IFileManager & InFileSystem)
```

AST · строки 17–21

```
18 Инициализирует — : RootPath{ InRootPath }, FileExtention{ InExt }, FileSystem {InFileSystem}
20 Вызывает CacheFilenames()
```

<a id="sym-693145"></a>

## Metasound::FNumberedFileCache::GenerateNextNumberedFilename

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/NumberedFileCache.h, строка 23 · function

```
FString Metasound::FNumberedFileCache::GenerateNextNumberedFilename(const FString & InPrefix)
```

AST · строки 23–32

```
25 Объявляет — FScopeLock Lock{ &Cs };
26 Объявляет — uint32& CurrentMax = FileIndexMap.FindOrAdd(InPrefix.ToUpper());
27 Объявляет — FString Filename{ InPrefix };
28 Вызывает Filename.Append(*Separator)
29 Вызывает Filename.AppendInt(++CurrentMax)
30 Вызывает Filename.Append(*FileExtention)
31 Возвращает RootPath / Filename
```

<a id="sym-693146"></a>

## Metasound::FNumberedFileCache::CacheFilenames

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/Public/NumberedFileCache.h, строка 36 · function

```
void Metasound::FNumberedFileCache::CacheFilenames()
```

AST · строки 36–63

```
38 Объявляет — FScopeLock Lock{ &Cs };
41 Объявляет — TArray<FString> Files;
42 Вызывает FileSystem.FindFiles(Files , *RootPath, *FileExtention)
43 Перебор — for (const FString& i : Files)
45   Объявляет — FString Prefix, Postfix;
46   Если (i.Split(Separator, &Prefix, &Postfix, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
48     Объявляет — FString NumberString = FPaths::GetBaseFilename(Postfix);
49     Если (FCString::IsNumeric(*NumberString))
51       Объявляет — int32 Number = FCString::Atoi(*NumberString);
52       Если (Number >= 0)
54         Объявляет — uint32& CurrentMax = FileIndexMap.FindOrAdd(*Prefix.ToUpper());
55         Если (static_cast<uint32>(Number) > CurrentMax)
57           Записывает в CurrentMax значение static_cast<uint32>(Number)
```

<a id="sym-693147"></a>

## FGDKPackageChunkInstallModule::FGDKPackageChunkInstallModule

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 33 · function

```
FGDKPackageChunkInstallModule::FGDKPackageChunkInstallModule()
```

AST · строки 33–45

```
34 Инициализирует — : bWantSystemCreation(true)
36 Ветка препроцессора — #if WITH_EDITOR
38   Вызывает IGDKRuntimeModule::Get().GetOnTeardownForPIE().AddRaw( this, &FGDKPackageChunkInstallModule::OnTeardownForPIE )
42 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
43   Вызывает IGDKPackageManifestModule::Get()
```

<a id="sym-693148"></a>

## FGDKPackageChunkInstallModule::ShutdownModule

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 47 · function

```
void FGDKPackageChunkInstallModule::ShutdownModule()
```

AST · строки 47–57

```
49 Вызывает ChunkInstaller.Reset()
51 Ветка препроцессора — #if WITH_EDITOR
52   Если (IGDKRuntimeModule* GDKRuntime = IGDKRuntimeModule::TryGet())
54     Вызывает GDKRuntime->GetOnTeardownForPIE().RemoveAll(this)
```

<a id="sym-693149"></a>

## FGDKPackageChunkInstallModule::GetPlatformChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 59 · function

```
IPlatformChunkInstall * FGDKPackageChunkInstallModule::GetPlatformChunkInstall()
```

AST · строки 59–74

```
62 Если (!IGDKRuntimeModule::Get().IsAvailable())
64   Записывает в bWantSystemCreation значение false
67 Если (bWantSystemCreation)
69   Записывает в bWantSystemCreation значение false
70   Вызывает ChunkInstaller.Reset(new FGDKPlatformChunkInstall())
73 Возвращает ChunkInstaller.Get()
```

<a id="sym-693150"></a>

## FGDKPackageChunkInstallModule::OnTeardownForPIE

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 77 · function

```
void FGDKPackageChunkInstallModule::OnTeardownForPIE()
```

AST · строки 77–81

```
79 Вызывает ChunkInstaller.Reset()
80 Записывает в bWantSystemCreation значение true
```

<a id="sym-693151"></a>

## FGDKPackageChunkInstallModule::DebugInstallXPackageCallback

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 86 · function

```
void CALLBACK FGDKPackageChunkInstallModule::DebugInstallXPackageCallback(void *,XPackageInstallationMonitorHandle Handle)
```

AST · строки 86–96

```
88 Объявляет — XPackageInstallationProgress Progress;
89 Вызывает XPackageGetInstallationProgress(Handle, &Progress)
90 Вызывает UE_LOGF(LogChunkInstaller, Log, "XPackage debug chunk installing %llu / %llu", Progress.installedBytes, Progress.totalBytes )
91 Если (Progress.completed)
93   Вызывает UE_LOGF(LogChunkInstaller, Log, "XPackage debug chunk installed" )
94   Вызывает XPackageCloseInstallationMonitorHandle(Handle)
```

<a id="sym-693152"></a>

## FGDKPackageChunkInstallModule::DebugInstallXPackageChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 98 · function

```
void FGDKPackageChunkInstallModule::DebugInstallXPackageChunk(XPackageChunkSelector & Selector)
```

AST · строки 98–117

```
100 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
102 Объявляет — char PackageIdentifier[XPACKAGE_IDENTIFIER_MAX_LENGTH];
103 Вызывает XPackageGetCurrentProcessPackageIdentifier(XPACKAGE_IDENTIFIER_MAX_LENGTH, PackageIdentifier)
105 Объявляет — XPackageInstallationMonitorHandle Handle = nullptr;
106 Объявляет — HRESULT hr = XPackageInstallChunks(PackageIdentifier, 1, &Selector, 100, true, FGDKAsyncTaskQueue::GetGenericQueue(), &Handle);
107 Если (SUCCEEDED(hr))
109   Объявляет — XTaskQueueRegistrationToken Token;
110   Записывает в hr значение XPackageRegisterInstallationProgressChanged( Handle, nullptr, DebugInstallXPackageCallback, &Token)
111   Если (FAILED(hr))
113     Вызывает XPackageCloseInstallationMonitorHandle(Handle)
116 Вызывает UE_CLOGF(FAILED(hr), LogChunkInstaller, Warning, "XPackageInstallChunks failed : 0x%X", hr )
```

<a id="sym-693153"></a>

## FGDKPackageChunkInstallModule::DebugUninstallXPackageChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 119 · function

```
void FGDKPackageChunkInstallModule::DebugUninstallXPackageChunk(XPackageChunkSelector & Selector)
```

AST · строки 119–125

```
121 Объявляет — char PackageIdentifier[XPACKAGE_IDENTIFIER_MAX_LENGTH];
122 Вызывает XPackageGetCurrentProcessPackageIdentifier(XPACKAGE_IDENTIFIER_MAX_LENGTH, PackageIdentifier)
123 Объявляет — HRESULT hr = XPackageUninstallChunks(PackageIdentifier, 1, &Selector );
124 Вызывает UE_CLOGF(FAILED(hr), LogChunkInstaller, Warning, "XPackageUninstallChunks failed : 0x%X", hr )
```

<a id="sym-693154"></a>

## __anon30657c030102

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 135 · function

```
__anon30657c030102()
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — []
136 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::GetModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
137 Если (Module != nullptr && Module->ChunkInstaller.IsValid())
139   Вызывает Module->ChunkInstaller->DebugDumpChunkState()
```

<a id="sym-693155"></a>

## __anon30657c030202

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 149 · function

```
__anon30657c030202(const TArray<FString>& Args)
```

Лямбда AST · строки 149–157

```
148 Захват лямбды — []
150 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::GetModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
151 Если (Module != nullptr && Module->ChunkInstaller.IsValid() && Args.Num() > 0)
153   Объявляет — TArray<FName> NamedChunks;
154   Перебор — for (const FString& Arg : Args)
154     Вызывает NamedChunks.Add(FName(*Arg))
155   Вызывает Module->ChunkInstaller->InstallNamedChunks(NamedChunks)
```

<a id="sym-693156"></a>

## __anon30657c030302

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 165 · function

```
__anon30657c030302(const TArray<FString>& Args)
```

Лямбда AST · строки 165–173

```
164 Захват лямбды — []
166 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::GetModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
167 Если (Module != nullptr && Module->ChunkInstaller.IsValid() && Args.Num() > 0)
169   Объявляет — TArray<FName> NamedChunks;
170   Перебор — for (const FString& Arg : Args)
170     Вызывает NamedChunks.Add(FName(*Arg))
171   Вызывает Module->ChunkInstaller->UninstallNamedChunks(NamedChunks)
```

<a id="sym-693157"></a>

## __anon30657c030402

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 181 · function

```
__anon30657c030402()
```

Лямбда AST · строки 181–225

```
180 Захват лямбды — []
182 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
184 Объявляет — auto EnumPackageCallback = [](void* Context, const XPackageDetails* Details) { //dump package details UE_LOGF(LogChunkInstaller, Log, "-------------" ); UE_LOGF(LogChunkInstaller, Log, "Found %ls package:", Details->kind == XPackageKind::Content ? TEXT("Content") : TEXT("Game")); UE_LOGF(LogChunkInstaller, Log, "\tIdentifier:   %ls", *BytesToHex((uint8*)Details->packageIdentifier,XPACKAGE_IDENTIFIER_MAX_LENGTH) ); UE_LOGF(LogChunkInstaller, Log, "\tVersion:      %d.%d.%d.%d", Details->version.major, Details->version.minor, Details->version.build, Details->version.revision ); UE_LOGF(LogChunkInstaller, Log, "\tDisplay Name: %ls", Details->displayName ? UTF8_TO_TCHAR(Details->displayName) : TEXT("<none>") ); UE_LOGF(LogChunkInstaller, Log, "\tDescription:  %ls", Details->description ? UTF8_TO_TCHAR(Details->description) : TEXT("<none>") ); UE_LOGF(LogChunkInstaller, Log, "\tPublisher:    %ls", Details->publisher ? UTF8_TO_TCHAR(Details->publisher) : TEXT("<none>") ); UE_LOGF(LogChunkInstaller, Log, "\tStoreId:      %ls", Details->storeId ? UTF8_TO_TCHAR(Details->storeId) : TEXT("<none>") ); UE_LOGF(LogChunkInstaller, Log, "\tInstalling:   %ls", *LexToString(Details->installing) ); // dump out the status of all known chunks in the package UE_LOGF(LogChunkInstaller, Log, "\tChunks:" ); auto EnumChunkCallback = [](void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability) { UE_LOGF(LogChunkInstaller, Log, "\t\tChunk %-32ls %ls", *LexToString(*Selector), *LexToString(Availability) ); return true; }; XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Chunk, Context, EnumChunkCallback ); XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Language, Context, EnumChunkCallback ); XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Tag, Context, EnumChunkCallback ); XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Feature, Context, EnumChunkCallback ); UE_LOGF(LogChunkInstaller, Log, "-------------" ); return true; };
213 Вызывает UE_LOGF(LogChunkInstaller, Log, "All XPackages:" )
214 Если (XPackageEnumeratePackages( XPackageKind::Game, XPackageEnumerationScope::ThisAndRelated, nullptr, EnumPackageCallback ) == E_GAMEPACKAGE_NO_STORE_ID)
217   Вызывает UE_LOGF(LogChunkInstaller, Log, "(title has no store Id - just showing this package" )
218   Вызывает XPackageEnumeratePackages( XPackageKind::Game, XPackageEnumerationScope::ThisOnly, nullptr, EnumPackageCallback )
220 Иначе
223   Вызывает XPackageEnumeratePackages( XPackageKind::Content, XPackageEnumerationScope::ThisAndRelated, nullptr, EnumPackageCallback )
```

<a id="sym-693158"></a>

## __anon30657c030402::__anon30657c030502

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 185 · function

```
__anon30657c030402::__anon30657c030502(void* Context, const XPackageDetails* Details)
```

Лямбда AST · строки 185–210

```
184 Захват лямбды — []
187 Вызывает UE_LOGF(LogChunkInstaller, Log, "-------------" )
188 Вызывает UE_LOGF(LogChunkInstaller, Log, "Found %ls package:", Details->kind == XPackageKind::Content ? TEXT("Content") : TEXT("Game"))
189 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tIdentifier:   %ls", *BytesToHex((uint8*)Details->packageIdentifier,XPACKAGE_IDENTIFIER_MAX_LENGTH) )
190 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tVersion:      %d.%d.%d.%d", Details->version.major, Details->version.minor, Details->version.build, Details->version.revision )
191 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tDisplay Name: %ls", Details->displayName ? UTF8_TO_TCHAR(Details->displayName) : TEXT("<none>") )
192 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tDescription:  %ls", Details->description ? UTF8_TO_TCHAR(Details->description) : TEXT("<none>") )
193 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tPublisher:    %ls", Details->publisher ? UTF8_TO_TCHAR(Details->publisher) : TEXT("<none>") )
194 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tStoreId:      %ls", Details->storeId ? UTF8_TO_TCHAR(Details->storeId) : TEXT("<none>") )
195 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tInstalling:   %ls", *LexToString(Details->installing) )
198 Вызывает UE_LOGF(LogChunkInstaller, Log, "\tChunks:" )
199 Объявляет — auto EnumChunkCallback = [](void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability) { UE_LOGF(LogChunkInstaller, Log, "\t\tChunk %-32ls %ls", *LexToString(*Selector), *LexToString(Availability) ); return true; };
204 Вызывает XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Chunk, Context, EnumChunkCallback )
205 Вызывает XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Language, Context, EnumChunkCallback )
206 Вызывает XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Tag, Context, EnumChunkCallback )
207 Вызывает XPackageEnumerateChunkAvailability( Details->packageIdentifier, XPackageChunkSelectorType::Feature, Context, EnumChunkCallback )
208 Вызывает UE_LOGF(LogChunkInstaller, Log, "-------------" )
209 Возвращает true
```

<a id="sym-693159"></a>

## __anon30657c030402::__anon30657c030502::__anon30657c030602

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 200 · function

```
__anon30657c030402::__anon30657c030502::__anon30657c030602(void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability)
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — []
201 Вызывает UE_LOGF(LogChunkInstaller, Log, "\t\tChunk %-32ls %ls", *LexToString(*Selector), *LexToString(Availability) )
202 Возвращает true
```

<a id="sym-693160"></a>

## __anon30657c030702

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 234 · function

```
__anon30657c030702(const TArray<FString>& Args)
```

Лямбда AST · строки 234–244

```
233 Захват лямбды — []
235 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
236 Если (Module != nullptr && Args.Num() == 1)
238   Объявляет — FTCHARToUTF8 UTF8Arg(*Args[0]);
239   Объявляет — XPackageChunkSelector Selector;
240   Записывает в Selector.type значение XPackageChunkSelectorType::Language
241   Записывает в Selector.language значение UTF8Arg.Get()
242   Вызывает Module->DebugInstallXPackageChunk(Selector)
```

<a id="sym-693161"></a>

## __anon30657c030802

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 251 · function

```
__anon30657c030802(const TArray<FString>& Args)
```

Лямбда AST · строки 251–261

```
250 Захват лямбды — []
252 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
253 Если (Module != nullptr && Args.Num() == 1)
255   Объявляет — FTCHARToUTF8 UTF8Arg(*Args[0]);
256   Объявляет — XPackageChunkSelector Selector;
257   Записывает в Selector.type значение XPackageChunkSelectorType::Tag
258   Записывает в Selector.tag значение UTF8Arg.Get()
259   Вызывает Module->DebugInstallXPackageChunk(Selector)
```

<a id="sym-693162"></a>

## __anon30657c030902

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 268 · function

```
__anon30657c030902(const TArray<FString>& Args)
```

Лямбда AST · строки 268–277

```
267 Захват лямбды — []
269 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
270 Если (Module != nullptr && Args.Num() == 1)
272   Объявляет — XPackageChunkSelector Selector;
273   Записывает в Selector.type значение XPackageChunkSelectorType::Chunk
274   Записывает в Selector.chunkId значение FCString::Atoi(*Args[0])
275   Вызывает Module->DebugInstallXPackageChunk(Selector)
```

<a id="sym-693163"></a>

## __anon30657c030a02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 284 · function

```
__anon30657c030a02(const TArray<FString>& Args)
```

Лямбда AST · строки 284–294

```
283 Захват лямбды — []
285 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
286 Если (Module != nullptr && Args.Num() == 1)
288   Объявляет — FTCHARToUTF8 UTF8Arg(*Args[0]);
289   Объявляет — XPackageChunkSelector Selector;
290   Записывает в Selector.type значение XPackageChunkSelectorType::Feature
291   Записывает в Selector.feature значение UTF8Arg.Get()
292   Вызывает Module->DebugInstallXPackageChunk(Selector)
```

<a id="sym-693164"></a>

## __anon30657c030b02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 301 · function

```
__anon30657c030b02(const TArray<FString>& Args)
```

Лямбда AST · строки 301–311

```
300 Захват лямбды — []
302 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
303 Если (Module != nullptr && Args.Num() == 1)
305   Объявляет — FTCHARToUTF8 UTF8Arg(*Args[0]);
306   Объявляет — XPackageChunkSelector Selector;
307   Записывает в Selector.type значение XPackageChunkSelectorType::Language
308   Записывает в Selector.language значение UTF8Arg.Get()
309   Вызывает Module->DebugUninstallXPackageChunk(Selector)
```

<a id="sym-693165"></a>

## __anon30657c030c02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 318 · function

```
__anon30657c030c02(const TArray<FString>& Args)
```

Лямбда AST · строки 318–328

```
317 Захват лямбды — []
319 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
320 Если (Module != nullptr && Args.Num() == 1)
322   Объявляет — FTCHARToUTF8 UTF8Arg(*Args[0]);
323   Объявляет — XPackageChunkSelector Selector;
324   Записывает в Selector.type значение XPackageChunkSelectorType::Tag
325   Записывает в Selector.tag значение UTF8Arg.Get()
326   Вызывает Module->DebugUninstallXPackageChunk(Selector)
```

<a id="sym-693166"></a>

## __anon30657c030d02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 335 · function

```
__anon30657c030d02(const TArray<FString>& Args)
```

Лямбда AST · строки 335–344

```
334 Захват лямбды — []
336 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
337 Если (Module != nullptr && Args.Num() == 1)
339   Объявляет — XPackageChunkSelector Selector;
340   Записывает в Selector.type значение XPackageChunkSelectorType::Chunk
341   Записывает в Selector.chunkId значение FCString::Atoi(*Args[0])
342   Вызывает Module->DebugUninstallXPackageChunk(Selector)
```

<a id="sym-693167"></a>

## __anon30657c030e02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 351 · function

```
__anon30657c030e02(const TArray<FString>& Args)
```

Лямбда AST · строки 351–361

```
350 Захват лямбды — []
352 Объявляет — FGDKPackageChunkInstallModule* Module = FModuleManager::LoadModulePtr<FGDKPackageChunkInstallModule>("GDKPackageChunkInstall");
353 Если (Module != nullptr && Args.Num() == 1)
355   Объявляет — FTCHARToUTF8 UTF8Arg(*Args[0]);
356   Объявляет — XPackageChunkSelector Selector;
357   Записывает в Selector.type значение XPackageChunkSelectorType::Feature
358   Записывает в Selector.feature значение UTF8Arg.Get()
359   Вызывает Module->DebugUninstallXPackageChunk(Selector)
```

<a id="sym-693168"></a>

## FGDKPackageChunkInstallModule::GetPlatformChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 370 · function

```
IPlatformChunkInstall * FGDKPackageChunkInstallModule::GetPlatformChunkInstall()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 370–370

```
370 Возвращает nullptr
```

<a id="sym-693169"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPackageChunkInstallModule.cpp, строка 376 · prototype

```
IMPLEMENT_MODULE(FGDKPackageChunkInstallModule,GDKPackageChunkInstall)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-693170"></a>

## ToUnrealChunkID

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 45 · function

```
uint32 ToUnrealChunkID(uint32 PackageChunkId)
```

AST · строки 45–45

```
45 Возвращает PackageChunkId - ChunkIDOffset
```

<a id="sym-693171"></a>

## FromUnrealChunkID

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 46 · function

```
uint32 FromUnrealChunkID(uint32 UnrealChunkID)
```

AST · строки 46–46

```
46 Возвращает UnrealChunkID + ChunkIDOffset
```

<a id="sym-693172"></a>

## FGDKPlatformChunkInstall::FGDKPlatformChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 50 · function

```
FGDKPlatformChunkInstall::FGDKPlatformChunkInstall()
```

AST · строки 50–87

```
52 Вызывает UE_LOGF(LogChunkInstaller, Display, "GDK platform chunk installer created")
54 Объявляет — HRESULT hResult;
57 Записывает в bIsPackaged значение XPackageIsPackagedProcess()
58 Если (!bIsPackaged)
60   Вызывает UE_LOGF( LogChunkInstaller, Log, "not a packaged process - no chunk installation required" )
61   Завершает вызов без значения
65 Вызывает FMemory::Memzero(PackageIdentifier)
66 Записывает в hResult значение XPackageGetCurrentProcessPackageIdentifier(XPACKAGE_IDENTIFIER_MAX_LENGTH, PackageIdentifier)
67 Вызывает UE_CLOGF( FAILED(hResult), LogChunkInstaller, Fatal, "Failed to get process package identifier. 0x%X", hResult )
69 Ветка препроцессора — #if !WITH_CHUNKINSTALL_ASYNC_INIT
70   Ветка препроцессора — #if USE_GDK_PACKAGE_MANIFEST_INIT
71     Вызывает CreateChunkDataFromPackageManifest()
72     Ветка препроцессора — #else
73       Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
76       Объявляет — auto EnumeratePackageCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; This->CreateChunkDataForPackage(*Details); return true; };
83       Записывает в hResult значение XPackageEnumeratePackages( XPackageKind::Game, XPackageEnumerationScope::ThisOnly, this, EnumeratePackageCallback )
84       Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumeratePackages failed: 0x%X", hResult)
```

<a id="sym-693173"></a>

## FGDKPlatformChunkInstall::FGDKPlatformChunkInstall::__anonf39ba8d60102

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 77 · function

```
FGDKPlatformChunkInstall::FGDKPlatformChunkInstall::__anonf39ba8d60102(void* Context, const XPackageDetails* Details)
```

Лямбда AST · строки 77–81

```
76 Захват лямбды — []
78 Объявляет — FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context;
79 Вызывает This->CreateChunkDataForPackage(*Details)
80 Возвращает true
```

<a id="sym-693174"></a>

## FGDKPlatformChunkInstall::~FGDKPlatformChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 91 · function

```
FGDKPlatformChunkInstall::~FGDKPlatformChunkInstall()
```

Передаёт управление RemoveFromTicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает RemoveFromTicker()
```

<a id="sym-693175"></a>

## FGDKPlatformChunkInstall::IsAvailable

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 97 · function

```
bool FGDKPlatformChunkInstall::IsAvailable() const
```

AST · строки 97–100

```
99 Возвращает bIsPackaged
```

<a id="sym-693176"></a>

## FGDKPlatformChunkInstall::MountPaks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 106 · function

```
bool FGDKPlatformChunkInstall::MountPaks(uint32 UnrealChunkID)
```

AST · строки 106–154

```
108 Вызывает UE_LOGF(LogChunkInstaller, Log, "Mounting pak files from chunk %i.", UnrealChunkID)
111 Объявляет — const TArray<FString> PakchunkFiles = IGDKPackageManifestModule::Get().GetPakFilesInChunk(UnrealChunkID);
112 Объявляет — bool bChunkMounted = true;
113 Перебор — for (const FString& PakchunkFile : PakchunkFiles)
115   Объявляет — FString PakLocation = TEXT("../../..") / PakchunkFile;
116   Вызывает PakLocation.ReplaceCharInline(TEXT('\\'), TEXT('/'))
117   Объявляет — IPakFile* PakFile = FCoreDelegates::MountPak.IsBound() ? FCoreDelegates::MountPak.Execute(PakLocation, INDEX_NONE) : nullptr;
119   Если (PakFile)
121     Вызывает UE_LOGF(LogChunkInstaller, Log, "Successfully mounted %ls", *PakchunkFile)
123   Иначе
125     Вызывает UE_LOGF(LogChunkInstaller, Log, "Failed to mount %ls", *PakchunkFile)
128   Обновляет bChunkMounted операцией &= с (PakFile != nullptr)
131 Объявляет — TFunction<void()> BroadcastDelegateFunc = [this, bChunkMounted, UnrealChunkID]() { if (bChunkMounted) { InstallDelegate.Broadcast(UnrealChunkID, true); } else { UE_LOGF(LogChunkInstaller, Warning, "Chunk %i couldn't be mounted.", UnrealChunkID); InstallDelegate.Broadcast(UnrealChunkID, false); } };
144 Если (IsInGameThread())
146   Вызывает BroadcastDelegateFunc()
148 Иначе
148   Если (FTaskGraphInterface::IsRunning())
150     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, BroadcastDelegateFunc)
153 Возвращает bChunkMounted
```

<a id="sym-693177"></a>

## FGDKPlatformChunkInstall::MountPaks::__anonf39ba8d60202

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 132 · function

```
FGDKPlatformChunkInstall::MountPaks::__anonf39ba8d60202()
```

Лямбда AST · строки 132–142

```
131 Захват лямбды — [this, bChunkMounted, UnrealChunkID]
133 Если (bChunkMounted)
135   Вызывает InstallDelegate.Broadcast(UnrealChunkID, true)
137 Иначе
139   Вызывает UE_LOGF(LogChunkInstaller, Warning, "Chunk %i couldn't be mounted.", UnrealChunkID)
140   Вызывает InstallDelegate.Broadcast(UnrealChunkID, false)
```

<a id="sym-693178"></a>

## FGDKPlatformChunkInstall::UnMountPaks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 156 · function

```
bool FGDKPlatformChunkInstall::UnMountPaks(uint32 UnrealChunkID)
```

AST · строки 156–187

```
158 Вызывает UE_LOGF(LogChunkInstaller, Log, "Unmounting pak files from chunk %i.", UnrealChunkID)
161 Объявляет — const TArray<FString> PakchunkFiles = IGDKPackageManifestModule::Get().GetPakFilesInChunk(UnrealChunkID);
162 Объявляет — bool bChunkUnmounted = true;
163 Перебор — for (const FString& PakchunkFile : PakchunkFiles)
165   Объявляет — FString PakLocation = TEXT("../../..") / PakchunkFile;
166   Вызывает PakLocation.ReplaceCharInline(TEXT('\\'), TEXT('/'))
167   Объявляет — bool bPakFileUnmounted = FCoreDelegates::OnUnmountPak.IsBound() ? FCoreDelegates::OnUnmountPak.Execute(PakLocation) : false;
169   Если (bPakFileUnmounted)
171     Вызывает UE_LOGF(LogChunkInstaller, Log, "Successfully unmounted %ls", *PakchunkFile)
173   Иначе
175     Вызывает UE_LOGF(LogChunkInstaller, Log, "Failed to unmount %ls", *PakchunkFile)
178   Обновляет bChunkUnmounted операцией &= с bPakFileUnmounted
181 Если (!bChunkUnmounted)
183   Вызывает UE_LOGF(LogChunkInstaller, Warning, "Streaming Install Chunk %i couldn't be unmounted.", UnrealChunkID)
186 Возвращает bChunkUnmounted
```

<a id="sym-693179"></a>

## FGDKPlatformChunkInstall::ExternalNotifyChunkAvailable

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 189 · function

```
void FGDKPlatformChunkInstall::ExternalNotifyChunkAvailable(uint32 PakchunkIndex)
```

AST · строки 189–206

```
191 Объявляет — uint32 UnrealChunkID = IGDKPackageManifestModule::Get().GetChunkIDFromPakchunkIndex(PakchunkIndex);
193 Объявляет — TFunction<void()> BroadcastDelegateFunc = [this, UnrealChunkID]() { InstallDelegate.Broadcast(UnrealChunkID, true); };
198 Если (IsInGameThread())
200   Вызывает BroadcastDelegateFunc()
202 Иначе
202   Если (FTaskGraphInterface::IsRunning())
204     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, BroadcastDelegateFunc)
```

<a id="sym-693180"></a>

## FGDKPlatformChunkInstall::ExternalNotifyChunkAvailable::__anonf39ba8d60302

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 194 · function

```
FGDKPlatformChunkInstall::ExternalNotifyChunkAvailable::__anonf39ba8d60302()
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [this, UnrealChunkID]
195 Вызывает InstallDelegate.Broadcast(UnrealChunkID, true)
```

<a id="sym-693181"></a>

## FGDKPlatformChunkInstall::PrioritizePakchunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 208 · function

```
bool FGDKPlatformChunkInstall::PrioritizePakchunk(int32 PakchunkIndex,EChunkPriority::Type Priority)
```

AST · строки 208–212

```
210 Объявляет — int32 UnrealChunkID = IGDKPackageManifestModule::Get().GetChunkIDFromPakchunkIndex(PakchunkIndex);
211 Возвращает PrioritizeChunk(UnrealChunkID, Priority)
```

<a id="sym-693182"></a>

## FGDKPlatformChunkInstall::GetPakchunkLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 214 · function

```
EChunkLocation::Type FGDKPlatformChunkInstall::GetPakchunkLocation(int32 PakchunkIndex)
```

AST · строки 214–218

```
216 Объявляет — int32 UnrealChunkID = IGDKPackageManifestModule::Get().GetChunkIDFromPakchunkIndex(PakchunkIndex);
217 Возвращает GetChunkLocation(UnrealChunkID)
```

<a id="sym-693183"></a>

## FGDKPlatformChunkInstall::AsyncInit

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 224 · function

```
void FGDKPlatformChunkInstall::AsyncInit(TFunction<void (bool)> OnInitComplete)
```

AST · строки 224–252

```
226 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, OnInitComplete = MoveTemp(OnInitComplete)]() mutable { #if USE_GDK_PACKAGE_MANIFEST_INIT bool bSuccess = CreateChunkDataFromPackageManifest(); #else bool bSuccess = true; // create chunk data for the main package auto EnumeratePackageCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; This->CreateChunkDataForPackage(*Details); return true; }; HRESULT hResult = XPackageEnumeratePackages( XPackageKind::Game, XPackageEnumerationScope::ThisOnly, this, EnumeratePackageCallback ); UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumeratePackages failed: 0x%X", hResult); bSuccess = SUCCEEDED(hResult); #endif // USE_GDK_PACKAGE_MANIFEST_INIT // signal completion on the gamethread ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, OnInitComplete = MoveTemp(OnInitComplete), bSuccess]() mutable { bIsInitialized = bSuccess; OnInitComplete(bSuccess); }); })
```

<a id="sym-693184"></a>

## FGDKPlatformChunkInstall::AsyncInit::__anonf39ba8d60402

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 227 · function

```
FGDKPlatformChunkInstall::AsyncInit::__anonf39ba8d60402()
```

Лямбда AST · строки 227–251

```
226 Захват лямбды — [this, OnInitComplete = MoveTemp(OnInitComplete)]
228 Ветка препроцессора — #if USE_GDK_PACKAGE_MANIFEST_INIT
229   Объявляет — bool bSuccess = CreateChunkDataFromPackageManifest();
230   Ветка препроцессора — #else
231     Объявляет — bool bSuccess = true;
234     Объявляет — auto EnumeratePackageCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; This->CreateChunkDataForPackage(*Details); return true; };
240     Объявляет — HRESULT hResult = XPackageEnumeratePackages( XPackageKind::Game, XPackageEnumerationScope::ThisOnly, this, EnumeratePackageCallback );
241     Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumeratePackages failed: 0x%X", hResult)
242     Записывает в bSuccess значение SUCCEEDED(hResult)
246 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, OnInitComplete = MoveTemp(OnInitComplete), bSuccess]() mutable { bIsInitialized = bSuccess; OnInitComplete(bSuccess); })
```

<a id="sym-693185"></a>

## FGDKPlatformChunkInstall::AsyncInit::__anonf39ba8d60402::__anonf39ba8d60502

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 247 · function

```
FGDKPlatformChunkInstall::AsyncInit::__anonf39ba8d60402::__anonf39ba8d60502()
```

Лямбда AST · строки 247–250

```
246 Захват лямбды — [this, OnInitComplete = MoveTemp(OnInitComplete), bSuccess]
248 Записывает в bIsInitialized значение bSuccess
249 Вызывает OnInitComplete(bSuccess)
```

<a id="sym-693186"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 256 · function

```
void FGDKPlatformChunkInstall::CreateChunkDataForPackage(const XPackageDetails & Details)
```

AST · строки 256–419

```
258 Вызывает UE_LOGF(LogChunkInstaller, Display, "Enumerating package %ls (%d.%d.%d.%d) %ls", UTF8_TO_TCHAR(Details.packageIdentifier), Details.version.major, Details.version.minor, Details.version.build, Details.version.revision, Details.installing ? TEXT(" - installing") : TEXT("") )
259 Объявляет — FScopeLock Lock(&ChunkDataLock);
261 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
264 Записывает в bPackageHasFeatures значение false
265 Объявляет — HRESULT hResult = XPackageEnumerateFeatures(PackageIdentifier, &bPackageHasFeatures, [](void* Context, const XPackageFeature* Feature) { // we've found a feature - set bPackageHasFeatures to true and stop enumerating *((bool*)Context) = true; return false; });
271 Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumerateFeatures failed: 0x%X", hResult)
274 Записывает в hResult значение XPackageEnumerateChunkAvailability( Details.packageIdentifier, XPackageChunkSelectorType::Chunk, this, [](void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability) { if ((Selector->chunkId & 0x40000000) == 0) //ignore system chunks { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; This->ChunkMonitors.Emplace( ToUnrealChunkID(Selector->chunkId), new FChunkMonitor(*This, *Selector, Availability) ); } return true; })
283 Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumerateChunkAvailability (chunks) failed: 0x%X", hResult)
286 Записывает в hResult значение XPackageEnumerateChunkAvailability( Details.packageIdentifier, XPackageChunkSelectorType::Language, this, [](void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability) { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; FName NamedChunk(Selector->language); This->LanguageChunks.Emplace(NamedChunk); This->NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*This, *Selector, Availability) ); return true; })
295 Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumerateChunkAvailability (languages) failed: 0x%X", hResult)
298 Если (bPackageHasFeatures)
301   Записывает в hResult значение XPackageEnumerateChunkAvailability( Details.packageIdentifier, XPackageChunkSelectorType::Feature, this, [](void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability) { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; FName NamedChunk(Selector->feature); This->OnDemandChunks.Emplace(NamedChunk); This->NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*This, *Selector, Availability) ); return true; })
310   Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumerateChunkAvailability (features) failed: 0x%X", hResult)
312 Иначе
315   Записывает в hResult значение XPackageEnumerateChunkAvailability( Details.packageIdentifier, XPackageChunkSelectorType::Tag, this, [](void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability) { FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context; FName NamedChunk(Selector->tag); This->OnDemandChunks.Emplace(NamedChunk); This->NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*This, *Selector, Availability) ); return true; })
324   Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageEnumerateChunkAvailability (tags) failed: 0x%X", hResult)
327 Вызывает UE_LOGF(LogChunkInstaller, Display, "Finished enumerating package chunks:")
328 Перебор — for (const FName& NamedChunk : OnDemandChunks)
330   Вызывает UE_LOGF(LogChunkInstaller, Display, "\tOnDemand: %ls", *NamedChunk.ToString())
332 Перебор — for (const FName& NamedChunk : LanguageChunks)
334   Вызывает UE_LOGF(LogChunkInstaller, Display, "\tLanguage: %ls", *NamedChunk.ToString())
339 Объявляет — FString PackageLocale;
341 Объявляет — char PackageLocaleAnsi[LOCALE_NAME_MAX_LENGTH];
342 Записывает в hResult значение XPackageGetUserLocale(LOCALE_NAME_MAX_LENGTH, PackageLocaleAnsi)
343 Если (SUCCEEDED(hResult))
345   Записывает в PackageLocale значение ANSI_TO_TCHAR(PackageLocaleAnsi)
347 Иначе
349   Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageGetUserLocale failed: 0x%X", hResult)
350   Записывает в PackageLocale значение FPlatformMisc::GetDefaultLocale()
352 Вызывает UE_LOGF(LogChunkInstaller, Display, "Using package locale: %ls", *PackageLocale)
356 Объявляет — TMap<FName, FName> StageIdOverrides;
358 Объявляет — FString RawStageIdOverrides;
359 Вызывает GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("StageIdOverrides"), RawStageIdOverrides, GEngineIni)
360 Вызывает RawStageIdOverrides.ReplaceInline(TEXT("("), TEXT(""))
361 Вызывает RawStageIdOverrides.ReplaceInline(TEXT(")"), TEXT(""))
362 Вызывает RawStageIdOverrides.ReplaceInline(TEXT("\""), TEXT(""))
363 Вызывает RawStageIdOverrides.TrimStartAndEndInline()
364 Если (!RawStageIdOverrides.IsEmpty())
366   Объявляет — TArray<FString> StageIdPairs;
367   Вызывает RawStageIdOverrides.ParseIntoArray( StageIdPairs, TEXT(","), false )
368   Вызывает check( (StageIdPairs.Num() % 2) == 0 )
369   Цикл — for (int32 Index = 0; Index < StageIdPairs.Num(); Index += 2)
371     Объявляет — const FString& StageId = StageIdPairs[Index];
372     Объявляет — const FString& CultureId = StageIdPairs[Index+1];
373     Если (!CultureId.IsEmpty())
375       Вызывает StageIdOverrides.Add(FName(*CultureId), FName(*StageId))
382 Объявляет — const TArray<FGDKPackageManifestChunk>& AllChunks = IGDKPackageManifestModule::Get().GetChunks();
383 Вызывает UE_LOGF(LogChunkInstaller, Display, "%d chunks in manifest", AllChunks.Num())
385 Перебор — for (const FGDKPackageManifestChunk& Chunk : AllChunks)
389   Если (Chunk.bIsInitial)
391     Объявляет — FName NamedChunk(*Chunk.Tag);
392     Вызывает InitialNamedChunksMap.Add(NamedChunk, Chunk.UnrealChunkID)
393     Вызывает UE_LOGF(LogChunkInstaller, Display, "\tInitial chunk %ls -> %d", *NamedChunk.ToString(), Chunk.UnrealChunkID)
397   Если (!Chunk.Languages.IsEmpty())
399     Объявляет — TArray<FString> ChunkLanguages;
400     Вызывает Chunk.Languages.ParseIntoArray(ChunkLanguages, TEXT(";"))
401     Перебор — for (const FString& Language : ChunkLanguages)
403       Вызывает UE_LOGF(LogChunkInstaller, Display, "\tlanguage %ls for chunk %d", *Language, Chunk.UnrealChunkID)
405       Если (Language != PackageLocale)
407         Объявляет — FName NamedChunk(Language);
408         Вызывает SecondaryLanguageNamedChunks.Add(NamedChunk)
409         Если (StageIdOverrides.Contains(NamedChunk))
411           Вызывает SecondaryLanguageNamedChunks.Add(StageIdOverrides[NamedChunk])
418 Вызывает UE_LOGF(LogChunkInstaller, Display, "Initialize complete. OnDemand: %d, Language: %d, Monitors: %d, NamedMonitors: %d", OnDemandChunks.Num(), LanguageChunks.Num(), ChunkMonitors.Num(), NamedChunkMonitors.Num())
```

<a id="sym-693187"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60602

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 266 · function

```
FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60602(void* Context, const XPackageFeature* Feature)
```

Лямбда AST · строки 266–270

```
265 Захват лямбды — []
268 Записывает в *((bool*)Context) значение true
269 Возвращает false
```

<a id="sym-693188"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60702

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 275 · function

```
FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60702(void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability)
```

Лямбда AST · строки 275–282

```
274 Захват лямбды — []
276 Если ((Selector->chunkId & 0x40000000) == 0)
278   Объявляет — FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context;
279   Вызывает This->ChunkMonitors.Emplace( ToUnrealChunkID(Selector->chunkId), new FChunkMonitor(*This, *Selector, Availability) )
281 Возвращает true
```

<a id="sym-693189"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60802

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 287 · function

```
FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60802(void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability)
```

Лямбда AST · строки 287–294

```
286 Захват лямбды — []
288 Объявляет — FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context;
290 Объявляет — FName NamedChunk(Selector->language);
291 Вызывает This->LanguageChunks.Emplace(NamedChunk)
292 Вызывает This->NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*This, *Selector, Availability) )
293 Возвращает true
```

<a id="sym-693190"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60902

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 302 · function

```
FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60902(void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability)
```

Лямбда AST · строки 302–309

```
301 Захват лямбды — []
303 Объявляет — FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context;
305 Объявляет — FName NamedChunk(Selector->feature);
306 Вызывает This->OnDemandChunks.Emplace(NamedChunk)
307 Вызывает This->NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*This, *Selector, Availability) )
308 Возвращает true
```

<a id="sym-693191"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60a02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 316 · function

```
FGDKPlatformChunkInstall::CreateChunkDataForPackage::__anonf39ba8d60a02(void* Context, const XPackageChunkSelector* Selector, XPackageChunkAvailability Availability)
```

Лямбда AST · строки 316–323

```
315 Захват лямбды — []
317 Объявляет — FGDKPlatformChunkInstall* This = (FGDKPlatformChunkInstall*)Context;
319 Объявляет — FName NamedChunk(Selector->tag);
320 Вызывает This->OnDemandChunks.Emplace(NamedChunk)
321 Вызывает This->NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*This, *Selector, Availability) )
322 Возвращает true
```

<a id="sym-693192"></a>

## FGDKPlatformChunkInstall::CreateChunkDataFromPackageManifest

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 423 · function

```
bool FGDKPlatformChunkInstall::CreateChunkDataFromPackageManifest()
```

AST · строки 423–626

```
425 Объявляет — bool bSuccess = true;
427 Объявляет — const TArray<FGDKPackageManifestChunk>& ManifestChunks = IGDKPackageManifestModule::Get().GetChunks();
428 Объявляет — const TArray<FGDKPackageManifestFeature>& ManifestFeatures = IGDKPackageManifestModule::Get().GetFeatures();
429 Объявляет — const TArray<FName>& ManifestLanguages = IGDKPackageManifestModule::Get().GetLanguages();
430 Объявляет — const TArray<FName>& ManifestTags = IGDKPackageManifestModule::Get().GetTags();
432 Вызывает UE_LOGF(LogChunkInstaller, Display, "Enumerating package %ls", UTF8_TO_TCHAR(PackageIdentifier) )
433 Объявляет — FScopeLock Lock(&ChunkDataLock);
435 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
438 Записывает в bPackageHasFeatures значение ManifestFeatures.Num() > 0
441 Перебор — for (const FGDKPackageManifestChunk& ManifestChunk : ManifestChunks)
443   Объявляет — XPackageChunkSelector ChunkSelector;
444   Записывает в ChunkSelector.type значение XPackageChunkSelectorType::Chunk
445   Записывает в ChunkSelector.chunkId значение FromUnrealChunkID(ManifestChunk.UnrealChunkID)
447   Объявляет — XPackageChunkAvailability ChunkAvailability = XPackageChunkAvailability::Unavailable;
448   Объявляет — HRESULT hResult = XPackageFindChunkAvailability(PackageIdentifier, 1, &ChunkSelector, &ChunkAvailability);
449   Если (FAILED(hResult))
451     Записывает в bSuccess значение false
452     Вызывает UE_LOGF(LogChunkInstaller, Error, "XPackageFindChunkAvailability (chunk %d) failed: 0x%X", ManifestChunk.UnrealChunkID, hResult)
453     Переходит к следующей итерации — continue;
456   Вызывает ChunkMonitors.Emplace( ManifestChunk.UnrealChunkID, new FChunkMonitor(*this, ChunkSelector, ChunkAvailability) )
460 Перебор — for (const FName& ManifestLanguage : ManifestLanguages)
462   Объявляет — FTCHARToUTF8 UTF8Language(*ManifestLanguage.ToString());
464   Объявляет — XPackageChunkSelector ChunkSelector;
465   Записывает в ChunkSelector.type значение XPackageChunkSelectorType::Language
466   Записывает в ChunkSelector.language значение UTF8Language.Get()
468   Объявляет — XPackageChunkAvailability ChunkAvailability = XPackageChunkAvailability::Unavailable;
469   Объявляет — HRESULT hResult = XPackageFindChunkAvailability(PackageIdentifier, 1, &ChunkSelector, &ChunkAvailability);
470   Если (FAILED(hResult))
472     Записывает в bSuccess значение false
473     Вызывает UE_LOGF(LogChunkInstaller, Error, "XPackageFindChunkAvailability (language %ls) failed: 0x%X", *ManifestLanguage.ToString(), hResult)
474     Переходит к следующей итерации — continue;
477   Вызывает LanguageChunks.Emplace(ManifestLanguage)
478   Вызывает NamedChunkMonitors.Emplace(ManifestLanguage, new FChunkMonitor(*this, ChunkSelector, ChunkAvailability) )
482 Если (bPackageHasFeatures)
485   Перебор — for (const FGDKPackageManifestFeature& ManifestFeature : ManifestFeatures)
487     Объявляет — FTCHARToUTF8 UTF8Feature(*ManifestFeature.Id);
489     Объявляет — XPackageChunkSelector ChunkSelector;
490     Записывает в ChunkSelector.type значение XPackageChunkSelectorType::Feature
491     Записывает в ChunkSelector.feature значение UTF8Feature.Get()
493     Объявляет — XPackageChunkAvailability ChunkAvailability = XPackageChunkAvailability::Unavailable;
494     Объявляет — HRESULT hResult = XPackageFindChunkAvailability(PackageIdentifier, 1, &ChunkSelector, &ChunkAvailability);
495     Если (FAILED(hResult))
497       Записывает в bSuccess значение false
498       Вызывает UE_LOGF(LogChunkInstaller, Error, "XPackageFindChunkAvailability (feature %ls) failed: 0x%X", *ManifestFeature.Id, hResult)
499       Переходит к следующей итерации — continue;
502     Объявляет — FName NamedChunk(ManifestFeature.Id);
503     Вызывает OnDemandChunks.Emplace(NamedChunk)
504     Вызывает NamedChunkMonitors.Emplace(NamedChunk, new FChunkMonitor(*this, ChunkSelector, ChunkAvailability) )
507 Иначе
510   Перебор — for (const FName& ManifestTag : ManifestTags)
512     Объявляет — FTCHARToUTF8 UTF8Tag(*ManifestTag.ToString());
514     Объявляет — XPackageChunkSelector ChunkSelector;
515     Записывает в ChunkSelector.type значение XPackageChunkSelectorType::Tag
516     Записывает в ChunkSelector.tag значение UTF8Tag.Get()
518     Объявляет — XPackageChunkAvailability ChunkAvailability = XPackageChunkAvailability::Unavailable;
519     Объявляет — HRESULT hResult = XPackageFindChunkAvailability(PackageIdentifier, 1, &ChunkSelector, &ChunkAvailability);
520     Если (FAILED(hResult))
522       Записывает в bSuccess значение false
523       Вызывает UE_LOGF(LogChunkInstaller, Error, "XPackageFindChunkAvailability (tag %ls) failed: 0x%X", *ManifestTag.ToString(), hResult)
524       Переходит к следующей итерации — continue;
527     Вызывает OnDemandChunks.Emplace(ManifestTag)
528     Вызывает NamedChunkMonitors.Emplace(ManifestTag, new FChunkMonitor(*this, ChunkSelector, ChunkAvailability) )
532 Вызывает UE_LOGF(LogChunkInstaller, Display, "Finished enumerating package chunks:")
533 Перебор — for (const FName& NamedChunk : OnDemandChunks)
535   Вызывает UE_LOGF(LogChunkInstaller, Display, "\tOnDemand: %ls", *NamedChunk.ToString())
537 Перебор — for (const FName& NamedChunk : LanguageChunks)
539   Вызывает UE_LOGF(LogChunkInstaller, Display, "\tLanguage: %ls", *NamedChunk.ToString())
544 Объявляет — FString PackageLocale;
546 Объявляет — char PackageLocaleAnsi[LOCALE_NAME_MAX_LENGTH];
547 Объявляет — HRESULT hResult = XPackageGetUserLocale(LOCALE_NAME_MAX_LENGTH, PackageLocaleAnsi);
548 Если (SUCCEEDED(hResult))
550   Записывает в PackageLocale значение ANSI_TO_TCHAR(PackageLocaleAnsi)
552 Иначе
554   Записывает в bSuccess значение false
555   Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "XPackageGetUserLocale failed: 0x%X", hResult)
556   Записывает в PackageLocale значение FPlatformMisc::GetDefaultLocale()
558 Вызывает UE_LOGF(LogChunkInstaller, Display, "Using package locale: %ls", *PackageLocale)
562 Объявляет — TMap<FName, FName> StageIdOverrides;
564 Объявляет — FString RawStageIdOverrides;
565 Вызывает GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("StageIdOverrides"), RawStageIdOverrides, GEngineIni)
566 Вызывает RawStageIdOverrides.ReplaceInline(TEXT("("), TEXT(""))
567 Вызывает RawStageIdOverrides.ReplaceInline(TEXT(")"), TEXT(""))
568 Вызывает RawStageIdOverrides.ReplaceInline(TEXT("\""), TEXT(""))
569 Вызывает RawStageIdOverrides.TrimStartAndEndInline()
570 Если (!RawStageIdOverrides.IsEmpty())
572   Объявляет — TArray<FString> StageIdPairs;
573   Вызывает RawStageIdOverrides.ParseIntoArray( StageIdPairs, TEXT(","), false )
574   Вызывает check( (StageIdPairs.Num() % 2) == 0 )
575   Цикл — for (int32 Index = 0; Index < StageIdPairs.Num(); Index += 2)
577     Объявляет — const FString& StageId = StageIdPairs[Index];
578     Объявляет — const FString& CultureId = StageIdPairs[Index+1];
579     Если (!CultureId.IsEmpty())
581       Вызывает StageIdOverrides.Add(FName(*CultureId), FName(*StageId))
588 Вызывает UE_LOGF(LogChunkInstaller, Display, "%d chunks in manifest", ManifestChunks.Num())
590 Перебор — for (const FGDKPackageManifestChunk& Chunk : ManifestChunks)
594   Если (Chunk.bIsInitial)
596     Объявляет — FName NamedChunk(*Chunk.Tag);
597     Вызывает InitialNamedChunksMap.Add(NamedChunk, Chunk.UnrealChunkID)
598     Вызывает UE_LOGF(LogChunkInstaller, Display, "\tInitial chunk %ls -> %d", *NamedChunk.ToString(), Chunk.UnrealChunkID)
602   Если (!Chunk.Languages.IsEmpty())
604     Объявляет — TArray<FString> ChunkLanguages;
605     Вызывает Chunk.Languages.ParseIntoArray(ChunkLanguages, TEXT(";"))
606     Перебор — for (const FString& Language : ChunkLanguages)
608       Вызывает UE_LOGF(LogChunkInstaller, Display, "\tlanguage %ls for chunk %d", *Language, Chunk.UnrealChunkID)
610       Если (Language != PackageLocale)
612         Объявляет — FName NamedChunk(Language);
613         Вызывает SecondaryLanguageNamedChunks.Add(NamedChunk)
614         Если (StageIdOverrides.Contains(NamedChunk))
616           Вызывает SecondaryLanguageNamedChunks.Add(StageIdOverrides[NamedChunk])
623 Вызывает UE_LOGF(LogChunkInstaller, Display, "Initialize complete. OnDemand: %d, Language: %d, Monitors: %d, NamedMonitors: %d", OnDemandChunks.Num(), LanguageChunks.Num(), ChunkMonitors.Num(), NamedChunkMonitors.Num())
624 Вызывает UE_CLOG( !bSuccess, LogChunkInstaller, Fatal, TEXT("Encountered errors when initializing the chunk installer. Unable to continue."))
625 Возвращает bSuccess
```

<a id="sym-693193"></a>

## FGDKPlatformChunkInstall::FindChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 631 · function

```
FGDKPlatformChunkInstall::FChunkMonitor * FGDKPlatformChunkInstall::FindChunkMonitor(uint32 UnrealChunkID)
```

AST · строки 631–639

```
633 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
634   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
637 Объявляет — TUniquePtr<FChunkMonitor>* ResultPtr = ChunkMonitors.Find(UnrealChunkID);
638 Возвращает ResultPtr ? ResultPtr->Get() : nullptr
```

<a id="sym-693194"></a>

## FGDKPlatformChunkInstall::FindChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 641 · function

```
FGDKPlatformChunkInstall::FChunkMonitor * FGDKPlatformChunkInstall::FindChunkMonitor(const FName NamedChunk)
```

AST · строки 641–649

```
643 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
644   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
647 Объявляет — TUniquePtr<FChunkMonitor>* ResultPtr = NamedChunkMonitors.Find(NamedChunk);
648 Возвращает ResultPtr ? ResultPtr->Get() : nullptr
```

<a id="sym-693195"></a>

## FGDKPlatformChunkInstall::OnChunkInstallationChanged

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 651 · function

```
void FGDKPlatformChunkInstall::OnChunkInstallationChanged(uint32 UnrealChunkID,bool bIsInstalled)
```

AST · строки 651–666

```
653 Вызывает UE_LOGF(LogChunkInstaller, Log, "Chunk %d %ls", UnrealChunkID, bIsInstalled ? TEXT("installed") : TEXT("uninstalled") )
655 Если (bAutoMountPaks)
657   Если (bIsInstalled)
659     Вызывает MountPaks(UnrealChunkID)
661   Иначе
663     Вызывает UnMountPaks(UnrealChunkID)
```

<a id="sym-693196"></a>

## FGDKPlatformChunkInstall::OnNamedChunkInstallationChanged

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 668 · function

```
void FGDKPlatformChunkInstall::OnNamedChunkInstallationChanged(const FName NamedChunk,bool bIsInstalled)
```

AST · строки 668–700

```
670 Если (!bIsInstalled)
674   Если (CurrentUninstallingChunks.Contains(NamedChunk))
676     Вызывает CurrentUninstallingChunks.Remove(NamedChunk)
678   Иначе
678     Если (bPackageHasFeatures && GGDKChunkInstallTerminateGameOnExternalFeatureRemoval)
680       Вызывает UE_LOGF(LogChunkInstaller, Log, "Named chunk %ls removed externally - terminating the game", *NamedChunk.ToString())
681       Вызывает RequestEngineExit(FString::Printf(TEXT("Named chunk %s removed externally"), *NamedChunk.ToString()))
686 Вызывает UE_LOGF(LogChunkInstaller, Log, "Named chunk %ls %ls", *NamedChunk.ToString(), bIsInstalled ? TEXT("installed") : TEXT("uninstalled") )
688 Объявляет — EChunkLocation::Type Location = (bIsInstalled ? EChunkLocation::LocalFast : EChunkLocation::NotAvailable);
689 Если (IsInGameThread())
691   Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, Location, true)
693 Иначе
693   Если (FTaskGraphInterface::IsRunning())
695     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, NamedChunk, Location] { DoNamedChunkCompleteCallbacks(NamedChunk, Location, true); })
```

<a id="sym-693197"></a>

## FGDKPlatformChunkInstall::OnNamedChunkInstallationChanged::__anonf39ba8d60b02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 696 · function

```
FGDKPlatformChunkInstall::OnNamedChunkInstallationChanged::__anonf39ba8d60b02
```

Лямбда AST · строки 696–698

```
695 Захват лямбды — [this, NamedChunk, Location]
697 Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, Location, true)
```

<a id="sym-693198"></a>

## FGDKPlatformChunkInstall::GetChunkLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 706 · function

```
EChunkLocation::Type FGDKPlatformChunkInstall::GetChunkLocation(uint32 UnrealChunkID)
```

AST · строки 706–715

```
708 Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(UnrealChunkID);
709 Если (ChunkMonitor != nullptr)
711   Возвращает ChunkMonitor->GetLocation()
714 Возвращает EChunkLocation::DoesNotExist
```

<a id="sym-693199"></a>

## FGDKPlatformChunkInstall::GetNamedChunkLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 717 · function

```
EChunkLocation::Type FGDKPlatformChunkInstall::GetNamedChunkLocation(const FName NamedChunk)
```

AST · строки 717–731

```
719 Если (InitialNamedChunksMap.Contains(NamedChunk))
721   Возвращает EChunkLocation::LocalFast
724 Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
725 Если (ChunkMonitor != nullptr)
727   Возвращает ChunkMonitor->GetLocation()
730 Возвращает EChunkLocation::DoesNotExist
```

<a id="sym-693200"></a>

## FGDKPlatformChunkInstall::GetChunkProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 734 · function

```
float FGDKPlatformChunkInstall::GetChunkProgress(uint32 PakchunkIndex,EChunkProgressReportingType::Type ReportType)
```

AST · строки 734–744

```
736 Объявляет — uint32 UnrealChunkID = IGDKPackageManifestModule::Get().GetChunkIDFromPakchunkIndex(PakchunkIndex);
737 Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(UnrealChunkID);
738 Если (ChunkMonitor != nullptr)
740   Возвращает ChunkMonitor->GetProgress(ReportType)
743 Возвращает 0.0f
```

<a id="sym-693201"></a>

## FGDKPlatformChunkInstall::GetNamedChunkProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 746 · function

```
float FGDKPlatformChunkInstall::GetNamedChunkProgress(const FName NamedChunk,EChunkProgressReportingType::Type ReportType)
```

AST · строки 746–760

```
748 Если (InitialNamedChunksMap.Contains(NamedChunk))
750   Возвращает (ReportType == EChunkProgressReportingType::PercentageComplete) ? 100.0f : 0.0f
753 Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
754 Если (ChunkMonitor != nullptr)
756   Возвращает ChunkMonitor->GetProgress(ReportType)
759 Возвращает 0.0f
```

<a id="sym-693202"></a>

## FGDKPlatformChunkInstall::PrioritizeChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 765 · function

```
bool FGDKPlatformChunkInstall::PrioritizeChunk(uint32 UnrealChunkID,EChunkPriority::Type Priority)
```

AST · строки 765–774

```
767 Объявляет — FChunkMonitor* ChunkMonitor = FindChunkMonitor(UnrealChunkID);
768 Если (ChunkMonitor != nullptr)
770   Возвращает ChunkMonitor->SetPriority(Priority)
773 Возвращает false
```

<a id="sym-693203"></a>

## FGDKPlatformChunkInstall::PrioritizeNamedChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 776 · function

```
bool FGDKPlatformChunkInstall::PrioritizeNamedChunk(const FName NamedChunk,EChunkPriority::Type Priority)
```

AST · строки 776–785

```
778 Объявляет — FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
779 Если (ChunkMonitor != nullptr)
781   Возвращает ChunkMonitor->SetPriority(Priority)
784 Возвращает false
```

<a id="sym-693204"></a>

## FGDKPlatformChunkInstall::CancelNamedChunksInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 788 · function

```
bool FGDKPlatformChunkInstall::CancelNamedChunksInstall(const TArrayView<const FName> & NamedChunks)
```

AST · строки 788–827

```
790 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
791   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
795 Если (!bIsPackaged || NamedChunks.Num() == 0)
797   Возвращает false
800 Если (!GGDKChunkInstallEnableCancellation)
802   Вызывает UE_LOGF(LogChunkInstaller, Log, "CancelNamedChunksInstall: cancellation is disabled")
803   Возвращает false
807 Объявляет — TArray<FName> ChunksToCancel;
808 Перебор — for (FName NamedChunk : NamedChunks)
810   Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
811   Если (ChunkMonitor == nullptr)
813     Вызывает UE_LOGF(LogChunkInstaller, Error, "cannot cancel unknown named chunk: %ls", *NamedChunk.ToString())
815   Иначе
815     Если (ChunkMonitor->bInstalled)
817       Вызывает UE_LOGF(LogChunkInstaller, Log, "skipping cancel of already installed named chunk: %ls", *NamedChunk.ToString())
819     Иначе
821       Вызывает UE_LOGF(LogChunkInstaller, Log, "cancelling named chunk install: %ls", *NamedChunk.ToString())
822       Вызывает ChunksToCancel.Add(NamedChunk)
826 Возвращает ChunksToCancel.Num() > 0 && UninstallNamedChunks(MakeArrayView(ChunksToCancel))
```

<a id="sym-693205"></a>

## FGDKPlatformChunkInstall::IsNamedChunkInProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 830 · function

```
bool FGDKPlatformChunkInstall::IsNamedChunkInProgress(const FName NamedChunk)
```

AST · строки 830–846

```
832 Объявляет — FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
833 Если (ChunkMonitor == nullptr)
835   Возвращает false
838 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
841 Объявляет — XPackageChunkAvailability InstallationState;
842 Объявляет — HRESULT hResult = XPackageFindChunkAvailability( PackageIdentifier, 1, &ChunkMonitor->Selector, &InstallationState );
843 Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "Failed to query named chunk availability for %ls - 0x%X", *NamedChunk.ToString(), hResult)
845 Возвращает SUCCEEDED(hResult) && InstallationState == XPackageChunkAvailability::Pending
```

<a id="sym-693206"></a>

## FGDKPlatformChunkInstall::Tick

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 849 · function

```
bool FGDKPlatformChunkInstall::Tick(float DeltaSeconds)
```

AST · строки 849–1037

```
855 Объявляет — FScopeLock Lock(&ChunkDataLock);
856 Перебор — for (auto& Pair : NamedChunkMonitors)
858   Объявляет — FChunkMonitor* ChunkMonitor = Pair.Value.Get();
859   Если (ChunkMonitor && !ChunkMonitor->bInstalled && ChunkMonitor->InstallationMonitorHandle != nullptr)
861     Объявляет — XPackageInstallationProgress Progress;
862     Вызывает XPackageGetInstallationProgress(ChunkMonitor->InstallationMonitorHandle, &Progress)
864     Объявляет — uint8 NewProgress = (Progress.totalBytes > 0) ? static_cast<uint8>((Progress.installedBytes * 100) / Progress.totalBytes) : 0;
867     Если (NewProgress != ChunkMonitor->CachedProgress)
869       Записывает в ChunkMonitor->CachedProgress значение NewProgress
870       Вызывает UE_LOGF(LogChunkInstaller, Verbose, "%ls installation progress polled: %llu / %llu bytes (%d%%).%ls", *ChunkMonitor->GetName(), Progress.installedBytes, Progress.totalBytes, NewProgress, Progress.completed ? TEXT(" completed") : TEXT(""))
875     Если (Progress.completed && !ChunkMonitor->bInstalled && Progress.totalBytes > 0)
877       Записывает в ChunkMonitor->bInstalled значение true
878       Записывает в ChunkMonitor->bWasInProgress значение false
879       Вызывает UE_LOGF(LogChunkInstaller, Display, "%ls installation completed via polling", *ChunkMonitor->GetName())
881       Вызывает OnNamedChunkInstallationChanged(Pair.Key, true)
887 Перебор — for (auto& Pair : ChunkMonitors)
889   Объявляет — FChunkMonitor* ChunkMonitor = Pair.Value.Get();
890   Если (ChunkMonitor && !ChunkMonitor->bInstalled && ChunkMonitor->InstallationMonitorHandle != nullptr)
892     Объявляет — XPackageInstallationProgress Progress;
893     Вызывает XPackageGetInstallationProgress(ChunkMonitor->InstallationMonitorHandle, &Progress)
895     Объявляет — uint8 NewProgress = (Progress.totalBytes > 0) ? static_cast<uint8>((Progress.installedBytes * 100) / Progress.totalBytes) : 0;
898     Если (NewProgress != ChunkMonitor->CachedProgress)
900       Записывает в ChunkMonitor->CachedProgress значение NewProgress
901       Вызывает UE_LOGF(LogChunkInstaller, Verbose, "%ls installation progress polled: %llu / %llu bytes (%d%%).%ls", *ChunkMonitor->GetName(), Progress.installedBytes, Progress.totalBytes, NewProgress, Progress.completed ? TEXT(" completed") : TEXT(""))
906     Если (Progress.completed && !ChunkMonitor->bInstalled && Progress.totalBytes > 0)
908       Записывает в ChunkMonitor->bInstalled значение true
909       Записывает в ChunkMonitor->bWasInProgress значение false
910       Вызывает UE_LOGF(LogChunkInstaller, Display, "%ls installation completed via polling", *ChunkMonitor->GetName())
912       Вызывает OnChunkInstallationChanged(Pair.Key, true)
918 Если (PendingInstallChunks.Num() > 0)
921   Объявляет — auto AsyncInstallComplete = []( XAsyncBlock* AsyncBlock) { // collect result XPackageInstallationMonitorHandle Monitor; HRESULT hResult = XPackageInstallChunksResult(AsyncBlock, &Monitor); delete AsyncBlock; if (FAILED(hResult)) { UE_LOGF(LogChunkInstaller, Error, "Async named chunk install failed to start - 0x%X", hResult); } else { // FChunkMonitor takes care of the actual tracking so we can just close the handle here XPackageCloseInstallationMonitorHandle(Monitor); } };
939   Объявляет — TSet<FName> ChunksToInstall;
940   Перебор — for (FName NamedChunk : PendingInstallChunks)
942     Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
943     Если (ensure(ChunkMonitor) && ChunkMonitor->bInstalled)
945       Вызывает UE_LOGF(LogChunkInstaller, Log, "Named chunk %ls is already installed", *NamedChunk.ToString() )
946       Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::LocalFast, true)
948     Иначе
948       Если (UnavailableChunks.Contains(NamedChunk))
950         Вызывает UE_LOGF(LogChunkInstaller, Log, "Named chunk %ls is not available in the current locale/device", *NamedChunk.ToString() )
951         Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::DoesNotExist, false)
953       Иначе
955         Вызывает ChunksToInstall.Add(NamedChunk)
960   Если (ChunksToInstall.Num() > 0)
963     Объявляет — XAsyncBlock* AsyncBlock = new XAsyncBlock{};
964     Записывает в AsyncBlock->queue значение FGDKAsyncTaskQueue::GetGenericQueue()
965     Записывает в AsyncBlock->callback значение AsyncInstallComplete
968     Объявляет — FGDKCustomChunkSelector Chunks(ChunksToInstall, this);
969     Объявляет — HRESULT hResult = XPackageInstallChunksAsync( PackageIdentifier, Chunks.Num(), Chunks.Get(), GDK_CHUNKINSTALL_UPDATEINTERVAL_MS, (GGDKChunkInstallSuppressUserConfirmation != 0), AsyncBlock );
970     Если (FAILED(hResult))
972       Операция — delete AsyncBlock
973       Вызывает UE_LOGF(LogChunkInstaller, Error, "Failed to start async installing named chunks %ls - 0x%X", *Chunks.ToString(), hResult)
974       Перебор — for (FName NamedChunk : ChunksToInstall)
976         Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::DoesNotExist, false)
982   Вызывает PendingInstallChunks.Reset()
985 Если (PendingUninstallChunks.Num() > 0)
988   Объявляет — TSet<FName> ChunksToUninstall;
989   Перебор — for (FName NamedChunk : PendingUninstallChunks)
991     Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
992     Если (ensure(ChunkMonitor) && !ChunkMonitor->bInstalled && !IsNamedChunkInProgress(NamedChunk))
994       Вызывает UE_LOGF(LogChunkInstaller, Log, "Named chunk %ls is already uninstalled", *NamedChunk.ToString() )
995       Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::NotAvailable, true)
997     Иначе
997       Если (UnavailableChunks.Contains(NamedChunk))
999         Вызывает UE_LOGF(LogChunkInstaller, Log, "Named chunk %ls is not available in the current locale/device", *NamedChunk.ToString() )
1000         Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::DoesNotExist, false)
1002       Иначе
1004         Вызывает UE_CLOGF(IsNamedChunkInProgress(NamedChunk), LogChunkInstaller, Log, "Named chunk %ls in progress and will be cancelled", *NamedChunk.ToString() )
1005         Вызывает ChunksToUninstall.Add(NamedChunk)
1010   Если (ChunksToUninstall.Num() > 0)
1012     Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1015     Объявляет — FGDKCustomChunkSelector Chunks(ChunksToUninstall, this);
1016     Объявляет — HRESULT hResult = XPackageUninstallChunks( PackageIdentifier, Chunks.Num(), Chunks.Get() );
1017     Если (FAILED(hResult))
1019       Вызывает UE_LOGF(LogChunkInstaller, Error, "Failed to start uninstalling named chunks %ls - 0x%X", *Chunks.ToString(), hResult)
1020       Перебор — for (FName NamedChunk : ChunksToUninstall)
1022         Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::LocalFast, false)
1025     Иначе
1027       Объявляет — FScopeLock Lock(&ChunkDataLock);
1028       Записывает в CurrentUninstallingChunks значение CurrentUninstallingChunks.Union(ChunksToUninstall)
1031   Вызывает PendingUninstallChunks.Reset()
1035 Вызывает RemoveFromTicker()
1036 Возвращает false
```

<a id="sym-693207"></a>

## FGDKPlatformChunkInstall::Tick::__anonf39ba8d60c02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 922 · function

```
FGDKPlatformChunkInstall::Tick::__anonf39ba8d60c02( XAsyncBlock* AsyncBlock)
```

Лямбда AST · строки 922–936

```
921 Захват лямбды — []
924 Объявляет — XPackageInstallationMonitorHandle Monitor;
925 Объявляет — HRESULT hResult = XPackageInstallChunksResult(AsyncBlock, &Monitor);
926 Операция — delete AsyncBlock
927 Если (FAILED(hResult))
929   Вызывает UE_LOGF(LogChunkInstaller, Error, "Async named chunk install failed to start - 0x%X", hResult)
931 Иначе
934   Вызывает XPackageCloseInstallationMonitorHandle(Monitor)
```

<a id="sym-693208"></a>

## FGDKPlatformChunkInstall::InstallNamedChunks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1040 · function

```
bool FGDKPlatformChunkInstall::InstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

AST · строки 1040–1087

```
1042 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
1043   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
1047 Если (!bIsPackaged || NamedChunks.Num() == 0)
1049   Вызывает DoNamedChunkCompleteCallbacks(NamedChunks, EChunkLocation::DoesNotExist, false)
1050   Возвращает false
1054 Объявляет — TSet<FName> RequestedChunks;
1055 Перебор — for (FName NamedChunk : NamedChunks)
1057   Если (InitialNamedChunksMap.Contains(NamedChunk))
1059     Вызывает UE_LOGF(LogChunkInstaller, Error, "launch chunk always installed: %ls", *NamedChunk.ToString())
1060     Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::LocalFast, true)
1062   Иначе
1062     Если (NamedChunkMonitors.Contains(NamedChunk))
1064       Вызывает UE_LOGF(LogChunkInstaller, Error, "installing named chunk: %ls", *NamedChunk.ToString())
1065       Вызывает RequestedChunks.Add(NamedChunk)
1067     Иначе
1069       Вызывает UE_LOGF(LogChunkInstaller, Error, "cannot install unknown named chunk: %ls", *NamedChunk.ToString())
1070       Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::DoesNotExist, false)
1075 Записывает в PendingUninstallChunks значение PendingUninstallChunks.Difference(RequestedChunks)
1076 Записывает в PendingInstallChunks значение PendingInstallChunks.Union(RequestedChunks)
1079 Если (PendingUninstallChunks.Num() > 0 || PendingInstallChunks.Num() > 0)
1081   Вызывает AddToTicker()
1082   Возвращает true
1085 Возвращает false
```

<a id="sym-693209"></a>

## FGDKPlatformChunkInstall::UninstallNamedChunks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1091 · function

```
bool FGDKPlatformChunkInstall::UninstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

AST · строки 1091–1138

```
1093 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
1094   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
1098 Если (!bIsPackaged || NamedChunks.Num() == 0)
1100   Вызывает DoNamedChunkCompleteCallbacks(NamedChunks, EChunkLocation::DoesNotExist, false)
1101   Возвращает false
1105 Объявляет — TSet<FName> RequestedChunks;
1106 Перебор — for (FName NamedChunk : NamedChunks)
1108   Если (InitialNamedChunksMap.Contains(NamedChunk))
1110     Вызывает UE_LOGF(LogChunkInstaller, Error, "cannot remove launch chunk: %ls", *NamedChunk.ToString())
1111     Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::LocalFast, false)
1113   Иначе
1113     Если (NamedChunkMonitors.Contains(NamedChunk))
1115       Вызывает UE_LOGF(LogChunkInstaller, Error, "uninstalling named chunk: %ls", *NamedChunk.ToString())
1116       Вызывает RequestedChunks.Add(NamedChunk)
1118     Иначе
1120       Вызывает UE_LOGF(LogChunkInstaller, Error, "cannot uninstall unknown named chunk: %ls", *NamedChunk.ToString())
1121       Вызывает DoNamedChunkCompleteCallbacks(NamedChunk, EChunkLocation::DoesNotExist, false)
1126 Записывает в PendingUninstallChunks значение PendingUninstallChunks.Union(RequestedChunks)
1127 Записывает в PendingInstallChunks значение PendingInstallChunks.Difference(RequestedChunks)
1130 Если (PendingUninstallChunks.Num() > 0 || PendingInstallChunks.Num() > 0)
1132   Вызывает AddToTicker()
1133   Возвращает true
1136 Возвращает false
```

<a id="sym-693210"></a>

## FGDKPlatformChunkInstall::GetNamedChunksByType

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1142 · function

```
TArray<FName> FGDKPlatformChunkInstall::GetNamedChunksByType(ENamedChunkType NamedChunkType) const
```

AST · строки 1142–1155

```
1144 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
1145   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
1148 Выбор ветви — switch(NamedChunkType)
1150   Ветка ENamedChunkType::OnDemand
1150     Возвращает OnDemandChunks
1151   Ветка ENamedChunkType::Language
1151     Возвращает LanguageChunks
1153 Вызывает checkNoEntry()
1154 Возвращает TArray<FName>()
```

<a id="sym-693211"></a>

## FGDKPlatformChunkInstall::GetNamedChunkType

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1157 · function

```
ENamedChunkType FGDKPlatformChunkInstall::GetNamedChunkType(const FName NamedChunk) const
```

AST · строки 1157–1175

```
1159 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
1160   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
1163 Если (OnDemandChunks.Contains(NamedChunk))
1165   Возвращает ENamedChunkType::OnDemand
1167 Иначе
1167   Если (LanguageChunks.Contains(NamedChunk))
1169     Возвращает ENamedChunkType::Language
1171   Иначе
1173     Возвращает ENamedChunkType::Invalid
```

<a id="sym-693212"></a>

## FGDKPlatformChunkInstall::GetPakFilesInNamedChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1180 · function

```
bool FGDKPlatformChunkInstall::GetPakFilesInNamedChunk(const FName NamedChunk,TArray<FString> & OutFilesInChunk) const
```

AST · строки 1180–1222

```
1182 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
1183   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
1186 Вызывает OutFilesInChunk.Reset()
1188 Если (bPackageHasFeatures)
1191   Объявляет — TArray<int32> UnrealChunkIDs;
1192   Если (!IGDKPackageManifestModule::Get().GetUnrealChunkIDsByFeature(NamedChunk.ToString(), UnrealChunkIDs))
1194     Возвращает false
1198   Перебор — for (int32 UnrealChunkID : UnrealChunkIDs)
1200     Вызывает OutFilesInChunk.Append( IGDKPackageManifestModule::Get().GetPakFilesInChunk(UnrealChunkID) )
1203   Возвращает true
1205 Иначе
1208   Объявляет — const FString Tag = NamedChunk.ToString();
1209   Объявляет — const TArray<FGDKPackageManifestChunk>& AllChunks = IGDKPackageManifestModule::Get().GetChunks();
1210   Перебор — for (const FGDKPackageManifestChunk& Chunk : AllChunks)
1212     Если (Chunk.Tag == Tag)
1214       Вызывает OutFilesInChunk.Append( IGDKPackageManifestModule::Get().GetPakFilesInChunk(Chunk.UnrealChunkID) )
1215       Возвращает true
1219   Возвращает false
```

<a id="sym-693213"></a>

## FGDKPlatformChunkInstall::GetNamedChunkInstallationStatus

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1224 · function

```
bool FGDKPlatformChunkInstall::GetNamedChunkInstallationStatus(const FName NamedChunk,FChunkInstallationStatusDetail & OutChunkStatusDetail) const
```

AST · строки 1224–1262

```
1226 Объявляет — const FChunkMonitor* ChunkMonitor = FindChunkMonitor(NamedChunk);
1227 Если (ChunkMonitor != nullptr)
1229   Объявляет — XPackageInstallationProgress Progress;
1230   Вызывает XPackageGetInstallationProgress( ChunkMonitor->InstallationMonitorHandle, &Progress )
1231   Записывает в OutChunkStatusDetail.CurrentInstallSize значение Progress.installedBytes
1232   Записывает в OutChunkStatusDetail.FullInstallSize значение Progress.totalBytes
1233   Записывает в OutChunkStatusDetail.bIsInstalled значение ChunkMonitor->bInstalled
1235   Возвращает true
1239 Объявляет — TArray<int32> InitialChunkIDs;
1240 Вызывает InitialNamedChunksMap.MultiFind(NamedChunk, InitialChunkIDs)
1241 Если (InitialChunkIDs.Num() > 0 )
1243   Объявляет — uint64 TotalBytes = 0;
1244   Перебор — for (int32 InitialChunkID : InitialChunkIDs)
1246     Записывает в ChunkMonitor значение FindChunkMonitor(InitialChunkID)
1247     Если (ChunkMonitor != nullptr)
1249       Объявляет — XPackageInstallationProgress Progress;
1250       Вызывает XPackageGetInstallationProgress( ChunkMonitor->InstallationMonitorHandle, &Progress )
1251       Обновляет TotalBytes операцией += с Progress.totalBytes
1255   Записывает в OutChunkStatusDetail.FullInstallSize значение TotalBytes
1256   Записывает в OutChunkStatusDetail.CurrentInstallSize значение TotalBytes
1257   Записывает в OutChunkStatusDetail.bIsInstalled значение true
1258   Возвращает true
1261 Возвращает false
```

<a id="sym-693214"></a>

## FGDKPlatformChunkInstall::IsNamedChunkForCurrentLocale

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1265 · function

```
bool FGDKPlatformChunkInstall::IsNamedChunkForCurrentLocale(const FName NamedChunk) const
```

AST · строки 1265–1272

```
1267 Ветка препроцессора — #if WITH_CHUNKINSTALL_ASYNC_INIT
1268   Вызывает checkf(bIsInitialized, TEXT("wait for AsyncInit first"))
1271 Возвращает !SecondaryLanguageNamedChunks.Contains(NamedChunk)
```

<a id="sym-693215"></a>

## FGDKPlatformChunkInstall::SetAutoPakMountingEnabled

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1275 · function

```
bool FGDKPlatformChunkInstall::SetAutoPakMountingEnabled(bool bEnabled)
```

AST · строки 1275–1279

```
1277 Записывает в bAutoMountPaks значение bEnabled
1278 Возвращает true
```

<a id="sym-693216"></a>

## FGDKPlatformChunkInstall::AddToTicker

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1289 · function

```
void FGDKPlatformChunkInstall::AddToTicker()
```

AST · строки 1289–1299

```
1291 Если (!TickHandle.IsValid())
1293   Объявляет — FTSTicker& Ticker = FTSTicker::GetCoreTicker();
1296   Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateRaw(this, &FGDKPlatformChunkInstall::Tick);
1297   Записывает в TickHandle значение Ticker.AddTicker(TickDelegate, 0.1f)
```

<a id="sym-693217"></a>

## FGDKPlatformChunkInstall::RemoveFromTicker

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1301 · function

```
void FGDKPlatformChunkInstall::RemoveFromTicker()
```

AST · строки 1301–1311

```
1303 Объявляет — FTSTicker& Ticker = FTSTicker::GetCoreTicker();
1306 Если (TickHandle.IsValid())
1308   Вызывает Ticker.RemoveTicker(TickHandle)
1309   Вызывает TickHandle.Reset()
```

<a id="sym-693218"></a>

## FGDKPlatformChunkInstall::DebugDumpChunkState

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1317 · function

```
void FGDKPlatformChunkInstall::DebugDumpChunkState()
```

AST · строки 1317–1334

```
1319 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1321 Объявляет — FGDKPlatformChunkInstall* ChunkInstall = (FGDKPlatformChunkInstall*)FPlatformMisc::GetPlatformChunkInstall();
1322 Перебор — for (auto& Itr : ChunkInstall->ChunkMonitors)
1324   Объявляет — XPackageChunkAvailability Availability = XPackageChunkAvailability::Unavailable;
1325   Вызывает XPackageFindChunkAvailability( ChunkInstall->PackageIdentifier, 1, &Itr.Value->Selector, &Availability )
1326   Вызывает UE_LOGF( LogChunkInstaller, Log, "%ls %ls", *Itr.Value->GetDebugString(), *LexToString(Availability) )
1328 Перебор — for (auto& Itr : ChunkInstall->NamedChunkMonitors)
1330   Объявляет — XPackageChunkAvailability Availability = XPackageChunkAvailability::Unavailable;
1331   Вызывает XPackageFindChunkAvailability( ChunkInstall->PackageIdentifier, 1, &Itr.Value->Selector, &Availability )
1332   Вызывает UE_LOGF( LogChunkInstaller, Log, "%ls %ls", *Itr.Value->GetDebugString(), *LexToString(Availability) )
```

<a id="sym-693219"></a>

## FGDKPlatformChunkInstall::FGDKCustomChunkSelector::FGDKCustomChunkSelector

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1347 · function

```
FGDKPlatformChunkInstall::FGDKCustomChunkSelector::FGDKCustomChunkSelector(const TSet<FName> & NamedChunks,FGDKPlatformChunkInstall * Owner)
```

Границы Ctags · строки 1347–1370

```
1349 Вызывает ChunkSelectors.Reserve(NamedChunks.Num())
1351 Перебор — for (const FName& NamedChunk : NamedChunks)
1353   Объявляет — FChunkMonitor* ChunkMonitor = Owner->FindChunkMonitor(NamedChunk);
1354   Если (ChunkMonitor != nullptr)
1356     Вызывает ChunkSelectors.Emplace( ChunkMonitor->Selector )
1357     Обновляет StringTagList операцией += с ChunkMonitor->GetName()
1359   Иначе
1361     Вызывает UE_LOGF(LogChunkInstaller, Error, "Unknown Named Chunk %ls", *NamedChunk.ToString())
1362     Обновляет StringTagList операцией += с NamedChunk.ToString() + TEXT("??")
1364   Обновляет StringTagList операцией += с TEXT(", ")
1369 Вызывает StringTagList.RemoveFromEnd( TEXT(", ") )
```

<a id="sym-693220"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::FChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1381 · function

```
FGDKPlatformChunkInstall::FChunkMonitor::FChunkMonitor(FGDKPlatformChunkInstall & InOwner,const XPackageChunkSelector & InSelector,XPackageChunkAvailability InInitialAvailability)
```

Границы Ctags · строки 1381–1423

```
1390 Если (Selector.type != XPackageChunkSelectorType::Chunk)
1393   Вызывает check(Selector.feature == Selector.language)
1394   Вызывает check(Selector.feature == Selector.tag)
1396   Объявляет — SIZE_T TagLength = FCStringAnsi::Strlen(Selector.tag);
1397   Вызывает SelectorTag.Reset( new char[TagLength+1] )
1398   Вызывает FCStringAnsi::Strncpy( SelectorTag.Get(), Selector.tag, TagLength + 1 )
1399   Записывает в Selector.tag значение SelectorTag.Get()
1402 Объявляет — HRESULT hResult;
1405 Если (InInitialAvailability == XPackageChunkAvailability::Ready)
1407   Записывает в CachedProgress значение 100
1408   Записывает в bInstalled значение true
1412 Записывает в hResult значение XPackageCreateInstallationMonitor( Owner->PackageIdentifier, 1, &Selector, GDK_CHUNKINSTALL_UPDATEINTERVAL_MS, FGDKAsyncTaskQueue::GetGenericQueue(), &InstallationMonitorHandle )
1413 Вызывает UE_CLOGF( FAILED(hResult), LogChunkInstaller, Fatal, "Failed to create installation monitor for %ls. 0x%X", *GetName(), hResult )
1416 Объявляет — auto InstallationProgressChanged = [](void* Context, XPackageInstallationMonitorHandle MonitorHandle) { FChunkMonitor* This = (FChunkMonitor*)Context; This->OnProgressChange(); };
1421 Записывает в hResult значение XPackageRegisterInstallationProgressChanged( InstallationMonitorHandle, this, InstallationProgressChanged, &InstallationProgressChangedToken )
1422 Вызывает UE_CLOGF( FAILED(hResult), LogChunkInstaller, Fatal, "Failed to register for installation callback for %ls. 0x%X", *GetName(), hResult )
```

<a id="sym-693221"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::FChunkMonitor::__anonf39ba8d60d02

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1417 · function

```
FGDKPlatformChunkInstall::FChunkMonitor::FChunkMonitor::__anonf39ba8d60d02(void* Context, XPackageInstallationMonitorHandle MonitorHandle)
```

Лямбда AST · строки 1417–1420

```
1416 Захват лямбды — []
1418 Объявляет — FChunkMonitor* This = (FChunkMonitor*)Context;
1419 Вызывает This->OnProgressChange()
```

<a id="sym-693222"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::~FChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1426 · function

```
FGDKPlatformChunkInstall::FChunkMonitor::~FChunkMonitor()
```

Границы Ctags · строки 1426–1430

```
1428 Вызывает XPackageUnregisterInstallationProgressChanged(InstallationMonitorHandle, InstallationProgressChangedToken, true)
1429 Вызывает XPackageCloseInstallationMonitorHandle(InstallationMonitorHandle)
```

<a id="sym-693223"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetDebugString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1432 · function

```
FString FGDKPlatformChunkInstall::FChunkMonitor::GetDebugString() const
```

Границы Ctags · строки 1432–1435

```
1434 Возвращает FString::Printf(TEXT("%-32s %4d%%   %-16s "), *GetName(), CachedProgress, bInstalled ? TEXT("installed") : TEXT(""))
```

<a id="sym-693224"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetName

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1437 · function

```
FString FGDKPlatformChunkInstall::FChunkMonitor::GetName() const
```

Границы Ctags · строки 1437–1448

```
1439 Выбор ветви — switch (Selector.type)
1441   Ветка XPackageChunkSelectorType::Language
1441     Возвращает FString::Printf(TEXT("Language %s"), UTF8_TO_TCHAR(Selector.language))
1442   Ветка XPackageChunkSelectorType::Tag
1442     Возвращает FString::Printf(TEXT("Tag %s"), UTF8_TO_TCHAR(Selector.tag))
1443   Ветка XPackageChunkSelectorType::Chunk
1443     Возвращает FString::Printf(TEXT("Chunk %d"), Selector.chunkId)
1444   Ветка XPackageChunkSelectorType::Feature
1444     Возвращает FString::Printf(TEXT("Feature %s"), UTF8_TO_TCHAR(Selector.feature))
1446 Вызывает checkNoEntry()
1447 Возвращает FString()
```

<a id="sym-693225"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::OnProgressChange

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1450 · function

```
void FGDKPlatformChunkInstall::FChunkMonitor::OnProgressChange()
```

Границы Ctags · строки 1450–1499

```
1452 Объявляет — FScopeLock Lock(&Owner->ChunkDataLock);
1455 Объявляет — XPackageInstallationProgress Progress;
1456 Вызывает XPackageGetInstallationProgress( InstallationMonitorHandle, &Progress )
1457 Записывает в CachedProgress значение (Progress.totalBytes > 0) ? (Progress.installedBytes * 100) / Progress.totalBytes : 0
1458 Вызывает UE_LOGF( LogChunkInstaller, Verbose, "%ls installation progress changed: %llu / %llu bytes (%d%%).%ls", *GetName(), Progress.installedBytes, Progress.totalBytes, CachedProgress, Progress.completed?TEXT(" completed"):TEXT(""))
1461 Объявляет — bool bComplete = false;
1462 Если (Progress.completed && !bInstalled && Progress.totalBytes > 0)
1464   Записывает в bInstalled значение true
1465   Записывает в bComplete значение true
1467 Иначе
1467   Если ((bInstalled || bWasInProgress) && (Progress.installedBytes == 0) && (Progress.totalBytes != UINT64_MAX))
1469     Записывает в bInstalled значение false
1470     Записывает в bComplete значение true
1472   Иначе
1472     Если (Progress.completed && !bInstalled && Progress.totalBytes == 0 && Selector.type != XPackageChunkSelectorType::Chunk)
1474       Объявляет — FName NamedChunk(Selector.tag);
1475       Вызывает Owner->UnavailableChunks.Add(NamedChunk)
1479 Если (bComplete)
1481   Записывает в bWasInProgress значение false
1483   Если (Selector.type == XPackageChunkSelectorType::Chunk)
1485     Объявляет — const uint32 UnrealChunkID = ToUnrealChunkID(Selector.chunkId);
1486     Вызывает Owner->OnChunkInstallationChanged(UnrealChunkID, bInstalled)
1488   Иначе
1490     Объявляет — FName NamedChunk(Selector.tag);
1491     Вызывает Owner->OnNamedChunkInstallationChanged( NamedChunk, bInstalled )
1494 Иначе
1496   Обновляет bWasInProgress операцией |= с (Progress.installedBytes > 0)
```

<a id="sym-693226"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::SetPriority

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1501 · function

```
bool FGDKPlatformChunkInstall::FChunkMonitor::SetPriority(EChunkPriority::Type Priority)
```

Границы Ctags · строки 1501–1514

```
1504 Если (Priority == EChunkPriority::Immediate)
1506   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1508   Объявляет — HRESULT hResult = XPackageChangeChunkInstallOrder( Owner->PackageIdentifier, 1, &Selector );
1509   Вызывает UE_CLOGF(FAILED(hResult), LogChunkInstaller, Error, "Failed to change chunk install order for %ls - 0x%X", *GetName(), hResult )
1510   Возвращает SUCCEEDED(hResult)
1513 Возвращает true
```

<a id="sym-693227"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1516 · function

```
float FGDKPlatformChunkInstall::FChunkMonitor::GetProgress(EChunkProgressReportingType::Type ReportType) const
```

Границы Ctags · строки 1516–1527

```
1519 Если (ReportType != EChunkProgressReportingType::PercentageComplete)
1521   Вызывает UE_LOGF(LogChunkInstaller, Error, "ChunkProgressReportType not supported: %i", (int)ReportType)
1522   Возвращает 0.0f
1526 Возвращает (float)CachedProgress
```

<a id="sym-693228"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1529 · function

```
EChunkLocation::Type FGDKPlatformChunkInstall::FChunkMonitor::GetLocation() const
```

Выбирает возвращаемое выражение по условию bInstalled. При истинном условии вычисляется EChunkLocation::LocalFast, при ложном — EChunkLocation::NotAvailable.

Границы Ctags · строки 1529–1533

```
1532 Возвращает bInstalled ? EChunkLocation::LocalFast : EChunkLocation::NotAvailable
```

<a id="sym-693229"></a>

## LexToString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1538 · function

```
FString LexToString(const XPackageChunkSelector & ChunkSelector)
```

AST · строки 1538–1548

```
1540 Выбор ветви — switch(ChunkSelector.type)
1542   Ветка XPackageChunkSelectorType::Chunk
1542     Возвращает FString::Printf( TEXT("Id:%d"), ChunkSelector.chunkId )
1543   Ветка XPackageChunkSelectorType::Language
1543     Возвращает FString::Printf( TEXT("Lang:%s"), ANSI_TO_TCHAR(ChunkSelector.language) )
1544   Ветка XPackageChunkSelectorType::Tag
1544     Возвращает FString::Printf( TEXT("Tag:%s"), ANSI_TO_TCHAR(ChunkSelector.tag) )
1545   Ветка XPackageChunkSelectorType::Feature
1545     Возвращает FString::Printf( TEXT("Feat:%s"), ANSI_TO_TCHAR(ChunkSelector.feature) )
1546   Ветка default
1546     Возвращает FString::Printf( TEXT("Unknown type:%d"), EnumToUnderlyingType(ChunkSelector.type) )
```

<a id="sym-693230"></a>

## LexToString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Private/GDKPlatformChunkInstall.cpp, строка 1550 · function

```
FString LexToString(XPackageChunkAvailability Availability)
```

AST · строки 1550–1560

```
1552 Выбор ветви — switch(Availability)
1554   Ветка XPackageChunkAvailability::Ready
1554     Возвращает TEXT("Ready")
1555   Ветка XPackageChunkAvailability::Pending
1555     Возвращает TEXT("Pending")
1556   Ветка XPackageChunkAvailability::Installable
1556     Возвращает TEXT("Installable")
1557   Ветка XPackageChunkAvailability::Unavailable
1557     Возвращает TEXT("Unvailable")
1558   Ветка default
1558     Возвращает TEXT("Invalid")
```

<a id="sym-693231"></a>

## FGDKPlatformChunkInstall::FGDKPlatformChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 41 · prototype

```
UE_API FGDKPlatformChunkInstall::FGDKPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-0694.md#sym-693172)

<a id="sym-693232"></a>

## FGDKPlatformChunkInstall::~FGDKPlatformChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 42 · prototype

```
UE_API FGDKPlatformChunkInstall::~FGDKPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-0694.md#sym-693174)

<a id="sym-693233"></a>

## FGDKPlatformChunkInstall::AsyncInit

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 46 · prototype

```
UE_API void FGDKPlatformChunkInstall::AsyncInit(TFunction<void (bool)> OnInitComplete)
```

[Разбор связанной реализации](symbols-0694.md#sym-693183)

<a id="sym-693234"></a>

## FGDKPlatformChunkInstall::IsAvailable

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 48 · prototype

```
UE_API bool FGDKPlatformChunkInstall::IsAvailable() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693175)

<a id="sym-693235"></a>

## FGDKPlatformChunkInstall::GetPakchunkLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 49 · prototype

```
UE_API EChunkLocation::Type FGDKPlatformChunkInstall::GetPakchunkLocation(int32 PakchunkIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693182)

<a id="sym-693236"></a>

## FGDKPlatformChunkInstall::GetProgressReportingTypeSupported

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 50 · function

```
bool FGDKPlatformChunkInstall::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

Результат определяет оператор == для левого операнда ReportType и правого операнда EChunkProgressReportingType::PercentageComplete.

AST · строки 50–50

```
50 Возвращает ReportType == EChunkProgressReportingType::PercentageComplete
```

<a id="sym-693237"></a>

## FGDKPlatformChunkInstall::GetChunkProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 51 · prototype

```
UE_API float FGDKPlatformChunkInstall::GetChunkProgress(uint32 PakchunkIndex,EChunkProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-0694.md#sym-693200)

<a id="sym-693238"></a>

## FGDKPlatformChunkInstall::GetInstallSpeed

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 52 · function

```
EChunkInstallSpeed::Type FGDKPlatformChunkInstall::GetInstallSpeed()
```

AST · строки 52–52

```
52 Возвращает EChunkInstallSpeed::Slow
```

<a id="sym-693239"></a>

## FGDKPlatformChunkInstall::SetInstallSpeed

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 53 · function

```
bool FGDKPlatformChunkInstall::SetInstallSpeed(EChunkInstallSpeed::Type InstallSpeed)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-693240"></a>

## FGDKPlatformChunkInstall::PrioritizePakchunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 54 · prototype

```
UE_API bool FGDKPlatformChunkInstall::PrioritizePakchunk(int32 PakchunkIndex,EChunkPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0694.md#sym-693181)

<a id="sym-693241"></a>

## FGDKPlatformChunkInstall::DebugStartNextChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 55 · function

```
bool FGDKPlatformChunkInstall::DebugStartNextChunk()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-693242"></a>

## FGDKPlatformChunkInstall::ExternalNotifyChunkAvailable

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 56 · prototype

```
UE_API void FGDKPlatformChunkInstall::ExternalNotifyChunkAvailable(uint32 PakchunkIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693179)

<a id="sym-693243"></a>

## FGDKPlatformChunkInstall::SupportsNamedChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 58 · function

```
bool FGDKPlatformChunkInstall::SupportsNamedChunkInstall() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-693244"></a>

## FGDKPlatformChunkInstall::IsNamedChunkInProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 59 · prototype

```
UE_API bool FGDKPlatformChunkInstall::IsNamedChunkInProgress(const FName NamedChunk)
```

[Разбор связанной реализации](symbols-0694.md#sym-693205)

<a id="sym-693245"></a>

## FGDKPlatformChunkInstall::InstallNamedChunks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 60 · prototype

```
UE_API bool FGDKPlatformChunkInstall::InstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

[Разбор связанной реализации](symbols-0694.md#sym-693208)

<a id="sym-693246"></a>

## FGDKPlatformChunkInstall::UninstallNamedChunks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 61 · prototype

```
UE_API bool FGDKPlatformChunkInstall::UninstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

[Разбор связанной реализации](symbols-0694.md#sym-693209)

<a id="sym-693247"></a>

## FGDKPlatformChunkInstall::GetNamedChunkLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 62 · prototype

```
UE_API EChunkLocation::Type FGDKPlatformChunkInstall::GetNamedChunkLocation(const FName NamedChunk)
```

[Разбор связанной реализации](symbols-0694.md#sym-693199)

<a id="sym-693248"></a>

## FGDKPlatformChunkInstall::GetNamedChunkProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 63 · prototype

```
UE_API float FGDKPlatformChunkInstall::GetNamedChunkProgress(const FName NamedChunk,EChunkProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-0694.md#sym-693201)

<a id="sym-693249"></a>

## FGDKPlatformChunkInstall::PrioritizeNamedChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 64 · prototype

```
UE_API bool FGDKPlatformChunkInstall::PrioritizeNamedChunk(const FName NamedChunk,EChunkPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0694.md#sym-693203)

<a id="sym-693250"></a>

## FGDKPlatformChunkInstall::CancelNamedChunksInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 65 · prototype

```
UE_API bool FGDKPlatformChunkInstall::CancelNamedChunksInstall(const TArrayView<const FName> & NamedChunks)
```

[Разбор связанной реализации](symbols-0694.md#sym-693204)

<a id="sym-693251"></a>

## FGDKPlatformChunkInstall::GetNamedChunkType

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 66 · prototype

```
UE_API ENamedChunkType FGDKPlatformChunkInstall::GetNamedChunkType(const FName NamedChunk) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693211)

<a id="sym-693252"></a>

## FGDKPlatformChunkInstall::GetNamedChunksByType

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 67 · prototype

```
UE_API TArray<FName> FGDKPlatformChunkInstall::GetNamedChunksByType(ENamedChunkType NamedChunkType) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693210)

<a id="sym-693253"></a>

## FGDKPlatformChunkInstall::SupportsBundleSource

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 69 · function

```
bool FGDKPlatformChunkInstall::SupportsBundleSource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-693254"></a>

## FGDKPlatformChunkInstall::SetAutoPakMountingEnabled

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 71 · prototype

```
UE_API bool FGDKPlatformChunkInstall::SetAutoPakMountingEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0694.md#sym-693215)

<a id="sym-693255"></a>

## FGDKPlatformChunkInstall::GetPakFilesInNamedChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 72 · prototype

```
UE_API bool FGDKPlatformChunkInstall::GetPakFilesInNamedChunk(const FName NamedChunk,TArray<FString> & OutFilesInChunk) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693212)

<a id="sym-693256"></a>

## FGDKPlatformChunkInstall::GetNamedChunkInstallationStatus

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 73 · prototype

```
UE_API bool FGDKPlatformChunkInstall::GetNamedChunkInstallationStatus(const FName NamedChunk,FChunkInstallationStatusDetail & OutChunkStatusDetail) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693213)

<a id="sym-693257"></a>

## FGDKPlatformChunkInstall::IsNamedChunkForCurrentLocale

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 74 · prototype

```
UE_API bool FGDKPlatformChunkInstall::IsNamedChunkForCurrentLocale(const FName NamedChunk) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693214)

<a id="sym-693258"></a>

## FGDKPlatformChunkInstall::DebugDumpChunkState

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 77 · prototype

```
UE_API void FGDKPlatformChunkInstall::DebugDumpChunkState()
```

[Разбор связанной реализации](symbols-0694.md#sym-693218)

Комментарий исходника

```
helper functions
```

<a id="sym-693259"></a>

## FGDKPlatformChunkInstall::PrioritizeChunk

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 85 · prototype

```
UE_API bool FGDKPlatformChunkInstall::PrioritizeChunk(uint32 UnrealChunkID,EChunkPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0694.md#sym-693202)

Комментарий исходника

```
IPlatformChunkInstall implementation
```

<a id="sym-693260"></a>

## FGDKPlatformChunkInstall::GetChunkLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 86 · prototype

```
UE_API EChunkLocation::Type FGDKPlatformChunkInstall::GetChunkLocation(uint32 UnrealChunkID)
```

[Разбор связанной реализации](symbols-0694.md#sym-693198)

<a id="sym-693261"></a>

## FGDKPlatformChunkInstall::MountPaks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 90 · prototype

```
UE_API bool FGDKPlatformChunkInstall::MountPaks(uint32 UnrealChunkID)
```

[Разбор связанной реализации](symbols-0694.md#sym-693176)

<a id="sym-693262"></a>

## FGDKPlatformChunkInstall::UnMountPaks

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 91 · prototype

```
UE_API bool FGDKPlatformChunkInstall::UnMountPaks(uint32 UnrealChunkID)
```

[Разбор связанной реализации](symbols-0694.md#sym-693178)

<a id="sym-693263"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::FChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 101 · prototype

```
FGDKPlatformChunkInstall::FChunkMonitor::FChunkMonitor(FGDKPlatformChunkInstall & Owner,const XPackageChunkSelector & InSelector,XPackageChunkAvailability InInitialAvailability)
```

[Разбор связанной реализации](symbols-0694.md#sym-693220)

<a id="sym-693264"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::~FChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 102 · prototype

```
FGDKPlatformChunkInstall::FChunkMonitor::~FChunkMonitor()
```

[Разбор связанной реализации](symbols-0694.md#sym-693222)

<a id="sym-693265"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetDebugString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 104 · prototype

```
FString FGDKPlatformChunkInstall::FChunkMonitor::GetDebugString() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693223)

<a id="sym-693266"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetName

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 105 · prototype

```
FString FGDKPlatformChunkInstall::FChunkMonitor::GetName() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693224)

<a id="sym-693267"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::OnProgressChange

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 106 · prototype

```
void FGDKPlatformChunkInstall::FChunkMonitor::OnProgressChange()
```

[Разбор связанной реализации](symbols-0694.md#sym-693225)

<a id="sym-693268"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::SetPriority

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 108 · prototype

```
bool FGDKPlatformChunkInstall::FChunkMonitor::SetPriority(EChunkPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0694.md#sym-693226)

<a id="sym-693269"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetProgress

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 109 · prototype

```
float FGDKPlatformChunkInstall::FChunkMonitor::GetProgress(EChunkProgressReportingType::Type ReportType) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693227)

<a id="sym-693270"></a>

## FGDKPlatformChunkInstall::FChunkMonitor::GetLocation

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 110 · prototype

```
EChunkLocation::Type FGDKPlatformChunkInstall::FChunkMonitor::GetLocation() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693228)

<a id="sym-693271"></a>

## FGDKPlatformChunkInstall::CreateChunkDataFromPackageManifest

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 134 · prototype

```
UE_API bool FGDKPlatformChunkInstall::CreateChunkDataFromPackageManifest()
```

[Разбор связанной реализации](symbols-0694.md#sym-693192)

<a id="sym-693272"></a>

## FGDKPlatformChunkInstall::CreateChunkDataForPackage

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 136 · prototype

```
UE_API void FGDKPlatformChunkInstall::CreateChunkDataForPackage(const XPackageDetails & Details)
```

[Разбор связанной реализации](symbols-0694.md#sym-693186)

<a id="sym-693273"></a>

## FGDKPlatformChunkInstall::OnNamedChunkInstallationChanged

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 138 · prototype

```
UE_API void FGDKPlatformChunkInstall::OnNamedChunkInstallationChanged(const FName NamedChunk,bool bIsInstalled)
```

[Разбор связанной реализации](symbols-0694.md#sym-693196)

<a id="sym-693274"></a>

## FGDKPlatformChunkInstall::OnChunkInstallationChanged

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 139 · prototype

```
UE_API void FGDKPlatformChunkInstall::OnChunkInstallationChanged(uint32 UnrealChunkID,bool bIsInstalled)
```

[Разбор связанной реализации](symbols-0694.md#sym-693195)

<a id="sym-693275"></a>

## FGDKPlatformChunkInstall::FindChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 140 · prototype

```
UE_API FChunkMonitor * FGDKPlatformChunkInstall::FindChunkMonitor(uint32 UnrealChunkID)
```

[Разбор связанной реализации](symbols-0694.md#sym-693193)

<a id="sym-693276"></a>

## FGDKPlatformChunkInstall::FindChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 141 · prototype

```
UE_API FChunkMonitor * FGDKPlatformChunkInstall::FindChunkMonitor(const FName NamedChunk)
```

[Разбор связанной реализации](symbols-0694.md#sym-693194)

<a id="sym-693277"></a>

## FGDKPlatformChunkInstall::FindChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 142 · function

```
const FChunkMonitor * FGDKPlatformChunkInstall::FindChunkMonitor(uint32 UnrealChunkID) const
```

AST · строки 142–142

```
142 Возвращает const_cast<FGDKPlatformChunkInstall*>(this)->FindChunkMonitor(UnrealChunkID)
```

<a id="sym-693278"></a>

## FGDKPlatformChunkInstall::FindChunkMonitor

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 143 · function

```
const FChunkMonitor * FGDKPlatformChunkInstall::FindChunkMonitor(const FName NamedChunk) const
```

AST · строки 143–143

```
143 Возвращает const_cast<FGDKPlatformChunkInstall*>(this)->FindChunkMonitor(NamedChunk)
```

<a id="sym-693279"></a>

## FGDKPlatformChunkInstall::AddToTicker

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 146 · prototype

```
UE_API void FGDKPlatformChunkInstall::AddToTicker()
```

[Разбор связанной реализации](symbols-0694.md#sym-693216)

Комментарий исходника

```
ticker & deferred operations
```

<a id="sym-693280"></a>

## FGDKPlatformChunkInstall::RemoveFromTicker

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 147 · prototype

```
UE_API void FGDKPlatformChunkInstall::RemoveFromTicker()
```

[Разбор связанной реализации](symbols-0694.md#sym-693217)

<a id="sym-693281"></a>

## FGDKPlatformChunkInstall::Tick

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 148 · prototype

```
UE_API bool FGDKPlatformChunkInstall::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0694.md#sym-693206)

<a id="sym-693282"></a>

## FGDKPlatformChunkInstall::FGDKCustomChunkSelector::FGDKCustomChunkSelector

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 158 · prototype

```
FGDKPlatformChunkInstall::FGDKCustomChunkSelector::FGDKCustomChunkSelector(const TSet<FName> & NamedChunks,FGDKPlatformChunkInstall * Owner)
```

[Разбор связанной реализации](symbols-0694.md#sym-693219)

<a id="sym-693283"></a>

## FGDKPlatformChunkInstall::FGDKCustomChunkSelector::ToString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 159 · function

```
const FString & FGDKPlatformChunkInstall::FGDKCustomChunkSelector::ToString() const
```

Границы Ctags · строки 159–159

```
159 Возвращает StringTagList
```

<a id="sym-693284"></a>

## FGDKPlatformChunkInstall::FGDKCustomChunkSelector::Num

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 160 · function

```
const uint32 FGDKPlatformChunkInstall::FGDKCustomChunkSelector::Num() const
```

Возвращает результат ChunkSelectors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает ChunkSelectors.Num()
```

<a id="sym-693285"></a>

## FGDKPlatformChunkInstall::FGDKCustomChunkSelector::Get

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 161 · function

```
XPackageChunkSelector * FGDKPlatformChunkInstall::FGDKCustomChunkSelector::Get()
```

Возвращает результат ChunkSelectors.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает ChunkSelectors.GetData()
```

<a id="sym-693286"></a>

## LexToString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 170 · prototype

```
FString UE_API LexToString(const XPackageChunkSelector & ChunkSelector)
```

[Разбор связанной реализации](symbols-0694.md#sym-693229)

<a id="sym-693287"></a>

## LexToString

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/Public/GDKPlatformChunkInstall.h, строка 171 · prototype

```
FString UE_API LexToString(XPackageChunkAvailability Availability)
```

[Разбор связанной реализации](symbols-0694.md#sym-693230)

<a id="sym-693288"></a>

## FAsyncKeyboardEntryUserData::FAsyncKeyboardEntryUserData

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 41 · function

```
FAsyncKeyboardEntryUserData::FAsyncKeyboardEntryUserData(FGDKPlatformTextField * InTextField,TWeakPtr<IVirtualKeyboardEntry> InWeakTextEntryWidget)
```

AST · строки 41–46

```
42 Инициализирует — : TextField(InTextField) , WeakTextEntryWidget(InWeakTextEntryWidget)
45 Вызывает IGDKRuntimeModule::Get().Internal_HandlePlatformTextFieldVisible(true)
```

<a id="sym-693289"></a>

## FAsyncKeyboardEntryUserData::~FAsyncKeyboardEntryUserData

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 48 · function

```
FAsyncKeyboardEntryUserData::~FAsyncKeyboardEntryUserData()
```

AST · строки 48–51

```
50 Вызывает IGDKRuntimeModule::Get().Internal_HandlePlatformTextFieldVisible(false)
```

<a id="sym-693290"></a>

## FGDKPlatformTextField::FGDKPlatformTextField

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 57 · function

```
FGDKPlatformTextField::FGDKPlatformTextField()
```

Выполняет присваивание DebounceTime из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в DebounceTime значение 0.0f
```

<a id="sym-693291"></a>

## FGDKPlatformTextField::~FGDKPlatformTextField

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 62 · function

```
FGDKPlatformTextField::~FGDKPlatformTextField()
```

Передаёт управление KillExisitingDialog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает KillExisitingDialog()
```

<a id="sym-693292"></a>

## FGDKPlatformTextField::KillExisitingDialog

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 67 · function

```
void FGDKPlatformTextField::KillExisitingDialog()
```

AST · строки 67–79

```
69 Вызывает check(IsInGameThread())
71 Объявляет — FScopeLock Lock(&AsyncBlockCrit);
74 Если (KeyboardAsyncBlock.IsValid())
76   Вызывает XAsyncCancel(KeyboardAsyncBlock->GetInnerBlockForGDKAPI())
77   Операция — (void)KeyboardAsyncBlock.Release()
```

<a id="sym-693293"></a>

## FGDKPlatformTextField::ShowVirtualKeyboard

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 81 · function

```
void FGDKPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

AST с фрагментами · строки 81–207

```
83 Объявляет — bool bCanShow = (FPlatformTime::Seconds() >= DebounceTime);
85 Вызывает KillExisitingDialog()
87 Если (bShow && bCanShow)
89   Объявляет — XGameUiTextEntryInputScope InputScope = XGameUiTextEntryInputScope::Default;
90   Выбор ветви — switch (TextEntryWidget->GetVirtualKeyboardType())
92     Ветка EKeyboardType::Keyboard_Number
93       Записывает в InputScope значение XGameUiTextEntryInputScope::Number
94       Выходит из ближайшего цикла или switch — break;
95     Ветка EKeyboardType::Keyboard_Web
96       Записывает в InputScope значение XGameUiTextEntryInputScope::Url
97       Выходит из ближайшего цикла или switch — break;
98     Ветка EKeyboardType::Keyboard_Email
99       Записывает в InputScope значение XGameUiTextEntryInputScope::EmailSmtpAddress
100       Выходит из ближайшего цикла или switch — break;
101     Ветка EKeyboardType::Keyboard_Password
102       Записывает в InputScope значение XGameUiTextEntryInputScope::Password
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EKeyboardType::Keyboard_AlphaNumeric
105       Записывает в InputScope значение XGameUiTextEntryInputScope::Alphanumeric
106       Выходит из ближайшего цикла или switch — break;
107     Ветка EKeyboardType::Keyboard_Default
108     Ветка default
109       Записывает в InputScope значение XGameUiTextEntryInputScope::Default
110       Выходит из ближайшего цикла или switch — break;
113   Вызывает check(KeyboardAsyncBlock.IsValid() == false)
115   Объявляет — FAsyncKeyboardEntryUserData* UserData = new FAsyncKeyboardEntryUserData( this, TextEntryWidget );
116   Записывает в KeyboardAsyncBlock значение MakeUnique<FGDKAsyncBlock>(UserData, [](FGDKAsyncBlock* AsyncBlock) { // Take ownership of the userdata TUniquePtr<FAsyncKeyboardEntryUserData> UserData((FAsyncKeyboardEntryUserData*)AsyncBlock->GetUserData()); FGDKPlatformTextField* TextField = UserData->TextField; TWeakPtr<IVirtualKeyboardEntry> WeakTextEntryWidget = UserData->WeakTextEntryWidget; HRESULT Status = XAsyncGetStatus( AsyncBlock->GetInnerBlockForGDKAPI(), false ); // Only call into background thread functions, don't access any resources created on the main thread.
			switch (Status)
			{
				case S_OK:
				{
					uint32 ResultSize = 0;
					XGameUiShowTextEntryResultSize( AsyncBlock->GetInnerBlockForGDKAPI(), &ResultSize );						
					char* ResultTextBuffer = new char[ResultSize+1];
					XGameUiShowTextEntryResult( AsyncBlock->GetInnerBlockForGDKAPI(), ResultSize, ResultTextBuffer, nullptr );

					FString StringResult(UTF8_TO_TCHAR(ResultTextBuffer));
					delete[] ResultTextBuffer;

					TextField->VirtualKeyboardCallbackBackgroundThread(WeakTextEntryWidget, StringResult, ETextEntryType::TextEntryAccepted);
					break;
				}
				default:
				{
					UE_LOGF(LogSlate, Verbose, "Virtual Keyboard returned without text due to an error state %x.", Status);
					// Error falls through to the canceled case
				}
				case E_ABORT:
				{
					// Canceled returns original text and sends the TextEntryCanceld status
					TextField->VirtualKeyboardCallbackBackgroundThread(WeakTextEntryWidget, TEXT(""), ETextEntryType::TextEntryCanceled);
					break;
				}
			}

			FScopeLock Lock(&TextField->AsyncBlockCrit);
			// We may have raced with KillExisitingDialog so we acquire the lock to make sure they aren't trying to cancel us if (TextField->KeyboardAsyncBlock.Get() == AsyncBlock) { (void)TextField->KeyboardAsyncBlock.Release(); } delete AsyncBlock; })
164   Объявляет — HRESULT Result = XGameUiShowTextEntryAsync( KeyboardAsyncBlock->GetInnerBlockForGDKAPI(), TCHAR_TO_UTF8( *TextEntryWidget->GetHintText().ToString() ), "", TCHAR_TO_UTF8( *TextEntryWidget->GetText().ToString() ), InputScope, 0 );
170   Если ( Result != S_OK )
175     Операция — delete UserData
176     Записывает в UserData значение nullptr
177     Вызывает KeyboardAsyncBlock.Reset()
179     Если (Result == E_ACCESSDENIED)
182       Вызывает UE_LOGF(LogSlate, Verbose, "Virtual Keyboard was invoked when the application did not have focus.")
183       Завершает вызов без значения
186     Вызывает UE_LOGF(LogSlate, Warning, "Virtual Keyboard failed with exception %x", Result)
187     Завершает вызов без значения
189   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
190     Операция — else { if (int32 Secs = CVarAutoCancelKeyboard.GetValueOnGameThread()) { Async(EAsyncExecution::ThreadPool, [this, Secs]() { FPlatformProcess::Sleep((float)Secs); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { KillExisitingDialog(); }); }); } }
202 Иначе
202   Если (bShow && !bCanShow)
204     Вызывает UE_LOGF(LogSlate, Warning, "Ignoring Virtual Keyboard show request because it was closed too recently")
```

<a id="sym-693294"></a>

## FGDKPlatformTextField::ShowVirtualKeyboard::__anonca1193870102

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 117 · function

```
FGDKPlatformTextField::ShowVirtualKeyboard::__anonca1193870102(FGDKAsyncBlock* AsyncBlock)
```

Лямбда AST · строки 117–162

```
116 Захват лямбды — []
119 Объявляет — TUniquePtr<FAsyncKeyboardEntryUserData> UserData((FAsyncKeyboardEntryUserData*)AsyncBlock->GetUserData());
120 Объявляет — FGDKPlatformTextField* TextField = UserData->TextField;
121 Объявляет — TWeakPtr<IVirtualKeyboardEntry> WeakTextEntryWidget = UserData->WeakTextEntryWidget;
123 Объявляет — HRESULT Status = XAsyncGetStatus( AsyncBlock->GetInnerBlockForGDKAPI(), false );
126 Выбор ветви — switch (Status)
128   Ветка S_OK
130     Объявляет — uint32 ResultSize = 0;
131     Вызывает XGameUiShowTextEntryResultSize( AsyncBlock->GetInnerBlockForGDKAPI(), &ResultSize )
132     Объявляет — char* ResultTextBuffer = new char[ResultSize+1];
133     Вызывает XGameUiShowTextEntryResult( AsyncBlock->GetInnerBlockForGDKAPI(), ResultSize, ResultTextBuffer, nullptr )
135     Объявляет — FString StringResult(UTF8_TO_TCHAR(ResultTextBuffer));
136     Операция — delete[] ResultTextBuffer
138     Вызывает TextField->VirtualKeyboardCallbackBackgroundThread(WeakTextEntryWidget, StringResult, ETextEntryType::TextEntryAccepted)
139     Выходит из ближайшего цикла или switch — break;
141   Ветка default
143     Вызывает UE_LOGF(LogSlate, Verbose, "Virtual Keyboard returned without text due to an error state %x.", Status)
146   Ветка E_ABORT
149     Вызывает TextField->VirtualKeyboardCallbackBackgroundThread(WeakTextEntryWidget, TEXT(""), ETextEntryType::TextEntryCanceled)
150     Выходит из ближайшего цикла или switch — break;
154 Объявляет — FScopeLock Lock(&TextField->AsyncBlockCrit);
156 Если (TextField->KeyboardAsyncBlock.Get() == AsyncBlock)
158   Операция — (void)TextField->KeyboardAsyncBlock.Release()
161 Операция — delete AsyncBlock
```

<a id="sym-693295"></a>

## FGDKPlatformTextField::ShowVirtualKeyboard::__anonca1193870202

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 194 · function

```
FGDKPlatformTextField::ShowVirtualKeyboard::__anonca1193870202()
```

Лямбда AST · строки 194–197

```
194 Захват лямбды — [this, Secs]
195 Вызывает FPlatformProcess::Sleep((float)Secs)
196 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { KillExisitingDialog(); })
```

<a id="sym-693296"></a>

## FGDKPlatformTextField::ShowVirtualKeyboard::__anonca1193870202::__anonca1193870302

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 196 · function

```
FGDKPlatformTextField::ShowVirtualKeyboard::__anonca1193870202::__anonca1193870302()
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [this]
196 Вызывает KillExisitingDialog()
```

<a id="sym-693297"></a>

## FGDKPlatformTextField::VirtualKeyboardCallbackBackgroundThread

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 209 · function

```
void FGDKPlatformTextField::VirtualKeyboardCallbackBackgroundThread(TWeakPtr<IVirtualKeyboardEntry> WeakTextEntryWidget,FString StringResult,ETextEntryType EntryType)
```

AST · строки 209–214

```
211 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, WeakTextEntryWidget, StringResult, EntryType]() { VirtualKeyboardCallbackGameThread(WeakTextEntryWidget, StringResult, EntryType); })
```

<a id="sym-693298"></a>

## FGDKPlatformTextField::VirtualKeyboardCallbackBackgroundThread::__anonca1193870402

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 211 · function

```
FGDKPlatformTextField::VirtualKeyboardCallbackBackgroundThread::__anonca1193870402()
```

Лямбда AST · строки 211–213

```
211 Захват лямбды — [this, WeakTextEntryWidget, StringResult, EntryType]
212 Вызывает VirtualKeyboardCallbackGameThread(WeakTextEntryWidget, StringResult, EntryType)
```

<a id="sym-693299"></a>

## FGDKPlatformTextField::VirtualKeyboardCallbackGameThread

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKPlatformTextField.cpp, строка 216 · function

```
void FGDKPlatformTextField::VirtualKeyboardCallbackGameThread(TWeakPtr<IVirtualKeyboardEntry> WeakTextEntryWidget,FString StringResult,ETextEntryType EntryType)
```

AST · строки 216–240

```
218 Вызывает check(IsInGameThread())
223 Если (TSharedPtr<IVirtualKeyboardEntry> StrongTextEntryWidget = WeakTextEntryWidget.Pin())
225   Выбор ветви — switch (EntryType)
227     Ветка ETextEntryType::TextEntryAccepted
228       Вызывает StrongTextEntryWidget->SetTextFromVirtualKeyboard(FText::FromString(StringResult), ETextEntryType::TextEntryAccepted)
229       Выходит из ближайшего цикла или switch — break;
230     Ветка ETextEntryType::TextEntryCanceled
231       Вызывает StrongTextEntryWidget->SetTextFromVirtualKeyboard(StrongTextEntryWidget->GetText(), ETextEntryType::TextEntryCanceled)
232       Выходит из ближайшего цикла или switch — break;
233     Ветка default
234       Вызывает check(false)
239 Записывает в DebounceTime значение FPlatformTime::Seconds() + CVarGDKVirtualKeyboardDebounceDelaySeconds.GetValueOnGameThread()
```

<a id="sym-693300"></a>

## FGDKVirtualKeyboardModule::StartupModule

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKVirtualKeyboardModule.cpp, строка 17 · function

```
void FGDKVirtualKeyboardModule::StartupModule()
```

AST · строки 17–20

```
19 Вызывает IModularFeatures::Get().RegisterModularFeature(IPlatformTextFieldFactory::FeatureName, this)
```

<a id="sym-693301"></a>

## FGDKVirtualKeyboardModule::ShutdownModule

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKVirtualKeyboardModule.cpp, строка 22 · function

```
void FGDKVirtualKeyboardModule::ShutdownModule()
```

AST · строки 22–25

```
24 Вызывает IModularFeatures::Get().UnregisterModularFeature(IPlatformTextFieldFactory::FeatureName, this)
```

<a id="sym-693302"></a>

## FGDKVirtualKeyboardModule::CreateInstance

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKVirtualKeyboardModule.cpp, строка 28 · function

```
TUniquePtr<IPlatformTextField> FGDKVirtualKeyboardModule::CreateInstance()
```

AST · строки 28–31

```
30 Возвращает MakeUnique<FGDKPlatformTextField>()
```

<a id="sym-693303"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKVirtualKeyboardModule.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FGDKVirtualKeyboardModule,GDKVirtualKeyboard)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-693304"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Private/GDKVirtualKeyboardModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,GDKVirtualKeyboard)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-693305"></a>

## FGDKPlatformTextField::FGDKPlatformTextField

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Public/GDKPlatformTextField.h, строка 13 · prototype

```
FGDKPlatformTextField::FGDKPlatformTextField()
```

[Разбор связанной реализации](symbols-0694.md#sym-693290)

<a id="sym-693306"></a>

## FGDKPlatformTextField::~FGDKPlatformTextField

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Public/GDKPlatformTextField.h, строка 14 · prototype

```
FGDKPlatformTextField::~FGDKPlatformTextField()
```

[Разбор связанной реализации](symbols-0694.md#sym-693291)

<a id="sym-693307"></a>

## FGDKPlatformTextField::ShowVirtualKeyboard

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Public/GDKPlatformTextField.h, строка 16 · prototype

```
void FGDKPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

[Разбор связанной реализации](symbols-0694.md#sym-693293)

<a id="sym-693308"></a>

## FGDKPlatformTextField::VirtualKeyboardCallbackBackgroundThread

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Public/GDKPlatformTextField.h, строка 19 · prototype

```
void FGDKPlatformTextField::VirtualKeyboardCallbackBackgroundThread(TWeakPtr<IVirtualKeyboardEntry> WeakTextEntryWidget,FString StringResult,ETextEntryType EntryType)
```

[Разбор связанной реализации](symbols-0694.md#sym-693297)

<a id="sym-693309"></a>

## FGDKPlatformTextField::VirtualKeyboardCallbackGameThread

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Public/GDKPlatformTextField.h, строка 20 · prototype

```
void FGDKPlatformTextField::VirtualKeyboardCallbackGameThread(TWeakPtr<IVirtualKeyboardEntry> WeakTextEntryWidget,FString StringResult,ETextEntryType EntryType)
```

[Разбор связанной реализации](symbols-0694.md#sym-693299)

<a id="sym-693310"></a>

## FGDKPlatformTextField::KillExisitingDialog

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/Public/GDKPlatformTextField.h, строка 22 · prototype

```
void FGDKPlatformTextField::KillExisitingDialog()
```

[Разбор связанной реализации](symbols-0694.md#sym-693292)

<a id="sym-693311"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMicrosoftSpatialSound,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-693312"></a>

## LogMicrosoftSpatialAudioError

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 17 · function

```
void LogMicrosoftSpatialAudioError(HRESULT Result,int32 LineNumber)
```

AST · строки 17–141

```
19 Объявляет — FString ErrorString;
21 Ветка препроцессора — #if PLATFORM_WINDOWS
22   Выбор ветви — switch (Result)
24     Ветка REGDB_E_CLASSNOTREG
25       Записывает в ErrorString значение TEXT("REGDB_E_CLASSNOTREG")
26       Выходит из ближайшего цикла или switch — break;
28     Ветка CLASS_E_NOAGGREGATION
29       Записывает в ErrorString значение TEXT("CLASS_E_NOAGGREGATION")
30       Выходит из ближайшего цикла или switch — break;
32     Ветка E_NOINTERFACE
33       Записывает в ErrorString значение TEXT("E_NOINTERFACE")
34       Выходит из ближайшего цикла или switch — break;
36     Ветка E_POINTER
37       Записывает в ErrorString значение TEXT("E_POINTER")
38       Выходит из ближайшего цикла или switch — break;
40     Ветка E_INVALIDARG
41       Записывает в ErrorString значение TEXT("E_INVALIDARG")
42       Выходит из ближайшего цикла или switch — break;
44     Ветка E_OUTOFMEMORY
45       Записывает в ErrorString значение TEXT("E_OUTOFMEMORY")
46       Выходит из ближайшего цикла или switch — break;
48     Ветка AUDCLNT_E_UNSUPPORTED_FORMAT
49       Записывает в ErrorString значение TEXT("AUDCLNT_E_UNSUPPORTED_FORMAT")
50       Выходит из ближайшего цикла или switch — break;
52     Ветка SPTLAUDCLNT_E_DESTROYED
53       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_DESTROYED")
54       Выходит из ближайшего цикла или switch — break;
56     Ветка SPTLAUDCLNT_E_OUT_OF_ORDER
57       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_OUT_OF_ORDER")
58       Выходит из ближайшего цикла или switch — break;
60     Ветка SPTLAUDCLNT_E_RESOURCES_INVALIDATED
61       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_RESOURCES_INVALIDATED")
62       Выходит из ближайшего цикла или switch — break;
64     Ветка SPTLAUDCLNT_E_NO_MORE_OBJECTS
65       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_NO_MORE_OBJECTS")
66       Выходит из ближайшего цикла или switch — break;
68     Ветка SPTLAUDCLNT_E_PROPERTY_NOT_SUPPORTED
69       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_PROPERTY_NOT_SUPPORTED")
70       Выходит из ближайшего цикла или switch — break;
72     Ветка SPTLAUDCLNT_E_ERRORS_IN_OBJECT_CALLS
73       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_ERRORS_IN_OBJECT_CALLS")
74       Выходит из ближайшего цикла или switch — break;
76     Ветка SPTLAUDCLNT_E_METADATA_FORMAT_NOT_SUPPORTED
77       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_METADATA_FORMAT_NOT_SUPPORTED")
78       Выходит из ближайшего цикла или switch — break;
80     Ветка SPTLAUDCLNT_E_STREAM_NOT_AVAILABLE
81       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_STREAM_NOT_AVAILABLE")
82       Выходит из ближайшего цикла или switch — break;
84     Ветка SPTLAUDCLNT_E_INVALID_LICENSE
85       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_INVALID_LICENSE")
86       Выходит из ближайшего цикла или switch — break;
88     Ветка SPTLAUDCLNT_E_STREAM_NOT_STOPPED
89       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_STREAM_NOT_STOPPED")
90       Выходит из ближайшего цикла или switch — break;
92     Ветка SPTLAUDCLNT_E_STATIC_OBJECT_NOT_AVAILABLE
93       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_STATIC_OBJECT_NOT_AVAILABLE")
94       Выходит из ближайшего цикла или switch — break;
96     Ветка SPTLAUDCLNT_E_OBJECT_ALREADY_ACTIVE
97       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_OBJECT_ALREADY_ACTIVE")
98       Выходит из ближайшего цикла или switch — break;
100     Ветка SPTLAUDCLNT_E_INTERNAL
101       Записывает в ErrorString значение TEXT("SPTLAUDCLNT_E_INTERNAL")
102       Выходит из ближайшего цикла или switch — break;
104     Ветка AUDCLNT_E_BUFFER_ERROR
105       Записывает в ErrorString значение TEXT("AUDCLNT_E_BUFFER_ERROR")
106       Выходит из ближайшего цикла или switch — break;
108     Ветка AUDCLNT_E_BUFFER_TOO_LARGE
109       Записывает в ErrorString значение TEXT("AUDCLNT_E_BUFFER_TOO_LARGE")
110       Выходит из ближайшего цикла или switch — break;
112     Ветка AUDCLNT_E_BUFFER_SIZE_ERROR
113       Записывает в ErrorString значение TEXT("AUDCLNT_E_BUFFER_SIZE_ERROR")
114       Выходит из ближайшего цикла или switch — break;
116     Ветка AUDCLNT_E_OUT_OF_ORDER
117       Записывает в ErrorString значение TEXT("AUDCLNT_E_OUT_OF_ORDER")
118       Выходит из ближайшего цикла или switch — break;
120     Ветка AUDCLNT_E_DEVICE_INVALIDATED
121       Записывает в ErrorString значение TEXT("AUDCLNT_E_DEVICE_INVALIDATED")
122       Выходит из ближайшего цикла или switch — break;
124     Ветка AUDCLNT_E_BUFFER_OPERATION_PENDING
125       Записывает в ErrorString значение TEXT("AUDCLNT_E_BUFFER_OPERATION_PENDING")
126       Выходит из ближайшего цикла или switch — break;
128     Ветка AUDCLNT_E_SERVICE_NOT_RUNNING
129       Записывает в ErrorString значение TEXT("AUDCLNT_E_SERVICE_NOT_RUNNING")
130       Выходит из ближайшего цикла или switch — break;
132     Ветка default
133       Записывает в ErrorString значение FString::Printf(TEXT("UKNOWN (HRESULT=%d)"), (int32)Result)
134       Выходит из ближайшего цикла или switch — break;
136   Ветка препроцессора — #else
137     Записывает в ErrorString значение FString::Printf(TEXT("UKNOWN: '%d'"), (int32)Result)
139 Записывает в ErrorString значение FString::Printf(TEXT("%s, line number %d"), *ErrorString, LineNumber)
140 Вызывает UE_LOGF(LogMicrosoftSpatialSound, Error, "%ls", *ErrorString)
```

<a id="sym-693313"></a>

## UnrealToMicrosoftSpatialSoundCoordinates

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 159 · function

```
FVector UnrealToMicrosoftSpatialSoundCoordinates(const FVector & Input,float InDistance)
```

AST · строки 159–162

```
161 Возвращает { UnrealUnitsToMeters * Input.Y * InDistance, UnrealUnitsToMeters * Input.X * InDistance, -UnrealUnitsToMeters * Input.Z * InDistance }
```

<a id="sym-693314"></a>

## FMicrosoftSpatialSound::FMicrosoftSpatialSound

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 164 · function

```
FMicrosoftSpatialSound::FMicrosoftSpatialSound()
```

AST · строки 164–171

```
165 Инициализирует — : MinFramesRequiredPerObjectUpdate(0) , MaxDynamicObjects(0) , SpatialAudioRenderThread(nullptr) , SAC(nullptr) , bIsInitialized(false)
170 Пустое тело функции.
```

<a id="sym-693315"></a>

## FMicrosoftSpatialSound::~FMicrosoftSpatialSound

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 176 · function

```
FMicrosoftSpatialSound::~FMicrosoftSpatialSound()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Shutdown()
```

<a id="sym-693316"></a>

## FMicrosoftSpatialSound::FreeResources

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 182 · function

```
void FMicrosoftSpatialSound::FreeResources()
```

AST · строки 182–189

```
184 Если (SAC)
186   Вызывает SAC->Release()
187   Записывает в SAC значение nullptr
```

<a id="sym-693317"></a>

## FMicrosoftSpatialSound::Initialize

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 191 · function

```
void FMicrosoftSpatialSound::Initialize(const FAudioPluginInitializationParams InitParams)
```

AST · строки 191–224

```
193 Записывает в InitializationParams значение InitParams
196 Записывает в MinFramesRequiredPerObjectUpdate значение InitParams.SampleRate / 100
198 Записывает в SAC значение SpatialAudioClient::CreateSpatialAudioClient()
199 Если (SAC)
201   Объявляет — bool bSuccess = SAC->Start(InitParams.NumSources, InitParams.SampleRate);
203   Если (bSuccess)
206     Вызывает Objects.Reset()
207     Вызывает Objects.AddDefaulted(InitializationParams.NumSources)
210     Записывает в bIsRendering значение true
211     Записывает в bIsInitialized значение true
213     Записывает в bWarnedMicrosoftSpatialSoundDynamicObjectCountIsZero значение false
215     Записывает в SpatialAudioRenderThread значение FRunnableThread::Create(this, TEXT("MicrosoftSpatialAudioThread"), 0, TPri_TimeCritical, FPlatformAffinity::GetAudioRenderThreadMask())
217     Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("MicrosoftSpatialSound.Initialized"))
219   Иначе
221     Вызывает FreeResources()
```

<a id="sym-693318"></a>

## FMicrosoftSpatialSound::Shutdown

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 226 · function

```
void FMicrosoftSpatialSound::Shutdown()
```

AST · строки 226–242

```
228 Если (bIsInitialized)
231   Записывает в bIsRendering значение false
233   Вызывает check(SpatialAudioRenderThread != nullptr)
235   Вызывает SpatialAudioRenderThread->Kill(true)
236   Операция — delete SpatialAudioRenderThread
237   Записывает в SpatialAudioRenderThread значение nullptr
240 Вызывает FreeResources()
241 Записывает в bIsInitialized значение false
```

<a id="sym-693319"></a>

## FMicrosoftSpatialSound::OnInitSource

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 244 · function

```
void FMicrosoftSpatialSound::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,USpatializationPluginSourceSettingsBase * InSettings)
```

AST · строки 244–255

```
246 Если (!bIsInitialized)
248   Завершает вызов без значения
251 Объявляет — FScopeLock ScopeLock(&Objects[SourceId].ObjectCritSect);
253 Объявляет — FSpatialSoundSourceObjectData& ObjectData = Objects[SourceId];
254 Вызывает check(!ObjectData.bActive)
```

<a id="sym-693320"></a>

## FMicrosoftSpatialSound::OnReleaseSource

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 257 · function

```
void FMicrosoftSpatialSound::OnReleaseSource(const uint32 SourceId)
```

AST · строки 257–268

```
259 Если (!bIsInitialized)
261   Завершает вызов без значения
264 Объявляет — FScopeLock ScopeLock(&Objects[SourceId].ObjectCritSect);
266 Записывает в Objects[SourceId].bActive значение false
267 Записывает в Objects[SourceId].bBuffering значение false
```

<a id="sym-693321"></a>

## FMicrosoftSpatialSound::ProcessAudio

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 270 · function

```
void FMicrosoftSpatialSound::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 270–322

```
272 Объявляет — FScopeLock ScopeLock(&Objects[InputData.SourceId].ObjectCritSect);
274 Объявляет — FSpatialSoundSourceObjectData& ObjectData = Objects[InputData.SourceId];
275 Вызывает check(InputData.AudioBuffer != nullptr)
277 Если (!ObjectData.bActive && !ObjectData.bBuffering)
279   Вызывает ObjectData.AudioBuffer.SetCapacity(4096 * 50)
280   Записывает в ObjectData.bBuffering значение true
283 Объявляет — int32 NumSamplesToPush = InputData.AudioBuffer->Num();
284 Объявляет — int32 SamplesWritten = ObjectData.AudioBuffer.Push(InputData.AudioBuffer->GetData(), NumSamplesToPush);
286 Если (SamplesWritten != NumSamplesToPush)
288   Вызывает UE_LOGF(LogMicrosoftSpatialSound, Warning, "Source circular buffers should be bigger!")
291 Объявляет — FVector NewPosition = UnrealToMicrosoftSpatialSoundCoordinates(InputData.SpatializationParams->EmitterPosition, InputData.SpatializationParams->Distance);
293 Если (ObjectData.bBuffering && ObjectData.AudioBuffer.Num() > MinFramesRequiredPerObjectUpdate * 5)
295   Записывает в ObjectData.bBuffering значение false
298 Объявляет — bool bIsFirstPosition = false;
299 Если (!ObjectData.bBuffering && !ObjectData.bActive)
301   Записывает в bIsFirstPosition значение true
302   Записывает в ObjectData.bActive значение true
303   Записывает в ObjectData.ObjectHandle значение nullptr
305   Записывает в ObjectData.ObjectHandle значение SAC->ActivatDynamicSpatialAudioObject()
308 Если (bIsFirstPosition || !FMath::IsNearlyEqual(ObjectData.TargetPosition.X, NewPosition.X) || !FMath::IsNearlyEqual(ObjectData.TargetPosition.Y, NewPosition.Y) || !FMath::IsNearlyEqual(ObjectData.TargetPosition.Z, NewPosition.Z))
310   Если (bIsFirstPosition)
312     Записывает в ObjectData.StartingPosition значение ObjectData.TargetPosition
314   Иначе
316     Записывает в ObjectData.StartingPosition значение ObjectData.CurrentPosition
318   Записывает в ObjectData.TargetPosition значение NewPosition
319   Записывает в ObjectData.CurrentFrameLerpPosition значение 0
320   Записывает в ObjectData.NumberOfLerpFrames значение 4*NumSamplesToPush
```

<a id="sym-693322"></a>

## FMicrosoftSpatialSound::Run

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 324 · function

```
uint32 FMicrosoftSpatialSound::Run()
```

AST · строки 324–400

```
326 Объявляет — HRESULT Result = S_OK;
329 Цикл с условием — while (!SAC->IsActive() && bIsRendering)
331   Если (!bWarnedMicrosoftSpatialSoundDynamicObjectCountIsZero && SAC->GetMaxDynamicObjects() == 0)
333     Вызывает UE_LOGF(LogMicrosoftSpatialSound, Warning, "Microsoft Spatial Sound has zero MaxDynamicObjects.  No sounds can play!  You need to enable Spatial Sound (Windows Sonic for Headphones) in your PC audio settings then restart Unreal.")
334     Записывает в bWarnedMicrosoftSpatialSoundDynamicObjectCountIsZero значение true
337   Вызывает FPlatformProcess::Sleep(0.01f)
341 Цикл с условием — while (bIsRendering)
343   Если (SAC->WaitTillBufferCompletionEvent())
349   Объявляет — uint32 FrameCount = 0;
350   Объявляет — uint32 AvailableObjects = 0;
352   Вызывает SAC->BeginUpdating(&AvailableObjects, &FrameCount)
354   Перебор — for (FSpatialSoundSourceObjectData& Object : Objects)
356     Объявляет — FScopeLock ScopeLock(&Object.ObjectCritSect);
358     Если (Object.bActive)
360       Если (Object.AudioBuffer.Num() > FrameCount)
363         Объявляет — float* OutBuffer = nullptr;
364         Объявляет — uint32 BufferLength = 0;
365         Записывает в Result значение Object.ObjectHandle->GetBuffer((BYTE**)&OutBuffer, &BufferLength)
366         Вызывает MS_SPATIAL_AUDIO_LOG_ON_FAIL(Result)
369         Объявляет — uint32 NumSamples = BufferLength / sizeof(float);
370         Вызывает Object.AudioBuffer.Pop(OutBuffer, NumSamples)
372         Записывает в Result значение Object.ObjectHandle->SetVolume(1.0f)
373         Вызывает MS_SPATIAL_AUDIO_LOG_ON_FAIL(Result)
375         Объявляет — float LerpFraction = FMath::Clamp((float)Object.CurrentFrameLerpPosition / Object.NumberOfLerpFrames, 0.0f, 1.0f);
377         Записывает в Object.CurrentPosition значение FMath::Lerp(Object.StartingPosition, Object.TargetPosition, LerpFraction)
379         Записывает в Result значение Object.ObjectHandle->SetPosition(Object.CurrentPosition.X, Object.CurrentPosition.Y, Object.CurrentPosition.Z)
380         Вызывает MS_SPATIAL_AUDIO_LOG_ON_FAIL(Result)
382         Обновляет Object.CurrentFrameLerpPosition операцией += с NumSamples
384       Иначе
386         Вызывает UE_LOGF(LogTemp, Log, "Foo")
387         Объявляет — float* OutBuffer = nullptr;
388         Объявляет — uint32 BufferLength = 0;
389         Записывает в Result значение Object.ObjectHandle->GetBuffer((BYTE**)&OutBuffer, &BufferLength)
390         Вызывает MS_SPATIAL_AUDIO_LOG_ON_FAIL(Result)
395   Вызывает SAC->EndUpdating()
398 Вызывает FreeResources()
399 Возвращает 0
```

<a id="sym-693323"></a>

## FMicrosoftSpatialSoundModule::StartupModule

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 408 · function

```
void FMicrosoftSpatialSoundModule::StartupModule()
```

AST · строки 408–429

```
410 Объявляет — const FString LibraryName = "SpatialAudioClientInterop";
412 Объявляет — const FString DllName = FString::Printf(TEXT("%s.dll"), *LibraryName);
414 Ветка препроцессора — #if UE_BUILD_DEBUG && !defined(NDEBUG) // Use !defined(NDEBUG) to check to see if we actually are linking with Debug third party libraries (bDebugBuildsActuallyUseDebugCRT)
415   Объявляет — const FString ConfigName = "Debug";
416   Ветка препроцессора — #else
417     Объявляет — const FString ConfigName = "Release";
420 Объявляет — const FString ThirdPartyDir = FPaths::EngineDir() / "Binaries/ThirdParty" / LibraryName / FPlatformProperties::IniPlatformName() / ConfigName / TARGET_ARCH;
422 Записывает в LibraryHandle значение FPlatformProcess::GetDllHandle(*(ThirdPartyDir / DllName))
423 Если (LibraryHandle == nullptr)
425   Вызывает UE_LOGF(LogMicrosoftSpatialSound, Warning, "Failed to load the SpatialAudioClientInterop DLL")
428 Вызывает IModularFeatures::Get().RegisterModularFeature(FMicrosoftSpatialSoundPluginFactory::GetModularFeatureName(), &PluginFactory)
```

<a id="sym-693324"></a>

## FMicrosoftSpatialSoundModule::ShutdownModule

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Private/MicrosoftSpatialSoundPlugin.cpp, строка 431 · function

```
void FMicrosoftSpatialSoundModule::ShutdownModule()
```

AST · строки 431–437

```
433 Если (LibraryHandle != nullptr)
435   Вызывает FPlatformProcess::FreeDllHandle(LibraryHandle)
```

<a id="sym-693325"></a>

## FSpatialSoundSourceObjectData::FSpatialSoundSourceObjectData

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 18 · function

```
FSpatialSoundSourceObjectData::FSpatialSoundSourceObjectData()
```

AST · строки 18–29

```
19 Инициализирует — : StartingPosition(FVector::ZeroVector) , CurrentPosition(FVector::ZeroVector) , TargetPosition(FVector::ZeroVector) , CurrentFrameLerpPosition(0) , NumberOfLerpFrames(0) , AudioBuffer(4096*50) , ObjectHandle(nullptr) , bActive(false) , bBuffering(false)
28 Пустое тело функции.
```

<a id="sym-693326"></a>

## FMicrosoftSpatialSound::FMicrosoftSpatialSound

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 57 · prototype

```
FMicrosoftSpatialSound::FMicrosoftSpatialSound()
```

[Разбор связанной реализации](symbols-0694.md#sym-693314)

<a id="sym-693327"></a>

## FMicrosoftSpatialSound::~FMicrosoftSpatialSound

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 58 · prototype

```
FMicrosoftSpatialSound::~FMicrosoftSpatialSound()
```

[Разбор связанной реализации](symbols-0694.md#sym-693315)

<a id="sym-693328"></a>

## FMicrosoftSpatialSound::Initialize

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 61 · prototype

```
void FMicrosoftSpatialSound::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

[Разбор связанной реализации](symbols-0694.md#sym-693317)

Комментарий исходника

```
Begin IAudioSpatialization interface
```

<a id="sym-693329"></a>

## FMicrosoftSpatialSound::Shutdown

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 62 · prototype

```
void FMicrosoftSpatialSound::Shutdown()
```

[Разбор связанной реализации](symbols-0694.md#sym-693318)

<a id="sym-693330"></a>

## FMicrosoftSpatialSound::IsSpatializationEffectInitialized

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 63 · function

```
bool FMicrosoftSpatialSound::IsSpatializationEffectInitialized() const
```

AST · строки 63–63

```
63 Возвращает bIsInitialized
```

<a id="sym-693331"></a>

## FMicrosoftSpatialSound::OnInitSource

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 64 · prototype

```
void FMicrosoftSpatialSound::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,USpatializationPluginSourceSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0694.md#sym-693319)

<a id="sym-693332"></a>

## FMicrosoftSpatialSound::OnReleaseSource

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 65 · prototype

```
void FMicrosoftSpatialSound::OnReleaseSource(const uint32 SourceId)
```

[Разбор связанной реализации](symbols-0694.md#sym-693320)

<a id="sym-693333"></a>

## FMicrosoftSpatialSound::ProcessAudio

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 66 · prototype

```
void FMicrosoftSpatialSound::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0694.md#sym-693321)

<a id="sym-693334"></a>

## FMicrosoftSpatialSound::Run

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 70 · prototype

```
uint32 FMicrosoftSpatialSound::Run()
```

[Разбор связанной реализации](symbols-0694.md#sym-693322)

Комментарий исходника

```
Begin FRunnable
```

<a id="sym-693335"></a>

## FMicrosoftSpatialSound::FreeResources

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 75 · prototype

```
void FMicrosoftSpatialSound::FreeResources()
```

[Разбор связанной реализации](symbols-0694.md#sym-693316)

<a id="sym-693336"></a>

## FMicrosoftSpatialSoundPluginFactory::GetDisplayName

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 110 · function

```
FString FMicrosoftSpatialSoundPluginFactory::GetDisplayName()
```

AST · строки 110–114

```
112 Объявляет — static FString DisplayName = FString(TEXT("Microsoft Spatial Sound"));
113 Возвращает DisplayName
```

<a id="sym-693337"></a>

## FMicrosoftSpatialSoundPluginFactory::SupportsPlatform

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 116 · function

```
bool FMicrosoftSpatialSoundPluginFactory::SupportsPlatform(const FString & PlatformName)
```

AST · строки 116–119

```
118 Возвращает (PlatformName == TEXT("Windows")) || (PlatformName == TEXT("XboxOne"))
```

<a id="sym-693338"></a>

## FMicrosoftSpatialSoundPluginFactory::IsExternalSend

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 122 · function

```
bool FMicrosoftSpatialSoundPluginFactory::IsExternalSend()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-693339"></a>

## FMicrosoftSpatialSoundPluginFactory::CreateNewSpatializationPlugin

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 124 · function

```
TAudioSpatializationPtr FMicrosoftSpatialSoundPluginFactory::CreateNewSpatializationPlugin(FAudioDevice * OwningDevice)
```

AST · строки 124–127

```
126 Возвращает TAudioSpatializationPtr(new FMicrosoftSpatialSound())
```

<a id="sym-693340"></a>

## FMicrosoftSpatialSoundModule::StartupModule

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 133 · prototype

```
void FMicrosoftSpatialSoundModule::StartupModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693323)

<a id="sym-693341"></a>

## FMicrosoftSpatialSoundModule::ShutdownModule

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/Public/MicrosoftSpatialSoundPlugin.h, строка 134 · prototype

```
void FMicrosoftSpatialSoundModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693324)

<a id="sym-693342"></a>

## MixedRealityCaptureActor_Impl::AssignTargetPlayer

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 27 · prototype

```
bool MixedRealityCaptureActor_Impl::AssignTargetPlayer(AMixedRealityCaptureActor * CaptureActor,const bool bAutoAttach)
```

[Разбор связанной реализации](symbols-0694.md#sym-693343)

<a id="sym-693343"></a>

## MixedRealityCaptureActor_Impl::AssignTargetPlayer

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 30 · function

```
bool MixedRealityCaptureActor_Impl::AssignTargetPlayer(AMixedRealityCaptureActor * CaptureActor,const bool bAutoAttach)
```

AST · строки 30–69

```
32 Объявляет — bool bSuccess = false;
34 Если (UWorld* TargetWorld = CaptureActor->GetWorld())
36   Объявляет — APawn* FallbackPlayer = nullptr;
38   Объявляет — const TArray<ULocalPlayer*>& LocalPlayers = GEngine->GetGamePlayers(TargetWorld);
39   Перебор — for (ULocalPlayer* Player : LocalPlayers)
41     Если (APlayerController* Controller = Player->GetPlayerController(TargetWorld))
43       Объявляет — APawn* PlayerPawn = Controller->GetPawn();
44       Если (FallbackPlayer == nullptr)
46         Записывает в FallbackPlayer значение PlayerPawn
49       Объявляет — USceneComponent* TrackingOrigin = UMrcUtilLibrary::GetHMDRootComponent(PlayerPawn);
50       Если (TrackingOrigin)
52         Записывает в bSuccess значение CaptureActor->SetTargetPlayer(PlayerPawn, bAutoAttach ? TrackingOrigin : nullptr)
53         Если (bSuccess)
55           Записывает в FallbackPlayer значение nullptr
56           Выходит из ближайшего цикла или switch — break;
62   Если (FallbackPlayer)
64     Записывает в bSuccess значение CaptureActor->SetTargetPlayer(FallbackPlayer, bAutoAttach ? FallbackPlayer->GetRootComponent() : nullptr)
68 Возвращает bSuccess
```

<a id="sym-693344"></a>

## FMRCaptureAutoTargeter::FMRCaptureAutoTargeter

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 77 · prototype

```
FMRCaptureAutoTargeter::FMRCaptureAutoTargeter(AMixedRealityCaptureActor * Owner,const bool bAutoAttach)
```

[Разбор связанной реализации](symbols-0694.md#sym-693348)

<a id="sym-693345"></a>

## FMRCaptureAutoTargeter::IsTickable

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 82 · prototype

```
bool FMRCaptureAutoTargeter::IsTickable() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693349)

<a id="sym-693346"></a>

## FMRCaptureAutoTargeter::Tick

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 83 · prototype

```
void FMRCaptureAutoTargeter::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0694.md#sym-693350)

<a id="sym-693347"></a>

## FMRCaptureAutoTargeter::GetStatId

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 84 · prototype

```
TStatId FMRCaptureAutoTargeter::GetStatId() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693351)

<a id="sym-693348"></a>

## FMRCaptureAutoTargeter::FMRCaptureAutoTargeter

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 91 · function

```
FMRCaptureAutoTargeter::FMRCaptureAutoTargeter(AMixedRealityCaptureActor * InOwner,const bool bAutoAttachIn)
```

AST · строки 91–94

```
92 Инициализирует — : Owner(InOwner) , bAutoAttach(bAutoAttachIn)
94 Пустое тело функции.
```

<a id="sym-693349"></a>

## FMRCaptureAutoTargeter::IsTickable

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 97 · function

```
bool FMRCaptureAutoTargeter::IsTickable() const
```

AST · строки 97–100

```
99 Возвращает Owner && (Owner->GetRootComponent()->GetAttachParent() == nullptr)
```

<a id="sym-693350"></a>

## FMRCaptureAutoTargeter::Tick

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 102 · function

```
void FMRCaptureAutoTargeter::Tick(float)
```

Передаёт управление MixedRealityCaptureActor_Impl::AssignTargetPlayer с аргументами Owner, bAutoAttach. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает MixedRealityCaptureActor_Impl::AssignTargetPlayer(Owner, bAutoAttach)
```

<a id="sym-693351"></a>

## FMRCaptureAutoTargeter::GetStatId

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 107 · function

```
TStatId FMRCaptureAutoTargeter::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPlayerAttachment, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPlayerAttachment, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-693352"></a>

## AMixedRealityCaptureActor::AMixedRealityCaptureActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 115 · function

```
AMixedRealityCaptureActor::AMixedRealityCaptureActor(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 115–136

```
116 Инициализирует — : Super(ObjectInitializer) , bAutoAttachToVRPlayer(true) , bAutoHidePlayer(true) , bHideAttachmentsWithPlayer(true) , bAutoBroadcast(true)
122 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("TrackingSpaceOrigin"))
124 Записывает в CaptureComponent значение CreateDefaultSubobject<UMixedRealityCaptureComponent>(TEXT("CaptureComponent"))
125 Вызывает CaptureComponent->SetupAttachment(RootComponent)
127 Ветка препроцессора — #if WITH_EDITORONLY_DATA
128   Если (!IsRunningCommandlet())
128     Операция — 
130 Ветка препроцессора — #if WITH_EDITORONLY_DATA || !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
132   Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> VisualizerMeshFinder(TEXT("/Engine/BasicShapes/Cone"));
133   Записывает в DebugVisualizerMesh значение VisualizerMeshFinder.Object
```

<a id="sym-693353"></a>

## AMixedRealityCaptureActor::SetTargetPlayer

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 138 · function

```
bool AMixedRealityCaptureActor::SetTargetPlayer(APawn * PlayerPawn,USceneComponent * AttachTo)
```

AST · строки 138–186

```
140 Вызывает ensure(!AttachTo || AttachTo->GetOwner() == PlayerPawn)
142 Если (TargetPlayer.IsValid())
144   Вызывает TargetPlayer->OnDestroyed.RemoveDynamic(this, &AMixedRealityCaptureActor::OnTargetDestroyed)
145   Вызывает CaptureComponent->HiddenActors.Remove(TargetPlayer.Get())
146   Вызывает TargetPlayer.Reset()
149 Объявляет — bool bSuccess = true;
150 Если (AttachTo)
152   Вызывает AttachToComponent(AttachTo, FAttachmentTransformRules::KeepRelativeTransform)
153   Записывает в bSuccess значение RootComponent->IsAttachedTo(AttachTo)
156 Записывает в TargetPlayer значение PlayerPawn
157 Если (bAutoHidePlayer)
159   Вызывает CaptureComponent->HiddenActors.AddUnique(PlayerPawn)
161   Объявляет — TArray<AActor*> PlayerAttachments;
162   Если (bHideAttachmentsWithPlayer)
164     Вызывает PlayerPawn->GetAttachedActors(PlayerAttachments)
166   Иначе
168     Вызывает PlayerPawn->GetAllChildActors(PlayerAttachments)
171   Перебор — for (AActor* Attachment : PlayerAttachments)
173     Если (Attachment != this)
175       Вызывает CaptureComponent->HiddenActors.AddUnique(Attachment)
179 Вызывает PlayerPawn->OnDestroyed.AddDynamic(this, &AMixedRealityCaptureActor::OnTargetDestroyed)
181 Если (bSuccess)
183   Вызывает AutoTargeter.Reset()
185 Возвращает bSuccess
```

<a id="sym-693354"></a>

## AMixedRealityCaptureActor::SetAutoBroadcast

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 188 · function

```
void AMixedRealityCaptureActor::SetAutoBroadcast(const bool bNewValue)
```

AST · строки 188–205

```
190 Если (bAutoBroadcast != bNewValue)
192   Если (HasActorBegunPlay())
194     Если (!bNewValue)
196       Вызывает BroadcastManager.EndCasting()
198     Иначе
200       Вызывает BroadcastManager.BeginCasting(CaptureComponent->TextureTarget)
203   Записывает в bAutoBroadcast значение bNewValue
```

<a id="sym-693355"></a>

## AMixedRealityCaptureActor::IsBroadcasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 207 · function

```
bool AMixedRealityCaptureActor::IsBroadcasting()
```

AST · строки 207–210

```
209 Возвращает HasActorBegunPlay() && BroadcastManager.IsCasting()
```

<a id="sym-693356"></a>

## AMixedRealityCaptureActor::GetCaptureTexture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 212 · function

```
UTexture * AMixedRealityCaptureActor::GetCaptureTexture()
```

Выбирает возвращаемое выражение по условию CaptureComponent. При истинном условии вычисляется CaptureComponent->TextureTarget, при ложном — nullptr.

AST · строки 212–215

```
214 Возвращает CaptureComponent ? CaptureComponent->TextureTarget : nullptr
```

<a id="sym-693357"></a>

## AMixedRealityCaptureActor::BeginPlay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 217 · function

```
void AMixedRealityCaptureActor::BeginPlay()
```

AST · строки 217–248

```
219 Если (bAutoAttachToVRPlayer || bAutoHidePlayer)
221   Объявляет — const bool bPlayerFound = MixedRealityCaptureActor_Impl::AssignTargetPlayer(this, bAutoAttachToVRPlayer);
222   Если (!bPlayerFound)
224     Записывает в AutoTargeter значение MakeShareable(new FMRCaptureAutoTargeter(this, bAutoAttachToVRPlayer))
228 Если (bAutoBroadcast)
230   Вызывает BroadcastManager.BeginCasting(CaptureComponent->TextureTarget)
233 Вызывает Super::BeginPlay()
235 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
236   Объявляет — bool bVisualizeCam = false;
237   Если (GConfig->GetBool(TEXT("/Script/MixedRealityCaptureFramework.MixedRealityCaptureActor"), TEXT("bVisualizeCam"), bVisualizeCam, GEngineIni) && bVisualizeCam)
239     Объявляет — UStaticMeshComponent* CamVizualizer = NewObject<UStaticMeshComponent>(this, NAME_None, RF_Transactional | RF_TextExportTransient);
240     Вызывает CamVizualizer->SetupAttachment(CaptureComponent)
241     Вызывает CamVizualizer->SetStaticMesh(DebugVisualizerMesh)
242     Вызывает CamVizualizer->SetRelativeTransform(FTransform(FRotator(90.f, 0.f, 0.f), FVector(7.5, 0.f, 0.f), FVector(0.15f)))
243     Вызывает CamVizualizer->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
244     Записывает в CamVizualizer->CastShadow значение false
245     Вызывает CamVizualizer->RegisterComponent()
```

<a id="sym-693358"></a>

## AMixedRealityCaptureActor::EndPlay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 250 · function

```
void AMixedRealityCaptureActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 250–254

```
252 Вызывает Super::EndPlay(EndPlayReason)
253 Вызывает BroadcastManager.EndCasting()
```

<a id="sym-693359"></a>

## AMixedRealityCaptureActor::OnTargetDestroyed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 256 · function

```
void AMixedRealityCaptureActor::OnTargetDestroyed(AActor * DestroyedActor)
```

AST · строки 256–268

```
258 Объявляет — USceneComponent* CurrentAttachment = RootComponent->GetAttachParent();
259 Если (CurrentAttachment && CurrentAttachment->GetOwner() == DestroyedActor)
261   Вызывает DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
263   Если (bAutoAttachToVRPlayer)
265     Записывает в AutoTargeter значение MakeShareable(new FMRCaptureAutoTargeter(this, bAutoAttachToVRPlayer))
```

<a id="sym-693360"></a>

## CastingModeRestore_Impl::GetSpectatorScreenController

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 275 · function

```
ISpectatorScreenController * CastingModeRestore_Impl::GetSpectatorScreenController()
```

AST · строки 275–283

```
277 Объявляет — IHeadMountedDisplay* HMD = GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
278 Если (HMD)
280   Возвращает HMD->GetSpectatorScreenController()
282 Возвращает nullptr
```

<a id="sym-693361"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::FCastingModeRestore

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 286 · function

```
AMixedRealityCaptureActor::FCastingModeRestore::FCastingModeRestore()
```

Границы Ctags · строки 286–290

```
290 Пустое тело функции.
```

<a id="sym-693362"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::BeginCasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 292 · function

```
bool AMixedRealityCaptureActor::FCastingModeRestore::BeginCasting(UTexture * DisplayTexture)
```

Границы Ctags · строки 292–309

```
294 Вызывает EndCasting()
296 Объявляет — ISpectatorScreenController* const Controller = CastingModeRestore_Impl::GetSpectatorScreenController();
297 Если (Controller)
299   Записывает в RestoreTexture значение Controller->GetSpectatorScreenTexture()
300   Вызывает Controller->SetSpectatorScreenTexture(DisplayTexture)
302   Записывает в RestoreMode значение Controller->GetSpectatorScreenMode()
303   Вызывает Controller->SetSpectatorScreenMode(ESpectatorScreenMode::Texture)
305   Записывает в bIsCasting значение true
308 Возвращает bIsCasting
```

<a id="sym-693363"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::EndCasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureActor.cpp, строка 311 · function

```
void AMixedRealityCaptureActor::FCastingModeRestore::EndCasting()
```

Границы Ctags · строки 311–324

```
314 Если (bIsCasting)
316   Объявляет — ISpectatorScreenController* const Controller = CastingModeRestore_Impl::GetSpectatorScreenController();
317   Если (Controller)
319     Вызывает Controller->SetSpectatorScreenMode(RestoreMode)
320     Вызывает Controller->SetSpectatorScreenTexture(RestoreTexture)
322   Записывает в bIsCasting значение false
```

<a id="sym-693364"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogMixedRealityCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-693365"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 39 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnCommandValueChanged)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommandValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-693366"></a>

## TMulticastCVarCommand::TMulticastCVarCommand

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 45 · function

```
TMulticastCVarCommand::TMulticastCVarCommand(const TCHAR * Name,const T & DefaultVal,const TCHAR * Help)
```

AST · строки 45–49

```
46 Инициализирует — : TAutoConsoleVariable<U>(Name, (U)DefaultVal, Help)
48 Вызывает TAutoConsoleVariable<U>::AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &TMulticastCVarCommand<T,U>::OnChanged))
```

<a id="sym-693367"></a>

## TMulticastCVarCommand::OnChanged

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 51 · function

```
void TMulticastCVarCommand::OnChanged(IConsoleVariable *)
```

Передаёт управление Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Broadcast()
```

<a id="sym-693368"></a>

## TMulticastCVarCommand::GetValue

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 56 · function

```
T TMulticastCVarCommand::GetValue() const
```

AST · строки 56–59

```
58 Возвращает (T)TAutoConsoleVariable<U>::GetValueOnGameThread()
```

<a id="sym-693369"></a>

## TMulticastCVarCommand::operator T

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 61 · function

```
TMulticastCVarCommand::operator T() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает GetValue()
```

<a id="sym-693370"></a>

## TMulticastCVarCommand::GetValue

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 69 · function

```
bool TMulticastCVarCommand::GetValue() const
```

AST · строки 69–72

```
71 Возвращает GetValueOnGameThread() != 0
```

<a id="sym-693371"></a>

## MRCaptureComponent_Impl::RemoveAllCVarBindings

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 125 · prototype

```
void MRCaptureComponent_Impl::RemoveAllCVarBindings(FDelegateUserObjectConst BoundObject)
```

[Разбор связанной реализации](symbols-0694.md#sym-693378)

<a id="sym-693372"></a>

## MRCaptureComponent_Impl::CreateGarbageMatteComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 130 · prototype

```
UMrcGarbageMatteCaptureComponent * MRCaptureComponent_Impl::CreateGarbageMatteComponent(UMixedRealityCaptureComponent * Outer,USceneComponent * TrackingOrigin)
```

[Разбор связанной реализации](symbols-0694.md#sym-693379)

<a id="sym-693373"></a>

## MRCaptureComponent_Impl::CreateTrackingOriginIntermediaryComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 136 · prototype

```
T * MRCaptureComponent_Impl::CreateTrackingOriginIntermediaryComponent(UMixedRealityCaptureComponent * Mrc,FName Name)
```

[Разбор связанной реализации](symbols-0694.md#sym-693380)

<a id="sym-693374"></a>

## MRCaptureComponent_Impl::DestroyIntermediaryAttachParent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 141 · prototype

```
void MRCaptureComponent_Impl::DestroyIntermediaryAttachParent(UMixedRealityCaptureComponent * Mrc)
```

[Разбор связанной реализации](symbols-0694.md#sym-693381)

<a id="sym-693375"></a>

## MRCaptureComponent_Impl::ApplyVideoProcessiongParams

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 146 · prototype

```
bool MRCaptureComponent_Impl::ApplyVideoProcessiongParams(UMaterialInterface * VideoProcessingMat,const FMrcVideoProcessingParams & VidProcessingParams)
```

[Разбор связанной реализации](symbols-0694.md#sym-693382)

<a id="sym-693376"></a>

## MRCaptureComponent_Impl::ApplyDistortionMapToMaterial

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 151 · prototype

```
bool MRCaptureComponent_Impl::ApplyDistortionMapToMaterial(UMaterialInterface * VideoProcessingMat,UTexture * DistortionDisplacementMap)
```

[Разбор связанной реализации](symbols-0694.md#sym-693383)

<a id="sym-693377"></a>

## MRCaptureComponent_Impl::LoadCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 157 · prototype

```
T * MRCaptureComponent_Impl::LoadCalibrationData(const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693384)

<a id="sym-693378"></a>

## MRCaptureComponent_Impl::RemoveAllCVarBindings

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 161 · function

```
void MRCaptureComponent_Impl::RemoveAllCVarBindings(FDelegateUserObjectConst BoundObject)
```

AST · строки 161–168

```
163 Вызывает UseUndistortion.RemoveAll(BoundObject)
164 Вызывает UseFocalLenAspect.RemoveAll(BoundObject)
165 Вызывает DistortionCroppingAmount.RemoveAll(BoundObject)
166 Вызывает UseUndistortedFOV.RemoveAll(BoundObject)
167 Вызывает CaptureFOVOverride.RemoveAll(BoundObject)
```

<a id="sym-693379"></a>

## MRCaptureComponent_Impl::CreateGarbageMatteComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 171 · function

```
UMrcGarbageMatteCaptureComponent * MRCaptureComponent_Impl::CreateGarbageMatteComponent(UMixedRealityCaptureComponent * Outer,USceneComponent * TrackingOrigin)
```

AST · строки 171–183

```
173 Вызывает ensureMsgf(Outer->IsActive(), TEXT("Spawning garbage mattes for a MR capture that isn't active."))
175 Объявляет — UMrcGarbageMatteCaptureComponent* NewGarbageMatteComp = NewObject<UMrcGarbageMatteCaptureComponent>(Outer, TEXT("MRC_GarbageMatteCapture"), RF_Transient | RF_TextExportTransient);
176 Записывает в NewGarbageMatteComp->CaptureSortPriority значение Outer->CaptureSortPriority + 1
177 Вызывает NewGarbageMatteComp->SetupAttachment(Outer)
178 Вызывает NewGarbageMatteComp->RegisterComponent()
180 Вызывает NewGarbageMatteComp->SetTrackingOrigin(TrackingOrigin)
182 Возвращает NewGarbageMatteComp
```

<a id="sym-693380"></a>

## MRCaptureComponent_Impl::CreateTrackingOriginIntermediaryComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 187 · function

```
T * MRCaptureComponent_Impl::CreateTrackingOriginIntermediaryComponent(UMixedRealityCaptureComponent * Mrc,FName Name)
```

AST · строки 187–211

```
189 Объявляет — T* NewComponent = NewObject<T>(Mrc, Name, RF_Transient | RF_TextExportTransient);
191 Объявляет — AActor* Owner = Mrc->GetOwner();
192 Объявляет — USceneComponent* HMDRoot = UMrcUtilLibrary::FindAssociatedHMDRoot(Owner);
193 Если (HMDRoot && HMDRoot->GetOwner() == Owner)
195   Вызывает NewComponent->SetupAttachment(HMDRoot)
197 Иначе
197   Если (USceneComponent* Parent = Mrc->GetAttachParent())
199     Вызывает NewComponent->SetupAttachment(Parent, Mrc->GetAttachSocketName())
201   Иначе
203     Вызывает Owner->SetRootComponent(NewComponent)
206 Вызывает NewComponent->RegisterComponent()
208 Вызывает NewComponent->Activate(/*bReset =*/false)
210 Возвращает NewComponent
```

<a id="sym-693381"></a>

## MRCaptureComponent_Impl::DestroyIntermediaryAttachParent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 214 · function

```
void MRCaptureComponent_Impl::DestroyIntermediaryAttachParent(UMixedRealityCaptureComponent * Mrc)
```

AST · строки 214–234

```
216 Объявляет — AActor* Owner = Mrc->GetOwner();
218 Объявляет — USceneComponent* AttachParent = Mrc->GetAttachParent();
219 Если (ensure(AttachParent))
221   Вызывает Mrc->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
222   Если (USceneComponent* NewParent = AttachParent->GetAttachParent())
224     Вызывает Mrc->AttachToComponent(NewParent, FAttachmentTransformRules::KeepRelativeTransform)
227   Если (Owner->GetRootComponent() == AttachParent)
229     Вызывает Owner->SetRootComponent(Mrc)
232   Вызывает AttachParent->DestroyComponent()
```

<a id="sym-693382"></a>

## MRCaptureComponent_Impl::ApplyVideoProcessiongParams

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 237 · function

```
bool MRCaptureComponent_Impl::ApplyVideoProcessiongParams(UMaterialInterface * VideoProcessingMat,const FMrcVideoProcessingParams & VidProcessingParams)
```

AST · строки 237–253

```
239 Если (UMaterialInstanceDynamic* VideoProcessingMID = Cast<UMaterialInstanceDynamic>(VideoProcessingMat))
241   Перебор — for (const auto& ScalarParam : VidProcessingParams.MaterialScalarParams)
243     Вызывает VideoProcessingMID->SetScalarParameterValue(ScalarParam.Key, ScalarParam.Value)
246   Перебор — for (const auto& VectorParam : VidProcessingParams.MaterialVectorParams)
248     Вызывает VideoProcessingMID->SetVectorParameterValue(VectorParam.Key, VectorParam.Value)
250   Возвращает true
252 Возвращает false
```

<a id="sym-693383"></a>

## MRCaptureComponent_Impl::ApplyDistortionMapToMaterial

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 256 · function

```
bool MRCaptureComponent_Impl::ApplyDistortionMapToMaterial(UMaterialInterface * VideoProcessingMat,UTexture * DistortionDisplacementMap)
```

AST · строки 256–272

```
258 Если (UMaterialInstanceDynamic* VideoProcessingMID = Cast<UMaterialInstanceDynamic>(VideoProcessingMat))
260   Объявляет — FString DistortionMapParamName;
261   Если (GConfig->GetString(TEXT("/Script/MixedRealityCaptureFramework.MixedRealityFrameworkSettings"), TEXT("DistortionMapParamName"), DistortionMapParamName, GEngineIni))
263     Вызывает VideoProcessingMID->SetTextureParameterValue(*DistortionMapParamName, DistortionDisplacementMap)
265   Иначе
267     Вызывает VideoProcessingMID->SetTextureParameterValue(DefaultDistortionMapParamName, DistortionDisplacementMap)
269   Возвращает true
271 Возвращает false
```

<a id="sym-693384"></a>

## MRCaptureComponent_Impl::LoadCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 276 · function

```
T * MRCaptureComponent_Impl::LoadCalibrationData(const FString & SlotName,const int32 UserIndex)
```

AST · строки 276–306

```
278 Объявляет — T* DataObject = nullptr;
280 Объявляет — ISaveGameSystem* SaveSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
281 Если (SaveSystem && (SlotName.Len() > 0) && SaveSystem->DoesSaveGameExist(*SlotName, UserIndex))
283   Записывает в DataObject значение Cast<T>(UGameplayStatics::LoadGameFromSlot(*SlotName, UserIndex))
285   Если (DataObject == nullptr)
288     Объявляет — TArray<uint8> ObjectBytes;
289     Объявляет — bool bSuccess = SaveSystem->LoadGame(/*bAttemptToUseUI =*/false, *SlotName, UserIndex, ObjectBytes);
290     Если (bSuccess && ObjectBytes.Num() > 0)
293       Объявляет — FMemoryReader SaveReader = UGameplayStatics::StripSaveGameHeader(ObjectBytes);
296       Записывает в DataObject значение NewObject<T>(GetTransientPackage(), T::StaticClass())
297       Если (DataObject)
299         Объявляет — FObjectAndNameAsStringProxyArchive Ar(SaveReader, /*bInLoadIfFindFails =*/true);
300         Вызывает DataObject->Serialize(Ar)
305 Возвращает DataObject
```

<a id="sym-693385"></a>

## UMixedRealityCaptureComponent::UMixedRealityCaptureComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 312 · function

```
UMixedRealityCaptureComponent::UMixedRealityCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 312–362

```
313 Инициализирует — : Super(ObjectInitializer) , bAutoLoadConfiguration(true) , bProjectionDepthTracking(true) // initialize to a "unknown" state - we don't know what this was calibrated at , RelativeOriginType(MRCaptureComponent_Impl::InvalidOriginType) , CalibratedFOV(0.f)
320 Объявляет — const UMrcFrameworkSettings* MrcSettings = GetDefault<UMrcFrameworkSettings>();
322 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UMediaPlayer> DefaultMediaSource; ConstructorHelpers::FObjectFinder<UMaterial> DefaultVideoProcessingMaterial; ConstructorHelpers::FObjectFinder<UTextureRenderTarget2D> DefaultRenderTarget; ConstructorHelpers::FObjectFinder<UTexture2D> DefaultDistortionDisplacementMap; #if WITH_EDITORONLY_DATA ConstructorHelpers::FObjectFinder<UStaticMesh> EditorCameraMesh; #endif FConstructorStatics(const UMrcFrameworkSettings* InMrcSettings) : DefaultMediaSource(*InMrcSettings->DefaulVideoSource.ToString()) , DefaultVideoProcessingMaterial(*InMrcSettings->DefaultVideoProcessingMat.ToString()) , DefaultRenderTarget(*InMrcSettings->DefaultRenderTarget.ToString()) , DefaultDistortionDisplacementMap(*InMrcSettings->DefaultDistortionDisplacementMap.ToString()) #if WITH_EDITORONLY_DATA , EditorCameraMesh(TEXT("/Engine/EditorMeshes/MatineeCam_SM")) #endif {} }
342 Объявляет — static FConstructorStatics ConstructorStatics(MrcSettings);
344 Записывает в MediaSource значение ConstructorStatics.DefaultMediaSource.Object
345 Записывает в VideoProcessingMaterial значение ConstructorStatics.DefaultVideoProcessingMaterial.Object
346 Записывает в TextureTarget значение ConstructorStatics.DefaultRenderTarget.Object
347 Записывает в DistortionDisplacementMap значение ConstructorStatics.DefaultDistortionDisplacementMap.Object
349 Ветка препроцессора — #if WITH_EDITORONLY_DATA
350   Если (!IsRunningCommandlet())
352     Записывает в ProxyMesh значение ConstructorStatics.EditorCameraMesh.Object
358 Записывает в CaptureSource значение ESceneCaptureSource::SCS_FinalColorLDR
361 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-693386"></a>

## UMixedRealityCaptureComponent::UMixedRealityCaptureComponent::FConstructorStatics::FConstructorStatics

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 332 · function

```
UMixedRealityCaptureComponent::UMixedRealityCaptureComponent::FConstructorStatics::FConstructorStatics(const UMrcFrameworkSettings * InMrcSettings)
```

AST · строки 332–340

```
333 Инициализирует — : DefaultMediaSource(*InMrcSettings->DefaulVideoSource.ToString()) , DefaultVideoProcessingMaterial(*InMrcSettings->DefaultVideoProcessingMat.ToString()) , DefaultRenderTarget(*InMrcSettings->DefaultRenderTarget.ToString()) , DefaultDistortionDisplacementMap(*InMrcSettings->DefaultDistortionDisplacementMap.ToString()) #if WITH_EDITORONLY_DATA , EditorCameraMesh(TEXT("/Engine/EditorMeshes/MatineeCam_SM"))
340 Пустое тело функции.
```

<a id="sym-693387"></a>

## UMixedRealityCaptureComponent::AddReferencedObjects

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 365 · function

```
void UMixedRealityCaptureComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 365–373

```
367 Ветка препроцессора — #if WITH_EDITORONLY_DATA
368   Объявляет — UMixedRealityCaptureComponent* This = CastChecked<UMixedRealityCaptureComponent>(InThis);
369   Вызывает Collector.AddReferencedObject(This->ProxyMeshComponent)
372 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-693388"></a>

## UMixedRealityCaptureComponent::OnRegister

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 376 · function

```
void UMixedRealityCaptureComponent::OnRegister()
```

AST · строки 376–398

```
378 Вызывает Super::OnRegister()
380 Ветка препроцессора — #if WITH_EDITORONLY_DATA
381   Объявляет — AActor* MyOwner = GetOwner();
382   Если (MyOwner)
384     Если (ProxyMeshComponent == nullptr)
386       Записывает в ProxyMeshComponent значение NewObject<UStaticMeshComponent>(MyOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
387       Вызывает ProxyMeshComponent->SetupAttachment(this)
388       Записывает в ProxyMeshComponent->bIsEditorOnly значение true
389       Вызывает ProxyMeshComponent->SetStaticMesh(ProxyMesh)
390       Вызывает ProxyMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
391       Записывает в ProxyMeshComponent->bHiddenInGame значение true
392       Записывает в ProxyMeshComponent->CastShadow значение false
393       Записывает в ProxyMeshComponent->CreationMethod значение CreationMethod
394       Вызывает ProxyMeshComponent->RegisterComponent()
```

<a id="sym-693389"></a>

## UMixedRealityCaptureComponent::Activate

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 401 · function

```
void UMixedRealityCaptureComponent::Activate(bool bReset)
```

AST · строки 401–439

```
403 Вызывает Super::Activate(bReset)
405 Если (IsActive())
407   Вызывает RefreshDevicePairing()
408   Вызывает RefreshTrackingOriginOffset()
410   Если (!ProjectionActor)
412     Записывает в ProjectionActor значение NewObject<UChildActorComponent>(this, TEXT("MRC_ProjectionPlane"), RF_Transient | RF_TextExportTransient)
413     Вызывает ProjectionActor->SetChildActorClass(AMrcProjectionActor::StaticClass())
414     Вызывает ProjectionActor->SetupAttachment(this)
416     Вызывает ProjectionActor->RegisterComponent()
418     Объявляет — AMrcProjectionActor* ProjectionActorObj = CastChecked<AMrcProjectionActor>(ProjectionActor->GetChildActor());
419     Вызывает ProjectionActorObj->SetProjectionMaterial(VideoProcessingMaterial)
420     Вызывает ProjectionActorObj->SetProjectionAspectRatio(GetDesiredAspectRatio())
422     Если (ensure(ProjectionActorObj->ProjectionComponent))
424       Записывает в ProjectionActorObj->ProjectionComponent->DepthOffset значение ProjectionDepthOffset
425       Вызывает ProjectionActorObj->ProjectionComponent->EnableHMDDepthTracking(bProjectionDepthTracking)
429   Вызывает RefreshCameraFeed()
431   Вызывает MRCaptureComponent_Impl::CaptureFOVOverride.AddUObject(this, &UMixedRealityCaptureComponent::RefreshFOV)
432   Вызывает MRCaptureComponent_Impl::UseUndistortedFOV.AddUObject(this, &UMixedRealityCaptureComponent::RefreshFOV)
433   Вызывает MRCaptureComponent_Impl::DistortionCroppingAmount.AddUObject(this, &UMixedRealityCaptureComponent::RefreshDistortionDisplacementMap)
434   Вызывает MRCaptureComponent_Impl::UseFocalLenAspect.AddUObject(this, &UMixedRealityCaptureComponent::RefreshProjectionDimensions)
435   Вызывает MRCaptureComponent_Impl::UseUndistortion.AddUObject(this, &UMixedRealityCaptureComponent::RefreshDistortionDisplacementMap)
437   Вызывает FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.AddUObject(this, &UMixedRealityCaptureComponent::OnTrackingOriginChanged)
```

<a id="sym-693390"></a>

## UMixedRealityCaptureComponent::Deactivate

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 442 · function

```
void UMixedRealityCaptureComponent::Deactivate()
```

AST · строки 442–471

```
444 Вызывает Super::Deactivate()
446 Если (!IsActive())
448   Вызывает FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.RemoveAll(this)
449   Вызывает MRCaptureComponent_Impl::RemoveAllCVarBindings(this)
451   Если (MediaSource)
453     Вызывает MediaSource->Close()
458   Если (ProjectionActor)
460     Вызывает ProjectionActor->DestroyComponent()
461     Записывает в ProjectionActor значение nullptr
464   Если (PairedTracker || TrackingOriginOffset)
466     Вызывает MRCaptureComponent_Impl::DestroyIntermediaryAttachParent(this)
467     Записывает в PairedTracker значение nullptr
468     Записывает в TrackingOriginOffset значение nullptr
```

<a id="sym-693391"></a>

## UMixedRealityCaptureComponent::InitializeComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 474 · function

```
void UMixedRealityCaptureComponent::InitializeComponent()
```

AST · строки 474–491

```
476 Вызывает Super::InitializeComponent()
478 Если (!VideoProcessingMaterial->IsA<UMaterialInstanceDynamic>())
480   Вызывает SetVidProjectionMat(UMaterialInstanceDynamic::Create(VideoProcessingMaterial, this))
483 Объявляет — const UWorld* MyWorld = GetWorld();
484 Если (MyWorld && MyWorld->IsGameWorld() && bAutoLoadConfiguration)
486   Вызывает LoadDefaultConfiguration()
489 Вызывает RefreshFOV()
490 Вызывает RefreshCameraFeed()
```

<a id="sym-693392"></a>

## UMixedRealityCaptureComponent::OnUpdateTransform

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 494 · function

```
void UMixedRealityCaptureComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 494–505

```
496 Ветка препроцессора — #if WITH_EDITORONLY_DATA
497   Если (ProxyMeshComponent)
499     Объявляет — const FTransform WorldXform = GetComponentToWorld();
500     Вызывает ProxyMeshComponent->SetWorldTransform(WorldXform)
504 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
```

<a id="sym-693393"></a>

## UMixedRealityCaptureComponent::OnComponentDestroyed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 508 · function

```
void UMixedRealityCaptureComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 508–541

```
510 Ветка препроцессора — #if WITH_EDITORONLY_DATA
511   Если (ProxyMeshComponent)
513     Вызывает ProxyMeshComponent->DestroyComponent()
516 Вызывает FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.RemoveAll(this)
517 Вызывает MRCaptureComponent_Impl::RemoveAllCVarBindings(this)
519 Если (ProjectionActor)
521   Вызывает ProjectionActor->DestroyComponent()
524 Если (PairedTracker)
526   Вызывает PairedTracker->DestroyComponent()
529 Если (TrackingOriginOffset)
531   Вызывает TrackingOriginOffset->DestroyComponent()
534 Если (GarbageMatteCaptureComponent)
536   Вызывает GarbageMatteCaptureComponent->ShowOnlyActors.Empty()
537   Вызывает GarbageMatteCaptureComponent->DestroyComponent()
540 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-693394"></a>

## UMixedRealityCaptureComponent::GetEditorPreviewInfo

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 545 · function

```
bool UMixedRealityCaptureComponent::GetEditorPreviewInfo(float,FMinimalViewInfo & ViewOut)
```

AST · строки 545–572

```
547 Записывает в ViewOut.Location значение GetComponentLocation()
548 Записывает в ViewOut.Rotation значение GetComponentRotation()
550 Записывает в ViewOut.FOV значение FOVAngle
552 Записывает в ViewOut.AspectRatio значение GetDesiredAspectRatio()
553 Записывает в ViewOut.bConstrainAspectRatio значение true
556 Записывает в ViewOut.bUseFieldOfViewForLOD значение true
558 Записывает в ViewOut.ProjectionMode значение ProjectionType
559 Записывает в ViewOut.OrthoWidth значение OrthoWidth
562 Записывает в ViewOut.OrthoNearClipPlane значение 0.0f
563 Записывает в ViewOut.OrthoFarClipPlane значение UE_FLOAT_HUGE_DISTANCE / 4.0f
565 Записывает в ViewOut.PostProcessBlendWeight значение PostProcessBlendWeight
566 Если (PostProcessBlendWeight > 0.0f)
568   Записывает в ViewOut.PostProcessSettings значение PostProcessSettings
571 Возвращает true
```

<a id="sym-693395"></a>

## UMixedRealityCaptureComponent::GetViewOwner

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 576 · function

```
const AActor * UMixedRealityCaptureComponent::GetViewOwner() const
```

Возвращает результат GetProjectionActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает GetProjectionActor()
```

<a id="sym-693396"></a>

## UMixedRealityCaptureComponent::UpdateSceneCaptureContents

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 582 · function

```
void UMixedRealityCaptureComponent::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

AST · строки 582–611

```
584 Если (TextureTarget)
586   Записывает в TextureTarget->TargetGamma значение GEngine ? GEngine->GetDisplayGamma() : 2.2f
589 Если (!ViewExtension.IsValid())
591   Записывает в ViewExtension значение FSceneViewExtensions::NewExtension<FMrcLatencyViewExtension>(this)
592   Вызывает FMotionDelayService::RegisterDelayClient(ViewExtension.ToSharedRef())
595 Объявляет — bool* bPreCommandQueuePtr = SceneRenderBuilder.GetAllocator().Malloc<bool>();
597 Вызывает SceneRenderBuilder.AddCommand([bPreCommandQueuePtr, ViewExtension = ViewExtension, Scene] { *bPreCommandQueuePtr = ViewExtension->SetupPreCapture(Scene); })
602 Вызывает Super::UpdateSceneCaptureContents(Scene, SceneRenderBuilder)
604 Вызывает SceneRenderBuilder.AddCommand([bPreCommandQueuePtr, ViewExtension = ViewExtension, Scene] { if (*bPreCommandQueuePtr) { ViewExtension->SetupPostCapture(Scene); } })
```

<a id="sym-693397"></a>

## UMixedRealityCaptureComponent::UpdateSceneCaptureContents::__anone1acc5800102

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 598 · function

```
UMixedRealityCaptureComponent::UpdateSceneCaptureContents::__anone1acc5800102
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [bPreCommandQueuePtr, ViewExtension = ViewExtension, Scene]
599 Записывает в *bPreCommandQueuePtr значение ViewExtension->SetupPreCapture(Scene)
```

<a id="sym-693398"></a>

## UMixedRealityCaptureComponent::UpdateSceneCaptureContents::__anone1acc5800202

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 605 · function

```
UMixedRealityCaptureComponent::UpdateSceneCaptureContents::__anone1acc5800202
```

Лямбда AST · строки 605–610

```
604 Захват лямбды — [bPreCommandQueuePtr, ViewExtension = ViewExtension, Scene]
606 Если (*bPreCommandQueuePtr)
608   Вызывает ViewExtension->SetupPostCapture(Scene)
```

<a id="sym-693399"></a>

## UMixedRealityCaptureComponent::RefreshCameraFeed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 614 · function

```
void UMixedRealityCaptureComponent::RefreshCameraFeed()
```

AST · строки 614–634

```
616 Объявляет — const UWorld* MyWorld = GetWorld();
617 Если (CaptureFeedRef.DeviceURL.IsEmpty() && IsActive() && HasBeenInitialized() && MyWorld && MyWorld->IsGameWorld())
619   Объявляет — TArray<FMediaCaptureDeviceInfo> CaptureDevices;
620   Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(CaptureDevices)
622   Если (CaptureDevices.Num() > 0)
624     Объявляет — FMRCaptureFeedDelegate::FDelegate OnOpenCallback;
625     Вызывает OnOpenCallback.BindUFunction(this, GET_FUNCTION_NAME_CHECKED(UMixedRealityCaptureComponent, OnVideoFeedOpened))
627     Вызывает UAsyncTask_OpenMrcVidCaptureDevice::OpenMrcVideoCaptureDevice(CaptureDevices[0], MediaSource, OnOpenCallback)
630 Иначе
632   Вызывает SetCaptureDevice(CaptureFeedRef)
```

<a id="sym-693400"></a>

## UMixedRealityCaptureComponent::RefreshDevicePairing

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 637 · function

```
void UMixedRealityCaptureComponent::RefreshDevicePairing()
```

AST с фрагментами · строки 637–676

```
639 Ветка препроцессора — #if WITH_EDITORONLY_DATA
640   Объявляет — AActor* MyOwner = GetOwner();
641   Если (MyOwner && MyOwner->GetWorld() && MyOwner->GetWorld()->IsGameWorld())
641     Операция — 
644 Если (!TrackingSourceName.IsNone())
646   Объявляет — USceneComponent* Parent = GetAttachParent();
647   Объявляет — UMotionControllerComponent* PreDefinedTracker = Cast<UMotionControllerComponent>(Parent);
648   Объявляет — const bool bNeedsInternalController = (!PreDefinedTracker || PreDefinedTracker->MotionSource != TrackingSourceName);
650   Если (bNeedsInternalController)
652     Если (!PairedTracker)
654       Записывает в PairedTracker значение MRCaptureComponent_Impl::CreateTrackingOriginIntermediaryComponent<UMotionControllerComponent>(this, TEXT("MRC_PairedTracker"))
655       Вызывает AttachToComponent(PairedTracker, FAttachmentTransformRules::KeepRelativeTransform)
658     Записывает в PairedTracker->MotionSource значение TrackingSourceName
661 Иначе
661   Если (PairedTracker)
663     Если (ensure(PairedTracker == GetAttachParent()))
665       Вызывает MRCaptureComponent_Impl::DestroyIntermediaryAttachParent(this)
667     Иначе
669       Вызывает PairedTracker->DestroyComponent(/*bPromoteChildren =*/true)
671     Записывает в PairedTracker значение nullptr
673     Вызывает RefreshTrackingOriginOffset()
```

<a id="sym-693401"></a>

## UMixedRealityCaptureComponent::RefreshTrackingOriginOffset

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 678 · function

```
void UMixedRealityCaptureComponent::RefreshTrackingOriginOffset()
```

AST с фрагментами · строки 678–751

```
680 Ветка препроцессора — #if WITH_EDITORONLY_DATA
681   Объявляет — AActor* MyOwner = GetOwner();
682   Если (MyOwner && MyOwner->GetWorld() && MyOwner->GetWorld()->IsGameWorld())
682     Операция — 
685 Если (GEngine && GEngine->XRSystem.IsValid())
687   Объявляет — EHMDTrackingOrigin::Type ActiveOriginType = GEngine->XRSystem->GetTrackingOrigin();
689   Объявляет — const bool bNeedsTrackingOriginOffset = (!PairedTracker || GarbageMatteCaptureComponent) && (ActiveOriginType != RelativeOriginType) && (RelativeOriginType != MRCaptureComponent_Impl::InvalidOriginType);
692   Если (bNeedsTrackingOriginOffset)
694     Если (!TrackingOriginOffset)
696       Записывает в TrackingOriginOffset значение MRCaptureComponent_Impl::CreateTrackingOriginIntermediaryComponent<USceneComponent>(this, TEXT("MRC_TrackingOriginOffset"))
699     Объявляет — FTransform FloorToEyeTransform = FTransform::Identity;
700     Объявляет — IHeadMountedDisplay* Hmd = GEngine->XRSystem->GetHMDDevice();
701     Объявляет — const bool bHasEyeTransform = GEngine->XRSystem->GetFloorToEyeTrackingTransform(FloorToEyeTransform);
703     Если (bHasEyeTransform)
705       Выбор ветви — switch (RelativeOriginType)
707         Ветка EHMDTrackingOrigin::LocalFloor
709           Вызывает TrackingOriginOffset->SetRelativeTransform(FloorToEyeTransform)
710           Выходит из ближайшего цикла или switch — break;
713         Ветка EHMDTrackingOrigin::Local
715           Вызывает TrackingOriginOffset->SetRelativeTransform(FloorToEyeTransform.Inverse())
716           Выходит из ближайшего цикла или switch — break;
721     Если (!PairedTracker)
723       Вызывает AttachToComponent(TrackingOriginOffset, FAttachmentTransformRules::KeepRelativeTransform)
725     Если (GarbageMatteCaptureComponent)
727       Вызывает GarbageMatteCaptureComponent->SetTrackingOrigin(TrackingOriginOffset)
730   Иначе
730     Если (TrackingOriginOffset)
732       Если (TrackingOriginOffset == GetAttachParent())
734         Вызывает MRCaptureComponent_Impl::DestroyIntermediaryAttachParent(this)
736       Иначе
738         Вызывает TrackingOriginOffset->DestroyComponent(/*bPromoteChildren =*/true)
741       Если (GarbageMatteCaptureComponent)
743         Объявляет — USceneComponent* GarbageMatteOrigin = PairedTracker ? PairedTracker->GetAttachParent() : GetAttachParent();
744         Вызывает GarbageMatteCaptureComponent->SetTrackingOrigin(GarbageMatteOrigin)
747       Записывает в TrackingOriginOffset значение nullptr
```

<a id="sym-693402"></a>

## UMixedRealityCaptureComponent::SetVidProjectionMat

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 754 · function

```
void UMixedRealityCaptureComponent::SetVidProjectionMat(UMaterialInterface * NewMaterial)
```

AST · строки 754–769

```
756 Объявляет — bool bResetParams = MRCaptureComponent_Impl::ApplyVideoProcessiongParams(NewMaterial, VideoProcessingParams);
757 Обновляет bResetParams операцией &= с MRCaptureComponent_Impl::ApplyDistortionMapToMaterial(NewMaterial, DistortionDisplacementMap)
759 Если (!bResetParams)
764 Записывает в VideoProcessingMaterial значение NewMaterial
765 Если (AMrcProjectionActor* ProjectionTarget = GetProjectionActor())
767   Вызывает ProjectionTarget->SetProjectionMaterial(NewMaterial)
```

<a id="sym-693403"></a>

## UMixedRealityCaptureComponent::SetVidProcessingParams

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 772 · function

```
void UMixedRealityCaptureComponent::SetVidProcessingParams(const FMrcVideoProcessingParams & NewVidProcessingParams)
```

AST · строки 772–776

```
774 Вызывает MRCaptureComponent_Impl::ApplyVideoProcessiongParams(VideoProcessingMaterial, NewVidProcessingParams)
775 Записывает в VideoProcessingParams значение NewVidProcessingParams
```

<a id="sym-693404"></a>

## UMixedRealityCaptureComponent::SetDeviceAttachment

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 779 · function

```
void UMixedRealityCaptureComponent::SetDeviceAttachment(FName SourceName)
```

AST · строки 779–783

```
781 Записывает в TrackingSourceName значение SourceName
782 Вызывает RefreshDevicePairing()
```

<a id="sym-693405"></a>

## UMixedRealityCaptureComponent::DetatchFromDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 786 · function

```
void UMixedRealityCaptureComponent::DetatchFromDevice()
```

AST · строки 786–790

```
788 Записывает в TrackingSourceName значение NAME_None
789 Вызывает RefreshDevicePairing()
```

<a id="sym-693406"></a>

## UMixedRealityCaptureComponent::IsTracked

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 793 · function

```
bool UMixedRealityCaptureComponent::IsTracked() const
```

AST · строки 793–796

```
795 Возвращает PairedTracker && PairedTracker->IsTracked()
```

<a id="sym-693407"></a>

## UMixedRealityCaptureComponent::SetCaptureDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 799 · function

```
void UMixedRealityCaptureComponent::SetCaptureDevice(const FMrcVideoCaptureFeedIndex & FeedRef)
```

AST · строки 799–824

```
801 Объявляет — const UWorld* MyWorld = GetWorld();
802 Если (HasBeenInitialized() && IsActive() && MyWorld && MyWorld->IsGameWorld())
804   Если (MediaSource)
806     Если (!FeedRef.IsSet(MediaSource))
808       Объявляет — FMRCaptureFeedDelegate::FDelegate OnOpenCallback;
809       Вызывает OnOpenCallback.BindUFunction(this, GET_FUNCTION_NAME_CHECKED(UMixedRealityCaptureComponent, OnVideoFeedOpened))
811       Вызывает UAsyncTask_OpenMrcVidCaptureFeed::OpenMrcVideoCaptureFeed(FeedRef, MediaSource, OnOpenCallback)
813     Иначе
815       Записывает в CaptureFeedRef значение FeedRef
816       Вызывает RefreshProjectionDimensions()
820 Иначе
822   Записывает в CaptureFeedRef значение FeedRef
```

<a id="sym-693408"></a>

## UMixedRealityCaptureComponent::SetLensDistortionParameters

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 827 · function

```
void UMixedRealityCaptureComponent::SetLensDistortionParameters(const FOpenCVLensDistortionParameters & ModelRef)
```

AST · строки 827–834

```
829 Если (ModelRef != LensDistortionParameters)
831   Записывает в LensDistortionParameters значение ModelRef
832   Вызывает RefreshDistortionDisplacementMap()
```

<a id="sym-693409"></a>

## UMixedRealityCaptureComponent::GetTrackingDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 837 · function

```
int32 UMixedRealityCaptureComponent::GetTrackingDelay() const
```

AST · строки 837–840

```
839 Возвращает (MRCaptureComponent_Impl::TrackingLatencyOverride > 0) ? (int32)MRCaptureComponent_Impl::TrackingLatencyOverride : TrackingLatency
```

<a id="sym-693410"></a>

## UMixedRealityCaptureComponent::SetTrackingDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 843 · function

```
void UMixedRealityCaptureComponent::SetTrackingDelay(int32 DelayMS)
```

AST · строки 843–846

```
845 Записывает в TrackingLatency значение FMath::Max(DelayMS, 0)
```

<a id="sym-693411"></a>

## UMixedRealityCaptureComponent::SetProjectionDepthOffset

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 849 · function

```
void UMixedRealityCaptureComponent::SetProjectionDepthOffset(float DepthOffset)
```

AST · строки 849–858

```
851 Записывает в ProjectionDepthOffset значение DepthOffset
853 Объявляет — AMrcProjectionActor* ProjActor = GetProjectionActor();
854 Если (ProjActor && ProjActor->ProjectionComponent)
856   Записывает в ProjActor->ProjectionComponent->DepthOffset значение ProjectionDepthOffset
```

<a id="sym-693412"></a>

## UMixedRealityCaptureComponent::GetProjectionActor_K2

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 861 · function

```
AActor * UMixedRealityCaptureComponent::GetProjectionActor_K2() const
```

Возвращает результат GetProjectionActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–864

```
863 Возвращает GetProjectionActor()
```

<a id="sym-693413"></a>

## UMixedRealityCaptureComponent::GetProjectionActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 867 · function

```
AMrcProjectionActor * UMixedRealityCaptureComponent::GetProjectionActor() const
```

AST · строки 867–870

```
869 Возвращает ProjectionActor ? Cast<AMrcProjectionActor>(ProjectionActor->GetChildActor()) : nullptr
```

<a id="sym-693414"></a>

## UMixedRealityCaptureComponent::SetEnableProjectionDepthTracking

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 873 · function

```
void UMixedRealityCaptureComponent::SetEnableProjectionDepthTracking(bool bEnable)
```

AST · строки 873–882

```
875 Записывает в bProjectionDepthTracking значение bEnable
877 Объявляет — AMrcProjectionActor* ProjActor = GetProjectionActor();
878 Если (ProjActor && ProjActor->ProjectionComponent)
880   Вызывает ProjActor->ProjectionComponent->EnableHMDDepthTracking(bEnable)
```

<a id="sym-693415"></a>

## UMixedRealityCaptureComponent::GetDesiredAspectRatio

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 885 · function

```
float UMixedRealityCaptureComponent::GetDesiredAspectRatio() const
```

AST · строки 885–913

```
887 Объявляет — float DesiredAspectRatio = 0.0f;
889 Если (MediaSource)
891   Объявляет — const int32 SelectedTrack = MediaSource->GetSelectedTrack(EMediaPlayerTrack::Video);
892   Записывает в DesiredAspectRatio значение MediaSource->GetVideoTrackAspectRatio(SelectedTrack, MediaSource->GetTrackFormat(EMediaPlayerTrack::Video, SelectedTrack))
895 Если (DesiredAspectRatio == 0.0f)
897   Если (TextureTarget)
899     Записывает в DesiredAspectRatio значение TextureTarget->GetSurfaceWidth() / TextureTarget->GetSurfaceHeight()
901   Иначе
903     Записывает в DesiredAspectRatio значение 16.f / 9.f
907 Если (MRCaptureComponent_Impl::UseUndistortion && MRCaptureComponent_Impl::UseFocalLenAspect && !LensDistortionParameters.IsIdentity() && UndistortedCameraInfo.FocalLengthRatio > 0)
909   Обновляет DesiredAspectRatio операцией *= с UndistortedCameraInfo.FocalLengthRatio
912 Возвращает DesiredAspectRatio
```

<a id="sym-693416"></a>

## UMixedRealityCaptureComponent::RefreshDistortionDisplacementMap

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 916 · function

```
void UMixedRealityCaptureComponent::RefreshDistortionDisplacementMap()
```

AST · строки 916–937

```
918 Если (MRCaptureComponent_Impl::UseUndistortion && !LensDistortionParameters.IsIdentity() && TextureTarget)
920   Записывает в DistortionDisplacementMap значение LensDistortionParameters.CreateUndistortUVDisplacementMap(FIntPoint(TextureTarget->SizeX, TextureTarget->SizeY), MRCaptureComponent_Impl::DistortionCroppingAmount, UndistortedCameraInfo)
922 Иначе
924   Объявляет — const UMrcFrameworkSettings* DefaultSettings = GetDefault<UMrcFrameworkSettings>();
925   Записывает в DistortionDisplacementMap значение Cast<UTexture2D>(DefaultSettings->DefaultDistortionDisplacementMap.TryLoad())
927 Вызывает MRCaptureComponent_Impl::ApplyDistortionMapToMaterial(VideoProcessingMaterial, DistortionDisplacementMap)
929 Если (MRCaptureComponent_Impl::UseFocalLenAspect)
931   Вызывает RefreshProjectionDimensions()
933 Если (MRCaptureComponent_Impl::UseUndistortedFOV)
935   Вызывает RefreshFOV()
```

<a id="sym-693417"></a>

## UMixedRealityCaptureComponent::RefreshFOV

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 940 · function

```
void UMixedRealityCaptureComponent::RefreshFOV()
```

AST · строки 940–954

```
942 Если (MRCaptureComponent_Impl::CaptureFOVOverride > 0.0f)
944   Записывает в FOVAngle значение MRCaptureComponent_Impl::CaptureFOVOverride
946 Иначе
946   Если (MRCaptureComponent_Impl::UseUndistortion && MRCaptureComponent_Impl::UseUndistortedFOV && !LensDistortionParameters.IsIdentity() && UndistortedCameraInfo.HorizontalFOV > 0)
948     Записывает в FOVAngle значение UndistortedCameraInfo.HorizontalFOV
950   Иначе
950     Если (CalibratedFOV > 0)
952       Записывает в FOVAngle значение CalibratedFOV
```

<a id="sym-693418"></a>

## UMixedRealityCaptureComponent::OnTrackingOriginChanged

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 957 · function

```
void UMixedRealityCaptureComponent::OnTrackingOriginChanged(const IXRTrackingSystem *)
```

Передаёт управление RefreshTrackingOriginOffset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает RefreshTrackingOriginOffset()
```

<a id="sym-693419"></a>

## UMixedRealityCaptureComponent::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 963 · function

```
void UMixedRealityCaptureComponent::OnVideoFeedOpened(const FMrcVideoCaptureFeedIndex & FeedRef)
```

AST · строки 963–969

```
965 Записывает в CaptureFeedRef значение FeedRef
966 Вызывает RefreshProjectionDimensions()
968 Вызывает OnCaptureSourceOpened.Broadcast(FeedRef)
```

<a id="sym-693420"></a>

## UMixedRealityCaptureComponent::RefreshProjectionDimensions

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 972 · function

```
void UMixedRealityCaptureComponent::RefreshProjectionDimensions()
```

AST · строки 972–978

```
974 Если (AMrcProjectionActor* VidProjection = GetProjectionActor())
976   Вызывает VidProjection->SetProjectionAspectRatio( GetDesiredAspectRatio() )
```

<a id="sym-693421"></a>

## UMixedRealityCaptureComponent::SaveAsDefaultConfiguration_K2

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 981 · function

```
bool UMixedRealityCaptureComponent::SaveAsDefaultConfiguration_K2()
```

Возвращает результат SaveAsDefaultConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–984

```
983 Возвращает SaveAsDefaultConfiguration()
```

<a id="sym-693422"></a>

## UMixedRealityCaptureComponent::SaveAsDefaultConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 987 · function

```
bool UMixedRealityCaptureComponent::SaveAsDefaultConfiguration() const
```

AST · строки 987–991

```
989 Объявляет — FString EmptySlotName;
990 Возвращает SaveConfiguration(EmptySlotName, INDEX_NONE)
```

<a id="sym-693423"></a>

## UMixedRealityCaptureComponent::SaveConfiguration_K2

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 994 · function

```
bool UMixedRealityCaptureComponent::SaveConfiguration_K2(const FString & SlotName,int32 UserIndex)
```

Возвращает результат SaveConfiguration с аргументами SlotName, UserIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–997

```
996 Возвращает SaveConfiguration(SlotName, UserIndex)
```

<a id="sym-693424"></a>

## UMixedRealityCaptureComponent::SaveConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1000 · function

```
bool UMixedRealityCaptureComponent::SaveConfiguration(const FString & SlotName,int32 UserIndex) const
```

AST · строки 1000–1019

```
1002 Объявляет — UMrcCalibrationData* SaveGameInstance = ConstructCalibrationData();
1004 Объявляет — const UMrcCalibrationSaveGame* DefaultSaveData = GetDefault<UMrcCalibrationSaveGame>();
1005 Вызывает check(DefaultSaveData)
1006 Объявляет — const FString& LocalSlotName = SlotName.Len() > 0 ? SlotName : DefaultSaveData->SaveSlotName;
1007 Объявляет — const uint32 LocalUserIndex = SlotName.Len() > 0 ? UserIndex : DefaultSaveData->UserIndex;
1009 Объявляет — const bool bSuccess = UGameplayStatics::SaveGameToSlot(SaveGameInstance, LocalSlotName, LocalUserIndex);
1010 Если (bSuccess)
1012   Вызывает UE_LOGF(LogMixedRealityCapture, Log, "UMixedRealityCaptureComponent::SaveConfiguration to slot %ls user %i Succeeded.", *LocalSlotName, LocalUserIndex)
1014 Иначе
1016   Вызывает UE_LOGF(LogMixedRealityCapture, Warning, "UMixedRealityCaptureComponent::SaveConfiguration to slot %ls user %i Failed!", *LocalSlotName, LocalUserIndex)
1018 Возвращает bSuccess
```

<a id="sym-693425"></a>

## UMixedRealityCaptureComponent::LoadDefaultConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1022 · function

```
bool UMixedRealityCaptureComponent::LoadDefaultConfiguration()
```

AST · строки 1022–1026

```
1024 Объявляет — FString EmptySlotName;
1025 Возвращает LoadConfiguration(EmptySlotName, INDEX_NONE)
```

<a id="sym-693426"></a>

## UMixedRealityCaptureComponent::LoadConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1029 · function

```
bool UMixedRealityCaptureComponent::LoadConfiguration(const FString & SlotName,int32 UserIndex)
```

AST · строки 1029–1047

```
1031 Объявляет — const UMrcCalibrationSaveGame* DefaultSaveData = GetDefault<UMrcCalibrationSaveGame>();
1032 Вызывает check(DefaultSaveData)
1033 Объявляет — const FString& LocalSlotName = SlotName.Len() > 0 ? SlotName : DefaultSaveData->SaveSlotName;
1034 Объявляет — const uint32 LocalUserIndex = SlotName.Len() > 0 ? UserIndex : DefaultSaveData->UserIndex;
1036 Объявляет — UMrcCalibrationData* SaveGameInstance = MRCaptureComponent_Impl::LoadCalibrationData<UMrcCalibrationData>(LocalSlotName, LocalUserIndex);
1037 Если (SaveGameInstance == nullptr)
1039   Вызывает UE_LOGF(LogMixedRealityCapture, Warning, "UMixedRealityCaptureComponent::LoadConfiguration from slot %ls user %i Failed!", *LocalSlotName, LocalUserIndex)
1040   Возвращает false
1043 Вызывает ApplyCalibrationData(SaveGameInstance)
1045 Вызывает UE_LOGF(LogMixedRealityCapture, Log, "UMixedRealityCaptureComponent::LoadConfiguration from slot %ls user %i Succeeded.", *LocalSlotName, LocalUserIndex)
1046 Возвращает true
```

<a id="sym-693427"></a>

## UMixedRealityCaptureComponent::ConstructCalibrationData_Implementation

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1050 · function

```
UMrcCalibrationData * UMixedRealityCaptureComponent::ConstructCalibrationData_Implementation() const
```

AST · строки 1050–1056

```
1052 Объявляет — UMrcCalibrationData* ConfigData = NewObject<UMrcCalibrationData>(GetTransientPackage());
1053 Вызывает FillOutCalibrationData(ConfigData)
1055 Возвращает ConfigData
```

<a id="sym-693428"></a>

## UMixedRealityCaptureComponent::FillOutCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1059 · function

```
void UMixedRealityCaptureComponent::FillOutCalibrationData(UMrcCalibrationData * Dst) const
```

AST · строки 1059–1104

```
1061 Если (Dst)
1065   Записывает в Dst->LensData.FOV значение FOVAngle
1066   Записывает в Dst->LensData.DistortionParameters значение LensDistortionParameters
1070   Объявляет — const FTransform RelativeXform = GetRelativeTransform();
1071   Записывает в Dst->AlignmentData.CameraOrigin значение RelativeXform.GetLocation()
1072   Записывает в Dst->AlignmentData.Orientation значение RelativeXform.GetRotation().Rotator()
1074   Записывает в Dst->AlignmentData.TrackingAttachmentId значение TrackingSourceName
1076   Если (RelativeOriginType == MRCaptureComponent_Impl::InvalidOriginType)
1078     Записывает в Dst->AlignmentData.TrackingOrigin значение (GEngine && GEngine->XRSystem.IsValid()) ? GEngine->XRSystem->GetTrackingOrigin() : EHMDTrackingOrigin::LocalFloor
1080   Иначе
1082     Записывает в Dst->AlignmentData.TrackingOrigin значение RelativeOriginType
1087   Записывает в Dst->CompositingData.CaptureDeviceURL значение CaptureFeedRef
1088   Записывает в Dst->CompositingData.DepthOffset значение ProjectionDepthOffset
1089   Записывает в Dst->CompositingData.TrackingLatency значение GetTrackingDelay()
1090   Записывает в Dst->CompositingData.VideoProcessingParams значение VideoProcessingParams
1094   Если (GarbageMatteCaptureComponent)
1096     Вызывает GarbageMatteCaptureComponent->GetGarbageMatteData(Dst->GarbageMatteSaveDatas)
1098   Иначе
1100     Вызывает Dst->GarbageMatteSaveDatas.Empty()
```

<a id="sym-693429"></a>

## UMixedRealityCaptureComponent::ApplyCalibrationData_Implementation

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1108 · function

```
void UMixedRealityCaptureComponent::ApplyCalibrationData_Implementation(UMrcCalibrationData * ConfigData)
```

AST · строки 1108–1156

```
1110 Если (ConfigData)
1114   Записывает в CalibratedFOV значение ConfigData->LensData.FOV
1115   Вызывает SetLensDistortionParameters(ConfigData->LensData.DistortionParameters)
1117   Вызывает RefreshFOV()
1121   Вызывает SetDeviceAttachment(ConfigData->AlignmentData.TrackingAttachmentId)
1123   Вызывает SetRelativeLocation(ConfigData->AlignmentData.CameraOrigin)
1124   Вызывает SetRelativeRotation(ConfigData->AlignmentData.Orientation)
1126   Записывает в RelativeOriginType значение ConfigData->AlignmentData.TrackingOrigin
1130   Вызывает SetCaptureDevice(ConfigData->CompositingData.CaptureDeviceURL)
1131   Вызывает SetTrackingDelay(ConfigData->CompositingData.TrackingLatency)
1132   Вызывает SetProjectionDepthOffset(ConfigData->CompositingData.DepthOffset)
1133   Вызывает SetVidProcessingParams(ConfigData->CompositingData.VideoProcessingParams)
1137   Если (ConfigData->GarbageMatteSaveDatas.Num() > 0)
1139     Если (GarbageMatteCaptureComponent == nullptr)
1141       Объявляет — USceneComponent* GarbageMatteOrigin = TrackingOriginOffset ? ToRawPtr(TrackingOriginOffset) : (PairedTracker ? PairedTracker->GetAttachParent() : GetAttachParent());
1142       Записывает в GarbageMatteCaptureComponent значение MRCaptureComponent_Impl::CreateGarbageMatteComponent(this, GarbageMatteOrigin)
1144     Вызывает GarbageMatteCaptureComponent->ApplyCalibrationData(ConfigData)
1146   Иначе
1146     Если (GarbageMatteCaptureComponent)
1148       Вызывает GarbageMatteCaptureComponent->DestroyComponent()
1149       Записывает в GarbageMatteCaptureComponent значение nullptr
1154   Вызывает RefreshTrackingOriginOffset()
```

<a id="sym-693430"></a>

## UMixedRealityCaptureComponent::SetGarbageMatteActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MixedRealityCaptureComponent.cpp, строка 1159 · function

```
bool UMixedRealityCaptureComponent::SetGarbageMatteActor(AMrcGarbageMatteActor * Actor)
```

AST · строки 1159–1177

```
1161 Объявляет — bool bSuccess = false;
1162 Если (GarbageMatteCaptureComponent)
1164   Вызывает GarbageMatteCaptureComponent->SetGarbageMatteActor(Actor)
1165   Записывает в bSuccess значение true
1167 Иначе
1167   Если (IsActive())
1169     Объявляет — USceneComponent* GarbageMatteOrigin = TrackingOriginOffset ? ToRawPtr(TrackingOriginOffset) : (PairedTracker ? PairedTracker->GetAttachParent() : GetAttachParent());
1170     Записывает в GarbageMatteCaptureComponent значение MRCaptureComponent_Impl::CreateGarbageMatteComponent(this, GarbageMatteOrigin)
1171     Вызывает GarbageMatteCaptureComponent->SetGarbageMatteActor(Actor)
1173     Записывает в bSuccess значение true
1176 Возвращает bSuccess
```

<a id="sym-693431"></a>

## UMrcCalibrationData::UMrcCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcCalibrationData.cpp, строка 5 · function

```
UMrcCalibrationData::UMrcCalibrationData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–7

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-693432"></a>

## UMrcCalibrationSaveGame::UMrcCalibrationSaveGame

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcCalibrationData.cpp, строка 9 · function

```
UMrcCalibrationSaveGame::UMrcCalibrationSaveGame(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SaveSlotName значение TEXT("MrcCalibration")
13 Записывает в UserIndex значение 0
14 Записывает в ConfigurationSaveVersion значение 1
```

<a id="sym-693433"></a>

## FMrcFrameworkModule::FMrcFrameworkModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 18 · prototype

```
FMrcFrameworkModule::FMrcFrameworkModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693439)

<a id="sym-693434"></a>

## FMrcFrameworkModule::StartupModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 23 · prototype

```
void FMrcFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693440)

<a id="sym-693435"></a>

## FMrcFrameworkModule::ShutdownModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 24 · prototype

```
void FMrcFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693441)

<a id="sym-693436"></a>

## FMrcFrameworkModule::GetMixedRealityCaptureActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 27 · function

```
class:AMixedRealityCaptureActor * FMrcFrameworkModule::GetMixedRealityCaptureActor()
```

Возвращает результат MixedRealityCaptureActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает MixedRealityCaptureActor.Get()
```

<a id="sym-693437"></a>

## FMrcFrameworkModule::OnWorldCreated

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 30 · prototype

```
void FMrcFrameworkModule::OnWorldCreated(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0694.md#sym-693442)

<a id="sym-693438"></a>

## FMrcFrameworkModule::OnPieWorldCreated

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 32 · prototype

```
void FMrcFrameworkModule::OnPieWorldCreated(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0694.md#sym-693443)

<a id="sym-693439"></a>

## FMrcFrameworkModule::FMrcFrameworkModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 42 · function

```
FMrcFrameworkModule::FMrcFrameworkModule()
```

AST · строки 42–44

```
43 Инициализирует — : TargetConfigIndex(0)
44 Пустое тело функции.
```

<a id="sym-693440"></a>

## FMrcFrameworkModule::StartupModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 46 · function

```
void FMrcFrameworkModule::StartupModule()
```

AST · строки 46–62

```
48 Объявляет — const UMrcCalibrationSaveGame* DefaultSaveData = GetDefault<UMrcCalibrationSaveGame>();
49 Записывает в TargetConfigName значение DefaultSaveData->SaveSlotName
50 Записывает в TargetConfigIndex значение DefaultSaveData->UserIndex
53 Записывает в WorldEventBinding значение GEngine->OnWorldAdded().AddRaw(this, &FMrcFrameworkModule::OnWorldCreated)
54 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FMrcFrameworkModule::OnWorldCreated)
56 Ветка препроцессора — #if WITH_EDITOR
57   Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FMrcFrameworkModule::OnPieWorldCreated)
61 Вызывает FMotionDelayService::SetEnabled(true)
```

<a id="sym-693441"></a>

## FMrcFrameworkModule::ShutdownModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 64 · function

```
void FMrcFrameworkModule::ShutdownModule()
```

AST · строки 64–75

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
70 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
71 Если (GEngine)
73   Вызывает GEngine->OnWorldAdded().Remove(WorldEventBinding)
```

<a id="sym-693442"></a>

## FMrcFrameworkModule::OnWorldCreated

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 77 · function

```
void FMrcFrameworkModule::OnWorldCreated(UWorld * NewWorld)
```

AST с фрагментами · строки 77–106

```
79 Ветка препроцессора — #if WITH_EDITORONLY_DATA
80   Объявляет — const bool bIsGameInst = !IsRunningCommandlet() && NewWorld && NewWorld->IsGameWorld();
81   Если (bIsGameInst)
81     Операция — 
84 Объявляет — const bool bHasMRConfigFile = UGameplayStatics::DoesSaveGameExist(TargetConfigName, TargetConfigIndex);
85 Если (bHasMRConfigFile)
87   Объявляет — UMixedRealityCaptureComponent* MRCaptureComponent = nullptr;
88   Цикл — for (TObjectIterator<UMixedRealityCaptureComponent> ObjIt; ObjIt; ++ObjIt)
90     Если (ObjIt->GetWorld() == NewWorld)
92       Записывает в MRCaptureComponent значение *ObjIt
96   Если (MRCaptureComponent == nullptr)
98     Объявляет — AMixedRealityCaptureActor* MRActor = NewWorld->SpawnActor<AMixedRealityCaptureActor>();
99     Записывает в MRCaptureComponent значение MRActor->CaptureComponent
100     Записывает в MixedRealityCaptureActor значение MRActor
103   Вызывает MRCaptureComponent->LoadConfiguration(TargetConfigName, TargetConfigIndex)
```

<a id="sym-693443"></a>

## FMrcFrameworkModule::OnPieWorldCreated

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 109 · function

```
void FMrcFrameworkModule::OnPieWorldCreated(bool bIsSimulating)
```

AST · строки 109–116

```
111 Объявляет — UWorld* PieWorld = GEditor->GetPIEWorldContext()->World();
112 Если (!bIsSimulating && PieWorld)
114   Вызывает OnWorldCreated(PieWorld)
```

<a id="sym-693444"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkModule.cpp, строка 119 · prototype

```
IMPLEMENT_MODULE(FMrcFrameworkModule,MixedRealityCaptureFramework)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-693445"></a>

## UMrcFrameworkSettings::UMrcFrameworkSettings

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcFrameworkSettings.cpp, строка 5 · function

```
UMrcFrameworkSettings::UMrcFrameworkSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–14

```
6 Инициализирует — : Super(ObjectInitializer) , DefaulVideoSource(TEXT("/MixedRealityCaptureFramework/MrcVideoSource")) , DefaultVideoProcessingMat(TEXT("/MixedRealityCaptureFramework/M_MrcVideoProcessing")) , DefaultRenderTarget(TEXT("/MixedRealityCaptureFramework/T_MrcRenderTarget")) , DefaultDistortionDisplacementMap(TEXT("/Engine/EngineResources/Black")) , DefaulGarbageMatteMesh(TEXT("/MixedRealityCaptureFramework/SM_GarbageMattePlane")) , DefaulGarbageMatteMaterial(TEXT("/MixedRealityCaptureFramework/M_GarbageMatte")) , DefaulGarbageMatteTarget(TEXT("/MixedRealityCaptureFramework/T_MrcGarbageMatteRenderTarget"))
14 Пустое тело функции.
```

<a id="sym-693446"></a>

## UMrcGarbageMatteCaptureComponent::UMrcGarbageMatteCaptureComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 19 · function

```
UMrcGarbageMatteCaptureComponent::UMrcGarbageMatteCaptureComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–34

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bCaptureEveryFrame значение true
23 Записывает в PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
24 Записывает в CaptureSource значение ESceneCaptureSource::SCS_SceneColorHDR
25 Записывает в PostProcessBlendWeight значение 0.0f
26 Вызывает ShowFlags.SetAtmosphere(false)
27 Вызывает ShowFlags.SetFog(false)
29 Объявляет — const UMrcFrameworkSettings* MrcSettings = GetDefault<UMrcFrameworkSettings>();
30 Объявляет — ConstructorHelpers::FObjectFinder<UTextureRenderTarget2D> DefaultTarget(*MrcSettings->DefaulGarbageMatteTarget.ToString());
31 Записывает в TextureTarget значение DefaultTarget.Object
33 Записывает в GarbageMatteActorClass значение AMrcGarbageMatteActor::StaticClass()
```

<a id="sym-693447"></a>

## UMrcGarbageMatteCaptureComponent::OnComponentDestroyed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 37 · function

```
void UMrcGarbageMatteCaptureComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 37–43

```
39 Вызывает CleanupSpawnedActors()
40 Записывает в GarbageMatteActor значение nullptr
42 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-693448"></a>

## UMrcGarbageMatteCaptureComponent::TickComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 46 · function

```
void UMrcGarbageMatteCaptureComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 46–51

```
48 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
50 Вызывает PollFocalDriver()
```

<a id="sym-693449"></a>

## UMrcGarbageMatteCaptureComponent::GetViewOwner

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 54 · function

```
const AActor * UMrcGarbageMatteCaptureComponent::GetViewOwner() const
```

AST · строки 54–59

```
58 Возвращает GarbageMatteActor
```

<a id="sym-693450"></a>

## UMrcGarbageMatteCaptureComponent::SetTrackingOrigin

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 62 · function

```
void UMrcGarbageMatteCaptureComponent::SetTrackingOrigin(USceneComponent * InTrackingOrigin)
```

AST · строки 62–72

```
64 Записывает в TrackingOriginPtr значение InTrackingOrigin
66 Если (GarbageMatteActor)
68   Вызывает GarbageMatteActor->AttachToComponent(InTrackingOrigin, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
70   Вызывает GarbageMatteActor->SetActorRelativeTransform(FTransform::Identity)
```

<a id="sym-693451"></a>

## UMrcGarbageMatteCaptureComponent::ApplyCalibrationData_Implementation

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 75 · function

```
void UMrcGarbageMatteCaptureComponent::ApplyCalibrationData_Implementation(const UMrcCalibrationData * ConfigData)
```

AST · строки 75–91

```
77 Если (ConfigData)
79   Если (GarbageMatteActor == nullptr)
81     Вызывает SetGarbageMatteActor( SpawnNewGarbageMatteActor(TrackingOriginPtr.Get()) )
84   Записывает в FOVAngle значение ConfigData->LensData.FOV
86   Если (ensure(GarbageMatteActor))
88     Вызывает GarbageMatteActor->ApplyCalibrationData(ConfigData->GarbageMatteSaveDatas)
```

<a id="sym-693452"></a>

## UMrcGarbageMatteCaptureComponent::GetGarbageMatteData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 94 · function

```
void UMrcGarbageMatteCaptureComponent::GetGarbageMatteData(TArray<FMrcGarbageMatteSaveData> & GarbageMatteDataOut)
```

AST · строки 94–104

```
96 Если (GarbageMatteActor)
98   Вызывает GarbageMatteActor->GetGarbageMatteData(GarbageMatteDataOut)
100 Иначе
102   Вызывает GarbageMatteDataOut.Empty()
```

<a id="sym-693453"></a>

## UMrcGarbageMatteCaptureComponent::SetFocalDriver

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 107 · function

```
void UMrcGarbageMatteCaptureComponent::SetFocalDriver(TScriptInterface<IMrcFocalDriver> InFocalDriver)
```

Выполняет присваивание FocalDriver из InFocalDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в FocalDriver значение InFocalDriver
```

<a id="sym-693454"></a>

## UMrcGarbageMatteCaptureComponent::CleanupSpawnedActors

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 113 · function

```
void UMrcGarbageMatteCaptureComponent::CleanupSpawnedActors()
```

AST · строки 113–124

```
115 Цикл с условием — while(SpawnedActors.Num() > 0)
117   Объявляет — AMrcGarbageMatteActor* Actor = SpawnedActors[0];
118   Если (Actor)
120     Вызывает Actor->Destroy()
122   Вызывает SpawnedActors.RemoveAtSwap(0)
```

<a id="sym-693455"></a>

## UMrcGarbageMatteCaptureComponent::PollFocalDriver

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 127 · function

```
void UMrcGarbageMatteCaptureComponent::PollFocalDriver()
```

AST · строки 127–133

```
129 Если (FocalDriver.GetObject() != nullptr && FocalDriver.GetObject()->Implements<UMrcFocalDriver>())
131   Записывает в FOVAngle значение IMrcFocalDriver::Execute_GetHorizontalFieldOfView(FocalDriver.GetObject())
```

<a id="sym-693456"></a>

## UMrcGarbageMatteCaptureComponent::SpawnNewGarbageMatteActor_Implementation

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 136 · function

```
AMrcGarbageMatteActor * UMrcGarbageMatteCaptureComponent::SpawnNewGarbageMatteActor_Implementation(USceneComponent * InTrackingOrigin)
```

AST с фрагментами · строки 136–164

```
138 Объявляет — AMrcGarbageMatteActor* NewGarbageMatteActor = nullptr;
140 Объявляет — UWorld* MyWorld = GetWorld();
141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
142   Если (MyWorld && MyWorld->IsGameWorld())
142     Операция — 
145 Объявляет — FActorSpawnParameters SpawnParameters;
146 Записывает в SpawnParameters.Name значение TEXT("MR_GarbageMatteActor")
148 Объявляет — UClass* SpawnClass = GarbageMatteActorClass;
149 Если (SpawnClass == nullptr)
151   Записывает в SpawnClass значение AMrcGarbageMatteActor::StaticClass()
154 Объявляет — AActor* SpawnedActor = MyWorld->SpawnActor(GarbageMatteActorClass, /*Location =*/nullptr, /*Rotation =*/nullptr, SpawnParameters);
155 Если (ensure(SpawnedActor) && InTrackingOrigin)
157   Вызывает SpawnedActor->AttachToComponent(InTrackingOrigin, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
159 Записывает в NewGarbageMatteActor значение CastChecked<AMrcGarbageMatteActor>(SpawnedActor, ECastCheckedType::NullAllowed)
160 Вызывает SpawnedActors.Add(NewGarbageMatteActor)
163 Возвращает NewGarbageMatteActor
```

<a id="sym-693457"></a>

## UMrcGarbageMatteCaptureComponent::SetGarbageMatteActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 167 · function

```
void UMrcGarbageMatteCaptureComponent::SetGarbageMatteActor(AMrcGarbageMatteActor * NewActor)
```

AST · строки 167–198

```
169 Объявляет — TArray<FMrcGarbageMatteSaveData> GarbageMatteData;
170 Если (GarbageMatteActor)
172   Вызывает GarbageMatteActor->GetGarbageMatteData(GarbageMatteData)
174   Вызывает ShowOnlyActors.Remove(GarbageMatteActor)
177   Объявляет — const int32 FoundIndex = SpawnedActors.Find(GarbageMatteActor);
178   Если (FoundIndex != INDEX_NONE)
180     Вызывает SpawnedActors.RemoveAtSwap(FoundIndex)
181     Вызывает GarbageMatteActor->Destroy()
182     Записывает в GarbageMatteActor значение nullptr
186 Записывает в GarbageMatteActor значение NewActor
188 Если (NewActor)
190   Вызывает ShowOnlyActors.Add(NewActor)
191   Вызывает NewActor->ApplyCalibrationData(GarbageMatteData)
193   Если (TrackingOriginPtr.IsValid())
195     Вызывает NewActor->AttachToComponent(TrackingOriginPtr.Get(), FAttachmentTransformRules::SnapToTargetNotIncludingScale)
```

<a id="sym-693458"></a>

## AMrcGarbageMatteActor::AMrcGarbageMatteActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 204 · function

```
AMrcGarbageMatteActor::AMrcGarbageMatteActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 204–225

```
205 Инициализирует — : Super(ObjectInitializer)
207 Объявляет — const UMrcFrameworkSettings* MrcSettings = GetDefault<UMrcFrameworkSettings>();
209 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UStaticMesh> DefaultGarbageMatteMesh; ConstructorHelpers::FObjectFinder<UMaterial> DefaultGarbageMatteMaterial; FConstructorStatics(const UMrcFrameworkSettings* InMrcSettings) : DefaultGarbageMatteMesh(*InMrcSettings->DefaulGarbageMatteMesh.ToString()) , DefaultGarbageMatteMaterial(*InMrcSettings->DefaulGarbageMatteMaterial.ToString()) {} }
219 Объявляет — static FConstructorStatics ConstructorStatics(MrcSettings);
221 Записывает в GarbageMatteMesh значение ConstructorStatics.DefaultGarbageMatteMesh.Object
222 Записывает в GarbageMatteMaterial значение ConstructorStatics.DefaultGarbageMatteMaterial.Object
224 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("TrackingOriginPt"))
```

<a id="sym-693459"></a>

## AMrcGarbageMatteActor::AMrcGarbageMatteActor::FConstructorStatics::FConstructorStatics

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 214 · function

```
AMrcGarbageMatteActor::AMrcGarbageMatteActor::FConstructorStatics::FConstructorStatics(const UMrcFrameworkSettings * InMrcSettings)
```

AST · строки 214–217

```
215 Инициализирует — : DefaultGarbageMatteMesh(*InMrcSettings->DefaulGarbageMatteMesh.ToString()) , DefaultGarbageMatteMaterial(*InMrcSettings->DefaulGarbageMatteMaterial.ToString())
217 Пустое тело функции.
```

<a id="sym-693460"></a>

## AMrcGarbageMatteActor::ApplyCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 228 · function

```
void AMrcGarbageMatteActor::ApplyCalibrationData(const TArray<FMrcGarbageMatteSaveData> & GarbageMatteData)
```

AST · строки 228–240

```
230 Перебор — for (UPrimitiveComponent* OldGarbageMatte : GarbageMattes)
232   Вызывает OldGarbageMatte->DestroyComponent()
234 Вызывает GarbageMattes.Empty(GarbageMatteData.Num())
236 Перебор — for (const FMrcGarbageMatteSaveData& Data : GarbageMatteData)
238   Вызывает AddNewGabageMatte(Data)
```

<a id="sym-693461"></a>

## AMrcGarbageMatteActor::AddNewGabageMatte

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 243 · function

```
UPrimitiveComponent * AMrcGarbageMatteActor::AddNewGabageMatte(const FMrcGarbageMatteSaveData & GarbageMatteData)
```

AST · строки 243–249

```
245 Объявляет — UPrimitiveComponent* NewMatte = CreateGarbageMatte(GarbageMatteData);
246 Вызывает GarbageMattes.Add(NewMatte)
248 Возвращает NewMatte
```

<a id="sym-693462"></a>

## AMrcGarbageMatteActor::CreateGarbageMatte_Implementation

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 252 · function

```
UPrimitiveComponent * AMrcGarbageMatteActor::CreateGarbageMatte_Implementation(const FMrcGarbageMatteSaveData & GarbageMatteData)
```

AST · строки 252–266

```
254 Объявляет — UStaticMeshComponent* MeshComponent = NewObject<UStaticMeshComponent>(this, NAME_None);
255 Вызывает MeshComponent->SetStaticMesh(GarbageMatteMesh)
256 Вызывает MeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
257 Вызывает MeshComponent->SetCastShadow(false)
258 Вызывает MeshComponent->SetRelativeTransform(GarbageMatteData.Transform)
259 Вызывает MeshComponent->SetMaterial(0, GarbageMatteMaterial)
260 Вызывает MeshComponent->SetOnlyOwnerSee(true)
261 Вызывает MeshComponent->SetMobility(EComponentMobility::Movable)
262 Вызывает MeshComponent->SetupAttachment(RootComponent)
263 Вызывает MeshComponent->RegisterComponent()
265 Возвращает MeshComponent
```

<a id="sym-693463"></a>

## AMrcGarbageMatteActor::GetGarbageMatteData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcGarbageMatteCaptureComponent.cpp, строка 269 · function

```
void AMrcGarbageMatteActor::GetGarbageMatteData(TArray<FMrcGarbageMatteSaveData> & GarbageMatteDataOut)
```

AST · строки 269–279

```
271 Вызывает GarbageMatteDataOut.Empty(GarbageMattes.Num())
273 Объявляет — FMrcGarbageMatteSaveData GarbageMatteData;
274 Перебор — for (const UPrimitiveComponent* GarbageMatte : GarbageMattes)
276   Записывает в GarbageMatteData.Transform значение GarbageMatte->GetRelativeTransform()
277   Вызывает GarbageMatteDataOut.Add(GarbageMatteData)
```

<a id="sym-693464"></a>

## MRLatencyViewExtension_Impl::GetDesiredDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 18 · prototype

```
uint32 MRLatencyViewExtension_Impl::GetDesiredDelay(TWeakObjectPtr<UMixedRealityCaptureComponent> Target)
```

[Разбор связанной реализации](symbols-0694.md#sym-693466)

<a id="sym-693465"></a>

## MRLatencyViewExtension_Impl::GetPairedTracker

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 19 · prototype

```
UMotionControllerComponent * MRLatencyViewExtension_Impl::GetPairedTracker(TWeakObjectPtr<UMixedRealityCaptureComponent> Target)
```

[Разбор связанной реализации](symbols-0694.md#sym-693467)

<a id="sym-693466"></a>

## MRLatencyViewExtension_Impl::GetDesiredDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 23 · function

```
uint32 MRLatencyViewExtension_Impl::GetDesiredDelay(TWeakObjectPtr<UMixedRealityCaptureComponent> Target)
```

AST · строки 23–31

```
25 Объявляет — uint32 DesiredDelay = CVarMotionCaptureLatencyOverride.GetValueOnGameThread();
26 Если (DesiredDelay <= 0 && Target.IsValid())
28   Записывает в DesiredDelay значение Target->GetTrackingDelay()
30 Возвращает DesiredDelay
```

<a id="sym-693467"></a>

## MRLatencyViewExtension_Impl::GetPairedTracker

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 33 · function

```
UMotionControllerComponent * MRLatencyViewExtension_Impl::GetPairedTracker(TWeakObjectPtr<UMixedRealityCaptureComponent> Target)
```

AST · строки 33–41

```
35 Объявляет — UMotionControllerComponent* PairedTracker = nullptr;
36 Если (Target.IsValid())
38   Записывает в PairedTracker значение Cast<UMotionControllerComponent>(Target->GetAttachParent())
40 Возвращает PairedTracker
```

<a id="sym-693468"></a>

## FMrcLatencyViewExtension::FMrcLatencyViewExtension

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 47 · function

```
FMrcLatencyViewExtension::FMrcLatencyViewExtension(const FAutoRegister & AutoRegister,UMixedRealityCaptureComponent * InOwner)
```

AST · строки 47–51

```
48 Инициализирует — : FMotionDelayClient(AutoRegister) , Owner(InOwner) , CachedRenderDelay(0)
51 Пустое тело функции.
```

<a id="sym-693469"></a>

## FMrcLatencyViewExtension::SetupPreCapture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 54 · function

```
bool FMrcLatencyViewExtension::SetupPreCapture(FSceneInterface * Scene)
```

AST · строки 54–96

```
56 Объявляет — const bool bSimulateLatency = (CachedRenderDelay > 0);
57 Если (bSimulateLatency)
59   Если (Owner.IsValid())
61     Записывает в CachedOwnerTransform значение Owner->GetComponentToWorld()
62     Если (UMotionControllerComponent* PairedTracker = MRLatencyViewExtension_Impl::GetPairedTracker(Owner))
64       Объявляет — FTransform OriginTransform = FTransform::Identity;
65       Если (USceneComponent* VROrigin = PairedTracker->GetAttachParent())
67         Записывает в OriginTransform значение VROrigin->GetComponentToWorld()
70       Объявляет — FTransform DelayTransform;
71       Если (FindDelayTransform(PairedTracker, CachedRenderDelay, DelayTransform))
73         Объявляет — const FTransform RelativeTransform = Owner->GetRelativeTransform();
80         Объявляет — const FTransform NewComponentToWorldTransform = RelativeTransform * DelayTransform * OriginTransform;
82         Вызывает Owner->SetComponentToWorld(NewComponentToWorldTransform)
87   Объявляет — TSharedPtr<FMrcLatencyViewExtension, ESPMode::ThreadSafe> ThisPtr = SharedThis(this);
88   Вызывает ENQUEUE_RENDER_COMMAND(PreMRCaptureCommand)( [ThisPtr, Scene](FRHICommandListImmediate& /*RHICmdList*/) { ThisPtr->Apply_RenderThread(Scene); } )
95 Возвращает bSimulateLatency
```

<a id="sym-693470"></a>

## FMrcLatencyViewExtension::SetupPreCapture::__anon0c541ed20102

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 90 · function

```
FMrcLatencyViewExtension::SetupPreCapture::__anon0c541ed20102(FRHICommandListImmediate& )
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [ThisPtr, Scene]
91 Вызывает ThisPtr->Apply_RenderThread(Scene)
```

<a id="sym-693471"></a>

## FMrcLatencyViewExtension::SetupPostCapture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 99 · function

```
void FMrcLatencyViewExtension::SetupPostCapture(FSceneInterface * Scene)
```

AST · строки 99–117

```
101 Объявляет — const bool bPreCommandEnqueued = (CachedRenderDelay > 0);
102 Если (bPreCommandEnqueued)
104   Объявляет — TSharedPtr<FMrcLatencyViewExtension, ESPMode::ThreadSafe> ThisPtr = SharedThis(this);
105   Вызывает ENQUEUE_RENDER_COMMAND(PostMRCaptureCommand)( [ThisPtr, Scene](FRHICommandListImmediate& /*RHICmdList*/) { ThisPtr->Restore_RenderThread(Scene); } )
112   Если (Owner.IsValid())
114     Вызывает Owner->SetComponentToWorld(CachedOwnerTransform)
```

<a id="sym-693472"></a>

## FMrcLatencyViewExtension::SetupPostCapture::__anon0c541ed20202

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 107 · function

```
FMrcLatencyViewExtension::SetupPostCapture::__anon0c541ed20202(FRHICommandListImmediate& )
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [ThisPtr, Scene]
108 Вызывает ThisPtr->Restore_RenderThread(Scene)
```

<a id="sym-693473"></a>

## FMrcLatencyViewExtension::GetDesiredDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 120 · function

```
uint32 FMrcLatencyViewExtension::GetDesiredDelay() const
```

AST · строки 120–128

```
122 Объявляет — uint32 DesiredDelay = MRLatencyViewExtension_Impl::CVarMotionCaptureLatencyOverride.GetValueOnGameThread();
123 Если (DesiredDelay <= 0 && Owner.IsValid())
125   Записывает в DesiredDelay значение Owner->GetTrackingDelay()
127 Возвращает DesiredDelay
```

<a id="sym-693474"></a>

## FMrcLatencyViewExtension::GetExemptTargets

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 130 · function

```
void FMrcLatencyViewExtension::GetExemptTargets(TArray<USceneComponent * > & ExemptTargets) const
```

AST · строки 130–136

```
131 Пустое тело функции.
```

<a id="sym-693475"></a>

## FMrcLatencyViewExtension::BeginRenderViewFamily

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 139 · function

```
void FMrcLatencyViewExtension::BeginRenderViewFamily(FSceneViewFamily & ViewFamily)
```

AST · строки 139–143

```
141 Записывает в CachedRenderDelay значение GetDesiredDelay()
142 Вызывает FMotionDelayClient::BeginRenderViewFamily(ViewFamily)
```

<a id="sym-693476"></a>

## FMrcLatencyViewExtension::IsActiveThisFrame_Internal

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.cpp, строка 146 · function

```
bool FMrcLatencyViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 146–149

```
148 Возвращает Owner.IsValid() && Owner->IsActive() && FMotionDelayClient::IsActiveThisFrame_Internal(Context)
```

<a id="sym-693477"></a>

## FMrcLatencyViewExtension::FMrcLatencyViewExtension

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 17 · prototype

```
FMrcLatencyViewExtension::FMrcLatencyViewExtension(const FAutoRegister & AutoRegister,UMixedRealityCaptureComponent * Owner)
```

[Разбор связанной реализации](symbols-0694.md#sym-693468)

<a id="sym-693478"></a>

## FMrcLatencyViewExtension::~FMrcLatencyViewExtension

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 18 · function

```
FMrcLatencyViewExtension::~FMrcLatencyViewExtension()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-693479"></a>

## FMrcLatencyViewExtension::SetupPreCapture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 20 · prototype

```
bool FMrcLatencyViewExtension::SetupPreCapture(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0694.md#sym-693469)

<a id="sym-693480"></a>

## FMrcLatencyViewExtension::SetupPostCapture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 21 · prototype

```
void FMrcLatencyViewExtension::SetupPostCapture(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0694.md#sym-693471)

<a id="sym-693481"></a>

## FMrcLatencyViewExtension::GetDesiredDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 25 · prototype

```
uint32 FMrcLatencyViewExtension::GetDesiredDelay() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693473)

Комментарий исходника

```
FMotionDelayClient interface
```

<a id="sym-693482"></a>

## FMrcLatencyViewExtension::GetExemptTargets

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 26 · prototype

```
void FMrcLatencyViewExtension::GetExemptTargets(TArray<USceneComponent * > & ExemptTargets) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693474)

<a id="sym-693483"></a>

## FMrcLatencyViewExtension::BeginRenderViewFamily

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 30 · prototype

```
void FMrcLatencyViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0694.md#sym-693475)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-693484"></a>

## FMrcLatencyViewExtension::IsActiveThisFrame_Internal

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcLatencyViewExtension.h, строка 31 · prototype

```
bool FMrcLatencyViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693476)

<a id="sym-693485"></a>

## UMixedRealityCaptureBillboard::UMixedRealityCaptureBillboard

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 14 · function

```
UMixedRealityCaptureBillboard::UMixedRealityCaptureBillboard(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–24

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в PrimaryComponentTick.bCanEverTick значение true
18 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
20 Если (AActor* Owner = GetOwner())
22   Вызывает AddTickPrerequisiteActor(Owner)
```

<a id="sym-693486"></a>

## UMixedRealityCaptureBillboard::TickComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 27 · function

```
void UMixedRealityCaptureBillboard::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 27–62

```
29 Объявляет — FVector ViewOffset = FVector::ForwardVector * (GNearClippingPlane + FMath::Max(0.01f, DepthOffset));
30 Если (GEngine->XRSystem.IsValid())
32   Объявляет — IIdentifiableXRDevice* HMDDevice = GEngine->XRSystem->GetXRCamera().Get();
33   Если (HMDDevice != nullptr)
35     Объявляет — FVector HMDPos;
36     Объявляет — FRotator HMDRot;
38     Объявляет — bool bHasTracking = false, bHasPositionalTracking = false;
39     Вызывает UHeadMountedDisplayFunctionLibrary::GetDeviceWorldPose(/*WorldContext =*/this, HMDDevice, /*[out]*/bHasTracking, /*[out]*/HMDRot, /*[out]*/bHasPositionalTracking, /*[out]*/HMDPos)
41     Если (bHasPositionalTracking)
44       Объявляет — USceneComponent* MRViewComponent = GetAttachParent();
45       Если (ensure(MRViewComponent))
47         Объявляет — const FVector ViewWorldPos = MRViewComponent->GetComponentLocation();
48         Объявляет — const FVector ViewToHMD = (HMDPos - ViewWorldPos);
49         Объявляет — const FVector ViewFacingDir = MRViewComponent->GetForwardVector();
51         Объявляет — const float HMDDepth = (/*DotProduct: */ViewFacingDir | ViewToHMD) + DepthOffset;
52         Если (HMDDepth > GNearClippingPlane)
54           Записывает в ViewOffset значение FVector::ForwardVector * HMDDepth
61 Вызывает SetRelativeLocationAndRotation(ViewOffset, FRotator::ZeroRotator)
```

<a id="sym-693487"></a>

## UMixedRealityCaptureBillboard::EnableHMDDepthTracking

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 65 · function

```
void UMixedRealityCaptureBillboard::EnableHMDDepthTracking(bool bEnable)
```

AST · строки 65–72

```
67 Вызывает SetComponentTickEnabled(bEnable)
68 Если (!bEnable)
70   Вызывает SetRelativeLocation( FVector::ForwardVector * (GNearClippingPlane + FMath::Max(0.01f, DepthOffset)) )
```

<a id="sym-693488"></a>

## AMrcProjectionActor::AMrcProjectionActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 78 · function

```
AMrcProjectionActor::AMrcProjectionActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 78–116

```
79 Инициализирует — : Super(ObjectInitializer)
81 Записывает в PrimaryActorTick.bCanEverTick значение true
82 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
84 Объявляет — const UMrcFrameworkSettings* MrcSettings = GetDefault<UMrcFrameworkSettings>();
86 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UMaterial> DefaultMaterial; float DefaultAspectRatio; FConstructorStatics(const UMrcFrameworkSettings* InMrcSettings) : DefaultMaterial(*InMrcSettings->DefaultVideoProcessingMat.ToString()) , DefaultAspectRatio(16.f / 9.f) {} }
96 Объявляет — static FConstructorStatics ConstructorStatics(MrcSettings);
98 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneRoot"))
100 Объявляет — UWorld* MyWorld = GetWorld();
101 Записывает в ProjectionComponent значение CreateDefaultSubobject<UMixedRealityCaptureBillboard>(TEXT("MRC_ProjectionMesh"))
102 Вызывает ProjectionComponent->SetupAttachment(RootComponent)
103 Вызывает ProjectionComponent->AddElement(ConstructorStatics.DefaultMaterial.Object, /*DistanceToOpacityCurve =*/nullptr, /*bSizeIsInScreenSpace =*/true, /*BaseSizeX =*/1.0f, /*BaseSizeY=*/ConstructorStatics.DefaultAspectRatio, /*DistanceToSizeCurve =*/nullptr)
109 Записывает в ProjectionComponent->CastShadow значение false
110 Вызывает ProjectionComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
113 Записывает в ProjectionComponent->bOnlyOwnerSee значение MyWorld && MyWorld->IsGameWorld()
114 Вызывает ProjectionComponent->EnableHMDDepthTracking(true)
115 Вызывает ProjectionComponent->SetRelativeLocation(FVector::ForwardVector * (GNearClippingPlane + 0.01f))
```

<a id="sym-693489"></a>

## AMrcProjectionActor::AMrcProjectionActor::FConstructorStatics::FConstructorStatics

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 91 · function

```
AMrcProjectionActor::AMrcProjectionActor::FConstructorStatics::FConstructorStatics(const UMrcFrameworkSettings * InMrcSettings)
```

AST · строки 91–94

```
92 Инициализирует — : DefaultMaterial(*InMrcSettings->DefaultVideoProcessingMat.ToString()) , DefaultAspectRatio(16.f / 9.f)
94 Пустое тело функции.
```

<a id="sym-693490"></a>

## AMrcProjectionActor::BeginPlay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 119 · function

```
void AMrcProjectionActor::BeginPlay()
```

AST · строки 119–136

```
121 Вызывает Super::BeginPlay()
123 Объявляет — UWorld* MyWorld = GetWorld();
124 Цикл — for (FConstPlayerControllerIterator PlayerIt = MyWorld->GetPlayerControllerIterator(); PlayerIt; ++PlayerIt)
126   Если (APlayerController* PlayerController = PlayerIt->Get())
128     Вызывает PlayerController->HiddenPrimitiveComponents.AddUnique(ProjectionComponent)
132 Если (ProjectionComponent)
134   Вызывает ProjectionComponent->SetRelativeLocation(FVector::ForwardVector * (GNearClippingPlane + 0.01f))
```

<a id="sym-693491"></a>

## AMrcProjectionActor::Tick

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 139 · function

```
void AMrcProjectionActor::Tick(float DeltaSeconds)
```

Передаёт управление Super::Tick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-693492"></a>

## AMrcProjectionActor::SetProjectionMaterial

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 145 · function

```
void AMrcProjectionActor::SetProjectionMaterial(UMaterialInterface * VidProcessingMat)
```

Передаёт управление ProjectionComponent->SetMaterial с аргументами /*ElementIndex =*/0, VidProcessingMat. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ProjectionComponent->SetMaterial(/*ElementIndex =*/0, VidProcessingMat)
```

<a id="sym-693493"></a>

## AMrcProjectionActor::SetProjectionAspectRatio

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.cpp, строка 151 · function

```
void AMrcProjectionActor::SetProjectionAspectRatio(const float NewAspectRatio)
```

AST · строки 151–159

```
153 Объявляет — FMaterialSpriteElement& Sprite = ProjectionComponent->Elements[0];
154 Если (Sprite.BaseSizeY != NewAspectRatio)
156   Записывает в Sprite.BaseSizeY значение NewAspectRatio
157   Вызывает ProjectionComponent->MarkRenderStateDirty()
```

<a id="sym-693494"></a>

## UMixedRealityCaptureBillboard::TickComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 18 · prototype

```
void UMixedRealityCaptureBillboard::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693486)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-693495"></a>

## UMixedRealityCaptureBillboard::GetHiddenEditorViews

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 23 · function

```
uint64 UMixedRealityCaptureBillboard::GetHiddenEditorViews() const
```

AST · строки 23–28

```
27 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-693496"></a>

## UMixedRealityCaptureBillboard::EnableHMDDepthTracking

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 35 · prototype

```
void UMixedRealityCaptureBillboard::EnableHMDDepthTracking(bool bEnable=true)
```

[Разбор связанной реализации](symbols-0694.md#sym-693487)

<a id="sym-693497"></a>

## AMrcProjectionActor::BeginPlay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 51 · prototype

```
void AMrcProjectionActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0694.md#sym-693490)

Комментарий исходника

```
~ AActor interface
```

<a id="sym-693498"></a>

## AMrcProjectionActor::Tick

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 52 · prototype

```
void AMrcProjectionActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0694.md#sym-693491)

<a id="sym-693499"></a>

## AMrcProjectionActor::SetProjectionMaterial

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 55 · prototype

```
void AMrcProjectionActor::SetProjectionMaterial(UMaterialInterface * VidProcessingMat)
```

[Разбор связанной реализации](symbols-0694.md#sym-693492)

<a id="sym-693500"></a>

## AMrcProjectionActor::SetProjectionAspectRatio

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcProjectionBillboard.h, строка 56 · prototype

```
void AMrcProjectionActor::SetProjectionAspectRatio(const float NewAspectRatio)
```

[Разбор связанной реализации](symbols-0694.md#sym-693493)

<a id="sym-693501"></a>

## MrcUtilLibrary_Impl::IsActorOwnedByPlayer

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 19 · prototype

```
bool MrcUtilLibrary_Impl::IsActorOwnedByPlayer(AActor * ActorInst,ULocalPlayer * Player)
```

[Разбор связанной реализации](symbols-0694.md#sym-693503)

<a id="sym-693502"></a>

## MrcUtilLibrary_Impl::GetMixedRealityCaptureActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 20 · prototype

```
AMixedRealityCaptureActor * MrcUtilLibrary_Impl::GetMixedRealityCaptureActor()
```

[Разбор связанной реализации](symbols-0694.md#sym-693504)

<a id="sym-693503"></a>

## MrcUtilLibrary_Impl::IsActorOwnedByPlayer

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 23 · function

```
bool MrcUtilLibrary_Impl::IsActorOwnedByPlayer(AActor * ActorInst,ULocalPlayer * Player)
```

AST · строки 23–54

```
25 Объявляет — bool bIsOwned = false;
26 Если (ActorInst)
28   Если (UWorld* ActorWorld = ActorInst->GetWorld())
30     Объявляет — APlayerController* Controller = Player->GetPlayerController(ActorWorld);
31     Если (Controller && ActorInst->IsOwnedBy(Controller))
33       Записывает в bIsOwned значение true
35     Иначе
35       Если (Controller)
37         Объявляет — APawn* PlayerPawn = Controller->GetPawnOrSpectator();
38         Если (PlayerPawn && ActorInst->IsOwnedBy(PlayerPawn))
40           Записывает в bIsOwned значение true
42         Иначе
42           Если (USceneComponent* ActorRoot = ActorInst->GetRootComponent())
44             Объявляет — USceneComponent* AttachParent = ActorRoot->GetAttachParent();
45             Если (AttachParent)
47               Записывает в bIsOwned значение IsActorOwnedByPlayer(AttachParent->GetOwner(), Player)
53 Возвращает bIsOwned
```

<a id="sym-693504"></a>

## MrcUtilLibrary_Impl::GetMixedRealityCaptureActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 56 · function

```
AMixedRealityCaptureActor * MrcUtilLibrary_Impl::GetMixedRealityCaptureActor()
```

AST · строки 56–60

```
58 Объявляет — IMrcFrameworkModule* FrameworkModule = static_cast<IMrcFrameworkModule*>(FModuleManager::Get().LoadModule(TEXT("MixedRealityCaptureFramework")));
59 Возвращает FrameworkModule ? FrameworkModule->GetMixedRealityCaptureActor() : nullptr
```

<a id="sym-693505"></a>

## UMrcUtilLibrary::UMrcUtilLibrary

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 65 · function

```
UMrcUtilLibrary::UMrcUtilLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 65–68

```
66 Инициализирует — : Super(ObjectInitializer)
67 Пустое тело функции.
```

<a id="sym-693506"></a>

## UMrcUtilLibrary::IsMixedRealityCaptureBroadcasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 70 · function

```
bool UMrcUtilLibrary::IsMixedRealityCaptureBroadcasting()
```

AST · строки 70–74

```
72 Объявляет — AMixedRealityCaptureActor* const CaptureActor = MrcUtilLibrary_Impl::GetMixedRealityCaptureActor();
73 Возвращает CaptureActor ? CaptureActor->IsBroadcasting() : false
```

<a id="sym-693507"></a>

## UMrcUtilLibrary::SetMixedRealityCaptureBroadcasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 76 · function

```
void UMrcUtilLibrary::SetMixedRealityCaptureBroadcasting(bool bEnable)
```

AST · строки 76–83

```
78 Объявляет — AMixedRealityCaptureActor* const CaptureActor = MrcUtilLibrary_Impl::GetMixedRealityCaptureActor();
79 Если (CaptureActor)
81   Вызывает CaptureActor->SetAutoBroadcast(bEnable)
```

<a id="sym-693508"></a>

## UMrcUtilLibrary::GetMixedRealityCaptureTexture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 85 · function

```
UTexture * UMrcUtilLibrary::GetMixedRealityCaptureTexture()
```

AST · строки 85–89

```
87 Объявляет — AMixedRealityCaptureActor* const CaptureActor = MrcUtilLibrary_Impl::GetMixedRealityCaptureActor();
88 Возвращает CaptureActor ? CaptureActor->GetCaptureTexture() : nullptr
```

<a id="sym-693509"></a>

## UMrcUtilLibrary::FindAssociatedPlayerPawn

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 91 · function

```
APawn * UMrcUtilLibrary::FindAssociatedPlayerPawn(AActor * ActorInst)
```

AST · строки 91–108

```
93 Объявляет — APawn* PlayerPawn = nullptr;
95 Если (UWorld* TargetWorld = ActorInst->GetWorld())
97   Объявляет — const TArray<ULocalPlayer*>& LocalPlayers = GEngine->GetGamePlayers(TargetWorld);
98   Перебор — for (ULocalPlayer* Player : LocalPlayers)
100     Если (MrcUtilLibrary_Impl::IsActorOwnedByPlayer(ActorInst, Player))
102       Записывает в PlayerPawn значение Player->GetPlayerController(TargetWorld)->GetPawnOrSpectator()
103       Выходит из ближайшего цикла или switch — break;
107 Возвращает PlayerPawn
```

<a id="sym-693510"></a>

## UMrcUtilLibrary::FindAssociatedHMDRoot

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 110 · function

```
USceneComponent * UMrcUtilLibrary::FindAssociatedHMDRoot(AActor * ActorInst)
```

AST · строки 110–114

```
112 Объявляет — APawn* PlayerPawn = FindAssociatedPlayerPawn(ActorInst);
113 Возвращает UMrcUtilLibrary::GetHMDRootComponent(PlayerPawn)
```

<a id="sym-693511"></a>

## UMrcUtilLibrary::GetHMDRootComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 116 · function

```
USceneComponent * UMrcUtilLibrary::GetHMDRootComponent(const UObject * WorldContextObject,int32 PlayerIndex)
```

AST · строки 116–120

```
118 Объявляет — const APawn* PlayerPawn = UGameplayStatics::GetPlayerPawn(WorldContextObject, PlayerIndex);
119 Возвращает UMrcUtilLibrary::GetHMDRootComponent(PlayerPawn)
```

<a id="sym-693512"></a>

## UMrcUtilLibrary::GetHMDRootComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 122 · function

```
USceneComponent * UMrcUtilLibrary::GetHMDRootComponent(const APawn * PlayerPawn)
```

AST · строки 122–130

```
124 Объявляет — USceneComponent* VROrigin = nullptr;
125 Если (UCameraComponent* HMDCamera = UMrcUtilLibrary::GetHMDCameraComponent(PlayerPawn))
127   Записывает в VROrigin значение HMDCamera->GetAttachParent()
129 Возвращает VROrigin
```

<a id="sym-693513"></a>

## UMrcUtilLibrary::GetHMDCameraComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcUtilLibrary.cpp, строка 132 · function

```
UCameraComponent * UMrcUtilLibrary::GetHMDCameraComponent(const APawn * PlayerPawn)
```

AST · строки 132–154

```
134 Объявляет — UCameraComponent* HMDCam = nullptr;
135 Если (PlayerPawn)
137   Перебор — for (UActorComponent* Component : PlayerPawn->GetComponents())
139     Если (UCameraComponent* Camera = Cast<UCameraComponent>(Component))
141       Если (Camera->bLockToHmd)
143         Записывает в HMDCam значение Camera
144         Выходит из ближайшего цикла или switch — break;
146       Иначе
146         Если (HMDCam == nullptr)
148           Записывает в HMDCam значение Camera
153 Возвращает HMDCam
```

<a id="sym-693514"></a>

## FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 16 · function

```
FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex()
```

AST · строки 16–19

```
17 Инициализирует — : StreamIndex(0) , FormatIndex(0)
19 Пустое тело функции.
```

<a id="sym-693515"></a>

## FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 21 · function

```
FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex(UMediaPlayer * MediaPlayer)
```

Границы Ctags · строки 21–31

```
25 Если (MediaPlayer != nullptr)
27   Записывает в DeviceURL значение MediaPlayer->GetUrl()
28   Записывает в StreamIndex значение MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video)
29   Записывает в FormatIndex значение MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, StreamIndex)
```

<a id="sym-693516"></a>

## FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 33 · function

```
FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex(FMediaCaptureDeviceInfo & DeviceInfo)
```

AST · строки 33–37

```
34 Инициализирует — : DeviceURL(DeviceInfo.Url) , StreamIndex(0) , FormatIndex(0)
37 Пустое тело функции.
```

<a id="sym-693517"></a>

## FMrcVideoCaptureFeedIndex::IsSet

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 39 · function

```
bool FMrcVideoCaptureFeedIndex::IsSet(UMediaPlayer * MediaPlayer) const
```

AST · строки 39–43

```
41 Возвращает MediaPlayer && (MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video) == StreamIndex) && (MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, StreamIndex) == FormatIndex) && MediaPlayer->GetUrl() == DeviceURL
```

<a id="sym-693518"></a>

## FMrcVideoCaptureFeedIndex::IsDeviceUrlValid

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 45 · function

```
bool FMrcVideoCaptureFeedIndex::IsDeviceUrlValid() const
```

AST · строки 45–61

```
47 Если (!DeviceURL.IsEmpty())
49   Объявляет — TArray<FMediaCaptureDeviceInfo> ActiveDevices;
50   Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(ActiveDevices)
52   Перебор — for (const FMediaCaptureDeviceInfo& ConnectedDevice : ActiveDevices)
54     Если (ConnectedDevice.Url == DeviceURL)
56       Возвращает true
60 Возвращает false
```

<a id="sym-693519"></a>

## FMrcVideoCaptureUtils::EnumerateAvailableFeeds

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 66 · function

```
TArray<FMrcVideoCaptureFeedIndex> FMrcVideoCaptureUtils::EnumerateAvailableFeeds(UMediaPlayer * MediaPlayer)
```

AST · строки 66–91

```
68 Объявляет — TArray<FMrcVideoCaptureFeedIndex> AvailableFormats;
69 Если (MediaPlayer != nullptr && !MediaPlayer->GetUrl().IsEmpty())
71   Объявляет — const int32 NumTracks = MediaPlayer->GetNumTracks(EMediaPlayerTrack::Video);
72   Цикл — for (int32 Track = 0; Track < NumTracks; ++Track)
74     Объявляет — const int32 FormatCount = MediaPlayer->GetNumTrackFormats(EMediaPlayerTrack::Video, Track);
76     Объявляет — int32 BlockIndex = AvailableFormats.AddDefaulted(FormatCount);
77     Цикл — for (int32 FormatIndex = 0; FormatIndex < FormatCount; ++FormatIndex)
79       Объявляет — FMrcVideoCaptureFeedIndex& Format = AvailableFormats[BlockIndex + FormatIndex];
80       Записывает в Format.DeviceURL значение MediaPlayer->GetUrl()
81       Записывает в Format.StreamIndex значение Track
82       Записывает в Format.FormatIndex значение FormatIndex
86 Иначе
88   Вызывает UE_LOGF(LogMixedRealityCapture, Warning, "Invalid media player for query - a valid, open capture feed is required for this query.")
90 Возвращает AvailableFormats
```

<a id="sym-693520"></a>

## FMrcVideoCaptureUtils::FeedSortPredicate

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 93 · function

```
bool FMrcVideoCaptureUtils::FeedSortPredicate(UMediaPlayer * MediaPlayer,const FMrcVideoCaptureFeedIndex & A,const FMrcVideoCaptureFeedIndex & B,const float PrioritizedAspectRatio,const int32 PrioritizedResolution,const FString & PreferedFormat)
```

AST · строки 93–174

```
96 Если (!PreferedFormat.IsEmpty())
98   Объявляет — const FString A_Format = MediaPlayer->GetVideoTrackType(A.StreamIndex, A.FormatIndex);
99   Объявляет — const bool bAMatchesFormat = (A_Format == PreferedFormat);
100   Объявляет — const FString B_Format = MediaPlayer->GetVideoTrackType(B.StreamIndex, B.FormatIndex);
101   Объявляет — const bool bBMatchesFormat = (B_Format == PreferedFormat);
103   Если (bAMatchesFormat != bBMatchesFormat)
105     Возвращает bAMatchesFormat
109 Объявляет — const float A_AspectRatio = MediaPlayer->GetVideoTrackAspectRatio(A.StreamIndex, A.FormatIndex);
110 Объявляет — const bool bAMatchesAspect = FMath::IsNearlyEqual(A_AspectRatio, PrioritizedAspectRatio);
111 Объявляет — const float B_AspectRatio = MediaPlayer->GetVideoTrackAspectRatio(B.StreamIndex, B.FormatIndex);
112 Объявляет — const bool bBMatchesAspect = FMath::IsNearlyEqual(B_AspectRatio, PrioritizedAspectRatio);
115 Если (bAMatchesAspect != bBMatchesAspect)
117   Возвращает bAMatchesAspect
120 Объявляет — const FIntPoint A_Dim = MediaPlayer->GetVideoTrackDimensions(A.StreamIndex, A.FormatIndex);
121 Объявляет — const bool bAMatchesRes = (A_Dim.Y >= PrioritizedResolution);
122 Объявляет — const bool bAMatchesResExact = A_Dim.Y == PrioritizedResolution;
123 Объявляет — const FIntPoint B_Dim = MediaPlayer->GetVideoTrackDimensions(B.StreamIndex, B.FormatIndex);
124 Объявляет — const bool bBMatchesRes = (B_Dim.Y >= PrioritizedResolution);
125 Объявляет — const bool bBMatchesResExact = B_Dim.Y == PrioritizedResolution;
128 Если (bAMatchesRes != bBMatchesRes)
130   Возвращает bAMatchesRes
132 Иначе
132   Если (!bAMatchesRes)
134     Объявляет — const int32 A_ScreenArea = A_Dim.X * A_Dim.Y;
135     Объявляет — const int32 B_ScreenArea = B_Dim.X * B_Dim.Y;
137     Возвращает A_ScreenArea > B_ScreenArea
139   Иначе
139     Если ((bAMatchesResExact || bBMatchesResExact) && (A_Dim.Y != B_Dim.Y))
141       Возвращает bAMatchesResExact
144 Объявляет — const TRange<float> A_FrameRateRange = MediaPlayer->GetVideoTrackFrameRates(A.StreamIndex, A.FormatIndex);
145 Объявляет — float A_FrameRate = MediaPlayer->GetVideoTrackFrameRate(A.StreamIndex, A.FormatIndex);
146 Если (!A_FrameRateRange.IsDegenerate() || A_FrameRateRange.GetLowerBoundValue() != A_FrameRate)
148   Записывает в A_FrameRate значение A_FrameRateRange.GetUpperBoundValue()
151 Объявляет — const TRange<float> B_FrameRateRange = MediaPlayer->GetVideoTrackFrameRates(B.StreamIndex, B.FormatIndex);
152 Объявляет — float B_FrameRate = MediaPlayer->GetVideoTrackFrameRate(B.StreamIndex, B.FormatIndex);
153 Если (!B_FrameRateRange.IsDegenerate() || B_FrameRateRange.GetLowerBoundValue() != B_FrameRate)
155   Записывает в B_FrameRate значение B_FrameRateRange.GetUpperBoundValue()
159 Если (A_FrameRate != B_FrameRate)
161   Возвращает A_FrameRate > B_FrameRate
163 Если (A_FrameRateRange.GetLowerBoundValue() != B_FrameRateRange.GetLowerBoundValue())
165   Возвращает A_FrameRateRange.GetLowerBoundValue() > B_FrameRateRange.GetLowerBoundValue()
169 Если (A.StreamIndex != B.StreamIndex)
171   Возвращает A.StreamIndex > B.StreamIndex
173 Возвращает A.FormatIndex < B.FormatIndex
```

<a id="sym-693521"></a>

## FindPreferedCaptureFeed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 176 · function

```
FMrcVideoCaptureFeedIndex FindPreferedCaptureFeed(UMediaPlayer * MediaPlayer)
```

AST · строки 176–201

```
178 Объявляет — FMrcVideoCaptureFeedIndex BestCaptureFeed;
180 Объявляет — TArray<FMrcVideoCaptureFeedIndex> FeedList = FMrcVideoCaptureUtils::EnumerateAvailableFeeds(MediaPlayer);
181 Если (FeedList.Num() > 0)
183   Объявляет — const TCHAR* MrcSettingsTag = TEXT("/Script/MixedRealityCaptureFramework.MixedRealityFrameworkSettings");
185   Объявляет — FString DesiredFormat;
186   Вызывает GConfig->GetString(MrcSettingsTag, TEXT("DesiredCaptureFormat"), DesiredFormat, GEngineIni)
187   Объявляет — float DesiredAspectRatio = 16.f / 9.f;
188   Вызывает GConfig->GetFloat(MrcSettingsTag, TEXT("DesiredCaptureAspectRatio"), DesiredAspectRatio, GEngineIni)
189   Объявляет — int32 DesiredResolution = 1080;
190   Вызывает GConfig->GetInt(MrcSettingsTag, TEXT("DesiredCaptureResolution"), DesiredResolution, GEngineIni)
192   Вызывает FeedList.Sort([MediaPlayer, DesiredFormat, DesiredAspectRatio, DesiredResolution](const FMrcVideoCaptureFeedIndex& A, const FMrcVideoCaptureFeedIndex& B)->bool { return FMrcVideoCaptureUtils::FeedSortPredicate(MediaPlayer, A, B, DesiredAspectRatio, DesiredResolution, DesiredFormat); })
197   Записывает в BestCaptureFeed значение FeedList[0]
200 Возвращает BestCaptureFeed
```

<a id="sym-693522"></a>

## FindPreferedCaptureFeed::__anoncc70c7e50102

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 193 · function

```
bool FindPreferedCaptureFeed::__anoncc70c7e50102(const FMrcVideoCaptureFeedIndex& A, const FMrcVideoCaptureFeedIndex& B)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [MediaPlayer, DesiredFormat, DesiredAspectRatio, DesiredResolution]
194 Возвращает FMrcVideoCaptureUtils::FeedSortPredicate(MediaPlayer, A, B, DesiredAspectRatio, DesiredResolution, DesiredFormat)
```

<a id="sym-693523"></a>

## FLatentPlayMrcCaptureFeedAction::Create

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 209 · prototype

```
TSharedRef<FLatentPlayMrcCaptureFeedAction> FLatentPlayMrcCaptureFeedAction::Create(UAsyncTask_OpenMrcVidCaptureFeedBase * Owner)
```

[Разбор связанной реализации](symbols-0694.md#sym-693534)

<a id="sym-693524"></a>

## FLatentPlayMrcCaptureFeedAction::FindActiveAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 210 · prototype

```
TSharedPtr<FLatentPlayMrcCaptureFeedAction> FLatentPlayMrcCaptureFeedAction::FindActiveAction(UMediaPlayer * MediaPlayer)
```

[Разбор связанной реализации](symbols-0694.md#sym-693535)

<a id="sym-693525"></a>

## FLatentPlayMrcCaptureFeedAction::FreeAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 211 · prototype

```
void FLatentPlayMrcCaptureFeedAction::FreeAction(UMediaPlayer * MediaPlayer)
```

[Разбор связанной реализации](symbols-0694.md#sym-693536)

<a id="sym-693526"></a>

## FLatentPlayMrcCaptureFeedAction::~FLatentPlayMrcCaptureFeedAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 213 · prototype

```
FLatentPlayMrcCaptureFeedAction::~FLatentPlayMrcCaptureFeedAction()
```

[Разбор связанной реализации](symbols-0694.md#sym-693538)

<a id="sym-693527"></a>

## FLatentPlayMrcCaptureFeedAction::GetOwner

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 214 · function

```
UAsyncTask_OpenMrcVidCaptureFeedBase * FLatentPlayMrcCaptureFeedAction::GetOwner() const
```

AST · строки 214–214

```
214 Возвращает Owner
```

<a id="sym-693528"></a>

## FLatentPlayMrcCaptureFeedAction::IsTickable

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 219 · prototype

```
bool FLatentPlayMrcCaptureFeedAction::IsTickable() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693539)

<a id="sym-693529"></a>

## FLatentPlayMrcCaptureFeedAction::Tick

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 220 · prototype

```
void FLatentPlayMrcCaptureFeedAction::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0694.md#sym-693540)

<a id="sym-693530"></a>

## FLatentPlayMrcCaptureFeedAction::GetStatId

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 221 · prototype

```
TStatId FLatentPlayMrcCaptureFeedAction::GetStatId() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693541)

<a id="sym-693531"></a>

## FLatentPlayMrcCaptureFeedAction::FLatentPlayMrcCaptureFeedAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 224 · prototype

```
FLatentPlayMrcCaptureFeedAction::FLatentPlayMrcCaptureFeedAction(UAsyncTask_OpenMrcVidCaptureFeedBase * Owner)
```

[Разбор связанной реализации](symbols-0694.md#sym-693537)

<a id="sym-693532"></a>

## FLatentPlayMrcCaptureFeedAction::HandleMediaPlayerMediaEvent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 226 · prototype

```
void FLatentPlayMrcCaptureFeedAction::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0694.md#sym-693542)

<a id="sym-693533"></a>

## FLatentPlayMrcCaptureFeedAction::Destroy

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 227 · prototype

```
void FLatentPlayMrcCaptureFeedAction::Destroy()
```

[Разбор связанной реализации](symbols-0694.md#sym-693543)

<a id="sym-693534"></a>

## FLatentPlayMrcCaptureFeedAction::Create

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 237 · function

```
TSharedRef<FLatentPlayMrcCaptureFeedAction> FLatentPlayMrcCaptureFeedAction::Create(UAsyncTask_OpenMrcVidCaptureFeedBase * InOwner)
```

AST · строки 237–255

```
239 Объявляет — UMediaPlayer* MediaPlayer = InOwner->MediaPlayer;
241 Объявляет — TSharedPtr<FLatentPlayMrcCaptureFeedAction> ExistingAction = FLatentPlayMrcCaptureFeedAction::FindActiveAction(MediaPlayer);
242 Если (ExistingAction.IsValid() && ExistingAction->GetOwner() == InOwner)
244   Возвращает ExistingAction.ToSharedRef()
246 Иначе
248   Вызывает FreeAction(MediaPlayer)
250   Объявляет — TSharedRef<FLatentPlayMrcCaptureFeedAction> NewAction = MakeShareable(new FLatentPlayMrcCaptureFeedAction(InOwner));
251   Вызывает ActiveAsyncActions.Add(MediaPlayer, NewAction)
253   Возвращает NewAction
```

<a id="sym-693535"></a>

## FLatentPlayMrcCaptureFeedAction::FindActiveAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 257 · function

```
TSharedPtr<FLatentPlayMrcCaptureFeedAction> FLatentPlayMrcCaptureFeedAction::FindActiveAction(UMediaPlayer * MediaPlayer)
```

AST · строки 257–265

```
259 Объявляет — TSharedPtr<FLatentPlayMrcCaptureFeedAction> ActiveAction;
260 Если (TSharedPtr<FLatentPlayMrcCaptureFeedAction>* ExistingAction = ActiveAsyncActions.Find(MediaPlayer))
262   Записывает в ActiveAction значение *ExistingAction
264 Возвращает ActiveAction
```

<a id="sym-693536"></a>

## FLatentPlayMrcCaptureFeedAction::FreeAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 267 · function

```
void FLatentPlayMrcCaptureFeedAction::FreeAction(UMediaPlayer * MediaPlayer)
```

AST · строки 267–277

```
269 Объявляет — TSharedPtr<FLatentPlayMrcCaptureFeedAction> ExistingAction = FLatentPlayMrcCaptureFeedAction::FindActiveAction(MediaPlayer);
270 Если (ExistingAction.IsValid())
272   Вызывает MediaPlayer->OnMediaEvent().Remove(ExistingAction->OnMediaEventBinding)
274   Вызывает ActiveAsyncActions.Remove(MediaPlayer)
275   Вызывает ExistingAction->GetOwner()->CleanUp()
```

<a id="sym-693537"></a>

## FLatentPlayMrcCaptureFeedAction::FLatentPlayMrcCaptureFeedAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 279 · function

```
FLatentPlayMrcCaptureFeedAction::FLatentPlayMrcCaptureFeedAction(UAsyncTask_OpenMrcVidCaptureFeedBase * InOwner)
```

AST · строки 279–289

```
280 Инициализирует — : Owner(InOwner)
282 Объявляет — UMediaPlayer* MediaPlayer = InOwner->MediaPlayer;
284 Если (MediaPlayer)
286   Записывает в OnMediaEventBinding значение MediaPlayer->OnMediaEvent().AddRaw(this, &FLatentPlayMrcCaptureFeedAction::HandleMediaPlayerMediaEvent)
287   Вызывает MediaPlayer->Play()
```

<a id="sym-693538"></a>

## FLatentPlayMrcCaptureFeedAction::~FLatentPlayMrcCaptureFeedAction

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 291 · function

```
FLatentPlayMrcCaptureFeedAction::~FLatentPlayMrcCaptureFeedAction()
```

AST · строки 291–298

```
293 Объявляет — UMediaPlayer* MediaPlayer = Owner->MediaPlayer;
294 Если (MediaPlayer)
296   Вызывает MediaPlayer->OnMediaEvent().Remove(OnMediaEventBinding)
```

<a id="sym-693539"></a>

## FLatentPlayMrcCaptureFeedAction::IsTickable

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 300 · function

```
bool FLatentPlayMrcCaptureFeedAction::IsTickable() const
```

AST · строки 300–303

```
302 Возвращает Owner && Owner->MediaPlayer
```

<a id="sym-693540"></a>

## FLatentPlayMrcCaptureFeedAction::Tick

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 305 · function

```
void FLatentPlayMrcCaptureFeedAction::Tick(float DeltaTime)
```

AST · строки 305–338

```
307 Объявляет — bool bFinished = (Owner == nullptr);
308 Если (!bFinished)
310   Объявляет — UMediaPlayer* MediaPlayer = Owner->MediaPlayer;
311   Записывает в bFinished значение (MediaPlayer == nullptr)
313   Если (!bFinished && (MediaPlayer->HasError() ))
315     Объявляет — FMrcVideoCaptureFeedIndex FailedFeedRef(MediaPlayer);
316     Вызывает Owner->OnFail.Broadcast(FailedFeedRef)
318     Записывает в bFinished значение true
320   Иначе
320     Если (!bFinished && MediaPlayer->IsPlaying())
322       Записывает в bFinished значение true
323       Перебор — for (UObject* BoundObj : Owner->OnFail.GetAllObjects())
325         Если (IsValid(BoundObj))
327           Записывает в bFinished значение false
328           Выходит из ближайшего цикла или switch — break;
334 Если (bFinished)
336   Вызывает Destroy()
```

<a id="sym-693541"></a>

## FLatentPlayMrcCaptureFeedAction::GetStatId

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 340 · function

```
TStatId FLatentPlayMrcCaptureFeedAction::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FLatentPlayMrcCaptureFeedAction, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FLatentPlayMrcCaptureFeedAction, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-693542"></a>

## FLatentPlayMrcCaptureFeedAction::HandleMediaPlayerMediaEvent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 345 · function

```
void FLatentPlayMrcCaptureFeedAction::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

AST · строки 345–376

```
347 Выбор ветви — switch (Event)
349   Ветка EMediaEvent::MediaOpened
351     Если (Owner && Owner->MediaPlayer)
355       Вызывает Owner->MediaPlayer->Play()
358     Выходит из ближайшего цикла или switch — break;
360   Ветка EMediaEvent::MediaOpenFailed
361   Ветка EMediaEvent::PlaybackEndReached
363     Если (Owner)
365       Объявляет — FMrcVideoCaptureFeedIndex FailedFeedRef(Owner->MediaPlayer);
366       Вызывает Owner->OnFail.Broadcast(FailedFeedRef)
369   Ветка EMediaEvent::MediaClosed
370     Вызывает Destroy()
371     Выходит из ближайшего цикла или switch — break;
373   Ветка default
374     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-693543"></a>

## FLatentPlayMrcCaptureFeedAction::Destroy

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 378 · function

```
void FLatentPlayMrcCaptureFeedAction::Destroy()
```

AST · строки 378–396

```
380 Перебор — for (auto& Action : ActiveAsyncActions)
382   Если (Action.Value.Get() == this)
384     Если (Owner)
386       Если (UMediaPlayer* MediaPlayer = Owner->MediaPlayer)
388         Вызывает MediaPlayer->OnMediaEvent().Remove(OnMediaEventBinding)
390       Вызывает Owner->CleanUp()
392     Вызывает ActiveAsyncActions.Remove(Action.Key)
393     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-693544"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::UAsyncTask_OpenMrcVidCaptureFeedBase

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 401 · function

```
UAsyncTask_OpenMrcVidCaptureFeedBase::UAsyncTask_OpenMrcVidCaptureFeedBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 401–409

```
402 Инициализирует — : Super(ObjectInitializer) , bCachedPlayOnOpenVal(true)
405 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
407   Вызывает AddToRoot()
```

<a id="sym-693545"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::Open

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 411 · function

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::Open(UMediaPlayer * Target,const FString & DeviceURL)
```

AST · строки 411–430

```
413 Записывает в MediaPlayer значение Target
415 Вызывает FLatentPlayMrcCaptureFeedAction::FreeAction(Target)
417 Если (MediaPlayer)
419   Вызывает MediaPlayer->OnMediaOpened.AddUniqueDynamic(this, &UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpened)
420   Вызывает MediaPlayer->OnMediaOpenFailed.AddUniqueDynamic(this, &UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpenFailure)
422   Записывает в bCachedPlayOnOpenVal значение MediaPlayer->PlayOnOpen
423   Записывает в MediaPlayer->PlayOnOpen значение false
425   Объявляет — bool bHasError = MediaPlayer->HasError();
427   Вызывает MediaPlayer->Close()
428   Вызывает MediaPlayer->OpenUrl(DeviceURL)
```

<a id="sym-693546"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 432 · function

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpened(FString DeviceUrl)
```

AST · строки 432–447

```
434 Объявляет — FMrcVideoCaptureFeedIndex OpenedFeedRef(MediaPlayer);
435 Если (MediaPlayer)
437   Записывает в LatentPlayer значение FLatentPlayMrcCaptureFeedAction::Create(this)
438   Вызывает OnSuccess.Broadcast(OpenedFeedRef)
443 Иначе
445   Вызывает OnFail.Broadcast(OpenedFeedRef)
```

<a id="sym-693547"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpenFailure

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 449 · function

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpenFailure(FString DeviceUrl)
```

AST · строки 449–459

```
451 Вызывает CleanUp()
453 Объявляет — FMrcVideoCaptureFeedIndex FailedFeedRef;
454 Записывает в FailedFeedRef.DeviceURL значение DeviceUrl
455 Записывает в FailedFeedRef.StreamIndex значение INDEX_NONE
456 Записывает в FailedFeedRef.FormatIndex значение INDEX_NONE
458 Вызывает OnFail.Broadcast(FailedFeedRef)
```

<a id="sym-693548"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::SetTrackFormat

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 461 · function

```
bool UAsyncTask_OpenMrcVidCaptureFeedBase::SetTrackFormat(const int32 StreamIndex,const int32 FormatIndex)
```

AST · строки 461–480

```
463 Объявляет — bool bSuccess = false;
464 Если (MediaPlayer && !MediaPlayer->GetUrl().IsEmpty())
466   Если (StreamIndex >= 0 && StreamIndex < MediaPlayer->GetNumTracks(EMediaPlayerTrack::Video))
468     Объявляет — const bool bSelected = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video) || MediaPlayer->SelectTrack(EMediaPlayerTrack::Video, StreamIndex);
469     Если (bSelected)
471       Если (FormatIndex >= 0 && FormatIndex < MediaPlayer->GetNumTrackFormats(EMediaPlayerTrack::Video, StreamIndex))
473         Записывает в bSuccess значение (MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, StreamIndex) == FormatIndex) || MediaPlayer->SetTrackFormat(EMediaPlayerTrack::Video, StreamIndex, FormatIndex)
479 Возвращает bSuccess
```

<a id="sym-693549"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::CleanUp

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 482 · function

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::CleanUp()
```

AST · строки 482–500

```
484 Если (LatentPlayer.IsValid() && FLatentPlayMrcCaptureFeedAction::FindActiveAction(MediaPlayer) == LatentPlayer.Pin())
486   Вызывает FLatentPlayMrcCaptureFeedAction::FreeAction(MediaPlayer)
488 Вызывает LatentPlayer.Reset()
490 Если (MediaPlayer)
492   Вызывает MediaPlayer->OnMediaOpenFailed.RemoveDynamic(this, &UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpenFailure)
493   Вызывает MediaPlayer->OnMediaOpened.RemoveDynamic(this, &UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpened)
495   Записывает в MediaPlayer->PlayOnOpen значение bCachedPlayOnOpenVal
496   Записывает в MediaPlayer значение nullptr
498 Вызывает RemoveFromRoot()
499 Вызывает SetReadyToDestroy()
```

<a id="sym-693550"></a>

## UAsyncTask_OpenMrcVidCaptureDevice::OpenMrcVideoCaptureDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 505 · function

```
UAsyncTask_OpenMrcVidCaptureDevice * UAsyncTask_OpenMrcVidCaptureDevice::OpenMrcVideoCaptureDevice(const FMediaCaptureDeviceInfo & DeviceId,UMediaPlayer * Target,FMRCaptureFeedDelegate::FDelegate OpenedCallback)
```

AST · строки 505–515

```
507 Объявляет — UAsyncTask_OpenMrcVidCaptureDevice* OpenTask = NewObject<UAsyncTask_OpenMrcVidCaptureDevice>();
508 Если (OpenedCallback.IsBound())
510   Вызывает OpenTask->OnSuccess.Add(OpenedCallback)
513 Вызывает OpenTask->Open(Target, DeviceId.Url)
514 Возвращает OpenTask
```

<a id="sym-693551"></a>

## UAsyncTask_OpenMrcVidCaptureDevice::UAsyncTask_OpenMrcVidCaptureDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 517 · function

```
UAsyncTask_OpenMrcVidCaptureDevice::UAsyncTask_OpenMrcVidCaptureDevice(const FObjectInitializer & ObjectInitializer)
```

AST · строки 517–519

```
518 Инициализирует — : Super(ObjectInitializer)
519 Пустое тело функции.
```

<a id="sym-693552"></a>

## UAsyncTask_OpenMrcVidCaptureDevice::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 521 · function

```
void UAsyncTask_OpenMrcVidCaptureDevice::OnVideoFeedOpened(FString DeviceUrl)
```

AST · строки 521–530

```
523 Объявляет — FMrcVideoCaptureFeedIndex BestFeed = FindPreferedCaptureFeed(MediaPlayer);
524 Если (ensure(DeviceUrl == BestFeed.DeviceURL))
526   Вызывает SetTrackFormat(BestFeed.StreamIndex, BestFeed.FormatIndex)
529 Вызывает Super::OnVideoFeedOpened(DeviceUrl)
```

<a id="sym-693553"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::OpenMrcVideoCaptureFeed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 535 · function

```
UAsyncTask_OpenMrcVidCaptureFeed * UAsyncTask_OpenMrcVidCaptureFeed::OpenMrcVideoCaptureFeed(const FMrcVideoCaptureFeedIndex & FeedRef,UMediaPlayer * Target,FMRCaptureFeedDelegate::FDelegate OpenedCallback)
```

AST · строки 535–545

```
537 Объявляет — UAsyncTask_OpenMrcVidCaptureFeed* OpenTask = NewObject<UAsyncTask_OpenMrcVidCaptureFeed>();
538 Если (OpenedCallback.IsBound())
540   Вызывает OpenTask->OnSuccess.Add(OpenedCallback)
543 Вызывает OpenTask->Open(FeedRef, Target)
544 Возвращает OpenTask
```

<a id="sym-693554"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::UAsyncTask_OpenMrcVidCaptureFeed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 547 · function

```
UAsyncTask_OpenMrcVidCaptureFeed::UAsyncTask_OpenMrcVidCaptureFeed(const FObjectInitializer & ObjectInitializer)
```

AST · строки 547–549

```
548 Инициализирует — : Super(ObjectInitializer)
549 Пустое тело функции.
```

<a id="sym-693555"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::Open

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 551 · function

```
void UAsyncTask_OpenMrcVidCaptureFeed::Open(const FMrcVideoCaptureFeedIndex & FeedRef,UMediaPlayer * Target)
```

AST · строки 551–555

```
553 Записывает в DesiredFeedRef значение FeedRef
554 Вызывает UAsyncTask_OpenMrcVidCaptureFeedBase::Open(Target, FeedRef.DeviceURL)
```

<a id="sym-693556"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Private/MrcVideoCaptureDevice.cpp, строка 557 · function

```
void UAsyncTask_OpenMrcVidCaptureFeed::OnVideoFeedOpened(FString DeviceUrl)
```

AST · строки 557–572

```
559 Если (ensure(DeviceUrl == DesiredFeedRef.DeviceURL))
561   Вызывает SetTrackFormat(DesiredFeedRef.StreamIndex, DesiredFeedRef.FormatIndex)
563 Иначе
565   Объявляет — FMrcVideoCaptureFeedIndex FallbackFeed = FindPreferedCaptureFeed(MediaPlayer);
566   Если (DeviceUrl == FallbackFeed.DeviceURL)
568     Вызывает SetTrackFormat(FallbackFeed.StreamIndex, FallbackFeed.FormatIndex)
571 Вызывает Super::OnVideoFeedOpened(DeviceUrl)
```

<a id="sym-693557"></a>

## IMrcFocalDriver::GetHorizontalFieldOfView

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/IMrcFocalDriver.h, строка 28 · prototype

```
float IMrcFocalDriver::GetHorizontalFieldOfView() const
```

Явное объявление · строки 28–28

```
28 Событие IMrcFocalDriver::GetHorizontalFieldOfView допускает переопределение в Blueprint. Нативная точка реализации — GetHorizontalFieldOfView_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-693558"></a>

## IMrcFrameworkModule::~IMrcFrameworkModule

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/IMrcFrameworkModule.h, строка 18 · function

```
IMrcFrameworkModule::~IMrcFrameworkModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-693559"></a>

## IMrcFrameworkModule::GetMixedRealityCaptureActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/IMrcFrameworkModule.h, строка 20 · function

```
class:AMixedRealityCaptureActor * IMrcFrameworkModule::GetMixedRealityCaptureActor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-693560"></a>

## AMixedRealityCaptureActor::SetAutoBroadcast

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 44 · prototype

```
void AMixedRealityCaptureActor::SetAutoBroadcast(const bool bNewValue)
```

[Разбор связанной реализации](symbols-0694.md#sym-693354)

<a id="sym-693561"></a>

## AMixedRealityCaptureActor::IsBroadcasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 47 · prototype

```
bool AMixedRealityCaptureActor::IsBroadcasting()
```

[Разбор связанной реализации](symbols-0694.md#sym-693355)

<a id="sym-693562"></a>

## AMixedRealityCaptureActor::GetCaptureTexture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 50 · prototype

```
UTexture * AMixedRealityCaptureActor::GetCaptureTexture()
```

[Разбор связанной реализации](symbols-0694.md#sym-693356)

<a id="sym-693563"></a>

## AMixedRealityCaptureActor::SetTargetPlayer

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 53 · prototype

```
bool AMixedRealityCaptureActor::SetTargetPlayer(APawn * PlayerPawn,USceneComponent * TrackingOrigin)
```

[Разбор связанной реализации](symbols-0694.md#sym-693353)

<a id="sym-693564"></a>

## AMixedRealityCaptureActor::BeginPlay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 58 · prototype

```
void AMixedRealityCaptureActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0694.md#sym-693357)

<a id="sym-693565"></a>

## AMixedRealityCaptureActor::EndPlay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 59 · prototype

```
void AMixedRealityCaptureActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0694.md#sym-693358)

<a id="sym-693566"></a>

## AMixedRealityCaptureActor::OnTargetDestroyed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 63 · prototype

```
void AMixedRealityCaptureActor::OnTargetDestroyed(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693359)

<a id="sym-693567"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::FCastingModeRestore

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 73 · prototype

```
AMixedRealityCaptureActor::FCastingModeRestore::FCastingModeRestore()
```

[Разбор связанной реализации](symbols-0694.md#sym-693361)

<a id="sym-693568"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::BeginCasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 75 · prototype

```
bool AMixedRealityCaptureActor::FCastingModeRestore::BeginCasting(UTexture * DisplayTexture)
```

[Разбор связанной реализации](symbols-0694.md#sym-693362)

<a id="sym-693569"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::IsCasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 76 · function

```
bool AMixedRealityCaptureActor::FCastingModeRestore::IsCasting() const
```

AST · строки 76–76

```
76 Возвращает bIsCasting
```

<a id="sym-693570"></a>

## AMixedRealityCaptureActor::FCastingModeRestore::EndCasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureActor.h, строка 77 · prototype

```
void AMixedRealityCaptureActor::FCastingModeRestore::EndCasting()
```

[Разбор связанной реализации](symbols-0694.md#sym-693363)

<a id="sym-693571"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMixedRealityCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-693572"></a>

## UMixedRealityCaptureComponent::AddReferencedObjects

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 80 · prototype

```
void UMixedRealityCaptureComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0694.md#sym-693387)

<a id="sym-693573"></a>

## UMixedRealityCaptureComponent::OnRegister

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 85 · prototype

```
void UMixedRealityCaptureComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0694.md#sym-693388)

<a id="sym-693574"></a>

## UMixedRealityCaptureComponent::Activate

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 86 · prototype

```
void UMixedRealityCaptureComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0694.md#sym-693389)

<a id="sym-693575"></a>

## UMixedRealityCaptureComponent::Deactivate

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 87 · prototype

```
void UMixedRealityCaptureComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0694.md#sym-693390)

<a id="sym-693576"></a>

## UMixedRealityCaptureComponent::InitializeComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 88 · prototype

```
void UMixedRealityCaptureComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0694.md#sym-693391)

<a id="sym-693577"></a>

## UMixedRealityCaptureComponent::OnUpdateTransform

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 89 · prototype

```
void UMixedRealityCaptureComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0694.md#sym-693392)

<a id="sym-693578"></a>

## UMixedRealityCaptureComponent::OnComponentDestroyed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 90 · prototype

```
void UMixedRealityCaptureComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0694.md#sym-693393)

<a id="sym-693579"></a>

## UMixedRealityCaptureComponent::GetEditorPreviewInfo

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 96 · prototype

```
bool UMixedRealityCaptureComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-0694.md#sym-693394)

<a id="sym-693580"></a>

## UMixedRealityCaptureComponent::GetViewOwner

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 102 · prototype

```
const AActor * UMixedRealityCaptureComponent::GetViewOwner() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693395)

<a id="sym-693581"></a>

## UMixedRealityCaptureComponent::UpdateSceneCaptureContents

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 103 · prototype

```
void UMixedRealityCaptureComponent::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-0694.md#sym-693396)

<a id="sym-693582"></a>

## UMixedRealityCaptureComponent::SaveAsDefaultConfiguration_K2

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 109 · prototype

```
bool UMixedRealityCaptureComponent::SaveAsDefaultConfiguration_K2()
```

[Разбор связанной реализации](symbols-0694.md#sym-693421)

<a id="sym-693583"></a>

## UMixedRealityCaptureComponent::SaveAsDefaultConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 110 · prototype

```
bool UMixedRealityCaptureComponent::SaveAsDefaultConfiguration() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693422)

<a id="sym-693584"></a>

## UMixedRealityCaptureComponent::SaveConfiguration_K2

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 113 · prototype

```
bool UMixedRealityCaptureComponent::SaveConfiguration_K2(const FString & SlotName,int32 UserIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693423)

<a id="sym-693585"></a>

## UMixedRealityCaptureComponent::SaveConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 114 · prototype

```
bool UMixedRealityCaptureComponent::SaveConfiguration(const FString & SlotName,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693424)

<a id="sym-693586"></a>

## UMixedRealityCaptureComponent::LoadDefaultConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 117 · prototype

```
bool UMixedRealityCaptureComponent::LoadDefaultConfiguration()
```

[Разбор связанной реализации](symbols-0694.md#sym-693425)

<a id="sym-693587"></a>

## UMixedRealityCaptureComponent::LoadConfiguration

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 120 · prototype

```
bool UMixedRealityCaptureComponent::LoadConfiguration(const FString & SlotName,int32 UserIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693426)

<a id="sym-693588"></a>

## UMixedRealityCaptureComponent::ConstructCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 123 · prototype

```
UMrcCalibrationData * UMixedRealityCaptureComponent::ConstructCalibrationData() const
```

Явное объявление · строки 123–123

```
123 Событие UMixedRealityCaptureComponent::ConstructCalibrationData допускает переопределение в Blueprint. Нативная точка реализации — ConstructCalibrationData_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0694.md#sym-693427)

<a id="sym-693589"></a>

## UMixedRealityCaptureComponent::FillOutCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 126 · prototype

```
void UMixedRealityCaptureComponent::FillOutCalibrationData(UMrcCalibrationData * Dst) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693428)

<a id="sym-693590"></a>

## UMixedRealityCaptureComponent::ApplyCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 129 · prototype

```
void UMixedRealityCaptureComponent::ApplyCalibrationData(UMrcCalibrationData * ConfigData)
```

Явное объявление · строки 129–129

```
129 Событие UMixedRealityCaptureComponent::ApplyCalibrationData допускает переопределение в Blueprint. Нативная точка реализации — ApplyCalibrationData_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0694.md#sym-693429)

<a id="sym-693591"></a>

## UMixedRealityCaptureComponent::SetGarbageMatteActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 137 · prototype

```
bool UMixedRealityCaptureComponent::SetGarbageMatteActor(AMrcGarbageMatteActor * Actor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693430)

Комментарий исходника

```
Set an external garbage matte actor to be used instead of the mixed reality component's
normal configuration save game based actor.  This is used during garbage matte setup to
preview the garbage mask in realtime.
```

<a id="sym-693592"></a>

## UMixedRealityCaptureComponent::SetVidProjectionMat

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 140 · prototype

```
void UMixedRealityCaptureComponent::SetVidProjectionMat(UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0694.md#sym-693402)

<a id="sym-693593"></a>

## UMixedRealityCaptureComponent::SetVidProcessingParams

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 143 · prototype

```
void UMixedRealityCaptureComponent::SetVidProcessingParams(const FMrcVideoProcessingParams & NewVidProcessingParams)
```

[Разбор связанной реализации](symbols-0694.md#sym-693403)

<a id="sym-693594"></a>

## UMixedRealityCaptureComponent::SetDeviceAttachment

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 146 · prototype

```
void UMixedRealityCaptureComponent::SetDeviceAttachment(FName SourceName)
```

[Разбор связанной реализации](symbols-0694.md#sym-693404)

<a id="sym-693595"></a>

## UMixedRealityCaptureComponent::DetatchFromDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 149 · prototype

```
void UMixedRealityCaptureComponent::DetatchFromDevice()
```

[Разбор связанной реализации](symbols-0694.md#sym-693405)

<a id="sym-693596"></a>

## UMixedRealityCaptureComponent::IsTracked

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 152 · prototype

```
bool UMixedRealityCaptureComponent::IsTracked() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693406)

<a id="sym-693597"></a>

## UMixedRealityCaptureComponent::SetCaptureDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 155 · prototype

```
void UMixedRealityCaptureComponent::SetCaptureDevice(const FMrcVideoCaptureFeedIndex & FeedRef)
```

[Разбор связанной реализации](symbols-0694.md#sym-693407)

<a id="sym-693598"></a>

## UMixedRealityCaptureComponent::SetLensDistortionParameters

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 158 · prototype

```
void UMixedRealityCaptureComponent::SetLensDistortionParameters(const FOpenCVLensDistortionParameters & ModelRef)
```

[Разбор связанной реализации](symbols-0694.md#sym-693408)

<a id="sym-693599"></a>

## UMixedRealityCaptureComponent::GetTrackingDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 161 · prototype

```
int32 UMixedRealityCaptureComponent::GetTrackingDelay() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693409)

<a id="sym-693600"></a>

## UMixedRealityCaptureComponent::SetTrackingDelay

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 164 · prototype

```
void UMixedRealityCaptureComponent::SetTrackingDelay(int32 DelayMS)
```

[Разбор связанной реализации](symbols-0694.md#sym-693410)

<a id="sym-693601"></a>

## UMixedRealityCaptureComponent::SetProjectionDepthOffset

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 167 · prototype

```
void UMixedRealityCaptureComponent::SetProjectionDepthOffset(float DepthOffset)
```

[Разбор связанной реализации](symbols-0694.md#sym-693411)

<a id="sym-693602"></a>

## UMixedRealityCaptureComponent::GetProjectionActor_K2

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 170 · prototype

```
AActor * UMixedRealityCaptureComponent::GetProjectionActor_K2() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693412)

<a id="sym-693603"></a>

## UMixedRealityCaptureComponent::GetProjectionActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 171 · prototype

```
AMrcProjectionActor * UMixedRealityCaptureComponent::GetProjectionActor() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693413)

<a id="sym-693604"></a>

## UMixedRealityCaptureComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 173 · prototype

```
UMixedRealityCaptureComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMRCaptureFeedOpenedDelegate,const FMrcVideoCaptureFeedIndex &,FeedRef)
```

Явное объявление · строки 173–173

```
Объявляет многоадресный делегат. Аргументы объявления — (FMRCaptureFeedOpenedDelegate,const FMrcVideoCaptureFeedIndex &,FeedRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-693605"></a>

## UMixedRealityCaptureComponent::SetEnableProjectionDepthTracking

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 182 · prototype

```
void UMixedRealityCaptureComponent::SetEnableProjectionDepthTracking(bool bEnable=true)
```

[Разбор связанной реализации](symbols-0694.md#sym-693414)

Комментарий исходника

```
Enabled by default, the projection plane tracks with the HMD to simulate 
the depth of the player. Disable to keep the projection plane from moving.
```

<a id="sym-693606"></a>

## UMixedRealityCaptureComponent::RefreshCameraFeed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 188 · prototype

```
void UMixedRealityCaptureComponent::RefreshCameraFeed()
```

[Разбор связанной реализации](symbols-0694.md#sym-693399)

<a id="sym-693607"></a>

## UMixedRealityCaptureComponent::RefreshDevicePairing

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 193 · prototype

```
void UMixedRealityCaptureComponent::RefreshDevicePairing()
```

[Разбор связанной реализации](symbols-0694.md#sym-693400)

<a id="sym-693608"></a>

## UMixedRealityCaptureComponent::RefreshTrackingOriginOffset

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 198 · prototype

```
void UMixedRealityCaptureComponent::RefreshTrackingOriginOffset()
```

[Разбор связанной реализации](symbols-0694.md#sym-693401)

<a id="sym-693609"></a>

## UMixedRealityCaptureComponent::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 203 · prototype

```
void UMixedRealityCaptureComponent::OnVideoFeedOpened(const FMrcVideoCaptureFeedIndex & FeedRef)
```

[Разбор связанной реализации](symbols-0694.md#sym-693419)

<a id="sym-693610"></a>

## UMixedRealityCaptureComponent::RefreshProjectionDimensions

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 208 · prototype

```
void UMixedRealityCaptureComponent::RefreshProjectionDimensions()
```

[Разбор связанной реализации](symbols-0694.md#sym-693420)

<a id="sym-693611"></a>

## UMixedRealityCaptureComponent::GetDesiredAspectRatio

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 213 · prototype

```
float UMixedRealityCaptureComponent::GetDesiredAspectRatio() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693415)

<a id="sym-693612"></a>

## UMixedRealityCaptureComponent::RefreshDistortionDisplacementMap

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 218 · prototype

```
void UMixedRealityCaptureComponent::RefreshDistortionDisplacementMap()
```

[Разбор связанной реализации](symbols-0694.md#sym-693416)

<a id="sym-693613"></a>

## UMixedRealityCaptureComponent::RefreshFOV

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 223 · prototype

```
void UMixedRealityCaptureComponent::RefreshFOV()
```

[Разбор связанной реализации](symbols-0694.md#sym-693417)

<a id="sym-693614"></a>

## UMixedRealityCaptureComponent::OnTrackingOriginChanged

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MixedRealityCaptureComponent.h, строка 228 · prototype

```
void UMixedRealityCaptureComponent::OnTrackingOriginChanged(const IXRTrackingSystem * TrackingSys)
```

[Разбор связанной реализации](symbols-0694.md#sym-693418)

<a id="sym-693615"></a>

## FMrcLensCalibrationData::GENERATED_USTRUCT_BODY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcCalibrationData.h, строка 18 · prototype

```
FMrcLensCalibrationData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-693616"></a>

## FMrcAlignmentSaveData::GENERATED_USTRUCT_BODY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcCalibrationData.h, строка 30 · prototype

```
FMrcAlignmentSaveData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-693617"></a>

## FMrcGarbageMatteSaveData::GENERATED_USTRUCT_BODY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcCalibrationData.h, строка 48 · prototype

```
FMrcGarbageMatteSaveData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-693618"></a>

## FMrcVideoProcessingParams::GENERATED_USTRUCT_BODY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcCalibrationData.h, строка 57 · prototype

```
FMrcVideoProcessingParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-693619"></a>

## FMrcCompositingSaveData::GENERATED_USTRUCT_BODY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcCalibrationData.h, строка 69 · prototype

```
FMrcCompositingSaveData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-693620"></a>

## UMrcGarbageMatteCaptureComponent::OnComponentDestroyed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 24 · prototype

```
void UMrcGarbageMatteCaptureComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0694.md#sym-693447)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-693621"></a>

## UMrcGarbageMatteCaptureComponent::TickComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 25 · prototype

```
void UMrcGarbageMatteCaptureComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693448)

<a id="sym-693622"></a>

## UMrcGarbageMatteCaptureComponent::GetViewOwner

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 29 · prototype

```
const AActor * UMrcGarbageMatteCaptureComponent::GetViewOwner() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693449)

Комментарий исходника

```
~ USceneCaptureComponent interface
```

<a id="sym-693623"></a>

## UMrcGarbageMatteCaptureComponent::SetTrackingOrigin

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 33 · prototype

```
void UMrcGarbageMatteCaptureComponent::SetTrackingOrigin(USceneComponent * TrackingOrigin)
```

[Разбор связанной реализации](symbols-0694.md#sym-693450)

<a id="sym-693624"></a>

## UMrcGarbageMatteCaptureComponent::ApplyCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 36 · prototype

```
void UMrcGarbageMatteCaptureComponent::ApplyCalibrationData(const UMrcCalibrationData * ConfigData)
```

Явное объявление · строки 36–36

```
36 Событие UMrcGarbageMatteCaptureComponent::ApplyCalibrationData допускает переопределение в Blueprint. Нативная точка реализации — ApplyCalibrationData_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0694.md#sym-693451)

<a id="sym-693625"></a>

## UMrcGarbageMatteCaptureComponent::SetGarbageMatteActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 39 · prototype

```
void UMrcGarbageMatteCaptureComponent::SetGarbageMatteActor(AMrcGarbageMatteActor * NewActor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693457)

<a id="sym-693626"></a>

## UMrcGarbageMatteCaptureComponent::GetGarbageMatteData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 42 · prototype

```
void UMrcGarbageMatteCaptureComponent::GetGarbageMatteData(TArray<FMrcGarbageMatteSaveData> & GarbageMatteDataOut)
```

[Разбор связанной реализации](symbols-0694.md#sym-693452)

<a id="sym-693627"></a>

## UMrcGarbageMatteCaptureComponent::SetFocalDriver

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 45 · prototype

```
void UMrcGarbageMatteCaptureComponent::SetFocalDriver(TScriptInterface<IMrcFocalDriver> InFocalDriver)
```

[Разбор связанной реализации](symbols-0694.md#sym-693453)

<a id="sym-693628"></a>

## UMrcGarbageMatteCaptureComponent::SpawnNewGarbageMatteActor

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 48 · prototype

```
AMrcGarbageMatteActor * UMrcGarbageMatteCaptureComponent::SpawnNewGarbageMatteActor(USceneComponent * TrackingOrigin)
```

Явное объявление · строки 48–48

```
48 Событие UMrcGarbageMatteCaptureComponent::SpawnNewGarbageMatteActor допускает переопределение в Blueprint. Нативная точка реализации — SpawnNewGarbageMatteActor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0694.md#sym-693456)

<a id="sym-693629"></a>

## UMrcGarbageMatteCaptureComponent::CleanupSpawnedActors

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 51 · prototype

```
void UMrcGarbageMatteCaptureComponent::CleanupSpawnedActors()
```

[Разбор связанной реализации](symbols-0694.md#sym-693454)

<a id="sym-693630"></a>

## UMrcGarbageMatteCaptureComponent::PollFocalDriver

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 53 · prototype

```
void UMrcGarbageMatteCaptureComponent::PollFocalDriver()
```

[Разбор связанной реализации](symbols-0694.md#sym-693455)

<a id="sym-693631"></a>

## AMrcGarbageMatteActor::ApplyCalibrationData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 86 · prototype

```
void AMrcGarbageMatteActor::ApplyCalibrationData(const TArray<FMrcGarbageMatteSaveData> & GarbageMatteData)
```

[Разбор связанной реализации](symbols-0694.md#sym-693460)

<a id="sym-693632"></a>

## AMrcGarbageMatteActor::AddNewGabageMatte

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 89 · prototype

```
UPrimitiveComponent * AMrcGarbageMatteActor::AddNewGabageMatte(const FMrcGarbageMatteSaveData & GarbageMatteData)
```

[Разбор связанной реализации](symbols-0694.md#sym-693461)

<a id="sym-693633"></a>

## AMrcGarbageMatteActor::CreateGarbageMatte

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 92 · prototype

```
UPrimitiveComponent * AMrcGarbageMatteActor::CreateGarbageMatte(const FMrcGarbageMatteSaveData & GarbageMatteData)
```

Явное объявление · строки 92–92

```
92 Событие AMrcGarbageMatteActor::CreateGarbageMatte допускает переопределение в Blueprint. Нативная точка реализации — CreateGarbageMatte_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0694.md#sym-693462)

<a id="sym-693634"></a>

## AMrcGarbageMatteActor::GetGarbageMatteData

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcGarbageMatteCaptureComponent.h, строка 95 · prototype

```
void AMrcGarbageMatteActor::GetGarbageMatteData(TArray<FMrcGarbageMatteSaveData> & GarbageMatteDataOut)
```

[Разбор связанной реализации](symbols-0694.md#sym-693463)

<a id="sym-693635"></a>

## UMrcUtilLibrary::IsMixedRealityCaptureBroadcasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 25 · prototype

```
bool UMrcUtilLibrary::IsMixedRealityCaptureBroadcasting()
```

[Разбор связанной реализации](symbols-0694.md#sym-693506)

Комментарий исходника

```
Return true if the system is sending the capture texture to the spectator screen.
```

<a id="sym-693636"></a>

## UMrcUtilLibrary::SetMixedRealityCaptureBroadcasting

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 31 · prototype

```
void UMrcUtilLibrary::SetMixedRealityCaptureBroadcasting(bool bEnable)
```

[Разбор связанной реализации](symbols-0694.md#sym-693507)

Комментарий исходника

```
Toggle whether the capture system is sending the capture texture to the spectator screen or not.
```

<a id="sym-693637"></a>

## UMrcUtilLibrary::GetMixedRealityCaptureTexture

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 37 · prototype

```
UTexture * UMrcUtilLibrary::GetMixedRealityCaptureTexture()
```

[Разбор связанной реализации](symbols-0694.md#sym-693508)

Комментарий исходника

```
Return the Capture Texture, or nullptr if there isn't one.
```

<a id="sym-693638"></a>

## UMrcUtilLibrary::FindAssociatedHMDRoot

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 40 · prototype

```
USceneComponent * UMrcUtilLibrary::FindAssociatedHMDRoot(AActor * ActorInst)
```

[Разбор связанной реализации](symbols-0694.md#sym-693510)

<a id="sym-693639"></a>

## UMrcUtilLibrary::GetHMDRootComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 41 · prototype

```
USceneComponent * UMrcUtilLibrary::GetHMDRootComponent(const APawn * PlayerPawn)
```

[Разбор связанной реализации](symbols-0694.md#sym-693512)

<a id="sym-693640"></a>

## UMrcUtilLibrary::FindAssociatedPlayerPawn

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 44 · prototype

```
APawn * UMrcUtilLibrary::FindAssociatedPlayerPawn(AActor * ActorInst)
```

[Разбор связанной реализации](symbols-0694.md#sym-693509)

<a id="sym-693641"></a>

## UMrcUtilLibrary::GetHMDCameraComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 45 · prototype

```
UCameraComponent * UMrcUtilLibrary::GetHMDCameraComponent(const APawn * PlayerPawn)
```

[Разбор связанной реализации](symbols-0694.md#sym-693513)

<a id="sym-693642"></a>

## UMrcUtilLibrary::GetHMDRootComponent

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcUtilLibrary.h, строка 46 · prototype

```
USceneComponent * UMrcUtilLibrary::GetHMDRootComponent(const UObject * WorldContextObject,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693511)

<a id="sym-693643"></a>

## FMrcVideoCaptureFeedIndex::GENERATED_USTRUCT_BODY

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 19 · prototype

```
FMrcVideoCaptureFeedIndex::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-693644"></a>

## FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 23 · prototype

```
FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex(UMediaPlayer * MediaPlayer)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается FMrcVideoCaptureFeedIndex(UMediaPlayer* MediaPlayer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-693645"></a>

## FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 24 · prototype

```
FMrcVideoCaptureFeedIndex::FMrcVideoCaptureFeedIndex(FMediaCaptureDeviceInfo & DeviceInfo)
```

[Разбор связанной реализации](symbols-0694.md#sym-693516)

<a id="sym-693646"></a>

## FMrcVideoCaptureFeedIndex::IsSet

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 33 · prototype

```
bool FMrcVideoCaptureFeedIndex::IsSet(UMediaPlayer * MediaPlayer) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693517)

<a id="sym-693647"></a>

## FMrcVideoCaptureFeedIndex::IsDeviceUrlValid

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 34 · prototype

```
bool FMrcVideoCaptureFeedIndex::IsDeviceUrlValid() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693518)

<a id="sym-693648"></a>

## FMrcVideoCaptureFeedIndex::operator ==

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 36 · prototype

```
bool FMrcVideoCaptureFeedIndex::operator ==(const FMrcVideoCaptureFeedIndex & Rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-693649"></a>

## FMrcVideoCaptureFeedIndex::operator !=

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 37 · prototype

```
bool FMrcVideoCaptureFeedIndex::operator !=(const FMrcVideoCaptureFeedIndex & Rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-693650"></a>

## FMrcVideoCaptureUtils::EnumerateAvailableFeeds

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 46 · prototype

```
TArray<FMrcVideoCaptureFeedIndex> FMrcVideoCaptureUtils::EnumerateAvailableFeeds(UMediaPlayer * MediaPlayer)
```

[Разбор связанной реализации](symbols-0694.md#sym-693519)

<a id="sym-693651"></a>

## FMrcVideoCaptureUtils::FeedSortPredicate

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 48 · prototype

```
bool FMrcVideoCaptureUtils::FeedSortPredicate(UMediaPlayer * MediaPlayer,const FMrcVideoCaptureFeedIndex & Rhs,const FMrcVideoCaptureFeedIndex & Lhs,const float PrioritizedAspectRatio=16/9.f,const int32 PrioritizedResolution=1080,const FString & PreferedFormat=FString ())
```

[Разбор связанной реализации](symbols-0694.md#sym-693520)

<a id="sym-693652"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 58 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMRCaptureFeedDelegate,const FMrcVideoCaptureFeedIndex &,FeedRef)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FMRCaptureFeedDelegate,const FMrcVideoCaptureFeedIndex &,FeedRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-693653"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::Open

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 73 · prototype

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::Open(UMediaPlayer * Target,const FString & DeviceURL)
```

[Разбор связанной реализации](symbols-0694.md#sym-693545)

<a id="sym-693654"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 77 · prototype

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpened(FString DeviceUrl)
```

[Разбор связанной реализации](symbols-0694.md#sym-693546)

<a id="sym-693655"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpenFailure

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 80 · prototype

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::OnVideoFeedOpenFailure(FString DeviceUrl)
```

[Разбор связанной реализации](symbols-0694.md#sym-693547)

<a id="sym-693656"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::SetTrackFormat

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 82 · prototype

```
bool UAsyncTask_OpenMrcVidCaptureFeedBase::SetTrackFormat(const int32 StreamIndex,const int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693548)

<a id="sym-693657"></a>

## UAsyncTask_OpenMrcVidCaptureFeedBase::CleanUp

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 83 · prototype

```
void UAsyncTask_OpenMrcVidCaptureFeedBase::CleanUp()
```

[Разбор связанной реализации](symbols-0694.md#sym-693549)

<a id="sym-693658"></a>

## UAsyncTask_OpenMrcVidCaptureDevice::OpenMrcVideoCaptureDevice

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 104 · prototype

```
UAsyncTask_OpenMrcVidCaptureDevice * UAsyncTask_OpenMrcVidCaptureDevice::OpenMrcVideoCaptureDevice(const FMediaCaptureDeviceInfo & DeviceId,UMediaPlayer * Target,FMRCaptureFeedDelegate::FDelegate OpenedCallback)
```

[Разбор связанной реализации](symbols-0694.md#sym-693550)

<a id="sym-693659"></a>

## UAsyncTask_OpenMrcVidCaptureDevice::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 107 · prototype

```
void UAsyncTask_OpenMrcVidCaptureDevice::OnVideoFeedOpened(FString DeviceUrl)
```

[Разбор связанной реализации](symbols-0694.md#sym-693552)

<a id="sym-693660"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::OpenMrcVideoCaptureFeed

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 119 · prototype

```
UAsyncTask_OpenMrcVidCaptureFeed * UAsyncTask_OpenMrcVidCaptureFeed::OpenMrcVideoCaptureFeed(const FMrcVideoCaptureFeedIndex & FeedRef,UMediaPlayer * Target,FMRCaptureFeedDelegate::FDelegate OpenedCallback)
```

[Разбор связанной реализации](symbols-0694.md#sym-693553)

<a id="sym-693661"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::Open

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 122 · prototype

```
void UAsyncTask_OpenMrcVidCaptureFeed::Open(const FMrcVideoCaptureFeedIndex & FeedRef,UMediaPlayer * Target)
```

[Разбор связанной реализации](symbols-0694.md#sym-693555)

<a id="sym-693662"></a>

## UAsyncTask_OpenMrcVidCaptureFeed::OnVideoFeedOpened

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/Public/MrcVideoCaptureDevice.h, строка 125 · prototype

```
void UAsyncTask_OpenMrcVidCaptureFeed::OnVideoFeedOpened(FString DeviceUrl)
```

[Разбор связанной реализации](symbols-0694.md#sym-693556)

<a id="sym-693663"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMobilePatchingUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-693664"></a>

## GetStagingDir

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 25 · function

```
FString GetStagingDir()
```

AST · строки 25–28

```
27 Возвращает FPaths::ProjectPersistentDownloadDir() / TEXT("PatchStaging")
```

<a id="sym-693665"></a>

## GetBuildPatchServices

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 30 · function

```
IBuildPatchServicesModule * GetBuildPatchServices()
```

AST · строки 30–38

```
32 Объявляет — static IBuildPatchServicesModule* BuildPatchServices = nullptr;
33 Если (BuildPatchServices == nullptr)
35   Записывает в BuildPatchServices значение &FModuleManager::LoadModuleChecked<IBuildPatchServicesModule>(TEXT("BuildPatchServices"))
37 Возвращает BuildPatchServices
```

<a id="sym-693666"></a>

## GetBuildPatchStateText

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 40 · function

```
const FText & GetBuildPatchStateText(const BuildPatchServices::EBuildPatchState & State)
```

Границы Ctags · строки 40–83

```
42 Объявляет — static const FText Queued = LOCTEXT("EBuildPatchState_Queued", "Queued");
43 Объявляет — static const FText Initializing = LOCTEXT("EBuildPatchState_Initialising", "Initializing");
44 Объявляет — static const FText Resuming = LOCTEXT("EBuildPatchState_Resuming", "Resuming");
45 Объявляет — static const FText Downloading = LOCTEXT("EBuildPatchState_Downloading", "Downloading");
46 Объявляет — static const FText Installing = LOCTEXT("EBuildPatchState_Installing", "Installing");
47 Объявляет — static const FText BuildVerification = LOCTEXT("EBuildPatchState_BuildVerification", "Verifying");
48 Объявляет — static const FText CleanUp = LOCTEXT("EBuildPatchState_CleanUp", "Cleaning up");
49 Объявляет — static const FText PrerequisitesInstall = LOCTEXT("EBuildPatchState_PrerequisitesInstall", "Prerequisites");
50 Объявляет — static const FText Completed = LOCTEXT("EBuildPatchState_Complete", "Complete");
51 Объявляет — static const FText Paused = LOCTEXT("EBuildPatchState_Paused", "Paused");
52 Объявляет — static const FText Empty = FText::GetEmpty();
54 Выбор ветви — switch (State)
56   Ветка BuildPatchServices::EBuildPatchState::Queued
57     Возвращает Queued
58   Ветка BuildPatchServices::EBuildPatchState::Initializing
59     Возвращает Initializing
60   Ветка BuildPatchServices::EBuildPatchState::Resuming
61     Возвращает Resuming
62   Ветка BuildPatchServices::EBuildPatchState::Downloading
63     Возвращает Downloading
64   Ветка BuildPatchServices::EBuildPatchState::Installing
66   Ветка BuildPatchServices::EBuildPatchState::MovingToInstall
68   Ветка BuildPatchServices::EBuildPatchState::SettingAttributes
69     Возвращает Installing
70   Ветка BuildPatchServices::EBuildPatchState::BuildVerification
71     Возвращает BuildVerification
72   Ветка BuildPatchServices::EBuildPatchState::CleanUp
73     Возвращает CleanUp
74   Ветка BuildPatchServices::EBuildPatchState::PrerequisitesInstall
75     Возвращает PrerequisitesInstall
76   Ветка BuildPatchServices::EBuildPatchState::Completed
77     Возвращает Completed
78   Ветка BuildPatchServices::EBuildPatchState::Paused
79     Возвращает Paused
80   Ветка default
81     Возвращает Empty
```

<a id="sym-693667"></a>

## GetRequestContentErrorText

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 85 · function

```
const FText & GetRequestContentErrorText(ERequestContentError ErrorCode)
```

Границы Ctags · строки 85–107

```
87 Объявляет — static const FText NoError(LOCTEXT("RequestContentError_NoError", "The operation was successful."));
88 Объявляет — static const FText InvalidInstallationDirectory(LOCTEXT("RequestContentError_InvalidInstallationDirectory", "Invalid installation directory"));
89 Объявляет — static const FText InvalidCloudURL(LOCTEXT("RequestContentError_InvalidCloudURL", "Invalid cloud URL"));
90 Объявляет — static const FText InvalidManifestURL(LOCTEXT("RequestContentError_InvalidManifestURL", "Invalid manifest URL"));
91 Объявляет — static const FText FailedToDownloadManifestNoResponse(LOCTEXT("RequestContentError_FailedToDownloadManifestNoResponse", "Failed to download manifest file. No response"));
92 Объявляет — static const FText FailedToDownloadManifest(LOCTEXT("RequestContentError_FailedToDownloadManifest", "Failed to download manifest file"));
93 Объявляет — static const FText FailedToReadManifest(LOCTEXT("RequestContentError_FailedToReadManifest", "Failed to reconstruct downloaded manifest file"));
94 Объявляет — static const FText InvalidOrMax(LOCTEXT("RequestContentError_InvalidOrMax", "An unknown error ocurred"));
96 Выбор ветви — switch (ErrorCode)
98   Ветка ERequestContentError::NoError
98     Возвращает NoError
99   Ветка ERequestContentError::InvalidInstallationDirectory
99     Возвращает InvalidInstallationDirectory
100   Ветка ERequestContentError::InvalidCloudURL
100     Возвращает InvalidCloudURL
101   Ветка ERequestContentError::InvalidManifestURL
101     Возвращает InvalidManifestURL
102   Ветка ERequestContentError::FailedToDownloadManifestNoResponse
102     Возвращает FailedToDownloadManifestNoResponse
103   Ветка ERequestContentError::FailedToDownloadManifest
103     Возвращает FailedToDownloadManifest
104   Ветка ERequestContentError::FailedToReadManifest
104     Возвращает FailedToReadManifest
105   Ветка default
105     Возвращает InvalidOrMax
```

<a id="sym-693668"></a>

## UMobileInstalledContent::GetInstalledContentSize

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 109 · function

```
float UMobileInstalledContent::GetInstalledContentSize()
```

AST · строки 109–114

```
111 Объявляет — const double BuildSize = InstalledManifest.IsValid() ? (double)InstalledManifest->GetBuildSize() : 0.0;
112 Объявляет — const double BuildSizeMB = FUnitConversion::Convert(BuildSize, EUnit::Bytes, EUnit::Megabytes);
113 Возвращает (float)BuildSizeMB
```

<a id="sym-693669"></a>

## UMobileInstalledContent::GetDiskFreeSpace

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 116 · function

```
float UMobileInstalledContent::GetDiskFreeSpace()
```

AST · строки 116–127

```
118 Объявляет — uint64 TotalDiskSpace = 0;
119 Объявляет — uint64 TotalDiskFreeSpace = 0;
120 Если (FPlatformMisc::GetDiskTotalAndFreeSpace(InstallDir, TotalDiskSpace, TotalDiskFreeSpace))
122   Объявляет — double DiskFreeSpace = (double)TotalDiskFreeSpace;
123   Объявляет — double DiskFreeSpaceMB = FUnitConversion::Convert(DiskFreeSpace, EUnit::Bytes, EUnit::Megabytes);
124   Возвращает (float)DiskFreeSpaceMB
126 Возвращает 0.0f
```

<a id="sym-693670"></a>

## UMobileInstalledContent::Mount

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 129 · function

```
bool UMobileInstalledContent::Mount(int32 InPakOrder,const FString & InMountPoint)
```

AST · строки 129–170

```
132 Объявляет — FPakPlatformFile* PakFileMgr = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")));
133 Если (PakFileMgr == nullptr)
135   Возвращает false
138 Объявляет — bool bMounted = false;
139 Объявляет — uint32 PakOrder = (uint32)FMath::Max(0, InPakOrder);
140 Объявляет — const TCHAR* MountPount = InMountPoint.GetCharArray().GetData();
142 Если (InstalledManifest.IsValid())
144   Объявляет — TArray<FString> InstalledFileNames = InstalledManifest->GetBuildFileList();
145   Перебор — for (const FString& FileName : InstalledFileNames)
147     Если (FPaths::GetExtension(FileName) == TEXT("pak"))
149       Объявляет — FString PakFullName = InstallDir / FileName;
150       Если (PakFileMgr->Mount(*PakFullName, PakOrder, MountPount))
152         Вызывает UE_LOGF(LogMobilePatchingUtils, Log, "Mounted = %ls, Order = %d, MountPoint = %ls", *PakFullName, PakOrder, !MountPount ? TEXT("(null)") : MountPount)
153         Записывает в bMounted значение true
155       Иначе
157         Вызывает UE_LOGF(LogMobilePatchingUtils, Error, "Failed to mount pak = %ls", *PakFullName)
158         Записывает в bMounted значение false
159         Выходит из ближайшего цикла или switch — break;
164 Иначе
166   Вызывает UE_LOGF(LogMobilePatchingUtils, Log, "No installed manifest, failed to mount")
169 Возвращает bMounted
```

<a id="sym-693671"></a>

## UMobilePendingContent::GetDownloadSize

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 172 · function

```
float UMobilePendingContent::GetDownloadSize()
```

AST · строки 172–191

```
174 Объявляет — double DonwloadSize = 0.0;
176 Если (RemoteManifest.IsValid())
178   Если (InstalledManifest.IsValid())
180     Объявляет — TSet<FString> Tags;
181     Записывает в DonwloadSize значение (double)RemoteManifest->GetDeltaDownloadSize(Tags, InstalledManifest.ToSharedRef())
183   Иначе
185     Записывает в DonwloadSize значение (double)RemoteManifest->GetDownloadSize()
189 Объявляет — double DonwloadSizeMB = FUnitConversion::Convert(DonwloadSize, EUnit::Bytes, EUnit::Megabytes);
190 Возвращает (float)DonwloadSizeMB
```

<a id="sym-693672"></a>

## UMobilePendingContent::GetRequiredDiskSpace

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 193 · function

```
float UMobilePendingContent::GetRequiredDiskSpace()
```

AST · строки 193–203

```
195 Если (RemoteManifest.IsValid())
197   Объявляет — double BuildSize = (double)RemoteManifest->GetBuildSize();
198   Объявляет — double BuildSizeMB = FUnitConversion::Convert(BuildSize, EUnit::Bytes, EUnit::Megabytes);
199   Возвращает (float)BuildSizeMB
202 Возвращает 0.0f
```

<a id="sym-693673"></a>

## UMobilePendingContent::GetDownloadSpeed

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 205 · function

```
float UMobilePendingContent::GetDownloadSpeed()
```

AST · строки 205–214

```
207 Если (Installer.IsValid())
209   Объявляет — double SpeedBytes = (double)Installer->GetDownloadSpeed();
210   Объявляет — double SpeedMB = FUnitConversion::Convert(SpeedBytes, EUnit::Bytes, EUnit::Megabytes);
211   Возвращает (float)SpeedMB
213 Возвращает 0.0f
```

<a id="sym-693674"></a>

## UMobilePendingContent::GetTotalDownloadedSize

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 216 · function

```
float UMobilePendingContent::GetTotalDownloadedSize()
```

AST · строки 216–225

```
218 Если (Installer.IsValid())
220   Объявляет — double SizeBytes = (double)Installer->GetTotalDownloaded();
221   Объявляет — double SizeMB = FUnitConversion::Convert(SizeBytes, EUnit::Bytes, EUnit::Megabytes);
222   Возвращает (float)SizeMB
224 Возвращает 0.0f
```

<a id="sym-693675"></a>

## UMobilePendingContent::GetDownloadStatusText

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 227 · function

```
FText UMobilePendingContent::GetDownloadStatusText()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–236

```
235 Возвращает FText::GetEmpty()
```

<a id="sym-693676"></a>

## UMobilePendingContent::GetInstallProgress

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 238 · function

```
float UMobilePendingContent::GetInstallProgress()
```

AST · строки 238–245

```
240 Если (Installer.IsValid())
242   Возвращает Installer->GetUpdateProgress()
244 Возвращает 0.0f
```

<a id="sym-693677"></a>

## OnInstallComplete

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 247 · function

```
void OnInstallComplete(const IBuildInstallerRef & Installer,UMobilePendingContent * MobilePendingContent,FOnContentInstallSucceeded OnSucceeded,FOnContentInstallFailed OnFailed)
```

AST · строки 247–288

```
249 Если (MobilePendingContent == nullptr)
252   Вызывает UE_LOGF(LogMobilePatchingUtils, Error, "Installation Failed. MobilePendingContent is null")
253   Завершает вызов без значения
256 Если (Installer->CompletedSuccessfully())
258   Объявляет — IBuildPatchServicesModule* BuildPatchServices = GetBuildPatchServices();
259   Объявляет — FString ManifestFilename = FPaths::GetCleanFilename(MobilePendingContent->RemoteManifestURL);
260   Объявляет — FString ManifestFullFilename = MobilePendingContent->InstallDir / ManifestFilename;
262   Если (!BuildPatchServices->SaveManifestToFile(ManifestFullFilename, MobilePendingContent->RemoteManifest.ToSharedRef()))
264     Вызывает UE_LOGF(LogMobilePatchingUtils, Error, "Failed to save manifest to disk. %ls", *ManifestFullFilename)
268   Записывает в MobilePendingContent->InstalledManifest значение MobilePendingContent->RemoteManifest
269   Вызывает OnSucceeded.ExecuteIfBound()
271 Иначе
273   Объявляет — EBuildPatchInstallError ErrorCode = EBuildPatchInstallError::NumInstallErrors;
274   Объявляет — FText ErrorText = LOCTEXT("Error_Unknown", "An unknown error ocurred");
276   Если (MobilePendingContent->Installer.IsValid())
278     Записывает в ErrorText значение MobilePendingContent->Installer->GetErrorText()
279     Записывает в ErrorCode значение MobilePendingContent->Installer->GetErrorType()
282   Вызывает UE_LOGF(LogMobilePatchingUtils, Error, "Installation Failed. Code %d Msg: %ls", (int32)ErrorCode, *ErrorText.ToString())
283   Вызывает OnFailed.ExecuteIfBound(ErrorText, (int32)ErrorCode)
287 Вызывает MobilePendingContent->Installer.Reset()
```

<a id="sym-693678"></a>

## UMobilePendingContent::StartInstall

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 290 · function

```
void UMobilePendingContent::StartInstall(FOnContentInstallSucceeded OnSucceeded,FOnContentInstallFailed OnFailed)
```

AST · строки 290–312

```
292 Объявляет — const FString StageDir = GetStagingDir();
293 Объявляет — IBuildPatchServicesModule* BuildPatchServices = GetBuildPatchServices();
295 Объявляет — float DownloadSize = GetDownloadSize();
296 Объявляет — float RequiredDiskSpace = GetRequiredDiskSpace();
297 Объявляет — float DiskFreeSpace = GetDiskFreeSpace();
298 Вызывает UE_LOGF(LogMobilePatchingUtils, Log, "Download size = %.2f MB", DownloadSize)
299 Вызывает UE_LOGF(LogMobilePatchingUtils, Log, "Required disk space = %.2f MB", RequiredDiskSpace)
300 Вызывает UE_LOGF(LogMobilePatchingUtils, Log, "Disk free space = %.2f MB", DiskFreeSpace)
302 Объявляет — TArray<BuildPatchServices::FInstallerAction> InstallerActions;
303 Вызывает InstallerActions.Add(BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(InstalledManifest, RemoteManifest.ToSharedRef(), TSet<FString>()))
305 Объявляет — BuildPatchServices::FBuildInstallerConfiguration Configuration(MoveTemp(InstallerActions));
306 Записывает в Configuration.StagingDirectory значение StageDir
307 Записывает в Configuration.CloudDirectories значение { CloudURL }
308 Записывает в Configuration.InstallDirectory значение InstallDir
310 Записывает в Installer значение BuildPatchServices->CreateBuildInstaller(Configuration, FBuildPatchInstallerDelegate::CreateStatic(OnInstallComplete, this, OnSucceeded, OnFailed))
311 Вызывает Installer->StartInstallation()
```

<a id="sym-693679"></a>

## UMobilePendingContent::BeginDestroy

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 314 · function

```
void UMobilePendingContent::BeginDestroy()
```

AST · строки 314–323

```
316 Вызывает Super::BeginDestroy()
318 Если (Installer.IsValid())
320   Вызывает Installer->CancelInstall()
321   Вызывает Installer.Reset()
```

<a id="sym-693680"></a>

## OnRemoteManifestReady

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 325 · function

```
void OnRemoteManifestReady(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bSucceeded,UMobilePendingContent * MobilePendingContent,FOnRequestContentSucceeded OnSucceeded,FOnRequestContentFailed OnFailed)
```

AST с фрагментами · строки 325–372

```
327 Объявляет — ERequestContentError ErrorCode = ERequestContentError::NoError;
328 Операция — ON_SCOPE_EXIT { if (ErrorCode != ERequestContentError::NoError) { FText ErrorText = GetRequestContentErrorText(ErrorCode); UE_LOGF(LogMobilePatchingUtils, Error, "ErrorText: %ls. Code %d", *ErrorText.ToString(), (int32)ErrorCode); OnFailed.ExecuteIfBound(ErrorText, (int32)ErrorCode); } }
338 Если (MobilePendingContent)
342   Вызывает MobilePendingContent->RemoveFromRoot()
345 Если (!bSucceeded || !Response.IsValid())
347   Записывает в ErrorCode значение ERequestContentError::FailedToDownloadManifestNoResponse
348   Завершает вызов без значения
351 Объявляет — int32 ResponseCode = Response->GetResponseCode();
352 Если (!EHttpResponseCodes::IsOk(ResponseCode))
354   Вызывает UE_LOGF(LogMobilePatchingUtils, Error, "Failed to download manifest. ResponseCode = %d, ResponseMsg = %ls", ResponseCode, *Response->GetContentAsString())
355   Записывает в ErrorCode значение ERequestContentError::FailedToDownloadManifest
356   Завершает вызов без значения
359 Объявляет — IBuildPatchServicesModule* BuildPatchServices = GetBuildPatchServices();
360 Объявляет — IBuildManifestPtr RemoteManifest = BuildPatchServices->MakeManifestFromData(Response->GetContent());
361 Если (!RemoteManifest.IsValid())
363   Записывает в ErrorCode значение ERequestContentError::FailedToReadManifest
364   Завершает вызов без значения
367 Если (MobilePendingContent)
369   Записывает в MobilePendingContent->RemoteManifest значение RemoteManifest
370   Вызывает OnSucceeded.ExecuteIfBound(MobilePendingContent)
```

<a id="sym-693681"></a>

## GetInstalledManifest

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 374 · function

```
IBuildManifestPtr GetInstalledManifest(const FString & InstallDirectory)
```

AST · строки 374–390

```
376 Объявляет — IBuildManifestPtr InstalledManifest;
378 Объявляет — FString FullInstallDir = FPaths::ProjectPersistentDownloadDir() / InstallDirectory;
379 Объявляет — TArray<FString> InstalledManifestNames;
380 Вызывает IFileManager::Get().FindFiles(InstalledManifestNames, *(FullInstallDir / TEXT("*.manifest")), true, false)
382 Если (InstalledManifestNames.Num())
384   Объявляет — const FString& InstalledManifestName = InstalledManifestNames[0];
385   Объявляет — IBuildPatchServicesModule* BuildPatchServices = GetBuildPatchServices();
386   Записывает в InstalledManifest значение BuildPatchServices->LoadManifestFromFile(FullInstallDir / InstalledManifestName)
389 Возвращает InstalledManifest
```

<a id="sym-693682"></a>

## UMobilePatchingLibrary::GetInstalledContent

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 392 · function

```
UMobileInstalledContent * UMobilePatchingLibrary::GetInstalledContent(const FString & InstallDirectory)
```

AST · строки 392–405

```
394 Объявляет — UMobileInstalledContent* InstalledContent = nullptr;
396 Объявляет — IBuildManifestPtr InstalledManifest = GetInstalledManifest(InstallDirectory);
397 Если (InstalledManifest.IsValid())
399   Записывает в InstalledContent значение NewObject<UMobileInstalledContent>()
400   Записывает в InstalledContent->InstallDir значение FPaths::ProjectPersistentDownloadDir() / InstallDirectory
401   Записывает в InstalledContent->InstalledManifest значение InstalledManifest
404 Возвращает InstalledContent
```

<a id="sym-693683"></a>

## UMobilePatchingLibrary::RequestContent

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 407 · function

```
void UMobilePatchingLibrary::RequestContent(const FString & RemoteManifestURL,const FString & CloudURL,const FString & InstallDirectory,FOnRequestContentSucceeded OnSucceeded,FOnRequestContentFailed OnFailed)
```

AST с фрагментами · строки 407–452

```
409 Объявляет — ERequestContentError ErrorCode = ERequestContentError::NoError;
410 Операция — ON_SCOPE_EXIT { if (ErrorCode != ERequestContentError::NoError) { FText ErrorText = GetRequestContentErrorText(ErrorCode); UE_LOGF(LogMobilePatchingUtils, Error, "ErrorText: %ls. Code %d", *ErrorText.ToString(), (int32)ErrorCode); OnFailed.ExecuteIfBound(ErrorText, (int32)ErrorCode); } }
420 Если (InstallDirectory.IsEmpty())
422   Записывает в ErrorCode значение ERequestContentError::InvalidInstallationDirectory
423   Завершает вызов без значения
426 Если (RemoteManifestURL.IsEmpty())
428   Записывает в ErrorCode значение ERequestContentError::InvalidManifestURL
429   Завершает вызов без значения
432 Если (CloudURL.IsEmpty())
434   Записывает в ErrorCode значение ERequestContentError::InvalidCloudURL
435   Завершает вызов без значения
438 Объявляет — UMobilePendingContent* MobilePendingContent = NewObject<UMobilePendingContent>();
439 Записывает в MobilePendingContent->InstallDir значение FPaths::ProjectPersistentDownloadDir() / InstallDirectory
440 Записывает в MobilePendingContent->RemoteManifestURL значение RemoteManifestURL
441 Записывает в MobilePendingContent->CloudURL значение CloudURL
442 Записывает в MobilePendingContent->InstalledManifest значение GetInstalledManifest(InstallDirectory)
444 Вызывает MobilePendingContent->AddToRoot()
447 Объявляет — TSharedRef<class IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
448 Вызывает HttpRequest->OnProcessRequestComplete().BindStatic(OnRemoteManifestReady, MobilePendingContent, OnSucceeded, OnFailed)
449 Вызывает HttpRequest->SetURL(*RemoteManifestURL)
450 Вызывает HttpRequest->SetVerb(TEXT("GET"))
451 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-693684"></a>

## UMobilePatchingLibrary::HasActiveWiFiConnection

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 454 · function

```
bool UMobilePatchingLibrary::HasActiveWiFiConnection()
```

Возвращает результат FPlatformMisc::HasActiveWiFiConnection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает FPlatformMisc::HasActiveWiFiConnection()
```

<a id="sym-693685"></a>

## UMobilePatchingLibrary::GetActiveDeviceProfileName

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 459 · function

```
FString UMobilePatchingLibrary::GetActiveDeviceProfileName()
```

AST · строки 459–464

```
461 Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().GetActiveProfile();
462 Вызывает check(DeviceProfile)
463 Возвращает DeviceProfile->GetName()
```

<a id="sym-693686"></a>

## UMobilePatchingLibrary::GetSupportedPlatformNames

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.cpp, строка 466 · function

```
TArray<FString> UMobilePatchingLibrary::GetSupportedPlatformNames()
```

AST · строки 466–471

```
468 Объявляет — TArray<FString> Result;
469 Вызывает FPlatformMisc::GetValidTargetPlatforms(Result)
470 Возвращает Result
```

<a id="sym-693687"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 12 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnContentInstallSucceeded)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentInstallSucceeded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-693688"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 13 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnContentInstallFailed,FText,ErrorText,int32,ErrorCode)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentInstallFailed,FText,ErrorText,int32,ErrorCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-693689"></a>

## UMobileInstalledContent::GetDiskFreeSpace

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 23 · prototype

```
UE_API float UMobileInstalledContent::GetDiskFreeSpace()
```

[Разбор связанной реализации](symbols-0694.md#sym-693669)

Комментарий исходника

```
Get the disk free space in megabytes where content is installed
```

<a id="sym-693690"></a>

## UMobileInstalledContent::GetInstalledContentSize

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 27 · prototype

```
UE_API float UMobileInstalledContent::GetInstalledContentSize()
```

[Разбор связанной реализации](symbols-0694.md#sym-693668)

Комментарий исходника

```
Get the installed content size in megabytes
```

<a id="sym-693691"></a>

## UMobileInstalledContent::Mount

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 35 · prototype

```
UE_API bool UMobileInstalledContent::Mount(int32 PakOrder,const FString & MountPoint)
```

[Разбор связанной реализации](symbols-0694.md#sym-693670)

Комментарий исходника

```
Mount installed content
@param	PakOrder : Content pak priority
@param	MountPoint : Path to mount the pak at
```

<a id="sym-693692"></a>

## UMobilePendingContent::GetDownloadSize

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 52 · prototype

```
UE_API float UMobilePendingContent::GetDownloadSize()
```

[Разбор связанной реализации](symbols-0694.md#sym-693671)

Комментарий исходника

```
Get the total download size for this content installation
```

<a id="sym-693693"></a>

## UMobilePendingContent::GetRequiredDiskSpace

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 56 · prototype

```
UE_API float UMobilePendingContent::GetRequiredDiskSpace()
```

[Разбор связанной реализации](symbols-0694.md#sym-693672)

Комментарий исходника

```
Get the required disk space in megabytes for this content installation
```

<a id="sym-693694"></a>

## UMobilePendingContent::GetTotalDownloadedSize

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 60 · prototype

```
UE_API float UMobilePendingContent::GetTotalDownloadedSize()
```

[Разбор связанной реализации](symbols-0694.md#sym-693674)

Комментарий исходника

```
Get the total downloaded size in megabytes. Valid during installation
```

<a id="sym-693695"></a>

## UMobilePendingContent::GetDownloadSpeed

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 64 · prototype

```
UE_API float UMobilePendingContent::GetDownloadSpeed()
```

[Разбор связанной реализации](symbols-0694.md#sym-693673)

Комментарий исходника

```
Get the current download speed in megabytes per second. Valid during installation
```

<a id="sym-693696"></a>

## UMobilePendingContent::GetDownloadStatusText

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 69 · prototype

```
UE_API FText UMobilePendingContent::GetDownloadStatusText()
```

[Разбор связанной реализации](symbols-0694.md#sym-693675)

Комментарий исходника

```
DEPRECATED. GetDownloadStatusText has been deprecated. It will no longer be supported in the future
```

<a id="sym-693697"></a>

## UMobilePendingContent::GetInstallProgress

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 73 · prototype

```
UE_API float UMobilePendingContent::GetInstallProgress()
```

[Разбор связанной реализации](symbols-0694.md#sym-693676)

Комментарий исходника

```
Get the current installation progress. Between 0 and 1 for known progress, or less than 0 for unknown progress
```

<a id="sym-693698"></a>

## UMobilePendingContent::StartInstall

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 82 · prototype

```
UE_API void UMobilePendingContent::StartInstall(FOnContentInstallSucceeded OnSucceeded,FOnContentInstallFailed OnFailed)
```

[Разбор связанной реализации](symbols-0694.md#sym-693678)

Комментарий исходника

```
Attempt to download and install remote content.
User can choose to mount installed content into the game.
@param	OnSucceeded: Callback on installation success. 
@param	OnFailed: Callback on installation fail. Will return error message text and error integer code
```

<a id="sym-693699"></a>

## UMobilePendingContent::BeginDestroy

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 85 · prototype

```
UE_API void UMobilePendingContent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0694.md#sym-693679)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-693700"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 110 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnRequestContentSucceeded,UMobilePendingContent *,MobilePendingContent)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestContentSucceeded,UMobilePendingContent *,MobilePendingContent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-693701"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 111 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnRequestContentFailed,FText,ErrorText,int32,ErrorCode)
```

Явное объявление · строки 111–111

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestContentFailed,FText,ErrorText,int32,ErrorCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-693702"></a>

## UMobilePatchingLibrary::GetInstalledContent

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 124 · prototype

```
UE_API UMobileInstalledContent * UMobilePatchingLibrary::GetInstalledContent(const FString & InstallDirectory)
```

[Разбор связанной реализации](symbols-0694.md#sym-693682)

Комментарий исходника

```
Get the installed content. Will return non-null object if there is an installed content at specified directory
User can choose to mount installed content into the game
```

<a id="sym-693703"></a>

## UMobilePatchingLibrary::RequestContent

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 137 · prototype

```
UE_API void UMobilePatchingLibrary::RequestContent(const FString & RemoteManifestURL,const FString & CloudURL,const FString & InstallDirectory,FOnRequestContentSucceeded OnSucceeded,FOnRequestContentFailed OnFailed)
```

[Разбор связанной реализации](symbols-0694.md#sym-693683)

Комментарий исходника

```
Attempt to download manifest file using specified manifest URL. 
On success it will return an object that represents remote content. This object can be queried for additional information, like total content size, download size, etc.
User can choose to download and install remote content.
@param	RemoteManifestURL : URL from where manifest file can be downloaded. (http://my-server.com/awesomecontent.manifest)
@param	CloudURL :  URL from where content chunk data can be downloaded. (http://my-server.com/awesomecontent/clouddir)
@param	InstallDirectory: Relative directory to where downloaded content should be installed (MyContent/AwesomeContent)
@param	OnSucceeded: Callback on manifest download success. Will return object that represents remote content 
@param	OnFailed: Callback on manifest download fail. Will return error message text and error integer code
```

<a id="sym-693704"></a>

## UMobilePatchingLibrary::HasActiveWiFiConnection

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 141 · prototype

```
UE_API bool UMobilePatchingLibrary::HasActiveWiFiConnection()
```

[Разбор связанной реализации](symbols-0694.md#sym-693684)

Комментарий исходника

```
Whether WiFi connection is currently available
```

<a id="sym-693705"></a>

## UMobilePatchingLibrary::GetActiveDeviceProfileName

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 145 · prototype

```
UE_API FString UMobilePatchingLibrary::GetActiveDeviceProfileName()
```

[Разбор связанной реализации](symbols-0694.md#sym-693685)

Комментарий исходника

```
Get the name of currently selected device profile name
```

<a id="sym-693706"></a>

## UMobilePatchingLibrary::GetSupportedPlatformNames

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingLibrary.h, строка 149 · prototype

```
UE_API TArray<FString> UMobilePatchingLibrary::GetSupportedPlatformNames()
```

[Разбор связанной реализации](symbols-0694.md#sym-693686)

Комментарий исходника

```
Get the list of supported platform names on this device. Example: Android_ETC2, Android_ASTC
```

<a id="sym-693707"></a>

## FMobilePatchingUtilsModule::StartupModule

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingUtils.cpp, строка 8 · function

```
void FMobilePatchingUtilsModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-693708"></a>

## FMobilePatchingUtilsModule::ShutdownModule

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/Private/MobilePatchingUtils.cpp, строка 12 · function

```
void FMobilePatchingUtilsModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-693709"></a>

## UMVVMFontConversionLibrary::Conv_SetScalarParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 10 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetScalarParameter(FSlateFontInfo Font,FName ParameterName,float Value)
```

AST · строки 10–18

```
12 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr))
14   Вызывает DynamicMaterial->SetScalarParameterValue(ParameterName, Value)
17 Возвращает Font
```

<a id="sym-693710"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 20 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameter(FSlateFontInfo Font,FName ParameterName,FLinearColor Value)
```

AST · строки 20–28

```
22 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr))
24   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Value)
27 Возвращает Font
```

<a id="sym-693711"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameter_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 30 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameter_FColor(FSlateFontInfo Font,FName ParameterName,FColor Value)
```

AST · строки 30–39

```
32 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr))
34   Объявляет — FLinearColor Color(Value);
35   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Color)
38 Возвращает Font
```

<a id="sym-693712"></a>

## UMVVMFontConversionLibrary::Conv_SetTextureParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 41 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetTextureParameter(FSlateFontInfo Font,FName ParameterName,UTexture * Value)
```

AST · строки 41–49

```
43 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr))
45   Вызывает DynamicMaterial->SetTextureParameterValue(ParameterName, Value)
48 Возвращает Font
```

<a id="sym-693713"></a>

## UMVVMFontConversionLibrary::Conv_SetScalarParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 51 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetScalarParameterMID(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,float Value)
```

AST · строки 51–59

```
53 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr, Material))
55   Вызывает DynamicMaterial->SetScalarParameterValue(ParameterName, Value)
58 Возвращает Font
```

<a id="sym-693714"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 61 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameterMID(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,FLinearColor Value)
```

AST · строки 61–69

```
63 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr, Material))
65   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Value)
68 Возвращает Font
```

<a id="sym-693715"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameterMID_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 71 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameterMID_FColor(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,FColor Value)
```

AST · строки 71–80

```
73 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr, Material))
75   Объявляет — FLinearColor Color(Value);
76   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Color)
79 Возвращает Font
```

<a id="sym-693716"></a>

## UMVVMFontConversionLibrary::Conv_SetTextureParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 82 · function

```
FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetTextureParameterMID(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,UTexture * Value)
```

AST · строки 82–90

```
84 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Font, nullptr, Material))
86   Вызывает DynamicMaterial->SetTextureParameterValue(ParameterName, Value)
89 Возвращает Font
```

<a id="sym-693717"></a>

## UMVVMFontConversionLibrary::TryGetDynamicMaterial

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMFontConversionLibrary.cpp, строка 92 · function

```
UMaterialInstanceDynamic * UMVVMFontConversionLibrary::TryGetDynamicMaterial(FSlateFontInfo & InFont,UObject * InOuter,UMaterialInterface * InTargetMaterial)
```

AST · строки 92–120

```
94 Объявляет — UMaterialInterface* SourceMaterial = Cast<UMaterialInterface>(InFont.FontMaterial);
97 Объявляет — UMaterialInterface* DesiredMaterial = nullptr;
98 Если (InTargetMaterial)
100   Записывает в DesiredMaterial значение InTargetMaterial
102 Иначе
104   Записывает в DesiredMaterial значение SourceMaterial
107 Если (DesiredMaterial)
109   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(DesiredMaterial);
111   Если ( !DynamicMaterial )
113     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(DesiredMaterial, InOuter)
114     Записывает в InFont.FontMaterial значение DynamicMaterial
116   Возвращает DynamicMaterial
119 Возвращает nullptr
```

<a id="sym-693718"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 10 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameter(FSlateBrush Brush,FName ParameterName,float Value)
```

AST · строки 10–18

```
12 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr))
14   Вызывает DynamicMaterial->SetScalarParameterValue(ParameterName, Value)
17 Возвращает Brush
```

<a id="sym-693719"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 20 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter(FSlateBrush Brush,FName ParameterName,FLinearColor Value)
```

AST · строки 20–28

```
22 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr))
24   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Value)
27 Возвращает Brush
```

<a id="sym-693720"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 30 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter_FColor(FSlateBrush Brush,FName ParameterName,FColor Value)
```

AST · строки 30–39

```
32 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr))
34   Объявляет — FLinearColor Color(Value);
35   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Color)
38 Возвращает Brush
```

<a id="sym-693721"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 41 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameter(FSlateBrush Brush,FName ParameterName,UTexture * Value)
```

AST · строки 41–49

```
43 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr))
45   Вызывает DynamicMaterial->SetTextureParameterValue(ParameterName, Value)
48 Возвращает Brush
```

<a id="sym-693722"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 51 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameterMID(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,float Value)
```

AST · строки 51–59

```
53 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr, Material))
55   Вызывает DynamicMaterial->SetScalarParameterValue(ParameterName, Value)
58 Возвращает Brush
```

<a id="sym-693723"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 61 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,FLinearColor Value)
```

AST · строки 61–69

```
63 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr, Material))
65   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Value)
68 Возвращает Brush
```

<a id="sym-693724"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 71 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID_FColor(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,FColor Value)
```

AST · строки 71–80

```
73 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr, Material))
75   Объявляет — FLinearColor Color(Value);
76   Вызывает DynamicMaterial->SetVectorParameterValue(ParameterName, Color)
79 Возвращает Brush
```

<a id="sym-693725"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 82 · function

```
FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameterMID(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,UTexture * Value)
```

AST · строки 82–90

```
84 Если (UMaterialInstanceDynamic* DynamicMaterial = TryGetDynamicMaterial(Brush, nullptr, Material))
86   Вызывает DynamicMaterial->SetTextureParameterValue(ParameterName, Value)
89 Возвращает Brush
```

<a id="sym-693726"></a>

## UMVVMSlateBrushConversionLibrary::TryGetDynamicMaterial

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.cpp, строка 92 · function

```
UMaterialInstanceDynamic * UMVVMSlateBrushConversionLibrary::TryGetDynamicMaterial(FSlateBrush & InBrush,UObject * InOuter,UMaterialInterface * InTargetMaterial)
```

AST · строки 92–120

```
94 Объявляет — UMaterialInterface* SourceMaterial = Cast<UMaterialInterface>(InBrush.GetResourceObject());
97 Объявляет — UMaterialInterface* DesiredMaterial = nullptr;
98 Если (InTargetMaterial)
100   Записывает в DesiredMaterial значение InTargetMaterial
102 Иначе
104   Записывает в DesiredMaterial значение SourceMaterial
107 Если (DesiredMaterial)
109   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(DesiredMaterial);
111   Если ( !DynamicMaterial )
113     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(DesiredMaterial, InOuter)
114     Вызывает InBrush.SetResourceObject(DynamicMaterial)
116   Возвращает DynamicMaterial
119 Возвращает nullptr
```

<a id="sym-693727"></a>

## FMVVMNumericImplicitConverter::CanConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ImplicitConverters/MVVMNumericImplicitConverter.cpp, строка 12 · function

```
bool FMVVMNumericImplicitConverter::CanConvertImplicitly(const FProperty * Source,const FProperty * Destination)
```

AST · строки 12–30

```
14 Объявляет — const FNumericProperty* SourceNumericProperty = CastField<const FNumericProperty>(Source);
15 Объявляет — const FNumericProperty* DestinationNumericProperty = CastField<const FNumericProperty>(Destination);
16 Если (SourceNumericProperty && DestinationNumericProperty)
18   Объявляет — const bool bSameType = Destination->SameType(Source);
19   Объявляет — const bool bBothFloatingPoint = SourceNumericProperty->IsFloatingPoint() && DestinationNumericProperty->IsFloatingPoint();
20   Ветка препроцессора — #if UE_MVVM_ALLOW_AUTO_INTEGRAL_CONVERSION
21     Объявляет — const bool bBothIntegral = SourceNumericProperty->IsInteger() && DestinationNumericProperty->IsInteger();
22     Объявляет — const bool bOneIsEnum = SourceNumericProperty->IsEnum() || DestinationNumericProperty->IsEnum();
23     Возвращает !bSameType && (bBothFloatingPoint || (bBothIntegral && !bOneIsEnum))
24     Ветка препроцессора — #else
25       Возвращает !bSameType && bBothFloatingPoint
29 Возвращает false
```

<a id="sym-693728"></a>

## FMVVMNumericImplicitConverter::ConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/ImplicitConverters/MVVMNumericImplicitConverter.cpp, строка 32 · function

```
void FMVVMNumericImplicitConverter::ConvertImplicitly(const FProperty * Source,const FProperty * Destination,void * Data)
```

AST с фрагментами · строки 32–59

```
34 Объявляет — const FNumericProperty* SourceNumericProperty = CastField<const FNumericProperty>(Source);
35 Объявляет — const FNumericProperty* DestinationNumericProperty = CastField<const FNumericProperty>(Destination);
36 Если (SourceNumericProperty && DestinationNumericProperty)
38   Если (SourceNumericProperty->IsFloatingPoint() && DestinationNumericProperty->IsFloatingPoint())
41     Объявляет — const void* SrcElemValue = static_cast<const uint8*>(Data);
42     Объявляет — void* DestElemValue = static_cast<uint8*>(Data);
44     Объявляет — const double Value = SourceNumericProperty->GetFloatingPointPropertyValue(SrcElemValue);
45     Вызывает DestinationNumericProperty->SetFloatingPointPropertyValue(DestElemValue, Value)
47   Ветка препроцессора — #if UE_MVVM_ALLOW_AUTO_INTEGRAL_CONVERSION
48     Объявляет — else if (SourceNumericProperty->IsInteger() && DestinationNumericProperty->IsInteger())
51     Объявляет — const void* SrcElemValue = static_cast<const uint8*>(Data);
52     Объявляет — void* DestElemValue = static_cast<uint8*>(Data);
54     Объявляет — const int64 Value = SourceNumericProperty->GetSignedIntPropertyValue(SrcElemValue);
55     Вызывает DestinationNumericProperty->SetIntPropertyValue(DestElemValue, Value)
```

<a id="sym-693729"></a>

## UE::MVVM::BindingHelper::Private::IsValidCommon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 27 · function

```
bool UE::MVVM::BindingHelper::Private::IsValidCommon(const UFunction * InFunction)
```

AST · строки 27–44

```
29 Объявляет — bool bResult = InFunction != nullptr && !InFunction->HasAnyFunctionFlags(FUNC_Net | FUNC_Event | FUNC_EditorOnly) && InFunction->HasAllFunctionFlags(FUNC_BlueprintCallable);
33 Ветка препроцессора — #if WITH_EDITOR
34   Если (bResult)
36     Если (InFunction->HasMetaData(NAME_DeprecatedFunction))
38       Записывает в bResult значение false
43 Возвращает bResult
```

<a id="sym-693730"></a>

## UE::MVVM::BindingHelper::IsValidForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 48 · function

```
bool UE::MVVM::BindingHelper::IsValidForSourceBinding(const FProperty * InProperty)
```

AST · строки 48–54

```
50 Возвращает InProperty != nullptr && InProperty->ArrayDim == 1 && !InProperty->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly) && InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable)
```

<a id="sym-693731"></a>

## UE::MVVM::BindingHelper::IsValidForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 57 · function

```
bool UE::MVVM::BindingHelper::IsValidForDestinationBinding(const FProperty * InProperty)
```

AST · строки 57–63

```
59 Возвращает InProperty != nullptr && InProperty->ArrayDim == 1 && !InProperty->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly | CPF_BlueprintReadOnly) && InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable)
```

<a id="sym-693732"></a>

## UE::MVVM::BindingHelper::IsValidForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 66 · function

```
bool UE::MVVM::BindingHelper::IsValidForSourceBinding(const UFunction * InFunction)
```

AST · строки 66–73

```
69 Возвращает Private::IsValidCommon(InFunction) && InFunction->HasAllFunctionFlags(FUNC_Const) && InFunction->NumParms == 1 && GetReturnProperty(InFunction) != nullptr
```

<a id="sym-693733"></a>

## UE::MVVM::BindingHelper::IsValidForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 76 · function

```
bool UE::MVVM::BindingHelper::IsValidForDestinationBinding(const UFunction * InFunction)
```

AST · строки 76–85

```
81 Возвращает Private::IsValidCommon(InFunction) && !InFunction->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure) && InFunction->NumParms == 1 && GetFirstArgumentProperty(InFunction) != nullptr
```

<a id="sym-693734"></a>

## UE::MVVM::BindingHelper::IsValidForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 88 · function

```
bool UE::MVVM::BindingHelper::IsValidForSourceBinding(const FMVVMConstFieldVariant InVariant)
```

AST · строки 88–99

```
90 Если (InVariant.IsProperty())
92   Возвращает IsValidForSourceBinding(InVariant.GetProperty())
94 Иначе
94   Если (InVariant.IsFunction())
96     Возвращает IsValidForSourceBinding(InVariant.GetFunction())
98 Возвращает false
```

<a id="sym-693735"></a>

## UE::MVVM::BindingHelper::IsValidForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 102 · function

```
bool UE::MVVM::BindingHelper::IsValidForDestinationBinding(const FMVVMConstFieldVariant InVariant)
```

AST · строки 102–113

```
104 Если (InVariant.IsProperty())
106   Возвращает IsValidForDestinationBinding(InVariant.GetProperty())
108 Иначе
108   Если (InVariant.IsFunction())
110     Возвращает IsValidForDestinationBinding(InVariant.GetFunction())
112 Возвращает false
```

<a id="sym-693736"></a>

## UE::MVVM::BindingHelper::IsValidForEventBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 116 · function

```
bool UE::MVVM::BindingHelper::IsValidForEventBinding(const FMVVMConstFieldVariant InVariant)
```

AST · строки 116–128

```
118 Если (InVariant.IsProperty())
121   Возвращает IsValidForDestinationBinding(InVariant.GetProperty())
123 Иначе
123   Если (InVariant.IsFunction())
125     Возвращает IsValidForEventBinding(InVariant.GetFunction())
127 Возвращает false
```

<a id="sym-693737"></a>

## UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 131 · function

```
bool UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion(const UFunction * InFunction)
```

AST · строки 131–142

```
133 Если (Private::IsValidCommon(InFunction) && (InFunction->HasAllFunctionFlags(FUNC_Static) || InFunction->HasAllFunctionFlags(FUNC_Const | FUNC_BlueprintPure)) && InFunction->NumParms <= 2)
137   Объявляет — const FProperty* ReturnProperty = GetReturnProperty(InFunction);
138   Объявляет — const FProperty* FirstArgumentProperty = GetFirstArgumentProperty(InFunction);
139   Возвращает ReturnProperty && FirstArgumentProperty && ReturnProperty != FirstArgumentProperty
141 Возвращает false
```

<a id="sym-693738"></a>

## UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 145 · function

```
bool UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion(const UFunction * InFunction)
```

AST · строки 145–156

```
147 Если (Private::IsValidCommon(InFunction) && (InFunction->HasAllFunctionFlags(FUNC_Static) || InFunction->HasAllFunctionFlags(FUNC_Const | FUNC_BlueprintPure)) && InFunction->NumParms <= 1)
151   Объявляет — const FProperty* ReturnProperty = GetReturnProperty(InFunction);
152   Объявляет — const FProperty* FirstArgumentProperty = GetFirstArgumentProperty(InFunction);
153   Возвращает ReturnProperty && FirstArgumentProperty == nullptr
155 Возвращает false
```

<a id="sym-693739"></a>

## UE::MVVM::BindingHelper::IsValidForDelegateSignatureBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 159 · function

```
bool UE::MVVM::BindingHelper::IsValidForDelegateSignatureBinding(const UFunction * InFunction)
```

AST · строки 159–162

```
161 Возвращает Private::IsValidCommon(InFunction) && InFunction->HasAnyFunctionFlags(FUNC_Delegate | FUNC_BlueprintEvent)
```

<a id="sym-693740"></a>

## UE::MVVM::BindingHelper::IsValidForEventBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 165 · function

```
bool UE::MVVM::BindingHelper::IsValidForEventBinding(const UFunction * InFunction)
```

AST · строки 165–168

```
167 Возвращает Private::IsValidCommon(InFunction) && !InFunction->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure)
```

<a id="sym-693741"></a>

## UE::MVVM::BindingHelper::IsAccessibleDirectlyForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 172 · function

```
bool UE::MVVM::BindingHelper::IsAccessibleDirectlyForSourceBinding(const FProperty * InProperty)
```

AST · строки 172–175

```
174 Возвращает IsValidForSourceBinding(InProperty) && !InProperty->GetBoolMetaData(Private::NAME_BlueprintPrivate)
```

<a id="sym-693742"></a>

## UE::MVVM::BindingHelper::IsAccessibleDirectlyForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 178 · function

```
bool UE::MVVM::BindingHelper::IsAccessibleDirectlyForDestinationBinding(const FProperty * InProperty)
```

AST · строки 178–181

```
180 Возвращает IsValidForDestinationBinding(InProperty) && !InProperty->GetBoolMetaData(Private::NAME_BlueprintPrivate)
```

<a id="sym-693743"></a>

## UE::MVVM::BindingHelper::IsAccessibleWithGetterForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 184 · function

```
bool UE::MVVM::BindingHelper::IsAccessibleWithGetterForSourceBinding(const FProperty * InProperty)
```

AST · строки 184–187

```
186 Возвращает IsValidForSourceBinding(InProperty) && InProperty->HasMetaData(Private::NAME_BlueprintGetter)
```

<a id="sym-693744"></a>

## UE::MVVM::BindingHelper::IsAccessibleWithSetterForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 190 · function

```
bool UE::MVVM::BindingHelper::IsAccessibleWithSetterForDestinationBinding(const FProperty * InProperty)
```

AST · строки 190–193

```
192 Возвращает IsValidForSourceBinding(InProperty) && InProperty->HasMetaData(Private::NAME_BlueprintSetter)
```

<a id="sym-693745"></a>

## UE::MVVM::BindingHelper::GetDelegateSignatureName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 196 · function

```
FName UE::MVVM::BindingHelper::GetDelegateSignatureName(FName InGraphName)
```

AST · строки 196–202

```
198 Объявляет — TStringBuilder<512> StringBuilder;
199 Операция — StringBuilder << InGraphName.ToString()
200 Операция — StringBuilder << HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX
201 Возвращает FName(StringBuilder.ToString())
```

<a id="sym-693746"></a>

## UE::MVVM::BindingHelper::FindFieldByName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 204 · function

```
FMVVMFieldVariant UE::MVVM::BindingHelper::FindFieldByName(const UStruct * Container,FMVVMBindingName BindingName)
```

AST · строки 204–221

```
206 Если (Container)
208   Если (const UClass* Class = Cast<const UClass>(Container))
210     Если (UFunction* Function = Class->FindFunctionByName(BindingName.ToName()))
212       Возвращает FMVVMFieldVariant(Function)
215   Если (FProperty* Property = PropertyAccessUtil::FindPropertyByName(BindingName.ToName(), Container))
217     Возвращает FMVVMFieldVariant(Property)
220 Возвращает FMVVMFieldVariant()
```

<a id="sym-693747"></a>

## UE::MVVM::BindingHelper::Private::TryGetPropertyTypeCommon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 226 · function

```
FText UE::MVVM::BindingHelper::Private::TryGetPropertyTypeCommon(const FProperty * InProperty)
```

AST · строки 226–254

```
228 Если (InProperty == nullptr)
230   Возвращает LOCTEXT("PropertyInvalid", "The property is invalid.")
233 Если (InProperty->ArrayDim != 1)
235   Возвращает FText::Format(LOCTEXT("PropertyStaticArray", "The property '{0}' is a static array."), FText::FromString(InProperty->GetName()))
238 Если (InProperty->HasAnyPropertyFlags(CPF_Deprecated))
240   Возвращает FText::Format(LOCTEXT("PropertyDeprecated", "The property '{0}' is deprecated."), FText::FromString(InProperty->GetName()))
243 Если (InProperty->HasAnyPropertyFlags(CPF_EditorOnly))
245   Возвращает FText::Format(LOCTEXT("PropertyEditorOnly", "The property '{0}' is only available in the editor."), FText::FromString(InProperty->GetName()))
248 Если (!InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible))
250   Возвращает FText::Format(LOCTEXT("PropertyNotBlueprintVisible", "The property '{0}' is not visible to the Blueprint script."), FText::FromString(InProperty->GetName()))
253 Возвращает FText()
```

<a id="sym-693748"></a>

## UE::MVVM::BindingHelper::Private::TryGetPropertyTypeCommon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 256 · function

```
FText UE::MVVM::BindingHelper::Private::TryGetPropertyTypeCommon(const UFunction * InFunction)
```

AST · строки 256–294

```
258 Если (InFunction == nullptr)
260   Возвращает LOCTEXT("FunctionInvalid", "The function is invalid.")
263 Если (!InFunction->HasAllFunctionFlags(FUNC_BlueprintCallable))
265   Возвращает FText::Format(LOCTEXT("FunctionNotBlueprintCallable", "The function '{0}' is not BlueprintCallable."), FText::FromString(InFunction->GetName()))
268 Если (InFunction->HasAllFunctionFlags(FUNC_Net))
270   Возвращает FText::Format(LOCTEXT("FunctionNetworked", "The function '{0}' is networked."), FText::FromString(InFunction->GetName()))
273 Если (InFunction->HasAllFunctionFlags(FUNC_Event))
276   Возвращает FText::Format(LOCTEXT("FunctionEvent", "The function '{0}' is an event."), FText::FromString(InFunction->GetName()))
279 Если (InFunction->HasAllFunctionFlags(FUNC_EditorOnly))
281   Возвращает FText::Format(LOCTEXT("FunctionEditorOnly", "The function '{0}' is editor only"), FText::FromString(InFunction->GetName()))
284 Ветка препроцессора — #if WITH_EDITOR
286   Если (InFunction->HasMetaData(NAME_DeprecatedFunction))
288     Возвращает FText::Format(LOCTEXT("FunctionDeprecated", "The function '{0}' is deprecated"), FText::FromString(InFunction->GetName()))
293 Возвращает FText()
```

<a id="sym-693749"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 297 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(const FProperty * Property)
```

AST · строки 297–306

```
299 Объявляет — FText Result = Private::TryGetPropertyTypeCommon(Property);
300 Если (!Result.IsEmpty())
302   Возвращает MakeError(MoveTemp(Result))
305 Возвращает MakeValue(Property)
```

<a id="sym-693750"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 308 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(const UFunction * Function)
```

AST · строки 308–338

```
310 Объявляет — FText Result = Private::TryGetPropertyTypeCommon(Function);
311 Если (!Result.IsEmpty())
313   Возвращает MakeError(MoveTemp(Result))
316 Если (!Function->HasAllFunctionFlags(FUNC_Const))
318   Возвращает MakeError(FText::Format(LOCTEXT("FunctionNotConst", "The function '{0}' is not const."), FText::FromString(Function->GetName())))
326 Если (Function->NumParms != 1)
328   Возвращает MakeError(FText::Format(LOCTEXT("FunctionWithoutReturn", "The function '{0}' doesn't have a return value."), FText::FromString(Function->GetName())))
331 Объявляет — const FProperty* ReturnProperty = GetReturnProperty(Function);
332 Если (ReturnProperty == nullptr)
334   Возвращает MakeError(FText::Format(LOCTEXT("FunctionReturnInvalid", "The return value for function '{0}' is invalid."), FText::FromString(Function->GetName())))
337 Возвращает MakeValue(ReturnProperty)
```

<a id="sym-693751"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 340 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(const FMVVMConstFieldVariant & InField)
```

AST · строки 340–356

```
342 Если (InField.IsEmpty())
344   Возвращает MakeError(LOCTEXT("NoSourceForBinding", "No source was provided for the binding."))
347 Если (InField.IsProperty())
349   Возвращает TryGetPropertyTypeForSourceBinding(InField.GetProperty())
351 Иначе
353   Вызывает check(InField.IsFunction())
354   Возвращает TryGetPropertyTypeForSourceBinding(InField.GetFunction())
```

<a id="sym-693752"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 358 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(const FProperty * Property)
```

AST · строки 358–372

```
360 Объявляет — FText Result = Private::TryGetPropertyTypeCommon(Property);
361 Если (!Result.IsEmpty())
363   Возвращает MakeError(MoveTemp(Result))
366 Если (Property->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
368   Возвращает MakeError(FText::Format(LOCTEXT("PropertyReadOnly", "The property '{0}' is read only."), FText::FromString(Property->GetName())))
371 Возвращает MakeValue(Property)
```

<a id="sym-693753"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 374 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(const UFunction * Function)
```

AST · строки 374–410

```
376 Объявляет — FText Result = Private::TryGetPropertyTypeCommon(Function);
377 Если (!Result.IsEmpty())
379   Возвращает MakeError(MoveTemp(Result))
382 Если (Function->NumParms != 1)
384   Возвращает MakeError(FText::Format(LOCTEXT("FunctionTooManyArguments", "The function '{0}' has more than one argument."), FText::FromString(Function->GetName())))
387 Если (Function->HasAllFunctionFlags(FUNC_Const))
389   Возвращает MakeError(FText::Format(LOCTEXT("FunctionConst", "The function '{0}' is const."), FText::FromString(Function->GetName())))
392 Если (Function->HasAllFunctionFlags(FUNC_BlueprintPure))
394   Возвращает MakeError(FText::Format(LOCTEXT("FunctionPure", "The function '{0}' is pure."), FText::FromString(Function->GetName())))
397 Объявляет — const FProperty* ReturnProperty = GetReturnProperty(Function);
398 Если (ReturnProperty != nullptr)
400   Возвращает MakeError(FText::Format(LOCTEXT("FunctionHasReturn", "The function '{0}' has a return value."), FText::FromString(Function->GetName())))
403 Объявляет — const FProperty* FirstArgumentProperty = GetFirstArgumentProperty(Function);
404 Если (FirstArgumentProperty == nullptr)
406   Возвращает MakeError(FText::Format(LOCTEXT("FunctionNoArgument", "The function '{0}' doesn't have a valid (single) argument."), FText::FromString(Function->GetName())))
409 Возвращает MakeValue(FirstArgumentProperty)
```

<a id="sym-693754"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 412 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(const FMVVMConstFieldVariant & InField)
```

AST · строки 412–429

```
414 Если (InField.IsEmpty())
416   Возвращает MakeError(LOCTEXT("NoDestinationForBinding", "No destination was provided for the binding."))
419 Если (InField.IsProperty())
421   Возвращает TryGetPropertyTypeForDestinationBinding(InField.GetProperty())
423 Иначе
425   Вызывает check(InField.IsFunction())
427   Возвращает TryGetPropertyTypeForDestinationBinding(InField.GetFunction())
```

<a id="sym-693755"></a>

## UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 431 · function

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(const UFunction * InFunction)
```

AST · строки 431–451

```
433 Объявляет — FText CommonResult = Private::TryGetPropertyTypeCommon(InFunction);
434 Если (!CommonResult.IsEmpty())
436   Возвращает MakeError(MoveTemp(CommonResult))
439 Если (!InFunction->HasAllFunctionFlags(FUNC_Static) && !InFunction->HasAllFunctionFlags(FUNC_Const | FUNC_BlueprintPure))
441   Возвращает MakeError(FText::Format(LOCTEXT("FunctionFlagsWrong", "The function '{0}' is not static or is not const and pure."), FText::FromString(InFunction->GetName())))
444 Объявляет — const FProperty* ReturnProperty = GetReturnProperty(InFunction);
445 Если (ReturnProperty == nullptr)
447   Возвращает MakeError(FText::Format(LOCTEXT("FunctionReturnInvalid", "The return value for function '{0}' is invalid."), FText::FromString(InFunction->GetName())))
450 Возвращает MakeValue(ReturnProperty)
```

<a id="sym-693756"></a>

## UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 453 · function

```
TValueOrError<TArray<const FProperty * >,FText> UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(const UFunction * InFunction)
```

AST · строки 453–488

```
455 Объявляет — FText CommonResult = Private::TryGetPropertyTypeCommon(InFunction);
456 Если (!CommonResult.IsEmpty())
458   Возвращает MakeError(MoveTemp(CommonResult))
461 Если (!InFunction->HasAllFunctionFlags(FUNC_Static) && !InFunction->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure))
463   Возвращает MakeError(FText::Format(LOCTEXT("FunctionFlagsWrong", "The function '{0}' is not static or is not const and pure."), FText::FromString(InFunction->GetName())))
466 Если (InFunction->NumParms < 2)
468   Возвращает MakeError(FText::Format(LOCTEXT("FunctionWrongNumberOfArgs", "The function '{0}' does not have the correct number of arguments."), FText::FromString(InFunction->GetName())))
471 Объявляет — const FProperty* ReturnProperty = GetReturnProperty(InFunction);
472 Если (ReturnProperty == nullptr)
474   Возвращает MakeError(FText::Format(LOCTEXT("FunctionReturnInvalid", "The return value for function '{0}' is invalid."), FText::FromString(InFunction->GetName())))
477 Объявляет — TArray<const FProperty*> Arguments;
478 Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It)
480   Объявляет — const FProperty* Property = *It;
481   Если (IsValidArgumentProperty(Property))
483     Вызывает Arguments.Add(Property)
487 Возвращает MakeValue(Arguments)
```

<a id="sym-693757"></a>

## UE::MVVM::BindingHelper::Private::IsObjectPropertyCompatible

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 492 · function

```
bool UE::MVVM::BindingHelper::Private::IsObjectPropertyCompatible(const FProperty * Source,const FProperty * Destination)
```

AST · строки 492–505

```
494 Объявляет — const FObjectPropertyBase* SourceObjectProperty = CastField<const FObjectPropertyBase>(Source);
495 Объявляет — const FObjectPropertyBase* DestinationObjectProperty = CastField<const FObjectPropertyBase>(Destination);
496 Возвращает SourceObjectProperty && DestinationObjectProperty && SourceObjectProperty->PropertyClass && DestinationObjectProperty->PropertyClass && SourceObjectProperty->PropertyClass->IsChildOf(DestinationObjectProperty->PropertyClass) && ( SourceObjectProperty->GetClass() == DestinationObjectProperty->GetClass() || SourceObjectProperty->AllowObjectTypeReinterpretationTo(DestinationObjectProperty) // prevents TWeakObjectPtr to UObject*, allow TObjectPtr to UObject* )
```

<a id="sym-693758"></a>

## UE::MVVM::BindingHelper::Private::IsObjectArrayPropertyCompatible

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 507 · function

```
bool UE::MVVM::BindingHelper::Private::IsObjectArrayPropertyCompatible(const FProperty * Source,const FProperty * Destination)
```

AST · строки 507–514

```
509 Объявляет — const FArrayProperty* SourceArrayObjectProperty = CastField<const FArrayProperty>(Source);
510 Объявляет — const FArrayProperty* DestinationArrayObjectProperty = CastField<const FArrayProperty>(Destination);
511 Возвращает SourceArrayObjectProperty && DestinationArrayObjectProperty && IsObjectPropertyCompatible(SourceArrayObjectProperty->Inner, DestinationArrayObjectProperty->Inner)
```

<a id="sym-693759"></a>

## UE::MVVM::BindingHelper::Private::CanConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 517 · function

```
bool UE::MVVM::BindingHelper::Private::CanConvertImplicitly(const FProperty * Source,const FProperty * Destination)
```

AST · строки 517–529

```
519 Объявляет — const FModelViewViewModelModule& MVVMModule = FModuleManager::GetModuleChecked<FModelViewViewModelModule>("ModelViewViewModel");
520 Перебор — for (const TSharedPtr<FMVVMImplicitConverter>& Converter : MVVMModule.GetImplicitConverters())
522   Если (Converter.IsValid() && Converter->CanConvertImplicitly(Source, Destination))
524     Возвращает true
528 Возвращает false
```

<a id="sym-693760"></a>

## UE::MVVM::BindingHelper::Private::ConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 532 · function

```
void UE::MVVM::BindingHelper::Private::ConvertImplicitly(const FProperty * Source,const FProperty * Destination,void * Data)
```

AST · строки 532–547

```
534 Вызывает check(Source)
535 Вызывает check(Destination)
536 Вызывает check(Data)
538 Объявляет — const FModelViewViewModelModule& MVVMModule = FModuleManager::GetModuleChecked<FModelViewViewModelModule>("ModelViewViewModel");
539 Перебор — for (const TSharedPtr<FMVVMImplicitConverter>& Converter : MVVMModule.GetImplicitConverters())
541   Если (Converter.IsValid() && Converter->CanConvertImplicitly(Source, Destination))
543     Вызывает Converter->ConvertImplicitly(Source, Destination, Data)
544     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-693761"></a>

## UE::MVVM::BindingHelper::ArePropertiesCompatible

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 550 · function

```
bool UE::MVVM::BindingHelper::ArePropertiesCompatible(const FProperty * Source,const FProperty * Destination)
```

AST · строки 550–561

```
552 Если (Source == nullptr || Destination == nullptr)
554   Возвращает false
557 Возвращает Source->SameType(Destination) || Private::CanConvertImplicitly(Source, Destination) || Private::IsObjectPropertyCompatible(Source, Destination) || Private::IsObjectArrayPropertyCompatible(Source, Destination)
```

<a id="sym-693762"></a>

## UE::MVVM::BindingHelper::GetReturnProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 564 · function

```
const FProperty * UE::MVVM::BindingHelper::GetReturnProperty(const UFunction * InFunction)
```

AST · строки 564–592

```
566 Вызывает check(InFunction)
567 Объявляет — FProperty* Result = InFunction->GetReturnProperty();
569 Если (InFunction->HasAllFunctionFlags(FUNC_HasOutParms))
571   Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It)
573     Если (It->HasAllPropertyFlags(CPF_OutParm) && !It->HasAnyPropertyFlags(CPF_ConstParm | CPF_ReferenceParm))
575       Если (Result == nullptr)
577         Если (!It->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly))
579           Записывает в Result значение *It
582       Иначе
582         Если (Result != *It)
584           Записывает в Result значение nullptr
585           Выходит из ближайшего цикла или switch — break;
591 Возвращает Result
```

<a id="sym-693763"></a>

## UE::MVVM::BindingHelper::IsValidArgumentProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 594 · function

```
bool UE::MVVM::BindingHelper::IsValidArgumentProperty(const FProperty * Property)
```

AST · строки 594–607

```
596 Если (Property->HasAllPropertyFlags(CPF_Parm) && !Property->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly | CPF_ReturnParm))
598   Если (Property->HasAllPropertyFlags(CPF_OutParm) && !Property->HasAnyPropertyFlags(CPF_ConstParm | CPF_ReferenceParm))
600     Возвращает false
603   Возвращает true
606 Возвращает false
```

<a id="sym-693764"></a>

## UE::MVVM::BindingHelper::GetFirstArgumentProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 610 · function

```
const FProperty * UE::MVVM::BindingHelper::GetFirstArgumentProperty(const UFunction * InFunction)
```

AST · строки 610–622

```
612 Вызывает check(InFunction)
613 Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It)
615   Если (IsValidArgumentProperty(*It))
617     Возвращает *It
621 Возвращает nullptr
```

<a id="sym-693765"></a>

## UE::MVVM::BindingHelper::GetAllArgumentProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 624 · function

```
TArray<const FProperty * > UE::MVVM::BindingHelper::GetAllArgumentProperties(const UFunction * InFunction)
```

AST · строки 624–638

```
626 Вызывает check(InFunction)
628 Объявляет — TArray<const FProperty*> Arguments;
629 Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It)
631   Если (IsValidArgumentProperty(*It))
633     Вызывает Arguments.Add(*It)
637 Возвращает Arguments
```

<a id="sym-693766"></a>

## UE::MVVM::BindingHelper::ExecuteFunction_NoReturnValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 640 · function

```
void UE::MVVM::BindingHelper::ExecuteFunction_NoReturnValue(UFunction * InFunction,UObject * UserWidget)
```

AST · строки 640–658

```
642 Объявляет — void* ConversionFunctionDataPtr = FMemory_Alloca_Aligned(InFunction->ParmsSize, InFunction->GetMinAlignment());
643 Если (InFunction->ParmsSize > 0)
645   Вызывает FMemory::Memzero(ConversionFunctionDataPtr, InFunction->ParmsSize)
647 Цикл — for (TFieldIterator<FProperty> It(InFunction); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
649   Вызывает It->InitializeValue_InContainer(ConversionFunctionDataPtr)
652 Вызывает UserWidget->ProcessEvent(InFunction, ConversionFunctionDataPtr)
654 Цикл — for (TFieldIterator<FProperty> It(InFunction); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
656   Вызывает It->DestroyValue_InContainer(ConversionFunctionDataPtr)
```

<a id="sym-693767"></a>

## UE::MVVM::BindingHelper::Private::GetRuntimeReturnProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 662 · function

```
const FProperty * UE::MVVM::BindingHelper::Private::GetRuntimeReturnProperty(const UFunction * InFunction)
```

AST · строки 662–680

```
664 Вызывает check(InFunction)
665 Объявляет — FProperty* Result = InFunction->GetReturnProperty();
667 Если (Result == nullptr && InFunction->HasAllFunctionFlags(FUNC_HasOutParms))
669   Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It)
671     Если (It->HasAllPropertyFlags(CPF_OutParm) && !It->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly | CPF_ConstParm | CPF_ReferenceParm))
673       Записывает в Result значение *It
674       Выходит из ближайшего цикла или switch — break;
679 Возвращает Result
```

<a id="sym-693768"></a>

## UE::MVVM::BindingHelper::ExecuteBinding_NoCheck

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 683 · function

```
void UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(const FFieldContext & Source,const FFieldContext & Destination)
```

AST · строки 683–728

```
685 Вызывает check(!Source.GetObjectVariant().IsNull() && !Destination.GetObjectVariant().IsNull())
686 Вызывает check(!Source.GetFieldVariant().IsEmpty() && !Destination.GetFieldVariant().IsEmpty())
688 Объявляет — const bool bIsSourceBindingIsProperty = Source.GetFieldVariant().IsProperty();
689 Объявляет — const FProperty* GetterType = bIsSourceBindingIsProperty ? Source.GetFieldVariant().GetProperty() : Private::GetRuntimeReturnProperty(Source.GetFieldVariant().GetFunction());
690 Вызывает check(GetterType)
692 Объявляет — const bool bIsDestinationBindingIsProperty = Destination.GetFieldVariant().IsProperty();
693 Объявляет — const FProperty* SetterType = bIsDestinationBindingIsProperty ? Destination.GetFieldVariant().GetProperty() : GetFirstArgumentProperty(Destination.GetFieldVariant().GetFunction());
694 Вызывает check(SetterType)
696 Вызывает check(ArePropertiesCompatible(GetterType, SetterType))
698 Объявляет — const int32 AllocationSize = FMath::Max(GetterType->GetSize(), SetterType->GetSize());
699 Объявляет — const int32 AllocationMinAlignment = FMath::Max(GetterType->GetMinAlignment(), SetterType->GetMinAlignment());
700 Объявляет — void* DataPtr = FMemory_Alloca_Aligned(AllocationSize, AllocationMinAlignment);
701 Вызывает GetterType->InitializeValue(DataPtr)
703 Если (bIsSourceBindingIsProperty)
705   Вызывает GetterType->GetValue_InContainer(Source.GetObjectVariant().GetData(), DataPtr)
707 Иначе
709   Вызывает check(GetterType->GetSize() == Source.GetFieldVariant().GetFunction()->ParmsSize)
710   Вызывает check(Source.GetObjectVariant().IsUObject())
711   Вызывает Source.GetObjectVariant().GetUObject()->ProcessEvent(Source.GetFieldVariant().GetFunction(), DataPtr)
714 Вызывает Private::ConvertImplicitly(GetterType, SetterType, DataPtr)
716 Если (bIsDestinationBindingIsProperty)
718   Вызывает SetterType->SetValue_InContainer(Destination.GetObjectVariant().GetData(), DataPtr)
720 Иначе
722   Вызывает check(SetterType->GetSize() == Destination.GetFieldVariant().GetFunction()->ParmsSize)
723   Вызывает check(Destination.GetObjectVariant().IsUObject())
724   Вызывает Destination.GetObjectVariant().GetUObject()->ProcessEvent(Destination.GetFieldVariant().GetFunction(), DataPtr)
727 Вызывает GetterType->DestroyValue(DataPtr)
```

<a id="sym-693769"></a>

## UE::MVVM::BindingHelper::ExecuteBinding_NoCheck

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 731 · function

```
void UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(const FFieldContext & Destination,const FFunctionContext & ConversionFunction)
```

AST · строки 731–798

```
733 Вызывает check(!Destination.GetObjectVariant().IsNull())
734 Вызывает check(!Destination.GetFieldVariant().IsEmpty())
735 Вызывает check(ConversionFunction.GetFunction() && ConversionFunction.GetObject())
737 Объявляет — void* ConversionFunctionDataPtr = FMemory_Alloca_Aligned(ConversionFunction.GetFunction()->ParmsSize, ConversionFunction.GetFunction()->GetMinAlignment());
738 Цикл — for (TFieldIterator<FProperty> It(ConversionFunction.GetFunction()); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
740   Вызывает It->InitializeValue_InContainer(ConversionFunctionDataPtr)
743 Вызывает ConversionFunction.GetObject()->ProcessEvent(ConversionFunction.GetFunction(), ConversionFunctionDataPtr)
746 Если (const FProperty* ReturnConversionProperty = Private::GetRuntimeReturnProperty(ConversionFunction.GetFunction()))
748   Объявляет — const bool bIsDestinationBindingIsProperty = Destination.GetFieldVariant().IsProperty();
749   Объявляет — const FProperty* SetterType = bIsDestinationBindingIsProperty ? Destination.GetFieldVariant().GetProperty() : GetFirstArgumentProperty(Destination.GetFieldVariant().GetFunction());
750   Вызывает check(SetterType)
751   Вызывает check(ArePropertiesCompatible(ReturnConversionProperty, SetterType))
753   Если (Private::CanConvertImplicitly(ReturnConversionProperty, SetterType))
756     Объявляет — const int32 AllocationSize = FMath::Max(SetterType->GetSize(), ReturnConversionProperty->GetSize());
757     Объявляет — const int32 AllocationMinAlignment = FMath::Max(SetterType->GetMinAlignment(), ReturnConversionProperty->GetMinAlignment());
758     Объявляет — void* SetterDataPtr = FMemory_Alloca_Aligned(AllocationSize, AllocationMinAlignment);
759     Вызывает SetterType->InitializeValue(SetterDataPtr)
761     Вызывает ReturnConversionProperty->CopyCompleteValue(SetterDataPtr, ReturnConversionProperty->ContainerPtrToValuePtr<void>(ConversionFunctionDataPtr))
762     Вызывает Private::ConvertImplicitly(ReturnConversionProperty, SetterType, SetterDataPtr)
764     Если (bIsDestinationBindingIsProperty)
766       Вызывает SetterType->SetValue_InContainer(Destination.GetObjectVariant().GetData(), SetterDataPtr)
768     Иначе
770       Вызывает check(SetterType->GetSize() == Destination.GetFieldVariant().GetFunction()->ParmsSize)
771       Вызывает check(Destination.GetObjectVariant().IsUObject())
772       Вызывает Destination.GetObjectVariant().GetUObject()->ProcessEvent(Destination.GetFieldVariant().GetFunction(), SetterDataPtr)
775     Вызывает SetterType->DestroyValue(SetterDataPtr)
777   Иначе
780     Объявляет — void* DestinationDataPtr = ReturnConversionProperty->ContainerPtrToValuePtr<void>(ConversionFunctionDataPtr);
781     Если (bIsDestinationBindingIsProperty)
783       Вызывает SetterType->SetValue_InContainer(Destination.GetObjectVariant().GetData(), DestinationDataPtr)
785     Иначе
787       Вызывает check(SetterType->GetSize() == Destination.GetFieldVariant().GetFunction()->ParmsSize)
788       Вызывает check(Destination.GetObjectVariant().IsUObject())
789       Вызывает Destination.GetObjectVariant().GetUObject()->ProcessEvent(Destination.GetFieldVariant().GetFunction(), DestinationDataPtr)
794 Цикл — for (TFieldIterator<FProperty> It(ConversionFunction.GetFunction()); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
796   Вызывает It->DestroyValue_InContainer(ConversionFunctionDataPtr)
```

<a id="sym-693770"></a>

## UE::MVVM::BindingHelper::ExecuteBinding_NoCheck

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMBindingHelper.cpp, строка 801 · function

```
void UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(const FFieldContext & Source,const FFieldContext & Destination,const FFunctionContext & ConversionFunction)
```

AST · строки 801–921

```
803 Вызывает check(!Source.GetObjectVariant().IsNull() && !Destination.GetObjectVariant().IsNull())
804 Вызывает check(!Source.GetFieldVariant().IsEmpty() && !Destination.GetFieldVariant().IsEmpty())
805 Вызывает check(ConversionFunction.GetFunction() && ConversionFunction.GetObject())
807 Объявляет — void* ConversionFunctionDataPtr = FMemory_Alloca_Aligned(ConversionFunction.GetFunction()->ParmsSize, ConversionFunction.GetFunction()->GetMinAlignment());
808 Цикл — for (TFieldIterator<FProperty> It(ConversionFunction.GetFunction()); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
810   Вызывает It->InitializeValue_InContainer(ConversionFunctionDataPtr)
815 Объявляет — const FProperty* ArgumentConversionProperty = GetFirstArgumentProperty(ConversionFunction.GetFunction());
816 Вызывает check(ArgumentConversionProperty)
818 Объявляет — const bool bIsSourceBindingIsProperty = Source.GetFieldVariant().IsProperty();
819 Объявляет — const FProperty* GetterType = bIsSourceBindingIsProperty ? Source.GetFieldVariant().GetProperty() : Private::GetRuntimeReturnProperty(Source.GetFieldVariant().GetFunction());
820 Вызывает check(GetterType)
821 Вызывает check(ArePropertiesCompatible(GetterType, ArgumentConversionProperty))
823 Если (Private::CanConvertImplicitly(GetterType, ArgumentConversionProperty))
826   Объявляет — const int32 AllocationSize = FMath::Max(GetterType->GetSize(), ArgumentConversionProperty->GetSize());
827   Объявляет — const int32 AllocationMinAlignment = FMath::Max(GetterType->GetMinAlignment(), ArgumentConversionProperty->GetMinAlignment());
828   Объявляет — void* GetterDataPtr = FMemory_Alloca_Aligned(AllocationSize, AllocationMinAlignment);
829   Вызывает GetterType->InitializeValue(GetterDataPtr)
831   Если (bIsSourceBindingIsProperty)
833     Вызывает GetterType->GetValue_InContainer(Source.GetObjectVariant().GetData(), GetterDataPtr)
835   Иначе
837     Вызывает check(GetterType->GetSize() == Source.GetFieldVariant().GetFunction()->ParmsSize)
838     Вызывает check(Source.GetObjectVariant().IsUObject())
839     Вызывает Source.GetObjectVariant().GetUObject()->ProcessEvent(Source.GetFieldVariant().GetFunction(), GetterDataPtr)
842   Вызывает Private::ConvertImplicitly(GetterType, ArgumentConversionProperty, GetterDataPtr)
843   Вызывает ArgumentConversionProperty->CopyCompleteValue(ArgumentConversionProperty->ContainerPtrToValuePtr<void>(ConversionFunctionDataPtr), GetterDataPtr)
845   Вызывает GetterType->DestroyValue(GetterDataPtr)
848 Иначе
851   Объявляет — void* SourceDataPtr = ArgumentConversionProperty->ContainerPtrToValuePtr<void>(ConversionFunctionDataPtr);
852   Если (bIsSourceBindingIsProperty)
854     Вызывает GetterType->GetValue_InContainer(Source.GetObjectVariant().GetData(), SourceDataPtr)
856   Иначе
858     Вызывает check(GetterType->GetSize() == Source.GetFieldVariant().GetFunction()->ParmsSize)
859     Вызывает check(Source.GetObjectVariant().IsUObject())
860     Вызывает Source.GetObjectVariant().GetUObject()->ProcessEvent(Source.GetFieldVariant().GetFunction(), SourceDataPtr)
865 Вызывает ConversionFunction.GetObject()->ProcessEvent(ConversionFunction.GetFunction(), ConversionFunctionDataPtr)
868 Объявляет — const FProperty* ReturnConversionProperty = Private::GetRuntimeReturnProperty(ConversionFunction.GetFunction());
869 Вызывает check(ReturnConversionProperty)
871 Объявляет — const bool bIsDestinationBindingIsProperty = Destination.GetFieldVariant().IsProperty();
872 Объявляет — const FProperty* SetterType = bIsDestinationBindingIsProperty ? Destination.GetFieldVariant().GetProperty() : GetFirstArgumentProperty(Destination.GetFieldVariant().GetFunction());
873 Вызывает check(SetterType)
874 Вызывает check(ArePropertiesCompatible(ReturnConversionProperty, SetterType))
876 Если (Private::CanConvertImplicitly(ReturnConversionProperty, SetterType))
879   Объявляет — const int32 AllocationSize = FMath::Max(SetterType->GetSize(), ReturnConversionProperty->GetSize());
880   Объявляет — const int32 AllocationMinAlignment = FMath::Max(SetterType->GetMinAlignment(), ReturnConversionProperty->GetMinAlignment());
881   Объявляет — void* SetterDataPtr = FMemory_Alloca_Aligned(AllocationSize, AllocationMinAlignment);
882   Вызывает SetterType->InitializeValue(SetterDataPtr)
884   Вызывает ReturnConversionProperty->CopyCompleteValue(SetterDataPtr, ReturnConversionProperty->ContainerPtrToValuePtr<void>(ConversionFunctionDataPtr))
885   Вызывает Private::ConvertImplicitly(ReturnConversionProperty, SetterType, SetterDataPtr)
887   Если (bIsDestinationBindingIsProperty)
889     Вызывает SetterType->SetValue_InContainer(Destination.GetObjectVariant().GetData(), SetterDataPtr)
891   Иначе
893     Вызывает check(SetterType->GetSize() == Destination.GetFieldVariant().GetFunction()->ParmsSize)
894     Вызывает check(Destination.GetObjectVariant().IsUObject())
895     Вызывает Destination.GetObjectVariant().GetUObject()->ProcessEvent(Destination.GetFieldVariant().GetFunction(), SetterDataPtr)
898   Вызывает SetterType->DestroyValue(SetterDataPtr)
900 Иначе
903   Объявляет — void* DestinationDataPtr = ReturnConversionProperty->ContainerPtrToValuePtr<void>(ConversionFunctionDataPtr);
904   Если (bIsDestinationBindingIsProperty)
906     Вызывает SetterType->SetValue_InContainer(Destination.GetObjectVariant().GetData(), DestinationDataPtr)
908   Иначе
910     Вызывает check(SetterType->GetSize() == Destination.GetFieldVariant().GetFunction()->ParmsSize)
911     Вызывает check(Destination.GetObjectVariant().IsUObject())
912     Вызывает Destination.GetObjectVariant().GetUObject()->ProcessEvent(Destination.GetFieldVariant().GetFunction(), DestinationDataPtr)
917 Цикл — for (TFieldIterator<FProperty> It(ConversionFunction.GetFunction()); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
919   Вызывает It->DestroyValue_InContainer(ConversionFunctionDataPtr)
```

<a id="sym-693771"></a>

## UE::MVVM::Private::IsFunctionVirtual

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 24 · function

```
bool UE::MVVM::Private::IsFunctionVirtual(const UFunction * Function)
```

AST · строки 24–27

```
26 Возвращает !Function->HasAnyFunctionFlags(FUNC_Static | FUNC_Final)
```

<a id="sym-693772"></a>

## FMVVMVCompiledFields::GetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 33 · function

```
FProperty * FMVVMVCompiledFields::GetProperty(FName PropertyName) const
```

Возвращает результат PropertyAccessUtil::FindPropertyByName с аргументами PropertyName, ClassOrScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает PropertyAccessUtil::FindPropertyByName(PropertyName, ClassOrScriptStruct)
```

<a id="sym-693773"></a>

## FMVVMVCompiledFields::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 39 · function

```
UFunction * FMVVMVCompiledFields::GetFunction(FName FunctionName) const
```

AST · строки 39–43

```
42 Возвращает CastChecked<UClass>(ClassOrScriptStruct)->FindFunctionByName(FunctionName)
```

<a id="sym-693774"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::FLoadedFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 49 · function

```
FMVVMCompiledBindingLibrary::FLoadedFunction::FLoadedFunction(const UFunction * Function)
```

Границы Ctags · строки 49–57

```
51 Если (Function)
53   Записывает в ClassOwner значение Function->GetOwnerClass()
54   Записывает в FunctionName значение Function->GetFName()
55   Записывает в bIsFunctionVirtual значение UE::MVVM::Private::IsFunctionVirtual(Function)
```

<a id="sym-693775"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 59 · function

```
UFunction * FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction() const
```

Границы Ctags · строки 59–68

```
61 Объявляет — const UClass* ClassPtr = ClassOwner.Get();
62 Если (ClassPtr)
64   Вызывает check(!FunctionName.IsNone())
65   Возвращает ClassPtr->FindFunctionByName(FunctionName)
67 Возвращает nullptr
```

<a id="sym-693776"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 70 · function

```
UFunction * FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction(const UObject * CallingContext) const
```

Границы Ctags · строки 70–82

```
72 Если (bIsFunctionVirtual)
74   Вызывает check(!FunctionName.IsNone())
75   Если (CallingContext)
77     Возвращает CallingContext->GetClass()->FindFunctionByName(FunctionName)
79   Возвращает nullptr
81 Возвращает GetFunction()
```

<a id="sym-693777"></a>

## FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 87 · function

```
FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary()
```

Границы Ctags · строки 87–93

```
91 Пустое тело функции.
```

<a id="sym-693778"></a>

## FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 96 · function

```
FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary(FGuid LibraryId)
```

AST · строки 96–100

```
97 Инициализирует — : CompiledBindingLibraryId(LibraryId)
98 Пустое тело функции.
```

<a id="sym-693779"></a>

## FMVVMCompiledBindingLibrary::LexToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 104 · function

```
FText FMVVMCompiledBindingLibrary::LexToText(EExecutionFailingReason Reason)
```

AST · строки 104–115

```
106 Выбор ветви — switch (Reason)
108   Ветка EExecutionFailingReason::IncompatibleLibrary
108     Возвращает LOCTEXT("FailingReasonIncompatibleLibrary", "Incompatible Library")
109   Ветка EExecutionFailingReason::InvalidSource
109     Возвращает LOCTEXT("FailingReasonInvalidSource", "Invalid Source")
110   Ветка EExecutionFailingReason::InvalidDestination
110     Возвращает LOCTEXT("FailingReasonInvalidDestination", "Invalid Destination")
111   Ветка EExecutionFailingReason::InvalidConversionFunction
111     Возвращает LOCTEXT("FailingReasonInvalidConversionFunction", "Invalid Conversion Function")
112   Ветка EExecutionFailingReason::InvalidCast
112     Возвращает LOCTEXT("FailingReasonInvalidCast", "Invalid Cast")
114 Возвращает FText()
```

<a id="sym-693780"></a>

## FMVVMCompiledBindingLibrary::Load

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 118 · function

```
void FMVVMCompiledBindingLibrary::Load()
```

AST · строки 118–154

```
120 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_LoadLibrary)
122 Вызывает ensureAlwaysMsgf(LoadedProperties.Num() == 0, TEXT("The binding library was loaded more than once."))
123 Вызывает ensureAlwaysMsgf(LoadedFunctions.Num() == 0, TEXT("The binding library was loaded more than once."))
125 Перебор — for (const FMVVMVCompiledFields& Field : CompiledFields)
127   Если (const UClass* Class = Cast<UClass>(Field.GetStruct()))
129     Вызывает ensureAlwaysMsgf(!Class->HasAnyClassFlags(CLASS_NewerVersionExists), TEXT("The field is invalid. Property and Functions will not be loaded correctly."))
133   Объявляет — const int32 NumberOfProperties = Field.GetPropertyNum();
134   Цикл — for (int32 Index = 0; Index < NumberOfProperties; ++Index)
136     Объявляет — FName FieldName = Field.GetPropertyName(CompiledFieldNames, Index);
137     Объявляет — FProperty* LoadedProperty = Field.GetProperty(FieldName);
138     Вызывает LoadedProperties.Add(LoadedProperty)
139     Вызывает ensureAlwaysMsgf(LoadedProperty != nullptr, TEXT("The property '%s:%s' could not be loaded."), (Field.GetStruct() ? *Field.GetStruct()->GetName() : TEXT("None")), *FieldName.ToString())
143   Объявляет — const int32 NumberOfFunctions = Field.GetFunctionNum();
144   Цикл — for (int32 Index = 0; Index < NumberOfFunctions; ++Index)
146     Объявляет — FName FieldName = Field.GetFunctionName(CompiledFieldNames, Index);
147     Объявляет — UFunction* LoadedFunction = Field.GetFunction(FieldName);
148     Вызывает ensureAlwaysMsgf(LoadedFunction != nullptr, TEXT("The function '%s:%s' could not be loaded."), (Field.GetStruct() ? *Field.GetStruct()->GetName() : TEXT("None")), *FieldName.ToString())
150     Вызывает LoadedFunctions.Emplace(LoadedFunction)
```

<a id="sym-693781"></a>

## FMVVMCompiledBindingLibrary::IsLoaded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 157 · function

```
bool FMVVMCompiledBindingLibrary::IsLoaded() const
```

AST · строки 157–160

```
159 Возвращает LoadedProperties.Num() > 0 || LoadedFunctions.Num() > 0 || CompiledFields.Num() == 0
```

<a id="sym-693782"></a>

## FMVVMCompiledBindingLibrary::Unload

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 163 · function

```
void FMVVMCompiledBindingLibrary::Unload()
```

AST · строки 163–167

```
165 Вызывает LoadedProperties.Empty()
166 Вызывает LoadedFunctions.Empty()
```

<a id="sym-693783"></a>

## FMVVMCompiledBindingLibrary::Execute

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 170 · function

```
TValueOrError<void,FMVVMCompiledBindingLibrary::EExecutionFailingReason> FMVVMCompiledBindingLibrary::Execute(UObject * InExecutionSource,const FMVVMVCompiledBinding & InBinding,EConversionFunctionType InFunctionType) const
```

AST · строки 170–175

```
172 Вызывает check(InExecutionSource)
174 Возвращает ExecuteImpl(InExecutionSource, InBinding, nullptr, InFunctionType)
```

<a id="sym-693784"></a>

## FMVVMCompiledBindingLibrary::ExecuteWithSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 178 · function

```
TValueOrError<void,FMVVMCompiledBindingLibrary::EExecutionFailingReason> FMVVMCompiledBindingLibrary::ExecuteWithSource(UObject * InExecutionSource,const FMVVMVCompiledBinding & InBinding,UObject * InSource) const
```

AST · строки 178–184

```
180 Вызывает check(InExecutionSource)
181 Вызывает check(InSource)
183 Возвращает ExecuteImpl(InExecutionSource, InBinding, InSource, EConversionFunctionType::Simple)
```

<a id="sym-693785"></a>

## FMVVMCompiledBindingLibrary::ExecuteImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 187 · function

```
TValueOrError<void,FMVVMCompiledBindingLibrary::EExecutionFailingReason> FMVVMCompiledBindingLibrary::ExecuteImpl(UObject * InExecutionSource,const FMVVMVCompiledBinding & InBinding,UObject * InSource,EConversionFunctionType InFunctionType) const
```

AST · строки 187–274

```
189 Ветка препроцессора — #if WITH_EDITORONLY_DATA
190   Объявляет — const bool bIsValidBinding = InBinding.CompiledBindingLibraryId == CompiledBindingLibraryId;
191   Если (InBinding.CompiledBindingLibraryId.IsValid() && !bIsValidBinding)
193     Вызывает ensureAlwaysMsgf(false, TEXT("The binding is from a different library."))
194     Возвращает MakeError(EExecutionFailingReason::IncompatibleLibrary)
198 Объявляет — UE::MVVM::FFieldContext ValidSource;
199 Если (InFunctionType != EConversionFunctionType::Complex)
201   Если (InSource)
203     Ветка препроцессора — #if DO_CHECK
204       Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> TestSource = EvaluateFieldPath(InExecutionSource, InBinding.SourceFieldPath);
205       Если (TestSource.HasError())
207         Вызывает ensureAlwaysMsgf(false, TEXT("The source was provided but it was not able to fetch it."))
208         Возвращает MakeError(EExecutionFailingReason::InvalidSource)
210       Если (!TestSource.GetValue().GetObjectVariant().IsUObject())
212         Вызывает ensureAlwaysMsgf(false, TEXT("The source was provided as a UObject but the fetched source is not a UObject."))
213         Возвращает MakeError(EExecutionFailingReason::InvalidSource)
215       Если (InSource != TestSource.GetValue().GetObjectVariant().GetUObject())
217         Вызывает ensureAlwaysMsgf(false, TEXT("The source was provided and it's not the same as the fetched source."))
218         Возвращает MakeError(EExecutionFailingReason::InvalidSource)
220       Вызывает checkf(TestSource.GetValue().GetObjectVariant().GetData() != nullptr, TEXT("Tested in EvaluateFieldPath"))
223     Объявляет — TValueOrError<UE::MVVM::FMVVMFieldVariant, void> FinalPath = GetFinalFieldFromPathImpl(UE::MVVM::FObjectVariant(InSource), InBinding.SourceFieldPath);
224     Если (FinalPath.HasError())
226       Возвращает MakeError(EExecutionFailingReason::InvalidSource)
228     Записывает в ValidSource значение UE::MVVM::FFieldContext(InSource, FinalPath.StealValue())
230   Иначе
232     Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FoundSource = EvaluateFieldPath(InExecutionSource, InBinding.SourceFieldPath);
233     Если (FoundSource.HasError())
235       Возвращает MakeError(EExecutionFailingReason::InvalidSource)
237     Вызывает checkf(FoundSource.GetValue().GetObjectVariant().GetData() != nullptr, TEXT("Tested in EvaluateFieldPath"))
239     Записывает в ValidSource значение FoundSource.StealValue()
243 Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FoundDestination = EvaluateFieldPath(InExecutionSource, InBinding.DestinationFieldPath);
244 Если (FoundDestination.HasError())
246   Возвращает MakeError(EExecutionFailingReason::InvalidDestination)
248 Вызывает checkf(FoundDestination.GetValue().GetObjectVariant().GetData() != nullptr, TEXT("Tested in EvaluateFieldPath"))
250 Объявляет — UE::MVVM::FFunctionContext ConversionFunction;
251 Если (InBinding.ConversionFunctionFieldPath.IsValid())
253   Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FoundConversionFunction = EvaluateFieldPath(InExecutionSource, InBinding.ConversionFunctionFieldPath);
254   Если (FoundConversionFunction.HasError() || !FoundConversionFunction.GetValue().GetFieldVariant().IsFunction())
256     Возвращает MakeError(EExecutionFailingReason::InvalidConversionFunction)
259   Если (FoundConversionFunction.GetValue().GetFieldVariant().GetFunction()->HasAllFunctionFlags(FUNC_Static))
261     Записывает в ConversionFunction значение UE::MVVM::FFunctionContext::MakeStaticFunction(FoundConversionFunction.GetValue().GetFieldVariant().GetFunction())
263   Иначе
263     Если (!FoundConversionFunction.GetValue().GetObjectVariant().IsUObject())
265       Возвращает MakeError(EExecutionFailingReason::InvalidConversionFunction)
267     Иначе
269       Записывает в ConversionFunction значение UE::MVVM::FFunctionContext(FoundConversionFunction.GetValue().GetObjectVariant().GetUObject(), FoundConversionFunction.GetValue().GetFieldVariant().GetFunction())
273 Возвращает ExecuteImpl(ValidSource, FoundDestination.GetValue(), ConversionFunction, InFunctionType)
```

<a id="sym-693786"></a>

## FMVVMCompiledBindingLibrary::ExecuteImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 277 · function

```
TValueOrError<void,FMVVMCompiledBindingLibrary::EExecutionFailingReason> FMVVMCompiledBindingLibrary::ExecuteImpl(UE::MVVM::FFieldContext & Source,UE::MVVM::FFieldContext & Destination,UE::MVVM::FFunctionContext & ConversionFunction,EConversionFunctionType FunctionType) const
```

AST · строки 277–314

```
279 Если (FunctionType != EConversionFunctionType::Complex)
281   Вызывает check(!Source.GetObjectVariant().IsEmpty())
282   Вызывает check(!Source.GetObjectVariant().IsNull())
283   Вызывает check(!Source.GetFieldVariant().IsEmpty())
284   Если (!Source.GetObjectVariant().GetOwner()->IsChildOf(Source.GetFieldVariant().GetOwner()))
286     Возвращает MakeError(EExecutionFailingReason::InvalidCast)
289 Вызывает check(!Destination.GetObjectVariant().IsEmpty())
290 Вызывает check(!Destination.GetObjectVariant().IsNull())
291 Вызывает check(!Destination.GetFieldVariant().IsEmpty())
292 Если (!Destination.GetObjectVariant().GetOwner()->IsChildOf(Destination.GetFieldVariant().GetOwner()))
294   Возвращает MakeError(EExecutionFailingReason::InvalidCast)
297 Если (ConversionFunction.GetFunction())
299   Если (FunctionType == EConversionFunctionType::Complex)
301     Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Destination, ConversionFunction)
303   Иначе
305     Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, ConversionFunction)
308 Иначе
310   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
313 Возвращает MakeValue()
```

<a id="sym-693787"></a>

## UE::MVVM::Private::EvaluateFieldPathObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 319 · function

```
UObject * UE::MVVM::Private::EvaluateFieldPathObject(UObject * Container,UFunction * Function,const FObjectPropertyBase * ReturnObjectProperty)
```

AST · строки 319–327

```
321 Объявляет — void* DataPtr = FMemory_Alloca_Aligned(Function->ParmsSize, Function->GetMinAlignment());
322 Вызывает ReturnObjectProperty->InitializeValue(DataPtr)
323 Вызывает Container->ProcessEvent(Function, DataPtr)
324 Объявляет — UObject* NewContainer = ReturnObjectProperty->GetObjectPropertyValue_InContainer(DataPtr);
325 Вызывает ReturnObjectProperty->DestroyValue(DataPtr)
326 Возвращает NewContainer
```

<a id="sym-693788"></a>

## FMVVMCompiledBindingLibrary::CanAccessLoadedProperiesAtIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 330 · function

```
bool FMVVMCompiledBindingLibrary::CanAccessLoadedProperiesAtIndex(int16 index) const
```

AST · строки 330–345

```
332 Если (LoadedProperties.IsValidIndex(index))
334   Возвращает true
336 Объявляет — FString LoadedPropertiesString;
337 Цикл — for (int32 i = 0; i < LoadedProperties.Num(); ++i)
339   Вызывает LoadedPropertiesString.Append(FString::Format(TEXT("{0}, "), { LoadedProperties[i]->GetNameCPP() }))
341 Объявляет — FString DebugLoadedProperties = FString::Format(TEXT("{0} on {1}. LoadedProperties : {2}"), { index, LoadedProperties.Num(), LoadedPropertiesString });
343 Вызывает UE_LOGF(LogMVVM, Error, "LoadedProperties.IsValidIndex(PathIndex.Index) failed. '%ls'", *DebugLoadedProperties)
344 Возвращает false
```

<a id="sym-693789"></a>

## FMVVMCompiledBindingLibrary::EvaluateFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 347 · function

```
TValueOrError<UE::MVVM::FFieldContext,void> FMVVMCompiledBindingLibrary::EvaluateFieldPath(UObject * InExecutionSource,const FMVVMVCompiledFieldPath & InFieldPath) const
```

AST · строки 347–461

```
349 Если (InExecutionSource == nullptr)
351   Возвращает MakeError()
354 Ветка препроцессора — #if WITH_EDITORONLY_DATA
355   Объявляет — const bool bIsValidBinding = InFieldPath.CompiledBindingLibraryId == CompiledBindingLibraryId;
356   Если (InFieldPath.CompiledBindingLibraryId.IsValid() && !bIsValidBinding)
358     Вызывает ensureAlwaysMsgf(false, TEXT("The binding is from a different library."))
359     Возвращает MakeError()
363 Если (!InFieldPath.IsValid())
365   Возвращает MakeError()
368 Объявляет — UE::MVVM::FObjectVariant CurrentContainer = UE::MVVM::FObjectVariant(InExecutionSource);
369 Объявляет — const int32 IterationMax = InFieldPath.StartIndex + InFieldPath.Num - 1;
370 Вызывает checkf(IterationMax < FieldPaths.Num(), TEXT("The number of field is bigger than the number of field that was compiled."))
371 Цикл — for (int32 Index = InFieldPath.StartIndex; Index < IterationMax; ++Index)
373   Если (CurrentContainer.IsNull())
375     Возвращает MakeError()
378   Вызывает check(FieldPaths.IsValidIndex(Index))
379   Объявляет — FMVVMCompiledLoadedPropertyOrFunctionIndex PathIndex = FieldPaths[Index];
380   Если (PathIndex.bIsProperty)
382     Если (!CanAccessLoadedProperiesAtIndex(PathIndex.Index))
384       Возвращает MakeError()
386     Объявляет — const FProperty* Property = LoadedProperties[PathIndex.Index];
387     Если (!Property)
389       Возвращает MakeError()
392     Если (PathIndex.bIsObjectProperty)
394       Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property);
395       Вызывает check(ObjectProperty)
396       Объявляет — UObject* NewContainer = ObjectProperty->GetObjectPropertyValue_InContainer(CurrentContainer.GetData());
397       Вызывает CurrentContainer.SetUObject(NewContainer)
399     Иначе
399       Если (PathIndex.bIsScriptStructProperty)
401         Объявляет — const FStructProperty* StrutProperty = CastFieldChecked<const FStructProperty>(Property);
402         Если (StrutProperty->HasGetter())
404           Вызывает ensureAlwaysMsgf(false, TEXT("This is not supported since it would create a temporary structure and we would not able to return a valid container from that structure."))
405           Возвращает MakeError()
408         Вызывает CurrentContainer.SetUScriptStruct(StrutProperty->Struct, StrutProperty->ContainerPtrToValuePtr<void>(CurrentContainer.GetData()))
410       Иначе
412         Возвращает MakeError()
415   Иначе
417     Вызывает check(LoadedFunctions.IsValidIndex(PathIndex.Index))
418     Объявляет — const FLoadedFunction& LoadedFunction = LoadedFunctions[PathIndex.Index];
419     Объявляет — UFunction* Function = CurrentContainer.IsUObject() ? LoadedFunction.GetFunction(CurrentContainer.GetUObject()) : LoadedFunction.GetFunction();
420     Если (!Function)
422       Возвращает MakeError()
425     Если (PathIndex.bIsObjectProperty)
427       Объявляет — const FObjectPropertyBase* ReturnObjectProperty = CastFieldChecked<const FObjectPropertyBase>(UE::MVVM::BindingHelper::GetReturnProperty(Function));
428       Вызывает check(ReturnObjectProperty)
429       Вызывает check(Function->NumParms == 1)
431       Если (!CurrentContainer.IsUObject())
433         Возвращает MakeError()
436       Вызывает CurrentContainer.SetUObject(UE::MVVM::Private::EvaluateFieldPathObject(CurrentContainer.GetUObject(), Function, ReturnObjectProperty))
438     Иначе
438       Если (PathIndex.bIsScriptStructProperty)
440         Вызывает ensureAlwaysMsgf(false, TEXT("bIsScriptStructProperty is not supported since it would create a temporary structure and we would not able to return a valid container from that structure."))
441         Возвращает MakeError()
443       Иначе
445         Возвращает MakeError()
450 Если (CurrentContainer.IsNull())
452   Возвращает MakeError()
455 Объявляет — TValueOrError<UE::MVVM::FMVVMFieldVariant, void> FinalPath = GetFinalFieldFromPathImpl(CurrentContainer, InFieldPath);
456 Если (FinalPath.HasError())
458   Возвращает MakeError()
460 Возвращает MakeValue(MoveTemp(CurrentContainer), FinalPath.StealValue())
```

<a id="sym-693790"></a>

## FMVVMCompiledBindingLibrary::GetFinalFieldFromPathImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 464 · function

```
TValueOrError<UE::MVVM::FMVVMFieldVariant,void> FMVVMCompiledBindingLibrary::GetFinalFieldFromPathImpl(UE::MVVM::FObjectVariant CurrentContainer,const FMVVMVCompiledFieldPath & InFieldPath) const
```

AST · строки 464–497

```
466 Объявляет — const int32 IterationMax = InFieldPath.StartIndex + InFieldPath.Num - 1;
468 Объявляет — UE::MVVM::FMVVMFieldVariant FinalField;
469 Вызывает check(FieldPaths.IsValidIndex(IterationMax))
470 Объявляет — FMVVMCompiledLoadedPropertyOrFunctionIndex FinalPathIndex = FieldPaths[IterationMax];
471 Если (FinalPathIndex.bIsProperty)
473   Если (!CanAccessLoadedProperiesAtIndex(FinalPathIndex.Index))
475     Возвращает MakeError()
477   Объявляет — FProperty* Property = LoadedProperties[FinalPathIndex.Index];
478   Если (!Property)
480     Возвращает MakeError()
482   Вызывает FinalField.SetProperty(Property)
484 Иначе
486   Вызывает check(LoadedFunctions.IsValidIndex(FinalPathIndex.Index))
487   Объявляет — const FLoadedFunction& LoadedFunction = LoadedFunctions[FinalPathIndex.Index];
488   Объявляет — UFunction* Function = CurrentContainer.IsUObject() ? LoadedFunction.GetFunction(CurrentContainer.GetUObject()) : LoadedFunction.GetFunction();
489   Если (!Function)
491     Возвращает MakeError()
493   Вызывает FinalField.SetFunction(Function)
496 Возвращает MakeValue(MoveTemp(FinalField))
```

<a id="sym-693791"></a>

## FMVVMCompiledBindingLibrary::FieldPathToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMCompiledBindingLibrary.cpp, строка 500 · function

```
TValueOrError<FString,FString> FMVVMCompiledBindingLibrary::FieldPathToString(FMVVMVCompiledFieldPath FieldPath,bool bUseDisplayName) const
```

AST с фрагментами · строки 500–640

```
502 Ветка препроцессора — #if WITH_EDITORONLY_DATA
503   Объявляет — const bool bIsValidBinding = FieldPath.CompiledBindingLibraryId == CompiledBindingLibraryId;
504   Если (FieldPath.CompiledBindingLibraryId.IsValid() && !bIsValidBinding)
506     Вызывает ensureAlwaysMsgf(false, TEXT("The binding is from a different library."))
507     Возвращает MakeError<FString>(TEXT("The binding is from a different library."))
511 Объявляет — const bool bIsLoaded = IsLoaded();
513 Объявляет — bool bHasError = false;
514 Объявляет — TStringBuilder<512> StringBuilder;
515 Объявляет — const int32 IterationMax = FieldPath.StartIndex + FieldPath.Num;
516 Вызывает checkf(IterationMax <= FieldPaths.Num(), TEXT("The number of field is bigger than the number of field that was compiled."))
517 Цикл — for (int32 Index = FieldPath.StartIndex; Index < IterationMax; ++Index)
519   Если (StringBuilder.Len() > 0)
521     Операция — StringBuilder << TEXT('.')
524   Вызывает check(FieldPaths.IsValidIndex(Index))
525   Объявляет — FMVVMCompiledLoadedPropertyOrFunctionIndex PathIndex = FieldPaths[Index];
526   Если (bIsLoaded)
528     Если (PathIndex.bIsProperty)
530       Если (LoadedProperties.IsValidIndex(PathIndex.Index))
532         Объявляет — const FProperty* Property = LoadedProperties[PathIndex.Index];
533         Если (!Property)
535           Операция — StringBuilder << TEXT("<Invalid>")
536           Записывает в bHasError значение true
538         Иначе
540           Ветка препроцессора — #if WITH_EDITOR
541             Если (bUseDisplayName)
543               Операция — StringBuilder << Property->GetDisplayNameText().ToString()
545             Фрагмент с неоднозначным синтаксисом — else
548           Операция — StringBuilder << Property->GetFName()
552       Иначе
554         Операция — StringBuilder << TEXT("<Invalid>")
555         Записывает в bHasError значение true
558     Иначе
560       Если (LoadedFunctions.IsValidIndex(PathIndex.Index))
562         Объявляет — const FLoadedFunction& LoadedFunction = LoadedFunctions[PathIndex.Index];
563         Объявляет — const UFunction* Function = LoadedFunction.GetFunction();
564         Если (!Function)
566           Операция — StringBuilder << TEXT("<Invalid>")
567           Записывает в bHasError значение true
569         Иначе
571           Ветка препроцессора — #if WITH_EDITOR
572             Если (bUseDisplayName)
574               Операция — StringBuilder << Function->GetDisplayNameText().ToString()
576             Фрагмент с неоднозначным синтаксисом — else
579           Операция — StringBuilder << Function->GetFName()
583       Иначе
585         Операция — StringBuilder << TEXT("<Invalid>")
586         Записывает в bHasError значение true
590   Иначе
592     Вызывает check(!bIsLoaded)
593     Объявляет — int32 CurrentIndex = PathIndex.Index;
594     Объявляет — bool bFound = false;
595     Перебор — for (const FMVVMVCompiledFields& Field : CompiledFields)
597       Если (PathIndex.bIsProperty)
599         Объявляет — const int32 NumberOfProperties = Field.GetPropertyNum();
600         Если (CurrentIndex < NumberOfProperties)
602           Объявляет — FName FieldName = Field.GetPropertyName(CompiledFieldNames, CurrentIndex);
603           Операция — StringBuilder << FieldName
604           Записывает в bFound значение true
605           Выходит из ближайшего цикла или switch — break;
607         Обновляет CurrentIndex операцией -= с NumberOfProperties
609       Иначе
611         Объявляет — const int32 NumberOfFunctions = Field.GetFunctionNum();
612         Если (CurrentIndex < NumberOfFunctions)
614           Объявляет — FName FieldName = Field.GetFunctionName(CompiledFieldNames, CurrentIndex);
615           Операция — StringBuilder << FieldName
616           Записывает в bFound значение true
617           Выходит из ближайшего цикла или switch — break;
619         Обновляет CurrentIndex операцией -= с NumberOfFunctions
623     Если (!bFound)
625       Операция — StringBuilder << TEXT("<Invalid>")
626       Записывает в bHasError значение true
631 Если (bHasError)
633   Возвращает MakeError<FString>(StringBuilder.ToString())
635 Иначе
638   Возвращает MakeValue<FString>(StringBuilder.ToString())
```

<a id="sym-693792"></a>

## UMVVMConversionLibrary::Conv_BoolToSlateVisibility

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMConversionLibrary.cpp, строка 7 · function

```
ESlateVisibility UMVVMConversionLibrary::Conv_BoolToSlateVisibility(bool bIsVisible,ESlateVisibility TrueCaseVisibility,ESlateVisibility FalseCaseVisibility)
```

Выбирает возвращаемое выражение по условию bIsVisible. При истинном условии вычисляется TrueCaseVisibility, при ложном — FalseCaseVisibility.

AST · строки 7–10

```
9 Возвращает bIsVisible ? TrueCaseVisibility : FalseCaseVisibility
```

<a id="sym-693793"></a>

## UE::MVVM::FieldPathHelper::Private::FindContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 31 · function

```
TValueOrError<UStruct *,FText> UE::MVVM::FieldPathHelper::Private::FindContainer(const FProperty * Property)
```

AST · строки 31–45

```
33 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property);
34 Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(Property);
36 Если (ObjectProperty)
38   Возвращает MakeValue(ObjectProperty->PropertyClass)
40 Иначе
40   Если (StructProperty)
42     Возвращает MakeValue(StructProperty->Struct)
44 Возвращает MakeError(FText::Format(LOCTEXT("InvalidPropertyTypeInSourcePath", "Only object or struct properties can be used as source paths. '{0}' is a '{1}'."), FText::FromString(Property->GetName()), FText::FromString(Property->GetClass()->GetName())))
```

<a id="sym-693794"></a>

## UE::MVVM::FieldPathHelper::Private::FindProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 48 · function

```
const FProperty * UE::MVVM::FieldPathHelper::Private::FindProperty(FMVVMConstFieldVariant Field)
```

AST · строки 48–59

```
50 Если (Field.IsProperty())
52   Возвращает Field.GetProperty()
54 Иначе
54   Если (Field.IsFunction() && Field.GetFunction())
56     Возвращает BindingHelper::GetReturnProperty(Field.GetFunction())
58 Возвращает nullptr
```

<a id="sym-693795"></a>

## UE::MVVM::FieldPathHelper::Private::GetMostUpToDateStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 61 · function

```
const UStruct * UE::MVVM::FieldPathHelper::Private::GetMostUpToDateStruct(const UStruct * Struct)
```

AST · строки 61–72

```
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (const UClass* Class = Cast<UClass>(Struct))
66     Возвращает FBlueprintEditorUtils::GetMostUpToDateClass(Class)
68   Возвращает Struct
69   Ветка препроцессора — #else
70     Возвращает Struct
```

<a id="sym-693796"></a>

## UE::MVVM::FieldPathHelper::Private::TransformWithAccessor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 75 · function

```
TValueOrError<FMVVMConstFieldVariant,FText> UE::MVVM::FieldPathHelper::Private::TransformWithAccessor(const UStruct * CurrentContainer,FMVVMConstFieldVariant CurrentField,bool bForReading)
```

AST · строки 75–124

```
77 Ветка препроцессора — #if WITH_EDITORONLY_DATA
78   Если (bForReading)
80     Если (!CurrentField.GetProperty()->HasGetter())
82       Объявляет — const FString& BlueprintGetter = CurrentField.GetProperty()->GetMetaData(Private::NAME_BlueprintGetter);
83       Если (!BlueprintGetter.IsEmpty())
85         Объявляет — FMVVMConstFieldVariant NewField = BindingHelper::FindFieldByName(CurrentContainer, FMVVMBindingName(*BlueprintGetter));
86         Если (NewField.IsFunction())
88           Записывает в CurrentField значение NewField
90         Иначе
92           Возвращает MakeError(FText::Format(LOCTEXT("BlueprintGetterNotFound", "The BlueprintGetter '{0}' could not be found on object '{1}'."), FText::FromString(BlueprintGetter), FText::FromString(CurrentContainer->GetName())) )
100   Иначе
102     Если (!CurrentField.GetProperty()->HasSetter())
104       Объявляет — const FString& BlueprintSetter = CurrentField.GetProperty()->GetMetaData(Private::NAME_BlueprintSetter);
105       Если (!BlueprintSetter.IsEmpty())
107         Объявляет — FMVVMConstFieldVariant NewField = BindingHelper::FindFieldByName(CurrentContainer, FMVVMBindingName(*BlueprintSetter));
108         Если (NewField.IsFunction())
110           Записывает в CurrentField значение NewField
112         Иначе
114           Возвращает MakeError(FText::Format(LOCTEXT("BlueprintSetterNotFound", "The BlueprintSetter '{0}' could not be found on object '{1}'."), FText::FromString(BlueprintSetter), FText::FromString(CurrentContainer->GetName())) )
123 Возвращает MakeValue(CurrentField)
```

<a id="sym-693797"></a>

## UE::MVVM::FieldPathHelper::GenerateFieldPathList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 129 · function

```
TValueOrError<TArray<FMVVMConstFieldVariant>,FText> UE::MVVM::FieldPathHelper::GenerateFieldPathList(const UClass * InFrom,FStringView InFieldPath,bool bForReading)
```

AST · строки 129–203

```
131 Если (InFrom == nullptr)
133   Возвращает MakeError(LOCTEXT("SourceClassInvalid", "The source class is invalid."))
135 Если (InFieldPath.IsEmpty())
137   Возвращает MakeError(LOCTEXT("FieldPathEmpty", "The field path is empty."))
139 Если (InFieldPath[InFieldPath.Len() - 1] == TEXT('.'))
141   Возвращает MakeError(LOCTEXT("FieldPathEndsInPeriod", "The field path cannot end with a '.' character."))
144 Объявляет — FMemMark Mark(FMemStack::Get());
145 Объявляет — TArray<FMVVMConstFieldVariant, TMemStackAllocator<>> Result;
147 Объявляет — const UStruct* CurrentContainer = InFrom;
151 Объявляет — int32 FoundIndex = INDEX_NONE;
152 Цикл с условием — while (InFieldPath.FindChar(TEXT('.'), FoundIndex))
154   Объявляет — FMVVMConstFieldVariant Field = BindingHelper::FindFieldByName(CurrentContainer, FMVVMBindingName(FName(FoundIndex, InFieldPath.GetData())));
155   Если (Field.IsEmpty())
157     Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotExistInStruct", "The field '{0}' does not exist in the struct '{1}'."), FText::FromName(FName(FoundIndex, InFieldPath.GetData())), CurrentContainer ? FText::FromString(CurrentContainer->GetName()) : LOCTEXT("None", "<none>")) )
162   Иначе
162     Если (Field.IsProperty())
164       Объявляет — TValueOrError<UStruct*, FText> FoundContainer = Private::FindContainer(Field.GetProperty());
165       Если (FoundContainer.HasError())
167         Возвращает MakeError(FoundContainer.StealError())
169       Записывает в CurrentContainer значение FoundContainer.GetValue()
172   Если (Field.IsFunction())
174     Объявляет — const FProperty* ReturnProperty = BindingHelper::GetReturnProperty(Field.GetFunction());
175     Объявляет — TValueOrError<UStruct*, FText> FoundContainer = Private::FindContainer(ReturnProperty);
176     Если (FoundContainer.HasError())
178       Возвращает MakeError(FoundContainer.StealError())
180     Записывает в CurrentContainer значение FoundContainer.GetValue()
183   Записывает в InFieldPath значение InFieldPath.RightChop(FoundIndex + 1)
184   Вызывает Result.Add(Field)
188 Если (InFieldPath.Len() > 0)
190   Объявляет — FMVVMConstFieldVariant Field = BindingHelper::FindFieldByName(CurrentContainer, FMVVMBindingName(InFieldPath.GetData()));
191   Если (Field.IsEmpty())
193     Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotExistInStruct", "The field '{0}' does not exist in the struct '{1}'."), FText::FromStringView(InFieldPath), CurrentContainer ? FText::FromString(CurrentContainer->GetName()) : LOCTEXT("None", "<none>")) )
199   Вызывает Result.Add(Field)
202 Возвращает GenerateFieldPathList(Result, bForReading)
```

<a id="sym-693798"></a>

## UE::MVVM::FieldPathHelper::GenerateFieldPathList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 220 · function

```
TValueOrError<TArray<FMVVMConstFieldVariant>,FText> UE::MVVM::FieldPathHelper::GenerateFieldPathList(TArrayView<const FMVVMConstFieldVariant> InFieldPath,bool bForSourceBinding)
```

AST · строки 220–294

```
222 Если (InFieldPath.Num() == 0)
224   Возвращает MakeError(LOCTEXT("FieldPathEmpty", "The field path is empty."))
227 Объявляет — TArray<FMVVMConstFieldVariant> Result;
228 Вызывает Result.Reserve(InFieldPath.Num())
229 Объявляет — const UStruct* CurrentContainer = InFieldPath[0].GetOwner();
231 Цикл — for (int32 Index = 0; Index < InFieldPath.Num(); ++Index)
233   Объявляет — bool bLastField = Index == InFieldPath.Num() - 1;
234   Объявляет — FMVVMConstFieldVariant Field = InFieldPath[Index];
236   Если (Field.IsEmpty())
238     Возвращает MakeError(FText::Format(LOCTEXT("FieldIsEmpty", "The field at index '{0}' is empty."), Index))
241   Если (CurrentContainer == nullptr)
243     Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotExist", "The field '{0}' does not exist."), FText::FromName(Field.GetName())))
246   Объявляет — const UStruct* SkeletalOwner = Private::GetMostUpToDateStruct(Field.GetOwner());
247   Объявляет — const UStruct* SkeletalCurrentContainer = Private::GetMostUpToDateStruct(CurrentContainer);
248   Объявляет — const bool bIsChild = SkeletalOwner->IsChildOf(SkeletalCurrentContainer);
249   Объявляет — const bool bIsDownCast = SkeletalCurrentContainer->IsChildOf(SkeletalOwner);
250   Если (!(bIsChild || bIsDownCast))
252     Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotExistInStruct", "The field '{0}' does not exist in the struct '{1}'."), FText::FromName(Field.GetName()), FText::FromString(CurrentContainer->GetName())) )
258   Если (Field.IsProperty())
260     Объявляет — TValueOrError<FMVVMConstFieldVariant, FText> TransformedField = Private::TransformWithAccessor(Field.GetOwner(), Field, (bForSourceBinding || !bLastField));
261     Если (TransformedField.HasError())
263       Возвращает MakeError(TransformedField.StealError())
265     Записывает в Field значение TransformedField.StealValue()
266     Вызывает check(!Field.IsEmpty())
268     Если (!bLastField && Field.IsProperty())
270       Объявляет — TValueOrError<UStruct*, FText> FoundContainer = Private::FindContainer(Field.GetProperty());
271       Если (FoundContainer.HasError())
273         Возвращает MakeError(FoundContainer.StealError())
275       Записывает в CurrentContainer значение FoundContainer.GetValue()
279   Если (!bLastField && Field.IsFunction())
281     Объявляет — const FProperty* ReturnProperty = BindingHelper::GetReturnProperty(Field.GetFunction());
282     Объявляет — TValueOrError<UStruct*, FText> FoundContainer = Private::FindContainer(ReturnProperty);
283     Если (FoundContainer.HasError())
285       Возвращает MakeError(FoundContainer.StealError())
287     Записывает в CurrentContainer значение FoundContainer.GetValue()
290   Вызывает Result.Add(Field)
293 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-693799"></a>

## UE::MVVM::FieldPathHelper::GetNotifyBindingInfoFromFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 297 · function

```
TValueOrError<FParsedNotifyBindingInfo,FText> UE::MVVM::FieldPathHelper::GetNotifyBindingInfoFromFieldPath(const UClass * InAccessor,TArrayView<const FMVVMConstFieldVariant> InFieldPath)
```

AST · строки 297–396

```
303 Если (InAccessor == nullptr)
305   Возвращает MakeError(LOCTEXT("AccessorClassNull", "The accessor class is null."))
307 Если (InFieldPath.Num() == 0)
309   Возвращает MakeError(LOCTEXT("FieldPathEmpty", "The field path is empty."))
313 Объявляет — const UStruct* SkeletalFieldOwner = Private::GetMostUpToDateStruct(InFieldPath[0].GetOwner());
314 Объявляет — const UStruct* SkeletalAccessor = Private::GetMostUpToDateStruct(InAccessor);
315 Если (!SkeletalAccessor->IsChildOf(SkeletalFieldOwner))
317   Возвращает MakeError(LOCTEXT("FieldPathDoesntStartWithAccessor", "Field path that doesn't start with the accessor is not supported."))
321 Объявляет — FParsedNotifyBindingInfo Result;
322 Объявляет — bool bFoundViewModel = false;
323 Цикл — for (int32 Index = InFieldPath.Num() - 1; Index >= 0; --Index)
325   Объявляет — FMVVMConstFieldVariant Field = InFieldPath[Index];
327   Если (Field.IsEmpty())
329     Возвращает MakeError(FText::Format(LOCTEXT("FieldIsEmpty", "The field at index '{0}' is empty."), Index))
332   Объявляет — const UStruct* FieldOwner = Field.GetOwner();
333   Вызывает check(FieldOwner)
334   Объявляет — const UStruct* ParentContainerType = InAccessor;
335   Вызывает check(ParentContainerType)
336   Если (Index != 0)
338     Объявляет — const FProperty* ParentProperty = Private::FindProperty(InFieldPath[Index - 1]);
339     Если (ParentProperty == nullptr)
341       Возвращает MakeError(FText::Format(LOCTEXT("InvalidParentProperty", "The field at index '{0}' has an invalid parent."), Index))
344     Объявляет — TValueOrError<UStruct*, FText> FoundParentContainer = Private::FindContainer(ParentProperty);
345     Если (FoundParentContainer.HasError())
347       Возвращает MakeError(FoundParentContainer.StealError())
349     Записывает в ParentContainerType значение FoundParentContainer.GetValue()
352   Если (ParentContainerType == nullptr)
354     Возвращает MakeError(FText::Format(LOCTEXT("InvalidFieldParent", "The field '{0}' is not a container."), Index - 1))
357   Объявляет — const UStruct* SkeletalFieldOwner = Private::GetMostUpToDateStruct(FieldOwner);
358   Объявляет — const UStruct* SkeletalParentContainer = Private::GetMostUpToDateStruct(ParentContainerType);
359   Объявляет — const bool bIsChild = SkeletalFieldOwner->IsChildOf(SkeletalParentContainer);
360   Объявляет — const bool bIsDownCast = SkeletalParentContainer->IsChildOf(SkeletalFieldOwner);
361   Если (!(bIsChild || bIsDownCast))
363     Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotExistInStruct", "The field '{0}' does not exist in the struct '{1}'."), FText::FromName(Field.GetName()), FText::FromString(ParentContainerType->GetName())) )
370   Объявляет — const UClass* FieldOwnerAsClass = Cast<const UClass>(FieldOwner);
371   Если (FieldOwnerAsClass && FieldOwnerAsClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
373     Объявляет — FMVVMAvailableBinding AvailableBinding = UMVVMSubsystem::GetAvailableBindingForField(Field, InAccessor);
374     Если (AvailableBinding.IsValid() && AvailableBinding.HasNotify())
376       Если (!bFoundViewModel)
378         Записывает в Result.NotifyFieldClass значение const_cast<UClass*>(FieldOwnerAsClass)
379         Записывает в Result.NotifyFieldId значение FFieldNotificationId(AvailableBinding.GetBindingName().ToName())
380         Записывает в Result.ViewModelIndex значение Index - 1
381         Записывает в bFoundViewModel значение true
384     Иначе
384       Если (bFoundViewModel && Index != 0)
386         Записывает в Result значение FParsedNotifyBindingInfo()
389   Иначе
389     Если (bFoundViewModel)
391       Записывает в Result значение FParsedNotifyBindingInfo()
395 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-693800"></a>

## UE::MVVM::FieldPathHelper::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 399 · function

```
FString UE::MVVM::FieldPathHelper::ToString(TArrayView<const FMVVMFieldVariant> Fields)
```

AST · строки 399–411

```
401 Объявляет — TStringBuilder<512> Builder;
402 Цикл — for (int32 Index = 0; Index < Fields.Num(); ++Index)
404   Если (Index != 0)
406     Операция — Builder << TEXT(".")
408   Операция — Builder << Fields[Index].GetName()
410 Возвращает Builder.ToString()
```

<a id="sym-693801"></a>

## UE::MVVM::FieldPathHelper::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 414 · function

```
FString UE::MVVM::FieldPathHelper::ToString(TArrayView<const FMVVMConstFieldVariant> Fields)
```

AST · строки 414–426

```
416 Объявляет — TStringBuilder<512> Builder;
417 Цикл — for (int32 Index = 0; Index < Fields.Num(); ++Index)
419   Если (Index != 0)
421     Операция — Builder << TEXT(".")
423   Операция — Builder << Fields[Index].GetName()
425 Возвращает Builder.ToString()
```

<a id="sym-693802"></a>

## UE::MVVM::FieldPathHelper::ToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 428 · function

```
FText UE::MVVM::FieldPathHelper::ToText(TArrayView<const FMVVMFieldVariant> Fields)
```

AST · строки 428–439

```
430 Объявляет — TArray<FText> FieldNames;
431 Вызывает FieldNames.Reserve(Fields.Num())
433 Перебор — for (const FMVVMFieldVariant& Field : Fields)
435   Вызывает FieldNames.Add(FText::FromName(Field.GetName()))
438 Возвращает FText::Join(LOCTEXT("PropertyPathDelim", "."), FieldNames)
```

<a id="sym-693803"></a>

## UE::MVVM::FieldPathHelper::ToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 441 · function

```
FText UE::MVVM::FieldPathHelper::ToText(TArrayView<const FMVVMConstFieldVariant> Fields)
```

AST · строки 441–452

```
443 Объявляет — TArray<FText> FieldNames;
444 Вызывает FieldNames.Reserve(Fields.Num())
446 Перебор — for (const FMVVMConstFieldVariant& Field : Fields)
448   Вызывает FieldNames.Add(FText::FromName(Field.GetName()))
451 Возвращает FText::Join(LOCTEXT("PropertyPathDelim", "."), FieldNames)
```

<a id="sym-693804"></a>

## UE::MVVM::FieldPathHelper::EvaluateObjectProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 454 · function

```
TValueOrError<UObject *,void> UE::MVVM::FieldPathHelper::EvaluateObjectProperty(const FFieldContext & InSource)
```

AST · строки 454–495

```
456 Если (InSource.GetObjectVariant().IsNull())
458   Возвращает MakeError()
461 Объявляет — const bool bIsProperty = InSource.GetFieldVariant().IsProperty();
462 Объявляет — const FProperty* GetterType = bIsProperty ? InSource.GetFieldVariant().GetProperty() : BindingHelper::GetReturnProperty(InSource.GetFieldVariant().GetFunction());
463 Вызывает check(GetterType)
465 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(GetterType);
466 Если (ObjectProperty == nullptr)
468   Возвращает MakeError()
471 Если (bIsProperty)
473   Возвращает MakeValue(ObjectProperty->GetObjectPropertyValue_InContainer(InSource.GetObjectVariant().GetData()))
475 Иначе
477   Вызывает check(InSource.GetObjectVariant().IsUObject())
478   Вызывает check(InSource.GetObjectVariant().GetUObject())
480   Объявляет — UFunction* Function = InSource.GetFieldVariant().GetFunction();
481   Объявляет — const UStruct* SkeletalFunctionOwner = Private::GetMostUpToDateStruct(Function->GetOuterUClass());
482   Объявляет — const UStruct* SkeletalObjectClass = Private::GetMostUpToDateStruct(InSource.GetObjectVariant().GetUObject()->GetClass());
483   Если (!SkeletalObjectClass->IsChildOf(SkeletalFunctionOwner))
485     Возвращает MakeError()
488   Объявляет — void* DataPtr = FMemory_Alloca_Aligned(Function->ParmsSize, Function->GetMinAlignment());
489   Вызывает ObjectProperty->InitializeValue(DataPtr)
490   Вызывает InSource.GetObjectVariant().GetUObject()->ProcessEvent(Function, DataPtr)
491   Объявляет — UObject* Result = ObjectProperty->GetObjectPropertyValue_InContainer(DataPtr);
492   Вызывает ObjectProperty->DestroyValue(DataPtr)
493   Возвращает MakeValue(Result)
```

<a id="sym-693805"></a>

## UE::MVVM::FieldPathHelper::GetFieldAsContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 497 · function

```
TValueOrError<const UStruct *,void> UE::MVVM::FieldPathHelper::GetFieldAsContainer(const UE::MVVM::FMVVMConstFieldVariant Field)
```

AST · строки 497–521

```
499 Объявляет — const FProperty* PropertyToTest = nullptr;
500 Если (Field.IsProperty())
502   Записывает в PropertyToTest значение Field.GetProperty()
504 Иначе
504   Если (Field.IsFunction())
506     Записывает в PropertyToTest значение BindingHelper::GetReturnProperty(Field.GetFunction())
509 Если (PropertyToTest)
511   Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(PropertyToTest))
513     Возвращает MakeValue(ObjectProperty->PropertyClass)
515   Иначе
515     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(PropertyToTest))
517       Возвращает MakeValue(StructProperty->Struct)
520 Возвращает MakeError()
```

<a id="sym-693806"></a>

## UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Bindings/MVVMFieldPathHelper.cpp, строка 523 · function

```
const UWidgetBlueprintGeneratedClass * UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(TArray<UE::MVVM::FMVVMConstFieldVariant> ComponentPaths,const UWidgetBlueprintGeneratedClass * Accessor)
```

AST · строки 523–546

```
525 Объявляет — const UWidgetBlueprintGeneratedClass* ResultWidgetBlueprintGeneratedClass = Accessor;
527 Цикл — for (int32 Index = 0; Index < ComponentPaths.Num(); ++Index)
529   Объявляет — const UE::MVVM::FMVVMConstFieldVariant& Field = ComponentPaths[Index];
530   Если (Field.IsProperty())
532     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Field.GetProperty()))
534       Если (ObjectProperty->PropertyClass->IsChildOf(UUIComponent::StaticClass()))
536         Если (const UWidgetBlueprintGeneratedClass* OwnerWidgetBlueprintGeneratedClass = Cast<UWidgetBlueprintGeneratedClass>(ObjectProperty->GetOwnerClass()))
538           Записывает в ResultWidgetBlueprintGeneratedClass значение OwnerWidgetBlueprintGeneratedClass
539           Выходит из ближайшего цикла или switch — break;
545 Возвращает ResultWidgetBlueprintGeneratedClass
```

<a id="sym-693807"></a>

## UE::MVVM::FDebugging::FView::FView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 14 · function

```
UE::MVVM::FDebugging::FView::FView(const UMVVMView * InView)
```

Границы Ctags · строки 14–18

```
17 Пустое тело функции.
```

<a id="sym-693808"></a>

## UE::MVVM::FDebugging::FView::FView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 20 · function

```
UE::MVVM::FDebugging::FView::FView(const UUserWidget * InUserWidget,const UMVVMView * InView)
```

Границы Ctags · строки 20–24

```
23 Пустое тело функции.
```

<a id="sym-693809"></a>

## UE::MVVM::FDebugging::BroadcastViewConstructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 29 · function

```
void UE::MVVM::FDebugging::BroadcastViewConstructed(const UMVVMView * InView)
```

AST · строки 29–32

```
31 Вызывает OnViewConstructed.Broadcast(InView, FViewConstructedArgs())
```

<a id="sym-693810"></a>

## UE::MVVM::FDebugging::BroadcastViewBeginDestruction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 37 · function

```
void UE::MVVM::FDebugging::BroadcastViewBeginDestruction(const UMVVMView * InView)
```

AST · строки 37–40

```
39 Вызывает OnViewBeginDestruction.Broadcast(InView, FViewBeginDestructionArgs())
```

<a id="sym-693811"></a>

## UE::MVVM::FDebugging::FViewSourceValueArgs::FViewSourceValueArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 43 · function

```
UE::MVVM::FDebugging::FViewSourceValueArgs::FViewSourceValueArgs(const FMVVMViewClass_SourceKey & InClass,const FMVVMView_SourceKey & InView)
```

Границы Ctags · строки 43–47

```
46 Пустое тело функции.
```

<a id="sym-693812"></a>

## UE::MVVM::FDebugging::BroadcastViewSourceValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 51 · function

```
void UE::MVVM::FDebugging::BroadcastViewSourceValueChanged(const UMVVMView * InView,const FMVVMViewClass_SourceKey ClassSourceKey,const FMVVMView_SourceKey ViewSourceKey)
```

AST · строки 51–54

```
53 Вызывает OnViewSourceValueChanged.Broadcast(InView, FViewSourceValueArgs(ClassSourceKey, ViewSourceKey))
```

<a id="sym-693813"></a>

## UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 57 · function

```
UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs(FMVVMViewClass_BindingKey InBinding)
```

Границы Ctags · строки 57–60

```
59 Пустое тело функции.
```

<a id="sym-693814"></a>

## UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 62 · function

```
UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs(FMVVMViewClass_BindingKey InBinding,FMVVMCompiledBindingLibrary::EExecutionFailingReason InResult)
```

Границы Ctags · строки 62–66

```
65 Пустое тело функции.
```

<a id="sym-693815"></a>

## UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 70 · function

```
void UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(const UMVVMView * InView,const FLibraryBindingExecutedArgs & Args)
```

AST · строки 70–74

```
72 Вызывает check(InView)
73 Вызывает OnLibraryBindingExecuted.Broadcast(FView(InView), Args)
```

<a id="sym-693816"></a>

## UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 76 · function

```
void UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(const UMVVMView * InView,FMVVMViewClass_BindingKey InBinding)
```

AST · строки 76–83

```
78 Если (OnLibraryBindingExecuted.IsBound())
80   Вызывает check(InView)
81   Вызывает OnLibraryBindingExecuted.Broadcast(FView(InView), FLibraryBindingExecutedArgs(InBinding))
```

<a id="sym-693817"></a>

## UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Debugging/MVVMDebugging.cpp, строка 85 · function

```
void UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(const UMVVMView * InView,FMVVMViewClass_BindingKey InBinding,FMVVMCompiledBindingLibrary::EExecutionFailingReason InResult)
```

AST · строки 85–92

```
87 Если (OnLibraryBindingExecuted.IsBound())
89   Вызывает check(InView)
90   Вызывает OnLibraryBindingExecuted.Broadcast(FView(InView), FLibraryBindingExecutedArgs(InBinding, InResult))
```

<a id="sym-693818"></a>

## UMVVMViewListViewBaseClassExtension::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewListViewBaseExtension.cpp, строка 19 · function

```
void UMVVMViewListViewBaseClassExtension::Initialize(UMVVMViewListViewBaseClassExtension::FInitListViewBaseExtensionArgs InArgs)
```

AST · строки 19–24

```
21 Записывает в WidgetName значение InArgs.WidgetName
22 Записывает в WidgetPath значение InArgs.WidgetPath
23 Записывает в EntryViewModelName значение InArgs.EntryViewModelName
```

<a id="sym-693819"></a>

## UMVVMViewListViewBaseClassExtension::OnSourcesInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewListViewBaseExtension.cpp, строка 27 · function

```
void UMVVMViewListViewBaseClassExtension::OnSourcesInitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

AST · строки 27–65

```
29 Вызывает check(View->GetViewClass())
30 Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FieldPathResult = View->GetViewClass()->GetBindingLibrary().EvaluateFieldPath(UserWidget, WidgetPath);
32 Если (FieldPathResult.HasValue())
34   Объявляет — TValueOrError<UObject*, void> ObjectResult = UE::MVVM::FieldPathHelper::EvaluateObjectProperty(FieldPathResult.GetValue());
35   Если (ObjectResult.HasValue() && ObjectResult.GetValue() != nullptr)
37     Если (UListViewBase* ListWidget = Cast<UListViewBase>(ObjectResult.GetValue()))
39       Вызывает CachedListViewWidgets.Add(FObjectKey(View), ListWidget)
40       Вызывает ListWidget->OnEntryWidgetGenerated().AddUObject(this, &UMVVMViewListViewBaseClassExtension::HandleSetViewModelOnEntryWidget, UserWidget, ListWidget, EntryViewModelName)
42     Иначе
44       Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
45       Вызывает Log.Error(FText::Format(LOCTEXT("BindToEntryGenerationFailWidgetNotList", "The object property '{0}' is not of type ListViewBase, but has an Viewmodel extension meant for ListViewBase widgets. The extension won't have any effects.") , FText::FromName(ObjectResult.GetValue()->GetFName()) ))
50   Иначе
52     Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
53     Вызывает Log.Error(FText::Format(LOCTEXT("BindToEntryGenerationFailInvalidObjectPropertyWidget", "The property object for list-type widget '{0}' is not found, so viewmodels won't be bound to its entries.") , FText::FromName(WidgetName) ))
58 Иначе
60   Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
61   Вызывает Log.Error(FText::Format(LOCTEXT("BindToEntryGenerationFailInvalidFieldPathWidget", "The field path for list-type widget '{0}' is invalid, so viewmodels won't be bound to its entries.") , FText::FromName(WidgetName) ))
```

<a id="sym-693820"></a>

## UMVVMViewListViewBaseClassExtension::OnSourcesUninitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewListViewBaseExtension.cpp, строка 67 · function

```
void UMVVMViewListViewBaseClassExtension::OnSourcesUninitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

AST · строки 67–77

```
69 Объявляет — TWeakObjectPtr<UListViewBase> ListWidget;
70 Если (CachedListViewWidgets.RemoveAndCopyValue(FObjectKey(View), ListWidget))
72   Если (UListViewBase* ListWidgetPtr = ListWidget.Get())
74     Вызывает ListWidgetPtr->OnEntryWidgetGenerated().RemoveAll(this)
```

<a id="sym-693821"></a>

## UMVVMViewListViewBaseClassExtension::HandleSetViewModelOnEntryWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewListViewBaseExtension.cpp, строка 79 · function

```
void UMVVMViewListViewBaseClassExtension::HandleSetViewModelOnEntryWidget(UUserWidget & EntryWidget,UUserWidget * OwningUserWidget,UListViewBase * ListWidget,FName EntryViewmodelName)
```

AST · строки 79–98

```
81 Если (UMVVMView* View = UMVVMSubsystem::GetViewFromUserWidget(&EntryWidget))
83   Если (UObject* EntryObj = ListWidget->GetListObjectFromEntry(EntryWidget))
85     Если (EntryObj->Implements<UNotifyFieldValueChanged>())
87       Вызывает View->SetViewModel(EntryViewmodelName, EntryObj)
89     Иначе
91       Объявляет — UE::MVVM::FMessageLog Log(OwningUserWidget);
92       Вызывает Log.Error(FText::Format(LOCTEXT("SetViewModelOnEntryWidgetFailNotViewModel", "Trying to set an object that is not a viewmodel on entries of list-type widget '{0}'. Check the implementation of widget '{0}' and make sure the function GetListObjectFromEntry is overriden to return a viewmodel object. If you do not wish to set viewmodels on the entries of this widget, please remove the corresonding Viewmodel extension from it.") , FText::FromName(WidgetName) ))
```

<a id="sym-693822"></a>

## UMVVMPanelWidgetViewExtension::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 18 · function

```
void UMVVMPanelWidgetViewExtension::Initialize(UMVVMViewPanelWidgetClassExtension * InClassExtension,UPanelWidget * InPanelWidget)
```

AST · строки 18–22

```
20 Записывает в ClassExtension значение InClassExtension
21 Записывает в PanelWidget значение InPanelWidget
```

<a id="sym-693823"></a>

## UMVVMPanelWidgetViewExtension::BP_SetItems

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 24 · function

```
void UMVVMPanelWidgetViewExtension::BP_SetItems(const TArray<UObject * > & InItems)
```

AST · строки 24–97

```
26 Если (!PanelWidget || !ClassExtension)
28   Завершает вызов без значения
32 Объявляет — TArray<TTuple<UPanelSlot*, TScriptInterface<INotifyFieldValueChanged>>> PreviousSlots;
33 Перебор — for (UPanelSlot* Slot : PanelWidget->GetSlots())
35   Если (UUserWidget* Content = Cast<UUserWidget>(Slot->Content))
38     Если (Content->GetClass() == ClassExtension->GetEntryWidgetClass().Get())
40       Если (UMVVMView* View = UMVVMSubsystem::GetViewFromUserWidget(Content))
42         Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = View->GetViewModel(ClassExtension->GetEntryViewModelName());
43         Если (Interface.GetObject() && Interface.GetObject()->GetClass() == ClassExtension->GetEntryViewModelClass())
45           Вызывает PreviousSlots.Emplace(Slot, Interface)
52 Объявляет — UClass* SelectedVMClass = ClassExtension->GetEntryViewModelClass();
53 Объявляет — UUserWidget* OwningUserWidget = GetUserWidget();
55 Объявляет — TArray<TTuple<UPanelSlot*, UWidget*>> NewSlots;
56 Цикл — for (int32 ItemIndex = 0; ItemIndex < InItems.Num(); ++ItemIndex)
58   Если (UObject* Item = InItems[ItemIndex])
60     Объявляет — const TTuple<UPanelSlot*, TScriptInterface<INotifyFieldValueChanged>>* FoundObject = PreviousSlots.FindByPredicate([Item](const auto& Other) { return Other.Value.GetObject() == Item; });
65     Если (Item && OwningUserWidget && Item->GetClass() != SelectedVMClass)
67       Объявляет — UE::MVVM::FMessageLog Log(OwningUserWidget);
68       Вызывает Log.Warning(FText::Format(LOCTEXT("SetPanelWidgetItemsViewmodelTypeMismatch", "The item {0} passed as an entry of widget {1} is not a viewmodel of the selected type {2}.") , FText::FromString(Item->GetName()), FText::FromString(PanelWidget->GetName()), FText::FromString(SelectedVMClass->GetName()) ))
73     Если (!FoundObject)
75       Объявляет — UUserWidget* EntryWidget = UUserWidget::CreateWidgetInstance(*PanelWidget, ClassExtension->GetEntryWidgetClass(), NAME_None);
76       Вызывает ensure(EntryWidget)
78       Вызывает SetViewModelOnEntryWidget(EntryWidget, Item, OwningUserWidget)
79       Вызывает NewSlots.Add(TTuple<UPanelSlot*, UWidget*>(ClassExtension->GetSlotTemplate(), EntryWidget))
81     Иначе
83       Вызывает NewSlots.Add(TTuple<UPanelSlot*, UWidget*>(FoundObject->Key, FoundObject->Key->Content))
84       Вызывает PreviousSlots.RemoveSingleSwap(*FoundObject)
87   Иначе
89     Объявляет — UE::MVVM::FMessageLog Log(OwningUserWidget);
90     Вызывает Log.Warning(FText::Format(LOCTEXT("SetPanelWidgetItemsViewmodelNullObject", "The item at index {0} passed as an entry of widget {1} is null. An entry widget won't be generated for this item.") , ItemIndex, FText::FromString(PanelWidget->GetName()) ))
96 Вызывает ReplaceAllSlots(NewSlots)
```

<a id="sym-693824"></a>

## UMVVMPanelWidgetViewExtension::BP_SetItems::__anone26535c30102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 61 · function

```
UMVVMPanelWidgetViewExtension::BP_SetItems::__anone26535c30102(const auto& Other)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [Item]
62 Возвращает Other.Value.GetObject() == Item
```

<a id="sym-693825"></a>

## UMVVMPanelWidgetViewExtension::SetViewModelOnEntryWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 99 · function

```
void UMVVMPanelWidgetViewExtension::SetViewModelOnEntryWidget(UUserWidget * EntryWidget,UObject * ViewModelObject,UUserWidget * OwningUserWidget)
```

AST · строки 99–118

```
101 Если (UMVVMView* View = UMVVMSubsystem::GetViewFromUserWidget(EntryWidget))
103   Если (ViewModelObject->Implements<UNotifyFieldValueChanged>())
105     Вызывает View->SetViewModel(ClassExtension->GetEntryViewModelName(), ViewModelObject)
107   Иначе
109     Если (OwningUserWidget)
111       Объявляет — UE::MVVM::FMessageLog Log(OwningUserWidget);
112       Вызывает Log.Error(FText::Format(LOCTEXT("SetViewModelOnEntryWidgetFailNotViewModel", "Trying to set an object that is not a viewmodel on entries of panel-type widget '{0}'. If you do not wish to set viewmodels on the entries of this widget, please remove the corresonding Viewmodel extension from it.") , FText::FromName(ClassExtension->GetWidgetName()) ))
```

<a id="sym-693826"></a>

## UMVVMPanelWidgetViewExtension::ReplaceAllSlots

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 120 · function

```
void UMVVMPanelWidgetViewExtension::ReplaceAllSlots(TArrayView<TTuple<UPanelSlot *,UWidget * >> NewSlots)
```

AST · строки 120–156

```
122 Если (!PanelWidget || !ClassExtension)
124   Завершает вызов без значения
127 Объявляет — const int32 OldSlotsNum = PanelWidget->GetSlots().Num();
128 Объявляет — const int32 NewSlotsNum = NewSlots.Num();
129 Объявляет — const int32 MinSlotNum = FMath::Min(OldSlotsNum, NewSlotsNum);
132 Цикл — for (int32 SlotIndex = 0; SlotIndex < MinSlotNum; ++SlotIndex)
134   Вызывает PanelWidget->RemoveChildAt(SlotIndex)
135   Объявляет — UPanelSlot* NewSlot = PanelWidget->InsertChildAt(SlotIndex, NewSlots[SlotIndex].Value, NewSlots[SlotIndex].Key);
139 Если (OldSlotsNum > NewSlotsNum)
141   Цикл — for (int32 SlotIndex = OldSlotsNum - 1; SlotIndex >= NewSlotsNum; SlotIndex--)
143     Вызывает PanelWidget->RemoveChildAt(SlotIndex)
147 Иначе
147   Если (NewSlotsNum > OldSlotsNum)
149     Цикл — for (int32 SlotIndex = OldSlotsNum; SlotIndex < NewSlotsNum; SlotIndex++)
151       Объявляет — UPanelSlot* NewSlot = PanelWidget->AddChild(NewSlots[SlotIndex].Value, NewSlots[SlotIndex].Key);
155 Вызывает OnItemsChanged.Broadcast()
```

<a id="sym-693827"></a>

## UMVVMPanelWidgetViewExtension::GetUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 158 · function

```
UUserWidget * UMVVMPanelWidgetViewExtension::GetUserWidget() const
```

AST · строки 158–161

```
160 Возвращает GetView()->GetOuterUUserWidget()
```

<a id="sym-693828"></a>

## UMVVMViewPanelWidgetClassExtension::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 164 · function

```
void UMVVMViewPanelWidgetClassExtension::Initialize(UMVVMViewPanelWidgetClassExtension::FInitPanelWidgetExtensionArgs InArgs)
```

AST · строки 164–173

```
166 Записывает в WidgetName значение InArgs.WidgetName
167 Записывает в WidgetPath значение InArgs.WidgetPath
168 Записывает в EntryViewModelName значение InArgs.EntryViewModelName
169 Записывает в EntryWidgetClass значение InArgs.EntryWidgetClass
170 Записывает в SlotTemplate значение DuplicateObject(InArgs.SlotTemplate, this)
171 Записывает в PanelPropertyName значение InArgs.PanelPropertyName
172 Записывает в EntryViewModelClass значение InArgs.EntryViewModelClass
```

<a id="sym-693829"></a>

## UMVVMViewPanelWidgetClassExtension::ViewConstructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 176 · function

```
UMVVMViewExtension * UMVVMViewPanelWidgetClassExtension::ViewConstructed(UUserWidget * UserWidget,UMVVMView * View)
```

AST · строки 176–228

```
178 Вызывает check(View->GetViewClass())
180 Объявляет — UMVVMPanelWidgetViewExtension* ResultExtension = nullptr;
183 Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FieldPathResult = View->GetViewClass()->GetBindingLibrary().EvaluateFieldPath(UserWidget, WidgetPath);
185 Если (FieldPathResult.HasValue())
187   Объявляет — TValueOrError<UObject*, void> ObjectResult = UE::MVVM::FieldPathHelper::EvaluateObjectProperty(FieldPathResult.GetValue());
188   Если (ObjectResult.HasValue() && ObjectResult.GetValue() != nullptr)
190     Если (UPanelWidget* PanelWidget = Cast<UPanelWidget>(ObjectResult.GetValue()))
192       Записывает в ResultExtension значение NewObject<UMVVMPanelWidgetViewExtension>(View)
193       Вызывает ResultExtension->Initialize(this, PanelWidget)
196       Объявляет — FObjectPropertyBase* FoundPanelObjectProperty = FindFProperty<FObjectPropertyBase>(UserWidget->GetClass(), PanelPropertyName);
197       Объявляет — bool bValidPanelObject = FoundPanelObjectProperty && FoundPanelObjectProperty->PropertyClass->IsChildOf(UMVVMPanelWidgetViewExtension::StaticClass());
198       Если (ensureAlwaysMsgf(bValidPanelObject, TEXT("The compiler should have added the property")))
200         Вызывает FoundPanelObjectProperty->SetObjectPropertyValue_InContainer(UserWidget, ResultExtension)
203     Иначе
205       Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
206       Вызывает Log.Error(FText::Format(LOCTEXT("BindToEntryGenerationFailWidgetNotPanel", "The object property '{0}' is not of type panel widget, but has an Viewmodel extension meant for panel widgets. The extension won't have any effects.") , FText::FromName(ObjectResult.GetValue()->GetFName()) ))
211   Иначе
213     Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
214     Вызывает Log.Error(FText::Format(LOCTEXT("BindToEntryGenerationFailInvalidObjectPropertyWidget", "The property object for panel-type widget '{0}' is not found, so viewmodels won't be bound to its entries.") , FText::FromName(WidgetName) ))
219 Иначе
221   Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
222   Вызывает Log.Error(FText::Format(LOCTEXT("BindToEntryGenerationFailInvalidFieldPathWidget", "The field path for panel-type widget '{0}' is invalid, so viewmodels won't be bound to its entries.") , FText::FromName(WidgetName) ))
227 Возвращает ResultExtension
```

<a id="sym-693830"></a>

## UMVVMViewPanelWidgetClassExtension::OnViewDestructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Extensions/MVVMViewPanelWidgetExtension.cpp, строка 230 · function

```
void UMVVMViewPanelWidgetClassExtension::OnViewDestructed(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

AST · строки 230–237

```
232 Объявляет — FObjectPropertyBase* FoundPanelObjectProperty = FindFProperty<FObjectPropertyBase>(UserWidget->GetClass(), PanelPropertyName);
233 Если (ensureAlwaysMsgf(FoundPanelObjectProperty, TEXT("The compiler should have added the property")))
235   Вызывает FoundPanelObjectProperty->SetObjectPropertyValue_InContainer(UserWidget, nullptr)
```

<a id="sym-693831"></a>

## UMVVMBlueprintLibrary::SetViewModelByClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMBlueprintLibrary.cpp, строка 13 · function

```
void UMVVMBlueprintLibrary::SetViewModelByClass(UUserWidget * Widget,TScriptInterface<INotifyFieldValueChanged> ViewModel)
```

AST · строки 13–31

```
15 Если (UMVVMView* View = Widget ? Widget->GetExtension<UMVVMView>() : nullptr)
17   Вызывает View->SetViewModelByClass(ViewModel)
19 Иначе
21   Объявляет — UE::MVVM::FMessageLog Log(Widget);
22   Если (Widget)
24     Вызывает Log.Error(LOCTEXT("MissingView", "Widget does not have an MVVMView, cannot set any View Model"))
26   Иначе
28     Вызывает Log.Error(LOCTEXT("MissingWidget", "No widget passed into this function"))
```

<a id="sym-693832"></a>

## UMVVMGameSubsystem::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMGameSubsystem.cpp, строка 10 · function

```
void UMVVMGameSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 10–14

```
12 Вызывает Super::Initialize(Collection)
13 Записывает в ViewModelCollection значение NewObject<UMVVMViewModelCollectionObject>(this)
```

<a id="sym-693833"></a>

## UMVVMGameSubsystem::Deinitialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMGameSubsystem.cpp, строка 17 · function

```
void UMVVMGameSubsystem::Deinitialize()
```

AST · строки 17–21

```
19 Записывает в ViewModelCollection значение nullptr
20 Вызывает Super::Deinitialize()
```

<a id="sym-693834"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogMVVM)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-693835"></a>

## UE::MVVM::Private::OnMessageLogLinkActivated_UObjectToken

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 26 · function

```
void UE::MVVM::Private::OnMessageLogLinkActivated_UObjectToken(const TSharedRef<IMessageToken> & Token)
```

AST · строки 26–38

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Если (Token->GetType() == EMessageToken::Object)
31     Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(Token);
32     Если (const UClass* UserWidget = Cast<UClass>(UObjectToken->GetObject().Get()))
34       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(UserWidget)
```

<a id="sym-693836"></a>

## UE::MVVM::Private::OnMessageLogLinkActivated_Binding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 39 · function

```
void UE::MVVM::Private::OnMessageLogLinkActivated_Binding(TWeakObjectPtr<const UUserWidget> WeakUserWidget,FGuid BindingId)
```

AST · строки 39–47

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (const UUserWidget* UserWidget = WeakUserWidget.Get())
44     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(UserWidget->GetClass())
```

<a id="sym-693837"></a>

## UE::MVVM::Private::AddUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 49 · function

```
void UE::MVVM::Private::AddUserWidget(TSharedRef<FTokenizedMessage> & Message,const UUserWidget * UserWidget)
```

AST · строки 49–64

```
51 Ветка препроцессора — #if WITH_EDITOR
52   Если (UserWidget)
54     Вызывает Message->AddToken(FUObjectToken::Create(UserWidget->GetClass(), FText::FromName(UserWidget->GetFName())) ->OnMessageTokenActivated(FOnMessageTokenActivated::CreateStatic(&OnMessageLogLinkActivated_UObjectToken)) )
58   Ветка препроцессора — #else
59     Если (UserWidget)
61       Вызывает Message->AddToken(FTextToken::Create(FText::FromName(UserWidget->GetFName())))
```

<a id="sym-693838"></a>

## UE::MVVM::FMessageLog::FMessageLog

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 67 · function

```
UE::MVVM::FMessageLog::FMessageLog(const UUserWidget * InUserWidget)
```

AST · строки 67–70

```
68 Инициализирует — : ::FMessageLog(LogName) , UserWidget(InUserWidget)
70 Пустое тело функции.
```

<a id="sym-693839"></a>

## UE::MVVM::FMessageLog::Message

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 72 · function

```
TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Message(EMessageSeverity::Type InSeverity,const FText & InMessage)
```

AST · строки 72–79

```
74 Объявляет — TSharedRef<FTokenizedMessage> NewMessage = FTokenizedMessage::Create(InSeverity);
75 Вызывает NewMessage->AddToken(FTextToken::Create(InMessage))
76 Вызывает Private::AddUserWidget(NewMessage, UserWidget.Get())
77 Вызывает AddMessage(NewMessage)
78 Возвращает NewMessage
```

<a id="sym-693840"></a>

## UE::MVVM::FMessageLog::Error

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 81 · function

```
TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Error(const FText & InMessage)
```

Возвращает результат Message с аргументами EMessageSeverity::Error, InMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Message(EMessageSeverity::Error, InMessage)
```

<a id="sym-693841"></a>

## UE::MVVM::FMessageLog::PerformanceWarning

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 86 · function

```
TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::PerformanceWarning(const FText & InMessage)
```

Возвращает результат Message с аргументами EMessageSeverity::PerformanceWarning, InMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Message(EMessageSeverity::PerformanceWarning, InMessage)
```

<a id="sym-693842"></a>

## UE::MVVM::FMessageLog::Warning

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 91 · function

```
TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Warning(const FText & InMessage)
```

Возвращает результат Message с аргументами EMessageSeverity::Warning, InMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Message(EMessageSeverity::Warning, InMessage)
```

<a id="sym-693843"></a>

## UE::MVVM::FMessageLog::Info

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 96 · function

```
TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Info(const FText & InMessage)
```

Возвращает результат Message с аргументами EMessageSeverity::Info, InMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Message(EMessageSeverity::Info, InMessage)
```

<a id="sym-693844"></a>

## UE::MVVM::FMessageLog::AddBindingToken

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMMessageLog.cpp, строка 101 · function

```
void UE::MVVM::FMessageLog::AddBindingToken(TSharedRef<FTokenizedMessage> NewMessage,const UMVVMViewClass * Class,const FMVVMViewClass_Binding & ClassBinding,FMVVMViewClass_BindingKey Key)
```

AST · строки 101–118

```
103 Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING && WITH_EDITOR
104   Вызывает NewMessage->AddToken( FActionToken::Create( LOCTEXT("BindingToken", "binding") , FText::FromString(ClassBinding.ToString(Class, FMVVMViewClass_Binding::FToStringArgs::Short())) , FOnActionTokenExecuted::CreateStatic(&Private::OnMessageLogLinkActivated_Binding, UserWidget, ClassBinding.GetEditorId()) ) )
111   Ветка препроцессора — #else
112     Вызывает NewMessage->AddToken( FTextToken::Create( FText::Format(LOCTEXT("BindingTokenToken", "binding: {0}"), FText::AsNumber(Key.GetIndex())) ) )
```

<a id="sym-693845"></a>

## UMVVMSubsystem::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 20 · function

```
void UMVVMSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Super::Initialize(Collection)
```

<a id="sym-693846"></a>

## UMVVMSubsystem::Deinitialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 26 · function

```
void UMVVMSubsystem::Deinitialize()
```

Передаёт управление Super::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Super::Deinitialize()
```

<a id="sym-693847"></a>

## UMVVMSubsystem::K2_CompareFloatValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 31 · function

```
bool UMVVMSubsystem::K2_CompareFloatValues(EMVVMConditionOperation Operation,float Value,float CompareValue,float CompareMaxValue)
```

AST · строки 31–82

```
33 Выбор ветви — switch (Operation)
35   Ветка EMVVMConditionOperation::Equal
37     Возвращает UKismetMathLibrary::NearlyEqual_FloatFloat(Value, CompareValue)
39   Ветка EMVVMConditionOperation::NotEqual
41     Возвращает !UKismetMathLibrary::NearlyEqual_FloatFloat(Value, CompareValue)
43   Ветка EMVVMConditionOperation::MoreThan
45     Возвращает UKismetMathLibrary::Greater_DoubleDouble(Value, CompareValue)
47   Ветка EMVVMConditionOperation::MoreThanOrEqual
49     Возвращает UKismetMathLibrary::GreaterEqual_DoubleDouble(Value, CompareValue)
51   Ветка EMVVMConditionOperation::LessThan
53     Возвращает UKismetMathLibrary::Less_DoubleDouble(Value, CompareValue)
55   Ветка EMVVMConditionOperation::LessThanOrEqual
57     Возвращает UKismetMathLibrary::LessEqual_DoubleDouble(Value, CompareValue)
59   Ветка EMVVMConditionOperation::BetweenExclusive
60   Ветка EMVVMConditionOperation::BetweenInclusive
62     Объявляет — float Smallest = CompareValue;
63     Объявляет — float Largest = CompareMaxValue;
64     Если (Smallest > Largest)
66       Записывает в Largest значение CompareValue
67       Записывает в Smallest значение CompareMaxValue
69     Если (Operation == EMVVMConditionOperation::BetweenExclusive)
71       Возвращает UKismetMathLibrary::Greater_DoubleDouble(Value, Smallest) && UKismetMathLibrary::Less_DoubleDouble(Value, Largest)
73     Иначе
75       Возвращает UKismetMathLibrary::GreaterEqual_DoubleDouble(Value, Smallest) && UKismetMathLibrary::LessEqual_DoubleDouble(Value, Largest)
78   Ветка default
79     Выходит из ближайшего цикла или switch — break;
81 Возвращает false
```

<a id="sym-693848"></a>

## UMVVMSubsystem::K2_GetViewFromUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 85 · function

```
UMVVMView * UMVVMSubsystem::K2_GetViewFromUserWidget(const UUserWidget * UserWidget) const
```

Возвращает результат GetViewFromUserWidget с аргументами UserWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GetViewFromUserWidget(UserWidget)
```

<a id="sym-693849"></a>

## UMVVMSubsystem::GetViewFromUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 91 · function

```
UMVVMView * UMVVMSubsystem::GetViewFromUserWidget(const UUserWidget * UserWidget)
```

AST · строки 91–94

```
93 Возвращает UserWidget ? UserWidget->GetExtension<UMVVMView>() : nullptr
```

<a id="sym-693850"></a>

## UMVVMSubsystem::DoesWidgetTreeContainedWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 97 · function

```
bool UMVVMSubsystem::DoesWidgetTreeContainedWidget(const UWidgetTree * WidgetTree,const UWidget * ViewWidget) const
```

AST · строки 97–107

```
100 Если (WidgetTree != nullptr && ViewWidget != nullptr)
102   Объявляет — TArray<UWidget*> Widgets;
103   Вызывает WidgetTree->GetAllWidgets(Widgets)
104   Возвращает Widgets.Contains(ViewWidget)
106 Возвращает false
```

<a id="sym-693851"></a>

## UE::MVVM::Private::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 113 · function

```
FMVVMAvailableBinding UE::MVVM::Private::GetAvailableBinding(const UFunction * Function,bool bHasNotify,bool bCanAccessPrivate,bool bCanAccessProtected,const bool bIsBindingToEvent)
```

AST · строки 113–151

```
117 Объявляет — static FName Name_AllowPrivateAccess = TEXT("AllowPrivateAccess");
118 Ветка препроцессора — #if WITH_EDITOR
119   Если (Function->HasAnyFunctionFlags(FUNC_Private) && !bCanAccessPrivate)
121     Если (!Function->GetBoolMetaData(Name_AllowPrivateAccess))
123       Возвращает FMVVMAvailableBinding()
126   Если (Function->HasAnyFunctionFlags(FUNC_Protected) && !bCanAccessProtected)
128     Если (!Function->GetBoolMetaData(Name_AllowPrivateAccess))
130       Возвращает FMVVMAvailableBinding()
135 Объявляет — const bool bIsReadable = BindingHelper::IsValidForSourceBinding(Function);
136 Объявляет — const bool bIsWritable = BindingHelper::IsValidForDestinationBinding(Function);
137 Объявляет — const bool bIsForEvent = BindingHelper::IsValidForEventBinding(Function);
138 Если (bIsBindingToEvent)
140   Если (bIsForEvent)
142     Возвращает FMVVMAvailableBinding(FMVVMBindingName(Function->GetFName()), bIsReadable, true, bHasNotify && bIsReadable)
145 Иначе
145   Если (bIsReadable || bIsWritable || bHasNotify)
147     Возвращает FMVVMAvailableBinding(FMVVMBindingName(Function->GetFName()), bIsReadable, bIsWritable, bHasNotify && bIsReadable)
150 Возвращает FMVVMAvailableBinding()
```

<a id="sym-693852"></a>

## UE::MVVM::Private::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 153 · function

```
FMVVMAvailableBinding UE::MVVM::Private::GetAvailableBinding(const FProperty * Property,bool bHasNotify,bool bCanAccessPrivate,bool bCanAccessProtected)
```

AST · строки 153–178

```
157 Ветка препроцессора — #if WITH_EDITOR
158   Объявляет — static FName NAME_BlueprintPrivate = "BlueprintPrivate";
159   Если (Property->HasMetaData(NAME_BlueprintPrivate) && !bCanAccessPrivate)
161     Возвращает FMVVMAvailableBinding()
163   Объявляет — static FName NAME_BlueprintProtected = "BlueprintProtected";
164   Если (Property->HasMetaData(NAME_BlueprintProtected) && !bCanAccessProtected)
166     Возвращает FMVVMAvailableBinding()
170 Объявляет — const bool bIsReadable = BindingHelper::IsValidForSourceBinding(Property);
171 Объявляет — const bool bIsWritable = BindingHelper::IsValidForDestinationBinding(Property);
172 Если (bIsReadable || bIsWritable || bHasNotify)
174   Возвращает FMVVMAvailableBinding(FMVVMBindingName(Property->GetFName()), bIsReadable, bIsWritable, bHasNotify && bIsReadable)
177 Возвращает FMVVMAvailableBinding()
```

<a id="sym-693853"></a>

## UE::MVVM::Private::GetAvailableBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 180 · function

```
TArray<FMVVMAvailableBinding> UE::MVVM::Private::GetAvailableBindings(const UStruct * Container,const UClass * AccessorType,const UE::FieldNotification::IClassDescriptor * ClassDescriptor,const bool bIsBindingToEvent)
```

AST · строки 180–262

```
182 Объявляет — TSet<FName> FieldDescriptors;
183 Если (ClassDescriptor)
185   Вызывает ClassDescriptor->ForEachField(CastChecked<UClass>(Container), [&FieldDescriptors](UE::FieldNotification::FFieldId FieldId) { FieldDescriptors.Add(FieldId.GetName()); return true; })
192 Объявляет — TArray<FMVVMAvailableBinding> Result;
193 Вызывает Result.Reserve(FieldDescriptors.Num())
195 Объявляет — const bool bCanAccessPrivateMember = Container == AccessorType;
196 Объявляет — const bool bCanAccessProtectedMember = AccessorType ? AccessorType->IsChildOf(Container) : false;
198 Если (Cast<UClass>(Container))
200   Цикл — for (TFieldIterator<const UFunction> FunctionIt(Container, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
202     Объявляет — const UFunction* Function = *FunctionIt;
203     Вызывает check(Function)
205     Объявляет — const bool bHasNotify = FieldDescriptors.Contains(Function->GetFName());
206     Объявляет — FMVVMAvailableBinding Binding = GetAvailableBinding(Function, bHasNotify, bCanAccessPrivateMember, bCanAccessProtectedMember, bIsBindingToEvent);
207     Если (Binding.IsValid())
209       Вызывает Result.Add(Binding)
214 Ветка препроцессора — #if WITH_EDITOR
215   Объявляет — FName NAME_BlueprintGetter = "BlueprintGetter";
216   Объявляет — FName NAME_BlueprintSetter = "BlueprintSetter";
219 Цикл — for (TFieldIterator<const FProperty> PropertyIt(Container, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
221   Объявляет — const FProperty* Property = *PropertyIt;
222   Вызывает check(Property)
224   Объявляет — const bool bHasNotify = FieldDescriptors.Contains(Property->GetFName());
225   Объявляет — FMVVMAvailableBinding Binding = GetAvailableBinding(Property, bHasNotify, bCanAccessPrivateMember, bCanAccessProtectedMember);
226   Если (Binding.IsValid())
228     Ветка препроцессора — #if WITH_EDITOR
230       Если (Binding.IsReadable())
232         Объявляет — const FString& PropertyGetter = Property->GetMetaData(NAME_BlueprintGetter);
233         Если (!PropertyGetter.IsEmpty())
235           Объявляет — FMVVMBindingName BindingName = FMVVMBindingName(*PropertyGetter);
236           Объявляет — int32 BindingIndex = Result.IndexOfByPredicate([BindingName](const FMVVMAvailableBinding& Binding) { return Binding.GetBindingName() == BindingName && Binding.IsReadable() && !Binding.IsWritable() && !Binding.HasNotify(); });
237           Если (BindingIndex != INDEX_NONE)
239             Вызывает Result.RemoveAtSwap(BindingIndex)
243       Если (Binding.IsWritable())
245         Объявляет — const FString& PropertySetter = Property->GetMetaData(NAME_BlueprintSetter);
246         Если (!PropertySetter.IsEmpty())
248           Объявляет — FMVVMBindingName BindingName = FMVVMBindingName(*PropertySetter);
249           Объявляет — int32 BindingIndex = Result.IndexOfByPredicate([BindingName](const FMVVMAvailableBinding& Binding) { return Binding.GetBindingName() == BindingName && Binding.IsWritable() && !Binding.IsReadable(); });
250           Если (BindingIndex != INDEX_NONE)
252             Вызывает Result.RemoveAtSwap(BindingIndex)
257     Вызывает Result.Add(Binding)
261 Возвращает Result
```

<a id="sym-693854"></a>

## UE::MVVM::Private::GetAvailableBindings::__anonda920bc70102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 186 · function

```
UE::MVVM::Private::GetAvailableBindings::__anonda920bc70102(UE::FieldNotification::FFieldId FieldId)
```

Лямбда AST · строки 186–189

```
185 Захват лямбды — [&FieldDescriptors]
187 Вызывает FieldDescriptors.Add(FieldId.GetName())
188 Возвращает true
```

<a id="sym-693855"></a>

## UE::MVVM::Private::GetAvailableBindings::__anonda920bc70202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 236 · function

```
UE::MVVM::Private::GetAvailableBindings::__anonda920bc70202(const FMVVMAvailableBinding& Binding)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [BindingName]
236 Возвращает Binding.GetBindingName() == BindingName && Binding.IsReadable() && !Binding.IsWritable() && !Binding.HasNotify()
```

<a id="sym-693856"></a>

## UE::MVVM::Private::GetAvailableBindings::__anonda920bc70302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 249 · function

```
UE::MVVM::Private::GetAvailableBindings::__anonda920bc70302(const FMVVMAvailableBinding& Binding)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [BindingName]
249 Возвращает Binding.GetBindingName() == BindingName && Binding.IsWritable() && !Binding.IsReadable()
```

<a id="sym-693857"></a>

## UE::MVVM::Private::GetAvailableBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 264 · function

```
TArray<FMVVMAvailableBinding> UE::MVVM::Private::GetAvailableBindings(const UClass * InSubClass,const UClass * InAccessor,const bool bIsBindingToEvent)
```

AST · строки 264–276

```
266 Если (InSubClass && InSubClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
268   Объявляет — TScriptInterface<INotifyFieldValueChanged> DefaultObject = InSubClass->GetDefaultObject();
269   Объявляет — const UE::FieldNotification::IClassDescriptor& ClassDescriptor = DefaultObject->GetFieldNotificationDescriptor();
270   Возвращает GetAvailableBindings(InSubClass, InAccessor, &ClassDescriptor, bIsBindingToEvent)
272 Иначе
274   Возвращает GetAvailableBindings(InSubClass, InAccessor, nullptr, bIsBindingToEvent)
```

<a id="sym-693858"></a>

## UE::MVVM::Private::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 279 · function

```
FMVVMAvailableBinding UE::MVVM::Private::GetAvailableBinding(FMVVMConstFieldVariant FieldVariant,const UClass * AccessorType,const UE::FieldNotification::IClassDescriptor * ClassDescriptor,const bool bIsBindingToEvent)
```

AST · строки 279–301

```
281 Объявляет — bool bHasNotify = false;
282 Если (ClassDescriptor)
284   Объявляет — UE::FieldNotification::FFieldId FieldId = ClassDescriptor->GetField(CastChecked<UClass>(FieldVariant.GetOwner()), FieldVariant.GetName());
285   Записывает в bHasNotify значение FieldId.IsValid()
288 Объявляет — const bool bCanAccessPrivateMember = FieldVariant.GetOwner() == AccessorType;
289 Объявляет — const bool bCanAccessProtectedMember = AccessorType ? AccessorType->IsChildOf(FieldVariant.GetOwner()) : false;
291 Если (FieldVariant.IsProperty())
293   Возвращает GetAvailableBinding(FieldVariant.GetProperty(), bHasNotify, bCanAccessPrivateMember, bCanAccessProtectedMember)
295 Иначе
295   Если (FieldVariant.IsFunction())
297     Возвращает GetAvailableBinding(FieldVariant.GetFunction(), bHasNotify, bCanAccessPrivateMember, bCanAccessProtectedMember, bIsBindingToEvent)
300 Возвращает FMVVMAvailableBinding()
```

<a id="sym-693859"></a>

## UE::MVVM::Private::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 304 · function

```
FMVVMAvailableBinding UE::MVVM::Private::GetAvailableBinding(FMVVMConstFieldVariant FieldVariant,const UClass * InAccessor,const bool bIsBindingToEvent)
```

AST · строки 304–328

```
306 Объявляет — const UClass* OwnerClass = Cast<UClass>(FieldVariant.GetOwner());
307 Если (OwnerClass && OwnerClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
309   Ветка препроцессора — #if WITH_EDITORONLY_DATA
311     Если (OwnerClass->bLayoutChanging)
313       Объявляет — const UBlueprint* OwnerBlueprint = Cast<UBlueprint>(OwnerClass->ClassGeneratedBy);
314       Если (OwnerBlueprint && OwnerBlueprint->SkeletonGeneratedClass)
316         Записывает в OwnerClass значение OwnerBlueprint->SkeletonGeneratedClass
320   Объявляет — TScriptInterface<INotifyFieldValueChanged> DefaultObject = OwnerClass->GetDefaultObject();
321   Объявляет — const UE::FieldNotification::IClassDescriptor& ClassDescriptor = DefaultObject->GetFieldNotificationDescriptor();
322   Возвращает GetAvailableBinding(FieldVariant, InAccessor, &ClassDescriptor, bIsBindingToEvent)
324 Иначе
326   Возвращает GetAvailableBinding(FieldVariant, InAccessor, nullptr, bIsBindingToEvent)
```

<a id="sym-693860"></a>

## UE::MVVM::Private::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 330 · function

```
FMVVMAvailableBinding UE::MVVM::Private::GetAvailableBinding(FMVVMBindingName BindingName,const UClass * InSubClass,const UClass * InAccessor,const bool bIsBindingToEvent)
```

AST · строки 330–339

```
332 Если (!BindingName.IsValid())
334   Возвращает FMVVMAvailableBinding()
337 Объявляет — FMVVMConstFieldVariant FieldVariant = UE::MVVM::BindingHelper::FindFieldByName(InSubClass, BindingName);
338 Возвращает GetAvailableBinding(FieldVariant, InAccessor, bIsBindingToEvent)
```

<a id="sym-693861"></a>

## UMVVMSubsystem::K2_GetAvailableBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 343 · function

```
TArray<FMVVMAvailableBinding> UMVVMSubsystem::K2_GetAvailableBindings(const UClass * Class,const UClass * Accessor) const
```

Возвращает результат GetAvailableBindings с аргументами Class, Accessor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает GetAvailableBindings(Class, Accessor)
```

<a id="sym-693862"></a>

## UMVVMSubsystem::GetAvailableBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 349 · function

```
TArray<FMVVMAvailableBinding> UMVVMSubsystem::GetAvailableBindings(const UClass * Class,const UClass * Accessor)
```

Возвращает результат UE::MVVM::Private::GetAvailableBindings с аргументами Class, Accessor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает UE::MVVM::Private::GetAvailableBindings(Class, Accessor, false)
```

<a id="sym-693863"></a>

## UMVVMSubsystem::GetAvailableBindingsForStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 355 · function

```
TArray<FMVVMAvailableBinding> UMVVMSubsystem::GetAvailableBindingsForStruct(const UScriptStruct * Struct)
```

Возвращает результат UE::MVVM::Private::GetAvailableBindings с аргументами Struct, nullptr, nullptr, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает UE::MVVM::Private::GetAvailableBindings(Struct, nullptr, nullptr, false)
```

<a id="sym-693864"></a>

## UMVVMSubsystem::GetAvailableBindingsForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 360 · function

```
TArray<FMVVMAvailableBinding> UMVVMSubsystem::GetAvailableBindingsForEvent(const UClass * Class,const UClass * Accessor)
```

Возвращает результат UE::MVVM::Private::GetAvailableBindings с аргументами Class, Accessor, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает UE::MVVM::Private::GetAvailableBindings(Class, Accessor, true)
```

<a id="sym-693865"></a>

## UMVVMSubsystem::K2_GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 365 · function

```
FMVVMAvailableBinding UMVVMSubsystem::K2_GetAvailableBinding(const UClass * Class,FMVVMBindingName BindingName,const UClass * Accessor) const
```

Возвращает результат GetAvailableBinding с аргументами Class, BindingName, Accessor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает GetAvailableBinding(Class, BindingName, Accessor)
```

<a id="sym-693866"></a>

## UMVVMSubsystem::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 371 · function

```
FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBinding(const UClass * Class,FMVVMBindingName BindingName,const UClass * Accessor)
```

Возвращает результат UE::MVVM::Private::GetAvailableBinding с аргументами BindingName, Class, Accessor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает UE::MVVM::Private::GetAvailableBinding(BindingName, Class, Accessor, false)
```

<a id="sym-693867"></a>

## UMVVMSubsystem::GetAvailableBindingForField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 377 · function

```
FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBindingForField(UE::MVVM::FMVVMConstFieldVariant FieldVariant,const UClass * Accessor)
```

Возвращает результат UE::MVVM::Private::GetAvailableBinding с аргументами FieldVariant, Accessor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает UE::MVVM::Private::GetAvailableBinding(FieldVariant, Accessor, false)
```

<a id="sym-693868"></a>

## UMVVMSubsystem::GetAvailableBindingForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 382 · function

```
FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBindingForEvent(UE::MVVM::FMVVMConstFieldVariant FieldVariant,const UClass * Accessor)
```

Возвращает результат UE::MVVM::Private::GetAvailableBinding с аргументами FieldVariant, Accessor, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает UE::MVVM::Private::GetAvailableBinding(FieldVariant, Accessor, true)
```

<a id="sym-693869"></a>

## UMVVMSubsystem::GetAvailableBindingForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 387 · function

```
FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBindingForEvent(const UClass * Class,FMVVMBindingName BindingName,const UClass * Accessor)
```

Возвращает результат UE::MVVM::Private::GetAvailableBinding с аргументами BindingName, Class, Accessor, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает UE::MVVM::Private::GetAvailableBinding(BindingName, Class, Accessor, true)
```

<a id="sym-693870"></a>

## UMVVMSubsystem::GetGlobalViewModelCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 392 · function

```
UMVVMViewModelCollectionObject * UMVVMSubsystem::GetGlobalViewModelCollection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 392–395

```
394 Возвращает nullptr
```

<a id="sym-693871"></a>

## UMVVMSubsystem::IsBindingValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 398 · function

```
TValueOrError<bool,FText> UMVVMSubsystem::IsBindingValid(FBindingArgs Args) const
```

AST · строки 398–419

```
400 Если (UE::MVVM::IsForwardBinding(Args.Mode))
402   Объявляет — TValueOrError<bool, FText> ForwardDirection = IsBindingValid(Args.ForwardArgs);
403   Если (ForwardDirection.HasError())
405     Возвращает ForwardDirection
409 Если (UE::MVVM::IsBackwardBinding(Args.Mode))
411   Объявляет — TValueOrError<bool, FText> BackwardDirection = IsBindingValid(Args.BackwardArgs);
412   Если (BackwardDirection.HasError())
414     Возвращает BackwardDirection
418 Возвращает MakeValue(true)
```

<a id="sym-693872"></a>

## UMVVMSubsystem::IsBindingValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 421 · function

```
TValueOrError<bool,FText> UMVVMSubsystem::IsBindingValid(FDirectionalBindingArgs Args) const
```

AST · строки 421–424

```
423 Возвращает IsBindingValid(Args.ToConst())
```

<a id="sym-693873"></a>

## UMVVMSubsystem::IsBindingValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 426 · function

```
TValueOrError<bool,FText> UMVVMSubsystem::IsBindingValid(FConstDirectionalBindingArgs Args) const
```

AST · строки 426–568

```
428 Объявляет — const bool bIsSimpleConversionFunction = Args.ConversionFunction && UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion(Args.ConversionFunction);
429 Объявляет — const bool bIsComplexConversionFunction = Args.ConversionFunction && UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion(Args.ConversionFunction);
430 Объявляет — const bool bIsDelegateSignatureBinding = Args.ConversionFunction && UE::MVVM::BindingHelper::IsValidForDelegateSignatureBinding(Args.ConversionFunction);
433 Объявляет — const FProperty* SourceProperty = nullptr;
434 Если (!bIsComplexConversionFunction && !bIsDelegateSignatureBinding)
436   Объявляет — TValueOrError<const FProperty*, FText> SourceResult = UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(Args.SourceBinding);
437   Если (SourceResult.HasError())
439     Возвращает MakeError(SourceResult.StealError())
442   Записывает в SourceProperty значение SourceResult.StealValue()
443   Если (SourceProperty == nullptr)
445     Возвращает MakeError(LOCTEXT("NoValueToBindAtSource", "There is no value to bind at the source."))
450 Объявляет — const FProperty* DestinationProperty = nullptr;
452 Объявляет — TValueOrError<const FProperty*, FText> DestinationResult = UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(Args.DestinationBinding);
453 Если (DestinationResult.HasError())
455   Возвращает MakeError(DestinationResult.StealError())
458 Записывает в DestinationProperty значение DestinationResult.StealValue()
459 Если (DestinationProperty == nullptr)
461   Возвращает MakeError(LOCTEXT("NoValueToBindAtDestination", "There is no value to bind at the destination."))
465 Объявляет — auto GetPropertyType = [](const FProperty* Property) { if (!Property) { return FString(""); } FString InnerType; FString CppType = Property->GetCPPType(&InnerType); if (InnerType.Len()) { CppType.Append(InnerType); } return CppType; };
482 Если (bIsDelegateSignatureBinding)
484   Возвращает MakeValue(true)
488 Если (Args.ConversionFunction)
490   Объявляет — TValueOrError<const FProperty*, FText> ReturnResult = UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(Args.ConversionFunction);
491   Если (ReturnResult.HasError())
493     Возвращает MakeError(ReturnResult.StealError())
496   Если (!bIsSimpleConversionFunction && !bIsComplexConversionFunction)
498     Возвращает MakeError(FText::Format(LOCTEXT("ConversionFunctionNotValid", "The conversion function '{0}' is not valid as a conversion function"), FText::FromString(Args.ConversionFunction->GetName())))
502   Если (bIsSimpleConversionFunction)
504     Объявляет — TValueOrError<TArray<const FProperty*>, FText> ArgumentsResult = UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(Args.ConversionFunction);
505     Если (ArgumentsResult.HasError())
507       Возвращает MakeError(ArgumentsResult.StealError())
509     Если (ArgumentsResult.GetValue().Num() != 1)
511       Возвращает MakeError(LOCTEXT("NumberOfArgumentsWrong", "Internal error. The number of arguments should be 1."))
514     Объявляет — bool bAnyCompatible = false;
515     Объявляет — const TArray<const FProperty*>& ArgumentProperties = ArgumentsResult.GetValue();
516     Перебор — for (const FProperty* ArgumentProperty : ArgumentProperties)
518       Если (UE::MVVM::BindingHelper::ArePropertiesCompatible(SourceProperty, ArgumentProperty))
520         Записывает в bAnyCompatible значение true
521         Выходит из ближайшего цикла или switch — break;
525     Если (!bAnyCompatible)
527       Объявляет — TArray<FText> ArgumentTypes;
528       Вызывает ArgumentTypes.Reserve(ArgumentProperties.Num())
529       Объявляет — FString InnerType;
530       Перебор — for (const FProperty* ArgProperty : ArgumentProperties)
532         Вызывает ArgumentTypes.Add(FText::FromString(GetPropertyType(ArgProperty)))
535       Возвращает MakeError(FText::Format(LOCTEXT("SourcePropertyDoesNotMatchArguments", "The source property '{0}' ({1}) does not match any of the argument types of the conversion function ({1})."), FText::FromString(SourceProperty->GetName()), FText::FromString(GetPropertyType(SourceProperty)), FText::Join(LOCTEXT("CommaDelim", ", "), ArgumentTypes)) )
542   Иначе
545     Вызывает check(bIsComplexConversionFunction)
546     Объявляет — const FProperty* ReturnProperty = ReturnResult.GetValue();
547     Если (!UE::MVVM::BindingHelper::ArePropertiesCompatible(ReturnProperty, DestinationProperty))
549       Возвращает MakeError(FText::Format(LOCTEXT("DestinationPropertyDoesNotMatchReturn", "The destination property '{0}' ({1}) does not match the return type of the conversion function ({2})."), FText::FromString(DestinationProperty->GetName()), FText::FromString(GetPropertyType(DestinationProperty)), FText::FromString(ReturnProperty->GetCPPType())) )
557 Иначе
557   Если (!UE::MVVM::BindingHelper::ArePropertiesCompatible(SourceProperty, DestinationProperty))
559     Возвращает MakeError(FText::Format(LOCTEXT("SourcePropertyDoesNotMatchDestination", "The source property '{0}' ({1}) does not match the type of the destination property '{2}' ({3}). A conversion function is required."), FText::FromString(SourceProperty->GetName()), FText::FromString(GetPropertyType(SourceProperty)), FText::FromString(DestinationProperty->GetName()), FText::FromString(GetPropertyType(DestinationProperty))) )
567 Возвращает MakeValue(true)
```

<a id="sym-693874"></a>

## UMVVMSubsystem::IsBindingValid::__anonda920bc70402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMSubsystem.cpp, строка 466 · function

```
UMVVMSubsystem::IsBindingValid::__anonda920bc70402(const FProperty* Property)
```

Лямбда AST · строки 466–479

```
465 Захват лямбды — []
467 Если (!Property)
469   Возвращает FString("")
472 Объявляет — FString InnerType;
473 Объявляет — FString CppType = Property->GetCPPType(&InnerType);
474 Если (InnerType.Len())
476   Вызывает CppType.Append(InnerType)
478 Возвращает CppType
```

<a id="sym-693875"></a>

## UMVVMViewModelBase::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 11 · function

```
FDelegateHandle UMVVMViewModelBase::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

AST · строки 11–14

```
13 Возвращает NotificationDelegates.AddFieldValueChangedDelegate(this, InFieldId, MoveTemp(InNewDelegate))
```

<a id="sym-693876"></a>

## UMVVMViewModelBase::K2_AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 17 · function

```
void UMVVMViewModelBase::K2_AddFieldValueChangedDelegate(FFieldNotificationId InFieldId,FFieldValueChangedDynamicDelegate InDelegate)
```

AST · строки 17–25

```
19 Если (InFieldId.IsValid())
21   Объявляет — const UE::FieldNotification::FFieldId FieldId = GetFieldNotificationDescriptor().GetField(GetClass(), InFieldId.FieldName);
22   Вызывает ensureMsgf(FieldId.IsValid(), TEXT("The field should be compiled correctly."))
23   Вызывает NotificationDelegates.AddFieldValueChangedDelegate(this, FieldId, InDelegate)
```

<a id="sym-693877"></a>

## UMVVMViewModelBase::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 28 · function

```
bool UMVVMViewModelBase::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

Возвращает результат NotificationDelegates.RemoveFieldValueChangedDelegate с аргументами this, InFieldId, InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает NotificationDelegates.RemoveFieldValueChangedDelegate(this, InFieldId, InHandle)
```

<a id="sym-693878"></a>

## UMVVMViewModelBase::K2_RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 34 · function

```
void UMVVMViewModelBase::K2_RemoveFieldValueChangedDelegate(FFieldNotificationId InFieldId,FFieldValueChangedDynamicDelegate InDelegate)
```

AST · строки 34–42

```
36 Если (InFieldId.IsValid())
38   Объявляет — const UE::FieldNotification::FFieldId FieldId = GetFieldNotificationDescriptor().GetField(GetClass(), InFieldId.FieldName);
39   Вызывает ensureMsgf(FieldId.IsValid(), TEXT("The field should be compiled correctly."))
40   Вызывает NotificationDelegates.RemoveFieldValueChangedDelegate(this, FieldId, MoveTemp(InDelegate))
```

<a id="sym-693879"></a>

## UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 45 · function

```
int32 UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

Возвращает результат NotificationDelegates.RemoveAllFieldValueChangedDelegates с аргументами this, InUserObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает NotificationDelegates.RemoveAllFieldValueChangedDelegates(this, InUserObject)
```

<a id="sym-693880"></a>

## UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 51 · function

```
int32 UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

Возвращает результат NotificationDelegates.RemoveAllFieldValueChangedDelegates с аргументами this, InFieldId, InUserObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает NotificationDelegates.RemoveAllFieldValueChangedDelegates(this, InFieldId, InUserObject)
```

<a id="sym-693881"></a>

## UMVVMViewModelBase::GetNotificationDelegateView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 57 · function

```
TArray<UE::FieldNotification::FFieldMulticastDelegate::FDelegateView> UMVVMViewModelBase::GetNotificationDelegateView() const
```

Возвращает результат NotificationDelegates.GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает NotificationDelegates.GetView()
```

<a id="sym-693882"></a>

## UMVVMViewModelBase::GetFieldNotificationDescriptor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 63 · function

```
const UE::FieldNotification::IClassDescriptor & UMVVMViewModelBase::GetFieldNotificationDescriptor() const
```

Границы Ctags · строки 63–67

```
65 Объявляет — static FFieldNotificationClassDescriptor Local;
66 Возвращает Local
```

<a id="sym-693883"></a>

## UMVVMViewModelBase::FFieldNotificationClassDescriptor::ForEachField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 70 · function

```
void UMVVMViewModelBase::FFieldNotificationClassDescriptor::ForEachField(const UClass * Class,TFunctionRef<bool (::UE::FieldNotification::FFieldId FieldId)> Callback) const
```

Границы Ctags · строки 70–76

```
72 Если (const UBlueprintGeneratedClass* ViewModelBPClass = Cast<const UBlueprintGeneratedClass>(Class))
74   Вызывает ViewModelBPClass->ForEachFieldNotify(Callback, true)
```

<a id="sym-693884"></a>

## UMVVMViewModelBase::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 79 · function

```
void UMVVMViewModelBase::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

Передаёт управление NotificationDelegates.BroadcastFieldValueChanged с аргументами this, InFieldId. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает NotificationDelegates.BroadcastFieldValueChanged(this, InFieldId)
```

<a id="sym-693885"></a>

## UMVVMViewModelBase::K2_BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 85 · function

```
void UMVVMViewModelBase::K2_BroadcastFieldValueChanged(FFieldNotificationId ViewModelPropertyName)
```

AST · строки 85–89

```
87 Объявляет — UE::FieldNotification::FFieldId FieldId = GetFieldNotificationDescriptor().GetField(GetClass(), ViewModelPropertyName.GetFieldName());
88 Вызывает NotificationDelegates.BroadcastFieldValueChanged(this, FieldId)
```

<a id="sym-693886"></a>

## DEFINE_FUNCTION

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/MVVMViewModelBase.cpp, строка 92 · function

```
DEFINE_FUNCTION(UMVVMViewModelBase::execK2_SetPropertyValue)
```

AST с фрагментами · строки 92–143

```
94 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
95 Объявляет — FProperty* TargetProperty = Stack.MostRecentProperty;
96 Объявляет — void* TargetValuePtr = Stack.MostRecentPropertyAddress;
98 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
99 Объявляет — FProperty* SourceProperty = Stack.MostRecentProperty;
100 Объявляет — void* SourceValuePtr = Stack.MostRecentPropertyAddress;
102 Операция — P_FINISH
104 Объявляет — UMVVMViewModelBase* ViewModelContext = Cast<UMVVMViewModelBase>(Context);
106 Объявляет — bool bResult = false;
107 Если (ViewModelContext == nullptr || TargetProperty == nullptr || SourceProperty == nullptr)
109   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("MissingInputProperty", "Failed to resolve the input parameter for SetPropertyValue.") );
113   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
115 Иначе
117   Объявляет — P_NATIVE_BEGIN UE::FieldNotification::FFieldId FieldId = ViewModelContext->GetFieldNotificationDescriptor().GetField(ViewModelContext->GetClass(), TargetProperty->GetFName());
120   Если (!FieldId.IsValid())
122     Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("Bad FieldId", "Failed to find the FieldId that correspond to the set value.") );
126     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
128   Иначе
130     Записывает в bResult значение TargetProperty->Identical(TargetValuePtr, SourceValuePtr)
131     Если (!bResult)
134       Вызывает TargetProperty->SetValue_InContainer(ViewModelContext, SourceValuePtr)
135       Вызывает ViewModelContext->BroadcastFieldValueChanged(FieldId)
139   Операция — P_NATIVE_END
142 Записывает в *StaticCast<bool*>(RESULT_PARAM) значение (!bResult)
```

<a id="sym-693887"></a>

## FModelViewViewModelModule::StartupModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 17 · function

```
void FModelViewViewModelModule::StartupModule()
```

AST · строки 17–32

```
19 Объявляет — IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode"));
20 Если (ensure(CVarDefaultExecutionMode))
22   Вызывает HandleDefaultExecutionModeChanged(CVarDefaultExecutionMode)
23   Вызывает CVarDefaultExecutionMode->OnChangedDelegate().AddRaw(this, &FModelViewViewModelModule::HandleDefaultExecutionModeChanged)
26 Записывает в NumericConverter значение MakeShared<FMVVMNumericImplicitConverter>()
27 Вызывает RegisterImplicitConverter(NumericConverter.ToSharedRef())
29 Ветка препроцессора — #if WITH_EDITOR
30   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FModelViewViewModelModule::OnPostEngineInit)
```

<a id="sym-693888"></a>

## FModelViewViewModelModule::OnPostEngineInit

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 34 · function

```
void FModelViewViewModelModule::OnPostEngineInit()
```

AST · строки 34–44

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Вызывает ensure(!OnBlueprintCompiledHandle.IsValid())
38   Если (GEditor != nullptr)
40     Записывает в OnBlueprintCompiledHandle значение GEditor->OnBlueprintCompiled().AddRaw(this, &FModelViewViewModelModule::HandleBlueprintCompiled)
41     Записывает в OnBlueprintPreCompileHandle значение GEditor->OnBlueprintPreCompile().AddRaw(this, &FModelViewViewModelModule::HandleBlueprintPreCompile)
```

<a id="sym-693889"></a>

## FModelViewViewModelModule::HandleBlueprintCompiled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 46 · function

```
void FModelViewViewModelModule::HandleBlueprintCompiled()
```

AST · строки 46–51

```
48 Ветка препроцессора — #if WITH_EDITOR
49   Вызывает OnBlueprintCompiled.Broadcast()
```

<a id="sym-693890"></a>

## FModelViewViewModelModule::HandleBlueprintPreCompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 53 · function

```
void FModelViewViewModelModule::HandleBlueprintPreCompile(UBlueprint * Blueprint)
```

AST · строки 53–58

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает OnBlueprintPreCompile.Broadcast(Blueprint)
```

<a id="sym-693891"></a>

## FModelViewViewModelModule::ShutdownModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 61 · function

```
void FModelViewViewModelModule::ShutdownModule()
```

AST · строки 61–90

```
63 Если (!IsEngineExitRequested())
65   Если (IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode")))
67     Вызывает CVarDefaultExecutionMode->OnChangedDelegate().RemoveAll(this)
71 Если (NumericConverter.IsValid())
73   Вызывает UnregisterImplicitConverter(NumericConverter.ToSharedRef())
76 Ветка препроцессора — #if WITH_EDITOR
77   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
78   Если (GEditor != nullptr)
80     Если (OnBlueprintCompiledHandle.IsValid())
82       Вызывает GEditor->OnBlueprintCompiled().Remove(OnBlueprintCompiledHandle)
84     Если (OnBlueprintPreCompileHandle.IsValid())
86       Вызывает GEditor->OnBlueprintPreCompile().Remove(OnBlueprintPreCompileHandle)
```

<a id="sym-693892"></a>

## FModelViewViewModelModule::RegisterImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 92 · function

```
void FModelViewViewModelModule::RegisterImplicitConverter(const TSharedRef<FMVVMImplicitConverter> & Converter)
```

Передаёт управление ImplicitConverters.AddUnique с аргументами Converter. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает ImplicitConverters.AddUnique(Converter)
```

<a id="sym-693893"></a>

## FModelViewViewModelModule::UnregisterImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 97 · function

```
void FModelViewViewModelModule::UnregisterImplicitConverter(const TSharedRef<FMVVMImplicitConverter> & Converter)
```

Передаёт управление ImplicitConverters.Remove с аргументами Converter. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ImplicitConverters.Remove(Converter)
```

<a id="sym-693894"></a>

## FModelViewViewModelModule::HandleDefaultExecutionModeChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 102 · function

```
void FModelViewViewModelModule::HandleDefaultExecutionModeChanged(IConsoleVariable * Variable)
```

AST · строки 102–117

```
104 Объявляет — const int32 Value = Variable->GetInt();
105 Выбор ветви — switch(Value)
107   Ветка (int32)EMVVMExecutionMode::Delayed
108   Ветка (int32)EMVVMExecutionMode::Immediate
109   Ветка (int32)EMVVMExecutionMode::Tick
110   Ветка (int32)EMVVMExecutionMode::DelayedWhenSharedElseImmediate
111     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Вызывает ensureMsgf(false, TEXT("MVVM.DefaultExecutionMode default value is not a valid value."))
114     Вызывает Variable->Set((int32)EMVVMExecutionMode::DelayedWhenSharedElseImmediate, (EConsoleVariableFlags)(Variable->GetFlags() & ECVF_SetByMask))
115     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-693895"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.cpp, строка 119 · prototype

```
IMPLEMENT_MODULE(FModelViewViewModelModule,ModelViewViewModel)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-693896"></a>

## FModelViewViewModelModule::FModelViewViewModelModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 21 · prototype

```
FModelViewViewModelModule::FModelViewViewModelModule()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-693897"></a>

## FModelViewViewModelModule::StartupModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 24 · prototype

```
void FModelViewViewModelModule::StartupModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693887)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-693898"></a>

## FModelViewViewModelModule::ShutdownModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 25 · prototype

```
void FModelViewViewModelModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0694.md#sym-693891)

<a id="sym-693899"></a>

## FModelViewViewModelModule::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 29 · prototype

```
FModelViewViewModelModule::DECLARE_TS_MULTICAST_DELEGATE(FOnBlueprintCompiled)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-693900"></a>

## FModelViewViewModelModule::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 32 · prototype

```
FModelViewViewModelModule::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnBlueprintPreCompile,UBlueprint *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-693901"></a>

## FModelViewViewModelModule::RegisterImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 36 · prototype

```
void FModelViewViewModelModule::RegisterImplicitConverter(const TSharedRef<FMVVMImplicitConverter> & Converter)
```

[Разбор связанной реализации](symbols-0694.md#sym-693892)

<a id="sym-693902"></a>

## FModelViewViewModelModule::UnregisterImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 37 · prototype

```
void FModelViewViewModelModule::UnregisterImplicitConverter(const TSharedRef<FMVVMImplicitConverter> & Converter)
```

[Разбор связанной реализации](symbols-0694.md#sym-693893)

<a id="sym-693903"></a>

## FModelViewViewModelModule::GetImplicitConverters

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 38 · function

```
TConstArrayView<TSharedPtr<FMVVMImplicitConverter>> FModelViewViewModelModule::GetImplicitConverters() const
```

AST · строки 38–38

```
38 Возвращает ImplicitConverters
```

<a id="sym-693904"></a>

## FModelViewViewModelModule::HandleDefaultExecutionModeChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 41 · prototype

```
void FModelViewViewModelModule::HandleDefaultExecutionModeChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-0694.md#sym-693894)

<a id="sym-693905"></a>

## FModelViewViewModelModule::OnPostEngineInit

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 42 · prototype

```
void FModelViewViewModelModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0694.md#sym-693888)

<a id="sym-693906"></a>

## FModelViewViewModelModule::HandleBlueprintCompiled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 44 · prototype

```
void FModelViewViewModelModule::HandleBlueprintCompiled()
```

[Разбор связанной реализации](symbols-0694.md#sym-693889)

<a id="sym-693907"></a>

## FModelViewViewModelModule::HandleBlueprintPreCompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ModelViewViewModelModule.h, строка 45 · prototype

```
void FModelViewViewModelModule::HandleBlueprintPreCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0694.md#sym-693890)

<a id="sym-693908"></a>

## UE::MVVM::IsForwardBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMBindingMode.cpp, строка 11 · function

```
bool UE::MVVM::IsForwardBinding(EMVVMBindingMode Mode)
```

AST · строки 11–15

```
14 Возвращает static_cast<uint8>(Mode) <= static_cast<uint8>(EMVVMBindingMode::TwoWay)
```

<a id="sym-693909"></a>

## UE::MVVM::IsBackwardBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMBindingMode.cpp, строка 17 · function

```
bool UE::MVVM::IsBackwardBinding(EMVVMBindingMode Mode)
```

AST · строки 17–21

```
20 Возвращает static_cast<uint8>(Mode) >= static_cast<uint8>(EMVVMBindingMode::TwoWay)
```

<a id="sym-693910"></a>

## UE::MVVM::IsOneTimeBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMBindingMode.cpp, строка 23 · function

```
bool UE::MVVM::IsOneTimeBinding(EMVVMBindingMode Mode)
```

AST · строки 23–26

```
25 Возвращает Mode == EMVVMBindingMode::OneTimeToDestination || Mode == EMVVMBindingMode::OneTimeToSource
```

<a id="sym-693911"></a>

## LexToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMConditionOperation.cpp, строка 11 · function

```
const TCHAR * LexToString(EMVVMConditionOperation Enum)
```

AST с фрагментами · строки 11–18

```
13 Выбор ветви — switch (Enum)
15   Вызывает FOREACH_ENUM_EMVVMCONDITIONOPERATION(CASE_ENUM_TO_TEXT)
17 Возвращает TEXT("<Unknown EMVVMConditionOperation>")
```

<a id="sym-693912"></a>

## FMVVMViewModelCollection::FindViewModelInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 7 · function

```
UMVVMViewModelBase * FMVVMViewModelCollection::FindViewModelInstance(FMVVMViewModelContext Context) const
```

AST · строки 7–11

```
9 Объявляет — FMVVMViewModelContextInstance* FoundInstance = ViewModelInstances.FindByPredicate([Context](const FMVVMViewModelContextInstance& Other) { return Other.GetContext() == Context; });
10 Возвращает FoundInstance ? FoundInstance->GetViewModel() : nullptr
```

<a id="sym-693913"></a>

## FMVVMViewModelCollection::FindViewModelInstance::__anon810faed40102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 9 · function

```
FMVVMViewModelCollection::FindViewModelInstance::__anon810faed40102(const FMVVMViewModelContextInstance& Other)
```

Лямбда AST · строки 9–9

```
9 Захват лямбды — [Context]
9 Возвращает Other.GetContext() == Context
```

<a id="sym-693914"></a>

## FMVVMViewModelCollection::FindFirstViewModelInstanceOfType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 13 · function

```
UMVVMViewModelBase * FMVVMViewModelCollection::FindFirstViewModelInstanceOfType(const TSubclassOf<UMVVMViewModelBase> & ViewModelClass) const
```

AST · строки 13–17

```
15 Объявляет — FMVVMViewModelContextInstance* FoundInstance = ViewModelInstances.FindByPredicate([ViewModelClass](const FMVVMViewModelContextInstance& Other) { return Other.GetContext().IsCompatibleWith(ViewModelClass); });
16 Возвращает FoundInstance ? FoundInstance->GetViewModel() : nullptr
```

<a id="sym-693915"></a>

## FMVVMViewModelCollection::FindFirstViewModelInstanceOfType::__anon810faed40202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 15 · function

```
FMVVMViewModelCollection::FindFirstViewModelInstanceOfType::__anon810faed40202(const FMVVMViewModelContextInstance& Other)
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [ViewModelClass]
15 Возвращает Other.GetContext().IsCompatibleWith(ViewModelClass)
```

<a id="sym-693916"></a>

## FMVVMViewModelCollection::AddInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 19 · function

```
bool FMVVMViewModelCollection::AddInstance(FMVVMViewModelContext Context,UMVVMViewModelBase * ViewModel)
```

AST · строки 19–35

```
21 Объявляет — FMVVMViewModelContextInstance* FoundInstance = ViewModelInstances.FindByPredicate([Context](const FMVVMViewModelContextInstance& Other) { return Other.GetContext() == Context; });
22 Если (FoundInstance)
24   Возвращает false
27 Объявляет — FMVVMViewModelContextInstance Instance { Context, ViewModel };
28 Если (Instance.IsValid())
30   Вызывает ViewModelInstances.Add(Instance)
31   Вызывает OnCollectionChangedDelegate.Broadcast()
32   Возвращает true
34 Возвращает false
```

<a id="sym-693917"></a>

## FMVVMViewModelCollection::AddInstance::__anon810faed40302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 21 · function

```
FMVVMViewModelCollection::AddInstance::__anon810faed40302(const FMVVMViewModelContextInstance& Other)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [Context]
21 Возвращает Other.GetContext() == Context
```

<a id="sym-693918"></a>

## FMVVMViewModelCollection::RemoveInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 38 · function

```
bool FMVVMViewModelCollection::RemoveInstance(FMVVMViewModelContext Context)
```

AST · строки 38–49

```
40 Объявляет — int32 FoundInstanceIndex = ViewModelInstances.IndexOfByPredicate([Context](const FMVVMViewModelContextInstance& Other) { return Other.GetContext() == Context; });
41 Если (FoundInstanceIndex == INDEX_NONE)
43   Возвращает false
46 Вызывает ViewModelInstances.RemoveAtSwap(FoundInstanceIndex)
47 Вызывает OnCollectionChangedDelegate.Broadcast()
48 Возвращает true
```

<a id="sym-693919"></a>

## FMVVMViewModelCollection::RemoveInstance::__anon810faed40402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 40 · function

```
FMVVMViewModelCollection::RemoveInstance::__anon810faed40402(const FMVVMViewModelContextInstance& Other)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [Context]
40 Возвращает Other.GetContext() == Context
```

<a id="sym-693920"></a>

## FMVVMViewModelCollection::RemoveAllInstances

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 52 · function

```
int32 FMVVMViewModelCollection::RemoveAllInstances(UMVVMViewModelBase * ViewModel)
```

AST · строки 52–60

```
54 Объявляет — const int32 NumRemoved = ViewModelInstances.RemoveAll([ViewModel](const FMVVMViewModelContextInstance& Other) { return Other.GetViewModel() == ViewModel; });
55 Если (NumRemoved != 0)
57   Вызывает OnCollectionChangedDelegate.Broadcast()
59 Возвращает NumRemoved
```

<a id="sym-693921"></a>

## FMVVMViewModelCollection::RemoveAllInstances::__anon810faed40502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 54 · function

```
FMVVMViewModelCollection::RemoveAllInstances::__anon810faed40502(const FMVVMViewModelContextInstance& Other)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [ViewModel]
54 Возвращает Other.GetViewModel() == ViewModel
```

<a id="sym-693922"></a>

## FMVVMViewModelCollection::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelCollection.cpp, строка 63 · function

```
void FMVVMViewModelCollection::Reset()
```

AST · строки 63–67

```
65 Вызывает ViewModelInstances.Reset()
66 Вызывает OnCollectionChangedDelegate.Broadcast()
```

<a id="sym-693923"></a>

## FMVVMViewModelContext::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelContext.cpp, строка 8 · function

```
bool FMVVMViewModelContext::IsValid() const
```

AST · строки 8–11

```
10 Возвращает !ContextName.IsNone() && ContextClass.Get() != nullptr
```

<a id="sym-693924"></a>

## FMVVMViewModelContext::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelContext.cpp, строка 14 · function

```
bool FMVVMViewModelContext::operator ==(const FMVVMViewModelContext & Other) const
```

AST · строки 14–18

```
16 Возвращает Other.ContextName == ContextName && ContextClass == Other.ContextClass
```

<a id="sym-693925"></a>

## FMVVMViewModelContext::IsCompatibleWith

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelContext.cpp, строка 21 · function

```
bool FMVVMViewModelContext::IsCompatibleWith(const FMVVMViewModelContext & Other) const
```

AST · строки 21–24

```
23 Возвращает Other.ContextName == ContextName && IsCompatibleWith(Other.ContextClass)
```

<a id="sym-693926"></a>

## FMVVMViewModelContext::IsCompatibleWith

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelContext.cpp, строка 26 · function

```
bool FMVVMViewModelContext::IsCompatibleWith(const TSubclassOf<UMVVMViewModelBase> & OtherClass) const
```

AST · строки 26–31

```
28 Возвращает OtherClass != nullptr && ContextClass.Get() != nullptr && ContextClass.Get()->IsChildOf(OtherClass)
```

<a id="sym-693927"></a>

## FMVVMViewModelContext::IsCompatibleWith

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/Types/MVVMViewModelContext.cpp, строка 34 · function

```
bool FMVVMViewModelContext::IsCompatibleWith(const UMVVMViewModelBase * Other) const
```

AST · строки 34–37

```
36 Возвращает ContextClass.Get() && Other && Other->GetClass()->IsChildOf(ContextClass.Get())
```

<a id="sym-693928"></a>

## UE::MVVM::Private::FViewAndBinding::FViewAndBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 20 · function

```
UE::MVVM::Private::FViewAndBinding::FViewAndBinding(const TObjectKey<const UMVVMView> & InView,FMVVMViewClass_BindingKey InBinding)
```

AST · строки 20–24

```
21 Инициализирует — : View(InView) , Binding(InBinding)
23 Пустое тело функции.
```

<a id="sym-693929"></a>

## UE::MVVM::Private::FViewAndBinding::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 28 · function

```
bool UE::MVVM::Private::FViewAndBinding::operator ==(const FViewAndBinding & Other) const
```

AST · строки 28–31

```
30 Возвращает View == Other.View && Binding == Other.Binding
```

<a id="sym-693930"></a>

## UE::MVVM::Private::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 33 · function

```
uint32 UE::MVVM::Private::GetTypeHash(const FViewAndBinding & Key)
```

AST · строки 33–38

```
35 Объявляет — uint32 Value1 = GetTypeHash(Key.View);
36 Объявляет — uint32 Value2 = GetTypeHash(Key.Binding.GetIndex());
37 Возвращает HashCombine(Value1, Value2)
```

<a id="sym-693931"></a>

## UMVVMBindingSubsystem::Tick

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 42 · function

```
void UMVVMBindingSubsystem::Tick(float DeltaTime)
```

AST · строки 42–124

```
44 Вызывает SCOPE_CYCLE_COUNTER(STAT_MVVMBindingTick)
46 Если (ViewsWithTickBindings.Num() > 0)
48   Объявляет — FMemMark Mark(FMemStack::Get());
49   Объявляет — TArray<const UMVVMView*, TMemStackAllocator<>> ToTick;
50   Вызывает ToTick.Reserve(ViewsWithTickBindings.Num())
51   Перебор — for (TWeakObjectPtr<const UMVVMView> View : ViewsWithTickBindings)
53     Объявляет — const UMVVMView* ViewPtr = View.Get();
54     Если (ensure(ViewPtr))
56       Вызывает ToTick.Add(ViewPtr)
60   Перебор — for (const UMVVMView* ViewPtr : ToTick)
62     Вызывает ViewPtr->ExecuteTickBindings()
66 Если (DelayedBindings.Num() > 0)
68   Объявляет — TSet<UE::MVVM::Private::FViewAndBinding> AllDelayedBindingsExecutedThisFrame;
69   Вызывает AllDelayedBindingsExecutedThisFrame.Reserve(DelayedBindings.Num())
71   Объявляет — FDelayedBindingMap DelayedBindingsWhileTicking = MoveTemp(DelayedBindings);
72   Записывает в DelayedBindings значение FDelayedBindingMap()
74   Тело цикла — do
76     Перебор — for (const auto& DelayedBindingsPair : DelayedBindingsWhileTicking)
78       Если (const UMVVMView* View = DelayedBindingsPair.Key.ResolveObjectPtr())
80         Вызывает ensure(DelayedBindingsPair.Value.Num() > 0)
81         Перебор — for (const FMVVMViewClass_BindingKey& DelayedBinding : DelayedBindingsPair.Value)
83           Вызывает View->ExecuteDelayedBinding(DelayedBinding)
84           Объявляет — UE::MVVM::Private::FViewAndBinding ViewAndBinding = UE::MVVM::Private::FViewAndBinding(DelayedBindingsPair.Key, DelayedBinding);
85           Вызывает AllDelayedBindingsExecutedThisFrame.Add(ViewAndBinding)
90     Вызывает DelayedBindingsWhileTicking.Reset()
94     Цикл — for (auto DelayedBindingItt = DelayedBindings.CreateIterator(); DelayedBindingItt; ++DelayedBindingItt)
96       Объявляет — FDelayedBindingList* FoundDelayedBindingListPtr = nullptr;
97       Цикл — for (int32 DelayIndex = DelayedBindingItt.Value().Num() - 1; DelayIndex >= 0; --DelayIndex)
100         Объявляет — const FMVVMViewClass_BindingKey& DelayedBinding = DelayedBindingItt.Value()[DelayIndex];
101         Объявляет — UE::MVVM::Private::FViewAndBinding ViewAndBinding = UE::MVVM::Private::FViewAndBinding(DelayedBindingItt.Key(), DelayedBinding);
102         Если (!AllDelayedBindingsExecutedThisFrame.Find(ViewAndBinding))
104           Если (!FoundDelayedBindingListPtr)
106             Записывает в FoundDelayedBindingListPtr значение &DelayedBindingsWhileTicking.FindOrAdd(DelayedBindingItt.Key())
108           Вызывает FoundDelayedBindingListPtr->AddUnique(DelayedBinding)
109           Вызывает DelayedBindingItt.Value().RemoveAtSwap(DelayIndex)
113         Если (DelayedBindingItt.Value().Num() == 0)
115           Вызывает DelayedBindingItt.RemoveCurrent()
74   Условие продолжения — (DelayedBindingsWhileTicking.Num() > 0)
```

<a id="sym-693932"></a>

## UMVVMBindingSubsystem::GetStatId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 126 · function

```
TStatId UMVVMBindingSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMVVMBindingSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMVVMBindingSubsystem, STATGROUP_Tickables)
```

<a id="sym-693933"></a>

## UMVVMBindingSubsystem::AddViewWithTickBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 131 · function

```
void UMVVMBindingSubsystem::AddViewWithTickBinding(const UMVVMView * InView)
```

AST · строки 131–137

```
133 Вызывает check(!ViewsWithTickBindings.Contains(InView))
134 Вызывает ensureMsgf(FSlateApplication::IsInitialized(), TEXT("The Slate Application is not initialized. This is probably because you are running a server. The Delayed and Tick binding will not execute."))
136 Вызывает ViewsWithTickBindings.Add(InView)
```

<a id="sym-693934"></a>

## UMVVMBindingSubsystem::RemoveViewWithTickBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 139 · function

```
void UMVVMBindingSubsystem::RemoveViewWithTickBinding(const UMVVMView * InView)
```

Передаёт управление ViewsWithTickBindings.RemoveSingleSwap с аргументами InView. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает ViewsWithTickBindings.RemoveSingleSwap(InView)
```

<a id="sym-693935"></a>

## UMVVMBindingSubsystem::AddDelayedBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 144 · function

```
void UMVVMBindingSubsystem::AddDelayedBinding(const UMVVMView * View,FMVVMViewClass_BindingKey InCompiledBinding)
```

AST · строки 144–148

```
146 Вызывает ensureMsgf(FSlateApplication::IsInitialized(), TEXT("The Slate Application is not initialized. This is probably because you are running a server. The Delayed and Tick binding will not execute."))
147 Вызывает DelayedBindings.FindOrAdd(View).AddUnique(InCompiledBinding)
```

<a id="sym-693936"></a>

## UMVVMBindingSubsystem::RemoveDelayedBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 150 · function

```
void UMVVMBindingSubsystem::RemoveDelayedBindings(const UMVVMView * View)
```

AST · строки 150–154

```
152 Вызывает ensureMsgf(FSlateApplication::IsInitialized(), TEXT("The Slate Application is not initialized. This is probably because you are running a server. The Delayed and Tick binding will not execute."))
153 Вызывает DelayedBindings.Remove(View)
```

<a id="sym-693937"></a>

## UMVVMBindingSubsystem::RemoveDelayedBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.cpp, строка 156 · function

```
void UMVVMBindingSubsystem::RemoveDelayedBindings(const UMVVMView * View,FMVVMViewClass_SourceKey SourceKey)
```

AST · строки 156–176

```
158 Вызывает ensureMsgf(FSlateApplication::IsInitialized(), TEXT("The Slate Application is not initialized. This is probably because you are running a server. The Delayed and Tick binding will not execute."))
159 Если (FDelayedBindingList* FoundView = DelayedBindings.Find(View))
161   Объявляет — const UMVVMViewClass* ViewClass = View->GetViewClass();
162   Цикл — for (int32 Index = FoundView->Num() - 1; Index >= 0; --Index)
164     Объявляет — const FMVVMViewClass_Binding& Binding = ViewClass->GetBinding((*FoundView)[Index]);
165     Если ((Binding.GetSources() & SourceKey.GetBit()) != 0)
167       Вызывает (*FoundView).RemoveAtSwap(Index)
171   Если (FoundView->Num() == 0)
173     Вызывает DelayedBindings.Remove(View)
```

<a id="sym-693938"></a>

## UMVVMBindingSubsystem::AddViewWithTickBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 21 · prototype

```
void UMVVMBindingSubsystem::AddViewWithTickBinding(const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693933)

<a id="sym-693939"></a>

## UMVVMBindingSubsystem::RemoveViewWithTickBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 22 · prototype

```
void UMVVMBindingSubsystem::RemoveViewWithTickBinding(const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693934)

<a id="sym-693940"></a>

## UMVVMBindingSubsystem::AddDelayedBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 24 · prototype

```
void UMVVMBindingSubsystem::AddDelayedBinding(const UMVVMView * View,FMVVMViewClass_BindingKey BindingKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693935)

<a id="sym-693941"></a>

## UMVVMBindingSubsystem::RemoveDelayedBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 25 · prototype

```
void UMVVMBindingSubsystem::RemoveDelayedBindings(const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693936)

<a id="sym-693942"></a>

## UMVVMBindingSubsystem::RemoveDelayedBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 26 · prototype

```
void UMVVMBindingSubsystem::RemoveDelayedBindings(const UMVVMView * View,FMVVMViewClass_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693937)

<a id="sym-693943"></a>

## UMVVMBindingSubsystem::IsTickableWhenPaused

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 29 · function

```
bool UMVVMBindingSubsystem::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-693944"></a>

## UMVVMBindingSubsystem::IsTickableInEditor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 33 · function

```
bool UMVVMBindingSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-693945"></a>

## UMVVMBindingSubsystem::GetTickableTickType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 37 · function

```
ETickableTickType UMVVMBindingSubsystem::GetTickableTickType() const
```

AST · строки 37–40

```
39 Возвращает (IsTemplate() ? ETickableTickType::Never : ETickableTickType::Always)
```

<a id="sym-693946"></a>

## UMVVMBindingSubsystem::Tick

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 42 · prototype

```
void UMVVMBindingSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0694.md#sym-693931)

<a id="sym-693947"></a>

## UMVVMBindingSubsystem::GetStatId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMBindingSubsystem.h, строка 43 · prototype

```
TStatId UMVVMBindingSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693932)

<a id="sym-693948"></a>

## UE::MVVM::Private::GetGlobalCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 48 · function

```
UMVVMViewModelCollectionObject * UE::MVVM::Private::GetGlobalCollection(UUserWidget * UserWidget)
```

AST · строки 48–58

```
50 Если (const UWorld* World = UserWidget->GetWorld())
52   Если (const UGameInstance* GameInstance = World->GetGameInstance())
54     Возвращает GameInstance->GetSubsystem<UMVVMGameSubsystem>()->GetViewModelCollection()
57 Возвращает nullptr
```

<a id="sym-693949"></a>

## UMVVMView::ConstructView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 64 · function

```
void UMVVMView::ConstructView(const UMVVMViewClass * InGeneratedViewClass)
```

AST · строки 64–77

```
66 Вызывает ensure(GeneratedViewClass == nullptr)
67 Записывает в GeneratedViewClass значение InGeneratedViewClass
69 Вызывает check(Sources.Num() == 0)
70 Объявляет — int32 SourceNum = GeneratedViewClass->GetSources().Num();
71 Вызывает Sources.SetNum(SourceNum)
72 Цикл — for (int32 Index = 0; Index < SourceNum; ++Index)
74   Объявляет — FMVVMView_Source& Source = Sources[Index];
75   Записывает в Source.ClassKey значение FMVVMViewClass_SourceKey(Index)
```

<a id="sym-693950"></a>

## UMVVMView::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 80 · function

```
void UMVVMView::Construct()
```

AST · строки 80–119

```
82 Вызывает check(GeneratedViewClass)
83 Вызывает check(bConstructed == false)
86 Вызывает check(Extensions.IsEmpty())
87 Вызывает Extensions.Reset(GeneratedViewClass->GetViewClassExtensions().Num())
88 Перебор — for (UMVVMViewClassExtension* Extension : GeneratedViewClass->GetViewClassExtensions())
90   Вызывает Extensions.Add(Extension->ViewConstructed(GetUserWidget(), this))
93 Если (GeneratedViewClass->DoesInitializeSourcesOnConstruct())
95   Вызывает InitializeSources()
98 Если (GeneratedViewClass->DoesInitializeEventsOnConstruct())
100   Вызывает InitializeEvents()
103 Записывает в bConstructed значение true
105 Ветка препроцессора — #if WITH_EDITOR
106   Если (GEditor)
108     Если (GetWorld() && GetWorld()->WorldType == EWorldType::Editor)
110       Объявляет — FModelViewViewModelModule& Module = FModuleManager::GetModuleChecked<FModelViewViewModelModule>("ModelViewViewModel");
111       Записывает в BlueprintPreCompileHandle значение Module.OnBlueprintPreCompile.AddUObject(this, &UMVVMView::HandleBlueprintPreCompile)
116 Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
117   Вызывает UE::MVVM::FDebugging::BroadcastViewConstructed(this)
```

<a id="sym-693951"></a>

## UMVVMView::Destruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 122 · function

```
void UMVVMView::Destruct()
```

AST · строки 122–155

```
124 Ветка препроцессора — #if WITH_EDITOR
125   Если (GEditor && BlueprintPreCompileHandle.IsValid())
127     Объявляет — FModelViewViewModelModule& Module = FModuleManager::GetModuleChecked<FModelViewViewModelModule>("ModelViewViewModel");
128     Вызывает Module.OnBlueprintPreCompile.Remove(BlueprintPreCompileHandle)
129     Вызывает BlueprintPreCompileHandle.Reset()
132   Если (!GeneratedViewClass && (!GetWorld() || GetWorld()->WorldType == EWorldType::Editor))
134     Завершает вызов без значения
138 Вызывает check(bConstructed == true)
139 Записывает в bConstructed значение false
141 Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
142   Вызывает UE::MVVM::FDebugging::BroadcastViewBeginDestruction(this)
145 Вызывает UninitializeEvents()
146 Вызывает UninitializeSources()
148 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
149 Вызывает check(ClassExtensions.Num() == Extensions.Num())
150 Цикл — for (int32 Index = ClassExtensions.Num() - 1; Index >= 0; --Index)
152   Вызывает ClassExtensions[Index]->OnViewDestructed(GetUserWidget(), this, Extensions[Index])
153   Вызывает Extensions.RemoveAtSwap(Index)
```

<a id="sym-693952"></a>

## UMVVMView::InitializeSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 158 · function

```
void UMVVMView::InitializeSources()
```

AST · строки 158–217

```
160 Если (bSourcesInitialized || GeneratedViewClass == nullptr)
162   Завершает вызов без значения
165 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_InitializeSources)
167 Вызывает ensure(bHasDefaultTickBinding == false && NumberOfSourceWithTickBinding == 0)
170 Объявляет — const int32 NumberOfSources = GeneratedViewClass->GetSources().Num();
171 Вызывает check(Sources.Num() == NumberOfSources)
172 Вызывает check(NumberOfSources <= 64)
174 Если (GeneratedViewClass->DoesListenToViewModelCollectionChanged())
176   Если (UMVVMViewModelCollectionObject* Collection = UE::MVVM::Private::GetGlobalCollection(GetUserWidget()))
178     Вызывает Collection->OnCollectionChanged().AddUObject(this, &UMVVMView::HandleViewModelCollectionChanged)
182 Цикл — for (int32 Index = 0; Index < NumberOfSources; ++Index)
184   Вызывает InitializeSource(FMVVMView_SourceKey(Index))
187   Если (GeneratedViewClass->DoesInitializeBindingsOnConstruct())
190     Вызывает InitializeSourceBindings(FMVVMView_SourceKey(Index), false)
193   Вызывает InitializeSourceParentBinding(FMVVMView_SourceKey(Index))
196 Если (GeneratedViewClass->DoesInitializeBindingsOnConstruct())
198   Вызывает InitializeSourceBindingsCommon()
201 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
202 Вызывает check(ClassExtensions.Num() == Extensions.Num())
203 Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
205   Вызывает ClassExtensions[Index]->OnSourcesInitialized(GetUserWidget(), this, Extensions[Index])
208 Если (GeneratedViewClass->DoesInitializeBindingsOnConstruct())
210   Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
212     Вызывает ClassExtensions[Index]->OnBindingsInitialized(GetUserWidget(), this, Extensions[Index])
216 Записывает в bSourcesInitialized значение true
```

<a id="sym-693953"></a>

## UMVVMView::UninitializeSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 220 · function

```
void UMVVMView::UninitializeSources()
```

AST · строки 220–257

```
222 Если (!bSourcesInitialized)
224   Завершает вызов без значения
227 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_UninitializeSources)
229 Если (bBindingsInitialized)
231   Вызывает UninitializeBindings()
234 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
235 Вызывает check(ClassExtensions.Num() == Extensions.Num())
236 Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
238   Вызывает ClassExtensions[Index]->OnSourcesUninitialized(GetUserWidget(), this, Extensions[Index])
241 Если (GeneratedViewClass->DoesListenToViewModelCollectionChanged())
243   Если (UMVVMViewModelCollectionObject* Collection = UE::MVVM::Private::GetGlobalCollection(GetUserWidget()))
245     Вызывает Collection->OnCollectionChanged().RemoveAll(this)
249 Записывает в bSourcesInitialized значение false
251 Объявляет — const int32 NumberOfSources = Sources.Num();
252 Цикл — for (int32 Index = 0; Index < NumberOfSources; ++Index)
254   Вызывает UninitializeSource(FMVVMView_SourceKey(Index))
255   Вызывает UninitializeSourceParentBinding(FMVVMView_SourceKey(Index))
```

<a id="sym-693954"></a>

## UMVVMView::InitializeSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 260 · function

```
void UMVVMView::InitializeSource(FMVVMView_SourceKey SourceKey)
```

AST · строки 260–280

```
262 Объявляет — FMVVMView_Source& ViewSource = Sources[SourceKey.GetIndex()];
263 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ViewSource.ClassKey);
265 Вызывает check(ViewSource.bSourceInitialized == false)
268 Если (!ViewSource.bSetManually)
270   Объявляет — UUserWidget* UserWidget = GetUserWidget();
271   Объявляет — UObject* NewSource = ClassSource.GetOrCreateInstance(GeneratedViewClass, this, UserWidget);
272   Вызывает InitializeSourceInternal(NewSource, ViewSource.ClassKey, ClassSource, ViewSource)
274   Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
275     Вызывает UE::MVVM::FDebugging::BroadcastViewSourceValueChanged(this, ViewSource.ClassKey, SourceKey)
279 Записывает в ViewSource.bSourceInitialized значение true
```

<a id="sym-693955"></a>

## UMVVMView::InitializeSourceInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 283 · function

```
void UMVVMView::InitializeSourceInternal(UObject * NewSource,FMVVMViewClass_SourceKey SourceKey,const FMVVMViewClass_Source & ClassSource,FMVVMView_Source & ViewSource)
```

AST · строки 283–312

```
285 Если (NewSource)
287   Обновляет ValidSources операцией |= с SourceKey.GetBit()
289 Иначе
291   Обновляет ValidSources операцией &= с ~SourceKey.GetBit()
294 Если (ClassSource.RequireSettingUserWidgetProperty())
296   Объявляет — UUserWidget* UserWidget = GetUserWidget();
297   Объявляет — FObjectPropertyBase* FoundObjectProperty = FindFProperty<FObjectPropertyBase>(UserWidget->GetClass(), ClassSource.GetUserWidgetPropertyName());
298   Если (ensureAlwaysMsgf(FoundObjectProperty, TEXT("The compiler should have added the property")))
300     Если (NewSource == nullptr || ensure(NewSource->GetClass()->IsChildOf(FoundObjectProperty->PropertyClass)))
302       Вызывает FoundObjectProperty->SetObjectPropertyValue_InContainer(UserWidget, NewSource)
303       Записывает в ViewSource.bAssignedToUserWidgetProperty значение true
308 Записывает в ViewSource.Source значение NewSource
311 Вызывает GetUserWidget()->BroadcastFieldValueChanged(UE::FieldNotification::FFieldId(ClassSource.GetName(), 0))
```

<a id="sym-693956"></a>

## UMVVMView::UninitializeSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 315 · function

```
void UMVVMView::UninitializeSource(FMVVMView_SourceKey SourceKey)
```

AST · строки 315–347

```
317 Объявляет — FMVVMView_Source& ViewSource = Sources[SourceKey.GetIndex()];
318 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ViewSource.ClassKey);
320 Если (ViewSource.bSourceInitialized)
322   Записывает в ViewSource.bSourceInitialized значение false
323   Если (!ViewSource.bSetManually)
325     Вызывает ClassSource.ReleaseInstance(ViewSource.Source, this)
326     Записывает в ViewSource.bSourceInitialized значение false
328     Записывает в ViewSource.Source значение nullptr
329     Если (ViewSource.bAssignedToUserWidgetProperty)
331       Объявляет — UUserWidget* UserWidget = GetUserWidget();
332       Объявляет — FObjectPropertyBase* FoundObjectProperty = FindFProperty<FObjectPropertyBase>(UserWidget->GetClass(), ClassSource.GetUserWidgetPropertyName());
333       Если (ensureAlwaysMsgf(FoundObjectProperty, TEXT("The compiler should have added the property")))
335         Вызывает FoundObjectProperty->SetObjectPropertyValue_InContainer(UserWidget, nullptr)
337       Записывает в ViewSource.bAssignedToUserWidgetProperty значение false
340     Обновляет ValidSources операцией &= с ~ViewSource.ClassKey.GetBit()
342     Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
343       Вызывает UE::MVVM::FDebugging::BroadcastViewSourceValueChanged(this, ViewSource.ClassKey, SourceKey)
```

<a id="sym-693957"></a>

## UMVVMView::InitializeSourceParentBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 349 · function

```
void UMVVMView::InitializeSourceParentBinding(FMVVMView_SourceKey SourceKey)
```

AST · строки 349–384

```
351 Объявляет — FMVVMView_Source& ViewSource = Sources[SourceKey.GetIndex()];
352 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ViewSource.ClassKey);
354 Если (ClassSource.IsParentContextReference())
356   Объявляет — FMVVMViewClass_Source::FParentSourceInfo ParentInfo = ClassSource.GetParentSupplyingSourceClass(GetUserWidget());
357   Если (ParentInfo.ParentView && ParentInfo.ParentUserWidget)
359     Объявляет — const FMVVMView_SourceKey ParentSourceKey = ParentInfo.ParentSourceKey;
360     Объявляет — const FMVVMViewClass_Source& ParentClassSource = ParentInfo.ParentView->GetViewClass()->GetSource(ParentInfo.ParentSourceKey.GetIndex());
362     Объявляет — TWeakObjectPtr<const UMVVMView> WeakView = ParentInfo.ParentView;
363     Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FDelegate Delegate = UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateWeakLambda(this, [this, SourceKey, ParentSourceKey, WeakView](UObject*, UE::FieldNotification::FFieldId) { if (const UMVVMView* ParentView = WeakView.Get()) { SetSourceInternal(FMVVMViewClass_SourceKey(SourceKey.GetIndex()), ParentView->GetSource(ParentSourceKey).Source, true); } });
371     Вызывает ParentInfo.ParentUserWidget->GetFieldNotificationDescriptor()
381     Вызывает ParentInfo.ParentUserWidget->AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId(ParentClassSource.GetName(), 0), MoveTemp(Delegate))
```

<a id="sym-693958"></a>

## UMVVMView::InitializeSourceParentBinding::__anon9a12a23d0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 364 · function

```
UMVVMView::InitializeSourceParentBinding::__anon9a12a23d0102(UObject*, UE::FieldNotification::FFieldId)
```

Лямбда AST · строки 364–369

```
363 Захват лямбды — [this, SourceKey, ParentSourceKey, WeakView]
365 Если (const UMVVMView* ParentView = WeakView.Get())
367   Вызывает SetSourceInternal(FMVVMViewClass_SourceKey(SourceKey.GetIndex()), ParentView->GetSource(ParentSourceKey).Source, true)
```

<a id="sym-693959"></a>

## UMVVMView::UninitializeSourceParentBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 386 · function

```
void UMVVMView::UninitializeSourceParentBinding(FMVVMView_SourceKey SourceKey)
```

AST · строки 386–400

```
388 Объявляет — FMVVMView_Source& ViewSource = Sources[SourceKey.GetIndex()];
389 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ViewSource.ClassKey);
391 Если (ClassSource.IsParentContextReference())
394   Объявляет — FMVVMViewClass_Source::FParentSourceInfo ParentInfo = ClassSource.GetParentSupplyingSourceClass(GetUserWidget());
395   Если (ParentInfo.ParentView && ParentInfo.ParentUserWidget)
397     Вызывает ParentInfo.ParentUserWidget->RemoveAllFieldValueChangedDelegates(this)
```

<a id="sym-693960"></a>

## UMVVMView::InitializeBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 402 · function

```
void UMVVMView::InitializeBindings()
```

AST · строки 402–431

```
404 Если (!bSourcesInitialized)
406   Вызывает InitializeSources()
409 Если (bBindingsInitialized)
411   Завершает вызов без значения
414 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_InitializeBindings)
416 Вызывает check(NumberOfSourceWithTickBinding == 0)
418 Цикл — for (int32 SourceIndex = 0; SourceIndex < Sources.Num(); ++SourceIndex)
420   Вызывает InitializeSourceBindings(FMVVMView_SourceKey(SourceIndex), false)
423 Вызывает InitializeSourceBindingsCommon()
425 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
426 Вызывает check(ClassExtensions.Num() == Extensions.Num())
427 Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
429   Вызывает ClassExtensions[Index]->OnBindingsInitialized(GetUserWidget(), this, Extensions[Index])
```

<a id="sym-693961"></a>

## UMVVMView::InitializeSourceBindingsCommon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 434 · function

```
void UMVVMView::InitializeSourceBindingsCommon()
```

AST · строки 434–450

```
436 Вызывает ensure(bHasDefaultTickBinding == false)
438 Если (ValidSources != 0)
440   Объявляет — static IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode"));
441   Записывает в bHasDefaultTickBinding значение ensure(CVarDefaultExecutionMode) ? (EMVVMExecutionMode)CVarDefaultExecutionMode->GetInt() == EMVVMExecutionMode::Tick : false
444 Если (NumberOfSourceWithTickBinding == 0 && bHasDefaultTickBinding)
446   Вызывает GEngine->GetEngineSubsystem<UMVVMBindingSubsystem>()->AddViewWithTickBinding(this)
449 Записывает в bBindingsInitialized значение true
```

<a id="sym-693962"></a>

## UMVVMView::UninitializeBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 453 · function

```
void UMVVMView::UninitializeBindings()
```

AST · строки 453–491

```
455 Если (!bBindingsInitialized)
457   Завершает вызов без значения
460 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_UninitializeBindings)
462 Записывает в bBindingsInitialized значение false
464 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
465 Вызывает check(ClassExtensions.Num() == Extensions.Num())
466 Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
468   Вызывает ClassExtensions[Index]->OnBindingsUninitialized(GetUserWidget(), this, Extensions[Index])
471 Объявляет — const TArrayView<const FMVVMViewClass_Source> ClassSources = GeneratedViewClass->GetSources();
472 Цикл — for (int32 SourceIndex = 0; SourceIndex < ClassSources.Num(); ++SourceIndex)
474   Объявляет — const FMVVMViewClass_Source& ClassSource = ClassSources[SourceIndex];
475   Объявляет — FMVVMView_Source& ViewSource = Sources[SourceIndex];
476   Вызывает UninitializeSourceBindings(FMVVMViewClass_SourceKey(SourceIndex), ClassSource, ViewSource)
480 Объявляет — UMVVMBindingSubsystem* BindingSubsystem = GEngine->GetEngineSubsystem<UMVVMBindingSubsystem>();
481 Если (BindingSubsystem)
483   Вызывает BindingSubsystem->RemoveDelayedBindings(this)
485   Если (NumberOfSourceWithTickBinding == 0 && bHasDefaultTickBinding)
487     Вызывает BindingSubsystem->RemoveViewWithTickBinding(this)
490 Записывает в bHasDefaultTickBinding значение false
```

<a id="sym-693963"></a>

## UMVVMView::InitializeSourceBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 494 · function

```
void UMVVMView::InitializeSourceBindings(FMVVMView_SourceKey SourceKey,bool bRunAllBindings)
```

AST · строки 494–588

```
496 Объявляет — FMVVMView_Source& ViewSource = Sources[SourceKey.GetIndex()];
497 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ViewSource.ClassKey);
499 Объявляет — const bool bIsPointerValid = ViewSource.Source != nullptr;
500 Объявляет — const bool bIsBitfieldValid = (ViewSource.ClassKey.GetBit() & ValidSources) != 0;
501 Вызывает ensureMsgf(bIsPointerValid == bIsBitfieldValid, TEXT("The source %s should be valid."), *ClassSource.GetName().ToString())
502 Если (bIsPointerValid)
505   Если (ClassSource.GetFieldIds().Num() > 0)
507     Объявляет — TScriptInterface<INotifyFieldValueChanged> NotifyFieldValueChanged = ViewSource.Source->Implements<UNotifyFieldValueChanged>() ? TScriptInterface<INotifyFieldValueChanged>(ViewSource.Source) : TScriptInterface<INotifyFieldValueChanged>();
508     Если (NotifyFieldValueChanged.GetInterface() != nullptr)
510       Объявляет — int32 HandleIndex = 0;
511       Перебор — for (const FMVVMViewClass_FieldId& FieldId : ClassSource.GetFieldIds())
513         Если (ensureMsgf(FieldId.IsValid(), TEXT("Invalid field. It failed somewhere in the compiler.")))
515           Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FDelegate Delegate = UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateUObject(this, &UMVVMView::HandledLibraryBindingValueChanged, SourceKey);
516           Объявляет — FDelegateHandle Handle = NotifyFieldValueChanged->AddFieldValueChangedDelegate(FieldId.GetFieldId(), MoveTemp(Delegate));
517           Вызывает ensure(Handle.IsValid())
518           Вызывает RegisteredBindings.Add( { SourceKey.GetIndex(), HandleIndex }, Handle)
519           Операция — ++ViewSource.RegisteredCount
521         Операция — ++HandleIndex
527   Если (bRunAllBindings)
530     Объявляет — TArray<FMVVMViewClass_BindingKey, TInlineAllocator<8>> ExecutedBindings;
531     Перебор — for (const FMVVMViewClass_SourceBinding& SourceBinding : ClassSource.GetBindings())
533       Если (!ExecutedBindings.Contains(SourceBinding.GetBindingKey()))
535         Вызывает ExecutedBindings.Add(SourceBinding.GetBindingKey())
536         Объявляет — const FMVVMViewClass_Binding& ClassBinding = GeneratedViewClass->GetBinding(SourceBinding.GetBindingKey());
537         Вызывает ExecuteBindingImmediately(ClassBinding, SourceBinding.GetBindingKey())
541     Объявляет — TArray<FMVVMViewClass_ConditionKey, TInlineAllocator<8>> ExecutedConditions;
542     Перебор — for (const FMVVMViewClass_SourceCondition& SourceCondition : ClassSource.GetConditions())
544       Если (!ExecutedConditions.Contains(SourceCondition.GetConditionKey()))
546         Вызывает ExecutedConditions.Add(SourceCondition.GetConditionKey())
547         Объявляет — const FMVVMViewClass_Condition& ClassCondition = GeneratedViewClass->GetCondition(SourceCondition.GetConditionKey());
548         Вызывает ExecuteConditionInternal(SourceCondition)
553   Иначе
555     Перебор — for (const FMVVMViewClass_SourceBinding& SourceBinding : ClassSource.GetBindings())
557       Если (SourceBinding.ExecuteAtInitialization())
559         Объявляет — const FMVVMViewClass_Binding& ClassBinding = GeneratedViewClass->GetBinding(SourceBinding.GetBindingKey());
560         Вызывает ExecuteBindingImmediately(ClassBinding, SourceBinding.GetBindingKey())
564     Перебор — for (const FMVVMViewClass_SourceCondition& SourceCondition : ClassSource.GetConditions())
566       Объявляет — const FMVVMViewClass_Condition& ClassCondition = GeneratedViewClass->GetCondition(SourceCondition.GetConditionKey());
567       Вызывает ExecuteConditionInternal(SourceCondition)
571   Если (ClassSource.HasTickBindings())
573     Операция — ++NumberOfSourceWithTickBinding
574     Если (NumberOfSourceWithTickBinding == 1 && !bHasDefaultTickBinding)
576       Вызывает GEngine->GetEngineSubsystem<UMVVMBindingSubsystem>()->AddViewWithTickBinding(this)
580 Иначе
580   Если (!ClassSource.IsOptional())
582     Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
583     Вызывает Log.Error(FText::Format(LOCTEXT("InitializeBindingFailInvalidSource", "The source '{0}' is invalid and could not initialize the bindings.") , FText::FromName(ClassSource.GetName()) ))
587 Записывает в ViewSource.bBindingsInitialized значение true
```

<a id="sym-693964"></a>

## UMVVMView::UninitializeSourceBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 591 · function

```
void UMVVMView::UninitializeSourceBindings(FMVVMViewClass_SourceKey SourceKey,const FMVVMViewClass_Source & ClassSource,FMVVMView_Source & ViewSource)
```

AST · строки 591–643

```
593 Объявляет — bool bResult = false;
596 Если (ViewSource.bBindingsInitialized && ViewSource.RegisteredCount > 0)
598   Если (ViewSource.Source)
600     Объявляет — TScriptInterface<INotifyFieldValueChanged> SourceAsInterface = ViewSource.Source;
601     Вызывает checkf(SourceAsInterface.GetInterface(), TEXT("It was added as a INotifyFieldValueChanged. It should still be."))
603     Объявляет — int32 HandleIndex = 0;
604     Объявляет — int32 HandlesRemoved = 0;
605     Перебор — for (const FMVVMViewClass_FieldId& FieldId : ClassSource.GetFieldIds())
607       Если (FieldId.IsValid())
609         Объявляет — FDelegateHandle Handle;
610         Вызывает ensure(RegisteredBindings.RemoveAndCopyValue({ SourceKey.GetIndex(), HandleIndex }, Handle))
611         Вызывает ensure(SourceAsInterface->RemoveFieldValueChangedDelegate(FieldId.GetFieldId(), Handle))
612         Операция — ++HandlesRemoved
615       Операция — ++HandleIndex
617     Вызывает ensure(HandlesRemoved == ViewSource.RegisteredCount)
618     Записывает в ViewSource.RegisteredCount значение 0
620   Иначе
622     Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
623     Вызывает Log.Error(FText::Format(LOCTEXT("UninitializeBindingFailInvalidSource", "The source '{0}' is invalid and could not uninitialize the bindings.") , FText::FromName(ClassSource.GetName()) ))
628   Если (ClassSource.HasTickBindings())
630     Операция — --NumberOfSourceWithTickBinding
631     Вызывает check(NumberOfSourceWithTickBinding >= 0)
632     Если (NumberOfSourceWithTickBinding == 0 && !bHasDefaultTickBinding)
634       Если (UMVVMBindingSubsystem* BindingSubsystem = GEngine->GetEngineSubsystem<UMVVMBindingSubsystem>())
636         Вызывает BindingSubsystem->RemoveViewWithTickBinding(this)
642 Записывает в ViewSource.bBindingsInitialized значение false
```

<a id="sym-693965"></a>

## UMVVMView::ExecuteBindingImmediately

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 646 · function

```
void UMVVMView::ExecuteBindingImmediately(const FMVVMViewClass_Binding & ClassBinding,FMVVMViewClass_BindingKey KeyForLog) const
```

AST с фрагментами · строки 646–716

```
648 Вызывает check(GeneratedViewClass)
649 Объявляет — check(GetUserWidget())
650 Если ((ClassBinding.GetSources() & ValidSources) == ClassBinding.GetSources())
654   Объявляет — FMVVMCompiledBindingLibrary::EConversionFunctionType FunctionType = ClassBinding.GetBinding().HasComplexConversionFunction() ? FMVVMCompiledBindingLibrary::EConversionFunctionType::Complex : FMVVMCompiledBindingLibrary::EConversionFunctionType::Simple;
655   Объявляет — TValueOrError<void, FMVVMCompiledBindingLibrary::EExecutionFailingReason> ExecutionResult = GeneratedViewClass->GetBindingLibrary().Execute(GetUserWidget(), ClassBinding.GetBinding(), FunctionType);
657   Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
658     Если (ExecutionResult.HasError())
660       Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
661       Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteBindingFailGeneric", "The binding '{0}' was not executed. {1}.") , FText::FromString(ClassBinding.ToString(GeneratedViewClass, FMVVMViewClass_Binding::FToStringArgs::Short())) , FMVVMCompiledBindingLibrary::LexToText(ExecutionResult.GetError()) ))
666       Вызывает UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(this, KeyForLog, ExecutionResult.GetError())
668     Иначе
670       Если (bLogBinding)
672         Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
673         Вызывает Log.Info(FText::Format(LOCTEXT("ExecuteBindingGeneric", "Execute binding '{0}'.") , FText::FromString(ClassBinding.ToString(GeneratedViewClass, FMVVMViewClass_Binding::FToStringArgs::All())) ))
677       Вызывает UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(this, KeyForLog)
679     Ветка препроцессора — #else
680       Если (ExecutionResult.HasError())
682         Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
683         Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteBindingFailGeneric", "The binding '{0}' was not executed. {1}.") , FText::AsNumber(KeyForLog.GetIndex()) , FMVVMCompiledBindingLibrary::LexToText(ExecutionResult.GetError()) ))
688       Иначе
688         Если (bLogBinding)
690           Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
691           Вызывает Log.Info(FText::Format(LOCTEXT("ExecuteBindingGeneric", "Execute binding '{0}'.") , FText::AsNumber(KeyForLog.GetIndex()) ))
697 Иначе
699   Объявляет — const uint64 MissingSources = ClassBinding.GetSources() & (~ValidSources);
700   Если ((MissingSources & GeneratedViewClass->GetOptionalSources()) != MissingSources)
702     Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
703       Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
704       Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteBindingFailInvalidSource", "The binding '{0}' was not executed. There are invalid sources.") , FText::FromString(ClassBinding.ToString(GeneratedViewClass, FMVVMViewClass_Binding::FToStringArgs::Short())) ))
707       Вызывает UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(this, KeyForLog, FMVVMCompiledBindingLibrary::EExecutionFailingReason::InvalidSource)
708       Ветка препроцессора — #else
709         Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
710         Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteBindingFailInvalidSource", "The binding '{0}' was not executed. There are invalid sources.") , FText::AsNumber(KeyForLog.GetIndex()) ))
```

<a id="sym-693966"></a>

## UMVVMView::EvaluateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 719 · function

```
bool UMVVMView::EvaluateSource(FMVVMViewClass_SourceKey SourceKey)
```

AST · строки 719–740

```
721 Если (!SourceKey.IsValid())
723   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
724   Вызывает Log.Error(FText::Format(LOCTEXT("ReevaluateDynamicSourceViewModelNameNotFound", "Internal error. The dynamic source {0} cound not be found."), FText::AsNumber(SourceKey.GetIndex())))
725   Возвращает false
728 Объявляет — UUserWidget* UserWidget = GetUserWidget();
729 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(SourceKey);
730 Объявляет — UObject* NewSource = ClassSource.GetOrCreateInstance(GeneratedViewClass, this, UserWidget);
731 Вызывает ensureMsgf((NewSource == nullptr || NewSource->GetClass()->ImplementsInterface(UNotifyFieldValueChanged::StaticClass())), TEXT("The source has implement the interface. It should be check at compile time."))
732 Объявляет — bool bResult = SetSourceInternal(SourceKey, NewSource, true);
733 Если (!bResult)
735   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
736   Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteBindingFailEvaluate", "The evaluate source '{0}' fail execution.") , FText::FromName(ClassSource.GetName())))
739 Возвращает bResult
```

<a id="sym-693967"></a>

## UMVVMView::HandledLibraryBindingValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 743 · function

```
void UMVVMView::HandledLibraryBindingValueChanged(UObject * InSource,UE::FieldNotification::FFieldId InFieldId,FMVVMView_SourceKey ViewSourceKey)
```

AST · строки 743–795

```
745 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_ExecuteBinding_ValueChanged)
747 Вызывает check(InSource)
748 Вызывает check(InFieldId.IsValid())
749 Вызывает check(ViewSourceKey.IsValid())
751 Если (ensure(GeneratedViewClass) && ensure(Sources.IsValidIndex(ViewSourceKey.GetIndex())))
753   Объявляет — const FMVVMView_Source& ViewSource = Sources[ViewSourceKey.GetIndex()];
754   Если (!ViewSource.bBindingsInitialized || !ViewSource.bSourceInitialized)
757     Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
758     Вызывает Log.Warning(FText::Format(LOCTEXT("ExecuteBindingFailWhileInitializing", "The Field '{0}' could not execute the bindings while initializing."), FText::FromName(InFieldId.GetName())))
759     Завершает вызов без значения
762   Объявляет — const FMVVMViewClass_SourceKey ClassSourceKey = ViewSource.ClassKey;
763   Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ClassSourceKey);
766   Если (ClassSource.HasEvaluateBindings())
768     Перебор — for (const FMVVMViewClass_EvaluateSource& ClassEvaluate : GeneratedViewClass->GetEvaluateSources())
770       Если (ClassEvaluate.GetParentSource() == ClassSourceKey && ClassEvaluate.GetFieldId().GetFieldName() == InFieldId.GetName())
772         Вызывает EvaluateSource(ClassEvaluate.GetSource())
778   Перебор — for (const FMVVMViewClass_SourceBinding& SourceBinding : ClassSource.GetBindings())
780     Если (SourceBinding.GetFieldId().GetFieldName() == InFieldId.GetName())
782       Вызывает ExecuteBindingInternal(SourceBinding)
787   Перебор — for (const FMVVMViewClass_SourceCondition& SourceCondition : ClassSource.GetConditions())
789     Если (SourceCondition.GetFieldId().GetFieldName() == InFieldId.GetName())
791       Вызывает ExecuteConditionInternal(SourceCondition)
```

<a id="sym-693968"></a>

## UMVVMView::ExecuteConditionInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 797 · function

```
void UMVVMView::ExecuteConditionInternal(const FMVVMViewClass_SourceCondition & SourceCondition) const
```

AST · строки 797–805

```
799 Объявляет — const FMVVMViewClass_Condition& ClassCondition = GeneratedViewClass->GetCondition(SourceCondition.GetConditionKey());
801 Объявляет — UUserWidget* UserWidget = GetUserWidget();
802 Объявляет — UFunction* FunctionToBind = UserWidget->GetClass()->FindFunctionByName(ClassCondition.GetUserWidgetFunctionName());
804 Вызывает UE::MVVM::BindingHelper::ExecuteFunction_NoReturnValue(FunctionToBind, UserWidget)
```

<a id="sym-693969"></a>

## UMVVMView::ExecuteBindingInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 808 · function

```
void UMVVMView::ExecuteBindingInternal(const FMVVMViewClass_SourceBinding & SourceBinding) const
```

AST · строки 808–841

```
810 Объявляет — const FMVVMViewClass_Binding& ClassBinding = GeneratedViewClass->GetBinding(SourceBinding.GetBindingKey());
811 Если (ensure(ClassBinding.IsOneWay()))
813   Объявляет — const EMVVMExecutionMode ExecutionMode = ClassBinding.GetExecuteMode();
814   Если (ExecutionMode == EMVVMExecutionMode::Immediate)
817     Объявляет — const UMVVMView* Self = this;
818     Если (UE::MVVM::Private::RecursiveDetector.FindByPredicate([Self, InCompiledBindingIndex = SourceBinding.GetBindingKey()](const UE::MVVM::Private::FRecursiveDetctionElement& Element) { return Element.Get<0>() == Self && Element.Get<1>() == InCompiledBindingIndex; }) != nullptr)
823       Вызывает ensureAlwaysMsgf(false, TEXT("Recursive binding detected"))
825       Объявляет — UE::MVVM::FMessageLog Log(Self->GetUserWidget());
826       Вызывает Log.Warning(LOCTEXT("RecursionDetected", "A recursive binding was detected (ie. A->B->C->A->B->C) at runtime."))
827       Завершает вызов без значения
831     Вызывает UE::MVVM::Private::RecursiveDetector.Emplace(this, SourceBinding.GetBindingKey())
832     Вызывает ExecuteBindingImmediately(ClassBinding, SourceBinding.GetBindingKey())
833     Вызывает UE::MVVM::Private::RecursiveDetector.Pop()
836   Иначе
836     Если (ExecutionMode == EMVVMExecutionMode::Delayed)
838       Вызывает GEngine->GetEngineSubsystem<UMVVMBindingSubsystem>()->AddDelayedBinding(this, SourceBinding.GetBindingKey())
```

<a id="sym-693970"></a>

## UMVVMView::ExecuteBindingInternal::__anon9a12a23d0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 819 · function

```
UMVVMView::ExecuteBindingInternal::__anon9a12a23d0202(const UE::MVVM::Private::FRecursiveDetctionElement& Element)
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — [Self, InCompiledBindingIndex = SourceBinding.GetBindingKey()]
820 Возвращает Element.Get<0>() == Self && Element.Get<1>() == InCompiledBindingIndex
```

<a id="sym-693971"></a>

## UMVVMView::ExecuteDelayedBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 844 · function

```
void UMVVMView::ExecuteDelayedBinding(const FMVVMViewClass_BindingKey & DelayedBinding) const
```

AST · строки 844–875

```
846 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_ExecuteBinding_Delayed)
848 Если (ensure(GeneratedViewClass) && bBindingsInitialized)
850   Вызывает ensure(bSourcesInitialized)
851   Если (ensure(GeneratedViewClass->GetBindings().IsValidIndex(DelayedBinding.GetIndex())))
854     Объявляет — const UMVVMView* Self = this;
855     Если (UE::MVVM::Private::RecursiveDetector.FindByPredicate([Self, InCompiledBindingIndex = DelayedBinding](const UE::MVVM::Private::FRecursiveDetctionElement& Element) { return Element.Get<0>() == Self && Element.Get<1>() == InCompiledBindingIndex; }) != nullptr)
860       Вызывает ensureAlwaysMsgf(false, TEXT("Recursive binding detected"))
862       Объявляет — UE::MVVM::FMessageLog Log(Self->GetUserWidget());
863       Вызывает Log.Warning(LOCTEXT("RecursionDetected", "A recursive binding was detected (ie. A->B->C->A->B->C) at runtime."))
864       Завершает вызов без значения
868     Вызывает UE::MVVM::Private::RecursiveDetector.Emplace(this, DelayedBinding)
869     Объявляет — const FMVVMViewClass_Binding& ClassBinding = GeneratedViewClass->GetBinding(DelayedBinding);
870     Вызывает ExecuteBindingImmediately(ClassBinding, DelayedBinding)
871     Вызывает UE::MVVM::Private::RecursiveDetector.Pop()
```

<a id="sym-693972"></a>

## UMVVMView::ExecuteDelayedBinding::__anon9a12a23d0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 856 · function

```
UMVVMView::ExecuteDelayedBinding::__anon9a12a23d0302(const UE::MVVM::Private::FRecursiveDetctionElement& Element)
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — [Self, InCompiledBindingIndex = DelayedBinding]
857 Возвращает Element.Get<0>() == Self && Element.Get<1>() == InCompiledBindingIndex
```

<a id="sym-693973"></a>

## UMVVMView::ExecuteTickBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 878 · function

```
void UMVVMView::ExecuteTickBindings() const
```

AST · строки 878–902

```
880 Если (ensure(GeneratedViewClass))
882   Вызывает ensure(NumberOfSourceWithTickBinding > 0 || bHasDefaultTickBinding)
884   Объявляет — bool bAtLeastOneBindingWasExecuted = false;
885   Объявляет — const TArrayView<const FMVVMViewClass_Binding> ClassBindings = GeneratedViewClass->GetBindings();
886   Цикл — for (int32 BindingIndex = 0; BindingIndex < ClassBindings.Num(); ++BindingIndex)
888     Объявляет — const FMVVMViewClass_Binding& ClassBinding = ClassBindings[BindingIndex];
889     Объявляет — const EMVVMExecutionMode ExecutionMode = ClassBinding.GetExecuteMode();
890     Если (ExecutionMode == EMVVMExecutionMode::Tick)
892       Вызывает ExecuteBindingImmediately(ClassBinding, FMVVMViewClass_BindingKey(BindingIndex))
893       Записывает в bAtLeastOneBindingWasExecuted значение true
897   Если (!bAtLeastOneBindingWasExecuted)
899     Вызывает ensureMsgf(false, TEXT("No tick binding was found but the flags was true."))
```

<a id="sym-693974"></a>

## UMVVMView::GetViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 905 · function

```
TScriptInterface<INotifyFieldValueChanged> UMVVMView::GetViewModel(FName ViewModelName) const
```

AST · строки 905–912

```
907 Объявляет — int32 FoundIndex = GeneratedViewClass->GetSources().IndexOfByPredicate([ViewModelName](const FMVVMViewClass_Source& Other) { return Other.GetName() == ViewModelName && Other.IsViewModel(); });
911 Возвращает Sources.IsValidIndex(FoundIndex) ? Sources[FoundIndex].Source : nullptr
```

<a id="sym-693975"></a>

## UMVVMView::GetViewModel::__anon9a12a23d0402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 908 · function

```
UMVVMView::GetViewModel::__anon9a12a23d0402(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [ViewModelName]
909 Возвращает Other.GetName() == ViewModelName && Other.IsViewModel()
```

<a id="sym-693976"></a>

## UMVVMView::SetViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 915 · function

```
bool UMVVMView::SetViewModel(FName ViewModelName,TScriptInterface<INotifyFieldValueChanged> NewValue)
```

AST · строки 915–943

```
917 Если (ViewModelName.IsNone())
919   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
920   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidName", "The viewmodel name is empty."))
921   Возвращает false
924 Если (GeneratedViewClass == nullptr)
926   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
927   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidClass", "The view is not constructed."))
928   Возвращает false
931 Объявляет — const int32 ClassSourceIndex = GeneratedViewClass->GetSources().IndexOfByPredicate([ViewModelName](const FMVVMViewClass_Source& Other) { return Other.GetName() == ViewModelName; });
936 Если (ClassSourceIndex == INDEX_NONE)
938   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
939   Вызывает Log.Error(LOCTEXT("SetViewModelViewModelNameNotFound", "The viewmodel name could not be found."))
940   Возвращает false
942 Возвращает SetSourceInternal(FMVVMViewClass_SourceKey(ClassSourceIndex), NewValue, false)
```

<a id="sym-693977"></a>

## UMVVMView::SetViewModel::__anon9a12a23d0502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 932 · function

```
UMVVMView::SetViewModel::__anon9a12a23d0502(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 932–934

```
931 Захват лямбды — [ViewModelName]
933 Возвращает Other.GetName() == ViewModelName
```

<a id="sym-693978"></a>

## UMVVMView::SetViewModelByClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 946 · function

```
bool UMVVMView::SetViewModelByClass(TScriptInterface<INotifyFieldValueChanged> NewValue)
```

AST · строки 946–990

```
948 Если (!NewValue.GetObject())
950   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
951   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidObject", "The new viewmodel is null."))
952   Возвращает false
955 Если (GeneratedViewClass == nullptr)
957   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
958   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidGeneratedViewClass", "The view is not initialized."))
959   Возвращает false
962 Объявляет — int32 FoundSourceIndex = INDEX_NONE;
963 Объявляет — int32 SourceIndex = 0;
964 Перебор — for (const FMVVMViewClass_Source& ClassSource : GeneratedViewClass->GetSources())
966   Если (NewValue.GetObject()->GetClass()->IsChildOf(ClassSource.GetSourceClass()))
968     Если (FoundSourceIndex == INDEX_NONE)
970       Записывает в FoundSourceIndex значение SourceIndex
972     Иначе
974       Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
975       Вызывает Log.Error(FText::Format(LOCTEXT("SetViewModelViewModelNotUnique", "More than one viewmodel match the type of the passed instance. Make sure there exists only one viewmodel of type {0} in the widget blueprint, or try SetViewModel by name."), FText::FromName(NewValue.GetObject()->GetClass()->GetFName())))
976       Возвращает false
979   Операция — ++SourceIndex
982 Если (FoundSourceIndex == INDEX_NONE)
984   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
985   Вызывает Log.Error(LOCTEXT("SetViewModelViewModelNotFound", "A created viewmodel matching the class of the passed instance could not be found."))
986   Возвращает false
989 Возвращает SetSourceInternal(FMVVMViewClass_SourceKey(FoundSourceIndex), NewValue, false)
```

<a id="sym-693979"></a>

## UMVVMView::SetSourceInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 993 · function

```
bool UMVVMView::SetSourceInternal(FMVVMViewClass_SourceKey ClassSourceKey,TScriptInterface<INotifyFieldValueChanged> NewValue,bool bForDynamicSource)
```

AST · строки 993–1091

```
995 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_SetSource)
997 Вызывает check(Sources.IsValidIndex(ClassSourceKey.GetIndex()))
998 Объявляет — FMVVMView_SourceKey ViewSourceKey = FMVVMView_SourceKey(ClassSourceKey.GetIndex());
1000 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ClassSourceKey);
1001 Объявляет — FMVVMView_Source& ViewSource = Sources[ViewSourceKey.GetIndex()];
1003 Если (bForDynamicSource && !ClassSource.CanBeEvaluated())
1005   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1006   Вызывает Log.Error(FText::Format(LOCTEXT("SetViewModelCannotBeEvalaute", "The new viewmodel {0} cannot be evaluated again."), FText::FromName(ClassSource.GetName())))
1007   Возвращает false
1009 Иначе
1009   Если (!bForDynamicSource && !ClassSource.CanBeSet())
1011     Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1012     Вызывает Log.Error(FText::Format(LOCTEXT("SetViewModelCannotBeSet", "The new viewmodel {0} cannot be set."), FText::FromName(ClassSource.GetName())))
1013     Возвращает false
1016 Если (NewValue.GetObject() && !NewValue.GetObject()->GetClass()->IsChildOf(ClassSource.GetSourceClass()))
1019   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1020   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidValueType", "The new viewmodel is not of the expected type."))
1021   Вызывает UE_LOGF(LogMVVM, Error, "The viewmodel name '%ls' is invalid for the view '%ls'", *ClassSource.GetName().ToString(), *GetFullName())
1022   Возвращает false
1025 Объявляет — UObject* PreviousValue = ViewSource.Source;
1028 Объявляет — const bool bIsValid = PreviousValue != nullptr;
1029 Объявляет — const bool bIsBitfieldValid = (ClassSourceKey.GetBit() & ValidSources) != 0;
1030 Вызывает ensureMsgf(bIsValid == bIsBitfieldValid, TEXT("The source %s should be valid."), *ClassSource.GetName().ToString())
1033 Если (PreviousValue != NewValue.GetObject())
1035   Объявляет — bool bPreviousBindingsInitialized = ViewSource.bBindingsInitialized;
1036   Объявляет — bool bPreviousSourceInitialized = ViewSource.bSourceInitialized;
1038   Если (ViewSource.bBindingsInitialized)
1043     Если (ViewSource.Source != nullptr)
1045       Вызывает UninitializeSourceBindings(ClassSourceKey, ClassSource, ViewSource)
1047     Вызывает GEngine->GetEngineSubsystem<UMVVMBindingSubsystem>()->RemoveDelayedBindings(this, ClassSourceKey)
1049   Вызывает UninitializeSource(ViewSourceKey)
1051   Вызывает InitializeSourceInternal(NewValue.GetObject(), ClassSourceKey, ClassSource, ViewSource)
1052   Записывает в ViewSource.bSetManually значение !bForDynamicSource
1053   Записывает в ViewSource.bSourceInitialized значение bPreviousSourceInitialized
1056   Если (bEventsInitialized)
1058     Вызывает ReinitializeEvents(ClassSourceKey, PreviousValue, NewValue.GetObject())
1061   Если (bPreviousBindingsInitialized)
1064     Если (ClassSource.HasEvaluateBindings())
1066       Перебор — for (const FMVVMViewClass_EvaluateSource& ClassEvaluate : GeneratedViewClass->GetEvaluateSources())
1068         Если (ClassEvaluate.GetParentSource() == ClassSourceKey)
1070           Вызывает EvaluateSource(ClassEvaluate.GetSource())
1078     Вызывает InitializeSourceBindings(ViewSourceKey, true)
1081   Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
1082     Вызывает UE::MVVM::FDebugging::BroadcastViewSourceValueChanged(this, ClassSourceKey, ViewSourceKey)
1085 Иначе
1085   Если (ClassSource.AlwaysExecuteBindingsOnSetSource() && ViewSource.bBindingsInitialized)
1087     Вызывает ExecuteViewModelBindingsInternal(ClassSourceKey)
1090 Возвращает true
```

<a id="sym-693980"></a>

## UMVVMView::ExecuteViewModelBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1094 · function

```
bool UMVVMView::ExecuteViewModelBindings(FName ViewModelName)
```

AST · строки 1094–1124

```
1096 Если (ViewModelName.IsNone())
1098   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1099   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidName", "The viewmodel name is empty."))
1100   Возвращает false
1103 Если (GeneratedViewClass == nullptr)
1105   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1106   Вызывает Log.Error(LOCTEXT("SetViewModelInvalidClass", "The view is not constructed."))
1107   Возвращает false
1110 Объявляет — const int32 ClassSourceIndex = GeneratedViewClass->GetSources().IndexOfByPredicate([ViewModelName](const FMVVMViewClass_Source& Other) { return Other.GetName() == ViewModelName; });
1115 Если (ClassSourceIndex == INDEX_NONE)
1117   Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1118   Вызывает Log.Error(LOCTEXT("SetViewModelViewModelNameNotFound", "The viewmodel name could not be found."))
1119   Возвращает false
1122 Вызывает ExecuteViewModelBindingsInternal(FMVVMViewClass_SourceKey(ClassSourceIndex))
1123 Возвращает true
```

<a id="sym-693981"></a>

## UMVVMView::ExecuteViewModelBindings::__anon9a12a23d0602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1111 · function

```
UMVVMView::ExecuteViewModelBindings::__anon9a12a23d0602(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 1111–1113

```
1110 Захват лямбды — [ViewModelName]
1112 Возвращает Other.GetName() == ViewModelName
```

<a id="sym-693982"></a>

## UMVVMView::ExecuteViewModelBindingsInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1127 · function

```
void UMVVMView::ExecuteViewModelBindingsInternal(FMVVMViewClass_SourceKey ClassSourceKey)
```

AST · строки 1127–1155

```
1129 Вызывает SCOPE_CYCLE_COUNTER(STAT_UMG_Viewmodel_ExecuteViewModel)
1131 Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ClassSourceKey);
1134 Если (ClassSource.HasEvaluateBindings())
1136   Перебор — for (const FMVVMViewClass_EvaluateSource& ClassEvaluate : GeneratedViewClass->GetEvaluateSources())
1138     Если (ClassEvaluate.GetParentSource() == ClassSourceKey)
1140       Вызывает EvaluateSource(ClassEvaluate.GetSource())
1146 Перебор — for (const FMVVMViewClass_SourceBinding& SourceBinding : ClassSource.GetBindings())
1148   Вызывает ExecuteBindingInternal(SourceBinding)
1151 Перебор — for (const FMVVMViewClass_SourceCondition& SourceCondition : ClassSource.GetConditions())
1153   Вызывает ExecuteConditionInternal(SourceCondition)
```

<a id="sym-693983"></a>

## UMVVMView::HandleViewModelCollectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1158 · function

```
void UMVVMView::HandleViewModelCollectionChanged()
```

AST · строки 1158–1178

```
1160 Если (ensure(GeneratedViewClass))
1162   Объявляет — const int32 NumberOfSources = GeneratedViewClass->GetSources().Num();
1163   Цикл — for (int32 Index = 0; Index < NumberOfSources; ++Index)
1165     Объявляет — FMVVMView_SourceKey SourceKey(Index);
1166     Объявляет — FMVVMView_Source& ViewSource = Sources[SourceKey.GetIndex()];
1167     Объявляет — const FMVVMViewClass_Source& ClassSource = GeneratedViewClass->GetSource(ViewSource.ClassKey);
1168     Если (ViewSource.bSourceInitialized && !ViewSource.bSetManually && ClassSource.RequireGlobalViewModelCollectionUpdate())
1170       Объявляет — TScriptInterface<INotifyFieldValueChanged> NewValue = ClassSource.GetGlobalCollectionViewModel(GetUserWidget());
1171       Если (NewValue.GetObject() != ViewSource.Source)
1173         Вызывает SetSourceInternal(ViewSource.ClassKey, NewValue, true)
```

<a id="sym-693984"></a>

## UMVVMView::InitializeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1181 · function

```
void UMVVMView::InitializeEvents()
```

AST · строки 1181–1210

```
1183 Если (bEventsInitialized)
1185   Завершает вызов без значения
1188 Объявляет — UUserWidget* UserWidget = GetUserWidget();
1189 Вызывает check(UserWidget)
1190 Вызывает check(GeneratedViewClass)
1192 Объявляет — const TArrayView<const FMVVMViewClass_Event>& ClassEvents = GeneratedViewClass->GetEvents();
1194 Вызывает ensure(BoundEvents.IsEmpty())
1195 Вызывает BoundEvents.Reset(ClassEvents.Num())
1196 Цикл — for (int32 Index = 0; Index < ClassEvents.Num(); ++Index)
1198   Объявляет — const FMVVMViewClass_Event& ClassEvent = ClassEvents[Index];
1199   Вызывает BindEvent(ClassEvent, FMVVMViewClass_EventKey(Index))
1202 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
1203 Вызывает check(ClassExtensions.Num() == Extensions.Num())
1204 Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
1206   Вызывает ClassExtensions[Index]->OnEventsInitialized(GetUserWidget(), this, Extensions[Index])
1209 Записывает в bEventsInitialized значение true
```

<a id="sym-693985"></a>

## UMVVMView::UninitializeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1213 · function

```
void UMVVMView::UninitializeEvents()
```

AST · строки 1213–1235

```
1215 Если (!bEventsInitialized)
1217   Завершает вызов без значения
1220 Вызывает check(GeneratedViewClass)
1222 Записывает в bEventsInitialized значение false
1224 Объявляет — const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> ClassExtensions = GeneratedViewClass->GetViewClassExtensions();
1225 Вызывает check(ClassExtensions.Num() == Extensions.Num())
1226 Цикл — for (int32 Index = 0; Index < ClassExtensions.Num(); ++Index)
1228   Вызывает ClassExtensions[Index]->OnEventsUninitialized(GetUserWidget(), this, Extensions[Index])
1231 Цикл — for (int32 Index = BoundEvents.Num() - 1; Index >= 0; --Index)
1233   Вызывает UnbindEvent(Index)
```

<a id="sym-693986"></a>

## UMVVMView::BindEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1238 · function

```
void UMVVMView::BindEvent(const FMVVMViewClass_Event & ClassEvent,FMVVMViewClass_EventKey KeyForLog)
```

AST с фрагментами · строки 1238–1308

```
1240 Объявляет — UUserWidget* UserWidget = GetUserWidget();
1241 Вызывает check(UserWidget)
1243 Объявляет — auto LogMessage = [Self=this, UserWidget, &ClassEvent, KeyForLog](const FText& Message) { UE::MVVM::FMessageLog Log(UserWidget); Log.Error(FText::Format(LOCTEXT("EnableLibraryEventFailed_Format", "Widget '{0}' can't register event '{1}'. {2}") , FText::FromString(Self->GetFullName()) #if UE_WITH_MVVM_DEBUGGING , FText::FromString(ClassEvent.ToString(Self->GeneratedViewClass, FMVVMViewClass_Event::FToStringArgs())) #else , FText::AsNumber(KeyForLog.GetIndex()) #endif , Message )); };
1257 Объявляет — const UFunction* FunctionToBind = UserWidget->GetClass()->FindFunctionByName(ClassEvent.GetUserWidgetFunctionName());
1258 Если (FunctionToBind == nullptr)
1260   Вызывает LogMessage(LOCTEXT("EnableLibraryEventFailed_FunctionNotFound", "Function not found"))
1261   Завершает вызов без значения
1264 Объявляет — const FMVVMCompiledBindingLibrary& Library = GeneratedViewClass->GetBindingLibrary();
1265 Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FieldPathResult = Library.EvaluateFieldPath(UserWidget, ClassEvent.GetMulticastDelegatePath());
1266 Если (FieldPathResult.HasError())
1268   Объявляет — bool bIsOptional = ClassEvent.GetSourceKey().IsValid() && (GeneratedViewClass->GetOptionalSources() & ClassEvent.GetSourceKey().GetBit()) != 0;
1269   Если (!bIsOptional)
1273     Вызывает LogMessage(LOCTEXT("EnableLibraryEventFailed_CantEvaluateBindingPath", "The binding path couldn't be evaluated."))
1275   Завершает вызов без значения
1278 Объявляет — UE::MVVM::FFieldContext& FieldContext = FieldPathResult.GetValue();
1279 Если (FieldContext.GetObjectVariant().IsNull() || !FieldContext.GetObjectVariant().IsUObject())
1281   Объявляет — bool bIsOptional = ClassEvent.GetSourceKey().IsValid() && (GeneratedViewClass->GetOptionalSources() & ClassEvent.GetSourceKey().GetBit()) != 0;
1282   Если (!bIsOptional)
1286     Вызывает LogMessage(LOCTEXT("EnableLibraryEventFailed_OwnerInvalid", "The owner is invalid."))
1288   Завершает вызов без значения
1292 Объявляет — FMulticastDelegateProperty* MulticastDelegateProp = FieldContext.GetFieldVariant().IsProperty() ? CastField<FMulticastDelegateProperty>(FieldContext.GetFieldVariant().GetProperty()) : nullptr;
1293 Если (!MulticastDelegateProp)
1295   Вызывает LogMessage(LOCTEXT("EnableLibraryEventFailed_NotAProperty", "The path doesn't point to a multicast delegate property."))
1296   Завершает вызов без значения
1299 Объявляет — UObject* EventObject = FieldContext.GetObjectVariant().GetUObject();
1300 Объявляет — FBoundEvent& Result = BoundEvents.AddDefaulted_GetRef();
1301 Записывает в Result.Object значение EventObject
1302 Записывает в Result.PropertyName значение MulticastDelegateProp->GetFName()
1303 Записывает в Result.EventKey значение KeyForLog
1305 Объявляет — FScriptDelegate Delegate;
1306 Вызывает Delegate.BindUFunction(UserWidget, ClassEvent.GetUserWidgetFunctionName())
1307 Вызывает MulticastDelegateProp->AddDelegate(MoveTemp(Delegate), EventObject)
```

<a id="sym-693987"></a>

## UMVVMView::BindEvent::__anon9a12a23d0702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1244 · function

```
UMVVMView::BindEvent::__anon9a12a23d0702(const FText& Message)
```

Лямбда AST с фрагментами · строки 1244–1255

```
1243 Захват лямбды — [Self=this, UserWidget, &ClassEvent, KeyForLog]
1245 Объявляет — UE::MVVM::FMessageLog Log(UserWidget);
1246 Вызывает Log.Error(FText::Format(LOCTEXT("EnableLibraryEventFailed_Format", "Widget '{0}' can't register event '{1}'. {2}") , FText::FromString(Self->GetFullName()) #if UE_WITH_MVVM_DEBUGGING , FText::FromString(ClassEvent.ToString(Self->GeneratedViewClass, FMVVMViewClass_Event::FToStringArgs())) #else , FText::AsNumber(KeyForLog.GetIndex()) #endif , Message ))
```

<a id="sym-693988"></a>

## UMVVMView::UnbindEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1311 · function

```
void UMVVMView::UnbindEvent(int32 Index)
```

AST · строки 1311–1337

```
1313 Объявляет — const FBoundEvent& BoundEvent = BoundEvents[Index];
1315 Объявляет — UObject* EventObject= BoundEvent.Object.Get();
1316 Если (EventObject == nullptr)
1318   Вызывает BoundEvents.RemoveAtSwap(Index)
1319   Завершает вызов без значения
1322 Объявляет — FMulticastDelegateProperty* MulticastDelegateProp = CastField<FMulticastDelegateProperty>(EventObject->GetClass()->FindPropertyByName(BoundEvent.PropertyName));
1323 Если (!MulticastDelegateProp)
1325   Вызывает BoundEvents.RemoveAtSwap(Index)
1326   Завершает вызов без значения
1329 Объявляет — UUserWidget* UserWidget = GetUserWidget();
1330 Вызывает check(UserWidget)
1332 Объявляет — FScriptDelegate Delegate;
1333 Вызывает Delegate.BindUFunction(UserWidget, GeneratedViewClass->GetEvent(BoundEvent.EventKey).GetUserWidgetFunctionName())
1334 Вызывает MulticastDelegateProp->RemoveDelegate(Delegate, EventObject)
1336 Вызывает BoundEvents.RemoveAtSwap(Index)
```

<a id="sym-693989"></a>

## UMVVMView::ReinitializeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1340 · function

```
void UMVVMView::ReinitializeEvents(FMVVMViewClass_SourceKey SourceKey,UObject * PreviousValue,UObject * NewValue)
```

AST · строки 1340–1364

```
1342 Если (BoundEvents.Num() > 0 && PreviousValue)
1344   Объявляет — FWeakObjectPtr WeakPreviousValue = PreviousValue;
1345   Цикл — for (int32 Index = BoundEvents.Num() - 1; Index >= 0; --Index)
1347     Объявляет — const FBoundEvent& BoundEvent = BoundEvents[Index];
1348     Если (BoundEvent.Object == WeakPreviousValue)
1350       Вызывает UnbindEvent(Index)
1355 Объявляет — const TArrayView<const FMVVMViewClass_Event>& ClassEvents = GeneratedViewClass->GetEvents();
1356 Цикл — for (int32 Index = 0; Index < ClassEvents.Num(); ++Index)
1358   Объявляет — const FMVVMViewClass_Event& ClassEvent = ClassEvents[Index];
1359   Если (ClassEvent.GetSourceKey() == SourceKey)
1361     Вызывает BindEvent(ClassEvent, FMVVMViewClass_EventKey(Index))
```

<a id="sym-693990"></a>

## UMVVMView::AreSourcesValidForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1367 · function

```
bool UMVVMView::AreSourcesValidForEvent(int32 EventKeyIndex) const
```

AST · строки 1367–1396

```
1369 Объявляет — FMVVMViewClass_EventKey EventKey = FMVVMViewClass_EventKey(EventKeyIndex);
1370 Если (GeneratedViewClass)
1372   Объявляет — const FMVVMViewClass_Event& ClassEvent = GeneratedViewClass->GetEvent(EventKey);
1373   Объявляет — uint64 EventSources = ClassEvent.GetSources();
1374   Если ((EventSources & ValidSources) == EventSources)
1376     Возвращает true
1379   Объявляет — const uint64 MissingSources = EventSources & (~ValidSources);
1380   Если ((MissingSources & GeneratedViewClass->GetOptionalSources()) != MissingSources)
1382     Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
1383       Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1384       Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteEventFailInvalidSource", "The event '{0}' was not executed. There are invalid sources.") , FText::FromString(ClassEvent.ToString(GeneratedViewClass, FMVVMViewClass_Event::FToStringArgs::Short())) ))
1387       Ветка препроцессора — #else
1388         Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1389         Вызывает Log.Error(FText::Format(LOCTEXT("ExecuteEventFailInvalidSource", "The event '{0}' was not executed. There are invalid sources.") , FText::AsNumber(EventKey.GetIndex()) ))
1395 Возвращает false
```

<a id="sym-693991"></a>

## UMVVMView::AreSourcesValidForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1399 · function

```
bool UMVVMView::AreSourcesValidForBinding(int32 InBindingKey) const
```

AST · строки 1399–1429

```
1401 Объявляет — FMVVMViewClass_BindingKey BindingKey = FMVVMViewClass_BindingKey(InBindingKey);
1402 Если (GeneratedViewClass)
1404   Объявляет — const FMVVMViewClass_Binding& ClassBinding = GeneratedViewClass->GetBinding(BindingKey);
1405   Объявляет — uint64 BindingSources = ClassBinding.GetSources();
1406   Если ((BindingSources & ValidSources) == BindingSources)
1408     Возвращает true
1411   Объявляет — const uint64 MissingSources = BindingSources & (~ValidSources);
1412   Если ((MissingSources & GeneratedViewClass->GetOptionalSources()) != MissingSources)
1415     Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
1416       Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1417       Вызывает Log.Info(FText::Format(LOCTEXT("ExecuteGraphBindingFailInvalidSource", "The binding '{0}' was not executed. There are invalid sources.") , FText::FromString(ClassBinding.ToString(GeneratedViewClass, FMVVMViewClass_Binding::FToStringArgs::Short())) ))
1420       Ветка препроцессора — #else
1421         Объявляет — UE::MVVM::FMessageLog Log(GetUserWidget());
1422         Вызывает Log.Info(FText::Format(LOCTEXT("ExecuteGraphBindingFailInvalidSource", "The binding '{0}' was not executed. There are invalid sources.") , FText::AsNumber(BindingKey.GetIndex()) ))
1428 Возвращает false
```

<a id="sym-693992"></a>

## UMVVMView::HandleBlueprintPreCompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMView.cpp, строка 1433 · function

```
void UMVVMView::HandleBlueprintPreCompile(UBlueprint * Blueprint)
```

AST · строки 1433–1439

```
1435 Если (Blueprint && GeneratedViewClass->GetOuter() == Blueprint->GeneratedClass)
1437   Вызывает Destruct()
```

<a id="sym-693993"></a>

## UE::MVVM::Private::GetGlobalCollectionViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 34 · function

```
UMVVMViewModelBase * UE::MVVM::Private::GetGlobalCollectionViewModel(UUserWidget * InUserWidget,const FMVVMViewModelContext & GlobalViewModelInstance,UMVVMViewModelCollectionObject * & Collection)
```

AST · строки 34–58

```
36 Записывает в Collection значение nullptr
37 Объявляет — UMVVMViewModelBase* FoundViewModelInstance = nullptr;
38 Если (GlobalViewModelInstance.IsValid())
40   Если (const UWorld* World = InUserWidget->GetWorld())
42     Если (const UGameInstance* GameInstance = World->GetGameInstance())
44       Записывает в Collection значение GameInstance->GetSubsystem<UMVVMGameSubsystem>()->GetViewModelCollection()
45       Если (Collection)
47         Записывает в FoundViewModelInstance значение Collection->FindViewModelInstance(GlobalViewModelInstance)
53 Если (FoundViewModelInstance != nullptr)
55   Вызывает ensureMsgf(FoundViewModelInstance->IsA(GlobalViewModelInstance.ContextClass), TEXT("The Global View Model Instance is not of the expected type."))
57 Возвращает FoundViewModelInstance
```

<a id="sym-693994"></a>

## FMVVMViewClass_Source::GetOrCreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 64 · function

```
UObject * FMVVMViewClass_Source::GetOrCreateInstance(const UMVVMViewClass * InViewClass,UMVVMView * InView,UUserWidget * InUserWidget) const
```

AST · строки 64–197

```
66 Вызывает check(InViewClass)
67 Вызывает check(InView)
68 Вызывает check(InUserWidget)
70 Объявляет — UObject* Result = nullptr;
71 Объявляет — const bool bOptional = IsOptional();
73 Объявляет — auto GetInstanceObjectFromProperty = [&]() -> bool { TValueOrError<UE::MVVM::FFieldContext, void> FieldPathResult = InViewClass->GetBindingLibrary().EvaluateFieldPath(InUserWidget, FieldPath); if (FieldPathResult.HasValue()) { TValueOrError<UObject*, void> ObjectResult = UE::MVVM::FieldPathHelper::EvaluateObjectProperty(FieldPathResult.GetValue()); if (ObjectResult.HasValue() && ObjectResult.GetValue() != nullptr) { Result = ObjectResult.GetValue(); } } return Result != nullptr || bOptional; };
88 Если ((Flags & (uint16)EFlags::TypeCreateInstance) != 0)
90   Если (ExpectedSourceType.Get() != nullptr)
93     Если ((Flags & (uint16)EFlags::IsViewModelInstanceExposed) != 0)
95       Если (ensure(FieldPath.IsValid()))
97         Если (!GetInstanceObjectFromProperty())
99           Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
100           Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceInvalidStaticInstance", "The source '{0}' was not found for the static view model at initialization."), FText::FromName(PropertyName)))
104     Иначе
106       Записывает в Result значение NewObject<UObject>(InUserWidget, ExpectedSourceType.Get(), NAME_None, RF_Transient)
109   Иначе
109     Если (!bOptional)
111       Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
112       Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceCreateInstance", "The source '{0}' could not be created. The class is not loaded."), FText::FromName(PropertyName)))
115 Иначе
115   Если (IsParentContextReference())
117     Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
119     Если (ExpectedSourceType.Get() != nullptr)
121       Объявляет — const FParentSourceInfo ParentInfo = GetParentSupplyingSourceClass(InUserWidget);
122       Если (ParentInfo.ParentView)
124         Записывает в Result значение ParentInfo.Source
126         Вызывает Log.Info(FText::Format(LOCTEXT("CreateInstanceContextParentFound", "The source '{0}' was found on view from parent widget '{1}'"), FText::FromName(PropertyName), FText::FromString(GetNameSafe(ParentInfo.ParentUserWidget))))
128       Иначе
128         Если (ParentInfo.Source)
130           Записывает в Result значение ParentInfo.Source
132           Вызывает Log.Info(FText::Format(LOCTEXT("CreateInstanceContextDataFound", "The source '{0}' was found on context data from widget '{1}'"), FText::FromName(PropertyName), FText::FromString(GetNameSafe(ParentInfo.ParentUserWidget))))
134         Иначе
136           Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceContextParentMissing", "The source '{0}' could not be created. No parent widget found that provides an instance of '{1}'"), FText::FromName(PropertyName), FText::FromString(GetNameSafe(ExpectedSourceType))))
139     Иначе
139       Если (!bOptional)
141         Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceContextClassMissing", "The source '{0}' could not be created. The class is not loaded."), FText::FromName(PropertyName)))
144   Иначе
144     Если (IsUserWidget())
146       Записывает в Result значение InUserWidget
148     Иначе
148       Если (Resolver)
150         Записывает в Result значение Resolver->CreateInstance(ExpectedSourceType.Get(), InUserWidget, InView)
151         Если (!Result && !bOptional)
153           Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
154           Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceFailResolver", "The source '{0}' could not be created. Resolver returned an invalid value."), FText::FromName(PropertyName)))
156         Если (Result && !Result->IsA(ExpectedSourceType.Get()))
158           Записывает в Result значение nullptr
160           Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
161           Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceFailResolverExpected", "The source '{0}' could not be created. Resolver returned viewodel of an unexpected type."), FText::FromName(PropertyName)))
164       Иначе
164         Если (GlobalViewModelInstance.IsValid())
166           Объявляет — UMVVMViewModelCollectionObject* Collection = nullptr;
167           Объявляет — UMVVMViewModelBase* FoundViewModelInstance = UE::MVVM::Private::GetGlobalCollectionViewModel(InUserWidget, GlobalViewModelInstance, Collection);
169           Если (FoundViewModelInstance != nullptr)
171             Вызывает ensureMsgf(FoundViewModelInstance->IsA(GlobalViewModelInstance.ContextClass), TEXT("The Global View Model Instance is not of the expected type."))
172             Записывает в Result значение FoundViewModelInstance
174           Иначе
174             Если (!bOptional)
176               Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
177               Если (Collection)
179                 Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceFailedGlobal", "The source '{0}' was not found in the global view model collection."), FText::FromName(GlobalViewModelInstance.ContextName)))
181               Иначе
183                 Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceFailedGlobalInstance", "The source '{0}' will be invalid because the global view model collection could not be found."), FText::FromName(GlobalViewModelInstance.ContextName)))
187         Иначе
187           Если (FieldPath.IsValid())
189             Если (!GetInstanceObjectFromProperty())
191               Объявляет — UE::MVVM::FMessageLog Log(InUserWidget);
192               Вызывает Log.Error(FText::Format(LOCTEXT("CreateInstanceInvalidBinding", "The source '{0}' was evaluated to be invalid at initialization."), FText::FromName(PropertyName)))
196 Возвращает Result
```

<a id="sym-693995"></a>

## FMVVMViewClass_Source::GetOrCreateInstance::__anon906a2b530102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 74 · function

```
bool FMVVMViewClass_Source::GetOrCreateInstance::__anon906a2b530102()
```

Лямбда AST · строки 74–86

```
73 Захват лямбды — [&]
75 Объявляет — TValueOrError<UE::MVVM::FFieldContext, void> FieldPathResult = InViewClass->GetBindingLibrary().EvaluateFieldPath(InUserWidget, FieldPath);
76 Если (FieldPathResult.HasValue())
78   Объявляет — TValueOrError<UObject*, void> ObjectResult = UE::MVVM::FieldPathHelper::EvaluateObjectProperty(FieldPathResult.GetValue());
79   Если (ObjectResult.HasValue() && ObjectResult.GetValue() != nullptr)
81     Записывает в Result значение ObjectResult.GetValue()
85 Возвращает Result != nullptr || bOptional
```

<a id="sym-693996"></a>

## FMVVMViewClass_Source::ReleaseInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 199 · function

```
void FMVVMViewClass_Source::ReleaseInstance(UObject * ViewModel,const UMVVMView * View) const
```

AST · строки 199–205

```
201 Если (Resolver)
203   Вызывает Resolver->DestroyInstance(ViewModel, View)
```

<a id="sym-693997"></a>

## FMVVMViewClass_Source::GetGlobalCollectionViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 207 · function

```
TScriptInterface<INotifyFieldValueChanged> FMVVMViewClass_Source::GetGlobalCollectionViewModel(UUserWidget * InUserWidget) const
```

AST · строки 207–212

```
209 Объявляет — UMVVMViewModelCollectionObject* Collection = nullptr;
210 Объявляет — UMVVMViewModelBase* FoundViewModelInstance = UE::MVVM::Private::GetGlobalCollectionViewModel(InUserWidget, GlobalViewModelInstance, Collection);
211 Возвращает FoundViewModelInstance ? TScriptInterface<INotifyFieldValueChanged>(FoundViewModelInstance) : TScriptInterface<INotifyFieldValueChanged>()
```

<a id="sym-693998"></a>

## FMVVMViewClass_Source::GetParentSupplyingSourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 214 · function

```
FMVVMViewClass_Source::FParentSourceInfo FMVVMViewClass_Source::GetParentSupplyingSourceClass(UUserWidget * UserWidget) const
```

AST · строки 214–254

```
217 Цикл — for (UUserWidget* ContextWidget = UserWidget; ContextWidget; ContextWidget = ContextWidget->GetTypedOuter<UUserWidget>())
219   Если (const UContextDataWidgetExtension* ContextDataExtension = ContextWidget->GetExtension<UContextDataWidgetExtension>())
221     Если (UObject* ContextData = ContextDataExtension->FindData(ExpectedSourceType))
223       Объявляет — FParentSourceInfo Result;
224       Записывает в Result.ParentUserWidget значение ContextWidget
225       Записывает в Result.Source значение ContextData
226       Возвращает Result
230   Если (ContextWidget != UserWidget)
232     Если (const UMVVMView* ParentView = UMVVMSubsystem::GetViewFromUserWidget(ContextWidget); ParentView && ParentView->GetViewClass())
234       Объявляет — const int32 FoundIndex = ParentView->GetViewClass()->GetSources().IndexOfByPredicate([this](const FMVVMViewClass_Source& Other) { return Other.IsViewModel() && Other.GetSourceClass()->IsChildOf(ExpectedSourceType) && (GetName().IsNone() ? Other.GetName().IsNone() : GetName() == Other.GetName()); });
240       Если (ParentView->GetSources().IsValidIndex(FoundIndex))
242         Объявляет — FParentSourceInfo Result;
243         Записывает в Result.ParentView значение ParentView
244         Записывает в Result.ParentSourceKey значение FoundIndex
245         Записывает в Result.ParentUserWidget значение ContextWidget
246         Записывает в Result.Source значение ParentView->GetSource(Result.ParentSourceKey).Source
247         Возвращает Result
253 Возвращает FParentSourceInfo()
```

<a id="sym-693999"></a>

## FMVVMViewClass_Source::GetParentSupplyingSourceClass::__anon906a2b530202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 235 · function

```
FMVVMViewClass_Source::GetParentSupplyingSourceClass::__anon906a2b530202(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — [this]
236 Возвращает Other.IsViewModel() && Other.GetSourceClass()->IsChildOf(ExpectedSourceType) && (GetName().IsNone() ? Other.GetName().IsNone() : GetName() == Other.GetName())
```

<a id="sym-694000"></a>

## FMVVMViewClass_Source::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 257 · function

```
FMVVMViewClass_Source::FToStringArgs FMVVMViewClass_Source::FToStringArgs::Short()
```

Границы Ctags · строки 257–264

```
259 Объявляет — FToStringArgs Result;
260 Записывает в Result.bUseDisplayName значение false
261 Записывает в Result.bAddCreationMode значение false
262 Записывает в Result.bAddFlags значение false
263 Возвращает Result
```

