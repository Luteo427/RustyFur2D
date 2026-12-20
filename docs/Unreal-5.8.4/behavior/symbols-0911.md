# Записи 910001–911000

[По модулям](README.md) · [Предыдущий том](symbols-0910.md) · [Следующий том](symbols-0912.md)

<a id="sym-910001"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 23 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneVisibilityTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909795)

<a id="sym-910002"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 26 · prototype

```
UE_API bool FMovieSceneVisibilityTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909794)

Комментарий исходника

```
Visibility is based on a different property for components and actors, and they're not marked as interp
```

<a id="sym-910003"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 27 · function

```
UMovieSceneTrackRecorder * FMovieSceneVisibilityTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-910004"></a>

## FMovieSceneVisibilityTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 29 · function

```
FText FMovieSceneVisibilityTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneVisibilityTrackRecorderFactory", "DisplayName", "Visibility Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("MovieSceneVisibilityTrackRecorderFactory", "DisplayName", "Visibility Track")
```

<a id="sym-910005"></a>

## UMovieSceneVisibilityTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 38 · prototype

```
UE_API void UMovieSceneVisibilityTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909796)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-910006"></a>

## UMovieSceneVisibilityTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 39 · prototype

```
UE_API void UMovieSceneVisibilityTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909797)

<a id="sym-910007"></a>

## UMovieSceneVisibilityTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 40 · prototype

```
UE_API void UMovieSceneVisibilityTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909798)

<a id="sym-910008"></a>

## UMovieSceneVisibilityTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 41 · function

```
UMovieSceneSection * UMovieSceneVisibilityTrackRecorder::GetMovieSceneSection() const
```

AST · строки 41–41

```
41 Возвращает Cast<UMovieSceneSection>(MovieSceneSection.Get())
```

<a id="sym-910009"></a>

## UMovieSceneVisibilityTrackRecorder::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 44 · prototype

```
UE_API void UMovieSceneVisibilityTrackRecorder::RemoveRedundantTracks()
```

[Разбор связанной реализации](symbols-0910.md#sym-909799)

<a id="sym-910010"></a>

## UMovieSceneVisibilityTrackRecorder::IsObjectVisible

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 45 · prototype

```
UE_API bool UMovieSceneVisibilityTrackRecorder::IsObjectVisible() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909800)

<a id="sym-910011"></a>

## UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 14 · function

```
UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation(ULevelSequence * InLevelSequence,AActor * InActor)
```

AST с фрагментами · строки 14–37

```
15 Инициализирует — : WeakTargetActor(InActor) , WeakTargetLevelSequence(InLevelSequence) , SharedPlaybackState(nullptr)
19 Если (InActor != nullptr && InLevelSequence != nullptr)
21   Ветка препроцессора — #if WITH_EDITOR
22     Если (TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SequencerSharedState = TakesUtils::FindSequencerSharedPlaybackState(InLevelSequence))
24       Записывает в SharedPlaybackState значение SequencerSharedState
26     Фрагмент с неоднозначным синтаксисом — else
28   Если (UWorld* WorldContext = InActor->GetTypedOuter<UWorld>())
30     Записывает в SharedPlaybackState значение MovieSceneHelpers::CreateTransientSharedPlaybackState(WorldContext, const_cast<ULevelSequence*>(InLevelSequence))
36 Вызывает Init()
```

<a id="sym-910012"></a>

## UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 39 · function

```
UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation(ULevelSequence * InLevelSequence,AActor * InActor,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

AST · строки 39–45

```
40 Инициализирует — : WeakTargetActor(InActor) , WeakTargetLevelSequence(InLevelSequence) , SharedPlaybackState(InSharedPlaybackState)
44 Вызывает Init()
```

<a id="sym-910013"></a>

## UE::TakesCore::FActorSequenceInformation::Init

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 47 · function

```
void UE::TakesCore::FActorSequenceInformation::Init()
```

AST · строки 47–70

```
49 Объявляет — TStrongObjectPtr<AActor> StrongTargetActor = WeakTargetActor.Pin();
50 Объявляет — TStrongObjectPtr<ULevelSequence> StrongTargetLevelSequence = WeakTargetLevelSequence.Pin();
52 Если (!StrongTargetActor.IsValid() || !StrongTargetLevelSequence.IsValid())
54   Завершает вызов без значения
57 Если (ResolveBindingFromSequence(StrongTargetActor.Get(), StrongTargetLevelSequence.Get()))
59   Если (!SequenceID.IsValid() && !TryFindSequenceID(StrongTargetLevelSequence.Get()))
62     Записывает в SequenceID значение MovieSceneSequenceID::Root
66 Если (!CachedObjectBindingGuid.IsValid())
68   Вызывает InitFromCompiledData(StrongTargetLevelSequence.Get(), StrongTargetActor.Get())
```

<a id="sym-910014"></a>

## UE::TakesCore::FActorSequenceInformation::InitFromCompiledData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 72 · function

```
void UE::TakesCore::FActorSequenceInformation::InitFromCompiledData(ULevelSequence * InLevelSequence,AActor * InActor)
```

AST · строки 72–103

```
76 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData();
77 Если (!CompiledDataManager)
79   Завершает вызов без значения
82 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->FindDataID(InLevelSequence);
83 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(DataID);
84 Если (!Hierarchy)
86   Завершает вызов без значения
89 Перебор — for (const TPair<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
91   Если (ULevelSequence* SubSequence = Cast<ULevelSequence>(Pair.Value.GetSequence()))
93     Если (ResolveBindingFromSequence(InActor, SubSequence))
95       Если (!SequenceID.IsValid())
97         Записывает в SequenceID значение Pair.Key
99       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-910015"></a>

## UE::TakesCore::FActorSequenceInformation::ResolveBindingFromSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 105 · function

```
bool UE::TakesCore::FActorSequenceInformation::ResolveBindingFromSequence(AActor * InActor,ULevelSequence * InLevelSequence)
```

AST · строки 105–126

```
107 Если (TOptional<FMovieSceneSpawnableAnnotation> SpawnableAnnotation = FMovieSceneSpawnableAnnotation::Find(InActor))
109   Записывает в bIsControlledBySequence значение true
110   Записывает в CachedObjectBindingGuid значение SpawnableAnnotation->ObjectBindingID
111   Записывает в SequenceID значение SpawnableAnnotation->SequenceID
112   Записывает в WeakControllingSequence значение SpawnableAnnotation->OriginatingSequence
114 Иначе
116   Записывает в CachedObjectBindingGuid значение TakesUtils::ResolveActorFromSequence(InActor, InLevelSequence, SharedPlaybackState.Pin())
117   Если (CachedObjectBindingGuid.IsValid())
119     Записывает в WeakControllingSequence значение InLevelSequence
120     Записывает в bIsPossessable значение IsPossessableBinding(InLevelSequence, CachedObjectBindingGuid)
121     Записывает в bIsControlledBySequence значение bIsPossessable
125 Возвращает CachedObjectBindingGuid.IsValid()
```

<a id="sym-910016"></a>

## UE::TakesCore::FActorSequenceInformation::IsPossessableBinding

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 128 · function

```
bool UE::TakesCore::FActorSequenceInformation::IsPossessableBinding(ULevelSequence * InLevelSequence,const FGuid & InBindingGuid) const
```

AST · строки 128–173

```
130 Если (InLevelSequence == nullptr || !InBindingGuid.IsValid())
132   Возвращает false
135 Объявляет — UMovieScene* MovieScene = InLevelSequence->GetMovieScene();
149 Объявляет — const FMovieSceneBinding* ExistingBinding = MovieScene->FindBinding(InBindingGuid);
150 Если (!ExistingBinding)
152   Возвращает false
155 Объявляет — bool bIsSpawnableBinding = false;
158 Если (const FMovieSceneBindingReferences* BindingRefs = InLevelSequence->GetBindingReferences())
160   Если (const UMovieSceneCustomBinding* CustomBinding = BindingRefs->GetCustomBinding(InBindingGuid, 0))
162     Записывает в bIsSpawnableBinding значение CustomBinding->IsA<UMovieSceneSpawnableBindingBase>()
167 Если (!bIsSpawnableBinding)
169   Записывает в bIsSpawnableBinding значение (MovieScene->FindSpawnable(InBindingGuid) != nullptr)
172 Возвращает !bIsSpawnableBinding
```

<a id="sym-910017"></a>

## UE::TakesCore::FActorSequenceInformation::TryFindSequenceID

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ActorSequenceInformation.cpp, строка 175 · function

```
bool UE::TakesCore::FActorSequenceInformation::TryFindSequenceID(ULevelSequence * ForSequence)
```

AST · строки 175–221

```
177 Если (TSharedPtr<const UE::MovieScene::FSharedPlaybackState> PinnedPlaybackState = SharedPlaybackState.Pin())
179   Если (FMovieSceneEvaluationState* EvalState = PinnedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
181     Если (FMovieSceneSequenceID EvalSequenceID = EvalState->FindSequenceId(ForSequence); EvalSequenceID.IsValid())
183       Записывает в SequenceID значение EvalSequenceID
184       Возвращает true
192 Объявляет — TStrongObjectPtr<ULevelSequence> StrongRoot = WeakTargetLevelSequence.Pin();
193 Если (!StrongRoot.IsValid())
195   Возвращает false
198 Если (ForSequence == StrongRoot.Get())
200   Записывает в SequenceID значение MovieSceneSequenceID::Root
201   Возвращает true
204 Если (UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData())
206   Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->FindDataID(StrongRoot.Get());
207   Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(DataID))
209     Перебор — for (const TPair<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
211       Если (Pair.Value.GetSequence() == ForSequence)
213         Записывает в SequenceID значение Pair.Key
214         Возвращает true
220 Возвращает false
```

<a id="sym-910018"></a>

## ITakeRecorderSourcesManager::Get

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ITakeRecorderSourcesManager.cpp, строка 7 · function

```
ITakeRecorderSourcesManager * ITakeRecorderSourcesManager::Get()
```

AST · строки 7–10

```
9 Возвращает GEngine->GetEngineSubsystem<UTakeRecorderSourcesManagerImpl>()
```

<a id="sym-910019"></a>

## ITakeRecorderSourcesManager::GetChecked

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/ITakeRecorderSourcesManager.cpp, строка 12 · function

```
ITakeRecorderSourcesManager & ITakeRecorderSourcesManager::GetChecked()
```

Границы Ctags · строки 12–17

```
14 Объявляет — ITakeRecorderSourcesManager* Ptr = Get();
15 Вызывает check(Ptr)
16 Возвращает *Ptr
```

<a id="sym-910020"></a>

## FTakesCoreTakeData::~FTakesCoreTakeData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeData.h, строка 24 · prototype

```
FTakesCoreTakeData::~FTakesCoreTakeData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910021"></a>

## FTakesCoreTakeData::GatherTakes

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeData.h, строка 26 · function

```
bool FTakesCoreTakeData::GatherTakes(const UMovieSceneSection * Section,TArray<FAssetData> & AssetData,uint32 & OutCurrentTakeNumber)
```

AST · строки 26–61

```
28 Объявляет — const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
29 Если (!SubSection)
31   Возвращает false
34 Объявляет — ULevelSequence* Sequence = Cast<ULevelSequence>(SubSection->GetSequence());
35 Если (!Sequence)
37   Возвращает false
40 Объявляет — UTakeMetaData* TakeMetaData = Sequence->FindMetaData<UTakeMetaData>();
41 Если (!TakeMetaData)
43   Возвращает false
46 Объявляет — TArray<FAssetData> TakeDatas = UTakesCoreBlueprintLibrary::FindTakes(TakeMetaData->GetSlate());
47 Перебор — for (FAssetData TakeData : TakeDatas)
49   Объявляет — FAssetDataTagMapSharedView::FFindTagResult TakeNumberTag = TakeData.TagsAndValues.FindTag(UTakeMetaData::AssetRegistryTag_TakeNumber);
51   Объявляет — int32 ThisTakeNumber = 0;
52   Если (TakeNumberTag.IsSet() && LexTryParseString(ThisTakeNumber, *TakeNumberTag.GetValue()))
54     Вызывает AssetData.Add(TakeData)
58 Записывает в OutCurrentTakeNumber значение TakeMetaData->GetTakeNumber()
60 Возвращает true
```

<a id="sym-910022"></a>

## FTakesCoreTakeData::GetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeData.h, строка 63 · function

```
bool FTakesCoreTakeData::GetTakeNumber(const UMovieSceneSection * Section,FAssetData AssetData,uint32 & OutTakeNumber)
```

AST · строки 63–100

```
65 Объявляет — const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
66 Если (!SubSection)
68   Возвращает false
71 Объявляет — ULevelSequence* Sequence = Cast<ULevelSequence>(SubSection->GetSequence());
72 Если (!Sequence)
74   Возвращает false
77 Объявляет — UTakeMetaData* TakeMetaData = Sequence->FindMetaData<UTakeMetaData>();
78 Если (!TakeMetaData)
80   Возвращает false
83 Объявляет — TArray<FAssetData> TakeDatas = UTakesCoreBlueprintLibrary::FindTakes(TakeMetaData->GetSlate());
84 Перебор — for (FAssetData TakeData : TakeDatas)
86   Если (TakeData == AssetData)
88     Объявляет — FAssetDataTagMapSharedView::FFindTagResult TakeNumberTag = TakeData.TagsAndValues.FindTag(UTakeMetaData::AssetRegistryTag_TakeNumber);
90     Объявляет — int32 ThisTakeNumber = 0;
91     Если (TakeNumberTag.IsSet() && LexTryParseString(ThisTakeNumber, *TakeNumberTag.GetValue()))
93       Записывает в OutTakeNumber значение ThisTakeNumber
94       Возвращает true
99 Возвращает false
```

<a id="sym-910023"></a>

## FTakesCoreTakeData::SetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeData.h, строка 102 · function

```
bool FTakesCoreTakeData::SetTakeNumber(const UMovieSceneSection * Section,uint32 InTakeNumber)
```

AST · строки 102–131

```
104 Объявляет — const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
105 Если (!SubSection)
107   Возвращает false
110 Объявляет — ULevelSequence* Sequence = Cast<ULevelSequence>(SubSection->GetSequence());
111 Если (!Sequence)
113   Возвращает false
116 Объявляет — UTakeMetaData* TakeMetaData = Sequence->FindMetaData<UTakeMetaData>();
117 Если (!TakeMetaData)
119   Возвращает false
122 Объявляет — bool bWasLocked = TakeMetaData->IsLocked();
123 Вызывает TakeMetaData->Unlock()
124 Вызывает TakeMetaData->SetTakeNumber(InTakeNumber)
125 Если (bWasLocked)
127   Вызывает TakeMetaData->Lock()
130 Возвращает true
```

<a id="sym-910024"></a>

## UTakeMetaData::UTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 29 · function

```
UTakeMetaData::UTakeMetaData(const FObjectInitializer & ObjInit)
```

AST · строки 29–40

```
30 Инициализирует — : Super(ObjInit) , Timestamp(0)
33 Записывает в TakeNumber значение 1
34 Записывает в bIsLocked значение false
35 Записывает в bFrameRateFromTimecode значение true
36 Если (FApp::GetCurrentFrameTime())
38   Записывает в FrameRate значение FApp::GetTimecodeFrameRate()
```

<a id="sym-910025"></a>

## UTakeMetaData::GetConfigInstance

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 42 · function

```
UTakeMetaData * UTakeMetaData::GetConfigInstance()
```

AST · строки 42–46

```
44 Объявляет — static UTakeMetaData* ConfigInstance = NewObject<UTakeMetaData>(GetTransientPackage(), "DefaultTakeMetaData", RF_MarkAsRootSet);
45 Возвращает ConfigInstance
```

<a id="sym-910026"></a>

## UTakeMetaData::CreateFromDefaults

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 48 · function

```
UTakeMetaData * UTakeMetaData::CreateFromDefaults(UObject * Outer,FName Name)
```

AST · строки 48–56

```
50 Если (Name != NAME_None)
52   Вызывает check(!FindObject<UObject>(Outer, *Name.ToString()))
55 Возвращает CastChecked<UTakeMetaData>(StaticDuplicateObject(GetConfigInstance(), Outer, Name, RF_NoFlags))
```

<a id="sym-910027"></a>

## UE::TakeRecorder::MetaDataHelpers::Private::GetLastMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 61 · function

```
TStrongObjectPtr<UTakeMetaData> & UE::TakeRecorder::MetaDataHelpers::Private::GetLastMetaData()
```

Границы Ctags · строки 61–65

```
63 Объявляет — static TStrongObjectPtr<UTakeMetaData> CachedMetaData;
64 Возвращает CachedMetaData
```

<a id="sym-910028"></a>

## UE::TakeRecorder::MetaDataHelpers::Private::GetCurrentWeakMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 68 · function

```
TWeakObjectPtr<UTakeMetaData> & UE::TakeRecorder::MetaDataHelpers::Private::GetCurrentWeakMetaData()
```

Границы Ctags · строки 68–72

```
70 Объявляет — static TWeakObjectPtr<UTakeMetaData> CachedWeakMetaData;
71 Возвращает CachedWeakMetaData
```

<a id="sym-910029"></a>

## UE::TakeRecorder::MetaDataHelpers::Private::UpdateCachedMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 75 · function

```
void UE::TakeRecorder::MetaDataHelpers::Private::UpdateCachedMetaData(UTakeMetaData * NewMetaData)
```

AST · строки 75–89

```
77 Если (NewMetaData)
79   Записывает в GetCurrentWeakMetaData() значение NewMetaData
80   Вызывает GetLastMetaData().Reset()
82 Иначе
85   Объявляет — UTakeMetaData* MetaDataCopy = GetCurrentWeakMetaData().IsValid() ? DuplicateObject(GetCurrentWeakMetaData().Get(), GetTransientPackage()) : nullptr;
87   Вызывает GetLastMetaData().Reset(MetaDataCopy)
```

<a id="sym-910030"></a>

## UTakeMetaData::GetMostRecentMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 92 · function

```
UTakeMetaData * UTakeMetaData::GetMostRecentMetaData()
```

AST · строки 92–101

```
94 Объявляет — using namespace UE::TakeRecorder::MetaDataHelpers::Private;
95 Если (UTakeMetaData* CurrentMetaData = GetCurrentWeakMetaData().Get())
97   Возвращает CurrentMetaData
100 Возвращает GetLastMetaData().Get()
```

<a id="sym-910031"></a>

## UTakeMetaData::SetMostRecentMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 103 · function

```
void UTakeMetaData::SetMostRecentMetaData(UTakeMetaData * InMetaData)
```

AST · строки 103–107

```
105 Объявляет — using namespace UE::TakeRecorder::MetaDataHelpers::Private;
106 Вызывает UpdateCachedMetaData(InMetaData)
```

<a id="sym-910032"></a>

## UTakeMetaData::Recorded

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 109 · function

```
bool UTakeMetaData::Recorded() const
```

AST · строки 109–112

```
111 Возвращает bool( GetTimestamp() != FDateTime(0) )
```

<a id="sym-910033"></a>

## UTakeMetaData::IsLocked

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 114 · function

```
bool UTakeMetaData::IsLocked() const
```

AST · строки 114–117

```
116 Возвращает bIsLocked
```

<a id="sym-910034"></a>

## UTakeMetaData::Lock

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 119 · function

```
void UTakeMetaData::Lock()
```

Выполняет присваивание bIsLocked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bIsLocked значение true
```

<a id="sym-910035"></a>

## UTakeMetaData::Unlock

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 124 · function

```
void UTakeMetaData::Unlock()
```

Выполняет присваивание bIsLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в bIsLocked значение false
```

<a id="sym-910036"></a>

## UTakeMetaData::GenerateAssetPath

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 129 · function

```
FString UTakeMetaData::GenerateAssetPath(const FString & PathFormatString,UTakeRecorderNamingTokensContext * InContext) const
```

AST · строки 129–133

```
131 Объявляет — const FNamingTokenResultData Result = ProcessTokens(FText::FromString(PathFormatString), InContext);
132 Возвращает Result.EvaluatedText.ToString()
```

<a id="sym-910037"></a>

## UTakeMetaData::TryGenerateRootAssetPath

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 135 · function

```
bool UTakeMetaData::TryGenerateRootAssetPath(const FString & PathFormatString,FString & OutGeneratedAssetPath,FText * OutErrorMessage,UTakeRecorderNamingTokensContext * InContext) const
```

AST · строки 135–153

```
138 Объявляет — const FString TakeNameToken = TEXT("takeName");
139 Если (UE::NamingTokens::Utils::IsTokenInString(TakeNameToken, PathFormatString))
141   Если (OutErrorMessage)
143     Записывает в *OutErrorMessage значение FText::Format(NSLOCTEXT("TakeMetaData", "ErrorGenerateRootAssetPath_InvalidToken", "Token '{0}' cannot be present in this asset path {1}."), FText::FromString(TakeNameToken), FText::FromString(PathFormatString))
148   Возвращает false
151 Записывает в OutGeneratedAssetPath значение GenerateAssetPath(PathFormatString, InContext)
152 Возвращает true
```

<a id="sym-910038"></a>

## UTakeMetaData::ProcessTokens

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 155 · function

```
FNamingTokenResultData UTakeMetaData::ProcessTokens(const FText & InText,UTakeRecorderNamingTokensContext * InContext) const
```

AST · строки 155–172

```
157 Если (!ensure(GEngine))
159   Возвращает FNamingTokenResultData()
162 Если (!InContext)
164   Записывает в InContext значение NewObject<UTakeRecorderNamingTokensContext>()
166 Записывает в InContext->TakeMetaData значение this
168 Объявляет — FNamingTokenFilterArgs NamingTokenFilters;
169 Записывает в NamingTokenFilters.AdditionalNamespacesToInclude значение { ITakeRecorderNamingTokensModule::GetTakeRecorderNamespace() }
170 Возвращает GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->EvaluateTokenText(InText, NamingTokenFilters, { InContext })
```

<a id="sym-910039"></a>

## UTakeMetaData::GetSlate

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 174 · function

```
const FString & UTakeMetaData::GetSlate() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Slate
```

<a id="sym-910040"></a>

## UTakeMetaData::GetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 179 · function

```
int32 UTakeMetaData::GetTakeNumber() const
```

AST · строки 179–182

```
181 Возвращает TakeNumber
```

<a id="sym-910041"></a>

## UTakeMetaData::GetTimestamp

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 184 · function

```
FDateTime UTakeMetaData::GetTimestamp() const
```

AST · строки 184–187

```
186 Возвращает Timestamp
```

<a id="sym-910042"></a>

## UTakeMetaData::GetTimecodeIn

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 189 · function

```
FTimecode UTakeMetaData::GetTimecodeIn() const
```

AST · строки 189–192

```
191 Возвращает TimecodeIn
```

<a id="sym-910043"></a>

## UTakeMetaData::GetTimecodeOut

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 194 · function

```
FTimecode UTakeMetaData::GetTimecodeOut() const
```

AST · строки 194–197

```
196 Возвращает TimecodeOut
```

<a id="sym-910044"></a>

## UTakeMetaData::GetDuration

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 199 · function

```
FFrameTime UTakeMetaData::GetDuration() const
```

AST · строки 199–202

```
201 Возвращает Duration
```

<a id="sym-910045"></a>

## UTakeMetaData::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 204 · function

```
FFrameRate UTakeMetaData::GetFrameRate()
```

AST · строки 204–211

```
206 Если (bFrameRateFromTimecode)
208   Записывает в FrameRate значение FApp::GetTimecodeFrameRate()
210 Возвращает FrameRate
```

<a id="sym-910046"></a>

## UTakeMetaData::GetDescription

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 213 · function

```
FString UTakeMetaData::GetDescription() const
```

AST · строки 213–216

```
215 Возвращает Description
```

<a id="sym-910047"></a>

## UTakeMetaData::GetPresetOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 218 · function

```
UTakePreset * UTakeMetaData::GetPresetOrigin() const
```

Возвращает результат PresetOrigin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает PresetOrigin.Get()
```

<a id="sym-910048"></a>

## UTakeMetaData::GetLevelOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 223 · function

```
ULevel * UTakeMetaData::GetLevelOrigin() const
```

AST · строки 223–230

```
225 Ветка препроцессора — #if WITH_EDITORONLY_DATA
226   Возвращает LevelOrigin.Get()
227   Ветка препроцессора — #else
228     Возвращает nullptr
```

<a id="sym-910049"></a>

## UTakeMetaData::GetLevelPath

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 232 · function

```
FString UTakeMetaData::GetLevelPath() const
```

AST · строки 232–239

```
234 Ветка препроцессора — #if WITH_EDITORONLY_DATA
235   Возвращает !LevelOrigin.IsNull() ? LevelOrigin.ToString() : FString()
236   Ветка препроцессора — #else
237     Возвращает FString()
```

<a id="sym-910050"></a>

## UTakeMetaData::GetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 241 · function

```
bool UTakeMetaData::GetFrameRateFromTimecode() const
```

AST · строки 241–244

```
243 Возвращает bFrameRateFromTimecode
```

<a id="sym-910051"></a>

## UTakeMetaData::SetSlate

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 246 · function

```
void UTakeMetaData::SetSlate(FString InSlate,bool bEmitChanged)
```

AST · строки 246–258

```
248 Если (!bIsLocked)
250   Записывает в Slate значение MoveTemp(InSlate)
252   Если (bEmitChanged)
254     Вызывает UTakesCoreBlueprintLibrary::OnTakeRecorderSlateChanged(Slate)
255     Вызывает OnTakeSlateChanged().Broadcast(Slate, this)
```

<a id="sym-910052"></a>

## UTakeMetaData::SetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 260 · function

```
void UTakeMetaData::SetTakeNumber(int32 InTakeNumber,bool bEmitChanged)
```

AST · строки 260–272

```
262 Если (!bIsLocked)
264   Записывает в TakeNumber значение FMath::Max(1, InTakeNumber)
266   Если (bEmitChanged)
268     Вызывает UTakesCoreBlueprintLibrary::OnTakeRecorderTakeNumberChanged(TakeNumber)
269     Вызывает OnTakeNumberChanged().Broadcast(TakeNumber, this)
```

<a id="sym-910053"></a>

## UTakeMetaData::SetTimestamp

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 274 · function

```
void UTakeMetaData::SetTimestamp(FDateTime InTimestamp)
```

AST · строки 274–280

```
276 Если (!bIsLocked)
278   Записывает в Timestamp значение InTimestamp
```

<a id="sym-910054"></a>

## UTakeMetaData::SetTimecodeIn

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 282 · function

```
void UTakeMetaData::SetTimecodeIn(FTimecode InTimecodeIn)
```

AST · строки 282–288

```
284 Если (!bIsLocked)
286   Записывает в TimecodeIn значение InTimecodeIn
```

<a id="sym-910055"></a>

## UTakeMetaData::SetTimecodeOut

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 290 · function

```
void UTakeMetaData::SetTimecodeOut(FTimecode InTimecodeOut)
```

AST · строки 290–296

```
292 Если (!bIsLocked)
294   Записывает в TimecodeOut значение InTimecodeOut
```

<a id="sym-910056"></a>

## UTakeMetaData::SetDuration

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 298 · function

```
void UTakeMetaData::SetDuration(FFrameTime InDuration)
```

AST · строки 298–304

```
300 Если (!bIsLocked)
302   Записывает в Duration значение InDuration
```

<a id="sym-910057"></a>

## UTakeMetaData::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 306 · function

```
void UTakeMetaData::SetFrameRate(FFrameRate InFrameRate)
```

AST · строки 306–312

```
308 Если (!bIsLocked)
310   Записывает в FrameRate значение InFrameRate
```

<a id="sym-910058"></a>

## UTakeMetaData::SetDescription

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 314 · function

```
void UTakeMetaData::SetDescription(FString InDescription)
```

AST · строки 314–320

```
316 Если (!bIsLocked)
318   Записывает в Description значение InDescription
```

<a id="sym-910059"></a>

## UTakeMetaData::SetPresetOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 322 · function

```
void UTakeMetaData::SetPresetOrigin(UTakePreset * InPresetOrigin)
```

AST · строки 322–328

```
324 Если (!bIsLocked)
326   Записывает в PresetOrigin значение InPresetOrigin
```

<a id="sym-910060"></a>

## UTakeMetaData::SetLevelOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 330 · function

```
void UTakeMetaData::SetLevelOrigin(ULevel * InLevelOrigin)
```

AST · строки 330–338

```
332 Ветка препроцессора — #if WITH_EDITORONLY_DATA
333   Если (!bIsLocked)
335     Записывает в LevelOrigin значение InLevelOrigin
```

<a id="sym-910061"></a>

## UTakeMetaData::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 340 · function

```
void UTakeMetaData::SetFrameRateFromTimecode(bool InFromTimecode)
```

AST · строки 340–346

```
342 Если (!bIsLocked)
344   Записывает в bFrameRateFromTimecode значение InFromTimecode
```

<a id="sym-910062"></a>

## UTakeMetaData::OnTakeSlateChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 348 · function

```
UTakeMetaData::FOnTakeSlateChanged & UTakeMetaData::OnTakeSlateChanged()
```

Границы Ctags · строки 348–352

```
350 Объявляет — static FOnTakeSlateChanged OnSlateChanged;
351 Возвращает OnSlateChanged
```

<a id="sym-910063"></a>

## UTakeMetaData::OnTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 354 · function

```
UTakeMetaData::FOnTakeNumberChanged & UTakeMetaData::OnTakeNumberChanged()
```

Границы Ctags · строки 354–358

```
356 Объявляет — static FOnTakeNumberChanged OnTakeNumberChanged;
357 Возвращает OnTakeNumberChanged
```

<a id="sym-910064"></a>

## UTakeMetaData::ExtendAssetRegistryTags

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 360 · function

```
void UTakeMetaData::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 360–376

```
362 Вызывает IMovieSceneMetaDataInterface::ExtendAssetRegistryTags(Context)
364 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_Slate, Slate, FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
366 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_TakeNumber, LexToString(TakeNumber), FAssetRegistryTag::ETagType::TT_Numerical, FAssetRegistryTag::TD_None))
368 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_Timestamp, Timestamp.ToString(), FAssetRegistryTag::ETagType::TT_Chronological, FAssetRegistryTag::TD_Date | FAssetRegistryTag::TD_Time))
370 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_TimecodeIn, TimecodeIn.ToString(), FAssetRegistryTag::ETagType::TT_Numerical, FAssetRegistryTag::TD_None))
372 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_TimecodeOut, TimecodeOut.ToString(), FAssetRegistryTag::ETagType::TT_Numerical, FAssetRegistryTag::TD_None))
374 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_Description, Description, FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
```

<a id="sym-910065"></a>

## UTakeMetaData::ExtendAssetRegistryTagMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeMetaData.cpp, строка 380 · function

```
void UTakeMetaData::ExtendAssetRegistryTagMetaData(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 380–416

```
382 Вызывает OutMetadata.Add(AssetRegistryTag_Slate, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "Slate_Label", "Slate")) .SetTooltip( NSLOCTEXT("TakeMetaData", "Slate_Tip", "The slate that this level sequence was recorded with")) )
387 Вызывает OutMetadata.Add(AssetRegistryTag_TakeNumber, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "Take_Label", "Take #")) .SetTooltip( NSLOCTEXT("TakeMetaData", "Take_Tip", "The take number of this recorded level sequence")) )
392 Вызывает OutMetadata.Add(AssetRegistryTag_Timestamp, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "Timestamp_Label", "Timestamp")) .SetTooltip(NSLOCTEXT("TakeMetaData", "Timestamp_Tip", "The time that this take was started")) )
397 Вызывает OutMetadata.Add(AssetRegistryTag_TimecodeIn, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "TimecodeIn_Label", "Timecode In")) .SetTooltip(NSLOCTEXT("TakeMetaData", "TimecodeIn_Tip", "The timecode when this recording was started")) )
402 Вызывает OutMetadata.Add(AssetRegistryTag_TimecodeOut, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "TimecodeOut_Label", "Timecode Out")) .SetTooltip(NSLOCTEXT("TakeMetaData", "TimecodeOut_Tip", "The timecode when this recording was stopped")) )
407 Вызывает OutMetadata.Add(AssetRegistryTag_Description, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "Description_Label", "Description")) .SetTooltip( NSLOCTEXT("TakeMetaData", "Description_Tip", "User-specified description for this take")) )
412 Вызывает OutMetadata.Add(AssetRegistryTag_LevelPath, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TakeMetaData", "LevelPath_Label", "Map")) .SetTooltip( NSLOCTEXT("TakeMetaData", "LevelPath_Tip", "Map used for this take")) )
```

<a id="sym-910066"></a>

## UTakePreset::UTakePreset

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 19 · function

```
UTakePreset::UTakePreset(const FObjectInitializer & ObjInit)
```

AST · строки 19–21

```
20 Инициализирует — : Super(ObjInit)
21 Пустое тело функции.
```

<a id="sym-910067"></a>

## UTakePreset::GetOrCreateLevelSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 23 · function

```
ULevelSequence * UTakePreset::GetOrCreateLevelSequence()
```

AST · строки 23–30

```
25 Если (!LevelSequence)
27   Вызывает CreateLevelSequence()
29 Возвращает LevelSequence
```

<a id="sym-910068"></a>

## UTakePreset::OnTakePresetAllocated

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 32 · function

```
FSimpleMulticastDelegate & UTakePreset::OnTakePresetAllocated()
```

Границы Ctags · строки 32–35

```
34 Возвращает OnTakePresetAllocatedDelegate
```

<a id="sym-910069"></a>

## UTakePreset::AllocateTransientPreset

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 37 · function

```
UTakePreset * UTakePreset::AllocateTransientPreset(UTakePreset * TemplatePreset)
```

AST · строки 37–70

```
39 Объявляет — static const TCHAR* PackageName = TEXT("/Temp/TakeRecorder/PendingTake");
41 Объявляет — UTakePreset* ExistingPreset = FindObject<UTakePreset>(nullptr, TEXT("/Temp/TakeRecorder/PendingTake.PendingTake"));
42 Если (ExistingPreset)
44   Возвращает ExistingPreset
47 Объявляет — static FName DesiredName = "PendingTake";
49 Объявляет — UPackage* NewPackage = CreatePackage(PackageName);
50 Вызывает NewPackage->SetFlags(RF_Transient)
51 Вызывает NewPackage->AddToRoot()
53 Объявляет — UTakePreset* NewPreset = nullptr;
55 Если (TemplatePreset)
57   Записывает в NewPreset значение DuplicateObject<UTakePreset>(TemplatePreset, NewPackage, DesiredName)
58   Вызывает NewPreset->SetFlags(RF_Transient | RF_Transactional | RF_Standalone)
60 Иначе
62   Записывает в NewPreset значение NewObject<UTakePreset>(NewPackage, DesiredName, RF_Transient | RF_Transactional | RF_Standalone)
65 Вызывает NewPreset->GetOrCreateLevelSequence()
67 Вызывает OnTakePresetAllocatedDelegate.Broadcast()
69 Возвращает NewPreset
```

<a id="sym-910070"></a>

## UTakePreset::CreateLevelSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 72 · function

```
void UTakePreset::CreateLevelSequence()
```

AST · строки 72–113

```
74 Если (LevelSequence)
76   Вызывает LevelSequence->Modify()
78   Объявляет — FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), ULevelSequence::StaticClass(), "DEAD_TakePreset_LevelSequence");
79   Вызывает LevelSequence->Rename(*UniqueName.ToString(), GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors)
80   Записывает в LevelSequence значение nullptr
84 Объявляет — EObjectFlags SequenceFlags = GetFlags() & (RF_Transient | RF_Transactional);
85 Записывает в LevelSequence значение NewObject<ULevelSequence>(this, UTakePresetSettings::Get()->GetTargetRecordClass(), GetFName(), SequenceFlags)
86 Вызывает LevelSequence->Initialize()
88 Ветка препроцессора — #if WITH_EDITOR
89   Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
90   Объявляет — const float DefaultStartTime = ProjectSettings->DefaultStartTime;
91   Объявляет — const float DefaultDuration = ProjectSettings->DefaultDuration;
92   Ветка препроцессора — #else // WITH_EDITOR
94     Объявляет — const float DefaultStartTime = 0.0f;
95     Объявляет — const float DefaultDuration = 5.0f;
98 Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
99 Объявляет — FFrameNumber StartFrame = (DefaultStartTime * MovieScene->GetTickResolution()).RoundToFrame();
100 Объявляет — int32 Duration = (DefaultDuration * MovieScene->GetTickResolution()).RoundToFrame().Value;
102 Вызывает LevelSequence->GetMovieScene()->SetPlaybackRange(StartFrame, Duration)
104 Ветка препроцессора — #if WITH_EDITOR
105   Объявляет — FMovieSceneEditorData& EditorData = LevelSequence->GetMovieScene()->GetEditorData();
106   Записывает в EditorData.ViewStart значение -1.0
107   Записывает в EditorData.ViewEnd значение 5.0
108   Записывает в EditorData.WorkStart значение -1.0
109   Записывает в EditorData.WorkEnd значение 5.0
112 Вызывает OnLevelSequenceChangedEvent.Broadcast()
```

<a id="sym-910071"></a>

## UTakePreset::CopyFrom

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 115 · function

```
void UTakePreset::CopyFrom(UTakePreset * TemplatePreset)
```

AST · строки 115–127

```
117 Вызывает Modify()
119 Если (TemplatePreset && TemplatePreset->LevelSequence)
121   Вызывает CopyFrom(TemplatePreset->LevelSequence)
123 Иначе
125   Вызывает CreateLevelSequence()
```

<a id="sym-910072"></a>

## UTakePreset::CopyFrom

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 129 · function

```
void UTakePreset::CopyFrom(ULevelSequence * TemplateLevelSequence)
```

AST · строки 129–158

```
131 Вызывает Modify()
134 Объявляет — FName SequenceName = GetFName();
136 Если (TemplateLevelSequence)
139   Если (LevelSequence)
141     Вызывает LevelSequence->Modify()
143     Объявляет — FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), ULevelSequence::StaticClass(), "DEAD_TakePreset_LevelSequence");
144     Вызывает LevelSequence->Rename(*UniqueName.ToString(), GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
147   Объявляет — EObjectFlags SequenceFlags = GetFlags() & (RF_Transient | RF_Transactional);
149   Записывает в LevelSequence значение Cast<ULevelSequence>(StaticDuplicateObject(TemplateLevelSequence, this, SequenceName, SequenceFlags))
150   Вызывает LevelSequence->SetFlags(SequenceFlags)
152   Вызывает OnLevelSequenceChangedEvent.Broadcast()
154 Иначе
156   Вызывает CreateLevelSequence()
```

<a id="sym-910073"></a>

## UTakePreset::AddOnLevelSequenceChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 160 · function

```
FDelegateHandle UTakePreset::AddOnLevelSequenceChanged(const FSimpleDelegate & InHandler)
```

Возвращает результат OnLevelSequenceChangedEvent.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает OnLevelSequenceChangedEvent.Add(InHandler)
```

<a id="sym-910074"></a>

## UTakePreset::RemoveOnLevelSequenceChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 165 · function

```
void UTakePreset::RemoveOnLevelSequenceChanged(FDelegateHandle DelegateHandle)
```

Передаёт управление OnLevelSequenceChangedEvent.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает OnLevelSequenceChangedEvent.Remove(DelegateHandle)
```

<a id="sym-910075"></a>

## UTakePreset::PostTransacted

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePreset.cpp, строка 171 · function

```
void UTakePreset::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 171–179

```
173 Вызывает Super::PostTransacted(TransactionEvent)
175 Если (TransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(UTakePreset, LevelSequence)))
177   Вызывает OnLevelSequenceChangedEvent.Broadcast()
```

<a id="sym-910076"></a>

## UTakePresetSettings::UTakePresetSettings

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePresetSettings.cpp, строка 9 · function

```
UTakePresetSettings::UTakePresetSettings()
```

AST · строки 9–11

```
10 Инициализирует — : TargetRecordClass(ULevelSequence::StaticClass())
11 Пустое тело функции.
```

<a id="sym-910077"></a>

## UTakePresetSettings::Get

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePresetSettings.cpp, строка 13 · function

```
UTakePresetSettings * UTakePresetSettings::Get()
```

AST · строки 13–16

```
15 Возвращает GetMutableDefault<UTakePresetSettings>()
```

<a id="sym-910078"></a>

## UTakePresetSettings::GetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePresetSettings.cpp, строка 18 · function

```
UClass * UTakePresetSettings::GetTargetRecordClass() const
```

AST · строки 18–21

```
20 Возвращает TargetRecordClass.TargetRecordClass ? TargetRecordClass.TargetRecordClass.Get() : ULevelSequence::StaticClass()
```

<a id="sym-910079"></a>

## UTakePresetSettings::SetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePresetSettings.cpp, строка 23 · function

```
void UTakePresetSettings::SetTargetRecordClass(const TSoftClassPtr<ULevelSequence> & InClass)
```

AST · строки 23–33

```
25 Записывает в TargetRecordClass.TargetRecordClass значение InClass
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (FProperty* Property = FindFProperty<FProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(UTakePresetSettings, TargetRecordClass)))
29     Объявляет — FPropertyChangedEvent ChangedEvent(Property);
30     Вызывает PostEditChangeProperty(ChangedEvent)
```

<a id="sym-910080"></a>

## UTakePresetSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakePresetSettings.cpp, строка 36 · function

```
void UTakePresetSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 36–41

```
38 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
39 Вызывает SaveConfig()
40 Вызывает OnSettingsChangedDelegate.Broadcast()
```

<a id="sym-910081"></a>

## UTakeRecorderSource::UTakeRecorderSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSource.cpp, строка 9 · function

```
UTakeRecorderSource::UTakeRecorderSource(const FObjectInitializer & ObjInit)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjInit) ,bEnabled(true) ,TakeNumber(0)
14 Записывает в TrackTint значение FColor(127, 127, 127)
```

<a id="sym-910082"></a>

## UTakeRecorderSource::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSource.cpp, строка 18 · function

```
void UTakeRecorderSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18–23

```
20 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
22 Вызывает UTakeRecorderSources::OnSourceModified().Broadcast(this)
```

<a id="sym-910083"></a>

## UTakeRecorderSource::OverwriteExistingTrackData

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSource.cpp, строка 26 · function

```
bool UTakeRecorderSource::OverwriteExistingTrackData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-910084"></a>

## UTakeRecorderSource::GetDisplayIconImpl

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSource.cpp, строка 31 · function

```
const FSlateBrush * UTakeRecorderSource::GetDisplayIconImpl() const
```

AST · строки 31–34

```
33 Возвращает FSlateIconFinder::FindCustomIconBrushForClass(GetClass(), TEXT("ClassThumbnail"))
```

<a id="sym-910085"></a>

## UTakeRecorderSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSource.cpp, строка 36 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 36–39

```
38 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-910086"></a>

## UActorRecorderPropertyMap::PostEditUndo

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 9 · function

```
void UActorRecorderPropertyMap::PostEditUndo()
```

AST · строки 9–13

```
11 Вызывает Super::PostEditUndo()
12 Вызывает UpdateCachedValues()
```

<a id="sym-910087"></a>

## UActorRecorderPropertyMap::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 15 · function

```
void UActorRecorderPropertyMap::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 15–19

```
17 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
18 Вызывает UpdateCachedValues()
```

<a id="sym-910088"></a>

## UActorRecorderPropertyMap::UpdateCachedValues

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 22 · function

```
void UActorRecorderPropertyMap::UpdateCachedValues()
```

AST · строки 22–31

```
24 Перебор — for (UActorRecorderPropertyMap* Child: Children)
26   Записывает в Child->Parent значение this
27   Вызывает Child->UpdateCachedValues()
30 Вызывает ChildChanged()
```

<a id="sym-910089"></a>

## UActorRecorderPropertyMap::NumberOfComponentsRecordedOnThis

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 33 · function

```
int32 UActorRecorderPropertyMap::NumberOfComponentsRecordedOnThis() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Children.Num()
```

<a id="sym-910090"></a>

## UActorRecorderPropertyMap::NumberOfPropertiesRecordedOnThis

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 38 · function

```
int32 UActorRecorderPropertyMap::NumberOfPropertiesRecordedOnThis() const
```

AST · строки 38–44

```
40 Возвращает Algo::Accumulate(Properties, 0, [](int32 Result, const FActorRecordedProperty& Property) -> int32 { return (Property.bEnabled) ? Result+1 : Result; })
```

<a id="sym-910091"></a>

## UActorRecorderPropertyMap::NumberOfPropertiesRecordedOnThis::__anon23c851b60102

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 41 · function

```
int32 UActorRecorderPropertyMap::NumberOfPropertiesRecordedOnThis::__anon23c851b60102(int32 Result, const FActorRecordedProperty& Property)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Возвращает (Property.bEnabled) ? Result+1 : Result
```

<a id="sym-910092"></a>

## UActorRecorderPropertyMap::ChildChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourceProperty.cpp, строка 47 · function

```
void UActorRecorderPropertyMap::ChildChanged()
```

AST · строки 47–59

```
49 Записывает в RecordingInfo значение {NumberOfPropertiesRecordedOnThis(), NumberOfComponentsRecordedOnThis()}
50 Перебор — for (UActorRecorderPropertyMap* Child: Children)
52   Обновляет RecordingInfo операцией += с Child->RecordingInfo
55 Если (Parent.IsValid())
57   Вызывает Parent->ChildChanged()
```

<a id="sym-910093"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(SubSequenceSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-910094"></a>

## UTakeRecorderSources::UTakeRecorderSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 43 · function

```
UTakeRecorderSources::UTakeRecorderSources(const FObjectInitializer & ObjInit)
```

AST · строки 43–61

```
44 Инициализирует — : Super(ObjInit) , SourcesSerialNumber(0)
48 Если (!HasAnyFlags(RF_ClassDefaultObject))
50   Вызывает SetFlags(RF_Transactional)
53 Если (GEngine)
55   Объявляет — constexpr bool bIsRHS = true;
56   Вызывает GEngine->AddEngineStat(TEXT("STAT_TakeRecorderSources"), TEXT("STATCAT_TakeRecorder"), LOCTEXT("DisplayTakeRecorderSources", "Displays current take recorder sources in the stats panel."), UEngine::FEngineStatRender::CreateUObject(this, &UTakeRecorderSources::RenderStatTakeSources), nullptr, bIsRHS)
```

<a id="sym-910095"></a>

## UTakeRecorderSources::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 63 · function

```
UTakeRecorderSource * UTakeRecorderSources::AddSource(TSubclassOf<UTakeRecorderSource> InSourceType)
```

AST · строки 63–81

```
65 Объявляет — UTakeRecorderSource* NewSource = nullptr;
67 Если (UClass* Class = InSourceType.Get())
69   Записывает в NewSource значение NewObject<UTakeRecorderSource>(this, Class, NAME_None, RF_Transactional)
70   Если (ensure(NewSource))
72     Вызывает NewSource->Initialize()
73     Вызывает Sources.Add(NewSource)
74     Операция — ++SourcesSerialNumber
76     Вызывает OnSourceAdded().Broadcast(NewSource)
80 Возвращает NewSource
```

<a id="sym-910096"></a>

## UTakeRecorderSources::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 83 · function

```
void UTakeRecorderSources::RemoveSource(UTakeRecorderSource * InSource)
```

AST · строки 83–98

```
85 Если (InSource != nullptr)
87   Вызывает InSource->PreRemove()
90 Вызывает Sources.Remove(InSource)
93 Вызывает SourceSubSequenceMap.Remove(InSource)
95 Операция — ++SourcesSerialNumber
97 Вызывает OnSourceRemoved().Broadcast(InSource)
```

<a id="sym-910097"></a>

## UTakeRecorderSources::BindSourcesChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 100 · function

```
FDelegateHandle UTakeRecorderSources::BindSourcesChanged(const FSimpleDelegate & Handler)
```

Возвращает результат OnSourcesChangedEvent.Add с аргументами Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает OnSourcesChangedEvent.Add(Handler)
```

<a id="sym-910098"></a>

## UTakeRecorderSources::UnbindSourcesChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 105 · function

```
void UTakeRecorderSources::UnbindSourcesChanged(FDelegateHandle Handle)
```

Передаёт управление OnSourcesChangedEvent.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает OnSourcesChangedEvent.Remove(Handle)
```

<a id="sym-910099"></a>

## UTakeRecorderSources::OnSourceAdded

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 110 · function

```
UTakeRecorderSources::FOnSourceAdded & UTakeRecorderSources::OnSourceAdded()
```

Границы Ctags · строки 110–114

```
112 Объявляет — static FOnSourceAdded OnSourceAddedEvent;
113 Возвращает OnSourceAddedEvent
```

<a id="sym-910100"></a>

## UTakeRecorderSources::OnSourceRemoved

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 116 · function

```
UTakeRecorderSources::FOnSourceRemoved & UTakeRecorderSources::OnSourceRemoved()
```

Границы Ctags · строки 116–120

```
118 Объявляет — static FOnSourceRemoved OnSourceRemovedEvent;
119 Возвращает OnSourceRemovedEvent
```

<a id="sym-910101"></a>

## UTakeRecorderSources::OnSourceModified

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 122 · function

```
UTakeRecorderSources::FOnSourceModified & UTakeRecorderSources::OnSourceModified()
```

Границы Ctags · строки 122–126

```
124 Объявляет — static FOnSourceModified OnSourceModifiedEvent;
125 Возвращает OnSourceModifiedEvent
```

<a id="sym-910102"></a>

## UTakeRecorderSources::OnAddSourceForActorBinding

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 128 · function

```
UTakeRecorderSources::FOnActorBindingAdded & UTakeRecorderSources::OnAddSourceForActorBinding()
```

Границы Ctags · строки 128–132

```
130 Объявляет — static FOnActorBindingAdded OnActorBindingAddedDelegate;
131 Возвращает OnActorBindingAddedDelegate
```

<a id="sym-910103"></a>

## UTakeRecorderSources::AddSourceForActorBinding

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 134 · function

```
ULevelSequence * UTakeRecorderSources::AddSourceForActorBinding(AActor * InActor,ULevelSequence * InLevelSequence)
```

AST · строки 134–156

```
137 Вызывает check(OnAddSourceForActorBinding().IsBound())
138 Объявляет — UTakeRecorderSource* NewSource = OnAddSourceForActorBinding().Execute(InActor, InLevelSequence);
139 Если (ensure(NewSource))
141   Если (const IMovieSceneTrackRecorderHost* AsTrackRecorderHost = NewSource->AsTrackRecorderHost())
143     Объявляет — const bool bIsPossessable = AsTrackRecorderHost->GetTrackRecorderSettings().bRecordToPossessable;
144     Вызывает AddedActorPossessableBindings.Add(InActor, bIsPossessable)
148   Если (TObjectPtr<ULevelSequence>* Subsequence = SourceSubSequenceMap.Find(NewSource))
150     Возвращает *Subsequence
155 Возвращает InLevelSequence
```

<a id="sym-910104"></a>

## UTakeRecorderSources::IsActorPossessable

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 158 · function

```
bool UTakeRecorderSources::IsActorPossessable(const AActor * InActor) const
```

AST · строки 158–176

```
162 Если (const bool *AddedBinding = AddedActorPossessableBindings.Find(InActor))
164   Возвращает *AddedBinding
167 Перебор — for (const UTakeRecorderSource* Source : GetSources())
169   Если (Source && Source->IsActorSourceForActor(InActor))
171     Возвращает TakesUtils::IsSourcePossessable(Source)
175 Возвращает GetSettings().bRecordToPossessable
```

<a id="sym-910105"></a>

## UTakeRecorderSources::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 179 · function

```
void UTakeRecorderSources::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 179–199

```
181 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
183 Если (!PropertyChangedEvent.Property || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UTakeRecorderSources, Sources))
185   Операция — ++SourcesSerialNumber
190 Объявляет — int32 SlotIndex = 0;
191 Перебор — for (UTakeRecorderSource* Source : Sources)
193   Если (!Source)
195     Вызывает UE_LOGF(LogTakesCore, Warning, "Transacted source at slot %d is invalid will be ignored during recording.", SlotIndex)
197   Операция — SlotIndex++
```

<a id="sym-910106"></a>

## UTakeRecorderSources::StartPreRecordingRecursive

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 202 · function

```
void UTakeRecorderSources::StartPreRecordingRecursive(const TArray<UTakeRecorderSource * > & InSources,ULevelSequence * InRootSequence,TArray<UTakeRecorderSource * > & NewSourcesOut,FManifestSerializer * InManifestSerializer)
```

AST · строки 202–220

```
205 Вызывает AddedActorPossessableBindings.Empty()
207 Объявляет — TSet<FString> UsedTrackNames;
208 Вызывает PreRecordingRecursive(InSources, InRootSequence, NewSourcesOut, InManifestSerializer, UsedTrackNames)
210 Объявляет — TSet<UTakeRecorderSource*> AllSources(InSources);
211 Вызывает AllSources.Append(NewSourcesOut)
213 Перебор — for (UTakeRecorderSource* Source : AllSources)
215   Если (Source)
217     Вызывает Source->OnAllSourcesPreRecordingFinished()
```

<a id="sym-910107"></a>

## UTakeRecorderSources::PreRecordingRecursive

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 222 · function

```
void UTakeRecorderSources::PreRecordingRecursive(TArray<UTakeRecorderSource * > InSources,ULevelSequence * InRootSequence,TArray<UTakeRecorderSource * > & NewSourcesOut,FManifestSerializer * InManifestSerializer,TSet<FString> & UsedTrackNames)
```

AST · строки 222–409

```
226 Объявляет — TArray<UTakeRecorderSource*> NewSources;
231 Объявляет — const bool bCreateSequencerFolders = true;
232 Вызывает NewSourcesOut.Append(InSources)
234 Перебор — for (UTakeRecorderSource* Source : InSources)
236   Если (Source && Source->bEnabled)
238     Объявляет — ULevelSequence* TargetSequence = InRootSequence;
239     Объявляет — FMovieSceneSequenceID TargetSequenceID = MovieSceneSequenceID::Root;
244     Если (Settings.bRecordSourcesIntoSubSequences && Source->SupportsSubscenes())
246       Объявляет — const FString BaseSubSequenceTrackName = TakesUtils::SanitizeObjectName(Source->GetSubsceneTrackName(InRootSequence));
247       Объявляет — FString SubSequenceTrackName = BaseSubSequenceTrackName;
252       Объявляет — int32 DuplicateCount = 1;
253       Объявляет — bool bTrackNameAlreadyUsed = false;
254       Тело цикла — do
256         Вызывает UsedTrackNames.Add(SubSequenceTrackName, &bTrackNameAlreadyUsed)
257         Если (bTrackNameAlreadyUsed)
259           Записывает в SubSequenceTrackName значение FString::Printf(TEXT("%s_%s"), *BaseSubSequenceTrackName, *FString::FromInt(DuplicateCount++))
254       Условие продолжения — (bTrackNameAlreadyUsed)
265       Объявляет — const FString SubSequenceAssetName = TakesUtils::SanitizeObjectName(Source->GetSubsceneAssetName(InRootSequence));
266       Записывает в TargetSequence значение CreateSubSequenceForSource(InRootSequence, SubSequenceTrackName, SubSequenceAssetName, Settings)
270       Объявляет — const FString SequenceName = FPaths::GetBaseFilename(TargetSequence->GetPathName());
271       Объявляет — UMovieSceneSubTrack* SubsceneTrack = nullptr;
279       Ветка препроцессора — #if WITH_EDITOR
280         Если (Source->OverwriteExistingTrackData())
282           Перебор — for (UMovieSceneTrack* Track : InRootSequence->GetMovieScene()->GetTracks())
284             Если (Track->IsA<UMovieSceneSubTrack>())
288               Если (Track->GetDisplayName().ToString() == SubSequenceTrackName)
290                 Записывает в SubsceneTrack значение CastChecked<UMovieSceneSubTrack>(Track)
291                 Вызывает SubsceneTrack->RemoveAllAnimationData()
294                 Выходит из ближайшего цикла или switch — break;
303       Если (!SubsceneTrack)
305         Записывает в SubsceneTrack значение CastChecked<UMovieSceneSubTrack>(InRootSequence->GetMovieScene()->AddTrack(UMovieSceneSubTrack::StaticClass()))
309       Вызывает SubsceneTrack->ClearFlags(RF_Transactional)
311       Ветка препроцессора — #if WITH_EDITOR
313         Вызывает SubsceneTrack->SetDisplayName(FText::FromString(Source->GetSubsceneTrackName(InRootSequence)))
314         Вызывает SubsceneTrack->SetColorTint(Source->TrackTint)
318       Если (bCreateSequencerFolders)
320         Объявляет — UMovieSceneFolder* Folder = AddFolderForSource(Source, InRootSequence->GetMovieScene());
321         Вызывает Folder->AddChildTrack(SubsceneTrack)
327       Объявляет — FFrameNumber RecordStartFrame = Settings.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(FApp::GetTimecode().ToFrameNumber(TargetLevelSequenceDisplayRate)), TargetLevelSequenceDisplayRate, TargetLevelSequenceTickResolution).FloorToFrame() : InRootSequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue();
328       Объявляет — UMovieSceneSubSection* NewSubSection = SubsceneTrack->AddSequence(TargetSequence, RecordStartFrame, 0);
331       Вызывает NewSubSection->ClearFlags(RF_Transactional)
333       Вызывает NewSubSection->SetRowIndex(SubsceneTrack->GetMaxRowIndex() + 1)
334       Вызывает SubsceneTrack->FixRowIndices()
336       Записывает в TargetSequenceID значение NewSubSection->GetSequenceID()
338       Вызывает ActiveSubSections.Add(NewSubSection)
339       Если (InManifestSerializer)
341         Объявляет — FName SerializedType("SubSequence");
342         Объявляет — FManifestProperty ManifestProperty(SubSequenceAssetName, SerializedType, FGuid());
343         Вызывает InManifestSerializer->WriteFrameData(InManifestSerializer->FramesWritten, ManifestProperty)
345         Объявляет — FString AssetPath = InManifestSerializer->GetLocalCaptureDir();
347         Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
348         Если (!PlatformFile.DirectoryExists(*AssetPath))
350           Вызывает PlatformFile.CreateDirectory(*AssetPath)
353         Записывает в AssetPath значение AssetPath / SubSequenceAssetName
354         Если (!PlatformFile.DirectoryExists(*AssetPath))
356           Вызывает PlatformFile.CreateDirectory(*AssetPath)
359         Объявляет — TSharedPtr<FManifestSerializer> NewManifestSerializer = MakeShared<FManifestSerializer>();
360         Вызывает CreatedManifestSerializers.Add(NewManifestSerializer)
361         Записывает в InManifestSerializer значение NewManifestSerializer.Get()
363         Вызывает InManifestSerializer->SetLocalCaptureDir(AssetPath)
365         Объявляет — FManifestFileHeader Header(SubSequenceAssetName, SerializedType, FGuid());
366         Объявляет — FText Error;
367         Объявляет — FString FileName = FString::Printf(TEXT("%s_%s"), *(SerializedType.ToString()), *(SubSequenceAssetName));
369         Если (!InManifestSerializer->OpenForWrite(FileName, Header, Error))
371           Вызывает UE_LOGF(SubSequenceSerialization, Warning, "Error Opening Sequence Sequencer File: Subject '%ls' Error '%ls'", *(SubSequenceAssetName), *(Error.ToString()))
377     Записывает в SourceSubSequenceMap.FindOrAdd(Source) значение TargetSequence
379     Перебор — for (UTakeRecorderSource* NewlyAddedSource : Source->PreRecording(TargetSequence, TargetSequenceID, InRootSequence, InManifestSerializer))
382       Вызывает Sources.Add(NewlyAddedSource)
385       Вызывает NewSources.Add(NewlyAddedSource)
390     Если (!Settings.bRecordSourcesIntoSubSequences && bCreateSequencerFolders)
392       Если (UMovieSceneFolder* Folder = AddFolderForSource(Source, InRootSequence->GetMovieScene()))
396         Вызывает Source->AddContentsToFolder(Folder)
402 Если (NewSources.Num())
406   Вызывает PreRecordingRecursive(NewSources, InRootSequence, NewSourcesOut, InManifestSerializer, UsedTrackNames)
407   Операция — SourcesSerialNumber++
```

<a id="sym-910108"></a>

## UTakeRecorderSources::StartRecordingPreRecordedSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 411 · function

```
void UTakeRecorderSources::StartRecordingPreRecordedSources(const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 411–415

```
413 Вызывает StartRecordingTheseSources(PreRecordedSources, CurrentFrameTime)
414 Вызывает PreRecordedSources.Reset(0)
```

<a id="sym-910109"></a>

## UTakeRecorderSources::PreRecordSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 417 · function

```
void UTakeRecorderSources::PreRecordSources(TArray<UTakeRecorderSource * > InSources)
```

AST · строки 417–421

```
419 Вызывает PreRecordedSources.Reset(0)
420 Вызывает StartPreRecordingRecursive(InSources, CachedLevelSequence, PreRecordedSources, CachedManifestSerializer)
```

<a id="sym-910110"></a>

## UTakeRecorderSources::StartRecordingSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 424 · function

```
void UTakeRecorderSources::StartRecordingSource(TArray<UTakeRecorderSource * > InSources,const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 424–442

```
428 Объявляет — TArray<UTakeRecorderSource*> NewSources;
429 Вызывает StartPreRecordingRecursive(InSources, CachedLevelSequence, NewSources, CachedManifestSerializer)
434 Если (bIsRecording)
437   Объявляет — TSet<UTakeRecorderSource*> UniqueSources(InSources);
438   Вызывает UniqueSources.Append(NewSources)
439   Записывает в InSources значение UniqueSources.Array()
440   Вызывает StartRecordingTheseSources(InSources, CurrentFrameTime)
```

<a id="sym-910111"></a>

## UTakeRecorderSources::StartRecordingTheseSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 445 · function

```
void UTakeRecorderSources::StartRecordingTheseSources(const TArray<UTakeRecorderSource * > & InSources,const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 445–468

```
447 Объявляет — const FTimecode CurrentTimecode = FTimecode::FromFrameNumber(FFrameRate::TransformTime(CurrentFrameTime.Time, TargetLevelSequenceTickResolution, TargetLevelSequenceDisplayRate).FloorToFrame(), TargetLevelSequenceDisplayRate);
449 Перебор — for (UTakeRecorderSource* Source : InSources)
451   Если (Source && Source->bEnabled)
453     Если (Settings.bRecordSourcesIntoSubSequences && Source->SupportsSubscenes())
455       Перебор — for (const TObjectPtr<UMovieSceneSubSection>& ActiveSubSection : ActiveSubSections)
458         Если (ActiveSubSection->TimecodeSource.Timecode == FTimecode())
460           Вызывает SetSectionStartTimecode(ActiveSubSection, CurrentTimecode, CurrentFrameTime)
465     Вызывает Source->StartRecording(CurrentTimecode, CurrentFrameTime.Time.FloorToFrame(), SourceSubSequenceMap[Source])
```

<a id="sym-910112"></a>

## UTakeRecorderSources::SetSectionStartTimecode

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 470 · function

```
void UTakeRecorderSources::SetSectionStartTimecode(UMovieSceneSubSection * SubSection,const FTimecode & Timecode,const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 470–489

```
472 Записывает в SubSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode)
476 Объявляет — FFrameNumber RecordStartFrame = CurrentFrameTime.Time.FloorToFrame();
477 Вызывает SubSection->ExpandToFrame(RecordStartFrame + FFrameNumber(1))
478 Вызывает SubSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(RecordStartFrame))
482 Если (UMovieSceneSequence* SubSectionSequence = SubSection->GetSequence())
484   Если (UMovieScene* SubSectionMovieScene = SubSectionSequence->GetMovieScene())
486     Вызывает SubSectionMovieScene->SetPlaybackRange(TRange<FFrameNumber>(RecordStartFrame, RecordStartFrame + 1))
```

<a id="sym-910113"></a>

## UTakeRecorderSources::SetCachedAssets

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 492 · function

```
void UTakeRecorderSources::SetCachedAssets(class ULevelSequence * InSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 492–500

```
497 Записывает в CachedManifestSerializer значение InManifestSerializer
498 Записывает в CachedLevelSequence значение InSequence
499 Вызывает RecordedTimes.Empty()
```

<a id="sym-910114"></a>

## UTakeRecorderSources::PreRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 502 · function

```
void UTakeRecorderSources::PreRecording(class ULevelSequence * InSequence,const FQualifiedFrameTime & InCurrentFrameTime,FManifestSerializer * InManifestSerializer)
```

AST · строки 502–507

```
504 Записывает в CachedFrameTime значение InCurrentFrameTime
505 Вызывает SetCachedAssets(InSequence, InManifestSerializer)
506 Вызывает PreRecordSources(Sources)
```

<a id="sym-910115"></a>

## UTakeRecorderSources::StartRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 509 · function

```
void UTakeRecorderSources::StartRecording(class ULevelSequence * InSequence,const FQualifiedFrameTime & InCurrentFrameTime,FManifestSerializer * InManifestSerializer)
```

AST · строки 509–521

```
511 Записывает в CachedFrameTime значение InCurrentFrameTime
512 Записывает в bIsRecording значение true
513 Записывает в TargetLevelSequenceTickResolution значение InSequence->GetMovieScene()->GetTickResolution()
514 Записывает в TargetLevelSequenceDisplayRate значение InSequence->GetMovieScene()->GetDisplayRate()
516 Объявляет — FTimecode CurrentTimecode = FTimecode::FromFrameNumber(FFrameRate::TransformTime(InCurrentFrameTime.Time, TargetLevelSequenceTickResolution, TargetLevelSequenceDisplayRate).FloorToFrame(), TargetLevelSequenceDisplayRate);
518 Вызывает UE_LOGF(LogTakesCore, Log, "StartRecording: %ls", *CurrentTimecode.ToString())
520 Вызывает StartRecordingPreRecordedSources(InCurrentFrameTime)
```

<a id="sym-910116"></a>

## UTakeRecorderSources::AdvanceTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 523 · function

```
FFrameTime UTakeRecorderSources::AdvanceTime(const FQualifiedFrameTime & CurrentFrameTime,float DeltaTime)
```

AST · строки 523–527

```
525 Записывает в CachedFrameTime значение CurrentFrameTime
526 Возвращает CurrentFrameTime.ConvertTo(TargetLevelSequenceTickResolution)
```

<a id="sym-910117"></a>

## UTakeRecorderSources::TickRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 529 · function

```
FFrameTime UTakeRecorderSources::TickRecording(class ULevelSequence * InSequence,const FQualifiedFrameTime & CurrentFrameTime,float DeltaTime)
```

AST · строки 529–569

```
531 Записывает в CachedFrameTime значение CurrentFrameTime
533 Объявляет — FTimecode Timecode = FTimecode::FromFrameNumber(FFrameRate::TransformTime(CurrentFrameTime.Time, TargetLevelSequenceTickResolution, TargetLevelSequenceDisplayRate).FloorToFrame(), TargetLevelSequenceDisplayRate);
535 Ветка препроцессора — #if !NO_LOGGING
536   Вызывает UE_LOGF(LogTakesCore, VeryVerbose, "TickRecording: %ls", *Timecode.ToString())
539 Объявляет — bool bTimeIncremented = DeltaTime > 0.0f;
541 Если (bTimeIncremented)
543   Цикл — for (int32 SourceIndex = 0; SourceIndex < Sources.Num(); ++SourceIndex)
545     Если (Sources[SourceIndex] && Sources[SourceIndex]->bEnabled)
547       Вызывает Sources[SourceIndex]->TickRecording(CurrentFrameTime)
552 Если (FApp::GetCurrentFrameTime().IsSet())
554   Вызывает RecordedTimes.Add(TPair<FQualifiedFrameTime, FQualifiedFrameTime>(CurrentFrameTime, FApp::GetCurrentFrameTime().GetValue() ))
562 Объявляет — FFrameNumber EndFrame = CurrentFrameTime.Time.CeilToFrame();
563 Перебор — for (UMovieSceneSubSection* SubSection : ActiveSubSections)
566   Вызывает SubSection->ExpandToFrame(EndFrame)
568 Возвращает CurrentFrameTime.ConvertTo(TargetLevelSequenceTickResolution)
```

<a id="sym-910118"></a>

## UTakeRecorderSources::StopRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 571 · function

```
void UTakeRecorderSources::StopRecording(class ULevelSequence * InSequence,const bool bCancelled)
```

AST · строки 571–731

```
573 Вызывает UE_LOGF(LogTakesCore, Log, "StopRecording")
575 Записывает в bIsRecording значение false
577 Перебор — for (auto Source : Sources)
579   Если (Source && Source->bEnabled)
581     Вызывает Source->StopRecording(SourceSubSequenceMap[Source])
585 Объявляет — TArray<UTakeRecorderSource*> SourcesToRemove;
586 Перебор — for (auto Source : Sources)
588   Если (Source && Source->bEnabled)
590     Перебор — for (auto SourceToRemove : Source->PostRecording(SourceSubSequenceMap[Source], InSequence, bCancelled))
592       Вызывает SourcesToRemove.Add(SourceToRemove)
597 Если (SourcesToRemove.Num())
599   Перебор — for (auto SourceToRemove : SourcesToRemove)
601     Вызывает Sources.Remove(SourceToRemove)
603   Операция — ++SourcesSerialNumber
606 Перебор — for (UTakeRecorderSource* Source : Sources)
608   Если (Source)
610     Вызывает Source->FinalizeRecording()
615 Вызывает InSequence->GetMovieScene()->SetFlags(RF_Transactional)
616 Перебор — for (UMovieSceneSection* Section : InSequence->GetMovieScene()->GetAllSections())
618   Вызывает Section->MarkAsChanged()
625 Перебор — for (UMovieSceneSubSection* SubSection : ActiveSubSections)
627   Если (bCancelled)
629     Если (UMovieSceneTrack* SubTrack = Cast<UMovieSceneTrack>(SubSection->GetOuter()))
631       Вызывает SubTrack->RemoveSection(*SubSection)
634   Иначе
636     Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
637     Если (SubSequence)
639       Объявляет — const bool bUpperBoundOnly = false;
640       Вызывает TakesUtils::ClampPlaybackRangeToEncompassAllSections(SubSequence->GetMovieScene(), bUpperBoundOnly)
641       Вызывает TakesUtils::ResetViewAndWorkRange(SubSequence->GetMovieScene())
643       Ветка препроцессора — #if WITH_EDITOR
646         Если (Settings.bAutoLock)
648           Вызывает SubSequence->GetMovieScene()->SetReadOnly(true)
652       Объявляет — ULevelSequence* SequenceAsset = CastChecked<ULevelSequence>(SubSequence);
654       Ветка препроцессора — #if WITH_EDITOR
656         Объявляет — UMovieSceneShotMetaData* MovieSequenceMetaData = SequenceAsset->FindOrAddMetaData<UMovieSceneShotMetaData>();
657         Вызывает MovieSequenceMetaData->SetIsRecorded(true)
658         Вызывает MovieSequenceMetaData->SetIsSubSequence(true)
661         Объявляет — UTakeMetaData* TakeMetaData = SequenceAsset->FindMetaData<UTakeMetaData>();
662         Вызывает check(TakeMetaData)
663         Вызывает TakeMetaData->Lock()
666       Вызывает SubSection->SetRange(SubSequence->GetMovieScene()->GetPlaybackRange())
668       Перебор — for (UMovieSceneSection* Section : SubSequence->GetMovieScene()->GetAllSections())
670         Вызывает Section->MarkAsChanged()
674       Вызывает SubSequence->GetMovieScene()->SetFlags(RF_Transactional)
678     Вызывает SubSection->SetFlags(RF_Transactional)
680     Если (UMovieSceneTrack* SubTrack = Cast<UMovieSceneTrack>(SubSection->GetOuter()))
682       Вызывает SubTrack->SetFlags(RF_Transactional)
687 Если (Settings.bRemoveRedundantTracks)
689   Вызывает RemoveRedundantTracks()
692 Если (CreatedManifestSerializers.Num())
694   Перебор — for (auto Serializer : CreatedManifestSerializers)
696     Вызывает Serializer->Close()
700 Объявляет — TArray<UObject*> AssetsToCleanUp;
701 Перебор — for (const TTuple<TObjectPtr<UTakeRecorderSource>, TObjectPtr<ULevelSequence>>& SourceSubSequence : SourceSubSequenceMap)
704   Объявляет — const bool bIsValidSubSequence = SourceSubSequence.Value && SourceSubSequence.Value.Get() != InSequence;
705   Если (bIsValidSubSequence)
707     Если (bCancelled)
709       Вызывает AssetsToCleanUp.Add(SourceSubSequence.Value.Get())
711     Иначе
711       Если (Settings.bSaveRecordedAssets)
713         Объявляет — const bool bIsPossessable = TakesUtils::IsSourcePossessable(SourceSubSequence.Key);
714         Вызывает TakesUtils::SaveAsset(SourceSubSequence.Value, bIsPossessable)
719 Вызывает SourceSubSequenceMap.Empty()
720 Вызывает ActiveSubSections.Empty()
721 Вызывает CreatedManifestSerializers.Empty()
722 Записывает в CachedManifestSerializer значение nullptr
723 Записывает в CachedLevelSequence значение nullptr
725 Ветка препроцессора — #if WITH_EDITOR
726   Если (GEditor && AssetsToCleanUp.Num() > 0)
728     Вызывает ObjectTools::ForceDeleteObjects(AssetsToCleanUp, false)
```

<a id="sym-910119"></a>

## UTakeRecorderSources::FindExistingSubSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 733 · function

```
ULevelSequence * UTakeRecorderSources::FindExistingSubSequence(const ULevelSequence * InRootSequence,const FString & InSubSequenceAssetName)
```

AST · строки 733–749

```
735 Если (const UMovieSceneSubTrack* SubTrack = InRootSequence->GetMovieScene()->FindTrack<UMovieSceneSubTrack>())
738   Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
740     Объявляет — const UMovieSceneSubSection* SubSection = CastChecked<UMovieSceneSubSection>(Section);
741     Если (FPaths::GetBaseFilename(SubSection->GetSequence()->GetPathName()) == InSubSequenceAssetName)
743       Возвращает CastChecked<ULevelSequence>(SubSection->GetSequence())
748 Возвращает nullptr
```

<a id="sym-910120"></a>

## UTakeRecorderSources::CreateSubSequenceForSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 751 · function

```
ULevelSequence * UTakeRecorderSources::CreateSubSequenceForSource(ULevelSequence * InRootSequence,const FString & SubSequenceTrackName,const FString & SubSequenceAssetName,const FTakeRecorderSourcesSettings & InSettings)
```

AST · строки 751–824

```
754 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
757 Объявляет — const FString& SequenceDirectory = FPaths::GetPath(InRootSequence->GetPathName());
758 Объявляет — FString SequenceName = FPaths::GetBaseFilename(InRootSequence->GetPathName());
764 Объявляет — ULevelSequence* ExistingSubSequence = FindExistingSubSequence(InRootSequence, SubSequenceAssetName);
765 Если (ExistingSubSequence)
767   Вызывает UE_LOGF(LogTakesCore, Log, "Found existing sub-section for source %ls, duplicating sub-section for recording into.", *SubSequenceAssetName)
770 Объявляет — FString SubSequenceDirectory;
772 Ветка препроцессора — #if WITH_EDITOR
773   Если (const UTakeMetaData* AssetMetaData = InRootSequence->FindMetaData<UTakeMetaData>())
776     Объявляет — UTakeRecorderNamingTokensContext* Context = NewObject<UTakeRecorderNamingTokensContext>();
777     Записывает в Context->TakeMetaData значение AssetMetaData
778     Записывает в SubSequenceDirectory значение InSettings.SubSequenceDirectory
779     Записывает в SubSequenceDirectory значение AssetMetaData->GenerateAssetPath(SubSequenceDirectory, Context)
783 Если (SubSequenceDirectory.IsEmpty())
786   Записывает в SubSequenceDirectory значение FString::Printf(TEXT("%s_Subscenes"), *SequenceName)
789 Объявляет — FString NewPath = FString::Printf(TEXT("%s/%s/%s"), *SequenceDirectory, *SubSequenceDirectory, *SubSequenceAssetName);
791 Объявляет — ULevelSequence* OutAsset = nullptr;
792 Вызывает TakesUtils::CreateNewAssetPackage<ULevelSequence>(NewPath, OutAsset, nullptr, ExistingSubSequence, InRootSequence->GetClass())
793 Если (OutAsset)
796   Вызывает OutAsset->Initialize()
800   Если (!ExistingSubSequence)
803     Вызывает OutAsset->GetMovieScene()->ClearFlags(RF_Transactional)
805     Вызывает OutAsset->GetMovieScene()->SetTickResolutionDirectly(InRootSequence->GetMovieScene()->GetTickResolution())
806     Вызывает OutAsset->GetMovieScene()->SetDisplayRate(InRootSequence->GetMovieScene()->GetDisplayRate())
809   Ветка препроцессора — #if WITH_EDITOR
810     Если (UTakeMetaData* TakeMetaData = InRootSequence->FindMetaData<UTakeMetaData>())
812       Объявляет — UTakeMetaData* OutTakeMetaData = OutAsset->CopyMetaData(TakeMetaData);
815       Вызывает OutTakeMetaData->SetSlate(TakeMetaData->GetSlate() + TEXT("_") + SubSequenceTrackName, false)
819   Вызывает OutAsset->MarkPackageDirty()
820   Вызывает FAssetRegistryModule::AssetCreated(OutAsset)
823 Возвращает OutAsset
```

<a id="sym-910121"></a>

## UTakeRecorderSources::AddFolderForSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 826 · function

```
UMovieSceneFolder * UTakeRecorderSources::AddFolderForSource(const UTakeRecorderSource * InSource,UMovieScene * InMovieScene)
```

AST · строки 826–875

```
828 Вызывает check(InSource)
829 Вызывает check(InMovieScene)
831 Если (!InSource->ShouldCreateFolderForContents())
833   Возвращает nullptr
842 Объявляет — UMovieSceneFolder* FolderToUse = nullptr;
844 Объявляет — FName FolderName = *InSource->GetName();
846 Ветка препроцессора — #if WITH_EDITOR
848   Записывает в FolderName значение FName(*InSource->GetClass()->GetMetaData(FName("Category")))
849   Перебор — for (UMovieSceneFolder* Folder : InMovieScene->GetRootFolders())
851     Если (Folder->GetFolderName() == FolderName)
853       Записывает в FolderToUse значение Folder
854       Выходит из ближайшего цикла или switch — break;
860 Если (FolderToUse == nullptr)
862   Записывает в FolderToUse значение NewObject<UMovieSceneFolder>(InMovieScene, NAME_None, RF_Transactional)
863   Вызывает FolderToUse->SetFolderName(FolderName)
864   Ветка препроцессора — #if WITH_EDITOR
865     Вызывает InMovieScene->AddRootFolder(FolderToUse)
869 Ветка препроцессора — #if WITH_EDITOR
871   Записывает в InMovieScene->GetEditorData().ExpansionStates.FindOrAdd(FolderName.ToString()) значение FMovieSceneExpansionState(true)
874 Возвращает FolderToUse
```

<a id="sym-910122"></a>

## UTakeRecorderSources::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 877 · function

```
void UTakeRecorderSources::RemoveRedundantTracks()
```

AST · строки 877–946

```
879 Объявляет — TArray<FGuid> ReferencedBindings;
880 Перебор — for (auto SourceSubSequence : SourceSubSequenceMap)
882   Объявляет — ULevelSequence* LevelSequence = SourceSubSequence.Value;
883   Если (!LevelSequence)
885     Переходит к следующей итерации — continue;
888   Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
889   Если (!MovieScene)
891     Переходит к следующей итерации — continue;
894   Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
896     Вызывает Section->GetReferencedBindings(ReferencedBindings)
901 Перебор — for (auto SourceSubSequence : SourceSubSequenceMap)
903   Объявляет — ULevelSequence* LevelSequence = SourceSubSequence.Value;
904   Если (!LevelSequence)
906     Переходит к следующей итерации — continue;
909   Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
910   Если (!MovieScene)
912     Переходит к следующей итерации — continue;
915   Объявляет — TArray<FGuid> ParentBindings;
916   Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
918     Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Binding.GetObjectGuid());
919     Если (Possessable)
921       Вызывает ParentBindings.Add(Possessable->GetParent())
925   Объявляет — TArray<FGuid> BindingsToRemove;
926   Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
928     Если (Binding.GetTracks().Num() == 0 && !ReferencedBindings.Contains(Binding.GetObjectGuid()) && !ParentBindings.Contains(Binding.GetObjectGuid()))
930       Вызывает BindingsToRemove.Add(Binding.GetObjectGuid())
934   Если (BindingsToRemove.Num() == 0)
936     Переходит к следующей итерации — continue;
939   Перебор — for (FGuid BindingToRemove : BindingsToRemove)
941     Вызывает MovieScene->RemovePossessable(BindingToRemove)
944   Вызывает UE_LOGF(LogTakesCore, Log, "Removed %d unused object bindings in (%ls)", BindingsToRemove.Num(), *LevelSequence->GetName())
```

<a id="sym-910123"></a>

## UTakeRecorderSources::RenderStatTakeSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 949 · function

```
int32 UTakeRecorderSources::RenderStatTakeSources(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 949–985

```
951 Вызывает check(GEngine)
952 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GEngine->GetSmallFont() : GEngine->GetMediumFont();
953 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight());
955 Объявляет — float CharWidth, CharHeight;
956 Вызывает Font->GetCharSize(TEXT(' '), CharWidth, CharHeight)
957 Объявляет — auto RenderStatForSource = [RowHeight, World, Viewport, Font, Canvas, CharWidth, X, &Y](UTakeRecorderSource* Source) mutable { FText DisplayText = Source->GetDisplayText(); FString DrawString = FString::Printf(TEXT("TakeRecorderSource: %s"), *DisplayText.ToString()); X = X - Font->GetStringSize(*DrawString); Canvas->DrawShadowedString(X, Y, *DrawString, Font, FColor::Green); Y += RowHeight; };
966 Объявляет — int32 NumSources = 0;
967 Перебор — for (UTakeRecorderSource* Source : Sources)
969   Если (Source && Source->bEnabled)
971     Вызывает RenderStatForSource(Source)
972     Операция — NumSources ++
976 Если (NumSources == 0)
978   Объявляет — FString DisplayText = TEXT("No Take Recorder sources assigned");
979   Записывает в X значение X - Font->GetStringSize(*DisplayText)
981   Вызывает Canvas->DrawShadowedString(X, Y, *DisplayText, Font, FColor::Red)
982   Обновляет Y операцией += с RowHeight
984 Возвращает Y
```

<a id="sym-910124"></a>

## UTakeRecorderSources::RenderStatTakeSources::__anon69117c040102

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSources.cpp, строка 958 · function

```
UTakeRecorderSources::RenderStatTakeSources::__anon69117c040102(UTakeRecorderSource* Source)
```

Лямбда AST · строки 958–964

```
957 Захват лямбды — [RowHeight, World, Viewport, Font, Canvas, CharWidth, X, &Y]
959 Объявляет — FText DisplayText = Source->GetDisplayText();
960 Объявляет — FString DrawString = FString::Printf(TEXT("TakeRecorderSource: %s"), *DisplayText.ToString());
961 Записывает в X значение X - Font->GetStringSize(*DrawString)
962 Вызывает Canvas->DrawShadowedString(X, Y, *DrawString, Font, FColor::Green)
963 Обновляет Y операцией += с RowHeight
```

<a id="sym-910125"></a>

## UTakeRecorderSourcesManagerImpl::Initialize

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 9 · function

```
void UTakeRecorderSourcesManagerImpl::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-910126"></a>

## UTakeRecorderSourcesManagerImpl::Deinitialize

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 13 · function

```
void UTakeRecorderSourcesManagerImpl::Deinitialize()
```

Передаёт управление RuntimeSources.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает RuntimeSources.Empty()
```

<a id="sym-910127"></a>

## UTakeRecorderSourcesManagerImpl::CopySources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 18 · function

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::CopySources(ULevelSequence * FromSequence,ULevelSequence * ToSequence)
```

AST · строки 18–38

```
20 Если (!IsValid(FromSequence) || !IsValid(ToSequence))
22   Возвращает nullptr
25 Если (UTakeRecorderSources* FoundSources = FindSources(FromSequence))
27   Ветка препроцессора — #if WITH_EDITOR
29     Возвращает ToSequence->CopyMetaData<UTakeRecorderSources>(FoundSources)
30     Ветка препроцессора — #else // WITH_EDITOR
31       Объявляет — UTakeRecorderSources* CopiedSources = DuplicateObject(FoundSources, ToSequence);
32       Вызывает RuntimeSources.Add(ToSequence, CopiedSources)
33       Возвращает CopiedSources
37 Возвращает nullptr
```

<a id="sym-910128"></a>

## UTakeRecorderSourcesManagerImpl::CopySources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 40 · function

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::CopySources(UTakeRecorderSources * InSources,ULevelSequence * ToSequence)
```

AST · строки 40–55

```
42 Если (!IsValid(ToSequence))
44   Возвращает nullptr
47 Ветка препроцессора — #if WITH_EDITOR
49   Возвращает ToSequence->CopyMetaData<UTakeRecorderSources>(InSources)
50   Ветка препроцессора — #else // WITH_EDITOR
51     Объявляет — UTakeRecorderSources* CopiedSources = DuplicateObject(InSources, ToSequence);
52     Вызывает RuntimeSources.Add(ToSequence, CopiedSources)
53     Возвращает CopiedSources
```

<a id="sym-910129"></a>

## UTakeRecorderSourcesManagerImpl::FindSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 57 · function

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::FindSources(const ULevelSequence * InSequence) const
```

AST · строки 57–79

```
59 Если (!IsValid(InSequence))
61   Возвращает nullptr
64 Ветка препроцессора — #if WITH_EDITOR
66   Если (UTakeRecorderSources* MetaDataSources = InSequence->FindMetaData<UTakeRecorderSources>())
68     Возвращает MetaDataSources
70   Ветка препроцессора — #else // WITH_EDITOR
72     Если (TObjectPtr<UTakeRecorderSources> const* SourcesPtr = RuntimeSources.Find(InSequence))
74       Возвращает *SourcesPtr
78 Возвращает nullptr
```

<a id="sym-910130"></a>

## UTakeRecorderSourcesManagerImpl::FindOrAddSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 81 · function

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::FindOrAddSources(ULevelSequence * InSequence)
```

AST · строки 81–100

```
83 Если (!IsValid(InSequence))
85   Возвращает nullptr
88 Ветка препроцессора — #if WITH_EDITOR
89   Возвращает InSequence->FindOrAddMetaData<UTakeRecorderSources>()
90   Ветка препроцессора — #else // WITH_EDITOR
91     Если (UTakeRecorderSources* FoundSources = FindSources(InSequence))
93       Возвращает FoundSources
96     Объявляет — UTakeRecorderSources* NewSources = NewObject<UTakeRecorderSources>(InSequence);
97     Вызывает RuntimeSources.Add(InSequence, NewSources)
98     Возвращает NewSources
```

<a id="sym-910131"></a>

## UTakeRecorderSourcesManagerImpl::HasSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 102 · function

```
bool UTakeRecorderSourcesManagerImpl::HasSources(const ULevelSequence * InSequence) const
```

AST · строки 102–105

```
104 Возвращает FindSources(InSequence) != nullptr
```

<a id="sym-910132"></a>

## UTakeRecorderSourcesManagerImpl::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 107 · function

```
UTakeRecorderSource * UTakeRecorderSourcesManagerImpl::AddSource(ULevelSequence * InSequence,const TSubclassOf<UTakeRecorderSource> InSourceClass)
```

AST · строки 107–114

```
109 Если (UTakeRecorderSources* FoundSources = FindOrAddSources(InSequence))
111   Возвращает FoundSources->AddSource(InSourceClass)
113 Возвращает nullptr
```

<a id="sym-910133"></a>

## UTakeRecorderSourcesManagerImpl::RemoveSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 116 · function

```
void UTakeRecorderSourcesManagerImpl::RemoveSources(ULevelSequence * InSequence)
```

AST · строки 116–128

```
118 Если (!IsValid(InSequence))
120   Завершает вызов без значения
123 Ветка препроцессора — #if WITH_EDITOR
124   Вызывает InSequence->RemoveMetaData<UTakeRecorderSources>()
125   Ветка препроцессора — #else // WITH_EDITOR
126     Вызывает RuntimeSources.Remove(InSequence)
```

<a id="sym-910134"></a>

## UTakeRecorderSourcesManagerImpl::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.cpp, строка 130 · function

```
void UTakeRecorderSourcesManagerImpl::RemoveSource(ULevelSequence * InSequence,UTakeRecorderSource * InSource)
```

AST · строки 130–141

```
132 Если (!IsValid(InSource))
134   Завершает вызов без значения
137 Если (UTakeRecorderSources* FoundSources = FindSources(InSequence))
139   Вызывает FoundSources->RemoveSource(InSource)
```

<a id="sym-910135"></a>

## UTakeRecorderSourcesManagerImpl::Initialize

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 27 · prototype

```
void UTakeRecorderSourcesManagerImpl::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0911.md#sym-910125)

Комментарий исходника

```
~ Begin UEngineSubsystem
```

<a id="sym-910136"></a>

## UTakeRecorderSourcesManagerImpl::Deinitialize

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 28 · prototype

```
void UTakeRecorderSourcesManagerImpl::Deinitialize()
```

[Разбор связанной реализации](symbols-0911.md#sym-910126)

<a id="sym-910137"></a>

## UTakeRecorderSourcesManagerImpl::CopySources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 32 · prototype

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::CopySources(ULevelSequence * FromSequence,ULevelSequence * ToSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910127)

Комментарий исходника

```
~ Begin ITakeRecorderSourcesManager
```

<a id="sym-910138"></a>

## UTakeRecorderSourcesManagerImpl::CopySources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 33 · prototype

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::CopySources(UTakeRecorderSources * InSources,ULevelSequence * ToSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910128)

<a id="sym-910139"></a>

## UTakeRecorderSourcesManagerImpl::FindSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 34 · prototype

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::FindSources(const ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910129)

<a id="sym-910140"></a>

## UTakeRecorderSourcesManagerImpl::FindOrAddSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 35 · prototype

```
UTakeRecorderSources * UTakeRecorderSourcesManagerImpl::FindOrAddSources(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910130)

<a id="sym-910141"></a>

## UTakeRecorderSourcesManagerImpl::HasSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 36 · prototype

```
bool UTakeRecorderSourcesManagerImpl::HasSources(const ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910131)

<a id="sym-910142"></a>

## UTakeRecorderSourcesManagerImpl::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 37 · prototype

```
UTakeRecorderSource * UTakeRecorderSourcesManagerImpl::AddSource(ULevelSequence * InSequence,const TSubclassOf<UTakeRecorderSource> InSourceClass)
```

[Разбор связанной реализации](symbols-0911.md#sym-910132)

<a id="sym-910143"></a>

## UTakeRecorderSourcesManagerImpl::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 38 · prototype

```
void UTakeRecorderSourcesManagerImpl::RemoveSource(ULevelSequence * InSequence,UTakeRecorderSource * InSource)
```

[Разбор связанной реализации](symbols-0911.md#sym-910134)

<a id="sym-910144"></a>

## UTakeRecorderSourcesManagerImpl::RemoveSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderSourcesManagerImpl.h, строка 39 · prototype

```
void UTakeRecorderSourcesManagerImpl::RemoveSources(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910133)

<a id="sym-910145"></a>

## UE::TakesCore::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderTimeProcessing.cpp, строка 15 · function

```
void UE::TakesCore::ProcessRecordedTimes(ULevelSequence * InSequence,UMovieSceneTakeTrack * TakeTrack,const TOptional<TRange<FFrameNumber>> & FrameRange,const FArrayOfRecordedTimePairs & RecordedTimes)
```

AST · строки 15–77

```
18 Вызывает check(TakeTrack)
19 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
24 Объявляет — const FMovieSceneTimecodeSource EarliestTimecodeSource = MovieScene->GetEarliestTimecodeSource();
26 Вызывает TakeTrack->RemoveAllAnimationData()
28 Объявляет — UMovieSceneTakeSection* TakeSection = Cast<UMovieSceneTakeSection>(TakeTrack->CreateNewSection());
29 Вызывает TakeTrack->AddSection(*TakeSection)
31 Если (FrameRange.IsSet())
33   Объявляет — FTimecodeExtractionData Data = ExtractIntoTimecodeArrays(MovieScene, *FrameRange, RecordedTimes);
34   Вызывает TakeSection->HoursCurve.Set(Data.Times, MoveTemp(Data.Hours))
35   Вызывает TakeSection->MinutesCurve.Set(Data.Times, MoveTemp(Data.Minutes))
36   Вызывает TakeSection->SecondsCurve.Set(Data.Times, MoveTemp(Data.Seconds))
37   Вызывает TakeSection->FramesCurve.Set(Data.Times, MoveTemp(Data.Frames))
39   Вызывает TakeSection->SubFramesCurve.Set(MoveTemp(Data.Times), MoveTemp(Data.SubFrames))
40   Вызывает TakeSection->RateCurve.SetDefault(Data.TCRate.AsDecimal())
46 Если (TakeSection->HoursCurve.GetNumKeys() > 0)
50   Объявляет — const int32 Hours = TakeSection->HoursCurve.GetValues()[0];
51   Объявляет — const int32 Minutes = TakeSection->MinutesCurve.GetValues()[0];
52   Объявляет — const int32 Seconds = TakeSection->SecondsCurve.GetValues()[0];
53   Объявляет — const int32 Frames = TakeSection->FramesCurve.GetValues()[0];
54   Объявляет — const bool bIsDropFrame = false;
55   Объявляет — const FTimecode Timecode(Hours, Minutes, Seconds, Frames, bIsDropFrame);
56   Записывает в TakeSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode)
58 Иначе
63   Записывает в TakeSection->TimecodeSource значение EarliestTimecodeSource
66 Ветка препроцессора — #if WITH_EDITORONLY_DATA
67   Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
69     Вызывает TakeSection->Slate.SetDefault(FString::Printf(TEXT("%s_%d"), *TakeMetaData->GetSlate(), TakeMetaData->GetTakeNumber()))
73 Если (TakeSection->GetAutoSizeRange().IsSet())
75   Вызывает TakeSection->SetRange(TakeSection->GetAutoSizeRange().GetValue())
```

<a id="sym-910146"></a>

## UE::TakesCore::ExtractIntoTimecodeArrays

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderTimeProcessing.cpp, строка 79 · function

```
FTimecodeExtractionData UE::TakesCore::ExtractIntoTimecodeArrays(UMovieScene * InMovieScene,const TRange<FFrameNumber> & InRange,const FArrayOfRecordedTimePairs & InRecordedTimes,ETimecodeExtractionFlags InFlags)
```

AST · строки 79–157

```
84 Объявляет — const int32 Num = InRecordedTimes.Num();
85 Объявляет — const auto Reserve = [InFlags, Num](auto& Array, ETimecodeExtractionFlags RequiredFlag) { if (EnumHasAnyFlags(InFlags, RequiredFlag)) { Array.Reserve(Num); } };
92 Объявляет — const auto AddItem = [InFlags](auto& Array, const auto& Value, ETimecodeExtractionFlags RequiredFlag) { if (EnumHasAnyFlags(InFlags, RequiredFlag)) { Array.Add(Value); } };
100 Объявляет — TArray<int32> Hours, Minutes, Seconds, Frames;
101 Объявляет — TArray<FMovieSceneFloatValue> SubFrames;
102 Объявляет — TArray<FFrameNumber> Times;
103 Вызывает Reserve(Hours, ETimecodeExtractionFlags::Hours)
104 Вызывает Reserve(Minutes, ETimecodeExtractionFlags::Minutes)
105 Вызывает Reserve(Seconds, ETimecodeExtractionFlags::Seconds)
106 Вызывает Reserve(Frames, ETimecodeExtractionFlags::Frames)
107 Вызывает Reserve(SubFrames, ETimecodeExtractionFlags::Subframes)
108 Вызывает Reserve(Times, ETimecodeExtractionFlags::Times)
110 Объявляет — const FFrameRate TickResolution = InMovieScene->GetTickResolution();
111 Объявляет — const FFrameRate DisplayRate = InMovieScene->GetDisplayRate();
112 Объявляет — FFrameRate TCRate = TickResolution;
113 Перебор — for (const TPair<FQualifiedFrameTime, FQualifiedFrameTime>& RecordedTimePair : InRecordedTimes)
115   Объявляет — const FFrameNumber FrameNumber = RecordedTimePair.Key.Time.FrameNumber;
116   Если (!InRange.Contains(FrameNumber))
118     Переходит к следующей итерации — continue;
121   Объявляет — const FTimecode Timecode = RecordedTimePair.Value.ToTimecode();
122   Записывает в TCRate значение RecordedTimePair.Value.Rate
123   Вызывает AddItem(Hours, Timecode.Hours, ETimecodeExtractionFlags::Hours)
124   Вызывает AddItem(Minutes, Timecode.Minutes, ETimecodeExtractionFlags::Minutes)
125   Вызывает AddItem(Seconds, Timecode.Seconds, ETimecodeExtractionFlags::Seconds)
126   Вызывает AddItem(Frames, Timecode.Frames, ETimecodeExtractionFlags::Frames)
128   Объявляет — FMovieSceneFloatValue SubFrame;
129   Если (RecordedTimePair.Value.Time.GetSubFrame() > 0)
133     Записывает в SubFrame.Value значение RecordedTimePair.Value.Time.GetSubFrame()
135   Иначе
137     Объявляет — const FFrameTime FrameTime = FFrameRate::TransformTime(RecordedTimePair.Key.Time, TickResolution, DisplayRate);
138     Объявляет — const FQualifiedFrameTime FrameTimeAsTimeCodeRate(FrameTime, TCRate);
139     Записывает в SubFrame.Value значение FrameTimeAsTimeCodeRate.Time.GetSubFrame()
142   Записывает в SubFrame.InterpMode значение ERichCurveInterpMode::RCIM_Linear
143   Вызывает AddItem(SubFrames, SubFrame, ETimecodeExtractionFlags::Subframes)
144   Вызывает AddItem(Times, FrameNumber, ETimecodeExtractionFlags::Times)
147 Вызывает Hours.Shrink()
148 Вызывает Minutes.Shrink()
149 Вызывает Seconds.Shrink()
150 Вызывает Frames.Shrink()
151 Вызывает SubFrames.Shrink()
152 Вызывает Times.Shrink()
153 Возвращает FTimecodeExtractionData { MoveTemp(Hours), MoveTemp(Minutes), MoveTemp(Seconds), MoveTemp(Frames), MoveTemp(SubFrames), MoveTemp(Times), TCRate }
```

<a id="sym-910147"></a>

## UE::TakesCore::ExtractIntoTimecodeArrays::__anon1026c6ec0102

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderTimeProcessing.cpp, строка 86 · function

```
UE::TakesCore::ExtractIntoTimecodeArrays::__anon1026c6ec0102(auto& Array, ETimecodeExtractionFlags RequiredFlag)
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — [InFlags, Num]
87 Если (EnumHasAnyFlags(InFlags, RequiredFlag))
89   Вызывает Array.Reserve(Num)
```

<a id="sym-910148"></a>

## UE::TakesCore::ExtractIntoTimecodeArrays::__anon1026c6ec0202

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakeRecorderTimeProcessing.cpp, строка 93 · function

```
UE::TakesCore::ExtractIntoTimecodeArrays::__anon1026c6ec0202(auto& Array, const auto& Value, ETimecodeExtractionFlags RequiredFlag)
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — [InFlags]
94 Если (EnumHasAnyFlags(InFlags, RequiredFlag))
96   Вызывает Array.Add(Value)
```

<a id="sym-910149"></a>

## UTakesCoreBlueprintLibrary::ComputeNextTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreBlueprintLibrary.cpp, строка 16 · function

```
int32 UTakesCoreBlueprintLibrary::ComputeNextTakeNumber(const FString & Slate)
```

AST · строки 16–32

```
18 Объявляет — int32 MaxTake = 0;
20 Перебор — for (const FAssetData& Asset : FindTakes(Slate))
22   Объявляет — FAssetDataTagMapSharedView::FFindTagResult TakeNumberTag = Asset.TagsAndValues.FindTag(UTakeMetaData::AssetRegistryTag_TakeNumber);
24   Объявляет — int32 ThisTakeNumber = 0;
25   Если (TakeNumberTag.IsSet() && LexTryParseString(ThisTakeNumber, *TakeNumberTag.GetValue()))
27     Записывает в MaxTake значение FMath::Max(MaxTake, ThisTakeNumber)
31 Возвращает MaxTake + 1
```

<a id="sym-910150"></a>

## UTakesCoreBlueprintLibrary::FindTakes

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreBlueprintLibrary.cpp, строка 34 · function

```
TArray<FAssetData> UTakesCoreBlueprintLibrary::FindTakes(const FString & Slate,int32 TakeNumber)
```

AST · строки 34–55

```
36 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
38 Объявляет — FARFilter Filter;
39 Вызывает Filter.ClassPaths.Add(ULevelSequence::StaticClass()->GetClassPathName())
40 Вызывает Filter.TagsAndValues.Add(UTakeMetaData::AssetRegistryTag_Slate, Slate)
41 Записывает в Filter.bRecursiveClasses значение true
43 Объявляет — TArray<FAssetData> AllAssets;
44 Вызывает AssetRegistry.GetAssets(Filter, AllAssets)
47 Если (TakeNumber > 0 && AllAssets.Num() > 0)
49   Объявляет — FARFilter TakeFilter;
50   Вызывает TakeFilter.TagsAndValues.Add(UTakeMetaData::AssetRegistryTag_TakeNumber, LexToString(TakeNumber))
51   Вызывает AssetRegistry.RunAssetsThroughFilter(AllAssets, TakeFilter)
54 Возвращает AllAssets
```

<a id="sym-910151"></a>

## UTakesCoreBlueprintLibrary::SetOnTakeRecorderSlateChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreBlueprintLibrary.cpp, строка 57 · function

```
void UTakesCoreBlueprintLibrary::SetOnTakeRecorderSlateChanged(FOnTakeRecorderSlateChanged OnTakeRecorderSlateChanged)
```

Выполняет присваивание TakeRecorderSlateChanged из OnTakeRecorderSlateChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в TakeRecorderSlateChanged значение OnTakeRecorderSlateChanged
```

<a id="sym-910152"></a>

## UTakesCoreBlueprintLibrary::SetOnTakeRecorderTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreBlueprintLibrary.cpp, строка 62 · function

```
void UTakesCoreBlueprintLibrary::SetOnTakeRecorderTakeNumberChanged(FOnTakeRecorderTakeNumberChanged OnTakeRecorderTakeNumberChanged)
```

Выполняет присваивание TakeRecorderTakeNumberChanged из OnTakeRecorderTakeNumberChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в TakeRecorderTakeNumberChanged значение OnTakeRecorderTakeNumberChanged
```

<a id="sym-910153"></a>

## UTakesCoreBlueprintLibrary::OnTakeRecorderSlateChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreBlueprintLibrary.cpp, строка 67 · function

```
void UTakesCoreBlueprintLibrary::OnTakeRecorderSlateChanged(const FString & InSlate)
```

Передаёт управление TakeRecorderSlateChanged.ExecuteIfBound с аргументами InSlate. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает TakeRecorderSlateChanged.ExecuteIfBound(InSlate)
```

<a id="sym-910154"></a>

## UTakesCoreBlueprintLibrary::OnTakeRecorderTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreBlueprintLibrary.cpp, строка 72 · function

```
void UTakesCoreBlueprintLibrary::OnTakeRecorderTakeNumberChanged(int32 InTakeNumber)
```

Передаёт управление TakeRecorderTakeNumberChanged.ExecuteIfBound с аргументами InTakeNumber. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает TakeRecorderTakeNumberChanged.ExecuteIfBound(InTakeNumber)
```

<a id="sym-910155"></a>

## LLM_DEFINE_TAG

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreModule.cpp, строка 16 · prototype

```
LLM_DEFINE_TAG(Takes_TakesCore)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-910156"></a>

## FTakesCoreModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreModule.cpp, строка 20 · function

```
void FTakesCoreModule::StartupModule()
```

AST · строки 20–40

```
22 Вызывает LLM_SCOPE_BYTAG(Takes_TakesCore)
25 Вызывает FModuleManager::Get().LoadModuleChecked("LevelSequence")
27 Записывает в LevelSequenceCDO значение GetMutableDefault<ULevelSequence>()
30 Ветка препроцессора — #if WITH_EDITOR
31   Записывает в TakeData значение MakeShareable(new FTakesCoreTakeData)
34   Объявляет — UTakeMetaData* MetaData = GetMutableDefault<ULevelSequence>()->FindOrAddMetaData<UTakeMetaData>();
35   Вызывает MetaData->SetFlags(RF_Transient)
38   Вызывает FMovieSceneToolsModule::Get().RegisterTakeData(TakeData.Get())
```

<a id="sym-910157"></a>

## FTakesCoreModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreModule.cpp, строка 42 · function

```
void FTakesCoreModule::ShutdownModule()
```

AST · строки 42–54

```
44 Вызывает LLM_SCOPE_BYTAG(Takes_TakesCore)
46 Ветка препроцессора — #if WITH_EDITOR
47   Если (ULevelSequence* CDO = LevelSequenceCDO.Get())
49     Вызывает CDO->RemoveMetaData<UTakeMetaData>()
52   Вызывает FMovieSceneToolsModule::Get().UnregisterTakeData(TakeData.Get())
```

<a id="sym-910158"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreModule.cpp, строка 65 · prototype

```
IMPLEMENT_MODULE(FTakesCoreModule,TakesCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-910159"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesCoreModule.cpp, строка 66 · prototype

```
DEFINE_LOG_CATEGORY(LogTakesCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-910160"></a>

## TakesUtils::FArchiveClearExternalReferences::FArchiveClearExternalReferences

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 51 · function

```
TakesUtils::FArchiveClearExternalReferences::FArchiveClearExternalReferences(UObject * InSearchObject,const TMap<UObject *,UObject * > & InReplacementMap,UPackage * InDestPackage)
```

AST · строки 51–55

```
52 Инициализирует — : Super(InSearchObject, InReplacementMap, InDestPackage, EArchiveReplaceObjectFlags::NullPrivateRefs | EArchiveReplaceObjectFlags::DelayStart )
54 Вызывает SerializeSearchObject()
```

<a id="sym-910161"></a>

## TakesUtils::FArchiveClearExternalReferences::GetRemovedObjects

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 57 · function

```
const TArray<UObject * > & TakesUtils::FArchiveClearExternalReferences::GetRemovedObjects() const
```

Границы Ctags · строки 57–57

```
57 Возвращает RemovedObjects
```

<a id="sym-910162"></a>

## TakesUtils::FArchiveClearExternalReferences::operator <<

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 59 · function

```
FArchive & TakesUtils::FArchiveClearExternalReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 59–73

```
61 Объявляет — UObject* Original = Obj;
63 Если (!IsObjectPossessable(Obj))
65   Вызывает Super::operator<<(Obj)
67 Если (Original && !Obj)
69   Вызывает RemovedObjects.AddUnique(Original)
72 Возвращает *this
```

<a id="sym-910163"></a>

## TakesUtils::FArchiveClearExternalReferences::IsObjectPossessable

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 76 · function

```
bool TakesUtils::FArchiveClearExternalReferences::IsObjectPossessable(UObject * Obj) const
```

AST · строки 76–102

```
78 Если (const ULevelSequence* LevelSequence = Cast<ULevelSequence>(SearchObject))
80   Если (const AActor* Actor = Cast<AActor>(Obj))
87     Объявляет — UE::TakesCore::FActorSequenceInformation SeqInfo( const_cast<ULevelSequence*>(LevelSequence), const_cast<AActor*>(Actor));
89     Если (SeqInfo.IsPossessable())
91       Возвращает true
94     Если (const UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindSources(LevelSequence))
96       Возвращает Sources->IsActorPossessable(Actor)
101 Возвращает false
```

<a id="sym-910164"></a>

## TakesUtils::LogRemovedExternalObjects

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 105 · function

```
void TakesUtils::LogRemovedExternalObjects(UObject * ReferencingObject,const TArray<UObject * > & InRemovedObjects)
```

AST · строки 105–119

```
107 Если (InRemovedObjects.IsEmpty())
109   Завершает вызов без значения
112 Объявляет — const FString List = FString::JoinBy(InRemovedObjects, TEXT(", "), [](UObject* Object) { return ensure(Object) ? Object->GetPathName() : TEXT("null"); });
116 Вызывает UE_LOGF(LogTakesCore, Warning, "While saving %ls, the following references were cleared because they were private and external: %ls", *ReferencingObject->GetPathName(), *List )
```

<a id="sym-910165"></a>

## TakesUtils::LogRemovedExternalObjects::__anon4121102e0102

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 113 · function

```
TakesUtils::LogRemovedExternalObjects::__anon4121102e0102(UObject* Object)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает ensure(Object) ? Object->GetPathName() : TEXT("null")
```

<a id="sym-910166"></a>

## TakesUtils::SanitizeInvalidChars

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 122 · function

```
FString TakesUtils::SanitizeInvalidChars(const FString & InText,const TCHAR * InvalidChars)
```

AST · строки 122–134

```
124 Объявляет — FString SanitizedText = InText;
126 Объявляет — const TCHAR* InvalidChar = InvalidChars ? InvalidChars : TEXT("");
127 Цикл с условием — while (*InvalidChar)
129   Вызывает SanitizedText.ReplaceCharInline(*InvalidChar, TCHAR('_'), ESearchCase::CaseSensitive)
130   Операция — ++InvalidChar
133 Возвращает SanitizedText
```

<a id="sym-910167"></a>

## TakesUtils::SanitizeObjectName

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 136 · function

```
FString TakesUtils::SanitizeObjectName(const FString & InObjectName)
```

Возвращает результат SanitizeInvalidChars с аргументами InObjectName, INVALID_OBJECTNAME_CHARACTERS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает SanitizeInvalidChars(InObjectName, INVALID_OBJECTNAME_CHARACTERS)
```

<a id="sym-910168"></a>

## TakesUtils::SanitizePackageName

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 141 · function

```
FString TakesUtils::SanitizePackageName(const FString & InPackageName)
```

AST · строки 141–168

```
143 Объявляет — FString SanitizedName = SanitizeInvalidChars(InPackageName, INVALID_LONGPACKAGE_CHARACTERS);
146 Объявляет — int32 CharIndex = 0;
147 Цикл с условием — while (CharIndex < SanitizedName.Len())
149   Если (SanitizedName[CharIndex] == TEXT('/'))
151     Объявляет — int32 SlashCount = 1;
152     Цикл с условием — while (CharIndex + SlashCount < SanitizedName.Len() && SanitizedName[CharIndex + SlashCount] == TEXT('/'))
155       Операция — SlashCount++
158     Если (SlashCount > 1)
160       Вызывает SanitizedName.RemoveAt(CharIndex + 1, SlashCount - 1, EAllowShrinking::No)
164   Операция — CharIndex++
167 Возвращает SanitizedName
```

<a id="sym-910169"></a>

## TakesUtils::GetFirstPIEWorld

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 171 · function

```
UWorld * TakesUtils::GetFirstPIEWorld()
```

AST · строки 171–186

```
173 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
175   Если (Context.World()->IsPlayInEditor())
177     Если (Context.World()->GetNetMode() == ENetMode::NM_Standalone || (Context.World()->GetNetMode() == ENetMode::NM_Client && Context.PIEInstance == 2))
180       Возвращает Context.World()
185 Возвращает nullptr
```

<a id="sym-910170"></a>

## TakesUtils::ClampPlaybackRangeToEncompassAllSections

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 188 · function

```
void TakesUtils::ClampPlaybackRangeToEncompassAllSections(UMovieScene * InMovieScene,bool bUpperBoundOnly)
```

AST · строки 188–223

```
190 Вызывает check(InMovieScene)
192 Объявляет — TOptional < TRange<FFrameNumber> > PlayRange;
194 Объявляет — TArray<UMovieSceneSection*> MovieSceneSections = InMovieScene->GetAllSections();
195 Перебор — for (UMovieSceneSection* Section : MovieSceneSections)
197   Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
198   Если (SectionRange.GetLowerBound().IsClosed() && SectionRange.GetUpperBound().IsClosed())
200     Если (!PlayRange.IsSet())
202       Записывает в PlayRange значение SectionRange
204     Иначе
206       Записывает в PlayRange значение TRange<FFrameNumber>::Hull(PlayRange.GetValue(), SectionRange)
211 Если (!PlayRange.IsSet())
213   Завершает вызов без значения
217 Если (bUpperBoundOnly)
219   Вызывает PlayRange.GetValue().SetLowerBoundValue(InMovieScene->GetPlaybackRange().GetLowerBoundValue())
222 Вызывает InMovieScene->SetPlaybackRange(PlayRange.GetValue())
```

<a id="sym-910171"></a>

## TakesUtils::ResetViewAndWorkRange

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 225 · function

```
void TakesUtils::ResetViewAndWorkRange(UMovieScene * InMovieScene)
```

AST · строки 225–240

```
227 Объявляет — TRange<FFrameNumber> PlayRange = InMovieScene->GetPlaybackRange();
230 Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
231 Объявляет — const double OutputViewSize = PlayRange.Size<FFrameNumber>() / TickResolution;
232 Объявляет — const double OutputChange = OutputViewSize * 0.1;
234 Ветка препроцессора — #if WITH_EDITOR
235   Объявляет — TRange<double> NewRange = UE::MovieScene::ExpandRange(PlayRange / TickResolution, OutputChange);
236   Объявляет — FMovieSceneEditorData& EditorData = InMovieScene->GetEditorData();
237   Записывает в EditorData.ViewStart значение EditorData.WorkStart = NewRange.GetLowerBoundValue()
238   Записывает в EditorData.ViewEnd значение EditorData.WorkEnd = NewRange.GetUpperBoundValue()
```

<a id="sym-910172"></a>

## TakesUtils::CleanupExternalReferences

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 242 · function

```
void TakesUtils::CleanupExternalReferences(UObject * InObject,UPackage * InPackage)
```

AST · строки 242–249

```
247 Объявляет — const FArchiveClearExternalReferences ReplaceActorInvalidReferences(InObject, {}, InPackage);
248 Вызывает LogRemovedExternalObjects(InObject, ReplaceActorInvalidReferences.GetRemovedObjects())
```

<a id="sym-910173"></a>

## TakesUtils::CleanupExternalReferences

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 251 · function

```
void TakesUtils::CleanupExternalReferences(UObject * InObject)
```

AST · строки 251–255

```
253 Объявляет — UPackage* const Package = InObject->GetOutermost();
254 Вызывает CleanupExternalReferences(InObject, Package)
```

<a id="sym-910174"></a>

## TakesUtils::SaveAsset

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 257 · function

```
void TakesUtils::SaveAsset(UObject * InObject,bool bAlwaysKeepExternalReferences)
```

AST · строки 257–312

```
259 Если (!InObject)
261   Завершает вызов без значения
265 Объявляет — UPackage* const Package = InObject->GetOutermost();
266 Объявляет — FString const PackageName = Package->GetName();
267 Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
269 Если (IFileManager::Get().IsReadOnly(*PackageFileName))
271   Вызывает UE_LOGF(LogTakesCore, Error, "Could not save read only file: %ls", *PackageFileName)
272   Завершает вызов без значения
275 Объявляет — double StartTime = FPlatformTime::Seconds();
277 Если (!bAlwaysKeepExternalReferences)
279   Вызывает CleanupExternalReferences(InObject, Package)
282 Объявляет — FSavePackageArgs SaveArgs;
283 Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
284 Если (bSaveTakesAsync)
286   Записывает в SaveArgs.SaveFlags значение SaveArgs.SaveFlags | SAVE_Async
289 Если (bSaveTakesWithNoErrorFlag)
291   Записывает в SaveArgs.SaveFlags значение SaveArgs.SaveFlags | SAVE_NoError
294 Если (!Package->IsFullyLoaded())
296   Вызывает Package->FullyLoad()
299 Если (UPackage::SavePackage(Package, NULL, *PackageFileName, SaveArgs))
301   Если (bSaveTakesAsync)
303     Вызывает UPackage::WaitForAsyncFileWrites()
305   Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
306   Вызывает UE_LOGF(LogTakesCore, Log, "Saved %ls in %0.2f seconds", *PackageName, ElapsedTime)
308 Иначе
310   Вызывает UE_LOGF(LogTakesCore, Log, "Failed to save %ls.", *PackageName)
```

<a id="sym-910175"></a>

## TakesUtils::CreateCameraCutTrack

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 314 · function

```
void TakesUtils::CreateCameraCutTrack(ULevelSequence * LevelSequence,const FGuid & RecordedCameraGuid,const FMovieSceneSequenceID & SequenceID,const TRange<FFrameNumber> & InRange)
```

AST · строки 314–341

```
316 Если (!RecordedCameraGuid.IsValid() || !LevelSequence)
318   Завершает вызов без значения
321 Объявляет — UMovieSceneTrack* CameraCutTrack = LevelSequence->GetMovieScene()->GetCameraCutTrack();
322 Если (CameraCutTrack && CameraCutTrack->GetAllSections().Num() > 1)
324   Завершает вызов без значения
328 Если (!CameraCutTrack)
330   Записывает в CameraCutTrack значение LevelSequence->GetMovieScene()->AddCameraCutTrack(UMovieSceneCameraCutTrack::StaticClass())
332 Иначе
334   Вызывает CameraCutTrack->RemoveAllAnimationData()
337 Объявляет — UMovieSceneCameraCutSection* CameraCutSection = Cast<UMovieSceneCameraCutSection>(CameraCutTrack->CreateNewSection());
338 Вызывает CameraCutSection->SetCameraBindingID(UE::MovieScene::FRelativeObjectBindingID(RecordedCameraGuid, SequenceID))
339 Вызывает CameraCutSection->SetRange(InRange)
340 Вызывает CameraCutTrack->AddSection(*CameraCutSection)
```

<a id="sym-910176"></a>

## TakesUtils::DiscoverSourceWorld

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 343 · function

```
UWorld * TakesUtils::DiscoverSourceWorld()
```

AST · строки 343–362

```
345 Объявляет — UWorld* SourceWorld = nullptr;
347 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
349   Если (WorldContext.WorldType == EWorldType::PIE || WorldContext.WorldType == EWorldType::Game )
351     Записывает в SourceWorld значение WorldContext.World()
352     Выходит из ближайшего цикла или switch — break;
354   Если (WorldContext.WorldType == EWorldType::Editor)
356     Записывает в SourceWorld значение WorldContext.World()
360 Вызывает check(SourceWorld)
361 Возвращает SourceWorld
```

<a id="sym-910177"></a>

## TakesUtils::OpenSequencer

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 365 · function

```
TSharedPtr<ISequencer> TakesUtils::OpenSequencer(ULevelSequence * LevelSequence,FText * OutError)
```

AST · строки 365–385

```
367 Объявляет — TSharedPtr<ISequencer> Sequencer;
368 Если ( GEditor != nullptr )
371   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LevelSequence)
373   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LevelSequence, false);
374   Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
376   Записывает в Sequencer значение LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
378   Если (!Sequencer.IsValid() && OutError)
380     Записывает в *OutError значение FText::Format(LOCTEXT("FailedToOpenSequencerError", "Failed to open Sequencer for asset '{0}."), FText::FromString(LevelSequence->GetPathName()))
384 Возвращает Sequencer
```

<a id="sym-910178"></a>

## TakesUtils::GetRecordTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 387 · function

```
FQualifiedFrameTime TakesUtils::GetRecordTime(TSharedPtr<ISequencer> Sequencer,ULevelSequence * SequenceAsset,const FTimecode & TimecodeAtStart,bool bStartAtCurrentTimecode,float TimeDilation)
```

AST · строки 387–398

```
390 Объявляет — FQualifiedFrameTime RecordTime;
393 Записывает в RecordTime значение Sequencer.IsValid() ? Sequencer->GetGlobalTime() : GetRecordTime(SequenceAsset, TimecodeAtStart, bStartAtCurrentTimecode, TimeDilation)
397 Возвращает RecordTime
```

<a id="sym-910179"></a>

## TakesUtils::FindSequencerSharedPlaybackState

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 400 · function

```
TSharedPtr<const UE::MovieScene::FSharedPlaybackState> TakesUtils::FindSequencerSharedPlaybackState(ULevelSequence * LevelSequence)
```

AST · строки 400–417

```
402 Если (GEditor != nullptr)
404   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
406     Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(LevelSequence, false);
407     Если (ILevelSequenceEditorToolkit* Toolkit = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor))
409       Если (TSharedPtr<ISequencer> Sequencer = Toolkit->GetSequencer())
411         Возвращает Sequencer->FindSharedPlaybackState()
416 Возвращает nullptr
```

<a id="sym-910180"></a>

## TakesUtils::GetRecordTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 420 · function

```
FQualifiedFrameTime TakesUtils::GetRecordTime(ULevelSequence * SequenceAsset,const FTimecode & TimecodeAtStart,bool bStartAtCurrentTimecode,float TimeDilation)
```

AST · строки 420–451

```
423 Объявляет — FQualifiedFrameTime RecordTime;
425 Если (SequenceAsset)
427   Если (UMovieScene* MovieScene = SequenceAsset->GetMovieScene())
429     Объявляет — const FFrameRate FrameRate = MovieScene->GetDisplayRate();
430     Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
432     Объявляет — const FTimecode CurrentTimecode = FApp::GetTimecode();
434     Объявляет — const FFrameTime CurrentFrameTime = FFrameRate::TransformTime(FFrameTime(CurrentTimecode.ToFrameNumber(FrameRate)), FrameRate, TickResolution);
435     Объявляет — const FFrameTime StartFrameTime = FFrameRate::TransformTime(FFrameTime(TimecodeAtStart.ToFrameNumber(FrameRate)), FrameRate, TickResolution);
438     Объявляет — const FFrameTime DeltaFrameTime = CurrentFrameTime - StartFrameTime;
439     Объявляет — const FFrameTime DilatedFrameTime = DeltaFrameTime * TimeDilation;
442     Объявляет — const FFrameTime FinalFrameTime = bStartAtCurrentTimecode ? StartFrameTime + DilatedFrameTime : DilatedFrameTime;
446     Записывает в RecordTime значение FQualifiedFrameTime(FinalFrameTime, TickResolution)
450 Возвращает RecordTime
```

<a id="sym-910181"></a>

## TakesUtils::ResolveActorFromSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 453 · function

```
FGuid TakesUtils::ResolveActorFromSequence(const AActor * InActor,const ULevelSequence * CurrentSequence)
```

AST с фрагментами · строки 453–478

```
455 Объявляет — UMovieScene* MovieScene = CurrentSequence->GetMovieScene();
459 Цикл — for (int32 PossessableCount = 0; PossessableCount < MovieScene->GetPossessableCount(); ++PossessableCount)
461   Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableCount);
462   Ветка препроцессора — #if WITH_EDITOR
465     Если (Possessable.GetName() == InActor->GetActorLabel())
467       Если (Possessable.GetName() == InActor->GetName())
467         Операция — 
471   Возвращает Possessable.GetGuid()
477 Возвращает FGuid()
```

<a id="sym-910182"></a>

## TakesUtils::ResolveActorFromSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 480 · function

```
FGuid TakesUtils::ResolveActorFromSequence(const AActor * InActor,const ULevelSequence * CurrentSequence,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 480–525

```
482 Если (InActor == nullptr || CurrentSequence == nullptr)
484   Возвращает FGuid()
487 Объявляет — UMovieScene* MovieScene = CurrentSequence->GetMovieScene();
488 Объявляет — const FMovieSceneBindingReferences* BindingRefs = CurrentSequence->GetBindingReferences();
489 Если (!BindingRefs)
491   Возвращает FGuid()
494 Объявляет — FMovieSceneBindingResolveParams BindingResolveParams;
495 Записывает в BindingResolveParams.Sequence значение const_cast<ULevelSequence*>(CurrentSequence)
496 Записывает в BindingResolveParams.SequenceID значение MovieSceneSequenceID::Root
498 Объявляет — UE::UniversalObjectLocator::FResolveParams LocatorResolveParams(InActor->GetWorld());
500 Цикл — for (int32 i = 0; i < MovieScene->GetPossessableCount(); ++i)
502   Объявляет — const FGuid Guid = MovieScene->GetPossessable(i).GetGuid();
505   Если (const UMovieSceneCustomBinding* CustomBinding = BindingRefs->GetCustomBinding(Guid, 0))
507     Если (CustomBinding->IsA<UMovieSceneSpawnableBindingBase>())
509       Переходит к следующей итерации — continue;
513   Записывает в BindingResolveParams.ObjectBindingID значение Guid
515   Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
516   Вызывает BindingRefs->ResolveBinding(BindingResolveParams, LocatorResolveParams, SharedPlaybackState, BoundObjects)
518   Если (BoundObjects.Contains(const_cast<AActor*>(InActor)))
520     Возвращает Guid
524 Возвращает FGuid()
```

<a id="sym-910183"></a>

## TakesUtils::IsSourcePossessable

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 527 · function

```
bool TakesUtils::IsSourcePossessable(const UTakeRecorderSource * InSource)
```

AST · строки 527–538

```
529 Вызывает check(InSource)
530 Если (const IMovieSceneTrackRecorderHost* RecorderHost = InSource->AsTrackRecorderHost())
532   Возвращает RecorderHost->GetTrackRecorderSettings().bRecordToPossessable
535 Объявляет — const UTakeRecorderSources* Sources = InSource->GetTypedOuter<UTakeRecorderSources>();
536 Вызывает check(Sources)
537 Возвращает Sources->GetSettings().bRecordToPossessable
```

<a id="sym-910184"></a>

## TakesUtils::DoesTrackHaveAnyKeys

Plugins/VirtualProduction/Takes/Source/TakesCore/Private/TakesUtils.cpp, строка 540 · function

```
bool TakesUtils::DoesTrackHaveAnyKeys(UMovieSceneTrack & Track)
```

AST · строки 540–562

```
542 Перебор — for (UMovieSceneSection* Section : Track.GetAllSections())
544   Если (!Section)
546     Переходит к следующей итерации — continue;
549   Перебор — for (const FMovieSceneChannelEntry& Entry : Section->GetChannelProxy().GetAllEntries())
551     Перебор — for (const FMovieSceneChannel* Channel : Entry.GetChannels())
553       Если (Channel && Channel->GetNumKeys() > 0)
555         Возвращает true
561 Возвращает false
```

<a id="sym-910185"></a>

## UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 24 · prototype

```
UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-910186"></a>

## UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 27 · prototype

```
UE_API UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation(ULevelSequence * InLevelSequence,AActor * InActor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910011)

Комментарий исходника

```
Resolves binding information for InActor within InLevelSequence, acquiring a shared playback state automatically.
```

<a id="sym-910187"></a>

## UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 30 · prototype

```
UE_API UE::TakesCore::FActorSequenceInformation::FActorSequenceInformation(ULevelSequence * InLevelSequence,AActor * InActor,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

[Разбор связанной реализации](symbols-0911.md#sym-910012)

Комментарий исходника

```
Resolves binding information for InActor within InLevelSequence using the provided shared playback state.
```

<a id="sym-910188"></a>

## UE::TakesCore::FActorSequenceInformation::GetCachedObjectBindingGuid

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 33 · function

```
const FGuid & UE::TakesCore::FActorSequenceInformation::GetCachedObjectBindingGuid() const
```

Границы Ctags · строки 33–33

```
33 Возвращает CachedObjectBindingGuid
```

<a id="sym-910189"></a>

## UE::TakesCore::FActorSequenceInformation::IsControlledBySequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 36 · function

```
bool UE::TakesCore::FActorSequenceInformation::IsControlledBySequence() const
```

AST · строки 36–36

```
36 Возвращает bIsControlledBySequence
```

<a id="sym-910190"></a>

## UE::TakesCore::FActorSequenceInformation::GetControllingSequenceID

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 39 · function

```
const FMovieSceneSequenceID & UE::TakesCore::FActorSequenceInformation::GetControllingSequenceID() const
```

Границы Ctags · строки 39–39

```
39 Возвращает SequenceID
```

<a id="sym-910191"></a>

## UE::TakesCore::FActorSequenceInformation::GetControllingSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 42 · function

```
TWeakObjectPtr<UMovieSceneSequence> UE::TakesCore::FActorSequenceInformation::GetControllingSequence() const
```

AST · строки 42–42

```
42 Возвращает WeakControllingSequence
```

<a id="sym-910192"></a>

## UE::TakesCore::FActorSequenceInformation::IsPossessable

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 45 · function

```
bool UE::TakesCore::FActorSequenceInformation::IsPossessable() const
```

AST · строки 45–45

```
45 Возвращает IsControlledBySequence() && bIsPossessable
```

<a id="sym-910193"></a>

## UE::TakesCore::FActorSequenceInformation::IsSpawnable

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 48 · function

```
bool UE::TakesCore::FActorSequenceInformation::IsSpawnable() const
```

AST · строки 48–48

```
48 Возвращает IsControlledBySequence() && !bIsPossessable
```

<a id="sym-910194"></a>

## UE::TakesCore::FActorSequenceInformation::GetTargetActor

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 51 · function

```
AActor * UE::TakesCore::FActorSequenceInformation::GetTargetActor() const
```

Возвращает результат WeakTargetActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает WeakTargetActor.Get()
```

<a id="sym-910195"></a>

## UE::TakesCore::FActorSequenceInformation::GetTargetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 54 · function

```
ULevelSequence * UE::TakesCore::FActorSequenceInformation::GetTargetLevelSequence() const
```

Возвращает результат WeakTargetLevelSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает WeakTargetLevelSequence.Get()
```

<a id="sym-910196"></a>

## UE::TakesCore::FActorSequenceInformation::Init

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 58 · prototype

```
void UE::TakesCore::FActorSequenceInformation::Init()
```

[Разбор связанной реализации](symbols-0911.md#sym-910013)

Комментарий исходника

```
Drives the resolution pipeline: tries the root sequence, then compiled sub-sequence data.
```

<a id="sym-910197"></a>

## UE::TakesCore::FActorSequenceInformation::InitFromCompiledData

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 61 · prototype

```
void UE::TakesCore::FActorSequenceInformation::InitFromCompiledData(ULevelSequence * InLevelSequence,AActor * InActor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910014)

Комментарий исходника

```
Searches sub-sequences in the compiled hierarchy when the root sequence yields no binding.
```

<a id="sym-910198"></a>

## UE::TakesCore::FActorSequenceInformation::ResolveBindingFromSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 64 · prototype

```
bool UE::TakesCore::FActorSequenceInformation::ResolveBindingFromSequence(AActor * InActor,ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910015)

Комментарий исходника

```
Attempts to resolve the actor's binding GUID from InLevelSequence. Returns true on success.
```

<a id="sym-910199"></a>

## UE::TakesCore::FActorSequenceInformation::IsPossessableBinding

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 67 · prototype

```
bool UE::TakesCore::FActorSequenceInformation::IsPossessableBinding(ULevelSequence * InLevelSequence,const FGuid & InBindingGuid) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910016)

Комментарий исходника

```
Returns true if InBindingGuid is a possessable with existing track data (not a spawnable custom binding).
```

<a id="sym-910200"></a>

## UE::TakesCore::FActorSequenceInformation::TryFindSequenceID

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ActorSequenceInformation.h, строка 70 · prototype

```
bool UE::TakesCore::FActorSequenceInformation::TryFindSequenceID(ULevelSequence * ForSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910017)

Комментарий исходника

```
Resolves SequenceID for ForSequence via playback state or compiled hierarchy. Returns true on success.
```

<a id="sym-910201"></a>

## ITakeRecorderSourcesManager::Get

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 33 · prototype

```
ITakeRecorderSourcesManager * ITakeRecorderSourcesManager::Get()
```

[Разбор связанной реализации](symbols-0911.md#sym-910018)

Комментарий исходника

```
Returns a pointer to the global ITakeRecorderSourcesManager implementation, or nullptr if not available.
```

<a id="sym-910202"></a>

## ITakeRecorderSourcesManager::GetChecked

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 39 · prototype

```
ITakeRecorderSourcesManager & ITakeRecorderSourcesManager::GetChecked()
```

[Разбор связанной реализации](symbols-0911.md#sym-910019)

Комментарий исходника

```
Returns a reference to the global ITakeRecorderSourcesManager implementation.
Asserts if no implementation is available.
```

<a id="sym-910203"></a>

## ITakeRecorderSourcesManager::CopySources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 48 · prototype

```
UTakeRecorderSources * ITakeRecorderSourcesManager::CopySources(ULevelSequence * FromSequence,ULevelSequence * ToSequence)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910204"></a>

## ITakeRecorderSourcesManager::CopySources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 57 · prototype

```
UTakeRecorderSources * ITakeRecorderSourcesManager::CopySources(UTakeRecorderSources * InSources,ULevelSequence * ToSequence)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910205"></a>

## ITakeRecorderSourcesManager::FindSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 64 · prototype

```
UTakeRecorderSources * ITakeRecorderSourcesManager::FindSources(const ULevelSequence * InSequence) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910206"></a>

## ITakeRecorderSourcesManager::FindOrAddSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 72 · prototype

```
UTakeRecorderSources * ITakeRecorderSourcesManager::FindOrAddSources(ULevelSequence * InSequence)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910207"></a>

## ITakeRecorderSourcesManager::HasSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 79 · prototype

```
bool ITakeRecorderSourcesManager::HasSources(const ULevelSequence * InSequence) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910208"></a>

## ITakeRecorderSourcesManager::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 88 · function

```
UTakeRecorderSource * ITakeRecorderSourcesManager::AddSource(ULevelSequence * InSequence)
```

AST · строки 88–91

```
90 Возвращает AddSource(TSource::StaticClass(), InSequence)
```

<a id="sym-910209"></a>

## ITakeRecorderSourcesManager::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 100 · prototype

```
UTakeRecorderSource * ITakeRecorderSourcesManager::AddSource(ULevelSequence * InSequence,const TSubclassOf<UTakeRecorderSource> InSourceClass)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910210"></a>

## ITakeRecorderSourcesManager::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 108 · prototype

```
void ITakeRecorderSourcesManager::RemoveSource(ULevelSequence * InSequence,UTakeRecorderSource * InSource)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910211"></a>

## ITakeRecorderSourcesManager::RemoveSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/ITakeRecorderSourcesManager.h, строка 116 · prototype

```
void ITakeRecorderSourcesManager::RemoveSources(ULevelSequence * InSequence)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910212"></a>

## UTakeMetaData::UTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 28 · prototype

```
UE_API UTakeMetaData::UTakeMetaData(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0911.md#sym-910024)

<a id="sym-910213"></a>

## UTakeMetaData::GetConfigInstance

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 56 · prototype

```
UE_API UTakeMetaData * UTakeMetaData::GetConfigInstance()
```

[Разбор связанной реализации](symbols-0911.md#sym-910025)

Комментарий исходника

```
Access the global config instance that houses default settings for take meta data for a given project
```

<a id="sym-910214"></a>

## UTakeMetaData::CreateFromDefaults

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 64 · prototype

```
UE_API UTakeMetaData * UTakeMetaData::CreateFromDefaults(UObject * Outer,FName Name)
```

[Разбор связанной реализации](symbols-0911.md#sym-910026)

Комментарий исходника

```
Create a new meta-data object from the project defaults

@param Outer    The object to allocate the new meta-data within
@param Name     The name for the new object. Must not already exist
```

<a id="sym-910215"></a>

## UTakeMetaData::GetMostRecentMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 69 · prototype

```
UE_API UTakeMetaData * UTakeMetaData::GetMostRecentMetaData()
```

[Разбор связанной реализации](symbols-0911.md#sym-910030)

Комментарий исходника

```
Retrieve the most recent or active take metadata.
```

<a id="sym-910216"></a>

## UTakeMetaData::SetMostRecentMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 74 · prototype

```
UE_API void UTakeMetaData::SetMostRecentMetaData(UTakeMetaData * InMetaData)
```

[Разбор связанной реализации](symbols-0911.md#sym-910031)

Комментарий исходника

```
Update the most recent accessed metadata.
```

<a id="sym-910217"></a>

## UTakeMetaData::ExtendAssetRegistryTags

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 81 · prototype

```
UE_API void UTakeMetaData::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910064)

Комментарий исходника

```
Extend the default ULevelSequence asset registry tags
```

<a id="sym-910218"></a>

## UTakeMetaData::ExtendAssetRegistryTags

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 83 · function

```
void UTakeMetaData::ExtendAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-910219"></a>

## UTakeMetaData::ExtendAssetRegistryTagMetaData

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 89 · prototype

```
UE_API void UTakeMetaData::ExtendAssetRegistryTagMetaData(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910065)

Комментарий исходника

```
Extend the default ULevelSequence asset registry tag meta-data
```

<a id="sym-910220"></a>

## UTakeMetaData::IsLocked

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 98 · prototype

```
UE_API bool UTakeMetaData::IsLocked() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910033)

Комментарий исходника

```
Check whether this take is locked
```

<a id="sym-910221"></a>

## UTakeMetaData::Recorded

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 105 · prototype

```
UE_API bool UTakeMetaData::Recorded() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910032)

Комментарий исходника

```
Check if this take was recorded (as opposed
to being setup for recording)
```

<a id="sym-910222"></a>

## UTakeMetaData::GetSlate

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 111 · prototype

```
UE_API const FString & UTakeMetaData::GetSlate() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910039)

Комментарий исходника

```
@return The slate for this take
```

<a id="sym-910223"></a>

## UTakeMetaData::GetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 117 · prototype

```
UE_API int32 UTakeMetaData::GetTakeNumber() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910040)

Комментарий исходника

```
@return The take number for this take
```

<a id="sym-910224"></a>

## UTakeMetaData::GetTimestamp

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 123 · prototype

```
UE_API FDateTime UTakeMetaData::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910041)

Комментарий исходника

```
@return The timestamp for this take
```

<a id="sym-910225"></a>

## UTakeMetaData::GetTimecodeIn

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 129 · prototype

```
UE_API FTimecode UTakeMetaData::GetTimecodeIn() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910042)

Комментарий исходника

```
@return The timecode in for this take
```

<a id="sym-910226"></a>

## UTakeMetaData::GetTimecodeOut

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 135 · prototype

```
UE_API FTimecode UTakeMetaData::GetTimecodeOut() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910043)

Комментарий исходника

```
@return The timecode out for this take
```

<a id="sym-910227"></a>

## UTakeMetaData::GetDuration

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 141 · prototype

```
UE_API FFrameTime UTakeMetaData::GetDuration() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910044)

Комментарий исходника

```
@return The duration for this take
```

<a id="sym-910228"></a>

## UTakeMetaData::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 147 · prototype

```
UE_API FFrameRate UTakeMetaData::GetFrameRate()
```

[Разбор связанной реализации](symbols-0911.md#sym-910045)

Комментарий исходника

```
@return The frame-rate for this take
```

<a id="sym-910229"></a>

## UTakeMetaData::GetDescription

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 153 · prototype

```
UE_API FString UTakeMetaData::GetDescription() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910046)

Комментарий исходника

```
@return The user-provided description for this take
```

<a id="sym-910230"></a>

## UTakeMetaData::GetPresetOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 159 · prototype

```
UE_API UTakePreset * UTakeMetaData::GetPresetOrigin() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910047)

Комментарий исходника

```
@return The preset on which the take was originally based
```

<a id="sym-910231"></a>

## UTakeMetaData::GetLevelPath

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 165 · prototype

```
UE_API FString UTakeMetaData::GetLevelPath() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910049)

Комментарий исходника

```
@return The AssetPath of the Level used to create a Recorded Level Sequence
```

<a id="sym-910232"></a>

## UTakeMetaData::GetLevelOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 171 · prototype

```
UE_API ULevel * UTakeMetaData::GetLevelOrigin() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910048)

Комментарий исходника

```
@return The Map used to create this recording
```

<a id="sym-910233"></a>

## UTakeMetaData::GetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 177 · prototype

```
UE_API bool UTakeMetaData::GetFrameRateFromTimecode() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910050)

Комментарий исходника

```
@return Get if we get frame rate from time code
```

<a id="sym-910234"></a>

## UTakeMetaData::Lock

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 185 · prototype

```
UE_API void UTakeMetaData::Lock()
```

[Разбор связанной реализации](symbols-0911.md#sym-910034)

Комментарий исходника

```
Lock this take, causing it to become read-only
```

<a id="sym-910235"></a>

## UTakeMetaData::Unlock

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 191 · prototype

```
UE_API void UTakeMetaData::Unlock()
```

[Разбор связанной реализации](symbols-0911.md#sym-910035)

Комментарий исходника

```
Unlock this take if it is read-only, allowing it to be modified once again
```

<a id="sym-910236"></a>

## UTakeMetaData::GenerateAssetPath

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 197 · prototype

```
UE_API FString UTakeMetaData::GenerateAssetPath(const FString & PathFormatString,UTakeRecorderNamingTokensContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910036)

Комментарий исходника

```
Generate the desired asset path for this take meta-data
```

<a id="sym-910237"></a>

## UTakeMetaData::TryGenerateRootAssetPath

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 203 · prototype

```
UE_API bool UTakeMetaData::TryGenerateRootAssetPath(const FString & PathFormatString,FString & OutGeneratedAssetPath,FText * OutErrorMessage=nullptr,UTakeRecorderNamingTokensContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910037)

Комментарий исходника

```
Attempt to generate the root asset path.
@return true if successful, false if the path couldn't be generated.
```

<a id="sym-910238"></a>

## UTakeMetaData::ProcessTokens

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 206 · prototype

```
UE_API FNamingTokenResultData UTakeMetaData::ProcessTokens(const FText & InText,UTakeRecorderNamingTokensContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910038)

Комментарий исходника

```
Process TakeRecorder Naming Tokens.
```

<a id="sym-910239"></a>

## UTakeMetaData::SetSlate

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 214 · prototype

```
UE_API void UTakeMetaData::SetSlate(FString InSlate,bool bEmitChanged=true)
```

[Разбор связанной реализации](symbols-0911.md#sym-910051)

Комментарий исходника

```
Set the slate for this take and reset its take number to 1
@param bEmitChanged Whether or not to send a slate changed event
@note: Only valid for takes that have not been locked
```

<a id="sym-910240"></a>

## UTakeMetaData::SetTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 222 · prototype

```
UE_API void UTakeMetaData::SetTakeNumber(int32 InTakeNumber,bool bEmitChanged=true)
```

[Разбор связанной реализации](symbols-0911.md#sym-910052)

Комментарий исходника

```
Set this take's take number. Take numbers are always clamped to be >= 1.
@param bEmitChanged Whether or not to send a take number changed event
@note: Only valid for takes that have not been locked
```

<a id="sym-910241"></a>

## UTakeMetaData::SetTimestamp

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 229 · prototype

```
UE_API void UTakeMetaData::SetTimestamp(FDateTime InTimestamp)
```

[Разбор связанной реализации](symbols-0911.md#sym-910053)

Комментарий исходника

```
Set this take's timestamp
@note: Only valid for takes that have not been locked
```

<a id="sym-910242"></a>

## UTakeMetaData::SetTimecodeIn

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 236 · prototype

```
UE_API void UTakeMetaData::SetTimecodeIn(FTimecode InTimecodeIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910054)

Комментарий исходника

```
Set this take's timecode in
@note: Only valid for takes that have not been locked
```

<a id="sym-910243"></a>

## UTakeMetaData::SetTimecodeOut

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 243 · prototype

```
UE_API void UTakeMetaData::SetTimecodeOut(FTimecode InTimecodeOut)
```

[Разбор связанной реализации](symbols-0911.md#sym-910055)

Комментарий исходника

```
Set this take's timecode out
@note: Only valid for takes that have not been locked
```

<a id="sym-910244"></a>

## UTakeMetaData::SetDuration

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 250 · prototype

```
UE_API void UTakeMetaData::SetDuration(FFrameTime InDuration)
```

[Разбор связанной реализации](symbols-0911.md#sym-910056)

Комментарий исходника

```
Set this take's duration
@note: Only valid for takes that have not been locked
```

<a id="sym-910245"></a>

## UTakeMetaData::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 257 · prototype

```
UE_API void UTakeMetaData::SetFrameRate(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0911.md#sym-910057)

Комментарий исходника

```
Set this take's frame-rate
@note: Only valid for takes that have not been locked
```

<a id="sym-910246"></a>

## UTakeMetaData::SetDescription

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 264 · prototype

```
UE_API void UTakeMetaData::SetDescription(FString InDescription)
```

[Разбор связанной реализации](symbols-0911.md#sym-910058)

Комментарий исходника

```
Set this take's user-provided description
@note: Only valid for takes that have not been locked
```

<a id="sym-910247"></a>

## UTakeMetaData::SetPresetOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 271 · prototype

```
UE_API void UTakeMetaData::SetPresetOrigin(UTakePreset * InPresetOrigin)
```

[Разбор связанной реализации](symbols-0911.md#sym-910059)

Комментарий исходника

```
Set the preset on which the take is based
@note: Only valid for takes that have not been locked
```

<a id="sym-910248"></a>

## UTakeMetaData::SetLevelOrigin

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 277 · prototype

```
UE_API void UTakeMetaData::SetLevelOrigin(ULevel * InLevelOrigin)
```

[Разбор связанной реализации](symbols-0911.md#sym-910060)

Комментарий исходника

```
Set the map used to create this recording
```

<a id="sym-910249"></a>

## UTakeMetaData::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 283 · prototype

```
UE_API void UTakeMetaData::SetFrameRateFromTimecode(bool InFromTimecode)
```

[Разбор связанной реализации](symbols-0911.md#sym-910061)

Комментарий исходника

```
Set if we get frame rate from time code
```

<a id="sym-910250"></a>

## UTakeMetaData::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 285 · prototype

```
UTakeMetaData::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTakeSlateChanged,const FString & SlateName,UTakeMetaData * TakeMetaData)
```

Явное объявление · строки 285–285

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTakeSlateChanged,const FString & SlateName,UTakeMetaData * TakeMetaData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-910251"></a>

## UTakeMetaData::OnTakeSlateChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 287 · prototype

```
UE_API FOnTakeSlateChanged & UTakeMetaData::OnTakeSlateChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910062)

Комментарий исходника

```
Multicast delegate emitted when the slate is changed.
```

<a id="sym-910252"></a>

## UTakeMetaData::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 289 · prototype

```
UTakeMetaData::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTakeNumberChanged,int32 TakeNumber,UTakeMetaData * TakeMetaData)
```

Явное объявление · строки 289–289

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTakeNumberChanged,int32 TakeNumber,UTakeMetaData * TakeMetaData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-910253"></a>

## UTakeMetaData::OnTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeMetaData.h, строка 291 · prototype

```
UE_API FOnTakeNumberChanged & UTakeMetaData::OnTakeNumberChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910063)

Комментарий исходника

```
Multicast delegate emitted when take number is changed.
```

<a id="sym-910254"></a>

## UTakePreset::UTakePreset

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 22 · prototype

```
UE_API UTakePreset::UTakePreset(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0911.md#sym-910066)

<a id="sym-910255"></a>

## UTakePreset::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 27 · function

```
ULevelSequence * UTakePreset::GetLevelSequence() const
```

AST · строки 27–30

```
29 Возвращает LevelSequence
```

<a id="sym-910256"></a>

## UTakePreset::GetOrCreateLevelSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 35 · prototype

```
UE_API ULevelSequence * UTakePreset::GetOrCreateLevelSequence()
```

[Разбор связанной реализации](symbols-0911.md#sym-910067)

Комментарий исходника

```
Retrieve this preset's level sequence template, creating one if necessary
```

<a id="sym-910257"></a>

## UTakePreset::CreateLevelSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 40 · prototype

```
UE_API void UTakePreset::CreateLevelSequence()
```

[Разбор связанной реализации](symbols-0911.md#sym-910070)

Комментарий исходника

```
Forcibly re-create this preset's level sequence template, even if one already exists
```

<a id="sym-910258"></a>

## UTakePreset::CopyFrom

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 45 · prototype

```
UE_API void UTakePreset::CopyFrom(UTakePreset * TemplatePreset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910071)

Комментарий исходника

```
Copy the specified template preset into this instance. Copies the level sequence and all its recording meta-data.
```

<a id="sym-910259"></a>

## UTakePreset::CopyFrom

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 50 · prototype

```
UE_API void UTakePreset::CopyFrom(ULevelSequence * TemplateLevelSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910072)

Комментарий исходника

```
Copy the specified level-sequence into this instance. Copies the level sequence and all its recording meta-data.
```

<a id="sym-910260"></a>

## UTakePreset::AddOnLevelSequenceChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 55 · prototype

```
UE_API FDelegateHandle UTakePreset::AddOnLevelSequenceChanged(const FSimpleDelegate & InHandler)
```

[Разбор связанной реализации](symbols-0911.md#sym-910073)

Комментарий исходника

```
Bind onto an event that is triggered when this preset's level sequence has been changed
```

<a id="sym-910261"></a>

## UTakePreset::RemoveOnLevelSequenceChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 60 · prototype

```
UE_API void UTakePreset::RemoveOnLevelSequenceChanged(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910074)

Комментарий исходника

```
Remove a previously bound handler for the  event that is triggered when this preset's level sequence has been changed
```

<a id="sym-910262"></a>

## UTakePreset::AllocateTransientPreset

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 65 · prototype

```
UE_API UTakePreset * UTakePreset::AllocateTransientPreset(UTakePreset * TemplatePreset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910069)

Комментарий исходника

```
Allocate the transient preset used by the take recorder.
```

<a id="sym-910263"></a>

## UTakePreset::OnTakePresetAllocated

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 70 · prototype

```
UE_API FSimpleMulticastDelegate & UTakePreset::OnTakePresetAllocated()
```

[Разбор связанной реализации](symbols-0911.md#sym-910068)

Комментарий исходника

```
Static multicast delegate fired by AllocateTransientPreset when it creates a new transient pending take.
```

<a id="sym-910264"></a>

## UTakePreset::PostTransacted

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePreset.h, строка 75 · prototype

```
UE_API void UTakePreset::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910075)

<a id="sym-910265"></a>

## UTakePresetSettings::UTakePresetSettings

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 35 · prototype

```
UE_API UTakePresetSettings::UTakePresetSettings()
```

[Разбор связанной реализации](symbols-0911.md#sym-910076)

<a id="sym-910266"></a>

## UTakePresetSettings::Get

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 38 · prototype

```
UE_API UTakePresetSettings * UTakePresetSettings::Get()
```

[Разбор связанной реализации](symbols-0911.md#sym-910077)

Комментарий исходника

```
@return The settings object
```

<a id="sym-910267"></a>

## UTakePresetSettings::GetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 41 · prototype

```
UE_API UClass * UTakePresetSettings::GetTargetRecordClass() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910078)

Комментарий исходника

```
@return The class that recorded sequences should have
```

<a id="sym-910268"></a>

## UTakePresetSettings::SetTargetRecordClass

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 44 · prototype

```
UE_API void UTakePresetSettings::SetTargetRecordClass(const TSoftClassPtr<ULevelSequence> & InClass)
```

[Разбор связанной реализации](symbols-0911.md#sym-910079)

Комментарий исходника

```
Sets the target record class
```

<a id="sym-910269"></a>

## UTakePresetSettings::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 46 · prototype

```
UTakePresetSettings::DECLARE_MULTICAST_DELEGATE(FOnSettingsChanged)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-910270"></a>

## UTakePresetSettings::OnSettingsChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 48 · function

```
FOnSettingsChanged & UTakePresetSettings::OnSettingsChanged()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnSettingsChangedDelegate
```

<a id="sym-910271"></a>

## UTakePresetSettings::GetTargetRecordClassMemberName

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 50 · function

```
FName UTakePresetSettings::GetTargetRecordClassMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UTakePresetSettings, TargetRecordClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает GET_MEMBER_NAME_CHECKED(UTakePresetSettings, TargetRecordClass)
```

<a id="sym-910272"></a>

## UTakePresetSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakePresetSettings.h, строка 53 · prototype

```
UE_API void UTakePresetSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910080)

<a id="sym-910273"></a>

## UTakeRecorderSource::UTakeRecorderSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 36 · prototype

```
UE_API UTakeRecorderSource::UTakeRecorderSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0911.md#sym-910081)

<a id="sym-910274"></a>

## UTakeRecorderSource::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 40 · prototype

```
UE_API void UTakeRecorderSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910082)

<a id="sym-910275"></a>

## UTakeRecorderSource::Initialize

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 60 · function

```
void UTakeRecorderSource::Initialize()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-910276"></a>

## UTakeRecorderSource::IsValid

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 66 · function

```
bool UTakeRecorderSource::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-910277"></a>

## UTakeRecorderSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 87 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0911.md#sym-910085)

Комментарий исходника

```
This is called on all sources before recording is started. This allows a source to return a list of new sources 
that should be added to the recording. This is useful for abstract sources (such as "Player" or "World Settings")
which are convenience wrappers for existing sources (such as a Actor Source). In these cases, these abstract sources
simply do their logic to find out which new sources need to be made and then return them. These new sources only need
to exist for the lifespan of a single UTakeRecorderSources recording.

Do any computationally expensive work in this function (as opposed to StartRecording) so that all sources can have
StartRecording called as closely as possible to each other. See StartRecording for more details.

Will not be called if this recording source is not enabled.

@param InSequence - The Level Sequence the take is being recorded into
@param InSequenceID - The sequence ID for InSequence, or MovieSceneSequenceID::Root where InSequence == InRootSequence (ie, not sub-sequence recording)
@param InRootSequence - The Root Level Sequence that may contain the InSequence as a child or if no subsequences, is the same as InSequence.
@param InManifestSerializer - Manifest Serializer that we may write into.
@return An array of newly created take recorder sources. Can be an empty list if no additional sources needed to be
created by this source.
```

<a id="sym-910278"></a>

## UTakeRecorderSource::OnAllSourcesPreRecordingFinished

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 90 · function

```
void UTakeRecorderSource::OnAllSourcesPreRecordingFinished()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-910279"></a>

## UTakeRecorderSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 104 · function

```
void UTakeRecorderSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-910280"></a>

## UTakeRecorderSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 115 · function

```
void UTakeRecorderSource::TickRecording(const FQualifiedFrameTime & CurrentSequenceTime)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-910281"></a>

## UTakeRecorderSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 126 · function

```
void UTakeRecorderSource::StopRecording(class ULevelSequence * InSequence)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-910282"></a>

## UTakeRecorderSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 138 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 138–138

```
138 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-910283"></a>

## UTakeRecorderSource::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 143 · function

```
void UTakeRecorderSource::FinalizeRecording()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-910284"></a>

## UTakeRecorderSource::GetAdditionalSettingsObjects

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 151 · function

```
TArray<UObject * > UTakeRecorderSource::GetAdditionalSettingsObjects() const
```

AST · строки 151–151

```
151 Возвращает TArray<UObject*>()
```

<a id="sym-910285"></a>

## UTakeRecorderSource::SupportsSubscenes

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 156 · function

```
bool UTakeRecorderSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–156

```
156 Возвращает true
```

<a id="sym-910286"></a>

## UTakeRecorderSource::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 161 · function

```
FString UTakeRecorderSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

Возвращает результат TEXT с аргументами "Unnamed_Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает TEXT("Unnamed_Source")
```

<a id="sym-910287"></a>

## UTakeRecorderSource::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 166 · function

```
FString UTakeRecorderSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

Возвращает результат GetSubsceneTrackName с аргументами InSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает GetSubsceneTrackName(InSequence)
```

<a id="sym-910288"></a>

## UTakeRecorderSource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 173 · function

```
void UTakeRecorderSource::AddContentsToFolder(class UMovieSceneFolder * InFolder)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-910289"></a>

## UTakeRecorderSource::ShouldCreateFolderForContents

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 178 · function

```
bool UTakeRecorderSource::ShouldCreateFolderForContents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–178

```
178 Возвращает true
```

<a id="sym-910290"></a>

## UTakeRecorderSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 184 · function

```
bool UTakeRecorderSource::CanAddSource(UTakeRecorderSources * InSources) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–184

```
184 Возвращает true
```

<a id="sym-910291"></a>

## UTakeRecorderSource::OverwriteExistingTrackData

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 191 · prototype

```
UE_API bool UTakeRecorderSource::OverwriteExistingTrackData() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910083)

Комментарий исходника

```
Whether this source should overwrite existing track data, or leave it, or potentially create new data.
This is primarily used in response to Spawnables, such as we if we want to overwrite subsequence data
or clear existing data in non-subsequence tracks.
```

<a id="sym-910292"></a>

## UTakeRecorderSource::PreRemove

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 197 · function

```
void UTakeRecorderSource::PreRemove()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-910293"></a>

## UTakeRecorderSource::GetCategoryText

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 204 · function

```
FText UTakeRecorderSource::GetCategoryText() const
```

Возвращает результат GetCategoryTextImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает GetCategoryTextImpl()
```

<a id="sym-910294"></a>

## UTakeRecorderSource::GetDisplayText

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 212 · function

```
FText UTakeRecorderSource::GetDisplayText() const
```

Возвращает результат GetDisplayTextImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает GetDisplayTextImpl()
```

<a id="sym-910295"></a>

## UTakeRecorderSource::GetAddSourceDisplayText

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 220 · function

```
FText UTakeRecorderSource::GetAddSourceDisplayText() const
```

AST · строки 220–229

```
222 Объявляет — FText Result = GetAddSourceDisplayTextImpl();
223 Если (Result.IsEmpty())
225   Вызывает ensureMsgf(IsTemplate(RF_ClassDefaultObject) /* This can be called on the CDO. */, TEXT("You must provide localized source name."))
226   Возвращает GetDisplayText()
228 Возвращает Result
```

<a id="sym-910296"></a>

## UTakeRecorderSource::GetDisplayIcon

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 234 · function

```
const FSlateBrush * UTakeRecorderSource::GetDisplayIcon() const
```

Возвращает результат GetDisplayIconImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает GetDisplayIconImpl()
```

<a id="sym-910297"></a>

## UTakeRecorderSource::GetDescriptionText

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 242 · function

```
FText UTakeRecorderSource::GetDescriptionText() const
```

Возвращает результат GetDescriptionTextImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает GetDescriptionTextImpl()
```

<a id="sym-910298"></a>

## UTakeRecorderSource::SupportsTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 250 · function

```
bool UTakeRecorderSource::SupportsTakeNumber() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-910299"></a>

## UTakeRecorderSource::AsTrackRecorderHost

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 253 · function

```
const class IMovieSceneTrackRecorderHost * UTakeRecorderSource::AsTrackRecorderHost() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 253–253

```
253 Возвращает nullptr
```

<a id="sym-910300"></a>

## UTakeRecorderSource::IsActorSourceForActor

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 256 · function

```
bool UTakeRecorderSource::IsActorSourceForActor(const AActor * Actor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–256

```
256 Возвращает false
```

<a id="sym-910301"></a>

## UTakeRecorderSource::GetDisplayIconImpl

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 261 · prototype

```
UE_API const FSlateBrush * UTakeRecorderSource::GetDisplayIconImpl() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910084)

Комментарий исходника

```
Default implementations for UI functions
```

<a id="sym-910302"></a>

## UTakeRecorderSource::GetCategoryTextImpl

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 262 · function

```
FText UTakeRecorderSource::GetCategoryTextImpl() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает FText()
```

<a id="sym-910303"></a>

## UTakeRecorderSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 263 · function

```
FText UTakeRecorderSource::GetDisplayTextImpl() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает FText()
```

<a id="sym-910304"></a>

## UTakeRecorderSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 264 · function

```
FText UTakeRecorderSource::GetDescriptionTextImpl() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает FText()
```

<a id="sym-910305"></a>

## UTakeRecorderSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSource.h, строка 265 · function

```
FText UTakeRecorderSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает FText()
```

<a id="sym-910306"></a>

## FActorRecordedProperty::FActorRecordedProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 16 · function

```
FActorRecordedProperty::FActorRecordedProperty()
```

AST · строки 16–21

```
17 Инициализирует — : PropertyName(NAME_None) , bEnabled(false) , RecorderName()
20 Пустое тело функции.
```

<a id="sym-910307"></a>

## FActorRecordedProperty::FActorRecordedProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 23 · function

```
FActorRecordedProperty::FActorRecordedProperty(const FName & InName,const bool bInEnabled,const FText & InRecorderName)
```

AST · строки 23–28

```
25 Записывает в PropertyName значение InName
26 Записывает в bEnabled значение bInEnabled
27 Записывает в RecorderName значение InRecorderName
```

<a id="sym-910308"></a>

## UActorRecorderPropertyMap::PostEditUndo

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 53 · prototype

```
UE_API void UActorRecorderPropertyMap::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910086)

<a id="sym-910309"></a>

## UActorRecorderPropertyMap::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 54 · prototype

```
UE_API void UActorRecorderPropertyMap::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910087)

<a id="sym-910310"></a>

## UActorRecorderPropertyMap::Cache::operator +=

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 70 · function

```
Cache & UActorRecorderPropertyMap::Cache::operator +=(const Cache & InOther)
```

Границы Ctags · строки 70–75

```
72 Обновляет Properties операцией += с InOther.Properties
73 Обновляет Components операцией += с InOther.Components
74 Возвращает *this
```

<a id="sym-910311"></a>

## UActorRecorderPropertyMap::CachedPropertyComponentCount

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 83 · function

```
Cache UActorRecorderPropertyMap::CachedPropertyComponentCount() const
```

AST · строки 83–86

```
85 Возвращает RecordingInfo
```

<a id="sym-910312"></a>

## UActorRecorderPropertyMap::UpdateCachedValues

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 89 · prototype

```
UE_API void UActorRecorderPropertyMap::UpdateCachedValues()
```

[Разбор связанной реализации](symbols-0911.md#sym-910088)

Комментарий исходника

```
Visit all properties recursively and cache the record state.
```

<a id="sym-910313"></a>

## UActorRecorderPropertyMap::NumberOfPropertiesRecordedOnThis

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 91 · prototype

```
UE_API int32 UActorRecorderPropertyMap::NumberOfPropertiesRecordedOnThis() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910090)

<a id="sym-910314"></a>

## UActorRecorderPropertyMap::NumberOfComponentsRecordedOnThis

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 92 · prototype

```
UE_API int32 UActorRecorderPropertyMap::NumberOfComponentsRecordedOnThis() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910089)

<a id="sym-910315"></a>

## UActorRecorderPropertyMap::ChildChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 95 · prototype

```
UE_API void UActorRecorderPropertyMap::ChildChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910092)

Комментарий исходника

```
This is called by the children to let the parent know that the number of recorded properties has changed
```

<a id="sym-910316"></a>

## FAudioInputDeviceInfoProperty::FAudioInputDeviceInfoProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 110 · prototype

```
FAudioInputDeviceInfoProperty::FAudioInputDeviceInfoProperty()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910317"></a>

## FAudioInputDeviceInfoProperty::FAudioInputDeviceInfoProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 112 · function

```
FAudioInputDeviceInfoProperty::FAudioInputDeviceInfoProperty(const FString & InDeviceName,const FString & InDeviceId,int32 InChannelCount,int32 InSampleRate,bool bInIsDefaultDevice)
```

AST · строки 112–119

```
113 Инициализирует — : DeviceName(InDeviceName) , DeviceId(InDeviceId) , InputChannels(InChannelCount) , PreferredSampleRate(InSampleRate) , bIsDefaultDevice(bInIsDefaultDevice)
118 Пустое тело функции.
```

<a id="sym-910318"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 187 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAudioInputDeviceChanged)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioInputDeviceChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-910319"></a>

## UTakeRecorderAudioInputSettings::EnumerateAudioDevices

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 200 · function

```
void UTakeRecorderAudioInputSettings::EnumerateAudioDevices(bool InForceRefresh=false)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-910320"></a>

## UTakeRecorderAudioInputSettings::GetDeviceChannelCount

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 203 · function

```
int32 UTakeRecorderAudioInputSettings::GetDeviceChannelCount()
```

AST · строки 203–203

```
203 Возвращает 0
```

<a id="sym-910321"></a>

## UTakeRecorderAudioInputSettings::GetOnAudioInputDeviceChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSourceProperty.h, строка 206 · function

```
FOnAudioInputDeviceChanged & UTakeRecorderAudioInputSettings::GetOnAudioInputDeviceChanged()
```

Границы Ctags · строки 206–206

```
206 Возвращает OnAudioInputDeviceChanged
```

<a id="sym-910322"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(SubSequenceSerialization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-910323"></a>

## UTakeRecorderSources::UTakeRecorderSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 59 · prototype

```
UE_API UTakeRecorderSources::UTakeRecorderSources(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0911.md#sym-910094)

<a id="sym-910324"></a>

## UTakeRecorderSources::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 67 · function

```
SourceType * UTakeRecorderSources::AddSource()
```

AST · строки 67–70

```
69 Возвращает static_cast<SourceType*>(AddSource(SourceType::StaticClass()))
```

<a id="sym-910325"></a>

## UTakeRecorderSources::AddSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 80 · prototype

```
UE_API UTakeRecorderSource * UTakeRecorderSources::AddSource(TSubclassOf<UTakeRecorderSource> InSourceType)
```

[Разбор связанной реализации](symbols-0911.md#sym-910095)

Комментарий исходника

```
Add a new source to this source list of the templated type

@param InSourceType    The class type of the source to add
@return An instance of the specified source type
```

<a id="sym-910326"></a>

## UTakeRecorderSources::RemoveSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 88 · prototype

```
UE_API void UTakeRecorderSources::RemoveSource(UTakeRecorderSource * InSource)
```

[Разбор связанной реализации](symbols-0911.md#sym-910096)

Комментарий исходника

```
Remove the specified source from this list

@param InSource        The source to remove
```

<a id="sym-910327"></a>

## UTakeRecorderSources::GetSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 94 · function

```
TArrayView<UTakeRecorderSource * const> UTakeRecorderSources::GetSources() const
```

AST · строки 94–97

```
96 Возвращает Sources
```

<a id="sym-910328"></a>

## UTakeRecorderSources::GetSourcesCopy

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 105 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderSources::GetSourcesCopy() const
```

AST · строки 105–108

```
107 Возвращает TArray<UTakeRecorderSource*>(Sources)
```

<a id="sym-910329"></a>

## UTakeRecorderSources::GetSourcesSerialNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 113 · function

```
uint32 UTakeRecorderSources::GetSourcesSerialNumber() const
```

AST · строки 113–116

```
115 Возвращает SourcesSerialNumber
```

<a id="sym-910330"></a>

## UTakeRecorderSources::GetSettings

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 119 · function

```
FTakeRecorderSourcesSettings UTakeRecorderSources::GetSettings() const
```

AST · строки 119–119

```
119 Возвращает Settings
```

<a id="sym-910331"></a>

## UTakeRecorderSources::SetSettings

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 120 · function

```
void UTakeRecorderSources::SetSettings(FTakeRecorderSourcesSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в Settings значение InSettings
```

<a id="sym-910332"></a>

## UTakeRecorderSources::StartRecordingSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 124 · prototype

```
UE_API void UTakeRecorderSources::StartRecordingSource(TArray<UTakeRecorderSource * > InSources,const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0911.md#sym-910110)

Комментарий исходника

```
Calls the recording initialization flows on each of the specified sources.
```

<a id="sym-910333"></a>

## UTakeRecorderSources::BindSourcesChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 134 · prototype

```
UE_API FDelegateHandle UTakeRecorderSources::BindSourcesChanged(const FSimpleDelegate & Handler)
```

[Разбор связанной реализации](symbols-0911.md#sym-910097)

Комментарий исходника

```
Bind a callback for when this source list changes

@param Handler         The delegate to call when the list changes
@return A handle to this specific binding that should be passed to UnbindSourcesChanged
```

<a id="sym-910334"></a>

## UTakeRecorderSources::UnbindSourcesChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 141 · prototype

```
UE_API void UTakeRecorderSources::UnbindSourcesChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910098)

Комментарий исходника

```
Unbind a previously bound handler for when this source list changes

@param Handle          The handle returned from BindSourcesChanged for the handler to remove
```

<a id="sym-910335"></a>

## UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 143 · prototype

```
UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSourceAdded,UTakeRecorderSource * Source)
```

Явное объявление · строки 143–143

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourceAdded,UTakeRecorderSource * Source). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-910336"></a>

## UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 144 · prototype

```
UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSourceRemoved,UTakeRecorderSource * Source)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourceRemoved,UTakeRecorderSource * Source). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-910337"></a>

## UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 145 · prototype

```
UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSourceModified,UTakeRecorderSource * Source)
```

Явное объявление · строки 145–145

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourceModified,UTakeRecorderSource * Source). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-910338"></a>

## UTakeRecorderSources::OnSourceAdded

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 148 · prototype

```
UE_API FOnSourceAdded & UTakeRecorderSources::OnSourceAdded()
```

[Разбор связанной реализации](symbols-0911.md#sym-910099)

Комментарий исходника

```
Multicast delegate for when any source is added.
```

<a id="sym-910339"></a>

## UTakeRecorderSources::OnSourceRemoved

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 151 · prototype

```
UE_API FOnSourceRemoved & UTakeRecorderSources::OnSourceRemoved()
```

[Разбор связанной реализации](symbols-0911.md#sym-910100)

Комментарий исходника

```
Multicast delegate for when any source is removed.
```

<a id="sym-910340"></a>

## UTakeRecorderSources::OnSourceModified

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 154 · prototype

```
UE_API FOnSourceModified & UTakeRecorderSources::OnSourceModified()
```

[Разбор связанной реализации](symbols-0911.md#sym-910101)

Комментарий исходника

```
Multicast delegate for when any source is modified.
```

<a id="sym-910341"></a>

## UTakeRecorderSources::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 159 · prototype

```
UTakeRecorderSources::DECLARE_DELEGATE_RetVal_TwoParams(UTakeRecorderSource *,FOnActorBindingAdded,AActor *,ULevelSequence *)
```

Явное объявление · строки 159–159

```
Объявляет одноадресный делегат. Аргументы объявления — (UTakeRecorderSource *,FOnActorBindingAdded,AActor *,ULevelSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-910342"></a>

## UTakeRecorderSources::OnAddSourceForActorBinding

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 161 · prototype

```
UE_API FOnActorBindingAdded & UTakeRecorderSources::OnAddSourceForActorBinding()
```

[Разбор связанной реализации](symbols-0911.md#sym-910102)

Комментарий исходника

```
Delegate for when a source is being added for an actor binding. This is for our Sources Module, so it can properly add an actor source.
```

<a id="sym-910343"></a>

## UTakeRecorderSources::AddSourceForActorBinding

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 170 · prototype

```
UE_API ULevelSequence * UTakeRecorderSources::AddSourceForActorBinding(AActor * InActor,ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910103)

Комментарий исходника

```
Notifies sources that a new actor binding has been added.

@param InActor The actor the binding was added for.
@param InLevelSequence The level sequence of the binding.
```

<a id="sym-910344"></a>

## UTakeRecorderSources::IsActorPossessable

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 173 · prototype

```
UE_API bool UTakeRecorderSources::IsActorPossessable(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910104)

Комментарий исходника

```
Checks if a given actor is possessable given source configuration.
```

<a id="sym-910345"></a>

## UTakeRecorderSources::SetCachedAssets

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 180 · prototype

```
UE_API void UTakeRecorderSources::SetCachedAssets(class ULevelSequence * InSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0911.md#sym-910113)

Комментарий исходника

```
Cache assets needed for sequencer.
```

<a id="sym-910346"></a>

## UTakeRecorderSources::PreRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 186 · prototype

```
UE_API void UTakeRecorderSources::PreRecording(class ULevelSequence * InSequence,const FQualifiedFrameTime & InCurrentFrameTime,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0911.md#sym-910114)

Комментарий исходника

```
Pre recording pass
```

<a id="sym-910347"></a>

## UTakeRecorderSources::StartRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 192 · prototype

```
UE_API void UTakeRecorderSources::StartRecording(class ULevelSequence * InSequence,const FQualifiedFrameTime & InCurrentFrameTime,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0911.md#sym-910115)

Комментарий исходника

```
Start recording pass
```

<a id="sym-910348"></a>

## UTakeRecorderSources::AdvanceTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 199 · prototype

```
UE_API FFrameTime UTakeRecorderSources::AdvanceTime(const FQualifiedFrameTime & CurrentFrameTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-0911.md#sym-910116)

Комментарий исходника

```
Moves time forward by given DeltaTime

@return Current Frame Number
```

<a id="sym-910349"></a>

## UTakeRecorderSources::TickRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 205 · prototype

```
UE_API FFrameTime UTakeRecorderSources::TickRecording(class ULevelSequence * InSequence,const FQualifiedFrameTime & CurrentFrameTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-0911.md#sym-910117)

Комментарий исходника

```
Tick recording pass
@return Current Frame Number we are recording at.
```

<a id="sym-910350"></a>

## UTakeRecorderSources::StopRecording

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 211 · prototype

```
UE_API void UTakeRecorderSources::StopRecording(class ULevelSequence * InSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910118)

Комментарий исходника

```
Stop recording pass
```

<a id="sym-910351"></a>

## UTakeRecorderSources::CreateSubSequenceForSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 219 · prototype

```
UE_API ULevelSequence * UTakeRecorderSources::CreateSubSequenceForSource(ULevelSequence * InRootSequence,const FString & SubSequenceTrackName,const FString & SubSequenceAssetName,const FTakeRecorderSourcesSettings & InSettings=FTakeRecorderSourcesSettings ())
```

[Разбор связанной реализации](symbols-0911.md#sym-910120)

Комментарий исходника

```
Creates a sub-sequence asset for the specified sub sequence name based on the given root sequence.
```

<a id="sym-910352"></a>

## UTakeRecorderSources::GetCachedFrameTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 227 · function

```
FQualifiedFrameTime UTakeRecorderSources::GetCachedFrameTime() const
```

AST · строки 227–227

```
227 Возвращает CachedFrameTime
```

<a id="sym-910353"></a>

## UTakeRecorderSources::FindExistingSubSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 230 · prototype

```
UE_API ULevelSequence * UTakeRecorderSources::FindExistingSubSequence(const ULevelSequence * InRootSequence,const FString & InSubSequenceAssetName)
```

[Разбор связанной реализации](symbols-0911.md#sym-910119)

<a id="sym-910354"></a>

## UTakeRecorderSources::RenderStatTakeSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 236 · prototype

```
int32 UTakeRecorderSources::RenderStatTakeSources(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0911.md#sym-910123)

Комментарий исходника

```
Renders stat text that displays the current list of active take recorder sources.  The take recorder can now operate without a panel and this
gives users a way to view the current sources list outside of the panel.
```

<a id="sym-910355"></a>

## UTakeRecorderSources::Tick

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 239 · function

```
void UTakeRecorderSources::Tick(float DeltaTime)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-910356"></a>

## UTakeRecorderSources::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 243 · prototype

```
UE_API void UTakeRecorderSources::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910105)

Комментарий исходника

```
Called whenever a property is changed on this class
```

<a id="sym-910357"></a>

## UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 247 · prototype

```
UTakeRecorderSources::DECLARE_MULTICAST_DELEGATE(FOnSourcesChanged)
```

Явное объявление · строки 247–247

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourcesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-910358"></a>

## UTakeRecorderSources::StartPreRecordingRecursive

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 251 · prototype

```
void UTakeRecorderSources::StartPreRecordingRecursive(const TArray<UTakeRecorderSource * > & InSources,ULevelSequence * InRootSequence,TArray<UTakeRecorderSource * > & NewSourcesOut,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0911.md#sym-910106)

Комментарий исходника

```
Calls PreRecording on sources recursively allowing them to create other sources which properly get PreRecording called on them as well.
```

<a id="sym-910359"></a>

## UTakeRecorderSources::PreRecordingRecursive

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 255 · prototype

```
UE_API void UTakeRecorderSources::PreRecordingRecursive(TArray<UTakeRecorderSource * > InSources,ULevelSequence * InRootSequence,TArray<UTakeRecorderSource * > & NewSourcesOut,FManifestSerializer * InManifestSerializer,TSet<FString> & UsedTrackNames)
```

[Разбор связанной реализации](symbols-0911.md#sym-910107)

Комментарий исходника

```
Calls PreRecording on sources recursively allowing them to create other sources which properly get PreRecording called on them as well.
```

<a id="sym-910360"></a>

## UTakeRecorderSources::AddFolderForSource

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 259 · prototype

```
UE_API class UMovieSceneFolder * UTakeRecorderSources::AddFolderForSource(const UTakeRecorderSource * InSource,class UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-0911.md#sym-910121)

Комментарий исходника

```
Finds the folder that the given Source should be created in, creating it if necessary.
```

<a id="sym-910361"></a>

## UTakeRecorderSources::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 262 · prototype

```
UE_API void UTakeRecorderSources::RemoveRedundantTracks()
```

[Разбор связанной реализации](symbols-0911.md#sym-910122)

Комментарий исходника

```
Remove object bindings that don't have any tracks and are not bindings for attach/path tracks
```

<a id="sym-910362"></a>

## UTakeRecorderSources::StartRecordingPreRecordedSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 264 · prototype

```
UE_API void UTakeRecorderSources::StartRecordingPreRecordedSources(const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0911.md#sym-910108)

<a id="sym-910363"></a>

## UTakeRecorderSources::PreRecordSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 266 · prototype

```
UE_API void UTakeRecorderSources::PreRecordSources(TArray<UTakeRecorderSource * > InSources)
```

[Разбор связанной реализации](symbols-0911.md#sym-910109)

<a id="sym-910364"></a>

## UTakeRecorderSources::StartRecordingTheseSources

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 268 · prototype

```
UE_API void UTakeRecorderSources::StartRecordingTheseSources(const TArray<UTakeRecorderSource * > & InSources,const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0911.md#sym-910111)

<a id="sym-910365"></a>

## UTakeRecorderSources::SetSectionStartTimecode

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderSources.h, строка 270 · prototype

```
UE_API void UTakeRecorderSources::SetSectionStartTimecode(UMovieSceneSubSection * SubSection,const FTimecode & Timecode,const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0911.md#sym-910112)

<a id="sym-910366"></a>

## UE::TakesCore::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderTimeProcessing.h, строка 20 · prototype

```
void UE::TakesCore::ProcessRecordedTimes(ULevelSequence * InSequence,UMovieSceneTakeTrack * TakeTrack,const TOptional<TRange<FFrameNumber>> & FrameRange,const FArrayOfRecordedTimePairs & RecordedTimes)
```

[Разбор связанной реализации](symbols-0911.md#sym-910145)

Комментарий исходника

```
Creates a takes track to store timecode data on a take recorder source.
```

<a id="sym-910367"></a>

## UE::TakesCore::ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderTimeProcessing.h, строка 39 · prototype

```
UE::TakesCore::ENUM_CLASS_FLAGS(ETimecodeExtractionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-910368"></a>

## UE::TakesCore::ExtractIntoTimecodeArrays

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakeRecorderTimeProcessing.h, строка 54 · prototype

```
FTimecodeExtractionData UE::TakesCore::ExtractIntoTimecodeArrays(UMovieScene * InMovieScene,const TRange<FFrameNumber> & InRange,const FArrayOfRecordedTimePairs & InRecordedTimes,ETimecodeExtractionFlags InFlags=ETimecodeExtractionFlags::All)
```

[Разбор связанной реализации](symbols-0911.md#sym-910146)

Комментарий исходника

```
Splits recorded InRecordedTimes up into arrays, one for each component.
```

<a id="sym-910369"></a>

## UTakesCoreBlueprintLibrary::ComputeNextTakeNumber

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 23 · prototype

```
UE_API int32 UTakesCoreBlueprintLibrary::ComputeNextTakeNumber(const FString & Slate)
```

[Разбор связанной реализации](symbols-0911.md#sym-910149)

Комментарий исходника

```
Compute the next unused sequential take number for the specified slate
```

<a id="sym-910370"></a>

## UTakesCoreBlueprintLibrary::FindTakes

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 33 · prototype

```
UE_API TArray<FAssetData> UTakesCoreBlueprintLibrary::FindTakes(const FString & Slate,int32 TakeNumber=0)
```

[Разбор связанной реализации](symbols-0911.md#sym-910150)

Комментарий исходника

```
Find all the existing takes that were recorded with the specified slate

@param Slate        The slate to filter by
@param TakeNumber   The take number to filter by. <=0 denotes all takes
```

<a id="sym-910371"></a>

## UTakesCoreBlueprintLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 37 · prototype

```
UTakesCoreBlueprintLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnTakeRecorderSlateChanged,const FString &,Slate)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTakeRecorderSlateChanged,const FString &,Slate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-910372"></a>

## UTakesCoreBlueprintLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 38 · prototype

```
UTakesCoreBlueprintLibrary::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnTakeRecorderTakeNumberChanged,int32,TakeNumber)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTakeRecorderTakeNumberChanged,int32,TakeNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-910373"></a>

## UTakesCoreBlueprintLibrary::SetOnTakeRecorderSlateChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 42 · prototype

```
UE_API void UTakesCoreBlueprintLibrary::SetOnTakeRecorderSlateChanged(FOnTakeRecorderSlateChanged OnTakeRecorderSlateChanged)
```

[Разбор связанной реализации](symbols-0911.md#sym-910151)

Комментарий исходника

```
Called when the slate is changed.
```

<a id="sym-910374"></a>

## UTakesCoreBlueprintLibrary::SetOnTakeRecorderTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 46 · prototype

```
UE_API void UTakesCoreBlueprintLibrary::SetOnTakeRecorderTakeNumberChanged(FOnTakeRecorderTakeNumberChanged OnTakeRecorderTakeNumberChanged)
```

[Разбор связанной реализации](symbols-0911.md#sym-910152)

Комментарий исходника

```
Called when the take number is changed.
```

<a id="sym-910375"></a>

## UTakesCoreBlueprintLibrary::OnTakeRecorderSlateChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 48 · prototype

```
UE_API void UTakesCoreBlueprintLibrary::OnTakeRecorderSlateChanged(const FString & InSlate)
```

[Разбор связанной реализации](symbols-0911.md#sym-910153)

<a id="sym-910376"></a>

## UTakesCoreBlueprintLibrary::OnTakeRecorderTakeNumberChanged

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreBlueprintLibrary.h, строка 49 · prototype

```
UE_API void UTakesCoreBlueprintLibrary::OnTakeRecorderTakeNumberChanged(int32 InTakeNumber)
```

[Разбор связанной реализации](symbols-0911.md#sym-910154)

<a id="sym-910377"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTakesCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-910378"></a>

## TakesUtils::SanitizeInvalidChars

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 38 · prototype

```
FString TakesUtils::SanitizeInvalidChars(const FString & InText,const TCHAR * InvalidChars)
```

[Разбор связанной реализации](symbols-0911.md#sym-910166)

Комментарий исходника

```
Converts all invalid object name characters to _.

Taken from ObjectTools and moved a small subset here to remove the need to call into ObjectTools and allow
the same functionality in a non-Editor environment.
```

<a id="sym-910379"></a>

## TakesUtils::SanitizeObjectName

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 46 · prototype

```
FString TakesUtils::SanitizeObjectName(const FString & InObjectName)
```

[Разбор связанной реализации](symbols-0911.md#sym-910167)

Комментарий исходника

```
Converts all invalid object name characters to _.

Taken from ObjectTools and moved a small subset here to remove the need to call into ObjectTools and allow
the same functionality in a non-Editor environment.
```

<a id="sym-910380"></a>

## TakesUtils::SanitizePackageName

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 54 · prototype

```
FString TakesUtils::SanitizePackageName(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-0911.md#sym-910168)

Комментарий исходника

```
Replaces all invalid package name characters with _.

Taken from PackageTools and moved a small subset here to remove the need to call into PackageTools and allow
the same functionality in a non-Editor environment.
```

<a id="sym-910381"></a>

## TakesUtils::GetFirstPIEWorld

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 60 · prototype

```
UWorld * TakesUtils::GetFirstPIEWorld()
```

[Разбор связанной реализации](symbols-0911.md#sym-910169)

<a id="sym-910382"></a>

## TakesUtils::ClampPlaybackRangeToEncompassAllSections

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 62 · prototype

```
void TakesUtils::ClampPlaybackRangeToEncompassAllSections(UMovieScene * InMovieScene,bool bUpperBoundOnly)
```

[Разбор связанной реализации](symbols-0911.md#sym-910170)

<a id="sym-910383"></a>

## TakesUtils::ResetViewAndWorkRange

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 64 · prototype

```
void TakesUtils::ResetViewAndWorkRange(UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-0911.md#sym-910171)

<a id="sym-910384"></a>

## TakesUtils::CleanupExternalReferences

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 66 · prototype

```
void TakesUtils::CleanupExternalReferences(UObject * InObject)
```

[Разбор связанной реализации](symbols-0911.md#sym-910173)

<a id="sym-910385"></a>

## TakesUtils::SaveAsset

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 74 · prototype

```
void TakesUtils::SaveAsset(UObject * InObject,bool bAlwaysKeepExternalReferences=true)
```

[Разбор связанной реализации](symbols-0911.md#sym-910174)

Комментарий исходника

```
Save an object to disk. 
@param InObject The object to save.
@param bAlwaysKeepExternalReferences If we should always keep external references.
When false, we clear them. When false and the InObject is a Level Sequence, we perform fine-grained cleanup.
```

<a id="sym-910386"></a>

## TakesUtils::CreateCameraCutTrack

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 76 · prototype

```
void TakesUtils::CreateCameraCutTrack(ULevelSequence * LevelSequence,const FGuid & RecordedCameraGuid,const FMovieSceneSequenceID & SequenceID,const TRange<FFrameNumber> & InRange)
```

[Разбор связанной реализации](symbols-0911.md#sym-910175)

<a id="sym-910387"></a>

## TakesUtils::CreateNewAssetPackage

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 93 · function

```
bool TakesUtils::CreateNewAssetPackage(FString & InPackageName,AssetType * & OutAsset,FText * OutError,AssetType * OptionalBase=nullptr,UClass * OptionalClass=nullptr)
```

AST · строки 93–147

```
95 Если (!FPackageName::IsValidLongPackageName(InPackageName))
97   Если (OutError)
99     Записывает в *OutError значение FText::Format(NSLOCTEXT("TakeRecorderUtils", "InvalidPathError", "{0} is not a valid asset path."), FText::FromString(InPackageName))
101   Возвращает false
104 Объявляет — int32 UniqueIndex = 2;
105 Объявляет — int32 BasePackageLength = InPackageName.Len();
108 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
109 Объявляет — TArray<FAssetData> OutAssetData;
111 Вызывает AssetRegistry.GetAssetsByPackageName(*InPackageName, OutAssetData)
112 Цикл с условием — while (OutAssetData.Num() > 0)
114   Объявляет — int32 TrimCount = InPackageName.Len() - BasePackageLength;
115   Если (TrimCount > 0)
117     Вызывает InPackageName.RemoveAt(BasePackageLength, TrimCount, EAllowShrinking::No)
120   Обновляет InPackageName операцией += с FString::Printf(TEXT("_%04d"), UniqueIndex++)
122   Вызывает OutAssetData.Empty()
123   Вызывает AssetRegistry.GetAssetsByPackageName(*InPackageName, OutAssetData)
127 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(InPackageName);
128 Объявляет — UPackage* NewPackage = CreatePackage( *InPackageName);
130 Если (OptionalBase)
133   Записывает в OutAsset значение Cast<AssetType>(StaticDuplicateObject(OptionalBase, NewPackage, *NewAssetName, RF_NoFlags))
134   Вызывает OutAsset->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
136 Иначе
136   Если (OptionalClass)
138     Записывает в OutAsset значение NewObject<AssetType>(NewPackage, OptionalClass, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional)
140   Иначе
143     Записывает в OutAsset значение NewObject<AssetType>(NewPackage, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional)
146 Возвращает true
```

<a id="sym-910388"></a>

## TakesUtils::CreateNewAssetPackage

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 150 · function

```
bool TakesUtils::CreateNewAssetPackage(FString & InPackageName,TObjectPtr<AssetType> & OutAsset,FText * OutError,AssetType * OptionalBase=nullptr,UClass * OptionalClass=nullptr)
```

AST · строки 150–159

```
152 Объявляет — AssetType* RawOutAsset = nullptr;
153 Если (CreateNewAssetPackage(InPackageName, RawOutAsset, OutError, OptionalBase, OptionalClass))
155   Записывает в OutAsset значение RawOutAsset
156   Возвращает true
158 Возвращает false
```

<a id="sym-910389"></a>

## TakesUtils::MakeNewAsset

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 167 · function

```
AssetType * TakesUtils::MakeNewAsset(const FString & BaseAssetPath,const FString & BaseAssetName)
```

AST · строки 167–208

```
169 Объявляет — auto MakeAssetObjectPath = [](const FString& BaseAssetPath, const FString& AssetName) -> FSoftObjectPath { return FSoftObjectPath((BaseAssetPath / AssetName) + TEXT(".") + AssetName); };
174 Объявляет — FString SanitizedBaseAssetPath = SanitizePackageName(BaseAssetPath);
175 Объявляет — FString SanitizedBaseAssetName = SanitizePackageName(BaseAssetName);
177 Объявляет — FString SourceAssetName = FPaths::MakeValidFileName(SanitizedBaseAssetName);
178 Объявляет — FSoftObjectPath AssetObjectPath = MakeAssetObjectPath(SanitizedBaseAssetPath, SourceAssetName);
180 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
181 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(AssetObjectPath);
184 Объявляет — int32 ExtensionIndex = 0;
185 Объявляет — FString AssetName = SourceAssetName;
186 Цикл с условием — while (AssetData.IsValid() && AssetData.GetClass() == AssetType::StaticClass())
188   Записывает в AssetName значение FString::Printf(TEXT("%s_%d"), *SourceAssetName, ExtensionIndex)
189   Записывает в AssetObjectPath значение MakeAssetObjectPath(SanitizedBaseAssetPath, AssetName)
190   Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(AssetObjectPath)
192   Операция — ExtensionIndex++
196 Объявляет — const FString AssetPath = (SanitizedBaseAssetPath / AssetName);
198 Объявляет — FString FileName;
199 Если (FPackageName::TryConvertLongPackageNameToFilename(AssetPath, FileName))
201   Объявляет — UObject* Package = CreatePackage( *AssetPath);
202   Возвращает NewObject<AssetType>(Package, *AssetName, RF_Public | RF_Standalone)
205 Вызывает UE_LOGF(LogTakesCore, Error, "Couldn't create file for package %ls", *AssetPath)
207 Возвращает nullptr
```

<a id="sym-910390"></a>

## TakesUtils::MakeNewAsset::__anon80d101370102

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 170 · function

```
FSoftObjectPath TakesUtils::MakeNewAsset::__anon80d101370102(const FString& BaseAssetPath, const FString& AssetName)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — []
171 Возвращает FSoftObjectPath((BaseAssetPath / AssetName) + TEXT(".") + AssetName)
```

<a id="sym-910391"></a>

## TakesUtils::DiscoverSourceWorld

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 210 · prototype

```
UWorld * TakesUtils::DiscoverSourceWorld()
```

[Разбор связанной реализации](symbols-0911.md#sym-910176)

<a id="sym-910392"></a>

## TakesUtils::OpenSequencer

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 213 · prototype

```
TSharedPtr<ISequencer> TakesUtils::OpenSequencer(ULevelSequence * LevelSequence,FText * OutError)
```

[Разбор связанной реализации](symbols-0911.md#sym-910177)

<a id="sym-910393"></a>

## TakesUtils::GetRecordTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 216 · prototype

```
FQualifiedFrameTime TakesUtils::GetRecordTime(TSharedPtr<ISequencer> Sequencer,ULevelSequence * SequenceAsset,const FTimecode & TimecodeAtStart,bool bStartAtCurrentTimecode,float TimeDilation=1.f)
```

[Разбор связанной реализации](symbols-0911.md#sym-910178)

Комментарий исходника

```
The time at which to record. Taken from the Sequencer global time, otherwise based on timecode
```

<a id="sym-910394"></a>

## TakesUtils::FindSequencerSharedPlaybackState

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 220 · prototype

```
TSharedPtr<const UE::MovieScene::FSharedPlaybackState> TakesUtils::FindSequencerSharedPlaybackState(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910179)

Комментарий исходника

```
Find the shared playback state from the current Sequencer. This can return nullptr.
```

<a id="sym-910395"></a>

## TakesUtils::GetRecordTime

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 225 · prototype

```
FQualifiedFrameTime TakesUtils::GetRecordTime(ULevelSequence * SequenceAsset,const FTimecode & TimecodeAtStart,bool bStartAtCurrentTimecode,float TimeDilation=1.f)
```

[Разбор связанной реализации](symbols-0911.md#sym-910180)

Комментарий исходника

```
The time at which to record, based on timecode
```

<a id="sym-910396"></a>

## TakesUtils::ResolveActorFromSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 229 · prototype

```
FGuid TakesUtils::ResolveActorFromSequence(const AActor * InActor,const ULevelSequence * CurrentSequence)
```

[Разбор связанной реализации](symbols-0911.md#sym-910181)

Комментарий исходника

```
Retrieve an actor guid for moviescene.
```

<a id="sym-910397"></a>

## TakesUtils::ResolveActorFromSequence

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 232 · prototype

```
FGuid TakesUtils::ResolveActorFromSequence(const AActor * InActor,const ULevelSequence * CurrentSequence,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0911.md#sym-910182)

Комментарий исходника

```
Retrieve an actor guid for the given sequence, providing a shared playback state. This uses the shared playback state as the lookup context for the binding.
```

<a id="sym-910398"></a>

## TakesUtils::IsSourcePossessable

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 235 · prototype

```
bool TakesUtils::IsSourcePossessable(const UTakeRecorderSource * InSource)
```

[Разбор связанной реализации](symbols-0911.md#sym-910183)

Комментарий исходника

```
Checks if a source is considered possessable.
```

<a id="sym-910399"></a>

## TakesUtils::DoesTrackHaveAnyKeys

Plugins/VirtualProduction/Takes/Source/TakesCore/Public/TakesUtils.h, строка 240 · prototype

```
bool TakesUtils::DoesTrackHaveAnyKeys(UMovieSceneTrack & Track)
```

[Разбор связанной реализации](symbols-0911.md#sym-910184)

Комментарий исходника

```
Returns true if the track has any keys across all of its sections and channels.
```

<a id="sym-910400"></a>

## UText3DCharacterBase::GetRelativeLocationPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 7 · function

```
FName UText3DCharacterBase::GetRelativeLocationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DCharacterBase, RelativeLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, RelativeLocation)
```

<a id="sym-910401"></a>

## UText3DCharacterBase::GetRelativeRotationPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 12 · function

```
FName UText3DCharacterBase::GetRelativeRotationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DCharacterBase, RelativeRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, RelativeRotation)
```

<a id="sym-910402"></a>

## UText3DCharacterBase::GetRelativeScalePropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 17 · function

```
FName UText3DCharacterBase::GetRelativeScalePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DCharacterBase, RelativeScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, RelativeScale)
```

<a id="sym-910403"></a>

## UText3DCharacterBase::GetVisiblePropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 22 · function

```
FName UText3DCharacterBase::GetVisiblePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DCharacterBase, bVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, bVisible)
```

<a id="sym-910404"></a>

## UText3DCharacterBase::GetTransform

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 27 · function

```
FTransform & UText3DCharacterBase::GetTransform(bool bInReset)
```

Границы Ctags · строки 27–35

```
29 Если (bInReset)
31   Записывает в Transform значение FTransform(RelativeRotation, RelativeLocation, RelativeScale)
34 Возвращает Transform
```

<a id="sym-910405"></a>

## UText3DCharacterBase::GetFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 37 · function

```
const UE::Text3D::Geometry::FCachedFontFaceGlyphHandle & UText3DCharacterBase::GetFontFaceGlyphHandle() const
```

Границы Ctags · строки 37–40

```
39 Возвращает FontFaceGlyphHandle
```

<a id="sym-910406"></a>

## UText3DCharacterBase::SetFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 42 · function

```
void UText3DCharacterBase::SetFontFaceGlyphHandle(const UE::Text3D::Geometry::FCachedFontFaceGlyphHandle & InHandle)
```

Выполняет присваивание FontFaceGlyphHandle из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в FontFaceGlyphHandle значение InHandle
```

<a id="sym-910407"></a>

## UText3DCharacterBase::SetStyleTag

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 47 · function

```
void UText3DCharacterBase::SetStyleTag(FName InStyle)
```

Выполняет присваивание StyleTag из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в StyleTag значение InStyle
```

<a id="sym-910408"></a>

## UText3DCharacterBase::GetGlyphIndex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 52 · function

```
uint32 UText3DCharacterBase::GetGlyphIndex() const
```

Возвращает результат FontFaceGlyphHandle.GetGlyphIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FontFaceGlyphHandle.GetGlyphIndex()
```

<a id="sym-910409"></a>

## UText3DCharacterBase::GetGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 57 · function

```
const FText3DCachedMesh * UText3DCharacterBase::GetGlyphMesh() const
```

Возвращает результат FontFaceGlyphHandle.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FontFaceGlyphHandle.Resolve()
```

<a id="sym-910410"></a>

## UText3DCharacterBase::GetGlyphMeshBoundsAndOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 62 · function

```
void UText3DCharacterBase::GetGlyphMeshBoundsAndOffset(FBox & OutBounds,FVector & OutOffset) const
```

AST · строки 62–74

```
64 Если (const FText3DCachedMesh* GlyphMesh = GetGlyphMesh())
66   Записывает в OutBounds значение GlyphMesh->MeshBounds
67   Записывает в OutOffset значение GlyphMesh->MeshOffset
69 Иначе
71   Записывает в OutBounds значение FBox(EForceInit::ForceInitToZero)
72   Записывает в OutOffset значение FVector::ZeroVector
```

<a id="sym-910411"></a>

## UText3DCharacterBase::SetRelativeLocation

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 76 · function

```
void UText3DCharacterBase::SetRelativeLocation(const FVector & InLocation)
```

AST · строки 76–85

```
78 Если (RelativeLocation.Equals(InLocation))
80   Завершает вызов без значения
83 Записывает в RelativeLocation значение InLocation
84 Вызывает OnCharacterDataChanged(EText3DRendererFlags::Layout)
```

<a id="sym-910412"></a>

## UText3DCharacterBase::SetRelativeRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 87 · function

```
void UText3DCharacterBase::SetRelativeRotation(const FRotator & InRotation)
```

AST · строки 87–96

```
89 Если (RelativeRotation.Equals(InRotation))
91   Завершает вызов без значения
94 Записывает в RelativeRotation значение InRotation
95 Вызывает OnCharacterDataChanged(EText3DRendererFlags::Layout)
```

<a id="sym-910413"></a>

## UText3DCharacterBase::SetRelativeScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 98 · function

```
void UText3DCharacterBase::SetRelativeScale(const FVector & InScale)
```

AST · строки 98–107

```
100 Если (RelativeScale.Equals(InScale))
102   Завершает вызов без значения
105 Записывает в RelativeScale значение InScale
106 Вызывает OnCharacterDataChanged(EText3DRendererFlags::Layout)
```

<a id="sym-910414"></a>

## UText3DCharacterBase::SetVisibility

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 109 · function

```
void UText3DCharacterBase::SetVisibility(bool bInVisibility)
```

AST · строки 109–118

```
111 Если (bVisible == bInVisibility)
113   Завершает вызов без значения
116 Записывает в bVisible значение bInVisibility
117 Вызывает OnCharacterDataChanged(EText3DRendererFlags::Visibility)
```

<a id="sym-910415"></a>

## UText3DCharacterBase::ResetCharacterState

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 120 · function

```
void UText3DCharacterBase::ResetCharacterState()
```

AST · строки 120–133

```
122 Объявляет — const UText3DCharacterBase* CDO = GetDefault<UText3DCharacterBase>();
123 Ветка препроцессора — #if WITH_EDITORONLY_DATA
124   Записывает в Character значение CDO->Character
126 Записывает в RelativeLocation значение CDO->RelativeLocation
127 Записывает в RelativeRotation значение CDO->RelativeRotation
128 Записывает в RelativeScale значение CDO->RelativeScale
129 Записывает в bVisible значение CDO->bVisible
130 Записывает в Transform значение CDO->Transform
131 Записывает в StyleTag значение CDO->StyleTag
132 Вызывает FontFaceGlyphHandle.Unset()
```

<a id="sym-910416"></a>

## UText3DCharacterBase::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 136 · function

```
void UText3DCharacterBase::PostEditUndo()
```

AST · строки 136–144

```
138 Вызывает Super::PostEditUndo()
140 Объявляет — EText3DRendererFlags Flags = EText3DRendererFlags::Layout;
141 Вызывает EnumAddFlags(Flags, EText3DRendererFlags::Visibility)
143 Вызывает OnCharacterDataChanged(Flags)
```

<a id="sym-910417"></a>

## UText3DCharacterBase::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 146 · function

```
void UText3DCharacterBase::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 146–167

```
148 Вызывает Super::PostEditChangeProperty(InEvent)
150 Объявляет — static const TSet<FName> LayoutPropertyNames = { GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, RelativeLocation), GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, RelativeRotation), GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, RelativeScale) };
157 Объявляет — const FName MemberPropertyName = InEvent.GetMemberPropertyName();
159 Если (LayoutPropertyNames.Contains(MemberPropertyName))
161   Вызывает OnCharacterDataChanged(EText3DRendererFlags::Layout)
163 Иначе
163   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UText3DCharacterBase, bVisible))
165     Вызывает OnCharacterDataChanged(EText3DRendererFlags::Visibility)
```

<a id="sym-910418"></a>

## UText3DCharacterBase::OnCharacterDataChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterBase.cpp, строка 170 · function

```
void UText3DCharacterBase::OnCharacterDataChanged(EText3DRendererFlags InFlags) const
```

AST · строки 170–176

```
172 Если (UText3DComponent* Component = GetTypedOuter<UText3DComponent>())
174   Вызывает Component->RequestUpdate(InFlags)
```

<a id="sym-910419"></a>

## UText3DCharacterTransform::UText3DCharacterTransform

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 10 · function

```
UText3DCharacterTransform::UText3DCharacterTransform()
```

AST · строки 10–31

```
12 Записывает в bLocationEnabled значение false
13 Записывает в LocationProgress значение 0.0f
14 Записывает в LocationOrder значение EText3DCharacterEffectOrder::Normal
15 Записывает в LocationRange значение 50.0f
16 Записывает в LocationDistance значение FVector(100.0f, 0.0f, 0.0f)
18 Записывает в bScaleEnabled значение false
19 Записывает в ScaleProgress значение 0.0f
20 Записывает в ScaleOrder значение EText3DCharacterEffectOrder::Normal
21 Записывает в ScaleRange значение 50.0f
22 Записывает в ScaleBegin значение FVector(1.0f, 0.0f, 0.0f)
23 Записывает в ScaleEnd значение FVector(1.0f)
25 Записывает в bRotateEnabled значение false
26 Записывает в RotateProgress значение 0.0f
27 Записывает в RotateOrder значение EText3DCharacterEffectOrder::Normal
28 Записывает в RotateRange значение 50.0f
29 Записывает в RotateBegin значение FRotator(-90.0f, 0.0f, 0.0f)
30 Записывает в RotateEnd значение FRotator(0.0f, 0.0f, 0.0f)
```

<a id="sym-910420"></a>

## UText3DCharacterTransform::SetLocationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 33 · function

```
void UText3DCharacterTransform::SetLocationEnabled(bool bEnabled)
```

AST · строки 33–44

```
35 Если (bLocationEnabled != bEnabled)
37   Записывает в bLocationEnabled значение bEnabled
39   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
41     Вызывает LayoutTransform->SetLocationEnabled(bLocationEnabled)
```

<a id="sym-910421"></a>

## UText3DCharacterTransform::SetLocationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 46 · function

```
void UText3DCharacterTransform::SetLocationProgress(float Progress)
```

AST · строки 46–58

```
48 Записывает в Progress значение FMath::Clamp(Progress, 0.0f, 100.0f)
49 Если (!FMath::IsNearlyEqual(LocationProgress, Progress))
51   Записывает в LocationProgress значение Progress
53   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
55     Вызывает LayoutTransform->SetLocationProgress(LocationProgress)
```

<a id="sym-910422"></a>

## UText3DCharacterTransform::SetLocationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 60 · function

```
void UText3DCharacterTransform::SetLocationOrder(EText3DCharacterEffectOrder Order)
```

AST · строки 60–71

```
62 Если (LocationOrder != Order)
64   Записывает в LocationOrder значение Order
66   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
68     Вызывает LayoutTransform->SetLocationOrder(LocationOrder)
```

<a id="sym-910423"></a>

## UText3DCharacterTransform::SetLocationRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 73 · function

```
void UText3DCharacterTransform::SetLocationRange(float Range)
```

AST · строки 73–80

```
75 Записывает в Range значение FMath::Clamp(Range, 0.0f, 100.0f)
76 Если (!FMath::IsNearlyEqual(LocationRange, Range))
78   Записывает в LocationRange значение Range
```

<a id="sym-910424"></a>

## UText3DCharacterTransform::SetLocationDistance

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 82 · function

```
void UText3DCharacterTransform::SetLocationDistance(FVector Distance)
```

AST · строки 82–93

```
84 Если (!LocationDistance.Equals(Distance))
86   Записывает в LocationDistance значение Distance
88   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
90     Вызывает LayoutTransform->SetLocationEnd(LocationDistance)
```

<a id="sym-910425"></a>

## UText3DCharacterTransform::SetScaleEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 95 · function

```
void UText3DCharacterTransform::SetScaleEnabled(bool bEnabled)
```

AST · строки 95–106

```
97 Если (bScaleEnabled != bEnabled)
99   Записывает в bScaleEnabled значение bEnabled
101   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
103     Вызывает LayoutTransform->SetScaleEnabled(bScaleEnabled)
```

<a id="sym-910426"></a>

## UText3DCharacterTransform::SetScaleProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 108 · function

```
void UText3DCharacterTransform::SetScaleProgress(float Progress)
```

AST · строки 108–120

```
110 Записывает в Progress значение FMath::Clamp(Progress, 0.0f, 100.0f)
111 Если (!FMath::IsNearlyEqual(ScaleProgress, Progress))
113   Записывает в ScaleProgress значение Progress
115   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
117     Вызывает LayoutTransform->SetScaleProgress(ScaleProgress)
```

<a id="sym-910427"></a>

## UText3DCharacterTransform::SetScaleOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 122 · function

```
void UText3DCharacterTransform::SetScaleOrder(EText3DCharacterEffectOrder Order)
```

AST · строки 122–133

```
124 Если (ScaleOrder != Order)
126   Записывает в ScaleOrder значение Order
128   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
130     Вызывает LayoutTransform->SetScaleOrder(ScaleOrder)
```

<a id="sym-910428"></a>

## UText3DCharacterTransform::SetScaleRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 135 · function

```
void UText3DCharacterTransform::SetScaleRange(float Range)
```

AST · строки 135–142

```
137 Записывает в Range значение FMath::Clamp(Range, 0.0f, 100.0f)
138 Если (!FMath::IsNearlyEqual(ScaleRange, Range))
140   Записывает в ScaleRange значение Range
```

<a id="sym-910429"></a>

## UText3DCharacterTransform::SetScaleBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 144 · function

```
void UText3DCharacterTransform::SetScaleBegin(FVector Value)
```

AST · строки 144–155

```
146 Если (!ScaleBegin.Equals(Value))
148   Записывает в ScaleBegin значение Value
150   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
152     Вызывает LayoutTransform->SetScaleBegin(ScaleBegin)
```

<a id="sym-910430"></a>

## UText3DCharacterTransform::SetScaleEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 157 · function

```
void UText3DCharacterTransform::SetScaleEnd(FVector Value)
```

AST · строки 157–168

```
159 Если (!ScaleEnd.Equals(Value))
161   Записывает в ScaleEnd значение Value
163   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
165     Вызывает LayoutTransform->SetScaleEnd(ScaleEnd)
```

<a id="sym-910431"></a>

## UText3DCharacterTransform::SetRotateEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 170 · function

```
void UText3DCharacterTransform::SetRotateEnabled(bool bEnabled)
```

AST · строки 170–181

```
172 Если (bRotateEnabled != bEnabled)
174   Записывает в bRotateEnabled значение bEnabled
176   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
178     Вызывает LayoutTransform->SetRotationEnabled(bRotateEnabled)
```

<a id="sym-910432"></a>

## UText3DCharacterTransform::SetRotateProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 183 · function

```
void UText3DCharacterTransform::SetRotateProgress(float Progress)
```

AST · строки 183–195

```
185 Записывает в Progress значение FMath::Clamp(Progress, 0.0f, 100.0f)
186 Если (!FMath::IsNearlyEqual(RotateProgress, Progress))
188   Записывает в RotateProgress значение Progress
190   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
192     Вызывает LayoutTransform->SetRotationProgress(RotateProgress)
```

<a id="sym-910433"></a>

## UText3DCharacterTransform::SetRotateOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 197 · function

```
void UText3DCharacterTransform::SetRotateOrder(EText3DCharacterEffectOrder Order)
```

AST · строки 197–208

```
199 Если (RotateOrder != Order)
201   Записывает в RotateOrder значение Order
203   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
205     Вызывает LayoutTransform->SetRotationOrder(RotateOrder)
```

<a id="sym-910434"></a>

## UText3DCharacterTransform::SetRotateRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 210 · function

```
void UText3DCharacterTransform::SetRotateRange(float Range)
```

AST · строки 210–217

```
212 Записывает в Range значение FMath::Clamp(Range, 0.0f, 100.0f)
213 Если (!FMath::IsNearlyEqual(RotateRange, Range))
215   Записывает в RotateRange значение Range
```

<a id="sym-910435"></a>

## UText3DCharacterTransform::SetRotateBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 219 · function

```
void UText3DCharacterTransform::SetRotateBegin(FRotator Value)
```

AST · строки 219–230

```
221 Если (!RotateBegin.Equals(Value))
223   Записывает в RotateBegin значение Value
225   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
227     Вызывает LayoutTransform->SetRotationBegin(RotateBegin)
```

<a id="sym-910436"></a>

## UText3DCharacterTransform::SetRotateEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 232 · function

```
void UText3DCharacterTransform::SetRotateEnd(FRotator Value)
```

AST · строки 232–243

```
234 Если (!RotateEnd.Equals(Value))
236   Записывает в RotateEnd значение Value
238   Если (UText3DLayoutTransformEffect* LayoutTransform = GetText3DLayoutTransformEffect())
240     Вызывает LayoutTransform->SetRotationEnd(RotateEnd)
```

<a id="sym-910437"></a>

## UText3DCharacterTransform::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 245 · function

```
UText3DComponent * UText3DCharacterTransform::GetText3DComponent() const
```

AST · строки 245–260

```
247 Объявляет — UText3DComponent* Component = Cast<UText3DComponent>(GetAttachParent());
248 Если (Component)
250   Возвращает Component
253 Объявляет — AActor* Owner = GetOwner();
254 Если (!Owner)
256   Возвращает nullptr
259 Возвращает Owner->FindComponentByClass<UText3DComponent>()
```

<a id="sym-910438"></a>

## UText3DCharacterTransform::GetText3DLayoutTransformEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 262 · function

```
UText3DLayoutTransformEffect * UText3DCharacterTransform::GetText3DLayoutTransformEffect() const
```

AST · строки 262–275

```
264 Если (const UText3DComponent* Text3DComponent = GetText3DComponent())
266   Объявляет — const TConstArrayView<UText3DLayoutEffectBase*> LayoutEffects = Text3DComponent->GetLayoutEffects();
268   Если (!LayoutEffects.IsEmpty())
270     Возвращает Cast<UText3DLayoutTransformEffect>(LayoutEffects[0])
274 Возвращает nullptr
```

<a id="sym-910439"></a>

## UText3DCharacterTransform::OnComponentCreated

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 277 · function

```
void UText3DCharacterTransform::OnComponentCreated()
```

AST · строки 277–282

```
279 Вызывает Super::OnComponentCreated()
281 Вызывает PrintDeprecationLog()
```

<a id="sym-910440"></a>

## UText3DCharacterTransform::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 284 · function

```
void UText3DCharacterTransform::PostLoad()
```

AST · строки 284–289

```
286 Вызывает Super::PostLoad()
288 Вызывает PrintDeprecationLog()
```

<a id="sym-910441"></a>

## UText3DCharacterTransform::PrintDeprecationLog

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DCharacterTransform.cpp, строка 291 · function

```
void UText3DCharacterTransform::PrintDeprecationLog() const
```

AST с фрагментами · строки 291–297

```
293 Если (const UText3DComponent* Text3DComponent = GetText3DComponent())
295   Вызывает UE_LOGF(LogText3D, Warning, "%ls : Text3DCharacterTransform component is deprecated and should no longer be used, instead prefer using Text3DLayoutTransformEffect on Text3D that replaces this entirely !", Text3DComponent->GetOwner() ? *Text3DComponent->GetOwner()->GetActorNameOrLabel() : TEXT("Invalid Actor"))
```

<a id="sym-910442"></a>

## UText3DDefaultCharacter::GetKerningPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DDefaultCharacter.cpp, строка 5 · function

```
FName UText3DDefaultCharacter::GetKerningPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DDefaultCharacter, Kerning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает GET_MEMBER_NAME_CHECKED(UText3DDefaultCharacter, Kerning)
```

<a id="sym-910443"></a>

## UText3DDefaultCharacter::SetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DDefaultCharacter.cpp, строка 10 · function

```
void UText3DDefaultCharacter::SetKerning(float InKerning)
```

AST · строки 10–19

```
12 Если (FMath::IsNearlyEqual(Kerning, InKerning))
14   Завершает вызов без значения
17 Записывает в Kerning значение InKerning
18 Вызывает OnCharacterDataChanged(EText3DRendererFlags::Layout)
```

<a id="sym-910444"></a>

## UText3DDefaultCharacter::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DDefaultCharacter.cpp, строка 22 · function

```
void UText3DDefaultCharacter::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 22–32

```
24 Вызывает Super::PostEditChangeProperty(InEvent)
26 Объявляет — const FName MemberName = InEvent.GetMemberPropertyName();
28 Если (MemberName == GET_MEMBER_NAME_CHECKED(UText3DDefaultCharacter, Kerning))
30   Вызывает OnCharacterDataChanged(EText3DRendererFlags::Layout)
```

<a id="sym-910445"></a>

## UText3DDefaultCharacter::GetCharacterKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DDefaultCharacter.cpp, строка 35 · function

```
float UText3DDefaultCharacter::GetCharacterKerning() const
```

AST · строки 35–38

```
37 Возвращает Kerning
```

<a id="sym-910446"></a>

## UText3DDefaultCharacter::ResetCharacterState

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Characters/Text3DDefaultCharacter.cpp, строка 40 · function

```
void UText3DDefaultCharacter::ResetCharacterState()
```

AST · строки 40–46

```
42 Вызывает Super::ResetCharacterState()
44 Объявляет — const UText3DDefaultCharacter* CDO = GetDefault<UText3DDefaultCharacter>();
45 Записывает в Kerning значение CDO->Kerning
```

<a id="sym-910447"></a>

## UText3DDefaultCharacterExtension::GetCharacterCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 11 · function

```
uint16 UText3DDefaultCharacterExtension::GetCharacterCount() const
```

Возвращает результат TextCharacters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает TextCharacters.Num()
```

<a id="sym-910448"></a>

## UText3DDefaultCharacterExtension::GetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 16 · function

```
UText3DCharacterBase * UText3DDefaultCharacterExtension::GetCharacter(uint16 InIndex) const
```

AST · строки 16–24

```
18 Если (TextCharacters.IsValidIndex(InIndex))
20   Возвращает TextCharacters[InIndex]
23 Возвращает nullptr
```

<a id="sym-910449"></a>

## UText3DDefaultCharacterExtension::GetCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 26 · function

```
TConstArrayView<UText3DCharacterBase * > UText3DDefaultCharacterExtension::GetCharacters() const
```

AST · строки 26–29

```
28 Возвращает TextCharacters
```

<a id="sym-910450"></a>

## UText3DDefaultCharacterExtension::AllocateCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 31 · function

```
void UText3DDefaultCharacterExtension::AllocateCharacters(uint16 InCount)
```

Передаёт управление AllocateTextCharacters с аргументами InCount. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает AllocateTextCharacters(InCount)
```

<a id="sym-910451"></a>

## UText3DDefaultCharacterExtension::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 36 · function

```
void UText3DDefaultCharacterExtension::PostLoad()
```

AST · строки 36–48

```
38 Вызывает Super::PostLoad()
41 Перебор — for (UText3DCharacterBase* Character : TextCharacters)
43   Если (Character)
45     Вызывает Character->SetFlags(RF_Transactional)
```

<a id="sym-910452"></a>

## UText3DDefaultCharacterExtension::AllocateTextCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 50 · function

```
void UText3DDefaultCharacterExtension::AllocateTextCharacters(uint16 InCharacterCount)
```

AST · строки 50–106

```
52 Вызывает TextCharacters.RemoveAll([](const UText3DCharacterBase* InCharacter) { return !InCharacter; } )
58 Если (TextCharacters.Num() == InCharacterCount)
60   Завершает вызов без значения
63 Вызывает TextCharacters.Reserve(InCharacterCount)
65 Объявляет — const int32 RemainingCharacterCount = TextCharacters.Num() - InCharacterCount;
69 Объявляет — constexpr EObjectFlags PoolFlags = RF_Transient | RF_DuplicateTransient | RF_TextExportTransient;
71 Если (RemainingCharacterCount > 0)
73   Цикл — for (int32 CharacterIndex = InCharacterCount; CharacterIndex < TextCharacters.Num(); CharacterIndex++)
75     Если (UText3DCharacterBase* Character = TextCharacters[CharacterIndex])
77       Вызывает Character->ResetCharacterState()
78       Вызывает Character->SetFlags(PoolFlags)
79       Вызывает TextCharactersPool.Add(Character)
83 Иначе
83   Если (RemainingCharacterCount < 0)
85     Цикл — for (int32 CharacterIndex = 0; CharacterIndex < FMath::Abs(RemainingCharacterCount); ++CharacterIndex)
87       Объявляет — UText3DCharacterBase* TextCharacter = nullptr;
89       Цикл с условием — while (!TextCharactersPool.IsEmpty() && !TextCharacter)
91         Записывает в TextCharacter значение TextCharactersPool.Pop()
94       Если (!TextCharacter)
96         Объявляет — const FName ObjectName = MakeUniqueObjectName(this, UText3DDefaultCharacter::StaticClass(), FName(TEXT("Char")));
97         Записывает в TextCharacter значение NewObject<UText3DCharacterBase>(this, UText3DDefaultCharacter::StaticClass(), ObjectName, RF_Transactional)
100       Вызывает TextCharacter->ClearFlags(PoolFlags)
101       Вызывает TextCharacters.Add(TextCharacter)
105 Вызывает TextCharacters.SetNum(InCharacterCount)
```

<a id="sym-910453"></a>

## UText3DDefaultCharacterExtension::AllocateTextCharacters::__anona0b8030e0102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultCharacterExtension.cpp, строка 53 · function

```
UText3DDefaultCharacterExtension::AllocateTextCharacters::__anona0b8030e0102(const UText3DCharacterBase* InCharacter)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает !InCharacter
```

<a id="sym-910454"></a>

## UText3DDefaultGeometryExtension::SetUseOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 15 · function

```
void UText3DDefaultGeometryExtension::SetUseOutline(const bool bValue)
```

AST · строки 15–24

```
17 Если (bUseOutline == bValue)
19   Завершает вызов без значения
22 Записывает в bUseOutline значение bValue
23 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910455"></a>

## UText3DDefaultGeometryExtension::SetOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 26 · function

```
void UText3DDefaultGeometryExtension::SetOutline(const float Value)
```

AST · строки 26–35

```
28 Если (FMath::IsNearlyEqual(Outline, Value))
30   Завершает вызов без значения
33 Записывает в Outline значение Value
34 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910456"></a>

## UText3DDefaultGeometryExtension::SetOutlineType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 37 · function

```
void UText3DDefaultGeometryExtension::SetOutlineType(EText3DOutlineType InType)
```

AST · строки 37–46

```
39 Если (OutlineType == InType)
41   Завершает вызов без значения
44 Записывает в OutlineType значение InType
45 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910457"></a>

## UText3DDefaultGeometryExtension::SetPivotHAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 48 · function

```
void UText3DDefaultGeometryExtension::SetPivotHAlignment(EText3DHorizontalTextAlignment InPivot)
```

AST · строки 48–57

```
50 Если (PivotHAlignment == InPivot)
52   Завершает вызов без значения
55 Записывает в PivotHAlignment значение InPivot
56 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910458"></a>

## UText3DDefaultGeometryExtension::SetPivotVAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 59 · function

```
void UText3DDefaultGeometryExtension::SetPivotVAlignment(EText3DVerticalTextAlignment InPivot)
```

AST · строки 59–74

```
61 Если (PivotVAlignment == InPivot)
63   Завершает вызов без значения
67 Если (InPivot != EText3DVerticalTextAlignment::Bottom)
69   Завершает вызов без значения
72 Записывает в PivotVAlignment значение InPivot
73 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910459"></a>

## UText3DDefaultGeometryExtension::SetCollisionEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 76 · function

```
void UText3DDefaultGeometryExtension::SetCollisionEnabled(ECollisionEnabled::Type InCollisionEnabled)
```

AST · строки 76–85

```
78 Если (CollisionEnabled == InCollisionEnabled)
80   Завершает вызов без значения
83 Записывает в CollisionEnabled значение InCollisionEnabled
84 Вызывает OnCollisionEnabledChanged()
```

<a id="sym-910460"></a>

## UText3DDefaultGeometryExtension::SetExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 87 · function

```
void UText3DDefaultGeometryExtension::SetExtrude(const float Value)
```

AST · строки 87–97

```
89 Объявляет — const float NewValue = FMath::Max(0.0f, Value);
90 Если (FMath::IsNearlyEqual(Extrude, NewValue))
92   Завершает вызов без значения
95 Записывает в Extrude значение NewValue
96 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910461"></a>

## UText3DDefaultGeometryExtension::SetBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 99 · function

```
void UText3DDefaultGeometryExtension::SetBevel(const float Value)
```

AST · строки 99–109

```
101 Объявляет — const float NewValue = FMath::Clamp(Value, 0.f, GetMaxBevel());
102 Если (FMath::IsNearlyEqual(Bevel, NewValue))
104   Завершает вызов без значения
107 Записывает в Bevel значение NewValue
108 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910462"></a>

## UText3DDefaultGeometryExtension::SetBevelType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 111 · function

```
void UText3DDefaultGeometryExtension::SetBevelType(const EText3DBevelType Value)
```

AST · строки 111–120

```
113 Если (BevelType == Value)
115   Завершает вызов без значения
118 Записывает в BevelType значение Value
119 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910463"></a>

## UText3DDefaultGeometryExtension::SetBevelSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 122 · function

```
void UText3DDefaultGeometryExtension::SetBevelSegments(const int32 Value)
```

AST · строки 122–138

```
124 Объявляет — int32 MinBevelSegments = 1;
125 Если (BevelType == EText3DBevelType::HalfCircle)
127   Записывает в MinBevelSegments значение 2
130 Объявляет — const int32 NewValue = FMath::Clamp(Value, MinBevelSegments, 15);
131 Если (BevelSegments == NewValue)
133   Завершает вызов без значения
136 Записывает в BevelSegments значение NewValue
137 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910464"></a>

## UText3DDefaultGeometryExtension::PostInitProperties

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 140 · function

```
void UText3DDefaultGeometryExtension::PostInitProperties()
```

AST · строки 140–152

```
142 Вызывает Super::PostInitProperties()
144 Если (!HasAnyFlags(RF_ClassDefaultObject))
146   Объявляет — const UText3DProjectSettings* const Settings = UText3DProjectSettings::Get();
147   Если (Settings && Settings->ShouldForceDisableTextCollision())
149     Записывает в CollisionEnabled значение ECollisionEnabled::NoCollision
```

<a id="sym-910465"></a>

## UText3DDefaultGeometryExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 155 · function

```
void UText3DDefaultGeometryExtension::PostEditUndo()
```

AST · строки 155–159

```
157 Вызывает Super::PostEditUndo()
158 Вызывает OnGeometryOptionsChanged()
```

<a id="sym-910466"></a>

## UText3DDefaultGeometryExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 161 · function

```
void UText3DDefaultGeometryExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 161–186

```
163 Вызывает Super::PostEditChangeProperty(InEvent)
165 Объявляет — static const TSet<FName> PropertyNames = { GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, Extrude), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, Bevel), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, BevelType), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, BevelSegments), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, bUseOutline), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, Outline), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, OutlineType), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, PivotHAlignment), GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, PivotVAlignment), };
178 Если (PropertyNames.Contains(InEvent.GetMemberPropertyName()))
180   Вызывает OnGeometryOptionsChanged()
182 Иначе
182   Если (InEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UText3DDefaultGeometryExtension, CollisionEnabled))
184     Вызывает OnCollisionEnabledChanged()
```

<a id="sym-910467"></a>

## UText3DDefaultGeometryExtension::GetGlyphHAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 189 · function

```
EText3DHorizontalTextAlignment UText3DDefaultGeometryExtension::GetGlyphHAlignment() const
```

AST · строки 189–192

```
191 Возвращает PivotHAlignment
```

<a id="sym-910468"></a>

## UText3DDefaultGeometryExtension::GetGlyphVAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 194 · function

```
EText3DVerticalTextAlignment UText3DDefaultGeometryExtension::GetGlyphVAlignment() const
```

AST · строки 194–197

```
196 Возвращает PivotVAlignment
```

<a id="sym-910469"></a>

## UText3DDefaultGeometryExtension::GetGlyphCollisionEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 199 · function

```
ECollisionEnabled::Type UText3DDefaultGeometryExtension::GetGlyphCollisionEnabled() const
```

AST · строки 199–202

```
201 Возвращает CollisionEnabled
```

<a id="sym-910470"></a>

## UText3DDefaultGeometryExtension::GetGlyphMeshParameters

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 204 · function

```
const FGlyphMeshParameters * UText3DDefaultGeometryExtension::GetGlyphMeshParameters() const
```

Применяет унарный оператор & к GlyphMeshParameters и возвращает результат.

AST · строки 204–207

```
206 Возвращает &GlyphMeshParameters
```

<a id="sym-910471"></a>

## UText3DDefaultGeometryExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 209 · function

```
void UText3DDefaultGeometryExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

AST · строки 209–247

```
211 Если (!EnumHasAnyFlags(InUpdateFlags, EText3DRendererFlags::Geometry))
213   Завершает вызов без значения
216 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DDefaultGeometryExtension::PrepareRebuild)
219 Объявляет — UText3DComponent* const TextComponent = GetText3DComponent();
220 Вызывает TextComponent->RefreshTypeface()
222 Объявляет — const int32 TypefaceIndex = TextComponent->GetTypeFaceIndex();
223 Если (TypefaceIndex == INDEX_NONE)
225   Объявляет — const UFont* Font = TextComponent->GetFont();
226   Вызывает UE_LOGF(LogText3D, Error, "Invalid typeface index returned for font %ls : %i", Font ? *Font->GetName() : TEXT("invalid"), TypefaceIndex)
227   Завершает вызов без значения
230 Объявляет — const float GlyphExtrude = FMath::TruncToFloat(GetExtrude() * 10.f) / 10.f;
231 Объявляет — const float GlyphBevel = FMath::TruncToFloat(GetBevel() * 10.f) / 10.f;
232 Объявляет — const float GlyphOutline = FMath::TruncToFloat(GetOutline() * 10.f) / 10.f;
234 Объявляет — const UText3DRendererBase* TextRenderer = TextComponent->GetTextRendererClass().GetDefaultObject();
235 Записывает в GlyphMeshParameters значение { .Extrude = GlyphExtrude, .Bevel = GlyphBevel, .BevelType = GetBevelType(), .BevelSegments = GetBevelSegments(), .bOutline = GetUseOutline(), .OutlineExpand = GlyphOutline, .OutlineType = GetOutlineType(), .PivotOffset = GetPivotOffset(), .MeshType = TextRenderer ? TextRenderer->GetMeshType() : EText3DMeshType::Unknown, }
```

<a id="sym-910472"></a>

## UText3DDefaultGeometryExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 249 · function

```
EText3DExtensionResult UText3DDefaultGeometryExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 249–253

```
252 Возвращает EText3DExtensionResult::Active
```

<a id="sym-910473"></a>

## UText3DDefaultGeometryExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 255 · function

```
EText3DExtensionResult UText3DDefaultGeometryExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 255–258

```
257 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-910474"></a>

## UText3DDefaultGeometryExtension::OnGeometryOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 260 · function

```
void UText3DDefaultGeometryExtension::OnGeometryOptionsChanged()
```

AST · строки 260–296

```
263 Записывает в Extrude значение FMath::Max(0.0f, Extrude)
266 Записывает в Bevel значение FMath::Clamp(Bevel, 0.f, GetMaxBevel())
268 Объявляет — int32 MaxBevelSegments = 1;
269 Объявляет — int32 MinBevelSegments = 1;
270 Выбор ветви — switch (BevelType)
272   Ветка EText3DBevelType::Linear
273   Ветка EText3DBevelType::OneStep
274   Ветка EText3DBevelType::TwoSteps
275   Ветка EText3DBevelType::Engraved
277     Записывает в MaxBevelSegments значение 1
278     Выходит из ближайшего цикла или switch — break;
280   Ветка EText3DBevelType::Convex
281   Ветка EText3DBevelType::Concave
283     Записывает в MaxBevelSegments значение 8
284     Выходит из ближайшего цикла или switch — break;
286   Ветка EText3DBevelType::HalfCircle
288     Записывает в MaxBevelSegments значение 16
289     Записывает в MinBevelSegments значение 2
290     Выходит из ближайшего цикла или switch — break;
294 Записывает в BevelSegments значение FMath::Clamp(BevelSegments, MinBevelSegments, MaxBevelSegments)
295 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-910475"></a>

## UText3DDefaultGeometryExtension::OnCollisionEnabledChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 298 · function

```
void UText3DDefaultGeometryExtension::OnCollisionEnabledChanged()
```

Передаёт управление RequestUpdate с аргументами EText3DRendererFlags::Geometry. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает RequestUpdate(EText3DRendererFlags::Geometry)
```

<a id="sym-910476"></a>

## UText3DDefaultGeometryExtension::GetMaxBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 303 · function

```
float UText3DDefaultGeometryExtension::GetMaxBevel() const
```

AST · строки 303–306

```
305 Возвращает Extrude / 2.0f
```

<a id="sym-910477"></a>

## UText3DDefaultGeometryExtension::GetPivotOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultGeometryExtension.cpp, строка 308 · function

```
FVector UText3DDefaultGeometryExtension::GetPivotOffset() const
```

AST · строки 308–321

```
310 Выбор ветви — switch (PivotHAlignment)
312   Ветка EText3DHorizontalTextAlignment::Left
313     Возвращает FVector::ZeroVector
314   Ветка EText3DHorizontalTextAlignment::Center
315     Возвращает FVector(0.0f, 0.5f, 0.0f)
316   Ветка EText3DHorizontalTextAlignment::Right
317     Возвращает FVector(0.0f, 1.f, 0.0f)
320 Возвращает FVector::ZeroVector
```

<a id="sym-910478"></a>

## UText3DDefaultLayoutExtension::GetUseMaxWidthPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 32 · function

```
FName UText3DDefaultLayoutExtension::GetUseMaxWidthPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DDefaultLayoutExtension, bUseMaxWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, bUseMaxWidth)
```

<a id="sym-910479"></a>

## UText3DDefaultLayoutExtension::GetUseMaxHeightPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 37 · function

```
FName UText3DDefaultLayoutExtension::GetUseMaxHeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DDefaultLayoutExtension, bUseMaxHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, bUseMaxHeight)
```

<a id="sym-910480"></a>

## UText3DDefaultLayoutExtension::GetMaxHeightPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 42 · function

```
FName UText3DDefaultLayoutExtension::GetMaxHeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DDefaultLayoutExtension, MaxHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, MaxHeight)
```

<a id="sym-910481"></a>

## UText3DDefaultLayoutExtension::GetMaxWidthPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 47 · function

```
FName UText3DDefaultLayoutExtension::GetMaxWidthPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DDefaultLayoutExtension, MaxWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, MaxWidth)
```

<a id="sym-910482"></a>

## UText3DDefaultLayoutExtension::GetScaleProportionallyPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 52 · function

```
FName UText3DDefaultLayoutExtension::GetScaleProportionallyPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DDefaultLayoutExtension, bScaleProportionally. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, bScaleProportionally)
```

<a id="sym-910483"></a>

## UText3DDefaultLayoutExtension::SetTracking

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 57 · function

```
void UText3DDefaultLayoutExtension::SetTracking(const float Value)
```

AST · строки 57–66

```
59 Если (FMath::IsNearlyEqual(Tracking, Value))
61   Завершает вызов без значения
64 Записывает в Tracking значение Value
65 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910484"></a>

## UText3DDefaultLayoutExtension::SetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 68 · function

```
void UText3DDefaultLayoutExtension::SetLineSpacing(const float Value)
```

AST · строки 68–77

```
70 Если (FMath::IsNearlyEqual(LineSpacing, Value))
72   Завершает вызов без значения
75 Записывает в LineSpacing значение Value
76 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910485"></a>

## UText3DDefaultLayoutExtension::SetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 79 · function

```
void UText3DDefaultLayoutExtension::SetWordSpacing(const float Value)
```

AST · строки 79–88

```
81 Если (FMath::IsNearlyEqual(WordSpacing, Value))
83   Завершает вызов без значения
86 Записывает в WordSpacing значение Value
87 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910486"></a>

## UText3DDefaultLayoutExtension::SetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 90 · function

```
void UText3DDefaultLayoutExtension::SetHorizontalAlignment(const EText3DHorizontalTextAlignment Value)
```

AST · строки 90–99

```
92 Если (HorizontalAlignment == Value)
94   Завершает вызов без значения
97 Записывает в HorizontalAlignment значение Value
98 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910487"></a>

## UText3DDefaultLayoutExtension::SetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 101 · function

```
void UText3DDefaultLayoutExtension::SetVerticalAlignment(const EText3DVerticalTextAlignment Value)
```

AST · строки 101–110

```
103 Если (VerticalAlignment == Value)
105   Завершает вызов без значения
108 Записывает в VerticalAlignment значение Value
109 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910488"></a>

## UText3DDefaultLayoutExtension::SetUseMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 112 · function

```
void UText3DDefaultLayoutExtension::SetUseMaxWidth(const bool Value)
```

AST · строки 112–121

```
114 Если (bUseMaxWidth == Value)
116   Завершает вызов без значения
119 Записывает в bUseMaxWidth значение Value
120 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910489"></a>

## UText3DDefaultLayoutExtension::SetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 123 · function

```
void UText3DDefaultLayoutExtension::SetMaxWidth(const float Value)
```

AST · строки 123–133

```
125 Объявляет — const float NewValue = FMath::Max(1.0f, Value);
126 Если (FMath::IsNearlyEqual(MaxWidth, NewValue))
128   Завершает вызов без значения
131 Записывает в MaxWidth значение NewValue
132 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910490"></a>

## UText3DDefaultLayoutExtension::SetMaxWidthBehavior

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 135 · function

```
void UText3DDefaultLayoutExtension::SetMaxWidthBehavior(const EText3DMaxWidthHandling Value)
```

AST · строки 135–144

```
137 Если (MaxWidthBehavior == Value)
139   Завершает вызов без значения
142 Записывает в MaxWidthBehavior значение Value
143 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910491"></a>

## UText3DDefaultLayoutExtension::SetUseMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 146 · function

```
void UText3DDefaultLayoutExtension::SetUseMaxHeight(const bool Value)
```

AST · строки 146–155

```
148 Если (bUseMaxHeight == Value)
150   Завершает вызов без значения
153 Записывает в bUseMaxHeight значение Value
154 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910492"></a>

## UText3DDefaultLayoutExtension::SetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 157 · function

```
void UText3DDefaultLayoutExtension::SetMaxHeight(const float Value)
```

AST · строки 157–167

```
159 Объявляет — const float NewValue = FMath::Max(1.0f, Value);
160 Если (FMath::IsNearlyEqual(MaxHeight, NewValue))
162   Завершает вызов без значения
165 Записывает в MaxHeight значение NewValue
166 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910493"></a>

## UText3DDefaultLayoutExtension::SetScaleProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 169 · function

```
void UText3DDefaultLayoutExtension::SetScaleProportionally(const bool Value)
```

AST · строки 169–178

```
171 Если (bScaleProportionally == Value)
173   Завершает вызов без значения
176 Записывает в bScaleProportionally значение Value
177 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910494"></a>

## UText3DDefaultLayoutExtension::SetTextShapingMethod

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 180 · function

```
void UText3DDefaultLayoutExtension::SetTextShapingMethod(ETextShapingMethod InTextShapingMethod)
```

AST · строки 180–189

```
182 Если (TextShapingMethod == InTextShapingMethod)
184   Завершает вызов без значения
187 Записывает в TextShapingMethod значение InTextShapingMethod
188 Вызывает OnTextShapingMethodChanged()
```

<a id="sym-910495"></a>

## UText3DDefaultLayoutExtension::GetTextHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 191 · function

```
float UText3DDefaultLayoutExtension::GetTextHeight() const
```

AST · строки 191–203

```
193 Объявляет — using namespace UE::Text3D::Layout;
195 Объявляет — float Height = FMath::Max(GlyphText->Lines.Num() - 1, 0) * LineSpacing;
197 Перебор — for (const FGlyphLine& Line : GlyphText->Lines)
199   Обновляет Height операцией += с Line.MaxFontHeight
202 Возвращает Height
```

<a id="sym-910496"></a>

## UText3DDefaultLayoutExtension::GetTextScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 205 · function

```
FVector UText3DDefaultLayoutExtension::GetTextScale() const
```

AST · строки 205–208

```
207 Возвращает TextScale
```

<a id="sym-910497"></a>

## UText3DDefaultLayoutExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 210 · function

```
void UText3DDefaultLayoutExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

AST · строки 210–296

```
213 Если (!EnumHasAnyFlags(InUpdateFlags, EText3DRendererFlags::Geometry))
215   Завершает вызов без значения
218 Вызывает GlyphHandles.Empty()
220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DDefaultLayoutExtension::PrepareRebuild)
222 Объявляет — using namespace UE::Text3D::Layout;
224 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
226 Если (!GlyphText.IsValid())
228   Записывает в GlyphText значение MakeShared<FGlyphText>()
231 Если (!TextLayout.IsValid())
233   Записывает в TextLayout значение MakeShared<FText3DLayout>()
235 Вызывает TextLayout->SetTextShapingMethod(TextShapingMethod)
237 Если (!TextLayoutMarshaller.IsValid())
239   Объявляет — const TSharedPtr<IRichTextMarkupParser> Parser = FDefaultRichTextMarkupParser::GetStaticInstance();
240   Записывает в TextLayoutMarshaller значение FRichTextLayoutMarshaller::Create(Parser, nullptr, TArray<TSharedRef<ITextDecorator>>(), nullptr)
243 Вызывает GlyphText->Reset()
245 Объявляет — const UText3DStyleExtensionBase* FormatStyleExtension = Text3DComponent->GetStyleExtension();
246 Вызывает FText3DLayoutShaper::Get()->ShapeBidirectionalText(FormatStyleExtension->GetCustomStyles(), *FormatStyleExtension->GetDefaultStyle(), Text3DComponent->GetFormattedText().ToString(), TextLayout, TextLayoutMarshaller, GlyphText->Lines)
248 Ветка препроцессора — #if WITH_FREETYPE
249   Объявляет — UText3DEngineSubsystem* const TextSubsystem = UText3DEngineSubsystem::Get();
250   Если (!ensure(TextSubsystem))
252     Завершает вызов без значения
255   Объявляет — const UText3DGeometryExtensionBase* const GeometryExtension = Text3DComponent->GetGeometryExtension();
256   Если (!ensure(GeometryExtension))
258     Завершает вызов без значения
261   Объявляет — const FGlyphMeshParameters& GlyphMeshParameters = *GeometryExtension->GetGlyphMeshParameters();
262   Объявляет — TArray<FText3DBuildGlyphMeshDesc> BuildGlyphMeshDescs;
264   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DDefaultLayoutExtension::PrepareCachedMeshes)
265   Перебор — for (const TConstEnumerateRef<FGlyphLine> GlyphLine : EnumerateRange(GlyphText->Lines))
267     Перебор — for (const TConstEnumerateRef<FGlyphEntry> GlyphEntry : EnumerateRange(GlyphLine->Glyphs))
269       Если (!FGlyphText::IsValidGlyph(*GlyphEntry))
271         Переходит к следующей итерации — continue;
273       Объявляет — const TSharedPtr<FFreeTypeFace> FontFace = GlyphEntry->Entry.FontFaceData->FontFace.Pin();
274       Если (FText3DFontFaceCache* FontFaceCache = TextSubsystem->FindOrAddCachedFontFace(FontFace))
276         Объявляет — bool bAlreadyCached = false;
277         Объявляет — TOptional<FText3DBuildGlyphMeshDesc> GlyphOutline = FontFaceCache->PrepareCachedMesh(GlyphEntry->Entry.GlyphIndex, GlyphMeshParameters, /*Out*/bAlreadyCached);
278         Если (GlyphOutline.IsSet() || bAlreadyCached)
281           Вызывает GlyphHandles.Emplace(*FontFaceCache, GlyphEntry->Entry.GlyphIndex, GlyphMeshParameters)
283         Если (GlyphOutline.IsSet())
285           Вызывает BuildGlyphMeshDescs.Emplace(MoveTemp(*GlyphOutline))
291   Вызывает TextSubsystem->QueueBuildGlyphMeshes(MoveTemp(BuildGlyphMeshDescs), GlyphMeshParameters)
292   Вызывает BuildGlyphMeshDescs.Reset()
293   Ветка препроцессора — #else
294     Вызывает UE_LOGF(LogText3D, Warning, "FreeType is not available, cannot proceed without it")
```

<a id="sym-910498"></a>

## UText3DDefaultLayoutExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 298 · function

```
EText3DExtensionResult UText3DDefaultLayoutExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST с фрагментами · строки 298–488

```
300 Объявляет — using namespace UE::Text3D::Layout;
302 Если (InParameters.CurrentFlag != EText3DRendererFlags::Geometry && InParameters.CurrentFlag != EText3DRendererFlags::Layout)
304   Возвращает EText3DExtensionResult::Active
307 Если (!GlyphText.IsValid())
309   Вызывает UE_LOGF(LogText3D, Warning, "Text3DDefaultLayoutExtension::PreRendererUpdate failed. Invalid GlyphText")
310   Возвращает EText3DExtensionResult::Failed
313 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DDefaultLayoutExtension::PreRendererUpdate)
315 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
317 Объявляет — const int32 CharacterCount = Algo::TransformAccumulate(GlyphText->Lines, [](const FGlyphLine& InLine) { return Algo::CountIf(InLine.Glyphs, [](const FGlyphEntry& InGlyph) { return FGlyphText::IsValidGlyph(InGlyph); }); },0);
325 Если (EnumHasAnyFlags(InParameters.UpdateFlags, EText3DRendererFlags::Geometry))
327   Если (UText3DCharacterExtensionBase* CharacterExtension = Text3DComponent->GetCharacterExtension())
329     Вызывает CharacterExtension->AllocateCharacters(CharacterCount)
331   Иначе
333     Вызывает UE_LOGF(LogText3D, Warning, "Text3D character extension is invalid, cannot proceed without it")
334     Возвращает EText3DExtensionResult::Failed
338 Вызывает GlyphText->Kernings.SetNum(CharacterCount)
339 Вызывает GlyphText->FontFaces.SetNum(CharacterCount)
341 Объявляет — int32 CharacterIndex = 0;
343 Ветка препроцессора — #if WITH_FREETYPE
344   Перебор — for (const TConstEnumerateRef<FGlyphLine> GlyphLine : EnumerateRange(GlyphText->Lines))
346     Перебор — for (const TConstEnumerateRef<FGlyphEntry> GlyphEntry : EnumerateRange(GlyphLine->Glyphs))
348       Если (FGlyphText::IsValidGlyph(*GlyphEntry))
350         Объявляет — const TSharedPtr<FFreeTypeFace> FontFacePtr = GlyphEntry->Entry.FontFaceData->FontFace.Pin();
351         Если (const UText3DCharacterBase* Character = Text3DComponent->GetCharacter(CharacterIndex))
353           Записывает в GlyphText->Kernings[CharacterIndex] значение Character->GetCharacterKerning()
354           Записывает в GlyphText->FontFaces[CharacterIndex] значение FontFacePtr
355           Операция — CharacterIndex++
357         Иначе
359           Вызывает UE_LOGF(LogText3D, Warning, "Invalid character object returned for index %i before layout calculations, cannot proceed", CharacterIndex)
360           Возвращает EText3DExtensionResult::Failed
366   Записывает в GlyphText->Tracking значение Tracking
367   Записывает в GlyphText->WordSpacing значение WordSpacing
368   Записывает в GlyphText->MaxWidth значение MaxWidth
369   Записывает в GlyphText->bWrap значение bUseMaxWidth && MaxWidthBehavior == EText3DMaxWidthHandling::WrapAndScale
370   Вызывает GlyphText->CalculateWidth()
371   Вызывает CalculateTextScale()
373   Объявляет — UText3DEngineSubsystem* const TextSubsystem = UText3DEngineSubsystem::Get();
374   Если (!ensure(TextSubsystem))
376     Возвращает EText3DExtensionResult::Failed
379   Объявляет — const UText3DGeometryExtensionBase* const GeometryExtension = Text3DComponent->GetGeometryExtension();
380   Если (!ensure(GeometryExtension))
382     Возвращает EText3DExtensionResult::Failed
385   Объявляет — const FGlyphMeshParameters& GlyphMeshParameters = *GeometryExtension->GetGlyphMeshParameters();
387   Если (EnumHasAnyFlags(InParameters.UpdateFlags, EText3DRendererFlags::Geometry))
390     Вызывает TextSubsystem->ProcessBuildGlyphMeshes()
393   Записывает в CharacterIndex значение 0
395   Перебор — for (TConstEnumerateRef<FGlyphLine> GlyphLine : EnumerateRange(GlyphText->Lines))
397     Объявляет — FVector Location = GetLineLocation(GlyphLine.GetIndex());
398     Перебор — for (TConstEnumerateRef<FGlyphEntry> GlyphEntry : EnumerateRange(GlyphLine->Glyphs))
400       Если (FGlyphText::IsValidGlyph(*GlyphEntry))
402         Объявляет — UText3DCharacterBase* Character = Text3DComponent->GetCharacter(CharacterIndex);
404         Если (!Character)
406           Вызывает UE_LOGF(LogText3D, Warning, "Invalid character object returned for index %i after layout calculations, cannot proceed", CharacterIndex)
407           Возвращает EText3DExtensionResult::Failed
410         Если (EnumHasAnyFlags(InParameters.UpdateFlags, EText3DRendererFlags::Geometry))
412           Объявляет — TSharedPtr<FFreeTypeFace> FontFace = GlyphText->FontFaces[CharacterIndex];
414           Объявляет — FText3DFontFaceCache* FontFaceCache = TextSubsystem->FindOrAddCachedFontFace(FontFace);
416           Если (FontFaceCache)
418             Объявляет — UE::Text3D::Geometry::FCachedFontFaceGlyphHandle GlyphHandle(*FontFaceCache, GlyphEntry->Entry.GlyphIndex, GlyphMeshParameters);
419             Вызывает Character->SetFontFaceGlyphHandle(GlyphHandle)
420             Вызывает Character->SetStyleTag(GlyphEntry->StyleTag)
422           Иначе
424             Вызывает UE_LOGF(LogText3D, Warning, "Failed to get cached font data for '%u %i' in Text3D geometry extension", FText3DFontFaceCache::GetFontFaceHash(FontFace), GlyphEntry->Entry.GlyphIndex)
425             Возвращает EText3DExtensionResult::Failed
429         Объявляет — const FText3DCachedMesh* CachedMesh = Character->GetGlyphMesh();
431         Если (!CachedMesh)
433           Вызывает UE_LOGF(LogText3D, Warning, "Invalid character cached mesh returned for index %i and glyph %i, cannot proceed", CharacterIndex, GlyphEntry->Entry.GlyphIndex)
434           Возвращает EText3DExtensionResult::Failed
437         Объявляет — const FVector GlyphSize = CachedMesh->MeshBounds.GetSize();
439         Объявляет — const FVector2D FaceSize = FVector2D::Max(CachedMesh->FontFaceGlyphSize, FVector2D(UE_SMALL_NUMBER));
440         Объявляет — const FVector Ratio(1.f, GlyphEntry->Size / FaceSize.X, GlyphEntry->Size / FaceSize.Y);
442         Объявляет — FVector Shift = FVector::ZeroVector;
443         Выбор ветви — switch (GeometryExtension->GetGlyphHAlignment())
445           Ветка EText3DHorizontalTextAlignment::Center
446             Обновляет Shift.Y операцией += с (0.5 * GlyphSize.Y + CachedMesh->MeshOffset.Y) * Ratio.Y
447             Выходит из ближайшего цикла или switch — break;
448           Ветка EText3DHorizontalTextAlignment::Right
449             Обновляет Shift.Y операцией += с (GlyphSize.Y + CachedMesh->MeshOffset.Y) * Ratio.Y
450             Выходит из ближайшего цикла или switch — break;
453         Если (GlyphEntry.GetIndex() != 0)
455           Обновляет Shift.Y операцией += с Tracking + GlyphText->Kernings[CharacterIndex]
459         Если (GlyphEntry->Entry.XAdvance == 0)
461           Обновляет Shift.Y операцией += с GlyphEntry->Entry.XOffset
462           Обновляет Shift.Z операцией -= с GlyphEntry->Entry.YOffset
465         Объявляет — FTransform Transform(Location + Shift);
466         Вызывает Transform.SetScale3D(Ratio)
468         Объявляет — constexpr bool bReset = true;
469         Объявляет — FTransform& CharacterTransform = Character->GetTransform(bReset);
470         Вызывает CharacterTransform.Accumulate(Transform)
471         Операция — CharacterIndex++
474       Обновляет Location.Y операцией += с GlyphLine->GlyphAdvances[GlyphEntry.GetIndex()]
478   Если (EnumHasAnyFlags(InParameters.UpdateFlags, EText3DRendererFlags::Geometry))
481     Вызывает GlyphHandles.Empty()
483   Возвращает EText3DExtensionResult::Finished
484   Ветка препроцессора — #else
485     Вызывает UE_LOGF(LogText3D, Warning, "FreeType is not available, cannot proceed without it")
486     Возвращает EText3DExtensionResult::Failed
```

<a id="sym-910499"></a>

## UText3DDefaultLayoutExtension::PreRendererUpdate::__anon92e114ff0102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 318 · function

```
UText3DDefaultLayoutExtension::PreRendererUpdate::__anon92e114ff0102(const FGlyphLine& InLine)
```

Лямбда AST · строки 318–323

```
317 Захват лямбды — []
319 Возвращает Algo::CountIf(InLine.Glyphs, [](const FGlyphEntry& InGlyph) { return FGlyphText::IsValidGlyph(InGlyph); })
```

<a id="sym-910500"></a>

## UText3DDefaultLayoutExtension::PreRendererUpdate::__anon92e114ff0102::__anon92e114ff0202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 320 · function

```
UText3DDefaultLayoutExtension::PreRendererUpdate::__anon92e114ff0102::__anon92e114ff0202(const FGlyphEntry& InGlyph)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Возвращает FGlyphText::IsValidGlyph(InGlyph)
```

<a id="sym-910501"></a>

## UText3DDefaultLayoutExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 490 · function

```
EText3DExtensionResult UText3DDefaultLayoutExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 490–493

```
492 Возвращает EText3DExtensionResult::Active
```

<a id="sym-910502"></a>

## UText3DDefaultLayoutExtension::CalculateTextScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 495 · function

```
void UText3DDefaultLayoutExtension::CalculateTextScale()
```

AST · строки 495–532

```
497 Объявляет — using namespace UE::Text3D::Layout;
499 Объявляет — FVector Scale(1.0f, 1.0f, 1.0f);
501 Объявляет — float TextMaxWidth = 0.0f;
502 Перебор — for (const FGlyphLine& ShapedLine : GlyphText->Lines)
504   Записывает в TextMaxWidth значение FMath::Max(TextMaxWidth, ShapedLine.Width)
507 Если (bUseMaxWidth && TextMaxWidth > MaxWidth && TextMaxWidth > 0.0f)
509   Обновляет Scale.Y операцией *= с MaxWidth / TextMaxWidth
510   Если (bScaleProportionally)
512     Записывает в Scale.Z значение Scale.Y
516 Объявляет — const float TotalHeight = GetTextHeight();
517 Если (bUseMaxHeight && TotalHeight > MaxHeight && TotalHeight > 0.0f)
519   Обновляет Scale.Z операцией *= с MaxHeight / TotalHeight
520   Если (bScaleProportionally)
522     Записывает в Scale.Y значение Scale.Z
526 Если (bScaleProportionally)
528   Записывает в Scale.X значение Scale.Y
531 Записывает в TextScale значение Scale
```

<a id="sym-910503"></a>

## UText3DDefaultLayoutExtension::GetLineLocation

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 534 · function

```
FVector UText3DDefaultLayoutExtension::GetLineLocation(int32 LineIndex) const
```

AST · строки 534–581

```
536 Объявляет — using namespace UE::Text3D::Layout;
538 Объявляет — float HorizontalOffset = 0.0f;
539 Объявляет — float VerticalOffset = 0.0f;
541 Если (LineIndex < 0 || LineIndex >= GlyphText->Lines.Num())
543   Возвращает FVector::ZeroVector
546 Объявляет — const FGlyphLine& ShapedLine = GlyphText->Lines[LineIndex];
548 Если (HorizontalAlignment == EText3DHorizontalTextAlignment::Center)
550   Записывает в HorizontalOffset значение -ShapedLine.Width * 0.5f
552 Иначе
552   Если (HorizontalAlignment == EText3DHorizontalTextAlignment::Right)
554     Записывает в HorizontalOffset значение -ShapedLine.Width
557 Объявляет — const float TotalHeight = GetTextHeight();
558 Если (VerticalAlignment != EText3DVerticalTextAlignment::FirstLine)
561   Обновляет VerticalOffset операцией -= с ShapedLine.MaxFontAscender
563   Если (VerticalAlignment == EText3DVerticalTextAlignment::Center)
565     Обновляет VerticalOffset операцией += с TotalHeight * 0.5f
567   Иначе
567     Если (VerticalAlignment == EText3DVerticalTextAlignment::Bottom)
569       Обновляет VerticalOffset операцией += с TotalHeight - ShapedLine.MaxFontDescender
574 Цикл — for (int32 Index = 0; Index < LineIndex; ++Index)
576   Объявляет — const FGlyphLine& PrevLine = GlyphText->Lines[Index];
577   Обновляет VerticalOffset операцией -= с (PrevLine.MaxFontHeight + LineSpacing)
580 Возвращает FVector(0.0f, HorizontalOffset, VerticalOffset)
```

<a id="sym-910504"></a>

## UText3DDefaultLayoutExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 584 · function

```
void UText3DDefaultLayoutExtension::PostEditUndo()
```

AST · строки 584–588

```
586 Вызывает Super::PostEditUndo()
587 Вызывает OnLayoutOptionsChanged()
```

<a id="sym-910505"></a>

## UText3DDefaultLayoutExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 590 · function

```
void UText3DDefaultLayoutExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 590–617

```
592 Вызывает Super::PostEditChangeProperty(InEvent)
594 Объявляет — static const TSet<FName> LayoutPropertyNames { GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, Tracking), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, LineSpacing), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, WordSpacing), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, HorizontalAlignment), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, VerticalAlignment), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, bUseMaxWidth), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, MaxWidth), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, bUseMaxHeight), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, MaxHeight), GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, bScaleProportionally), };
608 Объявляет — const FName ChangedPropertyName = InEvent.GetMemberPropertyName();
609 Если (LayoutPropertyNames.Contains(ChangedPropertyName))
611   Вызывает OnLayoutOptionsChanged()
613 Иначе
613   Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UText3DDefaultLayoutExtension, TextShapingMethod))
615     Вызывает OnTextShapingMethodChanged()
```

<a id="sym-910506"></a>

## UText3DDefaultLayoutExtension::OnLayoutOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 620 · function

```
void UText3DDefaultLayoutExtension::OnLayoutOptionsChanged()
```

AST · строки 620–642

```
622 Объявляет — using namespace UE::Text3D::Layout;
624 Записывает в MaxWidth значение FMath::Max(1.0f, MaxWidth)
625 Записывает в MaxHeight значение FMath::Max(1.0f, MaxHeight)
627 Объявляет — EText3DRendererFlags Flags = EText3DRendererFlags::Material | EText3DRendererFlags::Layout;
629 Если (MaxWidthBehavior == EText3DMaxWidthHandling::WrapAndScale && GlyphText.IsValid())
631   Перебор — for (const TConstEnumerateRef<FGlyphLine> ShapedLine : EnumerateRange(GlyphText->Lines))
633     Если (ShapedLine->TextDirection == TextBiDi::ETextDirection::RightToLeft)
635       Обновляет Flags операцией |= с EText3DRendererFlags::Geometry
636       Выходит из ближайшего цикла или switch — break;
641 Вызывает RequestUpdate(Flags)
```

<a id="sym-910507"></a>

## UText3DDefaultLayoutExtension::OnTextShapingMethodChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultLayoutExtension.cpp, строка 644 · function

```
void UText3DDefaultLayoutExtension::OnTextShapingMethodChanged()
```

AST · строки 644–649

```
647 Объявляет — constexpr EText3DRendererFlags Flags = EText3DRendererFlags::Material | EText3DRendererFlags::Layout | EText3DRendererFlags::Geometry;
648 Вызывает RequestUpdate(Flags)
```

<a id="sym-910508"></a>

## UText3DDefaultMaterialExtension::SetStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 18 · function

```
void UText3DDefaultMaterialExtension::SetStyle(EText3DMaterialStyle InStyle)
```

AST · строки 18–27

```
20 Если (Style == InStyle)
22   Завершает вызов без значения
25 Записывает в Style значение InStyle
26 Вызывает OnCustomMaterialChanged()
```

<a id="sym-910509"></a>

## UText3DDefaultMaterialExtension::SetFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 29 · function

```
void UText3DDefaultMaterialExtension::SetFrontColor(const FLinearColor & InColor)
```

AST · строки 29–38

```
31 Если (FrontColor.Equals(InColor))
33   Завершает вызов без значения
36 Записывает в FrontColor значение InColor
37 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910510"></a>

## UText3DDefaultMaterialExtension::SetBackColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 40 · function

```
void UText3DDefaultMaterialExtension::SetBackColor(const FLinearColor & InColor)
```

AST · строки 40–49

```
42 Если (BackColor.Equals(InColor))
44   Завершает вызов без значения
47 Записывает в BackColor значение InColor
48 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910511"></a>

## UText3DDefaultMaterialExtension::SetExtrudeColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 51 · function

```
void UText3DDefaultMaterialExtension::SetExtrudeColor(const FLinearColor & InColor)
```

AST · строки 51–60

```
53 Если (ExtrudeColor.Equals(InColor))
55   Завершает вызов без значения
58 Записывает в ExtrudeColor значение InColor
59 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910512"></a>

## UText3DDefaultMaterialExtension::SetBevelColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 62 · function

```
void UText3DDefaultMaterialExtension::SetBevelColor(const FLinearColor & InColor)
```

AST · строки 62–71

```
64 Если (BevelColor.Equals(InColor))
66   Завершает вызов без значения
69 Записывает в BevelColor значение InColor
70 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910513"></a>

## UText3DDefaultMaterialExtension::SetGradientColorA

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 73 · function

```
void UText3DDefaultMaterialExtension::SetGradientColorA(const FLinearColor & InColor)
```

AST · строки 73–82

```
75 Если (GradientColorA.Equals(InColor))
77   Завершает вызов без значения
80 Записывает в GradientColorA значение InColor
81 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910514"></a>

## UText3DDefaultMaterialExtension::SetGradientColorB

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 84 · function

```
void UText3DDefaultMaterialExtension::SetGradientColorB(const FLinearColor & InColor)
```

AST · строки 84–93

```
86 Если (GradientColorB.Equals(InColor))
88   Завершает вызов без значения
91 Записывает в GradientColorB значение InColor
92 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910515"></a>

## UText3DDefaultMaterialExtension::SetGradientSmoothness

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 95 · function

```
void UText3DDefaultMaterialExtension::SetGradientSmoothness(float InGradientSmoothness)
```

AST · строки 95–104

```
97 Если (FMath::IsNearlyEqual(GradientSmoothness, InGradientSmoothness))
99   Завершает вызов без значения
102 Записывает в GradientSmoothness значение InGradientSmoothness
103 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910516"></a>

## UText3DDefaultMaterialExtension::SetGradientOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 106 · function

```
void UText3DDefaultMaterialExtension::SetGradientOffset(float InGradientOffset)
```

AST · строки 106–115

```
108 Если (FMath::IsNearlyEqual(GradientOffset, InGradientOffset))
110   Завершает вызов без значения
113 Записывает в GradientOffset значение InGradientOffset
114 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910517"></a>

## UText3DDefaultMaterialExtension::SetGradientRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 117 · function

```
void UText3DDefaultMaterialExtension::SetGradientRotation(float InGradientRotation)
```

AST · строки 117–126

```
119 Если (FMath::IsNearlyEqual(GradientRotation, InGradientRotation))
121   Завершает вызов без значения
124 Записывает в GradientRotation значение InGradientRotation
125 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910518"></a>

## UText3DDefaultMaterialExtension::SetTextureAsset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 128 · function

```
void UText3DDefaultMaterialExtension::SetTextureAsset(UTexture2D * InTextureAsset)
```

AST · строки 128–137

```
130 Если (TextureAsset == InTextureAsset)
132   Завершает вызов без значения
135 Записывает в TextureAsset значение InTextureAsset
136 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910519"></a>

## UText3DDefaultMaterialExtension::SetTextureTiling

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 139 · function

```
void UText3DDefaultMaterialExtension::SetTextureTiling(const FVector2D & InTextureTiling)
```

AST · строки 139–148

```
141 Если (TextureTiling.Equals(InTextureTiling))
143   Завершает вызов без значения
146 Записывает в TextureTiling значение InTextureTiling
147 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910520"></a>

## UText3DDefaultMaterialExtension::SetBlendMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 150 · function

```
void UText3DDefaultMaterialExtension::SetBlendMode(EText3DMaterialBlendMode InBlendMode)
```

AST · строки 150–159

```
152 Если (BlendMode == InBlendMode)
154   Завершает вызов без значения
157 Записывает в BlendMode значение InBlendMode
158 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910521"></a>

## UText3DDefaultMaterialExtension::SetIsUnlit

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 161 · function

```
void UText3DDefaultMaterialExtension::SetIsUnlit(bool bInIsUnlit)
```

AST · строки 161–170

```
163 Если (bIsUnlit == bInIsUnlit)
165   Завершает вызов без значения
168 Записывает в bIsUnlit значение bInIsUnlit
169 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910522"></a>

## UText3DDefaultMaterialExtension::SetOpacity

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 172 · function

```
void UText3DDefaultMaterialExtension::SetOpacity(float InOpacity)
```

AST · строки 172–181

```
174 Если (FMath::IsNearlyEqual(Opacity, InOpacity))
176   Завершает вызов без значения
179 Записывает в Opacity значение InOpacity
180 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910523"></a>

## UText3DDefaultMaterialExtension::SetUseMask

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 183 · function

```
void UText3DDefaultMaterialExtension::SetUseMask(bool bInUseMask)
```

AST · строки 183–192

```
185 Если (bUseMask == bInUseMask)
187   Завершает вызов без значения
190 Записывает в bUseMask значение bInUseMask
191 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910524"></a>

## UText3DDefaultMaterialExtension::SetMaskOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 194 · function

```
void UText3DDefaultMaterialExtension::SetMaskOffset(float InMaskOffset)
```

AST · строки 194–203

```
196 Если (FMath::IsNearlyEqual(MaskOffset, InMaskOffset))
198   Завершает вызов без значения
201 Записывает в MaskOffset значение InMaskOffset
202 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910525"></a>

## UText3DDefaultMaterialExtension::SetMaskSmoothness

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 205 · function

```
void UText3DDefaultMaterialExtension::SetMaskSmoothness(float InMaskSmoothness)
```

AST · строки 205–214

```
207 Если (FMath::IsNearlyEqual(MaskSmoothness, InMaskSmoothness))
209   Завершает вызов без значения
212 Записывает в MaskSmoothness значение InMaskSmoothness
213 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910526"></a>

## UText3DDefaultMaterialExtension::SetMaskRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 216 · function

```
void UText3DDefaultMaterialExtension::SetMaskRotation(float InMaskRotation)
```

AST · строки 216–225

```
218 Если (FMath::IsNearlyEqual(MaskRotation, InMaskRotation))
220   Завершает вызов без значения
223 Записывает в MaskRotation значение InMaskRotation
224 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910527"></a>

## UText3DDefaultMaterialExtension::SetUseSingleMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 227 · function

```
void UText3DDefaultMaterialExtension::SetUseSingleMaterial(bool bInUse)
```

AST · строки 227–236

```
229 Если (bUseSingleMaterial == bInUse)
231   Завершает вызов без значения
234 Записывает в bUseSingleMaterial значение bInUse
235 Вызывает OnCustomMaterialChanged()
```

<a id="sym-910528"></a>

## UText3DDefaultMaterialExtension::SetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 238 · function

```
void UText3DDefaultMaterialExtension::SetFrontMaterial(UMaterialInterface * InMaterial)
```

AST · строки 238–247

```
240 Если (FrontMaterial == InMaterial)
242   Завершает вызов без значения
245 Записывает в FrontMaterial значение InMaterial
246 Вызывает OnCustomMaterialChanged()
```

<a id="sym-910529"></a>

## UText3DDefaultMaterialExtension::SetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 249 · function

```
void UText3DDefaultMaterialExtension::SetBevelMaterial(UMaterialInterface * InMaterial)
```

AST · строки 249–258

```
251 Если (BevelMaterial == InMaterial)
253   Завершает вызов без значения
256 Записывает в BevelMaterial значение InMaterial
257 Вызывает OnCustomMaterialChanged()
```

<a id="sym-910530"></a>

## UText3DDefaultMaterialExtension::SetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 260 · function

```
void UText3DDefaultMaterialExtension::SetExtrudeMaterial(UMaterialInterface * InMaterial)
```

AST · строки 260–269

```
262 Если (ExtrudeMaterial == InMaterial)
264   Завершает вызов без значения
267 Записывает в ExtrudeMaterial значение InMaterial
268 Вызывает OnCustomMaterialChanged()
```

<a id="sym-910531"></a>

## UText3DDefaultMaterialExtension::SetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 271 · function

```
void UText3DDefaultMaterialExtension::SetBackMaterial(UMaterialInterface * InMaterial)
```

AST · строки 271–280

```
273 Если (BackMaterial == InMaterial)
275   Завершает вызов без значения
278 Записывает в BackMaterial значение InMaterial
279 Вызывает OnCustomMaterialChanged()
```

<a id="sym-910532"></a>

## UText3DDefaultMaterialExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 282 · function

```
EText3DExtensionResult UText3DDefaultMaterialExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST с фрагментами · строки 282–413

```
284 Если (InParameters.CurrentFlag != EText3DRendererFlags::Material)
286   Возвращает EText3DExtensionResult::Active
289 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
291 Если (Style != EText3DMaterialStyle::Custom && Style != EText3DMaterialStyle::Invalid)
293   Объявляет — UMaterialInstanceDynamic* DynFrontMaterial = FindOrAdd(EText3DGroupType::Front);
294   Объявляет — UMaterialInstanceDynamic* DynBackMaterial = FindOrAdd(EText3DGroupType::Back);
295   Объявляет — UMaterialInstanceDynamic* DynExtrudeMaterial = FindOrAdd(EText3DGroupType::Extrude);
296   Объявляет — UMaterialInstanceDynamic* DynBevelMaterial = FindOrAdd(EText3DGroupType::Bevel);
298   Если (!DynFrontMaterial || !DynBackMaterial || !DynExtrudeMaterial || !DynBevelMaterial)
300     Вызывает UE_LOGF(LogText3D, Error, "Failed to retrieve dynamic material in Text3D material extension")
301     Возвращает EText3DExtensionResult::Failed
304   Объявляет — TArray<UMaterialInstanceDynamic*> Materials { DynFrontMaterial, DynBackMaterial, DynExtrudeMaterial, DynBevelMaterial };
312   Выбор ветви — switch (Style)
314     Ветка default
315     Ветка EText3DMaterialStyle::Solid
316       Вызывает DynFrontMaterial->SetVectorParameterValue(UText3DProjectSettings::FMaterialParameters::SolidColor, FrontColor)
317       Вызывает DynBackMaterial->SetVectorParameterValue(UText3DProjectSettings::FMaterialParameters::SolidColor, BackColor)
318       Вызывает DynExtrudeMaterial->SetVectorParameterValue(UText3DProjectSettings::FMaterialParameters::SolidColor, ExtrudeColor)
319       Вызывает DynBevelMaterial->SetVectorParameterValue(UText3DProjectSettings::FMaterialParameters::SolidColor, BevelColor)
320       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::Mode, 0)
321       Выходит из ближайшего цикла или switch — break;
322     Ветка EText3DMaterialStyle::Gradient
323       Вызывает SetVectorParameter(Materials, UText3DProjectSettings::FMaterialParameters::GradientColorA, GradientColorA)
324       Вызывает SetVectorParameter(Materials, UText3DProjectSettings::FMaterialParameters::GradientColorB, GradientColorB)
325       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::GradientOffset, GradientOffset)
326       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::GradientSmoothness, GradientSmoothness)
327       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::GradientRotation, GradientRotation)
328       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::Mode, 1)
329       Выходит из ближайшего цикла или switch — break;
330     Ветка EText3DMaterialStyle::Texture
331       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::TexturedUTiling, TextureTiling.X)
332       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::TexturedVTiling, TextureTiling.Y)
333       Вызывает SetTextureParameter(Materials, UText3DProjectSettings::FMaterialParameters::MainTexture, TextureAsset)
334       Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::Mode, 2)
335       Выходит из ближайшего цикла или switch — break;
338   Если (BlendMode == EText3DMaterialBlendMode::Translucent || Style == EText3DMaterialStyle::Gradient)
340     Если (EnumHasAnyFlags(InParameters.UpdateFlags, EText3DRendererFlags::Geometry) || EnumHasAnyFlags(InParameters.UpdateFlags, EText3DRendererFlags::Layout))
344       Объявляет — FBox TextBounds = Text3DComponent->GetBounds();
345       Объявляет — const FTransform ComponentTransform = Text3DComponent->GetComponentTransform();
346       Записывает в TextBounds значение TextBounds.TransformBy(ComponentTransform.Inverse())
348       Объявляет — FTransform RatioTransform;
349       Вызывает RatioTransform.SetScale3D(FVector(64.f / FMath::Max(Text3DComponent->GetFontSize(), 0.1f)))
350       Записывает в LocalTextBounds значение TextBounds.TransformBy(RatioTransform)
353     Вызывает SetVectorParameter(Materials, UText3DProjectSettings::FMaterialParameters::BoundsOrigin, LocalTextBounds.Min)
354     Вызывает SetVectorParameter(Materials, UText3DProjectSettings::FMaterialParameters::BoundsSize, LocalTextBounds.GetSize())
357   Если (BlendMode == EText3DMaterialBlendMode::Translucent)
359     Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::Opacity, Opacity)
360     Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::MaskEnabled, bUseMask ? 1 : 0)
361     Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::MaskOffset, MaskOffset)
362     Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::MaskRotation, MaskRotation)
363     Вызывает SetScalarParameter(Materials, UText3DProjectSettings::FMaterialParameters::MaskSmoothness, MaskSmoothness)
366   Записывает в FrontMaterial значение DynFrontMaterial
367   Записывает в BackMaterial значение DynBackMaterial
368   Записывает в ExtrudeMaterial значение DynExtrudeMaterial
369   Записывает в BevelMaterial значение DynBevelMaterial
372 Если (!MaterialOverrides.IsEmpty())
374   Объявляет — const UText3DStyleExtensionBase* StyleExtension = Text3DComponent->GetStyleExtension();
376   Если (!StyleExtension)
378     Вызывает UE_LOGF(LogText3D, Warning, "Invalid style extension retrieved in material extension, cannot proceed.")
379     Возвращает EText3DExtensionResult::Failed
382   Перебор — for (FText3DMaterialOverride& MaterialOverride : MaterialOverrides)
384     Если (const UText3DStyleBase* StyleRule = StyleExtension->GetStyle(MaterialOverride.Tag))
386       Объявляет — UMaterialInterface* Material = FrontMaterial;
388       Если (StyleRule->GetOverrideFrontColor())
390         Если (UMaterialInstanceDynamic* DynamicMaterial = FindOrAdd(EText3DGroupType::Front, MaterialOverride.Tag))
392           Объявляет — const FLinearColor SolidColor = StyleRule->GetFrontColor();
393           Ветка препроцессора — #if WITH_EDITOR
395             Вызывает DynamicMaterial->ClearParameterValues()
397           Вызывает DynamicMaterial->SetVectorParameterValue(UText3DProjectSettings::FMaterialParameters::SolidColor, SolidColor)
398           Вызывает DynamicMaterial->SetScalarParameterValue(UText3DProjectSettings::FMaterialParameters::Mode, 0)
399           Вызывает DynamicMaterial->SetScalarParameterValue(UText3DProjectSettings::FMaterialParameters::Opacity, Opacity)
400           Записывает в Material значение DynamicMaterial
404       Записывает в MaterialOverride.Materials[static_cast<int32>(EText3DGroupType::Front)] значение Material
405       Записывает в MaterialOverride.Materials[static_cast<int32>(EText3DGroupType::Bevel)] значение BevelMaterial
406       Записывает в MaterialOverride.Materials[static_cast<int32>(EText3DGroupType::Extrude)] значение ExtrudeMaterial
407       Записывает в MaterialOverride.Materials[static_cast<int32>(EText3DGroupType::Back)] значение BackMaterial
412 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-910533"></a>

## UText3DDefaultMaterialExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 415 · function

```
EText3DExtensionResult UText3DDefaultMaterialExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 415–418

```
417 Возвращает EText3DExtensionResult::Active
```

<a id="sym-910534"></a>

## UText3DDefaultMaterialExtension::SetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 420 · function

```
void UText3DDefaultMaterialExtension::SetMaterial(const UE::Text3D::Material::FMaterialParameters & InParameters,UMaterialInterface * InMaterial)
```

AST · строки 420–460

```
422 Если (!InParameters.Tag.IsNone())
424   Объявляет — FText3DMaterialOverride* MaterialOverride = MaterialOverrides.FindByPredicate([&InParameters](const FText3DMaterialOverride& InMaterialOverride) { return InMaterialOverride.Tag.IsEqual(InParameters.Tag); });
429   Если (MaterialOverride)
431     Объявляет — const int32 Index = static_cast<int32>(InParameters.Group);
433     Если (MaterialOverride->Materials[Index] != InMaterial)
435       Записывает в MaterialOverride->Materials[Index] значение InMaterial
436       Вызывает OnMaterialOptionsChanged()
439     Завершает вызов без значения
443 Выбор ветви — switch (InParameters.Group)
445   Ветка EText3DGroupType::Front
446     Вызывает SetFrontMaterial(InMaterial)
447     Выходит из ближайшего цикла или switch — break;
448   Ветка EText3DGroupType::Bevel
449     Вызывает SetBevelMaterial(InMaterial)
450     Выходит из ближайшего цикла или switch — break;
451   Ветка EText3DGroupType::Extrude
452     Вызывает SetExtrudeMaterial(InMaterial)
453     Выходит из ближайшего цикла или switch — break;
454   Ветка EText3DGroupType::Back
455     Вызывает SetBackMaterial(InMaterial)
456     Выходит из ближайшего цикла или switch — break;
457   Ветка default
458     Завершает вызов без значения
```

<a id="sym-910535"></a>

## UText3DDefaultMaterialExtension::SetMaterial::__anon3b66da900102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 425 · function

```
UText3DDefaultMaterialExtension::SetMaterial::__anon3b66da900102(const FText3DMaterialOverride& InMaterialOverride)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [&InParameters]
426 Возвращает InMaterialOverride.Tag.IsEqual(InParameters.Tag)
```

<a id="sym-910536"></a>

## UText3DDefaultMaterialExtension::GetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 462 · function

```
UMaterialInterface * UText3DDefaultMaterialExtension::GetMaterial(const UE::Text3D::Material::FMaterialParameters & InParameters) const
```

AST · строки 462–491

```
464 Если (!InParameters.Tag.IsNone())
466   Объявляет — const FText3DMaterialOverride* MaterialOverride = MaterialOverrides.FindByPredicate([&InParameters](const FText3DMaterialOverride& InMaterialOverride) { return InMaterialOverride.Tag.IsEqual(InParameters.Tag); });
471   Объявляет — const int32 MaterialIndex = static_cast<int32>(InParameters.Group);
472   Если (MaterialOverride && MaterialOverride->Materials.IsValidIndex(MaterialIndex))
474     Возвращает MaterialOverride->Materials[MaterialIndex]
478 Выбор ветви — switch (InParameters.Group)
480   Ветка EText3DGroupType::Front
481     Возвращает FrontMaterial
482   Ветка EText3DGroupType::Bevel
483     Возвращает BevelMaterial
484   Ветка EText3DGroupType::Extrude
485     Возвращает ExtrudeMaterial
486   Ветка EText3DGroupType::Back
487     Возвращает BackMaterial
488   Ветка default
489     Возвращает nullptr
```

<a id="sym-910537"></a>

## UText3DDefaultMaterialExtension::GetMaterial::__anon3b66da900202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 467 · function

```
UText3DDefaultMaterialExtension::GetMaterial::__anon3b66da900202(const FText3DMaterialOverride& InMaterialOverride)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — [&InParameters]
468 Возвращает InMaterialOverride.Tag.IsEqual(InParameters.Tag)
```

<a id="sym-910538"></a>

## UText3DDefaultMaterialExtension::GetMaterialCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 493 · function

```
int32 UText3DDefaultMaterialExtension::GetMaterialCount() const
```

AST · строки 493–496

```
495 Возвращает static_cast<int32>(EText3DGroupType::TypeCount) * (MaterialOverrides.Num() + 1)
```

<a id="sym-910539"></a>

## UText3DDefaultMaterialExtension::GetMaterialNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 498 · function

```
void UText3DDefaultMaterialExtension::GetMaterialNames(TArray<FName> & OutNames) const
```

AST · строки 498–508

```
500 Вызывает OutNames.Reset(GetMaterialCount())
503 Вызывает OutNames.Add(NAME_None)
504 Вызывает Algo::Transform(MaterialOverrides, OutNames, [](const FText3DMaterialOverride& InMaterialOverride) { return InMaterialOverride.Tag; })
```

<a id="sym-910540"></a>

## UText3DDefaultMaterialExtension::GetMaterialNames::__anon3b66da900302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 505 · function

```
UText3DDefaultMaterialExtension::GetMaterialNames::__anon3b66da900302(const FText3DMaterialOverride& InMaterialOverride)
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — []
506 Возвращает InMaterialOverride.Tag
```

<a id="sym-910541"></a>

## UText3DDefaultMaterialExtension::FindOrAdd

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 510 · function

```
UMaterialInstanceDynamic * UText3DDefaultMaterialExtension::FindOrAdd(EText3DGroupType InGroup,FName InTag)
```

AST · строки 510–556

```
512 Объявляет — using namespace UE::Text3D::Material;
514 Объявляет — const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get();
515 Вызывает check(!!Text3DSettings)
517 Объявляет — const FText3DMaterialKey MaterialKey(BlendMode, bIsUnlit);
518 Объявляет — UMaterial* ParentMaterial = Text3DSettings->GetBaseMaterial(MaterialKey);
520 Если (Style != EText3DMaterialStyle::Solid)
522   Объявляет — FMaterialParameters Parameters;
523   Записывает в Parameters.Group значение InGroup
524   Записывает в Parameters.Tag значение InTag
525   Если (UMaterialInstanceDynamic* DynMat = Cast<UMaterialInstanceDynamic>(GetMaterial(Parameters)))
527     Если (DynMat->GetBaseMaterial() == ParentMaterial)
529       Возвращает DynMat
534 Если (Style == EText3DMaterialStyle::Custom || Style == EText3DMaterialStyle::Invalid)
536   Возвращает nullptr
539 Объявляет — FText3DMaterialGroupKey GroupKey(MaterialKey, InGroup, InTag);
540 Если (const TObjectPtr<UMaterialInstanceDynamic>* Material = GroupDynamicMaterials.Find(GroupKey))
542   Если (*Material)
544     Возвращает *Material
548 Объявляет — UMaterialInstanceDynamic* DynamicMaterial = UMaterialInstanceDynamic::Create(ParentMaterial, this);
549 Если (DynamicMaterial)
551   Вызывает DynamicMaterial->SetFlags(RF_Transient | RF_Public)
552   Вызывает GroupDynamicMaterials.Emplace(GroupKey, DynamicMaterial)
555 Возвращает DynamicMaterial
```

<a id="sym-910542"></a>

## UText3DDefaultMaterialExtension::Find

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 558 · function

```
UMaterialInstanceDynamic * UText3DDefaultMaterialExtension::Find(EText3DGroupType InGroup,FName InTag) const
```

AST · строки 558–564

```
560 Объявляет — const FText3DMaterialKey MaterialKey(BlendMode, bIsUnlit);
561 Объявляет — const FText3DMaterialGroupKey GroupKey(MaterialKey, InGroup, InTag);
562 Объявляет — const TObjectPtr<UMaterialInstanceDynamic>* Material = GroupDynamicMaterials.Find(GroupKey);
563 Возвращает Material ? *Material : nullptr
```

<a id="sym-910543"></a>

## UText3DDefaultMaterialExtension::SetVectorParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 566 · function

```
void UText3DDefaultMaterialExtension::SetVectorParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,FVector InValue)
```

AST · строки 566–572

```
568 Перебор — for (UMaterialInstanceDynamic* Material : InMaterials)
570   Вызывает Material->SetVectorParameterValue(InKey, InValue)
```

<a id="sym-910544"></a>

## UText3DDefaultMaterialExtension::SetVectorParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 574 · function

```
void UText3DDefaultMaterialExtension::SetVectorParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,FLinearColor InValue)
```

AST · строки 574–580

```
576 Перебор — for (UMaterialInstanceDynamic* Material : InMaterials)
578   Вызывает Material->SetVectorParameterValue(InKey, InValue)
```

<a id="sym-910545"></a>

## UText3DDefaultMaterialExtension::SetScalarParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 582 · function

```
void UText3DDefaultMaterialExtension::SetScalarParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,float InValue)
```

AST · строки 582–588

```
584 Перебор — for (UMaterialInstanceDynamic* Material : InMaterials)
586   Вызывает Material->SetScalarParameterValue(InKey, InValue)
```

<a id="sym-910546"></a>

## UText3DDefaultMaterialExtension::SetTextureParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 590 · function

```
void UText3DDefaultMaterialExtension::SetTextureParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,UTexture * InValue)
```

AST · строки 590–596

```
592 Перебор — for (UMaterialInstanceDynamic* Material : InMaterials)
594   Вызывает Material->SetTextureParameterValue(InKey, InValue)
```

<a id="sym-910547"></a>

## UText3DDefaultMaterialExtension::OnMaterialOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 598 · function

```
void UText3DDefaultMaterialExtension::OnMaterialOptionsChanged()
```

Передаёт управление RequestUpdate с аргументами EText3DRendererFlags::Material. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает RequestUpdate(EText3DRendererFlags::Material)
```

<a id="sym-910548"></a>

## UText3DDefaultMaterialExtension::OnCustomMaterialChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 603 · function

```
void UText3DDefaultMaterialExtension::OnCustomMaterialChanged()
```

AST · строки 603–613

```
605 Если (bUseSingleMaterial && Style == EText3DMaterialStyle::Custom)
607   Записывает в BackMaterial значение FrontMaterial
608   Записывает в BevelMaterial значение FrontMaterial
609   Записывает в ExtrudeMaterial значение FrontMaterial
612 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910549"></a>

## UText3DDefaultMaterialExtension::ClearParameterValues

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 615 · function

```
void UText3DDefaultMaterialExtension::ClearParameterValues()
```

AST · строки 615–642

```
617 Объявляет — auto ClearParamValues = [](UMaterialInterface* InMaterial) { if (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(InMaterial)) { MID->ClearParameterValues(); } };
625 Вызывает ClearParamValues(FrontMaterial)
626 Вызывает ClearParamValues(BackMaterial)
627 Вызывает ClearParamValues(BevelMaterial)
628 Вызывает ClearParamValues(ExtrudeMaterial)
630 Перебор — for (const FText3DMaterialOverride& Override : MaterialOverrides)
632   Перебор — for (UMaterialInterface* Material : Override.Materials)
634     Вызывает ClearParamValues(Material)
638 Перебор — for (const TPair<FText3DMaterialGroupKey, TObjectPtr<UMaterialInstanceDynamic>>& Pair : GroupDynamicMaterials)
640   Вызывает ClearParamValues(Pair.Value)
```

<a id="sym-910550"></a>

## UText3DDefaultMaterialExtension::ClearParameterValues::__anon3b66da900402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 618 · function

```
UText3DDefaultMaterialExtension::ClearParameterValues::__anon3b66da900402(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 618–623

```
617 Захват лямбды — []
619 Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(InMaterial))
621   Вызывает MID->ClearParameterValues()
```

<a id="sym-910551"></a>

## UText3DDefaultMaterialExtension::RegisterMaterialOverride

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 644 · function

```
void UText3DDefaultMaterialExtension::RegisterMaterialOverride(FName InTag)
```

AST · строки 644–657

```
646 Если (!InTag.IsNone())
648   Объявляет — FText3DMaterialOverride MaterialOverride { .Tag = InTag };
653   Вызывает MaterialOverride.Materials.SetNum(static_cast<int32>(EText3DGroupType::TypeCount))
655   Вызывает MaterialOverrides.AddUnique(MaterialOverride)
```

<a id="sym-910552"></a>

## UText3DDefaultMaterialExtension::UnregisterMaterialOverride

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 659 · function

```
void UText3DDefaultMaterialExtension::UnregisterMaterialOverride(FName InTag)
```

AST · строки 659–668

```
661 Если (!InTag.IsNone())
663   Вызывает MaterialOverrides.RemoveAll([InTag](const FText3DMaterialOverride& InMaterialOverride) { return InMaterialOverride.Tag.IsEqual(InTag); })
```

<a id="sym-910553"></a>

## UText3DDefaultMaterialExtension::UnregisterMaterialOverride::__anon3b66da900502

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 664 · function

```
UText3DDefaultMaterialExtension::UnregisterMaterialOverride::__anon3b66da900502(const FText3DMaterialOverride& InMaterialOverride)
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [InTag]
665 Возвращает InMaterialOverride.Tag.IsEqual(InTag)
```

<a id="sym-910554"></a>

## UText3DDefaultMaterialExtension::ForEachMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 670 · function

```
void UText3DDefaultMaterialExtension::ForEachMaterial(TFunctionRef<bool (const UE::Text3D::Material::FMaterialParameters &,UMaterialInterface *)> InFunctor) const
```

AST · строки 670–699

```
673 Объявляет — using namespace UE::Text3D::Material;
675 Объявляет — FMaterialParameters Params;
676 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EText3DGroupType::TypeCount); Index++)
678   Объявляет — const EText3DGroupType GroupType = static_cast<EText3DGroupType>(Index);
679   Записывает в Params.Group значение GroupType
680   Если (!InFunctor(Params, GetMaterial(Params)))
682     Завершает вызов без значения
687 Перебор — for (const FText3DMaterialOverride& MaterialOverride : MaterialOverrides)
689   Записывает в Params.Tag значение MaterialOverride.Tag
690   Перебор — for (TConstEnumerateRef<TObjectPtr<UMaterialInterface>> Material : EnumerateRange(MaterialOverride.Materials))
692     Записывает в Params.Group значение static_cast<EText3DGroupType>(Material.GetIndex())
693     Если (!InFunctor(Params, *Material))
695       Завершает вызов без значения
```

<a id="sym-910555"></a>

## UText3DDefaultMaterialExtension::GetGradientDirection

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 701 · function

```
FVector UText3DDefaultMaterialExtension::GetGradientDirection() const
```

AST · строки 701–720

```
703 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
704 Объявляет — FVector GradientDir = Text3DComponent->GetUpVector().RotateAngleAxis(-GradientRotation * 360, Text3DComponent->GetForwardVector());
710 Объявляет — FVector Origin;
711 Объявляет — FVector Extent;
712 Вызывает Text3DComponent->GetBounds(Origin, Extent)
714 Объявляет — const FVector GradientDirFixer = FVector(1.0f, Extent.Z, Extent.Y);
715 Обновляет GradientDir операцией *= с GradientDirFixer
717 Вызывает GradientDir.Normalize()
719 Возвращает GradientDir
```

<a id="sym-910556"></a>

## UText3DDefaultMaterialExtension::PreCacheMaterials

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 722 · function

```
void UText3DDefaultMaterialExtension::PreCacheMaterials()
```

AST · строки 722–743

```
724 Если (UMaterialInstanceDynamic* NewFrontMaterial = FindOrAdd(EText3DGroupType::Front))
726   Записывает в FrontMaterial значение NewFrontMaterial
729 Если (UMaterialInstanceDynamic* NewBackMaterial = FindOrAdd(EText3DGroupType::Back))
731   Записывает в BackMaterial значение NewBackMaterial
734 Если (UMaterialInstanceDynamic* NewExtrudeMaterial = FindOrAdd(EText3DGroupType::Extrude))
736   Записывает в ExtrudeMaterial значение NewExtrudeMaterial
739 Если (UMaterialInstanceDynamic* NewBevelMaterial = FindOrAdd(EText3DGroupType::Bevel))
741   Записывает в BevelMaterial значение NewBevelMaterial
```

<a id="sym-910557"></a>

## UText3DDefaultMaterialExtension::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 745 · function

```
void UText3DDefaultMaterialExtension::PostLoad()
```

AST · строки 745–750

```
747 Вызывает Super::PostLoad()
749 Вызывает PreCacheMaterials()
```

<a id="sym-910558"></a>

## UText3DDefaultMaterialExtension::PostInitProperties

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 752 · function

```
void UText3DDefaultMaterialExtension::PostInitProperties()
```

AST · строки 752–762

```
754 Вызывает Super::PostInitProperties()
756 Вызывает GroupDynamicMaterials.Empty()
757 Если (!IsInAsyncLoadingThread())
760   Вызывает PreCacheMaterials()
```

<a id="sym-910559"></a>

## UText3DDefaultMaterialExtension::PostDuplicate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 764 · function

```
void UText3DDefaultMaterialExtension::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 764–773

```
766 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
768 Если (bInDuplicateForPIE)
771   Вызывает ClearParameterValues()
```

<a id="sym-910560"></a>

## UText3DDefaultMaterialExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 776 · function

```
void UText3DDefaultMaterialExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 776–822

```
778 Вызывает Super::PostEditChangeProperty(InEvent)
780 Объявляет — static const TSet<FName> PropertyNames = { GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, FrontColor), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, BackColor), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, ExtrudeColor), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, BevelColor), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, GradientColorA), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, GradientColorB), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, GradientSmoothness), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, GradientOffset), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, GradientRotation), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, TextureAsset), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, TextureTiling), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, BlendMode), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, bIsUnlit), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, Opacity), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, bUseMask), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, MaskOffset), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, MaskSmoothness), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, MaskRotation), };
802 Объявляет — static const TSet<FName> CustomPropertyNames = { GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, Style), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, bUseSingleMaterial), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, FrontMaterial), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, BevelMaterial), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, ExtrudeMaterial), GET_MEMBER_NAME_CHECKED(UText3DDefaultMaterialExtension, BackMaterial), };
812 Объявляет — const FName MemberPropertyName = InEvent.GetMemberPropertyName();
814 Если (CustomPropertyNames.Contains(MemberPropertyName))
816   Вызывает OnCustomMaterialChanged()
818 Иначе
818   Если (PropertyNames.Contains(MemberPropertyName))
820     Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910561"></a>

## UText3DDefaultMaterialExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultMaterialExtension.cpp, строка 824 · function

```
void UText3DDefaultMaterialExtension::PostEditUndo()
```

AST · строки 824–828

```
826 Вызывает Super::PostEditUndo()
827 Вызывает OnMaterialOptionsChanged()
```

<a id="sym-910562"></a>

## UText3DDefaultRenderingExtension::SetCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 5 · function

```
void UText3DDefaultRenderingExtension::SetCastShadow(bool bInCastShadow)
```

AST · строки 5–14

```
7 Если (bCastShadow == bInCastShadow)
9   Завершает вызов без значения
12 Записывает в bCastShadow значение bInCastShadow
13 Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910563"></a>

## UText3DDefaultRenderingExtension::SetCastHiddenShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 16 · function

```
void UText3DDefaultRenderingExtension::SetCastHiddenShadow(bool bInCastShadow)
```

AST · строки 16–25

```
18 Если (bCastHiddenShadow == bInCastShadow)
20   Завершает вызов без значения
23 Записывает в bCastHiddenShadow значение bInCastShadow
24 Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910564"></a>

## UText3DDefaultRenderingExtension::SetAffectDynamicIndirectLighting

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 27 · function

```
void UText3DDefaultRenderingExtension::SetAffectDynamicIndirectLighting(bool bInValue)
```

AST · строки 27–36

```
29 Если (bAffectDynamicIndirectLighting == bInValue)
31   Завершает вызов без значения
34 Записывает в bAffectDynamicIndirectLighting значение bInValue
35 Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910565"></a>

## UText3DDefaultRenderingExtension::SetAffectIndirectLightingWhileHidden

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 38 · function

```
void UText3DDefaultRenderingExtension::SetAffectIndirectLightingWhileHidden(bool bInValue)
```

AST · строки 38–47

```
40 Если (bAffectIndirectLightingWhileHidden == bInValue)
42   Завершает вызов без значения
45 Записывает в bAffectIndirectLightingWhileHidden значение bInValue
46 Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910566"></a>

## UText3DDefaultRenderingExtension::SetHoldout

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 49 · function

```
void UText3DDefaultRenderingExtension::SetHoldout(bool bInHoldout)
```

AST · строки 49–58

```
51 Если (bHoldout == bInHoldout)
53   Завершает вызов без значения
56 Записывает в bHoldout значение bInHoldout
57 Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910567"></a>

## UText3DDefaultRenderingExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 61 · function

```
void UText3DDefaultRenderingExtension::PostEditUndo()
```

AST · строки 61–65

```
63 Вызывает Super::PostEditUndo()
64 Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910568"></a>

## UText3DDefaultRenderingExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 67 · function

```
void UText3DDefaultRenderingExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 67–84

```
69 Вызывает Super::PostEditChangeProperty(InEvent)
71 Объявляет — static const TSet<FName> PropertyNames = { GET_MEMBER_NAME_CHECKED(UText3DDefaultRenderingExtension, bCastShadow), GET_MEMBER_NAME_CHECKED(UText3DDefaultRenderingExtension, bCastHiddenShadow), GET_MEMBER_NAME_CHECKED(UText3DDefaultRenderingExtension, bAffectDynamicIndirectLighting), GET_MEMBER_NAME_CHECKED(UText3DDefaultRenderingExtension, bAffectIndirectLightingWhileHidden), GET_MEMBER_NAME_CHECKED(UText3DDefaultRenderingExtension, bHoldout) };
80 Если (PropertyNames.Contains(InEvent.GetMemberPropertyName()))
82   Вызывает OnRenderingOptionsChanged()
```

<a id="sym-910569"></a>

## UText3DDefaultRenderingExtension::GetTextCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 87 · function

```
bool UText3DDefaultRenderingExtension::GetTextCastShadow() const
```

Возвращает результат GetCastShadow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetCastShadow()
```

<a id="sym-910570"></a>

## UText3DDefaultRenderingExtension::GetTextCastHiddenShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 92 · function

```
bool UText3DDefaultRenderingExtension::GetTextCastHiddenShadow() const
```

Возвращает результат GetCastHiddenShadow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает GetCastHiddenShadow()
```

<a id="sym-910571"></a>

## UText3DDefaultRenderingExtension::GetTextAffectDynamicIndirectLighting

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 97 · function

```
bool UText3DDefaultRenderingExtension::GetTextAffectDynamicIndirectLighting() const
```

Возвращает результат GetAffectDynamicIndirectLighting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает GetAffectDynamicIndirectLighting()
```

<a id="sym-910572"></a>

## UText3DDefaultRenderingExtension::GetTextAffectIndirectLightingWhileHidden

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 102 · function

```
bool UText3DDefaultRenderingExtension::GetTextAffectIndirectLightingWhileHidden() const
```

Возвращает результат GetAffectIndirectLightingWhileHidden без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает GetAffectIndirectLightingWhileHidden()
```

<a id="sym-910573"></a>

## UText3DDefaultRenderingExtension::GetTextHoldout

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 107 · function

```
bool UText3DDefaultRenderingExtension::GetTextHoldout() const
```

Возвращает результат GetHoldout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetHoldout()
```

<a id="sym-910574"></a>

## UText3DDefaultRenderingExtension::OnRenderingOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultRenderingExtension.cpp, строка 112 · function

```
void UText3DDefaultRenderingExtension::OnRenderingOptionsChanged()
```

Передаёт управление RequestUpdate с аргументами EText3DRendererFlags::Visibility. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает RequestUpdate(EText3DRendererFlags::Visibility)
```

<a id="sym-910575"></a>

## UText3DDefaultStyleExtension::UText3DDefaultStyleExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 14 · function

```
UText3DDefaultStyleExtension::UText3DDefaultStyleExtension()
```

AST · строки 14–22

```
16 Если (const UText3DProjectSettings* TextSettings = UText3DProjectSettings::Get())
18   Записывает в StyleSet значение TextSettings->GetDefaultStyleSet()
21 Вызывает UText3DStyleSet::OnStyleSetUpdated().AddUObject(this, &UText3DDefaultStyleExtension::OnStyleSetUpdated)
```

<a id="sym-910576"></a>

## UText3DDefaultStyleExtension::SetStyleSet

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 24 · function

```
void UText3DDefaultStyleExtension::SetStyleSet(UText3DStyleSet * InStyleSet)
```

AST · строки 24–33

```
26 Если (StyleSet == InStyleSet)
28   Завершает вызов без значения
31 Записывает в StyleSet значение InStyleSet
32 Вызывает OnStyleSetChanged()
```

<a id="sym-910577"></a>

## UText3DDefaultStyleExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 36 · function

```
void UText3DDefaultStyleExtension::PostEditUndo()
```

AST · строки 36–40

```
38 Вызывает Super::PostEditUndo()
39 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-910578"></a>

## UText3DDefaultStyleExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 42 · function

```
void UText3DDefaultStyleExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 42–60

```
44 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
46 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
48 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UText3DDefaultStyleExtension, Styles))
50   Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear || InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
53     Вызывает RequestUpdate(EText3DRendererFlags::All)
56 Иначе
56   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UText3DDefaultStyleExtension, StyleSet))
58     Вызывает OnStyleSetChanged()
```

<a id="sym-910579"></a>

## UText3DDefaultStyleExtension::GetDefaultStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 63 · function

```
TSharedPtr<FTextBlockStyle> UText3DDefaultStyleExtension::GetDefaultStyle() const
```

AST · строки 63–66

```
65 Возвращает DefaultFontStyle
```

<a id="sym-910580"></a>

## UText3DDefaultStyleExtension::GetCustomStyles

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 68 · function

```
TSharedPtr<FSlateStyleSet> UText3DDefaultStyleExtension::GetCustomStyles() const
```

AST · строки 68–71

```
70 Возвращает TextStyleSet
```

<a id="sym-910581"></a>

## UText3DDefaultStyleExtension::GetStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 73 · function

```
UText3DStyleBase * UText3DDefaultStyleExtension::GetStyle(FName InStyleName) const
```

AST · строки 73–95

```
75 Объявляет — auto FindStyleFunctor = [InStyleName](UText3DStyleBase* InStyle)->bool { return InStyle && InStyle->GetStyleName() == InStyleName; };
81 Если (const TObjectPtr<UText3DStyleBase>* FormatStyle = Styles.FindByPredicate(FindStyleFunctor))
83   Возвращает *FormatStyle
86 Если (StyleSet)
88   Если (const TObjectPtr<UText3DStyleBase>* FormatStyle = StyleSet->GetStyles().FindByPredicate(FindStyleFunctor))
90     Возвращает *FormatStyle
94 Возвращает nullptr
```

<a id="sym-910582"></a>

## UText3DDefaultStyleExtension::GetStyle::__anon844afe120102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 76 · function

```
bool UText3DDefaultStyleExtension::GetStyle::__anon844afe120102(UText3DStyleBase* InStyle)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [InStyleName]
77 Возвращает InStyle && InStyle->GetStyleName() == InStyleName
```

<a id="sym-910583"></a>

## UText3DDefaultStyleExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 97 · function

```
void UText3DDefaultStyleExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

AST · строки 97–171

```
99 Вызывает Super::PrepareBuild(InUpdateFlags)
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DDefaultStyleExtension::PrepareRebuild)
103 Если (!DefaultFontStyle.IsValid() || !TextStyleSet.IsValid() || EnumHasAnyFlags(InUpdateFlags, EText3DRendererFlags::Geometry))
107   Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
108   Объявляет — const UFont* Font = Text3DComponent->GetFont();
109   Объявляет — UText3DMaterialExtensionBase* MaterialExtension = Text3DComponent->GetMaterialExtension();
111   Если (!DefaultFontStyle.IsValid())
113     Записывает в DefaultFontStyle значение MakeShared<FTextBlockStyle>()
116   Объявляет — FSlateFontInfo FontInfo(Font, Text3DComponent->GetFontSize());
117   Записывает в FontInfo.CompositeFont значение Font && Font->GetCompositeFont() ? MakeShared<FCompositeFont>(*Font->GetCompositeFont()) : FStyleDefaults::GetFontInfo().CompositeFont
118   Записывает в FontInfo.TypefaceFontName значение Text3DComponent->GetTypeface()
119   Записывает в FontInfo.FontFallback значение EFontFallback::FF_NoFallback
120   Вызывает DefaultFontStyle->SetFont(FontInfo)
122   Записывает в TextStyleSet значение MakeShared<FSlateStyleSet>(TEXT("Text3DRichTextStyle"))
123   Вызывает TextStyleSet->Set(FName(TEXT("default")), *DefaultFontStyle)
125   Объявляет — TArray<FName> OutdatedMaterialNames;
126   Вызывает MaterialExtension->GetMaterialNames(OutdatedMaterialNames)
129   Если (StyleSet)
131     Перебор — for (const UText3DStyleBase* FormatStyle : StyleSet->GetStyles())
133       Если (FormatStyle)
135         Объявляет — const FName StyleName = FormatStyle->GetStyleName();
136         Если (!StyleName.IsNone())
138           Объявляет — FTextBlockStyle TextStyle = *DefaultFontStyle;
139           Вызывает FormatStyle->ConfigureStyle(TextStyle)
140           Вызывает TextStyleSet->Set(StyleName, TextStyle)
141           Вызывает MaterialExtension->RegisterMaterialOverride(StyleName)
142           Вызывает OutdatedMaterialNames.Remove(StyleName)
149   Перебор — for (const UText3DStyleBase* FormatStyle : Styles)
151     Если (FormatStyle)
153       Объявляет — const FName StyleName = FormatStyle->GetStyleName();
154       Если (!StyleName.IsNone())
156         Объявляет — FTextBlockStyle TextStyle = *DefaultFontStyle;
157         Вызывает FormatStyle->ConfigureStyle(TextStyle)
158         Вызывает TextStyleSet->Set(StyleName, TextStyle)
159         Вызывает MaterialExtension->RegisterMaterialOverride(StyleName)
160         Вызывает OutdatedMaterialNames.Remove(StyleName)
166   Перебор — for (const FName MaterialName : OutdatedMaterialNames)
168     Вызывает MaterialExtension->UnregisterMaterialOverride(MaterialName)
```

<a id="sym-910584"></a>

## UText3DDefaultStyleExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 173 · function

```
EText3DExtensionResult UText3DDefaultStyleExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 173–177

```
176 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-910585"></a>

## UText3DDefaultStyleExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 179 · function

```
EText3DExtensionResult UText3DDefaultStyleExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 179–182

```
181 Возвращает EText3DExtensionResult::Active
```

<a id="sym-910586"></a>

## UText3DDefaultStyleExtension::OnStyleSetUpdated

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 184 · function

```
void UText3DDefaultStyleExtension::OnStyleSetUpdated(UText3DStyleSet * InStyleSet)
```

AST · строки 184–190

```
186 Если (StyleSet == InStyleSet)
188   Вызывает OnStyleSetChanged()
```

<a id="sym-910587"></a>

## UText3DDefaultStyleExtension::OnStyleSetChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultStyleExtension.cpp, строка 192 · function

```
void UText3DDefaultStyleExtension::OnStyleSetChanged()
```

Передаёт управление RequestUpdate с аргументами EText3DRendererFlags::All. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-910588"></a>

## UText3DDefaultTokenExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultTokenExtension.cpp, строка 10 · function

```
void UText3DDefaultTokenExtension::PostEditUndo()
```

AST · строки 10–14

```
12 Вызывает Super::PostEditUndo()
13 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-910589"></a>

## UText3DDefaultTokenExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultTokenExtension.cpp, строка 16 · function

```
void UText3DDefaultTokenExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 16–31

```
18 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
20 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
22 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UText3DDefaultTokenExtension, Tokens))
24   Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear || InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove || InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayMove)
28     Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-910590"></a>

## UText3DDefaultTokenExtension::GetFormattedText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultTokenExtension.cpp, строка 34 · function

```
const FText & UText3DDefaultTokenExtension::GetFormattedText() const
```

Границы Ctags · строки 34–37

```
36 Возвращает FormattedText
```

<a id="sym-910591"></a>

## UText3DDefaultTokenExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultTokenExtension.cpp, строка 39 · function

```
void UText3DDefaultTokenExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

AST · строки 39–62

```
41 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DDefaultTokenExtension::PrepareRebuild)
43 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
44 Записывает в FormattedText значение Text3DComponent->GetText()
46 Объявляет — FFormatNamedArguments NamedArguments;
47 Вызывает NamedArguments.Reserve(Tokens.Num() * 2)
48 Перебор — for (UText3DTokenBase* Token : Tokens)
50   Если (Token)
52     Вызывает Token->CollectTokens(NamedArguments)
56 Объявляет — constexpr bool bRebuildText = false;
57 Объявляет — constexpr bool bRebuildAsSource = false;
58 Записывает в FormattedText значение FTextFormatter::Format(MoveTemp(FormattedText), MoveTemp(NamedArguments), bRebuildText, bRebuildAsSource)
61 Вызывает Text3DComponent->FormatText(FormattedText)
```

<a id="sym-910592"></a>

## UText3DDefaultTokenExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultTokenExtension.cpp, строка 64 · function

```
EText3DExtensionResult UText3DDefaultTokenExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 64–67

```
66 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-910593"></a>

## UText3DDefaultTokenExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DDefaultTokenExtension.cpp, строка 69 · function

```
EText3DExtensionResult UText3DDefaultTokenExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 69–72

```
71 Возвращает EText3DExtensionResult::Active
```

<a id="sym-910594"></a>

## UText3DEffectExtensionBase::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DEffectExtensionBase.cpp, строка 6 · function

```
EText3DExtensionResult UText3DEffectExtensionBase::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 6–25

```
8 Если (InParameters.CurrentFlag != EText3DRendererFlags::Layout)
10   Возвращает EText3DExtensionResult::Active
13 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
15 Объявляет — const uint16 CharacterCount = Text3DComponent->GetCharacterCount();
16 Цикл — for (uint16 Index = 0; Index < CharacterCount; Index++)
18   Если (GetTargetRange().IsInRange(Index))
20     Вызывает ApplyEffect(Index, CharacterCount)
24 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-910595"></a>

## UText3DEffectExtensionBase::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DEffectExtensionBase.cpp, строка 27 · function

```
EText3DExtensionResult UText3DEffectExtensionBase::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 27–30

```
29 Возвращает EText3DExtensionResult::Active
```

<a id="sym-910596"></a>

## UText3DExtensionBase::RequestUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DExtensionBase.cpp, строка 7 · function

```
void UText3DExtensionBase::RequestUpdate(EText3DRendererFlags InFlags,bool bInImmediateUpdate) const
```

AST · строки 7–13

```
9 Если (UText3DComponent* Text3DComponent = GetText3DComponent())
11   Вызывает Text3DComponent->RequestUpdate(InFlags, bInImmediateUpdate)
```

<a id="sym-910597"></a>

## UText3DExtensionBase::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DExtensionBase.cpp, строка 15 · function

```
UText3DComponent * UText3DExtensionBase::GetText3DComponent() const
```

AST · строки 15–18

```
17 Возвращает GetTypedOuter<UText3DComponent>()
```

<a id="sym-910598"></a>

## UText3DLayoutTransformEffect::SetLocationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 9 · function

```
void UText3DLayoutTransformEffect::SetLocationEnabled(bool bEnabled)
```

AST · строки 9–16

```
11 Если (bLocationEnabled != bEnabled)
13   Записывает в bLocationEnabled значение bEnabled
14   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910599"></a>

## UText3DLayoutTransformEffect::SetLocationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 18 · function

```
void UText3DLayoutTransformEffect::SetLocationProgress(float Progress)
```

AST · строки 18–26

```
20 Записывает в Progress значение FMath::Clamp(Progress, 0.0f, 100.0f)
21 Если (!FMath::IsNearlyEqual(LocationProgress, Progress))
23   Записывает в LocationProgress значение Progress
24   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910600"></a>

## UText3DLayoutTransformEffect::SetLocationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 28 · function

```
void UText3DLayoutTransformEffect::SetLocationOrder(EText3DCharacterEffectOrder Order)
```

AST · строки 28–35

```
30 Если (LocationOrder != Order)
32   Записывает в LocationOrder значение Order
33   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910601"></a>

## UText3DLayoutTransformEffect::SetLocationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 37 · function

```
void UText3DLayoutTransformEffect::SetLocationBegin(const FVector & InBegin)
```

AST · строки 37–44

```
39 Если (!LocationBegin.Equals(InBegin))
41   Записывает в LocationBegin значение InBegin
42   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910602"></a>

## UText3DLayoutTransformEffect::SetLocationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 46 · function

```
void UText3DLayoutTransformEffect::SetLocationEnd(const FVector & InEnd)
```

AST · строки 46–53

```
48 Если (!LocationEnd.Equals(InEnd))
50   Записывает в LocationEnd значение InEnd
51   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910603"></a>

## UText3DLayoutTransformEffect::SetLocationEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 55 · function

```
void UText3DLayoutTransformEffect::SetLocationEaseCurve(UCurveFloat * InEaseCurve)
```

AST · строки 55–64

```
57 Если (LocationEaseCurve == InEaseCurve)
59   Завершает вызов без значения
62 Записывает в LocationEaseCurve значение InEaseCurve
63 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910604"></a>

## UText3DLayoutTransformEffect::SetLocationStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 66 · function

```
void UText3DLayoutTransformEffect::SetLocationStagger(bool bInStagger)
```

AST · строки 66–75

```
68 Если (bLocationStagger == bInStagger)
70   Завершает вызов без значения
73 Записывает в bLocationStagger значение bInStagger
74 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910605"></a>

## UText3DLayoutTransformEffect::SetScaleEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 77 · function

```
void UText3DLayoutTransformEffect::SetScaleEnabled(bool bEnabled)
```

AST · строки 77–84

```
79 Если (bScaleEnabled != bEnabled)
81   Записывает в bScaleEnabled значение bEnabled
82   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910606"></a>

## UText3DLayoutTransformEffect::SetScaleProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 86 · function

```
void UText3DLayoutTransformEffect::SetScaleProgress(float Progress)
```

AST · строки 86–94

```
88 Записывает в Progress значение FMath::Clamp(Progress, 0.0f, 100.0f)
89 Если (!FMath::IsNearlyEqual(ScaleProgress, Progress))
91   Записывает в ScaleProgress значение Progress
92   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910607"></a>

## UText3DLayoutTransformEffect::SetScaleOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 96 · function

```
void UText3DLayoutTransformEffect::SetScaleOrder(EText3DCharacterEffectOrder Order)
```

AST · строки 96–103

```
98 Если (ScaleOrder != Order)
100   Записывает в ScaleOrder значение Order
101   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910608"></a>

## UText3DLayoutTransformEffect::SetScaleBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 105 · function

```
void UText3DLayoutTransformEffect::SetScaleBegin(const FVector & Value)
```

AST · строки 105–112

```
107 Если (!ScaleBegin.Equals(Value))
109   Записывает в ScaleBegin значение Value
110   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910609"></a>

## UText3DLayoutTransformEffect::SetScaleEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 114 · function

```
void UText3DLayoutTransformEffect::SetScaleEnd(const FVector & Value)
```

AST · строки 114–121

```
116 Если (!ScaleEnd.Equals(Value))
118   Записывает в ScaleEnd значение Value
119   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910610"></a>

## UText3DLayoutTransformEffect::SetScaleEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 123 · function

```
void UText3DLayoutTransformEffect::SetScaleEaseCurve(UCurveFloat * InEaseCurve)
```

AST · строки 123–132

```
125 Если (ScaleEaseCurve == InEaseCurve)
127   Завершает вызов без значения
130 Записывает в ScaleEaseCurve значение InEaseCurve
131 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910611"></a>

## UText3DLayoutTransformEffect::SetScaleStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 134 · function

```
void UText3DLayoutTransformEffect::SetScaleStagger(bool bInStagger)
```

AST · строки 134–143

```
136 Если (bScaleStagger == bInStagger)
138   Завершает вызов без значения
141 Записывает в bScaleStagger значение bInStagger
142 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910612"></a>

## UText3DLayoutTransformEffect::SetRotationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 145 · function

```
void UText3DLayoutTransformEffect::SetRotationEnabled(bool bEnabled)
```

AST · строки 145–152

```
147 Если (bRotationEnabled != bEnabled)
149   Записывает в bRotationEnabled значение bEnabled
150   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910613"></a>

## UText3DLayoutTransformEffect::SetRotationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 154 · function

```
void UText3DLayoutTransformEffect::SetRotationProgress(float Progress)
```

AST · строки 154–162

```
156 Записывает в Progress значение FMath::Clamp(Progress, 0.0f, 100.0f)
157 Если (!FMath::IsNearlyEqual(RotationProgress, Progress))
159   Записывает в RotationProgress значение Progress
160   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910614"></a>

## UText3DLayoutTransformEffect::SetRotationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 164 · function

```
void UText3DLayoutTransformEffect::SetRotationOrder(EText3DCharacterEffectOrder Order)
```

AST · строки 164–171

```
166 Если (RotationOrder != Order)
168   Записывает в RotationOrder значение Order
169   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910615"></a>

## UText3DLayoutTransformEffect::SetRotationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 173 · function

```
void UText3DLayoutTransformEffect::SetRotationBegin(const FRotator & Value)
```

AST · строки 173–180

```
175 Если (!RotationBegin.Equals(Value))
177   Записывает в RotationBegin значение Value
178   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910616"></a>

## UText3DLayoutTransformEffect::SetRotationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 182 · function

```
void UText3DLayoutTransformEffect::SetRotationEnd(const FRotator & Value)
```

AST · строки 182–189

```
184 Если (!RotationEnd.Equals(Value))
186   Записывает в RotationEnd значение Value
187   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910617"></a>

## UText3DLayoutTransformEffect::SetRotationEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 191 · function

```
void UText3DLayoutTransformEffect::SetRotationEaseCurve(UCurveFloat * InEaseCurve)
```

AST · строки 191–200

```
193 Если (RotationEaseCurve == InEaseCurve)
195   Завершает вызов без значения
198 Записывает в RotationEaseCurve значение InEaseCurve
199 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910618"></a>

## UText3DLayoutTransformEffect::SetRotationStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 202 · function

```
void UText3DLayoutTransformEffect::SetRotationStagger(bool bInStagger)
```

AST · строки 202–211

```
204 Если (bRotationStagger == bInStagger)
206   Завершает вызов без значения
209 Записывает в bRotationStagger значение bInStagger
210 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910619"></a>

## UText3DLayoutTransformEffect::UText3DLayoutTransformEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 213 · function

```
UText3DLayoutTransformEffect::UText3DLayoutTransformEffect()
```

Передаёт управление OnTransformOptionsChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910620"></a>

## UText3DLayoutTransformEffect::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 219 · function

```
void UText3DLayoutTransformEffect::PostEditUndo()
```

AST · строки 219–223

```
221 Вызывает Super::PostEditUndo()
222 Вызывает OnTransformOptionsChanged()
```

<a id="sym-910621"></a>

## UText3DLayoutTransformEffect::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 225 · function

```
void UText3DLayoutTransformEffect::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 225–256

```
227 Вызывает Super::PostEditChangeProperty(InEvent)
229 Объявляет — static const TSet<FName> PropertyNames = { GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, bLocationEnabled), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, LocationProgress), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, LocationOrder), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, LocationBegin), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, LocationEnd), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, LocationEaseCurve), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, bRotationEnabled), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, RotationProgress), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, RotationOrder), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, RotationBegin), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, RotationEnd), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, RotationEnd), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, RotationEaseCurve), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, bScaleEnabled), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, ScaleProgress), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, ScaleOrder), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, ScaleBegin), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, ScaleEnd), GET_MEMBER_NAME_CHECKED(UText3DLayoutTransformEffect, ScaleEaseCurve), };
252 Если (PropertyNames.Contains(InEvent.GetMemberPropertyName()))
254   Вызывает OnTransformOptionsChanged()
```

<a id="sym-910622"></a>

## UText3DLayoutTransformEffect::OnTransformOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 259 · function

```
void UText3DLayoutTransformEffect::OnTransformOptionsChanged()
```

AST · строки 259–264

```
261 Объявляет — EText3DRendererFlags Flags = EText3DRendererFlags::Material;
262 Вызывает EnumAddFlags(Flags, EText3DRendererFlags::Layout)
263 Вызывает RequestUpdate(Flags)
```

<a id="sym-910623"></a>

## UText3DLayoutTransformEffect::ApplyEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 266 · function

```
void UText3DLayoutTransformEffect::ApplyEffect(uint32 InGlyphIndex,uint32 InGlyphCount)
```

AST · строки 266–302

```
268 Если (!bLocationEnabled && !bRotationEnabled && !bScaleEnabled)
270   Завершает вызов без значения
273 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
274 Объявляет — UText3DCharacterBase* Character = Text3DComponent->GetCharacter(InGlyphIndex);
276 Объявляет — constexpr bool bReset = false;
277 Объявляет — FTransform& CharacterTransform = Character->GetTransform(bReset);
279 Обновляет InGlyphIndex операцией += с 1
280 Обновляет InGlyphCount операцией += с 1
282 Если (bLocationEnabled)
284   Объявляет — const float Effect = CalculateEffect(InGlyphIndex, InGlyphCount, LocationOrder, LocationProgress, LocationEaseCurve, bLocationStagger);
285   Объявляет — const FVector Location = LocationBegin + (LocationEnd - LocationBegin) * Effect;
286   Вызывает CharacterTransform.AddToTranslation(Location)
289 Если (bScaleEnabled)
291   Объявляет — const float Effect = CalculateEffect(InGlyphIndex, InGlyphCount, ScaleOrder, ScaleProgress, ScaleEaseCurve, bScaleStagger);
292   Объявляет — const FVector Scale = ScaleBegin + (ScaleEnd - ScaleBegin) * Effect;
293   Вызывает CharacterTransform.MultiplyScale3D(Scale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER)))
296 Если (bRotationEnabled)
298   Объявляет — const float Effect = CalculateEffect(InGlyphIndex, InGlyphCount, RotationOrder, RotationProgress, RotationEaseCurve, bRotationStagger);
299   Объявляет — const FRotator Rotator = RotationBegin + (RotationEnd - RotationBegin) * Effect;
300   Вызывает CharacterTransform.ConcatenateRotation(Rotator.Quaternion())
```

<a id="sym-910624"></a>

## UText3DLayoutTransformEffect::GetEffectPosition

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 304 · function

```
int32 UText3DLayoutTransformEffect::GetEffectPosition(int32 Index,int32 Total,EText3DCharacterEffectOrder Order) const
```

AST · строки 304–337

```
306 Объявляет — int32 Center = 0.5f * Total - 0.5f;
307 Выбор ветви — switch (Order)
309   Ветка EText3DCharacterEffectOrder::FromCenter
311     Если (Index > Center)
313       Записывает в Index значение Total - Index - 1
316     Возвращает Center - Index
319   Ветка EText3DCharacterEffectOrder::ToCenter
321     Если (Index > Center)
323       Возвращает Total - Index - 1
326     Возвращает Index
329   Ветка EText3DCharacterEffectOrder::Opposite
331     Возвращает Total - Index - 1
333   Ветка default
333     Операция — ;
336 Возвращает Index
```

<a id="sym-910625"></a>

## UText3DLayoutTransformEffect::CalculateEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Extensions/Text3DLayoutTransformEffect.cpp, строка 339 · function

```
float UText3DLayoutTransformEffect::CalculateEffect(int32 InIndex,int32 InTotal,EText3DCharacterEffectOrder InOrder,float InProgress,const UCurveFloat * InEaseCurve,bool bInStagger) const
```

AST · строки 339–360

```
341 Объявляет — const int32 Position = GetEffectPosition(InIndex, InTotal, InOrder);
342 Объявляет — const float NormalizedProgress = FMath::Clamp(InProgress * 0.01f, 0.0f, 1.0f);
343 Объявляет — const float StaggerAmount = 1.0f / FMath::Max(1, InTotal);
344 Объявляет — const float CharacterStart = Position * StaggerAmount;
345 Объявляет — const float StaggerProgress = bInStagger ? StaggerAmount : 1.0f - CharacterStart;
346 Объявляет — const float CharacterProgress = FMath::Clamp((NormalizedProgress - CharacterStart) / StaggerProgress, 0.0f, 1.0f);
347 Объявляет — float CharacterEased = CharacterProgress;
349 Если (InEaseCurve)
351   Объявляет — float StartTime = 0.0f;
352   Объявляет — float EndTime = 0.0f;
353   Вызывает InEaseCurve->FloatCurve.GetTimeRange(StartTime, EndTime)
355   Объявляет — const float NormalizedTime = FMath::GetMappedRangeValueClamped(FVector2D(0.f, 1.f), FVector2D(StartTime, EndTime), CharacterProgress);
356   Записывает в CharacterEased значение InEaseCurve->FloatCurve.Eval(NormalizedTime)
359 Возвращает CharacterEased
```

<a id="sym-910626"></a>

## FText3DGlyph::FText3DGlyph

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 16 · function

```
FText3DGlyph::FText3DGlyph()
```

AST · строки 16–27

```
17 Инициализирует — : StaticMeshAttributes(MeshDescription)
19 Вызывает StaticMeshAttributes.Register()
20 Вызывает Groups.SetNum(static_cast<int32>(EText3DGroupType::TypeCount))
21 Вызывает MeshDescription.ReserveNewPolygonGroups(Groups.Num())
23 Цикл — for (int32 Index = 0; Index < Groups.Num(); Index++)
25   Вызывает MeshDescription.CreatePolygonGroup()
```

<a id="sym-910627"></a>

## FText3DGlyph::Build

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 29 · function

```
void FText3DGlyph::Build(FText3DCachedMesh & InMesh,EText3DMeshType InMeshType,UMaterialInterface * InDefaultMaterial)
```

AST с фрагментами · строки 29–103

```
32 Вызывает checkf(InMesh.StaticMesh, TEXT("Invalid static mesh object provided to the build function"))
33 Вызывает checkf(InMeshType != EText3DMeshType::Dynamic || InMesh.DynamicMesh, TEXT("Invalid dynamic mesh object provided to the build function"))
35 Объявляет — auto AddMaterial = [](UStaticMesh* InMesh, UMaterialInterface* InMaterial, int32 InIndex) { using namespace UE::Text3D::Material; const TConstArrayView<FName> SlotNames = GetSlotNames(); check(SlotNames.IsValidIndex(InIndex)) FName MaterialName = SlotNames[InIndex]; #if WITH_EDITORONLY_DATA FStaticMaterial& StaticMaterial = InMesh->GetStaticMaterials().Emplace_GetRef(InMaterial, MaterialName, MaterialName); #else FStaticMaterial& StaticMaterial = InMesh->GetStaticMaterials().Emplace_GetRef(InMaterial, MaterialName); #endif StaticMaterial.UVChannelData = FMeshUVChannelInfo(1.0f); return MaterialName; };
55 Цикл — for (int32 Index = 0; Index < Groups.Num(); Index++)
57   Объявляет — const FPolygonGroupID PolyGroup(Index);
58   Если (MeshDescription.GetNumPolygonGroupTriangles(PolyGroup) != 0)
60     Записывает в StaticMeshAttributes.GetPolygonGroupMaterialSlotNames()[PolyGroup] значение AddMaterial(InMesh.StaticMesh, InDefaultMaterial, Index)
65 Объявляет — TArray<const FMeshDescription*> MeshDescriptions;
66 Вызывает MeshDescriptions.Add(&MeshDescription)
68 Объявляет — constexpr bool bAllowCpuAccess = true;
70 Объявляет — UStaticMesh::FBuildMeshDescriptionsParams BuildParams;
71 Записывает в BuildParams.bCommitMeshDescription значение true
72 Записывает в BuildParams.bFastBuild значение true
73 Записывает в BuildParams.bAllowCpuAccess значение bAllowCpuAccess
75 Записывает в InMesh.StaticMesh->bAllowCPUAccess значение bAllowCpuAccess
76 Вызывает InMesh.StaticMesh->BuildFromMeshDescriptions(MeshDescriptions, BuildParams)
79 Если (UBodySetup* Body = InMesh.StaticMesh->GetBodySetup())
81   Записывает в Body->CollisionTraceFlag значение ECollisionTraceFlag::CTF_UseComplexAsSimple
86 Если (InMeshType == EText3DMeshType::Dynamic)
88   Объявляет — static constexpr FGeometryScriptMeshReadLOD StaticMeshLOD { .LODType = EGeometryScriptLODType::SourceModel };
93   Объявляет — static constexpr FGeometryScriptCopyMeshFromAssetOptions ConversionParams { .bApplyBuildSettings = false, .bRequestTangents = false, .bIgnoreRemoveDegenerates = false, };
100   Объявляет — EGeometryScriptOutcomePins OutResult;
101   Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMesh(InMesh.StaticMesh, InMesh.DynamicMesh, ConversionParams, StaticMeshLOD, OutResult)
```

<a id="sym-910628"></a>

## FText3DGlyph::Build::__anon687d54990102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 36 · function

```
FText3DGlyph::Build::__anon687d54990102(UStaticMesh* InMesh, UMaterialInterface* InMaterial, int32 InIndex)
```

Лямбда AST с фрагментами · строки 36–53

```
35 Захват лямбды — []
37 Объявляет — using namespace UE::Text3D::Material;
39 Объявляет — const TConstArrayView<FName> SlotNames = GetSlotNames();
40 Вызывает check(SlotNames.IsValidIndex(InIndex))
42 Объявляет — FName MaterialName = SlotNames[InIndex];
44 Ветка препроцессора — #if WITH_EDITORONLY_DATA
45   Объявляет — FStaticMaterial& StaticMaterial = InMesh->GetStaticMaterials().Emplace_GetRef(InMaterial, MaterialName, MaterialName);
46   Ветка препроцессора — #else
47     Объявляет — FStaticMaterial& StaticMaterial = InMesh->GetStaticMaterials().Emplace_GetRef(InMaterial, MaterialName);
50 Записывает в StaticMaterial.UVChannelData значение FMeshUVChannelInfo(1.0f)
52 Возвращает MaterialName
```

<a id="sym-910629"></a>

## FText3DGlyph::GetMeshDescription

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 105 · function

```
const FMeshDescription & FText3DGlyph::GetMeshDescription() const
```

Границы Ctags · строки 105–108

```
107 Возвращает MeshDescription
```

<a id="sym-910630"></a>

## FText3DGlyph::GetMeshDescription

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 110 · function

```
FMeshDescription & FText3DGlyph::GetMeshDescription()
```

Границы Ctags · строки 110–113

```
112 Возвращает MeshDescription
```

<a id="sym-910631"></a>

## FText3DGlyph::GetStaticMeshAttributes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 115 · function

```
FStaticMeshAttributes & FText3DGlyph::GetStaticMeshAttributes()
```

Границы Ctags · строки 115–118

```
117 Возвращает StaticMeshAttributes
```

<a id="sym-910632"></a>

## FText3DGlyph::GetGroups

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.cpp, строка 120 · function

```
TText3DGroupList & FText3DGlyph::GetGroups()
```

Границы Ctags · строки 120–123

```
122 Возвращает Groups
```

<a id="sym-910633"></a>

## FText3DGlyph::FText3DGlyph

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.h, строка 26 · prototype

```
FText3DGlyph::FText3DGlyph()
```

[Разбор связанной реализации](symbols-0911.md#sym-910626)

<a id="sym-910634"></a>

## FText3DGlyph::Build

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.h, строка 28 · prototype

```
void FText3DGlyph::Build(FText3DCachedMesh & InMesh,EText3DMeshType InMeshType,UMaterialInterface * InDefaultMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910627)

<a id="sym-910635"></a>

## FText3DGlyph::GetMeshDescription

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.h, строка 30 · prototype

```
const FMeshDescription & FText3DGlyph::GetMeshDescription() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910629)

<a id="sym-910636"></a>

## FText3DGlyph::GetMeshDescription

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.h, строка 31 · prototype

```
FMeshDescription & FText3DGlyph::GetMeshDescription()
```

[Разбор связанной реализации](symbols-0911.md#sym-910630)

<a id="sym-910637"></a>

## FText3DGlyph::GetStaticMeshAttributes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.h, строка 32 · prototype

```
FStaticMeshAttributes & FText3DGlyph::GetStaticMeshAttributes()
```

[Разбор связанной реализации](symbols-0911.md#sym-910631)

<a id="sym-910638"></a>

## FText3DGlyph::GetGroups

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyph.h, строка 33 · prototype

```
TText3DGroupList & FText3DGlyph::GetGroups()
```

[Разбор связанной реализации](symbols-0911.md#sym-910632)

<a id="sym-910639"></a>

## FText3DGlyphArrangement::FText3DGlyphArrangement

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 7 · function

```
FText3DGlyphArrangement::FText3DGlyphArrangement(const FAxisAlignedBox2f & InBoundsHint)
```

AST · строки 7–10

```
8 Инициализирует — : PointHash(static_cast<double>(InBoundsHint.MaxDim()) / 64, -1)
9 Пустое тело функции.
```

<a id="sym-910640"></a>

## FText3DGlyphArrangement::Insert

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 12 · function

```
void FText3DGlyphArrangement::Insert(const FSegment2f & Segment)
```

AST · строки 12–18

```
14 Объявляет — const FVector2f A = Segment.StartPoint();
15 Объявляет — const FVector2f B = Segment.EndPoint();
17 Вызывает InsertSegment({static_cast<double>(A.X), static_cast<double>(A.Y)}, {static_cast<double>(B.X), static_cast<double>(B.Y)}, VertexSnapTol)
```

<a id="sym-910641"></a>

## FText3DGlyphArrangement::InsertPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 20 · function

```
int32 FText3DGlyphArrangement::InsertPoint(const FVector2d & InPoint,double InTol)
```

AST · строки 20–61

```
22 Объявляет — int32 PIdx = FindExistingVertex(InPoint);
23 Если (PIdx > -1)
25   Возвращает -1
29 Объявляет — FVector2d x = FVector2d::Zero(), y = FVector2d::Zero();
30 Объявляет — double ClosestDistSq = InTol*InTol;
31 Объявляет — int32 FoundEdgeToSplit = -1;
32 Цикл — for (int32 EID = 0, ExistingEdgeMax = Graph.MaxEdgeID(); EID < ExistingEdgeMax; EID++)
34   Если (!Graph.IsEdge(EID))
36     Переходит к следующей итерации — continue;
39   Вызывает Graph.GetEdgeV(EID, x, y)
40   Объявляет — FSegment2d Seg(x, y);
41   Объявляет — double DistSq = Seg.DistanceSquared(InPoint);
42   Если (DistSq < ClosestDistSq)
44     Записывает в ClosestDistSq значение DistSq
45     Записывает в FoundEdgeToSplit значение EID
48 Если (FoundEdgeToSplit > -1)
50   Объявляет — FDynamicGraph2d::FEdgeSplitInfo splitInfo;
51   Объявляет — EMeshResult result = Graph.SplitEdge(FoundEdgeToSplit, splitInfo);
52   Вызывает ensureMsgf(result == EMeshResult::Ok, TEXT("insert_into_segment: edge split failed?"))
53   Вызывает Graph.SetVertex(splitInfo.VNew, InPoint)
54   Вызывает PointHash.InsertPoint(splitInfo.VNew, InPoint)
55   Возвращает splitInfo.VNew
58 Объявляет — int32 VID = Graph.AppendVertex(InPoint);
59 Вызывает PointHash.InsertPoint(VID, InPoint)
60 Возвращает VID
```

<a id="sym-910642"></a>

## FText3DGlyphArrangement::InsertSegment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 63 · function

```
bool FText3DGlyphArrangement::InsertSegment(FVector2d InA,FVector2d InB,double InTol)
```

AST · строки 63–195

```
66 Объявляет — int32 a_idx = FindExistingVertex(InA);
67 Объявляет — int32 b_idx = FindExistingVertex(InB);
68 Если (a_idx == b_idx && a_idx >= 0)
70   Возвращает false
73 Если (a_idx >= 0)
75   Записывает в InA значение Graph.GetVertex(a_idx)
77 Если (b_idx >= 0)
79   Записывает в InB значение Graph.GetVertex(b_idx)
83 Объявляет — double SegLenSq = DistanceSquared(InA, InB);
84 Если (SegLenSq <= VertexSnapTol*VertexSnapTol)
87   Если (a_idx >= 0 || b_idx >= 0)
89     Возвращает false
92   Возвращает InsertPoint(InA, InTol) != -1
96 Объявляет — TArray<FIntersection> Hits;
97 Вызывает FindIntersectingEdges(InA, InB, Hits, InTol)
100 Объявляет — TArray<FSegmentPoint> points;
101 Объявляет — FSegment2d segAB = FSegment2d(InA, InB);
103 Вызывает FindIntersectingVertices(segAB, a_idx, b_idx, points, InTol)
106 Цикл — for (int32 i = 0, N = Hits.Num(); i < N; ++i)
108   Объявляет — FIntersection Intr = Hits[i];
109   Объявляет — int32 EID = Intr.EID;
110   Объявляет — double t0 = Intr.Intr.Parameter0, t1 = Intr.Intr.Parameter1;
113   Объявляет — int32 new_eid = -1;
114   Если (Intr.Intr.Type == EIntersectionType::Point || Intr.Intr.Type == EIntersectionType::Segment)
116     Объявляет — FIndex2i new_info = SplitSegmentAtDistance(EID, t0, VertexSnapTol);
117     Записывает в new_eid значение new_info.B
118     Объявляет — FVector2d v = Graph.GetVertex(new_info.A);
119     Вызывает points.Add(FSegmentPoint{segAB.Project(v), new_info.A})
123   Если (Intr.Intr.Type == EIntersectionType::Segment)
125     Если (new_eid == -1)
128       Объявляет — FIndex2i new_info = SplitSegmentAtDistance(EID, t1, VertexSnapTol);
129       Объявляет — FVector2d v = Graph.GetVertex(new_info.A);
130       Вызывает points.Add(FSegmentPoint{segAB.Project(v), new_info.A})
132     Иначе
135       Объявляет — FSegment2d new_seg = Graph.GetEdgeSegment(new_eid);
136       Объявляет — FVector2d p1 = Intr.Intr.GetSegment1().PointAt(t1);
137       Объявляет — double new_t1 = new_seg.Project(p1);
140       Объявляет — FIndex2i new_info = SplitSegmentAtDistance(new_eid, new_t1, VertexSnapTol);
141       Объявляет — FVector2d v = Graph.GetVertex(new_info.A);
142       Вызывает points.Add(FSegmentPoint{segAB.Project(v), new_info.A})
148 Если (a_idx == -1)
150   Записывает в a_idx значение FindExistingVertex(InA)
152 Если (a_idx == -1)
154   Записывает в a_idx значение Graph.AppendVertex(InA)
155   Вызывает PointHash.InsertPoint(a_idx, InA)
157 Если (b_idx == -1)
159   Записывает в b_idx значение FindExistingVertex(InB)
161 Если (b_idx == -1)
163   Записывает в b_idx значение Graph.AppendVertex(InB)
164   Вызывает PointHash.InsertPoint(b_idx, InB)
168 Вызывает points.Add(FSegmentPoint{-segAB.Extent, a_idx})
169 Вызывает points.Add(FSegmentPoint{segAB.Extent, b_idx})
171 Вызывает points.Sort([](const FSegmentPoint& pa, const FSegmentPoint& pb) { return pa.T < pb.T; })
175 Цикл — for (int32 k = 0; k < points.Num() - 1; ++k)
177   Объявляет — int32 v0 = points[k].VID;
178   Объявляет — int32 v1 = points[k + 1].VID;
179   Если (v0 == v1)
181     Переходит к следующей итерации — continue;
184   Если (Graph.FindEdge(v0, v1) == FDynamicGraph2d::InvalidID)
187     Вызывает ensureMsgf(FMath::Abs(points[k].T - points[k + 1].T) >= std::numeric_limits<float>::epsilon(), TEXT("insert_segment: different points have same T??"))
189     Объявляет — const int32 EID = Graph.AppendEdge(v0, v1);
190     Вызывает Directions.Add(EID, v0 < v1)
194 Возвращает true
```

<a id="sym-910643"></a>

## FText3DGlyphArrangement::InsertSegment::__anon56d5b7ad0102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 171 · function

```
FText3DGlyphArrangement::InsertSegment::__anon56d5b7ad0102(const FSegmentPoint& pa, const FSegmentPoint& pb)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает pa.T < pb.T
```

<a id="sym-910644"></a>

## FText3DGlyphArrangement::SplitSegmentAtDistance

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 197 · function

```
FIndex2i FText3DGlyphArrangement::SplitSegmentAtDistance(int32 InEID,double InDistance,double InTol)
```

AST · строки 197–239

```
199 Объявляет — FIndex2i ev = Graph.GetEdgeV(InEID);
200 Объявляет — FSegment2d seg = FSegment2d(Graph.GetVertex(ev.A), Graph.GetVertex(ev.B));
202 Объявляет — int32 use_vid = -1;
203 Объявляет — int32 new_eid = -1;
204 Если (InDistance < -(seg.Extent - InTol))
206   Записывает в use_vid значение ev.A
208 Иначе
208   Если (InDistance > (seg.Extent - InTol))
210     Записывает в use_vid значение ev.B
212   Иначе
214     Объявляет — FVector2d Pt = seg.PointAt(InDistance);
215     Объявляет — FDynamicGraph2d::FEdgeSplitInfo splitInfo;
216     Объявляет — EMeshResult result;
217     Объявляет — int32 CrossingVert = FindExistingVertex(Pt);
218     Если (CrossingVert == -1)
220       Записывает в result значение Graph.SplitEdge(InEID, splitInfo)
222     Иначе
224       Записывает в result значение Graph.SplitEdgeWithExistingVertex(InEID, CrossingVert, splitInfo)
226     Вызывает ensureMsgf(result == EMeshResult::Ok, TEXT("insert_into_segment: edge split failed?"))
227     Записывает в use_vid значение splitInfo.VNew
228     Записывает в new_eid значение splitInfo.ENewBN
230     Вызывает Directions.Add(new_eid, !Directions[InEID])
232     Если (CrossingVert == -1)
234       Вызывает Graph.SetVertex(use_vid, Pt)
235       Вызывает PointHash.InsertPoint(splitInfo.VNew, Pt)
238 Возвращает FIndex2i(use_vid, new_eid)
```

<a id="sym-910645"></a>

## FText3DGlyphArrangement::FindExistingVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 241 · function

```
int32 FText3DGlyphArrangement::FindExistingVertex(const FVector2d & InPoint) const
```

Возвращает результат FindNearestVertex с аргументами InPoint, VertexSnapTol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FindNearestVertex(InPoint, VertexSnapTol)
```

<a id="sym-910646"></a>

## FText3DGlyphArrangement::FindNearestVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 246 · function

```
int32 FText3DGlyphArrangement::FindNearestVertex(const FVector2d & InPoint,double InSearchRadius,int32 InIgnoreVID) const
```

AST · строки 246–257

```
248 Объявляет — auto FuncDistSq = [&](int32 B) { return DistanceSquared(InPoint, Graph.GetVertex(B)); };
249 Объявляет — auto FuncIgnore = [&](int32 VID) { return VID == InIgnoreVID; };
250 Объявляет — TPair<int32, double> found = (InIgnoreVID == -1) ? PointHash.FindNearestInRadius(InPoint, InSearchRadius, FuncDistSq) : PointHash.FindNearestInRadius(InPoint, InSearchRadius, FuncDistSq, FuncIgnore);
252 Если (found.Key == PointHash.GetInvalidValue())
254   Возвращает -1
256 Возвращает found.Key
```

<a id="sym-910647"></a>

## FText3DGlyphArrangement::FindNearestVertex::__anon56d5b7ad0202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 248 · function

```
FText3DGlyphArrangement::FindNearestVertex::__anon56d5b7ad0202(int32 B)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [&]
248 Возвращает DistanceSquared(InPoint, Graph.GetVertex(B))
```

<a id="sym-910648"></a>

## FText3DGlyphArrangement::FindNearestVertex::__anon56d5b7ad0302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 249 · function

```
FText3DGlyphArrangement::FindNearestVertex::__anon56d5b7ad0302(int32 VID)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [&]
249 Возвращает VID == InIgnoreVID
```

<a id="sym-910649"></a>

## FText3DGlyphArrangement::FindIntersectingEdges

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 259 · function

```
bool FText3DGlyphArrangement::FindIntersectingEdges(const FVector2d & InA,const FVector2d & InB,TArray<FIntersection> & OutHits,double InTol) const
```

AST · строки 259–292

```
261 Объявляет — int32 num_hits = 0;
262 Объявляет — FVector2d x = FVector2d::Zero(), y = FVector2d::Zero();
263 Объявляет — FVector2d EPerp = UE::Geometry::PerpCW(InB - InA);
264 Вызывает UE::Geometry::Normalize(EPerp)
265 Перебор — for (int32 EID : Graph.EdgeIndices())
267   Вызывает Graph.GetEdgeV(EID, x, y)
269   Объявляет — double SignX = EPerp.Dot(x - InA);
270   Объявляет — double SignY = EPerp.Dot(y - InA);
271   Объявляет — int32 SideX = (SignX > InTol ? +1 : (SignX < -InTol ? -1 : 0));
272   Объявляет — int32 SideY = (SignY > InTol ? +1 : (SignY < -InTol ? -1 : 0));
273   Если (SideX == SideY && SideX != 0)
275     Переходит к следующей итерации — continue;
278   Объявляет — FIntrSegment2Segment2d Intr(FSegment2d(x, y), FSegment2d(InA, InB));
279   Вызывает Intr.SetIntervalThreshold(InTol)
283   Вызывает Intr.SetDotThreshold(1e-4)
284   Если (Intr.Find())
286     Вызывает OutHits.Add(FIntersection{EID, SideX, SideY, Intr})
287     Операция — num_hits++
291 Возвращает (num_hits > 0)
```

<a id="sym-910650"></a>

## FText3DGlyphArrangement::FindIntersectingVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.cpp, строка 294 · function

```
bool FText3DGlyphArrangement::FindIntersectingVertices(const FSegment2d & InSegmentAB,int32 InVIDA,int32 InVIDB,TArray<FSegmentPoint> & OutHits,double InTol)
```

AST · строки 294–316

```
296 Объявляет — int32 num_hits = 0;
298 Перебор — for (int32 VID : Graph.VertexIndices())
300   Если (Graph.GetVtxEdgeCount(VID) > 0 || VID == InVIDA || VID == InVIDB)
302     Переходит к следующей итерации — continue;
305   Объявляет — FVector2d V = Graph.GetVertex(VID);
306   Объявляет — double T;
307   Объявляет — double DSQ = InSegmentAB.DistanceSquared(V, T);
308   Если (DSQ < InTol*InTol)
310     Вызывает OutHits.Add(FSegmentPoint{ T, VID })
311     Операция — num_hits++
315 Возвращает num_hits > 0
```

<a id="sym-910651"></a>

## FText3DGlyphArrangement::FText3DGlyphArrangement

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 25 · prototype

```
FText3DGlyphArrangement::FText3DGlyphArrangement(const FAxisAlignedBox2f & InBoundsHint)
```

[Разбор связанной реализации](symbols-0911.md#sym-910639)

<a id="sym-910652"></a>

## FText3DGlyphArrangement::Insert

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 26 · prototype

```
void FText3DGlyphArrangement::Insert(const FSegment2f & Segment)
```

[Разбор связанной реализации](symbols-0911.md#sym-910640)

<a id="sym-910653"></a>

## FText3DGlyphArrangement::InsertPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 43 · prototype

```
int32 FText3DGlyphArrangement::InsertPoint(const FVector2d & InPoint,double InTol=0)
```

[Разбор связанной реализации](symbols-0911.md#sym-910641)

<a id="sym-910654"></a>

## FText3DGlyphArrangement::InsertSegment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 44 · prototype

```
bool FText3DGlyphArrangement::InsertSegment(FVector2d InA,FVector2d InB,double InTol=0)
```

[Разбор связанной реализации](symbols-0911.md#sym-910642)

<a id="sym-910655"></a>

## FText3DGlyphArrangement::SplitSegmentAtDistance

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 45 · prototype

```
UE::Geometry::FIndex2i FText3DGlyphArrangement::SplitSegmentAtDistance(int InEID,double InDistance,double InTol)
```

Реализация для этой записи пока не установлена.

<a id="sym-910656"></a>

## FText3DGlyphArrangement::FindExistingVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 46 · prototype

```
int32 FText3DGlyphArrangement::FindExistingVertex(const FVector2d & InPoint) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910645)

<a id="sym-910657"></a>

## FText3DGlyphArrangement::FindNearestVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 47 · prototype

```
int32 FText3DGlyphArrangement::FindNearestVertex(const FVector2d & InPoint,double InSearchRadius,int InIgnoreVID=-1) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 243](symbols-0911.md#sym-910645)

<a id="sym-910658"></a>

## FText3DGlyphArrangement::FindIntersectingEdges

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 48 · prototype

```
bool FText3DGlyphArrangement::FindIntersectingEdges(const FVector2d & InA,const FVector2d & InB,TArray<FIntersection> & OutHits,double InTol=0) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910649)

<a id="sym-910659"></a>

## FText3DGlyphArrangement::FindIntersectingVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphArrangement.h, строка 49 · prototype

```
bool FText3DGlyphArrangement::FindIntersectingVertices(const FSegment2d & InSegmentAB,int32 InVIDA,int32 InVIDB,TArray<FSegmentPoint> & OutHits,double InTol=0)
```

[Разбор связанной реализации](symbols-0911.md#sym-910650)

<a id="sym-910660"></a>

## FText3DGlyphContour::~FText3DGlyphContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.cpp, строка 7 · function

```
FText3DGlyphContour::~FText3DGlyphContour()
```

AST · строки 7–14

```
9 Перебор — for (FText3DGlyphPartPtr Part : *this)
11   Вызывает Part->Prev.Reset()
12   Вызывает Part->Next.Reset()
```

<a id="sym-910661"></a>

## FText3DGlyphContour::SetNeighbours

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.cpp, строка 16 · function

```
void FText3DGlyphContour::SetNeighbours()
```

AST · строки 16–25

```
18 Цикл — for (int32 Index = 0; Index < Num(); Index++)
20   Объявляет — FText3DGlyphPartPtr Point = (*this)[Index];
22   Записывает в Point->Prev значение (*this)[(Index + Num() - 1) % Num()]
23   Записывает в Point->Next значение (*this)[(Index + 1) % Num()]
```

<a id="sym-910662"></a>

## FText3DGlyphContour::CopyFrom

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.cpp, строка 27 · function

```
void FText3DGlyphContour::CopyFrom(const FText3DGlyphContour & Other)
```

AST · строки 27–35

```
29 Перебор — for (const FText3DGlyphPartConstPtr OtherPoint : Other)
31   Вызывает Add(MakeShared<FText3DGlyphPart>(OtherPoint))
34 Вызывает SetNeighbours()
```

<a id="sym-910663"></a>

## FText3DGlyphContour::FText3DGlyphContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.h, строка 17 · prototype

```
FText3DGlyphContour::FText3DGlyphContour()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910664"></a>

## FText3DGlyphContour::~FText3DGlyphContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.h, строка 18 · prototype

```
FText3DGlyphContour::~FText3DGlyphContour()
```

[Разбор связанной реализации](symbols-0911.md#sym-910660)

<a id="sym-910665"></a>

## FText3DGlyphContour::Find

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.h, строка 20 · function

```
int32 FText3DGlyphContour::Find(const FText3DGlyphPartConstPtr Edge)
```

AST · строки 20–23

```
22 Возвращает TArray<FText3DGlyphPartPtr>::Find(ConstCastSharedPtr<FText3DGlyphPart>(Edge))
```

<a id="sym-910666"></a>

## FText3DGlyphContour::SetNeighbours

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.h, строка 28 · prototype

```
void FText3DGlyphContour::SetNeighbours()
```

[Разбор связанной реализации](symbols-0911.md#sym-910661)

Комментарий исходника

```
Set Prev and Next in parts.
```

<a id="sym-910667"></a>

## FText3DGlyphContour::CopyFrom

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContour.h, строка 33 · prototype

```
void FText3DGlyphContour::CopyFrom(const FText3DGlyphContour & Other)
```

[Разбор связанной реализации](symbols-0911.md#sym-910662)

Комментарий исходника

```
Copy parts from other contour.
@param Other - Controur from which parts should be copied.
```

<a id="sym-910668"></a>

## FText3DGlyphContourList::FText3DGlyphContourList

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.cpp, строка 10 · function

```
FText3DGlyphContourList::FText3DGlyphContourList(const FText3DGlyphContourList & Other)
```

AST · строки 10–17

```
12 Перебор — for (const FText3DGlyphContour& OtherContour : Other)
14   Объявляет — FText3DGlyphContour& Contour = Add();
15   Вызывает Contour.CopyFrom(OtherContour)
```

<a id="sym-910669"></a>

## FText3DGlyphContourList::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.cpp, строка 19 · function

```
void FText3DGlyphContourList::Initialize(FText3DGlyphData & Data)
```

AST · строки 19–85

```
21 Перебор — for (FText3DGlyphContour& Contour : *this)
23   Вызывает Contour.SetNeighbours()
25   Перебор — for (FText3DGlyphPartPtr Edge : Contour)
27     Вызывает Edge->ComputeTangentX()
30   Перебор — for (const FText3DGlyphPartPtr& Point : Contour)
32     Вызывает Point->ComputeSmooth()
35   Цикл — for (int32 Index = 0; Index < Contour.Num(); Index++)
37     Объявляет — const FText3DGlyphPartPtr Point = Contour[Index];
39     Если (!Point->bSmooth && Point->TangentsDotProduct() > 0.f)
41       Объявляет — const FText3DGlyphPartPtr Curr = Point;
42       Объявляет — const FText3DGlyphPartPtr Prev = Point->Prev;
44       Объявляет — const float TangentsCrossProduct = FVector2D::CrossProduct(-Prev->TangentX, Curr->TangentX);
45       Объявляет — const float MinTangentsCrossProduct = 0.9f;
47       Если (FMath::Abs(TangentsCrossProduct) < MinTangentsCrossProduct)
49         Объявляет — const float OffsetDefault = 0.01f;
50         Объявляет — const float Offset = FMath::Min3(Prev->Length() / 2.f, Curr->Length() / 2.f, OffsetDefault);
52         Объявляет — const FText3DGlyphPartPtr Added = MakeShared<FText3DGlyphPart>();
53         Вызывает Contour.Insert(Added, Index)
55         Записывает в Prev->Next значение Added
56         Записывает в Added->Prev значение Prev
57         Записывает в Added->Next значение Curr
58         Записывает в Curr->Prev значение Added
60         Объявляет — const FVector2D CornerPosition = Curr->Position;
62         Записывает в Curr->Position значение CornerPosition + Curr->TangentX * Offset
63         Записывает в Added->Position значение CornerPosition - Prev->TangentX * Offset
65         Вызывает Data.AddVertices(1)
66         Объявляет — const int32 VertexID = Data.AddVertex(Added->Position, { 1.f, 0.f }, { -1.f, 0.f, 0.f });
68         Вызывает Added->PathPrev.Add(VertexID)
69         Вызывает Added->PathNext.Add(VertexID)
71         Вызывает Added->ComputeTangentX()
73         Вызывает Added->ComputeSmooth()
74         Вызывает Curr->ComputeSmooth()
79   Перебор — for (const FText3DGlyphPartPtr& Point : Contour)
81     Вызывает Point->ComputeNormal()
82     Вызывает Point->ResetInitialPosition()
```

<a id="sym-910670"></a>

## FText3DGlyphContourList::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.cpp, строка 87 · function

```
FText3DGlyphContour & FText3DGlyphContourList::Add()
```

Границы Ctags · строки 87–91

```
89 Вызывает AddTail(FText3DGlyphContour())
90 Возвращает GetTail()->GetValue()
```

<a id="sym-910671"></a>

## FText3DGlyphContourList::Remove

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.cpp, строка 93 · function

```
void FText3DGlyphContourList::Remove(const FText3DGlyphContour & Contour)
```

AST · строки 93–104

```
96 Цикл — for (TDoubleLinkedList<FText3DGlyphContour>::TDoubleLinkedListNode* Node = GetHead(); Node; Node = Node->GetNextNode())
98   Если (&Node->GetValue() == &Contour)
100     Вызывает RemoveNode(Node)
101     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-910672"></a>

## FText3DGlyphContourList::Reset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.cpp, строка 106 · function

```
void FText3DGlyphContourList::Reset()
```

AST · строки 106–115

```
108 Перебор — for (FText3DGlyphContour& Contour : *this)
110   Перебор — for (const FText3DGlyphPartPtr& Part : Contour)
112     Вызывает Part->ResetDoneExpand()
```

<a id="sym-910673"></a>

## FText3DGlyphContourList::FText3DGlyphContourList

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.h, строка 14 · prototype

```
FText3DGlyphContourList::FText3DGlyphContourList()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910674"></a>

## FText3DGlyphContourList::FText3DGlyphContourList

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.h, строка 15 · prototype

```
FText3DGlyphContourList::FText3DGlyphContourList(const FText3DGlyphContourList & Other)
```

[Разбор связанной реализации](symbols-0911.md#sym-910668)

<a id="sym-910675"></a>

## FText3DGlyphContourList::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.h, строка 21 · prototype

```
void FText3DGlyphContourList::Initialize(FText3DGlyphData & Data)
```

[Разбор связанной реализации](symbols-0911.md#sym-910669)

Комментарий исходника

```
Initialize Countours.
@param Data - Needed to add vertices for split corners.
```

<a id="sym-910676"></a>

## FText3DGlyphContourList::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.h, строка 27 · prototype

```
FText3DGlyphContour & FText3DGlyphContourList::Add()
```

[Разбор связанной реализации](symbols-0911.md#sym-910670)

Комментарий исходника

```
Create contour.
@return Reference to created contour.
```

<a id="sym-910677"></a>

## FText3DGlyphContourList::Remove

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.h, строка 32 · prototype

```
void FText3DGlyphContourList::Remove(const FText3DGlyphContour & Contour)
```

[Разбор связанной реализации](symbols-0911.md#sym-910671)

Комментарий исходника

```
Remove contour.
@param Contour - Const reference to contour that should be removed.
```

<a id="sym-910678"></a>

## FText3DGlyphContourList::Reset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourList.h, строка 34 · prototype

```
void FText3DGlyphContourList::Reset()
```

[Разбор связанной реализации](symbols-0911.md#sym-910672)

<a id="sym-910679"></a>

## FText3DGlyphContourNode::FText3DGlyphContourNode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourNode.h, строка 17 · function

```
FText3DGlyphContourNode::FText3DGlyphContourNode(const TOptional<FPolygon2f> InContour,const bool bInCanHaveIntersections,const bool bInClockwise)
```

AST · строки 17–22

```
18 Инициализирует — : Contour(InContour) , bCanHaveIntersections(bInCanHaveIntersections) , bClockwise(bInClockwise)
21 Пустое тело функции.
```

<a id="sym-910680"></a>

## FText3DGlyphContourNode::Print

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphContourNode.h, строка 35 · function

```
void FText3DGlyphContourNode::Print(int32 InDepth=0) const
```

AST · строки 35–50

```
37 Объявляет — const FString Indent = FString::ChrN(InDepth * 2, TEXT(' '));
39 Вызывает UE_LOGF(LogText3D, Log, "%lsContour: Vtx=%d, Area=%f, Bounds=%ls, CW=%ls", *Indent, Contour.IsSet() ? Contour->VertexCount() : 0, Contour.IsSet() ? Contour->SignedArea() : 0, Contour.IsSet() ? *Contour->Bounds().Extents().ToString() : TEXT(""), bClockwise ? TEXT("true") : TEXT("false"))
46 Перебор — for (const FText3DGlyphContourNode& Child : Children)
48   Вызывает Child.Print(InDepth + 1)
```

<a id="sym-910681"></a>

## FText3DGlyphData::FText3DGlyphData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 10 · function

```
FText3DGlyphData::FText3DGlyphData()
```

AST · строки 10–31

```
12 Записывает в CurrentGroup значение EText3DGroupType::Front
13 Записывает в GroupExpand значение 0.0f
15 Записывает в PlannedExtrude значение 0.0f
16 Записывает в PlannedExpand значение 0.0f
18 Записывает в NormalStart значение {0.f, 0.f}
19 Записывает в NormalEnd значение {0.f, 0.f}
21 Записывает в ExtrudeTarget значение 0.0f
22 Записывает в ExpandTarget значение 0.0f
24 Записывает в DoneExtrude значение 0.0f
26 Записывает в VertexCountBeforeAdd значение 0
27 Записывает в AddVertexIndex значение 0
29 Записывает в TriangleCountBeforeAdd значение 0
30 Записывает в AddTriangleIndex значение 0
```

<a id="sym-910682"></a>

## FText3DGlyphData::SetCurrentGroup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 33 · function

```
void FText3DGlyphData::SetCurrentGroup(const EText3DGroupType Type,const float GroupExpandIn)
```

AST · строки 33–44

```
35 Записывает в CurrentGroup значение Type
37 Объявляет — FText3DPolygonGroup& Group = Glyph.GetGroups()[static_cast<int32>(Type)];
38 Объявляет — const FMeshDescription& MeshDescription = Glyph.GetMeshDescription();
40 Записывает в Group.FirstVertex значение MeshDescription.Vertices().Num()
41 Записывает в Group.FirstTriangle значение MeshDescription.Triangles().Num()
43 Записывает в GroupExpand значение GroupExpandIn / UE::Text3D::Metrics::FontSizeInverse
```

<a id="sym-910683"></a>

## FText3DGlyphData::PrepareSegment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 46 · function

```
void FText3DGlyphData::PrepareSegment(const float PlannedExtrudeIn,const float PlannedExpandIn,const FVector2D NormalStartIn,const FVector2D NormalEndIn)
```

AST · строки 46–53

```
48 Записывает в PlannedExtrude значение PlannedExtrudeIn
49 Записывает в PlannedExpand значение PlannedExpandIn / UE::Text3D::Metrics::FontSizeInverse
51 Записывает в NormalStart значение NormalStartIn
52 Записывает в NormalEnd значение NormalEndIn
```

<a id="sym-910684"></a>

## FText3DGlyphData::SetTarget

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 55 · function

```
void FText3DGlyphData::SetTarget(const float ExtrudeTargetIn,const float ExpandTargetIn)
```

AST · строки 55–59

```
57 Записывает в ExtrudeTarget значение ExtrudeTargetIn
58 Записывает в ExpandTarget значение ExpandTargetIn
```

<a id="sym-910685"></a>

## FText3DGlyphData::AddVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 61 · function

```
int32 FText3DGlyphData::AddVertices(const int32 Count)
```

AST · строки 61–84

```
63 Если (Count <= 0)
65   Возвращает 0
68 Объявляет — FMeshDescription& MeshDescription = Glyph.GetMeshDescription();
69 Объявляет — FStaticMeshAttributes& MeshAttributes = Glyph.GetStaticMeshAttributes();
70 Записывает в VertexCountBeforeAdd значение MeshDescription.Vertices().Num()
72 Вызывает MeshDescription.ReserveNewVertices(Count)
73 Вызывает MeshDescription.ReserveNewVertexInstances(Count)
75 Цикл — for (int32 Index = 0; Index < Count; Index++)
77   Объявляет — const FVertexID Vertex = MeshDescription.CreateVertex();
78   Объявляет — const FVertexInstanceID VertexInstance = MeshDescription.CreateVertexInstance(Vertex);
79   Записывает в MeshAttributes.GetVertexInstanceColors()[VertexInstance] значение FVector4f(1.f, 1.f, 1.f, 1.f)
82 Записывает в AddVertexIndex значение 0
83 Возвращает VertexCountBeforeAdd
```

<a id="sym-910686"></a>

## FText3DGlyphData::AddVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 86 · function

```
int32 FText3DGlyphData::AddVertex(const FText3DGlyphPartConstPtr & Point,const FVector2D TangentX,const FVector & TangentZ,const FVector2D TextureCoordinates)
```

Возвращает результат AddVertex с аргументами Point->Position, TangentX, TangentZ, TextureCoordinates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает AddVertex(Point->Position, TangentX, TangentZ, TextureCoordinates)
```

<a id="sym-910687"></a>

## FText3DGlyphData::AddVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 91 · function

```
int32 FText3DGlyphData::AddVertex(const FVector2D Position,const FVector2D TangentX,const FVector & TangentZ,const FVector2D TextureCoordinates)
```

AST · строки 91–94

```
93 Возвращает AddVertex(GetVector(Position, DoneExtrude + ExtrudeTarget), {0.f, TangentX.X, TangentX.Y}, TangentZ, TextureCoordinates)
```

<a id="sym-910688"></a>

## FText3DGlyphData::AddVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 96 · function

```
int32 FText3DGlyphData::AddVertex(const FVector & Position,const FVector & TangentX,const FVector & TangentZ,const FVector2D TextureCoordinates)
```

AST · строки 96–108

```
98 Объявляет — FStaticMeshAttributes& StaticMeshAttributes = Glyph.GetStaticMeshAttributes();
99 Объявляет — const int32 VertexIndex = VertexCountBeforeAdd + AddVertexIndex++;
100 Записывает в StaticMeshAttributes.GetVertexPositions()[FVertexID(VertexIndex)] значение (FVector3f)Position
101 Объявляет — const FVertexInstanceID Instance(static_cast<uint32>(VertexIndex));
103 Записывает в StaticMeshAttributes.GetVertexInstanceUVs()[Instance] значение FVector2f(TextureCoordinates)
104 Записывает в StaticMeshAttributes.GetVertexInstanceNormals()[Instance] значение (FVector3f)TangentZ
105 Записывает в StaticMeshAttributes.GetVertexInstanceTangents()[Instance] значение (FVector3f)TangentX
107 Возвращает VertexIndex
```

<a id="sym-910689"></a>

## FText3DGlyphData::AddTriangles

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 110 · function

```
void FText3DGlyphData::AddTriangles(const int32 Count)
```

AST · строки 110–121

```
112 Если (Count <= 0)
114   Завершает вызов без значения
117 Объявляет — FMeshDescription& MeshDescription = Glyph.GetMeshDescription();
118 Записывает в TriangleCountBeforeAdd значение MeshDescription.Triangles().Num()
119 Вызывает MeshDescription.ReserveNewTriangles(Count)
120 Записывает в AddTriangleIndex значение 0
```

<a id="sym-910690"></a>

## FText3DGlyphData::AddTriangle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 123 · function

```
void FText3DGlyphData::AddTriangle(const int32 A,const int32 B,const int32 C)
```

AST · строки 123–127

```
125 Вызывает Glyph.GetMeshDescription().CreateTriangle(FPolygonGroupID(static_cast<int32>(CurrentGroup)), TArray<FVertexInstanceID>({FVertexInstanceID(A), FVertexInstanceID(B), FVertexInstanceID(C)}))
126 Операция — AddTriangleIndex++
```

<a id="sym-910691"></a>

## FText3DGlyphData::GetGroupExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 129 · function

```
float FText3DGlyphData::GetGroupExpand() const
```

AST · строки 129–132

```
131 Возвращает GroupExpand
```

<a id="sym-910692"></a>

## FText3DGlyphData::GetPlannedExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 134 · function

```
float FText3DGlyphData::GetPlannedExtrude() const
```

AST · строки 134–137

```
136 Возвращает PlannedExtrude
```

<a id="sym-910693"></a>

## FText3DGlyphData::GetPlannedExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 139 · function

```
float FText3DGlyphData::GetPlannedExpand() const
```

AST · строки 139–142

```
141 Возвращает PlannedExpand
```

<a id="sym-910694"></a>

## FText3DGlyphData::IncreaseDoneExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 144 · function

```
void FText3DGlyphData::IncreaseDoneExtrude()
```

AST · строки 144–147

```
146 Обновляет DoneExtrude операцией += с PlannedExtrude
```

<a id="sym-910695"></a>

## FText3DGlyphData::ComputeTangentZ

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 149 · function

```
FVector FText3DGlyphData::ComputeTangentZ(const FText3DGlyphPartConstPtr & Edge,const float DoneExpand)
```

AST · строки 149–158

```
151 Объявляет — const FVector2D TangentX = Edge->TangentX;
153 Объявляет — const float T = FMath::IsNearlyZero(PlannedExpand) ? 0.0f : DoneExpand / PlannedExpand;
154 Объявляет — const FVector2D Normal = NormalStart * (1.f - T) + NormalEnd * T;
156 Объявляет — const FVector2D TangentZ_YZ = FVector2D(TangentX.Y, -TangentX.X) * Normal.X;
157 Возвращает FVector(Normal.Y, TangentZ_YZ.X, TangentZ_YZ.Y)
```

<a id="sym-910696"></a>

## FText3DGlyphData::Expanded

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 160 · function

```
FVector2D FText3DGlyphData::Expanded(const FText3DGlyphPartConstPtr & Point) const
```

Возвращает результат Point->Expanded с аргументами ExpandTarget - Point->DoneExpand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–164

```
163 Возвращает Point->Expanded(ExpandTarget - Point->DoneExpand)
```

<a id="sym-910697"></a>

## FText3DGlyphData::FillEdge

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 166 · function

```
void FText3DGlyphData::FillEdge(const FText3DGlyphPartPtr & Edge,const bool bSkipLastTriangle,bool bFlipNormals)
```

AST · строки 166–190

```
168 Объявляет — const FText3DGlyphPartPtr EdgeA = Edge;
169 Объявляет — const FText3DGlyphPartPtr EdgeB = Edge->Next;
171 Вызывает MakeTriangleFanAlongNormal(EdgeB, EdgeA, bFlipNormals, true)
172 Вызывает MakeTriangleFanAlongNormal(EdgeA, EdgeB, !bFlipNormals, false)
174 Если (!bSkipLastTriangle)
176   Вызывает MakeTriangleFanAlongNormal(EdgeB, EdgeA, bFlipNormals, false)
178 Иначе
184   Вызывает EdgeA->PathNext.RemoveAt(0)
188 Записывает в EdgeA->DoneExpand значение ExpandTarget
189 Записывает в EdgeB->DoneExpand значение ExpandTarget
```

<a id="sym-910698"></a>

## FText3DGlyphData::GetVector

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 192 · function

```
FVector FText3DGlyphData::GetVector(const FVector2D Position,const float Height) const
```

AST · строки 192–195

```
194 Возвращает (FVector(0.f, Position.X, Position.Y) * UE::Text3D::Metrics::FontSizeInverse + FVector(Height, 0.0f, 0.0f))
```

<a id="sym-910699"></a>

## FText3DGlyphData::MakeTriangleFanAlongNormal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.cpp, строка 197 · function

```
void FText3DGlyphData::MakeTriangleFanAlongNormal(const FText3DGlyphPartConstPtr & Cap,const FText3DGlyphPartPtr & Normal,const bool bNormalIsCapNext,const bool bSkipLastTriangle)
```

AST · строки 197–214

```
199 Объявляет — TArray<int32>& Path = bNormalIsCapNext ? Normal->PathPrev : Normal->PathNext;
200 Объявляет — const int32 Count = Path.Num() - (bSkipLastTriangle ? 2 : 1);
203 Вызывает AddTriangles(Count)
205 Цикл — for (int32 Index = 0; Index < Count; Index++)
207   Вызывает AddTriangle((bNormalIsCapNext ? Cap->PathNext : Cap->PathPrev)[0], Path[bNormalIsCapNext ? Index + 1 : Index], Path[bNormalIsCapNext ? Index : Index + 1])
213 Вызывает Path.RemoveAt(0, Count)
```

<a id="sym-910700"></a>

## FText3DGlyphData::FText3DGlyphData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 17 · prototype

```
FText3DGlyphData::FText3DGlyphData()
```

[Разбор связанной реализации](symbols-0911.md#sym-910681)

Комментарий исходника

```
Constructor.
@param InGlyph - Glyph that is being created.
```

<a id="sym-910701"></a>

## FText3DGlyphData::GetGlyph

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 19 · function

```
const FText3DGlyph & FText3DGlyphData::GetGlyph() const
```

Границы Ctags · строки 19–22

```
21 Возвращает Glyph
```

<a id="sym-910702"></a>

## FText3DGlyphData::GetGlyph

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 24 · function

```
FText3DGlyph & FText3DGlyphData::GetGlyph()
```

Границы Ctags · строки 24–27

```
26 Возвращает Glyph
```

<a id="sym-910703"></a>

## FText3DGlyphData::SetCurrentGroup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 34 · prototype

```
void FText3DGlyphData::SetCurrentGroup(const EText3DGroupType Type,const float GroupExpandIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910682)

Комментарий исходника

```
Set group that is being created.
@param Type - Group type.
@param GroupExpandIn - Total expand of group (not needed now because intersections are not ready).
```

<a id="sym-910704"></a>

## FText3DGlyphData::PrepareSegment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 42 · prototype

```
void FText3DGlyphData::PrepareSegment(const float PlannedExtrudeIn,const float PlannedExpandIn,const FVector2D NormalStartIn,const FVector2D NormalEndIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910683)

Комментарий исходника

```
Set data needed for bevelling one segment.
@param PlannedExtrudeIn - Extrude.
@param PlannedExpandIn - Expand.
@param NormalStartIn - Normal in the start of segment.
@param NormalEndIn - Normal in the end of segment.
```

<a id="sym-910705"></a>

## FText3DGlyphData::SetTarget

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 48 · prototype

```
void FText3DGlyphData::SetTarget(const float ExtrudeTargetIn,const float ExpandTargetIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910684)

Комментарий исходника

```
Set data for single bevelling in segment (needed for intersections).
@param ExtrudeTargetIn - Extrude.
@param ExpandTargetIn - Expand.
```

<a id="sym-910706"></a>

## FText3DGlyphData::AddVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 50 · prototype

```
int32 FText3DGlyphData::AddVertices(const int32 Count)
```

[Разбор связанной реализации](symbols-0911.md#sym-910685)

<a id="sym-910707"></a>

## FText3DGlyphData::AddVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 51 · prototype

```
int32 FText3DGlyphData::AddVertex(const FText3DGlyphPartConstPtr & Point,const FVector2D TangentX,const FVector & TangentZ,const FVector2D TextureCoordinates={0.f, 0.f})
```

[Разбор связанной реализации](symbols-0911.md#sym-910686)

<a id="sym-910708"></a>

## FText3DGlyphData::AddVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 52 · prototype

```
int32 FText3DGlyphData::AddVertex(const FVector2D Position,const FVector2D TangentX,const FVector & TangentZ,const FVector2D TextureCoordinates={0.f, 0.f})
```

[Разбор связанной реализации](symbols-0911.md#sym-910687)

<a id="sym-910709"></a>

## FText3DGlyphData::AddVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 53 · prototype

```
int32 FText3DGlyphData::AddVertex(const FVector & Position,const FVector & TangentX,const FVector & TangentZ,const FVector2D TextureCoordinates)
```

[Разбор связанной реализации](symbols-0911.md#sym-910688)

<a id="sym-910710"></a>

## FText3DGlyphData::AddTriangles

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 55 · prototype

```
void FText3DGlyphData::AddTriangles(const int32 Count)
```

[Разбор связанной реализации](symbols-0911.md#sym-910689)

<a id="sym-910711"></a>

## FText3DGlyphData::AddTriangle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 56 · prototype

```
void FText3DGlyphData::AddTriangle(const int32 A,const int32 B,const int32 C)
```

[Разбор связанной реализации](symbols-0911.md#sym-910690)

<a id="sym-910712"></a>

## FText3DGlyphData::GetGroupExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 58 · prototype

```
float FText3DGlyphData::GetGroupExpand() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910691)

<a id="sym-910713"></a>

## FText3DGlyphData::GetPlannedExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 60 · prototype

```
float FText3DGlyphData::GetPlannedExtrude() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910692)

<a id="sym-910714"></a>

## FText3DGlyphData::GetPlannedExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 61 · prototype

```
float FText3DGlyphData::GetPlannedExpand() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910693)

<a id="sym-910715"></a>

## FText3DGlyphData::IncreaseDoneExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 66 · prototype

```
void FText3DGlyphData::IncreaseDoneExtrude()
```

[Разбор связанной реализации](symbols-0911.md#sym-910694)

Комментарий исходника

```
Executed after segment was beveled.
```

<a id="sym-910716"></a>

## FText3DGlyphData::ComputeTangentZ

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 68 · prototype

```
FVector FText3DGlyphData::ComputeTangentZ(const FText3DGlyphPartConstPtr & Edge,const float DoneExpand)
```

[Разбор связанной реализации](symbols-0911.md#sym-910695)

<a id="sym-910717"></a>

## FText3DGlyphData::Expanded

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 76 · prototype

```
FVector2D FText3DGlyphData::Expanded(const FText3DGlyphPartConstPtr & Point) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910696)

Комментарий исходника

```
FPart::Expanded for total expand value Data::ExpandTarget.
@param Point - Point for which position should be computed.
@return Computed position.
```

<a id="sym-910718"></a>

## FText3DGlyphData::FillEdge

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 84 · prototype

```
void FText3DGlyphData::FillEdge(const FText3DGlyphPartPtr & Edge,const bool bSkipLastTriangle,bool bFlipNormals=false)
```

[Разбор связанной реализации](symbols-0911.md#sym-910697)

Комментарий исходника

```
Make triangulation of edge along paths of it's vertices (from end of previous triangulation to result of points' expansion). Removes covered points' indices from paths.
@param Edge - Edge that has to be filled.
@param bSkipLastTriangle - Do not create last triangle (furthest from end of previous triangulation).
@param bFlipNormals - Reverse the geometry facing direction.
```

<a id="sym-910719"></a>

## FText3DGlyphData::GetVector

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 118 · prototype

```
FVector FText3DGlyphData::GetVector(const FVector2D Position,const float Height) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910698)

Комментарий исходника

```
Transform position from glyph coordinate system to 3d.
@param Position - Point position.
@param Height - Offset in direction orthogonal to surface of front cap.
@return 3d coordinate.
```

<a id="sym-910720"></a>

## FText3DGlyphData::MakeTriangleFanAlongNormal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphData.h, строка 126 · prototype

```
void FText3DGlyphData::MakeTriangleFanAlongNormal(const FText3DGlyphPartConstPtr & Cap,const FText3DGlyphPartPtr & Normal,const bool bNormalIsCapNext,const bool bSkipLastTriangle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910699)

Комментарий исходника

```
Make triangle fan, called from FData::FillEdge.
@param Cap - Cap of triangle fan.
@param Normal - Point, fan will be created along it's normal.
@param bNormalIsCapNext - Normal is next point after cap or vice versa.
@param bSkipLastTriangle - See FData::FillEdge.
```

<a id="sym-910721"></a>

## FText3DGlyphLoader::FText3DGlyphLoader

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 14 · function

```
FText3DGlyphLoader::FText3DGlyphLoader()
```

AST · строки 14–18

```
15 Инициализирует — : EndIndex(-1) , VertexID(0)
17 Пустое тело функции.
```

<a id="sym-910722"></a>

## FText3DGlyphLoader::GenerateContourList

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 21 · function

```
FText3DGlyphContourNode FText3DGlyphLoader::GenerateContourList(const UE::Text3D::FGlyphOutline & InGlyphOutline)
```

AST · строки 21–44

```
23 Объявляет — FText3DGlyphContourNode Root(/*Contour*/{}, /*CanHaveIntersections*/false, /*Clockwise*/true);
29 Перебор — for (UE::Text3D::FFTOutlineContoursType ContourIndex : InGlyphOutline.Contours)
31   Объявляет — const TOptional<FPolygon2f> Contour = CreateContour(InGlyphOutline, ContourIndex);
32   Если (Contour.IsSet())
34     Вызывает Insert(FText3DGlyphContourNode(Contour, /*CanHaveIntersections*/true, Contour->IsClockwise()), Root)
38 Если (!Root.Children.IsEmpty())
40   Вызывает FixParityAndDivide(Root, false)
43 Возвращает Root
```

<a id="sym-910723"></a>

## FText3DGlyphLoader::FLine::FLine

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 47 · function

```
FText3DGlyphLoader::FLine::FLine(const FVector2D PositionIn)
```

Границы Ctags · строки 47–50

```
49 Пустое тело функции.
```

<a id="sym-910724"></a>

## FText3DGlyphLoader::FLine::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 52 · function

```
void FText3DGlyphLoader::FLine::Add(FText3DGlyphLoader * const Loader)
```

Границы Ctags · строки 52–58

```
54 Если (!Loader->ProcessedContour.Num() || !(Position - Loader->FirstPosition).IsNearlyZero())
56   Вызывает Loader->ProcessedContour.AddHead(FVector2f(Position))
```

<a id="sym-910725"></a>

## FText3DGlyphLoader::FCurve::FCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 60 · function

```
FText3DGlyphLoader::FCurve::FCurve(const bool bLineIn)
```

Границы Ctags · строки 60–73

```
65 Записывает в Loader значение nullptr
67 Записывает в Depth значение 0.0f
68 Записывает в MaxDepth значение 0.0f
69 Записывает в First значение nullptr
70 Записывает в Last значение nullptr
71 Записывает в bFirstSplit значение false
72 Записывает в bLastSplit значение false
```

<a id="sym-910726"></a>

## FText3DGlyphLoader::FCurve::~FCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 75 · function

```
FText3DGlyphLoader::FCurve::~FCurve()
```

Границы Ctags · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-910727"></a>

## FText3DGlyphLoader::FCurve::FPointData::FPointData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 81 · function

```
FText3DGlyphLoader::FCurve::FPointData::FPointData()
```

AST · строки 81–85

```
83 Записывает в T значение 0.0f
84 Записывает в Point значение nullptr
```

<a id="sym-910728"></a>

## FText3DGlyphLoader::FCurve::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 93 · function

```
void FText3DGlyphLoader::FCurve::Add(FText3DGlyphLoader * const LoaderIn)
```

Границы Ctags · строки 93–125

```
95 Записывает в Loader значение LoaderIn
97 Если (bLine)
99   Вызывает FLine(Position(StartT)).Add(Loader)
100   Завершает вызов без значения
103 Записывает в Depth значение 0
105 Объявляет — FPointData Start;
106 Записывает в Start.T значение StartT
107 Записывает в Start.Position значение Position(Start.T)
108 Записывает в Start.Tangent значение Tangent(Start.T)
109 Вызывает Loader->ProcessedContour.AddHead(FVector2f(Start.Position))
110 Записывает в Start.Point значение Loader->ProcessedContour.GetHead()
111 Записывает в First значение Start.Point
112 Записывает в bFirstSplit значение false
114 Объявляет — FPointData End;
115 Записывает в End.T значение EndT
116 Записывает в End.Position значение Position(End.T)
117 Записывает в End.Tangent значение Tangent(End.T)
118 Записывает в End.Point значение nullptr
119 Записывает в Last значение End.Point
120 Записывает в bLastSplit значение false
123 Вызывает ComputeMaxDepth()
124 Вызывает Split(Start, End)
```

<a id="sym-910729"></a>

## FText3DGlyphLoader::FCurve::OnOneLine

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 127 · function

```
bool FText3DGlyphLoader::FCurve::OnOneLine(const FVector2D A,const FVector2D B,const FVector2D C)
```

Границы Ctags · строки 127–130

```
129 Возвращает FMath::IsNearlyZero(FVector2D::CrossProduct((B - A).GetSafeNormal(), (C - A).GetSafeNormal()))
```

<a id="sym-910730"></a>

## FText3DGlyphLoader::FCurve::ComputeMaxDepth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 132 · function

```
void FText3DGlyphLoader::FCurve::ComputeMaxDepth()
```

Границы Ctags · строки 132–152

```
135 Объявляет — const float MinStep = 30.f;
136 Объявляет — const float StepT = 0.333f;
137 Объявляет — float Length = 0.f;
139 Объявляет — FVector2D Prev;
140 Объявляет — FVector2D Current = Position(StartT);
142 Цикл — for (float T = StartT + StepT; T < EndT; T += StepT)
144   Записывает в Prev значение Current
145   Записывает в Current значение Position(T)
147   Обновляет Length операцией += с (Current - Prev).Size()
150 Объявляет — const float MaxStepCount = Length / MinStep;
151 Записывает в MaxDepth значение static_cast<int32>(FMath::Log2(MaxStepCount)) + 1
```

<a id="sym-910731"></a>

## FText3DGlyphLoader::FCurve::Split

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 154 · function

```
void FText3DGlyphLoader::FCurve::Split(const FPointData & Start,const FPointData & End)
```

Границы Ctags · строки 154–169

```
156 Операция — Depth++
157 Объявляет — FPointData Middle;
159 Записывает в Middle.T значение (Start.T + End.T) / 2.f
160 Записывает в Middle.Position значение Position(Middle.T)
161 Записывает в Middle.Tangent значение Tangent(Middle.T)
162 Вызывает Loader->ProcessedContour.InsertNode(FVector2f(Middle.Position), Start.Point)
163 Записывает в Middle.Point значение Start.Point->GetPrevNode()
165 Вызывает CheckPart(Start, Middle)
166 Вызывает UpdateTangent(&Middle)
167 Вызывает CheckPart(Middle, End)
168 Операция — Depth--
```

<a id="sym-910732"></a>

## FText3DGlyphLoader::FCurve::CheckPart

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 171 · function

```
void FText3DGlyphLoader::FCurve::CheckPart(const FPointData & Start,const FPointData & End)
```

Границы Ctags · строки 171–193

```
173 Объявляет — const FVector2D Side = (End.Position - Start.Position).GetSafeNormal();
175 Если ((FVector2D::DotProduct(Side, Start.Tangent) > FText3DGlyphPart::CosMaxAngleSideTangent && FVector2D::DotProduct(Side, End.Tangent) > FText3DGlyphPart::CosMaxAngleSideTangent) || Depth >= MaxDepth)
178   Если (!bFirstSplit && Start.Point == First)
180     Записывает в bFirstSplit значение true
181     Вызывает Split(Start, End)
183   Иначе
183     Если (!bLastSplit && End.Point == Last)
185       Записывает в bLastSplit значение true
186       Вызывает Split(Start, End)
189 Иначе
191   Вызывает Split(Start, End)
```

<a id="sym-910733"></a>

## FText3DGlyphLoader::FCurve::UpdateTangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 195 · function

```
void FText3DGlyphLoader::FCurve::UpdateTangent(FPointData * const Middle)
```

Границы Ctags · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-910734"></a>

## FText3DGlyphLoader::FQuadraticCurve::FQuadraticCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 199 · function

```
FText3DGlyphLoader::FQuadraticCurve::FQuadraticCurve(const FVector2D A,const FVector2D B,const FVector2D C)
```

Границы Ctags · строки 199–206

```
205 Пустое тело функции.
```

<a id="sym-910735"></a>

## FText3DGlyphLoader::FQuadraticCurve::Position

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 208 · function

```
FVector2D FText3DGlyphLoader::FQuadraticCurve::Position(const float T) const
```

Границы Ctags · строки 208–211

```
210 Возвращает E * T * T + 2.f * F * T + G
```

<a id="sym-910736"></a>

## QuadraticCurveTangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 213 · function

```
FVector2D QuadraticCurveTangent(const FVector2D E,const FVector2D F,const float T)
```

AST · строки 213–224

```
215 Объявляет — const FVector2D Result = E * T + F;
217 Если (Result.IsNearlyZero())
220   Возвращает {1.f, 0.f}
223 Возвращает Result
```

<a id="sym-910737"></a>

## FText3DGlyphLoader::FQuadraticCurve::Tangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 226 · function

```
FVector2D FText3DGlyphLoader::FQuadraticCurve::Tangent(const float T)
```

Границы Ctags · строки 226–229

```
228 Возвращает QuadraticCurveTangent(E, F, T).GetSafeNormal()
```

<a id="sym-910738"></a>

## FText3DGlyphLoader::FCubicCurve::FCubicCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 231 · function

```
FText3DGlyphLoader::FCubicCurve::FCubicCurve(const FVector2D A,const FVector2D B,const FVector2D C,const FVector2D D)
```

Границы Ctags · строки 231–246

```
241 Если (!bLine)
243   Записывает в bSharpStart значение G.IsNearlyZero()
244   Записывает в bSharpEnd значение (C - D).IsNearlyZero()
```

<a id="sym-910739"></a>

## FText3DGlyphLoader::FCubicCurve::UpdateTangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 248 · function

```
void FText3DGlyphLoader::FCubicCurve::UpdateTangent(FPointData * const Middle)
```

Границы Ctags · строки 248–256

```
251 Если (bSharpMiddle)
253   Записывает в bSharpMiddle значение false
254   Обновляет Middle->Tangent операцией *= с -1.f
```

<a id="sym-910740"></a>

## FText3DGlyphLoader::FCubicCurve::Position

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 258 · function

```
FVector2D FText3DGlyphLoader::FCubicCurve::Position(const float T) const
```

Границы Ctags · строки 258–261

```
260 Возвращает E * T * T * T + 3.f * F * T * T + 3.f * G * T + H
```

<a id="sym-910741"></a>

## FText3DGlyphLoader::FCubicCurve::Tangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 263 · function

```
FVector2D FText3DGlyphLoader::FCubicCurve::Tangent(const float T)
```

Границы Ctags · строки 263–289

```
265 Объявляет — FVector2D Result;
268 Если (bSharpStart && FMath::IsNearlyEqual(T, StartT))
270   Записывает в Result значение F
272 Иначе
272   Если (bSharpEnd && FMath::IsNearlyEqual(T, EndT))
274     Записывает в Result значение -(E + F)
276   Иначе
278     Записывает в Result значение E * T * T + 2.f * F * T + G
279     Записывает в bSharpMiddle значение Result.IsNearlyZero()
281     Если (bSharpMiddle)
284       Записывает в Result значение QuadraticCurveTangent(F, G, T)
288 Возвращает Result.GetSafeNormal()
```

<a id="sym-910742"></a>

## FText3DGlyphLoader::CreateContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 292 · function

```
TOptional<FPolygon2f> FText3DGlyphLoader::CreateContour(const UE::Text3D::FGlyphOutline & InGlyphOutline,int32 InContourIndex)
```

AST · строки 292–300

```
294 Объявляет — TOptional<FPolygon2f> Contour = ProcessFreetypeOutline(InGlyphOutline, InContourIndex);
295 Если (Contour.IsSet() && RemoveBadPoints(*Contour))
297   Возвращает Contour
299 Возвращает {}
```

<a id="sym-910743"></a>

## FText3DGlyphLoader::ProcessFreetypeOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 302 · function

```
TOptional<FPolygon2f> FText3DGlyphLoader::ProcessFreetypeOutline(const UE::Text3D::FGlyphOutline & InGlyphOutline,int32 InContourIndex)
```

AST · строки 302–428

```
304 Объявляет — const int32 StartIndex = EndIndex + 1;
305 Записывает в EndIndex значение InContourIndex
306 Объявляет — const int32 ContourLength = EndIndex - StartIndex + 1;
308 Если (ContourLength < 3)
310   Возвращает {}
313 Вызывает ProcessedContour.Empty()
315 Объявляет — const FT_Vector* const Points = InGlyphOutline.Points.GetData() + StartIndex;
316 Объявляет — auto ToFVector2D = [Points](const int32 Index) { const FT_Vector Point = Points[Index]; return FVector2D(Point.x, Point.y); };
322 Объявляет — FVector2D Prev;
323 Объявляет — FVector2D Current = ToFVector2D(ContourLength - 1);
324 Объявляет — FVector2D Next = ToFVector2D(0);
325 Объявляет — FVector2D NextNext = ToFVector2D(1);
330 Объявляет — const UE::Text3D::FFTOutlineTagsType* const Tags = InGlyphOutline.Tags.GetData() + StartIndex;
331 Объявляет — auto Tag = [Tags](int32 Index) { return FT_CURVE_TAG(Tags[Index]); };
336 Объявляет — int32 TagPrev = 0;
337 Объявляет — int32 TagCurrent = Tag(ContourLength - 1);
338 Объявляет — int32 TagNext = Tag(0);
341 Объявляет — FVector2D& FirstPositionLocal = FirstPosition;
342 Объявляет — TDoubleLinkedList<FVector2f>& ProcessedContourLocal = ProcessedContour;
343 Объявляет — auto ContourIsBad = [&FirstPositionLocal, &ProcessedContourLocal](const FVector2D Point) { if (ProcessedContourLocal.Num() == 0) { FirstPositionLocal = Point; return false; } return (Point - FVector2D(ProcessedContourLocal.GetHead()->GetValue())).IsNearlyZero(); };
354 Цикл — for (int32 Index = 0; Index < ContourLength; Index++)
356   Объявляет — const int32 NextIndex = (Index + 1) % ContourLength;
358   Записывает в Prev значение Current
359   Записывает в Current значение Next
360   Записывает в Next значение NextNext
361   Записывает в NextNext значение ToFVector2D((NextIndex + 1) % ContourLength)
363   Записывает в TagPrev значение TagCurrent
364   Записывает в TagCurrent значение TagNext
365   Записывает в TagNext значение Tag(NextIndex)
367   Если (TagCurrent == FT_Curve_Tag_On)
369     Если (TagNext == FT_Curve_Tag_Cubic || TagNext == FT_Curve_Tag_Conic)
371       Переходит к следующей итерации — continue;
374     Если (ContourIsBad(Current))
376       Возвращает {}
379     Если (TagNext == FT_Curve_Tag_On && (Current - Next).IsNearlyZero())
381       Переходит к следующей итерации — continue;
384     Вызывает FLine(Current).Add(this)
386   Иначе
386     Если (TagCurrent == FT_Curve_Tag_Conic)
388       Объявляет — FVector2D A;
390       Если (TagPrev == FT_Curve_Tag_On)
392         Если (ContourIsBad(Prev))
394           Возвращает {}
397         Записывает в A значение Prev
399       Иначе
401         Записывает в A значение (Prev + Current) / 2.f
404       Вызывает FQuadraticCurve(A, Current, TagNext == FT_Curve_Tag_Conic ? (Current + Next) / 2.f : Next).Add(this)
406     Иначе
406       Если (TagCurrent == FT_Curve_Tag_Cubic && TagNext == FT_Curve_Tag_Cubic)
408         Если (ContourIsBad(Prev))
410           Возвращает {}
413         Вызывает FCubicCurve(Prev, Current, Next, NextNext).Add(this)
417 Если (ProcessedContour.Num() < 3)
419   Возвращает {}
422 Объявляет — FPolygon2f Contour;
423 Цикл — for (const TDoubleLinkedList<FVector2f>::TDoubleLinkedListNode* Point = ProcessedContour.GetTail(); Point; Point = Point->GetPrevNode())
425   Вызывает Contour.AppendVertex(Point->GetValue())
427 Возвращает Contour
```

<a id="sym-910744"></a>

## FText3DGlyphLoader::ProcessFreetypeOutline::__anon9ef97d700102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 317 · function

```
FText3DGlyphLoader::ProcessFreetypeOutline::__anon9ef97d700102(const int32 Index)
```

Лямбда AST · строки 317–320

```
316 Захват лямбды — [Points]
318 Объявляет — const FT_Vector Point = Points[Index];
319 Возвращает FVector2D(Point.x, Point.y)
```

<a id="sym-910745"></a>

## FText3DGlyphLoader::ProcessFreetypeOutline::__anon9ef97d700202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 332 · function

```
FText3DGlyphLoader::ProcessFreetypeOutline::__anon9ef97d700202(int32 Index)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [Tags]
333 Возвращает FT_CURVE_TAG(Tags[Index])
```

<a id="sym-910746"></a>

## FText3DGlyphLoader::ProcessFreetypeOutline::__anon9ef97d700302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 344 · function

```
FText3DGlyphLoader::ProcessFreetypeOutline::__anon9ef97d700302(const FVector2D Point)
```

Лямбда AST · строки 344–352

```
343 Захват лямбды — [&FirstPositionLocal, &ProcessedContourLocal]
345 Если (ProcessedContourLocal.Num() == 0)
347   Записывает в FirstPositionLocal значение Point
348   Возвращает false
351 Возвращает (Point - FVector2D(ProcessedContourLocal.GetHead()->GetValue())).IsNearlyZero()
```

<a id="sym-910747"></a>

## FText3DGlyphLoader::IsInside

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 431 · function

```
bool FText3DGlyphLoader::IsInside(const FPolygon2f & ContourA,const FPolygon2f & ContourB) const
```

Возвращает результат ContourB.Contains с аргументами ContourA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает ContourB.Contains(ContourA)
```

<a id="sym-910748"></a>

## FText3DGlyphLoader::Insert

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 436 · function

```
void FText3DGlyphLoader::Insert(FText3DGlyphContourNode && NodeA,FText3DGlyphContourNode & NodeB) const
```

AST · строки 436–471

```
438 Цикл — for (int32 ChildBIndex = 0; ChildBIndex < NodeB.Children.Num(); ChildBIndex++)
440   Объявляет — FText3DGlyphContourNode& ChildB = NodeB.Children[ChildBIndex];
442   Если (IsInside(*NodeA.Contour, *ChildB.Contour))
444     Вызывает Insert(MoveTemp(NodeA), ChildB)
445     Завершает вызов без значения
448   Если (IsInside(*ChildB.Contour, *NodeA.Contour))
451     Вызывает NodeA.Children.Add(ChildB)
453     Записывает в ChildB значение NodeA
456     Цикл — for (int32 ChildBSiblingIndex = NodeB.Children.Num() - 1; ChildBSiblingIndex > ChildBIndex; ChildBSiblingIndex--)
458       Объявляет — FText3DGlyphContourNode& ChildBSibling = NodeB.Children[ChildBSiblingIndex];
459       Если (IsInside(*ChildBSibling.Contour, *NodeA.Contour))
461         Вызывает NodeA.Children.Add(ChildBSibling)
462         Вызывает NodeB.Children.RemoveAt(ChildBSiblingIndex)
466     Завершает вызов без значения
470 Вызывает NodeB.Children.Add(MoveTemp(NodeA))
```

<a id="sym-910749"></a>

## FText3DGlyphLoader::FixParityAndDivide

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 473 · function

```
void FText3DGlyphLoader::FixParityAndDivide(FText3DGlyphContourNode & Node,const bool bInClockwise)
```

AST · строки 473–561

```
475 Цикл — for (int32 ChildIndex = 0; ChildIndex < Node.Children.Num(); ChildIndex++)
477   Объявляет — FText3DGlyphContourNode& Child = Node.Children[ChildIndex];
480   Если (!Child.bCanHaveIntersections)
482     Вызывает FixParityAndDivide(Child, !bInClockwise)
483     Переходит к следующей итерации — continue;
487   Если (Child.bClockwise != bInClockwise)
489     Вызывает Child.Contour->Reverse()
490     Записывает в Child.bClockwise значение bInClockwise
493   Объявляет — FText3DGlyphArrangement Arrangement = MakeArrangement(*Child.Contour);
494   Вызывает Junctions.Reset()
497   Если (!FindJunction(Arrangement))
500     Вызывает FixParityAndDivide(Child, !bInClockwise)
501     Переходит к следующей итерации — continue;
505   Объявляет — FText3DGlyphContourNode RemovedChildNode = MoveTemp(Child);
506   Вызывает Node.Children.RemoveAt(ChildIndex--)
509   Вызывает DividedContourIDs.Reset()
511   Объявляет — FText3DGlyphContourNode RootForDetaching({}, /*CanHaveIntersections*/false, Node.bClockwise);
513   Объявляет — const TArray<FVector2f> InitialVertices = CopyVertices(Arrangement);
515   Объявляет — bool bAddPoint = true;
516   Цикл с условием — while (bAddPoint)
518     Вызывает AddPoint(Arrangement)
520     Если (VertexID == -1)
523       Записывает в VertexID значение Junctions.Last()
524       Вызывает DetachBadContour()
526     Иначе
528       Объявляет — const int32 RepeatedJunctionIndex = Junctions.Find(VertexID);
529       Если (RepeatedJunctionIndex == INDEX_NONE)
531         Переходит к следующей итерации — continue;
535       Вызывает DetachFinishedContour(RepeatedJunctionIndex, InitialVertices, RootForDetaching)
539     Если (Junctions.Num() == 0 && !Arrangement.Graph.IsJunctionVertex(VertexID))
541       Если (!FindJunction(Arrangement))
544         Если (!FindRegular(Arrangement))
547           Записывает в bAddPoint значение false
549         Иначе
552           Вызывает AddPoint(Arrangement, true)
558   Вызывает RemoveUnneededNodes(RootForDetaching)
559   Вызывает MergeRootForDetaching(MoveTemp(RemovedChildNode), RootForDetaching, Node)
```

<a id="sym-910750"></a>

## FText3DGlyphLoader::IsBadNormal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 563 · function

```
bool FText3DGlyphLoader::IsBadNormal(const FPolygon2f & InContour,const int32 InPoint) const
```

AST · строки 563–569

```
565 Объявляет — FVector2f ToPrev;
566 Объявляет — FVector2f ToNext;
567 Вызывает InContour.NeighbourVectors(InPoint, ToPrev, ToNext, /*Normalize*/true)
568 Возвращает FMath::IsNearlyZero(1.0f - FVector2D::DotProduct(FVector2D(ToPrev), FVector2D(ToNext)))
```

<a id="sym-910751"></a>

## FText3DGlyphLoader::MergedWithNext

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 571 · function

```
bool FText3DGlyphLoader::MergedWithNext(const FPolygon2f & InContour,const int32 Point) const
```

AST · строки 571–576

```
573 Объявляет — const int32 Current = Point;
574 Объявляет — const int32 Next = (Point + 1) % InContour.VertexCount();
575 Возвращает FVector2D(InContour[Next] - InContour[Current]).IsNearlyZero()
```

<a id="sym-910752"></a>

## FText3DGlyphLoader::RemoveBadPoints

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 578 · function

```
bool FText3DGlyphLoader::RemoveBadPoints(FPolygon2f & InOutContour) const
```

AST · строки 578–612

```
580 Объявляет — int32 VertexCount = InOutContour.VertexCount();
581 Объявляет — int32 CheckVertexIndex = 0;
582 Объявляет — int32 ConsecutiveCleanVertices = 0;
584 Цикл с условием — while (ConsecutiveCleanVertices < VertexCount)
586   Если (IsBadNormal(InOutContour, CheckVertexIndex) || MergedWithNext(InOutContour, CheckVertexIndex))
588     Вызывает InOutContour.RemoveVertex(CheckVertexIndex)
591     Записывает в VertexCount значение InOutContour.VertexCount()
592     Если (VertexCount < 4)
594       Возвращает false
599     Записывает в CheckVertexIndex значение CheckVertexIndex % VertexCount
602     Записывает в ConsecutiveCleanVertices значение 0
604   Иначе
607     Операция — ConsecutiveCleanVertices++
608     Записывает в CheckVertexIndex значение (CheckVertexIndex + 1) % VertexCount
611 Возвращает true
```

<a id="sym-910753"></a>

## FText3DGlyphLoader::MakeArrangement

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 614 · function

```
FText3DGlyphArrangement FText3DGlyphLoader::MakeArrangement(const FPolygon2f & InContour)
```

AST · строки 614–628

```
616 Объявляет — FAxisAlignedBox2f Box = FAxisAlignedBox2f::Empty();
617 Перебор — for (const FVector2f& Vertex : InContour.GetVertices())
619   Вызывает Box.Contain(Vertex)
622 Объявляет — FText3DGlyphArrangement Arrangement(Box);
623 Перебор — for (FSegment2f Edge : InContour.Segments())
625   Вызывает Arrangement.Insert(Edge)
627 Возвращает Arrangement
```

<a id="sym-910754"></a>

## FText3DGlyphLoader::FindJunction

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 630 · function

```
bool FText3DGlyphLoader::FindJunction(const FText3DGlyphArrangement & InArrangement)
```

AST · строки 630–642

```
632 Цикл — for (int32 VID = 0; VID < InArrangement.Graph.MaxVertexID(); VID++)
634   Если (InArrangement.Graph.IsJunctionVertex(VID))
636     Записывает в VertexID значение VID
637     Возвращает true
640 Записывает в VertexID значение -1
641 Возвращает false
```

<a id="sym-910755"></a>

## FText3DGlyphLoader::FindRegular

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 644 · function

```
bool FText3DGlyphLoader::FindRegular(const FText3DGlyphArrangement & InArrangement)
```

AST · строки 644–657

```
646 Цикл — for (int32 VID = 0; VID < InArrangement.Graph.MaxVertexID(); VID++)
648   Если (InArrangement.Graph.IsRegularVertex(VID))
650     Записывает в VertexID значение VID
651     Возвращает true
655 Записывает в VertexID значение -1
656 Возвращает false
```

<a id="sym-910756"></a>

## FText3DGlyphLoader::CopyVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 659 · function

```
TArray<FVector2f> FText3DGlyphLoader::CopyVertices(const FText3DGlyphArrangement & InArrangement) const
```

AST · строки 659–672

```
661 Объявляет — TArray<FVector2f> Vertices;
662 Объявляет — const int32 MaxVID = InArrangement.Graph.MaxVertexID();
663 Вызывает Vertices.Reserve(MaxVID)
665 Цикл — for (int32 VID = 0; VID < MaxVID; VID++)
667   Объявляет — const FVector2d Vertex = InArrangement.Graph.GetVertex(VID);
668   Вызывает Vertices.Add({static_cast<float>(Vertex.X), static_cast<float>(Vertex.Y)})
671 Возвращает Vertices
```

<a id="sym-910757"></a>

## FText3DGlyphLoader::DetachBadContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 674 · function

```
void FText3DGlyphLoader::DetachBadContour()
```

AST · строки 674–678

```
676 Объявляет — const int32 JunctionIndexInContour = FindStartOfDetachedContour(Junctions.Num() - 1);
677 Вызывает RemoveDetachedContourFromPath(JunctionIndexInContour)
```

<a id="sym-910758"></a>

## FText3DGlyphLoader::DetachFinishedContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 680 · function

```
void FText3DGlyphLoader::DetachFinishedContour(const int32 RepeatedJunctionIndex,const TArray<FVector2f> & InitialVertices,FText3DGlyphContourNode & RootForDetaching)
```

AST · строки 680–693

```
682 Объявляет — const int32 JunctionIndexInContour = FindStartOfDetachedContour(RepeatedJunctionIndex);
685 Объявляет — FPolygon2f FinishedContour;
686 Цикл — for (int32 ID = JunctionIndexInContour; ID < DividedContourIDs.Num(); ID++)
688   Вызывает FinishedContour.AppendVertex(InitialVertices[DividedContourIDs[ID]])
691 Вызывает RemoveDetachedContourFromPath(JunctionIndexInContour)
692 Вызывает Insert(FText3DGlyphContourNode(FinishedContour, /*CanHaveIntersections*/false, FinishedContour.IsClockwise()), RootForDetaching)
```

<a id="sym-910759"></a>

## FText3DGlyphLoader::FindStartOfDetachedContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 695 · function

```
int32 FText3DGlyphLoader::FindStartOfDetachedContour(const int32 RepeatedJunctionIndex)
```

AST · строки 695–702

```
698 Вызывает Junctions.SetNum(RepeatedJunctionIndex)
700 Объявляет — const int32 JunctionIndexInContour = DividedContourIDs.Find(VertexID);
701 Возвращает JunctionIndexInContour
```

<a id="sym-910760"></a>

## FText3DGlyphLoader::RemoveDetachedContourFromPath

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 704 · function

```
void FText3DGlyphLoader::RemoveDetachedContourFromPath(const int32 JunctionIndexInContour)
```

Передаёт управление DividedContourIDs.SetNum с аргументами JunctionIndexInContour. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает DividedContourIDs.SetNum(JunctionIndexInContour)
```

<a id="sym-910761"></a>

## FText3DGlyphLoader::AddPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 709 · function

```
void FText3DGlyphLoader::AddPoint(FText3DGlyphArrangement & InArrangement,const bool bForceJunction)
```

AST · строки 709–735

```
711 Вызывает DividedContourIDs.Add(VertexID)
712 Объявляет — int32 OutgoingEdge = 0;
714 Если (InArrangement.Graph.IsJunctionVertex(VertexID) || bForceJunction)
716   Вызывает Junctions.Add(VertexID)
718   Записывает в OutgoingEdge значение FindOutgoing(InArrangement, Junctions.Last())
720 Иначе
720   Если (InArrangement.Graph.IsVertex(VertexID))
723     Записывает в OutgoingEdge значение *InArrangement.Graph.VtxEdgesItr(VertexID).begin()
725   Иначе
728     Записывает в VertexID значение -1
729     Завершает вызов без значения
733 Записывает в VertexID значение GetOtherEdgeVertex(InArrangement, OutgoingEdge, VertexID)
734 Вызывает InArrangement.Graph.RemoveEdge(OutgoingEdge, true)
```

<a id="sym-910762"></a>

## FText3DGlyphLoader::RemoveUnneededNodes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 737 · function

```
void FText3DGlyphLoader::RemoveUnneededNodes(FText3DGlyphContourNode & Node) const
```

AST · строки 737–752

```
739 Цикл — for (int32 ChildIndex = 0; ChildIndex < Node.Children.Num();)
741   Объявляет — FText3DGlyphContourNode& Child = Node.Children[ChildIndex];
742   Если (Child.bClockwise == Node.bClockwise)
744     Вызывает Node.Children.RemoveAt(ChildIndex)
746   Иначе
748     Операция — ChildIndex++
749     Вызывает RemoveUnneededNodes(Child)
```

<a id="sym-910763"></a>

## FText3DGlyphLoader::MergeRootForDetaching

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 754 · function

```
void FText3DGlyphLoader::MergeRootForDetaching(FText3DGlyphContourNode && RemovedNode,FText3DGlyphContourNode & RootForDetaching,FText3DGlyphContourNode & RemovedNodeParent) const
```

AST · строки 754–766

```
756 Перебор — for (FText3DGlyphContourNode& Child : RemovedNode.Children)
758   Вызывает Insert(MoveTemp(Child), RootForDetaching)
760 Вызывает RemovedNode.Children.Reset()
762 Перебор — for (FText3DGlyphContourNode& Child : RootForDetaching.Children)
764   Вызывает RemovedNodeParent.Children.Add(Child)
```

<a id="sym-910764"></a>

## FText3DGlyphLoader::IsOutgoing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 768 · function

```
bool FText3DGlyphLoader::IsOutgoing(const FText3DGlyphArrangement & InArrangement,const int32 Junction,const int32 EID) const
```

AST · строки 768–771

```
770 Возвращает (InArrangement.Graph.GetEdgeV(EID).A == Junction) == InArrangement.Directions[EID]
```

<a id="sym-910765"></a>

## FText3DGlyphLoader::FindOutgoing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 773 · function

```
int32 FText3DGlyphLoader::FindOutgoing(const FText3DGlyphArrangement & InArrangement,const int32 Junction) const
```

AST · строки 773–795

```
776 Объявляет — TArray<int32> Edges;
777 Вызывает SortedVtxEdges(InArrangement, Junction, Edges)
779 Объявляет — int32 Current = 0;
780 Объявляет — int32 Next = Edges[0];
782 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < Edges.Num(); EdgeIndex++)
784   Записывает в Current значение Next
785   Записывает в Next значение Edges[(EdgeIndex + 1) % Edges.Num()]
788   Если (!IsOutgoing(InArrangement, Junction, Current) && IsOutgoing(InArrangement, Junction, Next))
790     Возвращает Next
794 Возвращает Edges[0]
```

<a id="sym-910766"></a>

## FText3DGlyphLoader::GetOtherEdgeVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 797 · function

```
int32 FText3DGlyphLoader::GetOtherEdgeVertex(const FText3DGlyphArrangement & InArrangement,const int32 EID,const int32 VID) const
```

AST · строки 797–801

```
799 Объявляет — const FIndex2i Edge = InArrangement.Graph.GetEdgeV(EID);
800 Возвращает (Edge.A == VID) ? Edge.B : ((Edge.B == VID) ? Edge.A : FDynamicGraph::InvalidID)
```

<a id="sym-910767"></a>

## FText3DGlyphLoader::SortedVtxEdges

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 803 · function

```
void FText3DGlyphLoader::SortedVtxEdges(const FText3DGlyphArrangement & InArrangement,const int32 VID,TArray<int32> & Sorted) const
```

AST · строки 803–820

```
805 Вызывает Sorted.Reserve(InArrangement.Graph.GetVtxEdgeCount(VID))
807 Перебор — for (int32 EID : InArrangement.Graph.VtxEdgesItr(VID))
809   Вызывает Sorted.Add(EID)
812 Объявляет — const FVector2d V = InArrangement.Graph.GetVertex(VID);
813 Вызывает Algo::SortBy(Sorted, [&](int32 EID) { const int32 NbrVID = GetOtherEdgeVertex(InArrangement, EID, VID); const FVector2d D = InArrangement.Graph.GetVertex(NbrVID) - V; return TMathUtil<double>::Atan2Positive(D.Y, D.X); })
```

<a id="sym-910768"></a>

## FText3DGlyphLoader::SortedVtxEdges::__anon9ef97d700402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.cpp, строка 815 · function

```
FText3DGlyphLoader::SortedVtxEdges::__anon9ef97d700402(int32 EID)
```

Лямбда AST · строки 815–819

```
814 Захват лямбды — [&]
816 Объявляет — const int32 NbrVID = GetOtherEdgeVertex(InArrangement, EID, VID);
817 Объявляет — const FVector2d D = InArrangement.Graph.GetVertex(NbrVID) - V;
818 Возвращает TMathUtil<double>::Atan2Positive(D.Y, D.X)
```

<a id="sym-910769"></a>

## FText3DGlyphLoader::FText3DGlyphLoader

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 24 · prototype

```
FText3DGlyphLoader::FText3DGlyphLoader()
```

[Разбор связанной реализации](symbols-0911.md#sym-910721)

<a id="sym-910770"></a>

## FText3DGlyphLoader::GenerateContourList

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 27 · prototype

```
FText3DGlyphContourNode FText3DGlyphLoader::GenerateContourList(const UE::Text3D::FGlyphOutline & InGlyphOutline)
```

[Разбор связанной реализации](symbols-0911.md#sym-910722)

<a id="sym-910771"></a>

## FText3DGlyphLoader::FLine::FLine

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 34 · prototype

```
FText3DGlyphLoader::FLine::FLine(const FVector2D PositionIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910723)

<a id="sym-910772"></a>

## FText3DGlyphLoader::FLine::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 35 · prototype

```
void FText3DGlyphLoader::FLine::Add(FText3DGlyphLoader * const Loader)
```

[Разбор связанной реализации](symbols-0911.md#sym-910724)

<a id="sym-910773"></a>

## FText3DGlyphLoader::FCurve::FCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 44 · prototype

```
FText3DGlyphLoader::FCurve::FCurve(const bool bLineIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910725)

<a id="sym-910774"></a>

## FText3DGlyphLoader::FCurve::~FCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 45 · prototype

```
FText3DGlyphLoader::FCurve::~FCurve()
```

[Разбор связанной реализации](symbols-0911.md#sym-910726)

<a id="sym-910775"></a>

## FText3DGlyphLoader::FCurve::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 47 · prototype

```
void FText3DGlyphLoader::FCurve::Add(FText3DGlyphLoader * const LoaderIn)
```

[Разбор связанной реализации](symbols-0911.md#sym-910728)

<a id="sym-910776"></a>

## FText3DGlyphLoader::FCurve::OnOneLine

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 60 · prototype

```
bool FText3DGlyphLoader::FCurve::OnOneLine(const FVector2D A,const FVector2D B,const FVector2D C)
```

[Разбор связанной реализации](symbols-0911.md#sym-910729)

Комментарий исходника

```
Check if 3 points are on one line.
@param A - Point A.
@param B - Point B.
@param C - Point C.
@return Are points on one line?
```

<a id="sym-910777"></a>

## FText3DGlyphLoader::FCurve::ComputeMaxDepth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 85 · prototype

```
void FText3DGlyphLoader::FCurve::ComputeMaxDepth()
```

[Разбор связанной реализации](symbols-0911.md#sym-910730)

Комментарий исходника

```
Compute max depth (depends on curve length, step is fixed).
```

<a id="sym-910778"></a>

## FText3DGlyphLoader::FCurve::Split

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 86 · prototype

```
void FText3DGlyphLoader::FCurve::Split(const FPointData & Start,const FPointData & End)
```

[Разбор связанной реализации](symbols-0911.md#sym-910731)

<a id="sym-910779"></a>

## FText3DGlyphLoader::FCurve::CheckPart

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 87 · prototype

```
void FText3DGlyphLoader::FCurve::CheckPart(const FPointData & Start,const FPointData & End)
```

[Разбор связанной реализации](symbols-0911.md#sym-910732)

<a id="sym-910780"></a>

## FText3DGlyphLoader::FCurve::UpdateTangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 88 · prototype

```
void FText3DGlyphLoader::FCurve::UpdateTangent(FPointData * const Middle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910733)

<a id="sym-910781"></a>

## FText3DGlyphLoader::FCurve::Position

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 90 · prototype

```
FVector2D FText3DGlyphLoader::FCurve::Position(const float T) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910782"></a>

## FText3DGlyphLoader::FCurve::Tangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 91 · prototype

```
FVector2D FText3DGlyphLoader::FCurve::Tangent(const float T)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-910783"></a>

## FText3DGlyphLoader::FQuadraticCurve::FQuadraticCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 97 · prototype

```
FText3DGlyphLoader::FQuadraticCurve::FQuadraticCurve(const FVector2D A,const FVector2D B,const FVector2D C)
```

[Разбор связанной реализации](symbols-0911.md#sym-910734)

<a id="sym-910784"></a>

## FText3DGlyphLoader::FQuadraticCurve::Position

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 105 · prototype

```
FVector2D FText3DGlyphLoader::FQuadraticCurve::Position(const float T) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910735)

<a id="sym-910785"></a>

## FText3DGlyphLoader::FQuadraticCurve::Tangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 106 · prototype

```
FVector2D FText3DGlyphLoader::FQuadraticCurve::Tangent(const float T)
```

[Разбор связанной реализации](symbols-0911.md#sym-910737)

<a id="sym-910786"></a>

## FText3DGlyphLoader::FCubicCurve::FCubicCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 112 · prototype

```
FText3DGlyphLoader::FCubicCurve::FCubicCurve(const FVector2D A,const FVector2D B,const FVector2D C,const FVector2D D)
```

[Разбор связанной реализации](symbols-0911.md#sym-910738)

<a id="sym-910787"></a>

## FText3DGlyphLoader::FCubicCurve::UpdateTangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 126 · prototype

```
void FText3DGlyphLoader::FCubicCurve::UpdateTangent(FPointData * const Middle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910739)

<a id="sym-910788"></a>

## FText3DGlyphLoader::FCubicCurve::Position

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 128 · prototype

```
FVector2D FText3DGlyphLoader::FCubicCurve::Position(const float t) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910740)

<a id="sym-910789"></a>

## FText3DGlyphLoader::FCubicCurve::Tangent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 129 · prototype

```
FVector2D FText3DGlyphLoader::FCubicCurve::Tangent(const float t)
```

[Разбор связанной реализации](symbols-0911.md#sym-910741)

<a id="sym-910790"></a>

## FText3DGlyphLoader::CreateContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 143 · prototype

```
TOptional<FPolygon2f> FText3DGlyphLoader::CreateContour(const UE::Text3D::FGlyphOutline & InGlyphOutline,int32 InContourIndex)
```

[Разбор связанной реализации](symbols-0911.md#sym-910742)

<a id="sym-910791"></a>

## FText3DGlyphLoader::ProcessFreetypeOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 144 · prototype

```
TOptional<FPolygon2f> FText3DGlyphLoader::ProcessFreetypeOutline(const UE::Text3D::FGlyphOutline & InGlyphOutline,int32 InContourIndex)
```

[Разбор связанной реализации](symbols-0911.md#sym-910743)

<a id="sym-910792"></a>

## FText3DGlyphLoader::IsInside

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 152 · prototype

```
bool FText3DGlyphLoader::IsInside(const FPolygon2f & ContourA,const FPolygon2f & ContourB) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910747)

Комментарий исходника

```
Checks if ContourA is inside ContourB.
@param ContourA
@param ContourB
```

<a id="sym-910793"></a>

## FText3DGlyphLoader::Insert

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 159 · prototype

```
void FText3DGlyphLoader::Insert(FText3DGlyphContourNode && NodeA,FText3DGlyphContourNode & NodeB) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910748)

Комментарий исходника

```
Insert NodeA inside NodeB.
@param NodeA
@param NodeB
```

<a id="sym-910794"></a>

## FText3DGlyphLoader::FixParityAndDivide

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 165 · prototype

```
void FText3DGlyphLoader::FixParityAndDivide(FText3DGlyphContourNode & Node,const bool bInClockwise)
```

[Разбор связанной реализации](symbols-0911.md#sym-910749)

Комментарий исходника

```
Reverse contour if it's initial parity differs from the one it should have, find self-intersections and, if found, divide to contours without self-intersections.
@param Node - Function is called recursively to fix all contours inside Node->Contour.
@param bInClockwise - The parity that contours listed in Node->Nodes should have.
```

<a id="sym-910795"></a>

## FText3DGlyphLoader::RemoveBadPoints

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 167 · prototype

```
bool FText3DGlyphLoader::RemoveBadPoints(FPolygon2f & InOutContour) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910752)

<a id="sym-910796"></a>

## FText3DGlyphLoader::IsBadNormal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 169 · prototype

```
bool FText3DGlyphLoader::IsBadNormal(const FPolygon2f & InContour,const int32 InPoint) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910750)

<a id="sym-910797"></a>

## FText3DGlyphLoader::MergedWithNext

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 170 · prototype

```
bool FText3DGlyphLoader::MergedWithNext(const FPolygon2f & InContour,const int32 Point) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910751)

<a id="sym-910798"></a>

## FText3DGlyphLoader::MakeArrangement

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 172 · prototype

```
FText3DGlyphArrangement FText3DGlyphLoader::MakeArrangement(const FPolygon2f & InContour)
```

[Разбор связанной реализации](symbols-0911.md#sym-910753)

<a id="sym-910799"></a>

## FText3DGlyphLoader::FindJunction

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 177 · prototype

```
bool FText3DGlyphLoader::FindJunction(const FText3DGlyphArrangement & InArrangement)
```

[Разбор связанной реализации](symbols-0911.md#sym-910754)

Комментарий исходника

```
Find vertex that belongs to more then 2 edges and write it's ID to VertexID member.
@return Was such vertex found?
```

<a id="sym-910800"></a>

## FText3DGlyphLoader::FindRegular

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 182 · prototype

```
bool FText3DGlyphLoader::FindRegular(const FText3DGlyphArrangement & InArrangement)
```

[Разбор связанной реализации](symbols-0911.md#sym-910755)

Комментарий исходника

```
Find vertex that belongs to 2 edges and write it's ID to VertexID member.
@return Was such vertex found?
```

<a id="sym-910801"></a>

## FText3DGlyphLoader::CopyVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 183 · prototype

```
TArray<FVector2f> FText3DGlyphLoader::CopyVertices(const FText3DGlyphArrangement & InArrangement) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910756)

<a id="sym-910802"></a>

## FText3DGlyphLoader::DetachBadContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 188 · prototype

```
void FText3DGlyphLoader::DetachBadContour()
```

[Разбор связанной реализации](symbols-0911.md#sym-910757)

Комментарий исходника

```
Separate bad contour (the one that is not a closed loop) from path.
```

<a id="sym-910803"></a>

## FText3DGlyphLoader::DetachFinishedContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 195 · prototype

```
void FText3DGlyphLoader::DetachFinishedContour(const int32 RepeatedJunctionIndex,const TArray<FVector2f> & InitialVertices,FText3DGlyphContourNode & RootForDetaching)
```

[Разбор связанной реализации](symbols-0911.md#sym-910758)

Комментарий исходника

```
Separate closed loop from path.
@param RepeatedJunctionIndex - Index of start (and end) of loop in list of junctions.
@param InitialVertices - Previously copied graph vertices.
@param RootForDetaching - Separate root node for detaching.
```

<a id="sym-910804"></a>

## FText3DGlyphLoader::FindStartOfDetachedContour

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 202 · prototype

```
int32 FText3DGlyphLoader::FindStartOfDetachedContour(const int32 RepeatedJunctionIndex)
```

[Разбор связанной реализации](symbols-0911.md#sym-910759)

Комментарий исходника

```
Find start of contour that is detached, remove it from list of junctions.
@param RepeatedJunctionIndex - Index of start (and end) of loop in list of junctions.
@return Index in path of first (and last) vertex of loop.
```

<a id="sym-910805"></a>

## FText3DGlyphLoader::RemoveDetachedContourFromPath

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 207 · prototype

```
void FText3DGlyphLoader::RemoveDetachedContourFromPath(const int32 JunctionIndexInContour)
```

[Разбор связанной реализации](symbols-0911.md#sym-910760)

Комментарий исходника

```
Remove separated contour from path.
@param JunctionIndexInContour - Index in path of first (and last) vertex of loop.
```

<a id="sym-910806"></a>

## FText3DGlyphLoader::AddPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 214 · prototype

```
void FText3DGlyphLoader::AddPoint(FText3DGlyphArrangement & InArrangement,const bool bForceJunction=false)
```

[Разбор связанной реализации](symbols-0911.md#sym-910761)

Комментарий исходника

```
Add vertex to path
@param InArrangement the arrangement to query
@param bForceJunction - Needed for separating last loop, it has no junctions so any other vertex has to be treated as one.
```

<a id="sym-910807"></a>

## FText3DGlyphLoader::RemoveUnneededNodes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 220 · prototype

```
void FText3DGlyphLoader::RemoveUnneededNodes(FText3DGlyphContourNode & Node) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910762)

Комментарий исходника

```
Check what nodes have same parity as their parents and remove them, they cover the area that already is covered by parent.
@param Node - Processed node.
```

<a id="sym-910808"></a>

## FText3DGlyphLoader::MergeRootForDetaching

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 228 · prototype

```
void FText3DGlyphLoader::MergeRootForDetaching(FText3DGlyphContourNode && RemovedNode,FText3DGlyphContourNode & RootForDetaching,FText3DGlyphContourNode & RemovedNodeParent) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910763)

Комментарий исходника

```
Merge separate root to regular one.
@param RemovedNode - Contour that was divided.
@param RootForDetaching - Separate root that stores result of division.
@param RemovedNodeParent - Parent of contour that was divided.
```

<a id="sym-910809"></a>

## FText3DGlyphLoader::FindOutgoing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 235 · prototype

```
int32 FText3DGlyphLoader::FindOutgoing(const FText3DGlyphArrangement & InArrangement,const int32 Junction) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910765)

Комментарий исходника

```
Choose next path direction in junction vertex.
@param Junction - Vertex ID of junction.
@return Edge ID of chosen direction.
```

<a id="sym-910810"></a>

## FText3DGlyphLoader::IsOutgoing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 236 · prototype

```
bool FText3DGlyphLoader::IsOutgoing(const FText3DGlyphArrangement & InArrangement,const int32 Junction,const int32 EID) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910764)

<a id="sym-910811"></a>

## FText3DGlyphLoader::GetOtherEdgeVertex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 239 · prototype

```
int32 FText3DGlyphLoader::GetOtherEdgeVertex(const FText3DGlyphArrangement & InArrangement,const int32 EID,const int32 VID) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910766)

Комментарий исходника

```
Copied from FDynamicGraph2d because it's private there
```

<a id="sym-910812"></a>

## FText3DGlyphLoader::SortedVtxEdges

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphLoader.h, строка 242 · prototype

```
void FText3DGlyphLoader::SortedVtxEdges(const FText3DGlyphArrangement & InArrangement,const int32 VID,TArray<int32> & Sorted) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910767)

Комментарий исходника

```
Fixed version of FDynamicGraph2d::SortedVtxEdges
```

<a id="sym-910813"></a>

## FText3DGlyphMeshBuilder::CreateMeshes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 14 · function

```
void FText3DGlyphMeshBuilder::CreateMeshes(const FText3DGlyphContourNode & InRoot,const float InExtrude,const float InBevel,const EText3DBevelType InBevelType,const int32 InBevelSegments,const bool bInOutline,const float InOutlineExpand,const EText3DOutlineType InOutlineType)
```

AST · строки 14–32

```
16 Вызывает CreateFrontMesh(InRoot, bInOutline, InOutlineExpand, InOutlineType)
18 Если (Contours.Num() == 0)
20   Завершает вызов без значения
23 Объявляет — const bool bFlipNormals = FMath::Sign(Data.GetPlannedExpand()) < 0;
24 Объявляет — const float BevelLocal = bInOutline ? 0.f : InBevel;
26 Если (!bInOutline)
28   Вызывает CreateBevelMesh(BevelLocal, InBevelType, InBevelSegments)
31 Вызывает CreateExtrudeMesh(InExtrude, BevelLocal, InBevelType, bFlipNormals)
```

<a id="sym-910814"></a>

## FText3DGlyphMeshBuilder::SetFrontAndBevelTextureCoordinates

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 34 · function

```
void FText3DGlyphMeshBuilder::SetFrontAndBevelTextureCoordinates(const float Bevel)
```

AST · строки 34–87

```
36 Объявляет — EText3DGroupType GroupType = FMath::IsNearlyZero(Bevel) ? EText3DGroupType::Front : EText3DGroupType::Bevel;
37 Объявляет — int32 GroupIndex = static_cast<int32>(GroupType);
39 Объявляет — FBox2f Box;
40 Объявляет — TText3DGroupList& Groups = Data.GetGlyph().GetGroups();
42 Объявляет — const int32 FirstVertex = Groups[GroupIndex].FirstVertex;
43 Объявляет — const int32 LastVertex = Groups[GroupIndex + 1].FirstVertex;
45 Объявляет — TVertexAttributesConstRef<FVector3f> Positions = Data.GetGlyph().GetStaticMeshAttributes().GetVertexPositions();
47 Объявляет — const FVector3f& FirstPosition = Positions[FVertexID(FirstVertex)];
48 Объявляет — const FVector2f PositionFlat = { FirstPosition.Y, FirstPosition.Z };
50 Записывает в Box.Min значение PositionFlat
51 Записывает в Box.Max значение PositionFlat
54 Цикл — for (int32 VertexIndex = FirstVertex + 1; VertexIndex < LastVertex; VertexIndex++)
56   Объявляет — const FVector3f& Position = Positions[FVertexID(VertexIndex)];
58   Записывает в Box.Min.X значение FMath::Min(Box.Min.X, Position.Y)
59   Записывает в Box.Min.Y значение FMath::Min(Box.Min.Y, Position.Z)
60   Записывает в Box.Max.X значение FMath::Max(Box.Max.X, Position.Y)
61   Записывает в Box.Max.Y значение FMath::Max(Box.Max.Y, Position.Z)
64 Объявляет — FStaticMeshAttributes& StaticMeshAttributes = Data.GetGlyph().GetStaticMeshAttributes();
65 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = StaticMeshAttributes.GetVertexPositions();
66 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = StaticMeshAttributes.GetVertexInstanceUVs();
68 Объявляет — auto SetTextureCoordinates = [Groups, VertexPositions, VertexInstanceUVs, &Box](const EText3DGroupType Type) { const int32 TypeFirstVertex = Groups[static_cast<int32>(Type)].FirstVertex; const int32 TypeLastVertex = Groups[static_cast<int32>(Type) + 1].FirstVertex; for (int32 Index = TypeFirstVertex; Index < TypeLastVertex; Index++) { const FVector Position = (FVector)VertexPositions[FVertexID(Index)]; const FVector2f TextureCoordinate = (FVector2f(Position.Y, Position.Z) - Box.Min) / Box.Max; VertexInstanceUVs[FVertexInstanceID(Index)] = { TextureCoordinate.X, 1.f - TextureCoordinate.Y }; } };
81 Вызывает SetTextureCoordinates(EText3DGroupType::Front)
83 Если (!FMath::IsNearlyZero(Bevel))
85   Вызывает SetTextureCoordinates(EText3DGroupType::Bevel)
```

<a id="sym-910815"></a>

## FText3DGlyphMeshBuilder::SetFrontAndBevelTextureCoordinates::__anon722a630d0102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 69 · function

```
FText3DGlyphMeshBuilder::SetFrontAndBevelTextureCoordinates::__anon722a630d0102(const EText3DGroupType Type)
```

Лямбда AST · строки 69–79

```
68 Захват лямбды — [Groups, VertexPositions, VertexInstanceUVs, &Box]
70 Объявляет — const int32 TypeFirstVertex = Groups[static_cast<int32>(Type)].FirstVertex;
71 Объявляет — const int32 TypeLastVertex = Groups[static_cast<int32>(Type) + 1].FirstVertex;
73 Цикл — for (int32 Index = TypeFirstVertex; Index < TypeLastVertex; Index++)
75   Объявляет — const FVector Position = (FVector)VertexPositions[FVertexID(Index)];
76   Объявляет — const FVector2f TextureCoordinate = (FVector2f(Position.Y, Position.Z) - Box.Min) / Box.Max;
77   Записывает в VertexInstanceUVs[FVertexInstanceID(Index)] значение { TextureCoordinate.X, 1.f - TextureCoordinate.Y }
```

<a id="sym-910816"></a>

## FText3DGlyphMeshBuilder::MirrorGroups

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 89 · function

```
void FText3DGlyphMeshBuilder::MirrorGroups(const float Extrude)
```

AST · строки 89–97

```
92 Если (!FMath::IsNearlyZero(Extrude))
94   Вызывает MirrorGroup(EText3DGroupType::Front, EText3DGroupType::Back, Extrude)
95   Вызывает MirrorGroup(EText3DGroupType::Bevel, EText3DGroupType::Bevel, Extrude)
```

<a id="sym-910817"></a>

## FText3DGlyphMeshBuilder::MovePivot

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 99 · function

```
void FText3DGlyphMeshBuilder::MovePivot(const FVector & InNewPivot)
```

AST · строки 99–129

```
101 Объявляет — const TVertexAttributesRef<FVector3f> VertexPositions = Data.GetGlyph().GetStaticMeshAttributes().GetVertexPositions();
104 Объявляет — float MinX = TNumericLimits<float>::Max();
105 Объявляет — float MaxX = TNumericLimits<float>::Lowest();
106 Объявляет — float MinY = TNumericLimits<float>::Max();
107 Объявляет — float MaxY = TNumericLimits<float>::Lowest();
108 Перебор — for (const FVertexID VertexID : Data.GetGlyph().GetMeshDescription().Vertices().GetElementIDs())
110   Объявляет — const FVector3f Position = VertexPositions[VertexID];
111   Записывает в MinX значение FMath::Min(MinX, Position.X)
112   Записывает в MaxX значение FMath::Max(MaxX, Position.X)
113   Записывает в MinY значение FMath::Min(MinY, Position.Y)
114   Записывает в MaxY значение FMath::Max(MaxY, Position.Y)
117 Объявляет — const FVector MeshCenter = FVector(MinX+MaxX, MinY+MaxY, 0) * 0.5;
120 Записывает в MeshOffset значение +2.0 * InNewPivot * FVector(MinX, MinY, 0)
121 Записывает в PivotOffset значение -2.0 * InNewPivot * MeshCenter
124 Объявляет — const FVector3f PivotOffsetF = FVector3f(PivotOffset);
125 Перебор — for (const FVertexID VertexID : Data.GetGlyph().GetMeshDescription().Vertices().GetElementIDs())
127   Обновляет VertexPositions[VertexID] операцией += с PivotOffsetF
```

<a id="sym-910818"></a>

## FText3DGlyphMeshBuilder::BuildMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 131 · function

```
void FText3DGlyphMeshBuilder::BuildMesh(FText3DCachedMesh & InMesh,EText3DMeshType InMeshType,UMaterialInterface * InDefaultMaterial)
```

AST · строки 131–136

```
133 Вызывает Data.GetGlyph().Build(InMesh, InMeshType, InDefaultMaterial)
134 Записывает в InMesh.MeshBounds значение GetMeshBounds()
135 Записывает в InMesh.MeshOffset значение GetMeshOffset()
```

<a id="sym-910819"></a>

## FText3DGlyphMeshBuilder::GetMeshBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 138 · function

```
FBox FText3DGlyphMeshBuilder::GetMeshBounds() const
```

AST · строки 138–141

```
140 Возвращает Data.GetGlyph().GetMeshDescription().ComputeBoundingBox()
```

<a id="sym-910820"></a>

## FText3DGlyphMeshBuilder::GetMeshOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 143 · function

```
FVector FText3DGlyphMeshBuilder::GetMeshOffset() const
```

AST · строки 143–146

```
145 Возвращает MeshOffset
```

<a id="sym-910821"></a>

## FText3DGlyphMeshBuilder::CreateFrontMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 148 · function

```
void FText3DGlyphMeshBuilder::CreateFrontMesh(const FText3DGlyphContourNode & Root,const bool bOutline,const float OutlineExpand,const EText3DOutlineType InOutlineType)
```

AST · строки 148–166

```
150 Объявляет — int32 VertexCount = 0;
151 Вызывает AddToVertexCount(Root, VertexCount)
153 Вызывает Data.SetCurrentGroup(EText3DGroupType::Front, bOutline ? OutlineExpand : 0.f)
154 Вызывает Data.SetTarget(0.f, 0.f)
155 Вызывает Contours.Reset()
157 Объявляет — int32 VertexIndex = Data.AddVertices(VertexCount);
158 Вызывает TriangulateAndConvert(Root, VertexIndex, bOutline, InOutlineType)
160 Вызывает Contours.Initialize(Data)
162 Если (bOutline)
164   Вызывает CreateOutlineMesh(OutlineExpand)
```

<a id="sym-910822"></a>

## FText3DGlyphMeshBuilder::CreateBevelMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 168 · function

```
void FText3DGlyphMeshBuilder::CreateBevelMesh(const float Bevel,const EText3DBevelType Type,const int32 BevelSegments)
```

AST · строки 168–228

```
170 Вызывает Data.SetCurrentGroup(EText3DGroupType::Bevel, Bevel)
172 Если (FMath::IsNearlyZero(Bevel))
174   Завершает вызов без значения
177 Выбор ветви — switch (Type)
179   Ветка EText3DBevelType::Linear
181     Вызывает BevelLinearWithSegments(Bevel, Bevel, BevelSegments, FVector2D(1.f, -1.f).GetSafeNormal())
182     Выходит из ближайшего цикла или switch — break;
184   Ветка EText3DBevelType::Convex
186     Вызывает BevelCurve(HALF_PI, BevelSegments, [Bevel](const float CosCurr, const float SinCurr, const float CosNext, const float SinNext) { return FVector2D(CosCurr - CosNext, SinNext - SinCurr) * Bevel; })
190     Выходит из ближайшего цикла или switch — break;
192   Ветка EText3DBevelType::Concave
194     Вызывает BevelCurve(HALF_PI, BevelSegments, [Bevel](const float CosCurr, const float SinCurr, const float CosNext, const float SinNext) { return FVector2D(SinNext - SinCurr, CosCurr - CosNext) * Bevel; })
198     Выходит из ближайшего цикла или switch — break;
200   Ветка EText3DBevelType::HalfCircle
202     Вызывает BevelCurve(PI, BevelSegments, [Bevel](const float CosCurr, const float SinCurr, const float CosNext, const float SinNext) { return FVector2D(SinCurr - SinNext, CosCurr - CosNext) * Bevel; })
206     Выходит из ближайшего цикла или switch — break;
208   Ветка EText3DBevelType::OneStep
210     Вызывает BevelWithSteps(Bevel, 1, BevelSegments)
211     Выходит из ближайшего цикла или switch — break;
213   Ветка EText3DBevelType::TwoSteps
215     Вызывает BevelWithSteps(Bevel, 2, BevelSegments)
216     Выходит из ближайшего цикла или switch — break;
218   Ветка EText3DBevelType::Engraved
220     Вызывает BevelLinearWithSegments(-Bevel, 0.f, BevelSegments, FVector2D(-1.f, 0.f))
221     Вызывает BevelLinearWithSegments(0.f, Bevel, BevelSegments, FVector2D(0.f, -1.f))
222     Вызывает BevelLinearWithSegments(Bevel, 0.f, BevelSegments, FVector2D(1.f, 0.f))
223     Выходит из ближайшего цикла или switch — break;
225   Ветка default
226     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-910823"></a>

## FText3DGlyphMeshBuilder::CreateBevelMesh::__anon722a630d0202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 187 · function

```
FText3DGlyphMeshBuilder::CreateBevelMesh::__anon722a630d0202(const float CosCurr, const float SinCurr, const float CosNext, const float SinNext)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [Bevel]
188 Возвращает FVector2D(CosCurr - CosNext, SinNext - SinCurr) * Bevel
```

<a id="sym-910824"></a>

## FText3DGlyphMeshBuilder::CreateBevelMesh::__anon722a630d0302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 195 · function

```
FText3DGlyphMeshBuilder::CreateBevelMesh::__anon722a630d0302(const float CosCurr, const float SinCurr, const float CosNext, const float SinNext)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [Bevel]
196 Возвращает FVector2D(SinNext - SinCurr, CosCurr - CosNext) * Bevel
```

<a id="sym-910825"></a>

## FText3DGlyphMeshBuilder::CreateBevelMesh::__anon722a630d0402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 203 · function

```
FText3DGlyphMeshBuilder::CreateBevelMesh::__anon722a630d0402(const float CosCurr, const float SinCurr, const float CosNext, const float SinNext)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [Bevel]
204 Возвращает FVector2D(SinCurr - SinNext, CosCurr - CosNext) * Bevel
```

<a id="sym-910826"></a>

## FText3DGlyphMeshBuilder::CreateExtrudeMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 230 · function

```
void FText3DGlyphMeshBuilder::CreateExtrudeMesh(float Extrude,float Bevel,const EText3DBevelType Type,bool bFlipNormals)
```

AST · строки 230–353

```
232 Если (FMath::IsNearlyZero(Extrude))
234   Завершает вызов без значения
237 Записывает в Bevel значение FMath::Max(UE_SMALL_NUMBER, Bevel)
239 Если (Type != EText3DBevelType::HalfCircle)
241   Записывает в Bevel значение FMath::Clamp(Bevel, 0.0f, Extrude / 2.f)
244 Если (Type != EText3DBevelType::HalfCircle && Type != EText3DBevelType::Engraved)
246   Обновляет Extrude операцией -= с Bevel * 2.0f
249 Вызывает Data.SetCurrentGroup(EText3DGroupType::Extrude, 0.f)
251 Объявляет — const FVector2D Normal(1.f, 0.f);
252 Вызывает Data.PrepareSegment(Extrude, 0.f, Normal, Normal)
254 Вызывает Contours.Reset()
257 Объявляет — TArray<float> TextureCoordinateVs;
259 Перебор — for (FText3DGlyphContour& Contour : Contours)
262   Вызывает TextureCoordinateVs.Reset(Contour.Num() - 1)
263   Объявляет — const FText3DGlyphPartPtr First = Contour[0];
264   Вызывает TextureCoordinateVs.Add(First->Length())
266   Объявляет — int32 Index = 1;
267   Цикл — for (FText3DGlyphPartConstPtr Edge = First->Next; Edge != First->Prev; Edge = Edge->Next)
269     Вызывает TextureCoordinateVs.Add(TextureCoordinateVs[Index - 1] + Edge->Length())
270     Операция — Index++
274   Объявляет — const float ContourLength = TextureCoordinateVs.Last() + Contour.Last()->Length();
276   Если (FMath::IsNearlyZero(ContourLength))
278     Переходит к следующей итерации — continue;
282   Перебор — for (float& PointY : TextureCoordinateVs)
284     Обновляет PointY операцией /= с ContourLength
288   Вызывает Data.SetTarget(0.f, 0.f)
289   Объявляет — const bool bFirstSmooth = First->bSmooth;
291   Записывает в First->bSmooth значение false
295   Вызывает EmptyPaths(First)
296   Вызывает ExpandPointWithoutAddingVertices(First)
298   Объявляет — const FVector2D TexCoordPrev(0.f, 0.f);
299   Объявляет — const FVector2D TexCoordCurr(0.f, 1.f);
301   Если (bFirstSmooth)
303     Вызывает AddVertexSmooth(First, TexCoordPrev)
304     Вызывает AddVertexSmooth(First, TexCoordCurr)
306   Иначе
308     Вызывает AddVertexSharp(First, First->Prev, TexCoordPrev)
309     Вызывает AddVertexSharp(First, First, TexCoordCurr)
313   Записывает в Index значение 1
314   Цикл — for (FText3DGlyphPartPtr Point = First->Next; Point != First; Point = Point->Next)
316     Вызывает EmptyPaths(Point)
317     Вызывает ExpandPoint(Point, {0.f, 1.f - TextureCoordinateVs[Index++ - 1]})
321   Вызывает Data.SetTarget(Data.GetPlannedExtrude(), Data.GetPlannedExpand())
325   Вызывает ExpandPointWithoutAddingVertices(First)
327   Объявляет — const FVector2D TexCoordPrev(1.f, 0.f);
328   Объявляет — const FVector2D TexCoordCurr(1.f, 1.f);
330   Если (bFirstSmooth)
332     Вызывает AddVertexSmooth(First, TexCoordPrev)
333     Вызывает AddVertexSmooth(First, TexCoordCurr)
335   Иначе
337     Вызывает AddVertexSharp(First, First->Prev, TexCoordPrev)
338     Вызывает AddVertexSharp(First, First, TexCoordCurr)
342   Записывает в Index значение 1
343   Цикл — for (FText3DGlyphPartPtr Point = First->Next; Point != First; Point = Point->Next)
345     Вызывает ExpandPoint(Point, {1.f, 1.f - TextureCoordinateVs[Index++ - 1]})
348   Перебор — for (const FText3DGlyphPartPtr& Edge : Contour)
350     Вызывает Data.FillEdge(Edge, false, bFlipNormals)
```

<a id="sym-910827"></a>

## FText3DGlyphMeshBuilder::MirrorGroup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 355 · function

```
void FText3DGlyphMeshBuilder::MirrorGroup(const EText3DGroupType TypeIn,const EText3DGroupType TypeOut,const float Extrude)
```

AST · строки 355–401

```
357 Объявляет — TText3DGroupList& Groups = Data.GetGlyph().GetGroups();
359 Объявляет — const FText3DPolygonGroup GroupIn = Groups[static_cast<int32>(TypeIn)];
360 Объявляет — const FText3DPolygonGroup GroupNext = Groups[static_cast<int32>(TypeIn) + 1];
362 Объявляет — const int32 VerticesInNum = GroupNext.FirstVertex - GroupIn.FirstVertex;
363 Объявляет — const int32 TrianglesInNum = GroupNext.FirstTriangle - GroupIn.FirstTriangle;
365 Объявляет — FMeshDescription& MeshDescription = Data.GetGlyph().GetMeshDescription();
366 Объявляет — const int32 TotalVerticesNum = MeshDescription.Vertices().Num();
368 Вызывает Data.SetCurrentGroup(TypeOut, 0.f)
369 Вызывает Data.AddVertices(VerticesInNum)
371 Объявляет — FStaticMeshAttributes& StaticMeshAttributes = Data.GetGlyph().GetStaticMeshAttributes();
372 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = StaticMeshAttributes.GetVertexPositions();
373 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexNormals = StaticMeshAttributes.GetVertexInstanceNormals();
374 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexTangents = StaticMeshAttributes.GetVertexInstanceTangents();
375 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexUVs = StaticMeshAttributes.GetVertexInstanceUVs();
377 Цикл — for (int32 VertexIndex = 0; VertexIndex < VerticesInNum; VertexIndex++)
379   Объявляет — const FVertexID VertexID(GroupIn.FirstVertex + VertexIndex);
380   Объявляет — const FVertexInstanceID InstanceID(static_cast<uint32>(VertexID.GetValue()));
382   Объявляет — const FVector Position = (FVector)VertexPositions[VertexID];
383   Объявляет — const FVector Normal = (FVector)VertexNormals[InstanceID];
384   Объявляет — const FVector Tangent = (FVector)VertexTangents[InstanceID];
386   Вызывает Data.AddVertex({ Extrude - Position.X, Position.Y, Position.Z }, { -Tangent.X, Tangent.Y, Tangent.Z }, { -Normal.X, Normal.Y, Normal.Z }, FVector2D(VertexUVs[InstanceID]))
389 Вызывает Data.AddTriangles(TrianglesInNum)
391 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TrianglesInNum; TriangleIndex++)
393   Объявляет — const FTriangleID TriangleID = FTriangleID(GroupIn.FirstTriangle + TriangleIndex);
394   Объявляет — TArrayView<const FVertexInstanceID> VertexInstanceIDs = MeshDescription.GetTriangleVertexInstances(TriangleID);
396   Объявляет — uint32 Instance0 = static_cast<uint32>(TotalVerticesNum + VertexInstanceIDs[0].GetValue() - GroupIn.FirstVertex);
397   Объявляет — uint32 Instance2 = static_cast<uint32>(TotalVerticesNum + VertexInstanceIDs[2].GetValue() - GroupIn.FirstVertex);
398   Объявляет — uint32 Instance1 = static_cast<uint32>(TotalVerticesNum + VertexInstanceIDs[1].GetValue() - GroupIn.FirstVertex);
399   Вызывает Data.AddTriangle(Instance0, Instance2, Instance1)
```

<a id="sym-910828"></a>

## FText3DGlyphMeshBuilder::AddToVertexCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 403 · function

```
void FText3DGlyphMeshBuilder::AddToVertexCount(const FText3DGlyphContourNode & Node,int32 & OutVertexCount)
```

AST · строки 403–410

```
405 Перебор — for (const FText3DGlyphContourNode& Child : Node.Children)
407   Обновляет OutVertexCount операцией += с Child.Contour->VertexCount()
408   Вызывает AddToVertexCount(Child, OutVertexCount)
```

<a id="sym-910829"></a>

## FText3DGlyphMeshBuilder::TriangulateAndConvert

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 412 · function

```
void FText3DGlyphMeshBuilder::TriangulateAndConvert(const FText3DGlyphContourNode & Node,int32 & OutVertexIndex,const bool bOutline,const EText3DOutlineType InOutlineType)
```

AST · строки 412–479

```
415 Если (!Node.bClockwise)
417   Объявляет — int32 VertexCount = 0;
418   Объявляет — UE::Geometry::FConstrainedDelaunay2f Triangulation;
419   Записывает в Triangulation.FillRule значение UE::Geometry::FConstrainedDelaunay2f::EFillRule::Positive
421   Объявляет — auto ProcessContour = [&Contours=Contours, &Data=Data, &VertexCount, &Triangulation, bOutline, InOutlineType](const FText3DGlyphContourNode& NodeIn) { // Create contour in old format FText3DGlyphContour& Contour = Contours.Add(); const FPolygon2f& Polygon = *NodeIn.Contour; for (const FVector2f& Vertex : Polygon.GetVertices()) { // Add point to contour in old format const FText3DGlyphPartPtr Point = MakeShared<FText3DGlyphPart>(); Contour.Add(Point); Point->Position = FVector2D(Vertex); // Add point to mesh const int32 VertexID = Data.AddVertex(Point->Position, { 1.f, 0.f }, { -1.f, 0.f, 0.f }); Point->PathPrev.Add(VertexID); Point->PathNext.Add(VertexID); } VertexCount += Polygon.VertexCount(); // Add contour to triangulation if (!bOutline || InOutlineType != EText3DOutlineType::Stroke) { Triangulation.Add(Polygon, NodeIn.bClockwise); } };
451   Вызывает ProcessContour(Node)
454   Перебор — for (const FText3DGlyphContourNode& Child : Node.Children)
456     Вызывает ProcessContour(Child)
459   Если (!bOutline || InOutlineType != EText3DOutlineType::Stroke)
461     Вызывает Triangulation.Triangulate()
462     Объявляет — const TArray<FIndex3i>& Triangles = Triangulation.Triangles;
463     Вызывает Data.AddTriangles(Triangles.Num())
465     Перебор — for (const FIndex3i& Triangle : Triangles)
467       Вызывает Data.AddTriangle(OutVertexIndex + Triangle.A, OutVertexIndex + Triangle.C, OutVertexIndex + Triangle.B)
471   Обновляет OutVertexIndex операцией += с VertexCount
475 Перебор — for (const FText3DGlyphContourNode& Child : Node.Children)
477   Вызывает TriangulateAndConvert(Child, OutVertexIndex, bOutline, InOutlineType)
```

<a id="sym-910830"></a>

## FText3DGlyphMeshBuilder::TriangulateAndConvert::__anon722a630d0502

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 422 · function

```
FText3DGlyphMeshBuilder::TriangulateAndConvert::__anon722a630d0502(const FText3DGlyphContourNode& NodeIn)
```

Лямбда AST · строки 422–448

```
421 Захват лямбды — [&Contours=Contours, &Data=Data, &VertexCount, &Triangulation, bOutline, InOutlineType]
424 Объявляет — FText3DGlyphContour& Contour = Contours.Add();
425 Объявляет — const FPolygon2f& Polygon = *NodeIn.Contour;
427 Перебор — for (const FVector2f& Vertex : Polygon.GetVertices())
430   Объявляет — const FText3DGlyphPartPtr Point = MakeShared<FText3DGlyphPart>();
431   Вызывает Contour.Add(Point)
432   Записывает в Point->Position значение FVector2D(Vertex)
435   Объявляет — const int32 VertexID = Data.AddVertex(Point->Position, { 1.f, 0.f }, { -1.f, 0.f, 0.f });
437   Вызывает Point->PathPrev.Add(VertexID)
438   Вызывает Point->PathNext.Add(VertexID)
441 Обновляет VertexCount операцией += с Polygon.VertexCount()
444 Если (!bOutline || InOutlineType != EText3DOutlineType::Stroke)
446   Вызывает Triangulation.Add(Polygon, NodeIn.bClockwise)
```

<a id="sym-910831"></a>

## FText3DGlyphMeshBuilder::CreateOutlineMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 481 · function

```
void FText3DGlyphMeshBuilder::CreateOutlineMesh(float InOutlineExpand)
```

AST · строки 481–522

```
483 Вызывает Data.SetCurrentGroup(EText3DGroupType::Bevel, InOutlineExpand)
485 Объявляет — FText3DGlyphContourList InitialContours = Contours;
486 Перебор — for (FText3DGlyphContour& Contour : InitialContours)
488   Вызывает Algo::Reverse(Contour)
490   Перебор — for (FText3DGlyphPartPtr& Point : Contour)
492     Вызывает Swap(Point->Prev, Point->Next)
493     Обновляет Point->Normal операцией *= с -1.f
496   Объявляет — const FText3DGlyphPartPtr First = Contour[0];
497   Объявляет — const FText3DGlyphPartPtr Last = Contour.Last();
499   Объявляет — const FVector2D FirstTangentX = First->TangentX;
501   Цикл — for (FText3DGlyphPartPtr Edge = First; Edge != Last; Edge = Edge->Next)
503     Записывает в Edge->TangentX значение -Edge->Next->TangentX
506   Записывает в Last->TangentX значение -FirstTangentX
509 Объявляет — const FVector2D Normal = {0.f, -1.f};
510 Вызывает BevelLinear(0.f, InOutlineExpand, Normal, Normal, false)
512 Вызывает Contours.Reset()
514 Объявляет — TDoubleLinkedList<FText3DGlyphContour>::TDoubleLinkedListNode* Node = InitialContours.GetHead();
515 Цикл с условием — while (Node)
517   Вызывает Contours.AddTail(Node)
518   Вызывает InitialContours.RemoveNode(Node, false)
520   Записывает в Node значение InitialContours.GetHead()
```

<a id="sym-910832"></a>

## FText3DGlyphMeshBuilder::BevelLinearWithSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 524 · function

```
void FText3DGlyphMeshBuilder::BevelLinearWithSegments(const float Extrude,const float Expand,const int32 BevelSegments,const FVector2D Normal)
```

AST · строки 524–530

```
526 Цикл — for (int32 Index = 0; Index < BevelSegments; Index++)
528   Вызывает BevelLinear(Extrude / BevelSegments, Expand / BevelSegments, Normal, Normal, false)
```

<a id="sym-910833"></a>

## FText3DGlyphMeshBuilder::BevelCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 532 · function

```
void FText3DGlyphMeshBuilder::BevelCurve(const float Angle,const int32 BevelSegments,TFunction<FVector2D (const float CurrentCos,const float CurrentSin,const float NextCos,const float Next)> ComputeOffset)
```

AST · строки 532–592

```
534 Объявляет — float CosCurr = 0.0f;
535 Объявляет — float SinCurr = 0.0f;
537 Объявляет — float CosNext = 0.0f;
538 Объявляет — float SinNext = 0.0f;
540 Объявляет — FVector2D OffsetNext;
541 Объявляет — bool bSmoothNext = false;
543 Объявляет — FVector2D NormalNext;
544 Объявляет — FVector2D NormalEnd;
546 Объявляет — auto UpdateAngle = [Angle, &CosNext, &SinNext, BevelSegments](const int32 Index) { const float Step = Angle / BevelSegments; FMath::SinCos(&SinNext, &CosNext, Index * Step); };
552 Объявляет — auto MakeStep = [UpdateAngle, &OffsetNext, ComputeOffset, &CosCurr, &SinCurr, &CosNext, &SinNext, &NormalNext](int32 Index) { UpdateAngle(Index); OffsetNext = ComputeOffset(CosCurr, SinCurr, CosNext, SinNext); NormalNext = FVector2D(OffsetNext.X, -OffsetNext.Y).GetSafeNormal(); };
560 Вызывает UpdateAngle(0)
562 Записывает в CosCurr значение CosNext
563 Записывает в SinCurr значение SinNext
565 Вызывает MakeStep(1)
566 Цикл — for (int32 Index = 0; Index < BevelSegments; Index++)
568   Записывает в CosCurr значение CosNext
569   Записывает в SinCurr значение SinNext
571   Объявляет — const FVector2D OffsetCurr = OffsetNext;
573   Объявляет — const FVector2D NormalCurr = NormalNext;
574   Объявляет — FVector2D NormalStart;
576   Объявляет — const bool bFirst = (Index == 0);
577   Объявляет — const bool bLast = (Index == BevelSegments - 1);
579   Объявляет — const bool bSmooth = bSmoothNext;
581   Если (!bLast)
583     Вызывает MakeStep(Index + 2)
584     Записывает в bSmoothNext значение FVector2D::DotProduct(NormalCurr, NormalNext) >= -FText3DGlyphPart::CosMaxAngleSides
587   Записывает в NormalStart значение bFirst ? NormalCurr : (bSmooth ? NormalEnd : NormalCurr)
588   Записывает в NormalEnd значение bLast ? NormalCurr : (bSmoothNext ? (NormalCurr + NormalNext).GetSafeNormal() : NormalCurr)
590   Вызывает BevelLinear(OffsetCurr.X, OffsetCurr.Y, NormalStart, NormalEnd, bSmooth)
```

<a id="sym-910834"></a>

## FText3DGlyphMeshBuilder::BevelCurve::__anon722a630d0602

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 547 · function

```
FText3DGlyphMeshBuilder::BevelCurve::__anon722a630d0602(const int32 Index)
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [Angle, &CosNext, &SinNext, BevelSegments]
548 Объявляет — const float Step = Angle / BevelSegments;
549 Вызывает FMath::SinCos(&SinNext, &CosNext, Index * Step)
```

<a id="sym-910835"></a>

## FText3DGlyphMeshBuilder::BevelCurve::__anon722a630d0702

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 553 · function

```
FText3DGlyphMeshBuilder::BevelCurve::__anon722a630d0702(int32 Index)
```

Лямбда AST · строки 553–557

```
552 Захват лямбды — [UpdateAngle, &OffsetNext, ComputeOffset, &CosCurr, &SinCurr, &CosNext, &SinNext, &NormalNext]
554 Вызывает UpdateAngle(Index)
555 Записывает в OffsetNext значение ComputeOffset(CosCurr, SinCurr, CosNext, SinNext)
556 Записывает в NormalNext значение FVector2D(OffsetNext.X, -OffsetNext.Y).GetSafeNormal()
```

<a id="sym-910836"></a>

## FText3DGlyphMeshBuilder::BevelWithSteps

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 594 · function

```
void FText3DGlyphMeshBuilder::BevelWithSteps(const float Bevel,const int32 Steps,const int32 BevelSegments)
```

AST · строки 594–603

```
596 Объявляет — const float BevelPerStep = Bevel / Steps;
598 Цикл — for (int32 Step = 0; Step < Steps; Step++)
600   Вызывает BevelLinearWithSegments(BevelPerStep, 0.f, BevelSegments, FVector2D(1.f, 0.f))
601   Вызывает BevelLinearWithSegments(0.f, BevelPerStep, BevelSegments, FVector2D(0.f, -1.f))
```

<a id="sym-910837"></a>

## FText3DGlyphMeshBuilder::BevelLinear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 605 · function

```
void FText3DGlyphMeshBuilder::BevelLinear(const float Extrude,const float Expand,FVector2D NormalStart,FVector2D NormalEnd,const bool bSmooth)
```

AST · строки 605–618

```
607 Вызывает Data.PrepareSegment(Extrude, Expand, NormalStart, NormalEnd)
608 Вызывает Contours.Reset()
610 Если (!bSmooth)
612   Вызывает DuplicateContourVertices()
615 Вызывает BevelPartsWithoutIntersectingNormals()
617 Вызывает Data.IncreaseDoneExtrude()
```

<a id="sym-910838"></a>

## FText3DGlyphMeshBuilder::DuplicateContourVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 620 · function

```
void FText3DGlyphMeshBuilder::DuplicateContourVertices()
```

AST · строки 620–633

```
622 Вызывает Data.SetTarget(0.f, 0.f)
624 Перебор — for (FText3DGlyphContour& Contour : Contours)
626   Перебор — for (const FText3DGlyphPartPtr& Point : Contour)
628     Вызывает EmptyPaths(Point)
630     Вызывает ExpandPoint(Point)
```

<a id="sym-910839"></a>

## FText3DGlyphMeshBuilder::BevelPartsWithoutIntersectingNormals

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 635 · function

```
void FText3DGlyphMeshBuilder::BevelPartsWithoutIntersectingNormals()
```

AST · строки 635–661

```
637 Вызывает Data.SetTarget(Data.GetPlannedExtrude(), Data.GetPlannedExpand())
638 Объявляет — const float MaxExpand = Data.GetPlannedExpand();
640 Объявляет — const bool bFlipNormals = FMath::Sign(Data.GetPlannedExpand()) < 0;
641 Перебор — for (FText3DGlyphContour& Contour : Contours)
643   Перебор — for (const FText3DGlyphPartPtr& Point : Contour)
645     Если (!FMath::IsNearlyEqual(Point->DoneExpand, MaxExpand) || FMath::IsNearlyZero(MaxExpand))
647       Вызывает ExpandPoint(Point)
650     Объявляет — const float Delta = MaxExpand - Point->DoneExpand;
652     Обновляет Point->AvailableExpandNear операцией -= с Delta
653     Вызывает Point->DecreaseExpandsFar(Delta)
656   Перебор — for (const FText3DGlyphPartPtr& Edge : Contour)
658     Вызывает Data.FillEdge(Edge, false, bFlipNormals)
```

<a id="sym-910840"></a>

## FText3DGlyphMeshBuilder::EmptyPaths

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 663 · function

```
void FText3DGlyphMeshBuilder::EmptyPaths(const FText3DGlyphPartPtr & Point) const
```

AST · строки 663–667

```
665 Вызывает Point->PathPrev.Empty()
666 Вызывает Point->PathNext.Empty()
```

<a id="sym-910841"></a>

## FText3DGlyphMeshBuilder::ExpandPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 669 · function

```
void FText3DGlyphMeshBuilder::ExpandPoint(const FText3DGlyphPartPtr & Point,const FVector2D TextureCoordinates)
```

AST · строки 669–682

```
671 Вызывает ExpandPointWithoutAddingVertices(Point)
673 Если (Point->bSmooth)
675   Вызывает AddVertexSmooth(Point, TextureCoordinates)
677 Иначе
679   Вызывает AddVertexSharp(Point, Point->Prev, TextureCoordinates)
680   Вызывает AddVertexSharp(Point, Point, TextureCoordinates)
```

<a id="sym-910842"></a>

## FText3DGlyphMeshBuilder::ExpandPointWithoutAddingVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 684 · function

```
void FText3DGlyphMeshBuilder::ExpandPointWithoutAddingVertices(const FText3DGlyphPartPtr & Point)
```

AST · строки 684–691

```
686 Записывает в Point->Position значение Data.Expanded(Point)
687 Объявляет — const int32 FirstAdded = Data.AddVertices(Point->bSmooth ? 1 : 2);
689 Вызывает Point->PathPrev.Add(FirstAdded)
690 Вызывает Point->PathNext.Add(Point->bSmooth ? FirstAdded : FirstAdded + 1)
```

<a id="sym-910843"></a>

## FText3DGlyphMeshBuilder::AddVertexSmooth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 693 · function

```
void FText3DGlyphMeshBuilder::AddVertexSmooth(const FText3DGlyphPartConstPtr & Point,const FVector2D TextureCoordinates)
```

AST · строки 693–699

```
695 Объявляет — const FText3DGlyphPartConstPtr Curr = Point;
696 Объявляет — const FText3DGlyphPartConstPtr Prev = Point->Prev;
698 Вызывает Data.AddVertex(Point, (Prev->TangentX + Curr->TangentX).GetSafeNormal(), (Data.ComputeTangentZ(Prev, Point->DoneExpand) + Data.ComputeTangentZ(Curr, Point->DoneExpand)).GetSafeNormal(), TextureCoordinates)
```

<a id="sym-910844"></a>

## FText3DGlyphMeshBuilder::AddVertexSharp

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.cpp, строка 701 · function

```
void FText3DGlyphMeshBuilder::AddVertexSharp(const FText3DGlyphPartConstPtr & Point,const FText3DGlyphPartConstPtr & Edge,const FVector2D TextureCoordinates)
```

AST · строки 701–704

```
703 Вызывает Data.AddVertex(Point, Edge->TangentX, Data.ComputeTangentZ(Edge, Point->DoneExpand).GetSafeNormal(), TextureCoordinates)
```

<a id="sym-910845"></a>

## FText3DGlyphMeshBuilder::CreateMeshes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 32 · prototype

```
void FText3DGlyphMeshBuilder::CreateMeshes(const FText3DGlyphContourNode & InRoot,const float InExtrude,const float InBevel,const EText3DBevelType InBevelType,const int32 InBevelSegments,const bool bInOutline,const float InOutlineExpand,const EText3DOutlineType InOutlineType)
```

[Разбор связанной реализации](symbols-0911.md#sym-910813)

Комментарий исходника

```
CreateMeshes
@param InRoot - Tree of contours.	 
@param InExtrude - Orthogonal (to front cap) offset value.
@param InBevel - Bevel value (bevel happens before extrude).
@param InBevelType - Defines shape of beveled part.
@param InBevelSegments - Segments count.
@param bInOutline - Front face has outline and is not filled.
@param InOutlineExpand - Offsets the outline by the specified amount.
@param InOutlineType - Defines the outline behavior.
```

<a id="sym-910846"></a>

## FText3DGlyphMeshBuilder::SetFrontAndBevelTextureCoordinates

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 33 · prototype

```
void FText3DGlyphMeshBuilder::SetFrontAndBevelTextureCoordinates(const float Bevel)
```

[Разбор связанной реализации](symbols-0911.md#sym-910814)

<a id="sym-910847"></a>

## FText3DGlyphMeshBuilder::MirrorGroups

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 34 · prototype

```
void FText3DGlyphMeshBuilder::MirrorGroups(const float Extrude)
```

[Разбор связанной реализации](symbols-0911.md#sym-910816)

<a id="sym-910848"></a>

## FText3DGlyphMeshBuilder::MovePivot

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 37 · prototype

```
void FText3DGlyphMeshBuilder::MovePivot(const FVector & InNewPivot)
```

[Разбор связанной реализации](symbols-0911.md#sym-910817)

Комментарий исходника

```
Move the mesh pivot based on pivot ratio 0-1
```

<a id="sym-910849"></a>

## FText3DGlyphMeshBuilder::BuildMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 40 · prototype

```
void FText3DGlyphMeshBuilder::BuildMesh(FText3DCachedMesh & InMesh,EText3DMeshType InMeshType,UMaterialInterface * InDefaultMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910818)

Комментарий исходника

```
Creates the actual mesh
```

<a id="sym-910850"></a>

## FText3DGlyphMeshBuilder::GetMeshBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 43 · prototype

```
FBox FText3DGlyphMeshBuilder::GetMeshBounds() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910819)

Комментарий исходника

```
Get actual glyph bounds once built
```

<a id="sym-910851"></a>

## FText3DGlyphMeshBuilder::GetMeshOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 46 · prototype

```
FVector FText3DGlyphMeshBuilder::GetMeshOffset() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910820)

Комментарий исходника

```
Get actual glyph offset
```

<a id="sym-910852"></a>

## FText3DGlyphMeshBuilder::CreateFrontMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 61 · prototype

```
void FText3DGlyphMeshBuilder::CreateFrontMesh(const FText3DGlyphContourNode & Root,const bool bOutline,const float OutlineExpand,const EText3DOutlineType InOutlineType)
```

[Разбор связанной реализации](symbols-0911.md#sym-910821)

Комментарий исходника

```
Create 'Front' part of glyph.
@param Root - Tree root.
@param bOutline - Front face has outline and is not filled.
@param OutlineExpand - Offsets the outline by the specified amount.
@param InOutlineType - Defines the outline behavior.
```

<a id="sym-910853"></a>

## FText3DGlyphMeshBuilder::CreateBevelMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 69 · prototype

```
void FText3DGlyphMeshBuilder::CreateBevelMesh(const float Bevel,const EText3DBevelType Type,const int32 BevelSegments)
```

[Разбор связанной реализации](symbols-0911.md#sym-910822)

Комментарий исходника

```
Create 'Bevel' part of glyph (actually half of it, will be mirrored later).
@param Bevel - Bevel value (bevel happens before extrude).
@param Type - Defines shape of beveled part.
@param BevelSegments - Segments count.
```

<a id="sym-910854"></a>

## FText3DGlyphMeshBuilder::CreateExtrudeMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 78 · prototype

```
void FText3DGlyphMeshBuilder::CreateExtrudeMesh(float Extrude,float Bevel,const EText3DBevelType Type,bool bFlipNormals=false)
```

[Разбор связанной реализации](symbols-0911.md#sym-910826)

Комментарий исходника

```
Create 'Extrude' part of glyph.
@param Extrude - Extrude value.
@param Bevel - Bevel value (bevel happens before extrude).
@param Type - Defines shape of beveled part.
@param bFlipNormals - Reverse the geometry facing direction.
```

<a id="sym-910855"></a>

## FText3DGlyphMeshBuilder::CreateOutlineMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 84 · prototype

```
void FText3DGlyphMeshBuilder::CreateOutlineMesh(float InOutlineExpand)
```

[Разбор связанной реализации](symbols-0911.md#sym-910831)

Комментарий исходника

```
Create 'Outline' part of glyph. Not compatible with Bevel
@param InOutlineExpand - outline expansion value.
```

<a id="sym-910856"></a>

## FText3DGlyphMeshBuilder::MirrorGroup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 89 · prototype

```
void FText3DGlyphMeshBuilder::MirrorGroup(const EText3DGroupType TypeIn,const EText3DGroupType TypeOut,const float Extrude)
```

[Разбор связанной реализации](symbols-0911.md#sym-910827)

Комментарий исходника

```
Copies and reflect source group into a destination group based on extrusion value
```

<a id="sym-910857"></a>

## FText3DGlyphMeshBuilder::AddToVertexCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 96 · prototype

```
void FText3DGlyphMeshBuilder::AddToVertexCount(const FText3DGlyphContourNode & Node,int32 & OutVertexCount)
```

[Разбор связанной реализации](symbols-0911.md#sym-910828)

Комментарий исходника

```
Recursively compute vertex count in tree.
@param Node - Tree node.
@param OutVertexCount - Pointer to counter.
```

<a id="sym-910858"></a>

## FText3DGlyphMeshBuilder::TriangulateAndConvert

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 104 · prototype

```
void FText3DGlyphMeshBuilder::TriangulateAndConvert(const FText3DGlyphContourNode & Node,int32 & OutVertexIndex,const bool bOutline,const EText3DOutlineType InOutlineType)
```

[Разбор связанной реализации](symbols-0911.md#sym-910829)

Комментарий исходника

```
Triangulate solid region with holes and convert contours to old format.
@param Node - Tree node.
@param OutVertexIndex - Pointer to last used vertex index.
@param bOutline - Front face has outline and is not filled.
```

<a id="sym-910859"></a>

## FText3DGlyphMeshBuilder::BevelLinearWithSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 106 · prototype

```
void FText3DGlyphMeshBuilder::BevelLinearWithSegments(const float Extrude,const float Expand,const int32 BevelSegments,const FVector2D Normal)
```

[Разбор связанной реализации](symbols-0911.md#sym-910832)

<a id="sym-910860"></a>

## FText3DGlyphMeshBuilder::BevelCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 107 · prototype

```
void FText3DGlyphMeshBuilder::BevelCurve(const float Angle,const int32 BevelSegments,TFunction<FVector2D (const float CurrentCos,const float CurrentSin,const float NextCos,const float Next)> ComputeOffset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910833)

<a id="sym-910861"></a>

## FText3DGlyphMeshBuilder::BevelWithSteps

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 108 · prototype

```
void FText3DGlyphMeshBuilder::BevelWithSteps(const float Bevel,const int32 Steps,const int32 BevelSegments)
```

[Разбор связанной реализации](symbols-0911.md#sym-910836)

<a id="sym-910862"></a>

## FText3DGlyphMeshBuilder::BevelLinear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 118 · prototype

```
void FText3DGlyphMeshBuilder::BevelLinear(const float Extrude,const float Expand,FVector2D NormalStart,FVector2D NormalEnd,const bool bSmooth)
```

[Разбор связанной реализации](symbols-0911.md#sym-910837)

Комментарий исходника

```
Bevel one segment.
@param Extrude - Documented in ContourList.h.
@param Expand - Documented in ContourList.h.
@param NormalStart - Normal at start of segment (minimum DoneExpand).
@param NormalEnd - Normal at end of segment (maximum DoneExpand).
@param bSmooth - Is angle between start of this segment and end of previous segment smooth?
```

<a id="sym-910863"></a>

## FText3DGlyphMeshBuilder::DuplicateContourVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 123 · prototype

```
void FText3DGlyphMeshBuilder::DuplicateContourVertices()
```

[Разбор связанной реализации](symbols-0911.md#sym-910838)

Комментарий исходника

```
Duplicate contour vertices (used to make sharp angle between bevel steps)
```

<a id="sym-910864"></a>

## FText3DGlyphMeshBuilder::BevelPartsWithoutIntersectingNormals

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 128 · prototype

```
void FText3DGlyphMeshBuilder::BevelPartsWithoutIntersectingNormals()
```

[Разбор связанной реализации](symbols-0911.md#sym-910839)

Комментарий исходника

```
Continue with trivial bevel till FData::Expand.
```

<a id="sym-910865"></a>

## FText3DGlyphMeshBuilder::EmptyPaths

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 134 · prototype

```
void FText3DGlyphMeshBuilder::EmptyPaths(const FText3DGlyphPartPtr & Point) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910840)

Комментарий исходника

```
Clear PathPrev and PathNext.
@param Point - Point which paths should be cleared.
```

<a id="sym-910866"></a>

## FText3DGlyphMeshBuilder::ExpandPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 141 · prototype

```
void FText3DGlyphMeshBuilder::ExpandPoint(const FText3DGlyphPartPtr & Point,const FVector2D TextureCoordinates=FVector2D (0.f,0.f))
```

[Разбор связанной реализации](symbols-0911.md#sym-910841)

Комментарий исходника

```
Same as previous function but does not cover the intersection-case.
@param Point - Point that should be expanded.
@param TextureCoordinates - Texcture coordinates of added vertices.
```

<a id="sym-910867"></a>

## FText3DGlyphMeshBuilder::ExpandPointWithoutAddingVertices

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 147 · prototype

```
void FText3DGlyphMeshBuilder::ExpandPointWithoutAddingVertices(const FText3DGlyphPartPtr & Point)
```

[Разбор связанной реализации](symbols-0911.md#sym-910842)

Комментарий исходника

```
Common code for expanding, vertices are added uninitialized.
@param Point - Expanded point.
```

<a id="sym-910868"></a>

## FText3DGlyphMeshBuilder::AddVertexSmooth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 154 · prototype

```
void FText3DGlyphMeshBuilder::AddVertexSmooth(const FText3DGlyphPartConstPtr & Point,const FVector2D TextureCoordinates)
```

[Разбор связанной реализации](symbols-0911.md#sym-910843)

Комментарий исходника

```
Add vertex for smooth point.
@param Point - Expanded point.
@param TextureCoordinates - Texture coordinates of added vertex.
```

<a id="sym-910869"></a>

## FText3DGlyphMeshBuilder::AddVertexSharp

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphMeshBuilder.h, строка 162 · prototype

```
void FText3DGlyphMeshBuilder::AddVertexSharp(const FText3DGlyphPartConstPtr & Point,const FText3DGlyphPartConstPtr & Edge,const FVector2D TextureCoordinates)
```

[Разбор связанной реализации](symbols-0911.md#sym-910844)

Комментарий исходника

```
Add vertex for sharp point.
@param Point - Expanded point.
@param Edge - Edge from which TangentX and TangentZ will be assigned.
@param TextureCoordinates - Texture coordinates of added vertex.
```

<a id="sym-910870"></a>

## UE::Text3D::FGlyphOutline::MakeOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphOutline.cpp, строка 9 · function

```
FGlyphOutline UE::Text3D::FGlyphOutline::MakeOutline(const FT_Outline & InOutline)
```

AST · строки 9–17

```
11 Объявляет — FGlyphOutline GlyphOutline;
12 Записывает в GlyphOutline.Points значение TArray<FT_Vector>(InOutline.points, InOutline.n_points)
13 Записывает в GlyphOutline.Tags значение TArray<FFTOutlineTagsType>(InOutline.tags, InOutline.n_points)
14 Записывает в GlyphOutline.Contours значение TArray<FFTOutlineContoursType>(InOutline.contours, InOutline.n_contours)
15 Записывает в GlyphOutline.Flags значение InOutline.flags
16 Возвращает GlyphOutline
```

<a id="sym-910871"></a>

## UE::Text3D::FGlyphOutline::MakeOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphOutline.h, строка 32 · prototype

```
FGlyphOutline UE::Text3D::FGlyphOutline::MakeOutline(const FT_Outline & InOutline)
```

[Разбор связанной реализации](symbols-0911.md#sym-910870)

<a id="sym-910872"></a>

## FText3DGlyphPart::FText3DGlyphPart

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 8 · function

```
FText3DGlyphPart::FText3DGlyphPart()
```

AST · строки 8–19

```
10 Записывает в Position значение FVector2D::ZeroVector
11 Записывает в TangentX значение FVector2D::ZeroVector
12 Записывает в Normal значение FVector2D::ZeroVector
13 Записывает в InitialPosition значение FVector2D::ZeroVector
14 Записывает в Prev значение nullptr
15 Записывает в Next значение nullptr
16 Записывает в bSmooth значение false
17 Записывает в AvailableExpandNear значение 0.0f
18 Записывает в DoneExpand значение 0.f
```

<a id="sym-910873"></a>

## FText3DGlyphPart::FText3DGlyphPart

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 21 · function

```
FText3DGlyphPart::FText3DGlyphPart(const FText3DGlyphPartConstPtr & Other)
```

AST · строки 21–32

```
23 Записывает в Position значение Other->Position
24 Записывает в DoneExpand значение Other->DoneExpand
25 Записывает в TangentX значение Other->TangentX
26 Записывает в Normal значение Other->Normal
27 Записывает в bSmooth значение Other->bSmooth
28 Записывает в InitialPosition значение Other->InitialPosition
29 Записывает в PathPrev значение Other->PathPrev
30 Записывает в PathNext значение Other->PathNext
31 Записывает в AvailableExpandNear значение Other->AvailableExpandNear
```

<a id="sym-910874"></a>

## FText3DGlyphPart::TangentsDotProduct

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 34 · function

```
float FText3DGlyphPart::TangentsDotProduct() const
```

AST · строки 34–38

```
36 Вызывает check(Prev)
37 Возвращает FVector2D::DotProduct(-Prev->TangentX, TangentX)
```

<a id="sym-910875"></a>

## FText3DGlyphPart::Length

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 40 · function

```
float FText3DGlyphPart::Length() const
```

AST · строки 40–45

```
42 Вызывает check(Next)
44 Возвращает (Next->Position - Position).Size()
```

<a id="sym-910876"></a>

## FText3DGlyphPart::ResetDoneExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 47 · function

```
void FText3DGlyphPart::ResetDoneExpand()
```

AST · строки 47–50

```
49 Записывает в DoneExpand значение 0.f
```

<a id="sym-910877"></a>

## FText3DGlyphPart::ComputeTangentX

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 52 · function

```
void FText3DGlyphPart::ComputeTangentX()
```

AST · строки 52–56

```
54 Вызывает check(Next)
55 Записывает в TangentX значение (Next->Position - Position).GetSafeNormal()
```

<a id="sym-910878"></a>

## FText3DGlyphPart::ComputeNormal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 58 · function

```
bool FText3DGlyphPart::ComputeNormal()
```

AST · строки 58–91

```
60 Вызывает check(Prev)
63 Объявляет — const float OneMinusADotC = 1.0f - TangentsDotProduct();
65 Если (FMath::IsNearlyZero(OneMinusADotC))
67   Возвращает false
70 Объявляет — const FVector2D A = -Prev->TangentX;
71 Объявляет — const FVector2D C = TangentX;
73 Записывает в Normal значение A + C
74 Объявляет — const float NormalLength2 = Normal.SizeSquared();
75 Объявляет — const float Scale = -FPlatformMath::Sqrt(2.0f / OneMinusADotC);
78 Если (FMath::IsNearlyZero(NormalLength2, 0.0001f))
80   Записывает в Normal значение FVector2D(A.Y, -A.X) * Scale
82 Иначе
85   Обновляет Normal операцией *= с -Scale * FPlatformMath::Sign(FVector2D::CrossProduct(A, C)) / FPlatformMath::Sqrt(NormalLength2)
88 Вызывает Normal.Normalize()
90 Возвращает true
```

<a id="sym-910879"></a>

## FText3DGlyphPart::ComputeSmooth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 93 · function

```
void FText3DGlyphPart::ComputeSmooth()
```

AST · строки 93–96

```
95 Записывает в bSmooth значение TangentsDotProduct() <= CosMaxAngleSides
```

<a id="sym-910880"></a>

## FText3DGlyphPart::ComputeNormalAndSmooth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 98 · function

```
bool FText3DGlyphPart::ComputeNormalAndSmooth()
```

AST · строки 98–107

```
100 Если (!ComputeNormal())
102   Возвращает false
105 Вызывает ComputeSmooth()
106 Возвращает true
```

<a id="sym-910881"></a>

## FText3DGlyphPart::ResetInitialPosition

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 109 · function

```
void FText3DGlyphPart::ResetInitialPosition()
```

Выполняет присваивание InitialPosition из Position. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в InitialPosition значение Position
```

<a id="sym-910882"></a>

## FText3DGlyphPart::ComputeInitialPosition

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 114 · function

```
void FText3DGlyphPart::ComputeInitialPosition()
```

AST · строки 114–117

```
116 Записывает в InitialPosition значение Position - DoneExpand * Normal
```

<a id="sym-910883"></a>

## FText3DGlyphPart::DecreaseExpandsFar

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 119 · function

```
void FText3DGlyphPart::DecreaseExpandsFar(const float Delta)
```

AST · строки 119–130

```
121 Цикл — for (auto It = AvailableExpandsFar.CreateIterator(); It; ++It)
123   Обновляет It->Value операцией -= с Delta
125   Если (It->Value < 0.f)
127     Вызывает It.RemoveCurrent()
```

<a id="sym-910884"></a>

## FText3DGlyphPart::Expanded

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.cpp, строка 132 · function

```
FVector2D FText3DGlyphPart::Expanded(const float Value) const
```

AST · строки 132–135

```
134 Возвращает Position + Normal * Value
```

<a id="sym-910885"></a>

## FText3DGlyphPart::FAvailableExpandsFar::Add

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 25 · function

```
void FText3DGlyphPart::FAvailableExpandsFar::Add(const FText3DGlyphPartConstPtr Edge,const float Value)
```

AST · строки 25–28

```
27 Вызывает TMap<FText3DGlyphPartPtr, float>::Add(ConstCastSharedPtr<FText3DGlyphPart>(Edge), Value)
```

<a id="sym-910886"></a>

## FText3DGlyphPart::FAvailableExpandsFar::Remove

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 30 · function

```
void FText3DGlyphPart::FAvailableExpandsFar::Remove(const FText3DGlyphPartConstPtr Edge)
```

AST · строки 30–33

```
32 Вызывает TMap<FText3DGlyphPartPtr, float>::Remove(ConstCastSharedPtr<FText3DGlyphPart>(Edge))
```

<a id="sym-910887"></a>

## FText3DGlyphPart::FText3DGlyphPart

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 36 · prototype

```
FText3DGlyphPart::FText3DGlyphPart()
```

[Разбор связанной реализации](symbols-0911.md#sym-910872)

<a id="sym-910888"></a>

## FText3DGlyphPart::FText3DGlyphPart

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 37 · prototype

```
FText3DGlyphPart::FText3DGlyphPart(const FText3DGlyphPartConstPtr & Other)
```

[Разбор связанной реализации](symbols-0911.md#sym-910873)

<a id="sym-910889"></a>

## FText3DGlyphPart::TangentsDotProduct

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 74 · prototype

```
float FText3DGlyphPart::TangentsDotProduct() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910874)

<a id="sym-910890"></a>

## FText3DGlyphPart::Length

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 75 · prototype

```
float FText3DGlyphPart::Length() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910875)

<a id="sym-910891"></a>

## FText3DGlyphPart::ResetDoneExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 77 · prototype

```
void FText3DGlyphPart::ResetDoneExpand()
```

[Разбор связанной реализации](symbols-0911.md#sym-910876)

<a id="sym-910892"></a>

## FText3DGlyphPart::ComputeTangentX

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 78 · prototype

```
void FText3DGlyphPart::ComputeTangentX()
```

[Разбор связанной реализации](symbols-0911.md#sym-910877)

<a id="sym-910893"></a>

## FText3DGlyphPart::ComputeNormal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 79 · prototype

```
bool FText3DGlyphPart::ComputeNormal()
```

[Разбор связанной реализации](symbols-0911.md#sym-910878)

<a id="sym-910894"></a>

## FText3DGlyphPart::ComputeSmooth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 80 · prototype

```
void FText3DGlyphPart::ComputeSmooth()
```

[Разбор связанной реализации](symbols-0911.md#sym-910879)

<a id="sym-910895"></a>

## FText3DGlyphPart::ComputeNormalAndSmooth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 82 · prototype

```
bool FText3DGlyphPart::ComputeNormalAndSmooth()
```

[Разбор связанной реализации](symbols-0911.md#sym-910880)

<a id="sym-910896"></a>

## FText3DGlyphPart::ResetInitialPosition

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 84 · prototype

```
void FText3DGlyphPart::ResetInitialPosition()
```

[Разбор связанной реализации](symbols-0911.md#sym-910881)

<a id="sym-910897"></a>

## FText3DGlyphPart::ComputeInitialPosition

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 85 · prototype

```
void FText3DGlyphPart::ComputeInitialPosition()
```

[Разбор связанной реализации](symbols-0911.md#sym-910882)

<a id="sym-910898"></a>

## FText3DGlyphPart::DecreaseExpandsFar

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 87 · prototype

```
void FText3DGlyphPart::DecreaseExpandsFar(const float Delta)
```

[Разбор связанной реализации](symbols-0911.md#sym-910883)

<a id="sym-910899"></a>

## FText3DGlyphPart::Expanded

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DGlyphPart.h, строка 94 · prototype

```
FVector2D FText3DGlyphPart::Expanded(const float Value) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910884)

Комментарий исходника

```
Compute position to which point will be expanded.
@param Value - Offset in surface of front cap.
@return Computed position.
```

<a id="sym-910900"></a>

## UE::Text3D::FPointHashGrid2d::FPointHashGrid2d

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.cpp, строка 8 · function

```
UE::Text3D::FPointHashGrid2d::FPointHashGrid2d(double InCellSize,int32 InInvalidValue)
```

AST · строки 8–11

```
9 Инициализирует — : Indexer(InCellSize), InvalidValue(InInvalidValue)
10 Пустое тело функции.
```

<a id="sym-910901"></a>

## UE::Text3D::FPointHashGrid2d::GetInvalidValue

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.cpp, строка 13 · function

```
int32 UE::Text3D::FPointHashGrid2d::GetInvalidValue() const
```

AST · строки 13–16

```
15 Возвращает InvalidValue
```

<a id="sym-910902"></a>

## UE::Text3D::FPointHashGrid2d::InsertPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.cpp, строка 18 · function

```
void UE::Text3D::FPointHashGrid2d::InsertPoint(int32 InValue,const FVector2D & InPosition)
```

AST · строки 18–22

```
20 Объявляет — UE::Geometry::FVector2i Index = Indexer.ToGrid(InPosition);
21 Вызывает Hash.Add(Index, InValue)
```

<a id="sym-910903"></a>

## UE::Text3D::FPointHashGrid2d::FindNearestInRadius

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.cpp, строка 24 · function

```
TPair<int32,double> UE::Text3D::FPointHashGrid2d::FindNearestInRadius(const FVector2D & InQueryPoint,double InRadius,TFunctionRef<double (int32)> InDistanceSqFunc,TFunctionRef<bool (int32)> InIgnoreFunc) const
```

AST · строки 24–64

```
26 Если (Hash.IsEmpty())
28   Возвращает TPair<int32, double>(GetInvalidValue(), TNumericLimits<double>::Max())
31 Объявляет — const UE::Geometry::FVector2i MinIndex = Indexer.ToGrid(InQueryPoint - InRadius * FVector2D::One());
32 Объявляет — const UE::Geometry::FVector2i MaxIndex = Indexer.ToGrid(InQueryPoint + InRadius * FVector2D::One());
33 Объявляет — const double RadiusSquared = InRadius * InRadius;
35 Объявляет — int32 Nearest = GetInvalidValue();
36 Объявляет — double MinDistanceSq = TNumericLimits<double>::Max();
38 Объявляет — TArray<int32> Values;
40 Цикл — for (int32 IndexY = MinIndex.Y; IndexY <= MaxIndex.Y; ++IndexY)
42   Цикл — for (int32 IndexX = MinIndex.X; IndexX <= MaxIndex.X; ++IndexX)
44     Объявляет — UE::Geometry::FVector2i Index(IndexX, IndexY);
45     Вызывает Values.Reset()
47     Вызывает Hash.MultiFind(Index, Values)
48     Перебор — for (int32 Value : Values)
50       Если (InIgnoreFunc(Value))
52         Переходит к следующей итерации — continue;
54       Объявляет — const double DistanceSquared = InDistanceSqFunc(Value);
55       Если (DistanceSquared < RadiusSquared && DistanceSquared < MinDistanceSq)
57         Записывает в Nearest значение Value
58         Записывает в MinDistanceSq значение DistanceSquared
63 Возвращает TPair<int32, double>(Nearest, MinDistanceSq)
```

<a id="sym-910904"></a>

## UE::Text3D::FPointHashGrid2d::FPointHashGrid2d

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.h, строка 24 · prototype

```
UE::Text3D::FPointHashGrid2d::FPointHashGrid2d(double InCellSize,int32 InInvalidValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910900)

Комментарий исходника

```
Construct 2D hash grid
@param InCellSize size of grid cells
@param InInvalidValue this value will be returned by queries if no valid result is found (e.g. bounded-distance query)
```

<a id="sym-910905"></a>

## UE::Text3D::FPointHashGrid2d::GetInvalidValue

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.h, строка 27 · prototype

```
int32 UE::Text3D::FPointHashGrid2d::GetInvalidValue() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910901)

Комментарий исходника

```
Invalid grid value
```

<a id="sym-910906"></a>

## UE::Text3D::FPointHashGrid2d::InsertPoint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.h, строка 34 · prototype

```
void UE::Text3D::FPointHashGrid2d::InsertPoint(int32 InValue,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0911.md#sym-910902)

Комментарий исходника

```
Insert at given position.
@param InValue the point/value to insert
@param InPosition the position associated with this value
```

<a id="sym-910907"></a>

## UE::Text3D::FPointHashGrid2d::__anon84be10240102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.h, строка 46 · function

```
UE::Text3D::FPointHashGrid2d::__anon84be10240102(const int32 data)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает false
```

<a id="sym-910908"></a>

## UE::Text3D::FPointHashGrid2d::FindNearestInRadius

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/GeometryBuilders/Text3DPointHashGrid2d.h, строка 44 · prototype

```
TPair<int32,double> UE::Text3D::FPointHashGrid2d::FindNearestInRadius(const FVector2D & InQueryPoint,double InRadius,TFunctionRef<double (int32)> InDistanceSqFunc,TFunctionRef<bool (int32)> InIgnoreFunc=[](const int32 data){}) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910903)

Комментарий исходника

```
Find nearest point in grid, within a given sphere
@param InQueryPoint the center of the query sphere
@param InRadius the radius of the query sphere
@param InDistanceSqFunc Function you provide which measures the distance between QueryPoint and a Value
@param InIgnoreFunc optional Function you may provide which will result in a Value being ignored if IgnoreFunc(Value) returns true
@return the found pair (Value,DistanceFunc(Value)), or (InvalidValue,MaxDouble) if not found
```

<a id="sym-910909"></a>

## FText3DLayout::FText3DLayout

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayout.cpp, строка 8 · function

```
FText3DLayout::FText3DLayout(const FTextBlockStyle & InStyle)
```

AST · строки 8–14

```
9 Инициализирует — : TextStyle(InStyle)
11 Объявляет — static const FSlateBrush EmptyBrush = FSlateNoResource{};
12 Вызывает TextStyle.SetUnderlineBrush(EmptyBrush)
13 Вызывает TextStyle.SetStrikeBrush(EmptyBrush)
```

<a id="sym-910910"></a>

## FText3DLayout::CreateDefaultTextRun

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayout.cpp, строка 16 · function

```
TSharedRef<IRun> FText3DLayout::CreateDefaultTextRun(const TSharedRef<FString> & NewText,const FTextRange & NewRange) const
```

AST · строки 16–21

```
20 Возвращает FSlateTextRun::Create(FRunInfo(), NewText, TextStyle, NewRange)
```

<a id="sym-910911"></a>

## FText3DLayout::FText3DLayout

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayout.h, строка 13 · prototype

```
FText3DLayout::FText3DLayout(const FTextBlockStyle & InStyle=FTextBlockStyle::GetDefault ())
```

[Разбор связанной реализации](symbols-0911.md#sym-910909)

Комментарий исходника

```
Optionally provide a custom TextBlock style.
```

<a id="sym-910912"></a>

## FText3DLayout::GetTextStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayout.h, строка 15 · function

```
const FTextBlockStyle & FText3DLayout::GetTextStyle() const
```

Границы Ctags · строки 15–18

```
17 Возвращает TextStyle
```

<a id="sym-910913"></a>

## FText3DLayout::CreateDefaultTextRun

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayout.h, строка 25 · prototype

```
TSharedRef<IRun> FText3DLayout::CreateDefaultTextRun(const TSharedRef<FString> & NewText,const FTextRange & NewRange) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910910)

Комментарий исходника

```
Required but unused override.
```

<a id="sym-910914"></a>

## FText3DLayoutShaper::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.cpp, строка 18 · function

```
TSharedPtr<FText3DLayoutShaper> FText3DLayoutShaper::Get()
```

AST · строки 18–22

```
20 Объявляет — static TSharedPtr<FText3DLayoutShaper> Instance = MakeShared<FText3DLayoutShaper>(FPrivateToken{});
21 Возвращает Instance
```

<a id="sym-910915"></a>

## FText3DLayoutShaper::ShapeBidirectionalText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.cpp, строка 24 · function

```
void FText3DLayoutShaper::ShapeBidirectionalText(const TSharedPtr<FSlateStyleSet> & InStyles,const FTextBlockStyle & InDefaultStyle,const FString & Text,const TSharedPtr<FTextLayout> & TextLayout,const TSharedPtr<FRichTextLayoutMarshaller> & TextMarshaller,TArray<UE::Text3D::Layout::FGlyphLine> & OutShapedLines)
```

AST с фрагментами · строки 24–106

```
32 Объявляет — using namespace UE::Text3D::Layout;
36 Если (!FSlateApplication::IsInitialized())
38   Завершает вызов без значения
41 Вызывает checkf(InStyles.IsValid(), TEXT("Styles set is not valid, cannot proceed")) TextLayout->ClearLines()
44 Вызывает TextLayout->ClearLineHighlights()
45 Вызывает TextLayout->ClearRunRenderers()
47 Вызывает TextMarshaller->SetDecoratorStyleSet(InStyles.Get())
48 Вызывает TextMarshaller->SetText(Text, *TextLayout)
49 Вызывает TextMarshaller->ClearDirty()
51 Вызывает TextLayout->UpdateLayout()
53 Объявляет — TArray<FTextLayout::FLineView> LineViews = TextLayout->GetLineViews();
56 Перебор — for (const FTextLayout::FLineView& Line : LineViews)
58   Объявляет — FGlyphLine& ShapedLine = OutShapedLines.AddDefaulted_GetRef();
59   Записывает в ShapedLine.TextDirection значение Line.TextBaseDirection
61   Перебор — for (const TSharedRef<ILayoutBlock>& Block : Line.Blocks)
63     Объявляет — const FTextRange RunRange = Block->GetRun()->GetTextRange();
64     Объявляет — const FTextRange BlockRange = Block->GetTextRange();
65     Объявляет — FString BlockText;
66     Вызывает Block->GetRun()->AppendTextTo(BlockText)
68     Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
69     Объявляет — const FName StyleTag(Block->GetRun()->GetRunInfo().Name);
70     Объявляет — const FSlateFontInfo& FontInfo = !StyleTag.IsNone() && InStyles->HasWidgetStyle<FTextBlockStyle>(StyleTag) ? InStyles->GetWidgetStyle<FTextBlockStyle>(StyleTag).Font : InDefaultStyle.Font;
72     Объявляет — const FShapedGlyphSequenceRef ShapedGlyphSequence = ShapedTextCacheUtil::GetShapedTextSubSequence( BlockTextContext.ShapedTextCache, FCachedShapedTextKey(RunRange, 1.0f, BlockTextContext, FontInfo), BlockRange, *BlockText, BlockTextContext.TextDirection );
80     Перебор — for (const FShapedGlyphEntry& ShapedGlyphEntry : ShapedGlyphSequence->GetGlyphsToRender())
82       Объявляет — FGlyphEntry& GlyphEntry = ShapedLine.Glyphs.Add_GetRef(ShapedGlyphEntry);
83       Записывает в GlyphEntry.StyleTag значение StyleTag
84       Записывает в GlyphEntry.Size значение FontInfo.Size
86       Ветка препроцессора — #if WITH_FREETYPE
92         Если (ShapedGlyphEntry.FontFaceData.IsValid())
94           Объявляет — const TSharedPtr<FFreeTypeFace> FontFace = ShapedGlyphEntry.FontFaceData->FontFace.Pin();
95           Если (FontFace.IsValid() && FontFace->GetFace())
97             Объявляет — const FT_Size_Metrics& SizeMetrics = FontFace->GetFace()->size->metrics;
98             Записывает в GlyphEntry.FaceSizeMetricsAscender значение SizeMetrics.ascender
99             Записывает в GlyphEntry.FaceSizeMetricsDescender значение SizeMetrics.descender
```

<a id="sym-910916"></a>

## FText3DLayoutShaper::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.h, строка 25 · prototype

```
TSharedPtr<FText3DLayoutShaper> FText3DLayoutShaper::Get()
```

[Разбор связанной реализации](symbols-0911.md#sym-910914)

Комментарий исходника

```
Returns TextShaper singleton.
```

<a id="sym-910917"></a>

## FText3DLayoutShaper::ShapeBidirectionalText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.h, строка 31 · prototype

```
void FText3DLayoutShaper::ShapeBidirectionalText(const TSharedPtr<FSlateStyleSet> & InStyles,const FTextBlockStyle & InDefaultStyle,const FString & Text,const TSharedPtr<FTextLayout> & TextLayout,const TSharedPtr<FRichTextLayoutMarshaller> & TextMarshaller,TArray<UE::Text3D::Layout::FGlyphLine> & OutShapedLines)
```

[Разбор связанной реализации](symbols-0911.md#sym-910915)

Комментарий исходника

```
Arranges the provided text to match the requested layout, accounting for scale, offsets etc.
Analogous to FSlateFontCache::ShapeBidirectionalText.
```

<a id="sym-910918"></a>

## FText3DLayoutShaper::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.h, строка 40 · prototype

```
FText3DLayoutShaper::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910919"></a>

## FText3DLayoutShaper::FText3DLayoutShaper

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.h, строка 43 · function

```
FText3DLayoutShaper::FText3DLayoutShaper(FPrivateToken)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-910920"></a>

## FText3DLayoutShaper::FText3DLayoutShaper

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.h, строка 50 · prototype

```
FText3DLayoutShaper::FText3DLayoutShaper(const FText3DLayoutShaper &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-910921"></a>

## FText3DLayoutShaper::operator =

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DLayoutShaper.h, строка 51 · prototype

```
FText3DLayoutShaper & FText3DLayoutShaper::operator =(const FText3DLayoutShaper &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-910922"></a>

## UE::Text3D::Layout::FGlyphLine::GetWidthAdvance

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphLine.cpp, строка 5 · function

```
float UE::Text3D::Layout::FGlyphLine::GetWidthAdvance(const int32 InIndex,const float InKerning,const float InWordSpacing) const
```

Границы Ctags · строки 5–28

```
7 Вызывает check(InIndex >= 0 && InIndex < Glyphs.Num())
9 Объявляет — const FGlyphEntry& Glyph = Glyphs[InIndex];
10 Объявляет — float Advance = (Glyph.Entry.XAdvance != 0) ? Glyph.Entry.XOffset + Glyph.Entry.XAdvance : Glyph.Entry.XAdvance;
12 Объявляет — const bool bFirstCharacter = InIndex == 0;
13 Объявляет — const bool bLastCharacter = InIndex == Glyphs.Num() - 1;
14 Объявляет — const bool bSkipCharacter = TextDirection == TextBiDi::ETextDirection::RightToLeft ? bLastCharacter : bFirstCharacter;
16 Если (!bSkipCharacter)
19   Обновляет Advance операцией += с (Glyph.Entry.XAdvance != 0) ? InKerning : 0.f
21   Если (!Glyph.Entry.bIsVisible)
23     Обновляет Advance операцией += с InWordSpacing
27 Возвращает Advance
```

<a id="sym-910923"></a>

## UE::Text3D::Layout::FGlyphEntry::FGlyphEntry

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphLine.h, строка 18 · prototype

```
UE::Text3D::Layout::FGlyphEntry::FGlyphEntry()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910924"></a>

## UE::Text3D::Layout::FGlyphEntry::FGlyphEntry

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphLine.h, строка 19 · function

```
UE::Text3D::Layout::FGlyphEntry::FGlyphEntry(const FShapedGlyphEntry & InEntry)
```

AST · строки 19–22

```
20 Инициализирует — : Entry(InEntry)
21 Пустое тело функции.
```

<a id="sym-910925"></a>

## UE::Text3D::Layout::FGlyphLine::GetWidthAdvance

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphLine.h, строка 48 · prototype

```
float UE::Text3D::Layout::FGlyphLine::GetWidthAdvance(const int32 InIndex,const float InKerning,const float InWordSpacing) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910922)

Комментарий исходника

```
Get's the offset from the previous character, accounting for kerning and word spacing.
```

<a id="sym-910926"></a>

## UE::Text3D::Layout::FGlyphText::IsValidGlyph

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.cpp, строка 12 · function

```
bool UE::Text3D::Layout::FGlyphText::IsValidGlyph(const FGlyphEntry & InGlyph)
```

AST · строки 12–19

```
14 Ветка препроцессора — #if WITH_FREETYPE
15   Возвращает InGlyph.Entry.HasValidGlyph() && InGlyph.Entry.bIsVisible && InGlyph.Entry.GlyphIndex != 0 && InGlyph.Entry.FontFaceData.IsValid() && InGlyph.Entry.FontFaceData->FontFace.IsValid()
16   Ветка препроцессора — #else
17     Возвращает false
```

<a id="sym-910927"></a>

## UE::Text3D::Layout::FGlyphText::FGlyphText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.cpp, строка 21 · function

```
UE::Text3D::Layout::FGlyphText::FGlyphText()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Reset()
```

<a id="sym-910928"></a>

## UE::Text3D::Layout::FGlyphText::Reset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.cpp, строка 26 · function

```
void UE::Text3D::Layout::FGlyphText::Reset()
```

AST · строки 26–34

```
28 Вызывает Kernings.Reset()
29 Вызывает FontFaces.Reset()
30 Записывает в Tracking значение 0.f
31 Записывает в WordSpacing значение 0.0f
32 Записывает в bWrap значение false
33 Вызывает Lines.Reset()
```

<a id="sym-910929"></a>

## UE::Text3D::Layout::FGlyphText::CalculateWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.cpp, строка 36 · function

```
void UE::Text3D::Layout::FGlyphText::CalculateWidth()
```

AST · строки 36–161

```
38 Объявляет — TArray<FGlyphLine> NewLines;
39 Вызывает NewLines.Reserve(Lines.Num())
41 Объявляет — int32 CharacterIndex = 0;
42 Перебор — for (const TConstEnumerateRef<FGlyphLine> GlyphLine : EnumerateRange(Lines))
44   Объявляет — FGlyphLine* CurrentLine = &NewLines.AddDefaulted_GetRef();
45   Записывает в CurrentLine->TextDirection значение GlyphLine->TextDirection
47   Объявляет — const bool bIsRTL = (GlyphLine->TextDirection == TextBiDi::ETextDirection::RightToLeft);
49   Объявляет — TArray<float> CurrentAdvances;
50   Объявляет — TArray<FGlyphEntry> CurrentWord;
51   Объявляет — float LineWidth = 0.0f;
52   Объявляет — float CurrentWordLength = 0.0f;
53   Объявляет — float MaxFontAscender = 0.0f;
54   Объявляет — float MaxFontDescender = 0.0f;
56   Объявляет — const int32 GlyphCount = GlyphLine->Glyphs.Num();
59   Объявляет — auto ForEachGlyph = [&GlyphLine, &bIsRTL](TFunctionRef<void(const FGlyphEntry& InEntry, int32 InGlyphIndex, int32 InIterationCount)> InFunctor) { int32 ProcessedCount = 0; if (bIsRTL) { for (int32 GlyphIndex = GlyphLine->Glyphs.Num() - 1; GlyphIndex >= 0; GlyphIndex--) { InFunctor(GlyphLine->Glyphs[GlyphIndex], GlyphIndex, ProcessedCount++); } } else { for (int32 GlyphIndex = 0; GlyphIndex < GlyphLine->Glyphs.Num(); GlyphIndex++) { InFunctor(GlyphLine->Glyphs[GlyphIndex], GlyphIndex, ProcessedCount++); } } };
78   Вызывает ForEachGlyph( [this, &CharacterIndex, &GlyphCount, &GlyphLine, &LineWidth, &CurrentWordLength, &CurrentLine, &MaxFontAscender, &MaxFontDescender, &NewLines, &CurrentWord, &CurrentAdvances, &bIsRTL] (const FGlyphEntry& CurrentGlyph, int32 GlyphIndex, int32 IterationCount) { const bool bVisibleGlyph = IsValidGlyph(CurrentGlyph); const int32 CharIndex = bIsRTL ? Kernings.Num() - 1 - CharacterIndex : CharacterIndex; const float CurrentKerning = bVisibleGlyph ? Kernings[CharIndex] : 0.f; const float GlyphAdv = GlyphLine->GetWidthAdvance(GlyphIndex, Tracking + CurrentKerning, WordSpacing); // If we're at the end the line or at whitespace
		            const bool bWordBreak = !bVisibleGlyph || IterationCount == GlyphCount - 1;

    				if (bWrap                               // when we're wrapping && bWordBreak // and at a word break && LineWidth > MaxWidth // and the current line is longer than the max && CurrentWordLength != LineWidth) // and the line is not just a single word that we can't break { CurrentLine->Width = LineWidth - CurrentWordLength; CurrentLine->MaxFontHeight = MaxFontAscender + MaxFontDescender; CurrentLine->MaxFontAscender = MaxFontAscender; CurrentLine->MaxFontDescender = MaxFontDescender; // Reset MaxFontAscender = 0.0f; MaxFontDescender = 0.0f; if (bIsRTL) { Algo::Reverse(CurrentLine->Glyphs); Algo::Reverse(CurrentLine->GlyphAdvances); } CurrentLine = &NewLines.AddDefaulted_GetRef(); CurrentLine->TextDirection = GlyphLine->TextDirection; LineWidth = CurrentWordLength; } LineWidth += GlyphAdv; CurrentWordLength += GlyphAdv; if (bVisibleGlyph) { #if WITH_FREETYPE const float Ascender = FMath::Max(0.0f, CurrentGlyph.FaceSizeMetricsAscender * UE::Text3D::Metrics::Convert26Dot6ToPixel); const float Descender = FMath::Max(0.0f, -CurrentGlyph.FaceSizeMetricsDescender * UE::Text3D::Metrics::Convert26Dot6ToPixel); MaxFontAscender = FMath::Max(MaxFontAscender, Ascender); MaxFontDescender = FMath::Max(MaxFontDescender, Descender); #endif } CurrentWord.Add(CurrentGlyph); CurrentAdvances.Add(GlyphAdv); if (bWordBreak) { CurrentLine->Glyphs.Append(CurrentWord); CurrentLine->GlyphAdvances.Append(CurrentAdvances); CurrentWordLength = 0.0f; CurrentWord.Reset(); CurrentAdvances.Reset(); } if (bVisibleGlyph) { CharacterIndex++; } } )
148   Записывает в CurrentLine->Width значение LineWidth
149   Записывает в CurrentLine->MaxFontHeight значение MaxFontAscender + MaxFontDescender
150   Записывает в CurrentLine->MaxFontAscender значение MaxFontAscender
151   Записывает в CurrentLine->MaxFontDescender значение MaxFontDescender
153   Если (bIsRTL)
155     Вызывает Algo::Reverse(CurrentLine->Glyphs)
156     Вызывает Algo::Reverse(CurrentLine->GlyphAdvances)
160 Записывает в Lines значение NewLines
```

<a id="sym-910930"></a>

## UE::Text3D::Layout::FGlyphText::CalculateWidth::__anona49f74a50102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.cpp, строка 60 · function

```
UE::Text3D::Layout::FGlyphText::CalculateWidth::__anona49f74a50102(TFunctionRef<void(const FGlyphEntry& InEntry, int32 InGlyphIndex, int32 InIterationCount)> InFunctor)
```

Лямбда AST · строки 60–76

```
59 Захват лямбды — [&GlyphLine, &bIsRTL]
61 Объявляет — int32 ProcessedCount = 0;
62 Если (bIsRTL)
64   Цикл — for (int32 GlyphIndex = GlyphLine->Glyphs.Num() - 1; GlyphIndex >= 0; GlyphIndex--)
66     Вызывает InFunctor(GlyphLine->Glyphs[GlyphIndex], GlyphIndex, ProcessedCount++)
69 Иначе
71   Цикл — for (int32 GlyphIndex = 0; GlyphIndex < GlyphLine->Glyphs.Num(); GlyphIndex++)
73     Вызывает InFunctor(GlyphLine->Glyphs[GlyphIndex], GlyphIndex, ProcessedCount++)
```

<a id="sym-910931"></a>

## UE::Text3D::Layout::FGlyphText::CalculateWidth::__anona49f74a50202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.cpp, строка 81 · function

```
UE::Text3D::Layout::FGlyphText::CalculateWidth::__anona49f74a50202(const FGlyphEntry& CurrentGlyph, int32 GlyphIndex, int32 IterationCount)
```

Лямбда AST · строки 81–145

```
79 Захват лямбды — [this, &CharacterIndex, &GlyphCount, &GlyphLine, &LineWidth, &CurrentWordLength, &CurrentLine, &MaxFontAscender, &MaxFontDescender, &NewLines, &CurrentWord, &CurrentAdvances, &bIsRTL]
82 Объявляет — const bool bVisibleGlyph = IsValidGlyph(CurrentGlyph);
83 Объявляет — const int32 CharIndex = bIsRTL ? Kernings.Num() - 1 - CharacterIndex : CharacterIndex;
84 Объявляет — const float CurrentKerning = bVisibleGlyph ? Kernings[CharIndex] : 0.f;
85 Объявляет — const float GlyphAdv = GlyphLine->GetWidthAdvance(GlyphIndex, Tracking + CurrentKerning, WordSpacing);
88 Объявляет — const bool bWordBreak = !bVisibleGlyph || IterationCount == GlyphCount - 1;
90 Если (bWrap // when we're wrapping && bWordBreak // and at a word break && LineWidth > MaxWidth // and the current line is longer than the max && CurrentWordLength != LineWidth)
95   Записывает в CurrentLine->Width значение LineWidth - CurrentWordLength
96   Записывает в CurrentLine->MaxFontHeight значение MaxFontAscender + MaxFontDescender
97   Записывает в CurrentLine->MaxFontAscender значение MaxFontAscender
98   Записывает в CurrentLine->MaxFontDescender значение MaxFontDescender
101   Записывает в MaxFontAscender значение 0.0f
102   Записывает в MaxFontDescender значение 0.0f
104   Если (bIsRTL)
106     Вызывает Algo::Reverse(CurrentLine->Glyphs)
107     Вызывает Algo::Reverse(CurrentLine->GlyphAdvances)
110   Записывает в CurrentLine значение &NewLines.AddDefaulted_GetRef()
111   Записывает в CurrentLine->TextDirection значение GlyphLine->TextDirection
112   Записывает в LineWidth значение CurrentWordLength
115 Обновляет LineWidth операцией += с GlyphAdv
116 Обновляет CurrentWordLength операцией += с GlyphAdv
118 Если (bVisibleGlyph)
120   Ветка препроцессора — #if WITH_FREETYPE
121     Объявляет — const float Ascender = FMath::Max(0.0f, CurrentGlyph.FaceSizeMetricsAscender * UE::Text3D::Metrics::Convert26Dot6ToPixel);
122     Объявляет — const float Descender = FMath::Max(0.0f, -CurrentGlyph.FaceSizeMetricsDescender * UE::Text3D::Metrics::Convert26Dot6ToPixel);
124     Записывает в MaxFontAscender значение FMath::Max(MaxFontAscender, Ascender)
125     Записывает в MaxFontDescender значение FMath::Max(MaxFontDescender, Descender)
129 Вызывает CurrentWord.Add(CurrentGlyph)
130 Вызывает CurrentAdvances.Add(GlyphAdv)
132 Если (bWordBreak)
134   Вызывает CurrentLine->Glyphs.Append(CurrentWord)
135   Вызывает CurrentLine->GlyphAdvances.Append(CurrentAdvances)
136   Записывает в CurrentWordLength значение 0.0f
137   Вызывает CurrentWord.Reset()
138   Вызывает CurrentAdvances.Reset()
141 Если (bVisibleGlyph)
143   Операция — CharacterIndex++
```

<a id="sym-910932"></a>

## UE::Text3D::Layout::FGlyphText::IsValidGlyph

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.h, строка 18 · prototype

```
bool UE::Text3D::Layout::FGlyphText::IsValidGlyph(const FGlyphEntry & InGlyph)
```

[Разбор связанной реализации](symbols-0911.md#sym-910926)

Комментарий исходника

```
Check if a glyph is valid and visible (can be rendered)
```

<a id="sym-910933"></a>

## UE::Text3D::Layout::FGlyphText::FGlyphText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.h, строка 20 · prototype

```
UE::Text3D::Layout::FGlyphText::FGlyphText()
```

[Разбор связанной реализации](symbols-0911.md#sym-910927)

<a id="sym-910934"></a>

## UE::Text3D::Layout::FGlyphText::Reset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.h, строка 22 · prototype

```
void UE::Text3D::Layout::FGlyphText::Reset()
```

[Разбор связанной реализации](symbols-0911.md#sym-910928)

<a id="sym-910935"></a>

## UE::Text3D::Layout::FGlyphText::CalculateWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/LayoutBuilders/Text3DShapedGlyphText.h, строка 23 · prototype

```
void UE::Text3D::Layout::FGlyphText::CalculateWidth()
```

[Разбор связанной реализации](symbols-0911.md#sym-910929)

<a id="sym-910936"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Logs/Text3DLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogText3D,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-910937"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::~FScopedMeshEditor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 20 · function

```
UText3DDynamicMeshRenderer::FScopedMeshEditor::~FScopedMeshEditor()
```

Границы Ctags · строки 20–36

```
22 Объявляет — UDynamicMeshComponent* const MeshComponent = Owner->DynamicMeshComponent;
23 Если (UpdateType != EMeshEditorUpdateType::None && IsValid(MeshComponent))
25   Если (UpdateType == EMeshEditorUpdateType::Fast)
27     Вызывает MeshComponent->NotifyMeshVertexAttributesModified()
29   Иначе
29     Если (UpdateType == EMeshEditorUpdateType::Full)
31       Вызывает MeshComponent->NotifyMeshUpdated()
34   Вызывает MeshComponent->OnMeshChanged.Broadcast()
```

<a id="sym-910938"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::EditMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 38 · function

```
void UText3DDynamicMeshRenderer::FScopedMeshEditor::EditMesh(const TFunctionRef<void (UE::Geometry::FDynamicMesh3 &)> & InFunctor,EMeshEditorUpdateType InType)
```

Границы Ctags · строки 38–47

```
40 Объявляет — UDynamicMeshComponent* const MeshComponent = Owner->DynamicMeshComponent;
41 Если (MeshComponent && MeshComponent->GetDynamicMesh())
43   Объявляет — constexpr bool bDeferChanges = true;
44   Вызывает MeshComponent->GetDynamicMesh()->EditMesh(InFunctor, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferChanges)
45   Записывает в UpdateType значение InType > UpdateType ? InType : UpdateType
```

<a id="sym-910939"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::ProcessMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 49 · function

```
void UText3DDynamicMeshRenderer::FScopedMeshEditor::ProcessMesh(const TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> & InFunctor) const
```

Границы Ctags · строки 49–56

```
51 Объявляет — UDynamicMeshComponent* const MeshComponent = Owner->DynamicMeshComponent;
52 Если (MeshComponent && MeshComponent->GetDynamicMesh())
54   Вызывает MeshComponent->GetDynamicMesh()->ProcessMesh(InFunctor)
```

<a id="sym-910940"></a>

## UText3DDynamicMeshRenderer::OnCreate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 58 · function

```
void UText3DDynamicMeshRenderer::OnCreate()
```

AST · строки 58–93

```
60 Объявляет — UText3DComponent* TextComponent = GetText3DComponent();
61 Объявляет — AActor* Owner = TextComponent->GetOwner();
62 Объявляет — const FAttachmentTransformRules AttachRule = FAttachmentTransformRules::SnapToTargetIncludingScale;
64 Если (!IsValid(DynamicMeshComponent))
66   Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(this, TEXT("Text3DDynamicMesh"))
67   Записывает в DynamicMeshComponent->CreationMethod значение EComponentCreationMethod::Instance
68   Вызывает DynamicMeshComponent->RegisterComponent()
69   Вызывает Owner->AddOwnedComponent(DynamicMeshComponent)
70   Вызывает DynamicMeshComponent->AttachToComponent(TextComponent, AttachRule)
73   Вызывает DynamicMeshComponent->SetComplexAsSimpleCollisionEnabled(true)
74   Вызывает DynamicMeshComponent->SetDeferredCollisionUpdatesEnabled(true)
75   Вызывает DynamicMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
76   Вызывает DynamicMeshComponent->SetMeshDrawPath(EDynamicMeshDrawPath::StaticDraw)
78   Вызывает ClearMesh()
80 Иначе
82   Объявляет — FDetachmentTransformRules DetachRule = FDetachmentTransformRules::KeepRelativeTransform;
83   Записывает в DetachRule.bCallModify значение false
84   Вызывает DynamicMeshComponent->DetachFromComponent(DetachRule)
85   Вызывает DynamicMeshComponent->AttachToComponent(TextComponent, AttachRule)
88   Если (!DynamicMeshComponent->IsRegistered())
90     Вызывает DynamicMeshComponent->RegisterComponent()
```

<a id="sym-910941"></a>

## UText3DDynamicMeshRenderer::OnUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 95 · function

```
void UText3DDynamicMeshRenderer::OnUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST с фрагментами · строки 95–215

```
97 Если (!DynamicMeshComponent)
99   Вызывает UE_LOGF(LogText3D, Warning, "Invalid dynamic mesh component for %ls renderer, cannot proceed!", *GetFriendlyName().ToString())
103 Объявляет — const UText3DComponent* TextComponent = GetText3DComponent();
105 Если (!ScopedMeshEditor.IsSet())
107   Записывает в ScopedMeshEditor значение FScopedMeshEditor(this)
110   Вызывает RestoreMesh(ScopedMeshEditor.GetValue())
113 Объявляет — FScopedMeshEditor& MeshEditor = ScopedMeshEditor.GetValue();
115 Если (InParameters.CurrentFlag == EText3DRendererFlags::Geometry)
117   Объявляет — UText3DGeometryExtensionBase* const GeometryExtension = TextComponent->GetGeometryExtension();
118   Записывает в DynamicMeshComponent->bAlwaysCreatePhysicsState значение false
119   Вызывает DynamicMeshComponent->SetCollisionEnabled(GeometryExtension ? GeometryExtension->GetGlyphCollisionEnabled() : ECollisionEnabled::QueryAndPhysics)
121   Вызывает AllocateGlyphMeshData(MeshEditor, TextComponent->GetCharacterCount())
123   Вызывает TextComponent->ForEachCharacter([this, &MeshEditor](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { if (const FText3DCachedMesh* CachedGlyph = InCharacter->GetGlyphMesh()) { AppendGlyphMesh(MeshEditor, InIndex, InCharacter->GetGlyphIndex(), CachedGlyph->DynamicMesh); } else { ClearGlyphMesh(MeshEditor, InIndex); } })
135   Вызывает MeshEditor.ProcessMesh( [this](const UE::Geometry::FDynamicMesh3& InMesh) { OriginalMesh = InMesh; })
141   Вызывает RefreshBounds()
143 Иначе
143   Если (InParameters.CurrentFlag == EText3DRendererFlags::Layout)
145     Объявляет — const UText3DLayoutExtensionBase* LayoutExtension = TextComponent->GetLayoutExtension();
147     Вызывает DynamicMeshComponent->SetRelativeScale3D(LayoutExtension->GetTextScale())
149     Вызывает TextComponent->ForEachCharacter([this, &MeshEditor](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { constexpr bool bReset = false; const FTransform& CharacterTransform = InCharacter->GetTransform(bReset); SetGlyphMeshTransform(MeshEditor, InIndex, CharacterTransform, InCharacter->GetVisibility()); })
156     Вызывает RefreshBounds()
158   Иначе
158     Если (InParameters.CurrentFlag == EText3DRendererFlags::Material)
160       Объявляет — using namespace UE::Text3D::Material;
162       Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
164       Вызывает TextComponent->ForEachCharacter([this, MaterialExtension](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { if (!GlyphMeshData.IsValidIndex(InIndex)) { return; } for (const int32 MaterialSlot : GlyphMeshData[InIndex].MaterialSlots) { const FName StyleTag = InCharacter->GetStyleTag(); const EText3DGroupType GroupType = static_cast<EText3DGroupType>(MaterialSlot - (InIndex * GetSlotNames().Num())); FMaterialParameters Parameters; Parameters.Group = GroupType; Parameters.Tag = StyleTag; UMaterialInterface* Material = MaterialExtension->GetMaterial(Parameters); if (Material != DynamicMeshComponent->GetMaterial(MaterialSlot)) { DynamicMeshComponent->SetMaterial(MaterialSlot, Material); } } })
188     Иначе
188       Если (InParameters.CurrentFlag == EText3DRendererFlags::Visibility)
190         Объявляет — const UText3DRenderingExtensionBase* RenderingExtension = TextComponent->GetRenderingExtension();
192         Вызывает DynamicMeshComponent->SetHiddenInGame(TextComponent->bHiddenInGame)
193         Вызывает DynamicMeshComponent->SetCastShadow(RenderingExtension->GetTextCastShadow())
194         Вызывает DynamicMeshComponent->SetCastHiddenShadow(RenderingExtension->GetTextCastHiddenShadow())
195         Вызывает DynamicMeshComponent->SetAffectDynamicIndirectLighting(RenderingExtension->GetTextAffectDynamicIndirectLighting())
196         Вызывает DynamicMeshComponent->SetAffectIndirectLightingWhileHidden(RenderingExtension->GetTextAffectIndirectLightingWhileHidden())
197         Вызывает DynamicMeshComponent->SetHoldout(RenderingExtension->GetTextHoldout())
198         Вызывает DynamicMeshComponent->SetVisibility(TextComponent->GetVisibleFlag())
200         Вызывает TextComponent->ForEachCharacter([this, &MeshEditor](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { constexpr bool bReset = false; const FTransform& CharacterTransform = InCharacter->GetTransform(bReset); SetGlyphMeshTransform(MeshEditor, InIndex, CharacterTransform, InCharacter->GetVisibility()); })
208 Если (InParameters.bIsLastFlag)
211   Вызывает SaveMesh(MeshEditor)
213   Вызывает ScopedMeshEditor.Reset()
```

<a id="sym-910942"></a>

## UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 124 · function

```
UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630102(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST · строки 124–133

```
123 Захват лямбды — [this, &MeshEditor]
125 Если (const FText3DCachedMesh* CachedGlyph = InCharacter->GetGlyphMesh())
127   Вызывает AppendGlyphMesh(MeshEditor, InIndex, InCharacter->GetGlyphIndex(), CachedGlyph->DynamicMesh)
129 Иначе
131   Вызывает ClearGlyphMesh(MeshEditor, InIndex)
```

<a id="sym-910943"></a>

## UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 137 · function

```
UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630202(const UE::Geometry::FDynamicMesh3& InMesh)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this]
138 Записывает в OriginalMesh значение InMesh
```

<a id="sym-910944"></a>

## UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 150 · function

```
UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630302(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST · строки 150–154

```
149 Захват лямбды — [this, &MeshEditor]
151 Объявляет — constexpr bool bReset = false;
152 Объявляет — const FTransform& CharacterTransform = InCharacter->GetTransform(bReset);
153 Вызывает SetGlyphMeshTransform(MeshEditor, InIndex, CharacterTransform, InCharacter->GetVisibility())
```

<a id="sym-910945"></a>

## UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 165 · function

```
UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630402(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST · строки 165–186

```
164 Захват лямбды — [this, MaterialExtension]
166 Если (!GlyphMeshData.IsValidIndex(InIndex))
168   Завершает вызов без значения
170 Перебор — for (const int32 MaterialSlot : GlyphMeshData[InIndex].MaterialSlots)
172   Объявляет — const FName StyleTag = InCharacter->GetStyleTag();
173   Объявляет — const EText3DGroupType GroupType = static_cast<EText3DGroupType>(MaterialSlot - (InIndex * GetSlotNames().Num()));
175   Объявляет — FMaterialParameters Parameters;
176   Записывает в Parameters.Group значение GroupType
177   Записывает в Parameters.Tag значение StyleTag
179   Объявляет — UMaterialInterface* Material = MaterialExtension->GetMaterial(Parameters);
181   Если (Material != DynamicMeshComponent->GetMaterial(MaterialSlot))
183     Вызывает DynamicMeshComponent->SetMaterial(MaterialSlot, Material)
```

<a id="sym-910946"></a>

## UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630502

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 201 · function

```
UText3DDynamicMeshRenderer::OnUpdate::__anone521a8630502(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — [this, &MeshEditor]
202 Объявляет — constexpr bool bReset = false;
203 Объявляет — const FTransform& CharacterTransform = InCharacter->GetTransform(bReset);
204 Вызывает SetGlyphMeshTransform(MeshEditor, InIndex, CharacterTransform, InCharacter->GetVisibility())
```

<a id="sym-910947"></a>

## UText3DDynamicMeshRenderer::OnClear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 217 · function

```
void UText3DDynamicMeshRenderer::OnClear()
```

AST · строки 217–229

```
219 Если (DynamicMeshComponent)
221   Вызывает DynamicMeshComponent->EditMesh([](FDynamicMesh3& InEditMesh) { for (const int32 TId : InEditMesh.TriangleIndicesItr()) { InEditMesh.RemoveTriangle(TId); } })
```

<a id="sym-910948"></a>

## UText3DDynamicMeshRenderer::OnClear::__anone521a8630602

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 222 · function

```
UText3DDynamicMeshRenderer::OnClear::__anone521a8630602(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 222–227

```
221 Захват лямбды — []
223 Перебор — for (const int32 TId : InEditMesh.TriangleIndicesItr())
225   Вызывает InEditMesh.RemoveTriangle(TId)
```

<a id="sym-910949"></a>

## UText3DDynamicMeshRenderer::OnDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 231 · function

```
void UText3DDynamicMeshRenderer::OnDestroy()
```

AST · строки 231–238

```
233 Если (DynamicMeshComponent)
235   Вызывает DynamicMeshComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
236   Вызывает DynamicMeshComponent->DestroyComponent()
```

<a id="sym-910950"></a>

## UText3DDynamicMeshRenderer::GetMeshType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 240 · function

```
EText3DMeshType UText3DDynamicMeshRenderer::GetMeshType() const
```

AST · строки 240–243

```
242 Возвращает EText3DMeshType::Dynamic
```

<a id="sym-910951"></a>

## UText3DDynamicMeshRenderer::GetFriendlyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 245 · function

```
FName UText3DDynamicMeshRenderer::GetFriendlyName() const
```

AST · строки 245–249

```
247 Объявляет — static const FName Name(TEXT("DynamicMeshRenderer"));
248 Возвращает Name
```

<a id="sym-910952"></a>

## UText3DDynamicMeshRenderer::OnCalculateBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 251 · function

```
FBox UText3DDynamicMeshRenderer::OnCalculateBounds() const
```

AST · строки 251–256

```
253 Объявляет — FBox Box(ForceInit);
254 Обновляет Box операцией += с DynamicMeshComponent->Bounds.GetBox()
255 Возвращает Box
```

<a id="sym-910953"></a>

## UText3DDynamicMeshRenderer::OnIterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 258 · function

```
void UText3DDynamicMeshRenderer::OnIterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

AST · строки 258–264

```
260 Если (DynamicMeshComponent)
262   Вызывает InFunc(DynamicMeshComponent)
```

<a id="sym-910954"></a>

## UText3DDynamicMeshRenderer::OnDebugModeEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 267 · function

```
void UText3DDynamicMeshRenderer::OnDebugModeEnabled()
```

AST · строки 267–271

```
269 Вызывает Super::OnDebugModeEnabled()
270 Вызывает SetDebugMode(true)
```

<a id="sym-910955"></a>

## UText3DDynamicMeshRenderer::OnDebugModeDisabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 273 · function

```
void UText3DDynamicMeshRenderer::OnDebugModeDisabled()
```

AST · строки 273–277

```
275 Вызывает Super::OnDebugModeDisabled()
276 Вызывает SetDebugMode(false)
```

<a id="sym-910956"></a>

## UText3DDynamicMeshRenderer::PostRename

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 280 · function

```
void UText3DDynamicMeshRenderer::PostRename(UObject * InOldOuter,const FName InOldName)
```

AST · строки 280–294

```
282 Вызывает Super::PostRename(InOldOuter, InOldName)
284 Объявляет — auto RenameComponent = [InOldOuter, this](UActorComponent* InComponent) { if (InComponent) { // Force trigger PostRename on the components as its one of the few places where the cached owner is updated InComponent->PostRename(InOldOuter, InComponent->GetFName()); } };
293 Вызывает RenameComponent(DynamicMeshComponent)
```

<a id="sym-910957"></a>

## UText3DDynamicMeshRenderer::PostRename::__anone521a8630702

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 285 · function

```
UText3DDynamicMeshRenderer::PostRename::__anone521a8630702(UActorComponent* InComponent)
```

Лямбда AST · строки 285–291

```
284 Захват лямбды — [InOldOuter, this]
286 Если (InComponent)
289   Вызывает InComponent->PostRename(InOldOuter, InComponent->GetFName())
```

<a id="sym-910958"></a>

## UText3DDynamicMeshRenderer::BeginDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 296 · function

```
void UText3DDynamicMeshRenderer::BeginDestroy()
```

AST · строки 296–300

```
298 Вызывает Super::BeginDestroy()
299 Вызывает ScopedMeshEditor.Reset()
```

<a id="sym-910959"></a>

## UText3DDynamicMeshRenderer::SetDebugMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 303 · function

```
void UText3DDynamicMeshRenderer::SetDebugMode(bool bInEnabled)
```

AST · строки 303–326

```
306 Объявляет — static bool bDebugModeEnabled = true;
308 Если (bDebugModeEnabled != bInEnabled)
310   Записывает в bDebugModeEnabled значение bInEnabled
312   Объявляет — FProperty* DynamicMeshComponentProperty = FindFProperty<FProperty>(UText3DDynamicMeshRenderer::StaticClass(), GET_MEMBER_NAME_CHECKED(UText3DDynamicMeshRenderer, DynamicMeshComponent));
317   Если (bInEnabled)
319     Вызывает DynamicMeshComponentProperty->SetPropertyFlags(CPF_Edit)
321   Иначе
323     Вызывает DynamicMeshComponentProperty->ClearPropertyFlags(CPF_Edit)
```

<a id="sym-910960"></a>

## UText3DDynamicMeshRenderer::AllocateGlyphMeshData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 329 · function

```
void UText3DDynamicMeshRenderer::AllocateGlyphMeshData(FScopedMeshEditor & InMeshEditor,int32 InCount)
```

AST · строки 329–340

```
331 Если (GlyphMeshData.Num() > InCount)
333   Цикл — for (int32 Index = InCount; Index < GlyphMeshData.Num(); Index++)
335     Вызывает ClearGlyphMesh(InMeshEditor, Index)
339 Вызывает GlyphMeshData.SetNum(InCount)
```

<a id="sym-910961"></a>

## UText3DDynamicMeshRenderer::AppendGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 342 · function

```
void UText3DDynamicMeshRenderer::AppendGlyphMesh(FScopedMeshEditor & InMeshEditor,uint16 InIndex,uint32 InGlyphIndex,UDynamicMesh * InMesh)
```

AST · строки 342–400

```
344 Объявляет — using namespace UE::Geometry;
346 Вызывает check(!!InMesh)
348 Если (!GlyphMeshData.IsValidIndex(InIndex))
350   Завершает вызов без значения
353 Объявляет — FBox Bounds = FBox(ForceInitToZero);
354 Вызывает InMesh->ProcessMesh([&Bounds](const FDynamicMesh3& InMesh) { Bounds = static_cast<FBox>(InMesh.GetBounds(true)); })
359 Если (GlyphMeshData[InIndex].GlyphIndex == InGlyphIndex && GlyphMeshData[InIndex].Bounds.Equals(Bounds))
361   Завершает вызов без значения
364 Вызывает ClearGlyphMesh(InMeshEditor, InIndex)
366 Записывает в GlyphMeshData[InIndex].GlyphIndex значение InGlyphIndex
367 Записывает в GlyphMeshData[InIndex].Bounds значение Bounds
368 Записывает в GlyphMeshData[InIndex].CurrentTransform значение FTransform::Identity
370 Вызывает InMeshEditor.EditMesh( [this, InMesh, InIndex, InGlyphIndex](FDynamicMesh3& InEditMesh) { InMesh->ProcessMesh([this, &InEditMesh, InIndex, InGlyphIndex](const FDynamicMesh3& InProcessMesh) { FMeshIndexMappings Mappings; FDynamicMeshEditor Editor(&InEditMesh); Editor.AppendMesh(&InProcessMesh, Mappings); TArray<int32> NewTriangles; const TMap<int32, int32>& FromToMap = Mappings.GetTriangleMap().GetForwardMap(); FDynamicMeshMaterialAttribute* MaterialAttribute = InEditMesh.Attributes()->GetMaterialID(); TArray<int32> MaterialSlots; for (const TPair<int32, int32>& FromToPair : FromToMap) { InEditMesh.SetTriangleGroup(FromToPair.Value, InIndex); const int32 MaterialID = (InIndex * UE::Text3D::Material::GetSlotNames().Num()) + MaterialAttribute->GetValue(FromToPair.Value); MaterialAttribute->SetValue(FromToPair.Value, MaterialID); MaterialSlots.AddUnique(MaterialID); } MaterialSlots.StableSort([](int32 A, int32 B) { return A > B; }); GlyphMeshData[InIndex].MaterialSlots = MoveTemp(MaterialSlots); }); }, EMeshEditorUpdateType::Full)
```

<a id="sym-910962"></a>

## UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630802

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 355 · function

```
UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630802(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [&Bounds]
356 Записывает в Bounds значение static_cast<FBox>(InMesh.GetBounds(true))
```

<a id="sym-910963"></a>

## UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630902

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 372 · function

```
UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630902(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 372–399

```
371 Захват лямбды — [this, InMesh, InIndex, InGlyphIndex]
373 Вызывает InMesh->ProcessMesh([this, &InEditMesh, InIndex, InGlyphIndex](const FDynamicMesh3& InProcessMesh) { FMeshIndexMappings Mappings; FDynamicMeshEditor Editor(&InEditMesh); Editor.AppendMesh(&InProcessMesh, Mappings); TArray<int32> NewTriangles; const TMap<int32, int32>& FromToMap = Mappings.GetTriangleMap().GetForwardMap(); FDynamicMeshMaterialAttribute* MaterialAttribute = InEditMesh.Attributes()->GetMaterialID(); TArray<int32> MaterialSlots; for (const TPair<int32, int32>& FromToPair : FromToMap) { InEditMesh.SetTriangleGroup(FromToPair.Value, InIndex); const int32 MaterialID = (InIndex * UE::Text3D::Material::GetSlotNames().Num()) + MaterialAttribute->GetValue(FromToPair.Value); MaterialAttribute->SetValue(FromToPair.Value, MaterialID); MaterialSlots.AddUnique(MaterialID); } MaterialSlots.StableSort([](int32 A, int32 B) { return A > B; }); GlyphMeshData[InIndex].MaterialSlots = MoveTemp(MaterialSlots); })
```

<a id="sym-910964"></a>

## UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630902::__anone521a8630a02

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 374 · function

```
UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630902::__anone521a8630a02(const FDynamicMesh3& InProcessMesh)
```

Лямбда AST · строки 374–398

```
373 Захват лямбды — [this, &InEditMesh, InIndex, InGlyphIndex]
375 Объявляет — FMeshIndexMappings Mappings;
376 Объявляет — FDynamicMeshEditor Editor(&InEditMesh);
377 Вызывает Editor.AppendMesh(&InProcessMesh, Mappings)
379 Объявляет — TArray<int32> NewTriangles;
380 Объявляет — const TMap<int32, int32>& FromToMap = Mappings.GetTriangleMap().GetForwardMap();
381 Объявляет — FDynamicMeshMaterialAttribute* MaterialAttribute = InEditMesh.Attributes()->GetMaterialID();
383 Объявляет — TArray<int32> MaterialSlots;
384 Перебор — for (const TPair<int32, int32>& FromToPair : FromToMap)
386   Вызывает InEditMesh.SetTriangleGroup(FromToPair.Value, InIndex)
387   Объявляет — const int32 MaterialID = (InIndex * UE::Text3D::Material::GetSlotNames().Num()) + MaterialAttribute->GetValue(FromToPair.Value);
388   Вызывает MaterialAttribute->SetValue(FromToPair.Value, MaterialID)
389   Вызывает MaterialSlots.AddUnique(MaterialID)
392 Вызывает MaterialSlots.StableSort([](int32 A, int32 B) { return A > B; })
397 Записывает в GlyphMeshData[InIndex].MaterialSlots значение MoveTemp(MaterialSlots)
```

<a id="sym-910965"></a>

## UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630902::__anone521a8630a02::__anone521a8630b02

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 393 · function

```
UText3DDynamicMeshRenderer::AppendGlyphMesh::__anone521a8630902::__anone521a8630a02::__anone521a8630b02(int32 A, int32 B)
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — []
394 Возвращает A > B
```

<a id="sym-910966"></a>

## UText3DDynamicMeshRenderer::ClearMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 402 · function

```
void UText3DDynamicMeshRenderer::ClearMesh()
```

AST · строки 402–414

```
404 Вызывает GlyphMeshData.Reset()
405 Вызывает DynamicMeshComponent->EditMesh([](FDynamicMesh3& InEditMesh) { InEditMesh.Clear(); InEditMesh.EnableTriangleGroups(); InEditMesh.EnableAttributes(); InEditMesh.Attributes()->EnableMaterialID(); InEditMesh.Attributes()->EnableTangents(); InEditMesh.Attributes()->SetNumUVLayers(1); })
```

<a id="sym-910967"></a>

## UText3DDynamicMeshRenderer::ClearMesh::__anone521a8630c02

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 406 · function

```
UText3DDynamicMeshRenderer::ClearMesh::__anone521a8630c02(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 406–413

```
405 Захват лямбды — []
407 Вызывает InEditMesh.Clear()
408 Вызывает InEditMesh.EnableTriangleGroups()
409 Вызывает InEditMesh.EnableAttributes()
410 Вызывает InEditMesh.Attributes()->EnableMaterialID()
411 Вызывает InEditMesh.Attributes()->EnableTangents()
412 Вызывает InEditMesh.Attributes()->SetNumUVLayers(1)
```

<a id="sym-910968"></a>

## UText3DDynamicMeshRenderer::ClearGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 416 · function

```
void UText3DDynamicMeshRenderer::ClearGlyphMesh(FScopedMeshEditor & InMeshEditor,uint16 InIndex)
```

AST · строки 416–437

```
418 Объявляет — using namespace UE::Geometry;
421 Вызывает InMeshEditor.EditMesh( [this, InIndex](FDynamicMesh3& InEditMesh) { TArray<int32> TrianglesToDelete; for (const int32 Tid : InEditMesh.TriangleIndicesItr()) { if (InEditMesh.GetTriangleGroup(Tid) == InIndex) { TrianglesToDelete.Add(Tid); } } FDynamicMeshEditor Editor(&InEditMesh); Editor.RemoveTriangles(TrianglesToDelete, /** RemoveIsolatedVertices*/ true); InEditMesh.CompactInPlace(); }, EMeshEditorUpdateType::Full)
```

<a id="sym-910969"></a>

## UText3DDynamicMeshRenderer::ClearGlyphMesh::__anone521a8630d02

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 423 · function

```
UText3DDynamicMeshRenderer::ClearGlyphMesh::__anone521a8630d02(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 423–436

```
422 Захват лямбды — [this, InIndex]
424 Объявляет — TArray<int32> TrianglesToDelete;
425 Перебор — for (const int32 Tid : InEditMesh.TriangleIndicesItr())
427   Если (InEditMesh.GetTriangleGroup(Tid) == InIndex)
429     Вызывает TrianglesToDelete.Add(Tid)
433 Объявляет — FDynamicMeshEditor Editor(&InEditMesh);
434 Вызывает Editor.RemoveTriangles(TrianglesToDelete, /** RemoveIsolatedVertices*/ true)
435 Вызывает InEditMesh.CompactInPlace()
```

<a id="sym-910970"></a>

## UText3DDynamicMeshRenderer::SetGlyphMeshTransform

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 439 · function

```
void UText3DDynamicMeshRenderer::SetGlyphMeshTransform(FScopedMeshEditor & InMeshEditor,uint16 InIndex,const FTransform & InTransform,bool bInVisible)
```

AST · строки 439–532

```
441 Объявляет — using namespace UE::Geometry;
443 Если (!GlyphMeshData.IsValidIndex(InIndex))
445   Завершает вызов без значения
448 Объявляет — FGlyphMeshData& GlyphData = GlyphMeshData[InIndex];
450 Если (!GlyphData.bVisible && GlyphData.bVisible == bInVisible)
452   Завершает вызов без значения
455 Записывает в GlyphData.bVisible значение bInVisible
457 Объявляет — const FVector TargetScale = GlyphData.bVisible ? InTransform.GetScale3D().ComponentMax(FVector(UE_KINDA_SMALL_NUMBER)) : FVector(UE_KINDA_SMALL_NUMBER);
458 Объявляет — const FTransform TargetTransform(InTransform.GetRotation(), InTransform.GetTranslation(), TargetScale);
460 Если (GlyphData.CurrentTransform.Equals(TargetTransform))
462   Завершает вызов без значения
465 Объявляет — const bool bUseOriginalMesh = OriginalMesh.IsSet();
467 Объявляет — const FTransform3d InverseTransform = bUseOriginalMesh ? FTransform3d::Identity : GlyphData.CurrentTransform.Inverse();
468 Объявляет — const FQuat DeltaRotation = bUseOriginalMesh ? TargetTransform.GetRotation() : TargetTransform.GetRotation() * GlyphData.CurrentTransform.GetRotation().Inverse();
470 Вызывает InMeshEditor.EditMesh([InIndex, &GlyphData, &InverseTransform, &DeltaRotation, &TargetTransform, &OriginalMesh=OriginalMesh, bUseOriginalMesh](FDynamicMesh3& InEditMesh) { const FDynamicMesh3& ReferenceMesh = bUseOriginalMesh ? *OriginalMesh : InEditMesh; FDynamicMeshNormalOverlay* Normals = InEditMesh.Attributes()->PrimaryNormals(); FDynamicMeshNormalOverlay* Tangents = InEditMesh.Attributes()->PrimaryTangents(); const FDynamicMeshNormalOverlay* ReferenceNormals = ReferenceMesh.Attributes()->PrimaryNormals(); const FDynamicMeshNormalOverlay* ReferenceTangents = ReferenceMesh.Attributes()->PrimaryTangents(); TSet<int32> VerticesToTransform; TSet<int32> NormalsToTransform; TSet<int32> TangentsToTransform; for (const int32 TId : InEditMesh.TriangleIndicesItr()) { if (InEditMesh.GetTriangleGroup(TId) == InIndex) { FIndex3i Tri = InEditMesh.GetTriangle(TId); VerticesToTransform.Add(Tri.A); VerticesToTransform.Add(Tri.B); VerticesToTransform.Add(Tri.C); NormalsToTransform.Add(Normals->GetElementIDAtVertex(TId, Tri.A)); NormalsToTransform.Add(Normals->GetElementIDAtVertex(TId, Tri.B)); NormalsToTransform.Add(Normals->GetElementIDAtVertex(TId, Tri.C)); TangentsToTransform.Add(Tangents->GetElementIDAtVertex(TId, Tri.A)); TangentsToTransform.Add(Tangents->GetElementIDAtVertex(TId, Tri.B)); TangentsToTransform.Add(Tangents->GetElementIDAtVertex(TId, Tri.C)); } } for (const int32 VId : VerticesToTransform) { FVector3d LocalPos = InverseTransform.TransformPosition(ReferenceMesh.GetVertex(VId)); FVector3d NewWorldPos = TargetTransform.TransformPosition(LocalPos); InEditMesh.SetVertex(VId, NewWorldPos); } for (const int32 NId : NormalsToTransform) { if (NId != FDynamicMesh3::InvalidID) { FVector3f Normal = ReferenceNormals->GetElement(NId); FVector3d NewNormal = DeltaRotation.RotateVector((FVector3d)Normal); Normals->SetElement(NId, (FVector3f)NewNormal.GetSafeNormal()); } } for (const int32 TId : TangentsToTransform) { if (TId != FDynamicMesh3::InvalidID) { FVector3f Tangent = ReferenceTangents->GetElement(TId); FVector3d NewTangent = DeltaRotation.RotateVector((FVector3d)Tangent); Tangents->SetElement(TId, (FVector3f)NewTangent.GetSafeNormal()); } } }, EMeshEditorUpdateType::Fast)
531 Записывает в GlyphData.CurrentTransform значение TargetTransform
```

<a id="sym-910971"></a>

## UText3DDynamicMeshRenderer::SetGlyphMeshTransform::__anone521a8630e02

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 471 · function

```
UText3DDynamicMeshRenderer::SetGlyphMeshTransform::__anone521a8630e02(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 471–529

```
470 Захват лямбды — [InIndex, &GlyphData, &InverseTransform, &DeltaRotation, &TargetTransform, &OriginalMesh=OriginalMesh, bUseOriginalMesh]
472 Объявляет — const FDynamicMesh3& ReferenceMesh = bUseOriginalMesh ? *OriginalMesh : InEditMesh;
474 Объявляет — FDynamicMeshNormalOverlay* Normals = InEditMesh.Attributes()->PrimaryNormals();
475 Объявляет — FDynamicMeshNormalOverlay* Tangents = InEditMesh.Attributes()->PrimaryTangents();
477 Объявляет — const FDynamicMeshNormalOverlay* ReferenceNormals = ReferenceMesh.Attributes()->PrimaryNormals();
478 Объявляет — const FDynamicMeshNormalOverlay* ReferenceTangents = ReferenceMesh.Attributes()->PrimaryTangents();
480 Объявляет — TSet<int32> VerticesToTransform;
481 Объявляет — TSet<int32> NormalsToTransform;
482 Объявляет — TSet<int32> TangentsToTransform;
483 Перебор — for (const int32 TId : InEditMesh.TriangleIndicesItr())
485   Если (InEditMesh.GetTriangleGroup(TId) == InIndex)
487     Объявляет — FIndex3i Tri = InEditMesh.GetTriangle(TId);
489     Вызывает VerticesToTransform.Add(Tri.A)
490     Вызывает VerticesToTransform.Add(Tri.B)
491     Вызывает VerticesToTransform.Add(Tri.C)
493     Вызывает NormalsToTransform.Add(Normals->GetElementIDAtVertex(TId, Tri.A))
494     Вызывает NormalsToTransform.Add(Normals->GetElementIDAtVertex(TId, Tri.B))
495     Вызывает NormalsToTransform.Add(Normals->GetElementIDAtVertex(TId, Tri.C))
497     Вызывает TangentsToTransform.Add(Tangents->GetElementIDAtVertex(TId, Tri.A))
498     Вызывает TangentsToTransform.Add(Tangents->GetElementIDAtVertex(TId, Tri.B))
499     Вызывает TangentsToTransform.Add(Tangents->GetElementIDAtVertex(TId, Tri.C))
503 Перебор — for (const int32 VId : VerticesToTransform)
505   Объявляет — FVector3d LocalPos = InverseTransform.TransformPosition(ReferenceMesh.GetVertex(VId));
506   Объявляет — FVector3d NewWorldPos = TargetTransform.TransformPosition(LocalPos);
507   Вызывает InEditMesh.SetVertex(VId, NewWorldPos)
510 Перебор — for (const int32 NId : NormalsToTransform)
512   Если (NId != FDynamicMesh3::InvalidID)
514     Объявляет — FVector3f Normal = ReferenceNormals->GetElement(NId);
515     Объявляет — FVector3d NewNormal = DeltaRotation.RotateVector((FVector3d)Normal);
516     Вызывает Normals->SetElement(NId, (FVector3f)NewNormal.GetSafeNormal())
520 Перебор — for (const int32 TId : TangentsToTransform)
522   Если (TId != FDynamicMesh3::InvalidID)
524     Объявляет — FVector3f Tangent = ReferenceTangents->GetElement(TId);
525     Объявляет — FVector3d NewTangent = DeltaRotation.RotateVector((FVector3d)Tangent);
526     Вызывает Tangents->SetElement(TId, (FVector3f)NewTangent.GetSafeNormal())
```

<a id="sym-910972"></a>

## UText3DDynamicMeshRenderer::SaveMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 534 · function

```
void UText3DDynamicMeshRenderer::SaveMesh(const FScopedMeshEditor & InMeshEditor)
```

AST · строки 534–540

```
536 Вызывает InMeshEditor.ProcessMesh([this](const FDynamicMesh3& EditMesh) { CachedMesh = EditMesh; })
```

<a id="sym-910973"></a>

## UText3DDynamicMeshRenderer::SaveMesh::__anone521a8630f02

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 537 · function

```
UText3DDynamicMeshRenderer::SaveMesh::__anone521a8630f02(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — [this]
538 Записывает в CachedMesh значение EditMesh
```

<a id="sym-910974"></a>

## UText3DDynamicMeshRenderer::RestoreMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 542 · function

```
void UText3DDynamicMeshRenderer::RestoreMesh(FScopedMeshEditor & InMeshEditor)
```

AST · строки 542–552

```
544 Если (CachedMesh.IsSet())
546   Вызывает InMeshEditor.EditMesh([this](FDynamicMesh3& EditMesh) { EditMesh = MoveTemp(CachedMesh.GetValue()); CachedMesh.Reset(); }, EMeshEditorUpdateType::Fast)
```

<a id="sym-910975"></a>

## UText3DDynamicMeshRenderer::RestoreMesh::__anone521a8631002

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.cpp, строка 547 · function

```
UText3DDynamicMeshRenderer::RestoreMesh::__anone521a8631002(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [this]
548 Записывает в EditMesh значение MoveTemp(CachedMesh.GetValue())
549 Вызывает CachedMesh.Reset()
```

<a id="sym-910976"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::FScopedMeshEditor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 45 · function

```
UText3DDynamicMeshRenderer::FScopedMeshEditor::FScopedMeshEditor(UText3DDynamicMeshRenderer * InComponent)
```

AST · строки 45–47

```
46 Инициализирует — : Owner(InComponent)
47 Пустое тело функции.
```

<a id="sym-910977"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::~FScopedMeshEditor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 49 · prototype

```
UText3DDynamicMeshRenderer::FScopedMeshEditor::~FScopedMeshEditor()
```

[Разбор связанной реализации](symbols-0911.md#sym-910937)

<a id="sym-910978"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::EditMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 50 · prototype

```
void UText3DDynamicMeshRenderer::FScopedMeshEditor::EditMesh(const TFunctionRef<void (UE::Geometry::FDynamicMesh3 &)> & InFunctor,EMeshEditorUpdateType InType)
```

[Разбор связанной реализации](symbols-0911.md#sym-910938)

<a id="sym-910979"></a>

## UText3DDynamicMeshRenderer::FScopedMeshEditor::ProcessMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 51 · prototype

```
void UText3DDynamicMeshRenderer::FScopedMeshEditor::ProcessMesh(const TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> & InFunctor) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910939)

<a id="sym-910980"></a>

## UText3DDynamicMeshRenderer::OnCreate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 59 · prototype

```
void UText3DDynamicMeshRenderer::OnCreate()
```

[Разбор связанной реализации](symbols-0911.md#sym-910940)

Комментарий исходника

```
~ Begin UText3DRendererBase
```

<a id="sym-910981"></a>

## UText3DDynamicMeshRenderer::OnUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 60 · prototype

```
void UText3DDynamicMeshRenderer::OnUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910941)

<a id="sym-910982"></a>

## UText3DDynamicMeshRenderer::OnClear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 61 · prototype

```
void UText3DDynamicMeshRenderer::OnClear()
```

[Разбор связанной реализации](symbols-0911.md#sym-910947)

<a id="sym-910983"></a>

## UText3DDynamicMeshRenderer::OnDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 62 · prototype

```
void UText3DDynamicMeshRenderer::OnDestroy()
```

[Разбор связанной реализации](symbols-0911.md#sym-910949)

<a id="sym-910984"></a>

## UText3DDynamicMeshRenderer::GetMeshType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 63 · prototype

```
EText3DMeshType UText3DDynamicMeshRenderer::GetMeshType() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910950)

<a id="sym-910985"></a>

## UText3DDynamicMeshRenderer::GetFriendlyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 64 · prototype

```
FName UText3DDynamicMeshRenderer::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910951)

<a id="sym-910986"></a>

## UText3DDynamicMeshRenderer::OnCalculateBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 65 · prototype

```
FBox UText3DDynamicMeshRenderer::OnCalculateBounds() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910952)

<a id="sym-910987"></a>

## UText3DDynamicMeshRenderer::OnIterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 66 · prototype

```
void UText3DDynamicMeshRenderer::OnIterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910953)

<a id="sym-910988"></a>

## UText3DDynamicMeshRenderer::OnDebugModeEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 68 · prototype

```
void UText3DDynamicMeshRenderer::OnDebugModeEnabled()
```

[Разбор связанной реализации](symbols-0911.md#sym-910954)

<a id="sym-910989"></a>

## UText3DDynamicMeshRenderer::OnDebugModeDisabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 69 · prototype

```
void UText3DDynamicMeshRenderer::OnDebugModeDisabled()
```

[Разбор связанной реализации](symbols-0911.md#sym-910955)

<a id="sym-910990"></a>

## UText3DDynamicMeshRenderer::PostRename

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 74 · prototype

```
void UText3DDynamicMeshRenderer::PostRename(UObject * InOldOuter,const FName InOldName)
```

[Разбор связанной реализации](symbols-0911.md#sym-910956)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-910991"></a>

## UText3DDynamicMeshRenderer::BeginDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 75 · prototype

```
void UText3DDynamicMeshRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0911.md#sym-910958)

<a id="sym-910992"></a>

## UText3DDynamicMeshRenderer::SetDebugMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 79 · prototype

```
void UText3DDynamicMeshRenderer::SetDebugMode(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910959)

<a id="sym-910993"></a>

## UText3DDynamicMeshRenderer::AllocateGlyphMeshData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 82 · prototype

```
void UText3DDynamicMeshRenderer::AllocateGlyphMeshData(FScopedMeshEditor & InMeshEditor,int32 InCount)
```

[Разбор связанной реализации](symbols-0911.md#sym-910960)

<a id="sym-910994"></a>

## UText3DDynamicMeshRenderer::AppendGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 83 · prototype

```
void UText3DDynamicMeshRenderer::AppendGlyphMesh(FScopedMeshEditor & InMeshEditor,uint16 InIndex,uint32 InGlyphIndex,UDynamicMesh * InMesh)
```

[Разбор связанной реализации](symbols-0911.md#sym-910961)

<a id="sym-910995"></a>

## UText3DDynamicMeshRenderer::ClearMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 84 · prototype

```
void UText3DDynamicMeshRenderer::ClearMesh()
```

[Разбор связанной реализации](symbols-0911.md#sym-910966)

<a id="sym-910996"></a>

## UText3DDynamicMeshRenderer::ClearGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 85 · prototype

```
void UText3DDynamicMeshRenderer::ClearGlyphMesh(FScopedMeshEditor & InMeshEditor,uint16 InIndex)
```

[Разбор связанной реализации](symbols-0911.md#sym-910968)

<a id="sym-910997"></a>

## UText3DDynamicMeshRenderer::SetGlyphMeshTransform

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 86 · prototype

```
void UText3DDynamicMeshRenderer::SetGlyphMeshTransform(FScopedMeshEditor & InMeshEditor,uint16 InIndex,const FTransform & InTransform,bool bInVisible)
```

[Разбор связанной реализации](symbols-0911.md#sym-910970)

<a id="sym-910998"></a>

## UText3DDynamicMeshRenderer::SaveMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 88 · prototype

```
void UText3DDynamicMeshRenderer::SaveMesh(const FScopedMeshEditor & InMeshEditor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910972)

<a id="sym-910999"></a>

## UText3DDynamicMeshRenderer::RestoreMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/DynamicMesh/Text3DDynamicMeshRenderer.h, строка 89 · prototype

```
void UText3DDynamicMeshRenderer::RestoreMesh(FScopedMeshEditor & InMeshEditor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910974)

<a id="sym-911000"></a>

## UText3DStaticMeshesRenderer::OnCreate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 42 · function

```
void UText3DStaticMeshesRenderer::OnCreate()
```

AST · строки 42–81

```
44 Объявляет — UText3DComponent* TextComponent = GetText3DComponent();
45 Объявляет — AActor* Owner = TextComponent->GetOwner();
46 Объявляет — const FAttachmentTransformRules AttachRule = FAttachmentTransformRules::SnapToTargetIncludingScale;
48 Если (!IsValid(TextRoot))
50   Записывает в TextRoot значение NewObject<USceneComponent>(this, TEXT("TextRoot"))
51   Записывает в TextRoot->CreationMethod значение EComponentCreationMethod::Instance
52   Вызывает TextRoot->RegisterComponent()
53   Вызывает Owner->AddOwnedComponent(TextRoot)
54   Вызывает TextRoot->AttachToComponent(TextComponent, AttachRule)
56 Иначе
58   Объявляет — FDetachmentTransformRules DetachRule = FDetachmentTransformRules::KeepRelativeTransform;
59   Записывает в DetachRule.bCallModify значение false
60   Вызывает TextRoot->DetachFromComponent(DetachRule)
61   Вызывает TextRoot->AttachToComponent(TextComponent, AttachRule)
65   Если (!TextRoot->IsRegistered())
67     Вызывает TextRoot->RegisterComponent()
70   Если (TextRoot->GetOwner() != Owner)
74     Объявляет — constexpr ERenameFlags RenameFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty;
75     Вызывает TextRoot->Rename(nullptr, GetTransientPackage(), RenameFlags)
76     Вызывает TextRoot->Rename(nullptr, this, RenameFlags)
80 Вызывает AllocateComponents(0)
```

