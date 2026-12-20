# Записи 914001–915000

[По модулям](README.md) · [Предыдущий том](symbols-0914.md) · [Следующий том](symbols-0916.md)

<a id="sym-914001"></a>

## FTextureShareProjectionPolicy::GetType

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 20 · prototype

```
const FString & FTextureShareProjectionPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913993)

<a id="sym-914002"></a>

## FTextureShareProjectionPolicy::HandleStartScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 22 · prototype

```
bool FTextureShareProjectionPolicy::HandleStartScene(class IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0914.md#sym-913995)

<a id="sym-914003"></a>

## FTextureShareProjectionPolicy::HandleEndScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 23 · prototype

```
void FTextureShareProjectionPolicy::HandleEndScene(class IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0914.md#sym-913996)

<a id="sym-914004"></a>

## FTextureShareProjectionPolicy::CalculateView

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 25 · prototype

```
bool FTextureShareProjectionPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0914.md#sym-913997)

<a id="sym-914005"></a>

## FTextureShareProjectionPolicy::GetProjectionMatrix

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 26 · prototype

```
bool FTextureShareProjectionPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0914.md#sym-913998)

<a id="sym-914006"></a>

## FTextureShareProjectionPolicy::IsWarpBlendSupported

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 28 · function

```
bool FTextureShareProjectionPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–29

```
29 Возвращает false
```

<a id="sym-914007"></a>

## FTextureShareProjectionPolicy::IsWarpBlendSupported_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 31 · function

```
bool FTextureShareProjectionPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–32

```
32 Возвращает false
```

<a id="sym-914008"></a>

## FTextureShareProjectionPolicy::ShouldUseSourceTextureWithMips

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 34 · function

```
bool FTextureShareProjectionPolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–35

```
35 Возвращает false
```

<a id="sym-914009"></a>

## FTextureShareProjectionPolicy::SetCustomProjection

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 38 · prototype

```
bool FTextureShareProjectionPolicy::SetCustomProjection(const TArray<FTextureShareCoreManualProjection> & InProjectionData)
```

[Разбор связанной реализации](symbols-0914.md#sym-913994)

<a id="sym-914010"></a>

## FTextureShareProjectionPolicyBase::FTextureShareProjectionPolicyBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.cpp, строка 17 · function

```
FTextureShareProjectionPolicyBase::FTextureShareProjectionPolicyBase(const FString & InProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 17–21

```
18 Инициализирует — : ProjectionPolicyId(InProjectionPolicyId)
20 Вызывает Parameters.Append(InConfigurationProjectionPolicy->Parameters)
```

<a id="sym-914011"></a>

## FTextureShareProjectionPolicyBase::~FTextureShareProjectionPolicyBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.cpp, строка 23 · function

```
FTextureShareProjectionPolicyBase::~FTextureShareProjectionPolicyBase()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-914012"></a>

## FTextureShareProjectionPolicyBase::IsEditorOperationMode_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.cpp, строка 27 · function

```
bool FTextureShareProjectionPolicyBase::IsEditorOperationMode_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 27–37

```
29 Вызывает check(IsInRenderingThread())
31 Если (const bool bIsClusterOperationMode = IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
33   Возвращает false
36 Возвращает true
```

<a id="sym-914013"></a>

## FTextureShareProjectionPolicyBase::IsEditorOperationMode

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.cpp, строка 39 · function

```
bool FTextureShareProjectionPolicyBase::IsEditorOperationMode(class IDisplayClusterViewport * InViewport)
```

AST · строки 39–51

```
41 Вызывает check(IsInGameThread())
44 Если (const bool bIsClusterOperationMode = IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
46   Возвращает false
50 Возвращает InViewport && InViewport->GetConfiguration().IsCurrentWorldHasAnyType(EWorldType::Editor, EWorldType::EditorPreview)
```

<a id="sym-914014"></a>

## FTextureShareProjectionPolicyBase::IsConfigurationChanged

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.cpp, строка 53 · function

```
bool FTextureShareProjectionPolicyBase::IsConfigurationChanged(const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy) const
```

AST · строки 53–72

```
55 Если (InConfigurationProjectionPolicy->Parameters.Num() != Parameters.Num())
57   Возвращает true
60 Перебор — for (const TPair<FString, FString>& NewParamIt : InConfigurationProjectionPolicy->Parameters)
62   Объявляет — const FString* CurrentValue = Parameters.Find(NewParamIt.Key);
64   Если (CurrentValue==nullptr || CurrentValue->Compare(NewParamIt.Value, ESearchCase::IgnoreCase) != 0)
66     Возвращает true
71 Возвращает false
```

<a id="sym-914015"></a>

## FTextureShareProjectionPolicyBase::FTextureShareProjectionPolicyBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 14 · prototype

```
FTextureShareProjectionPolicyBase::FTextureShareProjectionPolicyBase(const FString & ProjectionPolicyId,const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0915.md#sym-914010)

<a id="sym-914016"></a>

## FTextureShareProjectionPolicyBase::~FTextureShareProjectionPolicyBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 15 · prototype

```
FTextureShareProjectionPolicyBase::~FTextureShareProjectionPolicyBase()
```

[Разбор связанной реализации](symbols-0915.md#sym-914011)

<a id="sym-914017"></a>

## FTextureShareProjectionPolicyBase::GetId

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 17 · function

```
const FString & FTextureShareProjectionPolicyBase::GetId() const
```

Границы Ctags · строки 17–20

```
19 Возвращает ProjectionPolicyId
```

<a id="sym-914018"></a>

## FTextureShareProjectionPolicyBase::GetParameters

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 22 · function

```
const TMap<FString,FString> & FTextureShareProjectionPolicyBase::GetParameters() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Parameters
```

<a id="sym-914019"></a>

## FTextureShareProjectionPolicyBase::IsConfigurationChanged

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 27 · prototype

```
bool FTextureShareProjectionPolicyBase::IsConfigurationChanged(const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914014)

<a id="sym-914020"></a>

## FTextureShareProjectionPolicyBase::IsEditorOperationMode

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 29 · prototype

```
bool FTextureShareProjectionPolicyBase::IsEditorOperationMode(class IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0915.md#sym-914013)

<a id="sym-914021"></a>

## FTextureShareProjectionPolicyBase::IsEditorOperationMode_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyBase.h, строка 30 · prototype

```
bool FTextureShareProjectionPolicyBase::IsEditorOperationMode_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0915.md#sym-914012)

<a id="sym-914022"></a>

## FTextureShareProjectionPolicyFactory::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyFactory.cpp, строка 13 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FTextureShareProjectionPolicyFactory::Create(const FString & ProjectionPolicyId,const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 13–20

```
15 Вызывает check(InConfigurationProjectionPolicy != nullptr)
17 Вызывает UE_LOGF(LogTextureShareDisplayClusterProjection, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
19 Возвращает MakeShared<FTextureShareProjectionPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
```

<a id="sym-914023"></a>

## FTextureShareProjectionPolicyFactory::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicyFactory.h, строка 15 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FTextureShareProjectionPolicyFactory::Create(const FString & ProjectionPolicyId,const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0915.md#sym-914022)

Комментарий исходника

```
Constructor for policy
```

<a id="sym-914024"></a>

## ITextureShareDisplayCluster::~ITextureShareDisplayCluster

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Public/ITextureShareDisplayCluster.h, строка 17 · prototype

```
ITextureShareDisplayCluster::~ITextureShareDisplayCluster()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914025"></a>

## ITextureShareDisplayCluster::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Public/ITextureShareDisplayCluster.h, строка 26 · function

```
ITextureShareDisplayCluster & ITextureShareDisplayCluster::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<ITextureShareDisplayCluster>(ITextureShareDisplayCluster::ModuleName)
```

<a id="sym-914026"></a>

## ITextureShareDisplayCluster::IsAvailable

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Public/ITextureShareDisplayCluster.h, строка 36 · function

```
bool ITextureShareDisplayCluster::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded(ITextureShareDisplayCluster::ModuleName)
```

<a id="sym-914027"></a>

## ITextureShareDisplayCluster::GetTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Public/ITextureShareDisplayCluster.h, строка 46 · prototype

```
class:ITextureShareDisplayClusterAPI & ITextureShareDisplayCluster::GetTextureShareDisplayClusterAPI()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-914028"></a>

## ITextureShareDisplayClusterContext::~ITextureShareDisplayClusterContext

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Public/ITextureShareDisplayClusterContext.h, строка 13 · prototype

```
ITextureShareDisplayClusterContext::~ITextureShareDisplayClusterContext()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914029"></a>

## ITextureShareDisplayClusterContext::GetRTTI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Public/ITextureShareDisplayClusterContext.h, строка 16 · function

```
FName ITextureShareDisplayClusterContext::GetRTTI() const
```

Возвращает результат TEXT с аргументами "TextureShareDisplayCluster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает TEXT("TextureShareDisplayCluster")
```

<a id="sym-914030"></a>

## TimedDataCalibration::GetEnabledChannelIdentifiers

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 59 · function

```
TArray<FTimedDataMonitorChannelIdentifier> TimedDataCalibration::GetEnabledChannelIdentifiers(UTimedDataMonitorSubsystem * TimedDataMonitor,const FTimedDataMonitorInputIdentifier & InputIdentifier)
```

AST · строки 59–72

```
61 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> AllChannelIdentifier = TimedDataMonitor->GetInputChannels(InputIdentifier);
64 Цикл — for (int32 Index = AllChannelIdentifier.Num() - 1; Index >= 0; --Index)
66   Если (!TimedDataMonitor->IsChannelEnabled(AllChannelIdentifier[Index]))
68     Вызывает AllChannelIdentifier.RemoveAtSwap(Index)
71 Возвращает AllChannelIdentifier
```

<a id="sym-914031"></a>

## TimedDataCalibration::GetEnabledInputs

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 75 · function

```
TArray<FEnabledInput> TimedDataCalibration::GetEnabledInputs(UTimedDataMonitorSubsystem * TimedDataMonitor)
```

AST · строки 75–93

```
77 Объявляет — TArray<FTimedDataMonitorInputIdentifier> Inputs = TimedDataMonitor->GetAllInputs();
78 Объявляет — TArray<FEnabledInput> AllValidInputIndentifiers;
79 Вызывает AllValidInputIndentifiers.Reset(Inputs.Num())
81 Перебор — for (const FTimedDataMonitorInputIdentifier& InputIdentifier : Inputs)
83   Объявляет — FEnabledInput NewInput;
84   Записывает в NewInput.InputIdentifier значение InputIdentifier
85   Записывает в NewInput.ChannelIdentifiers значение GetEnabledChannelIdentifiers(TimedDataMonitor, InputIdentifier)
86   Если (NewInput.ChannelIdentifiers.Num() > 0)
88     Вызывает AllValidInputIndentifiers.Add(MoveTemp(NewInput))
92 Возвращает AllValidInputIndentifiers
```

<a id="sym-914032"></a>

## TimedDataCalibration::GetChannelsMinMax

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 96 · function

```
TArray<FChannelSampleMinMax> TimedDataCalibration::GetChannelsMinMax(UTimedDataMonitorSubsystem * TimedDataMonitor,ETimedDataInputEvaluationType EvaluationType,const TArray<FTimedDataMonitorChannelIdentifier> & Channels,float EvaluationOffsetInSeconds,int32 NumberOfSTD)
```

AST · строки 96–115

```
98 Объявляет — TArray<FChannelSampleMinMax> Result;
99 Вызывает Result.Reset(Channels.Num())
100 Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : Channels)
102   Вызывает check(TimedDataMonitor->GetChannelNumberOfSamples(ChannelIdentifier) > 0)
103   Объявляет — FChannelSampleMinMax NewItem;
104   Записывает в NewItem.ChannelIdentifier значение ChannelIdentifier
105   Записывает в NewItem.MinAsSeconds значение TimedDataMonitor->GetChannelOldestDataTime(ChannelIdentifier).AsSeconds(EvaluationType) + EvaluationOffsetInSeconds
106   Записывает в NewItem.MaxAsSeconds значение TimedDataMonitor->GetChannelNewestDataTime(ChannelIdentifier).AsSeconds(EvaluationType) + EvaluationOffsetInSeconds
107   Если (NumberOfSTD > 0)
109     Обновляет NewItem.MinAsSeconds операцией += с TimedDataMonitor->GetChannelEvaluationDistanceToOldestSampleStandardDeviation(ChannelIdentifier) * NumberOfSTD
110     Обновляет NewItem.MaxAsSeconds операцией -= с TimedDataMonitor->GetChannelEvaluationDistanceToNewestSampleStandardDeviation(ChannelIdentifier) * NumberOfSTD
112   Вызывает Result.Add(NewItem)
114 Возвращает Result
```

<a id="sym-914033"></a>

## TimedDataCalibration::GetSmallestBiggestSample

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 118 · function

```
FSmallestBiggestSample TimedDataCalibration::GetSmallestBiggestSample(const TArray<FChannelSampleMinMax> & Channels)
```

AST · строки 118–130

```
120 Объявляет — FSmallestBiggestSample Result;
121 Перебор — for (const FChannelSampleMinMax& ChannelItt : Channels)
123   Записывает в Result.SmallestMinInSeconds значение FMath::Min(ChannelItt.MinAsSeconds, Result.SmallestMinInSeconds)
124   Записывает в Result.BiggestMaxInSeconds значение FMath::Max(ChannelItt.MaxAsSeconds, Result.BiggestMaxInSeconds)
126   Записывает в Result.BiggerMinInSeconds значение FMath::Max(ChannelItt.MinAsSeconds, Result.BiggerMinInSeconds)
127   Записывает в Result.SmallestMaxInSeconds значение FMath::Min(ChannelItt.MaxAsSeconds, Result.SmallestMaxInSeconds)
129 Возвращает Result
```

<a id="sym-914034"></a>

## TimedDataCalibration::IsInRange

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 133 · function

```
bool TimedDataCalibration::IsInRange(const FChannelSampleMinMax & SampleMinMax,double InSeconds)
```

AST · строки 133–137

```
135 Возвращает InSeconds >= SampleMinMax.MinAsSeconds && InSeconds <= SampleMinMax.MaxAsSeconds
```

<a id="sym-914035"></a>

## TimedDataCalibration::IsInRange

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 140 · function

```
bool TimedDataCalibration::IsInRange(const TArray<FChannelSampleMinMax> & ChannelSamplesMinMax,double InSeconds)
```

AST · строки 140–154

```
142 Если (ChannelSamplesMinMax.Num() == 0)
144   Возвращает false
146 Перебор — for (const TimedDataCalibration::FChannelSampleMinMax& SampleMinMax : ChannelSamplesMinMax)
148   Если (!IsInRange(SampleMinMax, InSeconds))
150     Возвращает false
153 Возвращает true
```

<a id="sym-914036"></a>

## TimedDataCalibration::CalculateAverageInDeltaTimeBetweenSample

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 157 · function

```
double TimedDataCalibration::CalculateAverageInDeltaTimeBetweenSample(ETimedDataInputEvaluationType EvaluationType,const TArray<FTimedDataChannelSampleTime> & SampleTimes)
```

AST · строки 157–178

```
159 Объявляет — double Average = 0.0;
160 Если (SampleTimes.Num() >= 2)
163   Объявляет — const int32 AvgCounter = FMath::Min(SampleTimes.Num() - 1, 10 - 1);
165   Объявляет — const int32 SampleTimeNum = SampleTimes.Num();
167   Цикл — for (int32 Index = 1; Index <= AvgCounter; ++Index)
169     Объявляет — double Delta = SampleTimes[SampleTimeNum - Index].AsSeconds(EvaluationType) - SampleTimes[SampleTimeNum - Index - 1].AsSeconds(EvaluationType);
170     Обновляет Average операцией += с (Delta - Average) / (double)Index
173 Иначе
175   Записывает в Average значение FApp::GetDeltaTime()
177 Возвращает Average
```

<a id="sym-914037"></a>

## TimedDataCalibration::CalculateAverageInDeltaTimeBetweenSample

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 181 · function

```
double TimedDataCalibration::CalculateAverageInDeltaTimeBetweenSample(UTimedDataMonitorSubsystem * TimedDataMonitor,ETimedDataInputEvaluationType EvaluationType,const TArray<FTimedDataMonitorChannelIdentifier> & ChannelIdentifiers)
```

AST · строки 181–201

```
183 Объявляет — double AverageBetweenSample = 0.0;
184 Объявляет — int32 AverageCounter = 0;
185 Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : ChannelIdentifiers)
187   Объявляет — TArray<FTimedDataChannelSampleTime> AllSamplesTimes = TimedDataMonitor->GetTimedDataChannel(ChannelIdentifier)->GetDataTimes();
188   Если (AllSamplesTimes.Num() > 1)
190     Объявляет — const double CurrentAverageBetweenSample = CalculateAverageInDeltaTimeBetweenSample(EvaluationType, AllSamplesTimes);
192     Операция — ++AverageCounter
193     Обновляет AverageBetweenSample операцией += с (CurrentAverageBetweenSample - AverageBetweenSample) / (double)AverageCounter
196 Если (FMath::IsNearlyZero(AverageBetweenSample))
198   Записывает в AverageBetweenSample значение FApp::GetDeltaTime()
200 Возвращает AverageBetweenSample
```

<a id="sym-914038"></a>

## TimedDataCalibration::GetNewBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 204 · function

```
TArray<FChannelBufferSize> TimedDataCalibration::GetNewBufferSize(UTimedDataMonitorSubsystem * TimedDataMonitor,ETimedDataInputEvaluationType EvaluationType,const TArray<FChannelSampleMinMax> & SampleTimes,double CalibrationTargetSeconds,int32 NumberOfSTD)
```

AST · строки 204–232

```
206 Объявляет — TArray<FChannelBufferSize> Results;
207 Вызывает Results.Reserve(SampleTimes.Num())
208 Перебор — for (const FChannelSampleMinMax& SampleMinMax : SampleTimes)
210   Объявляет — double TotalSecondsNeeded = SampleMinMax.MaxAsSeconds - CalibrationTargetSeconds;
211   Вызывает check(TotalSecondsNeeded >= 0.0)
213   Объявляет — ITimedDataInputChannel* ChannelItem = TimedDataMonitor->GetTimedDataChannel(SampleMinMax.ChannelIdentifier);
214   Вызывает check(ChannelItem)
216   Объявляет — TArray<FTimedDataChannelSampleTime> AllSamplesTimes = ChannelItem->GetDataTimes();
217   Объявляет — const double AverageSecondsBetweenSample = CalculateAverageInDeltaTimeBetweenSample(EvaluationType, AllSamplesTimes);
219   Объявляет — double STDExtraTime = 0.0;
220   Если (NumberOfSTD != 0)
222     Записывает в STDExtraTime значение TimedDataMonitor->GetChannelEvaluationDistanceToOldestSampleMean(SampleMinMax.ChannelIdentifier) * NumberOfSTD + TimedDataMonitor->GetChannelEvaluationDistanceToNewestSampleMean(SampleMinMax.ChannelIdentifier) * NumberOfSTD
226   Объявляет — FChannelBufferSize NewBufferSize;
227   Записывает в NewBufferSize.ChannelIdentifier значение SampleMinMax.ChannelIdentifier
228   Записывает в NewBufferSize.BufferSize значение FMath::CeilToInt((TotalSecondsNeeded / AverageSecondsBetweenSample) + AverageSecondsBetweenSample + STDExtraTime)
229   Вызывает Results.Add(NewBufferSize)
231 Возвращает Results
```

<a id="sym-914039"></a>

## TimedDataCalibration::SplitBufferSizeForDoesControlledByInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 235 · function

```
void TimedDataCalibration::SplitBufferSizeForDoesControlledByInput(UTimedDataMonitorSubsystem * TimedDataMonitor,const TArray<FChannelBufferSize> & ChannelBuffersSize,TArray<FInputBufferSize> & OutNewInputSize,TArray<FChannelBufferSize> & OutNewChannelSize)
```

AST · строки 235–262

```
237 Вызывает OutNewInputSize.Reset()
238 Вызывает OutNewChannelSize.Reset()
239 Перебор — for (const FChannelBufferSize& ChannelBufferSize : ChannelBuffersSize)
241   Объявляет — FTimedDataMonitorInputIdentifier InputIdentifier = TimedDataMonitor->GetChannelInput(ChannelBufferSize.ChannelIdentifier);
242   Если (TimedDataMonitor->IsDataBufferSizeControlledByInput(InputIdentifier))
244     Объявляет — FInputBufferSize* FoundInputBufferSize = OutNewInputSize.FindByPredicate([&InputIdentifier](const FInputBufferSize& Other) { return Other.InputIdentifier == InputIdentifier; });
245     Если (FoundInputBufferSize)
247       Записывает в FoundInputBufferSize->BufferSize значение FMath::Max(FoundInputBufferSize->BufferSize, ChannelBufferSize.BufferSize)
249     Иначе
251       Объявляет — FInputBufferSize NewBufferSize;
252       Записывает в NewBufferSize.InputIdentifier значение InputIdentifier
253       Записывает в NewBufferSize.BufferSize значение ChannelBufferSize.BufferSize
254       Вызывает OutNewInputSize.Add(NewBufferSize)
257   Иначе
259     Вызывает OutNewChannelSize.Add(ChannelBufferSize)
```

<a id="sym-914040"></a>

## TimedDataCalibration::SplitBufferSizeForDoesControlledByInput::__anon0a41f9130102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 244 · function

```
TimedDataCalibration::SplitBufferSizeForDoesControlledByInput::__anon0a41f9130102(const FInputBufferSize& Other)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [&InputIdentifier]
244 Возвращает Other.InputIdentifier == InputIdentifier
```

<a id="sym-914041"></a>

## TimedDataCalibration::ResizeBuffers

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 271 · function

```
EResizeBufferResult TimedDataCalibration::ResizeBuffers(UTimedDataMonitorSubsystem * TimedDataMonitor,const TArray<FInputBufferSize> & RequestedInputSizes,const TArray<FChannelBufferSize> & RequestedChannelSizes,bool bCanShrink,bool bFailedIfBufferCantBeResize,TArray<FTimedDataMonitorInputIdentifier> & OutFailedInputIdendifiers,TArray<FTimedDataMonitorChannelIdentifier> & OutFailedChannelIdentifiers)
```

AST · строки 271–348

```
275 Объявляет — EResizeBufferResult Result = EResizeBufferResult::Success;
278 Объявляет — TArray<FInputBufferSize> PreviousInputSizes;
279 Объявляет — TArray<FChannelBufferSize> PreviousChannelSizes;
281 Перебор — for (const FInputBufferSize& RequestedBufferSize : RequestedInputSizes)
283   Объявляет — FInputBufferSize& PreviousBufferSize = PreviousInputSizes.Emplace_GetRef();
284   Записывает в PreviousBufferSize.InputIdentifier значение RequestedBufferSize.InputIdentifier
285   Записывает в PreviousBufferSize.BufferSize значение TimedDataMonitor->GetInputDataBufferSize(RequestedBufferSize.InputIdentifier)
286   Если (!bCanShrink && PreviousBufferSize.BufferSize >= RequestedBufferSize.BufferSize)
288     Вызывает OutFailedInputIdendifiers.Add(RequestedBufferSize.InputIdentifier)
289     Записывает в Result значение EResizeBufferResult::NotEnoughData
292 Перебор — for (const FChannelBufferSize& RequestedBufferSize : RequestedChannelSizes)
294   Объявляет — FChannelBufferSize PreviousBufferSize = PreviousChannelSizes.Emplace_GetRef();
295   Записывает в PreviousBufferSize.ChannelIdentifier значение RequestedBufferSize.ChannelIdentifier
296   Записывает в PreviousBufferSize.BufferSize значение TimedDataMonitor->GetChannelDataBufferSize(RequestedBufferSize.ChannelIdentifier)
297   Если (!bCanShrink && PreviousBufferSize.BufferSize >= RequestedBufferSize.BufferSize)
299     Вызывает OutFailedChannelIdentifiers.Add(RequestedBufferSize.ChannelIdentifier)
300     Записывает в Result значение EResizeBufferResult::NotEnoughData
303 Если (Result == EResizeBufferResult::NotEnoughData)
305   Возвращает Result
311 Перебор — for (const TimedDataCalibration::FInputBufferSize& RequestedBufferSize : RequestedInputSizes)
313   Вызывает TimedDataMonitor->SetInputDataBufferSize(RequestedBufferSize.InputIdentifier, RequestedBufferSize.BufferSize)
314   Если (bFailedIfBufferCantBeResize)
316     Объявляет — int32 NewBufferSize = TimedDataMonitor->GetInputDataBufferSize(RequestedBufferSize.InputIdentifier);
317     Объявляет — const TimedDataCalibration::FInputBufferSize* PreviousBufferSize = PreviousInputSizes.FindByPredicate([=](const TimedDataCalibration::FInputBufferSize& Other) { return Other.InputIdentifier == RequestedBufferSize.InputIdentifier; });
318     Вызывает check(PreviousBufferSize)
319     Если (PreviousBufferSize->BufferSize == NewBufferSize)
321       Вызывает OutFailedInputIdendifiers.AddUnique(RequestedBufferSize.InputIdentifier)
322       Записывает в Result значение EResizeBufferResult::BufferCouldNotBeResize
326 Перебор — for (const TimedDataCalibration::FChannelBufferSize& RequestedBufferSize : RequestedChannelSizes)
328   Вызывает TimedDataMonitor->SetChannelDataBufferSize(RequestedBufferSize.ChannelIdentifier, RequestedBufferSize.BufferSize)
329   Если (bFailedIfBufferCantBeResize)
331     Объявляет — int32 NewBufferSize = TimedDataMonitor->GetChannelDataBufferSize(RequestedBufferSize.ChannelIdentifier);
332     Объявляет — const TimedDataCalibration::FChannelBufferSize* PreviousBufferSize = PreviousChannelSizes.FindByPredicate([=](const TimedDataCalibration::FChannelBufferSize& Other) { return Other.ChannelIdentifier == RequestedBufferSize.ChannelIdentifier; });
333     Вызывает check(PreviousBufferSize)
334     Если (PreviousBufferSize->BufferSize == NewBufferSize)
336       Вызывает OutFailedChannelIdentifiers.AddUnique(RequestedBufferSize.ChannelIdentifier)
337       Записывает в Result значение EResizeBufferResult::BufferCouldNotBeResize
341 Если (Result == EResizeBufferResult::BufferCouldNotBeResize)
343   Возвращает Result
347 Возвращает EResizeBufferResult::Success
```

<a id="sym-914042"></a>

## TimedDataCalibration::ResizeBuffers::__anon0a41f9130202

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 317 · function

```
TimedDataCalibration::ResizeBuffers::__anon0a41f9130202(const TimedDataCalibration::FInputBufferSize& Other)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [=]
317 Возвращает Other.InputIdentifier == RequestedBufferSize.InputIdentifier
```

<a id="sym-914043"></a>

## TimedDataCalibration::ResizeBuffers::__anon0a41f9130302

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 332 · function

```
TimedDataCalibration::ResizeBuffers::__anon0a41f9130302(const TimedDataCalibration::FChannelBufferSize& Other)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [=]
332 Возвращает Other.ChannelIdentifier == RequestedBufferSize.ChannelIdentifier
```

<a id="sym-914044"></a>

## FTimedDataMonitorCalibration::~FTimedDataMonitorCalibration

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 351 · function

```
FTimedDataMonitorCalibration::~FTimedDataMonitorCalibration()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает Reset()
```

<a id="sym-914045"></a>

## FTimedDataMonitorCalibration::Reset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 356 · function

```
void FTimedDataMonitorCalibration::Reset()
```

AST · строки 356–374

```
358 Записывает в NumberOfRetry значение 0
359 Если (TickerHandle.IsValid())
361   Вызывает FTSTicker::RemoveTicker(TickerHandle)
364 Если (OnCalibrationCompleted.IsBound())
366   Объявляет — FOnCalibrationCompletedSignature PreviousOnCalibrationCompleted = OnCalibrationCompleted;
367   Вызывает OnCalibrationCompleted.Unbind()
370   Объявляет — FTimedDataMonitorCalibrationResult Result;
371   Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Failed_Reset
372   Вызывает PreviousOnCalibrationCompleted.Execute(Result)
```

<a id="sym-914046"></a>

## FTimedDataMonitorCalibration::IsRunning

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 377 · function

```
bool FTimedDataMonitorCalibration::IsRunning() const
```

Возвращает результат TickerHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает TickerHandle.IsValid()
```

<a id="sym-914047"></a>

## FTimedDataMonitorCalibration::CalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 383 · function

```
void FTimedDataMonitorCalibration::CalibrateWithTimecode(const FTimedDataMonitorCalibrationParameters & Parameters,FOnCalibrationCompletedSignature OnCompleted)
```

AST · строки 383–391

```
385 Вызывает Reset()
387 Записывает в CalibrationParameters значение Parameters
388 Записывает в OnCalibrationCompleted значение OnCompleted
390 Вызывает RunCalibrateWithTimecode_CheckForReset(0.f)
```

<a id="sym-914048"></a>

## FTimedDataMonitorCalibration::RunCalibrateWithTimecode_CheckForReset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 394 · function

```
bool FTimedDataMonitorCalibration::RunCalibrateWithTimecode_CheckForReset(float)
```

AST · строки 394–411

```
396 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTimedDataMonitorCalibration_RunCalibrateWithTimecode_CheckForReset)
398 Если (CalibrationParameters.bUseStandardDeviation && CalibrationParameters.bResetStatisticsBeforeUsingStandardDeviation)
400   Вызывает GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>()->ResetAllBufferStats()
402   Объявляет — FTickerDelegate Delegate = FTickerDelegate::CreateRaw(this, &FTimedDataMonitorCalibration::RunCalibrateWithTimecode);
403   Объявляет — float Timer = CalibrationParameters.AmountOfSecondsToWaitAfterStatisticReset;
404   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(Delegate, Timer)
406 Иначе
408   Вызывает RunCalibrateWithTimecode(0.f)
410 Возвращает false
```

<a id="sym-914049"></a>

## FTimedDataMonitorCalibration::RunCalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 414 · function

```
bool FTimedDataMonitorCalibration::RunCalibrateWithTimecode(float)
```

AST · строки 414–444

```
416 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTimedDataMonitorCalibration_RunCalibrateWithTimecode)
418 Объявляет — FTimedDataMonitorCalibrationResult Result = CalibrateWithTimecode(CalibrationParameters);
419 Объявляет — bool bCallcallback = true;
420 Если (Result.ReturnCode == ETimedDataMonitorCalibrationReturnCode::Retry_IncreaseBufferSize || Result.ReturnCode == ETimedDataMonitorCalibrationReturnCode::Retry_NotEnoughData)
423   Операция — ++NumberOfRetry
424   Если (NumberOfRetry < CalibrationParameters.NumberOfRetries)
426     Записывает в bCallcallback значение false
427     Объявляет — FTickerDelegate Delegate = FTickerDelegate::CreateRaw(this, &FTimedDataMonitorCalibration::RunCalibrateWithTimecode_CheckForReset);
428     Объявляет — float Timer = 1.f;
429     Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(Delegate, Timer)
434 Если (bCallcallback)
436   Объявляет — FOnCalibrationCompletedSignature PreviousOnCalibrationCompleted = OnCalibrationCompleted;
437   Вызывает OnCalibrationCompleted.Unbind()
438   Вызывает TickerHandle.Reset()
441   Вызывает PreviousOnCalibrationCompleted.ExecuteIfBound(MoveTemp(Result))
443 Возвращает false
```

<a id="sym-914050"></a>

## FTimedDataMonitorCalibration::CalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 449 · function

```
FTimedDataMonitorCalibrationResult FTimedDataMonitorCalibration::CalibrateWithTimecode(const FTimedDataMonitorCalibrationParameters & CalibrationParameters)
```

AST · строки 449–621

```
451 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
452 Вызывает check(TimedDataMonitorSubsystem)
454 Объявляет — FTimedDataMonitorCalibrationResult Result;
456 Объявляет — UTimecodeProvider* CurrentTimecodeProvider = GEngine->GetTimecodeProvider();
457 Объявляет — FQualifiedFrameTime CurrentFrameTime;
458 Если (CurrentTimecodeProvider == nullptr || CurrentTimecodeProvider->GetSynchronizationState() != ETimecodeProviderSynchronizationState::Synchronized || !FApp::GetCurrentFrameTime().IsSet())
462   Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Failed_NoTimecode
463   Возвращает Result
465 Записывает в CurrentFrameTime значение CurrentTimecodeProvider->GetQualifiedFrameTime()
467 Объявляет — const TArray<TimedDataCalibration::FEnabledInput> AllValidInputIndentifiers = TimedDataCalibration::GetEnabledInputs(TimedDataMonitorSubsystem);
470 Перебор — for (const TimedDataCalibration::FEnabledInput& EnabledInput : AllValidInputIndentifiers)
472   Если (TimedDataMonitorSubsystem->GetInputConnectionState(EnabledInput.InputIdentifier) != ETimedDataInputState::Connected)
474     Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Failed_UnresponsiveInput
475     Вызывает Result.FailureInputIdentifiers.Add(EnabledInput.InputIdentifier)
478 Если (Result.ReturnCode == ETimedDataMonitorCalibrationReturnCode::Failed_UnresponsiveInput)
480   Возвращает Result
484 Перебор — for (const TimedDataCalibration::FEnabledInput& EnabledInput : AllValidInputIndentifiers)
486   Если (TimedDataMonitorSubsystem->GetInputEvaluationType(EnabledInput.InputIdentifier) != ETimedDataInputEvaluationType::Timecode)
488     Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Failed_InvalidEvaluationType
489     Вызывает Result.FailureInputIdentifiers.Add(EnabledInput.InputIdentifier)
492 Если (Result.ReturnCode == ETimedDataMonitorCalibrationReturnCode::Failed_InvalidEvaluationType)
494   Возвращает Result
498 Перебор — for (const TimedDataCalibration::FEnabledInput& EnabledInput : AllValidInputIndentifiers)
500   Если (TimedDataMonitorSubsystem->GetInputFrameRate(EnabledInput.InputIdentifier) == ITimedDataInput::UnknownFrameRate)
502     Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Failed_InvalidFrameRate
503     Вызывает Result.FailureInputIdentifiers.Add(EnabledInput.InputIdentifier)
506 Если (Result.ReturnCode == ETimedDataMonitorCalibrationReturnCode::Failed_InvalidFrameRate)
508   Возвращает Result
512 Перебор — for (const TimedDataCalibration::FEnabledInput& EnabledInput : AllValidInputIndentifiers)
514   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : EnabledInput.ChannelIdentifiers)
516     Если (TimedDataMonitorSubsystem->GetChannelNumberOfSamples(ChannelIdentifier) <= 0)
518       Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Failed_NoDataBuffered
519       Вызывает Result.FailureInputIdentifiers.AddUnique(EnabledInput.InputIdentifier)
523 Если (Result.ReturnCode == ETimedDataMonitorCalibrationReturnCode::Failed_NoDataBuffered)
525   Возвращает Result
528 Объявляет — const int32 NumberOfSTD = CalibrationParameters.bUseStandardDeviation ? CalibrationParameters.NumberOfStandardDeviation : 0;
531 Объявляет — TArray<TimedDataCalibration::FChannelSampleMinMax> AllInputsSampleMinMax;
532 Перебор — for (const TimedDataCalibration::FEnabledInput& EnabledInput : AllValidInputIndentifiers)
534   Объявляет — float EvaluationOffsetInSeconds = TimedDataMonitorSubsystem->GetInputEvaluationOffsetInSeconds(EnabledInput.InputIdentifier);
535   Вызывает AllInputsSampleMinMax.Append(TimedDataCalibration::GetChannelsMinMax(TimedDataMonitorSubsystem, ETimedDataInputEvaluationType::Timecode, EnabledInput.ChannelIdentifiers, EvaluationOffsetInSeconds, NumberOfSTD))
539 Объявляет — const double EvaluationTime = CurrentFrameTime.AsSeconds();
540 Объявляет — const bool bAllChannelInRangeOfEvaluationTime = TimedDataCalibration::IsInRange(AllInputsSampleMinMax, EvaluationTime);
541 Если (bAllChannelInRangeOfEvaluationTime)
543   Записывает в CurrentTimecodeProvider->FrameDelay значение 0.0f
544   Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Succeeded
545   Возвращает Result
548 Объявляет — TimedDataCalibration::FSmallestBiggestSample InputsSmallestBiggestSample = TimedDataCalibration::GetSmallestBiggestSample(AllInputsSampleMinMax);
550 Объявляет — const double CalibrationTargetSeconds = InputsSmallestBiggestSample.SmallestMaxInSeconds;
553 Объявляет — TArray<TimedDataCalibration::FChannelSampleMinMax> NotInRanges;
554 Перебор — for (const TimedDataCalibration::FChannelSampleMinMax& SampleMinMax : AllInputsSampleMinMax)
556   Если (!TimedDataCalibration::IsInRange(SampleMinMax, CalibrationTargetSeconds))
558     Вызывает NotInRanges.Add(SampleMinMax)
561 Если (NotInRanges.Num() == 0)
564   Объявляет — const double OffsetInSeconds = EvaluationTime - CalibrationTargetSeconds;
565   Записывает в CurrentTimecodeProvider->FrameDelay значение FMath::CeilToFloat(ITimedDataInput::ConvertSecondOffsetInFrameOffset(OffsetInSeconds, CurrentFrameTime.Rate))
566   Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Succeeded
567   Возвращает Result
572 Если (!CalibrationParameters.bBufferResizeAllowed)
574   Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Retry_IncreaseBufferSize
575   Возвращает Result
579 Объявляет — TArray<TimedDataCalibration::FInputBufferSize> RequestedInputSizes;
580 Объявляет — TArray<TimedDataCalibration::FChannelBufferSize> RequestedChannelSizes;
582 Объявляет — const TArray<TimedDataCalibration::FChannelSampleMinMax>& BuffersToResize = CalibrationParameters.bBufferShrinkAllowed ? AllInputsSampleMinMax : NotInRanges;
585 Объявляет — TArray<TimedDataCalibration::FChannelBufferSize> NewChannelBufferSizes = TimedDataCalibration::GetNewBufferSize(TimedDataMonitorSubsystem, ETimedDataInputEvaluationType::Timecode, BuffersToResize, CalibrationTargetSeconds, NumberOfSTD);
586 Вызывает TimedDataCalibration::SplitBufferSizeForDoesControlledByInput(TimedDataMonitorSubsystem, NewChannelBufferSizes, RequestedInputSizes, RequestedChannelSizes)
589 Объявляет — TArray<FTimedDataMonitorInputIdentifier> ResizeFailedInputIdendifiers;
590 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> ResizeFailedChannelIdentifiers;
591 Объявляет — TimedDataCalibration::EResizeBufferResult ResizeResult = TimedDataCalibration::ResizeBuffers(TimedDataMonitorSubsystem, RequestedInputSizes, RequestedChannelSizes , CalibrationParameters.bBufferShrinkAllowed, CalibrationParameters.bFailedIfBufferCantBeResize , ResizeFailedInputIdendifiers, ResizeFailedChannelIdentifiers);
596 Если (ResizeResult == TimedDataCalibration::EResizeBufferResult::BufferCouldNotBeResize || ResizeResult == TimedDataCalibration::EResizeBufferResult::NotEnoughData)
598   Записывает в Result.FailureInputIdentifiers значение MoveTemp(ResizeFailedInputIdendifiers)
599   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : ResizeFailedChannelIdentifiers)
601     Вызывает Result.FailureInputIdentifiers.AddUnique(TimedDataMonitorSubsystem->GetChannelInput(ChannelIdentifier))
603   Записывает в Result.ReturnCode значение ResizeResult == TimedDataCalibration::EResizeBufferResult::BufferCouldNotBeResize ? ETimedDataMonitorCalibrationReturnCode::Failed_BufferCouldNotBeResize : ETimedDataMonitorCalibrationReturnCode::Retry_NotEnoughData
606   Возвращает Result
611 Перебор — for (const TimedDataCalibration::FInputBufferSize& RequestedBufferSize : RequestedInputSizes)
613   Вызывает Result.FailureInputIdentifiers.Add(RequestedBufferSize.InputIdentifier)
615 Перебор — for (const TimedDataCalibration::FChannelBufferSize& RequestedBufferSize : RequestedChannelSizes)
617   Вызывает Result.FailureInputIdentifiers.AddUnique(TimedDataMonitorSubsystem->GetChannelInput(RequestedBufferSize.ChannelIdentifier))
619 Записывает в Result.ReturnCode значение ETimedDataMonitorCalibrationReturnCode::Retry_IncreaseBufferSize
620 Возвращает Result
```

<a id="sym-914051"></a>

## FTimedDataMonitorCalibration::ApplyTimeCorrection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorCalibration.cpp, строка 630 · function

```
FTimedDataMonitorTimeCorrectionResult FTimedDataMonitorCalibration::ApplyTimeCorrection(const FTimedDataMonitorInputIdentifier & InputIdentifier,const FTimedDataMonitorTimeCorrectionParameters & TimeCorrectionParameters)
```

AST · строки 630–778

```
632 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
633 Вызывает check(TimedDataMonitorSubsystem)
635 Объявляет — FTimedDataMonitorTimeCorrectionResult Result;
637 Если (!TimedDataMonitorSubsystem->DoesInputExist(InputIdentifier) || TimedDataMonitorSubsystem->GetInputEnabled(InputIdentifier) == ETimedDataMonitorInputEnabled::Disabled)
639   Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Failed_InvalidInput
640   Возвращает Result
643 Объявляет — const ETimedDataInputEvaluationType EvaluationType = TimedDataMonitorSubsystem->GetInputEvaluationType(InputIdentifier);
644 Объявляет — const double CurrentPlatformTime = FApp::GetCurrentTime();
645 Объявляет — UTimecodeProvider* CurrentTimecodeProvider = GEngine->GetTimecodeProvider();
646 Объявляет — FQualifiedFrameTime CurrentFrameTime;
647 Если (EvaluationType == ETimedDataInputEvaluationType::Timecode)
649   Если (CurrentTimecodeProvider == nullptr || CurrentTimecodeProvider->GetSynchronizationState() != ETimecodeProviderSynchronizationState::Synchronized || !FApp::GetCurrentFrameTime().IsSet())
651     Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Failed_NoTimecode
652     Возвращает Result
655   Записывает в CurrentFrameTime значение FApp::GetCurrentFrameTime().GetValue()
658 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> AllValidChannelIdentifiers = TimedDataCalibration::GetEnabledChannelIdentifiers(TimedDataMonitorSubsystem, InputIdentifier);
661 Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : AllValidChannelIdentifiers)
663   Если (TimedDataMonitorSubsystem->GetChannelConnectionState(ChannelIdentifier) != ETimedDataInputState::Connected)
665     Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Failed_UnresponsiveInput
666     Вызывает Result.FailureChannelIdentifiers.Add(ChannelIdentifier)
669 Если (Result.ReturnCode == ETimedDataMonitorTimeCorrectionReturnCode::Failed_UnresponsiveInput)
671   Возвращает Result
675 Если (EvaluationType == ETimedDataInputEvaluationType::None)
677   Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Succeeded
678   Возвращает Result
682 Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : AllValidChannelIdentifiers)
684   Если (TimedDataMonitorSubsystem->GetChannelNumberOfSamples(ChannelIdentifier) <= 0)
686     Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Failed_NoDataBuffered
687     Вызывает Result.FailureChannelIdentifiers.AddUnique(ChannelIdentifier)
690 Если (Result.ReturnCode == ETimedDataMonitorTimeCorrectionReturnCode::Failed_NoDataBuffered)
692   Возвращает Result
695 Объявляет — const int32 NumberOfSTD = TimeCorrectionParameters.bUseStandardDeviation ? TimeCorrectionParameters.NumberOfStandardDeviation : 0;
698 Объявляет — float EvaluationOffsetInSeconds = 0.f;
699 Объявляет — TArray<TimedDataCalibration::FChannelSampleMinMax> ChannelSamplesMinMax = TimedDataCalibration::GetChannelsMinMax(TimedDataMonitorSubsystem, EvaluationType, AllValidChannelIdentifiers, EvaluationOffsetInSeconds, NumberOfSTD);
700 Объявляет — TimedDataCalibration::FSmallestBiggestSample SmallestBiggestSample = TimedDataCalibration::GetSmallestBiggestSample(ChannelSamplesMinMax);
703 Объявляет — const double EvaluationTime = EvaluationType == ETimedDataInputEvaluationType::Timecode ? CurrentFrameTime.AsSeconds() : CurrentPlatformTime;
706 Объявляет — const bool bAllChannelInRangeOfEvaluationTime = TimedDataCalibration::IsInRange(ChannelSamplesMinMax, EvaluationTime);
707 Если (bAllChannelInRangeOfEvaluationTime)
710   Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInSeconds(InputIdentifier, 0.0)
712   Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Succeeded
713   Возвращает Result
716 Объявляет — const double TimeCorrectionTargetSeconds = SmallestBiggestSample.SmallestMaxInSeconds;
719 Объявляет — TArray<TimedDataCalibration::FChannelSampleMinMax> NotInRanges;
720 Перебор — for (const TimedDataCalibration::FChannelSampleMinMax& SampleMinMax : ChannelSamplesMinMax)
722   Если (!TimedDataCalibration::IsInRange(SampleMinMax, TimeCorrectionTargetSeconds))
724     Вызывает NotInRanges.Add(SampleMinMax)
727 Если (NotInRanges.Num() == 0)
730   Объявляет — const double NewOffset = EvaluationTime - TimeCorrectionTargetSeconds;
731   Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInSeconds(InputIdentifier, NewOffset)
733   Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Succeeded
734   Возвращает Result
738 Если (!TimeCorrectionParameters.bBufferResizeAllowed)
740   Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Retry_IncreaseBufferSize
741   Возвращает Result
747 Объявляет — const TArray<TimedDataCalibration::FChannelSampleMinMax>& BuffersToResize = TimeCorrectionParameters.bBufferShrinkAllowed ? ChannelSamplesMinMax : NotInRanges;
749 Объявляет — TArray<TimedDataCalibration::FChannelBufferSize> NewChannelBufferSizes = TimedDataCalibration::GetNewBufferSize(TimedDataMonitorSubsystem, EvaluationType, BuffersToResize, TimeCorrectionTargetSeconds, NumberOfSTD);
754 Объявляет — TArray<TimedDataCalibration::FInputBufferSize> RequestedInputSizes;
755 Объявляет — TArray<FTimedDataMonitorInputIdentifier> ResizeFailedInputIdendifiers;
756 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> ResizeFailedChannelIdentifiers;
757 Объявляет — TimedDataCalibration::EResizeBufferResult ResizeResult = TimedDataCalibration::ResizeBuffers(TimedDataMonitorSubsystem, RequestedInputSizes, NewChannelBufferSizes , TimeCorrectionParameters.bBufferShrinkAllowed, TimeCorrectionParameters.bFailedIfBufferCantBeResize , ResizeFailedInputIdendifiers, ResizeFailedChannelIdentifiers);
762 Если (ResizeResult == TimedDataCalibration::EResizeBufferResult::BufferCouldNotBeResize || ResizeResult == TimedDataCalibration::EResizeBufferResult::NotEnoughData)
764   Записывает в Result.FailureChannelIdentifiers значение MoveTemp(ResizeFailedChannelIdentifiers)
765   Записывает в Result.ReturnCode значение ResizeResult == TimedDataCalibration::EResizeBufferResult::BufferCouldNotBeResize ? ETimedDataMonitorTimeCorrectionReturnCode::Failed_BufferCouldNotBeResize : ETimedDataMonitorTimeCorrectionReturnCode::Retry_NotEnoughData
768   Возвращает Result
773 Объявляет — const double NewOffset = EvaluationTime - SmallestBiggestSample.SmallestMaxInSeconds ;
774 Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInSeconds(InputIdentifier, NewOffset)
776 Записывает в Result.ReturnCode значение ETimedDataMonitorTimeCorrectionReturnCode::Retry_IncreaseBufferSize
777 Возвращает Result
```

<a id="sym-914052"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorModule.cpp, строка 8 · prototype

```
LogTimedDataMonitor IMPLEMENT_MODULE(FDefaultModuleImpl,TimedDataMonitor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-914053"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTimedDataMonitor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-914054"></a>

## __anon7b33efda0102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 29 · function

```
__anon7b33efda0102()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Записывает в bIsTimedDataStatFileLoggingStarted значение true
```

<a id="sym-914055"></a>

## __anon7b33efda0202

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 35 · function

```
__anon7b33efda0202()
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Записывает в bIsTimedDataStatFileLoggingStarted значение false
```

<a id="sym-914056"></a>

## FTimedDataMonitorChannelConnectionStateEvent::ToString

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 50 · function

```
FString FTimedDataMonitorChannelConnectionStateEvent::ToString() const
```

AST · строки 50–53

```
52 Возвращает FString::Printf(TEXT("Channel '%s.%s' is now '%s'."), *InputName, *ChannelName, *StaticEnum<ETimedDataInputState>()->GetNameStringByValue((int64)NewState))
```

<a id="sym-914057"></a>

## FTimedDataMonitorChannelEvaluationStateEvent::ToString

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 55 · function

```
FString FTimedDataMonitorChannelEvaluationStateEvent::ToString() const
```

AST · строки 55–58

```
57 Возвращает FString::Printf(TEXT("Channel '%s.%s' is now '%s'."), *InputName, *ChannelName, *StaticEnum<ETimedDataMonitorEvaluationState>()->GetNameStringByValue((int64)NewState))
```

<a id="sym-914058"></a>

## FTimedDataMonitorInputIdentifier::NewIdentifier

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 63 · function

```
FTimedDataMonitorInputIdentifier FTimedDataMonitorInputIdentifier::NewIdentifier()
```

AST · строки 63–68

```
65 Объявляет — FTimedDataMonitorInputIdentifier Item;
66 Записывает в Item.Identifier значение FGuid::NewGuid()
67 Возвращает Item
```

<a id="sym-914059"></a>

## FTimedDataMonitorChannelIdentifier::NewIdentifier

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 74 · function

```
FTimedDataMonitorChannelIdentifier FTimedDataMonitorChannelIdentifier::NewIdentifier()
```

AST · строки 74–79

```
76 Объявляет — FTimedDataMonitorChannelIdentifier Item;
77 Записывает в Item.Identifier значение FGuid::NewGuid()
78 Возвращает Item
```

<a id="sym-914060"></a>

## UTimedDataMonitorSubsystem::FTimeDataInputItem::ResetValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 85 · function

```
void UTimedDataMonitorSubsystem::FTimeDataInputItem::ResetValue()
```

Передаёт управление ChannelIdentifiers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 85–88

```
87 Вызывает ChannelIdentifiers.Reset()
```

<a id="sym-914061"></a>

## UTimedDataMonitorSubsystem::FTimeDataChannelItem::ResetValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 93 · function

```
void UTimedDataMonitorSubsystem::FTimeDataChannelItem::ResetValue()
```

Передаёт управление Statistics.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 93–96

```
95 Вызывает Statistics.Reset()
```

<a id="sym-914062"></a>

## UTimedDataMonitorSubsystem::Initialize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 101 · function

```
void UTimedDataMonitorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 101–113

```
103 Вызывает Super::Initialize(Collection)
105 Объявляет — const bool bInitializeTimedDataMonitor = GConfig->GetBoolOrDefault(TEXT("TimedDataMonitor"), TEXT("bEnableTimedDataMonitor"), true, GEngineIni);
106 Если (bInitializeTimedDataMonitor)
108   Записывает в bRequestSourceListRebuilt значение true
109   Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().OnCollectionChanged().AddUObject(this, &UTimedDataMonitorSubsystem::OnTimedDataSourceCollectionChanged)
110   Вызывает FCoreDelegates::OnEndFrame.AddUObject(this, &UTimedDataMonitorSubsystem::EndFrameCallback)
111   Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UTimedDataMonitorSubsystem::BeginFrameCallback)
```

<a id="sym-914063"></a>

## UTimedDataMonitorSubsystem::Deinitialize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 116 · function

```
void UTimedDataMonitorSubsystem::Deinitialize()
```

AST · строки 116–138

```
118 Объявляет — const bool bInitializeTimedDataMonitor = GConfig->GetBoolOrDefault(TEXT("TimedDataMonitor"), TEXT("bEnableTimedDataMonitor"), true, GEngineIni);
120 Если (bInitializeTimedDataMonitor)
122   Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
123   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
125   Если (ITimeManagementModule::IsAvailable())
127     Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().OnCollectionChanged().RemoveAll(this)
130   Записывает в bRequestSourceListRebuilt значение true
131   Вызывает InputMap.Reset()
132   Вызывает ChannelMap.Reset()
133   Вызывает OnIdentifierListChanged_Delegate.Broadcast()
134   Вызывает OnIdentifierListChanged_Dynamic.Broadcast()
137 Вызывает Super::Deinitialize()
```

<a id="sym-914064"></a>

## UTimedDataMonitorSubsystem::BeginFrameCallback

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 141 · function

```
void UTimedDataMonitorSubsystem::BeginFrameCallback()
```

AST · строки 141–155

```
143 Объявляет — UTimecodeProvider* CurrentTimecodeProvider = GEngine->GetTimecodeProvider();
144 Объявляет — const TOptional<FQualifiedFrameTime> CurrentFrameTimeOffsetted = FApp::GetCurrentFrameTime();
145 Если (CurrentTimecodeProvider == nullptr || CurrentTimecodeProvider->GetSynchronizationState() != ETimecodeProviderSynchronizationState::Synchronized || !CurrentFrameTimeOffsetted.IsSet())
149   Записывает в CachedTimecodeProviderFrameDelayInSeconds значение 0.0f
151 Иначе
153   Записывает в CachedTimecodeProviderFrameDelayInSeconds значение CurrentTimecodeProvider->GetFrameRate().AsInterval() * CurrentTimecodeProvider->FrameDelay
```

<a id="sym-914065"></a>

## UTimedDataMonitorSubsystem::EndFrameCallback

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 157 · function

```
void UTimedDataMonitorSubsystem::EndFrameCallback()
```

AST · строки 157–169

```
159 Объявляет — const bool bUpdateStats = CVarEnableTimedDataMonitorSubsystemStats.GetValueOnGameThread();
160 Если (bUpdateStats)
162   Вызывает UpdateStatFileLoggingState()
163   Вызывает UpdateEvaluationStatistics()
166 Вызывает BuildSourcesListIfNeeded()
167 Вызывает CacheConnectionState()
168 Вызывает CacheEvaluationState()
```

<a id="sym-914066"></a>

## UTimedDataMonitorSubsystem::GetTimedDataInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 171 · function

```
ITimedDataInput * UTimedDataMonitorSubsystem::GetTimedDataInput(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 171–181

```
173 Вызывает BuildSourcesListIfNeeded()
175 Если (FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
177   Возвращает SourceItem->Input
180 Возвращает nullptr
```

<a id="sym-914067"></a>

## UTimedDataMonitorSubsystem::GetTimedDataChannel

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 184 · function

```
ITimedDataInputChannel * UTimedDataMonitorSubsystem::GetTimedDataChannel(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 184–194

```
186 Вызывает BuildSourcesListIfNeeded()
188 Если (FTimeDataChannelItem* ChannelItem = ChannelMap.Find(Identifier))
190   Возвращает ChannelItem->Channel
193 Возвращает nullptr
```

<a id="sym-914068"></a>

## UTimedDataMonitorSubsystem::GetEvaluationTimeOffsetInSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 197 · function

```
float UTimedDataMonitorSubsystem::GetEvaluationTimeOffsetInSeconds(ETimedDataInputEvaluationType EvaluationType)
```

AST · строки 197–215

```
199 Объявляет — float Result = 0.0f;
201 Выбор ветви — switch (EvaluationType)
203   Ветка ETimedDataInputEvaluationType::Timecode
205     Записывает в Result значение CachedTimecodeProviderFrameDelayInSeconds
206     Выходит из ближайшего цикла или switch — break;
208   Ветка ETimedDataInputEvaluationType::PlatformTime
209   Ветка ETimedDataInputEvaluationType::None
210   Ветка default
211     Выходит из ближайшего цикла или switch — break;
214 Возвращает Result
```

<a id="sym-914069"></a>

## UTimedDataMonitorSubsystem::GetEvaluationTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 217 · function

```
double UTimedDataMonitorSubsystem::GetEvaluationTime(ETimedDataInputEvaluationType EvaluationType)
```

AST · строки 217–236

```
219 Объявляет — double Result = 0.0;
220 Выбор ветви — switch (EvaluationType)
222   Ветка ETimedDataInputEvaluationType::Timecode
223     Если (FApp::GetCurrentFrameTime().IsSet())
225       Записывает в Result значение FApp::GetCurrentFrameTime().GetValue().AsSeconds()
227     Выходит из ближайшего цикла или switch — break;
228   Ветка ETimedDataInputEvaluationType::PlatformTime
229     Записывает в Result значение FApp::GetCurrentTime()
230     Выходит из ближайшего цикла или switch — break;
231   Ветка ETimedDataInputEvaluationType::None
232   Ветка default
233     Выходит из ближайшего цикла или switch — break;
235 Возвращает Result
```

<a id="sym-914070"></a>

## UTimedDataMonitorSubsystem::GetAllInputs

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 239 · function

```
TArray<FTimedDataMonitorInputIdentifier> UTimedDataMonitorSubsystem::GetAllInputs()
```

AST · строки 239–246

```
241 Вызывает BuildSourcesListIfNeeded()
243 Объявляет — TArray<FTimedDataMonitorInputIdentifier> Result;
244 Вызывает InputMap.GenerateKeyArray(Result)
245 Возвращает Result
```

<a id="sym-914071"></a>

## UTimedDataMonitorSubsystem::GetAllChannels

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 249 · function

```
TArray<FTimedDataMonitorChannelIdentifier> UTimedDataMonitorSubsystem::GetAllChannels()
```

AST · строки 249–256

```
251 Вызывает BuildSourcesListIfNeeded()
253 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> Result;
254 Вызывает ChannelMap.GenerateKeyArray(Result)
255 Возвращает Result
```

<a id="sym-914072"></a>

## UTimedDataMonitorSubsystem::GetAllEnabledChannels

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 259 · function

```
TArray<FTimedDataMonitorChannelIdentifier> UTimedDataMonitorSubsystem::GetAllEnabledChannels()
```

AST · строки 259–273

```
261 Вызывает BuildSourcesListIfNeeded()
263 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> Result;
264 Вызывает Result.Reset(ChannelMap.Num())
265 Перебор — for (const auto& ChannelMapItt : ChannelMap)
267   Если (ChannelMapItt.Value.bEnabled)
269     Вызывает Result.Add(ChannelMapItt.Key)
272 Возвращает Result
```

<a id="sym-914073"></a>

## UTimedDataMonitorSubsystem::CalibrateLatent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 276 · function

```
void UTimedDataMonitorSubsystem::CalibrateLatent(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,const FTimedDataMonitorCalibrationParameters & CalibrationParameters,FTimedDataMonitorCalibrationResult & Result)
```

AST · строки 276–335

```
278 Операция — struct FCalibrateAction : public FPendingLatentAction { public: FName ExecutionFunction; int32 Linkage; FWeakObjectPtr CallbackTarget; FTimedDataMonitorCalibrationResult& Result; TUniquePtr<FTimedDataMonitorCalibration> Calibration; bool bOnCompleted; FCalibrateAction(const FLatentActionInfo& InLatentInfo, FTimedDataMonitorCalibrationResult& InResult) : FPendingLatentAction() , ExecutionFunction(InLatentInfo.ExecutionFunction) , Linkage(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , Result(InResult) , Calibration(new FTimedDataMonitorCalibration) , bOnCompleted(false) { } virtual void UpdateOperation(FLatentResponse& Response) override { if (bOnCompleted) { Response.FinishAndTriggerIf(true, ExecutionFunction, Linkage, CallbackTarget); } } #if WITH_EDITOR virtual FString GetDescription() const override { return FString::Printf(TEXT("Calibrating.")); } #endif void OnCompleted(FTimedDataMonitorCalibrationResult InResult) { Result = InResult; bOnCompleted = true; } }
321 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
323   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
324   Если (LatentManager.FindExistingAction<FCalibrateAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
326     Объявляет — FCalibrateAction* NewAction = new FCalibrateAction(LatentInfo, Result);
327     Вызывает NewAction->Calibration->CalibrateWithTimecode(CalibrationParameters, FTimedDataMonitorCalibration::FOnCalibrationCompletedSignature::CreateRaw(NewAction, &FCalibrateAction::OnCompleted))
328     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
330   Иначе
332     Вызывает FFrame::KismetExecutionMessage(TEXT("The calibration is already running."), ELogVerbosity::Warning, "CalibrationActionAlreadyStarted")
```

<a id="sym-914074"></a>

## UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::FCalibrateAction

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 288 · function

```
UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::FCalibrateAction(const FLatentActionInfo & InLatentInfo,FTimedDataMonitorCalibrationResult & InResult)
```

AST · строки 288–297

```
289 Инициализирует — : FPendingLatentAction() , ExecutionFunction(InLatentInfo.ExecutionFunction) , Linkage(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , Result(InResult) , Calibration(new FTimedDataMonitorCalibration) , bOnCompleted(false)
296 Пустое тело функции.
```

<a id="sym-914075"></a>

## UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::UpdateOperation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 299 · function

```
void UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 299–305

```
301 Если (bOnCompleted)
303   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, Linkage, CallbackTarget)
```

<a id="sym-914076"></a>

## UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::GetDescription

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 308 · function

```
FString UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::GetDescription() const
```

AST · строки 308–311

```
310 Возвращает FString::Printf(TEXT("Calibrating."))
```

<a id="sym-914077"></a>

## UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::OnCompleted

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 314 · function

```
void UTimedDataMonitorSubsystem::CalibrateLatent::FCalibrateAction::OnCompleted(FTimedDataMonitorCalibrationResult InResult)
```

AST · строки 314–318

```
316 Записывает в Result значение InResult
317 Записывает в bOnCompleted значение true
```

<a id="sym-914078"></a>

## UTimedDataMonitorSubsystem::ApplyTimeCorrection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 338 · function

```
FTimedDataMonitorTimeCorrectionResult UTimedDataMonitorSubsystem::ApplyTimeCorrection(const FTimedDataMonitorInputIdentifier & InputIdentifier,const FTimedDataMonitorTimeCorrectionParameters & TimeCorrectionParameters)
```

Возвращает результат FTimedDataMonitorCalibration::ApplyTimeCorrection с аргументами InputIdentifier, TimeCorrectionParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FTimedDataMonitorCalibration::ApplyTimeCorrection(InputIdentifier, TimeCorrectionParameters)
```

<a id="sym-914079"></a>

## UTimedDataMonitorSubsystem::ResetAllBufferStats

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 344 · function

```
void UTimedDataMonitorSubsystem::ResetAllBufferStats()
```

AST · строки 344–353

```
346 Вызывает BuildSourcesListIfNeeded()
348 Перебор — for (auto& ChannelItt : ChannelMap)
350   Вызывает ChannelItt.Value.Channel->ResetBufferStats()
351   Вызывает ChannelItt.Value.ResetValue()
```

<a id="sym-914080"></a>

## UTimedDataMonitorSubsystem::GetEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 356 · function

```
ETimedDataMonitorEvaluationState UTimedDataMonitorSubsystem::GetEvaluationState()
```

AST · строки 356–359

```
358 Возвращает CachedEvaluationState
```

<a id="sym-914081"></a>

## UTimedDataMonitorSubsystem::DoesInputExist

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 362 · function

```
bool UTimedDataMonitorSubsystem::DoesInputExist(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 362–367

```
364 Вызывает BuildSourcesListIfNeeded()
366 Возвращает InputMap.Contains(Identifier)
```

<a id="sym-914082"></a>

## UTimedDataMonitorSubsystem::GetInputEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 370 · function

```
ETimedDataMonitorInputEnabled UTimedDataMonitorSubsystem::GetInputEnabled(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 370–401

```
372 Вызывает BuildSourcesListIfNeeded()
374 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
376   Объявляет — int32 bCountEnabled = 0;
377   Объявляет — int32 bCountDisabled = 0;
378   Перебор — for (const FTimedDataMonitorChannelIdentifier& Channel : InputItem->ChannelIdentifiers)
380     Если (ChannelMap[Channel].bEnabled)
382       Операция — ++bCountEnabled
383       Если (bCountDisabled > 0)
385         Возвращает ETimedDataMonitorInputEnabled::MultipleValues
388     Иначе
390       Операция — ++bCountDisabled
391       Если (bCountEnabled > 0)
393         Возвращает ETimedDataMonitorInputEnabled::MultipleValues
397   Возвращает bCountEnabled > 0 ? ETimedDataMonitorInputEnabled::Enabled : ETimedDataMonitorInputEnabled::Disabled
400 Возвращает ETimedDataMonitorInputEnabled::Disabled
```

<a id="sym-914083"></a>

## UTimedDataMonitorSubsystem::SetInputEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 404 · function

```
void UTimedDataMonitorSubsystem::SetInputEnabled(const FTimedDataMonitorInputIdentifier & Identifier,bool bInEnabled)
```

AST · строки 404–415

```
406 Вызывает BuildSourcesListIfNeeded()
408 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
410   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelId : InputItem->ChannelIdentifiers)
412     Записывает в ChannelMap[ChannelId].bEnabled значение bInEnabled
```

<a id="sym-914084"></a>

## UTimedDataMonitorSubsystem::GetInputDisplayName

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 418 · function

```
FText UTimedDataMonitorSubsystem::GetInputDisplayName(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 418–428

```
420 Вызывает BuildSourcesListIfNeeded()
422 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
424   Возвращает SourceItem->Input->GetDisplayName()
427 Возвращает FText::GetEmpty()
```

<a id="sym-914085"></a>

## UTimedDataMonitorSubsystem::GetInputChannels

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 431 · function

```
TArray<FTimedDataMonitorChannelIdentifier> UTimedDataMonitorSubsystem::GetInputChannels(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 431–441

```
433 Вызывает BuildSourcesListIfNeeded()
435 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
437   Возвращает SourceItem->ChannelIdentifiers
440 Возвращает TArray<FTimedDataMonitorChannelIdentifier>()
```

<a id="sym-914086"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationType

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 444 · function

```
ETimedDataInputEvaluationType UTimedDataMonitorSubsystem::GetInputEvaluationType(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 444–454

```
446 Вызывает BuildSourcesListIfNeeded()
448 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
450   Возвращает SourceItem->Input->GetEvaluationType()
453 Возвращает ETimedDataInputEvaluationType::None
```

<a id="sym-914087"></a>

## UTimedDataMonitorSubsystem::SetInputEvaluationType

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 457 · function

```
void UTimedDataMonitorSubsystem::SetInputEvaluationType(const FTimedDataMonitorInputIdentifier & Identifier,ETimedDataInputEvaluationType Evaluation)
```

AST · строки 457–465

```
459 Вызывает BuildSourcesListIfNeeded()
461 Если (FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
463   Возвращает SourceItem->Input->SetEvaluationType(Evaluation)
```

<a id="sym-914088"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 468 · function

```
float UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInSeconds(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 468–478

```
470 Вызывает BuildSourcesListIfNeeded()
472 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
474   Возвращает (float)SourceItem->Input->GetEvaluationOffsetInSeconds()
477 Возвращает 0.f
```

<a id="sym-914089"></a>

## UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 481 · function

```
void UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInSeconds(const FTimedDataMonitorInputIdentifier & Identifier,float Offset)
```

AST · строки 481–497

```
483 Вызывает BuildSourcesListIfNeeded()
485 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
487   Если (!SourceItem->Input->SupportsSubFrames())
491     Объявляет — const int32 RoundedFrameOffset = FMath::RoundToInt32(SourceItem->Input->ConvertSecondOffsetInFrameOffset(Offset));
492     Объявляет — const double AlignedSecondsOffset = SourceItem->Input->ConvertFrameOffsetInSecondOffset(RoundedFrameOffset);
493     Возвращает SourceItem->Input->SetEvaluationOffsetInSeconds(AlignedSecondsOffset)
495   Возвращает SourceItem->Input->SetEvaluationOffsetInSeconds(Offset)
```

<a id="sym-914090"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInFrames

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 499 · function

```
float UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInFrames(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 499–509

```
501 Вызывает BuildSourcesListIfNeeded()
503 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
505   Возвращает SourceItem->Input->ConvertSecondOffsetInFrameOffset(SourceItem->Input->GetEvaluationOffsetInSeconds())
508 Возвращает 0.f
```

<a id="sym-914091"></a>

## UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInFrames

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 512 · function

```
void UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInFrames(const FTimedDataMonitorInputIdentifier & Identifier,float Offset)
```

AST · строки 512–520

```
514 Вызывает BuildSourcesListIfNeeded()
516 Если (FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
518   Возвращает SourceItem->Input->SetEvaluationOffsetInSeconds(SourceItem->Input->ConvertFrameOffsetInSecondOffset(Offset))
```

<a id="sym-914092"></a>

## UTimedDataMonitorSubsystem::GetInputFrameRate

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 523 · function

```
FFrameRate UTimedDataMonitorSubsystem::GetInputFrameRate(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 523–533

```
525 Вызывает BuildSourcesListIfNeeded()
527 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
529   Возвращает SourceItem->Input->GetFrameRate()
532 Возвращает ITimedDataInput::UnknownFrameRate
```

<a id="sym-914093"></a>

## UTimedDataMonitorSubsystem::GetInputOldestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 536 · function

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetInputOldestDataTime(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 536–564

```
538 Вызывает BuildSourcesListIfNeeded()
540 Объявляет — FTimedDataChannelSampleTime ResultSampleTime(0.0, FQualifiedFrameTime());
541 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
543   Объявляет — bool bFirstElement = true;
544   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : SourceItem->ChannelIdentifiers)
546     Объявляет — FTimedDataChannelSampleTime OldestSampleTime = ChannelMap[ChannelIdentifier].Channel->GetOldestDataTime();
547     Если (bFirstElement)
549       Записывает в ResultSampleTime значение OldestSampleTime
550       Записывает в bFirstElement значение false
552     Иначе
554       Записывает в ResultSampleTime.PlatformSecond значение FMath::Min(OldestSampleTime.PlatformSecond, ResultSampleTime.PlatformSecond)
555       Если (OldestSampleTime.Timecode.AsSeconds() < ResultSampleTime.Timecode.AsSeconds())
557         Записывает в ResultSampleTime.Timecode значение OldestSampleTime.Timecode
563 Возвращает ResultSampleTime
```

<a id="sym-914094"></a>

## UTimedDataMonitorSubsystem::GetInputNewestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 567 · function

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetInputNewestDataTime(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 567–586

```
569 Вызывает BuildSourcesListIfNeeded()
571 Объявляет — FTimedDataChannelSampleTime ResultSampleTime(0.0, FQualifiedFrameTime());
572 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
574   Перебор — for (FTimedDataMonitorChannelIdentifier ChannelIdentifier : SourceItem->ChannelIdentifiers)
576     Объявляет — FTimedDataChannelSampleTime NewestSampleTime = ChannelMap[ChannelIdentifier].Channel->GetNewestDataTime();
577     Записывает в ResultSampleTime.PlatformSecond значение FMath::Max(NewestSampleTime.PlatformSecond, ResultSampleTime.PlatformSecond)
578     Если (NewestSampleTime.Timecode.AsSeconds() > ResultSampleTime.Timecode.AsSeconds())
580       Записывает в ResultSampleTime.Timecode значение NewestSampleTime.Timecode
585 Возвращает ResultSampleTime
```

<a id="sym-914095"></a>

## UTimedDataMonitorSubsystem::IsDataBufferSizeControlledByInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 589 · function

```
bool UTimedDataMonitorSubsystem::IsDataBufferSizeControlledByInput(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 589–599

```
591 Вызывает BuildSourcesListIfNeeded()
593 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
595   Возвращает SourceItem->Input->IsDataBufferSizeControlledByInput()
598 Возвращает false
```

<a id="sym-914096"></a>

## UTimedDataMonitorSubsystem::GetInputDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 602 · function

```
int32 UTimedDataMonitorSubsystem::GetInputDataBufferSize(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 602–612

```
604 Вызывает BuildSourcesListIfNeeded()
606 Если (const FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
608   Возвращает SourceItem->Input->GetDataBufferSize()
611 Возвращает 0
```

<a id="sym-914097"></a>

## UTimedDataMonitorSubsystem::SetInputDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 615 · function

```
void UTimedDataMonitorSubsystem::SetInputDataBufferSize(const FTimedDataMonitorInputIdentifier & Identifier,int32 BufferSize)
```

AST · строки 615–626

```
617 Вызывает BuildSourcesListIfNeeded()
619 Если (FTimeDataInputItem* SourceItem = InputMap.Find(Identifier))
621   Если (SourceItem->Input->IsDataBufferSizeControlledByInput())
623     Вызывает SourceItem->Input->SetDataBufferSize(BufferSize)
```

<a id="sym-914098"></a>

## UTimedDataMonitorSubsystem::GetInputConnectionState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 628 · function

```
ETimedDataInputState UTimedDataMonitorSubsystem::GetInputConnectionState(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 628–636

```
630 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
632   Возвращает InputItem->CachedConnectionState
635 Возвращает ETimedDataInputState::Disconnected
```

<a id="sym-914099"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 639 · function

```
ETimedDataMonitorEvaluationState UTimedDataMonitorSubsystem::GetInputEvaluationState(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 639–648

```
641 Объявляет — ETimedDataMonitorEvaluationState WorstState = ETimedDataMonitorEvaluationState::Disabled;
642 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
644   Возвращает InputItem->CachedEvaluationState
647 Возвращает WorstState
```

<a id="sym-914100"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 651 · function

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleMean(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 651–666

```
653 Вызывает BuildSourcesListIfNeeded()
655 Объявляет — float WorstNewestMean = 0.f;
656 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
658   Записывает в WorstNewestMean значение TNumericLimits<float>::Lowest()
659   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : InputItem->ChannelIdentifiers)
661     Записывает в WorstNewestMean значение FMath::Max(ChannelMap[ChannelIdentifier].Statistics.NewestSampleDistanceTracker.CurrentMean, WorstNewestMean)
665 Возвращает WorstNewestMean
```

<a id="sym-914101"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 669 · function

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleMean(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 669–684

```
671 Вызывает BuildSourcesListIfNeeded()
673 Объявляет — float WorstOldesttMean = 0.f;
674 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
676   Записывает в WorstOldesttMean значение TNumericLimits<float>::Max()
677   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : InputItem->ChannelIdentifiers)
679     Записывает в WorstOldesttMean значение FMath::Min(ChannelMap[ChannelIdentifier].Statistics.OldestSampleDistanceTracker.CurrentMean, WorstOldesttMean)
683 Возвращает WorstOldesttMean
```

<a id="sym-914102"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 687 · function

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleStandardDeviation(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 687–701

```
689 Вызывает BuildSourcesListIfNeeded()
691 Объявляет — float WorstNewestSSD = 0.f;
692 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
694   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : InputItem->ChannelIdentifiers)
696     Записывает в WorstNewestSSD значение FMath::Max(ChannelMap[ChannelIdentifier].Statistics.NewestSampleDistanceTracker.CurrentSTD, WorstNewestSSD)
700 Возвращает WorstNewestSSD
```

<a id="sym-914103"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 704 · function

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleStandardDeviation(const FTimedDataMonitorInputIdentifier & Identifier)
```

AST · строки 704–718

```
706 Вызывает BuildSourcesListIfNeeded()
708 Объявляет — float WorstOldestSSD = 0.f;
709 Если (const FTimeDataInputItem* InputItem = InputMap.Find(Identifier))
711   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : InputItem->ChannelIdentifiers)
713     Записывает в WorstOldestSSD значение FMath::Max(ChannelMap[ChannelIdentifier].Statistics.OldestSampleDistanceTracker.CurrentSTD, WorstOldestSSD)
717 Возвращает WorstOldestSSD
```

<a id="sym-914104"></a>

## UTimedDataMonitorSubsystem::DoesChannelExist

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 721 · function

```
bool UTimedDataMonitorSubsystem::DoesChannelExist(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 721–726

```
723 Вызывает BuildSourcesListIfNeeded()
725 Возвращает ChannelMap.Contains(Identifier)
```

<a id="sym-914105"></a>

## UTimedDataMonitorSubsystem::IsChannelEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 729 · function

```
bool UTimedDataMonitorSubsystem::IsChannelEnabled(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 729–739

```
731 Вызывает BuildSourcesListIfNeeded()
733 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
735   Возвращает SourceItem->bEnabled
738 Возвращает false
```

<a id="sym-914106"></a>

## UTimedDataMonitorSubsystem::SetChannelEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 742 · function

```
void UTimedDataMonitorSubsystem::SetChannelEnabled(const FTimedDataMonitorChannelIdentifier & Identifier,bool bInEnabled)
```

AST · строки 742–750

```
744 Вызывает BuildSourcesListIfNeeded()
746 Если (FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
748   Записывает в SourceItem->bEnabled значение bInEnabled
```

<a id="sym-914107"></a>

## UTimedDataMonitorSubsystem::GetChannelInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 753 · function

```
FTimedDataMonitorInputIdentifier UTimedDataMonitorSubsystem::GetChannelInput(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 753–763

```
755 Вызывает BuildSourcesListIfNeeded()
757 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
759   Возвращает SourceItem->InputIdentifier
762 Возвращает FTimedDataMonitorInputIdentifier()
```

<a id="sym-914108"></a>

## UTimedDataMonitorSubsystem::GetChannelDisplayName

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 766 · function

```
FText UTimedDataMonitorSubsystem::GetChannelDisplayName(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 766–776

```
768 Вызывает BuildSourcesListIfNeeded()
770 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
772   Возвращает SourceItem->Channel->GetDisplayName()
775 Возвращает FText::GetEmpty()
```

<a id="sym-914109"></a>

## UTimedDataMonitorSubsystem::GetChannelConnectionState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 779 · function

```
ETimedDataInputState UTimedDataMonitorSubsystem::GetChannelConnectionState(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 779–787

```
781 Если (const FTimeDataChannelItem* ChannelItem = ChannelMap.Find(Identifier))
783   Возвращает ChannelItem->CachedConnectionState
786 Возвращает ETimedDataInputState::Disconnected
```

<a id="sym-914110"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 790 · function

```
ETimedDataMonitorEvaluationState UTimedDataMonitorSubsystem::GetChannelEvaluationState(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 790–798

```
792 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
794   Возвращает SourceItem->CachedEvaluationState
797 Возвращает ETimedDataMonitorEvaluationState::Disabled
```

<a id="sym-914111"></a>

## UTimedDataMonitorSubsystem::GetChannelOldestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 801 · function

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetChannelOldestDataTime(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 801–811

```
803 Вызывает BuildSourcesListIfNeeded()
805 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
807   Возвращает SourceItem->Channel->GetOldestDataTime()
810 Возвращает FTimedDataChannelSampleTime()
```

<a id="sym-914112"></a>

## UTimedDataMonitorSubsystem::GetChannelNewestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 814 · function

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetChannelNewestDataTime(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 814–824

```
816 Вызывает BuildSourcesListIfNeeded()
818 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
820   Возвращает SourceItem->Channel->GetNewestDataTime()
823 Возвращает FTimedDataChannelSampleTime()
```

<a id="sym-914113"></a>

## UTimedDataMonitorSubsystem::GetChannelFrameDataTimes

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 827 · function

```
TArray<FTimedDataChannelSampleTime> UTimedDataMonitorSubsystem::GetChannelFrameDataTimes(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 827–839

```
829 Вызывает BuildSourcesListIfNeeded()
831 Объявляет — TArray<FTimedDataChannelSampleTime> SampleTimes;
833 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
835   Записывает в SampleTimes значение SourceItem->Channel->GetDataTimes()
838 Возвращает SampleTimes
```

<a id="sym-914114"></a>

## UTimedDataMonitorSubsystem::GetChannelNumberOfSamples

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 842 · function

```
int32 UTimedDataMonitorSubsystem::GetChannelNumberOfSamples(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 842–852

```
844 Вызывает BuildSourcesListIfNeeded()
846 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
848   Возвращает SourceItem->Channel->GetNumberOfSamples()
851 Возвращает 0
```

<a id="sym-914115"></a>

## UTimedDataMonitorSubsystem::GetChannelDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 855 · function

```
int32 UTimedDataMonitorSubsystem::GetChannelDataBufferSize(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 855–872

```
857 Вызывает BuildSourcesListIfNeeded()
859 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
861   Если (InputMap[SourceItem->InputIdentifier].Input->IsDataBufferSizeControlledByInput())
863     Возвращает InputMap[SourceItem->InputIdentifier].Input->GetDataBufferSize()
865   Иначе
867     Возвращает SourceItem->Channel->GetDataBufferSize()
871 Возвращает 0
```

<a id="sym-914116"></a>

## UTimedDataMonitorSubsystem::SetChannelDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 875 · function

```
void UTimedDataMonitorSubsystem::SetChannelDataBufferSize(const FTimedDataMonitorChannelIdentifier & Identifier,int32 BufferSize)
```

AST · строки 875–886

```
877 Вызывает BuildSourcesListIfNeeded()
879 Если (FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
881   Если (!InputMap[SourceItem->InputIdentifier].Input->IsDataBufferSizeControlledByInput())
883     Вызывает SourceItem->Channel->SetDataBufferSize(BufferSize)
```

<a id="sym-914117"></a>

## UTimedDataMonitorSubsystem::GetChannelBufferUnderflowStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 889 · function

```
int32 UTimedDataMonitorSubsystem::GetChannelBufferUnderflowStat(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 889–899

```
891 Вызывает BuildSourcesListIfNeeded()
893 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
895   Возвращает SourceItem->Channel->GetBufferUnderflowStat()
898 Возвращает 0
```

<a id="sym-914118"></a>

## UTimedDataMonitorSubsystem::GetChannelBufferOverflowStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 901 · function

```
int32 UTimedDataMonitorSubsystem::GetChannelBufferOverflowStat(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 901–911

```
903 Вызывает BuildSourcesListIfNeeded()
905 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
907   Возвращает SourceItem->Channel->GetBufferOverflowStat()
910 Возвращает 0
```

<a id="sym-914119"></a>

## UTimedDataMonitorSubsystem::GetChannelFrameDroppedStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 913 · function

```
int32 UTimedDataMonitorSubsystem::GetChannelFrameDroppedStat(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 913–923

```
915 Вызывает BuildSourcesListIfNeeded()
917 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
919   Возвращает SourceItem->Channel->GetFrameDroppedStat()
922 Возвращает 0
```

<a id="sym-914120"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 925 · function

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleMean(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 925–935

```
927 Вызывает BuildSourcesListIfNeeded()
929 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
931   Возвращает SourceItem->Statistics.NewestSampleDistanceTracker.CurrentMean
934 Возвращает 0.0f
```

<a id="sym-914121"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 937 · function

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleMean(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 937–947

```
939 Вызывает BuildSourcesListIfNeeded()
941 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
943   Возвращает SourceItem->Statistics.OldestSampleDistanceTracker.CurrentMean
946 Возвращает 0.0f
```

<a id="sym-914122"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 949 · function

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleStandardDeviation(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 949–959

```
951 Вызывает BuildSourcesListIfNeeded()
953 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
955   Возвращает SourceItem->Statistics.NewestSampleDistanceTracker.CurrentSTD
958 Возвращает 0.0f
```

<a id="sym-914123"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 961 · function

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleStandardDeviation(const FTimedDataMonitorChannelIdentifier & Identifier)
```

AST · строки 961–971

```
963 Вызывает BuildSourcesListIfNeeded()
965 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
967   Возвращает SourceItem->Statistics.OldestSampleDistanceTracker.CurrentSTD
970 Возвращает 0.0f
```

<a id="sym-914124"></a>

## UTimedDataMonitorSubsystem::GetChannelLastEvaluationDataStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 973 · function

```
void UTimedDataMonitorSubsystem::GetChannelLastEvaluationDataStat(const FTimedDataMonitorChannelIdentifier & Identifier,FTimedDataInputEvaluationData & Result)
```

AST · строки 973–981

```
975 Вызывает BuildSourcesListIfNeeded()
977 Если (const FTimeDataChannelItem* SourceItem = ChannelMap.Find(Identifier))
979   Вызывает SourceItem->Channel->GetLastEvaluationData(Result)
```

<a id="sym-914125"></a>

## UTimedDataMonitorSubsystem::BuildSourcesListIfNeeded

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 983 · function

```
void UTimedDataMonitorSubsystem::BuildSourcesListIfNeeded()
```

AST · строки 983–1099

```
985 Если (bRequestSourceListRebuilt)
987   Если (!ITimeManagementModule::IsAvailable())
989     Вызывает InputMap.Reset()
990     Вызывает ChannelMap.Reset()
992   Иначе
994     Записывает в bRequestSourceListRebuilt значение false
996     Объявляет — const TArray<ITimedDataInput*>& TimedDataInputs = ITimeManagementModule::Get().GetTimedDataInputCollection().GetInputs();
1000     Объявляет — TArray<FTimedDataMonitorInputIdentifier> PreviousInputList;
1001     Вызывает InputMap.GenerateKeyArray(PreviousInputList)
1003     Перебор — for (ITimedDataInput* TimedData : TimedDataInputs)
1005       Если (TimedData == nullptr)
1007         Переходит к следующей итерации — continue;
1010       Объявляет — FTimedDataMonitorInputIdentifier FoundIdentifier;
1011       Перебор — for (const auto& Itt : InputMap)
1013         Если (Itt.Value.Input == TimedData)
1015           Записывает в FoundIdentifier значение Itt.Key
1019       Если (FoundIdentifier.IsValid())
1021         Вызывает PreviousInputList.RemoveSingleSwap(FoundIdentifier)
1022         Вызывает InputMap[FoundIdentifier].ResetValue()
1024       Иначе
1027         Объявляет — FTimeDataInputItem NewInput;
1028         Записывает в NewInput.Input значение TimedData
1029         Вызывает InputMap.Add(FTimedDataMonitorInputIdentifier::NewIdentifier(), MoveTemp(NewInput))
1034     Перебор — for (const FTimedDataMonitorInputIdentifier& Old : PreviousInputList)
1036       Вызывает InputMap.Remove(Old)
1042     Объявляет — TArray<FTimedDataMonitorChannelIdentifier> PreviousChannelList;
1043     Вызывает ChannelMap.GenerateKeyArray(PreviousChannelList)
1045     Перебор — for (auto& InputItt : InputMap)
1047       Объявляет — TArray<FTimedDataMonitorChannelIdentifier> OldChannelIdentifiers = InputItt.Value.ChannelIdentifiers;
1048       Объявляет — TArray<ITimedDataInputChannel*> NewChannels = InputItt.Value.Input->GetChannels();
1049       Перебор — for (ITimedDataInputChannel* Channel : NewChannels)
1051         Если (Channel == nullptr)
1053           Переходит к следующей итерации — continue;
1056         Объявляет — FTimedDataMonitorChannelIdentifier FoundIdentifier;
1057         Перебор — for (const auto& ChannelItt : ChannelMap)
1059           Если (ChannelItt.Value.Channel == Channel)
1061             Записывает в FoundIdentifier значение ChannelItt.Key
1065         Если (FoundIdentifier.IsValid())
1067           Вызывает PreviousChannelList.RemoveSingleSwap(FoundIdentifier)
1068           Вызывает OldChannelIdentifiers.RemoveSingleSwap(FoundIdentifier)
1069           Вызывает InputItt.Value.ChannelIdentifiers.AddUnique(FoundIdentifier)
1070           Вызывает ChannelMap[FoundIdentifier].ResetValue()
1072         Иначе
1074           Записывает в FoundIdentifier значение FTimedDataMonitorChannelIdentifier::NewIdentifier()
1076           Объявляет — FTimeDataChannelItem NewChannel;
1077           Записывает в NewChannel.Channel значение Channel
1078           Вызывает ChannelMap.Add(FoundIdentifier, MoveTemp(NewChannel))
1081         Записывает в ChannelMap[FoundIdentifier].InputIdentifier значение InputItt.Key
1082         Вызывает InputItt.Value.ChannelIdentifiers.AddUnique(FoundIdentifier)
1085       Перебор — for (const FTimedDataMonitorChannelIdentifier& Old : OldChannelIdentifiers)
1087         Вызывает InputItt.Value.ChannelIdentifiers.RemoveSingleSwap(Old)
1092     Перебор — for (const FTimedDataMonitorChannelIdentifier& Old : PreviousChannelList)
1094       Вызывает ChannelMap.Remove(Old)
```

<a id="sym-914126"></a>

## UTimedDataMonitorSubsystem::OnTimedDataSourceCollectionChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1102 · function

```
void UTimedDataMonitorSubsystem::OnTimedDataSourceCollectionChanged()
```

AST · строки 1102–1144

```
1104 Записывает в bRequestSourceListRebuilt значение true
1106 Объявляет — bool bCallDelegate = false;
1109 Объявляет — const TArray<ITimedDataInput*>& TimedDataInputs = ITimeManagementModule::Get().GetTimedDataInputCollection().GetInputs();
1110 Объявляет — TArray<FTimedDataMonitorInputIdentifier, TInlineAllocator<4>> InputToRemove;
1111 Перебор — for (const auto& Itt : InputMap)
1113   Если (!TimedDataInputs.Contains(Itt.Value.Input))
1115     Вызывает InputToRemove.Add(Itt.Key)
1118 Перебор — for (const FTimedDataMonitorInputIdentifier& Id : InputToRemove)
1120   Записывает в bCallDelegate значение true
1121   Вызывает InputMap.Remove(Id)
1126 Объявляет — const TArray<ITimedDataInputChannel*>& TimedDataChannels = ITimeManagementModule::Get().GetTimedDataInputCollection().GetChannels();
1127 Объявляет — TArray<FTimedDataMonitorChannelIdentifier, TInlineAllocator<4>> ChannelToRemove;
1128 Перебор — for (const auto& Itt : ChannelMap)
1130   Если (!TimedDataChannels.Contains(Itt.Value.Channel))
1132     Вызывает ChannelToRemove.Add(Itt.Key)
1135 Перебор — for (const FTimedDataMonitorChannelIdentifier& Id : ChannelToRemove)
1137   Записывает в bCallDelegate значение true
1138   Вызывает ChannelMap.Remove(Id)
1142 Вызывает OnIdentifierListChanged_Delegate.Broadcast()
1143 Вызывает OnIdentifierListChanged_Dynamic.Broadcast()
```

<a id="sym-914127"></a>

## UTimedDataMonitorSubsystem::CacheEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1146 · function

```
void UTimedDataMonitorSubsystem::CacheEvaluationState()
```

AST · строки 1146–1190

```
1149 Объявляет — ETimedDataMonitorEvaluationState SystemWorstState = ETimedDataMonitorEvaluationState::Disabled;
1153 Перебор — for (auto& InputItt : InputMap)
1155   Объявляет — bool bHasAtLeastOneItem = false;
1156   Объявляет — FTimeDataInputItem& InputItem = InputItt.Value;
1159   Объявляет — ETimedDataMonitorEvaluationState InputWorstState = ETimedDataMonitorEvaluationState::Disabled;
1161   Если (InputItem.ChannelIdentifiers.Num() > 0 && InputItem.Input->GetEvaluationType() != ETimedDataInputEvaluationType::None)
1163     Перебор — for (FTimedDataMonitorChannelIdentifier& ChannelIdentifier : InputItem.ChannelIdentifiers)
1165       Объявляет — FTimeDataChannelItem& ChannelItem = ChannelMap[ChannelIdentifier];
1166       Вызывает CacheChannelEvaluationState(ChannelItem)
1169       Если ((uint8)ChannelItem.CachedEvaluationState < (uint8)InputWorstState)
1171         Записывает в InputWorstState значение ChannelItem.CachedEvaluationState
1176   Записывает в InputItem.CachedEvaluationState значение InputWorstState
1179   Если ((uint8)InputWorstState < (uint8)SystemWorstState)
1181     Записывает в SystemWorstState значение InputWorstState
1186 Если (SystemWorstState != CachedEvaluationState)
1188   Записывает в CachedEvaluationState значение SystemWorstState
```

<a id="sym-914128"></a>

## UTimedDataMonitorSubsystem::CacheConnectionState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1192 · function

```
void UTimedDataMonitorSubsystem::CacheConnectionState()
```

AST · строки 1192–1244

```
1195 Объявляет — ETimedDataInputState SystemWorstState = ETimedDataInputState::Connected;
1199 Если (InputMap.Num() > 0)
1201   Перебор — for (auto& InputItt : InputMap)
1203     Объявляет — bool bHasAtLeastOneItem = false;
1204     Объявляет — FTimeDataInputItem& InputItem = InputItt.Value;
1205     Объявляет — ETimedDataInputState InputWorstState = ETimedDataInputState::Connected;
1207     Перебор — for (FTimedDataMonitorChannelIdentifier& ChannelIdentifier : InputItem.ChannelIdentifiers)
1209       Объявляет — FTimeDataChannelItem& ChannelItem = ChannelMap[ChannelIdentifier];
1211       Объявляет — const ETimedDataInputState NewChannelState = ChannelItem.Channel->GetState();
1214       Если (ChannelItem.bEnabled)
1216         Записывает в bHasAtLeastOneItem значение true
1218         Если ((uint8)NewChannelState < (uint8)InputWorstState)
1220           Записывает в InputWorstState значение NewChannelState
1224         Если (NewChannelState != ChannelItem.CachedConnectionState)
1226           Вызывает IStageDataProvider::SendMessage<FTimedDataMonitorChannelConnectionStateEvent>(EStageMessageFlags::Reliable, NewChannelState, InputItem.Input->GetDisplayName().ToString(), ChannelItem.Channel->GetDisplayName().ToString())
1230       Записывает в ChannelItem.CachedConnectionState значение NewChannelState
1233     Записывает в InputItem.CachedConnectionState значение InputWorstState
1236     Если (bHasAtLeastOneItem && (uint8)InputWorstState < (uint8)SystemWorstState)
1238       Записывает в SystemWorstState значение InputWorstState
1243 Записывает в CachedConnectionState значение SystemWorstState
```

<a id="sym-914129"></a>

## UTimedDataMonitorSubsystem::CacheChannelEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1246 · function

```
void UTimedDataMonitorSubsystem::CacheChannelEvaluationState(FTimeDataChannelItem & ChannelItem)
```

AST · строки 1246–1279

```
1248 Объявляет — ETimedDataMonitorEvaluationState NewState;
1249 Объявляет — const ITimedDataInput* Input = InputMap[ChannelItem.InputIdentifier].Input;
1250 Вызывает check(Input)
1252 Если (ChannelItem.Channel->GetState() != ETimedDataInputState::Connected || !ChannelItem.bEnabled)
1254   Записывает в NewState значение ETimedDataMonitorEvaluationState::Disabled
1256 Иначе
1256   Если (ChannelItem.Channel->GetNumberOfSamples() <= 0)
1258     Записывает в NewState значение ETimedDataMonitorEvaluationState::NoSample
1260   Иначе
1262     Объявляет — const ETimedDataInputEvaluationType EvaluationType = Input->GetEvaluationType();
1263     Объявляет — const double EvaluationOffset = Input->GetEvaluationOffsetInSeconds();
1264     Объявляет — const double OldestSampleTime = ChannelItem.Channel->GetOldestDataTime().AsSeconds(EvaluationType);
1265     Объявляет — const double NewstedSampleTime = ChannelItem.Channel->GetNewestDataTime().AsSeconds(EvaluationType);
1266     Объявляет — const double EvaluationTime = GetEvaluationTime(EvaluationType);
1267     Объявляет — const double OffsettedEvaluationTime = EvaluationTime - EvaluationOffset;
1268     Объявляет — const bool bIsInRange = (FMath::IsNearlyEqual(OffsettedEvaluationTime, OldestSampleTime) || OffsettedEvaluationTime >= OldestSampleTime) && (FMath::IsNearlyEqual(OffsettedEvaluationTime, NewstedSampleTime) || OffsettedEvaluationTime <= NewstedSampleTime);
1270     Записывает в NewState значение bIsInRange ? ETimedDataMonitorEvaluationState::InsideRange : ETimedDataMonitorEvaluationState::OutsideRange
1273 Если (NewState != ChannelItem.CachedEvaluationState)
1275   Вызывает IStageDataProvider::SendMessage<FTimedDataMonitorChannelEvaluationStateEvent>(EStageMessageFlags::Reliable, NewState, Input->GetDisplayName().ToString(), ChannelItem.Channel->GetDisplayName().ToString())
1278 Записывает в ChannelItem.CachedEvaluationState значение NewState
```

<a id="sym-914130"></a>

## UTimedDataMonitorSubsystem::UpdateEvaluationStatistics

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1281 · function

```
void UTimedDataMonitorSubsystem::UpdateEvaluationStatistics()
```

AST · строки 1281–1307

```
1283 Вызывает BuildSourcesListIfNeeded()
1285 Перебор — for (TPair<FTimedDataMonitorChannelIdentifier, FTimeDataChannelItem>& Item : ChannelMap)
1287   Если (Item.Value.bEnabled)
1289     Объявляет — FTimedDataInputEvaluationData Data;
1290     Вызывает GetChannelLastEvaluationDataStat(Item.Key, Data)
1293     Объявляет — const ITimedDataInput* Input = InputMap[Item.Value.InputIdentifier].Input;
1294     Объявляет — const ETimedDataInputEvaluationType EvaluationType = Input->GetEvaluationType();
1296     Объявляет — const float EvalutionOffset = GetEvaluationTimeOffsetInSeconds(EvaluationType);
1297     Объявляет — const float TotalTimeOffset = GetInputEvaluationOffsetInSeconds(Item.Value.InputIdentifier) + EvalutionOffset;
1298     Объявляет — const int32 BufferSize = Input->IsDataBufferSizeControlledByInput() ? Input->GetDataBufferSize() : Item.Value.Channel->GetDataBufferSize();
1299     Вызывает Item.Value.Statistics.CacheSettings(EvaluationType, TotalTimeOffset, BufferSize)
1302     Вызывает Item.Value.Statistics.Update(Data.DistanceToOldestSampleSeconds, Data.DistanceToNewestSampleSeconds)
1304     Вызывает AddStatisticLogEntry(Item)
```

<a id="sym-914131"></a>

## UTimedDataMonitorSubsystem::UpdateStatFileLoggingState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1309 · function

```
void UTimedDataMonitorSubsystem::UpdateStatFileLoggingState()
```

AST · строки 1309–1340

```
1311 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1312   Если (bHasStatFileLoggingStarted)
1314     Если (!bIsTimedDataStatFileLoggingStarted)
1316       Объявляет — const FDateTime NowTime;
1317       Объявляет — const FString CurrentTimeString = FDateTime::Now().ToString();
1318       Объявляет — const FString OutputDirectory = FPaths::Combine(*FPaths::ProjectDir(), TEXT("Saved"), TEXT("TimedDataMonitor"));
1321       Перебор — for (TPair<FTimedDataMonitorChannelIdentifier, FChannelStatisticLogging>& Item : StatLoggingMap)
1323         Объявляет — const FString Filename = FString::Printf(TEXT("%s_%s.csv"), *CurrentTimeString, *Item.Value.ChannelName);
1324         Объявляет — const FString FullyQualifiedFileNameFilename = FPaths::Combine(OutputDirectory, Filename);
1325         Вызывает FFileHelper::SaveStringArrayToFile(Item.Value.Entries, *FullyQualifiedFileNameFilename)
1328       Записывает в bHasStatFileLoggingStarted значение false
1331   Иначе
1333     Если (bIsTimedDataStatFileLoggingStarted)
1335       Записывает в bHasStatFileLoggingStarted значение true
1336       Вызывает StatLoggingMap.Empty()
```

<a id="sym-914132"></a>

## UTimedDataMonitorSubsystem::AddStatisticLogEntry

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1342 · function

```
void UTimedDataMonitorSubsystem::AddStatisticLogEntry(const TPair<FTimedDataMonitorChannelIdentifier,FTimeDataChannelItem> & ChannelEntry)
```

AST · строки 1342–1377

```
1344 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1345   Если (bHasStatFileLoggingStarted)
1347     Объявляет — const ITimedDataInput* Input = InputMap[ChannelEntry.Value.InputIdentifier].Input;
1348     Вызывает check(Input)
1349     Объявляет — const ETimedDataInputEvaluationType EvaluationType = Input->GetEvaluationType();
1351     Объявляет — FTimedDataInputEvaluationData Data;
1352     Вызывает GetChannelLastEvaluationDataStat(ChannelEntry.Key, Data)
1354     Объявляет — FChannelStatisticLogging& ChannelStats = StatLoggingMap.FindOrAdd(ChannelEntry.Key);
1355     Если (ChannelStats.Entries.Num() <= 0)
1357       Записывает в ChannelStats.ChannelName значение ChannelMap[ChannelEntry.Key].Channel->GetDisplayName().ToString()
1358       Объявляет — const FString Header = TEXT("SampleCount, EvaluationTime,OldestSampleTime, OldestDistance, OldestDistanceMean, OldestDistanceVariance, NewestSampleTime, NewestDistance, NewestDistanceMean, NewestDistanceVariance");
1359       Вызывает ChannelStats.Entries.Emplace(Header)
1362     Объявляет — FString NewEntry = FString::Printf(TEXT("%d,%0.8f,%0.8f,%0.8f,%0.8f,%0.8f,%0.8f,%0.8f,%0.8f,%0.8f") , ChannelEntry.Value.Statistics.NewestSampleDistanceTracker.SampleCount , GetEvaluationTime(EvaluationType) , ChannelEntry.Value.Channel->GetOldestDataTime().AsSeconds(EvaluationType) , Data.DistanceToOldestSampleSeconds , ChannelEntry.Value.Statistics.OldestSampleDistanceTracker.CurrentMean , ChannelEntry.Value.Statistics.OldestSampleDistanceTracker.CurrentVariance , ChannelEntry.Value.Channel->GetNewestDataTime().AsSeconds(EvaluationType) , Data.DistanceToNewestSampleSeconds , ChannelEntry.Value.Statistics.NewestSampleDistanceTracker.CurrentMean , ChannelEntry.Value.Statistics.NewestSampleDistanceTracker.CurrentVariance );
1374     Вызывает ChannelStats.Entries.Emplace(MoveTemp(NewEntry))
```

<a id="sym-914133"></a>

## FTimedDataChannelEvaluationStatistics::CacheSettings

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1379 · function

```
void FTimedDataChannelEvaluationStatistics::CacheSettings(ETimedDataInputEvaluationType EvaluationType,float TimeOffset,int32 BufferSize)
```

AST · строки 1379–1394

```
1381 Если (EvaluationType != CachedEvaluationType)
1383   Вызывает OldestSampleDistanceTracker.Reset()
1384   Вызывает NewestSampleDistanceTracker.Reset()
1387 Записывает в CachedEvaluationType значение EvaluationType
1390 Записывает в NextTickOffset значение TimeOffset - CachedOffset
1392 Записывает в CachedOffset значение TimeOffset
1393 Записывает в CachedBufferSize значение BufferSize
```

<a id="sym-914134"></a>

## FTimedDataChannelEvaluationStatistics::Update

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1396 · function

```
void FTimedDataChannelEvaluationStatistics::Update(float DistanceToOldest,float DistanceToNewest)
```

AST · строки 1396–1403

```
1399 Вызывает OldestSampleDistanceTracker.Update(DistanceToOldest, -NextTickOffset)
1400 Вызывает NewestSampleDistanceTracker.Update(DistanceToNewest, NextTickOffset)
1402 Записывает в NextTickOffset значение 0.0f
```

<a id="sym-914135"></a>

## FTimedDataChannelEvaluationStatistics::Reset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1405 · function

```
void FTimedDataChannelEvaluationStatistics::Reset()
```

AST · строки 1405–1409

```
1407 Вызывает OldestSampleDistanceTracker.Reset()
1408 Вызывает NewestSampleDistanceTracker.Reset()
```

<a id="sym-914136"></a>

## FExponentialMeanVarianceTracker::Reset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1411 · function

```
void FExponentialMeanVarianceTracker::Reset()
```

AST · строки 1411–1418

```
1413 Записывает в SampleCount значение 0
1414 Записывает в CurrentMean значение 0.0f
1415 Записывает в CurrentVariance значение 0.0f
1416 Записывает в CurrentSTD значение 0.0f
1417 Записывает в Alpha значение CVarTimedDataStatisticsWeight.GetValueOnGameThread()
```

<a id="sym-914137"></a>

## FExponentialMeanVarianceTracker::Update

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Private/TimedDataMonitorSubsystem.cpp, строка 1420 · function

```
void FExponentialMeanVarianceTracker::Update(float NewValue,float MeanOffset)
```

AST · строки 1420–1444

```
1424 Если (SampleCount > 0)
1426   Объявляет — const float Beta = 1.0f - Alpha;
1427   Объявляет — const float BetaMean = Beta * (MeanOffset + CurrentMean);
1428   Объявляет — const float MeanAddition = NewValue * Alpha;
1429   Объявляет — const float VarianceIncrement = Alpha * FMath::Square(NewValue - (CurrentMean + MeanOffset));
1430   Записывает в CurrentMean значение BetaMean + MeanAddition
1431   Записывает в CurrentVariance значение Beta * (CurrentVariance + VarianceIncrement)
1433 Иначе
1436   Записывает в CurrentMean значение NewValue
1437   Записывает в CurrentVariance значение 0.0f
1440 Записывает в LastValue значение NewValue
1442 Записывает в CurrentSTD значение FMath::Sqrt(CurrentVariance)
1443 Операция — ++SampleCount
```

<a id="sym-914138"></a>

## FTimedDataMonitorCalibration::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 161 · prototype

```
FTimedDataMonitorCalibration::DECLARE_DELEGATE_OneParam(FOnCalibrationCompletedSignature,FTimedDataMonitorCalibrationResult)
```

Явное объявление · строки 161–161

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCalibrationCompletedSignature,FTimedDataMonitorCalibrationResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-914139"></a>

## FTimedDataMonitorCalibration::~FTimedDataMonitorCalibration

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 164 · prototype

```
UE_API FTimedDataMonitorCalibration::~FTimedDataMonitorCalibration()
```

[Разбор связанной реализации](symbols-0915.md#sym-914044)

<a id="sym-914140"></a>

## FTimedDataMonitorCalibration::Reset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 166 · prototype

```
UE_API void FTimedDataMonitorCalibration::Reset()
```

[Разбор связанной реализации](symbols-0915.md#sym-914045)

<a id="sym-914141"></a>

## FTimedDataMonitorCalibration::IsRunning

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 167 · prototype

```
UE_API bool FTimedDataMonitorCalibration::IsRunning() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914046)

<a id="sym-914142"></a>

## FTimedDataMonitorCalibration::CalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 168 · prototype

```
UE_API void FTimedDataMonitorCalibration::CalibrateWithTimecode(const FTimedDataMonitorCalibrationParameters & Parameters,FOnCalibrationCompletedSignature OnCompleted)
```

[Разбор связанной реализации](symbols-0915.md#sym-914047)

<a id="sym-914143"></a>

## FTimedDataMonitorCalibration::CalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 170 · prototype

```
UE_API FTimedDataMonitorCalibrationResult FTimedDataMonitorCalibration::CalibrateWithTimecode(const FTimedDataMonitorCalibrationParameters & CalibrationParameters)
```

[Разбор связанной реализации](symbols-0915.md#sym-914050)

<a id="sym-914144"></a>

## FTimedDataMonitorCalibration::ApplyTimeCorrection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 171 · prototype

```
UE_API FTimedDataMonitorTimeCorrectionResult FTimedDataMonitorCalibration::ApplyTimeCorrection(const FTimedDataMonitorInputIdentifier & Identifier,const FTimedDataMonitorTimeCorrectionParameters & TimeCorrectionParameters)
```

[Разбор связанной реализации](symbols-0915.md#sym-914051)

<a id="sym-914145"></a>

## FTimedDataMonitorCalibration::RunCalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 174 · prototype

```
UE_API bool FTimedDataMonitorCalibration::RunCalibrateWithTimecode(float)
```

[Разбор связанной реализации](symbols-0915.md#sym-914049)

<a id="sym-914146"></a>

## FTimedDataMonitorCalibration::RunCalibrateWithTimecode_CheckForReset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorCalibration.h, строка 175 · prototype

```
UE_API bool FTimedDataMonitorCalibration::RunCalibrateWithTimecode_CheckForReset(float)
```

[Разбор связанной реализации](symbols-0915.md#sym-914048)

<a id="sym-914147"></a>

## FTimedDataMonitorChannelConnectionStateEvent::FTimedDataMonitorChannelConnectionStateEvent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 42 · prototype

```
FTimedDataMonitorChannelConnectionStateEvent::FTimedDataMonitorChannelConnectionStateEvent()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914148"></a>

## FTimedDataMonitorChannelConnectionStateEvent::FTimedDataMonitorChannelConnectionStateEvent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 43 · function

```
FTimedDataMonitorChannelConnectionStateEvent::FTimedDataMonitorChannelConnectionStateEvent(ETimedDataInputState InNewState,const FString & InInputName,const FString & InChannelName)
```

AST · строки 43–47

```
44 Инициализирует — : NewState(InNewState) , InputName(InInputName) , ChannelName(InChannelName)
47 Пустое тело функции.
```

<a id="sym-914149"></a>

## FTimedDataMonitorChannelConnectionStateEvent::ToString

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 49 · prototype

```
FString FTimedDataMonitorChannelConnectionStateEvent::ToString() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914056)

<a id="sym-914150"></a>

## FTimedDataMonitorChannelEvaluationStateEvent::FTimedDataMonitorChannelEvaluationStateEvent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 70 · prototype

```
FTimedDataMonitorChannelEvaluationStateEvent::FTimedDataMonitorChannelEvaluationStateEvent()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914151"></a>

## FTimedDataMonitorChannelEvaluationStateEvent::FTimedDataMonitorChannelEvaluationStateEvent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 71 · function

```
FTimedDataMonitorChannelEvaluationStateEvent::FTimedDataMonitorChannelEvaluationStateEvent(ETimedDataMonitorEvaluationState InNewState,const FString & InInputName,const FString & InChannelName)
```

AST · строки 71–75

```
72 Инициализирует — : NewState(InNewState) , InputName(InInputName) , ChannelName(InChannelName)
75 Пустое тело функции.
```

<a id="sym-914152"></a>

## FTimedDataMonitorChannelEvaluationStateEvent::ToString

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 77 · prototype

```
FString FTimedDataMonitorChannelEvaluationStateEvent::ToString() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914057)

<a id="sym-914153"></a>

## FExponentialMeanVarianceTracker::FExponentialMeanVarianceTracker

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 97 · function

```
FExponentialMeanVarianceTracker::FExponentialMeanVarianceTracker()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Reset()
```

<a id="sym-914154"></a>

## FExponentialMeanVarianceTracker::Reset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 102 · prototype

```
void FExponentialMeanVarianceTracker::Reset()
```

[Разбор связанной реализации](symbols-0915.md#sym-914136)

<a id="sym-914155"></a>

## FExponentialMeanVarianceTracker::Update

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 103 · prototype

```
void FExponentialMeanVarianceTracker::Update(float NewValue,float MeanOffset)
```

[Разбор связанной реализации](symbols-0915.md#sym-914137)

<a id="sym-914156"></a>

## FTimedDataChannelEvaluationStatistics::CacheSettings

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 129 · prototype

```
void FTimedDataChannelEvaluationStatistics::CacheSettings(ETimedDataInputEvaluationType EvaluationType,float TimeOffset,int32 BufferSize)
```

[Разбор связанной реализации](symbols-0915.md#sym-914133)

<a id="sym-914157"></a>

## FTimedDataChannelEvaluationStatistics::Update

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 130 · prototype

```
void FTimedDataChannelEvaluationStatistics::Update(float DistanceToOldest,float DistanceToNewest)
```

[Разбор связанной реализации](symbols-0915.md#sym-914134)

<a id="sym-914158"></a>

## FTimedDataChannelEvaluationStatistics::Reset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 131 · prototype

```
void FTimedDataChannelEvaluationStatistics::Reset()
```

[Разбор связанной реализации](symbols-0915.md#sym-914135)

<a id="sym-914159"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 150 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FTimedDataIdentifierListChangedSignature)
```

Явное объявление · строки 150–150

```
Объявляет многоадресный делегат. Аргументы объявления — (FTimedDataIdentifierListChangedSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-914160"></a>

## UTimedDataMonitorSubsystem::FTimeDataInputItem::ResetValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 172 · prototype

```
void UTimedDataMonitorSubsystem::FTimeDataInputItem::ResetValue()
```

[Разбор связанной реализации](symbols-0915.md#sym-914060)

<a id="sym-914161"></a>

## UTimedDataMonitorSubsystem::FTimeDataChannelItem::ResetValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 185 · prototype

```
void UTimedDataMonitorSubsystem::FTimeDataChannelItem::ResetValue()
```

[Разбор связанной реализации](symbols-0915.md#sym-914061)

<a id="sym-914162"></a>

## UTimedDataMonitorSubsystem::Initialize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 190 · prototype

```
void UTimedDataMonitorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0915.md#sym-914062)

Комментарий исходника

```
~ Begin USubsystem implementation
```

<a id="sym-914163"></a>

## UTimedDataMonitorSubsystem::Deinitialize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 191 · prototype

```
void UTimedDataMonitorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0915.md#sym-914063)

<a id="sym-914164"></a>

## UTimedDataMonitorSubsystem::BeginFrameCallback

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 195 · prototype

```
void UTimedDataMonitorSubsystem::BeginFrameCallback()
```

[Разбор связанной реализации](symbols-0915.md#sym-914064)

Комментарий исходника

```
Used to cache global (Engine TimecodeProvider) frame delay for the current frame.
```

<a id="sym-914165"></a>

## UTimedDataMonitorSubsystem::EndFrameCallback

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 198 · prototype

```
void UTimedDataMonitorSubsystem::EndFrameCallback()
```

[Разбор связанной реализации](symbols-0915.md#sym-914065)

Комментарий исходника

```
Used to update statistics once all TimedData are processed. i.e. MediaIO is processed after tickables.
```

<a id="sym-914166"></a>

## UTimedDataMonitorSubsystem::OnIdentifierListChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 207 · function

```
FSimpleMulticastDelegate & UTimedDataMonitorSubsystem::OnIdentifierListChanged()
```

Границы Ctags · строки 207–207

```
207 Возвращает OnIdentifierListChanged_Delegate
```

<a id="sym-914167"></a>

## UTimedDataMonitorSubsystem::GetTimedDataInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 210 · prototype

```
ITimedDataInput * UTimedDataMonitorSubsystem::GetTimedDataInput(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914066)

Комментарий исходника

```
Get the interface for a specific input identifier.
```

<a id="sym-914168"></a>

## UTimedDataMonitorSubsystem::GetTimedDataChannel

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 213 · prototype

```
ITimedDataInputChannel * UTimedDataMonitorSubsystem::GetTimedDataChannel(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914067)

Комментарий исходника

```
Get the interface for a specific channel identifier.
```

<a id="sym-914169"></a>

## UTimedDataMonitorSubsystem::GetEvaluationTimeOffsetInSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 216 · prototype

```
float UTimedDataMonitorSubsystem::GetEvaluationTimeOffsetInSeconds(ETimedDataInputEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914068)

Комментарий исходника

```
Get offset applied to global evaluation time. Only works when a Timecode Provider is used
```

<a id="sym-914170"></a>

## UTimedDataMonitorSubsystem::GetEvaluationTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 219 · prototype

```
double UTimedDataMonitorSubsystem::GetEvaluationTime(ETimedDataInputEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914069)

Комментарий исходника

```
Get the current evaluation time.
```

<a id="sym-914171"></a>

## UTimedDataMonitorSubsystem::GetAllInputs

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 224 · prototype

```
TArray<FTimedDataMonitorInputIdentifier> UTimedDataMonitorSubsystem::GetAllInputs()
```

[Разбор связанной реализации](symbols-0915.md#sym-914070)

Комментарий исходника

```
Get the list of all the inputs.
```

<a id="sym-914172"></a>

## UTimedDataMonitorSubsystem::GetAllChannels

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 228 · prototype

```
TArray<FTimedDataMonitorChannelIdentifier> UTimedDataMonitorSubsystem::GetAllChannels()
```

[Разбор связанной реализации](symbols-0915.md#sym-914071)

Комментарий исходника

```
Get the list of all the channels.
```

<a id="sym-914173"></a>

## UTimedDataMonitorSubsystem::GetAllEnabledChannels

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 232 · prototype

```
TArray<FTimedDataMonitorChannelIdentifier> UTimedDataMonitorSubsystem::GetAllEnabledChannels()
```

[Разбор связанной реализации](symbols-0915.md#sym-914072)

Комментарий исходника

```
Get the list of all the channels that are enabled.
```

<a id="sym-914174"></a>

## UTimedDataMonitorSubsystem::CalibrateLatent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 236 · prototype

```
void UTimedDataMonitorSubsystem::CalibrateLatent(UObject * WorldContextObject,FLatentActionInfo LatentInfo,const FTimedDataMonitorCalibrationParameters & CalibrationParameters,FTimedDataMonitorCalibrationResult & Result)
```

[Разбор связанной реализации](symbols-0915.md#sym-914073)

Комментарий исходника

```
Change the Timecode Provider offset to align all inputs and channels.
```

<a id="sym-914175"></a>

## UTimedDataMonitorSubsystem::ApplyTimeCorrection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 240 · prototype

```
FTimedDataMonitorTimeCorrectionResult UTimedDataMonitorSubsystem::ApplyTimeCorrection(const FTimedDataMonitorInputIdentifier & Identifier,const FTimedDataMonitorTimeCorrectionParameters & TimeCorrectionParameters)
```

[Разбор связанной реализации](symbols-0915.md#sym-914078)

Комментарий исходника

```
Assume all data samples were produce at the same time and align them with the current platform's time
```

<a id="sym-914176"></a>

## UTimedDataMonitorSubsystem::ResetAllBufferStats

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 244 · prototype

```
void UTimedDataMonitorSubsystem::ResetAllBufferStats()
```

[Разбор связанной реализации](symbols-0915.md#sym-914079)

Комментарий исходника

```
Reset the stat of all the inputs.
```

<a id="sym-914177"></a>

## UTimedDataMonitorSubsystem::GetEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 248 · prototype

```
ETimedDataMonitorEvaluationState UTimedDataMonitorSubsystem::GetEvaluationState()
```

[Разбор связанной реализации](symbols-0915.md#sym-914080)

Комментарий исходника

```
Get the worst evaluation state of all the inputs.
```

<a id="sym-914178"></a>

## UTimedDataMonitorSubsystem::DoesInputExist

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 252 · prototype

```
bool UTimedDataMonitorSubsystem::DoesInputExist(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914081)

Комментарий исходника

```
Return true if the identifier is a valid input.
```

<a id="sym-914179"></a>

## UTimedDataMonitorSubsystem::GetInputEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 256 · prototype

```
ETimedDataMonitorInputEnabled UTimedDataMonitorSubsystem::GetInputEnabled(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914082)

Комментарий исходника

```
Is the input enabled in the monitor.
```

<a id="sym-914180"></a>

## UTimedDataMonitorSubsystem::SetInputEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 260 · prototype

```
void UTimedDataMonitorSubsystem::SetInputEnabled(const FTimedDataMonitorInputIdentifier & Identifier,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0915.md#sym-914083)

Комментарий исходника

```
Set all channels for the input enabled in the monitor.
```

<a id="sym-914181"></a>

## UTimedDataMonitorSubsystem::GetInputDisplayName

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 264 · prototype

```
FText UTimedDataMonitorSubsystem::GetInputDisplayName(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914084)

Комментарий исходника

```
Return the display name of an input.
```

<a id="sym-914182"></a>

## UTimedDataMonitorSubsystem::GetInputChannels

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 268 · prototype

```
TArray<FTimedDataMonitorChannelIdentifier> UTimedDataMonitorSubsystem::GetInputChannels(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914085)

Комментарий исходника

```
Return the list of all channels that are part of the input.
```

<a id="sym-914183"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationType

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 272 · prototype

```
ETimedDataInputEvaluationType UTimedDataMonitorSubsystem::GetInputEvaluationType(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914086)

Комментарий исходника

```
Get how the input is evaluated type.
```

<a id="sym-914184"></a>

## UTimedDataMonitorSubsystem::SetInputEvaluationType

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 276 · prototype

```
void UTimedDataMonitorSubsystem::SetInputEvaluationType(const FTimedDataMonitorInputIdentifier & Identifier,ETimedDataInputEvaluationType Evaluation)
```

[Разбор связанной реализации](symbols-0915.md#sym-914087)

Комментарий исходника

```
Set how the input is evaluated type.
```

<a id="sym-914185"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 280 · prototype

```
float UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInSeconds(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914088)

Комментарий исходника

```
Get the offset in seconds or frames (see GetEvaluationType) used at evaluation.
```

<a id="sym-914186"></a>

## UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 284 · prototype

```
void UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInSeconds(const FTimedDataMonitorInputIdentifier & Identifier,float Seconds)
```

[Разбор связанной реализации](symbols-0915.md#sym-914089)

Комментарий исходника

```
Set the offset in seconds or frames (see GetEvaluationType) used at evaluation.
```

<a id="sym-914187"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInFrames

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 288 · prototype

```
float UTimedDataMonitorSubsystem::GetInputEvaluationOffsetInFrames(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914090)

Комментарий исходника

```
Get the offset in frames (see GetEvaluationType) used at evaluation.
```

<a id="sym-914188"></a>

## UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInFrames

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 292 · prototype

```
void UTimedDataMonitorSubsystem::SetInputEvaluationOffsetInFrames(const FTimedDataMonitorInputIdentifier & Identifier,float Frames)
```

[Разбор связанной реализации](symbols-0915.md#sym-914091)

Комментарий исходника

```
Set the offset in frames (see GetEvaluationType) used at evaluation.
```

<a id="sym-914189"></a>

## UTimedDataMonitorSubsystem::GetInputFrameRate

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 296 · prototype

```
FFrameRate UTimedDataMonitorSubsystem::GetInputFrameRate(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914092)

Комментарий исходника

```
Get the frame rate at which the samples is produce.
```

<a id="sym-914190"></a>

## UTimedDataMonitorSubsystem::GetInputOldestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 300 · prototype

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetInputOldestDataTime(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914093)

Комментарий исходника

```
Get the oldest sample time of all the channel in this input.
```

<a id="sym-914191"></a>

## UTimedDataMonitorSubsystem::GetInputNewestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 304 · prototype

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetInputNewestDataTime(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914094)

Комментарий исходника

```
Get the latest sample time of all the channel in this input.
```

<a id="sym-914192"></a>

## UTimedDataMonitorSubsystem::IsDataBufferSizeControlledByInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 308 · prototype

```
bool UTimedDataMonitorSubsystem::IsDataBufferSizeControlledByInput(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914095)

Комментарий исходника

```
Does the channel support a different buffer size than it's input.
```

<a id="sym-914193"></a>

## UTimedDataMonitorSubsystem::GetInputDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 312 · prototype

```
int32 UTimedDataMonitorSubsystem::GetInputDataBufferSize(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914096)

Комментарий исходника

```
Get the size of the buffer used by the input.
```

<a id="sym-914194"></a>

## UTimedDataMonitorSubsystem::SetInputDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 316 · prototype

```
void UTimedDataMonitorSubsystem::SetInputDataBufferSize(const FTimedDataMonitorInputIdentifier & Identifier,int32 BufferSize)
```

[Разбор связанной реализации](symbols-0915.md#sym-914097)

Комментарий исходника

```
Set the size of the buffer used by the input.
```

<a id="sym-914195"></a>

## UTimedDataMonitorSubsystem::GetInputConnectionState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 320 · prototype

```
ETimedDataInputState UTimedDataMonitorSubsystem::GetInputConnectionState(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914098)

Комментарий исходника

```
Get the worst state of all the channels of that input.
```

<a id="sym-914196"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 324 · prototype

```
ETimedDataMonitorEvaluationState UTimedDataMonitorSubsystem::GetInputEvaluationState(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914099)

Комментарий исходника

```
Get the worst evaluation state of all the channels of that input.
```

<a id="sym-914197"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 328 · prototype

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleMean(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914100)

Комментарий исходника

```
Returns the max average distance, in seconds, between evaluation time and newest sample
```

<a id="sym-914198"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 332 · prototype

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleMean(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914101)

Комментарий исходника

```
Returns the min average distance, in seconds, between evaluation time and oldest sample
```

<a id="sym-914199"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 336 · prototype

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToNewestSampleStandardDeviation(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914102)

Комментарий исходника

```
Returns the standard deviation of the distance, in seconds, between evaluation time and newest sample
```

<a id="sym-914200"></a>

## UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 340 · prototype

```
float UTimedDataMonitorSubsystem::GetInputEvaluationDistanceToOldestSampleStandardDeviation(const FTimedDataMonitorInputIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914103)

Комментарий исходника

```
Returns the standard deviation of the distance, in seconds, between evaluation time and oldest sample
```

<a id="sym-914201"></a>

## UTimedDataMonitorSubsystem::DoesChannelExist

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 344 · prototype

```
bool UTimedDataMonitorSubsystem::DoesChannelExist(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914104)

Комментарий исходника

```
Return true if the identifier is a valid channel.
```

<a id="sym-914202"></a>

## UTimedDataMonitorSubsystem::IsChannelEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 348 · prototype

```
bool UTimedDataMonitorSubsystem::IsChannelEnabled(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914105)

Комментарий исходника

```
Is the channel enabled in the monitor.
```

<a id="sym-914203"></a>

## UTimedDataMonitorSubsystem::SetChannelEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 355 · prototype

```
void UTimedDataMonitorSubsystem::SetChannelEnabled(const FTimedDataMonitorChannelIdentifier & Identifier,bool bEnabled)
```

[Разбор связанной реализации](symbols-0915.md#sym-914106)

Комментарий исходника

```
Enable or disable an input from the monitor.
The input will still be evaluated but stats will not be tracked and the will not be used for calibration.
```

<a id="sym-914204"></a>

## UTimedDataMonitorSubsystem::GetChannelInput

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 359 · prototype

```
FTimedDataMonitorInputIdentifier UTimedDataMonitorSubsystem::GetChannelInput(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914107)

Комментарий исходника

```
Return the input of this channel.
```

<a id="sym-914205"></a>

## UTimedDataMonitorSubsystem::GetChannelDisplayName

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 363 · prototype

```
FText UTimedDataMonitorSubsystem::GetChannelDisplayName(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914108)

Комментарий исходника

```
Return the display name of an input.
```

<a id="sym-914206"></a>

## UTimedDataMonitorSubsystem::GetChannelConnectionState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 367 · prototype

```
ETimedDataInputState UTimedDataMonitorSubsystem::GetChannelConnectionState(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914109)

Комментарий исходника

```
Get the state the channel.
```

<a id="sym-914207"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 371 · prototype

```
ETimedDataMonitorEvaluationState UTimedDataMonitorSubsystem::GetChannelEvaluationState(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914110)

Комментарий исходника

```
Get the evaluation state of the channel.
```

<a id="sym-914208"></a>

## UTimedDataMonitorSubsystem::GetChannelOldestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 375 · prototype

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetChannelOldestDataTime(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914111)

Комментарий исходника

```
Get the channel oldest sample time.
```

<a id="sym-914209"></a>

## UTimedDataMonitorSubsystem::GetChannelNewestDataTime

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 379 · prototype

```
FTimedDataChannelSampleTime UTimedDataMonitorSubsystem::GetChannelNewestDataTime(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914112)

Комментарий исходника

```
Get the channel latest sample time.
```

<a id="sym-914210"></a>

## UTimedDataMonitorSubsystem::GetChannelFrameDataTimes

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 383 · prototype

```
TArray<FTimedDataChannelSampleTime> UTimedDataMonitorSubsystem::GetChannelFrameDataTimes(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914113)

Комментарий исходника

```
Get the sample times for every frame in the channel
```

<a id="sym-914211"></a>

## UTimedDataMonitorSubsystem::GetChannelNumberOfSamples

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 387 · prototype

```
int32 UTimedDataMonitorSubsystem::GetChannelNumberOfSamples(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914114)

Комментарий исходника

```
Get the number of data samples available.
```

<a id="sym-914212"></a>

## UTimedDataMonitorSubsystem::GetChannelDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 391 · prototype

```
int32 UTimedDataMonitorSubsystem::GetChannelDataBufferSize(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914115)

Комментарий исходника

```
If the channel does support it, get the current maximum sample count of channel.
```

<a id="sym-914213"></a>

## UTimedDataMonitorSubsystem::SetChannelDataBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 395 · prototype

```
void UTimedDataMonitorSubsystem::SetChannelDataBufferSize(const FTimedDataMonitorChannelIdentifier & Identifier,int32 BufferSize)
```

[Разбор связанной реализации](symbols-0915.md#sym-914116)

Комментарий исходника

```
If the channel does support it, set the maximum sample count of the channel.
```

<a id="sym-914214"></a>

## UTimedDataMonitorSubsystem::GetChannelBufferUnderflowStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 399 · prototype

```
int32 UTimedDataMonitorSubsystem::GetChannelBufferUnderflowStat(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914117)

Комментарий исходника

```
Returns the number of buffer underflows detected by that input since the last reset.
```

<a id="sym-914215"></a>

## UTimedDataMonitorSubsystem::GetChannelBufferOverflowStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 403 · prototype

```
int32 UTimedDataMonitorSubsystem::GetChannelBufferOverflowStat(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914118)

Комментарий исходника

```
Returns the number of buffer overflows detected by that input since the last reset.
```

<a id="sym-914216"></a>

## UTimedDataMonitorSubsystem::GetChannelFrameDroppedStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 407 · prototype

```
int32 UTimedDataMonitorSubsystem::GetChannelFrameDroppedStat(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914119)

Комментарий исходника

```
Returns the number of frames dropped by that input since the last reset.
```

<a id="sym-914217"></a>

## UTimedDataMonitorSubsystem::GetChannelLastEvaluationDataStat

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 414 · prototype

```
void UTimedDataMonitorSubsystem::GetChannelLastEvaluationDataStat(const FTimedDataMonitorChannelIdentifier & Identifier,FTimedDataInputEvaluationData & Result)
```

[Разбор связанной реализации](symbols-0915.md#sym-914124)

Комментарий исходника

```
Retrieves information about last evaluation 
Returns true if identifier was found
```

<a id="sym-914218"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 418 · prototype

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleMean(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914120)

Комментарий исходника

```
Returns the average distance, in seconds, between evaluation time and newest sample
```

<a id="sym-914219"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleMean

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 422 · prototype

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleMean(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914121)

Комментарий исходника

```
Returns the average distance, in seconds, between evaluation time and oldest sample
```

<a id="sym-914220"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 426 · prototype

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToNewestSampleStandardDeviation(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914122)

Комментарий исходника

```
Returns the standard deviation of the distance, in seconds, between evaluation time and newest sample
```

<a id="sym-914221"></a>

## UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleStandardDeviation

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 430 · prototype

```
float UTimedDataMonitorSubsystem::GetChannelEvaluationDistanceToOldestSampleStandardDeviation(const FTimedDataMonitorChannelIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914123)

Комментарий исходника

```
Returns the standard deviation of the distance, in seconds, between evaluation time and oldest sample
```

<a id="sym-914222"></a>

## UTimedDataMonitorSubsystem::BuildSourcesListIfNeeded

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 433 · prototype

```
void UTimedDataMonitorSubsystem::BuildSourcesListIfNeeded()
```

[Разбор связанной реализации](symbols-0915.md#sym-914125)

<a id="sym-914223"></a>

## UTimedDataMonitorSubsystem::OnTimedDataSourceCollectionChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 435 · prototype

```
void UTimedDataMonitorSubsystem::OnTimedDataSourceCollectionChanged()
```

[Разбор связанной реализации](symbols-0915.md#sym-914126)

<a id="sym-914224"></a>

## UTimedDataMonitorSubsystem::CacheEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 438 · prototype

```
void UTimedDataMonitorSubsystem::CacheEvaluationState()
```

[Разбор связанной реализации](symbols-0915.md#sym-914127)

Комментарий исходника

```
Caches state with regards to evaluation of registered inputs
```

<a id="sym-914225"></a>

## UTimedDataMonitorSubsystem::CacheConnectionState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 441 · prototype

```
void UTimedDataMonitorSubsystem::CacheConnectionState()
```

[Разбор связанной реализации](symbols-0915.md#sym-914128)

Комментарий исходника

```
Caches connection state of each inputs
```

<a id="sym-914226"></a>

## UTimedDataMonitorSubsystem::CacheChannelEvaluationState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 444 · prototype

```
void UTimedDataMonitorSubsystem::CacheChannelEvaluationState(FTimeDataChannelItem & Identifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914129)

Комментарий исходника

```
Caches the current evaluation state for a channel
```

<a id="sym-914227"></a>

## UTimedDataMonitorSubsystem::UpdateEvaluationStatistics

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 447 · prototype

```
void UTimedDataMonitorSubsystem::UpdateEvaluationStatistics()
```

[Разбор связанной реализации](symbols-0915.md#sym-914130)

Комментарий исходника

```
Update internal statistics for each enabled channel
```

<a id="sym-914228"></a>

## UTimedDataMonitorSubsystem::UpdateStatFileLoggingState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 450 · prototype

```
void UTimedDataMonitorSubsystem::UpdateStatFileLoggingState()
```

[Разбор связанной реализации](symbols-0915.md#sym-914131)

Комментарий исходника

```
Starts logging stats for each channel to be dumped in a file
```

<a id="sym-914229"></a>

## UTimedDataMonitorSubsystem::AddStatisticLogEntry

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorSubsystem.h, строка 453 · prototype

```
void UTimedDataMonitorSubsystem::AddStatisticLogEntry(const TPair<FTimedDataMonitorChannelIdentifier,FTimeDataChannelItem> & ChannelEntry)
```

[Разбор связанной реализации](symbols-0915.md#sym-914132)

Комментарий исходника

```
Adds a log entry for a given channel
```

<a id="sym-914230"></a>

## FTimedDataMonitorInputIdentifier::NewIdentifier

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 23 · prototype

```
UE_API FTimedDataMonitorInputIdentifier FTimedDataMonitorInputIdentifier::NewIdentifier()
```

[Разбор связанной реализации](symbols-0915.md#sym-914058)

<a id="sym-914231"></a>

## FTimedDataMonitorInputIdentifier::IsValid

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 25 · function

```
bool FTimedDataMonitorInputIdentifier::IsValid() const
```

Возвращает результат Identifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Identifier.IsValid()
```

<a id="sym-914232"></a>

## FTimedDataMonitorInputIdentifier::operator ==

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 27 · function

```
bool FTimedDataMonitorInputIdentifier::operator ==(const FTimedDataMonitorInputIdentifier & Other) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 27–27

```
27 Возвращает Identifier == Other.Identifier
```

<a id="sym-914233"></a>

## FTimedDataMonitorInputIdentifier::operator !=

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 28 · function

```
bool FTimedDataMonitorInputIdentifier::operator !=(const FTimedDataMonitorInputIdentifier & Other) const
```

Результат определяет оператор != для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 28–28

```
28 Возвращает Identifier != Other.Identifier
```

<a id="sym-914234"></a>

## FTimedDataMonitorInputIdentifier::operator <

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 29 · function

```
bool FTimedDataMonitorInputIdentifier::operator <(const FTimedDataMonitorInputIdentifier & Other) const
```

Результат определяет оператор < для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 29–29

```
29 Возвращает Identifier < Other.Identifier
```

<a id="sym-914235"></a>

## GetTypeHash

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 31 · function

```
uint32 GetTypeHash(const FTimedDataMonitorInputIdentifier & InIdentifier)
```

Возвращает результат GetTypeHash с аргументами InIdentifier.Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает GetTypeHash(InIdentifier.Identifier)
```

<a id="sym-914236"></a>

## FTimedDataMonitorChannelIdentifier::NewIdentifier

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 45 · prototype

```
UE_API FTimedDataMonitorChannelIdentifier FTimedDataMonitorChannelIdentifier::NewIdentifier()
```

[Разбор связанной реализации](symbols-0915.md#sym-914059)

<a id="sym-914237"></a>

## FTimedDataMonitorChannelIdentifier::IsValid

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 47 · function

```
bool FTimedDataMonitorChannelIdentifier::IsValid() const
```

Возвращает результат Identifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Identifier.IsValid()
```

<a id="sym-914238"></a>

## FTimedDataMonitorChannelIdentifier::operator ==

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 49 · function

```
bool FTimedDataMonitorChannelIdentifier::operator ==(const FTimedDataMonitorChannelIdentifier & Other) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 49–49

```
49 Возвращает Identifier == Other.Identifier
```

<a id="sym-914239"></a>

## FTimedDataMonitorChannelIdentifier::operator !=

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 50 · function

```
bool FTimedDataMonitorChannelIdentifier::operator !=(const FTimedDataMonitorChannelIdentifier & Other) const
```

Результат определяет оператор != для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 50–50

```
50 Возвращает Identifier != Other.Identifier
```

<a id="sym-914240"></a>

## FTimedDataMonitorChannelIdentifier::operator <

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 51 · function

```
bool FTimedDataMonitorChannelIdentifier::operator <(const FTimedDataMonitorChannelIdentifier & Other) const
```

Результат определяет оператор < для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 51–51

```
51 Возвращает Identifier < Other.Identifier
```

<a id="sym-914241"></a>

## GetTypeHash

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/Public/TimedDataMonitorTypes.h, строка 53 · function

```
uint32 GetTypeHash(const FTimedDataMonitorChannelIdentifier & InIdentifier)
```

Возвращает результат GetTypeHash с аргументами InIdentifier.Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает GetTypeHash(InIdentifier.Identifier)
```

<a id="sym-914242"></a>

## SFrameTime::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 16 · function

```
SFrameTime::SLATE_BEGIN_ARGS(SFrameTime)
```

AST · строки 16–20

```
17 Инициализирует — : _FillImage(FAppStyle::GetBrush(TEXT("WhiteBrush"))) , _BackgroundImage(&FCoreStyle::Get().GetWidgetStyle<FProgressBarStyle>("ProgressBar").BackgroundImage)
19 Пустое тело функции.
```

<a id="sym-914243"></a>

## SFrameTime::SLATE_ARGUMENT

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 22 · function

```
SFrameTime::SLATE_ARGUMENT(TOptional<double>,RefreshRate)
```

Границы Ctags · строки 22–32

```
29 Записывает в RefreshRate значение InArgs._RefreshRate
30 Записывает в FillImage значение InArgs._FillImage
31 Записывает в BackgroundImage значение InArgs._BackgroundImage
```

<a id="sym-914244"></a>

## SFrameTime::Tick

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 34 · function

```
void SFrameTime::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 34–53

```
36 Если (InCurrentTime - LastUpdateTime > RefreshRate.Get(GetDefault<UTimedDataMonitorEditorSettings>()->RefreshRate))
38   Записывает в LastUpdateTime значение InCurrentTime
40   Объявляет — const float MaxTickRate = GEngine->GetMaxTickRate(0.001f, false);
41   Объявляет — const float TargetFPS = GEngine->bUseFixedFrameRate ? GEngine->FixedFrameRate : MaxTickRate;
43   Если (FApp::GetIdleTime() == 0 && GEngine->bUseFixedFrameRate && TargetFPS != 0)
45     Записывает в CachedFPSFraction значение InDeltaTime / (1 / TargetFPS)
47   Иначе
49     Записывает в CachedFPSFraction значение FApp::GetDeltaTime() > 0.0 ? (1.f - float(FApp::GetIdleTime() / FApp::GetDeltaTime())) : 1.f
```

<a id="sym-914245"></a>

## SFrameTime::OnPaint

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 55 · function

```
int32 SFrameTime::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 55–157

```
58 Объявляет — int32 RetLayerId = LayerId;
59 Объявляет — bool bEnabled = ShouldBeEnabled(bParentEnabled);
60 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
62 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), BackgroundImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * BackgroundImage->GetTint(InWidgetStyle) )
71 Объявляет — const double WarnThreshold = GetDefault<UTimedDataMonitorEditorSettings>()->FrameTimeWarnThreshold;
73 Объявляет — FSlateColor FillColorAndOpacity = FLinearColor::Green;
74 Если (CachedFPSFraction >= WarnThreshold && CachedFPSFraction < 1.0)
76   Записывает в FillColorAndOpacity значение FLinearColor(FColor::Orange)
78 Иначе
78   Если (CachedFPSFraction >= 1.0)
80     Записывает в FillColorAndOpacity значение FLinearColor(FColor::Red)
83 Объявляет — const FLinearColor FillColorAndOpacitySRGB(InWidgetStyle.GetColorAndOpacityTint() * FillColorAndOpacity.GetColor(InWidgetStyle) * FillImage->GetTint(InWidgetStyle));
85 Объявляет — float MarqueeAnimOffsetX = 0.0f;
86 Объявляет — float MarqueeImageSizeX = 0.0f;
87 Объявляет — float MarqueeAnimOffsetY = 0.0f;
88 Объявляет — float MarqueeImageSizeY = 0.0f;
90 Объявляет — bool bScaleWithFillPerc = true;
92 Объявляет — const float XLimit = GetDefault<UTimedDataMonitorEditorSettings>()->TargetFrameTimePercent;
93 Объявляет — const float ClampedFraction = FMath::Clamp(CachedFPSFraction * XLimit, 0.0f, 1.0f);
95 Объявляет — const FVector2D BorderPadding = FVector2D{ 0.0, 0.0 };
97 Если (PushTransformedClip(OutDrawElements, AllottedGeometry, BorderPadding, FVector2D(0, 0), FSlateRect(0, 0, ClampedFraction, 1)))
99   Объявляет — FPaintGeometry PaintRect;
100   Записывает в PaintRect значение AllottedGeometry.ToPaintGeometry( FVector2D(AllottedGeometry.GetLocalSize().X * ClampedFraction, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform() )
106   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, PaintRect, FillImage, DrawEffects, FillColorAndOpacitySRGB )
115   Вызывает OutDrawElements.PopClip()
119 Операция — RetLayerId++
122 Объявляет — TArray<FVector2D> WarnLinePoints;
123 Объявляет — const double XPos = AllottedGeometry.GetLocalSize().X * WarnThreshold * XLimit;
124 Вызывает WarnLinePoints.Add(FVector2D(XPos, 0.f))
125 Вызывает WarnLinePoints.Add(FVector2D(XPos, AllottedGeometry.GetLocalSize().Y))
127 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId, AllottedGeometry.ToPaintGeometry(), WarnLinePoints, DrawEffects, (CachedFPSFraction < WarnThreshold ? FLinearColor(FColor::Orange) : FLinearColor::Black) * InWidgetStyle.GetColorAndOpacityTint() )
138 Объявляет — TArray<FVector2D> TargetLinePoints;
139 Объявляет — const double XPos = AllottedGeometry.GetLocalSize().X * XLimit;
140 Вызывает TargetLinePoints.Add(FVector2D(XPos, 0.f))
141 Вызывает TargetLinePoints.Add(FVector2D(XPos, AllottedGeometry.GetLocalSize().Y))
143 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId, AllottedGeometry.ToPaintGeometry(), TargetLinePoints, DrawEffects, (CachedFPSFraction < 1.f ? FLinearColor::Red : FLinearColor::Black) * InWidgetStyle.GetColorAndOpacityTint(), false, 2.f )
156 Возвращает RetLayerId
```

<a id="sym-914246"></a>

## SFrameTime::ComputeDesiredSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 159 · function

```
FVector2D SFrameTime::ComputeDesiredSize(float) const
```

AST · строки 159–162

```
161 Возвращает { 20.0, 12.0 }
```

<a id="sym-914247"></a>

## SFrameTime::ComputeVolatility

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 164 · function

```
bool SFrameTime::ComputeVolatility() const
```

Возвращает результат SLeafWidget::ComputeVolatility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает SLeafWidget::ComputeVolatility()
```

<a id="sym-914248"></a>

## SFrameTime::SetPercent

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 170 · function

```
void SFrameTime::SetPercent(float InPercent)
```

AST · строки 170–177

```
172 Если (!Percent.IdenticalTo(InPercent))
174   Записывает в Percent значение InPercent
175   Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
```

<a id="sym-914249"></a>

## SFrameTime::PushTransformedClip

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/SFrameTime.h, строка 180 · function

```
bool SFrameTime::PushTransformedClip(FSlateWindowElementList & OutDrawElements,const FGeometry & AllottedGeometry,FVector2D InsetPadding,FVector2D ProgressOrigin,FSlateRect Progress) const
```

AST · строки 180–198

```
182 Объявляет — const FSlateRenderTransform& Transform = AllottedGeometry.GetAccumulatedRenderTransform();
184 Объявляет — const FVector2D MaxSize = AllottedGeometry.GetLocalSize() - (InsetPadding * 2.0f);
186 Объявляет — const FSlateClippingZone ClippingZone(Transform.TransformPoint(InsetPadding + (ProgressOrigin - FVector2D(Progress.Left, Progress.Top)) * MaxSize), Transform.TransformPoint(InsetPadding + FVector2D(ProgressOrigin.X + Progress.Right, ProgressOrigin.Y - Progress.Top) * MaxSize), Transform.TransformPoint(InsetPadding + FVector2D(ProgressOrigin.X - Progress.Left, ProgressOrigin.Y + Progress.Bottom) * MaxSize), Transform.TransformPoint(InsetPadding + (ProgressOrigin + FVector2D(Progress.Right, Progress.Bottom)) * MaxSize));
191 Если (ClippingZone.HasZeroArea())
193   Возвращает false
196 Вызывает OutDrawElements.PushClip(ClippingZone)
197 Возвращает true
```

<a id="sym-914250"></a>

## STimedDataGenlock::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 23 · function

```
void STimedDataGenlock::Construct(const FArguments & InArgs,TSharedPtr<STimedDataMonitorPanel> InOwnerPanel)
```

AST · строки 23–149

```
25 Записывает в OwnerPanel значение InOwnerPanel
27 Вызывает UpdateCachedValue(0.f)
29 Объявляет — FSlateFontInfo TimeFont = FCoreStyle::Get().GetFontStyle(TEXT("EmbossedText"));
30 Обновляет TimeFont.Size операцией += с 4
32 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &STimedDataGenlock::GetStateText) .ColorAndOpacity(this, &STimedDataGenlock::GetStateColorAndOpacity) ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) .Text(this, &STimedDataGenlock::GetCustomTimeStepText) ] + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ShowCustomTimeStepSetting_Tip", "Show custom time step provider setting")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsChecked_Lambda([](){return ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &STimedDataGenlock::ShowCustomTimeStepSetting) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Cogs) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ReapplyMenuToolTip", "Reinitialize the current Custom Time Step.")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &STimedDataGenlock::IsCustomTimeStepEnabled) .IsChecked_Lambda([]() {return ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &STimedDataGenlock::ReinitializeCustomTimeStep) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Undo) ] ] ] + SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SFrameTime) ] + SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SGridPanel) .FillColumn(0, 0.5f) .FillColumn(1, 0.5f) + SGridPanel::Slot(0, 0) .Padding(0.f, 2.f) [ SNew(STextBlock) .Text(LOCTEXT("FPSLabel", "FPS: ")) ] + SGridPanel::Slot(1, 0) .Padding(0.f, 2.f) [ SNew(STextBlock) .Text(this, &STimedDataGenlock::GetFPSText) ] + SGridPanel::Slot(0, 1) .Padding(0.f, 2.f) [ SNew(STextBlock) .Text(LOCTEXT("DeltaTimeLabel", "DeltaTime: ")) ] + SGridPanel::Slot(1, 1) .Padding(0.f, 2.f) [ SNew(STextBlock) .Text(this, &STimedDataGenlock::GetDeltaTimeText) ] + SGridPanel::Slot(0, 2) .Padding(0.f, 2.f) [ SNew(STextBlock) .Text(LOCTEXT("IdleTimeLabel", "Idle Time: ")) ] + SGridPanel::Slot(1, 2) .Padding(0.f, 2.f) [ SNew(STextBlock) .Text(this, &STimedDataGenlock::GetIdleTimeText) ] ] ]
```

<a id="sym-914251"></a>

## STimedDataGenlock::Construct::__anonc24901c00102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 68 · function

```
STimedDataGenlock::Construct::__anonc24901c00102()
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-914252"></a>

## STimedDataGenlock::Construct::__anonc24901c00202

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 86 · function

```
STimedDataGenlock::Construct::__anonc24901c00202()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-914253"></a>

## STimedDataGenlock::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 152 · function

```
void STimedDataGenlock::RequestRefresh()
```

AST · строки 152–158

```
154 Если (TSharedPtr<STimedDataMonitorPanel> OwnerPanelPin = OwnerPanel.Pin())
156   Вызывает OwnerPanelPin->RequestRefresh()
```

<a id="sym-914254"></a>

## STimedDataGenlock::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 160 · function

```
void STimedDataGenlock::UpdateCachedValue(float InDeltaTime)
```

AST · строки 160–202

```
162 Объявляет — double IdleTime = FApp::GetIdleTime();
164 Объявляет — const float MaxTickRate = GEngine->GetMaxTickRate(0.001f, false);
166 Объявляет — float TargetFPS = GEngine->bUseFixedFrameRate ? GEngine->FixedFrameRate : MaxTickRate;
167 Если (UFixedFrameRateCustomTimeStep* CustomTimeStep = Cast<UFixedFrameRateCustomTimeStep>(GEngine->GetCustomTimeStep()))
169   Записывает в TargetFPS значение CustomTimeStep->GetFixedFrameRate().AsDecimal()
172 Объявляет — const float TargetFrameTime = 1 / TargetFPS;
174 Объявляет — FNumberFormattingOptions FPSFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(false) .SetMaximumFractionalDigits(2);
177 Объявляет — FNumberFormattingOptions MsFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
182 Объявляет — uint32 IdleFrames = 0;
183 Если (!FMath::IsNearlyZero(IdleTime))
185   Записывает в IdleFrames значение FMath::Abs(FMath::RoundToInt(IdleTime / (TargetFrameTime * TargetFrameTime) ))
188 Записывает в CachedFPSText значение FText::AsNumber(1.0/FApp::GetDeltaTime(), &FPSFormattingOptions)
189 Записывает в CachedDeltaTimeText значение FText::Format(LOCTEXT("WithMilliSeconds", "{0}ms"), FText::AsNumber(FApp::GetDeltaTime()*1000, &MsFormattingOptions))
190 Записывает в CachedIdleTimeText значение FText::Format(LOCTEXT("WithMilliSecondsFrames", "{0}ms ({1} frames)"), FText::AsNumber(IdleTime *1000, &MsFormattingOptions), IdleFrames)
192 Если (const UEngineCustomTimeStep* CustomTimeStep = GEngine->GetCustomTimeStep())
194   Записывает в CachedState значение CustomTimeStep->GetSynchronizationState()
195   Записывает в CachedCustomTimeStepText значение FText::FromName(CustomTimeStep->GetFName())
197 Иначе
199   Записывает в CachedState значение ECustomTimeStepSynchronizationState::Error
200   Записывает в CachedCustomTimeStepText значение LOCTEXT("NoCustomTimeStep", "No custom time step")
```

<a id="sym-914255"></a>

## STimedDataGenlock::GetStateText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 204 · function

```
FText STimedDataGenlock::GetStateText() const
```

AST · строки 204–217

```
206 Выбор ветви — switch (CachedState)
208   Ветка ECustomTimeStepSynchronizationState::Synchronized
209     Возвращает FEditorFontGlyphs::Clock_O
210   Ветка ECustomTimeStepSynchronizationState::Synchronizing
211     Возвращает FEditorFontGlyphs::Hourglass_O
212   Ветка ECustomTimeStepSynchronizationState::Error
213   Ветка ECustomTimeStepSynchronizationState::Closed
214     Возвращает FEditorFontGlyphs::Ban
216 Возвращает FEditorFontGlyphs::Exclamation
```

<a id="sym-914256"></a>

## STimedDataGenlock::GetStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 220 · function

```
FSlateColor STimedDataGenlock::GetStateColorAndOpacity() const
```

AST · строки 220–234

```
222 Выбор ветви — switch (CachedState)
224   Ветка ECustomTimeStepSynchronizationState::Closed
225   Ветка ECustomTimeStepSynchronizationState::Error
226     Возвращает FLinearColor::Red
227   Ветка ECustomTimeStepSynchronizationState::Synchronized
228     Возвращает FLinearColor::Green
229   Ветка ECustomTimeStepSynchronizationState::Synchronizing
230     Возвращает FLinearColor::Yellow
233 Возвращает FLinearColor::Red
```

<a id="sym-914257"></a>

## STimedDataGenlock::GetCustomTimeStepText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 237 · function

```
FText STimedDataGenlock::GetCustomTimeStepText() const
```

AST · строки 237–240

```
239 Возвращает CachedCustomTimeStepText
```

<a id="sym-914258"></a>

## STimedDataGenlock::IsCustomTimeStepEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 243 · function

```
bool STimedDataGenlock::IsCustomTimeStepEnabled() const
```

AST · строки 243–246

```
245 Возвращает GEngine && GEngine->GetCustomTimeStep() != nullptr
```

<a id="sym-914259"></a>

## STimedDataGenlock::ShowCustomTimeStepSetting

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 248 · function

```
void STimedDataGenlock::ShowCustomTimeStepSetting(ECheckBoxState)
```

AST · строки 248–265

```
250 Если (UEngineCustomTimeStep* CustomTimeStepPtr = GEngine->GetCustomTimeStep())
252   Если (CustomTimeStepPtr->GetOuter() == GEngine)
254     Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Engine", "General")
256   Иначе
258     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CustomTimeStepPtr->GetOuter())
261 Иначе
263   Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Engine", "General")
```

<a id="sym-914260"></a>

## STimedDataGenlock::ReinitializeCustomTimeStep

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.cpp, строка 268 · function

```
void STimedDataGenlock::ReinitializeCustomTimeStep(ECheckBoxState)
```

AST · строки 268–274

```
270 Если (GEngine)
272   Вызывает GEngine->ReinitializeCustomTimeStep()
```

<a id="sym-914261"></a>

## STimedDataGenlock::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 16 · function

```
STimedDataGenlock::SLATE_BEGIN_ARGS(STimedDataGenlock)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-914262"></a>

## STimedDataGenlock::SLATE_END_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 17 · prototype

```
STimedDataGenlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-914263"></a>

## STimedDataGenlock::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 21 · prototype

```
void STimedDataGenlock::RequestRefresh()
```

[Разбор связанной реализации](symbols-0915.md#sym-914253)

<a id="sym-914264"></a>

## STimedDataGenlock::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 22 · prototype

```
void STimedDataGenlock::UpdateCachedValue(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0915.md#sym-914254)

<a id="sym-914265"></a>

## STimedDataGenlock::GetStateText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 25 · prototype

```
FText STimedDataGenlock::GetStateText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914255)

<a id="sym-914266"></a>

## STimedDataGenlock::GetStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 26 · prototype

```
FSlateColor STimedDataGenlock::GetStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914256)

<a id="sym-914267"></a>

## STimedDataGenlock::GetCustomTimeStepText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 27 · prototype

```
FText STimedDataGenlock::GetCustomTimeStepText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914257)

<a id="sym-914268"></a>

## STimedDataGenlock::IsCustomTimeStepEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 29 · prototype

```
bool STimedDataGenlock::IsCustomTimeStepEnabled() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914258)

<a id="sym-914269"></a>

## STimedDataGenlock::GetFPSFraction

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 30 · prototype

```
float STimedDataGenlock::GetFPSFraction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-914270"></a>

## STimedDataGenlock::GetFPSText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 32 · function

```
FText STimedDataGenlock::GetFPSText() const
```

AST · строки 32–32

```
32 Возвращает CachedFPSText
```

<a id="sym-914271"></a>

## STimedDataGenlock::GetDeltaTimeText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 33 · function

```
FText STimedDataGenlock::GetDeltaTimeText() const
```

AST · строки 33–33

```
33 Возвращает CachedDeltaTimeText
```

<a id="sym-914272"></a>

## STimedDataGenlock::GetIdleTimeText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 34 · function

```
FText STimedDataGenlock::GetIdleTimeText() const
```

AST · строки 34–34

```
34 Возвращает CachedIdleTimeText
```

<a id="sym-914273"></a>

## STimedDataGenlock::ShowCustomTimeStepSetting

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 36 · prototype

```
void STimedDataGenlock::ShowCustomTimeStepSetting(ECheckBoxState)
```

[Разбор связанной реализации](symbols-0915.md#sym-914259)

<a id="sym-914274"></a>

## STimedDataGenlock::ReinitializeCustomTimeStep

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataGenlock.h, строка 37 · prototype

```
void STimedDataGenlock::ReinitializeCustomTimeStep(ECheckBoxState)
```

[Разбор связанной реализации](symbols-0915.md#sym-914260)

<a id="sym-914275"></a>

## TimedDataListView::FromPlatformSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 32 · function

```
FTimespan TimedDataListView::FromPlatformSeconds(double InPlatformSeconds)
```

AST · строки 32–38

```
34 Объявляет — const FDateTime NowDateTime = FDateTime::Now();
35 Объявляет — const double HighPerformanceClock = FPlatformTime::Seconds();
36 Объявляет — const double DateTimeSeconds = (InPlatformSeconds - HighPerformanceClock) + NowDateTime.GetTimeOfDay().GetTotalSeconds();
37 Возвращает FTimespan::FromSeconds(DateTimeSeconds)
```

<a id="sym-914276"></a>

## FTimedDataInputTableRowData::FTimedDataInputTableRowData

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 46 · function

```
FTimedDataInputTableRowData::FTimedDataInputTableRowData(const FTimedDataMonitorInputIdentifier & InInputId)
```

AST · строки 46–69

```
47 Инициализирует — : InputIdentifier(InInputId), bIsInput(true)
49 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
50 Вызывает check(TimedDataMonitorSubsystem)
52 Записывает в DisplayName значение TimedDataMonitorSubsystem->GetInputDisplayName(InputIdentifier)
54 Объявляет — const ETimedDataInputEvaluationType InputType = TimedDataMonitorSubsystem->GetInputEvaluationType(InputIdentifier);
55 Если (InputType == ETimedDataInputEvaluationType::Timecode)
57   Записывает в CachedInputEvaluationOffsetType значение ETimedDataInputEvaluationOffsetType::Frames
59 Иначе
61   Записывает в CachedInputEvaluationOffsetType значение ETimedDataInputEvaluationOffsetType::Seconds
64 Если (const ITimedDataInput* InputTimedData = TimedDataMonitorSubsystem->GetTimedDataInput(InputIdentifier))
66   Записывает в InputIcon значение InputTimedData->GetDisplayIcon()
67   Записывает в bSupportsSubFrames значение InputTimedData->SupportsSubFrames()
```

<a id="sym-914277"></a>

## FTimedDataInputTableRowData::FTimedDataInputTableRowData

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 71 · function

```
FTimedDataInputTableRowData::FTimedDataInputTableRowData(const FTimedDataMonitorChannelIdentifier & InChannelId)
```

AST · строки 71–79

```
72 Инициализирует — : ChannelIdentifier(InChannelId), bIsInput(false)
74 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
75 Вызывает check(TimedDataMonitorSubsystem)
77 Записывает в InputIdentifier значение TimedDataMonitorSubsystem->GetChannelInput(ChannelIdentifier)
78 Записывает в DisplayName значение TimedDataMonitorSubsystem->GetChannelDisplayName(ChannelIdentifier)
```

<a id="sym-914278"></a>

## FTimedDataInputTableRowData::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 81 · function

```
void FTimedDataInputTableRowData::UpdateCachedValue()
```

AST · строки 81–186

```
83 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
84 Вызывает check(TimedDataMonitorSubsystem)
86 Объявляет — FTimedDataChannelSampleTime NewestDataTime;
87 Если (bIsInput)
89   Выбор ветви — switch (TimedDataMonitorSubsystem->GetInputEnabled(InputIdentifier))
91     Ветка ETimedDataMonitorInputEnabled::Enabled
92       Записывает в CachedEnabled значение ECheckBoxState::Checked
93       Выходит из ближайшего цикла или switch — break;
94     Ветка ETimedDataMonitorInputEnabled::Disabled
95       Записывает в CachedEnabled значение ECheckBoxState::Unchecked
96       Выходит из ближайшего цикла или switch — break;
97     Ветка ETimedDataMonitorInputEnabled::MultipleValues
98     Ветка default
99       Записывает в CachedEnabled значение ECheckBoxState::Undetermined
100       Выходит из ближайшего цикла или switch — break;
101   Операция — ;
103   Записывает в CachedInputEvaluationType значение TimedDataMonitorSubsystem->GetInputEvaluationType(InputIdentifier)
105   Записывает в CachedInputEvaluationOffsetSeconds значение TimedDataMonitorSubsystem->GetInputEvaluationOffsetInSeconds(InputIdentifier)
106   Записывает в CachedInputEvaluationOffsetFrames значение TimedDataMonitorSubsystem->GetInputEvaluationOffsetInFrames(InputIdentifier)
107   Записывает в CachedState значение TimedDataMonitorSubsystem->GetInputConnectionState(InputIdentifier)
108   Записывает в CachedBufferSize значение TimedDataMonitorSubsystem->GetInputDataBufferSize(InputIdentifier)
109   Записывает в CachedCurrentAmountOfBuffer значение 0
110   Записывает в bControlBufferSize значение TimedDataMonitorSubsystem->IsDataBufferSizeControlledByInput(InputIdentifier)
111   Записывает в bCachedCanEditBufferSize значение (CachedEnabled == ECheckBoxState::Checked || CachedEnabled == ECheckBoxState::Undetermined) && bControlBufferSize
113   Записывает в NewestDataTime значение TimedDataMonitorSubsystem->GetInputNewestDataTime(InputIdentifier)
114   Если (NewestDataTime.Timecode.Time == 0)
116     Записывает в NewestDataTime.Timecode.Rate значение TimedDataMonitorSubsystem->GetInputFrameRate(InputIdentifier)
119   Записывает в CachedStatsBufferUnderflow значение 0
120   Записывает в CachedStatsBufferOverflow значение 0
121   Записывает в CachedStatsFrameDropped значение 0
123   Перебор — for (FTimedDataInputTableRowDataPtr& Child : InputChildren)
125     Вызывает Child->UpdateCachedValue()
128     Записывает в CachedStatsBufferUnderflow значение FMath::Max(CachedStatsBufferUnderflow, Child->CachedStatsBufferUnderflow)
129     Записывает в CachedStatsBufferOverflow значение FMath::Max(CachedStatsBufferOverflow, Child->CachedStatsBufferOverflow)
130     Обновляет CachedStatsFrameDropped операцией += с Child->CachedStatsFrameDropped
133 Иначе
135   Записывает в CachedEnabled значение TimedDataMonitorSubsystem->IsChannelEnabled(ChannelIdentifier) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
136   Записывает в CachedInputEvaluationType значение TimedDataMonitorSubsystem->GetInputEvaluationType(InputIdentifier)
137   Записывает в CachedInputEvaluationOffsetSeconds значение 0.f
138   Записывает в CachedInputEvaluationOffsetFrames значение 0.f
139   Записывает в CachedState значение TimedDataMonitorSubsystem->GetChannelConnectionState(ChannelIdentifier)
140   Записывает в CachedBufferSize значение TimedDataMonitorSubsystem->GetChannelDataBufferSize(ChannelIdentifier)
141   Записывает в CachedCurrentAmountOfBuffer значение TimedDataMonitorSubsystem->GetChannelNumberOfSamples(ChannelIdentifier)
142   Записывает в CachedStatsBufferUnderflow значение TimedDataMonitorSubsystem->GetChannelBufferUnderflowStat(ChannelIdentifier)
143   Записывает в CachedStatsBufferOverflow значение TimedDataMonitorSubsystem->GetChannelBufferOverflowStat(ChannelIdentifier)
144   Записывает в CachedStatsFrameDropped значение TimedDataMonitorSubsystem->GetChannelFrameDroppedStat(ChannelIdentifier)
145   Записывает в bControlBufferSize значение !TimedDataMonitorSubsystem->IsDataBufferSizeControlledByInput(InputIdentifier)
146   Записывает в bCachedCanEditBufferSize значение (CachedEnabled == ECheckBoxState::Checked || CachedEnabled == ECheckBoxState::Undetermined) && bControlBufferSize
148   Записывает в NewestDataTime значение TimedDataMonitorSubsystem->GetChannelNewestDataTime(ChannelIdentifier)
151 Если (CachedEnabled == ECheckBoxState::Checked)
153   Выбор ветви — switch (CachedInputEvaluationType)
155     Ветка ETimedDataInputEvaluationType::Timecode
157       Объявляет — const FTimecode Timecode = NewestDataTime.Timecode.ToTimecode();
159       Если (Timecode == FTimecode())
162         Записывает в CachedDescription значение LOCTEXT("NoTimecodeLabel", "No Timecode")
164       Иначе
166         Записывает в CachedDescription значение FText::Format( INVTEXT("{0} @ {1}"), FText::FromString(Timecode.ToString()), NewestDataTime.Timecode.Rate.ToPrettyText() )
173       Выходит из ближайшего цикла или switch — break;
174     Ветка ETimedDataInputEvaluationType::PlatformTime
176       Объявляет — FTimespan PlatformSecond = TimedDataListView::FromPlatformSeconds(NewestDataTime.PlatformSecond);
177       Записывает в CachedDescription значение FText::FromString(PlatformSecond.ToString())
179       Выходит из ближайшего цикла или switch — break;
180     Ветка ETimedDataInputEvaluationType::None
181     Ветка default
182       Записывает в CachedDescription значение FText::GetEmpty()
183       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-914279"></a>

## STimedDataInputTableRow::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 219 · function

```
void STimedDataInputTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView,const TSharedRef<STimedDataInputListView> & InOwnerTreeView)
```

AST · строки 219–236

```
221 Записывает в Item значение InArgs._Item
222 Записывает в OwnerTreeView значение InOwnerTreeView
223 Вызывает check(Item.IsValid())
225 Объявляет — Super::FArguments Arg;
227 Если (Item->bIsInput)
229   Вызывает Arg.Style(&FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"))
231 Иначе
233   Вызывает Arg.Style(FTimedDataMonitorEditorStyle::Get(), "TableView.Child")
235 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-914280"></a>

## STimedDataInputTableRow::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 239 · function

```
void STimedDataInputTableRow::UpdateCachedValue()
```

AST · строки 239–245

```
241 Если (DiagramWidget)
243   Вызывает DiagramWidget->UpdateCachedValue()
```

<a id="sym-914281"></a>

## STimedDataInputTableRow::GenerateWidgetForColumn

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 248 · function

```
TSharedRef<SWidget> STimedDataInputTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 248–474

```
250 Объявляет — const FTextBlockStyle* ItemTextBlockStyle = Item->bIsInput ? &FTimedDataMonitorEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TextBlock.Large") : &FTimedDataMonitorEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TextBlock.Regular");
254 Если (TimedDataListView::HeaderIdName_Enable == ColumnName)
256   Объявляет — const FText Tooltip = Item->bIsInput ? LOCTEXT("ToggleAllChannelsToolTip", "Toggles all channels from this input.") : LOCTEXT("ToggleChannelToolTip", "Toggles whether this channel will collect stats and be used when calibrating.");
259   Возвращает SNew(SCheckBox) .Style(FTimedDataMonitorEditorStyle::Get(), "CheckBox.Enable") .ToolTipText(Tooltip) .IsChecked(this, &STimedDataInputTableRow::GetEnabledCheckState) .OnCheckStateChanged(this, &STimedDataInputTableRow::OnEnabledCheckStateChanged)
265 Если (TimedDataListView::HeaderIdName_Icon == ColumnName)
267   Если (Item->bIsInput)
269     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis<STimedDataInputTableRow>(this)) .ShouldDrawWires(false) .IndentAmount(12) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SImage) .Image(Item->InputIcon) ]
286   Возвращает SNullWidget::NullWidget
288 Если (TimedDataListView::HeaderIdName_EvaluationMode == ColumnName)
290   Если (Item->bIsInput)
292     Возвращает SNew(SComboButton) .ComboButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleComboButton") .HAlign(HAlign_Center) .OnGetMenuContent(this, &STimedDataInputTableRow::OnEvaluationImageBuildMenu) .ButtonContent() [ SNew(SImage) .Image(this, &STimedDataInputTableRow::GetEvaluationImage) ]
302   Возвращает SNullWidget::NullWidget
304 Если (TimedDataListView::HeaderIdName_Name == ColumnName)
306   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10, 0, 10, 0) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &STimedDataInputTableRow::GetStateGlyphs) .ColorAndOpacity(this, &STimedDataInputTableRow::GetStateColorAndOpacity) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item->DisplayName) .TextStyle(ItemTextBlockStyle) ]
326 Если (TimedDataListView::HeaderIdName_Description == ColumnName)
328   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &STimedDataInputTableRow::GetDescription) .TextStyle(ItemTextBlockStyle) ]
338 Если (TimedDataListView::HeaderIdName_TimeCorrection == ColumnName)
340   Если (Item->bIsInput)
342     Объявляет — const TSharedRef<SWidget> Label = SNew(SEnumComboBox, StaticEnum<ETimedDataInputEvaluationOffsetType>()) .ContentPadding(0.f) .CurrentValue_Lambda([this]() { return static_cast<int32>(Item->CachedInputEvaluationOffsetType); }) .OnEnumSelectionChanged(this, &STimedDataInputTableRow::OnEvaluationOffsetTypeChanged);
347     Объявляет — static const FString SecondString = TEXT("seconds");
348     Объявляет — static const FString FrameString = TEXT("frames");
350     Объявляет — auto MinusButtonTooltipTextLambda = [this]() { const TCHAR* UnitString = Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? *SecondString : *FrameString; return FText::Format(LOCTEXT("RushToolTip", "Rush this source (in {0})."), FText::FromStringView(UnitString)); };
356     Объявляет — auto PlusButtonTooltipTextLambda = [this]() { const TCHAR* UnitString = Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? *SecondString : *FrameString; return FText::Format(LOCTEXT("DelayToolTip", "Delay this source (in {0})."), FText::FromStringView(UnitString)); };
362     Возвращает SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { bool bUseFloatEntryBox = true; if (!Item->bSupportsSubFrames) { bUseFloatEntryBox = Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds; } return bUseFloatEntryBox ? 0 : 1; }) +SWidgetSwitcher::Slot() [ SNew(STimedDataNumericEntryBox<double>) .TextStyle(ItemTextBlockStyle) .Value(this, &STimedDataInputTableRow::GetFloatEvaluationOffset) .ComboButton(false) .SuffixWidget(Label) .MinusButtonToolTipText_Lambda(MinusButtonTooltipTextLambda) .PlusButtonToolTipText_Lambda(PlusButtonTooltipTextLambda) .OnValueCommitted(this, &STimedDataInputTableRow::SetEvaluationOffset) ] +SWidgetSwitcher::Slot() [ SNew(STimedDataNumericEntryBox<int32>) .TextStyle(ItemTextBlockStyle) .Value(this, &STimedDataInputTableRow::GetIntEvaluationOffset) .ComboButton(false) .SuffixWidget(Label) .MinusButtonToolTipText_Lambda(MinusButtonTooltipTextLambda) .PlusButtonToolTipText_Lambda(PlusButtonTooltipTextLambda) .OnValueCommitted(this, &STimedDataInputTableRow::SetEvaluationOffset) ]
395   Возвращает SNullWidget::NullWidget
397 Если (TimedDataListView::HeaderIdName_BufferSize == ColumnName)
399   Если (Item->bControlBufferSize)
401     Возвращает SNew(STimedDataNumericEntryBox<int32>) .TextStyle(ItemTextBlockStyle) .ToolTipText(LOCTEXT("BufferSize_ToolTip", "Buffer Size.")) .Value(this, &STimedDataInputTableRow::GetBufferSize) .ShowAmount(!Item->bIsInput) .Amount(this, &STimedDataInputTableRow::GetCurrentSampleCount) .EditLabel(LOCTEXT("BufferSize_EditLable", "Number of buffer: ")) .OnValueCommitted(this, &STimedDataInputTableRow::SetBufferSize) .CanEdit(Item->bControlBufferSize) .IsEnabled(this, &STimedDataInputTableRow::CanEditBufferSize)
412   Иначе
414     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(ItemTextBlockStyle) .Text(this, &STimedDataInputTableRow::GetBufferSizeText) ]
425 Если (TimedDataListView::HeaderIdName_BufferUnder == ColumnName)
427   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &STimedDataInputTableRow::GetBufferUnderflowCount) .TextStyle(ItemTextBlockStyle) ]
438 Если (TimedDataListView::HeaderIdName_BufferOver == ColumnName)
440   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &STimedDataInputTableRow::GetBufferOverflowCount) .TextStyle(ItemTextBlockStyle) ]
451 Если (TimedDataListView::HeaderIdName_FrameDrop == ColumnName)
453   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &STimedDataInputTableRow::GetFrameDroppedCount) .TextStyle(ItemTextBlockStyle) ]
464 Если (TimedDataListView::HeaderIdName_TimingDiagram == ColumnName)
466   Возвращает SAssignNew(DiagramWidget, STimingDiagramWidget, Item->bIsInput) .ChannelIdentifier(Item->ChannelIdentifier) .InputIdentifier(Item->InputIdentifier) .ShowSigma(true) .ShowFurther(true)
473 Возвращает SNullWidget::NullWidget
```

<a id="sym-914282"></a>

## STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 344 · function

```
STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40102()
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this]
344 Возвращает static_cast<int32>(Item->CachedInputEvaluationOffsetType)
```

<a id="sym-914283"></a>

## STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40202

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 351 · function

```
STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40202()
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — [this]
352 Объявляет — const TCHAR* UnitString = Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? *SecondString : *FrameString;
353 Возвращает FText::Format(LOCTEXT("RushToolTip", "Rush this source (in {0})."), FText::FromStringView(UnitString))
```

<a id="sym-914284"></a>

## STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40302

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 357 · function

```
STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40302()
```

Лямбда AST · строки 357–360

```
356 Захват лямбды — [this]
358 Объявляет — const TCHAR* UnitString = Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? *SecondString : *FrameString;
359 Возвращает FText::Format(LOCTEXT("DelayToolTip", "Delay this source (in {0})."), FText::FromStringView(UnitString))
```

<a id="sym-914285"></a>

## STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40402

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 364 · function

```
STimedDataInputTableRow::GenerateWidgetForColumn::__anon8031a3f40402()
```

Лямбда AST · строки 364–371

```
363 Захват лямбды — [this]
365 Объявляет — bool bUseFloatEntryBox = true;
366 Если (!Item->bSupportsSubFrames)
368   Записывает в bUseFloatEntryBox значение Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds
370 Возвращает bUseFloatEntryBox ? 0 : 1
```

<a id="sym-914286"></a>

## STimedDataInputTableRow::GetEnabledCheckState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 477 · function

```
ECheckBoxState STimedDataInputTableRow::GetEnabledCheckState() const
```

AST · строки 477–480

```
479 Возвращает Item->CachedEnabled
```

<a id="sym-914287"></a>

## STimedDataInputTableRow::OnEnabledCheckStateChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 483 · function

```
void STimedDataInputTableRow::OnEnabledCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 483–498

```
485 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
486 Вызывает check(TimedDataMonitorSubsystem)
488 Если (Item->bIsInput)
490   Вызывает TimedDataMonitorSubsystem->SetInputEnabled(Item->InputIdentifier, NewState == ECheckBoxState::Checked)
492 Иначе
494   Вызывает TimedDataMonitorSubsystem->SetChannelEnabled(Item->ChannelIdentifier, NewState == ECheckBoxState::Checked)
496 Вызывает OwnerTreeView->MarkSettingsDirty()
497 Вызывает OwnerTreeView->RequestRefresh()
```

<a id="sym-914288"></a>

## STimedDataInputTableRow::GetStateGlyphs

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 501 · function

```
FText STimedDataInputTableRow::GetStateGlyphs() const
```

AST · строки 501–504

```
503 Возвращает (Item->CachedEnabled == ECheckBoxState::Checked) ? FEditorFontGlyphs::Circle : FEditorFontGlyphs::Circle_O
```

<a id="sym-914289"></a>

## STimedDataInputTableRow::GetStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 507 · function

```
FSlateColor STimedDataInputTableRow::GetStateColorAndOpacity() const
```

AST · строки 507–523

```
509 Если (Item->CachedEnabled != ECheckBoxState::Unchecked)
511   Выбор ветви — switch (Item->CachedState)
513     Ветка ETimedDataInputState::Connected
514       Возвращает FLinearColor::Green
515     Ветка ETimedDataInputState::Disconnected
516       Возвращает FLinearColor::Red
517     Ветка ETimedDataInputState::Unresponsive
518       Возвращает FLinearColor::Yellow
522 Возвращает FSlateColor::UseForeground()
```

<a id="sym-914290"></a>

## STimedDataInputTableRow::GetDescription

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 526 · function

```
FText STimedDataInputTableRow::GetDescription() const
```

AST · строки 526–529

```
528 Возвращает Item->CachedDescription
```

<a id="sym-914291"></a>

## STimedDataInputTableRow::GetEvaluationOffsetText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 532 · function

```
FText STimedDataInputTableRow::GetEvaluationOffsetText() const
```

AST · строки 532–539

```
534 Если (Item->bIsInput)
536   Возвращает Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? FText::AsNumber(Item->CachedInputEvaluationOffsetSeconds) : FText::AsNumber(Item->CachedInputEvaluationOffsetFrames)
538 Возвращает FText::GetEmpty()
```

<a id="sym-914292"></a>

## STimedDataInputTableRow::GetFloatEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 542 · function

```
double STimedDataInputTableRow::GetFloatEvaluationOffset() const
```

AST · строки 542–546

```
544 Объявляет — const double Result = Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? Item->CachedInputEvaluationOffsetSeconds : Item->CachedInputEvaluationOffsetFrames;
545 Возвращает FMath::RoundToFloat(Result * 10000.0) / 10000.0
```

<a id="sym-914293"></a>

## STimedDataInputTableRow::GetIntEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 549 · function

```
int32 STimedDataInputTableRow::GetIntEvaluationOffset() const
```

Возвращает результат FMath::RoundToInt32 с аргументами Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? Item->CachedInputEvaluationOffsetSeconds : Item->CachedInputEvaluationOffsetFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает FMath::RoundToInt32(Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds ? Item->CachedInputEvaluationOffsetSeconds : Item->CachedInputEvaluationOffsetFrames)
```

<a id="sym-914294"></a>

## STimedDataInputTableRow::SetEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 555 · function

```
void STimedDataInputTableRow::SetEvaluationOffset(double InValue,ETextCommit::Type CommitType)
```

AST · строки 555–580

```
557 Если (GetFloatEvaluationOffset() != InValue && Item->bIsInput)
559   Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
560   Вызывает check(TimedDataMonitorSubsystem)
562   Если (Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Seconds)
564     Записывает в Item->CachedInputEvaluationOffsetSeconds значение InValue
565     Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInSeconds(Item->InputIdentifier, InValue)
567   Иначе
567     Если (Item->CachedInputEvaluationOffsetType == ETimedDataInputEvaluationOffsetType::Frames)
569       Записывает в Item->CachedInputEvaluationOffsetFrames значение InValue
570       Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInFrames(Item->InputIdentifier, InValue)
572     Иначе
574       Вызывает ensure(false)
577   Вызывает OwnerTreeView->MarkSettingsDirty()
578   Вызывает OwnerTreeView->RequestRefresh()
```

<a id="sym-914295"></a>

## STimedDataInputTableRow::SetEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 583 · function

```
void STimedDataInputTableRow::SetEvaluationOffset(int32 InValue,ETextCommit::Type CommitType)
```

AST · строки 583–586

```
585 Вызывает SetEvaluationOffset(static_cast<float>(InValue), CommitType)
```

<a id="sym-914296"></a>

## STimedDataInputTableRow::GetBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 588 · function

```
int32 STimedDataInputTableRow::GetBufferSize() const
```

AST · строки 588–591

```
590 Возвращает Item->CachedBufferSize
```

<a id="sym-914297"></a>

## STimedDataInputTableRow::GetBufferSizeText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 594 · function

```
FText STimedDataInputTableRow::GetBufferSizeText() const
```

AST · строки 594–604

```
596 Если (Item->bIsInput)
598   Возвращает FText::GetEmpty()
600 Иначе
602   Возвращает FText::Format(LOCTEXT("ChannelBufferSizeFormat", "{0}/{1}"), Item->CachedCurrentAmountOfBuffer, Item->CachedBufferSize)
```

<a id="sym-914298"></a>

## STimedDataInputTableRow::SetBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 607 · function

```
void STimedDataInputTableRow::SetBufferSize(int32 InValue,ETextCommit::Type InType)
```

AST · строки 607–627

```
609 Если (GetBufferSize() != InValue)
611   Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
612   Вызывает check(TimedDataMonitorSubsystem)
614   Если (Item->bIsInput)
616     Вызывает TimedDataMonitorSubsystem->SetInputDataBufferSize(Item->InputIdentifier, InValue)
617     Записывает в Item->CachedBufferSize значение TimedDataMonitorSubsystem->GetInputDataBufferSize(Item->InputIdentifier)
619   Иначе
621     Вызывает TimedDataMonitorSubsystem->SetChannelDataBufferSize(Item->ChannelIdentifier, InValue)
622     Записывает в Item->CachedBufferSize значение TimedDataMonitorSubsystem->GetChannelDataBufferSize(Item->ChannelIdentifier)
624   Вызывает OwnerTreeView->MarkSettingsDirty()
625   Вызывает OwnerTreeView->RequestRefresh()
```

<a id="sym-914299"></a>

## STimedDataInputTableRow::CanEditBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 630 · function

```
bool STimedDataInputTableRow::CanEditBufferSize() const
```

AST · строки 630–633

```
632 Возвращает Item->bCachedCanEditBufferSize
```

<a id="sym-914300"></a>

## STimedDataInputTableRow::GetCurrentSampleCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 636 · function

```
int32 STimedDataInputTableRow::GetCurrentSampleCount() const
```

AST · строки 636–639

```
638 Возвращает Item->CachedCurrentAmountOfBuffer
```

<a id="sym-914301"></a>

## STimedDataInputTableRow::OnEvaluationImageBuildMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 641 · function

```
TSharedRef<SWidget> STimedDataInputTableRow::OnEvaluationImageBuildMenu()
```

AST · строки 641–681

```
643 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
645 Объявляет — const ETimedDataInputEvaluationType CurrentEvaluationType = Item->CachedInputEvaluationType;
647 Объявляет — ETimedDataInputEvaluationType LambdaEvaluationType = ETimedDataInputEvaluationType::Timecode;
648 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EvaluationTypeTimecodeLabel", "Timecode"), LOCTEXT("EvaluationTypeTimecodeTooltip", "Evaluate the input base on the engine's timecode value."), FSlateIcon(FTimedDataMonitorEditorStyle::Get().GetStyleSetName(), FTimedDataMonitorEditorStyle::NAME_TimecodeBrush), FUIAction( FExecuteAction::CreateSP(this, &STimedDataInputTableRow::SetInputEvaluationType, LambdaEvaluationType), FCanExecuteAction(), FIsActionChecked::CreateLambda([CurrentEvaluationType, LambdaEvaluationType]() { return CurrentEvaluationType == LambdaEvaluationType; }) ))
658 Записывает в LambdaEvaluationType значение ETimedDataInputEvaluationType::PlatformTime
659 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EvaluationTypePlatformTimeLabel", "Platform Time"), LOCTEXT("EvaluationTypePlatformTimeTooltip", "Evaluate the input base on the engine's time."), FSlateIcon(FTimedDataMonitorEditorStyle::Get().GetStyleSetName(), FTimedDataMonitorEditorStyle::NAME_PlatformTimeBrush), FUIAction( FExecuteAction::CreateSP(this, &STimedDataInputTableRow::SetInputEvaluationType, LambdaEvaluationType), FCanExecuteAction(), FIsActionChecked::CreateLambda([CurrentEvaluationType, LambdaEvaluationType]() { return CurrentEvaluationType == LambdaEvaluationType; }) ))
669 Записывает в LambdaEvaluationType значение ETimedDataInputEvaluationType::None
670 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EvaluationTypeNoneLabel", "No synchronization"), LOCTEXT("EvaluationTypeNoneTooltip", "Do not create any special evaluation (take the latest sample available)."), FSlateIcon(FTimedDataMonitorEditorStyle::Get().GetStyleSetName(), FTimedDataMonitorEditorStyle::NAME_NoEvaluationBrush), FUIAction( FExecuteAction::CreateSP(this, &STimedDataInputTableRow::SetInputEvaluationType, LambdaEvaluationType), FCanExecuteAction(), FIsActionChecked::CreateLambda([CurrentEvaluationType, LambdaEvaluationType]() { return CurrentEvaluationType == LambdaEvaluationType; }) ))
680 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-914302"></a>

## STimedDataInputTableRow::OnEvaluationImageBuildMenu::__anon8031a3f40502

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 655 · function

```
STimedDataInputTableRow::OnEvaluationImageBuildMenu::__anon8031a3f40502()
```

Лямбда AST · строки 655–655

```
655 Захват лямбды — [CurrentEvaluationType, LambdaEvaluationType]
655 Возвращает CurrentEvaluationType == LambdaEvaluationType
```

<a id="sym-914303"></a>

## STimedDataInputTableRow::OnEvaluationImageBuildMenu::__anon8031a3f40602

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 666 · function

```
STimedDataInputTableRow::OnEvaluationImageBuildMenu::__anon8031a3f40602()
```

Лямбда AST · строки 666–666

```
666 Захват лямбды — [CurrentEvaluationType, LambdaEvaluationType]
666 Возвращает CurrentEvaluationType == LambdaEvaluationType
```

<a id="sym-914304"></a>

## STimedDataInputTableRow::OnEvaluationImageBuildMenu::__anon8031a3f40702

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 677 · function

```
STimedDataInputTableRow::OnEvaluationImageBuildMenu::__anon8031a3f40702()
```

Лямбда AST · строки 677–677

```
677 Захват лямбды — [CurrentEvaluationType, LambdaEvaluationType]
677 Возвращает CurrentEvaluationType == LambdaEvaluationType
```

<a id="sym-914305"></a>

## STimedDataInputTableRow::GetEvaluationImage

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 684 · function

```
const FSlateBrush * STimedDataInputTableRow::GetEvaluationImage() const
```

AST · строки 684–695

```
686 Если (Item->CachedInputEvaluationType == ETimedDataInputEvaluationType::Timecode)
688   Возвращает FTimedDataMonitorEditorStyle::Get().GetBrush(FTimedDataMonitorEditorStyle::NAME_TimecodeBrush)
690 Если (Item->CachedInputEvaluationType == ETimedDataInputEvaluationType::PlatformTime)
692   Возвращает FTimedDataMonitorEditorStyle::Get().GetBrush(FTimedDataMonitorEditorStyle::NAME_PlatformTimeBrush)
694 Возвращает FTimedDataMonitorEditorStyle::Get().GetBrush(FTimedDataMonitorEditorStyle::NAME_NoEvaluationBrush)
```

<a id="sym-914306"></a>

## STimedDataInputTableRow::SetInputEvaluationType

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 698 · function

```
void STimedDataInputTableRow::SetInputEvaluationType(ETimedDataInputEvaluationType EvaluationType)
```

AST · строки 698–710

```
700 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
701 Вызывает check(TimedDataMonitorSubsystem)
703 Если (Item->bIsInput)
705   Вызывает TimedDataMonitorSubsystem->SetInputEvaluationType(Item->InputIdentifier, EvaluationType)
707   Вызывает OwnerTreeView->MarkSettingsDirty()
708   Вызывает OwnerTreeView->RequestRefresh()
```

<a id="sym-914307"></a>

## STimedDataInputTableRow::GetBufferUnderflowCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 713 · function

```
FText STimedDataInputTableRow::GetBufferUnderflowCount() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedStatsBufferUnderflow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает FText::AsNumber(Item->CachedStatsBufferUnderflow)
```

<a id="sym-914308"></a>

## STimedDataInputTableRow::GetBufferOverflowCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 718 · function

```
FText STimedDataInputTableRow::GetBufferOverflowCount() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedStatsBufferOverflow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает FText::AsNumber(Item->CachedStatsBufferOverflow)
```

<a id="sym-914309"></a>

## STimedDataInputTableRow::GetFrameDroppedCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 723 · function

```
FText STimedDataInputTableRow::GetFrameDroppedCount() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedStatsFrameDropped. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает FText::AsNumber(Item->CachedStatsFrameDropped)
```

<a id="sym-914310"></a>

## STimedDataInputTableRow::OnEvaluationOffsetTypeChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 728 · function

```
void STimedDataInputTableRow::OnEvaluationOffsetTypeChanged(int32 NewValue,ESelectInfo::Type)
```

AST · строки 728–736

```
730 Вызывает FSlateApplication::Get().ForEachUser([&](FSlateUser& User) { User.ClearFocus(EFocusCause::SetDirectly); })
735 Записывает в Item->CachedInputEvaluationOffsetType значение static_cast<ETimedDataInputEvaluationOffsetType>(NewValue)
```

<a id="sym-914311"></a>

## STimedDataInputTableRow::OnEvaluationOffsetTypeChanged::__anon8031a3f40802

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 731 · function

```
STimedDataInputTableRow::OnEvaluationOffsetTypeChanged::__anon8031a3f40802(FSlateUser& User)
```

Лямбда AST · строки 731–733

```
730 Захват лямбды — [&]
732 Вызывает User.ClearFocus(EFocusCause::SetDirectly)
```

<a id="sym-914312"></a>

## STimedDataInputListView::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 741 · function

```
void STimedDataInputListView::Construct(const FArguments & InArgs,TSharedPtr<STimedDataMonitorPanel> InOwnerPanel)
```

AST · строки 741–830

```
743 Записывает в OwnerPanel значение InOwnerPanel
744 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
745 Вызывает check(TimedDataMonitorSubsystem)
746 Вызывает TimedDataMonitorSubsystem->OnIdentifierListChanged().AddSP(this, &STimedDataInputListView::RequestRebuildSources)
748 Вызывает Super::Construct ( Super::FArguments() .TreeItemsSource(&ListItemsSource) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &STimedDataInputListView::OnGenerateRow) .OnRowReleased(this, &STimedDataInputListView::ReleaseListViewWidget) .OnGetChildren(this, &STimedDataInputListView::GetChildrenForInfo) .OnSelectionChanged(this, &STimedDataInputListView::OnSelectionChanged) .OnIsSelectableOrNavigable(this, &STimedDataInputListView::OnIsSelectableOrNavigable) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .HighlightParentNodesForSelection(true) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(TimedDataListView::HeaderIdName_Enable) .FixedWidth(32) .DefaultLabel(FText::GetEmpty()) [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked(this, &STimedDataInputListView::GetAllEnabledCheckState) .OnCheckStateChanged(this, &STimedDataInputListView::OnToggleAllEnabledCheckState) ] + SHeaderRow::Column(TimedDataListView::HeaderIdName_Icon) .FixedWidth(32) .HAlignCell(EHorizontalAlignment::HAlign_Center) .VAlignCell(EVerticalAlignment::VAlign_Center) .DefaultLabel(FText::GetEmpty()) + SHeaderRow::Column(TimedDataListView::HeaderIdName_Name) .FillWidth(0.33f) .HAlignCell(EHorizontalAlignment::HAlign_Left) .DefaultLabel(LOCTEXT("HeaderName_Name", "Name")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_Description) .FillWidth(0.33f) .HAlignCell(EHorizontalAlignment::HAlign_Left) .DefaultLabel(LOCTEXT("HeaderName_Description", "Last Sample Time")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_EvaluationMode) .FixedWidth(48) .HAlignCell(EHorizontalAlignment::HAlign_Left) .DefaultLabel(LOCTEXT("HeaderName_EvaluationMode", "Eval.")) .DefaultTooltip(LOCTEXT("HeaderTooltip_EvaluationMode", "How the input is evaluated")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_TimeCorrection) .FixedWidth(170) .HAlignCell(EHorizontalAlignment::HAlign_Center) .DefaultLabel(LOCTEXT("HeaderName_TimeCorrection", "Time Correction")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_BufferSize) .FixedWidth(100) .HAlignCell(EHorizontalAlignment::HAlign_Right) .DefaultLabel(LOCTEXT("HeaderName_BufferSize", "Buffer Size")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_BufferUnder) .FixedWidth(50) .HAlignCell(EHorizontalAlignment::HAlign_Right) .DefaultLabel(LOCTEXT("HeaderName_BufferUnder", "B.U.")) .DefaultTooltip(LOCTEXT("HeaderTooltip_BufferUnder", "Number of buffer underflows detected")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_BufferOver) .FixedWidth(50) .HAlignCell(EHorizontalAlignment::HAlign_Right) .DefaultLabel(LOCTEXT("HeaderName_BufferOver", "B.O.")) .DefaultTooltip(LOCTEXT("HeaderTooltip_BufferOver", "Number of buffer overflows detected")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_FrameDrop) .FixedWidth(50) .HAlignCell(EHorizontalAlignment::HAlign_Right) .DefaultLabel(LOCTEXT("HeaderName_FrameDrop", "F.D.")) .DefaultTooltip(LOCTEXT("HeaderTooltip_FrameDrop", "Number of frame drop detected")) + SHeaderRow::Column(TimedDataListView::HeaderIdName_TimingDiagram) .FillWidth(0.33f) .HAlignCell(EHorizontalAlignment::HAlign_Fill) .DefaultLabel(LOCTEXT("HeaderName_TimingDiagram", "Timing Diagram")) ) )
```

<a id="sym-914313"></a>

## STimedDataInputListView::~STimedDataInputListView

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 833 · function

```
STimedDataInputListView::~STimedDataInputListView()
```

AST · строки 833–840

```
835 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
836 Если (TimedDataMonitorSubsystem)
838   Вызывает TimedDataMonitorSubsystem->OnIdentifierListChanged().RemoveAll(this)
```

<a id="sym-914314"></a>

## STimedDataInputListView::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 843 · function

```
void STimedDataInputListView::RequestRefresh()
```

AST · строки 843–849

```
845 Если (TSharedPtr<STimedDataMonitorPanel> OwnerPanelPin = OwnerPanel.Pin())
847   Вызывает OwnerPanelPin->RequestRefresh()
```

<a id="sym-914315"></a>

## STimedDataInputListView::MarkSettingsDirty

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 852 · function

```
void STimedDataInputListView::MarkSettingsDirty()
```

AST · строки 852–858

```
854 Если (TSharedPtr<STimedDataMonitorPanel> OwnerPanelPin = OwnerPanel.Pin())
856   Вызывает OwnerPanelPin->MarkSettingsDirty()
```

<a id="sym-914316"></a>

## STimedDataInputListView::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 861 · function

```
void STimedDataInputListView::UpdateCachedValue()
```

AST · строки 861–887

```
863 Если (bRebuildListRequested)
865   Вызывает RebuildSources()
866   Вызывает RebuildList()
867   Записывает в bRebuildListRequested значение false
870 Перебор — for (FTimedDataInputTableRowDataPtr& RowDataPtr : ListItemsSource)
872   Вызывает RowDataPtr->UpdateCachedValue()
875 Цикл — for (int32 Index = ListRowWidgets.Num() - 1; Index >= 0; --Index)
877   Объявляет — const TSharedPtr<STimedDataInputTableRow> Row = ListRowWidgets[Index].Pin();
878   Если (Row)
880     Вызывает Row->UpdateCachedValue()
882   Иначе
884     Вызывает ListRowWidgets.RemoveAtSwap(Index)
```

<a id="sym-914317"></a>

## STimedDataInputListView::RequestRebuildSources

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 890 · function

```
void STimedDataInputListView::RequestRebuildSources()
```

Выполняет присваивание bRebuildListRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 890–893

```
892 Записывает в bRebuildListRequested значение true
```

<a id="sym-914318"></a>

## STimedDataInputListView::RebuildSources

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 896 · function

```
void STimedDataInputListView::RebuildSources()
```

AST · строки 896–933

```
898 Вызывает ListItemsSource.Reset()
900 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
901 Вызывает check(TimedDataMonitorSubsystem)
903 Объявляет — TArray<FTimedDataMonitorInputIdentifier> Inputs = TimedDataMonitorSubsystem->GetAllInputs();
904 Перебор — for (const FTimedDataMonitorInputIdentifier& InputIdentifier : Inputs)
906   Объявляет — TSharedRef<FTimedDataInputTableRowData> ParentRowData = MakeShared<FTimedDataInputTableRowData>(InputIdentifier);
907   Вызывает ListItemsSource.Add(ParentRowData)
909   Объявляет — TArray<FTimedDataMonitorChannelIdentifier> Channels = TimedDataMonitorSubsystem->GetInputChannels(InputIdentifier);
910   Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : Channels)
912     Объявляет — TSharedRef<FTimedDataInputTableRowData> ChildRowData = MakeShared<FTimedDataInputTableRowData>(ChannelIdentifier);
913     Вызывает ParentRowData->InputChildren.Add(ChildRowData)
917 Операция — struct FSortNamesAlphabetically { bool operator()(const TSharedPtr<FTimedDataInputTableRowData>& LHS, const TSharedPtr<FTimedDataInputTableRowData>& RHS) const { return (LHS->DisplayName.CompareTo(RHS->DisplayName) < 0); } }
925 Вызывает ListItemsSource.Sort(FSortNamesAlphabetically())
927 Перебор — for (FTimedDataInputTableRowDataPtr& TableRowData : ListItemsSource)
929   Вызывает TableRowData->UpdateCachedValue()
932 Вызывает RequestTreeRefresh()
```

<a id="sym-914319"></a>

## STimedDataInputListView::RebuildSources::FSortNamesAlphabetically::operator ()

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 919 · function

```
bool STimedDataInputListView::RebuildSources::FSortNamesAlphabetically::operator ()(const TSharedPtr<FTimedDataInputTableRowData> & LHS,const TSharedPtr<FTimedDataInputTableRowData> & RHS) const
```

AST · строки 919–922

```
921 Возвращает (LHS->DisplayName.CompareTo(RHS->DisplayName) < 0)
```

<a id="sym-914320"></a>

## STimedDataInputListView::GetSelectedInputIdentifier

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 936 · function

```
FTimedDataMonitorInputIdentifier STimedDataInputListView::GetSelectedInputIdentifier() const
```

AST · строки 936–944

```
938 Объявляет — TArray<FTimedDataInputTableRowDataPtr> SelectedRows = GetSelectedItems();
939 Если (SelectedRows.Num() > 0)
941   Возвращает SelectedRows[0]->InputIdentifier
943 Возвращает FTimedDataMonitorInputIdentifier()
```

<a id="sym-914321"></a>

## STimedDataInputListView::GetAllEnabledCheckState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 947 · function

```
ECheckBoxState STimedDataInputListView::GetAllEnabledCheckState() const
```

AST · строки 947–950

```
949 Возвращает ECheckBoxState::Checked
```

<a id="sym-914322"></a>

## STimedDataInputListView::OnToggleAllEnabledCheckState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 953 · function

```
void STimedDataInputListView::OnToggleAllEnabledCheckState(ECheckBoxState CheckBoxState)
```

AST · строки 953–968

```
955 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
956 Вызывает check(TimedDataMonitorSubsystem)
958 Объявляет — bool bIsEnabled = CheckBoxState == ECheckBoxState::Checked;
959 Перебор — for (const FTimedDataInputTableRowDataPtr& RowDataPtr : ListItemsSource)
961   Вызывает TimedDataMonitorSubsystem->SetInputEnabled(RowDataPtr->InputIdentifier, bIsEnabled)
964 Если (TSharedPtr<STimedDataMonitorPanel> OwnerPanelPin = OwnerPanel.Pin())
966   Вызывает OwnerPanelPin->MarkSettingsDirty()
```

<a id="sym-914323"></a>

## STimedDataInputListView::OnGenerateRow

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 971 · function

```
TSharedRef<ITableRow> STimedDataInputListView::OnGenerateRow(FTimedDataInputTableRowDataPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 971–977

```
973 Объявляет — TSharedRef<STimedDataInputTableRow> Row = SNew(STimedDataInputTableRow, OwnerTable, SharedThis<STimedDataInputListView>(this)) .Item(InItem);
975 Вызывает ListRowWidgets.Add(Row)
976 Возвращает Row
```

<a id="sym-914324"></a>

## STimedDataInputListView::ReleaseListViewWidget

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 980 · function

```
void STimedDataInputListView::ReleaseListViewWidget(const TSharedRef<ITableRow> & Row)
```

AST · строки 980–985

```
982 Объявляет — TSharedRef<STimedDataInputTableRow> RefRow = StaticCastSharedRef<STimedDataInputTableRow>(Row);
983 Объявляет — TWeakPtr<STimedDataInputTableRow> WeakRow = RefRow;
984 Вызывает ListRowWidgets.RemoveSingleSwap(WeakRow)
```

<a id="sym-914325"></a>

## STimedDataInputListView::GetChildrenForInfo

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 989 · function

```
void STimedDataInputListView::GetChildrenForInfo(FTimedDataInputTableRowDataPtr InItem,TArray<FTimedDataInputTableRowDataPtr> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->InputChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 989–992

```
991 Записывает в OutChildren значение InItem->InputChildren
```

<a id="sym-914326"></a>

## STimedDataInputListView::OnSelectionChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 995 · function

```
void STimedDataInputListView::OnSelectionChanged(FTimedDataInputTableRowDataPtr InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 995–1004

```
997 Если (SelectInfo != ESelectInfo::Direct)
999   Если (InItem && !InItem->bIsInput)
1001     Вызывает ClearSelection()
```

<a id="sym-914327"></a>

## STimedDataInputListView::OnIsSelectableOrNavigable

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.cpp, строка 1007 · function

```
bool STimedDataInputListView::OnIsSelectableOrNavigable(FTimedDataInputTableRowDataPtr InItem) const
```

AST · строки 1007–1010

```
1009 Возвращает InItem && !InItem->bIsInput
```

<a id="sym-914328"></a>

## STimedDataInputTableRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 45 · function

```
STimedDataInputTableRow::SLATE_BEGIN_ARGS(STimedDataInputTableRow)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-914329"></a>

## STimedDataInputTableRow::SLATE_ARGUMENT

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 46 · prototype

```
STimedDataInputTableRow::SLATE_ARGUMENT(FTimedDataInputTableRowDataPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-914330"></a>

## STimedDataInputTableRow::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 52 · prototype

```
void STimedDataInputTableRow::UpdateCachedValue()
```

[Разбор связанной реализации](symbols-0915.md#sym-914280)

<a id="sym-914331"></a>

## STimedDataInputTableRow::GenerateWidgetForColumn

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 55 · prototype

```
TSharedRef<SWidget> STimedDataInputTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0915.md#sym-914281)

<a id="sym-914332"></a>

## STimedDataInputTableRow::GetEnabledCheckState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 57 · prototype

```
ECheckBoxState STimedDataInputTableRow::GetEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914286)

<a id="sym-914333"></a>

## STimedDataInputTableRow::OnEnabledCheckStateChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 58 · prototype

```
void STimedDataInputTableRow::OnEnabledCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0915.md#sym-914287)

<a id="sym-914334"></a>

## STimedDataInputTableRow::GetStateGlyphs

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 60 · prototype

```
FText STimedDataInputTableRow::GetStateGlyphs() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914288)

<a id="sym-914335"></a>

## STimedDataInputTableRow::GetStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 61 · prototype

```
FSlateColor STimedDataInputTableRow::GetStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914289)

<a id="sym-914336"></a>

## STimedDataInputTableRow::GetDescription

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 63 · prototype

```
FText STimedDataInputTableRow::GetDescription() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914290)

<a id="sym-914337"></a>

## STimedDataInputTableRow::GetFloatEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 64 · prototype

```
double STimedDataInputTableRow::GetFloatEvaluationOffset() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914292)

<a id="sym-914338"></a>

## STimedDataInputTableRow::GetIntEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 65 · prototype

```
int32 STimedDataInputTableRow::GetIntEvaluationOffset() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914293)

<a id="sym-914339"></a>

## STimedDataInputTableRow::GetEvaluationOffsetText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 66 · prototype

```
FText STimedDataInputTableRow::GetEvaluationOffsetText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914291)

<a id="sym-914340"></a>

## STimedDataInputTableRow::SetEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 67 · prototype

```
void STimedDataInputTableRow::SetEvaluationOffset(double NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914294)

<a id="sym-914341"></a>

## STimedDataInputTableRow::SetEvaluationOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 68 · prototype

```
void STimedDataInputTableRow::SetEvaluationOffset(int32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914295)

<a id="sym-914342"></a>

## STimedDataInputTableRow::GetBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 69 · prototype

```
int32 STimedDataInputTableRow::GetBufferSize() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914296)

<a id="sym-914343"></a>

## STimedDataInputTableRow::GetBufferSizeText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 70 · prototype

```
FText STimedDataInputTableRow::GetBufferSizeText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914297)

<a id="sym-914344"></a>

## STimedDataInputTableRow::SetBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 71 · prototype

```
void STimedDataInputTableRow::SetBufferSize(int32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914298)

<a id="sym-914345"></a>

## STimedDataInputTableRow::CanEditBufferSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 72 · prototype

```
bool STimedDataInputTableRow::CanEditBufferSize() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914299)

<a id="sym-914346"></a>

## STimedDataInputTableRow::GetCurrentSampleCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 73 · prototype

```
int32 STimedDataInputTableRow::GetCurrentSampleCount() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914300)

<a id="sym-914347"></a>

## STimedDataInputTableRow::OnEvaluationImageBuildMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 74 · prototype

```
TSharedRef<SWidget> STimedDataInputTableRow::OnEvaluationImageBuildMenu()
```

[Разбор связанной реализации](symbols-0915.md#sym-914301)

<a id="sym-914348"></a>

## STimedDataInputTableRow::GetEvaluationImage

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 75 · prototype

```
const FSlateBrush * STimedDataInputTableRow::GetEvaluationImage() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914305)

<a id="sym-914349"></a>

## STimedDataInputTableRow::SetInputEvaluationType

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 76 · prototype

```
void STimedDataInputTableRow::SetInputEvaluationType(ETimedDataInputEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914306)

<a id="sym-914350"></a>

## STimedDataInputTableRow::GetBufferUnderflowCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 79 · prototype

```
FText STimedDataInputTableRow::GetBufferUnderflowCount() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914307)

Комментарий исходника

```
Queries about buffer stats to display
```

<a id="sym-914351"></a>

## STimedDataInputTableRow::GetBufferOverflowCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 80 · prototype

```
FText STimedDataInputTableRow::GetBufferOverflowCount() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914308)

<a id="sym-914352"></a>

## STimedDataInputTableRow::GetFrameDroppedCount

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 81 · prototype

```
FText STimedDataInputTableRow::GetFrameDroppedCount() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914309)

<a id="sym-914353"></a>

## STimedDataInputTableRow::OnEvaluationOffsetTypeChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 83 · prototype

```
void STimedDataInputTableRow::OnEvaluationOffsetTypeChanged(int32 NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0915.md#sym-914310)

<a id="sym-914354"></a>

## STimedDataInputListView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 100 · function

```
STimedDataInputListView::SLATE_BEGIN_ARGS(STimedDataInputListView)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-914355"></a>

## STimedDataInputListView::SLATE_EVENT

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 101 · prototype

```
STimedDataInputListView::SLATE_EVENT(FOnContextMenuOpening,OnContextMenuOpening)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-914356"></a>

## STimedDataInputListView::~STimedDataInputListView

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 105 · prototype

```
STimedDataInputListView::~STimedDataInputListView()
```

[Разбор связанной реализации](symbols-0915.md#sym-914313)

<a id="sym-914357"></a>

## STimedDataInputListView::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 107 · prototype

```
void STimedDataInputListView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0915.md#sym-914314)

<a id="sym-914358"></a>

## STimedDataInputListView::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 108 · prototype

```
void STimedDataInputListView::UpdateCachedValue()
```

[Разбор связанной реализации](symbols-0915.md#sym-914316)

<a id="sym-914359"></a>

## STimedDataInputListView::MarkSettingsDirty

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 109 · prototype

```
void STimedDataInputListView::MarkSettingsDirty()
```

[Разбор связанной реализации](symbols-0915.md#sym-914315)

<a id="sym-914360"></a>

## STimedDataInputListView::GetSelectedInputIdentifier

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 111 · prototype

```
FTimedDataMonitorInputIdentifier STimedDataInputListView::GetSelectedInputIdentifier() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914320)

<a id="sym-914361"></a>

## STimedDataInputListView::RequestRebuildSources

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 114 · prototype

```
void STimedDataInputListView::RequestRebuildSources()
```

[Разбор связанной реализации](symbols-0915.md#sym-914317)

<a id="sym-914362"></a>

## STimedDataInputListView::RebuildSources

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 115 · prototype

```
void STimedDataInputListView::RebuildSources()
```

[Разбор связанной реализации](symbols-0915.md#sym-914318)

<a id="sym-914363"></a>

## STimedDataInputListView::GetAllEnabledCheckState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 117 · prototype

```
ECheckBoxState STimedDataInputListView::GetAllEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914321)

<a id="sym-914364"></a>

## STimedDataInputListView::OnToggleAllEnabledCheckState

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 118 · prototype

```
void STimedDataInputListView::OnToggleAllEnabledCheckState(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0915.md#sym-914322)

<a id="sym-914365"></a>

## STimedDataInputListView::OnGenerateRow

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 119 · prototype

```
TSharedRef<ITableRow> STimedDataInputListView::OnGenerateRow(FTimedDataInputTableRowDataPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0915.md#sym-914323)

<a id="sym-914366"></a>

## STimedDataInputListView::ReleaseListViewWidget

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 120 · prototype

```
void STimedDataInputListView::ReleaseListViewWidget(const TSharedRef<ITableRow> & Row)
```

[Разбор связанной реализации](symbols-0915.md#sym-914324)

<a id="sym-914367"></a>

## STimedDataInputListView::GetChildrenForInfo

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 121 · prototype

```
void STimedDataInputListView::GetChildrenForInfo(FTimedDataInputTableRowDataPtr InItem,TArray<FTimedDataInputTableRowDataPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0915.md#sym-914325)

<a id="sym-914368"></a>

## STimedDataInputListView::OnSelectionChanged

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 122 · prototype

```
void STimedDataInputListView::OnSelectionChanged(FTimedDataInputTableRowDataPtr InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0915.md#sym-914326)

<a id="sym-914369"></a>

## STimedDataInputListView::OnIsSelectableOrNavigable

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataListView.h, строка 123 · prototype

```
bool STimedDataInputListView::OnIsSelectableOrNavigable(FTimedDataInputTableRowDataPtr InItem) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914327)

<a id="sym-914370"></a>

## STimedDataMonitorBufferVisualizerRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 45 · function

```
STimedDataMonitorBufferVisualizerRow::SLATE_BEGIN_ARGS(STimedDataMonitorBufferVisualizerRow)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-914371"></a>

## STimedDataMonitorBufferVisualizerRow::SLATE_ARGUMENT

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 46 · function

```
STimedDataMonitorBufferVisualizerRow::SLATE_ARGUMENT(TSharedPtr<FTimedDataMonitorBuffervisualizerItem>,Item)
```

Границы Ctags · строки 46–59

```
51 Записывает в Item значение Args._Item
52 Записывает в ListView значение InListView
54 Вызывает SMultiColumnTableRow<TSharedPtr<FTimedDataMonitorBuffervisualizerItem>>::Construct( FSuperRowType::FArguments() .Padding(0.f), OwnerTableView )
```

<a id="sym-914372"></a>

## STimedDataMonitorBufferVisualizerRow::GenerateWidgetForColumn

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 61 · function

```
TSharedRef<SWidget> STimedDataMonitorBufferVisualizerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 61–85

```
63 Если (ColumnName == TimedDataBufferVisualizer::HeaderIdName_DisplayName)
65   Возвращает SNew(SBox) .MinDesiredHeight(40) [ SNew(STextBlock) .Text(Item->ChannelDisplayName) ]
72 Иначе
72   Если (ColumnName == TimedDataBufferVisualizer::HeaderIdName_Visual)
74     Возвращает SAssignNew(DiagramWidget, STimingDiagramWidget, false) .ChannelIdentifier(Item->ChannelIdentifier) .ShowFurther(true) .ShowMean(true) .ShowSigma(true) .ShowSnapshot(true) .UseNiceBrush(false) .SizePerSeconds(this, &STimedDataMonitorBufferVisualizerRow::GetSizeOfSeconds)
84 Возвращает SNullWidget::NullWidget
```

<a id="sym-914373"></a>

## STimedDataMonitorBufferVisualizerRow::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 87 · function

```
void STimedDataMonitorBufferVisualizerRow::UpdateCachedValue()
```

AST · строки 87–93

```
89 Если (DiagramWidget)
91   Вызывает DiagramWidget->UpdateCachedValue()
```

<a id="sym-914374"></a>

## STimedDataMonitorBufferVisualizerRow::GetSizeOfSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 95 · prototype

```
float STimedDataMonitorBufferVisualizerRow::GetSizeOfSeconds() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914379)

<a id="sym-914375"></a>

## STimedDataMonitorBufferVisualizerListView::SupportsKeyboardFocus

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 110 · function

```
bool STimedDataMonitorBufferVisualizerListView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–113

```
112 Возвращает false
```

<a id="sym-914376"></a>

## STimedDataMonitorBufferVisualizerListView::OnKeyDown

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 114 · function

```
FReply STimedDataMonitorBufferVisualizerListView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FReply::Unhandled()
```

<a id="sym-914377"></a>

## STimedDataMonitorBufferVisualizerListView::OnMouseWheel

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 118 · function

```
FReply STimedDataMonitorBufferVisualizerListView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 118–130

```
120 Объявляет — float Scale = 2.f;
121 Объявляет — float MinValue = 2.f;
123 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
125   Обновляет Scale операцией *= с ControlKeyModifier
128 Записывает в SizePerSeconds значение FMath::Max(MinValue, SizePerSeconds + MouseEvent.GetWheelDelta() * Scale)
129 Возвращает FReply::Handled()
```

<a id="sym-914378"></a>

## STimedDataMonitorBufferVisualizerListView::GetSizeOfSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 132 · function

```
float STimedDataMonitorBufferVisualizerListView::GetSizeOfSeconds() const
```

AST · строки 132–135

```
134 Возвращает SizePerSeconds
```

<a id="sym-914379"></a>

## STimedDataMonitorBufferVisualizerRow::GetSizeOfSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 142 · function

```
float STimedDataMonitorBufferVisualizerRow::GetSizeOfSeconds() const
```

AST · строки 142–149

```
144 Если (TSharedPtr<STimedDataMonitorBufferVisualizerListView> ListViewPin = ListView.Pin())
146   Возвращает ListViewPin->GetSizeOfSeconds()
148 Возвращает 100.f
```

<a id="sym-914380"></a>

## STimedDataMonitorBufferVisualizer::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 154 · function

```
void STimedDataMonitorBufferVisualizer::Construct(const FArguments & InArgs)
```

AST · строки 154–183

```
156 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
157 Вызывает check(TimedDataMonitorSubsystem)
158 Вызывает TimedDataMonitorSubsystem->OnIdentifierListChanged().AddSP(this, &STimedDataMonitorBufferVisualizer::RequestRefresh)
160 Записывает в ListViewWidget значение SNew(STimedDataMonitorBufferVisualizerListView) .SelectionMode(ESelectionMode::None) .ListItemsSource(&ListItemsSource) .OnGenerateRow(this, &STimedDataMonitorBufferVisualizer::MakeListViewWidget) .OnRowReleased(this, &STimedDataMonitorBufferVisualizer::ReleaseListViewWidget) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(TimedDataBufferVisualizer::HeaderIdName_DisplayName) .FillWidth(0.2f) .DefaultLabel(FText()) +SHeaderRow::Column(TimedDataBufferVisualizer::HeaderIdName_Visual) .FillWidth(0.8f) .DefaultLabel(FText()) )
176 Операция — ChildSlot [ SNew(SScrollBorder, ListViewWidget.ToSharedRef()) [ ListViewWidget.ToSharedRef() ] ]
```

<a id="sym-914381"></a>

## STimedDataMonitorBufferVisualizer::~STimedDataMonitorBufferVisualizer

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 186 · function

```
STimedDataMonitorBufferVisualizer::~STimedDataMonitorBufferVisualizer()
```

AST · строки 186–192

```
188 Если (UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>())
190   Вызывает TimedDataMonitorSubsystem->OnIdentifierListChanged().RemoveAll(this)
```

<a id="sym-914382"></a>

## STimedDataMonitorBufferVisualizer::Tick

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 195 · function

```
void STimedDataMonitorBufferVisualizer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 195–219

```
197 Объявляет — double RefreshTimer = GetDefault<UTimedDataMonitorEditorSettings>()->RefreshRate;
198 Если (bRefreshRequested || (FApp::GetCurrentTime() - LastRefreshPlatformSeconds > RefreshTimer))
200   Записывает в LastRefreshPlatformSeconds значение FApp::GetCurrentTime()
201   Записывает в bRefreshRequested значение false
203   Вызывает RebuiltListItemsSource()
204   Цикл — for (int32 Index = ListRowWidgets.Num() - 1; Index >= 0; --Index)
206     Объявляет — TSharedPtr<STimedDataMonitorBufferVisualizerRow> Row = ListRowWidgets[Index].Pin();
207     Если (Row == nullptr)
209       Вызывает ListRowWidgets.RemoveAtSwap(Index)
211     Иначе
213       Вызывает Row->UpdateCachedValue()
218 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-914383"></a>

## STimedDataMonitorBufferVisualizer::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 222 · function

```
void STimedDataMonitorBufferVisualizer::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в bRefreshRequested значение true
```

<a id="sym-914384"></a>

## STimedDataMonitorBufferVisualizer::RebuiltListItemsSource

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 228 · function

```
void STimedDataMonitorBufferVisualizer::RebuiltListItemsSource()
```

AST · строки 228–272

```
230 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
231 Вызывает check(TimedDataMonitorSubsystem)
233 Объявляет — TArray<FTimedDataMonitorChannelIdentifier> AllChannelIdentifiers = TimedDataMonitorSubsystem->GetAllEnabledChannels();
235 Объявляет — bool bListModified = false;
238 Цикл — for (int32 Index = ListItemsSource.Num() - 1; Index >= 0; --Index)
240   Объявляет — int32 NumberRemoved = AllChannelIdentifiers.RemoveSingleSwap(ListItemsSource[Index]->ChannelIdentifier, EAllowShrinking::No);
241   Если (NumberRemoved == 0)
243     Записывает в bListModified значение true
244     Вызывает ListItemsSource.RemoveAtSwap(Index)
249 Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : AllChannelIdentifiers)
251   Объявляет — TSharedPtr<FTimedDataMonitorBuffervisualizerItem> ItemPtr = MakeShared<FTimedDataMonitorBuffervisualizerItem>();
252   Записывает в ItemPtr->ChannelIdentifier значение ChannelIdentifier
253   Записывает в ItemPtr->InputIdentifier значение TimedDataMonitorSubsystem->GetChannelInput(ChannelIdentifier)
254   Записывает в ItemPtr->ChannelDisplayName значение TimedDataMonitorSubsystem->GetChannelDisplayName(ChannelIdentifier)
255   Вызывает ListItemsSource.Add(ItemPtr)
256   Записывает в bListModified значение true
259 Если (bListModified)
261   Операция — struct FSortNamesAlphabetically { bool operator()(const TSharedPtr<FTimedDataMonitorBuffervisualizerItem>& LHS, const TSharedPtr<FTimedDataMonitorBuffervisualizerItem>& RHS) const { return (LHS->ChannelDisplayName.CompareTo(RHS->ChannelDisplayName) < 0); } }
269   Вызывает ListItemsSource.Sort(FSortNamesAlphabetically())
270   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-914385"></a>

## STimedDataMonitorBufferVisualizer::RebuiltListItemsSource::FSortNamesAlphabetically::operator ()

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 263 · function

```
bool STimedDataMonitorBufferVisualizer::RebuiltListItemsSource::FSortNamesAlphabetically::operator ()(const TSharedPtr<FTimedDataMonitorBuffervisualizerItem> & LHS,const TSharedPtr<FTimedDataMonitorBuffervisualizerItem> & RHS) const
```

AST · строки 263–266

```
265 Возвращает (LHS->ChannelDisplayName.CompareTo(RHS->ChannelDisplayName) < 0)
```

<a id="sym-914386"></a>

## STimedDataMonitorBufferVisualizer::MakeListViewWidget

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 275 · function

```
TSharedRef<ITableRow> STimedDataMonitorBufferVisualizer::MakeListViewWidget(TSharedPtr<FTimedDataMonitorBuffervisualizerItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 275–281

```
277 Объявляет — TSharedRef<STimedDataMonitorBufferVisualizerRow> Row = SNew(STimedDataMonitorBufferVisualizerRow, OwnerTable, StaticCastSharedRef<STimedDataMonitorBufferVisualizerListView>(OwnerTable)) .Item(Item);
279 Вызывает ListRowWidgets.Add(Row)
280 Возвращает Row
```

<a id="sym-914387"></a>

## STimedDataMonitorBufferVisualizer::ReleaseListViewWidget

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.cpp, строка 284 · function

```
void STimedDataMonitorBufferVisualizer::ReleaseListViewWidget(const TSharedRef<ITableRow> & Row)
```

AST · строки 284–289

```
286 Объявляет — TSharedRef<STimedDataMonitorBufferVisualizerRow> RefRow = StaticCastSharedRef<STimedDataMonitorBufferVisualizerRow>(Row);
287 Объявляет — TWeakPtr<STimedDataMonitorBufferVisualizerRow> WeakRow = RefRow;
288 Вызывает ListRowWidgets.RemoveSingleSwap(WeakRow)
```

<a id="sym-914388"></a>

## STimedDataMonitorBufferVisualizer::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 22 · function

```
STimedDataMonitorBufferVisualizer::SLATE_BEGIN_ARGS(STimedDataMonitorBufferVisualizer)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-914389"></a>

## STimedDataMonitorBufferVisualizer::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 26 · prototype

```
void STimedDataMonitorBufferVisualizer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0915.md#sym-914380)

<a id="sym-914390"></a>

## STimedDataMonitorBufferVisualizer::~STimedDataMonitorBufferVisualizer

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 27 · prototype

```
STimedDataMonitorBufferVisualizer::~STimedDataMonitorBufferVisualizer()
```

[Разбор связанной реализации](symbols-0915.md#sym-914381)

<a id="sym-914391"></a>

## STimedDataMonitorBufferVisualizer::Tick

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 29 · prototype

```
void STimedDataMonitorBufferVisualizer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0915.md#sym-914382)

<a id="sym-914392"></a>

## STimedDataMonitorBufferVisualizer::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 32 · prototype

```
void STimedDataMonitorBufferVisualizer::RequestRefresh()
```

[Разбор связанной реализации](symbols-0915.md#sym-914383)

<a id="sym-914393"></a>

## STimedDataMonitorBufferVisualizer::RebuiltListItemsSource

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 33 · prototype

```
void STimedDataMonitorBufferVisualizer::RebuiltListItemsSource()
```

[Разбор связанной реализации](symbols-0915.md#sym-914384)

<a id="sym-914394"></a>

## STimedDataMonitorBufferVisualizer::MakeListViewWidget

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 34 · prototype

```
TSharedRef<ITableRow> STimedDataMonitorBufferVisualizer::MakeListViewWidget(TSharedPtr<FTimedDataMonitorBuffervisualizerItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0915.md#sym-914386)

<a id="sym-914395"></a>

## STimedDataMonitorBufferVisualizer::ReleaseListViewWidget

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorBufferVisualizer.h, строка 35 · prototype

```
void STimedDataMonitorBufferVisualizer::ReleaseListViewWidget(const TSharedRef<ITableRow> &)
```

[Разбор связанной реализации](symbols-0915.md#sym-914387)

<a id="sym-914396"></a>

## Utilities::CreateApp

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 57 · function

```
TSharedRef<SDockTab> Utilities::CreateApp(const FSpawnTabArgs & Args)
```

AST · строки 57–64

```
59 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(STimedDataMonitorPanel) ]
```

<a id="sym-914397"></a>

## Utilities::CreateBuffersVisualizer

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 66 · function

```
TSharedRef<SDockTab> Utilities::CreateBuffersVisualizer(const FSpawnTabArgs &)
```

AST · строки 66–73

```
68 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(STimedDataMonitorBufferVisualizer) ]
```

<a id="sym-914398"></a>

## STimedDataMonitorPanel::RegisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 80 · function

```
void STimedDataMonitorPanel::RegisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager,TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 80–95

```
82 Если (TabManager)
84   Вызывает TabManager->RegisterTabSpawner(Utilities::NAME_App, FOnSpawnTab::CreateStatic(&Utilities::CreateApp)) .SetDisplayName(LOCTEXT("TabTitle", "Timed Data Monitor")) .SetTooltipText(LOCTEXT("TooltipText", "Monitor inputs that can be time synchronized")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FTimedDataMonitorEditorStyle::Get().GetStyleSetName(), "Img.TimedDataMonitor.Icon"))
91 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(Utilities::NAME_TimedDataMonitorBuffers, FOnSpawnTab::CreateStatic(&Utilities::CreateBuffersVisualizer)) .SetDisplayName(LOCTEXT("BufferVisualizerTitle", "Buffer Visualizer")) .SetTooltipText(LOCTEXT("BufferVisualizerTooltip", "Open buffer visualizer tab for Timed Data Monitor.")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-914399"></a>

## STimedDataMonitorPanel::UnregisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 97 · function

```
void STimedDataMonitorPanel::UnregisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager)
```

AST · строки 97–105

```
99 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(Utilities::NAME_TimedDataMonitorBuffers)
101 Если (TabManager)
103   Вызывает TabManager->UnregisterTabSpawner(Utilities::NAME_App)
```

<a id="sym-914400"></a>

## STimedDataMonitorPanel::GetPanelInstance

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 108 · function

```
TSharedPtr<STimedDataMonitorPanel> STimedDataMonitorPanel::GetPanelInstance()
```

Возвращает результат STimedDataMonitorPanel::WidgetInstance.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает STimedDataMonitorPanel::WidgetInstance.Pin()
```

<a id="sym-914401"></a>

## STimedDataMonitorPanel::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 115 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STimedDataMonitorPanel::Construct(const FArguments & InArgs)
```

AST · строки 115–489

```
117 Записывает в WidgetInstance значение StaticCastSharedRef<STimedDataMonitorPanel>(AsShared())
119 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
120 Если (!MessageLogModule.IsRegisteredLogListing(Utilities::NAME_LogName))
122   Записывает в MessageLogListing значение MessageLogModule.CreateLogListing(Utilities::NAME_LogName)
124 Иначе
126   Записывает в MessageLogListing значение MessageLogModule.GetLogListing(Utilities::NAME_LogName)
129 Вызывает BuildCalibrationArray()
131 Объявляет — TSharedRef<SWidget> MessageLogListingWidget = MessageLogListing.IsValid() ? MessageLogModule.CreateLogListingWidget(MessageLogListing.ToSharedRef()) : SNullWidget::NullWidget;
133 Объявляет — TSharedPtr<SWidget> PerformanceWidget;
135 Объявляет — FProperty* PerformanceThrottlingProperty = FindFieldChecked<FProperty>(UEditorPerformanceSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UEditorPerformanceSettings, bThrottleCPUWhenNotForeground));
136 Вызывает PerformanceThrottlingProperty->GetDisplayNameText()
137 Объявляет — FFormatNamedArguments Arguments;
138 Вызывает Arguments.Add(TEXT("PropertyName"), PerformanceThrottlingProperty->GetDisplayNameText())
139 Объявляет — FText PerformanceWarningText = FText::Format(LOCTEXT("PerformanceWarningMessage", "Warning: The editor setting '{PropertyName}' is currently enabled\nThis will stop editor windows from updating in realtime while the editor is not in focus"), Arguments);
141 Записывает в PerformanceWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SettingsEditor.CheckoutWarningBorder")) .BorderBackgroundColor(FColor(166, 137, 0)) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) .Visibility(this, &STimedDataMonitorPanel::ShowEditorPerformanceThrottlingWarning) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(PerformanceWarningText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .ShadowColorAndOpacity(FLinearColor::Black.CopyWithNewOpacity(0.3f)) .ShadowOffset(FVector2D::UnitVector) ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 10.f, 0.f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &STimedDataMonitorPanel::DisableEditorPerformanceThrottling) .Text(LOCTEXT("PerformanceWarningDisable", "Disable")) ] ]
170 Объявляет — TSharedRef<SWidget> Toolbar = SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(7.f, 5.f)) [ SNew(SHorizontalBox) // Calibrate button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SButton) .ToolTipText(this, &STimedDataMonitorPanel::GetCalibrateButtonTooltip) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .ContentPadding(FMargin(4, 0)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &STimedDataMonitorPanel::OnCalibrateClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(this, &STimedDataMonitorPanel::GetCalibrateButtonImage) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 4.f, 4.f, 4.f) [ SNew(STextBlock) .TextStyle(FTimedDataMonitorEditorStyle::Get(), "TextBlock.Large") .Text(this, &STimedDataMonitorPanel::GetCalibrateButtonText) .ColorAndOpacity(FLinearColor::White) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &STimedDataMonitorPanel::OnCalibrateBuildMenu) ] ] // reset errors button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ResetErrors_ToolTip", "Reset the buffer statistics, message or evaluation time (base on settings).")) .ContentPadding(FMargin(4, 4)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &STimedDataMonitorPanel::OnResetErrorsClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Eraser) .ColorAndOpacity(FLinearColor::White) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &STimedDataMonitorPanel::OnResetBuildMenu) ] ] // Save preset button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("SavePreset_ToolTip", "Save all monitored input settings and the Live Link preset")) .ContentPadding(FMargin(4, 4)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &STimedDataMonitorPanel::OnSavePreset) [ SNew(SImage) .Image(this, &STimedDataMonitorPanel::GetSaveButtonBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // show buffers + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ShowBuffers_ToolTip", "Open the buffer visualizer")) .ContentPadding(FMargin(4, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &STimedDataMonitorPanel::OnShowBuffersClicked) [ SNew(SImage) .Image(FTimedDataMonitorEditorStyle::Get().GetBrush("Img.BufferVisualization")) ] ] // Settings button + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ShowUserSettings_Tip", "Show the general user settings")) .ContentPadding(FMargin(4, 4)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &STimedDataMonitorPanel::OnGeneralUserSettingsClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Cogs) .ColorAndOpacity(FLinearColor::White) ] ] // Spacer + SHorizontalBox::Slot() [ SNew(SSpacer) ] // Status + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.18")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity(this, &STimedDataMonitorPanel::GetEvaluationStateColorAndOpacity) ] // Status test + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 4.f, 6.f, 4.f) [ SNew(STextBlock) .MinDesiredWidth(100) .TextStyle(FTimedDataMonitorEditorStyle::Get(), "TextBlock.Large") .Text(this, &STimedDataMonitorPanel::GetEvaluationStateText) .ColorAndOpacity(FLinearColor::White) ] ];
343 Объявляет — FSlateFontInfo SectionHeaderFont = FCoreStyle::Get().GetFontStyle(TEXT("EmbossedText"));
344 Обновляет SectionHeaderFont.Size операцией += с 4
346 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor::Gray) // Darken the outer border .Padding(0.f) [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() [ Toolbar ] // Timing element + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(FMargin(0.f, 0.f, 2.5f, 0.f)) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(5.f, 2.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(SectionHeaderFont) .Text(LOCTEXT("GenlockLabel", "Genlock")) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TimedDataGenlockWidget, STimedDataGenlock, SharedThis<STimedDataMonitorPanel>(this)) ] ] ] + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(FMargin(2.5f, 0.f, 0.f, 0.f)) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(5.f, 2.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(SectionHeaderFont) .Text(LOCTEXT("TimecodeLabel", "Timecode Provider")) ] + SVerticalBox::Slot() [ SAssignNew(TimedDataTimecodeWidget, STimedDataTimecodeProvider, SharedThis<STimedDataMonitorPanel>(this)) ] ] ] ] // Sources list + SVerticalBox::Slot() .Padding(5.f, 2.5f) .FillHeight(1.f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SAssignNew(TimedDataSourceList, STimedDataInputListView, SharedThis<STimedDataMonitorPanel>(this)) .OnContextMenuOpening(this, &STimedDataMonitorPanel::OnDataListConstructContextMenu) ] ] // Message log + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) .Visibility(this, &STimedDataMonitorPanel::ShowMessageLog) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ MessageLogListingWidget ] ] ] // Show performance warning +SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 0.f, 10.f, 10.f) [ PerformanceWidget.ToSharedRef() ] ] ] + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SettingsEditor.CheckoutWarningBorder")) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f)) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) .Visibility(this, &STimedDataMonitorPanel::GetThrobberVisibility) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SCircularThrobber) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(4, 2)) .OnClicked(this, &STimedDataMonitorPanel::OnCancelCalibration) [ SNew(STextBlock) .Text(LOCTEXT("CancelLabel", "Cancel")) ] ] ] ] ] ]
```

<a id="sym-914402"></a>

## STimedDataMonitorPanel::Tick

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 493 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void STimedDataMonitorPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 493–522

```
495 Объявляет — double RefreshTimer = GetDefault<UTimedDataMonitorEditorSettings>()->RefreshRate;
496 Если (bRefreshRequested || (FApp::GetCurrentTime() - LastCachedValueUpdateTime > RefreshTimer))
498   Записывает в bRefreshRequested значение false
499   Записывает в LastCachedValueUpdateTime значение FApp::GetCurrentTime()
502   Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
503   Вызывает check(TimedDataMonitorSubsystem)
504   Записывает в CachedGlobalEvaluationState значение TimedDataMonitorSubsystem->GetEvaluationState()
507   Если (TimedDataGenlockWidget)
509     Вызывает TimedDataGenlockWidget->UpdateCachedValue(InDeltaTime)
511   Если (TimedDataTimecodeWidget)
513     Вызывает TimedDataTimecodeWidget->UpdateCachedValue()
515   Если (TimedDataSourceList)
517     Вызывает TimedDataSourceList->UpdateCachedValue()
521 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-914403"></a>

## STimedDataMonitorPanel::BuildCalibrationArray

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 525 · function

```
void STimedDataMonitorPanel::BuildCalibrationArray()
```

AST · строки 525–537

```
527 Записывает в CalibrationUIAction[(int32)ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode] значение FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::CalibrateWithTimecode))
529 Записывает в CalibrationUIAction[(int32)ETimedDataMonitorEditorCalibrationType::TimeCorrection] значение FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::ApplyTimeCorrectionAll))
531 Записывает в CalibrationSlateIcon[(int32)ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode] значение FSlateIcon(FTimedDataMonitorEditorStyle::Get().GetStyleSetName(), "Img.Calibration")
532 Записывает в CalibrationSlateIcon[(int32)ETimedDataMonitorEditorCalibrationType::TimeCorrection] значение FSlateIcon(FTimedDataMonitorEditorStyle::Get().GetStyleSetName(), "Img.TimeCorrection")
533 Записывает в CalibrationName[(int32)ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode] значение LOCTEXT("CalibrateButtonLabel", "Calibrate")
534 Записывает в CalibrationName[(int32)ETimedDataMonitorEditorCalibrationType::TimeCorrection] значение LOCTEXT("JamWithTimeButtonLabel", "Time Correction")
535 Записывает в CalibrationTooltip[(int32)ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode] значение LOCTEXT("CalibrateButtonTooltip", "Find range of frames that all inputs has. If it can be found, change the Timecode Provider delay, resize buffers or delay them to accomadate.")
536 Записывает в CalibrationTooltip[(int32)ETimedDataMonitorEditorCalibrationType::TimeCorrection] значение LOCTEXT("JamWithTimeButtonTooltip", "Set the offset of all inputs to match the Timecode value of the Timecode Provider or the Platform Time, depending on their evaluation type. It may resize buffers if they are too small.")
```

<a id="sym-914404"></a>

## STimedDataMonitorPanel::OnCalibrateClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 540 · function

```
FReply STimedDataMonitorPanel::OnCalibrateClicked()
```

AST · строки 540–549

```
542 Объявляет — ETimedDataMonitorEditorCalibrationType CalibrationType = GetDefault<UTimedDataMonitorEditorSettings>()->LastCalibrationType;
543 Если (CalibrationUIAction[(int32)CalibrationType].CanExecuteAction.Execute())
545   Вызывает CalibrationUIAction[(int32)CalibrationType].ExecuteAction.Execute()
548 Возвращает FReply::Handled()
```

<a id="sym-914405"></a>

## STimedDataMonitorPanel::OnCalibrateBuildMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 552 · function

```
TSharedRef<SWidget> STimedDataMonitorPanel::OnCalibrateBuildMenu()
```

AST · строки 552–562

```
554 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
556 Цикл — for (int32 Index = 0; Index < CalibrationArrayCount; ++Index)
558   Вызывает MenuBuilder.AddMenuEntry(CalibrationName[Index], CalibrationTooltip[Index], CalibrationSlateIcon[Index], CalibrationUIAction[Index], NAME_None, EUserInterfaceActionType::RadioButton)
561 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-914406"></a>

## STimedDataMonitorPanel::GetCalibrateButtonTooltip

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 565 · function

```
FText STimedDataMonitorPanel::GetCalibrateButtonTooltip() const
```

AST · строки 565–569

```
567 Объявляет — ETimedDataMonitorEditorCalibrationType CalibrationType = GetDefault<UTimedDataMonitorEditorSettings>()->LastCalibrationType;
568 Возвращает CalibrationTooltip[(int32)CalibrationType]
```

<a id="sym-914407"></a>

## STimedDataMonitorPanel::GetCalibrateButtonImage

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 572 · function

```
const FSlateBrush * STimedDataMonitorPanel::GetCalibrateButtonImage() const
```

AST · строки 572–576

```
574 Объявляет — ETimedDataMonitorEditorCalibrationType CalibrationType = GetDefault<UTimedDataMonitorEditorSettings>()->LastCalibrationType;
575 Возвращает CalibrationSlateIcon[(int32)CalibrationType].GetIcon()
```

<a id="sym-914408"></a>

## STimedDataMonitorPanel::GetCalibrateButtonText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 579 · function

```
FText STimedDataMonitorPanel::GetCalibrateButtonText() const
```

AST · строки 579–583

```
581 Объявляет — ETimedDataMonitorEditorCalibrationType CalibrationType = GetDefault<UTimedDataMonitorEditorSettings>()->LastCalibrationType;
582 Возвращает CalibrationName[(int32)CalibrationType]
```

<a id="sym-914409"></a>

## STimedDataMonitorPanel::OnResetErrorsClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 586 · function

```
FReply STimedDataMonitorPanel::OnResetErrorsClicked()
```

AST · строки 586–602

```
588 Если (IsResetBufferStatChecked())
590   Вызывает OnResetBufferStatClicked()
592 Если (IsClearMessageChecked())
594   Вызывает OnClearMessageClicked()
596 Если (IsResetEvaluationChecked())
598   Вызывает OnResetAllEvaluationTimeClicked()
601 Возвращает FReply::Handled()
```

<a id="sym-914410"></a>

## STimedDataMonitorPanel::OnResetBuildMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 605 · function

```
TSharedRef<SWidget> STimedDataMonitorPanel::OnResetBuildMenu()
```

AST · строки 605–639

```
607 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
609 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetBufferStatisticsLabel", "Reset buffer statistics"), LOCTEXT("ResetBufferStatisticsTooltip", "Reset the buffer statistics."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::OnResetBufferStatClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimedDataMonitorPanel::IsResetBufferStatChecked)) )
618 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetMessageLabel", "Clear messages"), LOCTEXT("ResetMessageTooltip", "Clear the message list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::OnClearMessageClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimedDataMonitorPanel::IsClearMessageChecked)) )
628 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetEvaluationTimeLabel", "Reset Evaluation Time"), LOCTEXT("ResetEvaluationTimeTooltip", "Reset all the evaluation time for all input."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::OnResetAllEvaluationTimeClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimedDataMonitorPanel::IsResetEvaluationChecked)) )
638 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-914411"></a>

## STimedDataMonitorPanel::OnResetBufferStatClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 642 · function

```
void STimedDataMonitorPanel::OnResetBufferStatClicked()
```

AST · строки 642–647

```
644 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
645 Вызывает check(TimedDataMonitorSubsystem)
646 Вызывает TimedDataMonitorSubsystem->ResetAllBufferStats()
```

<a id="sym-914412"></a>

## STimedDataMonitorPanel::IsResetBufferStatChecked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 650 · function

```
bool STimedDataMonitorPanel::IsResetBufferStatChecked() const
```

AST · строки 650–653

```
652 Возвращает GetDefault<UTimedDataMonitorEditorSettings>()->bResetBufferStatEnabled
```

<a id="sym-914413"></a>

## STimedDataMonitorPanel::OnClearMessageClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 656 · function

```
void STimedDataMonitorPanel::OnClearMessageClicked()
```

Передаёт управление MessageLogListing->ClearMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает MessageLogListing->ClearMessages()
```

<a id="sym-914414"></a>

## STimedDataMonitorPanel::IsClearMessageChecked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 662 · function

```
bool STimedDataMonitorPanel::IsClearMessageChecked() const
```

AST · строки 662–665

```
664 Возвращает GetDefault<UTimedDataMonitorEditorSettings>()->bClearMessageEnabled
```

<a id="sym-914415"></a>

## STimedDataMonitorPanel::OnResetAllEvaluationTimeClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 668 · function

```
void STimedDataMonitorPanel::OnResetAllEvaluationTimeClicked()
```

AST · строки 668–678

```
670 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
671 Вызывает check(TimedDataMonitorSubsystem)
672 Объявляет — TArray<FTimedDataMonitorInputIdentifier> AllInputs = TimedDataMonitorSubsystem->GetAllInputs();
673 Перебор — for (const FTimedDataMonitorInputIdentifier& Input : AllInputs)
675   Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInSeconds(Input, 0.f)
677 Вызывает MarkSettingsDirty()
```

<a id="sym-914416"></a>

## STimedDataMonitorPanel::IsResetEvaluationChecked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 681 · function

```
bool STimedDataMonitorPanel::IsResetEvaluationChecked() const
```

AST · строки 681–684

```
683 Возвращает GetDefault<UTimedDataMonitorEditorSettings>()->bResetEvaluationTimeEnabled
```

<a id="sym-914417"></a>

## STimedDataMonitorPanel::OnShowBuffersClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 687 · function

```
FReply STimedDataMonitorPanel::OnShowBuffersClicked()
```

AST · строки 687–691

```
689 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(Utilities::NAME_TimedDataMonitorBuffers))
690 Возвращает FReply::Handled()
```

<a id="sym-914418"></a>

## STimedDataMonitorPanel::OnGeneralUserSettingsClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 694 · function

```
FReply STimedDataMonitorPanel::OnGeneralUserSettingsClicked()
```

AST · строки 694–698

```
696 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "Timed Data Monitor")
697 Возвращает FReply::Handled()
```

<a id="sym-914419"></a>

## STimedDataMonitorPanel::GetEvaluationStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 701 · function

```
FSlateColor STimedDataMonitorPanel::GetEvaluationStateColorAndOpacity() const
```

AST · строки 701–704

```
703 Возвращает (CachedGlobalEvaluationState == ETimedDataMonitorEvaluationState::InsideRange) ? FLinearColor::Green : FLinearColor::Red
```

<a id="sym-914420"></a>

## STimedDataMonitorPanel::GetEvaluationStateText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 707 · function

```
FText STimedDataMonitorPanel::GetEvaluationStateText() const
```

AST · строки 707–720

```
709 Выбор ветви — switch(CachedGlobalEvaluationState)
711   Ветка ETimedDataMonitorEvaluationState::NoSample
712     Возвращает LOCTEXT("EvalState_NoSample", "No Samples")
713   Ветка ETimedDataMonitorEvaluationState::OutsideRange
714     Возвращает LOCTEXT("EvalState_OutsideRange", "Outside Range")
715   Ветка ETimedDataMonitorEvaluationState::InsideRange
716     Возвращает LOCTEXT("EvalState_InsideRange", "Synchronized")
719 Возвращает LOCTEXT("EvalState_Disabled", "Disabled")
```

<a id="sym-914421"></a>

## STimedDataMonitorPanel::OnDataListConstructContextMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 723 · function

```
TSharedPtr<SWidget> STimedDataMonitorPanel::OnDataListConstructContextMenu()
```

AST · строки 723–749

```
725 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
726 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
728 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TimeCorrection", "Time Correction"), FText(), CalibrationSlateIcon[(int32)ETimedDataMonitorEditorCalibrationType::TimeCorrection], FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::ApplyTimeCorrectionOnSelection), FCanExecuteAction::CreateSP(this, &STimedDataMonitorPanel::IsSourceListSectionValid) ) )
738 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetEvaluationTime", "Reset Time Correction"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimedDataMonitorPanel::ResetTimeCorrectionOnSelection), FCanExecuteAction::CreateSP(this, &STimedDataMonitorPanel::IsSourceListSectionValid) ) )
748 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-914422"></a>

## STimedDataMonitorPanel::IsSourceListSectionValid

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 752 · function

```
bool STimedDataMonitorPanel::IsSourceListSectionValid() const
```

AST · строки 752–755

```
754 Возвращает TimedDataSourceList && TimedDataSourceList->GetSelectedInputIdentifier().IsValid()
```

<a id="sym-914423"></a>

## STimedDataMonitorPanel::ApplyTimeCorrectionOnSelection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 758 · function

```
void STimedDataMonitorPanel::ApplyTimeCorrectionOnSelection()
```

AST · строки 758–769

```
760 Если (TimedDataSourceList)
762   Объявляет — const FTimedDataMonitorInputIdentifier SelectedInput = TimedDataSourceList->GetSelectedInputIdentifier();
763   Если (SelectedInput.IsValid())
765     Вызывает ApplyTimeCorrection(SelectedInput)
766     Вызывает MarkSettingsDirty()
```

<a id="sym-914424"></a>

## STimedDataMonitorPanel::ResetTimeCorrectionOnSelection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 772 · function

```
void STimedDataMonitorPanel::ResetTimeCorrectionOnSelection()
```

AST · строки 772–784

```
774 Если (TimedDataSourceList)
776   Объявляет — const FTimedDataMonitorInputIdentifier SelectedInput = TimedDataSourceList->GetSelectedInputIdentifier();
777   Если (SelectedInput.IsValid())
779     Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
780     Вызывает TimedDataMonitorSubsystem->SetInputEvaluationOffsetInSeconds(SelectedInput, 0.f)
781     Вызывает MarkSettingsDirty()
```

<a id="sym-914425"></a>

## STimedDataMonitorPanel::ShowMessageLog

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 787 · function

```
EVisibility STimedDataMonitorPanel::ShowMessageLog() const
```

AST · строки 787–790

```
789 Возвращает MessageLogListing && MessageLogListing->NumMessages(EMessageSeverity::Info) > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-914426"></a>

## STimedDataMonitorPanel::ShowEditorPerformanceThrottlingWarning

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 793 · function

```
EVisibility STimedDataMonitorPanel::ShowEditorPerformanceThrottlingWarning() const
```

AST · строки 793–797

```
795 Объявляет — const UEditorPerformanceSettings* Settings = GetDefault<UEditorPerformanceSettings>();
796 Возвращает Settings->bThrottleCPUWhenNotForeground ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-914427"></a>

## STimedDataMonitorPanel::DisableEditorPerformanceThrottling

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 800 · function

```
FReply STimedDataMonitorPanel::DisableEditorPerformanceThrottling()
```

AST · строки 800–807

```
802 Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
803 Записывает в Settings->bThrottleCPUWhenNotForeground значение false
804 Вызывает Settings->PostEditChange()
805 Вызывает Settings->SaveConfig()
806 Возвращает FReply::Handled()
```

<a id="sym-914428"></a>

## STimedDataMonitorPanel::GetThrobberVisibility

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 810 · function

```
EVisibility STimedDataMonitorPanel::GetThrobberVisibility() const
```

Выбирает возвращаемое выражение по условию MonitorCalibration. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 810–813

```
812 Возвращает MonitorCalibration ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-914429"></a>

## STimedDataMonitorPanel::CalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 816 · function

```
void STimedDataMonitorPanel::CalibrateWithTimecode()
```

AST · строки 816–828

```
818 Вызывает MessageLogListing->ClearMessages()
820 Объявляет — FTimedDataMonitorCalibrationParameters Params = GetDefault<UTimedDataMonitorEditorSettings>()->CalibrationSettings;
821 Объявляет — FTimedDataMonitorCalibration::FOnCalibrationCompletedSignature CompletedCallback = FTimedDataMonitorCalibration::FOnCalibrationCompletedSignature::CreateSP(this, &STimedDataMonitorPanel::CalibrateWithTimecodeCompleted);
823 Записывает в MonitorCalibration значение MakeUnique<FTimedDataMonitorCalibration>()
824 Вызывает MonitorCalibration->CalibrateWithTimecode(Params, CompletedCallback)
826 Записывает в GetMutableDefault<UTimedDataMonitorEditorSettings>()->LastCalibrationType значение ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode
827 Вызывает GetMutableDefault<UTimedDataMonitorEditorSettings>()->SaveConfig()
```

<a id="sym-914430"></a>

## STimedDataMonitorPanel::CalibrateWithTimecodeCompleted

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 830 · function

```
void STimedDataMonitorPanel::CalibrateWithTimecodeCompleted(FTimedDataMonitorCalibrationResult Result)
```

AST · строки 830–898

```
832 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
833 Вызывает MonitorCalibration.Reset()
834 Вызывает MarkSettingsDirty()
836 Если (Result.ReturnCode != ETimedDataMonitorCalibrationReturnCode::Succeeded)
838   Выбор ветви — switch (Result.ReturnCode)
840     Ветка ETimedDataMonitorCalibrationReturnCode::Succeeded
841       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Info , LOCTEXT("CalibrateSucceeded", "Calibration succeeded.")))
843       Выходит из ближайшего цикла или switch — break;
844     Ветка ETimedDataMonitorCalibrationReturnCode::Failed_NoTimecode
845       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , LOCTEXT("CalibrateFailed_NoTimecode", "The timecode provider doesn't have a proper timecode value.")))
847       Выходит из ближайшего цикла или switch — break;
848     Ветка ETimedDataMonitorCalibrationReturnCode::Failed_UnresponsiveInput
849       Перебор — for (const FTimedDataMonitorInputIdentifier& Identifier : Result.FailureInputIdentifiers)
851         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("CalibrateFailed_UnresponsiveInput", "The input '{0}' is unresponsive."), TimedDataMonitorSubsystem->GetInputDisplayName(Identifier))))
854       Выходит из ближайшего цикла или switch — break;
855     Ветка ETimedDataMonitorCalibrationReturnCode::Failed_InvalidEvaluationType
856       Перебор — for (const FTimedDataMonitorInputIdentifier& Identifier : Result.FailureInputIdentifiers)
858         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("CalibrationFailed_InvalidEvaluationType", "The input '{0}' is not evaluated in timecode."), TimedDataMonitorSubsystem->GetInputDisplayName(Identifier))))
861       Выходит из ближайшего цикла или switch — break;
862     Ветка ETimedDataMonitorCalibrationReturnCode::Failed_InvalidFrameRate
863       Перебор — for (const FTimedDataMonitorInputIdentifier& Identifier : Result.FailureInputIdentifiers)
865         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("CalibrationFailed_InvalidFrameRate", "The input '{0}' has an invalid frame rate."), TimedDataMonitorSubsystem->GetInputDisplayName(Identifier))))
868       Выходит из ближайшего цикла или switch — break;
869     Ветка ETimedDataMonitorCalibrationReturnCode::Failed_NoDataBuffered
870       Перебор — for (const FTimedDataMonitorInputIdentifier& Identifier : Result.FailureInputIdentifiers)
872         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("CalibrationFailed_NoDataBuffered", "The input '{0}' has at least one channel that does not data buffured."), TimedDataMonitorSubsystem->GetInputDisplayName(Identifier))))
875       Выходит из ближайшего цикла или switch — break;
876     Ветка ETimedDataMonitorCalibrationReturnCode::Failed_Reset
877       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , LOCTEXT("CalibrationFailed_Reset", "The process was manually interrupted.")))
879       Выходит из ближайшего цикла или switch — break;
880     Ветка ETimedDataMonitorCalibrationReturnCode::Retry_NotEnoughData
881       Перебор — for (const FTimedDataMonitorInputIdentifier& Identifier : Result.FailureInputIdentifiers)
883         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("CalibrationFailed_IncreaseBufferSize", "No interval could be found. The buffer size that is required for input '{0}' should be enough. It doesn't contain enough data."), TimedDataMonitorSubsystem->GetInputDisplayName(Identifier))))
886       Выходит из ближайшего цикла или switch — break;
887     Ветка ETimedDataMonitorCalibrationReturnCode::Retry_IncreaseBufferSize
888       Перебор — for (const FTimedDataMonitorInputIdentifier& Identifier : Result.FailureInputIdentifiers)
890         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Warning , FText::Format(LOCTEXT("CalibrationRetry_IncreaseBufferSize", "No interval could be found. The buffer size of input '{0}' has been increased. You may retry when the buffer will be full."), TimedDataMonitorSubsystem->GetInputDisplayName(Identifier))))
893       Выходит из ближайшего цикла или switch — break;
894     Ветка default
895       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-914431"></a>

## STimedDataMonitorPanel::ApplyTimeCorrectionAll

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 901 · function

```
void STimedDataMonitorPanel::ApplyTimeCorrectionAll()
```

AST · строки 901–929

```
903 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
904 Вызывает check(TimedDataMonitorSubsystem)
906 Вызывает MessageLogListing->ClearMessages()
908 Объявляет — TArray<FTimedDataMonitorInputIdentifier> AllInputs = TimedDataMonitorSubsystem->GetAllInputs();
909 Объявляет — bool bAllSucceeded = true;
910 Перебор — for (const FTimedDataMonitorInputIdentifier& InputIndentifier : AllInputs)
912   Если (TimedDataMonitorSubsystem->GetInputEnabled(InputIndentifier) != ETimedDataMonitorInputEnabled::Disabled)
914     Объявляет — ETimedDataMonitorTimeCorrectionReturnCode Result = ApplyTimeCorrection(InputIndentifier);
915     Записывает в bAllSucceeded значение bAllSucceeded && (Result == ETimedDataMonitorTimeCorrectionReturnCode::Succeeded)
919 Если (bAllSucceeded)
921   Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Info , LOCTEXT("JamSucceeded", "Time Correction succeeded.")))
925 Вызывает MarkSettingsDirty()
927 Записывает в GetMutableDefault<UTimedDataMonitorEditorSettings>()->LastCalibrationType значение ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode
928 Вызывает GetMutableDefault<UTimedDataMonitorEditorSettings>()->SaveConfig()
```

<a id="sym-914432"></a>

## STimedDataMonitorPanel::ApplyTimeCorrection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 932 · function

```
ETimedDataMonitorTimeCorrectionReturnCode STimedDataMonitorPanel::ApplyTimeCorrection(const FTimedDataMonitorInputIdentifier & InputIdentifier)
```

AST · строки 932–1012

```
934 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
935 Вызывает check(TimedDataMonitorSubsystem)
937 Объявляет — const FTimedDataMonitorTimeCorrectionResult Result = FTimedDataMonitorCalibration::ApplyTimeCorrection(InputIdentifier, GetDefault<UTimedDataMonitorEditorSettings>()->TimeCorrectionSettings);
938 Выбор ветви — switch (Result.ReturnCode)
940   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Failed_InvalidInput
941     Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , LOCTEXT("JamFailed_InvalidInput", "The input identifier was invalid.")))
943     Выходит из ближайшего цикла или switch — break;
944   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Failed_NoTimecode
945     Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , LOCTEXT("JamFailed_NoTimecode", "The timecode provider doesn't have a proper timecode value.")))
947     Выходит из ближайшего цикла или switch — break;
948   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Failed_UnresponsiveInput
949     Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : Result.FailureChannelIdentifiers)
951       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamFailed_UnresponsiveInput", "The channel '{0}' is unresponsive."), TimedDataMonitorSubsystem->GetChannelDisplayName(ChannelIdentifier))))
954     Выходит из ближайшего цикла или switch — break;
955   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Failed_NoDataBuffered
956     Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : Result.FailureChannelIdentifiers)
958       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamFailed_NoDataBuffered", "The channel '{0}' has not data buffered."), TimedDataMonitorSubsystem->GetChannelDisplayName(ChannelIdentifier))))
961     Выходит из ближайшего цикла или switch — break;
962   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Failed_BufferCouldNotBeResize
963     Если (Result.FailureChannelIdentifiers.Num() > 0)
965       Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : Result.FailureChannelIdentifiers)
967         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamFailed_BufferSizeHaveBeenMaxed_Channel", "The buffer size of channel '{0}' could not be increased."), TimedDataMonitorSubsystem->GetChannelDisplayName(ChannelIdentifier))))
971     Иначе
973       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamFailed_BufferSizeHaveBeenMaxed_Input", "The buffer size of input '{0}' could not be increased."), TimedDataMonitorSubsystem->GetInputDisplayName(InputIdentifier))))
976     Выходит из ближайшего цикла или switch — break;
977   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Retry_NotEnoughData
978     Если (Result.FailureChannelIdentifiers.Num() > 0)
980       Перебор — for (const FTimedDataMonitorChannelIdentifier& ChannelIdentifier : Result.FailureChannelIdentifiers)
982         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamRetry_IncreaseBufferSize_Channel", "No interval could be found. The buffer  that is required for channel '{0}' could not be increased."), TimedDataMonitorSubsystem->GetChannelDisplayName(ChannelIdentifier))))
986     Иначе
988       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamRetry_IncreaseBufferSize_Input", "No interval could be found. The buffer size that is required for input '{0}' should be enough. It doesn't contain enough data."), TimedDataMonitorSubsystem->GetInputDisplayName(InputIdentifier))))
991     Выходит из ближайшего цикла или switch — break;
992   Ветка ETimedDataMonitorTimeCorrectionReturnCode::Retry_IncreaseBufferSize
993     Если (Result.FailureChannelIdentifiers.Num() > 0)
995       Перебор — for (const FTimedDataMonitorChannelIdentifier& Identifier : Result.FailureChannelIdentifiers)
997         Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Warning , FText::Format(LOCTEXT("JamRetry_BufferSizeHasBeenIncrease_Channel", "The buffer size of channel '{0}' needed to be increased. Retry."), TimedDataMonitorSubsystem->GetChannelDisplayName(Identifier))))
1001     Иначе
1003       Вызывает MessageLogListing->AddMessage(FTokenizedMessage::Create(EMessageSeverity::Error , FText::Format(LOCTEXT("JamRetry_BufferSizeHasBeenIncrease_Input", "The buffer size of input '{0}' needed to be increased. Retry."), TimedDataMonitorSubsystem->GetInputDisplayName(InputIdentifier))))
1006     Выходит из ближайшего цикла или switch — break;
1007   Ветка default
1008     Выходит из ближайшего цикла или switch — break;
1011 Возвращает Result.ReturnCode
```

<a id="sym-914433"></a>

## STimedDataMonitorPanel::OnCancelCalibration

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1015 · function

```
FReply STimedDataMonitorPanel::OnCancelCalibration()
```

AST · строки 1015–1022

```
1017 Если (MonitorCalibration)
1019   Вызывает MonitorCalibration.Reset()
1021 Возвращает FReply::Handled()
```

<a id="sym-914434"></a>

## STimedDataMonitorPanel::GetLiveLinkClient

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1024 · function

```
FLiveLinkClient * STimedDataMonitorPanel::GetLiveLinkClient() const
```

AST · строки 1024–1031

```
1026 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
1028   Возвращает static_cast<FLiveLinkClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName))
1030 Возвращает nullptr
```

<a id="sym-914435"></a>

## SavePresetUtils::OpenSaveDialog

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1035 · function

```
bool SavePresetUtils::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

AST · строки 1035–1053

```
1037 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1038 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
1039 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
1040 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(ULiveLinkPreset::StaticClass()->GetClassPathName())
1041 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
1042 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveLiveLinkPresetDialogTitle", "Save Live Link Preset")
1044 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1045 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
1047 Если (!SaveObjectPath.IsEmpty())
1049   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
1050   Возвращает true
1052 Возвращает false
```

<a id="sym-914436"></a>

## SavePresetUtils::GetSavePresetPackageName

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1055 · function

```
bool SavePresetUtils::GetSavePresetPackageName(FString & OutName)
```

AST · строки 1055–1107

```
1057 Объявляет — ULiveLinkUserSettings* ConfigSettings = GetMutableDefault<ULiveLinkUserSettings>();
1059 Объявляет — FDateTime Today = FDateTime::Now();
1060 Объявляет — TMap<FString, FStringFormatArg> FormatArgs;
1061 Вызывает FormatArgs.Add(TEXT("date"), Today.ToString(TEXT("%Y-%m-%d-%H%M%S")))
1063 Объявляет — const FString DefaultSaveDirectory = FString::Format(*ConfigSettings->GetPresetSaveDir().Path, FormatArgs);
1065 Объявляет — FString DialogStartPath;
1067 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultSaveDirectory, DialogStartPath)
1069 Если (DialogStartPath.IsEmpty())
1071   Записывает в DialogStartPath значение TEXT("/Game")
1074 Объявляет — FString DefaultName = LOCTEXT("NewLiveLinkPreset", "NewLiveLinkPreset").ToString();
1076 Объявляет — FString UniquePackageName;
1077 Объявляет — FString UniqueAssetName;
1078 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1080 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DialogStartPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
1082 Объявляет — FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
1083 Объявляет — FString UserPackageName;
1084 Объявляет — FString NewPackageName;
1086 Объявляет — bool bFilenameValid = false;
1088 Цикл с условием — while (!bFilenameValid)
1090   Если (!OpenSaveDialog(DialogStartPath, DialogStartName, UserPackageName))
1092     Возвращает false
1095   Записывает в NewPackageName значение UserPackageName
1097   Объявляет — FText OutError;
1098   Записывает в bFilenameValid значение FPackageName::IsValidLongPackageName(NewPackageName, false, &OutError)
1101 Записывает в ConfigSettings->PresetSaveDir.Path значение FPackageName::GetLongPackagePath(UserPackageName)
1102 Вызывает ConfigSettings->SaveConfig()
1104 Записывает в OutName значение MoveTemp(NewPackageName)
1106 Возвращает true
```

<a id="sym-914437"></a>

## STimedDataMonitorPanel::CollectInputSettingsPackages

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1110 · function

```
void STimedDataMonitorPanel::CollectInputSettingsPackages(TArray<UPackage * > & OutPackages)
```

AST · строки 1110–1159

```
1113 Если (UTimecodeProvider* TimecodeProvider = GEngine->GetTimecodeProvider())
1115   Если (TimecodeProvider->GetOuter() != GEngine)
1117     Объявляет — UPackage* Package = TimecodeProvider->GetPackage();
1118     Если (Package && Package != GetTransientPackage())
1120       Вызывает TimecodeProvider->MarkPackageDirty()
1121       Вызывает OutPackages.AddUnique(Package)
1126 Объявляет — UTimedDataMonitorSubsystem* Subsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
1128 Если (!Subsystem)
1130   Завершает вызов без значения
1133 Объявляет — TArray<FTimedDataMonitorInputIdentifier> AllInputs = Subsystem->GetAllInputs();
1135 Перебор — for (const FTimedDataMonitorInputIdentifier& InputId : AllInputs)
1137   Объявляет — ITimedDataInput* Input = Subsystem->GetTimedDataInput(InputId);
1139   Если (!Input)
1141     Переходит к следующей итерации — continue;
1144   Объявляет — UObject* SettingsObject = Input->GetSettingsObject();
1146   Если (!SettingsObject)
1148     Переходит к следующей итерации — continue;
1151   Объявляет — UPackage* Package = SettingsObject->GetPackage();
1153   Если (Package && Package != GetTransientPackage())
1155     Вызывает SettingsObject->MarkPackageDirty()
1156     Вызывает OutPackages.AddUnique(Package)
```

<a id="sym-914438"></a>

## STimedDataMonitorPanel::GetSaveButtonBrush

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1161 · function

```
const FSlateBrush * STimedDataMonitorPanel::GetSaveButtonBrush() const
```

AST · строки 1161–1164

```
1163 Возвращает FAppStyle::GetBrush(bSettingsDirty ? TEXT("Icons.SaveChanged") : TEXT("Icons.Save"))
```

<a id="sym-914439"></a>

## STimedDataMonitorPanel::OnSavePreset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1166 · function

```
FReply STimedDataMonitorPanel::OnSavePreset()
```

AST · строки 1166–1205

```
1168 Объявляет — FLiveLinkClient* LiveLinkClient = GetLiveLinkClient();
1169 Объявляет — const bool bHasLiveLinkSources = LiveLinkClient && !LiveLinkClient->GetSources().IsEmpty();
1172 Если (bHasLiveLinkSources && !LiveLinkClient->GetLastSavedPreset())
1174   Вызывает OnSaveAsPreset()
1175   Возвращает FReply::Handled()
1178 Объявляет — TArray<UPackage*> PackagesToSave;
1180 Если (bHasLiveLinkSources)
1182   Объявляет — ULiveLinkPreset* CurrentPreset = LiveLinkClient->GetLastSavedPreset();
1183   Объявляет — FScopedTransaction Transaction(LOCTEXT("SavePreset", "Save Preset"));
1184   Вызывает CurrentPreset->BuildFromClient()
1185   Вызывает CurrentPreset->MarkPackageDirty()
1186   Вызывает PackagesToSave.Add(CurrentPreset->GetPackage())
1189 Вызывает CollectInputSettingsPackages(PackagesToSave)
1191 Если (!PackagesToSave.IsEmpty())
1193   Объявляет — const FEditorFileUtils::EPromptReturnCode Result = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false);
1194   Если (Result == FEditorFileUtils::PR_Success)
1196     Записывает в bSettingsDirty значение false
1199 Иначе
1201   Записывает в bSettingsDirty значение false
1204 Возвращает FReply::Handled()
```

<a id="sym-914440"></a>

## STimedDataMonitorPanel::OnSaveAsPreset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.cpp, строка 1207 · function

```
void STimedDataMonitorPanel::OnSaveAsPreset()
```

AST · строки 1207–1244

```
1209 Объявляет — FString PackageName;
1210 Если (!SavePresetUtils::GetSavePresetPackageName(PackageName))
1212   Завершает вызов без значения
1215 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveAsPreset", "Save As Preset"));
1217 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
1218 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
1219 Объявляет — ULiveLinkPreset* NewPreset = NewObject<ULiveLinkPreset>(NewPackage, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional);
1221 Если (NewPreset)
1223   Объявляет — TArray<UPackage*> PackagesToSave;
1225   Вызывает NewPreset->BuildFromClient()
1226   Вызывает NewPreset->MarkPackageDirty()
1227   Вызывает FAssetRegistryModule::AssetCreated(NewPreset)
1228   Вызывает PackagesToSave.Add(NewPackage)
1230   Вызывает CollectInputSettingsPackages(PackagesToSave)
1232   Объявляет — const FEditorFileUtils::EPromptReturnCode Result = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false);
1233   Если (Result == FEditorFileUtils::PR_Success)
1235     Записывает в bSettingsDirty значение false
1237     Объявляет — FLiveLinkClient* LiveLinkClient = GetLiveLinkClient();
1238     Если (LiveLinkClient)
1240       Вызывает LiveLinkClient->SetLastSavedPreset(NewPreset)
```

<a id="sym-914441"></a>

## STimedDataMonitorPanel::RegisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 33 · prototype

```
void STimedDataMonitorPanel::RegisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager,TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0915.md#sym-914398)

<a id="sym-914442"></a>

## STimedDataMonitorPanel::UnregisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 34 · prototype

```
void STimedDataMonitorPanel::UnregisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0915.md#sym-914399)

<a id="sym-914443"></a>

## STimedDataMonitorPanel::GetPanelInstance

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 35 · prototype

```
TSharedPtr<STimedDataMonitorPanel> STimedDataMonitorPanel::GetPanelInstance()
```

[Разбор связанной реализации](symbols-0915.md#sym-914400)

<a id="sym-914444"></a>

## STimedDataMonitorPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 43 · function

```
STimedDataMonitorPanel::SLATE_BEGIN_ARGS(STimedDataMonitorPanel)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-914445"></a>

## STimedDataMonitorPanel::SLATE_END_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 44 · prototype

```
STimedDataMonitorPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-914446"></a>

## STimedDataMonitorPanel::Tick

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 48 · prototype

```
void STimedDataMonitorPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-914447"></a>

## STimedDataMonitorPanel::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 50 · function

```
void STimedDataMonitorPanel::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bRefreshRequested значение true
```

<a id="sym-914448"></a>

## STimedDataMonitorPanel::MarkSettingsDirty

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 53 · function

```
void STimedDataMonitorPanel::MarkSettingsDirty()
```

Выполняет присваивание bSettingsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bSettingsDirty значение true
```

<a id="sym-914449"></a>

## STimedDataMonitorPanel::OnCalibrateClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 59 · prototype

```
FReply STimedDataMonitorPanel::OnCalibrateClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914404)

<a id="sym-914450"></a>

## STimedDataMonitorPanel::OnCalibrateBuildMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 60 · prototype

```
TSharedRef<SWidget> STimedDataMonitorPanel::OnCalibrateBuildMenu()
```

[Разбор связанной реализации](symbols-0915.md#sym-914405)

<a id="sym-914451"></a>

## STimedDataMonitorPanel::GetCalibrateButtonTooltip

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 61 · prototype

```
FText STimedDataMonitorPanel::GetCalibrateButtonTooltip() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914406)

<a id="sym-914452"></a>

## STimedDataMonitorPanel::GetCalibrateButtonImage

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 62 · prototype

```
const FSlateBrush * STimedDataMonitorPanel::GetCalibrateButtonImage() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914407)

<a id="sym-914453"></a>

## STimedDataMonitorPanel::GetCalibrateButtonText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 63 · prototype

```
FText STimedDataMonitorPanel::GetCalibrateButtonText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914408)

<a id="sym-914454"></a>

## STimedDataMonitorPanel::OnResetErrorsClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 64 · prototype

```
FReply STimedDataMonitorPanel::OnResetErrorsClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914409)

<a id="sym-914455"></a>

## STimedDataMonitorPanel::OnResetBuildMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 65 · prototype

```
TSharedRef<SWidget> STimedDataMonitorPanel::OnResetBuildMenu()
```

[Разбор связанной реализации](symbols-0915.md#sym-914410)

<a id="sym-914456"></a>

## STimedDataMonitorPanel::OnResetBufferStatClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 66 · prototype

```
void STimedDataMonitorPanel::OnResetBufferStatClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914411)

<a id="sym-914457"></a>

## STimedDataMonitorPanel::IsResetBufferStatChecked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 67 · prototype

```
bool STimedDataMonitorPanel::IsResetBufferStatChecked() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914412)

<a id="sym-914458"></a>

## STimedDataMonitorPanel::OnClearMessageClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 68 · prototype

```
void STimedDataMonitorPanel::OnClearMessageClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914413)

<a id="sym-914459"></a>

## STimedDataMonitorPanel::IsClearMessageChecked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 69 · prototype

```
bool STimedDataMonitorPanel::IsClearMessageChecked() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914414)

<a id="sym-914460"></a>

## STimedDataMonitorPanel::OnResetAllEvaluationTimeClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 70 · prototype

```
void STimedDataMonitorPanel::OnResetAllEvaluationTimeClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914415)

<a id="sym-914461"></a>

## STimedDataMonitorPanel::IsResetEvaluationChecked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 71 · prototype

```
bool STimedDataMonitorPanel::IsResetEvaluationChecked() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914416)

<a id="sym-914462"></a>

## STimedDataMonitorPanel::OnShowBuffersClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 72 · prototype

```
FReply STimedDataMonitorPanel::OnShowBuffersClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914417)

<a id="sym-914463"></a>

## STimedDataMonitorPanel::OnGeneralUserSettingsClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 73 · prototype

```
FReply STimedDataMonitorPanel::OnGeneralUserSettingsClicked()
```

[Разбор связанной реализации](symbols-0915.md#sym-914418)

<a id="sym-914464"></a>

## STimedDataMonitorPanel::GetEvaluationStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 74 · prototype

```
FSlateColor STimedDataMonitorPanel::GetEvaluationStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914419)

<a id="sym-914465"></a>

## STimedDataMonitorPanel::GetEvaluationStateText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 75 · prototype

```
FText STimedDataMonitorPanel::GetEvaluationStateText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914420)

<a id="sym-914466"></a>

## STimedDataMonitorPanel::OnDataListConstructContextMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 76 · prototype

```
TSharedPtr<SWidget> STimedDataMonitorPanel::OnDataListConstructContextMenu()
```

[Разбор связанной реализации](symbols-0915.md#sym-914421)

<a id="sym-914467"></a>

## STimedDataMonitorPanel::IsSourceListSectionValid

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 77 · prototype

```
bool STimedDataMonitorPanel::IsSourceListSectionValid() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914422)

<a id="sym-914468"></a>

## STimedDataMonitorPanel::ApplyTimeCorrectionOnSelection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 78 · prototype

```
void STimedDataMonitorPanel::ApplyTimeCorrectionOnSelection()
```

[Разбор связанной реализации](symbols-0915.md#sym-914423)

<a id="sym-914469"></a>

## STimedDataMonitorPanel::ResetTimeCorrectionOnSelection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 79 · prototype

```
void STimedDataMonitorPanel::ResetTimeCorrectionOnSelection()
```

[Разбор связанной реализации](symbols-0915.md#sym-914424)

<a id="sym-914470"></a>

## STimedDataMonitorPanel::ShowMessageLog

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 81 · prototype

```
EVisibility STimedDataMonitorPanel::ShowMessageLog() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914425)

<a id="sym-914471"></a>

## STimedDataMonitorPanel::ShowEditorPerformanceThrottlingWarning

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 82 · prototype

```
EVisibility STimedDataMonitorPanel::ShowEditorPerformanceThrottlingWarning() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914426)

<a id="sym-914472"></a>

## STimedDataMonitorPanel::DisableEditorPerformanceThrottling

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 83 · prototype

```
FReply STimedDataMonitorPanel::DisableEditorPerformanceThrottling()
```

[Разбор связанной реализации](symbols-0915.md#sym-914427)

<a id="sym-914473"></a>

## STimedDataMonitorPanel::GetThrobberVisibility

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 85 · prototype

```
EVisibility STimedDataMonitorPanel::GetThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914428)

<a id="sym-914474"></a>

## STimedDataMonitorPanel::BuildCalibrationArray

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 87 · prototype

```
void STimedDataMonitorPanel::BuildCalibrationArray()
```

[Разбор связанной реализации](symbols-0915.md#sym-914403)

<a id="sym-914475"></a>

## STimedDataMonitorPanel::CalibrateWithTimecode

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 88 · prototype

```
void STimedDataMonitorPanel::CalibrateWithTimecode()
```

[Разбор связанной реализации](symbols-0915.md#sym-914429)

<a id="sym-914476"></a>

## STimedDataMonitorPanel::CalibrateWithTimecodeCompleted

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 89 · prototype

```
void STimedDataMonitorPanel::CalibrateWithTimecodeCompleted(FTimedDataMonitorCalibrationResult)
```

[Разбор связанной реализации](symbols-0915.md#sym-914430)

<a id="sym-914477"></a>

## STimedDataMonitorPanel::ApplyTimeCorrectionAll

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 90 · prototype

```
void STimedDataMonitorPanel::ApplyTimeCorrectionAll()
```

[Разбор связанной реализации](symbols-0915.md#sym-914431)

<a id="sym-914478"></a>

## STimedDataMonitorPanel::ApplyTimeCorrection

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 91 · prototype

```
ETimedDataMonitorTimeCorrectionReturnCode STimedDataMonitorPanel::ApplyTimeCorrection(const FTimedDataMonitorInputIdentifier & InputIndentifier)
```

[Разбор связанной реализации](symbols-0915.md#sym-914432)

<a id="sym-914479"></a>

## STimedDataMonitorPanel::OnCancelCalibration

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 92 · prototype

```
FReply STimedDataMonitorPanel::OnCancelCalibration()
```

[Разбор связанной реализации](symbols-0915.md#sym-914433)

<a id="sym-914480"></a>

## STimedDataMonitorPanel::OnSavePreset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 95 · prototype

```
FReply STimedDataMonitorPanel::OnSavePreset()
```

[Разбор связанной реализации](symbols-0915.md#sym-914439)

Комментарий исходника

```
Saves the tracked preset and modified input settings, or falls back to Save As if no preset is tracked.
```

<a id="sym-914481"></a>

## STimedDataMonitorPanel::OnSaveAsPreset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 97 · prototype

```
void STimedDataMonitorPanel::OnSaveAsPreset()
```

[Разбор связанной реализации](symbols-0915.md#sym-914440)

Комментарий исходника

```
Opens a Save As dialog to create a new Live Link preset and saves all input settings.
```

<a id="sym-914482"></a>

## STimedDataMonitorPanel::CollectInputSettingsPackages

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 99 · prototype

```
void STimedDataMonitorPanel::CollectInputSettingsPackages(TArray<UPackage * > & OutPackages)
```

[Разбор связанной реализации](symbols-0915.md#sym-914437)

Комментарий исходника

```
Collects packages from all monitored inputs that have a settings object (e.g. media sources).
```

<a id="sym-914483"></a>

## STimedDataMonitorPanel::GetSaveButtonBrush

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 101 · prototype

```
const FSlateBrush * STimedDataMonitorPanel::GetSaveButtonBrush() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914438)

Комментарий исходника

```
Returns Icons.SaveChanged when dirty, Icons.Save otherwise.
```

<a id="sym-914484"></a>

## STimedDataMonitorPanel::GetLiveLinkClient

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataMonitorPanel.h, строка 103 · prototype

```
FLiveLinkClient * STimedDataMonitorPanel::GetLiveLinkClient() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914434)

Комментарий исходника

```
Returns the Live Link client from modular features, or nullptr.
```

<a id="sym-914485"></a>

## STimedDataNumericEntryBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 23 · function

```
STimedDataNumericEntryBox::SLATE_BEGIN_ARGS(STimedDataNumericEntryBox)
```

AST · строки 23–44

```
24 Инициализирует — : _Value(0) , _SuffixWidget(SNullWidget::NullWidget) , _CanEdit(true) , _Amount(0) , _ShowAmount(false) , _TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText"))) , _ComboButton(true) , _ControlModifierOffset(10)
33 Записывает в _ShiftModifierOffset значение NumericType(1) / 10
34 Если (!_ShiftModifierOffset)
36   Записывает в _ShiftModifierOffset значение 1
39 Записывает в _AltModifierOffset значение NumericType(1) / 100
40 Если (!_AltModifierOffset)
42   Записывает в _AltModifierOffset значение 1
```

<a id="sym-914486"></a>

## STimedDataNumericEntryBox::SLATE_ATTRIBUTE

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 45 · prototype

```
STimedDataNumericEntryBox::SLATE_ATTRIBUTE(NumericType,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-914487"></a>

## STimedDataNumericEntryBox::SLATE_ATTRIBUTE

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 51 · prototype

```
STimedDataNumericEntryBox::SLATE_ATTRIBUTE(NumericType,Amount)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-914488"></a>

## STimedDataNumericEntryBox::SLATE_ARGUMENT

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 52 · prototype

```
STimedDataNumericEntryBox::SLATE_ARGUMENT(bool,ShowAmount)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-914489"></a>

## STimedDataNumericEntryBox::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 64 · function

```
void STimedDataNumericEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 64–163

```
66 Записывает в Value значение InArgs._Value
67 Записывает в CachedValue значение Value.Get()
68 Записывает в MinValue значение InArgs._MinValue
69 Записывает в MaxValue значение InArgs._MaxValue
70 Записывает в SuffixWidget значение InArgs._SuffixWidget
71 Записывает в Amount значение InArgs._Amount
72 Записывает в bShowAmount значение InArgs._ShowAmount
73 Записывает в bComboButton значение InArgs._ComboButton
74 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
75 Записывает в AltOffset значение InArgs._AltModifierOffset
76 Записывает в ControlOffset значение InArgs._ControlModifierOffset
77 Записывает в ShiftOffset значение InArgs._ShiftModifierOffset
78 Записывает в MinusButtonToolTip значение InArgs._MinusButtonToolTipText
79 Записывает в PlusButtonToolTip значение InArgs._PlusButtonToolTipText
81 Объявляет — TSharedRef<SWidget> TextBlock = SNew(STextBlock) .TextStyle(InArgs._TextStyle) .Text(this, &STimedDataNumericEntryBox::GetValueText);
85 Если (InArgs._ComboButton)
87   Если (InArgs._CanEdit)
89     Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ TextBlock ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ComboButton, SComboButton) .ComboButtonStyle(FTimedDataMonitorEditorStyle::Get(), "ToggleComboButton") .HAlign(HAlign_Center) .HasDownArrow(false) .OnGetMenuContent(this, &STimedDataNumericEntryBox::OnCreateEditMenu) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Pencil_Square) .ColorAndOpacity(FLinearColor::White) ] ] ]
121   Иначе
123     Операция — ChildSlot [ TextBlock ]
129 Иначе
132   Если (InArgs._CanEdit)
134     Операция — ChildSlot [ OnCreateEditMenu() ]
139   Иначе
141     Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FTimedDataMonitorEditorStyle::Get(), "TextBlock.Regular") .Text(InArgs._EditLabel) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ TextBlock ] ]
```

<a id="sym-914490"></a>

## STimedDataNumericEntryBox::GetValueText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 166 · function

```
FText STimedDataNumericEntryBox::GetValueText() const
```

AST · строки 166–176

```
168 Если (bShowAmount)
170   Возвращает FText::Format(NSLOCTEXT("TimedDataNumericEntryBox", "TimedNumericDataState", "{0}/{1}"), Amount.Get(), Value.Get())
172 Иначе
174   Возвращает FText::AsNumber(Value.Get())
```

<a id="sym-914491"></a>

## STimedDataNumericEntryBox::OnCreateEditMenu

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 178 · function

```
TSharedRef<SWidget> STimedDataNumericEntryBox::OnCreateEditMenu()
```

AST · строки 178–255

```
180 Объявляет — TSharedRef<SWidget> InnerWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f, 0.f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "FlatButton") .ToolTipText(MinusButtonToolTip) .OnClicked(this, &STimedDataNumericEntryBox::OnMinusClicked) .Content() [ SNew(SImage) .Image(FTimedDataMonitorEditorStyle::Get().GetBrush("MinusButton")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(EntryBox, SNumericEntryBox<NumericType>) .MinValue(MinValue) .MaxValue(MaxValue) .MinDesiredValueWidth(50) .Value_Lambda([this]() { CachedValue = Value.Get(); return TOptional<NumericType>(Value.Get()); }) .OnValueCommitted(this, &STimedDataNumericEntryBox::OnValueCommittedCallback) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FTimedDataMonitorEditorStyle::Get(), "FlatButton") .ToolTipText(PlusButtonToolTip) .OnClicked(this, &STimedDataNumericEntryBox::OnPlusClicked) .Content() [ SNew(SImage) .Image(FTimedDataMonitorEditorStyle::Get().GetBrush("PlusButton")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ SuffixWidget ];
240 Если (bComboButton)
242   Записывает в EditMenuContent значение SNew(SBorder) .VAlign(VAlign_Center) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) [ InnerWidget ]
249 Иначе
251   Записывает в EditMenuContent значение InnerWidget
254 Возвращает EditMenuContent.ToSharedRef()
```

<a id="sym-914492"></a>

## STimedDataNumericEntryBox::OnCreateEditMenu::__anon818e99b00102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 208 · function

```
STimedDataNumericEntryBox::OnCreateEditMenu::__anon818e99b00102()
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — [this]
209 Записывает в CachedValue значение Value.Get()
210 Возвращает TOptional<NumericType>(Value.Get())
```

<a id="sym-914493"></a>

## STimedDataNumericEntryBox::CloseComboButton

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 257 · function

```
void STimedDataNumericEntryBox::CloseComboButton(ECheckBoxState InNewState)
```

AST · строки 257–263

```
259 Если (ComboButton)
261   Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-914494"></a>

## STimedDataNumericEntryBox::OnValueCommittedCallback

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 265 · function

```
void STimedDataNumericEntryBox::OnValueCommittedCallback(NumericType NewValue,ETextCommit::Type CommitType)
```

AST · строки 265–288

```
267 Если (MinValue.IsSet())
269   Записывает в NewValue значение FMath::Max(MinValue.GetValue(), NewValue)
272 Если (MaxValue.IsSet())
274   Записывает в NewValue значение FMath::Min(MaxValue.GetValue(), NewValue)
277 Записывает в CachedValue значение NewValue
278 Вызывает OnValueCommitted.ExecuteIfBound(NewValue, CommitType)
279 Если (!ComboButton && CommitType == ETextCommit::Type::OnEnter)
282   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
283   Объявляет — FTimerHandle Handle;
284   Объявляет — constexpr float InRate = 0.01f;
285   Объявляет — constexpr bool InbLoop = false;
286   Вызывает GEditor->GetTimerManager()->SetTimer(Handle, [this](){ FSlateApplication::Get().SetKeyboardFocus(EntryBox); }, InRate, InbLoop)
```

<a id="sym-914495"></a>

## STimedDataNumericEntryBox::OnValueCommittedCallback::__anon818e99b00202

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 286 · function

```
STimedDataNumericEntryBox::OnValueCommittedCallback::__anon818e99b00202()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [this]
286 Вызывает FSlateApplication::Get().SetKeyboardFocus(EntryBox)
```

<a id="sym-914496"></a>

## STimedDataNumericEntryBox::OnMinusClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 290 · function

```
FReply STimedDataNumericEntryBox::OnMinusClicked()
```

AST · строки 290–306

```
292 Объявляет — NumericType Offset = GetModifierKeyOffset();
293 Если (EntryBox)
295   Записывает в CachedValue значение Value.Get()
296   Обновляет CachedValue операцией -= с Offset
298   Если (MinValue.IsSet() && CachedValue - Offset < MinValue.GetValue())
300     Записывает в CachedValue значение MinValue.GetValue()
303   Вызывает OnValueCommitted.ExecuteIfBound(CachedValue, ETextCommit::Type::Default)
305 Возвращает FReply::Handled()
```

<a id="sym-914497"></a>

## STimedDataNumericEntryBox::OnPlusClicked

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 308 · function

```
FReply STimedDataNumericEntryBox::OnPlusClicked()
```

AST · строки 308–323

```
310 Объявляет — NumericType Offset = GetModifierKeyOffset();
311 Если (EntryBox)
313   Записывает в CachedValue значение Value.Get()
314   Обновляет CachedValue операцией += с Offset
316   Если (MaxValue.IsSet() && CachedValue + Offset > MaxValue.GetValue())
318     Записывает в CachedValue значение MaxValue.GetValue()
320   Вызывает OnValueCommitted.ExecuteIfBound(CachedValue, ETextCommit::Type::Default)
322 Возвращает FReply::Handled()
```

<a id="sym-914498"></a>

## STimedDataNumericEntryBox::GetModifierKeyOffset

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataNumericEntryBox.h, строка 325 · function

```
NumericType STimedDataNumericEntryBox::GetModifierKeyOffset() const
```

AST · строки 325–347

```
327 Объявляет — const bool bIsShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
328 Объявляет — const bool bIsControlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
329 Объявляет — const bool bIsAltDown = FSlateApplication::Get().GetModifierKeys().IsAltDown();
331 Объявляет — NumericType Offset = 1;
333 Если (bIsShiftDown)
335   Записывает в Offset значение ShiftOffset
337 Иначе
337   Если (bIsControlDown)
339     Записывает в Offset значение ControlOffset
341   Иначе
341     Если (bIsAltDown)
343       Записывает в Offset значение AltOffset
346 Возвращает Offset
```

<a id="sym-914499"></a>

## TimedDataTimecodeProvider::FromPlatformSeconds

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 22 · function

```
FTimespan TimedDataTimecodeProvider::FromPlatformSeconds(double InPlatformSeconds)
```

AST · строки 22–28

```
24 Объявляет — const FDateTime NowDateTime = FDateTime::Now();
25 Объявляет — const double HighPerformanceClock = FPlatformTime::Seconds();
26 Объявляет — const double DateTimeSeconds = (InPlatformSeconds - HighPerformanceClock) + NowDateTime.GetTimeOfDay().GetTotalSeconds();
27 Возвращает FTimespan::FromSeconds(DateTimeSeconds)
```

<a id="sym-914500"></a>

## STimedDataTimecodeProvider::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 31 · function

```
void STimedDataTimecodeProvider::Construct(const FArguments & InArgs,TSharedPtr<STimedDataMonitorPanel> InOwnerPanel)
```

AST · строки 31–158

```
33 Записывает в OwnerPanel значение InOwnerPanel
35 Вызывает UpdateCachedValue()
37 Объявляет — FSlateFontInfo TimeFont = FCoreStyle::Get().GetFontStyle(TEXT("EmbossedText"));
38 Обновляет TimeFont.Size операцией += с 2
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &STimedDataTimecodeProvider::GetStateText) .ColorAndOpacity(this, &STimedDataTimecodeProvider::GetStateColorAndOpacity) ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) .Text(this, &STimedDataTimecodeProvider::GetTimecodeProviderText) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ShowTimecodeProviderSetting_Tip", "Show timecode provider setting")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &STimedDataTimecodeProvider::IsTimecodeOffsetEnabled) .IsChecked_Lambda([]() {return ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &STimedDataTimecodeProvider::ShowTimecodeProviderSetting) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Cogs) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ReapplyMenuToolTip", "Reinitialize the current Timecode Provider.")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &STimedDataTimecodeProvider::IsTimecodeOffsetEnabled) .IsChecked_Lambda([]() {return ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &STimedDataTimecodeProvider::ReinitializeTimecodeProvider) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Undo) ] ] ] + SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f,4.f, 6.f, 4.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(TimeFont) .Text(this, &STimedDataTimecodeProvider::GetTimecodeText) ] //+ SVerticalBox::Slot() //[ // SNew(STextBlock) // .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) // .Text(this, &STimedDataTimecodeProvider::GetSystemTimeText) //] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) .Text(LOCTEXT("GlobalFrameOffsetLabel", "Global Frame Offset: ")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STimedDataNumericEntryBox<float>) .ComboButton(false) .ToolTipText(LOCTEXT("FrameDelay_ToolTip", "Number of frames to subtract from the original timecode.")) .Value(this, &STimedDataTimecodeProvider::GetTimecodeFrameDelay) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .OnValueCommitted(this, &STimedDataTimecodeProvider::SetTimecodeFrameDelay) .IsEnabled(this, &STimedDataTimecodeProvider::IsTimecodeOffsetEnabled) ] ] ]
157 Вызывает SetToolTip(SNew(SToolTip).Text(this, &STimedDataTimecodeProvider::GetTooltipText))
```

<a id="sym-914501"></a>

## STimedDataTimecodeProvider::Construct::__anon2c455f120102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 77 · function

```
STimedDataTimecodeProvider::Construct::__anon2c455f120102()
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-914502"></a>

## STimedDataTimecodeProvider::Construct::__anon2c455f120202

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 95 · function

```
STimedDataTimecodeProvider::Construct::__anon2c455f120202()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-914503"></a>

## STimedDataTimecodeProvider::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 161 · function

```
void STimedDataTimecodeProvider::RequestRefresh()
```

AST · строки 161–167

```
163 Если (TSharedPtr<STimedDataMonitorPanel> OwnerPanelPin = OwnerPanel.Pin())
165   Вызывает OwnerPanelPin->RequestRefresh()
```

<a id="sym-914504"></a>

## STimedDataTimecodeProvider::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 170 · function

```
void STimedDataTimecodeProvider::UpdateCachedValue()
```

AST · строки 170–200

```
172 Записывает в CachedPlatformSeconds значение FApp::GetCurrentTime()
173 Объявляет — FTimespan PlatformSecond = TimedDataTimecodeProvider::FromPlatformSeconds(CachedPlatformSeconds);
174 Записывает в CachedSystemTime значение FText::FromString(PlatformSecond.ToString())
177 Если (const UTimecodeProvider* TimecodeProviderPtr = GEngine->GetTimecodeProvider())
179   Записывает в CachedState значение TimecodeProviderPtr->GetSynchronizationState()
180   Записывает в CachedTimecodeProvider значение FText::FromName(TimecodeProviderPtr->GetFName())
182 Иначе
184   Записывает в CachedState значение ETimecodeProviderSynchronizationState::Closed
185   Записывает в CachedTimecodeProvider значение LOCTEXT("Undefined", "<Undefined>")
189 Записывает в CachedFrameTimeOptional значение FApp::GetCurrentFrameTime()
190 Если (CachedFrameTimeOptional.IsSet())
192   Записывает в CachedTimecode значение FText::Format(LOCTEXT("TimecodeFormat", "{0} @ {1}") , FText::FromString(CachedFrameTimeOptional->ToTimecode().ToString()) , CachedFrameTimeOptional->Rate.ToPrettyText())
196 Иначе
198   Записывает в CachedTimecode значение LOCTEXT("None", "<None>")
```

<a id="sym-914505"></a>

## STimedDataTimecodeProvider::GetStateText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 203 · function

```
FText STimedDataTimecodeProvider::GetStateText() const
```

AST · строки 203–216

```
205 Выбор ветви — switch (CachedState)
207   Ветка ETimecodeProviderSynchronizationState::Synchronized
208     Возвращает FEditorFontGlyphs::Film
209   Ветка ETimecodeProviderSynchronizationState::Synchronizing
210     Возвращает FEditorFontGlyphs::Hourglass_O
211   Ветка ETimecodeProviderSynchronizationState::Error
212   Ветка ETimecodeProviderSynchronizationState::Closed
213     Возвращает FEditorFontGlyphs::Ban
215 Возвращает FEditorFontGlyphs::Exclamation
```

<a id="sym-914506"></a>

## STimedDataTimecodeProvider::GetStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 219 · function

```
FSlateColor STimedDataTimecodeProvider::GetStateColorAndOpacity() const
```

AST · строки 219–233

```
221 Выбор ветви — switch (CachedState)
223   Ветка ETimecodeProviderSynchronizationState::Closed
224   Ветка ETimecodeProviderSynchronizationState::Error
225     Возвращает FLinearColor::Red
226   Ветка ETimecodeProviderSynchronizationState::Synchronized
227     Возвращает FLinearColor::Green
228   Ветка ETimecodeProviderSynchronizationState::Synchronizing
229     Возвращает FLinearColor::Yellow
232 Возвращает FLinearColor::Red
```

<a id="sym-914507"></a>

## STimedDataTimecodeProvider::GetTooltipText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 236 · function

```
FText STimedDataTimecodeProvider::GetTooltipText() const
```

AST · строки 236–245

```
238 Возвращает FText::Format(LOCTEXT("TimedDataTimecodeProviderTooltip", "TC Provider: {0}\nTC: {1}\nTC FrameRate: {2}\nFrame Number: {3}\nSystemTime: {4}\nPlatformTime: {5}") , CachedTimecodeProvider , CachedTimecode , CachedFrameTimeOptional.IsSet() ? CachedFrameTimeOptional->Rate.ToPrettyText() : FText::GetEmpty() , CachedFrameTimeOptional.IsSet() ? FText::AsNumber(CachedFrameTimeOptional->Time.AsDecimal()) : FText::GetEmpty() , CachedSystemTime , FText::AsNumber(CachedPlatformSeconds))
```

<a id="sym-914508"></a>

## STimedDataTimecodeProvider::GetTimecodeFrameDelay

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 248 · function

```
float STimedDataTimecodeProvider::GetTimecodeFrameDelay() const
```

AST · строки 248–255

```
250 Если (const UTimecodeProvider* TimecodeProviderPtr = GEngine->GetTimecodeProvider())
252   Возвращает TimecodeProviderPtr->FrameDelay
254 Возвращает 0.f
```

<a id="sym-914509"></a>

## STimedDataTimecodeProvider::SetTimecodeFrameDelay

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 258 · function

```
void STimedDataTimecodeProvider::SetTimecodeFrameDelay(float Value,ETextCommit::Type)
```

AST · строки 258–268

```
260 Если (UTimecodeProvider* TimecodeProviderPtr = GEngine->GetTimecodeProvider())
262   Если (TimecodeProviderPtr->FrameDelay != Value)
264     Вызывает FObjectEditorUtils::SetPropertyValue(TimecodeProviderPtr, GET_MEMBER_NAME_CHECKED(UTimecodeProvider, FrameDelay), Value)
265     Вызывает RequestRefresh()
```

<a id="sym-914510"></a>

## STimedDataTimecodeProvider::IsTimecodeOffsetEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 271 · function

```
bool STimedDataTimecodeProvider::IsTimecodeOffsetEnabled() const
```

AST · строки 271–274

```
273 Возвращает GEngine && GEngine->GetTimecodeProvider() != nullptr
```

<a id="sym-914511"></a>

## STimedDataTimecodeProvider::ShowTimecodeProviderSetting

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 277 · function

```
void STimedDataTimecodeProvider::ShowTimecodeProviderSetting(ECheckBoxState)
```

AST · строки 277–290

```
279 Если (UTimecodeProvider* TimecodeProviderPtr = GEngine->GetTimecodeProvider())
281   Если (TimecodeProviderPtr->GetOuter() == GEngine)
283     Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Engine", "General")
285   Иначе
287     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(TimecodeProviderPtr->GetOuter())
```

<a id="sym-914512"></a>

## STimedDataTimecodeProvider::ReinitializeTimecodeProvider

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.cpp, строка 293 · function

```
void STimedDataTimecodeProvider::ReinitializeTimecodeProvider(ECheckBoxState)
```

AST · строки 293–299

```
295 Если (GEngine)
297   Вызывает GEngine->ReinitializeTimecodeProvider()
```

<a id="sym-914513"></a>

## STimedDataTimecodeProvider::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 19 · function

```
STimedDataTimecodeProvider::SLATE_BEGIN_ARGS(STimedDataTimecodeProvider)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-914514"></a>

## STimedDataTimecodeProvider::SLATE_END_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 20 · prototype

```
STimedDataTimecodeProvider::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-914515"></a>

## STimedDataTimecodeProvider::RequestRefresh

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 24 · prototype

```
void STimedDataTimecodeProvider::RequestRefresh()
```

[Разбор связанной реализации](symbols-0915.md#sym-914503)

<a id="sym-914516"></a>

## STimedDataTimecodeProvider::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 25 · prototype

```
void STimedDataTimecodeProvider::UpdateCachedValue()
```

[Разбор связанной реализации](symbols-0915.md#sym-914504)

<a id="sym-914517"></a>

## STimedDataTimecodeProvider::GetStateText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 29 · prototype

```
FText STimedDataTimecodeProvider::GetStateText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914505)

<a id="sym-914518"></a>

## STimedDataTimecodeProvider::GetStateColorAndOpacity

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 30 · prototype

```
FSlateColor STimedDataTimecodeProvider::GetStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914506)

<a id="sym-914519"></a>

## STimedDataTimecodeProvider::GetTimecodeProviderText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 31 · function

```
FText STimedDataTimecodeProvider::GetTimecodeProviderText() const
```

AST · строки 31–31

```
31 Возвращает CachedTimecodeProvider
```

<a id="sym-914520"></a>

## STimedDataTimecodeProvider::GetTimecodeText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 32 · function

```
FText STimedDataTimecodeProvider::GetTimecodeText() const
```

AST · строки 32–32

```
32 Возвращает CachedTimecode
```

<a id="sym-914521"></a>

## STimedDataTimecodeProvider::GetSystemTimeText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 33 · function

```
FText STimedDataTimecodeProvider::GetSystemTimeText() const
```

AST · строки 33–33

```
33 Возвращает CachedSystemTime
```

<a id="sym-914522"></a>

## STimedDataTimecodeProvider::GetTooltipText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 34 · prototype

```
FText STimedDataTimecodeProvider::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914507)

<a id="sym-914523"></a>

## STimedDataTimecodeProvider::GetTimecodeFrameDelay

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 36 · prototype

```
float STimedDataTimecodeProvider::GetTimecodeFrameDelay() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914508)

<a id="sym-914524"></a>

## STimedDataTimecodeProvider::SetTimecodeFrameDelay

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 37 · prototype

```
void STimedDataTimecodeProvider::SetTimecodeFrameDelay(float Offset,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0915.md#sym-914509)

<a id="sym-914525"></a>

## STimedDataTimecodeProvider::IsTimecodeOffsetEnabled

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 38 · prototype

```
bool STimedDataTimecodeProvider::IsTimecodeOffsetEnabled() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914510)

<a id="sym-914526"></a>

## STimedDataTimecodeProvider::ShowTimecodeProviderSetting

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 40 · prototype

```
void STimedDataTimecodeProvider::ShowTimecodeProviderSetting(ECheckBoxState)
```

[Разбор связанной реализации](symbols-0915.md#sym-914511)

<a id="sym-914527"></a>

## STimedDataTimecodeProvider::ReinitializeTimecodeProvider

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimedDataTimecodeProvider.h, строка 41 · prototype

```
void STimedDataTimecodeProvider::ReinitializeTimecodeProvider(ECheckBoxState)
```

[Разбор связанной реализации](symbols-0915.md#sym-914512)

<a id="sym-914528"></a>

## STimingDiagramWidgetGraphic::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 25 · function

```
STimingDiagramWidgetGraphic::SLATE_BEGIN_ARGS(STimingDiagramWidgetGraphic)
```

AST · строки 25–32

```
26 Инициализирует — : _ShowFurther(false) , _ShowMean(true) , _ShowSigma(true) , _ShowSnapshot(true) , _UseNiceBrush(true) , _SizePerSeconds(100.f)
32 Пустое тело функции.
```

<a id="sym-914529"></a>

## STimingDiagramWidgetGraphic::SLATE_ARGUMENT

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 33 · function

```
STimingDiagramWidgetGraphic::SLATE_ARGUMENT(bool,ShowFurther)
```

Границы Ctags · строки 33–64

```
43 Записывает в bShowFurther значение InArgs._ShowFurther
44 Записывает в bShowMean значение InArgs._ShowMean
45 Записывает в bShowSigma значение InArgs._ShowSigma
46 Записывает в bShowSnapshot значение InArgs._ShowSnapshot
47 Записывает в SizePerSecondsAttibute значение InArgs._SizePerSeconds
49 Записывает в NumberOfSigma значение GetDefault<UTimedDataMonitorEditorSettings>()->GetNumberOfStandardDeviationForUI()
50 Записывает в bShowSigma значение bShowSigma && (NumberOfSigma > 0)
52 Записывает в FontInfo значение FAppStyle::Get().GetFontStyle("FontAwesome.11")
54 Если (InArgs._UseNiceBrush)
56   Записывает в DarkBrush значение &FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").BackgroundImageFocused
57   Записывает в BrightBrush значение &FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").BackgroundImageNormal
59 Иначе
61   Записывает в DarkBrush значение FCoreStyle::Get().GetBrush("GenericWhiteBox")
62   Записывает в BrightBrush значение DarkBrush
```

<a id="sym-914530"></a>

## STimingDiagramWidgetGraphic::OnPaint

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 66 · function

```
int32 STimingDiagramWidgetGraphic::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 66–247

```
68 Операция — LayerId++
70 Объявляет — const float SizeX = AllottedGeometry.GetLocalSize().X;
71 Объявляет — const float SizeY = AllottedGeometry.GetLocalSize().Y;
73 Объявляет — const float SizeOfFurthur = bShowFurther ? 20.f : 0.f;
74 Объявляет — const float LocationOfCenter = FMath::Max((SizeX - SizeOfFurthur - SizeOfFurthur) * 0.5f, 0.f);
75 Объявляет — const float SizePerSeconds = SizePerSecondsAttibute.Get();
76 Объявляет — const float SizeOfBoxY = (bShowMean && bShowSnapshot) ? SizeY / 2.f : SizeY - 2.f;
77 Объявляет — const float LocationOfSnapshotBoxY = (bShowMean && bShowSnapshot) ? 0.f : 2.f;
78 Объявляет — const float LocationOfMeanBoxY = (bShowMean && bShowSnapshot) ? SizeY / 2.f : 2.f;
79 Объявляет — const float LocationOfFurtherY = (bShowMean && bShowSnapshot) ? 0: 4.f;
81 Объявляет — const float SnapshotLocationMinX = LocationOfCenter - ((EvaluationTime - MinSampleTime) * SizePerSeconds);
82 Объявляет — const float SnapshotLocationMaxX = LocationOfCenter + ((MaxSampleTime - EvaluationTime) * SizePerSeconds);
83 Объявляет — const float MeanLocationMinX = LocationOfCenter - (OldestMean * SizePerSeconds);
84 Объявляет — const float MeanLocationMaxX = LocationOfCenter + (NewestMean * SizePerSeconds);
86 Объявляет — const bool bDrawFrameTimes = GetDefault<UTimedDataMonitorEditorSettings>()->bDrawFrameTimesInBufferVisualization;
87 Объявляет — const bool bUseAccurateFrameTimes = GetDefault<UTimedDataMonitorEditorSettings>()->bUseAccurateFrameTimesInBufferVisualization;
90 Если (bShowFurther)
92   Если (bShowSnapshot && SnapshotLocationMinX < SizeOfFurthur)
94     Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SizeOfFurthur, SizeOfBoxY), FSlateLayoutTransform(FVector2D(0, LocationOfSnapshotBoxY))), FEditorFontGlyphs::Angle_Double_Left, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
101   Если (bShowMean && MeanLocationMinX < SizeOfFurthur)
103     Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SizeOfFurthur, SizeOfBoxY), FSlateLayoutTransform(FVector2D(0, LocationOfMeanBoxY))), FEditorFontGlyphs::Angle_Double_Left, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
112 Если (bShowSnapshot)
114   Объявляет — const float DrawLocationX = FMath::Max(SnapshotLocationMinX, SizeOfFurthur);
115   Если (DrawLocationX < SizeX - SizeOfFurthur && SnapshotLocationMaxX > SizeOfFurthur)
117     Объявляет — const float DrawSizeX = FMath::Clamp(SnapshotLocationMaxX - DrawLocationX, 1.f, SizeX - DrawLocationX - SizeOfFurthur);
118     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(DrawSizeX, SizeOfBoxY), FSlateLayoutTransform(FVector2D(DrawLocationX, LocationOfSnapshotBoxY))), DarkBrush, ESlateDrawEffect::None, BrightBrush->GetTint(InWidgetStyle) * FLinearColor(0.5f, 0.5f, 0.5f))
125 Если (bShowMean)
127   Объявляет — const float DrawLocationX = FMath::Max(MeanLocationMinX, SizeOfFurthur);
128   Если (DrawLocationX < SizeX - SizeOfFurthur && MeanLocationMaxX > SizeOfFurthur)
130     Объявляет — const float DrawSizeX = FMath::Clamp(MeanLocationMaxX - DrawLocationX, 1.f, SizeX - DrawLocationX - SizeOfFurthur);
131     Если (bShowMean)
133       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(DrawSizeX, SizeOfBoxY), FSlateLayoutTransform(FVector2D(DrawLocationX, LocationOfMeanBoxY))), DarkBrush, ESlateDrawEffect::None, BrightBrush->GetTint(InWidgetStyle) * FLinearColor(0.2f, 0.2f, 0.2f))
142 Если (bShowSigma)
144   Объявляет — const float SizeOfSigmaY = 4.f;
145   Объявляет — const float LocationOfSigmaY = (SizeY / 2.f) - 2.f;
147   Объявляет — const float SigmaLocationMinX = MeanLocationMinX - (OldestSigma * SizePerSeconds * NumberOfSigma);
148   Объявляет — const float SigmaLocationMaxX = MeanLocationMinX + (OldestSigma * SizePerSeconds * NumberOfSigma);
149   Если (SigmaLocationMaxX > SizeOfFurthur)
151     Объявляет — const float DrawLocationX = FMath::Clamp(SigmaLocationMinX, SizeOfFurthur, SizeX - SizeOfFurthur);
152     Объявляет — const float DrawSizeX = FMath::Clamp(SigmaLocationMaxX - DrawLocationX, 0.f, SizeX - SizeOfFurthur);
153     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(DrawSizeX, SizeOfSigmaY), FSlateLayoutTransform(FVector2D(DrawLocationX, LocationOfSigmaY))), DarkBrush, ESlateDrawEffect::None, BrightBrush->GetTint(InWidgetStyle) * FLinearColor::White)
160   Объявляет — const float SigmaLocationMinX = MeanLocationMaxX - (NewestSigma * SizePerSeconds * NumberOfSigma);
161   Объявляет — const float SigmaLocationMaxX = MeanLocationMaxX + (NewestSigma * SizePerSeconds * NumberOfSigma);
162   Если (SigmaLocationMinX < SizeX - SizeOfFurthur)
164     Объявляет — const float DrawLocationX = FMath::Clamp(SigmaLocationMinX, SizeOfFurthur, SizeX - SizeOfFurthur);
165     Объявляет — const float DrawSizeX = FMath::Clamp(SigmaLocationMaxX - DrawLocationX, 0.f, SizeX - SizeOfFurthur);
166     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(DrawSizeX, SizeOfSigmaY), FSlateLayoutTransform(FVector2D(DrawLocationX, LocationOfSigmaY))), DarkBrush, ESlateDrawEffect::None, BrightBrush->GetTint(InWidgetStyle) * FLinearColor::White)
175 Если (bShowFurther)
177   Если (bShowSnapshot && SnapshotLocationMaxX > SizeX - SizeOfFurthur)
179     Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SizeOfFurthur, SizeOfBoxY), FSlateLayoutTransform(FVector2D(SizeX - SizeOfFurthur + 4, LocationOfSnapshotBoxY))), FEditorFontGlyphs::Angle_Double_Right, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
186   Если (bShowMean && MeanLocationMaxX > SizeX - SizeOfFurthur)
188     Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SizeOfFurthur, SizeOfBoxY), FSlateLayoutTransform(FVector2D(SizeX - SizeOfFurthur + 4, LocationOfSnapshotBoxY))), FEditorFontGlyphs::Angle_Double_Right, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
198 Объявляет — const bool bIsInRange = (FMath::IsNearlyEqual(EvaluationTime, MinSampleTime) || EvaluationTime >= MinSampleTime) && (FMath::IsNearlyEqual(EvaluationTime, MaxSampleTime) || EvaluationTime <= MaxSampleTime);
199 Объявляет — FLinearColor EvaluationColor = bIsInRange ? FLinearColor::Green : FLinearColor::Red;
200 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(1, SizeY), FSlateLayoutTransform(FVector2D(LocationOfCenter, 0))), DarkBrush, ESlateDrawEffect::None, DarkBrush->GetTint(InWidgetStyle) * EvaluationColor)
207 Если (bDrawFrameTimes && (SampleCount > 1))
209   Объявляет — const FLinearColor EvaluationColor = FLinearColor::Black;
210   Объявляет — const double FrameIntervalEstimate = (MaxSampleTime - MinSampleTime) / (SampleCount - 1);
211   Цикл — for (int32 FrameIndex = 0; FrameIndex < SampleCount; ++FrameIndex)
213     Объявляет — double SampleTime = 0.0;
214     Если (bUseAccurateFrameTimes && (AllSampleTimes.Num() == SampleCount))
216       Записывает в SampleTime значение AllSampleTimes[FrameIndex]
218     Иначе
220       Записывает в SampleTime значение MinSampleTime + (FrameIntervalEstimate * FrameIndex)
223     Объявляет — const double LocationToDraw = LocationOfCenter + ((SampleTime - EvaluationTime) * SizePerSeconds);
225     Объявляет — TArray<FVector2D> LinePoints;
226     Вызывает LinePoints.SetNum(2)
228     Если (LocationToDraw >= SizeOfFurthur)
230       Записывает в LinePoints[0] значение FVector2D(LocationToDraw, 0.f)
231       Записывает в LinePoints[1] значение FVector2D(LocationToDraw, SizeY * 0.5f)
233       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, DarkBrush->GetTint(InWidgetStyle) * EvaluationColor, false )
246 Возвращает LayerId
```

<a id="sym-914531"></a>

## STimingDiagramWidgetGraphic::ComputeDesiredSize

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 249 · function

```
FVector2D STimingDiagramWidgetGraphic::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100, 20. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FVector2D(100, 20)
```

<a id="sym-914532"></a>

## STimingDiagramWidget::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 279 · function

```
void STimingDiagramWidget::Construct(const FArguments & InArgs,bool bInIsInput)
```

AST · строки 279–314

```
281 Записывает в bIsInput значение bInIsInput
282 Записывает в ChannelIdentifier значение InArgs._ChannelIdentifier
283 Записывает в InputIdentifier значение InArgs._InputIdentifier
285 Если (!bIsInput && !InputIdentifier.IsValid())
287   Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
288   Вызывает check(TimedDataMonitorSubsystem)
289   Записывает в InputIdentifier значение TimedDataMonitorSubsystem->GetChannelInput(ChannelIdentifier)
292 Записывает в GraphicWidget значение SNew(STimingDiagramWidgetGraphic) .ShowFurther(InArgs._ShowFurther) .ShowMean(InArgs._ShowMean) .ShowSigma(InArgs._ShowSigma) .ShowMean(InArgs._ShowSnapshot) .UseNiceBrush(InArgs._UseNiceBrush) .SizePerSeconds(InArgs._SizePerSeconds)
300 Вызывает UpdateCachedValue()
302 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ GraphicWidget.ToSharedRef() ] ]
313 Вызывает SetToolTip(SNew(SToolTip).Text(this, &STimingDiagramWidget::GetTooltipText))
```

<a id="sym-914533"></a>

## STimingDiagramWidget::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 317 · function

```
void STimingDiagramWidget::UpdateCachedValue()
```

AST · строки 317–359

```
319 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
320 Вызывает check(TimedDataMonitorSubsystem)
322 Объявляет — const ETimedDataInputEvaluationType EvaluationType = TimedDataMonitorSubsystem->GetInputEvaluationType(InputIdentifier);
324 Объявляет — const UTimedDataMonitorEditorSettings* const EditorSettings = GetDefault<UTimedDataMonitorEditorSettings>();
325 Объявляет — const bool bUpdateSampleTimes = EditorSettings->bDrawFrameTimesInBufferVisualization && EditorSettings->bUseAccurateFrameTimesInBufferVisualization;
327 Объявляет — double EvaluationOffset = TimedDataMonitorSubsystem->GetInputEvaluationOffsetInSeconds(InputIdentifier);
328 Объявляет — double MinSampleTime = 0.0;
329 Объявляет — double MaxSampleTime = 0.0;
330 Объявляет — double NewestMean = 0.0;
332 Если (bIsInput)
334   Записывает в MinSampleTime значение TimedDataMonitorSubsystem->GetInputOldestDataTime(InputIdentifier).AsSeconds(EvaluationType)
335   Записывает в MaxSampleTime значение TimedDataMonitorSubsystem->GetInputNewestDataTime(InputIdentifier).AsSeconds(EvaluationType)
336   Записывает в GraphicWidget->OldestMean значение TimedDataMonitorSubsystem->GetInputEvaluationDistanceToOldestSampleMean(InputIdentifier)
337   Записывает в GraphicWidget->NewestMean значение TimedDataMonitorSubsystem->GetInputEvaluationDistanceToNewestSampleMean(InputIdentifier)
338   Записывает в GraphicWidget->OldestSigma значение TimedDataMonitorSubsystem->GetInputEvaluationDistanceToOldestSampleStandardDeviation(InputIdentifier)
339   Записывает в GraphicWidget->NewestSigma значение TimedDataMonitorSubsystem->GetInputEvaluationDistanceToNewestSampleStandardDeviation(InputIdentifier)
341 Иначе
343   Записывает в MinSampleTime значение TimedDataMonitorSubsystem->GetChannelOldestDataTime(ChannelIdentifier).AsSeconds(EvaluationType)
344   Записывает в MaxSampleTime значение TimedDataMonitorSubsystem->GetChannelNewestDataTime(ChannelIdentifier).AsSeconds(EvaluationType)
345   Записывает в GraphicWidget->OldestMean значение TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToOldestSampleMean(ChannelIdentifier)
346   Записывает в GraphicWidget->NewestMean значение TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToNewestSampleMean(ChannelIdentifier)
347   Записывает в GraphicWidget->OldestSigma значение TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToOldestSampleStandardDeviation(ChannelIdentifier)
348   Записывает в GraphicWidget->NewestSigma значение TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToNewestSampleStandardDeviation(ChannelIdentifier)
349   Записывает в GraphicWidget->SampleCount значение TimedDataMonitorSubsystem->GetChannelNumberOfSamples(ChannelIdentifier)
351   Если (bUpdateSampleTimes)
353     Вызывает UpdateSampleTimes(TimedDataMonitorSubsystem->GetChannelFrameDataTimes(ChannelIdentifier), EvaluationType)
356 Записывает в GraphicWidget->MinSampleTime значение MinSampleTime + EvaluationOffset
357 Записывает в GraphicWidget->MaxSampleTime значение MaxSampleTime + EvaluationOffset
358 Записывает в GraphicWidget->EvaluationTime значение UTimedDataMonitorSubsystem::GetEvaluationTime(EvaluationType)
```

<a id="sym-914534"></a>

## STimingDiagramWidget::GetTooltipText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 362 · function

```
FText STimingDiagramWidget::GetTooltipText() const
```

AST · строки 362–399

```
364 Объявляет — UTimedDataMonitorSubsystem* TimedDataMonitorSubsystem = GEngine->GetEngineSubsystem<UTimedDataMonitorSubsystem>();
365 Вызывает check(TimedDataMonitorSubsystem)
367 Если (bIsInput)
369   Объявляет — const float DistanceToNewestSampleAverage = TimedDataMonitorSubsystem->GetInputEvaluationDistanceToNewestSampleMean(InputIdentifier);
370   Объявляет — const float DistanceToOldestSampleAverage = TimedDataMonitorSubsystem->GetInputEvaluationDistanceToOldestSampleMean(InputIdentifier);
371   Объявляет — const float DistanceToNewestSampleSigma = TimedDataMonitorSubsystem->GetInputEvaluationDistanceToNewestSampleStandardDeviation(InputIdentifier);
372   Объявляет — const float DistanceToOldestSampleSigma = TimedDataMonitorSubsystem->GetInputEvaluationDistanceToOldestSampleStandardDeviation(InputIdentifier);
374   Возвращает FText::Format(LOCTEXT("TimingDiagramTooltip_DistanceToNewest", "Distance to newest:\nMean: {0}\nSigma: {1}\n\nDistance to oldest:\nMean: {2}\nSigma: {3}") , DistanceToNewestSampleAverage , DistanceToNewestSampleSigma , DistanceToOldestSampleAverage , DistanceToOldestSampleSigma)
380 Иначе
382   Объявляет — const int32 SampleCount = TimedDataMonitorSubsystem->GetChannelNumberOfSamples(ChannelIdentifier);
383   Объявляет — const float DistanceToNewestSampleAverage = TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToNewestSampleMean(ChannelIdentifier);
384   Объявляет — const float DistanceToOldestSampleAverage = TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToOldestSampleMean(ChannelIdentifier);
385   Объявляет — const float DistanceToNewestSampleSigma = TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToNewestSampleStandardDeviation(ChannelIdentifier);
386   Объявляет — const float DistanceToOldestSampleSigma = TimedDataMonitorSubsystem->GetChannelEvaluationDistanceToOldestSampleStandardDeviation(ChannelIdentifier);
387   Объявляет — FTimedDataInputEvaluationData LastEvalData;
388   Вызывает TimedDataMonitorSubsystem->GetChannelLastEvaluationDataStat(ChannelIdentifier, LastEvalData)
390   Возвращает FText::Format(LOCTEXT("TimingDiagramTooltip_SampleCount", "Sample count: {0}\n\nDistance to newest:\nLast Value: {1}\nMean: {2}\nSigma: {3}\n\nDistance to oldest:\nLast Value: {4}\nMean: {5}\nSigma: {6}") , SampleCount , LastEvalData.DistanceToNewestSampleSeconds , DistanceToNewestSampleAverage , DistanceToNewestSampleSigma , LastEvalData.DistanceToOldestSampleSeconds , DistanceToOldestSampleAverage , DistanceToOldestSampleSigma)
```

<a id="sym-914535"></a>

## STimingDiagramWidget::UpdateSampleTimes

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.cpp, строка 401 · function

```
void STimingDiagramWidget::UpdateSampleTimes(const TArray<FTimedDataChannelSampleTime> & FrameDataTimes,ETimedDataInputEvaluationType EvaluationType)
```

AST · строки 401–442

```
404 Объявляет — double PreviousNewestTime = -1.0;
405 Если (GraphicWidget->AllSampleTimes.Num() > 0)
407   Записывает в PreviousNewestTime значение GraphicWidget->AllSampleTimes.Last()
411 Если (GraphicWidget->AllSampleTimes.Num() > FrameDataTimes.Num())
413   Объявляет — const int32 Count = (GraphicWidget->AllSampleTimes.Num() - FrameDataTimes.Num());
414   Вызывает GraphicWidget->AllSampleTimes.RemoveAt(0, Count, EAllowShrinking::Yes)
416 Иначе
416   Если (GraphicWidget->AllSampleTimes.Num() < FrameDataTimes.Num())
418     Вызывает GraphicWidget->AllSampleTimes.Reserve(FrameDataTimes.Num())
422 Цикл — for (int32 SampleIndex = FrameDataTimes.Num() - 1; SampleIndex >= 0; --SampleIndex)
424   Объявляет — const double SampleTimeInSeconds = FrameDataTimes[SampleIndex].AsSeconds(EvaluationType);
425   Если (SampleTimeInSeconds > PreviousNewestTime)
428     Если (GraphicWidget->AllSampleTimes.Num() >= FrameDataTimes.Num())
430       Объявляет — constexpr int32 Count = 1;
431       Вызывает GraphicWidget->AllSampleTimes.RemoveAt(0, Count, EAllowShrinking::No)
434     Вызывает GraphicWidget->AllSampleTimes.Add(SampleTimeInSeconds)
436   Иначе
438     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-914536"></a>

## STimingDiagramWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.h, строка 20 · function

```
STimingDiagramWidget::SLATE_BEGIN_ARGS(STimingDiagramWidget)
```

AST · строки 20–27

```
21 Инициализирует — : _ShowFurther(false) , _ShowMean(true) , _ShowSigma(false) , _ShowSnapshot(false) , _UseNiceBrush(false) , _SizePerSeconds(100)
27 Пустое тело функции.
```

<a id="sym-914537"></a>

## STimingDiagramWidget::Construct

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.h, строка 39 · prototype

```
void STimingDiagramWidget::Construct(const FArguments & InArgs,bool bIsInput)
```

[Разбор связанной реализации](symbols-0915.md#sym-914532)

<a id="sym-914538"></a>

## STimingDiagramWidget::UpdateCachedValue

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.h, строка 41 · prototype

```
void STimingDiagramWidget::UpdateCachedValue()
```

[Разбор связанной реализации](symbols-0915.md#sym-914533)

<a id="sym-914539"></a>

## STimingDiagramWidget::GetTooltipText

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.h, строка 44 · prototype

```
FText STimingDiagramWidget::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914534)

<a id="sym-914540"></a>

## STimingDiagramWidget::UpdateSampleTimes

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/STimingDiagramWidget.h, строка 45 · prototype

```
void STimingDiagramWidget::UpdateSampleTimes(const TArray<FTimedDataChannelSampleTime> & FrameDataTimes,ETimedDataInputEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914535)

<a id="sym-914541"></a>

## FTimedDataMonitorEditorModule::StartupModule

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 21 · function

```
void FTimedDataMonitorEditorModule::StartupModule()
```

AST · строки 21–53

```
23 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
25   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "Timed Data Monitor", LOCTEXT("SettingsName", "Timed Data Monitor"), LOCTEXT("Description", "Configure the Timed Data Monitor panel."), GetMutableDefault<UTimedDataMonitorEditorSettings>() )
32 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(UE::TDM::NAME_LevelEditorModuleName);
33 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
35 Объявляет — auto RegisterLambda = [this]() { FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(UE::TDM::NAME_LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); if (LevelEditorTabManager) { RegisterNomadTabSpawner(LevelEditorTabManager); } };
45 Если (LevelEditorTabManager)
47   Вызывает RegisterLambda()
49 Иначе
51   Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterLambda)
```

<a id="sym-914542"></a>

## FTimedDataMonitorEditorModule::StartupModule::__anon712750bf0102

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 36 · function

```
FTimedDataMonitorEditorModule::StartupModule::__anon712750bf0102()
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [this]
37 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(UE::TDM::NAME_LevelEditorModuleName);
38 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
39 Если (LevelEditorTabManager)
41   Вызывает RegisterNomadTabSpawner(LevelEditorTabManager)
```

<a id="sym-914543"></a>

## FTimedDataMonitorEditorModule::ShutdownModule

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 55 · function

```
void FTimedDataMonitorEditorModule::ShutdownModule()
```

AST · строки 55–78

```
57 Если (!IsRunningCommandlet() && UObjectInitialized() && !IsEngineExitRequested())
59   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
60   Если (SettingsModule != nullptr)
62     Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Timed Data Monitor")
65   Если (FSlateApplication::IsInitialized())
67     Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(UE::TDM::NAME_LevelEditorModuleName))
69       Вызывает LevelEditorModule->OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
71       Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule->GetLevelEditorTabManager())
73         Вызывает UnregisterNomadTabSpawner(LevelEditorTabManager)
```

<a id="sym-914544"></a>

## FTimedDataMonitorEditorModule::RegisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 80 · function

```
void FTimedDataMonitorEditorModule::RegisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager)
```

AST · строки 80–83

```
82 Вызывает STimedDataMonitorPanel::RegisterNomadTabSpawner(TabManager, WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory())
```

<a id="sym-914545"></a>

## FTimedDataMonitorEditorModule::UnregisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 85 · function

```
void FTimedDataMonitorEditorModule::UnregisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager)
```

Передаёт управление STimedDataMonitorPanel::UnregisterNomadTabSpawner с аргументами TabManager. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает STimedDataMonitorPanel::UnregisterNomadTabSpawner(TabManager)
```

<a id="sym-914546"></a>

## FTimedDataMonitorEditorModule::DisplayTimedDataMonitorPanel

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 90 · function

```
void FTimedDataMonitorEditorModule::DisplayTimedDataMonitorPanel(TSharedPtr<FTabManager> TabManager)
```

Передаёт управление TabManager->TryInvokeTab с аргументами STimedDataMonitorPanel::TabName. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает TabManager->TryInvokeTab(STimedDataMonitorPanel::TabName)
```

<a id="sym-914547"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorModule.cpp, строка 95 · prototype

```
IMPLEMENT_MODULE(FTimedDataMonitorEditorModule,TimedDataMonitorEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-914548"></a>

## UTimedDataMonitorEditorSettings::GetNumberOfStandardDeviationForUI

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorSettings.h, строка 84 · function

```
int32 UTimedDataMonitorEditorSettings::GetNumberOfStandardDeviationForUI() const
```

AST · строки 84–99

```
86 Если (bOverrideNumberOfStandardDeviationToShow)
88   Возвращает OverrideNumberOfStandardDeviationToShow
90 Иначе
90   Если (LastCalibrationType == ETimedDataMonitorEditorCalibrationType::CalibrateWithTimecode && CalibrationSettings.bUseStandardDeviation)
92     Возвращает CalibrationSettings.NumberOfStandardDeviation
94   Иначе
94     Если (LastCalibrationType == ETimedDataMonitorEditorCalibrationType::TimeCorrection && TimeCorrectionSettings.bUseStandardDeviation)
96       Возвращает TimeCorrectionSettings.NumberOfStandardDeviation
98 Возвращает 0
```

<a id="sym-914549"></a>

## FTimedDataMonitorEditorStyle::FTimedDataMonitorEditorStyle

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorStyle.cpp, строка 21 · function

```
FTimedDataMonitorEditorStyle::FTimedDataMonitorEditorStyle()
```

AST · строки 21–158

```
22 Инициализирует — : FSlateStyleSet("TimedDataSourceEditorStyle")
24 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
25 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
27 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("TimedDataMonitor"))->GetContentDir();
28 Вызывает SetContentRoot(ContentDir)
29 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
33 Объявляет — FSlateImageBrush SwitchOn = IMAGE_BRUSH(TEXT("Widgets/Switch_ON"), FVector2D(28.f, 14.f));
34 Объявляет — FSlateImageBrush SwitchOff = IMAGE_BRUSH(TEXT("Widgets/Switch_OFF"), FVector2D(28.f, 14.f));
35 Объявляет — FSlateImageBrush SwitchUndeterminded = IMAGE_BRUSH(TEXT("Widgets/Switch_Undetermined"), FVector2D(28.f, 14.f));
37 Объявляет — FCheckBoxStyle SwitchStyle = FCheckBoxStyle() .SetForegroundColor(FLinearColor::White) .SetUncheckedImage(SwitchOff) .SetUncheckedHoveredImage(SwitchOff) .SetUncheckedPressedImage(SwitchOff) .SetUndeterminedImage(SwitchUndeterminded) .SetUndeterminedHoveredImage(SwitchUndeterminded) .SetUndeterminedPressedImage(SwitchUndeterminded) .SetCheckedImage(SwitchOn) .SetCheckedHoveredImage(SwitchOn) .SetCheckedPressedImage(SwitchOn) .SetPadding(FMargin(0, 0, 0, 1));
49 Вызывает Set("CheckBox.Enable", SwitchStyle)
54 Вызывает Set("Brush.White", new FSlateColorBrush(FLinearColor::White))
59 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
60 Вызывает Set("Img.TimedDataMonitor.Icon", new IMAGE_BRUSH_SVG("Common/TimedDataMonitor", Icon20x20))
62 Вызывает Set(NAME_TimecodeBrush, new IMAGE_BRUSH(TEXT("Widgets/Timecode_16x"), Icon16x16))
63 Вызывает Set(NAME_PlatformTimeBrush, new IMAGE_BRUSH(TEXT("Widgets/Time_16x"), Icon16x16))
64 Вызывает Set(NAME_NoEvaluationBrush, new IMAGE_BRUSH(TEXT("Widgets/NoEvaluation_16x"), Icon16x16))
66 Вызывает Set("Img.BufferVisualization", new IMAGE_BRUSH(TEXT("Widgets/BufferVisualization_24x"), Icon24x24))
67 Вызывает Set("Img.Calibration", new IMAGE_BRUSH(TEXT("Widgets/Calibration_24x"), Icon24x24))
68 Вызывает Set("Img.TimeCorrection", new IMAGE_BRUSH(TEXT("Widgets/TimeCorrection_24x"), Icon24x24))
69 Вызывает Set("Img.Edit", new IMAGE_BRUSH(TEXT("Widgets/Edit_24x"), Icon24x24))
75 Вызывает Set("Font.Regular", FCoreStyle::GetDefaultFontStyle("Regular", FCoreStyle::RegularTextSize))
76 Вызывает Set("Font.Large", FCoreStyle::GetDefaultFontStyle("Regular", 12))
81 Объявляет — FTextBlockStyle NormalText = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
82 Вызывает Set("TextBlock.Regular", FTextBlockStyle(NormalText).SetFont(GetFontStyle("Font.Regular")))
83 Вызывает Set("TextBlock.Large", FTextBlockStyle(NormalText).SetFont(GetFontStyle("Font.Large")))
88 Объявляет — const FTableRowStyle& DefaultTableRow = FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
89 Вызывает Set("TableView.Child", FTableRowStyle(DefaultTableRow) .SetEvenRowBackgroundHoveredBrush(DefaultTableRow.InactiveBrush) .SetOddRowBackgroundHoveredBrush(DefaultTableRow.InactiveBrush) .SetActiveHoveredBrush(DefaultTableRow.InactiveBrush) .SetInactiveHoveredBrush(DefaultTableRow.InactiveBrush) .SetEvenRowBackgroundBrush(DefaultTableRow.InactiveBrush) .SetOddRowBackgroundBrush(DefaultTableRow.InactiveBrush) .SetActiveBrush(DefaultTableRow.InactiveBrush) .SetInactiveBrush(DefaultTableRow.InactiveBrush) )
103 Объявляет — FComboButtonStyle SectionComboButton = FComboButtonStyle() .SetButtonStyle( FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetNormalPadding(FMargin(0, 0, 0, 0)) .SetPressedPadding(FMargin(0, 1, 0, 0)) ) .SetDownArrowImage(FSlateNoResource()) .SetMenuBorderBrush(FSlateNoResource());
114 Вызывает SectionComboButton.UnlinkColors()
115 Вызывает Set("FlatComboButton", SectionComboButton)
117 Объявляет — const FCheckBoxStyle& ToggleButtonStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
118 Объявляет — FComboButtonStyle ToggleComboButton = FComboButtonStyle() .SetButtonStyle( FButtonStyle() .SetNormal(ToggleButtonStyle.UncheckedImage) .SetHovered(ToggleButtonStyle.UncheckedHoveredImage) .SetPressed(ToggleButtonStyle.UncheckedPressedImage) .SetNormalPadding(FMargin(0, 0, 0, 0)) .SetPressedPadding(FMargin(0, 1, 0, 0)) ) .SetDownArrowImage(FSlateNoResource()) .SetMenuBorderBrush(FSlateNoResource());
129 Вызывает Set("ToggleComboButton", ToggleComboButton)
134 Объявляет — FButtonStyle FlatButton = FButtonStyle() .SetNormal(BOX_BRUSH(TEXT("Common/ButtonHoverHint"), FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 0.15f))) .SetHovered(BOX_BRUSH(TEXT("Common/ButtonHoverHint"), FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 0.25f))) .SetPressed(BOX_BRUSH(TEXT("Common/ButtonHoverHint"), FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 0.30f))) .SetNormalPadding(FMargin(0.f, 2.f)) .SetPressedPadding(FMargin(0, 1, 0, 0));
140 Вызывает Set("FlatButton", FlatButton)
142 Объявляет — const FCheckBoxStyle& ToggleButtonStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
143 Объявляет — FButtonStyle ToggleButton = FButtonStyle() .SetNormal(ToggleButtonStyle.UncheckedImage) .SetHovered(ToggleButtonStyle.UncheckedHoveredImage) .SetPressed(ToggleButtonStyle.UncheckedPressedImage) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0));
149 Вызывает Set("ToggleButton", ToggleButton)
152 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
153 Вызывает Set("PlusButton", new FSlateImageBrush( FAppStyle::Get().GetContentRootDir() / (TEXT("Icons/PlusSymbol_12x.png")), Icon12x12, FLinearColor::Gray))
154 Вызывает Set("MinusButton", new FSlateImageBrush( FAppStyle::Get().GetContentRootDir() / TEXT("Icons/MinusSymbol_12x.png"), Icon12x12, FLinearColor::Gray))
157 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-914550"></a>

## FTimedDataMonitorEditorStyle::~FTimedDataMonitorEditorStyle

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorStyle.cpp, строка 160 · function

```
FTimedDataMonitorEditorStyle::~FTimedDataMonitorEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-914551"></a>

## FTimedDataMonitorEditorStyle::Get

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorStyle.cpp, строка 165 · function

```
FTimedDataMonitorEditorStyle & FTimedDataMonitorEditorStyle::Get()
```

Границы Ctags · строки 165–169

```
167 Объявляет — static FTimedDataMonitorEditorStyle Inst;
168 Возвращает Inst
```

<a id="sym-914552"></a>

## FTimedDataMonitorEditorStyle::Get

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorStyle.h, строка 14 · prototype

```
FTimedDataMonitorEditorStyle & FTimedDataMonitorEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0915.md#sym-914551)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-914553"></a>

## FTimedDataMonitorEditorStyle::FTimedDataMonitorEditorStyle

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorStyle.h, строка 21 · prototype

```
FTimedDataMonitorEditorStyle::FTimedDataMonitorEditorStyle()
```

[Разбор связанной реализации](symbols-0915.md#sym-914549)

<a id="sym-914554"></a>

## FTimedDataMonitorEditorStyle::~FTimedDataMonitorEditorStyle

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Private/TimedDataMonitorEditorStyle.h, строка 22 · prototype

```
FTimedDataMonitorEditorStyle::~FTimedDataMonitorEditorStyle()
```

[Разбор связанной реализации](symbols-0915.md#sym-914550)

<a id="sym-914555"></a>

## FTimedDataMonitorEditorModule::StartupModule

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Public/TimedDataMonitorEditorModule.h, строка 15 · prototype

```
void FTimedDataMonitorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0915.md#sym-914541)

<a id="sym-914556"></a>

## FTimedDataMonitorEditorModule::ShutdownModule

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Public/TimedDataMonitorEditorModule.h, строка 16 · prototype

```
void FTimedDataMonitorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0915.md#sym-914543)

<a id="sym-914557"></a>

## FTimedDataMonitorEditorModule::RegisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Public/TimedDataMonitorEditorModule.h, строка 19 · prototype

```
void FTimedDataMonitorEditorModule::RegisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0915.md#sym-914544)

Комментарий исходника

```
Register a tab spawner for the TimedDataMonitorPanel.
```

<a id="sym-914558"></a>

## FTimedDataMonitorEditorModule::UnregisterNomadTabSpawner

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Public/TimedDataMonitorEditorModule.h, строка 21 · prototype

```
void FTimedDataMonitorEditorModule::UnregisterNomadTabSpawner(TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0915.md#sym-914545)

Комментарий исходника

```
Unregister a tab spawner for the TimedDataMonitorPanel.
```

<a id="sym-914559"></a>

## FTimedDataMonitorEditorModule::DisplayTimedDataMonitorPanel

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/Public/TimedDataMonitorEditorModule.h, строка 23 · prototype

```
void FTimedDataMonitorEditorModule::DisplayTimedDataMonitorPanel(TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0915.md#sym-914546)

Комментарий исходника

```
Try invoking the TimedDataMonitor tab.
```

<a id="sym-914560"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/LogViewportWidgetOverlay.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogViewportWidgetOverlay)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-914561"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/LogViewportWidgetOverlay.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogViewportWidgetOverlay,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-914562"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::FPostProcessSceneViewExtension

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 18 · function

```
UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::FPostProcessSceneViewExtension(const FAutoRegister & AutoRegister,UTextureRenderTarget2D & WidgetRenderTarget)
```

AST · строки 18–21

```
19 Инициализирует — : Super(AutoRegister) , WidgetRenderTarget(&WidgetRenderTarget)
21 Пустое тело функции.
```

<a id="sym-914563"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 23 · function

```
void UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 23–40

```
25 Если (!WidgetRenderTarget.IsValid())
27   Завершает вызов без значения
30 Объявляет — FRDGTextureRef ViewFamilyTexture = TryCreateViewFamilyTexture(GraphBuilder, InViewFamily);
31 Если (!ViewFamilyTexture)
33   Завершает вызов без значения
36 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViewFamily.Views.Num(); ++ViewIndex)
38   Вызывает RenderMaterial_RenderThread(GraphBuilder, *InViewFamily.Views[ViewIndex], ViewFamilyTexture)
```

<a id="sym-914564"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 42 · function

```
bool UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

Возвращает результат WidgetRenderTarget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает WidgetRenderTarget.IsValid()
```

<a id="sym-914565"></a>

## UE::ViewportWidgetOverlay::Private::FDrawTextureInShaderPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 54 · prototype

```
UE::ViewportWidgetOverlay::Private::FDrawTextureInShaderPS::DECLARE_GLOBAL_SHADER(FDrawTextureInShaderPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-914566"></a>

## UE::ViewportWidgetOverlay::Private::FDrawTextureInShaderPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 55 · prototype

```
UE::ViewportWidgetOverlay::Private::FDrawTextureInShaderPS::SHADER_USE_PARAMETER_STRUCT(FDrawTextureInShaderPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-914567"></a>

## UE::ViewportWidgetOverlay::Private::FDrawTextureInShaderPS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 58 · function

```
FParameters, UE::ViewportWidgetOverlay::Private::FDrawTextureInShaderPS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,WidgetTexture)
```

Границы Ctags · строки 58–66

```
66 Пустое тело функции.
```

<a id="sym-914568"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::RenderMaterial_RenderThread

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.cpp, строка 70 · function

```
void UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::RenderMaterial_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,FRDGTextureRef ViewFamilyTexture)
```

AST · строки 70–106

```
73 Если (!WidgetRenderTarget.IsValid() || !WidgetRenderTarget->GetRenderTargetResource() || !WidgetRenderTarget->GetRenderTargetResource()->GetTexture2DRHI())
75   Завершает вызов без значения
78 Объявляет — const FTextureRHIRef WidgetRenderTarget_RHI = WidgetRenderTarget->GetRenderTargetResource()->GetTexture2DRHI();
79 Объявляет — const FRDGTextureRef WidgetRenderTarget_RDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(WidgetRenderTarget_RHI, TEXT("WidgetRenderTarget")));
81 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
82 Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
83 Объявляет — const TShaderMapRef<FDrawTextureInShaderPS> PixelShader(GlobalShaderMap);
85 Объявляет — FDrawTextureInShaderPS::FParameters* Parameters = GraphBuilder.AllocParameters<FDrawTextureInShaderPS::FParameters>();
86 Записывает в Parameters->WidgetTexture значение WidgetRenderTarget_RDG
87 Записывает в Parameters->WidgetSampler значение TStaticSamplerState<SF_Point>::GetRHI()
88 Записывает в Parameters->SceneTexture значение ViewFamilyTexture
89 Записывает в Parameters->SceneSampler значение TStaticSamplerState<SF_Point>::GetRHI()
90 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ ViewFamilyTexture, ERenderTargetLoadAction::ELoad }
92 Объявляет — const FScreenPassTextureViewport InputViewport(WidgetRenderTarget_RDG);
93 Объявляет — const FScreenPassTextureViewport OutputViewport(ViewFamilyTexture);
96 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("VPFullScreenPostProcessOverlay"), InView, OutputViewport, InputViewport, VertexShader, PixelShader, Parameters )
```

<a id="sym-914569"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::FPostProcessSceneViewExtension

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.h, строка 28 · prototype

```
UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::FPostProcessSceneViewExtension(const FAutoRegister & AutoRegister,UTextureRenderTarget2D & WidgetRenderTarget)
```

[Разбор связанной реализации](symbols-0915.md#sym-914562)

<a id="sym-914570"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.h, строка 31 · prototype

```
void UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0915.md#sym-914563)

Комментарий исходника

```
~ISceneViewExtension interface
```

<a id="sym-914571"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.h, строка 32 · prototype

```
bool UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914564)

<a id="sym-914572"></a>

## UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::RenderMaterial_RenderThread

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/PostProcessSceneViewExtension.h, строка 40 · prototype

```
void UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension::RenderMaterial_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,FRDGTextureRef ViewFamilyTexture)
```

[Разбор связанной реализации](symbols-0915.md#sym-914568)

<a id="sym-914573"></a>

## FViewportWidgetOverlay_PostProcess::SetCustomPostProcessSettingsSource

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 26 · function

```
void FViewportWidgetOverlay_PostProcess::SetCustomPostProcessSettingsSource(TWeakObjectPtr<UObject> InCustomPostProcessSettingsSource)
```

AST · строки 26–37

```
28 Записывает в CustomPostProcessSettingsSource значение InCustomPostProcessSettingsSource
30 Объявляет — const bool bIsRunning = PostProcessMaterialInstance != nullptr;
31 Если (bIsRunning)
34   Объявляет — UWorld* World = CastChecked<UWorld>(PostProcessMaterialInstance->GetOuter());
35   Вызывает InitPostProcessComponent(World)
```

<a id="sym-914574"></a>

## FViewportWidgetOverlay_PostProcess::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 39 · function

```
bool FViewportWidgetOverlay_PostProcess::Display(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

AST · строки 39–42

```
41 Возвращает CreateRenderer(World, Widget, MoveTemp(InDPIScale)) && InitPostProcessComponent(World)
```

<a id="sym-914575"></a>

## FViewportWidgetOverlay_PostProcess::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 44 · function

```
void FViewportWidgetOverlay_PostProcess::Hide(UWorld * World)
```

AST · строки 44–48

```
46 Вызывает ReleasePostProcessComponent()
47 Вызывает FViewportWidgetOverlay_PostProcessBase::Hide(World)
```

<a id="sym-914576"></a>

## FViewportWidgetOverlay_PostProcess::Tick

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 50 · function

```
void FViewportWidgetOverlay_PostProcess::Tick(UWorld * World,float DeltaSeconds)
```

Передаёт управление TickRenderer с аргументами World, DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает TickRenderer(World, DeltaSeconds)
```

<a id="sym-914577"></a>

## FViewportWidgetOverlay_PostProcess::InitPostProcessComponent

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 55 · function

```
bool FViewportWidgetOverlay_PostProcess::InitPostProcessComponent(UWorld * World)
```

AST · строки 55–74

```
57 Вызывает ReleasePostProcessComponent()
58 Если (World && ensureMsgf(PostProcessMaterial, TEXT("Was supposed to have been inited by base class")))
60   Объявляет — const bool bUseExternalPostProcess = CustomPostProcessSettingsSource.IsValid();
61   Если (!bUseExternalPostProcess)
63     Объявляет — AWorldSettings* WorldSetting = World->GetWorldSettings();
64     Записывает в PostProcessComponent значение NewObject<UPostProcessComponent>(WorldSetting, NAME_None, RF_Transient)
65     Записывает в PostProcessComponent->bEnabled значение true
66     Записывает в PostProcessComponent->bUnbound значение true
67     Вызывает PostProcessComponent->RegisterComponent()
70   Возвращает UpdateTargetPostProcessSettingsWithMaterial()
73 Возвращает false
```

<a id="sym-914578"></a>

## FViewportWidgetOverlay_PostProcess::UpdateTargetPostProcessSettingsWithMaterial

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 76 · function

```
bool FViewportWidgetOverlay_PostProcess::UpdateTargetPostProcessSettingsWithMaterial()
```

AST · строки 76–102

```
78 Объявляет — UMaterialInstanceDynamic* MaterialInstance = PostProcessMaterialInstance;
79 Если (FPostProcessSettings* const PostProcessSettings = GetPostProcessSettings() ; PostProcessSettings && ensure(MaterialInstance))
83   Объявляет — const FWeightedBlendable Blendable{ 1.f, MaterialInstance };
89   Объявляет — const bool bReuseOldEmptySlot = PostProcessSettings->WeightedBlendables.Array.Num() > 0 && !PostProcessSettings->WeightedBlendables.Array[0].Object;
90   Если (bReuseOldEmptySlot)
92     Записывает в PostProcessSettings->WeightedBlendables.Array[0].Object значение MaterialInstance
94   Иначе
96     Вызывает PostProcessSettings->WeightedBlendables.Array.Insert(Blendable, 0)
98   Возвращает true
101 Возвращает false
```

<a id="sym-914579"></a>

## FViewportWidgetOverlay_PostProcess::ReleasePostProcessComponent

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 104 · function

```
void FViewportWidgetOverlay_PostProcess::ReleasePostProcessComponent()
```

AST · строки 104–129

```
106 Объявляет — const bool bIsRunning = PostProcessMaterialInstance != nullptr;
107 Если (!bIsRunning)
109   Завершает вызов без значения
112 Объявляет — const bool bNeedsToResetExternalSettings = CustomPostProcessSettingsSource.IsValid();
113 Если (FPostProcessSettings* Settings = GetPostProcessSettings() ; bNeedsToResetExternalSettings && Settings)
116   Объявляет — const int32 Index = Settings->WeightedBlendables.Array.IndexOfByPredicate([this](const FWeightedBlendable& Blendable){ return Blendable.Object == PostProcessMaterialInstance; });
117   Если (Index != INDEX_NONE)
119     Вызывает Settings->WeightedBlendables.Array.RemoveAt(Index)
123 Иначе
123   Если (PostProcessComponent)
125     Вызывает PostProcessComponent->UnregisterComponent()
128 Записывает в PostProcessComponent значение nullptr
```

<a id="sym-914580"></a>

## FViewportWidgetOverlay_PostProcess::ReleasePostProcessComponent::__anon4d22ae9d0102

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 116 · function

```
FViewportWidgetOverlay_PostProcess::ReleasePostProcessComponent::__anon4d22ae9d0102(const FWeightedBlendable& Blendable)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Возвращает Blendable.Object == PostProcessMaterialInstance
```

<a id="sym-914581"></a>

## FViewportWidgetOverlay_PostProcess::OnRenderTargetInited

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 131 · function

```
bool FViewportWidgetOverlay_PostProcess::OnRenderTargetInited()
```

AST · строки 131–145

```
134 Записывает в PostProcessMaterialInstance значение UMaterialInstanceDynamic::Create(PostProcessMaterial, GetTransientPackage())
135 Вызывает PostProcessMaterialInstance->SetFlags(RF_Transient)
136 Если (ensure(PostProcessMaterialInstance))
138   Объявляет — using namespace UE::VPUtilities::Private;
139   Вызывает PostProcessMaterialInstance->SetTextureParameterValue(NAME_SlateUI, WidgetRenderTarget)
140   Вызывает PostProcessMaterialInstance->SetVectorParameterValue(NAME_TintColorAndOpacity, PostProcessTintColorAndOpacity)
141   Вызывает PostProcessMaterialInstance->SetScalarParameterValue(NAME_OpacityFromTexture, PostProcessOpacityFromTexture)
142   Возвращает true
144 Возвращает false
```

<a id="sym-914582"></a>

## FViewportWidgetOverlay_PostProcess::GetPostProcessSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcess.cpp, строка 147 · function

```
FPostProcessSettings * FViewportWidgetOverlay_PostProcess::GetPostProcessSettings() const
```

AST · строки 147–170

```
149 Если (PostProcessComponent)
151   Возвращает &PostProcessComponent->Settings
154 Если (!CustomPostProcessSettingsSource.IsValid())
156   Возвращает nullptr
161 Цикл — for (TFieldIterator<FStructProperty> StructIt(CustomPostProcessSettingsSource.Get()->GetClass()); StructIt; ++StructIt)
163   Если (StructIt->Struct == FPostProcessSettings::StaticStruct())
165     Возвращает StructIt->ContainerPtrToValuePtr<FPostProcessSettings>(CustomPostProcessSettingsSource.Get())
169 Возвращает nullptr
```

<a id="sym-914583"></a>

## UE::VPUtilities::Private::ConvertWindowVisibilityToVisibility

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 33 · function

```
EVisibility UE::VPUtilities::Private::ConvertWindowVisibilityToVisibility(EWindowVisibility visibility)
```

AST · строки 33–45

```
35 Выбор ветви — switch (visibility)
37   Ветка EWindowVisibility::Visible
38     Возвращает EVisibility::Visible
39   Ветка EWindowVisibility::SelfHitTestInvisible
40     Возвращает EVisibility::SelfHitTestInvisible
41   Ветка default
42     Вызывает checkNoEntry()
43     Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-914584"></a>

## UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::FVPWidgetPostProcessHitTester

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 50 · function

```
UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::FVPWidgetPostProcessHitTester(UWorld * InWorld,TSharedPtr<SVirtualWindow> InSlateWindow,TAttribute<float> GetDPIAttribute)
```

AST · строки 50–56

```
51 Инициализирует — : World(InWorld) , VirtualSlateWindow(InSlateWindow) , GetDPIAttribute(MoveTemp(GetDPIAttribute)) , WidgetDrawSize(FIntPoint::ZeroValue) , LastLocalHitLocation(FVector2D::ZeroVector)
56 Пустое тело функции.
```

<a id="sym-914585"></a>

## UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::GetBubblePathAndVirtualCursors

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 58 · function

```
TArray<FWidgetAndPointer> UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::GetBubblePathAndVirtualCursors(const FGeometry & InGeometry,FVector2D DesktopSpaceCoordinate,bool bIgnoreEnabledStatus) const
```

AST · строки 58–83

```
61 Объявляет — TArray<FWidgetAndPointer> ArrangedWidgets;
62 Если (TSharedPtr<SVirtualWindow> SlateWindowPin = VirtualSlateWindow.Pin())
68   Объявляет — const float DPI = GetDPIAttribute.Get();
69   Объявляет — const FVector2D LocalMouseCoordinate = DPI * InGeometry.AbsoluteToLocal(DesktopSpaceCoordinate);
71   Объявляет — constexpr float CursorRadius = 0.f;
72   Записывает в ArrangedWidgets значение SlateWindowPin->GetHittestGrid().GetBubblePath(LocalMouseCoordinate, CursorRadius, bIgnoreEnabledStatus)
74   Объявляет — const FVirtualPointerPosition VirtualMouseCoordinate(LocalMouseCoordinate, LastLocalHitLocation);
75   Записывает в LastLocalHitLocation значение LocalMouseCoordinate
76   Перебор — for (FWidgetAndPointer& ArrangedWidget : ArrangedWidgets)
78     Вызывает ArrangedWidget.SetPointerPosition(VirtualMouseCoordinate)
82 Возвращает ArrangedWidgets
```

<a id="sym-914586"></a>

## UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::ArrangeCustomHitTestChildren

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 85 · function

```
void UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::ArrangeCustomHitTestChildren(FArrangedChildren & ArrangedChildren) const
```

AST · строки 85–93

```
88 Если (TSharedPtr<SVirtualWindow> SlateWindowPin = VirtualSlateWindow.Pin())
90   Объявляет — FGeometry WidgetGeom;
91   Вызывает ArrangedChildren.AddWidget(FArrangedWidget(SlateWindowPin.ToSharedRef(), WidgetGeom.MakeChild(WidgetDrawSize, FSlateLayoutTransform())))
```

<a id="sym-914587"></a>

## UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::TranslateMouseCoordinateForCustomHitTestChild

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 95 · function

```
TOptional<FVirtualPointerPosition> UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & MyGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

AST · строки 95–98

```
97 Возвращает TOptional<FVirtualPointerPosition>()
```

<a id="sym-914588"></a>

## UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::SetWidgetDrawSize

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 100 · function

```
void UE::VPUtilities::Private::FVPWidgetPostProcessHitTester::SetWidgetDrawSize(FIntPoint NewWidgetDrawSize)
```

Выполняет присваивание WidgetDrawSize из NewWidgetDrawSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в WidgetDrawSize значение NewWidgetDrawSize
```

<a id="sym-914589"></a>

## FViewportWidgetOverlay_PostProcessBase::FViewportWidgetOverlay_PostProcessBase

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 114 · function

```
FViewportWidgetOverlay_PostProcessBase::FViewportWidgetOverlay_PostProcessBase()
```

AST · строки 114–128

```
115 Инициализирует — : PostProcessMaterial(nullptr) , PostProcessTintColorAndOpacity(FLinearColor::White) , PostProcessOpacityFromTexture(1.0f) , bUseWidgetDrawSize(false) , WidgetDrawSize(FIntPoint(640, 360)) , bWindowFocusable(true) , WindowVisibility(EWindowVisibility::SelfHitTestInvisible) , bReceiveHardwareInput(false) , RenderTargetBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)) , RenderTargetBlendMode(EWidgetBlendMode::Masked) , WidgetRenderTarget(nullptr) , WidgetRenderer(nullptr) , CurrentWidgetDrawSize(FIntPoint::ZeroValue)
128 Пустое тело функции.
```

<a id="sym-914590"></a>

## FViewportWidgetOverlay_PostProcessBase::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 130 · function

```
void FViewportWidgetOverlay_PostProcessBase::Hide(UWorld * World)
```

Передаёт управление ReleaseRenderer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает ReleaseRenderer()
```

<a id="sym-914591"></a>

## FViewportWidgetOverlay_PostProcessBase::GetSlateWindow

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 135 · function

```
TSharedPtr<SVirtualWindow> FViewportWidgetOverlay_PostProcessBase::GetSlateWindow() const
```

AST · строки 135–138

```
137 Возвращает SlateWindow
```

<a id="sym-914592"></a>

## FViewportWidgetOverlay_PostProcessBase::CreateRenderer

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 140 · function

```
bool FViewportWidgetOverlay_PostProcessBase::CreateRenderer(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

AST · строки 140–200

```
142 Вызывает ReleaseRenderer()
144 Если (World && Widget)
146   Объявляет — constexpr bool bApplyGammaCorrection = true;
147   Записывает в WidgetRenderer значение new FWidgetRenderer(bApplyGammaCorrection)
148   Вызывает WidgetRenderer->SetIsPrepassNeeded(true)
152   Вызывает checkf(CurrentWidgetDrawSize == FIntPoint::ZeroValue, TEXT("Expected ReleaseRenderer to reset CurrentWidgetDrawSize."))
153   Записывает в SlateWindow значение SNew(SVirtualWindow).Size(CurrentWidgetDrawSize)
154   Вызывает SlateWindow->SetIsFocusable(bWindowFocusable)
155   Вызывает SlateWindow->SetVisibility(UE::VPUtilities::Private::ConvertWindowVisibilityToVisibility(WindowVisibility))
156   Вызывает SlateWindow->SetContent( SNew(SDPIScaler) .DPIScale(InDPIScale) [ Widget->TakeWidget() ] )
164   Вызывает RegisterHitTesterWithViewport(World)
166   Если (!Widget->IsDesignTime() && World->IsGameWorld())
168     Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
169     Объявляет — UGameViewportClient* GameViewportClient = GameInstance ? GameInstance->GetGameViewportClient() : nullptr;
170     Если (GameViewportClient)
172       Вызывает SlateWindow->AssignParentWidget(GameViewportClient->GetGameViewportWidget())
176   Объявляет — FLinearColor ActualBackgroundColor = RenderTargetBackgroundColor;
177   Выбор ветви — switch (RenderTargetBlendMode)
179     Ветка EWidgetBlendMode::Opaque
180       Записывает в ActualBackgroundColor.A значение 1.0f
181       Выходит из ближайшего цикла или switch — break;
182     Ветка EWidgetBlendMode::Masked
183       Записывает в ActualBackgroundColor.A значение 0.0f
184       Выходит из ближайшего цикла или switch — break;
185     Ветка EWidgetBlendMode::Transparent
185       Выходит из ближайшего цикла или switch — break;
186     Ветка default
186       Операция — ;
191   Вызывает checkf(CurrentWidgetDrawSize == FIntPoint::ZeroValue, TEXT("Expected ReleaseRenderer to reset CurrentWidgetDrawSize."))
193   Записывает в WidgetRenderTarget значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient)
194   Записывает в WidgetRenderTarget->ClearColor значение ActualBackgroundColor
196   Возвращает WidgetRenderer && WidgetRenderTarget && OnRenderTargetInited()
199 Возвращает false
```

<a id="sym-914593"></a>

## FViewportWidgetOverlay_PostProcessBase::ReleaseRenderer

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 202 · function

```
void FViewportWidgetOverlay_PostProcessBase::ReleaseRenderer()
```

AST · строки 202–214

```
204 Если (WidgetRenderer)
206   Вызывает BeginCleanup(WidgetRenderer)
207   Записывает в WidgetRenderer значение nullptr
209 Вызывает UnRegisterHitTesterWithViewport()
211 Вызывает SlateWindow.Reset()
212 Записывает в WidgetRenderTarget значение nullptr
213 Записывает в CurrentWidgetDrawSize значение FIntPoint::ZeroValue
```

<a id="sym-914594"></a>

## FViewportWidgetOverlay_PostProcessBase::TickRenderer

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 216 · function

```
void FViewportWidgetOverlay_PostProcessBase::TickRenderer(UWorld * World,float DeltaSeconds)
```

AST · строки 216–255

```
218 Вызывает check(World)
219 Если (WidgetRenderTarget)
221   Объявляет — const float DrawScale = 1.0f;
223   Объявляет — const FIntPoint NewCalculatedWidgetSize = CalculateWidgetDrawSize(World);
224   Если (NewCalculatedWidgetSize != CurrentWidgetDrawSize)
226     Если (IsTextureSizeValid(NewCalculatedWidgetSize))
228       Записывает в CurrentWidgetDrawSize значение NewCalculatedWidgetSize
229       Вызывает WidgetRenderTarget->InitCustomFormat(CurrentWidgetDrawSize.X, CurrentWidgetDrawSize.Y, PF_B8G8R8A8, false)
230       Вызывает WidgetRenderTarget->UpdateResourceImmediate()
231       Вызывает SlateWindow->Resize(CurrentWidgetDrawSize)
232       Если (CustomHitTestPath)
234         Вызывает CustomHitTestPath->SetWidgetDrawSize(CurrentWidgetDrawSize)
237     Иначе
239       Вызывает Hide(World)
243   Если (WidgetRenderer && CurrentWidgetDrawSize != FIntPoint::ZeroValue)
245     Вызывает WidgetRenderer->DrawWindow( WidgetRenderTarget, SlateWindow->GetHittestGrid(), SlateWindow.ToSharedRef(), DrawScale, CurrentWidgetDrawSize, DeltaSeconds )
```

<a id="sym-914595"></a>

## FViewportWidgetOverlay_PostProcessBase::CalculateWidgetDrawSize

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 257 · function

```
FIntPoint FViewportWidgetOverlay_PostProcessBase::CalculateWidgetDrawSize(UWorld * World)
```

AST · строки 257–294

```
259 Если (bUseWidgetDrawSize)
261   Возвращает WidgetDrawSize
264 Если (World->WorldType == EWorldType::Game || World->WorldType == EWorldType::PIE)
266   Если (UGameViewportClient* ViewportClient = World->GetGameViewport())
271     Объявляет — const float SmallWidgetSize = 16.f;
272     Объявляет — FVector2D OutSize = FVector2D(SmallWidgetSize, SmallWidgetSize);
273     Вызывает ViewportClient->GetViewportSize(OutSize)
274     Если (OutSize.X < SMALL_NUMBER)
276       Записывает в OutSize значение FVector2D(SmallWidgetSize, SmallWidgetSize)
278     Возвращает OutSize.IntPoint()
281   Вызывает UE_LOGF(LogViewportWidgetOverlay, Warning, "CalculateWidgetDrawSize failed for game world.")
282   Возвращает FIntPoint::ZeroValue
285 Ветка препроцессора — #if WITH_EDITOR
286   Если (const TSharedPtr<FSceneViewport> SharedActiveViewport = EditorTargetViewport.Pin())
288     Возвращает SharedActiveViewport->GetSize()
290   Вызывает UE_LOGF(LogViewportWidgetOverlay, Warning, "CalculateWidgetDrawSize failed for editor world.")
293 Возвращает FIntPoint::ZeroValue
```

<a id="sym-914596"></a>

## FViewportWidgetOverlay_PostProcessBase::IsTextureSizeValid

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 296 · function

```
bool FViewportWidgetOverlay_PostProcessBase::IsTextureSizeValid(FIntPoint Size) const
```

AST · строки 296–300

```
298 Объявляет — const int32 MaxAllowedDrawSize = GetMax2DTextureDimension();
299 Возвращает Size.X > 0 && Size.Y > 0 && Size.X <= MaxAllowedDrawSize && Size.Y <= MaxAllowedDrawSize
```

<a id="sym-914597"></a>

## FViewportWidgetOverlay_PostProcessBase::RegisterHitTesterWithViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 302 · function

```
void FViewportWidgetOverlay_PostProcessBase::RegisterHitTesterWithViewport(UWorld * World)
```

AST · строки 302–328

```
304 Если (!bReceiveHardwareInput && FSlateApplication::IsInitialized())
306   Вызывает FSlateApplication::Get().RegisterVirtualWindow(SlateWindow.ToSharedRef())
309 Объявляет — const TSharedPtr<SViewport> EngineViewportWidget = GetViewport(World);
310 Если (EngineViewportWidget && bReceiveHardwareInput)
312   Если (EngineViewportWidget->GetCustomHitTestPath())
314     Вызывает UE_LOGF(LogViewportWidgetOverlay, Warning, "Can't register a hit tester for FullScreenUserWidget. There is already one defined.")
316   Иначе
318     Записывает в ViewportWidget значение EngineViewportWidget
319     Записывает в CustomHitTestPath значение MakeShared<UE::VPUtilities::Private::FVPWidgetPostProcessHitTester>( World, SlateWindow, TAttribute<float>::CreateRaw(this, &FViewportWidgetOverlay_PostProcess::GetDPIScaleForPostProcessHitTester, TWeakObjectPtr<UWorld>(World)) )
324     Вызывает CustomHitTestPath->SetWidgetDrawSize(CurrentWidgetDrawSize)
325     Вызывает EngineViewportWidget->SetCustomHitTestPath(CustomHitTestPath)
```

<a id="sym-914598"></a>

## FViewportWidgetOverlay_PostProcessBase::UnRegisterHitTesterWithViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 330 · function

```
void FViewportWidgetOverlay_PostProcessBase::UnRegisterHitTesterWithViewport()
```

AST · строки 330–347

```
332 Если (SlateWindow.IsValid() && FSlateApplication::IsInitialized())
334   Вызывает FSlateApplication::Get().UnregisterVirtualWindow(SlateWindow.ToSharedRef())
337 Если (TSharedPtr<SViewport> ViewportWidgetPin = ViewportWidget.Pin())
339   Если (ViewportWidgetPin->GetCustomHitTestPath() == CustomHitTestPath)
341     Вызывает ViewportWidgetPin->SetCustomHitTestPath(nullptr)
345 Вызывает ViewportWidget.Reset()
346 Вызывает CustomHitTestPath.Reset()
```

<a id="sym-914599"></a>

## FViewportWidgetOverlay_PostProcessBase::GetViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 349 · function

```
TSharedPtr<SViewport> FViewportWidgetOverlay_PostProcessBase::GetViewport(UWorld * World) const
```

AST · строки 349–364

```
351 Если (World->WorldType == EWorldType::Game || World->WorldType == EWorldType::PIE)
353   Возвращает GEngine->GetGameViewportWidget()
356 Ветка препроцессора — #if WITH_EDITOR
357   Если (const TSharedPtr<FSceneViewport> TargetViewportPin = EditorTargetViewport.Pin())
359     Возвращает TargetViewportPin->GetViewportWidget().Pin()
363 Возвращает nullptr
```

<a id="sym-914600"></a>

## FViewportWidgetOverlay_PostProcessBase::GetDPIScaleForPostProcessHitTester

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessBase.cpp, строка 366 · function

```
float FViewportWidgetOverlay_PostProcessBase::GetDPIScaleForPostProcessHitTester(TWeakObjectPtr<UWorld> World) const
```

AST · строки 366–392

```
368 Объявляет — FSceneViewport* Viewport = nullptr;
369 Если (ensure(World.IsValid()) && World->IsGameWorld())
371   Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
372   Записывает в Viewport значение ensure(ViewportClient) ? ViewportClient->GetGameViewport() : nullptr
375 Ветка препроцессора — #if WITH_EDITOR
376   Объявляет — const TSharedPtr<FSceneViewport> ViewportPin = EditorTargetViewport.Pin();
377   Записывает в Viewport значение Viewport ? Viewport : ViewportPin.Get()
380 Объявляет — const bool bCanScale = Viewport && !Viewport->HasFixedSize();
381 Если (!bCanScale)
383   Возвращает 1.f
390 Объявляет — const TSharedPtr<SWindow> ViewportWindow = Viewport->FindWindow();
391 Возвращает ViewportWindow ? ViewportWindow->GetDPIScaleFactor() : 1.f
```

<a id="sym-914601"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessWithSVE.cpp, строка 11 · function

```
bool FViewportWidgetOverlay_PostProcessWithSVE::Display(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

AST · строки 11–22

```
13 Объявляет — bool bOk = CreateRenderer(World, Widget, MoveTemp(InDPIScale));
14 Если (bOk && ensureMsgf(WidgetRenderTarget, TEXT("CreateRenderer returned true even though it failed.")))
16   Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<UE::ViewportWidgetOverlay::Private::FPostProcessSceneViewExtension>( *WidgetRenderTarget )
19   Записывает в SceneViewExtension->IsActiveThisFrameFunctions значение MoveTemp(IsActiveFunctorsToRegister)
21 Возвращает bOk
```

<a id="sym-914602"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessWithSVE.cpp, строка 24 · function

```
void FViewportWidgetOverlay_PostProcessWithSVE::Hide(UWorld * World)
```

AST · строки 24–28

```
26 Вызывает SceneViewExtension.Reset()
27 Вызывает FViewportWidgetOverlay_PostProcessBase::Hide(World)
```

<a id="sym-914603"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::Tick

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessWithSVE.cpp, строка 30 · function

```
void FViewportWidgetOverlay_PostProcessWithSVE::Tick(UWorld * World,float DeltaSeconds)
```

Передаёт управление TickRenderer с аргументами World, DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает TickRenderer(World, DeltaSeconds)
```

<a id="sym-914604"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::RegisterIsActiveFunctor

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/Misc/ViewportWidgetOverlay_PostProcessWithSVE.cpp, строка 35 · function

```
void FViewportWidgetOverlay_PostProcessWithSVE::RegisterIsActiveFunctor(FSceneViewExtensionIsActiveFunctor IsActiveFunctor)
```

AST · строки 35–45

```
37 Если (SceneViewExtension)
39   Вызывает SceneViewExtension->IsActiveThisFrameFunctions.Emplace(MoveTemp(IsActiveFunctor))
41 Иначе
43   Вызывает IsActiveFunctorsToRegister.Emplace(MoveTemp(IsActiveFunctor))
```

<a id="sym-914605"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::Get

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 43 · function

```
FWorldCleanupListener * __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::Get()
```

AST · строки 43–47

```
45 Объявляет — static FWorldCleanupListener Instance;
46 Возвращает &Instance
```

<a id="sym-914606"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::UE_NONCOPYABLE

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 50 · prototype

```
__anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::UE_NONCOPYABLE(FWorldCleanupListener)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
Disallow Copying / Moving
```

<a id="sym-914607"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::~FWorldCleanupListener

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 52 · function

```
__anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::~FWorldCleanupListener()
```

Передаёт управление FWorldDelegates::OnWorldCleanup.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
```

<a id="sym-914608"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::AddWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 57 · function

```
void __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::AddWidget(UViewportWidgetOverlay * InWidget)
```

Передаёт управление WidgetsToHide.AddUnique с аргументами InWidget. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает WidgetsToHide.AddUnique(InWidget)
```

<a id="sym-914609"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::RemoveWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 62 · function

```
void __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::RemoveWidget(UViewportWidgetOverlay * InWidget)
```

Передаёт управление WidgetsToHide.RemoveSingleSwap с аргументами InWidget, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает WidgetsToHide.RemoveSingleSwap(InWidget, EAllowShrinking::No)
```

<a id="sym-914610"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::FWorldCleanupListener

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 69 · function

```
__anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::FWorldCleanupListener()
```

Передаёт управление FWorldDelegates::OnWorldCleanup.AddRaw с аргументами this, &FWorldCleanupListener::OnWorldCleanup. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает FWorldDelegates::OnWorldCleanup.AddRaw(this, &FWorldCleanupListener::OnWorldCleanup)
```

<a id="sym-914611"></a>

## __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::OnWorldCleanup

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 74 · function

```
void __anon262acabe0111::VPFullScreenUserWidgetPrivate::FWorldCleanupListener::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 74–95

```
76 Цикл — for (auto WeakWidgetIter = WidgetsToHide.CreateIterator(); WeakWidgetIter; ++WeakWidgetIter)
78   Объявляет — TWeakObjectPtr<UViewportWidgetOverlay>& WeakWidget = *WeakWidgetIter;
79   Если (UViewportWidgetOverlay* Widget = WeakWidget.Get())
81     Если (Widget->IsDisplayed() && Widget->GetWidget() && (Widget->GetWidget()->GetWorld() == InWorld))
86       Вызывает WeakWidgetIter.RemoveCurrent()
87       Вызывает Widget->Hide()
90   Иначе
92     Вызывает WeakWidgetIter.RemoveCurrent()
```

<a id="sym-914612"></a>

## FViewportWidgetOverlay_Viewport::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 107 · function

```
bool FViewportWidgetOverlay_Viewport::Display(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

AST · строки 107–154

```
109 Объявляет — const TSharedPtr<SConstraintCanvas> FullScreenWidgetPinned = FullScreenCanvasWidget.Pin();
110 Если (Widget == nullptr || World == nullptr || FullScreenWidgetPinned.IsValid())
112   Возвращает false
115 Объявляет — const TSharedRef<SConstraintCanvas> FullScreenCanvas = SNew(SConstraintCanvas);
116 Операция — FullScreenCanvas->AddSlot() .Offset(FMargin(0, 0, 0, 0)) .Anchors(FAnchors(0, 0, 1, 1)) .Alignment(FVector2D(0, 0)) [ SNew(SDPIScaler) .DPIScale(MoveTemp(InDPIScale)) [ Widget->TakeWidget() ] ]
129 Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
130 Объявляет — const bool bCanUseGameViewport = ViewportClient && World->IsGameWorld();
131 Если (bCanUseGameViewport)
133   Записывает в FullScreenCanvasWidget значение FullScreenCanvas
134   Вызывает ViewportClient->AddViewportWidgetContent(FullScreenCanvas)
135   Возвращает true
138 Ветка препроцессора — #if WITH_EDITOR
139   Объявляет — const TSharedPtr<FSceneViewport> PinnedTargetViewport = EditorTargetViewport.Pin();
140   Перебор — for (FLevelEditorViewportClient* Client : GEditor->GetLevelViewportClients())
142     Объявляет — const TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(Client->GetEditorViewportWidget());
143     Если (LevelViewport.IsValid() && LevelViewport->GetSceneViewport() == PinnedTargetViewport)
145       Вызывает LevelViewport->AddOverlayWidget(FullScreenCanvas)
146       Записывает в FullScreenCanvasWidget значение FullScreenCanvas
147       Записывает в OverlayWidgetLevelViewport значение LevelViewport
148       Возвращает true
153 Возвращает false
```

<a id="sym-914613"></a>

## FViewportWidgetOverlay_Viewport::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 156 · function

```
void FViewportWidgetOverlay_Viewport::Hide(UWorld * World)
```

AST · строки 156–178

```
158 Объявляет — TSharedPtr<SConstraintCanvas> FullScreenWidgetPinned = FullScreenCanvasWidget.Pin();
159 Если (FullScreenWidgetPinned.IsValid())
162   Объявляет — UGameViewportClient* ViewportClient = World ? World->GetGameViewport() : nullptr;
163   Если (ViewportClient)
165     Вызывает ViewportClient->RemoveViewportWidgetContent(FullScreenWidgetPinned.ToSharedRef())
168   Ветка препроцессора — #if WITH_EDITOR
169     Если (const TSharedPtr<SLevelViewport> OverlayWidgetLevelViewportPinned = OverlayWidgetLevelViewport.Pin())
171       Вызывает OverlayWidgetLevelViewportPinned->RemoveOverlayWidget(FullScreenWidgetPinned.ToSharedRef())
173     Вызывает OverlayWidgetLevelViewport.Reset()
176   Вызывает FullScreenCanvasWidget.Reset()
```

<a id="sym-914614"></a>

## UViewportWidgetOverlay::UViewportWidgetOverlay

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 188 · function

```
UViewportWidgetOverlay::UViewportWidgetOverlay(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–195

```
189 Инициализирует — : Super(ObjectInitializer) , CurrentDisplayType(EViewportWidgetOverlay_DisplayType::Inactive) , bDisplayRequested(false)
193 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> PostProcessMaterial_Finder(TEXT("/ViewportWidgetOverlay/Materials/WidgetPostProcessMaterial"));
194 Записывает в PostProcessDisplayTypeWithBlendMaterial.PostProcessMaterial значение PostProcessMaterial_Finder.Object
```

<a id="sym-914615"></a>

## UViewportWidgetOverlay::BeginDestroy

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 197 · function

```
void UViewportWidgetOverlay::BeginDestroy()
```

AST · строки 197–201

```
199 Вызывает Hide()
200 Вызывает Super::BeginDestroy()
```

<a id="sym-914616"></a>

## UViewportWidgetOverlay::ShouldDisplay

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 203 · function

```
bool UViewportWidgetOverlay::ShouldDisplay(UWorld * InWorld) const
```

AST · строки 203–215

```
205 Ветка препроцессора — #if UE_SERVER
206   Возвращает false
207   Ветка препроцессора — #else
208     Если (GUsingNullRHI || HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject) || IsRunningDedicatedServer())
210       Возвращает false
213     Возвращает GetDisplayType(InWorld) != EViewportWidgetOverlay_DisplayType::Inactive
```

<a id="sym-914617"></a>

## UViewportWidgetOverlay::GetDisplayType

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 217 · function

```
EViewportWidgetOverlay_DisplayType UViewportWidgetOverlay::GetDisplayType(UWorld * InWorld) const
```

AST с фрагментами · строки 217–237

```
219 Если (InWorld)
221   Если (InWorld->WorldType == EWorldType::Game)
223     Возвращает GameDisplayType
225   Ветка препроцессора — #if WITH_EDITOR
226     Объявляет — else if (InWorld->WorldType == EWorldType::PIE)
228     Возвращает PIEDisplayType
230     Объявляет — else if (InWorld->WorldType == EWorldType::Editor)
232     Возвращает EditorDisplayType
236 Возвращает EViewportWidgetOverlay_DisplayType::Inactive
```

<a id="sym-914618"></a>

## UViewportWidgetOverlay::IsDisplayed

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 239 · function

```
bool UViewportWidgetOverlay::IsDisplayed() const
```

Результат определяет оператор != для левого операнда CurrentDisplayType и правого операнда EViewportWidgetOverlay_DisplayType::Inactive.

AST · строки 239–242

```
241 Возвращает CurrentDisplayType != EViewportWidgetOverlay_DisplayType::Inactive
```

<a id="sym-914619"></a>

## UViewportWidgetOverlay::SetWidgetClass

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 244 · function

```
void UViewportWidgetOverlay::SetWidgetClass(TSubclassOf<UUserWidget> InWidgetClass)
```

AST · строки 244–250

```
246 Если (ensure(!IsDisplayed()))
248   Записывает в WidgetClass значение InWidgetClass
```

<a id="sym-914620"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 252 · function

```
FViewportWidgetOverlay_PostProcessBase * UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor(EViewportWidgetOverlay_DisplayType Type)
```

AST · строки 252–255

```
254 Возвращает const_cast<FViewportWidgetOverlay_PostProcessBase*>(const_cast<const UViewportWidgetOverlay*>(this)->GetPostProcessDisplayTypeSettingsFor(Type))
```

<a id="sym-914621"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 257 · function

```
const FViewportWidgetOverlay_PostProcessBase * UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor(EViewportWidgetOverlay_DisplayType Type) const
```

AST · строки 257–272

```
259 Выбор ветви — switch (Type)
261   Ветка EViewportWidgetOverlay_DisplayType::PostProcessWithBlendMaterial
261     Возвращает &PostProcessDisplayTypeWithBlendMaterial
262   Ветка EViewportWidgetOverlay_DisplayType::PostProcessSceneViewExtension
262     Возвращает &PostProcessWithSceneViewExtensions
264   Ветка EViewportWidgetOverlay_DisplayType::Inactive
265   Ветка EViewportWidgetOverlay_DisplayType::Viewport
266     Вызывает ensureMsgf(false, TEXT("GetPostProcessDisplayTypeSettingsFor should only be called with PostProcessWithBlendMaterial or PostProcessSceneViewExtension"))
267     Выходит из ближайшего цикла или switch — break;
268   Ветка default
269     Вызывает checkNoEntry()
271 Возвращает nullptr
```

<a id="sym-914622"></a>

## UViewportWidgetOverlay::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 274 · function

```
bool UViewportWidgetOverlay::Display(UWorld * InWorld)
```

AST с фрагментами · строки 274–339

```
276 Записывает в bDisplayRequested значение true
277 Записывает в World значение InWorld
279 Ветка препроцессора — #if WITH_EDITOR
280   Если (!EditorTargetViewport.IsValid() && !World->IsGameWorld())
282     Вызывает UE_LOGF(LogViewportWidgetOverlay, Log, "No TargetViewport set. Defaulting to FLevelEditorModule::GetFirstActiveLevelViewport.")
283     Если (FModuleManager::Get().IsModuleLoaded(NAME_LevelEditorName))
285       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(NAME_LevelEditorName);
286       Объявляет — const TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
287       Записывает в EditorTargetViewport значение ActiveLevelViewport ? ActiveLevelViewport->GetSharedActiveViewport() : nullptr
290     Если (!EditorTargetViewport.IsValid())
292       Вызывает UE_LOGF(LogViewportWidgetOverlay, Error, "FLevelEditorModule::GetFirstActiveLevelViewport found no level viewport. UVPFullScreenUserWidget will not display.")
293       Возвращает false
298   Вызывает SetEditorTargetViewport(EditorTargetViewport)
301 Объявляет — bool bWasAdded = false;
302 Если (InWorld && WidgetClass && ShouldDisplay(InWorld) && CurrentDisplayType == EViewportWidgetOverlay_DisplayType::Inactive)
304   Объявляет — const bool bCreatedWidget = InitWidget();
305   Если (!bCreatedWidget)
307     Вызывает UE_LOGF(LogViewportWidgetOverlay, Error, "Failed to create subwidget for UVPFullScreenUserWidget.")
308     Возвращает false
311   Записывает в CurrentDisplayType значение GetDisplayType(InWorld)
312   Объявляет — TAttribute<float> GetDpiScaleAttribute = TAttribute<float>::CreateLambda([WeakThis = TWeakObjectPtr<UViewportWidgetOverlay>(this)]() { return WeakThis.IsValid() ? WeakThis->GetViewportDPIScale() : 1.f; });
316   Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::Viewport)
318     Записывает в bWasAdded значение ViewportDisplayType.Display(InWorld, Widget, MoveTemp(GetDpiScaleAttribute))
320   Иначе
320     Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::PostProcessWithBlendMaterial)
322       Записывает в bWasAdded значение PostProcessDisplayTypeWithBlendMaterial.Display(InWorld, Widget, MoveTemp(GetDpiScaleAttribute))
324     Иначе
324       Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::PostProcessSceneViewExtension)
326         Записывает в bWasAdded значение PostProcessWithSceneViewExtensions.Display(InWorld, Widget, MoveTemp(GetDpiScaleAttribute))
329   Если (bWasAdded)
331     Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &UViewportWidgetOverlay::OnLevelRemovedFromWorld)
332     Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &UViewportWidgetOverlay::OnWorldCleanup)
334     Вызывает VPFullScreenUserWidgetPrivate::FWorldCleanupListener::Get()->AddWidget(this)
338 Возвращает bWasAdded
```

<a id="sym-914623"></a>

## UViewportWidgetOverlay::Display::__anon262acabe0202

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 313 · function

```
UViewportWidgetOverlay::Display::__anon262acabe0202()
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [WeakThis = TWeakObjectPtr<UViewportWidgetOverlay>(this)]
314 Возвращает WeakThis.IsValid() ? WeakThis->GetViewportDPIScale() : 1.f
```

<a id="sym-914624"></a>

## UViewportWidgetOverlay::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 341 · function

```
void UViewportWidgetOverlay::Hide()
```

AST · строки 341–369

```
343 Записывает в bDisplayRequested значение false
345 Если (CurrentDisplayType != EViewportWidgetOverlay_DisplayType::Inactive)
347   Вызывает ReleaseWidget()
349   Объявляет — UWorld* WorldInstance = World.Get();
350   Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::Viewport)
352     Вызывает ViewportDisplayType.Hide(WorldInstance)
354   Иначе
354     Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::PostProcessWithBlendMaterial)
356       Вызывает PostProcessDisplayTypeWithBlendMaterial.Hide(WorldInstance)
358     Иначе
358       Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::PostProcessSceneViewExtension)
360         Вызывает PostProcessWithSceneViewExtensions.Hide(WorldInstance)
362   Записывает в CurrentDisplayType значение EViewportWidgetOverlay_DisplayType::Inactive
365 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
366 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
367 Вызывает VPFullScreenUserWidgetPrivate::FWorldCleanupListener::Get()->RemoveWidget(this)
368 Вызывает World.Reset()
```

<a id="sym-914625"></a>

## UViewportWidgetOverlay::Tick

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 371 · function

```
void UViewportWidgetOverlay::Tick(float DeltaSeconds)
```

AST · строки 371–389

```
373 Если (CurrentDisplayType != EViewportWidgetOverlay_DisplayType::Inactive)
375   Объявляет — UWorld* CurrentWorld = World.Get();
376   Если (CurrentWorld == nullptr)
378     Вызывает Hide()
380   Иначе
380     Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::PostProcessWithBlendMaterial)
382       Вызывает PostProcessDisplayTypeWithBlendMaterial.Tick(CurrentWorld, DeltaSeconds)
384     Иначе
384       Если (CurrentDisplayType == EViewportWidgetOverlay_DisplayType::PostProcessSceneViewExtension)
386         Вызывает PostProcessWithSceneViewExtensions.Tick(CurrentWorld, DeltaSeconds)
```

<a id="sym-914626"></a>

## UViewportWidgetOverlay::SetDisplayTypes

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 391 · function

```
void UViewportWidgetOverlay::SetDisplayTypes(EViewportWidgetOverlay_DisplayType InEditorDisplayType,EViewportWidgetOverlay_DisplayType InGameDisplayType,EViewportWidgetOverlay_DisplayType InPIEDisplayType)
```

AST · строки 391–396

```
393 Записывает в EditorDisplayType значение InEditorDisplayType
394 Записывает в GameDisplayType значение InGameDisplayType
395 Записывает в PIEDisplayType значение InPIEDisplayType
```

<a id="sym-914627"></a>

## UViewportWidgetOverlay::SetCustomPostProcessSettingsSource

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 398 · function

```
void UViewportWidgetOverlay::SetCustomPostProcessSettingsSource(TWeakObjectPtr<UObject> InCustomPostProcessSettingsSource)
```

Передаёт управление PostProcessDisplayTypeWithBlendMaterial.SetCustomPostProcessSettingsSource с аргументами InCustomPostProcessSettingsSource. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает PostProcessDisplayTypeWithBlendMaterial.SetCustomPostProcessSettingsSource(InCustomPostProcessSettingsSource)
```

<a id="sym-914628"></a>

## UViewportWidgetOverlay::SetEditorTargetViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 404 · function

```
void UViewportWidgetOverlay::SetEditorTargetViewport(TWeakPtr<FSceneViewport> InTargetViewport)
```

AST · строки 404–410

```
406 Записывает в EditorTargetViewport значение InTargetViewport
407 Записывает в ViewportDisplayType.EditorTargetViewport значение InTargetViewport
408 Записывает в PostProcessDisplayTypeWithBlendMaterial.EditorTargetViewport значение InTargetViewport
409 Записывает в PostProcessWithSceneViewExtensions.EditorTargetViewport значение InTargetViewport
```

<a id="sym-914629"></a>

## UViewportWidgetOverlay::ResetEditorTargetViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 412 · function

```
void UViewportWidgetOverlay::ResetEditorTargetViewport()
```

AST · строки 412–418

```
414 Вызывает EditorTargetViewport.Reset()
415 Вызывает ViewportDisplayType.EditorTargetViewport.Reset()
416 Вызывает PostProcessDisplayTypeWithBlendMaterial.EditorTargetViewport.Reset()
417 Вызывает PostProcessWithSceneViewExtensions.EditorTargetViewport.Reset()
```

<a id="sym-914630"></a>

## UViewportWidgetOverlay::InitWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 421 · function

```
bool UViewportWidgetOverlay::InitWidget()
```

AST с фрагментами · строки 421–438

```
423 Объявляет — const bool bCanCreate = !Widget && WidgetClass && ensure(World.Get()) && FSlateApplication::IsInitialized();
424 Если (!bCanCreate)
426   Возвращает false
430 Записывает в Widget значение CreateWidget(World.Get(), WidgetClass)
431 Вызывает UE_CLOGF(!Widget, LogViewportWidgetOverlay, Warning, "Failed to create widget with class %ls. Review the log for more info.", *WidgetClass->GetPathName())
432 Если (Widget)
434   Вызывает Widget->SetFlags(RF_Transient)
437 Возвращает Widget != nullptr
```

<a id="sym-914631"></a>

## UViewportWidgetOverlay::ReleaseWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 440 · function

```
void UViewportWidgetOverlay::ReleaseWidget()
```

Выполняет присваивание Widget из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–443

```
442 Записывает в Widget значение nullptr
```

<a id="sym-914632"></a>

## UViewportWidgetOverlay::OnLevelRemovedFromWorld

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 445 · function

```
void UViewportWidgetOverlay::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 445–453

```
449 Если (InLevel == nullptr && InWorld && InWorld == World.Get())
451   Вызывает Hide()
```

<a id="sym-914633"></a>

## UViewportWidgetOverlay::OnWorldCleanup

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 455 · function

```
void UViewportWidgetOverlay::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 455–461

```
457 Если (IsDisplayed() && World == InWorld)
459   Вызывает Hide()
```

<a id="sym-914634"></a>

## UViewportWidgetOverlay::FindSceneViewportSize

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 463 · function

```
FVector2D UViewportWidgetOverlay::FindSceneViewportSize()
```

AST · строки 463–493

```
465 Вызывает ensure(World.IsValid())
467 Объявляет — const UWorld* CurrentWorld = World.Get();
468 Объявляет — const bool bIsPlayWorld = CurrentWorld && (CurrentWorld->WorldType == EWorldType::Game || CurrentWorld->WorldType == EWorldType::PIE);
469 Если (bIsPlayWorld)
471   Если (UGameViewportClient* ViewportClient = World->GetGameViewport())
473     Объявляет — FVector2D OutSize;
474     Вызывает ViewportClient->GetViewportSize(OutSize)
475     Возвращает OutSize
479 Ветка препроцессора — #if WITH_EDITOR
480   Если (const TSharedPtr<FSceneViewport> TargetViewportPin = EditorTargetViewport.Pin())
482     Возвращает TargetViewportPin->GetSize()
486 Вызывает ensureMsgf(false, TEXT( "FindSceneViewportSize failed. Likely Hide() was called (making World = nullptr) or EditorTargetViewport " "reset externally (possibly as part of Hide()). After Hide() is called all widget code should stop calling " "FindSceneViewportSize. Investigate whether something was not cleaned up correctly!" ) )
492 Возвращает FVector2d::ZeroVector
```

<a id="sym-914635"></a>

## UViewportWidgetOverlay::GetViewportDPIScale

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 495 · function

```
float UViewportWidgetOverlay::GetViewportDPIScale()
```

AST · строки 495–514

```
497 Объявляет — float UIScale = 1.0f;
498 Объявляет — float PlatformScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(10.0f, 10.0f);
500 Объявляет — UWorld* CurrentWorld = World.Get();
501 Если ((CurrentDisplayType == EViewportWidgetOverlay_DisplayType::Viewport) && CurrentWorld && (CurrentWorld->WorldType == EWorldType::Game || CurrentWorld->WorldType == EWorldType::PIE))
504   Записывает в UIScale значение PlatformScale
506 Иначе
509   Объявляет — const FIntPoint ViewportSize = FindSceneViewportSize().IntPoint();
510   Записывает в UIScale значение GetDefault<UUserInterfaceSettings>()->GetDPIScaleBasedOnSize(ViewportSize)
513 Возвращает UIScale
```

<a id="sym-914636"></a>

## UViewportWidgetOverlay::PostEditChangeProperty

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlay.cpp, строка 518 · function

```
void UViewportWidgetOverlay::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 518–559

```
520 Объявляет — FProperty* Property = PropertyChangedEvent.MemberProperty;
522 Если (Property && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
524   Объявляет — static FName NAME_WidgetClass = GET_MEMBER_NAME_CHECKED(UViewportWidgetOverlay, WidgetClass);
525   Объявляет — static FName NAME_EditorDisplayType = GET_MEMBER_NAME_CHECKED(UViewportWidgetOverlay, EditorDisplayType);
526   Объявляет — static FName NAME_PostProcessMaterial = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, PostProcessMaterial);
527   Объявляет — static FName NAME_WidgetDrawSize = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, WidgetDrawSize);
528   Объявляет — static FName NAME_WindowFocusable = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, bWindowFocusable);
529   Объявляет — static FName NAME_WindowVisibility = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, WindowVisibility);
530   Объявляет — static FName NAME_ReceiveHardwareInput = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, bReceiveHardwareInput);
531   Объявляет — static FName NAME_RenderTargetBackgroundColor = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, RenderTargetBackgroundColor);
532   Объявляет — static FName NAME_RenderTargetBlendMode = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, RenderTargetBlendMode);
533   Объявляет — static FName NAME_PostProcessTintColorAndOpacity = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, PostProcessTintColorAndOpacity);
534   Объявляет — static FName NAME_PostProcessOpacityFromTexture = GET_MEMBER_NAME_CHECKED(FViewportWidgetOverlay_PostProcess, PostProcessOpacityFromTexture);
536   Если (Property->GetFName() == NAME_WidgetClass || Property->GetFName() == NAME_EditorDisplayType || Property->GetFName() == NAME_PostProcessMaterial || Property->GetFName() == NAME_WidgetDrawSize || Property->GetFName() == NAME_WindowFocusable || Property->GetFName() == NAME_WindowVisibility || Property->GetFName() == NAME_ReceiveHardwareInput || Property->GetFName() == NAME_RenderTargetBackgroundColor || Property->GetFName() == NAME_RenderTargetBlendMode || Property->GetFName() == NAME_PostProcessTintColorAndOpacity || Property->GetFName() == NAME_PostProcessOpacityFromTexture)
548     Объявляет — bool bWasRequestedDisplay = bDisplayRequested;
549     Объявляет — UWorld* CurrentWorld = World.Get();
550     Вызывает Hide()
551     Если (bWasRequestedDisplay && CurrentWorld)
553       Вызывает Display(CurrentWorld)
558 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-914637"></a>

## UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::StartupModule

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlayModule.cpp, строка 12 · function

```
void UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::StartupModule()
```

AST · строки 12–16

```
14 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ViewportWidgetOverlay"))->GetBaseDir(), TEXT("Shaders"));
15 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/ViewportWidgetOverlay"), PluginShaderDir)
```

<a id="sym-914638"></a>

## UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::ShutdownModule

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlayModule.cpp, строка 18 · function

```
void UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::ShutdownModule()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-914639"></a>

## UE::ViewportWidgetOverlay::IMPLEMENT_MODULE

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlayModule.cpp, строка 21 · prototype

```
UE::ViewportWidgetOverlay::IMPLEMENT_MODULE(FViewportWidgetOverlayModule,ViewportWidgetOverlay)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-914640"></a>

## UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::StartupModule

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlayModule.h, строка 14 · prototype

```
void UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::StartupModule()
```

[Разбор связанной реализации](symbols-0915.md#sym-914637)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-914641"></a>

## UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::ShutdownModule

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Private/ViewportWidgetOverlayModule.h, строка 15 · prototype

```
void UE::ViewportWidgetOverlay::FViewportWidgetOverlayModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0915.md#sym-914638)

<a id="sym-914642"></a>

## FViewportWidgetOverlay_PostProcess::FViewportWidgetOverlay_PostProcess

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 29 · prototype

```
UE_API FViewportWidgetOverlay_PostProcess::FViewportWidgetOverlay_PostProcess()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914643"></a>

## FViewportWidgetOverlay_PostProcess::FViewportWidgetOverlay_PostProcess

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 30 · prototype

```
UE_API FViewportWidgetOverlay_PostProcess::FViewportWidgetOverlay_PostProcess(const FViewportWidgetOverlay_PostProcess &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914644"></a>

## FViewportWidgetOverlay_PostProcess::FViewportWidgetOverlay_PostProcess

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 31 · prototype

```
UE_API FViewportWidgetOverlay_PostProcess::FViewportWidgetOverlay_PostProcess(FViewportWidgetOverlay_PostProcess &&)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914645"></a>

## FViewportWidgetOverlay_PostProcess::operator =

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 32 · prototype

```
UE_API FViewportWidgetOverlay_PostProcess & FViewportWidgetOverlay_PostProcess::operator =(const FViewportWidgetOverlay_PostProcess &)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-914646"></a>

## FViewportWidgetOverlay_PostProcess::operator =

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 33 · prototype

```
UE_API FViewportWidgetOverlay_PostProcess & FViewportWidgetOverlay_PostProcess::operator =(FViewportWidgetOverlay_PostProcess &&)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-914647"></a>

## FViewportWidgetOverlay_PostProcess::SetCustomPostProcessSettingsSource

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 36 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FViewportWidgetOverlay_PostProcess::SetCustomPostProcessSettingsSource(TWeakObjectPtr<UObject> InCustomPostProcessSettingsSource)
```

[Разбор связанной реализации](symbols-0915.md#sym-914573)

<a id="sym-914648"></a>

## FViewportWidgetOverlay_PostProcess::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 38 · prototype

```
UE_API bool FViewportWidgetOverlay_PostProcess::Display(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

[Разбор связанной реализации](symbols-0915.md#sym-914574)

<a id="sym-914649"></a>

## FViewportWidgetOverlay_PostProcess::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 41 · function

```
bool FViewportWidgetOverlay_PostProcess::Display(UWorld * World,UUserWidget * Widget,bool bInRenderToTextureOnly,TAttribute<float> InDPIScale)
```

Возвращает результат Display с аргументами World, Widget, InDPIScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Display(World, Widget, InDPIScale)
```

<a id="sym-914650"></a>

## FViewportWidgetOverlay_PostProcess::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 46 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcess::Hide(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914575)

<a id="sym-914651"></a>

## FViewportWidgetOverlay_PostProcess::Tick

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 47 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcess::Tick(UWorld * World,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0915.md#sym-914576)

<a id="sym-914652"></a>

## FViewportWidgetOverlay_PostProcess::InitPostProcessComponent

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 65 · prototype

```
bool FViewportWidgetOverlay_PostProcess::InitPostProcessComponent(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914577)

<a id="sym-914653"></a>

## FViewportWidgetOverlay_PostProcess::UpdateTargetPostProcessSettingsWithMaterial

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 66 · prototype

```
bool FViewportWidgetOverlay_PostProcess::UpdateTargetPostProcessSettingsWithMaterial()
```

[Разбор связанной реализации](symbols-0915.md#sym-914578)

<a id="sym-914654"></a>

## FViewportWidgetOverlay_PostProcess::ReleasePostProcessComponent

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 67 · prototype

```
void FViewportWidgetOverlay_PostProcess::ReleasePostProcessComponent()
```

[Разбор связанной реализации](symbols-0915.md#sym-914579)

<a id="sym-914655"></a>

## FViewportWidgetOverlay_PostProcess::OnRenderTargetInited

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 69 · prototype

```
bool FViewportWidgetOverlay_PostProcess::OnRenderTargetInited()
```

[Разбор связанной реализации](symbols-0915.md#sym-914581)

<a id="sym-914656"></a>

## FViewportWidgetOverlay_PostProcess::GetPostProcessSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcess.h, строка 71 · prototype

```
FPostProcessSettings * FViewportWidgetOverlay_PostProcess::GetPostProcessSettings() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914582)

<a id="sym-914657"></a>

## FViewportWidgetOverlay_PostProcessBase::FViewportWidgetOverlay_PostProcessBase

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 91 · prototype

```
UE_API FViewportWidgetOverlay_PostProcessBase::FViewportWidgetOverlay_PostProcessBase()
```

[Разбор связанной реализации](symbols-0915.md#sym-914589)

<a id="sym-914658"></a>

## FViewportWidgetOverlay_PostProcessBase::~FViewportWidgetOverlay_PostProcessBase

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 92 · prototype

```
UE_API FViewportWidgetOverlay_PostProcessBase::~FViewportWidgetOverlay_PostProcessBase()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-914659"></a>

## FViewportWidgetOverlay_PostProcessBase::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 95 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcessBase::Hide(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914590)

Комментарий исходника

```
Deinits this output type
```

<a id="sym-914660"></a>

## FViewportWidgetOverlay_PostProcessBase::GetSlateWindow

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 97 · prototype

```
UE_API TSharedPtr<SVirtualWindow> FViewportWidgetOverlay_PostProcessBase::GetSlateWindow() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914591)

<a id="sym-914661"></a>

## FViewportWidgetOverlay_PostProcessBase::CreateRenderer

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 101 · prototype

```
UE_API bool FViewportWidgetOverlay_PostProcessBase::CreateRenderer(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

[Разбор связанной реализации](symbols-0915.md#sym-914592)

<a id="sym-914662"></a>

## FViewportWidgetOverlay_PostProcessBase::ReleaseRenderer

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 102 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcessBase::ReleaseRenderer()
```

[Разбор связанной реализации](symbols-0915.md#sym-914593)

<a id="sym-914663"></a>

## FViewportWidgetOverlay_PostProcessBase::TickRenderer

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 103 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcessBase::TickRenderer(UWorld * World,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0915.md#sym-914594)

<a id="sym-914664"></a>

## FViewportWidgetOverlay_PostProcessBase::OnRenderTargetInited

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 122 · function

```
bool FViewportWidgetOverlay_PostProcessBase::OnRenderTargetInited()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-914665"></a>

## FViewportWidgetOverlay_PostProcessBase::CalculateWidgetDrawSize

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 125 · prototype

```
FIntPoint FViewportWidgetOverlay_PostProcessBase::CalculateWidgetDrawSize(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914595)

Комментарий исходника

```
Determines widget size depending on the viewport type (PIE / Game)
```

<a id="sym-914666"></a>

## FViewportWidgetOverlay_PostProcessBase::IsTextureSizeValid

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 126 · prototype

```
bool FViewportWidgetOverlay_PostProcessBase::IsTextureSizeValid(FIntPoint Size) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914596)

<a id="sym-914667"></a>

## FViewportWidgetOverlay_PostProcessBase::RegisterHitTesterWithViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 129 · prototype

```
void FViewportWidgetOverlay_PostProcessBase::RegisterHitTesterWithViewport(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914597)

Комментарий исходника

```
Starts detecting input to viewport and relays it to the user widget.
```

<a id="sym-914668"></a>

## FViewportWidgetOverlay_PostProcessBase::UnRegisterHitTesterWithViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 130 · prototype

```
void FViewportWidgetOverlay_PostProcessBase::UnRegisterHitTesterWithViewport()
```

[Разбор связанной реализации](symbols-0915.md#sym-914598)

<a id="sym-914669"></a>

## FViewportWidgetOverlay_PostProcessBase::GetViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 132 · prototype

```
TSharedPtr<SViewport> FViewportWidgetOverlay_PostProcessBase::GetViewport(UWorld * World) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914599)

Комментарий исходника

```
Gets the viewport to register the hit tester with.
```

<a id="sym-914670"></a>

## FViewportWidgetOverlay_PostProcessBase::GetDPIScaleForPostProcessHitTester

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessBase.h, строка 134 · prototype

```
float FViewportWidgetOverlay_PostProcessBase::GetDPIScaleForPostProcessHitTester(TWeakObjectPtr<UWorld> World) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914600)

Комментарий исходника

```
Determines the DPI to apply for clicks depending on the type of viewport (PIE / Game).
```

<a id="sym-914671"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessWithSVE.h, строка 23 · prototype

```
UE_API bool FViewportWidgetOverlay_PostProcessWithSVE::Display(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

[Разбор связанной реализации](symbols-0915.md#sym-914601)

<a id="sym-914672"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessWithSVE.h, строка 24 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcessWithSVE::Hide(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914602)

<a id="sym-914673"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::Tick

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessWithSVE.h, строка 25 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcessWithSVE::Tick(UWorld * World,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0915.md#sym-914603)

<a id="sym-914674"></a>

## FViewportWidgetOverlay_PostProcessWithSVE::RegisterIsActiveFunctor

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/Misc/ViewportWidgetOverlay_PostProcessWithSVE.h, строка 34 · prototype

```
UE_API void FViewportWidgetOverlay_PostProcessWithSVE::RegisterIsActiveFunctor(FSceneViewExtensionIsActiveFunctor IsActiveFunctor)
```

[Разбор связанной реализации](symbols-0915.md#sym-914604)

Комментарий исходника

```
Registers a functor that will determine whether the SVE will be applied for a given frame.
The IsActive functor should only ever return false. If it is fine to render, it should return an empty optional.

Functors may be registered before or after the widget is displayed that is before Display(...) is called.
All functors are not retained when Hide(...) is called: they are removed
```

<a id="sym-914675"></a>

## FViewportWidgetOverlay_Viewport::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 53 · prototype

```
bool FViewportWidgetOverlay_Viewport::Display(UWorld * World,UUserWidget * Widget,TAttribute<float> InDPIScale)
```

[Разбор связанной реализации](symbols-0915.md#sym-914612)

<a id="sym-914676"></a>

## FViewportWidgetOverlay_Viewport::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 54 · prototype

```
void FViewportWidgetOverlay_Viewport::Hide(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914613)

<a id="sym-914677"></a>

## UViewportWidgetOverlay::UViewportWidgetOverlay

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 84 · prototype

```
UE_API UViewportWidgetOverlay::UViewportWidgetOverlay(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0915.md#sym-914614)

<a id="sym-914678"></a>

## UViewportWidgetOverlay::BeginDestroy

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 87 · prototype

```
UE_API void UViewportWidgetOverlay::BeginDestroy()
```

[Разбор связанной реализации](symbols-0915.md#sym-914615)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-914679"></a>

## UViewportWidgetOverlay::PostEditChangeProperty

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 89 · prototype

```
UE_API void UViewportWidgetOverlay::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0915.md#sym-914636)

<a id="sym-914680"></a>

## UViewportWidgetOverlay::Display

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 93 · prototype

```
UE_API bool UViewportWidgetOverlay::Display(UWorld * World)
```

[Разбор связанной реализации](symbols-0915.md#sym-914622)

<a id="sym-914681"></a>

## UViewportWidgetOverlay::Hide

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 94 · prototype

```
UE_API void UViewportWidgetOverlay::Hide()
```

[Разбор связанной реализации](symbols-0915.md#sym-914624)

<a id="sym-914682"></a>

## UViewportWidgetOverlay::Tick

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 95 · prototype

```
UE_API void UViewportWidgetOverlay::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0915.md#sym-914625)

<a id="sym-914683"></a>

## UViewportWidgetOverlay::SetDisplayTypes

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 98 · prototype

```
UE_API void UViewportWidgetOverlay::SetDisplayTypes(EViewportWidgetOverlay_DisplayType InEditorDisplayType,EViewportWidgetOverlay_DisplayType InGameDisplayType,EViewportWidgetOverlay_DisplayType InPIEDisplayType)
```

[Разбор связанной реализации](symbols-0915.md#sym-914626)

Комментарий исходника

```
Sets the way the widget is supposed to be displayed
```

<a id="sym-914684"></a>

## UViewportWidgetOverlay::SetCustomPostProcessSettingsSource

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 106 · prototype

```
UE_API void UViewportWidgetOverlay::SetCustomPostProcessSettingsSource(TWeakObjectPtr<UObject> InCustomPostProcessSettingsSource)
```

[Разбор связанной реализации](symbols-0915.md#sym-914627)

Комментарий исходника

```
If using EVPWidgetDisplayType::PostProcessWithBlendMaterial, you can specify a custom post process settings that should be modified.
By default, a new post process component is added to AWorldSettings.

@param InCustomPostProcessSettingsSource An object containing a FPostProcessSettings UPROPERTY()
```

<a id="sym-914685"></a>

## UViewportWidgetOverlay::ShouldDisplay

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 108 · prototype

```
UE_API bool UViewportWidgetOverlay::ShouldDisplay(UWorld * World) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914616)

<a id="sym-914686"></a>

## UViewportWidgetOverlay::GetDisplayType

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 109 · prototype

```
UE_API EViewportWidgetOverlay_DisplayType UViewportWidgetOverlay::GetDisplayType(UWorld * World) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914617)

<a id="sym-914687"></a>

## UViewportWidgetOverlay::IsDisplayed

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 110 · prototype

```
UE_API bool UViewportWidgetOverlay::IsDisplayed() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914618)

<a id="sym-914688"></a>

## UViewportWidgetOverlay::GetWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 113 · function

```
UUserWidget * UViewportWidgetOverlay::GetWidget() const
```

AST · строки 113–113

```
113 Возвращает Widget
```

<a id="sym-914689"></a>

## UViewportWidgetOverlay::GetWidgetClass

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 116 · function

```
TSubclassOf<UUserWidget> UViewportWidgetOverlay::GetWidgetClass() const
```

AST · строки 116–116

```
116 Возвращает WidgetClass
```

<a id="sym-914690"></a>

## UViewportWidgetOverlay::SetWidgetClass

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 118 · prototype

```
UE_API void UViewportWidgetOverlay::SetWidgetClass(TSubclassOf<UUserWidget> InWidgetClass)
```

[Разбор связанной реализации](symbols-0915.md#sym-914619)

Комментарий исходника

```
Sets the widget class to be displayed. This must be called while not widget is being displayed - the class will not be updated while IsDisplayed().
```

<a id="sym-914691"></a>

## UViewportWidgetOverlay::DoesDisplayTypeUsePostProcessSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 120 · function

```
bool UViewportWidgetOverlay::DoesDisplayTypeUsePostProcessSettings(EViewportWidgetOverlay_DisplayType Type)
```

AST · строки 120–120

```
120 Возвращает Type == EViewportWidgetOverlay_DisplayType::PostProcessSceneViewExtension || Type == EViewportWidgetOverlay_DisplayType::PostProcessWithBlendMaterial
```

<a id="sym-914692"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 122 · prototype

```
UE_API FViewportWidgetOverlay_PostProcessBase * UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor(EViewportWidgetOverlay_DisplayType Type)
```

[Разбор связанной реализации](symbols-0915.md#sym-914620)

Комментарий исходника

```
Returns the base post process settings for the given type if DoesDisplayTypeUsePostProcessSettings(Type) returns true.
```

<a id="sym-914693"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeWithBlendMaterialSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 123 · function

```
FViewportWidgetOverlay_PostProcess & UViewportWidgetOverlay::GetPostProcessDisplayTypeWithBlendMaterialSettings()
```

Границы Ctags · строки 123–123

```
123 Возвращает PostProcessDisplayTypeWithBlendMaterial
```

<a id="sym-914694"></a>

## UViewportWidgetOverlay::GetComposureDisplayTypeSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 126 · function

```
FViewportWidgetOverlay_PostProcess & UViewportWidgetOverlay::GetComposureDisplayTypeSettings()
```

Границы Ctags · строки 126–126

```
126 Возвращает PostProcessDisplayTypeWithBlendMaterial
```

<a id="sym-914695"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeWithSceneViewExtensionsSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 128 · function

```
FViewportWidgetOverlay_PostProcessWithSVE & UViewportWidgetOverlay::GetPostProcessDisplayTypeWithSceneViewExtensionsSettings()
```

Границы Ctags · строки 128–128

```
128 Возвращает PostProcessWithSceneViewExtensions
```

<a id="sym-914696"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 130 · prototype

```
UE_API const FViewportWidgetOverlay_PostProcessBase * UViewportWidgetOverlay::GetPostProcessDisplayTypeSettingsFor(EViewportWidgetOverlay_DisplayType Type) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914621)

Комментарий исходника

```
Returns the base post process settings for the given type if DoesDisplayTypeUsePostProcessSettings(Type) returns true.
```

<a id="sym-914697"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeWithBlendMaterialSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 131 · function

```
const FViewportWidgetOverlay_PostProcess & UViewportWidgetOverlay::GetPostProcessDisplayTypeWithBlendMaterialSettings() const
```

Границы Ctags · строки 131–131

```
131 Возвращает PostProcessDisplayTypeWithBlendMaterial
```

<a id="sym-914698"></a>

## UViewportWidgetOverlay::GetComposureDisplayTypeSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 134 · function

```
const FViewportWidgetOverlay_PostProcess & UViewportWidgetOverlay::GetComposureDisplayTypeSettings() const
```

Границы Ctags · строки 134–134

```
134 Возвращает PostProcessDisplayTypeWithBlendMaterial
```

<a id="sym-914699"></a>

## UViewportWidgetOverlay::GetPostProcessDisplayTypeWithSceneViewExtensionsSettings

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 135 · function

```
const FViewportWidgetOverlay_PostProcessWithSVE & UViewportWidgetOverlay::GetPostProcessDisplayTypeWithSceneViewExtensionsSettings() const
```

Границы Ctags · строки 135–135

```
135 Возвращает PostProcessWithSceneViewExtensions
```

<a id="sym-914700"></a>

## UViewportWidgetOverlay::SetEditorTargetViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 144 · prototype

```
UE_API void UViewportWidgetOverlay::SetEditorTargetViewport(TWeakPtr<FSceneViewport> InTargetViewport)
```

[Разбор связанной реализации](symbols-0915.md#sym-914628)

Комментарий исходника

```
Sets the TargetViewport to use on both the Viewport and the PostProcess class.

Overrides the viewport to use for displaying.
Defaults to GetFirstActiveLevelViewport().
```

<a id="sym-914701"></a>

## UViewportWidgetOverlay::ResetEditorTargetViewport

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 146 · prototype

```
UE_API void UViewportWidgetOverlay::ResetEditorTargetViewport()
```

[Разбор связанной реализации](symbols-0915.md#sym-914629)

Комментарий исходника

```
Resets the TargetViewport
```

<a id="sym-914702"></a>

## UViewportWidgetOverlay::InitWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 179 · prototype

```
bool UViewportWidgetOverlay::InitWidget()
```

[Разбор связанной реализации](symbols-0915.md#sym-914630)

<a id="sym-914703"></a>

## UViewportWidgetOverlay::ReleaseWidget

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 180 · prototype

```
void UViewportWidgetOverlay::ReleaseWidget()
```

[Разбор связанной реализации](symbols-0915.md#sym-914631)

<a id="sym-914704"></a>

## UViewportWidgetOverlay::FindSceneViewportSize

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 182 · prototype

```
FVector2D UViewportWidgetOverlay::FindSceneViewportSize()
```

[Разбор связанной реализации](symbols-0915.md#sym-914634)

<a id="sym-914705"></a>

## UViewportWidgetOverlay::GetViewportDPIScale

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 183 · prototype

```
float UViewportWidgetOverlay::GetViewportDPIScale()
```

[Разбор связанной реализации](symbols-0915.md#sym-914635)

<a id="sym-914706"></a>

## UViewportWidgetOverlay::OnLevelRemovedFromWorld

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 210 · prototype

```
void UViewportWidgetOverlay::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0915.md#sym-914632)

<a id="sym-914707"></a>

## UViewportWidgetOverlay::OnWorldCleanup

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/Public/ViewportWidgetOverlay.h, строка 211 · prototype

```
void UViewportWidgetOverlay::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0915.md#sym-914633)

<a id="sym-914708"></a>

## UBaseModifierGroup::PostInitProperties

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/BaseModifierGroup.cpp, строка 7 · function

```
void UBaseModifierGroup::PostInitProperties()
```

AST · строки 7–11

```
9 Записывает в NodeName значение FName(*FGuid::NewGuid().ToString())
10 Вызывает UObject::PostInitProperties()
```

<a id="sym-914709"></a>

## UE::VCamExtensions::HierarchyUtils::ForEachGroup

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/HierarchyUtils.h, строка 24 · function

```
void UE::VCamExtensions::HierarchyUtils::ForEachGroup(TNodeType & RootNode,TProcessRelationShipFunc ProcessRelationShipCallback,TGetChildrenFunc GetChildrenFunc)
```

AST · строки 24–49

```
26 Объявляет — TQueue<TPair<TNodeType*, TNodeType*>> Queue;
27 Вызывает Queue.Enqueue({ &RootNode, nullptr })
29 Объявляет — TPair<TNodeType*, TNodeType*> Current;
30 Цикл с условием — while (Queue.Dequeue(Current))
32   Объявляет — TNodeType* CurrentNode = Current.Key;
33   Объявляет — TNodeType* Parent = Current.Value;
35   Объявляет — const HierarchyUtils::EBreakBehavior BreakBehavior = ProcessRelationShipCallback(*CurrentNode, Parent);
36   Если (BreakBehavior == EBreakBehavior::Break)
38     Завершает вызов без значения
41   Перебор — for (TNodeType* Child : GetChildrenFunc(*CurrentNode))
43     Если (Child)
45       Вызывает Queue.Enqueue({ Child, CurrentNode })
```

<a id="sym-914710"></a>

## UModifierHierarchyAsset::GetRootNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyAsset.cpp, строка 7 · function

```
FName UModifierHierarchyAsset::GetRootNode() const
```

AST · строки 7–10

```
9 Возвращает Rules ? Rules->GetRootNode() : NAME_None
```

<a id="sym-914711"></a>

## UModifierHierarchyAsset::GetParentNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyAsset.cpp, строка 12 · function

```
bool UModifierHierarchyAsset::GetParentNode(FName ChildNode,FName & ParentNode) const
```

AST · строки 12–15

```
14 Возвращает Rules && Rules->GetParentNode(ChildNode, ParentNode)
```

<a id="sym-914712"></a>

## UModifierHierarchyAsset::GetChildNodes

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyAsset.cpp, строка 17 · function

```
TSet<FName> UModifierHierarchyAsset::GetChildNodes(FName ParentGroup) const
```

AST · строки 17–20

```
19 Возвращает Rules ? Rules->GetChildNodes(ParentGroup) : TSet<FName>{}
```

<a id="sym-914713"></a>

## UModifierHierarchyAsset::GetModifierInNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyAsset.cpp, строка 22 · function

```
UVCamModifier * UModifierHierarchyAsset::GetModifierInNode(UVCamComponent * Component,FName GroupName) const
```

AST · строки 22–25

```
24 Возвращает Rules ? Rules->GetModifierInNode(Component, GroupName) : nullptr
```

<a id="sym-914714"></a>

## UModifierHierarchyAsset::GetConnectionPointTargetForNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyAsset.cpp, строка 27 · function

```
bool UModifierHierarchyAsset::GetConnectionPointTargetForNode(FName GroupName,UVCamComponent * Component,FVCamModifierConnectionBinding & Connection) const
```

AST · строки 27–34

```
29 Если (Rules)
31   Возвращает Rules->GetConnectionPointTargetForNode(GroupName, Component, Connection)
33 Возвращает false
```

<a id="sym-914715"></a>

## UModifierHierarchyAsset::GetGroupsContainingModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyAsset.cpp, строка 36 · function

```
TSet<FName> UModifierHierarchyAsset::GetGroupsContainingModifier(UVCamModifier * Modifier) const
```

AST · строки 36–43

```
38 Если (Rules)
40   Возвращает Rules->GetNodesContainingModifier(Modifier)
42 Возвращает {}
```

<a id="sym-914716"></a>

## UModifierHierarchyRules::GetRootNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyRules.cpp, строка 5 · function

```
FName UModifierHierarchyRules::GetRootNode_Implementation() const
```

AST · строки 5–9

```
7 Вызывает unimplemented()
8 Возвращает {}
```

<a id="sym-914717"></a>

## UModifierHierarchyRules::GetParentNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyRules.cpp, строка 11 · function

```
bool UModifierHierarchyRules::GetParentNode_Implementation(FName ChildNode,FName & ParentNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 11–14

```
13 Возвращает false
```

<a id="sym-914718"></a>

## UModifierHierarchyRules::GetChildNodes_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyRules.cpp, строка 16 · function

```
TSet<FName> UModifierHierarchyRules::GetChildNodes_Implementation(FName Node) const
```

AST · строки 16–20

```
18 Вызывает unimplemented()
19 Возвращает {}
```

<a id="sym-914719"></a>

## UModifierHierarchyRules::GetModifierInNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyRules.cpp, строка 22 · function

```
UVCamModifier * UModifierHierarchyRules::GetModifierInNode_Implementation(UVCamComponent * Component,FName NodeName) const
```

AST · строки 22–26

```
24 Вызывает unimplemented()
25 Возвращает {}
```

<a id="sym-914720"></a>

## UModifierHierarchyRules::GetConnectionPointTargetForNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyRules.cpp, строка 28 · function

```
bool UModifierHierarchyRules::GetConnectionPointTargetForNode_Implementation(FName GroupName,UVCamComponent * Component,FVCamModifierConnectionBinding & Connection) const
```

AST · строки 28–32

```
30 Вызывает unimplemented()
31 Возвращает false
```

<a id="sym-914721"></a>

## UModifierHierarchyRules::GetNodesContainingModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/ModifierHierarchyRules.cpp, строка 34 · function

```
TSet<FName> UModifierHierarchyRules::GetNodesContainingModifier_Implementation(UVCamModifier * Modifier) const
```

AST · строки 34–38

```
36 Вызывает unimplemented()
37 Возвращает {}
```

<a id="sym-914722"></a>

## UTargetModifierPerNodeHierarchyRules::UTargetModifierPerNodeHierarchyRules

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 9 · function

```
UTargetModifierPerNodeHierarchyRules::UTargetModifierPerNodeHierarchyRules()
```

AST · строки 9–12

```
11 Записывает в Root значение CreateDefaultSubobject<USingleModifierPerNodeWithTargetSettings>(TEXT("Root"))
```

<a id="sym-914723"></a>

## UTargetModifierPerNodeHierarchyRules::GetRootNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 14 · function

```
FName UTargetModifierPerNodeHierarchyRules::GetRootNode_Implementation() const
```

AST · строки 14–17

```
16 Возвращает ensure(Root) ? Root->NodeName : NAME_None
```

<a id="sym-914724"></a>

## UTargetModifierPerNodeHierarchyRules::GetParentNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 19 · function

```
bool UTargetModifierPerNodeHierarchyRules::GetParentNode_Implementation(FName ChildGroup,FName & ParentGroup) const
```

AST · строки 19–33

```
21 Объявляет — bool bFound = false;
22 Вызывает ForEachGroup([ChildGroup, &ParentGroup, &bFound](USingleModifierPerNodeWithTargetSettings& Group, USingleModifierPerNodeWithTargetSettings* Parent) { if (Group.NodeName == ChildGroup) { ParentGroup = Parent->NodeName; bFound = true; return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
32 Возвращает bFound
```

<a id="sym-914725"></a>

## UTargetModifierPerNodeHierarchyRules::GetParentNode_Implementation::__anonc832f9960102

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 23 · function

```
UTargetModifierPerNodeHierarchyRules::GetParentNode_Implementation::__anonc832f9960102(USingleModifierPerNodeWithTargetSettings& Group, USingleModifierPerNodeWithTargetSettings* Parent)
```

Лямбда AST · строки 23–31

```
22 Захват лямбды — [ChildGroup, &ParentGroup, &bFound]
24 Если (Group.NodeName == ChildGroup)
26   Записывает в ParentGroup значение Parent->NodeName
27   Записывает в bFound значение true
28   Возвращает EBreakBehavior::Break
30 Возвращает EBreakBehavior::Continue
```

<a id="sym-914726"></a>

## UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 35 · function

```
TSet<FName> UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation(FName ParentGroup) const
```

AST · строки 35–44

```
37 Если (const USingleModifierPerNodeWithTargetSettings* Group = FindNodeByName(ParentGroup))
39   Объявляет — TSet<FName> Result;
40   Вызывает Algo::TransformIf(Group->ChildElements, Result, [](const TObjectPtr<USingleModifierPerNodeWithTargetSettings>& Child){ return Child != nullptr; }, [](const TObjectPtr<USingleModifierPerNodeWithTargetSettings>& Child){ return Child->NodeName; })
41   Возвращает Result
43 Возвращает {}
```

<a id="sym-914727"></a>

## UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation::__anonc832f9960202

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 40 · function

```
UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation::__anonc832f9960202(const TObjectPtr<USingleModifierPerNodeWithTargetSettings>& Child)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-914727)

<a id="sym-914728"></a>

## UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation::__anonc832f9960302

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 40 · function

```
UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation::__anonc832f9960302(const TObjectPtr<USingleModifierPerNodeWithTargetSettings>& Child)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-914728)

<a id="sym-914729"></a>

## UTargetModifierPerNodeHierarchyRules::GetModifierInNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 46 · function

```
UVCamModifier * UTargetModifierPerNodeHierarchyRules::GetModifierInNode_Implementation(UVCamComponent * Component,FName GroupName) const
```

AST · строки 46–55

```
48 Если (const USingleModifierPerNodeWithTargetSettings* Group = FindNodeByName(GroupName))
50   Объявляет — UVCamModifier* Modifier = Component->GetModifierByName(Group->TargetSettings.TargetModifierName);
51   Возвращает Modifier
54 Возвращает {}
```

<a id="sym-914730"></a>

## UTargetModifierPerNodeHierarchyRules::GetConnectionPointTargetForNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 57 · function

```
bool UTargetModifierPerNodeHierarchyRules::GetConnectionPointTargetForNode_Implementation(FName GroupName,UVCamComponent * Component,FVCamModifierConnectionBinding & Connections) const
```

AST · строки 57–74

```
59 Объявляет — USingleModifierPerNodeWithTargetSettings* GroupNode = FindNodeByName(GroupName);
60 Если (!GroupNode)
62   Возвращает false
65 Объявляет — const FVCamConnectionTargetSettings& TargetSettings = GroupNode->TargetSettings;
66 Объявляет — UVCamModifier* Modifier = Component->GetModifierByName(TargetSettings.TargetModifierName);
67 Если (!Modifier)
69   Возвращает false
72 Записывает в Connections значение { Modifier, TargetSettings.TargetConnectionPoint }
73 Возвращает true
```

<a id="sym-914731"></a>

## UTargetModifierPerNodeHierarchyRules::GetNodesContainingModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 76 · function

```
TSet<FName> UTargetModifierPerNodeHierarchyRules::GetNodesContainingModifier_Implementation(UVCamModifier * Modifier) const
```

AST · строки 76–81

```
78 Объявляет — TSet<FName> Groups;
79 Вызывает Algo::Transform(GetNodeForModifier(Modifier), Groups, [](USingleModifierPerNodeWithTargetSettings* Node){ return Node->NodeName; })
80 Возвращает Groups
```

<a id="sym-914732"></a>

## UTargetModifierPerNodeHierarchyRules::GetNodesContainingModifier_Implementation::__anonc832f9960402

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 79 · function

```
UTargetModifierPerNodeHierarchyRules::GetNodesContainingModifier_Implementation::__anonc832f9960402(USingleModifierPerNodeWithTargetSettings* Node)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает Node->NodeName
```

<a id="sym-914733"></a>

## UTargetModifierPerNodeHierarchyRules::GetNodeForModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 83 · function

```
TSet<USingleModifierPerNodeWithTargetSettings * > UTargetModifierPerNodeHierarchyRules::GetNodeForModifier(UVCamModifier * Modifier) const
```

AST · строки 83–100

```
85 Если (!Modifier)
87   Возвращает {}
90 Объявляет — TSet<USingleModifierPerNodeWithTargetSettings*> FoundGroups;
91 Вызывает ForEachGroup([&FoundGroups, SearchName = Modifier->GetStackEntryName()](USingleModifierPerNodeWithTargetSettings& CurrentGroup, USingleModifierPerNodeWithTargetSettings* Parent) { if (CurrentGroup.TargetSettings.TargetModifierName == SearchName) { FoundGroups.Add(&CurrentGroup); } return EBreakBehavior::Continue; })
99 Возвращает FoundGroups
```

<a id="sym-914734"></a>

## UTargetModifierPerNodeHierarchyRules::GetNodeForModifier::__anonc832f9960502

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 92 · function

```
UTargetModifierPerNodeHierarchyRules::GetNodeForModifier::__anonc832f9960502(USingleModifierPerNodeWithTargetSettings& CurrentGroup, USingleModifierPerNodeWithTargetSettings* Parent)
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [&FoundGroups, SearchName = Modifier->GetStackEntryName()]
93 Если (CurrentGroup.TargetSettings.TargetModifierName == SearchName)
95   Вызывает FoundGroups.Add(&CurrentGroup)
97 Возвращает EBreakBehavior::Continue
```

<a id="sym-914735"></a>

## UTargetModifierPerNodeHierarchyRules::FindNodeByName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 102 · function

```
USingleModifierPerNodeWithTargetSettings * UTargetModifierPerNodeHierarchyRules::FindNodeByName(FName GroupName) const
```

AST · строки 102–116

```
104 Объявляет — USingleModifierPerNodeWithTargetSettings* FoundGroup = nullptr;
105 Вызывает ForEachGroup([GroupName, &FoundGroup](USingleModifierPerNodeWithTargetSettings& Group, USingleModifierPerNodeWithTargetSettings* Parent) { if (Group.NodeName == GroupName) { FoundGroup = &Group; return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
114 Вызывает UE_CLOGF(FoundGroup == nullptr, LogVCamExtensions, Warning, "GroupName %ls not found (%ls)", *GroupName.ToString(), *GetPathName())
115 Возвращает FoundGroup
```

<a id="sym-914736"></a>

## UTargetModifierPerNodeHierarchyRules::FindNodeByName::__anonc832f9960602

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 106 · function

```
UTargetModifierPerNodeHierarchyRules::FindNodeByName::__anonc832f9960602(USingleModifierPerNodeWithTargetSettings& Group, USingleModifierPerNodeWithTargetSettings* Parent)
```

Лямбда AST · строки 106–113

```
105 Захват лямбды — [GroupName, &FoundGroup]
107 Если (Group.NodeName == GroupName)
109   Записывает в FoundGroup значение &Group
110   Возвращает EBreakBehavior::Break
112 Возвращает EBreakBehavior::Continue
```

<a id="sym-914737"></a>

## UTargetModifierPerNodeHierarchyRules::ForEachGroup

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 118 · function

```
void UTargetModifierPerNodeHierarchyRules::ForEachGroup(TFunctionRef<EBreakBehavior (USingleModifierPerNodeWithTargetSettings & CurrentGroup,USingleModifierPerNodeWithTargetSettings * Parent)> Callback) const
```

AST · строки 118–134

```
120 Если (!ensure(Root))
122   Завершает вызов без значения
125 Объявляет — using namespace UE::VCamExtensions;
126 Вызывает HierarchyUtils::ForEachGroup( *Root, [Callback](USingleModifierPerNodeWithTargetSettings& CurrentGroup, USingleModifierPerNodeWithTargetSettings* Parent) { return Callback(CurrentGroup, Parent) == EBreakBehavior::Continue ? HierarchyUtils::EBreakBehavior::Continue : HierarchyUtils::EBreakBehavior::Break; }, [](USingleModifierPerNodeWithTargetSettings& CurrentGroup){ return CurrentGroup.ChildElements; } )
```

<a id="sym-914738"></a>

## UTargetModifierPerNodeHierarchyRules::ForEachGroup::__anonc832f9960702

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 129 · function

```
UTargetModifierPerNodeHierarchyRules::ForEachGroup::__anonc832f9960702(USingleModifierPerNodeWithTargetSettings& CurrentGroup, USingleModifierPerNodeWithTargetSettings* Parent)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [Callback]
130 Возвращает Callback(CurrentGroup, Parent) == EBreakBehavior::Continue ? HierarchyUtils::EBreakBehavior::Continue : HierarchyUtils::EBreakBehavior::Break
```

<a id="sym-914739"></a>

## UTargetModifierPerNodeHierarchyRules::ForEachGroup::__anonc832f9960802

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Hierarchies/TargetModifierPerNodeHierarchyRules.cpp, строка 132 · function

```
UTargetModifierPerNodeHierarchyRules::ForEachGroup::__anonc832f9960802(USingleModifierPerNodeWithTargetSettings& CurrentGroup)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — []
132 Возвращает CurrentGroup.ChildElements
```

<a id="sym-914740"></a>

## UE::VCamExtensions::Private::AccumulateMetaDataRecursively

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 10 · function

```
TArray<UWidgetStyleData * > UE::VCamExtensions::Private::AccumulateMetaDataRecursively(const TMap<TSubclassOf<UVCamModifier>,FPerModifierClassWidgetSytleData> & Config,UVCamModifier * Modifier,TFunctionRef<const FWidgetStyleDataConfig * (const FPerModifierClassWidgetSytleData & ClassConfig)> RetrieveConfig)
```

AST · строки 10–42

```
15 Объявляет — TArray<UWidgetStyleData*> Result;
16 Если (!Modifier)
18   Возвращает Result
21 Цикл — for (UClass* ModifierClass = Modifier->GetClass(); ModifierClass != UVCamModifier::StaticClass()->GetSuperClass(); ModifierClass = ModifierClass->GetSuperClass())
23   Объявляет — const FPerModifierClassWidgetSytleData* ClassConfig = Config.Find(ModifierClass);
24   Если (!ClassConfig)
26     Переходит к следующей итерации — continue;
29   Объявляет — const FWidgetStyleDataConfig* MetaDataConfig = RetrieveConfig(*ClassConfig);
30   Если (!MetaDataConfig)
32     Переходит к следующей итерации — continue;
35   Вызывает Algo::ForEach(MetaDataConfig->ModifierMetaData, [&Result](const TObjectPtr<UWidgetStyleData>& MetaData) { Result.Add(MetaData); })
36   Если (!MetaDataConfig->bInherit)
38     Выходит из ближайшего цикла или switch — break;
41 Возвращает Result
```

<a id="sym-914741"></a>

## UE::VCamExtensions::Private::AccumulateMetaDataRecursively::__anonf2f7a6520102

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 35 · function

```
UE::VCamExtensions::Private::AccumulateMetaDataRecursively::__anonf2f7a6520102(const TObjectPtr<UWidgetStyleData>& MetaData)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [&Result]
35 Вызывает Result.Add(MetaData)
```

<a id="sym-914742"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 46 · function

```
TArray<UWidgetStyleData * > UClassBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation(UVCamModifier * Modifier) const
```

AST · строки 46–55

```
48 Возвращает UE::VCamExtensions::Private::AccumulateMetaDataRecursively( Config, Modifier, [](const FPerModifierClassWidgetSytleData& ClassConfig) { return &ClassConfig.ModifierStyles; })
```

<a id="sym-914743"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation::__anonf2f7a6520202

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 52 · function

```
UClassBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation::__anonf2f7a6520202(const FPerModifierClassWidgetSytleData& ClassConfig)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает &ClassConfig.ModifierStyles
```

<a id="sym-914744"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 57 · function

```
TArray<UWidgetStyleData * > UClassBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation(UVCamModifier * Modifier,FName ConnectionPointId) const
```

AST · строки 57–66

```
59 Возвращает UE::VCamExtensions::Private::AccumulateMetaDataRecursively( Config, Modifier, [ConnectionPointId](const FPerModifierClassWidgetSytleData& ClassConfig) { return ClassConfig.ConnectionPointStyles.Find(ConnectionPointId); })
```

<a id="sym-914745"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation::__anonf2f7a6520302

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 63 · function

```
UClassBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation::__anonf2f7a6520302(const FPerModifierClassWidgetSytleData& ClassConfig)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [ConnectionPointId]
64 Возвращает ClassConfig.ConnectionPointStyles.Find(ConnectionPointId)
```

<a id="sym-914746"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForName_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ClassBasedWidgetStyleDefinitions.cpp, строка 68 · function

```
TArray<UWidgetStyleData * > UClassBasedWidgetStyleDefinitions::GetStylesForName_Implementation(FName Category) const
```

AST · строки 68–74

```
70 Объявляет — const FWidgetStyleDataArray* Result = CategoriesWithoutModifier.Find(Category);
71 Возвращает Result ? Result->Styles : TArray<UWidgetStyleData*>{}
```

<a id="sym-914747"></a>

## UE::VCamExtensions::Private::Filter

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 9 · function

```
UWidgetStyleData * UE::VCamExtensions::Private::Filter(const TArray<UWidgetStyleData * > & MetaDataArray,TSubclassOf<UWidgetStyleData> Class)
```

AST · строки 9–19

```
11 Перебор — for (UWidgetStyleData* MetaData : MetaDataArray)
13   Если (MetaData && MetaData->IsA(Class))
15     Возвращает MetaData
18 Возвращает nullptr
```

<a id="sym-914748"></a>

## UModifierBoundWidgetStyleDefinitions::GetStylesForModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 22 · function

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStyleDefinitions::GetStylesForModifier_Implementation(UVCamModifier * Modifier) const
```

AST · строки 22–26

```
24 Вызывает unimplemented()
25 Возвращает {}
```

<a id="sym-914749"></a>

## UModifierBoundWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 28 · function

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation(UVCamModifier * Modifier,FName ConnectionPoint) const
```

AST · строки 28–32

```
30 Вызывает unimplemented()
31 Возвращает {}
```

<a id="sym-914750"></a>

## UModifierBoundWidgetStyleDefinitions::GetStylesForName_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 34 · function

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStyleDefinitions::GetStylesForName_Implementation(FName Category) const
```

AST · строки 34–38

```
36 Вызывает unimplemented()
37 Возвращает {}
```

<a id="sym-914751"></a>

## UModifierBoundWidgetStyleDefinitions::GetStyleForModifierByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 40 · function

```
UWidgetStyleData * UModifierBoundWidgetStyleDefinitions::GetStyleForModifierByClass(UVCamModifier * Modifier,TSubclassOf<UWidgetStyleData> Class) const
```

AST · строки 40–46

```
42 Возвращает UE::VCamExtensions::Private::Filter( GetStylesForModifier(Modifier), Class )
```

<a id="sym-914752"></a>

## UModifierBoundWidgetStyleDefinitions::GetStyleForConnectionPointByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 48 · function

```
UWidgetStyleData * UModifierBoundWidgetStyleDefinitions::GetStyleForConnectionPointByClass(UVCamModifier * Modifier,FName ConnectionPoint,TSubclassOf<UWidgetStyleData> Class) const
```

AST · строки 48–54

```
50 Возвращает UE::VCamExtensions::Private::Filter( GetStylesForConnectionPoint(Modifier, ConnectionPoint), Class )
```

<a id="sym-914753"></a>

## UModifierBoundWidgetStyleDefinitions::GetStyleForNameByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStyleDefinitions.cpp, строка 56 · function

```
UWidgetStyleData * UModifierBoundWidgetStyleDefinitions::GetStyleForNameByClass(FName Category,TSubclassOf<UWidgetStyleData> Class) const
```

AST · строки 56–62

```
58 Возвращает UE::VCamExtensions::Private::Filter( GetStylesForName(Category), Class )
```

<a id="sym-914754"></a>

## UModifierBoundWidgetStylesAsset::GetStylesForModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStylesAsset.cpp, строка 8 · function

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStylesAsset::GetStylesForModifier(UVCamModifier * Modifier) const
```

AST · строки 8–11

```
10 Возвращает Rules ? Rules->GetStylesForModifier(Modifier) : TArray<UWidgetStyleData*>{}
```

<a id="sym-914755"></a>

## UModifierBoundWidgetStylesAsset::GetStylesForConnectionPoint

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStylesAsset.cpp, строка 13 · function

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStylesAsset::GetStylesForConnectionPoint(UVCamModifier * Modifier,FName ConnectionPoint) const
```

AST · строки 13–16

```
15 Возвращает Rules ? Rules->GetStylesForConnectionPoint(Modifier, ConnectionPoint) : TArray<UWidgetStyleData*>{}
```

<a id="sym-914756"></a>

## UModifierBoundWidgetStylesAsset::GetStylesForName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStylesAsset.cpp, строка 18 · function

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStylesAsset::GetStylesForName(FName Category) const
```

AST · строки 18–21

```
20 Возвращает Rules ? Rules->GetStylesForName(Category) : TArray<UWidgetStyleData*>{}
```

<a id="sym-914757"></a>

## UModifierBoundWidgetStylesAsset::GetStyleForModifierByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStylesAsset.cpp, строка 23 · function

```
UWidgetStyleData * UModifierBoundWidgetStylesAsset::GetStyleForModifierByClass(UVCamModifier * Modifier,TSubclassOf<UWidgetStyleData> Class) const
```

AST · строки 23–26

```
25 Возвращает Rules ? Rules->GetStyleForModifierByClass(Modifier, Class) : nullptr
```

<a id="sym-914758"></a>

## UModifierBoundWidgetStylesAsset::GetStyleForConnectionPointByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStylesAsset.cpp, строка 28 · function

```
UWidgetStyleData * UModifierBoundWidgetStylesAsset::GetStyleForConnectionPointByClass(UVCamModifier * Modifier,FName ConnectionPoint,TSubclassOf<UWidgetStyleData> Class) const
```

AST · строки 28–31

```
30 Возвращает Rules ? Rules->GetStyleForConnectionPointByClass(Modifier, ConnectionPoint, Class) : nullptr
```

<a id="sym-914759"></a>

## UModifierBoundWidgetStylesAsset::GetStyleForNameByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/ModifierBoundWidgetStylesAsset.cpp, строка 33 · function

```
UWidgetStyleData * UModifierBoundWidgetStylesAsset::GetStyleForNameByClass(FName Name,TSubclassOf<UWidgetStyleData> Class) const
```

AST · строки 33–36

```
35 Возвращает Rules ? Rules->GetStyleForNameByClass(Name, Class) : nullptr
```

<a id="sym-914760"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/TargetBasedWidgetStyleDefinitions.cpp, строка 7 · function

```
TArray<UWidgetStyleData * > UTargetBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation(UVCamModifier * Modifier) const
```

AST · строки 7–21

```
9 Если (!Modifier)
11   Возвращает {}
14 Если (const FTargettedModifierStyleConfig* Data = ModifierToStyle.Find(Modifier->GetStackEntryName()))
16   Объявляет — TArray<UWidgetStyleData*> Result;
17   Вызывает Algo::Transform(Data->ModifierStyles.Styles, Result, [](const TObjectPtr<UWidgetStyleData>& Data){ return Data; })
18   Возвращает Result
20 Возвращает {}
```

<a id="sym-914761"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation::__anon8c2941830102

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/TargetBasedWidgetStyleDefinitions.cpp, строка 17 · function

```
UTargetBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation::__anon8c2941830102(const TObjectPtr<UWidgetStyleData>& Data)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает Data
```

<a id="sym-914762"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/TargetBasedWidgetStyleDefinitions.cpp, строка 23 · function

```
TArray<UWidgetStyleData * > UTargetBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation(UVCamModifier * Modifier,FName ConnectionPointId) const
```

AST · строки 23–44

```
25 Если (!Modifier)
27   Возвращает {}
30 Объявляет — const FTargettedModifierStyleConfig* Data = ModifierToStyle.Find(Modifier->GetStackEntryName());
31 Если (!Data)
33   Возвращает {}
36 Если (const FWidgetStyleDataArray* Styles = Data->ConnectionPointStyles.Find(ConnectionPointId))
38   Объявляет — TArray<UWidgetStyleData*> Result;
39   Вызывает Algo::Transform(Styles->Styles, Result, [](const TObjectPtr<UWidgetStyleData>& Data){ return Data; })
40   Возвращает Result
43 Возвращает {}
```

<a id="sym-914763"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation::__anon8c2941830202

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/TargetBasedWidgetStyleDefinitions.cpp, строка 39 · function

```
UTargetBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation::__anon8c2941830202(const TObjectPtr<UWidgetStyleData>& Data)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает Data
```

<a id="sym-914764"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForName_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/TargetBasedWidgetStyleDefinitions.cpp, строка 46 · function

```
TArray<UWidgetStyleData * > UTargetBasedWidgetStyleDefinitions::GetStylesForName_Implementation(FName Category) const
```

AST · строки 46–55

```
48 Если (const FWidgetStyleDataArray* Data = CategoriesWithoutModifier.Find(Category))
50   Объявляет — TArray<UWidgetStyleData*> Result;
51   Вызывает Algo::Transform(Data->Styles, Result, [](const TObjectPtr<UWidgetStyleData>& Data){ return Data; })
52   Возвращает Result
54 Возвращает {}
```

<a id="sym-914765"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForName_Implementation::__anon8c2941830302

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/Styling/TargetBasedWidgetStyleDefinitions.cpp, строка 51 · function

```
UTargetBasedWidgetStyleDefinitions::GetStylesForName_Implementation::__anon8c2941830302(const TObjectPtr<UWidgetStyleData>& Data)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает Data
```

<a id="sym-914766"></a>

## UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamBaseActorWithPreset.cpp, строка 12 · function

```
bool UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform()
```

AST · строки 12–29

```
15 Объявляет — static bool bCache = []() { IPluginManager& PluginManager = IPluginManager::Get(); if (const TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(TEXT("VirtualCameraCore"))) { const FModuleDescriptor* PixelStreamingModule = Plugin->GetDescriptor().Modules.FindByPredicate([](const FModuleDescriptor& Module) { return Module.Name.IsEqual(TEXT("PixelStreamingVCam")); }); return PixelStreamingModule && PixelStreamingModule->IsLoadedInCurrentConfiguration(); } return false; }();
28 Возвращает bCache
```

<a id="sym-914767"></a>

## UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform::__anonaef3d67d0102

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamBaseActorWithPreset.cpp, строка 16 · function

```
UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform::__anonaef3d67d0102()
```

Лямбда AST · строки 16–27

```
15 Захват лямбды — []
17 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
18 Если (const TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(TEXT("VirtualCameraCore")))
20   Объявляет — const FModuleDescriptor* PixelStreamingModule = Plugin->GetDescriptor().Modules.FindByPredicate([](const FModuleDescriptor& Module) { return Module.Name.IsEqual(TEXT("PixelStreamingVCam")); });
24   Возвращает PixelStreamingModule && PixelStreamingModule->IsLoadedInCurrentConfiguration()
26 Возвращает false
```

<a id="sym-914768"></a>

## UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform::__anonaef3d67d0102::__anonaef3d67d0202

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamBaseActorWithPreset.cpp, строка 21 · function

```
UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform::__anonaef3d67d0102::__anonaef3d67d0202(const FModuleDescriptor& Module)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Возвращает Module.Name.IsEqual(TEXT("PixelStreamingVCam"))
```

<a id="sym-914769"></a>

## AVCamBaseActorWithPreset::PostActorCreated

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamBaseActorWithPreset.cpp, строка 32 · function

```
void AVCamBaseActorWithPreset::PostActorCreated()
```

AST · строки 32–57

```
34 Вызывает Super::PostActorCreated()
37 Если (HasAnyFlags(RF_Transient))
39   Завершает вызов без значения
43 Объявляет — TArray<UVCamOutputProviderBase*> PixelStreamingSessions;
44 Объявляет — TArray<UVCamOutputProviderBase*> RemoteSessions;
45 Вызывает GetVCamComponent()->GetOutputProvidersByClass(UVCamPixelStreamingSession::StaticClass(), PixelStreamingSessions)
46 Вызывает GetVCamComponent()->GetOutputProvidersByClass(UVCamOutputRemoteSession::StaticClass(), RemoteSessions)
48 Объявляет — const bool bEnablePixelStreaming = UE::VCamExtensions::Private::IsPixelStreamingEnabledPlatform();
49 Перебор — for (UVCamOutputProviderBase* PixelStreamer : PixelStreamingSessions)
51   Вызывает PixelStreamer->SetActive(bEnablePixelStreaming)
53 Перебор — for (UVCamOutputProviderBase* RemoteSession : RemoteSessions)
55   Вызывает RemoteSession->SetActive(!bEnablePixelStreaming)
```

<a id="sym-914770"></a>

## UE::VCamExtensions::Private::FVCamExtensionsModule::StartupModule

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamExtensions.cpp, строка 12 · function

```
void UE::VCamExtensions::Private::FVCamExtensionsModule::StartupModule()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-914771"></a>

## UE::VCamExtensions::Private::FVCamExtensionsModule::ShutdownModule

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamExtensions.cpp, строка 15 · function

```
void UE::VCamExtensions::Private::FVCamExtensionsModule::ShutdownModule()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-914772"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamExtensions.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(UE::VCamExtensions::Private::FVCamExtensionsModule,VCamExtensions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-914773"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamExtensionsLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogVCamExtensions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-914774"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Private/VCamExtensionsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamExtensions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-914775"></a>

## UBaseModifierGroup::PostInitProperties

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/BaseModifierGroup.h, строка 19 · prototype

```
void UBaseModifierGroup::PostInitProperties()
```

[Разбор связанной реализации](symbols-0915.md#sym-914708)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-914776"></a>

## UModifierHierarchyAsset::GetRootNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyAsset.h, строка 36 · prototype

```
FName UModifierHierarchyAsset::GetRootNode() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914710)

Комментарий исходника

```
Gets the root of the tree.
```

<a id="sym-914777"></a>

## UModifierHierarchyAsset::GetParentNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyAsset.h, строка 40 · prototype

```
bool UModifierHierarchyAsset::GetParentNode(FName ChildNode,FName & ParentNode) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914711)

Комментарий исходника

```
Gets the parent of this given group. Fails if called on the root node.
```

<a id="sym-914778"></a>

## UModifierHierarchyAsset::GetChildNodes

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyAsset.h, строка 44 · prototype

```
TSet<FName> UModifierHierarchyAsset::GetChildNodes(FName ParentGroup) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914712)

Комментарий исходника

```
Gets the child groups of the given group.
```

<a id="sym-914779"></a>

## UModifierHierarchyAsset::GetModifierInNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyAsset.h, строка 48 · prototype

```
UVCamModifier * UModifierHierarchyAsset::GetModifierInNode(UVCamComponent * Component,FName GroupName) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914713)

Комментарий исходника

```
Gets all the modifiers on the component that belong in the given group.
```

<a id="sym-914780"></a>

## UModifierHierarchyAsset::GetConnectionPointTargetForNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyAsset.h, строка 55 · prototype

```
bool UModifierHierarchyAsset::GetConnectionPointTargetForNode(FName GroupName,UVCamComponent * Component,FVCamModifierConnectionBinding & Connection) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914714)

Комментарий исходника

```
Gets the connection point the modifier is configured to be bound to.
This function is optional to implement; it is valid for it to always return false.
```

<a id="sym-914781"></a>

## UModifierHierarchyAsset::GetGroupsContainingModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyAsset.h, строка 59 · prototype

```
TSet<FName> UModifierHierarchyAsset::GetGroupsContainingModifier(UVCamModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914715)

Комментарий исходника

```
Utility function to get all groups which contain this modifier.
```

<a id="sym-914782"></a>

## UModifierHierarchyRules::GetRootNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyRules.h, строка 41 · prototype

```
FName UModifierHierarchyRules::GetRootNode() const
```

Явное объявление · строки 41–41

```
41 Событие UModifierHierarchyRules::GetRootNode допускает переопределение в Blueprint. Нативная точка реализации — GetRootNode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914716)

<a id="sym-914783"></a>

## UModifierHierarchyRules::GetParentNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyRules.h, строка 45 · prototype

```
bool UModifierHierarchyRules::GetParentNode(FName ChildNode,FName & ParentNode) const
```

Явное объявление · строки 45–45

```
45 Событие UModifierHierarchyRules::GetParentNode допускает переопределение в Blueprint. Нативная точка реализации — GetParentNode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914717)

<a id="sym-914784"></a>

## UModifierHierarchyRules::GetChildNodes

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyRules.h, строка 49 · prototype

```
TSet<FName> UModifierHierarchyRules::GetChildNodes(FName Node) const
```

Явное объявление · строки 49–49

```
49 Событие UModifierHierarchyRules::GetChildNodes допускает переопределение в Blueprint. Нативная точка реализации — GetChildNodes_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914718)

<a id="sym-914785"></a>

## UModifierHierarchyRules::GetModifierInNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyRules.h, строка 53 · prototype

```
UVCamModifier * UModifierHierarchyRules::GetModifierInNode(UVCamComponent * Component,FName NodeName) const
```

Явное объявление · строки 53–53

```
53 Событие UModifierHierarchyRules::GetModifierInNode допускает переопределение в Blueprint. Нативная точка реализации — GetModifierInNode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914719)

<a id="sym-914786"></a>

## UModifierHierarchyRules::GetConnectionPointTargetForNode

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyRules.h, строка 61 · prototype

```
bool UModifierHierarchyRules::GetConnectionPointTargetForNode(FName GroupName,UVCamComponent * Component,FVCamModifierConnectionBinding & Connection) const
```

Явное объявление · строки 61–61

```
61 Событие UModifierHierarchyRules::GetConnectionPointTargetForNode допускает переопределение в Blueprint. Нативная точка реализации — GetConnectionPointTargetForNode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914720)

<a id="sym-914787"></a>

## UModifierHierarchyRules::GetNodesContainingModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/ModifierHierarchyRules.h, строка 65 · prototype

```
TSet<FName> UModifierHierarchyRules::GetNodesContainingModifier(UVCamModifier * Modifier) const
```

Явное объявление · строки 65–65

```
65 Событие UModifierHierarchyRules::GetNodesContainingModifier допускает переопределение в Blueprint. Нативная точка реализации — GetNodesContainingModifier_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914721)

<a id="sym-914788"></a>

## UTargetModifierPerNodeHierarchyRules::UTargetModifierPerNodeHierarchyRules

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 33 · prototype

```
UTargetModifierPerNodeHierarchyRules::UTargetModifierPerNodeHierarchyRules()
```

[Разбор связанной реализации](symbols-0915.md#sym-914722)

<a id="sym-914789"></a>

## UTargetModifierPerNodeHierarchyRules::GetRootNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 36 · prototype

```
FName UTargetModifierPerNodeHierarchyRules::GetRootNode_Implementation() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914723)

Комментарий исходника

```
~ Begin UModifierHierarchyRules Interface
```

<a id="sym-914790"></a>

## UTargetModifierPerNodeHierarchyRules::GetParentNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 37 · prototype

```
bool UTargetModifierPerNodeHierarchyRules::GetParentNode_Implementation(FName ChildGroup,FName & ParentGroup) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914724)

<a id="sym-914791"></a>

## UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 38 · prototype

```
TSet<FName> UTargetModifierPerNodeHierarchyRules::GetChildNodes_Implementation(FName ParentGroup) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914726)

<a id="sym-914792"></a>

## UTargetModifierPerNodeHierarchyRules::GetModifierInNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 39 · prototype

```
UVCamModifier * UTargetModifierPerNodeHierarchyRules::GetModifierInNode_Implementation(UVCamComponent * Component,FName GroupName) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914729)

<a id="sym-914793"></a>

## UTargetModifierPerNodeHierarchyRules::GetConnectionPointTargetForNode_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 40 · prototype

```
bool UTargetModifierPerNodeHierarchyRules::GetConnectionPointTargetForNode_Implementation(FName GroupName,UVCamComponent * Component,FVCamModifierConnectionBinding & Connection) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914730)

<a id="sym-914794"></a>

## UTargetModifierPerNodeHierarchyRules::GetNodesContainingModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 41 · prototype

```
TSet<FName> UTargetModifierPerNodeHierarchyRules::GetNodesContainingModifier_Implementation(UVCamModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914731)

<a id="sym-914795"></a>

## UTargetModifierPerNodeHierarchyRules::GetNodeForModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 49 · prototype

```
TSet<USingleModifierPerNodeWithTargetSettings * > UTargetModifierPerNodeHierarchyRules::GetNodeForModifier(UVCamModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914733)

<a id="sym-914796"></a>

## UTargetModifierPerNodeHierarchyRules::FindNodeByName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 50 · prototype

```
USingleModifierPerNodeWithTargetSettings * UTargetModifierPerNodeHierarchyRules::FindNodeByName(FName GroupName) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914735)

<a id="sym-914797"></a>

## UTargetModifierPerNodeHierarchyRules::ForEachGroup

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Hierarchies/TargetModifierPerNodeHierarchyRules.h, строка 57 · prototype

```
void UTargetModifierPerNodeHierarchyRules::ForEachGroup(TFunctionRef<EBreakBehavior (USingleModifierPerNodeWithTargetSettings & CurrentGroup,USingleModifierPerNodeWithTargetSettings * Parent)> Callback) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914737)

<a id="sym-914798"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ClassBasedWidgetStyleDefinitions.h, строка 56 · prototype

```
TArray<UWidgetStyleData * > UClassBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation(UVCamModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914742)

Комментарий исходника

```
~ Begin UModifierMetaDataRules Interface
```

<a id="sym-914799"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ClassBasedWidgetStyleDefinitions.h, строка 57 · prototype

```
TArray<UWidgetStyleData * > UClassBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation(UVCamModifier * Modifier,FName ConnectionPointId) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914744)

<a id="sym-914800"></a>

## UClassBasedWidgetStyleDefinitions::GetStylesForName_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ClassBasedWidgetStyleDefinitions.h, строка 58 · prototype

```
TArray<UWidgetStyleData * > UClassBasedWidgetStyleDefinitions::GetStylesForName_Implementation(FName Category) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914746)

<a id="sym-914801"></a>

## UModifierBoundWidgetStyleDefinitions::GetStylesForModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStyleDefinitions.h, строка 26 · prototype

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStyleDefinitions::GetStylesForModifier(UVCamModifier * Modifier) const
```

Явное объявление · строки 26–26

```
26 Событие UModifierBoundWidgetStyleDefinitions::GetStylesForModifier допускает переопределение в Blueprint. Нативная точка реализации — GetStylesForModifier_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914748)

<a id="sym-914802"></a>

## UModifierBoundWidgetStyleDefinitions::GetStylesForConnectionPoint

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStyleDefinitions.h, строка 30 · prototype

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStyleDefinitions::GetStylesForConnectionPoint(UVCamModifier * Modifier,FName ConnectionPoint) const
```

Явное объявление · строки 30–30

```
30 Событие UModifierBoundWidgetStyleDefinitions::GetStylesForConnectionPoint допускает переопределение в Blueprint. Нативная точка реализации — GetStylesForConnectionPoint_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914749)

<a id="sym-914803"></a>

## UModifierBoundWidgetStyleDefinitions::GetStylesForName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStyleDefinitions.h, строка 34 · prototype

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStyleDefinitions::GetStylesForName(FName Category) const
```

Явное объявление · строки 34–34

```
34 Событие UModifierBoundWidgetStyleDefinitions::GetStylesForName допускает переопределение в Blueprint. Нативная точка реализации — GetStylesForName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0915.md#sym-914750)

<a id="sym-914804"></a>

## UModifierBoundWidgetStyleDefinitions::GetStyleForModifierByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStyleDefinitions.h, строка 37 · prototype

```
UWidgetStyleData * UModifierBoundWidgetStyleDefinitions::GetStyleForModifierByClass(UVCamModifier * Modifier,TSubclassOf<UWidgetStyleData> Class) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914751)

<a id="sym-914805"></a>

## UModifierBoundWidgetStyleDefinitions::GetStyleForConnectionPointByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStyleDefinitions.h, строка 40 · prototype

```
UWidgetStyleData * UModifierBoundWidgetStyleDefinitions::GetStyleForConnectionPointByClass(UVCamModifier * Modifier,FName ConnectionPoint,TSubclassOf<UWidgetStyleData> Class) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914752)

<a id="sym-914806"></a>

## UModifierBoundWidgetStyleDefinitions::GetStyleForNameByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStyleDefinitions.h, строка 43 · prototype

```
UWidgetStyleData * UModifierBoundWidgetStyleDefinitions::GetStyleForNameByClass(FName Category,TSubclassOf<UWidgetStyleData> Class) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914753)

<a id="sym-914807"></a>

## UModifierBoundWidgetStylesAsset::GetStylesForModifier

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStylesAsset.h, строка 26 · prototype

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStylesAsset::GetStylesForModifier(UVCamModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914754)

Комментарий исходника

```
Retrieves all meta data that is associated for a given modifier.
```

<a id="sym-914808"></a>

## UModifierBoundWidgetStylesAsset::GetStylesForConnectionPoint

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStylesAsset.h, строка 30 · prototype

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStylesAsset::GetStylesForConnectionPoint(UVCamModifier * Modifier,FName ConnectionPoint) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914755)

Комментарий исходника

```
Retrieves all meta data that is associated for a given modifier and a sub-category name.
```

<a id="sym-914809"></a>

## UModifierBoundWidgetStylesAsset::GetStylesForName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStylesAsset.h, строка 34 · prototype

```
TArray<UWidgetStyleData * > UModifierBoundWidgetStylesAsset::GetStylesForName(FName Category) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914756)

Комментарий исходника

```
Retrieves all meta data that is associated with a given a category name; this data is not associated with any kind of modifier.
```

<a id="sym-914810"></a>

## UModifierBoundWidgetStylesAsset::GetStyleForModifierByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStylesAsset.h, строка 37 · prototype

```
UWidgetStyleData * UModifierBoundWidgetStylesAsset::GetStyleForModifierByClass(UVCamModifier * Modifier,TSubclassOf<UWidgetStyleData> Class) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914757)

<a id="sym-914811"></a>

## UModifierBoundWidgetStylesAsset::GetStyleForConnectionPointByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStylesAsset.h, строка 40 · prototype

```
UWidgetStyleData * UModifierBoundWidgetStylesAsset::GetStyleForConnectionPointByClass(UVCamModifier * Modifier,FName ConnectionPoint,TSubclassOf<UWidgetStyleData> Class) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914758)

<a id="sym-914812"></a>

## UModifierBoundWidgetStylesAsset::GetStyleForNameByClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/ModifierBoundWidgetStylesAsset.h, строка 43 · prototype

```
UWidgetStyleData * UModifierBoundWidgetStylesAsset::GetStyleForNameByClass(FName Name,TSubclassOf<UWidgetStyleData> Class) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914759)

<a id="sym-914813"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/TargetBasedWidgetStyleDefinitions.h, строка 37 · prototype

```
TArray<UWidgetStyleData * > UTargetBasedWidgetStyleDefinitions::GetStylesForModifier_Implementation(UVCamModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914760)

Комментарий исходника

```
~ Begin UModifierMetaDataRules Interface
```

<a id="sym-914814"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/TargetBasedWidgetStyleDefinitions.h, строка 38 · prototype

```
TArray<UWidgetStyleData * > UTargetBasedWidgetStyleDefinitions::GetStylesForConnectionPoint_Implementation(UVCamModifier * Modifier,FName ConnectionPointId) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914762)

<a id="sym-914815"></a>

## UTargetBasedWidgetStyleDefinitions::GetStylesForName_Implementation

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/Styling/TargetBasedWidgetStyleDefinitions.h, строка 39 · prototype

```
TArray<UWidgetStyleData * > UTargetBasedWidgetStyleDefinitions::GetStylesForName_Implementation(FName Category) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914764)

<a id="sym-914816"></a>

## AVCamBaseActorWithPreset::PostActorCreated

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/Public/VCamBaseActorWithPreset.h, строка 21 · prototype

```
void AVCamBaseActorWithPreset::PostActorCreated()
```

[Разбор связанной реализации](symbols-0915.md#sym-914769)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-914817"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.cpp, строка 9 · function

```
FText UAssetDefinition_ModifierBoundWidgetStyles::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ModifierBoundWidgetStyles_AssetName", "Modifier Bound Widget Styles". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("ModifierBoundWidgetStyles_AssetName", "Modifier Bound Widget Styles")
```

<a id="sym-914818"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.cpp, строка 14 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ModifierBoundWidgetStyles::GetAssetClass() const
```

Возвращает результат UModifierBoundWidgetStylesAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UModifierBoundWidgetStylesAsset::StaticClass()
```

<a id="sym-914819"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetColor

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.cpp, строка 19 · function

```
FLinearColor UAssetDefinition_ModifierBoundWidgetStyles::GetAssetColor() const
```

Возвращает результат FColor с аргументами 201, 29, 85. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(201, 29, 85)
```

<a id="sym-914820"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ModifierBoundWidgetStyles::GetAssetCategories() const
```

AST · строки 24–32

```
26 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("ModifierBoundWidgetStyles_AssetCategory", "Virtual Production")), LOCTEXT("ModifierBoundWidgetStyles_CategorySection", "Virtual Camera"), ECategoryMenuType::Section) };
31 Возвращает Categories
```

<a id="sym-914821"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.h, строка 15 · prototype

```
FText UAssetDefinition_ModifierBoundWidgetStyles::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914817)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-914822"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ModifierBoundWidgetStyles::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914818)

<a id="sym-914823"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetColor

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_ModifierBoundWidgetStyles::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914819)

<a id="sym-914824"></a>

## UAssetDefinition_ModifierBoundWidgetStyles::GetAssetCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierBoundWidgetStyles.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ModifierBoundWidgetStyles::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914820)

<a id="sym-914825"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.cpp, строка 9 · function

```
FText UAssetDefinition_ModifierHierarchy::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ModifierHierarchy_AssetName", "Modifier Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("ModifierHierarchy_AssetName", "Modifier Hierarchy")
```

<a id="sym-914826"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.cpp, строка 14 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ModifierHierarchy::GetAssetClass() const
```

Возвращает результат UModifierHierarchyAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UModifierHierarchyAsset::StaticClass()
```

<a id="sym-914827"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetColor

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.cpp, строка 19 · function

```
FLinearColor UAssetDefinition_ModifierHierarchy::GetAssetColor() const
```

Возвращает результат FColor с аргументами 201, 29, 85. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(201, 29, 85)
```

<a id="sym-914828"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ModifierHierarchy::GetAssetCategories() const
```

AST · строки 24–32

```
26 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("ModifierHierarchy_AssetCategory", "Virtual Production")), LOCTEXT("ModifierHierarchy_CategorySection", "Virtual Camera"), ECategoryMenuType::Section) };
31 Возвращает Categories
```

<a id="sym-914829"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.h, строка 15 · prototype

```
FText UAssetDefinition_ModifierHierarchy::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914825)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-914830"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetClass

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ModifierHierarchy::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914826)

<a id="sym-914831"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetColor

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_ModifierHierarchy::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914827)

<a id="sym-914832"></a>

## UAssetDefinition_ModifierHierarchy::GetAssetCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/AssetDefinition/AssetDefinition_ModifierHierarchy.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ModifierHierarchy::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914828)

<a id="sym-914833"></a>

## UModifierBoundWidgetStylesAssetFactory::UModifierBoundWidgetStylesAssetFactory

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.cpp, строка 10 · function

```
UModifierBoundWidgetStylesAssetFactory::UModifierBoundWidgetStylesAssetFactory()
```

AST · строки 10–16

```
12 Записывает в SupportedClass значение UModifierBoundWidgetStylesAsset::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
```

<a id="sym-914834"></a>

## UModifierBoundWidgetStylesAssetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.cpp, строка 18 · function

```
FText UModifierBoundWidgetStylesAssetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Modifier Bound Widget Styles". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("DisplayName", "Modifier Bound Widget Styles")
```

<a id="sym-914835"></a>

## UModifierBoundWidgetStylesAssetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.cpp, строка 23 · function

```
FText UModifierBoundWidgetStylesAssetFactory::GetToolTip() const
```

AST · строки 23–26

```
25 Возвращает UModifierBoundWidgetStylesAsset::StaticClass()->GetToolTipText()
```

<a id="sym-914836"></a>

## UModifierBoundWidgetStylesAssetFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.cpp, строка 28 · function

```
UObject * UModifierBoundWidgetStylesAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 28–31

```
30 Возвращает NewObject<UModifierBoundWidgetStylesAsset>(InParent, Class, Name, Flags)
```

<a id="sym-914837"></a>

## UModifierBoundWidgetStylesAssetFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.cpp, строка 33 · function

```
uint32 UModifierBoundWidgetStylesAssetFactory::GetMenuCategories() const
```

AST · строки 33–36

```
35 Возвращает UE::VCamCoreEditor::IVCamCoreEditorModule::Get().GetAdvancedAssetCategoryForVCam()
```

<a id="sym-914838"></a>

## UModifierBoundWidgetStylesAssetFactory::GetMenuCategorySubMenus

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.cpp, строка 38 · function

```
const TArray<FText> & UModifierBoundWidgetStylesAssetFactory::GetMenuCategorySubMenus() const
```

Границы Ctags · строки 38–46

```
40 Объявляет — static const TArray<FText> SubMenus { LOCTEXT("UModifierMetaDataAssetFactory_SubMenu", "Extensions") };
45 Возвращает SubMenus
```

<a id="sym-914839"></a>

## UModifierBoundWidgetStylesAssetFactory::UModifierBoundWidgetStylesAssetFactory

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.h, строка 17 · prototype

```
UModifierBoundWidgetStylesAssetFactory::UModifierBoundWidgetStylesAssetFactory()
```

[Разбор связанной реализации](symbols-0915.md#sym-914833)

<a id="sym-914840"></a>

## UModifierBoundWidgetStylesAssetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.h, строка 20 · prototype

```
FText UModifierBoundWidgetStylesAssetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914834)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-914841"></a>

## UModifierBoundWidgetStylesAssetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.h, строка 21 · prototype

```
FText UModifierBoundWidgetStylesAssetFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914835)

<a id="sym-914842"></a>

## UModifierBoundWidgetStylesAssetFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.h, строка 22 · prototype

```
UObject * UModifierBoundWidgetStylesAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0915.md#sym-914836)

<a id="sym-914843"></a>

## UModifierBoundWidgetStylesAssetFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.h, строка 23 · prototype

```
uint32 UModifierBoundWidgetStylesAssetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914837)

<a id="sym-914844"></a>

## UModifierBoundWidgetStylesAssetFactory::GetMenuCategorySubMenus

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierBoundWidgetStylesAssetFactory.h, строка 24 · prototype

```
const TArray<FText> & UModifierBoundWidgetStylesAssetFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914838)

<a id="sym-914845"></a>

## UModifierHierarchyAssetFactory::UModifierHierarchyAssetFactory

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.cpp, строка 10 · function

```
UModifierHierarchyAssetFactory::UModifierHierarchyAssetFactory()
```

AST · строки 10–16

```
12 Записывает в SupportedClass значение UModifierHierarchyAsset::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
```

<a id="sym-914846"></a>

## UModifierHierarchyAssetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.cpp, строка 18 · function

```
FText UModifierHierarchyAssetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Modifier Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("DisplayName", "Modifier Hierarchy")
```

<a id="sym-914847"></a>

## UModifierHierarchyAssetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.cpp, строка 23 · function

```
FText UModifierHierarchyAssetFactory::GetToolTip() const
```

AST · строки 23–26

```
25 Возвращает UModifierHierarchyAsset::StaticClass()->GetToolTipText()
```

<a id="sym-914848"></a>

## UModifierHierarchyAssetFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.cpp, строка 28 · function

```
UObject * UModifierHierarchyAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 28–31

```
30 Возвращает NewObject<UModifierHierarchyAsset>(InParent, Class, Name, Flags)
```

<a id="sym-914849"></a>

## UModifierHierarchyAssetFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.cpp, строка 33 · function

```
uint32 UModifierHierarchyAssetFactory::GetMenuCategories() const
```

AST · строки 33–36

```
35 Возвращает UE::VCamCoreEditor::IVCamCoreEditorModule::Get().GetAdvancedAssetCategoryForVCam()
```

<a id="sym-914850"></a>

## UModifierHierarchyAssetFactory::GetMenuCategorySubMenus

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.cpp, строка 38 · function

```
const TArray<FText> & UModifierHierarchyAssetFactory::GetMenuCategorySubMenus() const
```

Границы Ctags · строки 38–46

```
40 Объявляет — static const TArray<FText> SubMenus { LOCTEXT("UModifierMetaDataAssetFactory_SubMenu", "Extensions") };
45 Возвращает SubMenus
```

<a id="sym-914851"></a>

## UModifierHierarchyAssetFactory::UModifierHierarchyAssetFactory

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.h, строка 17 · prototype

```
UModifierHierarchyAssetFactory::UModifierHierarchyAssetFactory()
```

[Разбор связанной реализации](symbols-0915.md#sym-914845)

<a id="sym-914852"></a>

## UModifierHierarchyAssetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.h, строка 20 · prototype

```
FText UModifierHierarchyAssetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914846)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-914853"></a>

## UModifierHierarchyAssetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.h, строка 21 · prototype

```
FText UModifierHierarchyAssetFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914847)

<a id="sym-914854"></a>

## UModifierHierarchyAssetFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.h, строка 22 · prototype

```
UObject * UModifierHierarchyAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0915.md#sym-914848)

<a id="sym-914855"></a>

## UModifierHierarchyAssetFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.h, строка 23 · prototype

```
uint32 UModifierHierarchyAssetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914849)

<a id="sym-914856"></a>

## UModifierHierarchyAssetFactory::GetMenuCategorySubMenus

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/Factories/ModifierHierarchyAssetFactory.h, строка 24 · prototype

```
const TArray<FText> & UModifierHierarchyAssetFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-0915.md#sym-914850)

<a id="sym-914857"></a>

## UE::VCamExtensionsEditor::Private::FVCamExtensionsEditorModule::StartupModule

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/VCamExtensionsEditor.cpp, строка 14 · function

```
void UE::VCamExtensionsEditor::Private::FVCamExtensionsEditorModule::StartupModule()
```

AST · строки 14–18

```
16 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
17 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", NSLOCTEXT("VCamExtensionsEditor", "VirtualProductionCategory", "Virtual Production"))
```

<a id="sym-914858"></a>

## UE::VCamExtensionsEditor::Private::FVCamExtensionsEditorModule::ShutdownModule

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/VCamExtensionsEditor.cpp, строка 20 · function

```
void UE::VCamExtensionsEditor::Private::FVCamExtensionsEditorModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-914859"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/VCamExtensionsEditor.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(UE::VCamExtensionsEditor::Private::FVCamExtensionsEditorModule,VCamExtensionsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-914860"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/VCamExtensionsEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogVCamEditorExtensions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-914861"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/Private/VCamExtensionsEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamEditorExtensions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-914862"></a>

## UMovieSceneSpawnableVCamBinding::SupportsBindingCreationFromObject

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/Cinematic/MovieSceneSpawnableVCamBinding.cpp, строка 10 · function

```
bool UMovieSceneSpawnableVCamBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

AST · строки 10–13

```
12 Возвращает SourceObject && UE::VirtualCamera::FVCamHierarchyInfo(SourceObject).ShouldRecordAsCineCamera()
```

<a id="sym-914863"></a>

## UMovieSceneSpawnableVCamBinding::CreateNewCustomBinding

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/Cinematic/MovieSceneSpawnableVCamBinding.cpp, строка 15 · function

```
UMovieSceneCustomBinding * UMovieSceneSpawnableVCamBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 15–60

```
17 Объявляет — const UE::VirtualCamera::FVCamHierarchyInfo VCamInfo(SourceObject);
18 Если (!SourceObject || !VCamInfo.ShouldRecordAsCineCamera())
20   Возвращает nullptr
23 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject ? SourceObject->GetFName() : TEXT("EmptyBinding"));
24 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), *FString(TemplateName.ToString() + TEXT("_CustomBinding")));
26 Объявляет — ACineCameraActor* CineCameraActor = NewObject<ACineCameraActor>(&OwnerMovieScene, TemplateName, RF_Transactional);
27 Если (!CineCameraActor)
29   Возвращает nullptr
32 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
33 Записывает в CopyParams.bNotifyObjectReplacement значение false
34 Записывает в CopyParams.bPreserveRootComponent значение false
35 Записывает в CopyParams.bPerformDuplication значение true
36 Записывает в CopyParams.bDoDelta значение false
37 Вызывает UEngine::CopyPropertiesForUnrelatedObjects(SourceObject, CineCameraActor, CopyParams)
43 Записывает в CineCameraActor->GetCineCameraComponent()->AsymmetricOverscan значение FVector4f::Zero()
44 Записывает в CineCameraActor->GetCineCameraComponent()->bConstrainAspectRatio значение true
46 Вызывает CineCameraActor->Tags.Remove(TEXT("SequencerActor"))
47 Вызывает CineCameraActor->Tags.Remove(TEXT("SequencerPreviewActor"))
48 Вызывает CineCameraActor->DetachFromActor(FDetachmentTransformRules(EDetachmentRule::KeepRelative, false))
49 Ветка препроцессора — #if WITH_EDITOR
50   Записывает в CineCameraActor->bIsEditorPreviewActor значение false
55 Объявляет — UMovieSceneSpawnableActorBinding* Binding = NewObject<UMovieSceneSpawnableActorBinding>( &OwnerMovieScene, UMovieSceneSpawnableActorBinding::StaticClass(), InstancedBindingName, RF_Transactional );
58 Вызывает Binding->SetObjectTemplate(CineCameraActor)
59 Возвращает Binding
```

<a id="sym-914864"></a>

## UMovieSceneSpawnableVCamBinding::SupportsBindingCreationFromObject

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/Cinematic/MovieSceneSpawnableVCamBinding.h, строка 27 · prototype

```
bool UMovieSceneSpawnableVCamBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-0915.md#sym-914862)

Комментарий исходника

```
~ Begin UMovieSceneSpawnableActorBinding Interface
```

<a id="sym-914865"></a>

## UMovieSceneSpawnableVCamBinding::CreateNewCustomBinding

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/Cinematic/MovieSceneSpawnableVCamBinding.h, строка 28 · prototype

```
UMovieSceneCustomBinding * UMovieSceneSpawnableVCamBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-0915.md#sym-914863)

<a id="sym-914866"></a>

## UMovieSceneSpawnableVCamBinding::GetCustomBindingPriority

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/Cinematic/MovieSceneSpawnableVCamBinding.h, строка 34 · function

```
int32 UMovieSceneSpawnableVCamBinding::GetCustomBindingPriority() const
```

AST · строки 34–34

```
34 Возвращает BaseCustomPriority
```

<a id="sym-914867"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetFilteringAndSorting,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-914868"></a>

## UE::VirtualCamera::Private::Sort

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 18 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UE::VirtualCamera::Private::Sort(TArray<FAssetData> & Assets,FName MetaDataTag,TFunctionRef<bool (const FString & TagType,TType & Converted)> Converter,ESortOrder SortOrder)
```

AST · строки 18–43

```
20 Объявляет — TMap<FSoftObjectPath, TType> MetaData;
21 Вызывает MetaData.Reserve(Assets.Num())
23 Перебор — for (const FAssetData& AssetData : Assets)
25   Объявляет — const FAssetTagValueRef Value = AssetData.TagsAndValues.FindTag(MetaDataTag);
26   Объявляет — TType AssetTagValue;
27   Если (Value.IsSet() && Converter(Value.GetValue(), AssetTagValue))
29     Вызывает MetaData.Add(AssetData.GetSoftObjectPath(), AssetTagValue)
31   Иначе
33     Вызывает UE_LOGF(LogAssetFilteringAndSorting, Warning, "Not all assets have the tag '%ls'", *MetaDataTag.ToString())
34     Возвращает false
38 Вызывает UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortAssets(Assets, [&MetaData](const FAssetData& Left, const FAssetData& Right) { return MetaData[Left.GetSoftObjectPath()] <= MetaData[Right.GetSoftObjectPath()]; }, SortOrder)
42 Возвращает true
```

<a id="sym-914869"></a>

## UE::VirtualCamera::Private::Sort::__anon3da84e360102

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 39 · function

```
UE::VirtualCamera::Private::Sort::__anon3da84e360102(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [&MetaData]
40 Возвращает MetaData[Left.GetSoftObjectPath()] <= MetaData[Right.GetSoftObjectPath()]
```

<a id="sym-914870"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::GetAllAssetsByMetaDataTags

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 47 · function

```
TArray<FAssetData> UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::GetAllAssetsByMetaDataTags(const TSet<FName> & RequiredTags,const TSet<UClass * > & AllowedClasses)
```

AST · строки 47–66

```
49 Объявляет — FARFilter Filter;
51 Вызывает Filter.TagsAndValues.Reserve(RequiredTags.Num())
52 Перебор — for (FName RequiredTag : RequiredTags)
54   Вызывает Filter.TagsAndValues.Add(RequiredTag)
57 Вызывает Filter.ClassPaths.Reserve(RequiredTags.Num())
58 Перебор — for (UClass* AllowedClass : AllowedClasses)
60   Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(AllowedClass))
63 Объявляет — TArray<FAssetData> Result;
64 Вызывает IAssetRegistry::Get()->GetAssets(Filter, Result)
65 Возвращает Result
```

<a id="sym-914871"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByCustomPredicate

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 69 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByCustomPredicate(TArray<FAssetData> & Assets,FAssetSortingPredicate SortingPredicate,ESortOrder SortOrder)
```

AST · строки 69–80

```
71 Если (SortingPredicate.IsBound())
73   Вызывает SortAssets( Assets, [&SortingPredicate](const FAssetData& Left, const FAssetData& Right) { return SortingPredicate.Execute(Left, Right); }, SortOrder)
```

<a id="sym-914872"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByCustomPredicate::__anon3da84e360202

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 76 · function

```
UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByCustomPredicate::__anon3da84e360202(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [&SortingPredicate]
77 Возвращает SortingPredicate.Execute(Left, Right)
```

<a id="sym-914873"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByAssetName

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 85 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByAssetName(TArray<FAssetData> & Assets,ESortOrder SortOrder)
```

AST · строки 85–92

```
87 Вызывает SortAssets(Assets, [](const FAssetData& Left, const FAssetData& Right) { return UE::ComparisonUtility::CompareNaturalOrder(Left.AssetName.ToString(), Right.AssetName.ToString()) < 0; }, SortOrder)
```

<a id="sym-914874"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByAssetName::__anon3da84e360302

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 89 · function

```
UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByAssetName::__anon3da84e360302(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает UE::ComparisonUtility::CompareNaturalOrder(Left.AssetName.ToString(), Right.AssetName.ToString()) < 0
```

<a id="sym-914875"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 96 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData(TArray<FAssetData> & Assets,FName MetaDataTag,EAssetTagMetaDataSortType MetaDataType,ESortOrder SortOrder)
```

AST · строки 96–118

```
98 Выбор ветви — switch (MetaDataType)
100   Ветка EAssetTagMetaDataSortType::String
101     Возвращает UE::VirtualCamera::Private::Sort<FString>(Assets, MetaDataTag, [](const FString& String, FString& Result){ Result = String; return true; }, SortOrder)
102   Ветка EAssetTagMetaDataSortType::Numeric
103     Возвращает UE::VirtualCamera::Private::Sort<double>(Assets, MetaDataTag, [](const FString& String, double& Result) { if (String.IsNumeric()) { Result = FCString::Atod(*String); return true; } return false; }, SortOrder)
112   Ветка EAssetTagMetaDataSortType::DateTime
113     Возвращает UE::VirtualCamera::Private::Sort<FDateTime>(Assets, MetaDataTag, [](const FString& String, FDateTime& Result){ return FDateTime::Parse(String, Result); }, SortOrder)
114   Ветка default
115     Вызывает checkNoEntry()
116     Возвращает false
```

<a id="sym-914876"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData::__anon3da84e360402

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 101 · function

```
UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData::__anon3da84e360402(const FString& String, FString& Result)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Записывает в Result значение String
101 Возвращает true
```

<a id="sym-914877"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData::__anon3da84e360502

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 104 · function

```
UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData::__anon3da84e360502(const FString& String, double& Result)
```

Лямбда AST · строки 104–111

```
103 Захват лямбды — []
105 Если (String.IsNumeric())
107   Записывает в Result значение FCString::Atod(*String)
108   Возвращает true
110 Возвращает false
```

<a id="sym-914878"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData::__anon3da84e360602

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 113 · function

```
UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortByMetaData::__anon3da84e360602(const FString& String, FDateTime& Result)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — []
113 Возвращает FDateTime::Parse(String, Result)
```

<a id="sym-914879"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortAssets

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 122 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortAssets(TArray<FAssetData> & Assets,TFunctionRef<bool (const FAssetData & Left,const FAssetData & Right)> Predicate,ESortOrder SortOrder)
```

AST · строки 122–130

```
125 Объявляет — auto ReversePredicate = [&Predicate](const FAssetData& Left, const FAssetData& Right) { return !Predicate(Left, Right); };
126 Объявляет — const TFunctionRef<bool(const FAssetData& Left, const FAssetData& Right)> ReversePredicateFunc = ReversePredicate;
127 Объявляет — const TFunctionRef<bool(const FAssetData& Left, const FAssetData& Right)> PredicateToUse = SortOrder == ESortOrder::Ascending ? Predicate : ReversePredicateFunc;
129 Вызывает Assets.Sort(PredicateToUse)
```

<a id="sym-914880"></a>

## UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortAssets::__anon3da84e360702

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/AssetFilteringAndSortingFunctionLibrary.cpp, строка 125 · function

```
UDEPRECATED_AssetFilteringAndSortingFunctionLibrary::SortAssets::__anon3da84e360702(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [&Predicate]
125 Возвращает !Predicate(Left, Right)
```

<a id="sym-914881"></a>

## UGameViewFunctionLibrary::ToggleGameView

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 12 · function

```
void UGameViewFunctionLibrary::ToggleGameView(EVCamTargetViewportID ViewportID)
```

AST · строки 12–24

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Если (const TSharedPtr<SLevelViewport> Viewport = UE::VCamCore::GetLevelViewport(ViewportID))
17     Вызывает Viewport->ToggleGameView()
19   Иначе
21     Вызывает UE_LOGF(LogVirtualCamera, Warning, "Failed to ToggleGameView for viewport %ls", *UE::VCamCore::ViewportIdToString(ViewportID))
```

<a id="sym-914882"></a>

## UGameViewFunctionLibrary::CanToggleGameView

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 26 · function

```
bool UGameViewFunctionLibrary::CanToggleGameView(EVCamTargetViewportID ViewportID)
```

AST с фрагментами · строки 26–36

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TSharedPtr<SLevelViewport> Viewport = UE::VCamCore::GetLevelViewport(ViewportID);
31   Возвращает Viewport && Viewport->CanToggleGameView()
32   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
33   Ветка препроцессора — #else
34     Возвращает false
```

<a id="sym-914883"></a>

## UGameViewFunctionLibrary::IsInGameView

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 38 · function

```
bool UGameViewFunctionLibrary::IsInGameView(EVCamTargetViewportID ViewportID)
```

AST · строки 38–46

```
40 Ветка препроцессора — #if WITH_EDITOR
41   Объявляет — const TSharedPtr<SLevelViewport> Viewport = UE::VCamCore::GetLevelViewport(ViewportID);
42   Возвращает Viewport && Viewport->IsInGameView()
43   Ветка препроцессора — #else
44     Возвращает true
```

<a id="sym-914884"></a>

## UGameViewFunctionLibrary::SetGameViewEnabled

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 48 · function

```
void UGameViewFunctionLibrary::SetGameViewEnabled(EVCamTargetViewportID ViewportID,bool bIsEnabled)
```

AST · строки 48–54

```
50 Если ((IsInGameView(ViewportID) && !bIsEnabled) || (!IsInGameView(ViewportID) && bIsEnabled))
52   Вызывает ToggleGameView(ViewportID)
```

<a id="sym-914885"></a>

## UGameViewFunctionLibrary::SetGameViewEnabledForAllViewports

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 56 · function

```
void UGameViewFunctionLibrary::SetGameViewEnabledForAllViewports(bool bIsEnabled)
```

AST · строки 56–62

```
58 Цикл — for (int32 i = 0; i < static_cast<int32>(EVCamTargetViewportID::Count); ++i)
60   Вызывает SetGameViewEnabled(static_cast<EVCamTargetViewportID>(i), bIsEnabled)
```

<a id="sym-914886"></a>

## UGameViewFunctionLibrary::SnapshotGameViewStates

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 64 · function

```
TMap<EVCamTargetViewportID,bool> UGameViewFunctionLibrary::SnapshotGameViewStates()
```

AST · строки 64–78

```
66 Объявляет — TMap<EVCamTargetViewportID, bool> Result;
67 Ветка препроцессора — #if WITH_EDITOR
68   Цикл — for (int32 i = 0; i < static_cast<int32>(EVCamTargetViewportID::Count); ++i)
70     Объявляет — const EVCamTargetViewportID ViewportID = static_cast<EVCamTargetViewportID>(i);
71     Если (const TSharedPtr<SLevelViewport> Viewport = UE::VCamCore::GetLevelViewport(ViewportID))
73       Вызывает Result.Add(ViewportID, Viewport->IsInGameView())
77 Возвращает Result
```

<a id="sym-914887"></a>

## UGameViewFunctionLibrary::RestoreGameViewStates

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/GameViewFunctionLibrary.cpp, строка 80 · function

```
void UGameViewFunctionLibrary::RestoreGameViewStates(const TMap<EVCamTargetViewportID,bool> & Snapshot)
```

AST · строки 80–88

```
82 Ветка препроцессора — #if WITH_EDITOR
83   Перебор — for (const TPair<EVCamTargetViewportID, bool>& SnapshotPair : Snapshot)
85     Вызывает SetGameViewEnabled(SnapshotPair.Key, SnapshotPair.Value)
```

<a id="sym-914888"></a>

## UE::VirtualCamera::Private::GetGlobalSequencer

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 29 · function

```
TSharedPtr<ISequencer> UE::VirtualCamera::Private::GetGlobalSequencer()
```

AST · строки 29–43

```
32 Если (ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence())
34   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
36     Объявляет — static constexpr bool bFocusIfOpen = false;
37     Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(LevelSequence, bFocusIfOpen);
38     Объявляет — const ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
39     Возвращает LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
42 Возвращает nullptr
```

<a id="sym-914889"></a>

## UE::VirtualCamera::Private::IterateActorsAffectedBySequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 45 · function

```
void UE::VirtualCamera::Private::IterateActorsAffectedBySequence(ISequencer & Sequencer,UMovieSceneSequence * Sequence,FMovieSceneSequenceIDRef SequenceID,const FMovieSceneSequenceHierarchy * Hierarchy,TFunctionRef<void (AActor &)> OnActorFound)
```

AST · строки 45–97

```
47 Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
50   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
52     Объявляет — FGuid ThisGuid = MovieScene->GetPossessable(Index).GetGuid();
54     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(ThisGuid, SequenceID))
56       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
57       Если (Actor != nullptr)
59         Вызывает OnActorFound(*Actor)
65   Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
67     Объявляет — FGuid ThisGuid = MovieScene->GetSpawnable(Index).GetGuid();
69     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(ThisGuid, SequenceID))
71       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
72       Если (Actor != nullptr)
74         Вызывает OnActorFound(*Actor)
80 Если (Hierarchy)
83   Если (const FMovieSceneSequenceHierarchyNode* Node = Hierarchy->FindNode(SequenceID))
85     Перебор — for (FMovieSceneSequenceIDRef ChildID : Node->Children)
87       Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(ChildID);
88       Объявляет — UMovieSceneSequence* SubSequence = SubData ? SubData->GetSequence() : nullptr;
90       Если (SubSequence)
92         Вызывает IterateActorsAffectedBySequence(Sequencer, SubSequence, ChildID, Hierarchy, OnActorFound)
```

<a id="sym-914890"></a>

## GetDrivenChannelMask

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 107 · function

```
EMovieSceneTransformChannel GetDrivenChannelMask(const UTickableParentConstraint * Constraint)
```

AST · строки 107–123

```
109 Объявляет — const FTransformFilter& Filter = Constraint->TransformFilter;
110 Объявляет — EMovieSceneTransformChannel Mask = EMovieSceneTransformChannel::None;
112 Если (Filter.TranslationFilter.bX)
112   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::TranslationX)
113 Если (Filter.TranslationFilter.bY)
113   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::TranslationY)
114 Если (Filter.TranslationFilter.bZ)
114   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::TranslationZ)
115 Если (Filter.RotationFilter.bX)
115   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::RotationX)
116 Если (Filter.RotationFilter.bY)
116   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::RotationY)
117 Если (Filter.RotationFilter.bZ)
117   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::RotationZ)
118 Если (Filter.ScaleFilter.bX)
118   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::ScaleX)
119 Если (Filter.ScaleFilter.bY)
119   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::ScaleY)
120 Если (Filter.ScaleFilter.bZ)
120   Вызывает EnumAddFlags(Mask, EMovieSceneTransformChannel::ScaleZ)
122 Возвращает Mask
```

<a id="sym-914891"></a>

## ClearUndrivenChannelKeys

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 125 · function

```
void ClearUndrivenChannelKeys(UMovieScene3DTransformSection * Section,EMovieSceneTransformChannel DrivenMask)
```

AST · строки 125–163

```
127 Объявляет — static const EMovieSceneTransformChannel ChannelFlags[9] = { EMovieSceneTransformChannel::TranslationX, EMovieSceneTransformChannel::TranslationY, EMovieSceneTransformChannel::TranslationZ, EMovieSceneTransformChannel::RotationX, EMovieSceneTransformChannel::RotationY, EMovieSceneTransformChannel::RotationZ, EMovieSceneTransformChannel::ScaleX, EMovieSceneTransformChannel::ScaleY, EMovieSceneTransformChannel::ScaleZ, };
139 Объявляет — TArrayView<FMovieSceneDoubleChannel*> Channels = Section->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
140 Вызывает check(Channels.Num() >= 9)
142 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 9; ++ChannelIndex)
144   Если (EnumHasAnyFlags(DrivenMask, ChannelFlags[ChannelIndex]))
146     Переходит к следующей итерации — continue;
149   Объявляет — FMovieSceneDoubleChannel* Channel = Channels[ChannelIndex];
150   Если (!Channel)
152     Переходит к следующей итерации — continue;
155   Объявляет — TArray<FFrameNumber> Times;
156   Объявляет — TArray<FKeyHandle> Handles;
157   Вызывает Channel->GetKeys(TRange<FFrameNumber>::All(), &Times, &Handles)
158   Вызывает Channel->DeleteKeys(Handles)
160   Объявляет — const double IdentityValue = (ChannelIndex >= 6) ? 1.0 : 0.0;
161   Вызывает Channel->SetDefault(IdentityValue)
```

<a id="sym-914892"></a>

## ULevelSequenceVCamLibrary::ClearVCamConstraintBakeTracks

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 169 · function

```
int32 ULevelSequenceVCamLibrary::ClearVCamConstraintBakeTracks(ULevelSequence * Sequence,AActor * VCamActor)
```

AST · строки 169–268

```
171 Ветка препроцессора — #if WITH_EDITOR
172   Если (!Sequence)
174     Вызывает UE_LOG(LogVirtualCamera, Warning, TEXT("ClearVCamConstraintBakeTracks: Sequence is null."))
175     Возвращает 0
178   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
179   Если (!MovieScene)
181     Возвращает 0
186   Объявляет — const FString ActorLabel = VCamActor ? VCamActor->GetActorLabel() : FString();
188   Объявляет — int32 SectionsCleared = 0;
190   Перебор — for (const FMovieSceneBinding& Binding : static_cast<const UMovieScene*>(MovieScene)->GetBindings())
192     Объявляет — FString BindingName;
193     Если (const FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Binding.GetObjectGuid()))
195       Записывает в BindingName значение Possessable->GetName()
197     Иначе
197       Если (const FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(Binding.GetObjectGuid()))
199         Записывает в BindingName значение Spawnable->GetName()
202     Если (!ActorLabel.IsEmpty() && BindingName != ActorLabel)
204       Переходит к следующей итерации — continue;
207     Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
209       Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(Track);
210       Если (!TransformTrack)
212         Переходит к следующей итерации — continue;
215       Перебор — for (UMovieSceneSection* Section : TransformTrack->GetAllSections())
217         Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
218         Если (!TransformSection)
220           Переходит к следующей итерации — continue;
223         Объявляет — IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(TransformSection);
224         Если (!ConstrainedSection || ConstrainedSection->GetConstraintsChannels().IsEmpty())
226           Переходит к следующей итерации — continue;
229         Объявляет — UTickableParentConstraint* ParentConstraint = nullptr;
230         Перебор — for (const FConstraintAndActiveChannel& Ch : ConstrainedSection->GetConstraintsChannels())
232           Записывает в ParentConstraint значение Cast<UTickableParentConstraint>(Ch.GetConstraint())
233           Если (ParentConstraint)
235             Выходит из ближайшего цикла или switch — break;
239         Вызывает TransformSection->Modify()
241         Если (ParentConstraint)
243           Объявляет — const EMovieSceneTransformChannel DrivenMask = GetDrivenChannelMask(ParentConstraint);
244           Вызывает TransformSection->SetMask(FMovieSceneTransformMask{ DrivenMask })
245           Вызывает ClearUndrivenChannelKeys(TransformSection, DrivenMask)
246           Вызывает UE_LOG(LogVirtualCamera, Verbose, TEXT("ClearVCamConstraintBakeTracks: Set mask 0x%X on '%s'"), (uint32)DrivenMask, *BindingName)
248         Иначе
250           Вызывает TransformSection->SetMask(FMovieSceneTransformMask{ EMovieSceneTransformChannel::None })
251           Вызывает UE_LOG(LogVirtualCamera, Verbose, TEXT("ClearVCamConstraintBakeTracks: Set mask None on '%s'"), *BindingName)
254         Операция — ++SectionsCleared
259   Если (SectionsCleared == 0)
261     Вызывает UE_LOG(LogVirtualCamera, Warning, TEXT("ClearVCamConstraintBakeTracks: No baked transform sections found."))
264   Возвращает SectionsCleared
265   Ветка препроцессора — #else
266     Возвращает 0
```

<a id="sym-914893"></a>

## ULevelSequenceVCamLibrary::HasAnyCameraCutsInLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 272 · function

```
bool ULevelSequenceVCamLibrary::HasAnyCameraCutsInLevelSequence(ULevelSequence * Sequence)
```

AST · строки 272–282

```
274 Если (!Sequence)
276   Возвращает false
279 Объявляет — UMovieScene* FocusedScene = Sequence->GetMovieScene();
280 Объявляет — UMovieSceneTrack* CameraCutTrack = FocusedScene->GetCameraCutTrack();
281 Возвращает CameraCutTrack && !CameraCutTrack->IsEmpty()
```

<a id="sym-914894"></a>

## ULevelSequenceVCamLibrary::FindPilotableCamerasInActiveLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 284 · function

```
TArray<FPilotableSequenceCameraInfo> ULevelSequenceVCamLibrary::FindPilotableCamerasInActiveLevelSequence()
```

AST · строки 284–308

```
286 Объявляет — TArray<FPilotableSequenceCameraInfo> Result;
287 Ветка препроцессора — #if WITH_EDITOR
288   Если (const TSharedPtr<ISequencer> Sequencer = UE::VirtualCamera::Private::GetGlobalSequencer())
290     Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer->GetEvaluationTemplate();
291     Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
293     Объявляет — UMovieSceneSequence* RootSequence = Sequencer->GetRootMovieSceneSequence();
294     Вызывает UE::VirtualCamera::Private::IterateActorsAffectedBySequence(*Sequencer, RootSequence, MovieSceneSequenceID::Root, Hierarchy, [&Result](AActor& Actor) { if (UCameraComponent* Camera = Actor.FindComponentByClass<UCameraComponent>()) { Result.Add({ Camera }); } })
307 Возвращает Result
```

<a id="sym-914895"></a>

## ULevelSequenceVCamLibrary::FindPilotableCamerasInActiveLevelSequence::__anon04ea760b0102

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/LevelSequenceVCamLibrary.cpp, строка 299 · function

```
ULevelSequenceVCamLibrary::FindPilotableCamerasInActiveLevelSequence::__anon04ea760b0102(AActor& Actor)
```

Лямбда AST · строки 299–304

```
298 Захват лямбды — [&Result]
300 Если (UCameraComponent* Camera = Actor.FindComponentByClass<UCameraComponent>())
302   Вызывает Result.Add({ Camera })
```

<a id="sym-914896"></a>

## UMultiUserTakesVCamFunctionLibrary::GetRecordOnClientLocal

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 9 · function

```
bool UMultiUserTakesVCamFunctionLibrary::GetRecordOnClientLocal()
```

AST · строки 9–16

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Возвращает UMultiUserTakesFunctionLibrary::GetRecordOnClientLocal()
13   Ветка препроцессора — #else
14     Возвращает false
```

<a id="sym-914897"></a>

## UMultiUserTakesVCamFunctionLibrary::SetRecordOnClientLocal

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 18 · function

```
void UMultiUserTakesVCamFunctionLibrary::SetRecordOnClientLocal(bool bNewValue)
```

AST · строки 18–23

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает UMultiUserTakesFunctionLibrary::SetRecordOnClientLocal(bNewValue)
```

<a id="sym-914898"></a>

## UMultiUserTakesVCamFunctionLibrary::GetRecordOnClient

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 25 · function

```
bool UMultiUserTakesVCamFunctionLibrary::GetRecordOnClient(const FGuid & ClientEndpointId)
```

AST · строки 25–32

```
27 Ветка препроцессора — #if WITH_EDITOR
28   Возвращает UMultiUserTakesFunctionLibrary::GetRecordOnClient(ClientEndpointId)
29   Ветка препроцессора — #else
30     Возвращает false
```

<a id="sym-914899"></a>

## UMultiUserTakesVCamFunctionLibrary::SetRecordOnClient

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 34 · function

```
void UMultiUserTakesVCamFunctionLibrary::SetRecordOnClient(const FGuid & ClientEndpointId,bool bNewValue)
```

AST · строки 34–39

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Вызывает UMultiUserTakesFunctionLibrary::SetRecordOnClient(ClientEndpointId, bNewValue)
```

<a id="sym-914900"></a>

## UMultiUserTakesVCamFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 41 · function

```
bool UMultiUserTakesVCamFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal()
```

AST · строки 41–48

```
43 Ветка препроцессора — #if WITH_EDITOR
44   Возвращает UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal()
45   Ветка препроцессора — #else
46     Возвращает false
```

<a id="sym-914901"></a>

## UMultiUserTakesVCamFunctionLibrary::GetSynchronizeTakeRecorderTransactions

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 50 · function

```
bool UMultiUserTakesVCamFunctionLibrary::GetSynchronizeTakeRecorderTransactions(const FGuid & ClientEndpointId)
```

AST · строки 50–57

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Возвращает UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactions(ClientEndpointId)
54   Ветка препроцессора — #else
55     Возвращает false
```

<a id="sym-914902"></a>

## UMultiUserTakesVCamFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/MultiUserTakesVCamFunctionLibrary.cpp, строка 59 · function

```
void UMultiUserTakesVCamFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal(bool bNewValue)
```

AST · строки 59–64

```
61 Ветка препроцессора — #if WITH_EDITOR
62   Вызывает UMultiUserTakesFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal(bNewValue)
```

<a id="sym-914903"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Slate

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 9 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Slate()
```

AST · строки 9–16

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Возвращает UTakeMetaData::AssetRegistryTag_Slate
13   Ветка препроцессора — #else
14     Возвращает "TakeMetaData_Slate"
```

<a id="sym-914904"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_TakeNumber

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 18 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_TakeNumber()
```

AST · строки 18–25

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Возвращает UTakeMetaData::AssetRegistryTag_TakeNumber
22   Ветка препроцессора — #else
23     Возвращает "TakeMetaData_TakeNumber"
```

<a id="sym-914905"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Timestamp

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 27 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Timestamp()
```

AST · строки 27–34

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Возвращает UTakeMetaData::AssetRegistryTag_Timestamp
31   Ветка препроцессора — #else
32     Возвращает "TakeMetaData_Timestamp"
```

<a id="sym-914906"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_TimecodeIn

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 36 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_TimecodeIn()
```

AST · строки 36–43

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Возвращает UTakeMetaData::AssetRegistryTag_TimecodeIn
40   Ветка препроцессора — #else
41     Возвращает "TakeMetaData_TimecodeIn"
```

<a id="sym-914907"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_TimecodeOut

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 45 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_TimecodeOut()
```

AST · строки 45–52

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Возвращает UTakeMetaData::AssetRegistryTag_TimecodeOut
49   Ветка препроцессора — #else
50     Возвращает "TakeMetaData_TimecodeOut"
```

<a id="sym-914908"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Description

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 54 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Description()
```

AST · строки 54–61

```
56 Ветка препроцессора — #if WITH_EDITOR
57   Возвращает UTakeMetaData::AssetRegistryTag_Description
58   Ветка препроцессора — #else
59     Возвращает "TakeMetaData_Description"
```

<a id="sym-914909"></a>

## UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_LevelPath

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 63 · function

```
FName UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_LevelPath()
```

AST · строки 63–70

```
65 Ветка препроцессора — #if WITH_EDITOR
66   Возвращает UTakeMetaData::AssetRegistryTag_LevelPath
67   Ветка препроцессора — #else
68     Возвращает "TakeMetaData_LevelPath"
```

<a id="sym-914910"></a>

## UTakeMetaDataTagsFunctionLibrary::GetAllTakeMetaDataTags

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/TakeMetaDataTagsFunctionLibrary.cpp, строка 72 · function

```
TSet<FName> UTakeMetaDataTagsFunctionLibrary::GetAllTakeMetaDataTags()
```

AST · строки 72–83

```
74 Возвращает { GetTakeMetaDataTag_Slate(), GetTakeMetaDataTag_TakeNumber(), GetTakeMetaDataTag_Timestamp(), GetTakeMetaDataTag_TimecodeIn(), GetTakeMetaDataTag_TimecodeOut(), GetTakeMetaDataTag_Description(), GetTakeMetaDataTag_LevelPath() }
```

<a id="sym-914911"></a>

## UVCamBlueprintFunctionLibrary::IsGameRunning

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 44 · function

```
bool UVCamBlueprintFunctionLibrary::IsGameRunning()
```

AST · строки 44–51

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Возвращает (GEditor && GEditor->IsPlaySessionInProgress())
48   Ветка препроцессора — #else
49     Возвращает true
```

<a id="sym-914912"></a>

## UVCamBlueprintFunctionLibrary::GetCurrentLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 53 · function

```
ULevelSequence * UVCamBlueprintFunctionLibrary::GetCurrentLevelSequence()
```

AST · строки 53–60

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Возвращает ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence()
57   Ветка препроцессора — #else
58     Возвращает nullptr
```

<a id="sym-914913"></a>

## UVCamBlueprintFunctionLibrary::GetPendingTakeLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 62 · function

```
ULevelSequence * UVCamBlueprintFunctionLibrary::GetPendingTakeLevelSequence()
```

AST · строки 62–71

```
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — const ITakeRecorderModule& TakeRecorderModule = FModuleManager::LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
66   Объявляет — const UTakePreset* TakePreset = TakeRecorderModule.GetPendingTake();
67   Возвращает TakePreset ? TakePreset->GetLevelSequence() : nullptr
68   Ветка препроцессора — #else
69     Возвращает nullptr
```

<a id="sym-914914"></a>

## UVCamBlueprintFunctionLibrary::OpenLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 73 · function

```
bool UVCamBlueprintFunctionLibrary::OpenLevelSequence(ULevelSequence * LevelSequence)
```

AST · строки 73–80

```
75 Ветка препроцессора — #if WITH_EDITOR
76   Возвращает ULevelSequenceEditorBlueprintLibrary::OpenLevelSequence(LevelSequence)
77   Ветка препроцессора — #else
78     Возвращает false
```

<a id="sym-914915"></a>

## UVCamBlueprintFunctionLibrary::PlayCurrentLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 82 · function

```
void UVCamBlueprintFunctionLibrary::PlayCurrentLevelSequence()
```

AST · строки 82–87

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Вызывает ULevelSequenceEditorBlueprintLibrary::Play()
```

<a id="sym-914916"></a>

## UVCamBlueprintFunctionLibrary::PauseCurrentLevelSequence

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 89 · function

```
void UVCamBlueprintFunctionLibrary::PauseCurrentLevelSequence()
```

AST · строки 89–94

```
91 Ветка препроцессора — #if WITH_EDITOR
92   Вызывает ULevelSequenceEditorBlueprintLibrary::Pause()
```

<a id="sym-914917"></a>

## UVCamBlueprintFunctionLibrary::SetCurrentLevelSequenceCurrentFrame

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 96 · function

```
void UVCamBlueprintFunctionLibrary::SetCurrentLevelSequenceCurrentFrame(int32 NewFrame)
```

AST · строки 96–104

```
98 Ветка препроцессора — #if WITH_EDITOR
99   Объявляет — FMovieSceneSequencePlaybackParams Params(FFrameTime(NewFrame), EUpdatePositionMethod::Play);
101   Вызывает ULevelSequenceEditorBlueprintLibrary::SetGlobalPosition(Params)
```

<a id="sym-914918"></a>

## UVCamBlueprintFunctionLibrary::GetCurrentLevelSequenceCurrentFrame

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 106 · function

```
int32 UVCamBlueprintFunctionLibrary::GetCurrentLevelSequenceCurrentFrame()
```

AST · строки 106–114

```
108 Ветка препроцессора — #if WITH_EDITOR
109   Объявляет — FMovieSceneSequencePlaybackParams Position = ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition();
110   Возвращает Position.Frame.FloorToFrame().Value
111   Ветка препроцессора — #else
112     Возвращает 0
```

<a id="sym-914919"></a>

## UVCamBlueprintFunctionLibrary::GetLevelSequenceLengthInFrames

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 116 · function

```
int32 UVCamBlueprintFunctionLibrary::GetLevelSequenceLengthInFrames(const ULevelSequence * LevelSequence)
```

AST · строки 116–127

```
118 Если (LevelSequence)
120   Объявляет — int32 SequenceLowerBound = LevelSequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue().Value;
121   Объявляет — int32 SequenceUpperBound = LevelSequence->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue().Value;
122   Объявляет — int32 Length = SequenceUpperBound - SequenceLowerBound;
123   Возвращает ConvertFrameTime(Length, LevelSequence->GetMovieScene()->GetTickResolution(), LevelSequence->GetMovieScene()->GetDisplayRate()).FloorToFrame().Value
126 Возвращает 0
```

<a id="sym-914920"></a>

## UVCamBlueprintFunctionLibrary::TimecodeToFrameAmount

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 129 · function

```
int32 UVCamBlueprintFunctionLibrary::TimecodeToFrameAmount(FTimecode Timecode,const FFrameRate & InFrameRate)
```

AST · строки 129–133

```
131 Возвращает Timecode.ToFrameNumber(InFrameRate).Value
```

<a id="sym-914921"></a>

## UVCamBlueprintFunctionLibrary::GetLevelSequenceFrameAsTimecode

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 135 · function

```
FTimecode UVCamBlueprintFunctionLibrary::GetLevelSequenceFrameAsTimecode(const ULevelSequence * LevelSequence,int32 InFrame)
```

AST · строки 135–143

```
137 Если (LevelSequence)
139   Возвращает FTimecode::FromFrameNumber(InFrame, LevelSequence->GetMovieScene()->GetDisplayRate())
142 Возвращает FTimecode()
```

<a id="sym-914922"></a>

## UVCamBlueprintFunctionLibrary::GetLevelSequenceFrameAsTimecodeWithoutObject

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 145 · function

```
FTimecode UVCamBlueprintFunctionLibrary::GetLevelSequenceFrameAsTimecodeWithoutObject(const FFrameRate DisplayRate,int32 InFrame)
```

Возвращает результат FTimecode::FromFrameNumber с аргументами InFrame, DisplayRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FTimecode::FromFrameNumber(InFrame, DisplayRate)
```

<a id="sym-914923"></a>

## UVCamBlueprintFunctionLibrary::IsCurrentLevelSequencePlaying

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 150 · function

```
bool UVCamBlueprintFunctionLibrary::IsCurrentLevelSequencePlaying()
```

AST · строки 150–157

```
152 Ветка препроцессора — #if WITH_EDITOR
153   Возвращает ULevelSequenceEditorBlueprintLibrary::IsPlaying()
154   Ветка препроцессора — #else
155     Возвращает false
```

<a id="sym-914924"></a>

## UVCamBlueprintFunctionLibrary::ImportSnapshotTexture

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 159 · function

```
UTexture * UVCamBlueprintFunctionLibrary::ImportSnapshotTexture(FString FileName,FString SubFolderName,FString AbsolutePathPackage)
```

AST · строки 159–166

```
161 Ветка препроцессора — #if WITH_EDITOR
162   Возвращает UVPUtilitiesEditorBlueprintLibrary::ImportSnapshotTexture(FileName, SubFolderName, AbsolutePathPackage)
163   Ветка препроцессора — #else
164     Возвращает nullptr
```

<a id="sym-914925"></a>

## UVCamBlueprintFunctionLibrary::EditorSaveAsset

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 168 · function

```
bool UVCamBlueprintFunctionLibrary::EditorSaveAsset(FString AssetPath)
```

AST · строки 168–175

```
170 Ветка препроцессора — #if WITH_EDITOR
171   Возвращает UEditorAssetLibrary::SaveAsset(AssetPath, true)
172   Ветка препроцессора — #else
173     Возвращает false
```

<a id="sym-914926"></a>

## UVCamBlueprintFunctionLibrary::EditorLoadAsset

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 177 · function

```
UObject * UVCamBlueprintFunctionLibrary::EditorLoadAsset(FString AssetPath)
```

AST · строки 177–184

```
179 Ветка препроцессора — #if WITH_EDITOR
180   Возвращает UEditorAssetLibrary::LoadAsset(AssetPath)
181   Ветка препроцессора — #else
182     Возвращает nullptr
```

<a id="sym-914927"></a>

## UVCamBlueprintFunctionLibrary::ModifyObjectMetadataTags

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 186 · function

```
void UVCamBlueprintFunctionLibrary::ModifyObjectMetadataTags(UObject * InObject,FName InTag,FString InValue)
```

AST · строки 186–195

```
188 Ветка препроцессора — #if WITH_EDITOR
189   Если (InObject)
191     Вызывает UEditorAssetLibrary::SetMetadataTag(InObject, InTag, InValue)
```

<a id="sym-914928"></a>

## UVCamBlueprintFunctionLibrary::GetObjectMetadataTags

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 197 · function

```
TMap<FName,FString> UVCamBlueprintFunctionLibrary::GetObjectMetadataTags(UObject * InObject)
```

AST · строки 197–208

```
200 Ветка препроцессора — #if WITH_EDITOR
201   Если (InObject)
203     Возвращает UEditorAssetLibrary::GetMetadataTagValues(InObject)
206 Возвращает TMap<FName, FString>()
```

<a id="sym-914929"></a>

## UVCamBlueprintFunctionLibrary::SortAssetsByTimecodeAssetData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 210 · function

```
TArray<FAssetData> UVCamBlueprintFunctionLibrary::SortAssetsByTimecodeAssetData(TArray<FAssetData> LevelSequenceAssetData)
```

AST · строки 210–250

```
212 Объявляет — TArray<FAssetData> SortedTimecodeArray = LevelSequenceAssetData;
216 Вызывает SortedTimecodeArray.Sort([](const FAssetData& LevelSequence1AssetData, const FAssetData& LevelSequence2AssetData) { FString LevelSequence1TimestampTagValue; bool bFoundLevelSequence1Tag = LevelSequence1AssetData.GetTagValue(UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Timestamp(), LevelSequence1TimestampTagValue); FString LevelSequence2TimestampTagValue; bool bFoundLevelSequence2Tag = LevelSequence2AssetData.GetTagValue(UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Timestamp(), LevelSequence2TimestampTagValue); if (bFoundLevelSequence1Tag && bFoundLevelSequence2Tag) { FDateTime LevelSequence1TimeStamp; FDateTime LevelSequence2TimeStamp; FDateTime::Parse(LevelSequence1TimestampTagValue, LevelSequence1TimeStamp); FDateTime::Parse(LevelSequence2TimestampTagValue, LevelSequence2TimeStamp); return LevelSequence1TimeStamp > LevelSequence2TimeStamp; } //Handle cases in which valid metadata is found on one but not the another. else if (bFoundLevelSequence1Tag == false && bFoundLevelSequence2Tag == true) { return false; } else if (bFoundLevelSequence1Tag == true && bFoundLevelSequence2Tag == false) { return true; } return false; })
249 Возвращает SortedTimecodeArray
```

<a id="sym-914930"></a>

## UVCamBlueprintFunctionLibrary::SortAssetsByTimecodeAssetData::__anon216183350102

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 217 · function

```
UVCamBlueprintFunctionLibrary::SortAssetsByTimecodeAssetData::__anon216183350102(const FAssetData& LevelSequence1AssetData, const FAssetData& LevelSequence2AssetData)
```

Лямбда AST · строки 217–247

```
216 Захват лямбды — []
218 Объявляет — FString LevelSequence1TimestampTagValue;
219 Объявляет — bool bFoundLevelSequence1Tag = LevelSequence1AssetData.GetTagValue(UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Timestamp(), LevelSequence1TimestampTagValue);
221 Объявляет — FString LevelSequence2TimestampTagValue;
222 Объявляет — bool bFoundLevelSequence2Tag = LevelSequence2AssetData.GetTagValue(UTakeMetaDataTagsFunctionLibrary::GetTakeMetaDataTag_Timestamp(), LevelSequence2TimestampTagValue);
225 Если (bFoundLevelSequence1Tag && bFoundLevelSequence2Tag)
227   Объявляет — FDateTime LevelSequence1TimeStamp;
228   Объявляет — FDateTime LevelSequence2TimeStamp;
229   Вызывает FDateTime::Parse(LevelSequence1TimestampTagValue, LevelSequence1TimeStamp)
230   Вызывает FDateTime::Parse(LevelSequence2TimestampTagValue, LevelSequence2TimeStamp)
231   Возвращает LevelSequence1TimeStamp > LevelSequence2TimeStamp
235 Иначе
235   Если (bFoundLevelSequence1Tag == false && bFoundLevelSequence2Tag == true)
237     Возвращает false
240   Иначе
240     Если (bFoundLevelSequence1Tag == true && bFoundLevelSequence2Tag == false)
242       Возвращает true
245 Возвращает false
```

<a id="sym-914931"></a>

## UVCamBlueprintFunctionLibrary::PilotActor

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 252 · function

```
void UVCamBlueprintFunctionLibrary::PilotActor(AActor * SelectedActor)
```

AST · строки 252–276

```
254 Ветка препроцессора — #if WITH_EDITOR
255   Если (SelectedActor)
257     Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
259     Если (LevelEditorSubsystem)
261       Вызывает LevelEditorSubsystem->PilotLevelActor(SelectedActor)
263       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
264       Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
265       Если (LevelEditor)
267         Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditor->GetActiveViewportInterface();
268         Если (ActiveLevelViewport && !ActiveLevelViewport->IsLockedCameraViewEnabled())
270           Вызывает ActiveLevelViewport->ToggleActorPilotCameraView()
```

<a id="sym-914932"></a>

## UVCamBlueprintFunctionLibrary::UpdatePostProcessSettingsForCapture

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 278 · function

```
bool UVCamBlueprintFunctionLibrary::UpdatePostProcessSettingsForCapture(USceneCaptureComponent2D * CaptureComponent,float DepthOfField,float FStopValue)
```

AST · строки 278–293

```
280 Если (CaptureComponent)
282   Объявляет — FPostProcessSettings NewCapturePostProcessSettings = CaptureComponent->PostProcessSettings;
283   Записывает в NewCapturePostProcessSettings.bOverride_DepthOfFieldFstop значение true
284   Записывает в NewCapturePostProcessSettings.bOverride_DepthOfFieldFocalDistance значение true
286   Записывает в NewCapturePostProcessSettings.DepthOfFieldFstop значение FStopValue
287   Записывает в NewCapturePostProcessSettings.DepthOfFieldFocalDistance значение DepthOfField
289   Записывает в CaptureComponent->PostProcessSettings значение NewCapturePostProcessSettings
290   Возвращает true
292 Возвращает false
```

<a id="sym-914933"></a>

## UVCamBlueprintFunctionLibrary::GetDisplayRate

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 295 · function

```
FFrameRate UVCamBlueprintFunctionLibrary::GetDisplayRate(ULevelSequence * LevelSequence)
```

AST · строки 295–302

```
297 Если (LevelSequence)
299   Возвращает LevelSequence->GetMovieScene()->GetDisplayRate()
301 Возвращает FFrameRate()
```

<a id="sym-914934"></a>

## UVCamBlueprintFunctionLibrary::ConvertStringToFrameRate

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 304 · function

```
FFrameRate UVCamBlueprintFunctionLibrary::ConvertStringToFrameRate(FString InFrameRateString)
```

AST · строки 304–314

```
306 Объявляет — TValueOrError<FFrameRate, FExpressionError> ParseResult = ParseFrameRate(*InFrameRateString);
307 Если (ParseResult.IsValid())
309   Возвращает ParseResult.GetValue()
311 Иначе
312   Возвращает FFrameRate()
```

<a id="sym-914935"></a>

## UVCamBlueprintFunctionLibrary::CallFunctionByName

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 316 · function

```
bool UVCamBlueprintFunctionLibrary::CallFunctionByName(UObject * ObjPtr,FName FunctionName)
```

AST · строки 316–328

```
318 Если (ObjPtr)
320   Если (UFunction* Function = ObjPtr->FindFunction(FunctionName))
322     Вызывает ObjPtr->ProcessEvent(Function, nullptr)
323     Возвращает true
325   Возвращает false
327 Возвращает false
```

<a id="sym-914936"></a>

## UVCamBlueprintFunctionLibrary::CalculateAutoFocusDistance

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 330 · function

```
float UVCamBlueprintFunctionLibrary::CalculateAutoFocusDistance(FVector2D ReticlePosition,UCineCameraComponent * CineCamera)
```

AST · строки 330–352

```
332 Если (!CineCamera)
334   Возвращает 0.0f
337 Объявляет — float MaxFocusTraceDistance = 1000000.0f;
338 Объявляет — FVector TraceDirection;
339 Объявляет — FVector CameraWorldLocation;
340 Если (!DeprojectScreenToWorld(ReticlePosition, CameraWorldLocation, TraceDirection))
342   Возвращает 0.0f
345 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(UpdateAutoFocus), true);
347 Объявляет — const FVector TraceEnd = CameraWorldLocation + TraceDirection * MaxFocusTraceDistance;
348 Объявляет — FHitResult Hit;
349 Объявляет — const bool bHit = CineCamera->GetWorld()->LineTraceSingleByChannel(Hit, CameraWorldLocation, TraceEnd, ECC_Visibility, TraceParams);
351 Возвращает (bHit) ? Hit.Distance : MaxFocusTraceDistance
```

<a id="sym-914937"></a>

## UVCamBlueprintFunctionLibrary::EditorSetGameView

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 355 · function

```
void UVCamBlueprintFunctionLibrary::EditorSetGameView(bool bIsToggled)
```

AST · строки 355–370

```
357 Ветка препроцессора — #if WITH_EDITOR
359   Если (!GEditor || GEditor->IsPlaySessionInProgress())
361     Завершает вызов без значения
363   Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
365   Если (LevelEditorSubsystem)
367     Возвращает LevelEditorSubsystem->EditorSetGameView(bIsToggled)
```

<a id="sym-914938"></a>

## UVCamBlueprintFunctionLibrary::EnableDebugFocusPlane

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 372 · function

```
void UVCamBlueprintFunctionLibrary::EnableDebugFocusPlane(UCineCameraComponent * CineCamera,bool bEnabled)
```

AST · строки 372–381

```
374 Ветка препроцессора — #if WITH_EDITOR
375   Если (!CineCamera)
377     Завершает вызов без значения
379   Записывает в CineCamera->FocusSettings.bDrawDebugFocusPlane значение bEnabled
```

<a id="sym-914939"></a>

## UVCamBlueprintFunctionLibrary::GetNextUndoDescription

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 383 · function

```
FString UVCamBlueprintFunctionLibrary::GetNextUndoDescription()
```

AST · строки 383–393

```
385 Ветка препроцессора — #if WITH_EDITOR
386   Если (GEditor != nullptr && GEditor->Trans != nullptr)
388     Возвращает GEditor->Trans->GetUndoContext().Title.ToString()
392 Возвращает ""
```

<a id="sym-914940"></a>

## UVCamBlueprintFunctionLibrary::CopyToCineCameraActor

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 395 · function

```
bool UVCamBlueprintFunctionLibrary::CopyToCineCameraActor(UCineCameraComponent * SourceCameraComponent,ACineCameraActor * TargetCameraActor)
```

AST · строки 395–415

```
397 Если (!(IsValid(SourceCameraComponent) && IsValid(TargetCameraActor) && IsValid(TargetCameraActor->GetCineCameraComponent())))
399   Возвращает false
403 Если (const USceneComponent* SourceAttachment = SourceCameraComponent->GetAttachParent())
405   Вызывает TargetCameraActor->SetActorTransform(SourceAttachment->GetComponentTransform())
409 Объявляет — UCineCameraComponent* TargetCameraComponent = TargetCameraActor->GetCineCameraComponent();
410 Вызывает UEngine::CopyPropertiesForUnrelatedObjects(SourceCameraComponent, TargetCameraComponent)
412 Вызывает TargetCameraActor->UpdateComponentTransforms()
414 Возвращает true
```

<a id="sym-914941"></a>

## UVCamBlueprintFunctionLibrary::SetActorLabel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 417 · function

```
void UVCamBlueprintFunctionLibrary::SetActorLabel(AActor * Actor,const FString & NewActorLabel)
```

AST · строки 417–425

```
419 Ветка препроцессора — #if WITH_EDITOR
420   Если (Actor)
422     Вызывает Actor->SetActorLabel(NewActorLabel)
```

<a id="sym-914942"></a>

## UVCamBlueprintFunctionLibrary::IsTakeRecorderPanelOpen

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 427 · function

```
bool UVCamBlueprintFunctionLibrary::IsTakeRecorderPanelOpen()
```

AST · строки 427–434

```
429 Ветка препроцессора — #if WITH_EDITOR
430   Возвращает IsValid(UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel())
431   Ветка препроцессора — #else
432     Возвращает false
```

<a id="sym-914943"></a>

## UVCamBlueprintFunctionLibrary::TryOpenTakeRecorderPanel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 436 · function

```
bool UVCamBlueprintFunctionLibrary::TryOpenTakeRecorderPanel()
```

AST · строки 436–443

```
438 Ветка препроцессора — #if WITH_EDITOR
439   Возвращает IsValid(UTakeRecorderBlueprintLibrary::OpenTakeRecorderPanel())
440   Ветка препроцессора — #else
441     Возвращает false
```

<a id="sym-914944"></a>

## UVCamBlueprintFunctionLibrary::IsRecording

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 445 · function

```
bool UVCamBlueprintFunctionLibrary::IsRecording()
```

AST · строки 445–452

```
447 Ветка препроцессора — #if WITH_EDITOR
448   Возвращает UTakeRecorderBlueprintLibrary::IsRecording()
449   Ветка препроцессора — #else
450     Возвращает false
```

<a id="sym-914945"></a>

## UVCamBlueprintFunctionLibrary::SetOnTakeRecorderSlateChanged

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 454 · function

```
void UVCamBlueprintFunctionLibrary::SetOnTakeRecorderSlateChanged(FOnTakeRecorderSlateChanged_VCam OnTakeRecorderSlateChanged)
```

AST · строки 454–461

```
456 Ветка препроцессора — #if WITH_EDITOR
457   Объявляет — FScriptDelegate Delegate;
458   Вызывает Delegate.BindUFunction(OnTakeRecorderSlateChanged.GetUObject(), OnTakeRecorderSlateChanged.GetFunctionName())
459   Вызывает UTakesCoreBlueprintLibrary::SetOnTakeRecorderSlateChanged(UTakesCoreBlueprintLibrary::FOnTakeRecorderSlateChanged(Delegate))
```

<a id="sym-914946"></a>

## UE::VirtualCamera::Private::DeprojectScreenToWorld

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 466 · function

```
bool UE::VirtualCamera::Private::DeprojectScreenToWorld(const TSharedPtr<SLevelViewport> & ActiveLevelViewport,const FVector2D & InScreenPosition,FVector & OutWorldPosition,FVector & OutWorldDirection)
```

AST · строки 466–486

```
468 Если (ActiveLevelViewport.IsValid() && ActiveLevelViewport->GetActiveViewport())
470   Объявляет — FViewport* ActiveViewport = ActiveLevelViewport->GetActiveViewport();
471   Объявляет — FLevelEditorViewportClient& LevelViewportClient = ActiveLevelViewport->GetLevelViewportClient();
472   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ActiveViewport, LevelViewportClient.GetScene(), LevelViewportClient.EngineShowFlags) .SetRealtimeUpdate(true));
477   Объявляет — FSceneView* View = LevelViewportClient.CalcSceneView(&ViewFamily);
479   Объявляет — const FIntPoint ViewportSize = ActiveViewport->GetSizeXY();
480   Объявляет — const FIntRect ViewRect = FIntRect(0, 0, ViewportSize.X, ViewportSize.Y);
481   Объявляет — const FMatrix InvViewProjectionMatrix = View->ViewMatrices.GetClipToWorld();
482   Вызывает FSceneView::DeprojectScreenToWorld(InScreenPosition, ViewRect, InvViewProjectionMatrix, OutWorldPosition, OutWorldDirection)
483   Возвращает true
485 Возвращает false
```

<a id="sym-914947"></a>

## UVCamBlueprintFunctionLibrary::DeprojectScreenToWorld

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 490 · function

```
bool UVCamBlueprintFunctionLibrary::DeprojectScreenToWorld(const FVector2D & InScreenPosition,FVector & OutWorldPosition,FVector & OutWorldDirection)
```

AST с фрагментами · строки 490–522

```
492 Объявляет — FName LevelEditorName(TEXT("LevelEditor"));
493 Объявляет — bool bSuccess = false;
495 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
497   Если (Context.WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Game)
499     Объявляет — APlayerController* PC = Context.OwningGameInstance->GetFirstLocalPlayerController(Context.World());
500     Если (PC)
502       Обновляет bSuccess операцией |= с PC->DeprojectScreenPositionToWorld(InScreenPosition.X, InScreenPosition.Y, OutWorldPosition, OutWorldDirection)
503       Выходит из ближайшего цикла или switch — break;
506   Ветка препроцессора — #if WITH_EDITOR
507     Объявляет — else if (Context.WorldType == EWorldType::Editor)
509     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorName);
510     Объявляет — const TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
511     Записывает в bSuccess значение UE::VirtualCamera::Private::DeprojectScreenToWorld(ActiveLevelViewport, InScreenPosition, OutWorldPosition, OutWorldDirection)
516 Если (!bSuccess)
518   Записывает в OutWorldPosition значение FVector::ZeroVector
519   Записывает в OutWorldDirection значение FVector::ZeroVector
521 Возвращает bSuccess
```

<a id="sym-914948"></a>

## UVCamBlueprintFunctionLibrary::DeprojectScreenToWorldByViewport

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 524 · function

```
bool UVCamBlueprintFunctionLibrary::DeprojectScreenToWorldByViewport(const FVector2D & InScreenPosition,EVCamTargetViewportID TargetViewport,FVector & OutWorldPosition,FVector & OutWorldDirection)
```

AST · строки 524–539

```
526 Объявляет — bool bSuccess = false;
528 Ветка препроцессора — #if WITH_EDITOR
529   Объявляет — const TSharedPtr<SLevelViewport> Viewport = UE::VCamCore::GetLevelViewport(TargetViewport);
530   Записывает в bSuccess значение UE::VirtualCamera::Private::DeprojectScreenToWorld(Viewport, InScreenPosition, OutWorldPosition, OutWorldDirection)
533 Если (!bSuccess)
535   Записывает в OutWorldPosition значение FVector::ZeroVector
536   Записывает в OutWorldDirection значение FVector::ZeroVector
538 Возвращает false
```

<a id="sym-914949"></a>

## UE::VirtualCamera::Private::GetProxyMap

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 553 · function

```
TTuple<int32,int32,TArray<HHitProxy * >> UE::VirtualCamera::Private::GetProxyMap(FViewport & Viewport,const FVector2D & InScreenPosition,const uint32 HitProxySize)
```

AST · строки 553–582

```
557 Объявляет — int32 MinX = InScreenPosition.X - HitProxySize;
558 Объявляет — int32 MinY = InScreenPosition.Y - HitProxySize;
559 Объявляет — int32 MaxX = InScreenPosition.X + HitProxySize;
560 Объявляет — int32 MaxY = InScreenPosition.Y + HitProxySize;
563 Объявляет — const FIntPoint ViewportSize = Viewport.GetSizeXY();
564 Записывает в MinX значение FMath::Clamp(MinX, 0, ViewportSize.X - 1)
565 Записывает в MinY значение FMath::Clamp(MinY, 0, ViewportSize.Y - 1)
566 Записывает в MaxX значение FMath::Clamp(MaxX, 0, ViewportSize.X - 1)
567 Записывает в MaxY значение FMath::Clamp(MaxY, 0, ViewportSize.Y - 1)
569 Объявляет — int32 TestSizeX = MaxX - MinX + 1;
570 Объявляет — int32 TestSizeY = MaxY - MinY + 1;
571 Объявляет — TArray<HHitProxy*> Result;
573 Если (TestSizeX <= 0 || TestSizeY <= 0)
575   Возвращает { TestSizeX, TestSizeY, Result }
578 Объявляет — const FIntRect QueryRect(MinX, MinY, MaxX + 1, MaxY + 1);
579 Вызывает Viewport.InvalidateHitProxy()
580 Вызывает Viewport.GetHitProxyMap(QueryRect, Result)
581 Возвращает { TestSizeX, TestSizeY, Result }
```

<a id="sym-914950"></a>

## UE::VirtualCamera::Private::EnumerateHitProxies

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 585 · function

```
void UE::VirtualCamera::Private::EnumerateHitProxies(FViewport & Viewport,const FVector2D & InScreenPosition,const uint32 HitProxySize,TFunctionRef<EBreakBehaviour (const UPrimitiveComponent & Component)> Callback)
```

AST · строки 585–631

```
592 Объявляет — auto[TestSizeX, TestSizeY, ProxyMap] = GetProxyMap(Viewport, InScreenPosition, HitProxySize);
593 Если (ProxyMap.IsEmpty())
595   Завершает вызов без значения
598 Объявляет — const auto ProcessProxy = [&Callback](HHitProxy* Proxy) -> EBreakBehaviour { if (Proxy && Proxy->IsA(HActor::StaticGetType())) { HActor* ActorProxy = static_cast<HActor*>(Proxy); const UPrimitiveComponent* Component = ActorProxy->PrimComponent; if (Component) { return Callback(*Component); } } return EBreakBehaviour::Continue; };
614 Объявляет — const int32 CenterIndex = TestSizeY/2 * TestSizeX + TestSizeX/2;
615 Если (ProcessProxy(ProxyMap[CenterIndex]) == EBreakBehaviour::Break)
617   Завершает вызов без значения
620 Цикл — for (int32 TestY = 0;TestY < TestSizeY; TestY++)
622   Цикл — for (int32 TestX = 0;TestX < TestSizeX; TestX++)
624     Объявляет — HHitProxy* HitProxy = ProxyMap[TestY * TestSizeX + TestX];
625     Если (ProcessProxy(HitProxy) == EBreakBehaviour::Break)
627       Завершает вызов без значения
```

<a id="sym-914951"></a>

## UE::VirtualCamera::Private::EnumerateHitProxies::__anon216183350202

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 599 · function

```
EBreakBehaviour UE::VirtualCamera::Private::EnumerateHitProxies::__anon216183350202(HHitProxy* Proxy)
```

Лямбда AST · строки 599–611

```
598 Захват лямбды — [&Callback]
600 Если (Proxy && Proxy->IsA(HActor::StaticGetType()))
602   Объявляет — HActor* ActorProxy = static_cast<HActor*>(Proxy);
603   Объявляет — const UPrimitiveComponent* Component = ActorProxy->PrimComponent;
604   Если (Component)
606     Возвращает Callback(*Component)
610 Возвращает EBreakBehaviour::Continue
```

<a id="sym-914952"></a>

## UE::VirtualCamera::Private::PassesFilters

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 633 · function

```
bool UE::VirtualCamera::Private::PassesFilters(const UPrimitiveComponent & Component,const FVCamTraceHitProxyQueryParams & Params)
```

AST · строки 633–636

```
635 Возвращает !Params.IgnoredActors.Contains(Component.GetOwner())
```

<a id="sym-914953"></a>

## UVCamBlueprintFunctionLibrary::MultiTraceHitProxyOnViewport

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 639 · function

```
bool UVCamBlueprintFunctionLibrary::MultiTraceHitProxyOnViewport(const FVector2D & InScreenPosition,EVCamTargetViewportID InTargetViewport,FVCamTraceHitProxyQueryParams InQueryParams,TArray<FVCamTraceHitProxyResult> & Result)
```

AST · строки 639–684

```
648 Ветка препроцессора — #if WITH_EDITOR
649   Объявляет — const TSharedPtr<SLevelViewport> ViewportWidget = UE::VCamCore::GetLevelViewport(InTargetViewport);
650   Объявляет — const TSharedPtr<FSceneViewport> Viewport = ViewportWidget ? ViewportWidget->GetSceneViewport() : nullptr;
651   Если (!Viewport)
653     Возвращает false
656   Объявляет — using namespace UE::VirtualCamera::Private;
657   Объявляет — TArray<FVCamTraceHitProxyResult> HitResults;
658   Вызывает EnumerateHitProxies(*Viewport, InScreenPosition, FMath::Max(InQueryParams.HitProxySize, 0), [&InQueryParams, &HitResults](const UPrimitiveComponent& Component) { if (PassesFilters(Component, InQueryParams)) { // Component is in a HActor proxy, which keeps a const reference. We cannot safely use const_cast without invoking undefined behavior. // Hence we must resort to this runtime search hack. TArray<UActorComponent*> Components = Component.GetOwner()->GetComponents().Array(); UActorComponent** UnconstComponent = Components.FindByPredicate([&Component](const UActorComponent* OwnedComponent){ return &Component == OwnedComponent; }); if (ensure(UnconstComponent)) { UPrimitiveComponent* UnconstPrimitive = Cast<UPrimitiveComponent>(*UnconstComponent); HitResults.AddUnique({ UnconstPrimitive->GetOwner(), UnconstPrimitive }); } } return EBreakBehaviour::Continue; })
676   Если (!HitResults.IsEmpty())
678     Записывает в Result значение MoveTemp(HitResults)
680   Возвращает !Result.IsEmpty()
681   Ветка препроцессора — #else
682     Возвращает false
```

<a id="sym-914954"></a>

## UVCamBlueprintFunctionLibrary::MultiTraceHitProxyOnViewport::__anon216183350302

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 659 · function

```
UVCamBlueprintFunctionLibrary::MultiTraceHitProxyOnViewport::__anon216183350302(const UPrimitiveComponent& Component)
```

Лямбда AST · строки 659–674

```
658 Захват лямбды — [&InQueryParams, &HitResults]
660 Если (PassesFilters(Component, InQueryParams))
664   Объявляет — TArray<UActorComponent*> Components = Component.GetOwner()->GetComponents().Array();
665   Объявляет — UActorComponent** UnconstComponent = Components.FindByPredicate([&Component](const UActorComponent* OwnedComponent){ return &Component == OwnedComponent; });
666   Если (ensure(UnconstComponent))
668     Объявляет — UPrimitiveComponent* UnconstPrimitive = Cast<UPrimitiveComponent>(*UnconstComponent);
669     Вызывает HitResults.AddUnique({ UnconstPrimitive->GetOwner(), UnconstPrimitive })
673 Возвращает EBreakBehaviour::Continue
```

<a id="sym-914955"></a>

## UVCamBlueprintFunctionLibrary::MultiTraceHitProxyOnViewport::__anon216183350302::__anon216183350402

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 665 · function

```
UVCamBlueprintFunctionLibrary::MultiTraceHitProxyOnViewport::__anon216183350302::__anon216183350402(const UActorComponent* OwnedComponent)
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [&Component]
665 Возвращает &Component == OwnedComponent
```

<a id="sym-914956"></a>

## UVCamBlueprintFunctionLibrary::GetBoundObjects

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 686 · function

```
TArray<UObject * > UVCamBlueprintFunctionLibrary::GetBoundObjects(FMovieSceneObjectBindingID CameraBindingID)
```

AST · строки 686–693

```
688 Объявляет — TArray<UObject*> BoundObjectsArray;
689 Ветка препроцессора — #if WITH_EDITOR
690   Записывает в BoundObjectsArray значение ULevelSequenceEditorBlueprintLibrary::GetBoundObjects(CameraBindingID)
692 Возвращает BoundObjectsArray
```

<a id="sym-914957"></a>

## UVCamBlueprintFunctionLibrary::GetPlaybackSpeed

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 695 · function

```
float UVCamBlueprintFunctionLibrary::GetPlaybackSpeed()
```

AST · строки 695–705

```
697 Ветка препроцессора — #if WITH_EDITOR
698   Объявляет — TWeakPtr<ISequencer> Sequencer = GetSequencer();
699   Если (Sequencer.IsValid())
701     Возвращает Sequencer.Pin()->GetPlaybackSpeed()
704 Возвращает 0.0f
```

<a id="sym-914958"></a>

## UVCamBlueprintFunctionLibrary::SetPlaybackSpeed

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 707 · function

```
void UVCamBlueprintFunctionLibrary::SetPlaybackSpeed(float Value)
```

AST · строки 707–716

```
709 Ветка препроцессора — #if WITH_EDITOR
710   Объявляет — TWeakPtr<ISequencer> Sequencer = GetSequencer();
711   Если (Sequencer.IsValid())
713     Вызывает Sequencer.Pin()->SetPlaybackSpeed(Value)
```

<a id="sym-914959"></a>

## UVCamBlueprintFunctionLibrary::IsAssetDirty

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 718 · function

```
bool UVCamBlueprintFunctionLibrary::IsAssetDirty(const FAssetData & AssetData)
```

AST · строки 718–729

```
720 Если (AssetData.IsAssetLoaded())
722   Объявляет — UPackage* Package = AssetData.GetPackage();
723   Если (Package && Package->IsDirty())
725     Возвращает true
728 Возвращает false
```

<a id="sym-914960"></a>

## UVCamBlueprintFunctionLibrary::SetCameraOverscan

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 731 · function

```
void UVCamBlueprintFunctionLibrary::SetCameraOverscan(UCineCameraComponent * InCameraComponent,const FVector4f & InAsymmetricOverscan,bool bScaleResolution)
```

AST · строки 731–738

```
733 Если (InCameraComponent)
735   Записывает в InCameraComponent->AsymmetricOverscan значение InAsymmetricOverscan
736   Записывает в InCameraComponent->bScaleResolutionWithOverscan значение bScaleResolution
```

<a id="sym-914961"></a>

## UVCamBlueprintFunctionLibrary::ClearCameraOverscan

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 740 · function

```
void UVCamBlueprintFunctionLibrary::ClearCameraOverscan(UCineCameraComponent * InCameraComponent)
```

AST · строки 740–747

```
742 Если (InCameraComponent)
744   Записывает в InCameraComponent->AsymmetricOverscan значение FVector4f::Zero()
745   Записывает в InCameraComponent->bScaleResolutionWithOverscan значение false
```

<a id="sym-914962"></a>

## UVCamBlueprintFunctionLibrary::GetSequencer

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/FunctionLibraries/VCamBlueprintFunctionLibrary.cpp, строка 750 · function

```
TWeakPtr<ISequencer> UVCamBlueprintFunctionLibrary::GetSequencer()
```

AST · строки 750–765

```
752 Если (!GEditor)
754   Возвращает nullptr
757 Если (ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence())
759   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
760   Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(LevelSequence, false);
761   Объявляет — const ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
762   Возвращает LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
764 Возвращает nullptr
```

<a id="sym-914963"></a>

## UE::VirtualCamera::MigrationDetail::__anon1e87c3b60102

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 27 · function

```
UE::VirtualCamera::MigrationDetail::__anon1e87c3b60102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Вызывает UVCamTakesMetaDataMigration::SLOW_MigrateAllVCamTakesMetaDataInProject()
```

<a id="sym-914964"></a>

## UVCamTakesMetaDataMigration::GetIsNoGood

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 34 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetIsNoGood(ULevelSequence * InLevelSequence,bool & bOutNoGood)
```

AST · строки 34–51

```
36 Если (ULevelSequenceShotMetaDataLibrary::GetIsNoGood(InLevelSequence, bOutNoGood))
38   Возвращает true
41 Ветка препроцессора — #if WITH_EDITOR
42   Объявляет — const UVirtualCameraClipsMetaData* MetaData = InLevelSequence ? InLevelSequence->FindMetaData<UVirtualCameraClipsMetaData>() : nullptr;
43   Если (MetaData)
45     Записывает в bOutNoGood значение MetaData->GetIsNoGood()
46     Возвращает true
50 Возвращает false
```

<a id="sym-914965"></a>

## UVCamTakesMetaDataMigration::GetIsFlagged

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 55 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetIsFlagged(ULevelSequence * InLevelSequence,bool & bOutIsFlagged)
```

AST · строки 55–72

```
57 Если (ULevelSequenceShotMetaDataLibrary::GetIsFlagged(InLevelSequence, bOutIsFlagged))
59   Возвращает true
62 Ветка препроцессора — #if WITH_EDITOR
63   Объявляет — const UVirtualCameraClipsMetaData* MetaData = InLevelSequence ? InLevelSequence->FindMetaData<UVirtualCameraClipsMetaData>() : nullptr;
64   Если (MetaData)
66     Записывает в bOutIsFlagged значение MetaData->GetIsFlagged()
67     Возвращает true
71 Возвращает false
```

<a id="sym-914966"></a>

## UVCamTakesMetaDataMigration::GetFavoriteLevel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 76 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetFavoriteLevel(ULevelSequence * InLevelSequence,int32 & OutFavoriteLevel)
```

AST · строки 76–93

```
78 Если (ULevelSequenceShotMetaDataLibrary::GetFavoriteRating(InLevelSequence, OutFavoriteLevel))
80   Возвращает true
83 Ветка препроцессора — #if WITH_EDITOR
84   Объявляет — const UVirtualCameraClipsMetaData* MetaData = InLevelSequence ? InLevelSequence->FindMetaData<UVirtualCameraClipsMetaData>() : nullptr;
85   Если (MetaData)
87     Записывает в OutFavoriteLevel значение MetaData->GetFavoriteLevel()
88     Возвращает true
92 Возвращает false
```

<a id="sym-914967"></a>

## UVCamTakesMetaDataMigration::GetIsNoGoodByAssetData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 97 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetIsNoGoodByAssetData(const FAssetData & InAssetData,bool & bOutNoGood)
```

AST · строки 97–105

```
99 Если (ULevelSequenceShotMetaDataLibrary::GetIsNoGoodByAssetData(InAssetData, bOutNoGood))
101   Возвращает true
104 Возвращает InAssetData.GetTagValue(UVirtualCameraClipsMetaData::AssetRegistryTag_bIsNoGood, bOutNoGood)
```

<a id="sym-914968"></a>

## UVCamTakesMetaDataMigration::GetIsFlaggedByAssetData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 109 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetIsFlaggedByAssetData(const FAssetData & InAssetData,bool & bOutIsFlagged)
```

AST · строки 109–117

```
111 Если (ULevelSequenceShotMetaDataLibrary::GetIsFlaggedByAssetData(InAssetData, bOutIsFlagged))
113   Возвращает true
116 Возвращает InAssetData.GetTagValue(UVirtualCameraClipsMetaData::AssetRegistryTag_bIsFlagged, bOutIsFlagged)
```

<a id="sym-914969"></a>

## UVCamTakesMetaDataMigration::GetFavoriteLevelByAssetData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 121 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetFavoriteLevelByAssetData(const FAssetData & InAssetData,int32 & OutFavoriteLevel)
```

AST · строки 121–129

```
123 Если (ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingByAssetData(InAssetData, OutFavoriteLevel))
125   Возвращает true
128 Возвращает InAssetData.GetTagValue(UVirtualCameraClipsMetaData::AssetRegistryTag_FavoriteLevel, OutFavoriteLevel)
```

<a id="sym-914970"></a>

## UVCamTakesMetaDataMigration::SetIsNoGood

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 132 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UVCamTakesMetaDataMigration::SetIsNoGood(ULevelSequence * InLevelSequence,bool bInIsNoGood)
```

Передаёт управление ULevelSequenceShotMetaDataLibrary::SetIsNoGood с аргументами InLevelSequence, bInIsNoGood. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает ULevelSequenceShotMetaDataLibrary::SetIsNoGood(InLevelSequence, bInIsNoGood)
```

<a id="sym-914971"></a>

## UVCamTakesMetaDataMigration::SetIsFlagged

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 137 · function

```
void UVCamTakesMetaDataMigration::SetIsFlagged(ULevelSequence * InLevelSequence,bool bInIsFlagged)
```

Передаёт управление ULevelSequenceShotMetaDataLibrary::SetIsFlagged с аргументами InLevelSequence, bInIsFlagged. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает ULevelSequenceShotMetaDataLibrary::SetIsFlagged(InLevelSequence, bInIsFlagged)
```

<a id="sym-914972"></a>

## UVCamTakesMetaDataMigration::SetFavoriteLevel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 142 · function

```
void UVCamTakesMetaDataMigration::SetFavoriteLevel(ULevelSequence * InLevelSequence,int32 InFavoriteLevel)
```

Передаёт управление ULevelSequenceShotMetaDataLibrary::SetFavoriteRating с аргументами InLevelSequence, InFavoriteLevel. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает ULevelSequenceShotMetaDataLibrary::SetFavoriteRating(InLevelSequence, InFavoriteLevel)
```

<a id="sym-914973"></a>

## UVCamTakesMetaDataMigration::NeedsToMigrateVCamMetaData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 147 · function

```
bool UVCamTakesMetaDataMigration::NeedsToMigrateVCamMetaData(ULevelSequence * InLevelSequence)
```

AST · строки 147–161

```
149 Ветка препроцессора — #if WITH_EDITOR
153   Возвращает InLevelSequence && InLevelSequence->FindMetaData<UVirtualCameraClipsMetaData>() != nullptr && (!ULevelSequenceShotMetaDataLibrary::HasIsNoGood(InLevelSequence) || !ULevelSequenceShotMetaDataLibrary::HasIsFlagged(InLevelSequence) || !ULevelSequenceShotMetaDataLibrary::HasFavoriteRating(InLevelSequence))
158   Ветка препроцессора — #else
159     Возвращает false
```

<a id="sym-914974"></a>

## UVCamTakesMetaDataMigration::NeedsToMigrateVCamMetaDataByAssetData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 164 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::NeedsToMigrateVCamMetaDataByAssetData(const FAssetData & InAssetData)
```

AST · строки 164–180

```
166 Ветка препроцессора — #if WITH_EDITOR
170   Объявляет — const bool bHasOldTags = InAssetData.FindTag(UVirtualCameraClipsMetaData::AssetRegistryTag_bIsFlagged) || InAssetData.FindTag(UVirtualCameraClipsMetaData::AssetRegistryTag_bIsNoGood) || InAssetData.FindTag(UVirtualCameraClipsMetaData::AssetRegistryTag_FavoriteLevel);
173   Объявляет — const bool bHasMissingNewTags = !ULevelSequenceShotMetaDataLibrary::HasIsNoGoodByAssetData(InAssetData) || !ULevelSequenceShotMetaDataLibrary::HasIsFlaggedByAssetData(InAssetData) || !ULevelSequenceShotMetaDataLibrary::HasFavoriteRatingByAssetData(InAssetData);
176   Возвращает bHasOldTags && bHasMissingNewTags
177   Ветка препроцессора — #else
178     Возвращает false
```

<a id="sym-914975"></a>

## UVCamTakesMetaDataMigration::MigrateVCamTakesMetaData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 184 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void UVCamTakesMetaDataMigration::MigrateVCamTakesMetaData(ULevelSequence * InLevelSequence)
```

AST · строки 184–212

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Объявляет — const UVirtualCameraClipsMetaData* OldMetaData = InLevelSequence ? InLevelSequence->FindMetaData<UVirtualCameraClipsMetaData>() : nullptr;
188   Объявляет — const bool bNeedsMigration = OldMetaData != nullptr;
189   Если (!bNeedsMigration)
191     Завершает вызов без значения
195   Если (!ULevelSequenceShotMetaDataLibrary::HasIsNoGood(InLevelSequence))
197     Вызывает ULevelSequenceShotMetaDataLibrary::SetIsNoGood(InLevelSequence, OldMetaData->GetIsNoGood())
199   Если (!ULevelSequenceShotMetaDataLibrary::HasIsFlagged(InLevelSequence))
201     Вызывает ULevelSequenceShotMetaDataLibrary::SetIsFlagged(InLevelSequence, OldMetaData->GetIsFlagged())
203   Если (!ULevelSequenceShotMetaDataLibrary::HasFavoriteRating(InLevelSequence))
205     Вызывает ULevelSequenceShotMetaDataLibrary::SetFavoriteRating(InLevelSequence, OldMetaData->GetFavoriteLevel())
```

<a id="sym-914976"></a>

## UVCamTakesMetaDataMigration::GetAutoMigrateAccessedLevelSequencesCVar

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 215 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UVCamTakesMetaDataMigration::GetAutoMigrateAccessedLevelSequencesCVar()
```

Возвращает результат UE::VirtualCamera::MigrationDetail::CVarAutoMigrateLevelSequenceOnAccess.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает UE::VirtualCamera::MigrationDetail::CVarAutoMigrateLevelSequenceOnAccess.GetValueOnAnyThread()
```

<a id="sym-914977"></a>

## UVCamTakesMetaDataMigration::SLOW_MigrateAllVCamTakesMetaDataInProject

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VCamTakesMetaDataMigration.cpp, строка 220 · function

```
void UVCamTakesMetaDataMigration::SLOW_MigrateAllVCamTakesMetaDataInProject()
```

AST · строки 220–261

```
222 Объявляет — FScopedSlowTask SlowTask(10, NSLOCTEXT("VirtualCamera", "Migrate", "Migrating meta data for Level Sequences"));
224 Объявляет — TArray<FAssetData> LevelSequences;
226 Объявляет — FScopedSlowTask FilterSlowTask(1, NSLOCTEXT("VirtualCamera", "Migrate.Filtering", "Finding assets to migrate"));
227 Объявляет — FARCompiledFilter Filter;
228 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(ULevelSequence::StaticClass()))
229 Вызывает IAssetRegistry::Get()->GetAssets(Filter, LevelSequences)
232 Объявляет — FScopedSlowTask MigrationTask(LevelSequences.Num(), NSLOCTEXT("VirtualCamera", "Migrate.DoMigration", "Migrating meta data for Level Sequences"));
233 Перебор — for (const FAssetData& AssetData : LevelSequences)
235   Вызывает MigrationTask.EnterProgressFrame(1, FText::Format( NSLOCTEXT("VirtualCamera", "Migrate.MigrateAssetFmt", "Migrating {0}"), FText::FromString(AssetData.GetSoftObjectPath().ToString()) ) )
242   Если (!NeedsToMigrateVCamMetaDataByAssetData(AssetData))
244     Переходит к следующей итерации — continue;
247   Объявляет — ULevelSequence* Sequence = Cast<ULevelSequence>(AssetData.GetAsset());
248   Если (!Sequence)
250     Переходит к следующей итерации — continue;
253   Вызывает Sequence->Modify(true)
254   Вызывает MigrateVCamTakesMetaData(Sequence)
256   Объявляет — UPackage* Package = AssetData.GetPackage();
257   Вызывает Package->MarkPackageDirty()
258   Объявляет — const FString FilePath = Package->GetLoadedPath().GetLocalFullPath();
259   Вызывает Package->Save(Package, Sequence, *FilePath, FSavePackageArgs())
```

<a id="sym-914978"></a>

## UVirtualCameraClipsMetaData::UVirtualCameraClipsMetaData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 23 · function

```
UVirtualCameraClipsMetaData::UVirtualCameraClipsMetaData(const FObjectInitializer & ObjInit)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjInit)
25 Пустое тело функции.
```

<a id="sym-914979"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FocalLength

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 29 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FocalLength()
```

AST · строки 29–32

```
31 Возвращает AssetRegistryTag_FocalLength
```

<a id="sym-914980"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsSelected

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 36 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsSelected()
```

AST · строки 36–39

```
38 Возвращает AssetRegistryTag_bIsSelected
```

<a id="sym-914981"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_RecordedLevel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 43 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_RecordedLevel()
```

AST · строки 43–46

```
45 Возвращает AssetRegistryTag_RecordedLevelName
```

<a id="sym-914982"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FrameCountStart

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 50 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FrameCountStart()
```

AST · строки 50–53

```
52 Возвращает AssetRegistryTag_FrameCountStart
```

<a id="sym-914983"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FrameCountEnd

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 57 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FrameCountEnd()
```

AST · строки 57–60

```
59 Возвращает AssetRegistryTag_FrameCountEnd
```

<a id="sym-914984"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_LengthInFrames

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 64 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_LengthInFrames()
```

AST · строки 64–67

```
66 Возвращает AssetRegistryTag_LengthInFrames
```

<a id="sym-914985"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_DisplayRate

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 71 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_DisplayRate()
```

AST · строки 71–74

```
73 Возвращает AssetRegistryTag_DisplayRate
```

<a id="sym-914986"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsCineACineCameraRecording

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 78 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsCineACineCameraRecording()
```

AST · строки 78–81

```
80 Возвращает AssetRegistryTag_bIsACineCameraRecording
```

<a id="sym-914987"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsNoGood

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 85 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsNoGood()
```

AST · строки 85–88

```
87 Возвращает AssetRegistryTag_bIsNoGood
```

<a id="sym-914988"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsFlagged

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 92 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsFlagged()
```

AST · строки 92–95

```
94 Возвращает AssetRegistryTag_bIsFlagged
```

<a id="sym-914989"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FavoriteLevel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 99 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_FavoriteLevel()
```

AST · строки 99–102

```
101 Возвращает AssetRegistryTag_FavoriteLevel
```

<a id="sym-914990"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsCreatedFromVCam

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 106 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_IsCreatedFromVCam()
```

AST · строки 106–109

```
108 Возвращает AssetRegistryTag_bIsCreatedFromVCam
```

<a id="sym-914991"></a>

## UVirtualCameraClipsMetaData::GetClipsMetaDataTag_PostSmoothLevel

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 112 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName UVirtualCameraClipsMetaData::GetClipsMetaDataTag_PostSmoothLevel()
```

AST · строки 112–115

```
114 Возвращает AssetRegistryTag_PostSmoothLevel
```

<a id="sym-914992"></a>

## UVirtualCameraClipsMetaData::GetAllClipsMetaDataTags

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 117 · function

```
TSet<FName> UVirtualCameraClipsMetaData::GetAllClipsMetaDataTags()
```

AST · строки 117–122

```
119 Возвращает { GetClipsMetaDataTag_PostSmoothLevel() }
```

<a id="sym-914993"></a>

## UVirtualCameraClipsMetaData::ExtendAssetRegistryTags

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 125 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UVirtualCameraClipsMetaData::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 125–147

```
127 Вызывает IMovieSceneMetaDataInterface::ExtendAssetRegistryTags(Context)
129 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_PostSmoothLevel, FString::FromInt(PostSmoothLevel), FAssetRegistryTag::ETagType::TT_Numerical, FAssetRegistryTag::TD_None))
132 Ветка препроцессора — #if WITH_EDITOR
133   Объявляет — const ULevelSequence* OwningSequence = Cast<const ULevelSequence>(Context.GetObject());
134   Если (!ULevelSequenceShotMetaDataLibrary::HasIsNoGood(OwningSequence))
136     Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_bIsNoGood, FString::FromInt(bIsNoGood), FAssetRegistryTag::ETagType::TT_Numerical, FAssetRegistryTag::TD_None))
138   Если (!ULevelSequenceShotMetaDataLibrary::HasIsFlagged(OwningSequence))
140     Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_bIsFlagged, FString::FromInt(bIsFlagged), FAssetRegistryTag::ETagType::TT_Numerical, FAssetRegistryTag::TD_None))
142   Если (!ULevelSequenceShotMetaDataLibrary::HasFavoriteRating(OwningSequence))
144     Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_FavoriteLevel, FString::FromInt(FavoriteLevel), FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
```

<a id="sym-914994"></a>

## UVirtualCameraClipsMetaData::ExtendAssetRegistryTagMetaData

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 151 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UVirtualCameraClipsMetaData::ExtendAssetRegistryTagMetaData(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-914995"></a>

## UVirtualCameraClipsMetaData::GetFocalLength

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 156 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UVirtualCameraClipsMetaData::GetFocalLength() const
```

AST · строки 156–163

```
158 Ветка препроцессора — #if WITH_EDITOR
159   Возвращает FocalLength
160   Ветка препроцессора — #else
161     Возвращает {}
```

<a id="sym-914996"></a>

## UVirtualCameraClipsMetaData::GetSelected

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 167 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UVirtualCameraClipsMetaData::GetSelected() const
```

AST · строки 167–174

```
169 Ветка препроцессора — #if WITH_EDITOR
170   Возвращает bIsSelected
171   Ветка препроцессора — #else
172     Возвращает {}
```

<a id="sym-914997"></a>

## UVirtualCameraClipsMetaData::GetRecordedLevelName

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 178 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FString UVirtualCameraClipsMetaData::GetRecordedLevelName() const
```

AST · строки 178–185

```
180 Ветка препроцессора — #if WITH_EDITOR
181   Возвращает RecordedLevelName
182   Ветка препроцессора — #else
183     Возвращает {}
```

<a id="sym-914998"></a>

## UVirtualCameraClipsMetaData::GetFrameCountStart

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 189 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS int UVirtualCameraClipsMetaData::GetFrameCountStart() const
```

AST · строки 189–196

```
191 Ветка препроцессора — #if WITH_EDITOR
192   Возвращает FrameCountStart
193   Ветка препроцессора — #else
194     Возвращает {}
```

<a id="sym-914999"></a>

## UVirtualCameraClipsMetaData::GetFrameCountEnd

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 200 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS int UVirtualCameraClipsMetaData::GetFrameCountEnd() const
```

AST · строки 200–207

```
202 Ветка препроцессора — #if WITH_EDITOR
203   Возвращает FrameCountEnd
204   Ветка препроцессора — #else
205     Возвращает {}
```

<a id="sym-915000"></a>

## UVirtualCameraClipsMetaData::GetLengthInFrames

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/Private/LevelSequence/VirtualCameraClipsMetaData.cpp, строка 211 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS int UVirtualCameraClipsMetaData::GetLengthInFrames()
```

AST · строки 211–218

```
213 Ветка препроцессора — #if WITH_EDITOR
214   Возвращает LengthInFrames
215   Ветка препроцессора — #else
216     Возвращает {}
```

