# Записи 218001–219000

[По модулям](README.md) · [Предыдущий том](symbols-0218.md) · [Следующий том](symbols-0220.md)

<a id="sym-218001"></a>

## UChaosCache::EvaluateEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 810 · function

```
void UChaosCache::EvaluateEvents(FPlaybackTickRecord & InTickRecord,TMap<FName,TArray<FCacheEventHandle>> & OutEvents) const
```

AST · строки 810–850

```
812 Вызывает OutEvents.Reset()
814 Перебор — for(const TTuple<FName, FCacheEventTrack>& Track : EventTracks)
816   Объявляет — const FCacheEventTrack& TrackRef = Track.Value;
817   Если (TrackRef.Num() == 0)
819     Переходит к следующей итерации — continue;
822   Объявляет — int32* BeginIndexPtr = InTickRecord.LastEventPerTrack.Find(Track.Key);
823   Объявляет — const int32 BeginIndex = BeginIndexPtr ? *BeginIndexPtr : 0;
825   Объявляет — TConstArrayView<float> TimeStampView(&TrackRef.TimeStamps[BeginIndex], TrackRef.TimeStamps.Num() - BeginIndex);
827   Объявляет — int32 BeginEventIndex = Algo::UpperBound(TimeStampView, InTickRecord.LastTime) + BeginIndex;
828   Объявляет — const int32 EndEventIndex = Algo::UpperBound(TimeStampView, InTickRecord.GetTime()) + BeginIndex;
830   Объявляет — TArray<FCacheEventHandle> NewHandles;
831   Вызывает NewHandles.Reserve(EndEventIndex - BeginEventIndex)
834   Цикл с условием — while(BeginEventIndex != EndEventIndex)
836     Вызывает NewHandles.Add(TrackRef.GetEventHandle(BeginEventIndex))
837     Операция — ++BeginEventIndex
841   Если (NewHandles.Num() > 0)
843     Объявляет — int32& OutBeginIndex = BeginIndexPtr ? *BeginIndexPtr : InTickRecord.LastEventPerTrack.Add(Track.Key);
844     Записывает в OutBeginIndex значение NewHandles.Last().Index
847     Вызывает OutEvents.Add(TTuple<FName, TArray<FCacheEventHandle>>(Track.Key, MoveTemp(NewHandles)))
```

<a id="sym-218002"></a>

## UChaosCache::CompressChannelsData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 852 · function

```
void UChaosCache::CompressChannelsData(float ErrorThreshold,float SampleRate)
```

AST · строки 852–865

```
854 Перебор — for(TPair<FName, FRichCurves>& ChannelData : ChannelsTracks)
856   Объявляет — FCompressedRichCurves &CompressedRichCurves = CompressedChannelsTracks.FindOrAdd(ChannelData.Key);
857   Объявляет — const int32 NumCurves = ChannelData.Value.RichCurves.Num();
858   Вызывает CompressedRichCurves.CompressedRichCurves.SetNum(NumCurves)
859   Вызывает ::ParallelFor(NumCurves, [&ChannelData, &CompressedRichCurves, ErrorThreshold, SampleRate](int32 CurveIndex) { ChannelData.Value.RichCurves[CurveIndex].CompressCurve(CompressedRichCurves.CompressedRichCurves[CurveIndex], ErrorThreshold, SampleRate); }, false)
864 Вызывает ChannelsTracks.Reset()
```

<a id="sym-218003"></a>

## UChaosCache::CompressChannelsData::__anond303ba210202

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 860 · function

```
UChaosCache::CompressChannelsData::__anond303ba210202(int32 CurveIndex)
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [&ChannelData, &CompressedRichCurves, ErrorThreshold, SampleRate]
861 Вызывает ChannelData.Value.RichCurves[CurveIndex].CompressCurve(CompressedRichCurves.CompressedRichCurves[CurveIndex], ErrorThreshold, SampleRate)
```

<a id="sym-218004"></a>

## FParticleTransformTrack::Evaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 867 · function

```
FTransform FParticleTransformTrack::Evaluate(float InCacheTime,const FTransform * MassToLocal,EChaosCacheInterpolationMode InterpolationMode) const
```

AST · строки 867–923

```
869 Вызывает QUICK_SCOPE_CYCLE_COUNTER(QSTAT_EvalParticleTransformTrack)
870 Объявляет — const int32 NumKeys = GetNumKeys();
872 Объявляет — FTransform Result{FTransform::Identity};
873 Если (NumKeys > 0)
875   Объявляет — const float ClampedTime = FMath::Clamp(InCacheTime, KeyTimestamps[0], KeyTimestamps.Last());
877   Объявляет — const int32 UpperKeyIndex = GetUpperBoundEvaluationIndex(ClampedTime);
878   Объявляет — const int32 LowerKeyIndex = FMath::Max(0, (UpperKeyIndex-1));
878   Операция — ;
880   Объявляет — const FTransform LowerTransform = EvaluateAt(LowerKeyIndex);
881   Объявляет — const FTransform UpperTransform = EvaluateAt(UpperKeyIndex);
883   Объявляет — const FTransform TransformA = (MassToLocal)? (*MassToLocal * LowerTransform): LowerTransform;
884   Объявляет — const FTransform TransformB = (MassToLocal)? (*MassToLocal * UpperTransform): UpperTransform;
886   Объявляет — const float Interval = KeyTimestamps[UpperKeyIndex] - KeyTimestamps[LowerKeyIndex];
887   Объявляет — const float Alpha = (Interval > 0)? ((ClampedTime - KeyTimestamps[LowerKeyIndex]) / Interval): 0.0f;
888   Вызывает ensure(Alpha >= 0.f && Alpha <= 1.f)
890   Если (bChaosCacheUseInterpolation)
892     Если (InterpolationMode == EChaosCacheInterpolationMode::QuatInterp)
894       Вызывает Result.Blend(TransformA, TransformB, Alpha)
896     Иначе
896       Если (InterpolationMode == EChaosCacheInterpolationMode::EulerInterp)
898         Вызывает Result.SetTranslation(FMath::Lerp(TransformA.GetTranslation(), TransformB.GetTranslation(), Alpha))
899         Вызывает Result.SetScale3D(FMath::Lerp(TransformA.GetScale3D(), TransformB.GetScale3D(), Alpha))
901         Объявляет — const FRotator RotatorA = TransformA.Rotator();
902         Объявляет — const FRotator RotatorB = TransformB.Rotator();
903         Объявляет — const FRotator DeltaRotator = RotatorB - RotatorA;
904         Вызывает Result.SetRotation(FQuat(RotatorA + Alpha * DeltaRotator))
906       Иначе
908         Объявляет — FTransform AdjustedTransformB(TransformB);
909         Если ((TransformB.GetRotation() | TransformA.GetRotation()) < 0.0f)
911           Вызывает AdjustedTransformB.SetRotation(TransformB.GetRotation() * -1.0f)
913         Записывает в Result значение (FDualQuat(TransformA) * (1 - Alpha) + FDualQuat(AdjustedTransformB) * Alpha).Normalized().AsFTransform(FMath::Lerp(TransformA.GetScale3D(), AdjustedTransformB.GetScale3D(), Alpha))
916   Иначе
918     Записывает в Result значение TransformA
922 Возвращает Result
```

<a id="sym-218005"></a>

## FParticleTransformTrack::GetUpperBoundEvaluationIndex

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 925 · function

```
int32 FParticleTransformTrack::GetUpperBoundEvaluationIndex(float InCacheTime) const
```

AST · строки 925–932

```
927 Если (KeyTimestamps.Num() == 0)
929   Возвращает 0
931 Возвращает FMath::Clamp(Algo::UpperBound(KeyTimestamps, InCacheTime), 0, KeyTimestamps.Num()-1)
```

<a id="sym-218006"></a>

## FParticleTransformTrack::EvaluateAt

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 934 · function

```
FTransform FParticleTransformTrack::EvaluateAt(int32 Index) const
```

AST · строки 934–941

```
936 Если (KeyTimestamps.Num() == 0)
938   Возвращает FTransform::Identity
940 Возвращает FTransform{FQuat(RawTransformTrack.RotKeys[Index]), FVector(RawTransformTrack.PosKeys[Index])}
```

<a id="sym-218007"></a>

## FParticleTransformTrack::GetNumKeys

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 943 · function

```
const int32 FParticleTransformTrack::GetNumKeys() const
```

Возвращает результат KeyTimestamps.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает KeyTimestamps.Num()
```

<a id="sym-218008"></a>

## FParticleTransformTrack::GetDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 948 · function

```
const float FParticleTransformTrack::GetDuration() const
```

AST · строки 948–955

```
950 Если (GetNumKeys() > 1)
952   Возвращает KeyTimestamps.Last() - KeyTimestamps[0]
954 Возвращает 0.0f
```

<a id="sym-218009"></a>

## FParticleTransformTrack::GetBeginTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 957 · function

```
const float FParticleTransformTrack::GetBeginTime() const
```

AST · строки 957–966

```
959 Объявляет — const int32 NumKeys = GetNumKeys();
960 Если (NumKeys > 0)
962   Возвращает KeyTimestamps[0]
965 Возвращает 0.0f
```

<a id="sym-218010"></a>

## FParticleTransformTrack::GetEndTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 968 · function

```
const float FParticleTransformTrack::GetEndTime() const
```

AST · строки 968–977

```
970 Объявляет — const int32 NumKeys = GetNumKeys();
971 Если (NumKeys > 0)
973   Возвращает KeyTimestamps.Last()
976 Возвращает 0.0f
```

<a id="sym-218011"></a>

## FParticleTransformTrack::CopyTrackEntry

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 979 · function

```
void FParticleTransformTrack::CopyTrackEntry(int32 FromIndex,int32 ToIndex)
```

AST · строки 979–989

```
981 Если (FromIndex != ToIndex)
983   Записывает в KeyTimestamps[ToIndex] значение KeyTimestamps[FromIndex]
984   Записывает в RawTransformTrack.PosKeys[ToIndex] значение RawTransformTrack.PosKeys[FromIndex]
985   Записывает в RawTransformTrack.RotKeys[ToIndex] значение RawTransformTrack.RotKeys[FromIndex]
987   Записывает в RawTransformTrack.ScaleKeys[ToIndex] значение RawTransformTrack.ScaleKeys[FromIndex]
```

<a id="sym-218012"></a>

## FParticleTransformTrack::ResizeTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 991 · function

```
void FParticleTransformTrack::ResizeTrack(int32 NewSize)
```

AST · строки 991–1001

```
993 Если (NewSize < KeyTimestamps.Num())
995   Вызывает KeyTimestamps.SetNum(NewSize)
996   Вызывает RawTransformTrack.PosKeys.SetNum(NewSize)
997   Вызывает RawTransformTrack.RotKeys.SetNum(NewSize)
999   Вызывает RawTransformTrack.ScaleKeys.SetNum(NewSize)
```

<a id="sym-218013"></a>

## FParticleTransformTrack::Compress

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 1003 · function

```
void FParticleTransformTrack::Compress()
```

AST · строки 1003–1053

```
1006 Если (KeyTimestamps.Num() >= 3)
1014   Объявляет — int32 CompressedKeyIndex = 0;
1016   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyTimestamps.Num(); KeyIndex++)
1018     Объявляет — FTransform CurrentTransform = EvaluateAt(KeyIndex);
1021     Вызывает CopyTrackEntry(KeyIndex, CompressedKeyIndex)
1022     Операция — CompressedKeyIndex++
1025     Объявляет — int32 NextIndex = (KeyIndex + 1);
1026     Цикл — for (; NextIndex < KeyTimestamps.Num(); NextIndex++)
1028       Объявляет — const FTransform NextTransform = EvaluateAt(NextIndex);
1029       Если (!NextTransform.Equals(CurrentTransform))
1031         Выходит из ближайшего цикла или switch — break;
1036     Объявляет — const int32 LastSimilarIndex = (NextIndex - 1);
1037     Если (LastSimilarIndex > KeyIndex)
1040       Если (CompressedKeyIndex < KeyTimestamps.Num())
1042         Вызывает CopyTrackEntry(LastSimilarIndex, CompressedKeyIndex)
1043         Операция — CompressedKeyIndex++
1045       Записывает в KeyIndex значение (NextIndex - 1)
1050   Объявляет — const int32 CompressedSize = CompressedKeyIndex;
1051   Вызывает ResizeTrack(CompressedSize)
```

<a id="sym-218014"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCachingPlugin.cpp, строка 9 · function

```
IMPLEMENT_MODULE(IChaosCachingPlugin,ChaosCaching)
```

Границы Ctags · строки 9–20

```
15 Записывает в GeometryCollectionAdapter значение MakeUnique<Chaos::FGeometryCollectionCacheAdapter>()
16 Записывает в StaticMeshAdapter значение MakeUnique<Chaos::FStaticMeshCacheAdapter>()
18 Вызывает RegisterAdapter(GeometryCollectionAdapter.Get())
19 Вызывает RegisterAdapter(StaticMeshAdapter.Get())
```

<a id="sym-218015"></a>

## IChaosCachingPlugin::ShutdownModule

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCachingPlugin.cpp, строка 22 · function

```
void IChaosCachingPlugin::ShutdownModule()
```

AST · строки 22–29

```
24 Вызывает UnregisterAdapter(StaticMeshAdapter.Get())
25 Вызывает UnregisterAdapter(GeometryCollectionAdapter.Get())
27 Записывает в StaticMeshAdapter значение nullptr
28 Записывает в GeometryCollectionAdapter значение nullptr
```

<a id="sym-218016"></a>

## FChaosCacheObjectSpawner::FChaosCacheObjectSpawner

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/ChaosCacheObjectSpawner.cpp, строка 8 · function

```
FChaosCacheObjectSpawner::FChaosCacheObjectSpawner()
```

AST · строки 8–9

```
8 Инициализирует — : FLevelSequenceActorSpawner()
9 Пустое тело функции.
```

<a id="sym-218017"></a>

## FChaosCacheObjectSpawner::CreateObjectSpawner

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/ChaosCacheObjectSpawner.cpp, строка 11 · function

```
TSharedRef<IMovieSceneObjectSpawner> FChaosCacheObjectSpawner::CreateObjectSpawner()
```

AST с фрагментами · строки 11–16

```
13 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MakeShareable(new FChaosCacheObjectSpawner);
15 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-218018"></a>

## FChaosCacheObjectSpawner::GetSupportedTemplateType

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/ChaosCacheObjectSpawner.cpp, строка 18 · function

```
UClass * FChaosCacheObjectSpawner::GetSupportedTemplateType() const
```

Возвращает результат AChaosCacheManager::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает AChaosCacheManager::StaticClass()
```

<a id="sym-218019"></a>

## FChaosCacheObjectSpawner::SpawnObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/ChaosCacheObjectSpawner.cpp, строка 23 · function

```
UObject * FChaosCacheObjectSpawner::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 23–49

```
25 Объявляет — UObject* SpawnedObject = FLevelSequenceActorSpawner::SpawnObject(Spawnable, TemplateID, SharedPlaybackState);
27 Если (AChaosCacheManager* ChaosCache = Cast<AChaosCacheManager>(SpawnedObject))
29   Перебор — for(FObservedComponent& ObservedComponent : ChaosCache->GetObservedComponents())
31     Объявляет — FString FullPath = ObservedComponent.SoftComponentRef.OtherActor.ToString();
33     Ветка препроцессора — #if WITH_EDITORONLY_DATA
34       Если (const UPackage* ObjectPackage = SpawnedObject->GetPackage())
37         Если (ObjectPackage->GetPIEInstanceID() == INDEX_NONE)
39           Объявляет — int32 PIEInstanceID = INDEX_NONE;
40           Записывает в FullPath значение UWorld::RemovePIEPrefix(FullPath, &PIEInstanceID)
44     Записывает в ObservedComponent.SoftComponentRef.OtherActor значение FSoftObjectPath(FullPath)
48 Возвращает SpawnedObject
```

<a id="sym-218020"></a>

## FChaosCacheObjectSpawner::DestroySpawnedObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/ChaosCacheObjectSpawner.cpp, строка 51 · function

```
void FChaosCacheObjectSpawner::DestroySpawnedObject(UObject & Object)
```

Передаёт управление FLevelSequenceActorSpawner::DestroySpawnedObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FLevelSequenceActorSpawner::DestroySpawnedObject(Object)
```

<a id="sym-218021"></a>

## FMovieSceneChaosCacheParams::FMovieSceneChaosCacheParams

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheSection.cpp, строка 8 · function

```
FMovieSceneChaosCacheParams::FMovieSceneChaosCacheParams()
```

AST · строки 8–11

```
8 Инициализирует — : FMovieSceneBaseCacheParams()
10 Записывает в CacheCollection значение nullptr
```

<a id="sym-218022"></a>

## FMovieSceneChaosCacheParams::GetSequenceLength

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheSection.cpp, строка 13 · function

```
float FMovieSceneChaosCacheParams::GetSequenceLength() const
```

AST · строки 13–20

```
15 Если (CacheCollection)
17   Возвращает CacheCollection->GetMaxDuration()
19 Возвращает 0.f
```

<a id="sym-218023"></a>

## UMovieSceneChaosCacheSection::UMovieSceneChaosCacheSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheSection.cpp, строка 22 · function

```
UMovieSceneChaosCacheSection::UMovieSceneChaosCacheSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–29

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в ParamsPtr значение &Params
26 Ветка препроцессора — #if WITH_EDITOR
27   Вызывает InitializePlayRate()
```

<a id="sym-218024"></a>

## FPreAnimatedChaosCacheTokenProducer::CacheExistingState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 17 · function

```
IMovieScenePreAnimatedTokenPtr FPreAnimatedChaosCacheTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 17–40

```
19 Операция — struct FToken : IMovieScenePreAnimatedToken { FToken(AChaosCacheManager* InChaosCache) { // Cache this object's current update flag and animation mode StartMode = InChaosCache->StartMode; CacheMode = InChaosCache->CacheMode; } virtual void RestoreState(UObject& ObjectToRestore, const UE::MovieScene::FRestoreStateParams& Params) { AChaosCacheManager* ChaosCache = CastChecked<AChaosCacheManager>(&ObjectToRestore); ChaosCache->StartMode = StartMode; ChaosCache->CacheMode = CacheMode; } EStartMode StartMode; ECacheMode CacheMode; }
39 Возвращает FToken(CastChecked<AChaosCacheManager>(&Object))
```

<a id="sym-218025"></a>

## FPreAnimatedChaosCacheTokenProducer::CacheExistingState::FToken::FToken

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 21 · function

```
FPreAnimatedChaosCacheTokenProducer::CacheExistingState::FToken::FToken(AChaosCacheManager * InChaosCache)
```

AST · строки 21–26

```
24 Записывает в StartMode значение InChaosCache->StartMode
25 Записывает в CacheMode значение InChaosCache->CacheMode
```

<a id="sym-218026"></a>

## FPreAnimatedChaosCacheTokenProducer::CacheExistingState::FToken::RestoreState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 28 · function

```
void FPreAnimatedChaosCacheTokenProducer::CacheExistingState::FToken::RestoreState(UObject & ObjectToRestore,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 28–33

```
30 Объявляет — AChaosCacheManager* ChaosCache = CastChecked<AChaosCacheManager>(&ObjectToRestore);
31 Записывает в ChaosCache->StartMode значение StartMode
32 Записывает в ChaosCache->CacheMode значение CacheMode
```

<a id="sym-218027"></a>

## FPreAnimatedChaosCacheTokenProducer::GetAnimTypeID

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 41 · function

```
FMovieSceneAnimTypeID FPreAnimatedChaosCacheTokenProducer::GetAnimTypeID()
```

AST · строки 41–44

```
43 Возвращает TMovieSceneAnimTypeID<FPreAnimatedChaosCacheTokenProducer>()
```

<a id="sym-218028"></a>

## FChaosCacheExecutionToken::FChaosCacheExecutionToken

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 50 · function

```
FChaosCacheExecutionToken::FChaosCacheExecutionToken(const FMovieSceneChaosCacheSectionTemplateParameters & InParams)
```

AST · строки 50–52

```
50 Инициализирует — : Params(InParams)
52 Пустое тело функции.
```

<a id="sym-218029"></a>

## FChaosCacheExecutionToken::ChaosCacheFromObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 54 · function

```
AChaosCacheManager * FChaosCacheExecutionToken::ChaosCacheFromObject(UObject * BoundObject)
```

AST · строки 54–64

```
56 Если (AActor* Actor = Cast<AActor>(BoundObject))
58   Если (AChaosCacheManager* ChaosCache = Cast<AChaosCacheManager>(Actor))
60     Возвращает ChaosCache
63 Возвращает nullptr
```

<a id="sym-218030"></a>

## FChaosCacheExecutionToken::Execute

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 67 · function

```
void FChaosCacheExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 67–101

```
69 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_ChaosCache_TokenExecute)
70 Если (Operand.ObjectBindingID.IsValid())
72   Перебор — for (TWeakObjectPtr<> WeakObj : Player.FindBoundObjects(Operand))
74     Если (UObject* Obj = WeakObj.Get())
76       Объявляет — AChaosCacheManager* ChaosCache = ChaosCacheFromObject(Obj);
77       Если (ChaosCache && ChaosCache->CacheCollection)
80         Если (Params.ChaosCacheParams.CacheCollection && Params.ChaosCacheParams.CacheCollection != ChaosCache->CacheCollection)
82           Записывает в ChaosCache->CacheCollection значение Params.ChaosCacheParams.CacheCollection
84         Иначе
88           Записывает в Params.ChaosCacheParams.CacheCollection значение ChaosCache->CacheCollection
90         Вызывает Player.SavePreAnimatedState(*ChaosCache, FPreAnimatedChaosCacheTokenProducer::GetAnimTypeID(), FPreAnimatedChaosCacheTokenProducer())
91         Записывает в ChaosCache->StartMode значение EStartMode::Timed
92         Записывает в ChaosCache->CacheMode значение ECacheMode::None
95         Вызывает ChaosCache->SetStartTime( Params.MapTimeToAnimation(Params.ChaosCacheParams, ChaosCache->CacheCollection->GetMaxDuration(), Context.GetTime(), Context.GetFrameRate()))
```

<a id="sym-218031"></a>

## FMovieSceneChaosCacheSectionTemplate::FMovieSceneChaosCacheSectionTemplate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 106 · function

```
FMovieSceneChaosCacheSectionTemplate::FMovieSceneChaosCacheSectionTemplate(const UMovieSceneChaosCacheSection & InSection)
```

AST · строки 106–109

```
107 Инициализирует — : Params(const_cast<FMovieSceneChaosCacheParams&> (InSection.Params), InSection.GetInclusiveStartFrame(), InSection.GetExclusiveEndFrame())
108 Пустое тело функции.
```

<a id="sym-218032"></a>

## FMovieSceneChaosCacheSectionTemplate::Evaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.cpp, строка 113 · function

```
void FMovieSceneChaosCacheSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST с фрагментами · строки 113–117

```
115 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_ChaosCache_Evaluate)
116 Вызывает ExecutionTokens.Add(FChaosCacheExecutionToken(Params))
```

<a id="sym-218033"></a>

## FMovieSceneChaosCacheSectionTemplateParameters::FMovieSceneChaosCacheSectionTemplateParameters

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.h, строка 15 · function

```
FMovieSceneChaosCacheSectionTemplateParameters::FMovieSceneChaosCacheSectionTemplateParameters()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-218034"></a>

## FMovieSceneChaosCacheSectionTemplateParameters::FMovieSceneChaosCacheSectionTemplateParameters

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.h, строка 17 · function

```
FMovieSceneChaosCacheSectionTemplateParameters::FMovieSceneChaosCacheSectionTemplateParameters(const FMovieSceneChaosCacheParams & InChaosCacheParams,FFrameNumber InSectionStartTime,FFrameNumber InSectionEndTime)
```

AST · строки 17–20

```
18 Инициализирует — : FMovieSceneBaseCacheSectionTemplateParameters(InSectionStartTime, InSectionEndTime), ChaosCacheParams(InChaosCacheParams)
20 Пустое тело функции.
```

<a id="sym-218035"></a>

## FMovieSceneChaosCacheSectionTemplate::FMovieSceneChaosCacheSectionTemplate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.h, строка 31 · function

```
FMovieSceneChaosCacheSectionTemplate::FMovieSceneChaosCacheSectionTemplate()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-218036"></a>

## FMovieSceneChaosCacheSectionTemplate::FMovieSceneChaosCacheSectionTemplate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.h, строка 32 · prototype

```
FMovieSceneChaosCacheSectionTemplate::FMovieSceneChaosCacheSectionTemplate(const UMovieSceneChaosCacheSection & Section)
```

[Разбор связанной реализации](symbols-0219.md#sym-218031)

<a id="sym-218037"></a>

## FMovieSceneChaosCacheSectionTemplate::GetScriptStructImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.h, строка 34 · function

```
UScriptStruct & FMovieSceneChaosCacheSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 34–34

```
34 Возвращает *StaticStruct()
```

<a id="sym-218038"></a>

## FMovieSceneChaosCacheSectionTemplate::Evaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTemplate.h, строка 35 · prototype

```
void FMovieSceneChaosCacheSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218032)

<a id="sym-218039"></a>

## UMovieSceneChaosCacheTrack::UMovieSceneChaosCacheTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 16 · function

```
UMovieSceneChaosCacheTrack::UMovieSceneChaosCacheTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–27

```
17 Инициализирует — : Super(ObjectInitializer)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в TrackTint значение FColor(96, 128, 24, 65)
23 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
25 Записывает в EvalOptions.bCanEvaluateNearestSection значение true
26 Записывает в EvalOptions.bEvaluateInPreroll значение true
```

<a id="sym-218040"></a>

## UMovieSceneChaosCacheTrack::AddNewAnimation

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 32 · function

```
UMovieSceneSection * UMovieSceneChaosCacheTrack::AddNewAnimation(FFrameNumber KeyTime,AChaosCacheManager * ChaosCache)
```

AST · строки 32–49

```
34 Объявляет — UMovieSceneChaosCacheSection* NewSection = Cast<UMovieSceneChaosCacheSection>(CreateNewSection());
36 Если (ChaosCache && ChaosCache->CacheCollection)
38   Объявляет — const FFrameTime AnimationLength = ChaosCache->CacheCollection->GetMaxDuration() * GetTypedOuter<UMovieScene>()->GetTickResolution();
39   Объявляет — const int32 IFrameNumber = AnimationLength.FrameNumber.Value + static_cast<int32>(AnimationLength.GetSubFrame() + 0.5f) + 1;
40   Вызывает NewSection->InitialPlacementOnRow(AnimationSections, KeyTime, IFrameNumber, INDEX_NONE)
42   Записывает в NewSection->Params.CacheCollection значение ChaosCache->CacheCollection
46 Вызывает AddSection(*NewSection)
48 Возвращает NewSection
```

<a id="sym-218041"></a>

## UMovieSceneChaosCacheTrack::GetAnimSectionsAtTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 51 · function

```
TArray<UMovieSceneSection * > UMovieSceneChaosCacheTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

AST · строки 51–63

```
53 Объявляет — TArray<UMovieSceneSection*> Sections;
54 Перебор — for (auto Section : AnimationSections)
56   Если (Section->IsTimeWithinSection(Time))
58     Вызывает Sections.Add(Section)
62 Возвращает Sections
```

<a id="sym-218042"></a>

## UMovieSceneChaosCacheTrack::CreateTemplateForSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 65 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneChaosCacheTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 65–68

```
67 Возвращает FMovieSceneChaosCacheSectionTemplate(*CastChecked<UMovieSceneChaosCacheSection>(&InSection))
```

<a id="sym-218043"></a>

## UMovieSceneChaosCacheTrack::GetAllSections

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 73 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneChaosCacheTrack::GetAllSections() const
```

Границы Ctags · строки 73–76

```
75 Возвращает AnimationSections
```

<a id="sym-218044"></a>

## UMovieSceneChaosCacheTrack::SupportsType

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 78 · function

```
bool UMovieSceneChaosCacheTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 78–81

```
80 Возвращает SectionClass == UMovieSceneChaosCacheSection::StaticClass()
```

<a id="sym-218045"></a>

## UMovieSceneChaosCacheTrack::CreateNewSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 83 · function

```
UMovieSceneSection * UMovieSceneChaosCacheTrack::CreateNewSection()
```

AST · строки 83–86

```
85 Возвращает NewObject<UMovieSceneChaosCacheSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-218046"></a>

## UMovieSceneChaosCacheTrack::RemoveAllAnimationData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 88 · function

```
void UMovieSceneChaosCacheTrack::RemoveAllAnimationData()
```

Передаёт управление AnimationSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает AnimationSections.Empty()
```

<a id="sym-218047"></a>

## UMovieSceneChaosCacheTrack::HasSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 93 · function

```
bool UMovieSceneChaosCacheTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AnimationSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает AnimationSections.Contains(&Section)
```

<a id="sym-218048"></a>

## UMovieSceneChaosCacheTrack::AddSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 98 · function

```
void UMovieSceneChaosCacheTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает AnimationSections.Add(&Section)
```

<a id="sym-218049"></a>

## UMovieSceneChaosCacheTrack::RemoveSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 103 · function

```
void UMovieSceneChaosCacheTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AnimationSections.Remove(&Section)
```

<a id="sym-218050"></a>

## UMovieSceneChaosCacheTrack::RemoveSectionAt

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 108 · function

```
void UMovieSceneChaosCacheTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление AnimationSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает AnimationSections.RemoveAt(SectionIndex)
```

<a id="sym-218051"></a>

## UMovieSceneChaosCacheTrack::IsEmpty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 113 · function

```
bool UMovieSceneChaosCacheTrack::IsEmpty() const
```

AST · строки 113–116

```
115 Возвращает AnimationSections.Num() == 0
```

<a id="sym-218052"></a>

## UMovieSceneChaosCacheTrack::GetDefaultDisplayName

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneChaosCacheTrack.cpp, строка 120 · function

```
FText UMovieSceneChaosCacheTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Chaos Cache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает LOCTEXT("TrackName", "Chaos Cache")
```

<a id="sym-218053"></a>

## UMovieSceneSpawnableChaosCacheBinding::SpawnObjectInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.cpp, строка 13 · function

```
UObject * UMovieSceneSpawnableChaosCacheBinding::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 13–39

```
15 Объявляет — UObject* SpawnedObject = Super::SpawnObjectInternal(WorldContext, SpawnName, BindingId, BindingIndex, MovieScene, TemplateID, SharedPlaybackState);
17 Если (AChaosCacheManager* ChaosCache = Cast<AChaosCacheManager>(SpawnedObject))
19   Перебор — for (FObservedComponent& ObservedComponent : ChaosCache->GetObservedComponents())
21     Объявляет — FString FullPath = ObservedComponent.SoftComponentRef.OtherActor.ToString();
23     Ветка препроцессора — #if WITH_EDITORONLY_DATA
24       Если (const UPackage* ObjectPackage = SpawnedObject->GetPackage())
27         Если (ObjectPackage->GetPIEInstanceID() == INDEX_NONE)
29           Объявляет — int32 PIEInstanceID = INDEX_NONE;
30           Записывает в FullPath значение UWorld::RemovePIEPrefix(FullPath, &PIEInstanceID)
34     Записывает в ObservedComponent.SoftComponentRef.OtherActor значение FSoftObjectPath(FullPath)
38 Возвращает SpawnedObject
```

<a id="sym-218054"></a>

## UMovieSceneSpawnableChaosCacheBinding::SupportsBindingCreationFromObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.cpp, строка 41 · function

```
bool UMovieSceneSpawnableChaosCacheBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

AST · строки 41–53

```
43 Если (!SourceObject)
45   Возвращает false
47 Если (SourceObject->IsA<AChaosCacheManager>() || SourceObject->IsA<UChaosCacheCollection>())
49   Возвращает true
52 Возвращает false
```

<a id="sym-218055"></a>

## UMovieSceneSpawnableChaosCacheBinding::GetBindingTypePrettyName

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.cpp, строка 57 · function

```
FText UMovieSceneSpawnableChaosCacheBinding::GetBindingTypePrettyName() const
```

Возвращает результат LOCTEXT с аргументами "MovieSceneSpawnableChaosCacheBinding", "Spawnable Chaos Cache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("MovieSceneSpawnableChaosCacheBinding", "Spawnable Chaos Cache")
```

<a id="sym-218056"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCacheAdapter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-218057"></a>

## Chaos::FAdapterUtil::GetBestAdapterForClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 28 · prototype

```
FComponentCacheAdapter * Chaos::FAdapterUtil::GetBestAdapterForClass(TSubclassOf<UPrimitiveComponent> InComponentClass,bool bAllowDerived=true)
```

[Разбор связанной реализации](symbols-0218.md#sym-217848)

<a id="sym-218058"></a>

## Chaos::FComponentCacheAdapter::FComponentCacheAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 53 · prototype

```
Chaos::FComponentCacheAdapter::FComponentCacheAdapter()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218059"></a>

## Chaos::FComponentCacheAdapter::~FComponentCacheAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 54 · prototype

```
Chaos::FComponentCacheAdapter::~FComponentCacheAdapter()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218060"></a>

## Chaos::FComponentCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 74 · prototype

```
SupportType Chaos::FComponentCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218061"></a>

## Chaos::FComponentCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 93 · prototype

```
UClass * Chaos::FComponentCacheAdapter::GetDesiredClass() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218062"></a>

## Chaos::FComponentCacheAdapter::GetPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 104 · prototype

```
uint8 Chaos::FComponentCacheAdapter::GetPriority() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218063"></a>

## Chaos::FComponentCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 112 · prototype

```
Chaos::FPhysicsSolver * Chaos::FComponentCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218064"></a>

## Chaos::FComponentCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 119 · function

```
Chaos::FPhysicsSolverEvents * Chaos::FComponentCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 119–119

```
119 Возвращает nullptr
```

<a id="sym-218065"></a>

## Chaos::FComponentCacheAdapter::Initialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 124 · function

```
void Chaos::FComponentCacheAdapter::Initialize()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-218066"></a>

## Chaos::FComponentCacheAdapter::Finalize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 129 · function

```
void Chaos::FComponentCacheAdapter::Finalize()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-218067"></a>

## Chaos::FComponentCacheAdapter::SetRestState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 134 · prototype

```
void Chaos::FComponentCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218068"></a>

## Chaos::FComponentCacheAdapter::EmitEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 139 · function

```
void Chaos::FComponentCacheAdapter::EmitEvents(UPrimitiveComponent * InComponent,UChaosCache * InCache,FPlaybackTickRecord & TickRecord) const
```

Границы Ctags · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-218069"></a>

## Chaos::FComponentCacheAdapter::InitializeForLoad

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 144 · function

```
void Chaos::FComponentCacheAdapter::InitializeForLoad(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-218070"></a>

## Chaos::FComponentCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 151 · function

```
bool Chaos::FComponentCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

AST · строки 151–151

```
151 Вызывает unimplemented()
151 Возвращает false
```

<a id="sym-218071"></a>

## Chaos::FComponentCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 152 · prototype

```
bool Chaos::FComponentCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

[Разбор связанной реализации](symbols-0218.md#sym-217844)

<a id="sym-218072"></a>

## Chaos::FComponentCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 160 · function

```
bool Chaos::FComponentCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

AST · строки 160–160

```
160 Вызывает unimplemented()
160 Возвращает false
```

<a id="sym-218073"></a>

## Chaos::FComponentCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 161 · prototype

```
bool Chaos::FComponentCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,FObservedComponent & InObserved,float InTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217845)

<a id="sym-218074"></a>

## Chaos::FComponentCacheAdapter::FinalizeComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 166 · function

```
void Chaos::FComponentCacheAdapter::FinalizeComponent(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-218075"></a>

## Chaos::FComponentCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 173 · prototype

```
void Chaos::FComponentCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218076"></a>

## Chaos::FComponentCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 180 · prototype

```
void Chaos::FComponentCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218077"></a>

## Chaos::FComponentCacheAdapter::GetGuid

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 194 · prototype

```
FGuid Chaos::FComponentCacheAdapter::GetGuid() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218078"></a>

## Chaos::FComponentCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 203 · prototype

```
bool Chaos::FComponentCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218079"></a>

## Chaos::FComponentCacheAdapter::SupportsPlayWhileRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 208 · function

```
bool Chaos::FComponentCacheAdapter::SupportsPlayWhileRecording() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-218080"></a>

## Chaos::FComponentCacheAdapter::SupportsRestartSimulation

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 209 · function

```
bool Chaos::FComponentCacheAdapter::SupportsRestartSimulation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-218081"></a>

## Chaos::FComponentCacheAdapter::SetRestartSimulation

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 210 · function

```
void Chaos::FComponentCacheAdapter::SetRestartSimulation(bool InbRestartSimulation)
```

Выполняет присваивание bRestartSimulation из InbRestartSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–210

```
210 Записывает в bRestartSimulation значение InbRestartSimulation
```

<a id="sym-218082"></a>

## Chaos::FComponentCacheAdapter::SetRestartTimeRange

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 211 · function

```
void Chaos::FComponentCacheAdapter::SetRestartTimeRange(float InRestartTimeStart,float InRestartTimeEnd)
```

AST · строки 211–213

```
212 Записывает в RestartTimeStart значение InRestartTimeStart
212 Записывает в RestartTimeEnd значение InRestartTimeEnd
```

<a id="sym-218083"></a>

## Chaos::FComponentCacheAdapter::WaitForSolverTasks

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 219 · function

```
void Chaos::FComponentCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

Границы Ctags · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-218084"></a>

## Chaos::RegisterAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 229 · prototype

```
void Chaos::RegisterAdapter(FComponentCacheAdapter * InAdapter)
```

[Разбор связанной реализации](symbols-0218.md#sym-217846)

<a id="sym-218085"></a>

## Chaos::UnregisterAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 230 · prototype

```
void Chaos::UnregisterAdapter(FComponentCacheAdapter * InAdapter)
```

[Разбор связанной реализации](symbols-0218.md#sym-217847)

<a id="sym-218086"></a>

## Chaos::TAutoRegisterCacheAdapter::TAutoRegisterCacheAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 238 · function

```
Chaos::TAutoRegisterCacheAdapter::TAutoRegisterCacheAdapter()
```

Передаёт управление RegisterAdapter с аргументами &Adapter. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает RegisterAdapter(&Adapter)
```

<a id="sym-218087"></a>

## Chaos::TAutoRegisterCacheAdapter::~TAutoRegisterCacheAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/CacheAdapter.h, строка 243 · function

```
Chaos::TAutoRegisterCacheAdapter::~TAutoRegisterCacheAdapter()
```

Передаёт управление UnregisterAdapter с аргументами &Adapter. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает UnregisterAdapter(&Adapter)
```

<a id="sym-218088"></a>

## FEnableStateEvent::FEnableStateEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 18 · function

```
FEnableStateEvent::FEnableStateEvent()
```

AST · строки 18–22

```
19 Инициализирует — : Index(INDEX_NONE) , bEnable(false)
21 Пустое тело функции.
```

<a id="sym-218089"></a>

## FEnableStateEvent::FEnableStateEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 24 · function

```
FEnableStateEvent::FEnableStateEvent(int32 InIndex,bool bInEnable)
```

AST · строки 24–28

```
25 Инициализирует — : Index(InIndex) , bEnable(bInEnable)
27 Пустое тело функции.
```

<a id="sym-218090"></a>

## FBreakingEvent::FBreakingEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 44 · function

```
FBreakingEvent::FBreakingEvent()
```

AST · строки 44–53

```
45 Инициализирует — : Index(INDEX_NONE) , Location(0.0f, 0.0f, 0.0f) , Orientation(FQuat::Identity) , Velocity(0.0f, 0.0f, 0.0f) , AngularVelocity(0.0f, 0.0f, 0.0f) , Mass(1.0f) , BoundingBoxMin(0.0f, 0.0f, 0.0f) , BoundingBoxMax(0.0f, 0.0f, 0.0f)
53 Пустое тело функции.
```

<a id="sym-218091"></a>

## FBreakingEvent::FBreakingEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 55 · function

```
FBreakingEvent::FBreakingEvent(int32 InIndex,const Chaos::FBreakingData & InData,const FTransform & WorldToComponent)
```

AST · строки 55–68

```
56 Инициализирует — : Index(InIndex) , Location(WorldToComponent.TransformPosition(InData.Location)) , Orientation(WorldToComponent.TransformRotation(InData.Orientation)) , Velocity(WorldToComponent.TransformVector(InData.Velocity)) , AngularVelocity(InData.AngularVelocity) , Mass(InData.Mass) , BoundingBoxMin(InData.BoundingBox.Min()) , BoundingBoxMax(InData.BoundingBox.Max())
65 Объявляет — FBox TransformedBounds = FBox(BoundingBoxMin, BoundingBoxMax).TransformBy(WorldToComponent);
66 Записывает в BoundingBoxMin значение TransformedBounds.Min
67 Записывает в BoundingBoxMax значение TransformedBounds.Max
```

<a id="sym-218092"></a>

## FCollisionEvent::FCollisionEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 102 · function

```
FCollisionEvent::FCollisionEvent()
```

AST · строки 102–115

```
103 Инициализирует — : Location(0.0f, 0.0f, 0.0f) , AccumulatedImpulse(0.0f, 0.0f, 0.0f) , Normal(0.0f, 0.0f, 1.0f) , Velocity1(0.0f, 0.0f, 0.0f) , Velocity2(0.0f, 0.0f, 0.0f) , DeltaVelocity1(0.0f, 0.0f, 0.0f) , DeltaVelocity2(0.0f, 0.0f, 0.0f) , AngularVelocity1(0.0f, 0.0f, 0.0f) , AngularVelocity2(0.0f, 0.0f, 0.0f) , Mass1(1.0f) , Mass2(1.0f) , PenetrationDepth(0.0f)
115 Пустое тело функции.
```

<a id="sym-218093"></a>

## FCollisionEvent::FCollisionEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 117 · function

```
FCollisionEvent::FCollisionEvent(const Chaos::FCollidingData & InData,const FTransform & WorldToComponent)
```

AST · строки 117–130

```
118 Инициализирует — : Location(WorldToComponent.TransformPosition(InData.Location)) , AccumulatedImpulse(WorldToComponent.TransformVector(InData.AccumulatedImpulse)) , Normal(WorldToComponent.TransformVector(InData.Normal)) , Velocity1(WorldToComponent.TransformVector(InData.Velocity1)) , Velocity2(WorldToComponent.TransformVector(InData.Velocity2)) , DeltaVelocity1(WorldToComponent.TransformVector(InData.DeltaVelocity1)) , DeltaVelocity2(WorldToComponent.TransformVector(InData.DeltaVelocity2)) , AngularVelocity1(InData.AngularVelocity1) , AngularVelocity2(InData.AngularVelocity2) , Mass1(InData.Mass1) , Mass2(InData.Mass2) , PenetrationDepth(InData.PenetrationDepth)
130 Пустое тело функции.
```

<a id="sym-218094"></a>

## FTrailingEvent::FTrailingEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 176 · function

```
FTrailingEvent::FTrailingEvent()
```

AST · строки 176–184

```
177 Инициализирует — : Index(INDEX_NONE) , Location(0.0f, 0.0f, 0.0f) , Orientation(FQuat::Identity) , Velocity(0.0f, 0.0f, 0.0f) , AngularVelocity(0.0f, 0.0f, 0.0f) , BoundingBoxMin(0.0f, 0.0f, 0.0f) , BoundingBoxMax(0.0f, 0.0f, 0.0f)
184 Пустое тело функции.
```

<a id="sym-218095"></a>

## FTrailingEvent::FTrailingEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 186 · function

```
FTrailingEvent::FTrailingEvent(int32 InIndex,const Chaos::FTrailingData & InData,const FTransform & WorldToComponent)
```

AST · строки 186–198

```
187 Инициализирует — : Index(InIndex) , Location(WorldToComponent.TransformPosition(InData.Location)) , Orientation(WorldToComponent.TransformRotation(InData.Orientation)) , Velocity(WorldToComponent.TransformVector(InData.Velocity)) , AngularVelocity(InData.AngularVelocity) , BoundingBoxMin(InData.BoundingBox.Min()) , BoundingBoxMax(InData.BoundingBox.Max())
195 Объявляет — FBox TransformedBounds = FBox(BoundingBoxMin, BoundingBoxMax).TransformBy(WorldToComponent);
196 Записывает в BoundingBoxMin значение TransformedBounds.Min
197 Записывает в BoundingBoxMax значение TransformedBounds.Max
```

<a id="sym-218096"></a>

## Chaos::FCachedEventData::FCachedEventData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 234 · function

```
Chaos::FCachedEventData::FCachedEventData()
```

AST · строки 234–238

```
235 Инициализирует — : ProxyBreakingDataIndices(nullptr) , ProxyCollisionDataIndices(nullptr) , ProxyTrailingDataIndices(nullptr)
238 Пустое тело функции.
```

<a id="sym-218097"></a>

## Chaos::FGeometryCollectionCacheAdapter::~FGeometryCollectionCacheAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 249 · prototype

```
Chaos::FGeometryCollectionCacheAdapter::~FGeometryCollectionCacheAdapter()
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218098"></a>

## Chaos::FGeometryCollectionCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 252 · prototype

```
SupportType Chaos::FGeometryCollectionCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217852)

Комментарий исходника

```
FComponentCacheAdapter interface
```

<a id="sym-218099"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 253 · prototype

```
UClass * Chaos::FGeometryCollectionCacheAdapter::GetDesiredClass() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217853)

<a id="sym-218100"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 254 · prototype

```
uint8 Chaos::FGeometryCollectionCacheAdapter::GetPriority() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217854)

<a id="sym-218101"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetGuid

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 255 · prototype

```
FGuid Chaos::FGeometryCollectionCacheAdapter::GetGuid() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217861)

<a id="sym-218102"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 256 · prototype

```
Chaos::FPhysicsSolver * Chaos::FGeometryCollectionCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217862)

<a id="sym-218103"></a>

## Chaos::FGeometryCollectionCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 257 · prototype

```
Chaos::FPhysicsSolverEvents * Chaos::FGeometryCollectionCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217863)

<a id="sym-218104"></a>

## Chaos::FGeometryCollectionCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 258 · prototype

```
bool Chaos::FGeometryCollectionCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217860)

<a id="sym-218105"></a>

## Chaos::FGeometryCollectionCacheAdapter::SetRestState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 259 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217864)

<a id="sym-218106"></a>

## Chaos::FGeometryCollectionCacheAdapter::EmitEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 260 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::EmitEvents(UPrimitiveComponent * InComponent,UChaosCache * InCache,FPlaybackTickRecord & TickRecord) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217865)

<a id="sym-218107"></a>

## Chaos::FGeometryCollectionCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 261 · prototype

```
bool Chaos::FGeometryCollectionCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

[Разбор связанной реализации](symbols-0218.md#sym-217870)

<a id="sym-218108"></a>

## Chaos::FGeometryCollectionCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 262 · prototype

```
bool Chaos::FGeometryCollectionCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217872)

<a id="sym-218109"></a>

## Chaos::FGeometryCollectionCacheAdapter::FinalizeComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 263 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::FinalizeComponent(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

[Разбор связанной реализации](symbols-0218.md#sym-217873)

<a id="sym-218110"></a>

## Chaos::FGeometryCollectionCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 264 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217855)

<a id="sym-218111"></a>

## Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 265 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217856)

<a id="sym-218112"></a>

## Chaos::FGeometryCollectionCacheAdapter::RegisterEventHandler

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 275 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::RegisterEventHandler(FGeometryCollectionPhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-0218.md#sym-217868)

<a id="sym-218113"></a>

## Chaos::FGeometryCollectionCacheAdapter::UnregisterEventHandler

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 276 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::UnregisterEventHandler(FGeometryCollectionPhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-0218.md#sym-217869)

<a id="sym-218114"></a>

## Chaos::FGeometryCollectionCacheAdapter::HandleBreakingEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 277 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

[Разбор связанной реализации](symbols-0218.md#sym-217875)

<a id="sym-218115"></a>

## Chaos::FGeometryCollectionCacheAdapter::HandleCollisionEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 278 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::HandleCollisionEvents(const Chaos::FCollisionEventData & Event)
```

[Разбор связанной реализации](symbols-0218.md#sym-217876)

<a id="sym-218116"></a>

## Chaos::FGeometryCollectionCacheAdapter::HandleTrailingEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 279 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::HandleTrailingEvents(const Chaos::FTrailingEventData & Event)
```

[Разбор связанной реализации](symbols-0218.md#sym-217877)

<a id="sym-218117"></a>

## Chaos::FGeometryCollectionCacheAdapter::EmitCollisionEvents_GameThread

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 281 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::EmitCollisionEvents_GameThread(UPrimitiveComponent & InComponent,const FCacheEvaluationResult & Results) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217866)

<a id="sym-218118"></a>

## Chaos::FGeometryCollectionCacheAdapter::EmitBreakingEvents_GameThread

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 282 · prototype

```
void Chaos::FGeometryCollectionCacheAdapter::EmitBreakingEvents_GameThread(UPrimitiveComponent & InComponent,const FCacheEvaluationResult & Results) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217867)

<a id="sym-218119"></a>

## Chaos::FGeometryCollectionCacheAdapter::GatherAllBreaksUpToTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.h, строка 286 · prototype

```
TArray<int32> Chaos::FGeometryCollectionCacheAdapter::GatherAllBreaksUpToTime(UChaosCache * InCache,float InTime) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217874)

<a id="sym-218120"></a>

## Chaos::FStaticMeshCacheAdapter::~FStaticMeshCacheAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 13 · prototype

```
Chaos::FStaticMeshCacheAdapter::~FStaticMeshCacheAdapter()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218121"></a>

## Chaos::FStaticMeshCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 15 · prototype

```
SupportType Chaos::FStaticMeshCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217878)

<a id="sym-218122"></a>

## Chaos::FStaticMeshCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 16 · prototype

```
UClass * Chaos::FStaticMeshCacheAdapter::GetDesiredClass() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217879)

<a id="sym-218123"></a>

## Chaos::FStaticMeshCacheAdapter::GetPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 17 · prototype

```
uint8 Chaos::FStaticMeshCacheAdapter::GetPriority() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217880)

<a id="sym-218124"></a>

## Chaos::FStaticMeshCacheAdapter::GetGuid

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 18 · prototype

```
FGuid Chaos::FStaticMeshCacheAdapter::GetGuid() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217885)

<a id="sym-218125"></a>

## Chaos::FStaticMeshCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 19 · prototype

```
bool Chaos::FStaticMeshCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217886)

<a id="sym-218126"></a>

## Chaos::FStaticMeshCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 20 · prototype

```
Chaos::FPhysicsSolver * Chaos::FStaticMeshCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217887)

<a id="sym-218127"></a>

## Chaos::FStaticMeshCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 21 · prototype

```
Chaos::FPhysicsSolverEvents * Chaos::FStaticMeshCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217888)

<a id="sym-218128"></a>

## Chaos::FStaticMeshCacheAdapter::SetRestState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 22 · prototype

```
void Chaos::FStaticMeshCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217889)

<a id="sym-218129"></a>

## Chaos::FStaticMeshCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 23 · prototype

```
bool Chaos::FStaticMeshCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

[Разбор связанной реализации](symbols-0218.md#sym-217890)

<a id="sym-218130"></a>

## Chaos::FStaticMeshCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 24 · prototype

```
bool Chaos::FStaticMeshCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217891)

<a id="sym-218131"></a>

## Chaos::FStaticMeshCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 25 · prototype

```
void Chaos::FStaticMeshCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217882)

<a id="sym-218132"></a>

## Chaos::FStaticMeshCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Adapters/StaticMeshComponentCacheAdapter.h, строка 26 · prototype

```
void Chaos::FStaticMeshCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217884)

<a id="sym-218133"></a>

## UChaosCacheCollection::GetAssetRegistryTags

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 18 · prototype

```
void UChaosCacheCollection::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217893)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-218134"></a>

## UChaosCacheCollection::GetAssetRegistryTags

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 20 · prototype

```
void UChaosCacheCollection::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217892)

<a id="sym-218135"></a>

## UChaosCacheCollection::PostEditChangeProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 22 · prototype

```
void UChaosCacheCollection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217902)

<a id="sym-218136"></a>

## UChaosCacheCollection::FindCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 26 · prototype

```
UChaosCache * UChaosCacheCollection::FindCache(const FName & CacheName) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217894)

<a id="sym-218137"></a>

## UChaosCacheCollection::FindOrAddCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 27 · prototype

```
UChaosCache * UChaosCacheCollection::FindOrAddCache(const FName & CacheName)
```

[Разбор связанной реализации](symbols-0218.md#sym-217896)

<a id="sym-218138"></a>

## UChaosCacheCollection::FlushAllCacheWrites

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 29 · prototype

```
void UChaosCacheCollection::FlushAllCacheWrites()
```

[Разбор связанной реализации](symbols-0218.md#sym-217898)

<a id="sym-218139"></a>

## UChaosCacheCollection::GetCaches

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 31 · function

```
const TArray<UChaosCache * > & UChaosCacheCollection::GetCaches() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Caches
```

<a id="sym-218140"></a>

## UChaosCacheCollection::GetMaxDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 34 · prototype

```
float UChaosCacheCollection::GetMaxDuration() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217900)

Комментарий исходника

```
Return the max duration of all the caches stored in the collection
```

<a id="sym-218141"></a>

## UChaosCacheCollection::GetMaxNumFrames

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 37 · prototype

```
uint32 UChaosCacheCollection::GetMaxNumFrames() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217901)

Комментарий исходника

```
Return the max number of frames of all the caches stored in the collection
```

<a id="sym-218142"></a>

## UChaosCacheCollection::SetInterpolationMode

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 40 · prototype

```
void UChaosCacheCollection::SetInterpolationMode(EChaosCacheInterpolationMode Mode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217903)

Комментарий исходника

```
Set the interpolation mode on this cache collection
```

<a id="sym-218143"></a>

## UChaosCacheCollection::GetInterpolationMode

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheCollection.h, строка 42 · function

```
EChaosCacheInterpolationMode UChaosCacheCollection::GetInterpolationMode() const
```

AST · строки 42–42

```
42 Возвращает InterpolationMode
```

<a id="sym-218144"></a>

## FCacheEventBase::FCacheEventBase

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 18 · function

```
FCacheEventBase::FCacheEventBase()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-218145"></a>

## FCacheEventBase::~FCacheEventBase

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 20 · prototype

```
FCacheEventBase::~FCacheEventBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218146"></a>

## FCacheEventTrack::FHandle::FHandle

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 30 · function

```
FCacheEventTrack::FHandle::FHandle()
```

AST · строки 30–35

```
31 Инициализирует — : Track(nullptr) , Version(0) , Index(INDEX_NONE)
34 Пустое тело функции.
```

<a id="sym-218147"></a>

## FCacheEventTrack::FHandle::Get

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 39 · function

```
T * FCacheEventTrack::FHandle::Get() const
```

AST · строки 39–42

```
41 Возвращает IsAlive() ? const_cast<FCacheEventTrack*>(Track)->GetEvent<T>(Index) : nullptr
```

<a id="sym-218148"></a>

## FCacheEventTrack::FHandle::GetConst

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 45 · function

```
const T * FCacheEventTrack::FHandle::GetConst() const
```

AST · строки 45–48

```
47 Возвращает IsAlive() ? Track->GetEvent<T>(Index) : nullptr
```

<a id="sym-218149"></a>

## FCacheEventTrack::FHandle::IsAlive

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 54 · prototype

```
bool FCacheEventTrack::FHandle::IsAlive() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217915)

<a id="sym-218150"></a>

## FCacheEventTrack::FCacheEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 61 · prototype

```
FCacheEventTrack::FCacheEventTrack()
```

[Разбор связанной реализации](symbols-0218.md#sym-217904)

<a id="sym-218151"></a>

## FCacheEventTrack::FCacheEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 62 · prototype

```
FCacheEventTrack::FCacheEventTrack(FName InName,UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0218.md#sym-217905)

<a id="sym-218152"></a>

## FCacheEventTrack::~FCacheEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 64 · prototype

```
FCacheEventTrack::~FCacheEventTrack()
```

[Разбор связанной реализации](symbols-0218.md#sym-217906)

<a id="sym-218153"></a>

## FCacheEventTrack::PushEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 80 · function

```
void FCacheEventTrack::PushEvent(float TimeStamp,const T & InEvent)
```

AST · строки 80–91

```
82 Если (!Struct)
84   Вызывает UE_LOGF(LogChaosCache, Error, "Attempted to add an event to a track that has no struct")
85   Завершает вызов без значения
89 Вызывает check(T::StaticStruct() == Struct)
90 Вызывает PushEventInternal(TimeStamp, &InEvent)
```

<a id="sym-218154"></a>

## FCacheEventTrack::GetEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 94 · function

```
T * FCacheEventTrack::GetEvent(int32 Index)
```

AST · строки 94–103

```
96 Если (EventData.IsValidIndex(Index) && Struct)
98   Вызывает check(T::StaticStruct() == Struct)
99   Возвращает reinterpret_cast<T*>(EventData[Index])
102 Возвращает nullptr
```

<a id="sym-218155"></a>

## FCacheEventTrack::GetEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 106 · function

```
const T * FCacheEventTrack::GetEvent(int32 Index) const
```

AST · строки 106–115

```
108 Если (EventData.IsValidIndex(Index) && Struct)
110   Вызывает check(T::StaticStruct() == Struct)
111   Возвращает reinterpret_cast<const T*>(EventData[Index])
114 Возвращает nullptr
```

<a id="sym-218156"></a>

## FCacheEventTrack::GetEventHandle

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 118 · prototype

```
FHandle FCacheEventTrack::GetEventHandle(int32 Index) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217907)

Комментарий исходника

```
Get a handle to an event that can easily resolve the inner event type without knowing the track
```

<a id="sym-218157"></a>

## FCacheEventTrack::GetEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 121 · function

```
TArray<T * > FCacheEventTrack::GetEvents(float T0,float T1,int32 * OptOutBeginIndex=nullptr)
```

AST · строки 121–147

```
123 Вызывает check(T::StaticStruct() == Struct)
125 Объявляет — TArray<T*> OutEvents;
126 Объявляет — int32 BeginIndex = Algo::LowerBound(TimeStamps, T0);
127 Объявляет — int32 EndIndex = Algo::LowerBound(TimeStamps, T1);
129 Если (TimeStamps.IsValidIndex(BeginIndex))
131   Если (OptOutBeginIndex)
133     Записывает в (*OptOutBeginIndex) значение BeginIndex
136   Записывает в EndIndex значение TimeStamps.IsValidIndex(EndIndex) ? EndIndex : TimeStamps.Num()
137   Объявляет — const int32 NumOutEvents = EndIndex - BeginIndex;
138   Вызывает OutEvents.Reserve(NumOutEvents)
140   Цикл — for(int32 EventIndex = BeginIndex; EventIndex < EndIndex; ++EventIndex)
142     Вызывает OutEvents.Add(reinterpret_cast<T*>(EventData[EventIndex]))
146 Возвращает OutEvents
```

<a id="sym-218158"></a>

## FCacheEventTrack::DestroyAll

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 150 · prototype

```
void FCacheEventTrack::DestroyAll()
```

[Разбор связанной реализации](symbols-0218.md#sym-217908)

Комментарий исходника

```
Because the memory management for this track is manual, Destroy all will destroy the stored structs correctly
```

<a id="sym-218159"></a>

## FCacheEventTrack::Serialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 153 · prototype

```
bool FCacheEventTrack::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0218.md#sym-217909)

Комментарий исходника

```
Custom serialize handles generic event serialization
```

<a id="sym-218160"></a>

## FCacheEventTrack::Merge

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 156 · prototype

```
void FCacheEventTrack::Merge(FCacheEventTrack && Other)
```

[Разбор связанной реализации](symbols-0218.md#sym-217910)

Комментарий исходника

```
Merge the events from another track, leaving the other empty. The other track must be of the same event type
```

<a id="sym-218161"></a>

## FCacheEventTrack::GetTransientVersion

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 159 · prototype

```
int32 FCacheEventTrack::GetTransientVersion() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217911)

Комментарий исходника

```
The transient version changes whenever the size of the event array changes and invalidates all old event handles
```

<a id="sym-218162"></a>

## FCacheEventTrack::Num

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 161 · function

```
int32 FCacheEventTrack::Num() const
```

Возвращает результат EventData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает EventData.Num()
```

<a id="sym-218163"></a>

## FCacheEventTrack::PushEventInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 172 · prototype

```
void FCacheEventTrack::PushEventInternal(float TimeStep,const void * Event)
```

[Разбор связанной реализации](symbols-0218.md#sym-217912)

<a id="sym-218164"></a>

## FCacheEventTrack::LoadEventsFromArchive

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 173 · prototype

```
void FCacheEventTrack::LoadEventsFromArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0218.md#sym-217913)

<a id="sym-218165"></a>

## FCacheEventTrack::SaveEventsToArchive

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheEvents.h, строка 174 · prototype

```
void FCacheEventTrack::SaveEventsToArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0218.md#sym-217914)

<a id="sym-218166"></a>

## FObservedComponent::FObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 48 · function

```
FObservedComponent::FObservedComponent()
```

AST · строки 48–56

```
49 Инициализирует — : CacheName(NAME_None) , bIsSimulating(true) , bPlaybackEnabled(true) , bHasNotifyBreaks(false) , Cache(nullptr) , BestFitAdapter(nullptr)
55 Пустое тело функции.
```

<a id="sym-218167"></a>

## FObservedComponent::FObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 58 · function

```
FObservedComponent::FObservedComponent(const FObservedComponent & OtherComponent)
```

AST · строки 58–72

```
60 Записывает в CacheName значение OtherComponent.CacheName
61 Записывает в bIsSimulating значение OtherComponent.bIsSimulating
62 Записывает в bHasNotifyBreaks значение OtherComponent.bHasNotifyBreaks
63 Записывает в bPlaybackEnabled значение OtherComponent.bPlaybackEnabled
64 Записывает в USDCacheDirectory значение OtherComponent.USDCacheDirectory
65 Записывает в bTriggered значение OtherComponent.bTriggered
66 Записывает в AbsoluteTime значение OtherComponent.AbsoluteTime
67 Записывает в TimeSinceTrigger значение OtherComponent.TimeSinceTrigger
68 Записывает в Cache значение OtherComponent.Cache
69 Записывает в TickRecord значение OtherComponent.TickRecord
70 Записывает в BestFitAdapter значение OtherComponent.BestFitAdapter
71 Записывает в SoftComponentRef значение OtherComponent.SoftComponentRef
```

<a id="sym-218168"></a>

## FObservedComponent::operator =

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 74 · function

```
FObservedComponent & FObservedComponent::operator =(const FObservedComponent & OtherComponent)
```

Границы Ctags · строки 74–90

```
76 Записывает в CacheName значение OtherComponent.CacheName
77 Записывает в bIsSimulating значение OtherComponent.bIsSimulating
78 Записывает в bHasNotifyBreaks значение OtherComponent.bHasNotifyBreaks
79 Записывает в bPlaybackEnabled значение OtherComponent.bPlaybackEnabled
80 Записывает в USDCacheDirectory значение OtherComponent.USDCacheDirectory
81 Записывает в bTriggered значение OtherComponent.bTriggered
82 Записывает в AbsoluteTime значение OtherComponent.AbsoluteTime
83 Записывает в TimeSinceTrigger значение OtherComponent.TimeSinceTrigger
84 Записывает в Cache значение OtherComponent.Cache
85 Записывает в TickRecord значение OtherComponent.TickRecord
86 Записывает в BestFitAdapter значение OtherComponent.BestFitAdapter
87 Записывает в SoftComponentRef значение OtherComponent.SoftComponentRef
89 Возвращает *this
```

<a id="sym-218169"></a>

## FObservedComponent::~FObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 93 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FObservedComponent::~FObservedComponent()
```

Передаёт управление OnDestroying.ExecuteIfBound с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает OnDestroying.ExecuteIfBound(*this)
```

<a id="sym-218170"></a>

## FObservedComponent::PostSerialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 134 · prototype

```
void FObservedComponent::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0218.md#sym-217919)

Комментарий исходника

```
Post serialize function to transfer datas from the deprecated TObjectPtr -> TSoftObjectPtr
```

<a id="sym-218171"></a>

## FObservedComponent::ResetRuntimeData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 137 · prototype

```
void FObservedComponent::ResetRuntimeData(const EStartMode ManagerStartMode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217917)

Комментарий исходника

```
Prepare runtime tick data for a new run
```

<a id="sym-218172"></a>

## FObservedComponent::IsEnabled

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 140 · prototype

```
bool FObservedComponent::IsEnabled(ECacheMode CacheMode) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217918)

Комментарий исходника

```
Check if the Observed component is enabled for a specific cache mode
```

<a id="sym-218173"></a>

## FObservedComponent::GetChaosCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 143 · function

```
UChaosCache * FObservedComponent::GetChaosCache() const
```

AST · строки 143–143

```
143 Возвращает Cache
```

<a id="sym-218174"></a>

## FObservedComponent::GetComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 146 · prototype

```
UPrimitiveComponent * FObservedComponent::GetComponent(AActor * OwningActor)
```

[Разбор связанной реализации](symbols-0218.md#sym-217920)

Комментарий исходника

```
Gets the component from the internal component ref
```

<a id="sym-218175"></a>

## FObservedComponent::GetComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 147 · prototype

```
UPrimitiveComponent * FObservedComponent::GetComponent(AActor * OwningActor) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217921)

<a id="sym-218176"></a>

## FObservedComponent::GetComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 149 · function

```
UPrimitiveComponent * FObservedComponent::GetComponent()
```

Возвращает результат GetComponent с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает GetComponent(nullptr)
```

<a id="sym-218177"></a>

## FObservedComponent::GetComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 151 · function

```
UPrimitiveComponent * FObservedComponent::GetComponent() const
```

Возвращает результат GetComponent с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает GetComponent(nullptr)
```

<a id="sym-218178"></a>

## FObservedComponent::DECLARE_DELEGATE_OneParam

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 165 · prototype

```
FObservedComponent::DECLARE_DELEGATE_OneParam(FOnDestroying,const FObservedComponent &)
```

Явное объявление · строки 165–165

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDestroying,const FObservedComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-218179"></a>

## AChaosCacheManager::AChaosCacheManager

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 193 · prototype

```
AChaosCacheManager::AChaosCacheManager(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0218.md#sym-217922)

<a id="sym-218180"></a>

## AChaosCacheManager::TickActor

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 241 · prototype

```
void AChaosCacheManager::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-0218.md#sym-217924)

Комментарий исходника

```
AActor interface
```

<a id="sym-218181"></a>

## AChaosCacheManager::Serialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 245 · prototype

```
void AChaosCacheManager::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0218.md#sym-217934)

Комментарий исходника

```
UObject interface
```

<a id="sym-218182"></a>

## AChaosCacheManager::ContainsProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 251 · prototype

```
bool AChaosCacheManager::ContainsProperty(const UStruct * Struct,const void * InProperty) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217925)

<a id="sym-218183"></a>

## AChaosCacheManager::CanEditChange

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 252 · prototype

```
bool AChaosCacheManager::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217926)

<a id="sym-218184"></a>

## AChaosCacheManager::PreEditChange

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 256 · prototype

```
void AChaosCacheManager::PreEditChange(class FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0218.md#sym-217927)

<a id="sym-218185"></a>

## AChaosCacheManager::PostEditChangeProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 257 · prototype

```
void AChaosCacheManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217928)

<a id="sym-218186"></a>

## AChaosCacheManager::SetCacheMode

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 261 · prototype

```
void AChaosCacheManager::SetCacheMode(ECacheMode NewCacheMode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217935)

<a id="sym-218187"></a>

## AChaosCacheManager::IsRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 264 · prototype

```
bool AChaosCacheManager::IsRecording() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217936)

<a id="sym-218188"></a>

## AChaosCacheManager::SetStartTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 271 · prototype

```
void AChaosCacheManager::SetStartTime(float InStartTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217937)

Комментарий исходника

```
Expose StartTime property to Sequencer. GetStartTime will be called on keys. 
Note this will be ignored for evaluating in Play mode ( for that case, make sure to use Start(time) instead as this will properly stop the physics thread evalution and restert it after setting the time )
```

<a id="sym-218189"></a>

## AChaosCacheManager::SetCurrentTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 278 · prototype

```
void AChaosCacheManager::SetCurrentTime(float CurrentTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217938)

Комментарий исходника

```
Used to set the start time of the cache from a blueprint 
Note this will be ignored for evaluating in Play mode ( for that case, make sure to use Start(time) instead as this will properly stop the physics thread evalution and restert it after setting the time )
```

<a id="sym-218190"></a>

## AChaosCacheManager::Start

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 286 · prototype

```
void AChaosCacheManager::Start(float InStartTime=0)
```

[Разбор связанной реализации](symbols-0218.md#sym-217943)

Комментарий исходника

```
Start the cache evaluation at a specific time 
If the cache if already eveluating, stop it, set the time, then re-start 
only works when the cache is in Static Pose or Play mode
```

<a id="sym-218191"></a>

## AChaosCacheManager::Stop

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 292 · prototype

```
void AChaosCacheManager::Stop()
```

[Разбор связанной реализации](symbols-0218.md#sym-217942)

Комментарий исходника

```
stop the cache from eveluating
```

<a id="sym-218192"></a>

## AChaosCacheManager::ResetAllComponentTransforms

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 299 · prototype

```
void AChaosCacheManager::ResetAllComponentTransforms()
```

[Разбор связанной реализации](symbols-0218.md#sym-217939)

Комментарий исходника

```
Resets all components back to the world space transform they had when the cache for them was originally recorded
if one is available
```

<a id="sym-218193"></a>

## AChaosCacheManager::ResetSingleTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 307 · prototype

```
void AChaosCacheManager::ResetSingleTransform(int32 InIndex)
```

[Разбор связанной реализации](symbols-0218.md#sym-217940)

Комментарий исходника

```
Resets the component at the specified index in the observed list back to the world space transform it had when the 
cache for it was originally recorded if one is available
@param InIndex Index of the component to reset
```

<a id="sym-218194"></a>

## AChaosCacheManager::SelectComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 314 · prototype

```
void AChaosCacheManager::SelectComponent(int32 InIndex)
```

[Разбор связанной реализации](symbols-0218.md#sym-217941)

Комментарий исходника

```
Set the component at the specified index in the observed array to be the selected component in the outliner.
This will also make that component's owner the selected actor in the outliner.
```

<a id="sym-218195"></a>

## AChaosCacheManager::CanRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 318 · function

```
bool AChaosCacheManager::CanRecord() const
```

AST · строки 318–318

```
318 Возвращает bCanRecord
```

<a id="sym-218196"></a>

## AChaosCacheManager::BeginEvaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 321 · prototype

```
void AChaosCacheManager::BeginEvaluate()
```

[Разбор связанной реализации](symbols-0218.md#sym-217945)

Комментарий исходника

```
Initialize the cache adapters before playing/recording the cache.
```

<a id="sym-218197"></a>

## AChaosCacheManager::EndEvaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 324 · prototype

```
void AChaosCacheManager::EndEvaluate()
```

[Разбор связанной реализации](symbols-0218.md#sym-217950)

Комментарий исходника

```
Clean the cache adapters after playing/recording the cache.
```

<a id="sym-218198"></a>

## AChaosCacheManager::GetObservedComponents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 327 · function

```
const TArray<FObservedComponent> & AChaosCacheManager::GetObservedComponents() const
```

Границы Ctags · строки 327–327

```
327 Возвращает ObservedComponents
```

<a id="sym-218199"></a>

## AChaosCacheManager::GetObservedComponents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 330 · function

```
TArray<FObservedComponent> & AChaosCacheManager::GetObservedComponents()
```

Границы Ctags · строки 330–330

```
330 Возвращает ObservedComponents
```

<a id="sym-218200"></a>

## AChaosCacheManager::FindOrAddObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 334 · prototype

```
void AChaosCacheManager::FindOrAddObservedComponent(UPrimitiveComponent * InComponent,const FName & CacheName=TEXT (""),const bool bTransferSimulationFlag=false)
```

[Разбор связанной реализации](symbols-0218.md#sym-217972)

Комментарий исходника

```
Find or add a primitive component to a cache manager
```

<a id="sym-218201"></a>

## AChaosCacheManager::RemoveObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 338 · prototype

```
void AChaosCacheManager::RemoveObservedComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217973)

Комментарий исходника

```
Remove a primitive component from the cache manager
```

<a id="sym-218202"></a>

## AChaosCacheManager::ClearObservedComponents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 342 · prototype

```
void AChaosCacheManager::ClearObservedComponents(bool bDestroyComponents=true)
```

[Разбор связанной реализации](symbols-0218.md#sym-217975)

Комментарий исходника

```
Clear all the observed components
```

<a id="sym-218203"></a>

## AChaosCacheManager::SetObservedComponentProperties

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 345 · prototype

```
void AChaosCacheManager::SetObservedComponentProperties(const ECacheMode & NewCacheMode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217978)

<a id="sym-218204"></a>

## AChaosCacheManager::SetEditorIconVisibility

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 347 · prototype

```
void AChaosCacheManager::SetEditorIconVisibility(bool bVisibility)
```

[Разбор связанной реализации](symbols-0218.md#sym-217979)

<a id="sym-218205"></a>

## AChaosCacheManager::SetRestartSimulation

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 349 · function

```
void AChaosCacheManager::SetRestartSimulation(bool InbRestartSimulation)
```

Выполняет присваивание bRestartSimulation из InbRestartSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–349

```
349 Записывает в bRestartSimulation значение InbRestartSimulation
```

<a id="sym-218206"></a>

## AChaosCacheManager::SetRestartTimeRange

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 350 · function

```
void AChaosCacheManager::SetRestartTimeRange(float InRestartTimeStart,float InRestartTimeEnd)
```

AST · строки 350–352

```
351 Записывает в RestartTimeStart значение InRestartTimeStart
351 Записывает в RestartTimeEnd значение InRestartTimeEnd
```

<a id="sym-218207"></a>

## AChaosCacheManager::SetIsSimulating

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 353 · function

```
void AChaosCacheManager::SetIsSimulating(bool InbIsSimulating)
```

Выполняет присваивание bIsSimulating из InbIsSimulating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 353–353

```
353 Записывает в bIsSimulating значение InbIsSimulating
```

<a id="sym-218208"></a>

## AChaosCacheManager::ReadRestartData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 355 · prototype

```
void AChaosCacheManager::ReadRestartData()
```

[Разбор связанной реализации](symbols-0218.md#sym-217958)

Комментарий исходника

```
sets state for all observed components at the restart time.
```

<a id="sym-218209"></a>

## AChaosCacheManager::BeginPlay

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 360 · prototype

```
void AChaosCacheManager::BeginPlay()
```

[Разбор связанной реализации](symbols-0218.md#sym-217944)

Комментарий исходника

```
AActor interface
```

<a id="sym-218210"></a>

## AChaosCacheManager::EndPlay

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 361 · prototype

```
void AChaosCacheManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0218.md#sym-217949)

<a id="sym-218211"></a>

## AChaosCacheManager::Destroyed

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 362 · prototype

```
void AChaosCacheManager::Destroyed()
```

[Разбор связанной реализации](symbols-0218.md#sym-217929)

<a id="sym-218212"></a>

## AChaosCacheManager::HandlePreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 366 · prototype

```
void AChaosCacheManager::HandlePreSolve(Chaos::FReal InDt,Chaos::FPhysicsSolverEvents * InSolver)
```

[Разбор связанной реализации](symbols-0218.md#sym-217951)

Комментарий исходника

```
Handles physics thread pre-solve (push kinematic data for components under playback)
```

<a id="sym-218213"></a>

## AChaosCacheManager::HandlePreBuffer

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 369 · prototype

```
void AChaosCacheManager::HandlePreBuffer(Chaos::FReal InDt,Chaos::FPhysicsSolverEvents * InSolver)
```

[Разбор связанной реализации](symbols-0218.md#sym-217953)

Комментарий исходника

```
Handles physics thread pre-buffer (mark dirty kinematic particles)
```

<a id="sym-218214"></a>

## AChaosCacheManager::HandlePostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 372 · prototype

```
void AChaosCacheManager::HandlePostSolve(Chaos::FReal InDt,Chaos::FPhysicsSolverEvents * InSolver)
```

[Разбор связанной реализации](symbols-0218.md#sym-217954)

Комментарий исходника

```
Handles physics thread post-solve (record data for components under record)
```

<a id="sym-218215"></a>

## AChaosCacheManager::HandleTeardown

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 375 · prototype

```
void AChaosCacheManager::HandleTeardown(Chaos::FPhysicsSolverEvents * InSolver)
```

[Разбор связанной реализации](symbols-0218.md#sym-217956)

Комментарий исходника

```
Handles solver teardown due to solver destruction / stream-out
```

<a id="sym-218216"></a>

## AChaosCacheManager::OnStartFrameChanged

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 378 · prototype

```
void AChaosCacheManager::OnStartFrameChanged(Chaos::FReal InT)
```

[Разбор связанной реализации](symbols-0218.md#sym-217957)

Комментарий исходника

```
Evaluates and sets state for all observed components at the specified time.
```

<a id="sym-218217"></a>

## AChaosCacheManager::SetCacheCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 385 · prototype

```
void AChaosCacheManager::SetCacheCollection(UChaosCacheCollection * InCacheCollection)
```

[Разбор связанной реализации](symbols-0218.md#sym-217959)

Комментарий исходника

```
change the cache collection for this player 
if the cache is playing or recording this will have no effect
```

<a id="sym-218218"></a>

## AChaosCacheManager::TriggerComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 395 · prototype

```
void AChaosCacheManager::TriggerComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217961)

Комментарий исходника

```
Triggers a component to play or record.
If the cache manager has an observed component entry for InComponent and it is a triggered entry
this will begin the playback or record for that component, otherwise no action is taken.
@param InComponent Component to trigger
```

<a id="sym-218219"></a>

## AChaosCacheManager::TriggerComponentByCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 404 · prototype

```
void AChaosCacheManager::TriggerComponentByCache(FName InCacheName)
```

[Разбор связанной реализации](symbols-0218.md#sym-217963)

Комментарий исходника

```
Triggers a component to play or record.
Searches the observed component list for an entry matching InCacheName and triggers the
playback or recording of the linked observed component
@param InCacheName Cache name to trigger
```

<a id="sym-218220"></a>

## AChaosCacheManager::TriggerAll

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 408 · prototype

```
void AChaosCacheManager::TriggerAll()
```

[Разбор связанной реализации](symbols-0218.md#sym-217965)

Комментарий исходника

```
Triggers the recording or playback of all observed components
```

<a id="sym-218221"></a>

## AChaosCacheManager::EnablePlaybackByCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 413 · prototype

```
void AChaosCacheManager::EnablePlaybackByCache(FName InCacheName,bool bEnable)
```

[Разбор связанной реализации](symbols-0218.md#sym-217966)

Комментарий исходника

```
Enable playback for a specific component using its cache name
```

<a id="sym-218222"></a>

## AChaosCacheManager::EnablePlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 417 · prototype

```
void AChaosCacheManager::EnablePlayback(int32 Index,bool bEnable)
```

[Разбор связанной реализации](symbols-0218.md#sym-217968)

Комментарий исходника

```
Enable playback for a specific component using its index in the list of observed component
```

<a id="sym-218223"></a>

## AChaosCacheManager::FindObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 419 · prototype

```
FObservedComponent * AChaosCacheManager::FindObservedComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217969)

<a id="sym-218224"></a>

## AChaosCacheManager::AddNewObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 420 · prototype

```
FObservedComponent & AChaosCacheManager::AddNewObservedComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217971)

<a id="sym-218225"></a>

## AChaosCacheManager::TickObservedComponents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 441 · prototype

```
void AChaosCacheManager::TickObservedComponents(const TArray<int32> & InIndices,Chaos::FReal InDt,FTickObservedFunction InCallable)
```

[Разбор связанной реализации](symbols-0218.md#sym-217976)

Комментарий исходника

```
Helper function to apply a callable to observed components if they've been triggered, all of the Dt/time
bookkeeping is handled in one place
@param InIndices Index list of the observed components to update
@param InDt Delta for the tick
@param InCallable Callable to fire if the observed component is active
```

<a id="sym-218226"></a>

## AChaosCacheManager::WaitForObservedComponentSolverTasks

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 446 · prototype

```
void AChaosCacheManager::WaitForObservedComponentSolverTasks()
```

[Разбор связанной реализации](symbols-0218.md#sym-217977)

Комментарий исходника

```
Stall on any in flight solver tasks that might call callbacks. Necessary before editing callbacks.
```

<a id="sym-218227"></a>

## AChaosCacheManager::CreateAndSetNewCacheAsset

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 452 · prototype

```
void AChaosCacheManager::CreateAndSetNewCacheAsset()
```

[Разбор связанной реализации](symbols-0218.md#sym-217960)

Комментарий исходника

```
this creates a new cache collection asset based on the existing one and set it as the current 
this also find the editor counterpart actor and update the cache collection accordingly
```

<a id="sym-218228"></a>

## AChaosCacheManager::OnObservedComponentDestroyed

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 454 · prototype

```
void AChaosCacheManager::OnObservedComponentDestroyed(const FObservedComponent & Component)
```

[Разбор связанной реализации](symbols-0218.md#sym-217930)

<a id="sym-218229"></a>

## AChaosCacheManager::RegisterObservedComponentsNotifiers

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 455 · prototype

```
void AChaosCacheManager::RegisterObservedComponentsNotifiers()
```

[Разбор связанной реализации](symbols-0218.md#sym-217931)

<a id="sym-218230"></a>

## AChaosCacheManager::UnregisterObservedComponentsNotifiers

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 456 · prototype

```
void AChaosCacheManager::UnregisterObservedComponentsNotifiers()
```

[Разбор связанной реализации](symbols-0218.md#sym-217932)

<a id="sym-218231"></a>

## AChaosCacheManager::EnsureObservedComponentsNotifierRegistration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 457 · prototype

```
void AChaosCacheManager::EnsureObservedComponentsNotifierRegistration()
```

[Разбор связанной реализации](symbols-0218.md#sym-217933)

<a id="sym-218232"></a>

## AChaosCachePlayer::AChaosCachePlayer

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/CacheManagerActor.h, строка 496 · prototype

```
AChaosCachePlayer::AChaosCachePlayer(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0218.md#sym-217980)

<a id="sym-218233"></a>

## FParticleTransformTrack::Evaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 49 · prototype

```
FTransform FParticleTransformTrack::Evaluate(float InCacheTime,const FTransform * MassToLocal,EChaosCacheInterpolationMode InterpolationMode=EChaosCacheInterpolationMode::QuatInterp) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218004)

Комментарий исходника

```
Evaluates the transform track at the specified time, returning the evaluated transform. When in between
keys translations will be linearly interpolated and rotations spherically interpolated
@param InCacheTime Absolute time from the beginning of the entire owning cache to evaluate.
@param MassToLocal if not null, the will be premultiplied to transform before interpolation
```

<a id="sym-218234"></a>

## FParticleTransformTrack::GetUpperBoundEvaluationIndex

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 58 · prototype

```
int32 FParticleTransformTrack::GetUpperBoundEvaluationIndex(float InCacheTime) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218005)

Комментарий исходника

```
Find the index the key where timestamp is directly above InCacheTime
returned value is garanteed to be within the range of keys if there's any
in the case there's no key in the track, 0 is returned
@param InCacheTime Absolute time from the beginning of the entire owning cache to evaluate.
@return Valid key index
```

<a id="sym-218235"></a>

## FParticleTransformTrack::EvaluateAt

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 65 · prototype

```
FTransform FParticleTransformTrack::EvaluateAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218006)

Комментарий исходника

```
Evaluate the acche at a sepcific index
this assumes that index is within the range of valid keys
* if the track is empty identity transform is returned
```

<a id="sym-218236"></a>

## FParticleTransformTrack::GetNumKeys

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 67 · prototype

```
const int32 FParticleTransformTrack::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218007)

<a id="sym-218237"></a>

## FParticleTransformTrack::GetDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 68 · prototype

```
const float FParticleTransformTrack::GetDuration() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218008)

<a id="sym-218238"></a>

## FParticleTransformTrack::GetBeginTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 69 · prototype

```
const float FParticleTransformTrack::GetBeginTime() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218009)

<a id="sym-218239"></a>

## FParticleTransformTrack::GetEndTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 70 · prototype

```
const float FParticleTransformTrack::GetEndTime() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218010)

<a id="sym-218240"></a>

## FParticleTransformTrack::Compress

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 72 · prototype

```
void FParticleTransformTrack::Compress()
```

[Разбор связанной реализации](symbols-0219.md#sym-218013)

<a id="sym-218241"></a>

## FParticleTransformTrack::CopyTrackEntry

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 75 · prototype

```
void FParticleTransformTrack::CopyTrackEntry(int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-0219.md#sym-218011)

<a id="sym-218242"></a>

## FParticleTransformTrack::ResizeTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 76 · prototype

```
void FParticleTransformTrack::ResizeTrack(int32 NewSize)
```

[Разбор связанной реализации](symbols-0219.md#sym-218012)

<a id="sym-218243"></a>

## FCacheSpawnableTemplate::FCacheSpawnableTemplate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 101 · function

```
FCacheSpawnableTemplate::FCacheSpawnableTemplate()
```

AST · строки 101–105

```
102 Инициализирует — : DuplicatedTemplate(nullptr) , InitialTransform(FTransform::Identity) , ComponentTransform(FTransform::Identity)
105 Пустое тело функции.
```

<a id="sym-218244"></a>

## FPlaybackTickRecord::FPlaybackTickRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 119 · function

```
FPlaybackTickRecord::FPlaybackTickRecord()
```

AST · строки 119–124

```
120 Инициализирует — : CurrentDt(0.0f) , LastTime(0.0f) , SpaceTransform(FTransform::Identity)
123 Пустое тело функции.
```

<a id="sym-218245"></a>

## FPlaybackTickRecord::Reset

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 126 · function

```
void FPlaybackTickRecord::Reset()
```

AST · строки 126–130

```
128 Записывает в LastTime значение 0.0f
129 Вызывает LastEventPerTrack.Reset()
```

<a id="sym-218246"></a>

## FPlaybackTickRecord::SetLastTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 132 · function

```
void FPlaybackTickRecord::SetLastTime(float InTime)
```

Выполняет присваивание LastTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в LastTime значение InTime
```

<a id="sym-218247"></a>

## FPlaybackTickRecord::GetTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 137 · function

```
float FPlaybackTickRecord::GetTime() const
```

AST · строки 137–140

```
139 Возвращает LastTime + CurrentDt
```

<a id="sym-218248"></a>

## FPlaybackTickRecord::SetDt

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 142 · function

```
void FPlaybackTickRecord::SetDt(float NewDt)
```

Выполняет присваивание CurrentDt из NewDt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в CurrentDt значение NewDt
```

<a id="sym-218249"></a>

## FPlaybackTickRecord::SetSpaceTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 147 · function

```
void FPlaybackTickRecord::SetSpaceTransform(const FTransform & InTransform)
```

Выполняет присваивание SpaceTransform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в SpaceTransform значение InTransform
```

<a id="sym-218250"></a>

## FPlaybackTickRecord::GetSpaceTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 152 · function

```
const FTransform & FPlaybackTickRecord::GetSpaceTransform() const
```

Границы Ctags · строки 152–155

```
154 Возвращает SpaceTransform
```

<a id="sym-218251"></a>

## FCacheEvaluationContext::FCacheEvaluationContext

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 167 · prototype

```
FCacheEvaluationContext::FCacheEvaluationContext()
```

Явное объявление · строки 167–167

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-218252"></a>

## FCacheEvaluationContext::FCacheEvaluationContext

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 168 · function

```
FCacheEvaluationContext::FCacheEvaluationContext(FPlaybackTickRecord & InRecord)
```

AST · строки 168–175

```
169 Инициализирует — : TickRecord(InRecord) , bEvaluateTransform(false) , bEvaluateCurves(false) , bEvaluateEvents(false) , bEvaluateNamedTransforms(false)
174 Пустое тело функции.
```

<a id="sym-218253"></a>

## FPendingFrameWrite::FindOrAddEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 237 · function

```
FCacheEventTrack & FPendingFrameWrite::FindOrAddEventTrack(FName InName)
```

Границы Ctags · строки 237–245

```
240 Вызывает check(T::StaticStruct()->IsChildOf(FCacheEventBase::StaticStruct()))
242 Объявляет — FCacheEventTrack* Existing = PendingEvents.Find(InName);
244 Возвращает Existing ? *Existing : PendingEvents.Add(TTuple<FName, FCacheEventTrack>(InName, FCacheEventTrack(InName, T::StaticStruct())))
```

<a id="sym-218254"></a>

## FPendingFrameWrite::PushEvent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 248 · function

```
void FPendingFrameWrite::PushEvent(FName InName,float InTime,const T & InEventStruct)
```

AST · строки 248–252

```
250 Объявляет — FCacheEventTrack& Track = FindOrAddEventTrack<T>(InName);
251 Вызывает Track.PushEvent<T>(InTime, InEventStruct)
```

<a id="sym-218255"></a>

## FCacheUserToken::IsOpen

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 262 · function

```
bool FCacheUserToken::IsOpen() const
```

AST · строки 262–265

```
264 Возвращает bIsOpen && Owner
```

<a id="sym-218256"></a>

## FCacheUserToken::FCacheUserToken

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 268 · function

```
FCacheUserToken::FCacheUserToken(FCacheUserToken && Other)
```

AST · строки 268–277

```
270 Записывает в bIsOpen значение Other.bIsOpen
271 Записывает в bIsRecord значение Other.bIsRecord
272 Записывает в Owner значение Other.Owner
274 Записывает в Other.bIsOpen значение false
275 Записывает в Other.bIsRecord значение false
276 Записывает в Other.Owner значение nullptr
```

<a id="sym-218257"></a>

## FCacheUserToken::FCacheUserToken

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 286 · function

```
FCacheUserToken::FCacheUserToken(bool bInOpen,bool bInRecord,const UChaosCache * InOwner)
```

AST · строки 286–291

```
287 Инициализирует — : bIsOpen(bInOpen) , bIsRecord(bInRecord) , Owner(InOwner)
290 Пустое тело функции.
```

<a id="sym-218258"></a>

## FCacheUserToken::FCacheUserToken

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 293 · prototype

```
FCacheUserToken::FCacheUserToken()
```

Явное объявление · строки 293–293

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-218259"></a>

## FCacheUserToken::FCacheUserToken

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 294 · prototype

```
FCacheUserToken::FCacheUserToken(const FCacheUserToken &)
```

Явное объявление · строки 294–294

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-218260"></a>

## FCacheUserToken::operator =

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 295 · prototype

```
FCacheUserToken & FCacheUserToken::operator =(const FCacheUserToken &)
```

Явное объявление · строки 295–295

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-218261"></a>

## FCacheUserToken::operator =

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 296 · prototype

```
FCacheUserToken & FCacheUserToken::operator =(FCacheUserToken &&)
```

Явное объявление · строки 296–296

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-218262"></a>

## IChaosCacheData::GetDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 311 · prototype

```
float IChaosCacheData::GetDuration() const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-218263"></a>

## UChaosCache::UChaosCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 320 · prototype

```
UChaosCache::UChaosCache()
```

[Разбор связанной реализации](symbols-0218.md#sym-217981)

<a id="sym-218264"></a>

## UChaosCache::Serialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 323 · prototype

```
void UChaosCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0218.md#sym-217982)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-218265"></a>

## UChaosCache::PostLoad

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 324 · prototype

```
void UChaosCache::PostLoad()
```

[Разбор связанной реализации](symbols-0218.md#sym-217983)

<a id="sym-218266"></a>

## UChaosCache::FlushPendingFrames

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 332 · prototype

```
void UChaosCache::FlushPendingFrames()
```

[Разбор связанной реализации](symbols-0218.md#sym-217987)

Комментарий исходника

```
As we record post-simulate of physics, we're almost always taking data from a non-main thread (physics thread).
Because of this we can't directly write into the cache, but instead into a pending frame queue that needs to be
flushed on the main thread to write the pending data into the final storage.
```

<a id="sym-218267"></a>

## UChaosCache::BeginRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 338 · prototype

```
FCacheUserToken UChaosCache::BeginRecord(const UPrimitiveComponent * InComponent,FGuid InAdapterId,const FTransform & SpaceTransform)
```

[Разбор связанной реализации](symbols-0218.md#sym-217988)

Комментарий исходника

```
Reset and initialize a cache to make it ready to record the specified component
@param InComponent Component to prepare the cache for
```

<a id="sym-218268"></a>

## UChaosCache::EndRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 346 · prototype

```
void UChaosCache::EndRecord(FCacheUserToken & InOutToken)
```

[Разбор связанной реализации](symbols-0218.md#sym-217989)

Комментарий исходника

```
End the recording session for the cache. At this point the cache is deemed to now contain
all of the required data from the recording session and can then be post-processed and
optimized which may involve key elimination and compression into a final format for runtime
@param InOutToken The token that was given by BeginRecord
```

<a id="sym-218269"></a>

## UChaosCache::BeginPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 352 · prototype

```
FCacheUserToken UChaosCache::BeginPlayback() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217991)

Комментарий исходника

```
Initialise the cache for playback, may not take any actual action on the cache but
will provide the caller with a valid cache user token if it is safe to continue with playback
```

<a id="sym-218270"></a>

## UChaosCache::EndPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 360 · prototype

```
void UChaosCache::EndPlayback(FCacheUserToken & InOutToken) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217992)

Комментарий исходника

```
End a playback session for the cache. There can be multiple playback sessions open for a
cache as long as there isn't a recording session. Calling EndPlayback with a valid open
token will decrease the session count.
@param InOutToken The token that was given by BeginRecord
```

<a id="sym-218271"></a>

## UChaosCache::AddFrame_Concurrent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 366 · prototype

```
void UChaosCache::AddFrame_Concurrent(FPendingFrameWrite && InFrame)
```

[Разбор связанной реализации](symbols-0218.md#sym-217993)

Комментарий исходника

```
Adds a new frame to process to a threadsafe queue for later processing in FlushPendingFrames
@param InFrame New frame to accept, moved into the internal threadsafe queue
```

<a id="sym-218272"></a>

## UChaosCache::GetDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 371 · prototype

```
float UChaosCache::GetDuration() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217994)

Комментарий исходника

```
Gets the recorded duration of the cache
```

<a id="sym-218273"></a>

## UChaosCache::Evaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 379 · prototype

```
FCacheEvaluationResult UChaosCache::Evaluate(const FCacheEvaluationContext & InContext,const TArray<FTransform> * MassToLocalTransforms) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217995)

Комментарий исходника

```
Evaluate the cache with the specified parameters, returning the evaluated results
@param InContext evaluation context
@param MassToLocalTransforms MassToLocal trasnform if available ( geometry collection are using them )
@see FCacheEvaluationContext
```

<a id="sym-218274"></a>

## UChaosCache::BuildSpawnableFromComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 386 · prototype

```
void UChaosCache::BuildSpawnableFromComponent(const UPrimitiveComponent * InComponent,const FTransform & SpaceTransform)
```

[Разбор связанной реализации](symbols-0218.md#sym-217996)

Комментарий исходника

```
Initializes the spawnable template from a currently existing component so it can be spawned by the editor
when a cache is dragged into the scene.
@param InComponent Component to build the spawnable template from
```

<a id="sym-218275"></a>

## UChaosCache::GetSpawnableTemplate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 391 · prototype

```
const FCacheSpawnableTemplate & UChaosCache::GetSpawnableTemplate() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217997)

Комментарий исходника

```
Read access to the spawnable template stored in the cache
```

<a id="sym-218276"></a>

## UChaosCache::GetCacheData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 394 · function

```
IChaosCacheData * UChaosCache::GetCacheData() const
```

Возвращает результат CacheData.GetInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает CacheData.GetInterface()
```

<a id="sym-218277"></a>

## UChaosCache::SetCacheData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 397 · function

```
void UChaosCache::SetCacheData(IChaosCacheData * InCacheData)
```

AST · строки 397–397

```
397 Вызывает CacheData.SetObject(CastChecked<UObject>(InCacheData))
397 Вызывает CacheData.SetInterface(InCacheData)
```

<a id="sym-218278"></a>

## UChaosCache::EvaluateSingle

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 407 · prototype

```
void UChaosCache::EvaluateSingle(int32 InIndex,FPlaybackTickRecord & InTickRecord,const FTransform * MassToLocal,FTransform * OutOptTransform,TMap<FName,float> * OutOptCurves) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217998)

Комментарий исходника

```
Evaluates a single particle from the tracks array
@param InIndex Particle track index (unchecked, ensure valid before call)
@param InTickRecord Tick record for this evaluation
@param MassToLocal MassToLocal transform, necessary for proper interpolation, if not available, nullptr shoudl used instead
@param OutOptTransform Transform to fill, skipped if null
@param OutOptCurves Curves to fill, skipped if null
```

<a id="sym-218279"></a>

## UChaosCache::EvaluateTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 409 · prototype

```
void UChaosCache::EvaluateTransform(const FPerParticleCacheData & InData,float InTime,const FTransform * MassToLocal,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217999)

<a id="sym-218280"></a>

## UChaosCache::EvaluateCurves

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 410 · prototype

```
void UChaosCache::EvaluateCurves(const FPerParticleCacheData & InData,float InTime,TMap<FName,float> & OutCurves) const
```

[Разбор связанной реализации](symbols-0218.md#sym-218000)

<a id="sym-218281"></a>

## UChaosCache::EvaluateEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 411 · prototype

```
void UChaosCache::EvaluateEvents(FPlaybackTickRecord & InTickRecord,TMap<FName,TArray<FCacheEventHandle>> & OutEvents) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218001)

<a id="sym-218282"></a>

## UChaosCache::CompressChannelsData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 413 · prototype

```
void UChaosCache::CompressChannelsData(float ErrorThreshold,float SampleRate)
```

[Разбор связанной реализации](symbols-0219.md#sym-218002)

<a id="sym-218283"></a>

## UChaosCache::FindOrAddEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 462 · function

```
FCacheEventTrack & UChaosCache::FindOrAddEventTrack(FName InName)
```

Границы Ctags · строки 462–470

```
465 Вызывает check(T::StaticStruct().IsChildOf(FCacheEventBase::StaticStruct()))
467 Объявляет — FCacheEventTrack* Existing = EventTracks.Find(InName);
469 Возвращает Existing ? *Existing : EventTracks.Add(InName, FCacheEventTrack(InName, T::StaticStruct()))
```

<a id="sym-218284"></a>

## UChaosCache::FlushPendingFrames_ChannelOnlyReservePass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 478 · prototype

```
void UChaosCache::FlushPendingFrames_ChannelOnlyReservePass(TQueue<FPendingFrameWrite,EQueueMode::Spsc> & LocalPendingWrites,bool & bCanSimpleCopyChannelData)
```

[Разбор связанной реализации](symbols-0218.md#sym-217984)

<a id="sym-218285"></a>

## UChaosCache::FlushPendingFrames_MainPass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 483 · prototype

```
bool UChaosCache::FlushPendingFrames_MainPass(TQueue<FPendingFrameWrite,Mode> & InPendingWrites,bool bCanSimpleCopyChannelData)
```

[Разбор связанной реализации](symbols-0218.md#sym-217985)

Комментарий исходника

```
@return Whether or not any particle data was written
```

<a id="sym-218286"></a>

## UChaosCache::CompressTracks

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCache.h, строка 485 · prototype

```
void UChaosCache::CompressTracks()
```

[Разбор связанной реализации](symbols-0218.md#sym-217990)

<a id="sym-218287"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCachingPlugin.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosCache,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-218288"></a>

## IChaosCachingPlugin::StartupModule

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCachingPlugin.h, строка 18 · prototype

```
void IChaosCachingPlugin::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-218289"></a>

## IChaosCachingPlugin::ShutdownModule

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCachingPlugin.h, строка 19 · prototype

```
void IChaosCachingPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218015)

<a id="sym-218290"></a>

## IChaosCachingPlugin::Get

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCachingPlugin.h, строка 27 · function

```
IChaosCachingPlugin & IChaosCachingPlugin::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked<IChaosCachingPlugin>("ChaosCaching")
```

<a id="sym-218291"></a>

## IChaosCachingPlugin::IsAvailable

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/ChaosCachingPlugin.h, строка 37 · function

```
bool IChaosCachingPlugin::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded("ChaosCaching")
```

<a id="sym-218292"></a>

## FChaosCacheObjectSpawner::FChaosCacheObjectSpawner

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 12 · prototype

```
FChaosCacheObjectSpawner::FChaosCacheObjectSpawner()
```

[Разбор связанной реализации](symbols-0219.md#sym-218016)

<a id="sym-218293"></a>

## FChaosCacheObjectSpawner::CreateObjectSpawner

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 16 · prototype

```
TSharedRef<IMovieSceneObjectSpawner> FChaosCacheObjectSpawner::CreateObjectSpawner()
```

[Разбор связанной реализации](symbols-0219.md#sym-218017)

Комментарий исходника

```
Static method to create the object spawner
```

<a id="sym-218294"></a>

## FChaosCacheObjectSpawner::GetSupportedTemplateType

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 20 · prototype

```
UClass * FChaosCacheObjectSpawner::GetSupportedTemplateType() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218018)

Комментарий исходника

```
IMovieSceneObjectSpawner interface
```

<a id="sym-218295"></a>

## FChaosCacheObjectSpawner::SpawnObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 23 · prototype

```
UObject * FChaosCacheObjectSpawner::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0219.md#sym-218019)

<a id="sym-218296"></a>

## FChaosCacheObjectSpawner::DestroySpawnedObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 26 · prototype

```
void FChaosCacheObjectSpawner::DestroySpawnedObject(UObject & Object)
```

[Разбор связанной реализации](symbols-0219.md#sym-218020)

<a id="sym-218297"></a>

## FChaosCacheObjectSpawner::IsEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 27 · function

```
bool FChaosCacheObjectSpawner::IsEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-218298"></a>

## FChaosCacheObjectSpawner::GetSpawnerPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/ChaosCacheObjectSpawner.h, строка 28 · function

```
int32 FChaosCacheObjectSpawner::GetSpawnerPriority() const
```

AST · строки 28–28

```
28 Возвращает 1
```

<a id="sym-218299"></a>

## FMovieSceneChaosCacheParams::FMovieSceneChaosCacheParams

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheSection.h, строка 13 · prototype

```
FMovieSceneChaosCacheParams::FMovieSceneChaosCacheParams()
```

[Разбор связанной реализации](symbols-0219.md#sym-218021)

<a id="sym-218300"></a>

## FMovieSceneChaosCacheParams::~FMovieSceneChaosCacheParams

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheSection.h, строка 14 · prototype

```
FMovieSceneChaosCacheParams::~FMovieSceneChaosCacheParams()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218301"></a>

## FMovieSceneChaosCacheParams::GetSequenceLength

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheSection.h, строка 17 · prototype

```
float FMovieSceneChaosCacheParams::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218022)

Комментарий исходника

```
Gets the animation sequence length, not modified by play rate
```

<a id="sym-218302"></a>

## UMovieSceneChaosCacheTrack::AddNewAnimation

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 22 · prototype

```
UMovieSceneSection * UMovieSceneChaosCacheTrack::AddNewAnimation(FFrameNumber KeyTime,class AChaosCacheManager * ChaosCache)
```

[Разбор связанной реализации](symbols-0219.md#sym-218040)

Комментарий исходника

```
Adds a new animation to this track
```

<a id="sym-218303"></a>

## UMovieSceneChaosCacheTrack::GetAnimSectionsAtTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 25 · prototype

```
TArray<UMovieSceneSection * > UMovieSceneChaosCacheTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0219.md#sym-218041)

Комментарий исходника

```
Gets the animation sections at a certain time
```

<a id="sym-218304"></a>

## UMovieSceneChaosCacheTrack::RemoveAllAnimationData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 30 · prototype

```
void UMovieSceneChaosCacheTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0219.md#sym-218046)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-218305"></a>

## UMovieSceneChaosCacheTrack::HasSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 31 · prototype

```
bool UMovieSceneChaosCacheTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218047)

<a id="sym-218306"></a>

## UMovieSceneChaosCacheTrack::AddSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 32 · prototype

```
void UMovieSceneChaosCacheTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0219.md#sym-218048)

<a id="sym-218307"></a>

## UMovieSceneChaosCacheTrack::RemoveSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 33 · prototype

```
void UMovieSceneChaosCacheTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0219.md#sym-218049)

<a id="sym-218308"></a>

## UMovieSceneChaosCacheTrack::RemoveSectionAt

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 34 · prototype

```
void UMovieSceneChaosCacheTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0219.md#sym-218050)

<a id="sym-218309"></a>

## UMovieSceneChaosCacheTrack::IsEmpty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 35 · prototype

```
bool UMovieSceneChaosCacheTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218051)

<a id="sym-218310"></a>

## UMovieSceneChaosCacheTrack::GetAllSections

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 36 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneChaosCacheTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218043)

<a id="sym-218311"></a>

## UMovieSceneChaosCacheTrack::SupportsType

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 37 · prototype

```
bool UMovieSceneChaosCacheTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218044)

<a id="sym-218312"></a>

## UMovieSceneChaosCacheTrack::CreateNewSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 38 · prototype

```
UMovieSceneSection * UMovieSceneChaosCacheTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0219.md#sym-218045)

<a id="sym-218313"></a>

## UMovieSceneChaosCacheTrack::CreateTemplateForSection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 41 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneChaosCacheTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218042)

Комментарий исходника

```
~IMovieSceneTrackTemplateProducer interface
```

<a id="sym-218314"></a>

## UMovieSceneChaosCacheTrack::GetDefaultDisplayName

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneChaosCacheTrack.h, строка 44 · prototype

```
FText UMovieSceneChaosCacheTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218052)

<a id="sym-218315"></a>

## UMovieSceneSpawnableChaosCacheBinding::SupportsBindingCreationFromObject

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.h, строка 23 · prototype

```
bool UMovieSceneSpawnableChaosCacheBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218054)

Комментарий исходника

```
MovieSceneCustomBinding overrides
```

<a id="sym-218316"></a>

## UMovieSceneSpawnableChaosCacheBinding::GetBindingTypePrettyName

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.h, строка 26 · prototype

```
FText UMovieSceneSpawnableChaosCacheBinding::GetBindingTypePrettyName() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218055)

<a id="sym-218317"></a>

## UMovieSceneSpawnableChaosCacheBinding::SpawnObjectInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.h, строка 30 · prototype

```
UObject * UMovieSceneSpawnableChaosCacheBinding::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0219.md#sym-218053)

Комментарий исходника

```
Overridden to handle Chaos Cache -specific spawning
```

<a id="sym-218318"></a>

## UMovieSceneSpawnableChaosCacheBinding::GetCustomBindingPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Public/Chaos/Sequencer/MovieSceneSpawnableChaosCacheBinding.h, строка 35 · function

```
int32 UMovieSceneSpawnableChaosCacheBinding::GetCustomBindingPriority() const
```

AST · строки 35–35

```
35 Возвращает BaseCustomPriority
```

<a id="sym-218319"></a>

## UActorFactoryCacheManager::UActorFactoryCacheManager

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ActorFactoryCacheManager.cpp, строка 15 · function

```
UActorFactoryCacheManager::UActorFactoryCacheManager()
```

AST · строки 15–20

```
17 Записывает в DisplayName значение LOCTEXT("DisplayName", "Chaos Cache Manager")
18 Записывает в NewActorClass значение AChaosCachePlayer::StaticClass()
19 Записывает в bUseSurfaceOrientation значение false
```

<a id="sym-218320"></a>

## UActorFactoryCacheManager::CanCreateActorFrom

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ActorFactoryCacheManager.cpp, строка 22 · function

```
bool UActorFactoryCacheManager::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 22–31

```
24 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UChaosCacheCollection::StaticClass()))
26   Записывает в OutErrorMsg значение LOCTEXT("NoCollection", "A valid cache collection must be specified.")
27   Возвращает false
30 Возвращает true
```

<a id="sym-218321"></a>

## UActorFactoryCacheManager::PostSpawnActor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ActorFactoryCacheManager.cpp, строка 33 · function

```
void UActorFactoryCacheManager::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 33–90

```
35 Объявляет — AChaosCachePlayer* Manager = Cast<AChaosCachePlayer>(NewActor);
36 Объявляет — UChaosCacheCollection* Collection = Cast<UChaosCacheCollection>(Asset);
39 Если (Manager && Collection)
41   Записывает в Manager->CacheCollection значение Collection
43   Если (!Manager->bIsEditorPreviewActor)
45     Если (UWorld* World = Manager->GetWorld())
48       Вызывает Manager->ClearObservedComponents()
50       Перебор — for (UChaosCache* Cache : Collection->GetCaches())
52         Если (!Cache)
54           Переходит к следующей итерации — continue;
57         Объявляет — const FCacheSpawnableTemplate& Template = Cache->GetSpawnableTemplate();
58         Если (Template.DuplicatedTemplate)
60           Вызывает check(Template.DuplicatedTemplate->GetClass()->IsChildOf(UPrimitiveComponent::StaticClass()))
62           Объявляет — FObjectDuplicationParameters Parameters(Template.DuplicatedTemplate, Manager);
63           Обновляет Parameters.FlagMask операцией &= с ~RF_Transient
64           Обновляет Parameters.FlagMask операцией &= с ~RF_DefaultSubObject
65           Обновляет Parameters.FlagMask операцией &= с ~RF_Transactional
67           Объявляет — UPrimitiveComponent* NewComponent = CastChecked<UPrimitiveComponent>(StaticDuplicateObjectEx(Parameters));
68           Вызывает NewComponent->SetupAttachment(Manager->GetRootComponent())
69           Вызывает NewComponent->SetRelativeTransform(Template.ComponentTransform)
70           Вызывает Manager->AddInstanceComponent(NewComponent)
71           Вызывает NewComponent->RegisterComponent()
73           Если (UGeometryCollectionComponent* GCComp = Cast<UGeometryCollectionComponent>(NewComponent))
75             Записывает в GCComp->ObjectType значение EObjectStateTypeEnum::Chaos_Object_Kinematic
78           Записывает в NewComponent->BodyInstance.bSimulatePhysics значение false
80           Объявляет — FObservedComponent& Observed = Manager->AddNewObservedComponent(NewComponent);
81           Записывает в Observed.CacheName значение Cache->GetFName()
87   Записывает в Manager->CacheMode значение ECacheMode::Play
88   Вызывает Manager->OnStartFrameChanged(0.0)
```

<a id="sym-218322"></a>

## UActorFactoryCacheManager::GetAssetFromActorInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ActorFactoryCacheManager.cpp, строка 92 · function

```
UObject * UActorFactoryCacheManager::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 92–100

```
94 Если (AChaosCacheManager* Manager = Cast<AChaosCacheManager>(ActorInstance))
96   Возвращает Manager->CacheCollection
99 Возвращает nullptr
```

<a id="sym-218323"></a>

## UAssetDefinition_ChaosCacheCollection::GetAssetDisplayName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/AssetDefinition_ChaosCacheCollection.h, строка 14 · function

```
FText UAssetDefinition_ChaosCacheCollection::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_ChaosCacheCollection", "Chaos Cache Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ChaosCacheCollection", "Chaos Cache Collection")
```

<a id="sym-218324"></a>

## UAssetDefinition_ChaosCacheCollection::GetAssetColor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/AssetDefinition_ChaosCacheCollection.h, строка 19 · function

```
FLinearColor UAssetDefinition_ChaosCacheCollection::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 127, 40. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(255, 127, 40)
```

<a id="sym-218325"></a>

## UAssetDefinition_ChaosCacheCollection::GetAssetClass

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/AssetDefinition_ChaosCacheCollection.h, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ChaosCacheCollection::GetAssetClass() const
```

Возвращает результат UChaosCacheCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UChaosCacheCollection::StaticClass()
```

<a id="sym-218326"></a>

## UAssetDefinition_ChaosCacheCollection::GetAssetDescription

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/AssetDefinition_ChaosCacheCollection.h, строка 29 · function

```
FText UAssetDefinition_ChaosCacheCollection::GetAssetDescription(const FAssetData & AssetData) const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_ChaosCacheCollectionDescription", "A collection of physically active component caches that can be used to record and replay Chaos simulation recordings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ChaosCacheCollectionDescription", "A collection of physically active component caches that can be used to record and replay Chaos simulation recordings.")
```

<a id="sym-218327"></a>

## UAssetDefinition_ChaosCacheCollection::GetAssetCategories

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/AssetDefinition_ChaosCacheCollection.h, строка 34 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ChaosCacheCollection::GetAssetCategories() const
```

AST · строки 34–41

```
36 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, NSLOCTEXT("AssetDefinition", "AssetDefinition_ChaosCacheCollectionSubMenu", "Chaos"), ECategoryMenuType::Section) };
40 Возвращает Categories
```

<a id="sym-218328"></a>

## FCacheCollectionDetails::MakeInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FCacheCollectionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCacheCollectionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FCacheCollectionDetails)
```

<a id="sym-218329"></a>

## FCacheCollectionDetails::CustomizeDetails

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 18 · function

```
void FCacheCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–50

```
20 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
21 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
23 Вызывает NameEditBoxes.Empty()
26 Если (Objects.Num() != 1)
28   Завершает вызов без значения
31 Записывает в Item значение Objects[0]
33 Если (UChaosCacheCollection* Collection = GetSelectedCollection())
35   Если (Collection->Caches.Num())
37     Цикл — for (int i=0;i<Collection->Caches.Num();i++)
39       Вызывает NameEditBoxes.Add(i, TSharedPtr<SEditableTextBox>())
42     Объявляет — TSharedRef<IPropertyHandle> CachesProp = DetailBuilder.GetProperty("Caches");
43     Объявляет — IDetailCategoryBuilder& CacheCategory = DetailBuilder.EditCategory(CachesProp->GetDefaultCategoryName());
45     Объявляет — TSharedRef<FDetailArrayBuilder> CacheArrayBuilder = MakeShareable(new FDetailArrayBuilder(CachesProp, true, false, true));
46     Вызывает CacheArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FCacheCollectionDetails::GenerateCacheArrayElementWidget, &DetailBuilder))
47     Вызывает CacheCategory.AddCustomBuilder(CacheArrayBuilder)
```

<a id="sym-218330"></a>

## FCacheCollectionDetails::GetCacheCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 52 · function

```
const UChaosCache * FCacheCollectionDetails::GetCacheCollection(int32 Index) const
```

AST · строки 52–62

```
54 Если (const UChaosCacheCollection* Collection = GetSelectedCollection())
56   Если (0 <= Index && Index < Collection->Caches.Num())
58     Возвращает Collection->Caches[Index]
61 Возвращает nullptr
```

<a id="sym-218331"></a>

## FCacheCollectionDetails::GetSelectedCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 65 · function

```
UChaosCacheCollection * FCacheCollectionDetails::GetSelectedCollection()
```

AST · строки 65–76

```
67 Если (UObject* ItemObj = Item.Get())
69   Если (UChaosCacheCollection* Collection = Cast<UChaosCacheCollection>(ItemObj))
71     Возвращает Collection
75 Возвращает nullptr
```

<a id="sym-218332"></a>

## FCacheCollectionDetails::GetSelectedCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 78 · function

```
const UChaosCacheCollection * FCacheCollectionDetails::GetSelectedCollection() const
```

AST · строки 78–89

```
80 Если (const UObject* ItemObj = Item.Get())
82   Если (const UChaosCacheCollection* Collection = Cast<UChaosCacheCollection>(ItemObj))
84     Возвращает Collection
88 Возвращает nullptr
```

<a id="sym-218333"></a>

## FCacheCollectionDetails::GetCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 91 · function

```
FText FCacheCollectionDetails::GetCacheName(int32 InCacheIndex) const
```

AST · строки 91–102

```
93 Если (const UChaosCacheCollection* Collection = GetSelectedCollection())
95   Если (Collection->Caches.IsValidIndex(InCacheIndex) && Collection->Caches[InCacheIndex])
97     Возвращает FText::FromString(Collection->Caches[InCacheIndex]->GetName())
101 Возвращает LOCTEXT("InvalidObject", "Invalid")
```

<a id="sym-218334"></a>

## FCacheCollectionDetails::OnDeleteCache

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 104 · function

```
void FCacheCollectionDetails::OnDeleteCache(int32 InArrayIndex,IDetailLayoutBuilder * InLayoutBuilder)
```

AST · строки 104–114

```
106 Если (UChaosCacheCollection* Collection = GetSelectedCollection())
108   Если (Collection->Caches.IsValidIndex(InArrayIndex) )
110     Вызывает Collection->Caches.RemoveAt(InArrayIndex)
111     Вызывает InLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-218335"></a>

## IsValidName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 116 · function

```
bool IsValidName(UChaosCacheCollection * Collection,FName InName)
```

AST · строки 116–124

```
118 Если (Collection)
120   Объявляет — UObject* Existing = StaticFindObject(UChaosCache::StaticClass(), Collection, *InName.ToString());
121   Возвращает !Existing
123 Возвращает false
```

<a id="sym-218336"></a>

## FCacheCollectionDetails::OnChangeCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 126 · function

```
void FCacheCollectionDetails::OnChangeCacheName(const FText & InNewName,int32 InIndex)
```

AST · строки 126–147

```
128 Объявляет — UChaosCacheCollection* Collection = GetSelectedCollection();
130 Если (!Collection)
132   Завершает вызов без значения
136 Если (TSharedPtr<SEditableTextBox> TextBox = NameEditBoxes[InIndex])
138   Если (!IsValidName(Collection, FName(InNewName.ToString())))
140     Вызывает TextBox->SetError(LOCTEXT("InvalidNameError", "Invalid Cache Name"))
142   Иначе
144     Вызывает TextBox->SetError(TEXT(""))
```

<a id="sym-218337"></a>

## FCacheCollectionDetails::OnCommitCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 149 · function

```
void FCacheCollectionDetails::OnCommitCacheName(const FText & InNewName,ETextCommit::Type InTextCommit,int32 InIndex)
```

AST · строки 149–169

```
151 Если (InTextCommit != ETextCommit::OnEnter)
154   Завершает вызов без значения
157 Если (UChaosCacheCollection* Collection = GetSelectedCollection())
159   Объявляет — FName NewName(*InNewName.ToString());
160   Если (IsValidName(Collection, NewName))
162     Объявляет — UChaosCache* CurrCache = Collection->Caches[InIndex];
163     Если (CurrCache)
165       Вызывает CurrCache->Rename(*NewName.ToString())
```

<a id="sym-218338"></a>

## FCacheCollectionDetails::GenerateCacheArrayElementWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionCustomization.cpp, строка 171 · function

```
void FCacheCollectionDetails::GenerateCacheArrayElementWidget(TSharedRef<IPropertyHandle> InPropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 171–213

```
173 Объявляет — IDetailPropertyRow& PropRow = ChildrenBuilder.AddProperty(InPropertyHandle);
174 Вызывает PropRow.ShowPropertyButtons(false)
175 Вызывает PropRow.OverrideResetToDefault(FResetToDefaultOverride::Hide())
177 Объявляет — FDetailWidgetRow& WidgetRow = PropRow.CustomWidget(true);
179 Операция — WidgetRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
184 Объявляет — TSharedPtr<SEditableTextBox> TextBox = SNew(SEditableTextBox);
185 Если (NameEditBoxes.Contains(ArrayIndex))
187   Записывает в TextBox значение NameEditBoxes[ArrayIndex]
190 Операция — WidgetRow.ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoWidth() [ SAssignNew(TextBox, SEditableTextBox) .Text(this, &FCacheCollectionDetails::GetCacheName, ArrayIndex) .OnTextChanged(this, &FCacheCollectionDetails::OnChangeCacheName, ArrayIndex) .OnTextCommitted(this, &FCacheCollectionDetails::OnCommitCacheName, ArrayIndex) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5,0,0,0) .AutoWidth() [ PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FCacheCollectionDetails::OnDeleteCache, ArrayIndex, DetailLayout)) ] ]
```

<a id="sym-218339"></a>

## UCacheCollectionFactory::UCacheCollectionFactory

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionFactory.cpp, строка 9 · function

```
UCacheCollectionFactory::UCacheCollectionFactory()
```

AST · строки 9–12

```
11 Записывает в SupportedClass значение UChaosCacheCollection::StaticClass()
```

<a id="sym-218340"></a>

## UCacheCollectionFactory::CanCreateNew

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionFactory.cpp, строка 14 · function

```
bool UCacheCollectionFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-218341"></a>

## UCacheCollectionFactory::FactoryCanImport

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionFactory.cpp, строка 19 · function

```
bool UCacheCollectionFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-218342"></a>

## UCacheCollectionFactory::FactoryCreateNew

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionFactory.cpp, строка 24 · function

```
UObject * UCacheCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–28

```
27 Возвращает NewObject<UChaosCacheCollection>(InParent, InClass, InName, Flags)
```

<a id="sym-218343"></a>

## UCacheCollectionFactory::ShouldShowInNewMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionFactory.cpp, строка 30 · function

```
bool UCacheCollectionFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-218344"></a>

## UCacheCollectionFactory::ConfigureProperties

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheCollectionFactory.cpp, строка 35 · function

```
bool UCacheCollectionFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-218345"></a>

## FCachingEditorCommands::RegisterCommands

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheEditorCommands.cpp, строка 7 · function

```
void FCachingEditorCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(CreateCacheManager, "Create Cache Manager", "Adds a cache manager to observe compatible components in the selection set.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-218346"></a>

## OnClickResetTransforms

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 14 · function

```
FReply OnClickResetTransforms(TArray<AChaosCacheManager * > Managers)
```

AST · строки 14–25

```
16 Перебор — for(AChaosCacheManager* Manager : Managers)
18   Если (Manager)
20     Вызывает Manager->ResetAllComponentTransforms()
24 Возвращает FReply::Handled()
```

<a id="sym-218347"></a>

## FCacheManagerDetails::MakeInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FCacheManagerDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCacheManagerDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeShareable(new FCacheManagerDetails)
```

<a id="sym-218348"></a>

## FCacheManagerDetails::CustomizeDetails

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 32 · function

```
void FCacheManagerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 32–97

```
34 Объявляет — TArray<TWeakObjectPtr<UObject>> Selected = DetailBuilder.GetSelectedObjects();
35 Объявляет — TArray<AChaosCacheManager*> CacheManagersInSelection;
37 Объявляет — bool bCanRecord = true;
39 Перебор — for(TWeakObjectPtr<UObject> Ptr : Selected)
41   Если (AChaosCacheManager* Manager = Cast<AChaosCacheManager>(Ptr.Get()))
43     Вызывает CacheManagersInSelection.Add(Manager)
44     Обновляет bCanRecord операцией &= с Manager->CanRecord()
48 Если (CacheManagersInSelection.Num() == 0)
50   Завершает вызов без значения
53 Вызывает SetCacheModeOptions(bCanRecord)
56 Записывает в CacheModeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AChaosCacheManager, CacheMode), AChaosCacheManager::StaticClass())
57 Вызывает check(CacheModeHandle->IsValidHandle())
59 Операция — DetailBuilder.EditDefaultProperty(CacheModeHandle)->CustomWidget() .NameContent() [ CacheModeHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SComboBox<TSharedPtr<FText>>) .OptionsSource(&CacheModeComboList) .OnGenerateWidget(this, &FCacheManagerDetails::GenerateCacheModeWidget) .OnSelectionChanged(this, &FCacheManagerDetails::OnCacheModeChanged) .InitiallySelectedItem(GetCurrentCacheMode()) [ SNew(STextBlock) .Text(this, &FCacheManagerDetails::GetCacheModeComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(this, &FCacheManagerDetails::GetCacheModeTextColor) .ToolTipText(this, &FCacheManagerDetails::GetCacheModeComboBoxContent) ] ]
82 Объявляет — IDetailCategoryBuilder& CachingCategory = DetailBuilder.EditCategory("Caching");
83 Объявляет — FDetailWidgetRow& ResetPositionsRow = CachingCategory.AddCustomRow(FText::GetEmpty());
85 Операция — ResetPositionsRow.ValueContent() .MinDesiredWidth(300.0f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Static(&OnClickResetTransforms, CacheManagersInSelection) [ SNew(STextBlock) .Text(LOCTEXT("ResetPositions", "Reset All Component Transforms")) ] ]
```

<a id="sym-218349"></a>

## FCacheManagerDetails::SetCacheModeOptions

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 99 · function

```
void FCacheManagerDetails::SetCacheModeOptions(bool bRecord)
```

AST · строки 99–115

```
101 Вызывает CacheModeComboList.Empty(3)
102 Вызывает CacheModeColor.Empty(3)
104 Вызывает CacheModeComboList.Add(MakeShareable(new FText(LOCTEXT("StaticPose","Static Pose"))))
105 Вызывает CacheModeColor.Add(FSlateColor::UseForeground())
107 Вызывает CacheModeComboList.Add(MakeShareable(new FText(LOCTEXT("Play","Play"))))
108 Вызывает CacheModeColor.Add(FSlateColor::UseForeground())
110 Если (bRecord)
112   Вызывает CacheModeComboList.Add(MakeShareable(new FText(LOCTEXT("Record", "RECORD"))))
113   Вызывает CacheModeColor.Add(FLinearColor::Red)
```

<a id="sym-218350"></a>

## FCacheManagerDetails::GenerateCacheArrayElementWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 117 · function

```
void FCacheManagerDetails::GenerateCacheArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-218351"></a>

## FCacheManagerDetails::GenerateCacheModeWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 121 · function

```
TSharedRef<SWidget> FCacheManagerDetails::GenerateCacheModeWidget(TSharedPtr<FText> InItem)
```

AST · строки 121–134

```
123 Объявляет — FSlateColor ItemColor = FSlateColor::UseForeground();
124 Если (InItem->EqualTo(LOCTEXT("Record","RECORD"), ETextComparisonLevel::Default))
126   Записывает в ItemColor значение FLinearColor::Red
129 Возвращает SNew(STextBlock) .Text(*InItem) .ColorAndOpacity(ItemColor) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-218352"></a>

## FCacheManagerDetails::OnCacheModeChanged

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 136 · function

```
void FCacheManagerDetails::OnCacheModeChanged(TSharedPtr<FText> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 136–150

```
138 Объявляет — FText const NewCacheModeName = *NewSelection.Get();
139 Цикл — for (int32 Idx = 0; Idx < CacheModeComboList.Num(); ++Idx)
141   Если (NewCacheModeName.EqualTo(*CacheModeComboList[Idx].Get(), ETextComparisonLevel::Default))
143     Вызывает CacheModeHandle->SetValue(static_cast<uint8>(Idx))
144     Завершает вызов без значения
149 Вызывает check(false)
```

<a id="sym-218353"></a>

## FCacheManagerDetails::GetCacheModeComboBoxContent

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 152 · function

```
FText FCacheManagerDetails::GetCacheModeComboBoxContent() const
```

AST · строки 152–155

```
154 Возвращает *CacheModeComboList[GetClampedCacheModeIndex()].Get()
```

<a id="sym-218354"></a>

## FCacheManagerDetails::GetCurrentCacheMode

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 157 · function

```
TSharedPtr<FText> FCacheManagerDetails::GetCurrentCacheMode() const
```

AST · строки 157–160

```
159 Возвращает CacheModeComboList[GetClampedCacheModeIndex()]
```

<a id="sym-218355"></a>

## FCacheManagerDetails::GetCacheModeTextColor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 162 · function

```
FSlateColor FCacheManagerDetails::GetCacheModeTextColor() const
```

AST · строки 162–165

```
164 Возвращает CacheModeColor[GetClampedCacheModeIndex()]
```

<a id="sym-218356"></a>

## FCacheManagerDetails::GetClampedCacheModeIndex

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 167 · function

```
int32 FCacheManagerDetails::GetClampedCacheModeIndex() const
```

AST · строки 167–175

```
171 Объявляет — uint8 CacheMode;
172 Вызывает CacheModeHandle->GetValue(CacheMode)
174 Возвращает FMath::Min(static_cast<int32>(CacheMode), CacheModeComboList.Num() - 1)
```

<a id="sym-218357"></a>

## FObservedComponentDetails::MakeInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 178 · function

```
TSharedRef<IPropertyTypeCustomization> FObservedComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FObservedComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает MakeShareable(new FObservedComponentDetails)
```

<a id="sym-218358"></a>

## FObservedComponentDetails::CustomizeHeader

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 183 · function

```
void FObservedComponentDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 183–196

```
185 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ PropertyHandle->CreatePropertyValueWidget(/*bDisplayDefaultPropertyButtons =*/false) ]
```

<a id="sym-218359"></a>

## OnClickResetSingleTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 198 · function

```
FReply OnClickResetSingleTransform(AChaosCacheManager * InManager,int32 InIndex)
```

AST · строки 198–206

```
200 Если (InManager)
202   Вызывает InManager->ResetSingleTransform(InIndex)
205 Возвращает FReply::Handled()
```

<a id="sym-218360"></a>

## OnClickSelectComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 208 · function

```
FReply OnClickSelectComponent(AChaosCacheManager * InManager,int32 InIndex)
```

AST · строки 208–216

```
210 Если (InManager)
212   Вызывает InManager->SelectComponent(InIndex)
215 Возвращает FReply::Handled()
```

<a id="sym-218361"></a>

## FObservedComponentDetails::CustomizeChildren

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/CacheManagerCustomization.cpp, строка 218 · function

```
void FObservedComponentDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 218–266

```
220 Объявляет — uint32 NumChildren = 0;
221 Вызывает PropertyHandle->GetNumChildren(NumChildren)
223 Цикл — for(uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
225   Вызывает ChildBuilder.AddProperty(PropertyHandle->GetChildHandle(ChildNum).ToSharedRef())
228 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = ChildBuilder.GetParentCategory().GetParentLayout().GetSelectedObjects();
229 Если (SelectedObjects.Num() == 1)
231   Если (AChaosCacheManager* SelectedManager = Cast<AChaosCacheManager>(SelectedObjects[0].Get()))
233     Объявляет — const int32 ArrayIndex = PropertyHandle->GetIndexInArray();
235     Операция — ChildBuilder.AddCustomRow(FText::GetEmpty()) .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 3.0f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Static(&OnClickResetSingleTransform, SelectedManager, ArrayIndex) [ SNew(STextBlock) .Text(LOCTEXT("ItemResetTransform", "Reset Transform")) ] ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 3.0f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Static(&OnClickSelectComponent, SelectedManager, ArrayIndex) [ SNew(STextBlock) .Text(LOCTEXT("ItemSelect", "Select Component")) ] ] ]
```

<a id="sym-218362"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 30 · function

```
IMPLEMENT_MODULE(IChaosCachingEditorPlugin,ChaosCachingEditor)
```

Границы Ctags · строки 30–41

```
36 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddChaosCacheSource","Add Chaos Cache Source"));
38 Вызывает Sources->Modify()
40 Объявляет — UTakeRecorderChaosCacheSource* NewSource = Sources->AddSource<UTakeRecorderChaosCacheSource>();
```

<a id="sym-218363"></a>

## AddChaosCacheSources

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 43 · function

```
void AddChaosCacheSources(UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRecord)
```

AST · строки 43–66

```
47 Если (ActorsToRecord.Num() > 0)
49   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("AddSources", "Add Recording {0}|plural(one=Source, other=Sources)"), ActorsToRecord.Num()));
51   Вызывает TakeRecorderSources->Modify()
53   Перебор — for (AActor* Actor : ActorsToRecord)
55     Если (Actor->IsA<AChaosCacheManager>())
57       Объявляет — UTakeRecorderChaosCacheSource* NewSource = TakeRecorderSources->AddSource<UTakeRecorderChaosCacheSource>();
58       Записывает в NewSource->ChaosCacheManager значение Cast<AChaosCacheManager>(Actor)
61       Объявляет — FPropertyChangedEvent PropertyChangedEvent(UTakeRecorderChaosCacheSource::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UTakeRecorderChaosCacheSource, ChaosCacheManager)), EPropertyChangeType::ValueSet);
62       Вызывает NewSource->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-218364"></a>

## PopulateChaosCacheSubMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 68 · function

```
void PopulateChaosCacheSubMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

AST · строки 68–151

```
70 Объявляет — TSet<const AActor*> CacheActors;
72 Перебор — for (UTakeRecorderSource* Source : Sources->GetSources())
74   Объявляет — const UTakeRecorderChaosCacheSource* ChaosCache = Cast<UTakeRecorderChaosCacheSource>(Source);
75   Если (ChaosCache && ChaosCache->ChaosCacheManager.IsValid())
77     Вызывает CacheActors.Add(ChaosCache->ChaosCacheManager.Get())
81 Объявляет — auto OutlinerFilterPredicate = [InExistingActors = MoveTemp(CacheActors)](const AActor* InActor) { return !InExistingActors.Contains(InActor) && InActor->IsA<AChaosCacheManager>(); };
87 Объявляет — TArray<AActor*> SelectedActors;
88 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
89 Вызывает SelectedActors.RemoveAll([&](const AActor* In){ return !OutlinerFilterPredicate(In); })
91 Объявляет — FText SelectedLabel;
92 Если (SelectedActors.Num() == 1)
94   Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddSpecificActor", "Add '{0}'"), FText::FromString(SelectedActors[0]->GetActorLabel()))
96 Иначе
96   Если (SelectedActors.Num() > 1)
98     Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddCurrentActorSelection", "Add Current Selection ({0} actors)"), FText::AsNumber(SelectedActors.Num()))
101 Если (!SelectedLabel.IsEmpty())
103   Вызывает MenuBuilder.AddMenuEntry( SelectedLabel, FText(), FSlateIcon(), FExecuteAction::CreateLambda([Sources, SelectedActors]{ AddChaosCacheSources(Sources, SelectedActors); }) )
113 Вызывает MenuBuilder.BeginSection("ChooseActorSection", LOCTEXT("ChooseActor", "Choose Actor:"))
116 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
119 Записывает в InitOptions.bShowHeaderRow значение false
120 Записывает в InitOptions.bShowSearchBox значение true
121 Записывает в InitOptions.bShowCreateNewFolder значение false
122 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
125 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
128 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(OutlinerFilterPredicate))
132 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
133 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([Sources](AActor* Actor){ // Create a new binding for this actor FSlateApplication::Get().DismissAllMenus(); AddChaosCacheSources(Sources, MakeArrayView(&Actor, 1)); }) ) ];
148 Вызывает MenuBuilder.AddWidget(MiniSceneOutliner, FText::GetEmpty(), true)
150 Вызывает MenuBuilder.EndSection()
```

<a id="sym-218365"></a>

## PopulateChaosCacheSubMenu::__anon769cb8570102

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 82 · function

```
PopulateChaosCacheSubMenu::__anon769cb8570102(const AActor* InActor)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [InExistingActors = MoveTemp(CacheActors)]
83 Возвращает !InExistingActors.Contains(InActor) && InActor->IsA<AChaosCacheManager>()
```

<a id="sym-218366"></a>

## PopulateChaosCacheSubMenu::__anon769cb8570202

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 89 · function

```
PopulateChaosCacheSubMenu::__anon769cb8570202(const AActor* In)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [&]
89 Возвращает !OutlinerFilterPredicate(In)
```

<a id="sym-218367"></a>

## PopulateChaosCacheSubMenu::__anon769cb8570302

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 107 · function

```
PopulateChaosCacheSubMenu::__anon769cb8570302
```

Лямбда AST · строки 107–109

```
107 Захват лямбды — [Sources, SelectedActors]
108 Вызывает AddChaosCacheSources(Sources, SelectedActors)
```

<a id="sym-218368"></a>

## PopulateChaosCacheSubMenu::__anon769cb8570402

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 140 · function

```
PopulateChaosCacheSubMenu::__anon769cb8570402(AActor* Actor)
```

Лямбда AST · строки 140–144

```
140 Захват лямбды — [Sources]
142 Вызывает FSlateApplication::Get().DismissAllMenus()
143 Вызывает AddChaosCacheSources(Sources, MakeArrayView(&Actor, 1))
```

<a id="sym-218369"></a>

## PopulateSourcesMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 153 · function

```
void PopulateSourcesMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

AST · строки 153–165

```
155 Объявляет — FName ExtensionName = "ChaosCacheSourceSubMenu";
157 Вызывает MenuBuilder.AddSubMenu( NSLOCTEXT("TakeRecorderSources", "ChaosCacheList_Label", "From ChaosCache"), NSLOCTEXT("TakeRecorderSources", "ChaosCacheList_Tip", "Add a new recording source from a Chaos Cache Subject"), FNewMenuDelegate::CreateStatic(PopulateChaosCacheSubMenu, Sources), FUIAction(), ExtensionName, EUserInterfaceActionType::Button )
```

<a id="sym-218370"></a>

## ExtendSourcesMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 167 · function

```
void ExtendSourcesMenu(TSharedRef<FExtender> Extender,UTakeRecorderSources * Sources)
```

AST · строки 167–170

```
169 Вызывает Extender->AddMenuExtension("Sources", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateStatic(PopulateSourcesMenu, Sources))
```

<a id="sym-218371"></a>

## IChaosCachingEditorPlugin::StartupModule

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 174 · function

```
void IChaosCachingEditorPlugin::StartupModule()
```

AST · строки 174–197

```
176 Вызывает FCachingEditorCommands::Register()
179 Объявляет — FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors LevelEditorMenuExtenderDelegate = FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu);
180 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
181 Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
182 Вызывает MenuExtenders.Add(LevelEditorMenuExtenderDelegate)
183 Записывает в StartupHandle значение MenuExtenders.Last().GetHandle()
185 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
186 Вызывает PropertyModule.RegisterCustomClassLayout("ChaosCacheCollection", FOnGetDetailCustomizationInstance::CreateStatic(&FCacheCollectionDetails::MakeInstance))
187 Вызывает PropertyModule.RegisterCustomClassLayout("ChaosCacheManager", FOnGetDetailCustomizationInstance::CreateStatic(&FCacheManagerDetails::MakeInstance))
188 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ObservedComponent", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FObservedComponentDetails::MakeInstance))
190 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
191 Записывает в TrackEditorBindingHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FChaosCacheTrackEditor::CreateTrackEditor))
193 Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::Get().LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
194 Записывает в SourcesMenuExtension значение TakeRecorderModule.RegisterSourcesMenuExtension(FOnExtendSourcesMenu::CreateStatic(ExtendSourcesMenu))
196 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneChaosCacheTrackRecorder)
```

<a id="sym-218372"></a>

## IChaosCachingEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 199 · function

```
void IChaosCachingEditorPlugin::ShutdownModule()
```

AST · строки 199–233

```
201 Если (UObjectInitialized())
203   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
204   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ObservedComponent")
205   Вызывает PropertyModule.UnregisterCustomClassLayout("ChaosCacheManager")
206   Вызывает PropertyModule.UnregisterCustomClassLayout("ChaosCacheCollection")
209   Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
211     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
212     Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll([&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == StartupHandle; })
217   Вызывает FCachingEditorCommands::Unregister()
219   Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
220   Если (SequencerModulePtr)
222     Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorBindingHandle)
225   Объявляет — ITakeRecorderModule* TakeRecorderModule = FModuleManager::Get().GetModulePtr<ITakeRecorderModule>("TakeRecorder");
226   Если (TakeRecorderModule)
228     Вызывает TakeRecorderModule->UnregisterSourcesMenuExtension(SourcesMenuExtension)
231   Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneChaosCacheTrackRecorder)
```

<a id="sym-218373"></a>

## IChaosCachingEditorPlugin::ShutdownModule::__anon769cb8570502

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 212 · function

```
IChaosCachingEditorPlugin::ShutdownModule::__anon769cb8570502(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 212–214

```
212 Захват лямбды — [&]
213 Возвращает Delegate.GetHandle() == StartupHandle
```

<a id="sym-218374"></a>

## IsCreateCacheManagerVisible

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 235 · prototype

```
bool IsCreateCacheManagerVisible()
```

[Разбор связанной реализации](symbols-0219.md#sym-218384)

<a id="sym-218375"></a>

## IsSetAllRecordVisible

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 236 · prototype

```
bool IsSetAllRecordVisible()
```

[Разбор связанной реализации](symbols-0219.md#sym-218387)

<a id="sym-218376"></a>

## IsSetAllPlayVisible

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 237 · prototype

```
bool IsSetAllPlayVisible()
```

[Разбор связанной реализации](symbols-0219.md#sym-218386)

<a id="sym-218377"></a>

## IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 239 · function

```
TSharedRef<FExtender> IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu(const TSharedRef<FUICommandList> InCommandList,const TArray<AActor * > SelectedActors)
```

AST · строки 239–264

```
241 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
243 Вызывает Extender->AddMenuExtension("ActorUETools", EExtensionHook::After, InCommandList, FMenuExtensionDelegate::CreateLambda( [this, SelectedActors](FMenuBuilder& MenuBuilder) { MenuBuilder.AddSubMenu( LOCTEXT("ChaosSectionLabel", "Chaos"), LOCTEXT("Tooltip_Caching", "Options for manipulating cache managers and their observed components"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder &InMenuBuilder) { RegisterCachingSubMenu(InMenuBuilder); }), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() -> bool { return IsCreateCacheManagerVisible() || IsSetAllPlayVisible() || IsSetAllRecordVisible(); })), NAME_None, EUserInterfaceActionType::Button, false, FSlateIcon(FChaosCachingEditorStyle::Get().GetStyleSetName(), "ChaosCachingEditor.Fracture")); } ))
263 Возвращает Extender
```

<a id="sym-218378"></a>

## IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu::__anon769cb8570602

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 245 · function

```
IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu::__anon769cb8570602(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 245–260

```
244 Захват лямбды — [this, SelectedActors]
246 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChaosSectionLabel", "Chaos"), LOCTEXT("Tooltip_Caching", "Options for manipulating cache managers and their observed components"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder &InMenuBuilder) { RegisterCachingSubMenu(InMenuBuilder); }), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() -> bool { return IsCreateCacheManagerVisible() || IsSetAllPlayVisible() || IsSetAllRecordVisible(); })), NAME_None, EUserInterfaceActionType::Button, false, FSlateIcon(FChaosCachingEditorStyle::Get().GetStyleSetName(), "ChaosCachingEditor.Fracture"))
```

<a id="sym-218379"></a>

## IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu::__anon769cb8570602::__anon769cb8570702

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 249 · function

```
IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu::__anon769cb8570602::__anon769cb8570702(FMenuBuilder &InMenuBuilder)
```

Лямбда AST · строки 249–251

```
249 Захват лямбды — [this]
250 Вызывает RegisterCachingSubMenu(InMenuBuilder)
```

<a id="sym-218380"></a>

## IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu::__anon769cb8570602::__anon769cb8570802

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 253 · function

```
bool IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu::__anon769cb8570602::__anon769cb8570802()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — []
254 Возвращает IsCreateCacheManagerVisible() || IsSetAllPlayVisible() || IsSetAllRecordVisible()
```

<a id="sym-218381"></a>

## IChaosCachingEditorPlugin::RegisterCachingSubMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 267 · function

```
void IChaosCachingEditorPlugin::RegisterCachingSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 267–280

```
269 Вызывает InMenuBuilder.BeginSection("Caching", LOCTEXT("SubMenu_Caching", "Caching"))
271 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("MenuItem_CreateCacheManager", "Create Cache Manager"), LOCTEXT("MenuItem_CreateCacheManager_ToolTip", "Adds a cache manager to observe compatible components in the selection set."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &IChaosCachingEditorPlugin::OnCreateCacheManager), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&IsCreateCacheManagerVisible)))
279 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-218382"></a>

## IChaosCachingEditorPlugin::OnCreateCacheManager

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 282 · function

```
void IChaosCachingEditorPlugin::OnCreateCacheManager()
```

AST · строки 282–369

```
284 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChaosCachingEditorPlugin_CreateCacheManager_Transaction", "Create a Chaos Cache Manager From Selection"));
286 Объявляет — auto SpawnManager = [](UWorld* InWorld) -> AChaosCacheManager* { FActorSpawnParameters Params; return InWorld->SpawnActor<AChaosCacheManager>(); };
291 Объявляет — AChaosCacheManager* Manager = nullptr;
294 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
295 Объявляет — TArray<Chaos::FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<Chaos::FComponentCacheAdapter>(Chaos::FComponentCacheAdapter::FeatureName);
297 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
299 Объявляет — TArray<AActor*> Actors;
300 Вызывает SelectedActors->GetSelectedObjects<AActor>(Actors)
302 Объявляет — TArray<UActorComponent*> ComponentArray;
303 Перебор — for(AActor* Actor : Actors)
305   Вызывает ComponentArray.Reset()
306   Вызывает Actor->GetComponents(ComponentArray)
308   Перебор — for(UActorComponent* Component : ComponentArray)
310     Если (Component->CreationMethod == EComponentCreationMethod::UserConstructionScript)
313       Переходит к следующей итерации — continue;
316     Если (UPrimitiveComponent* PrimitiveComp = Cast<UPrimitiveComponent>(Component))
318       Объявляет — Chaos::FComponentCacheAdapter* BestFitAdapter = Chaos::FAdapterUtil::GetBestAdapterForClass(PrimitiveComp->GetClass(), false);
321       Если (!BestFitAdapter)
323         Переходит к следующей итерации — continue;
327       Если (!Manager)
329         Записывает в Manager значение SpawnManager(Component->GetWorld())
332       Вызывает check(Manager)
335       Если (PrimitiveComp->HasAnyFlags(RF_Transient))
337         Переходит к следующей итерации — continue;
340       Объявляет — const FObservedComponent* Existing = Manager->FindObservedComponent(PrimitiveComp);
342       Если (!Existing)
344         Объявляет — FObservedComponent& NewEntry = Manager->AddNewObservedComponent(PrimitiveComp);
345         Записывает в NewEntry.bIsSimulating значение PrimitiveComp->BodyInstance.bSimulatePhysics
351 Если (Manager)
354   Если (Manager->ObservedComponents.Num() > 0)
356     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
357     Объявляет — UCacheCollectionFactory* Factory = NewObject<UCacheCollectionFactory>();
358     Объявляет — UChaosCacheCollection* NewAsset = Cast<UChaosCacheCollection>(AssetToolsModule.Get().CreateAssetWithDialog(UChaosCacheCollection::StaticClass(), Factory));
360     Если (NewAsset)
362       Записывает в Manager->CacheCollection значение NewAsset
367   Вызывает Manager->SetObservedComponentProperties(Manager->CacheMode)
```

<a id="sym-218383"></a>

## IChaosCachingEditorPlugin::OnCreateCacheManager::__anon769cb8570902

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 286 · function

```
AChaosCacheManager * IChaosCachingEditorPlugin::OnCreateCacheManager::__anon769cb8570902(UWorld* InWorld)
```

Лямбда AST · строки 286–289

```
286 Захват лямбды — []
287 Объявляет — FActorSpawnParameters Params;
288 Возвращает InWorld->SpawnActor<AChaosCacheManager>()
```

<a id="sym-218384"></a>

## IsCreateCacheManagerVisible

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 371 · function

```
bool IsCreateCacheManagerVisible()
```

AST · строки 371–412

```
373 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
374 Объявляет — TArray<Chaos::FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<Chaos::FComponentCacheAdapter>(Chaos::FComponentCacheAdapter::FeatureName);
376 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
378 Объявляет — TArray<AActor*> Actors;
379 Вызывает SelectedActors->GetSelectedObjects<AActor>(Actors)
381 Объявляет — TArray<UActorComponent*> ComponentArray;
382 Перебор — for(AActor* Actor : Actors)
384   Вызывает ComponentArray.Reset()
385   Вызывает Actor->GetComponents(ComponentArray)
387   Перебор — for(UActorComponent* Component : ComponentArray)
389     Если (Component->CreationMethod == EComponentCreationMethod::UserConstructionScript)
392       Переходит к следующей итерации — continue;
395     Если (UPrimitiveComponent* PrimitiveComp = Cast<UPrimitiveComponent>(Component))
397       Объявляет — Chaos::FComponentCacheAdapter* BestFitAdapter = Chaos::FAdapterUtil::GetBestAdapterForClass(PrimitiveComp->GetClass());
400       Если (!BestFitAdapter)
402         Переходит к следующей итерации — continue;
406       Возвращает true
411 Возвращает false
```

<a id="sym-218385"></a>

## SelectionContains

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 415 · function

```
bool SelectionContains()
```

AST · строки 415–425

```
417 Операция — static_assert(TIsDerivedFrom<T, AActor>::Value, "Must be an actor type to be a selected actor.");
419 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
421 Объявляет — TArray<T*> Items;
422 Вызывает SelectedActors->GetSelectedObjects<T>(Items)
424 Возвращает Items.Num() > 0
```

<a id="sym-218386"></a>

## IsSetAllPlayVisible

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 427 · function

```
bool IsSetAllPlayVisible()
```

AST · строки 427–430

```
429 Возвращает SelectionContains<AChaosCacheManager>()
```

<a id="sym-218387"></a>

## IsSetAllRecordVisible

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorPlugin.cpp, строка 432 · function

```
bool IsSetAllRecordVisible()
```

AST · строки 432–435

```
434 Возвращает SelectionContains<AChaosCacheManager>()
```

<a id="sym-218388"></a>

## FChaosCachingEditorStyle::FChaosCachingEditorStyle

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorStyle.cpp, строка 12 · function

```
FChaosCachingEditorStyle::FChaosCachingEditorStyle()
```

AST · строки 12–23

```
13 Инициализирует — : FSlateStyleSet(StyleName)
15 Объявляет — const FVector2D IconSize(20.0f, 20.0f);
16 Объявляет — const FVector2D LabelIconSize(16.0f, 16.0f);
18 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/ChaosCaching/Content"))
19 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
20 Вызывает Set("ChaosCachingEditor.Fracture", new IMAGE_BRUSH_SVG("fracture", LabelIconSize))
22 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-218389"></a>

## FChaosCachingEditorStyle::~FChaosCachingEditorStyle

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorStyle.cpp, строка 25 · function

```
FChaosCachingEditorStyle::~FChaosCachingEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-218390"></a>

## FChaosCachingEditorStyle::Get

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorStyle.cpp, строка 30 · function

```
FChaosCachingEditorStyle & FChaosCachingEditorStyle::Get()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FChaosCachingEditorStyle Inst;
33 Возвращает Inst
```

<a id="sym-218391"></a>

## FChaosCachingEditorStyle::Get

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorStyle.h, строка 17 · prototype

```
FChaosCachingEditorStyle & FChaosCachingEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0219.md#sym-218390)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-218392"></a>

## FChaosCachingEditorStyle::FChaosCachingEditorStyle

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorStyle.h, строка 21 · prototype

```
FChaosCachingEditorStyle::FChaosCachingEditorStyle()
```

[Разбор связанной реализации](symbols-0219.md#sym-218388)

<a id="sym-218393"></a>

## FChaosCachingEditorStyle::~FChaosCachingEditorStyle

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Chaos/ChaosCachingEditorStyle.h, строка 22 · prototype

```
FChaosCachingEditorStyle::~FChaosCachingEditorStyle()
```

[Разбор связанной реализации](symbols-0219.md#sym-218389)

<a id="sym-218394"></a>

## AcquireChaosCacheFromObjectGuid

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 29 · function

```
AChaosCacheManager * AcquireChaosCacheFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 29–42

```
31 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
33 Если (AActor* Actor = Cast<AActor>(BoundObject))
35   Если (AChaosCacheManager* CacheManager = Cast<AChaosCacheManager>(Actor))
37     Возвращает CacheManager
41 Возвращает nullptr
```

<a id="sym-218395"></a>

## FChaosCacheSection::FChaosCacheSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 44 · function

```
FChaosCacheSection::FChaosCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 44–49

```
45 Инициализирует — : Section(*CastChecked<UMovieSceneChaosCacheSection>(&InSection)) , Sequencer(InSequencer) , InitialFirstLoopStartOffsetDuringResize(0) , InitialStartTimeDuringResize(0)
49 Пустое тело функции.
```

<a id="sym-218396"></a>

## FChaosCacheSection::GetSectionObject

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 51 · function

```
UMovieSceneSection * FChaosCacheSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 51–54

```
53 Возвращает &Section
```

<a id="sym-218397"></a>

## FChaosCacheSection::GetSectionTitle

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 56 · function

```
FText FChaosCacheSection::GetSectionTitle() const
```

AST · строки 56–64

```
58 Если (Section.Params.CacheCollection != nullptr)
60   Возвращает FText::FromString(Section.Params.CacheCollection->GetName())
63 Возвращает LOCTEXT("NoChaosCacheSection", "No ChaosCache")
```

<a id="sym-218398"></a>

## FChaosCacheSection::GetSectionHeight

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 66 · function

```
float FChaosCacheSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

Возвращает результат ViewDensity.UniformHeight.Get с аргументами ChaosCacheEditorConstants::AnimationTrackHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ViewDensity.UniformHeight.Get(ChaosCacheEditorConstants::AnimationTrackHeight)
```

<a id="sym-218399"></a>

## FChaosCacheSection::OnPaintSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 71 · function

```
int32 FChaosCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 71–175

```
73 Объявляет — using namespace UE::Sequencer;
75 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
77 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
79 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
81 Объявляет — static const FSlateBrush* GenericDivider = FAppStyle::GetBrush("Sequencer.GenericDivider");
83 Если (!Section.HasStartFrame() || !Section.HasEndFrame())
85   Возвращает LayerId
88 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
91 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(Section.Params.PlayRate) ? 1.0f : Section.Params.PlayRate;
92 Объявляет — const float Duration = Section.Params.GetSequenceLength();
93 Объявляет — const float SeqLength = Duration - TickResolution.AsSeconds(Section.Params.StartFrameOffset + Section.Params.EndFrameOffset) / AnimPlayRate;
94 Объявляет — const float FirstLoopSeqLength = SeqLength - TickResolution.AsSeconds(Section.Params.FirstLoopStartFrameOffset) / AnimPlayRate;
96 Если (!FMath::IsNearlyZero(SeqLength, KINDA_SMALL_NUMBER) && SeqLength > 0)
98   Объявляет — float MaxOffset = Section.GetRange().Size<FFrameTime>() / TickResolution;
99   Объявляет — float OffsetTime = FirstLoopSeqLength;
100   Объявляет — float StartTime = Section.GetInclusiveStartFrame() / TickResolution;
102   Цикл с условием — while (OffsetTime < MaxOffset)
104     Объявляет — float OffsetPixel = TimeToPixelConverter.SecondsToPixel(StartTime + OffsetTime) - TimeToPixelConverter.SecondsToPixel(StartTime);
106     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId, Painter.SectionGeometry.MakeChild( FVector2D(2.f, Painter.SectionGeometry.Size.Y - 2.f), FSlateLayoutTransform(FVector2D(OffsetPixel, 1.f)) ).ToPaintGeometry(), GenericDivider, DrawEffects )
117     Обновляет OffsetTime операцией += с SeqLength
121 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
122 Если (Painter.bIsSelected && SequencerPtr.IsValid())
124   Объявляет — FFrameTime CurrentTime = SequencerPtr->GetLocalTime().Time;
125   Если (Section.GetRange().Contains(CurrentTime.FrameNumber) && Section.Params.CacheCollection != nullptr)
127     Объявляет — const float Time = TimeToPixelConverter.FrameToPixel(CurrentTime);
129     Объявляет — UChaosCacheCollection* ChaosCache = Section.Params.CacheCollection;
132     Объявляет — const float AnimTime = Section.MapTimeToAnimation(Duration, CurrentTime, TickResolution);
133     Объявляет — int32 FrameTime = FMath::FloorToFloat(TickResolution.AsFrameTime(AnimTime).AsDecimal());
134     Объявляет — FString FrameString = FString::FromInt(FrameTime);
136     Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
137     Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
138     Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
141     Объявляет — static const float TextOffsetPx = 10.f;
142     Объявляет — bool bDrawLeft = (Painter.SectionGeometry.Size.X - Time) < (TextSize.X + 22.f) - TextOffsetPx;
143     Объявляет — float TextPosition = bDrawLeft ? Time - TextSize.X - TextOffsetPx : Time + TextOffsetPx;
145     Объявляет — const float MajorTickHeight = 9.0f;
146     Объявляет — FVector2D TextOffset(TextPosition, Painter.SectionGeometry.Size.Y - (MajorTickHeight + TextSize.Y));
148     Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
149     Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
152     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 5, Painter.SectionGeometry.ToPaintGeometry(TextSize + 2.0f * BoxPadding, FSlateLayoutTransform(TextOffset - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
161     Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 6, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, DrawEffects, DrawColor )
174 Возвращает LayerId
```

<a id="sym-218400"></a>

## FChaosCacheSection::BeginResizeSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 177 · function

```
void FChaosCacheSection::BeginResizeSection()
```

AST · строки 177–181

```
179 Записывает в InitialFirstLoopStartOffsetDuringResize значение Section.Params.FirstLoopStartFrameOffset
180 Записывает в InitialStartTimeDuringResize значение Section.HasStartFrame() ? Section.GetInclusiveStartFrame() : 0
```

<a id="sym-218401"></a>

## FChaosCacheSection::UpdateSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 183 · function

```
void FChaosCacheSection::UpdateSection(FFrameNumber & UpdateTime) const
```

AST · строки 183–205

```
185 Объявляет — const FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
186 Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((UpdateTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
188 Обновляет StartOffset операцией += с InitialFirstLoopStartOffsetDuringResize
190 Если (StartOffset < 0)
193   Записывает в UpdateTime значение UpdateTime - StartOffset
195   Записывает в StartOffset значение FFrameNumber(0)
197 Иначе
200   Объявляет — const FFrameNumber SeqLength = FrameRate.AsFrameNumber(Section.Params.GetSequenceLength()) - Section.Params.StartFrameOffset - Section.Params.EndFrameOffset;
201   Записывает в StartOffset значение StartOffset % SeqLength
204 Записывает в Section.Params.FirstLoopStartFrameOffset значение StartOffset
```

<a id="sym-218402"></a>

## FChaosCacheSection::ResizeSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 207 · function

```
void FChaosCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 207–216

```
210 Если (ResizeMode == SSRM_LeadingEdge)
212   Вызывает UpdateSection(ResizeTime)
215 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-218403"></a>

## FChaosCacheSection::BeginSlipSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 218 · function

```
void FChaosCacheSection::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает BeginResizeSection()
```

<a id="sym-218404"></a>

## FChaosCacheSection::SlipSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 223 · function

```
void FChaosCacheSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 223–228

```
225 Вызывает UpdateSection(SlipTime)
227 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-218405"></a>

## FChaosCacheSection::BeginDilateSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 230 · function

```
void FChaosCacheSection::BeginDilateSection()
```

Выполняет присваивание Section.PreviousPlayRate из Section.Params.PlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в Section.PreviousPlayRate значение Section.Params.PlayRate
```

<a id="sym-218406"></a>

## FChaosCacheSection::DilateSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 234 · function

```
void FChaosCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 234–238

```
236 Записывает в Section.Params.PlayRate значение Section.PreviousPlayRate / DilationFactor
237 Вызывает Section.SetRange(NewRange)
```

<a id="sym-218407"></a>

## FChaosCacheTrackEditor::FChaosCacheTrackEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 240 · function

```
FChaosCacheTrackEditor::FChaosCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 240–242

```
241 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
242 Пустое тело функции.
```

<a id="sym-218408"></a>

## FChaosCacheTrackEditor::CreateTrackEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 244 · function

```
TSharedRef<ISequencerTrackEditor> FChaosCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 244–247

```
246 Возвращает MakeShareable(new FChaosCacheTrackEditor(InSequencer))
```

<a id="sym-218409"></a>

## FChaosCacheTrackEditor::SupportsSequence

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 249 · function

```
bool FChaosCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 249–257

```
251 Если (InSequence && InSequence->IsTrackSupported(UMovieSceneChaosCacheTrack::StaticClass()) == ETrackSupport::NotSupported)
253   Возвращает false
256 Возвращает InSequence && InSequence->IsA(ULevelSequence::StaticClass())
```

<a id="sym-218410"></a>

## FChaosCacheTrackEditor::SupportsType

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 259 · function

```
bool FChaosCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 259–262

```
261 Возвращает Type == UMovieSceneChaosCacheTrack::StaticClass()
```

<a id="sym-218411"></a>

## FChaosCacheTrackEditor::MakeSectionInterface

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 264 · function

```
TSharedRef<ISequencerSection> FChaosCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 264–269

```
266 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
268 Возвращает MakeShareable(new FChaosCacheSection(SectionObject, GetSequencer()))
```

<a id="sym-218412"></a>

## FChaosCacheTrackEditor::GetDisplayName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 271 · function

```
FText FChaosCacheTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ChaosTrackEditor_DisplayName", "Chaos". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает LOCTEXT("ChaosTrackEditor_DisplayName", "Chaos")
```

<a id="sym-218413"></a>

## FChaosCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 276 · function

```
void FChaosCacheTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 276–299

```
278 Если (ObjectClass->IsChildOf(AChaosCacheManager::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass()))
280   Если (ObjectBindings.Num() > 0)
282     Объявляет — AChaosCacheManager* ChaosCache = AcquireChaosCacheFromObjectGuid(ObjectBindings[0], GetSequencer());
284     Если (ChaosCache)
286       Объявляет — UMovieSceneTrack* Track = nullptr;
288       Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddChaosCache", "Chaos Cache"), NSLOCTEXT("Sequencer", "AddChaosCacheTooltip", "Adds a Chaos Cache track."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FChaosCacheTrackEditor::BuildChaosCacheTrack, ObjectBindings, Track) ) )
```

<a id="sym-218414"></a>

## FChaosCacheTrackEditor::BuildChaosCacheTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 301 · function

```
void FChaosCacheTrackEditor::BuildChaosCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

AST · строки 301–324

```
303 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
305 Если (SequencerPtr.IsValid())
307   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddChaosCache_Transaction", "Add Chaos Cache"));
309   Перебор — for (FGuid ObjectBinding : ObjectBindings)
311     Если (ObjectBinding.IsValid())
313       Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
315       Объявляет — AChaosCacheManager* ChaosCache = AcquireChaosCacheFromObjectGuid(ObjectBinding, GetSequencer());
317       Если (Object && ChaosCache)
319         Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FChaosCacheTrackEditor::AddKeyInternal, Object, ChaosCache, Track))
```

<a id="sym-218415"></a>

## FChaosCacheTrackEditor::AddKeyInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 326 · function

```
FKeyPropertyResult FChaosCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,AChaosCacheManager * ChaosCache,UMovieSceneTrack * Track)
```

AST · строки 326–356

```
328 Объявляет — FKeyPropertyResult KeyPropertyResult;
330 Объявляет — const FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
331 Объявляет — const FGuid ObjectHandle = HandleResult.Handle;
332 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
333 Если (ObjectHandle.IsValid())
335   Если (!Track)
337     Записывает в Track значение AddTrack(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectHandle, UMovieSceneChaosCacheTrack::StaticClass(), NAME_None)
338     Записывает в KeyPropertyResult.bTrackCreated значение true
341   Если (ensure(Track))
343     Вызывает Track->Modify()
345     Объявляет — UMovieSceneSection* NewSection = Cast<UMovieSceneChaosCacheTrack>(Track)->AddNewAnimation(KeyTime, ChaosCache);
346     Записывает в KeyPropertyResult.bTrackModified значение true
347     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
349     Вызывает GetSequencer()->EmptySelection()
350     Вызывает GetSequencer()->SelectSection(NewSection)
351     Вызывает GetSequencer()->ThrobSectionSelection()
355 Возвращает KeyPropertyResult
```

<a id="sym-218416"></a>

## FChaosCacheTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 358 · function

```
TSharedPtr<SWidget> FChaosCacheTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 358–388

```
360 Объявляет — AChaosCacheManager* ChaosCache = AcquireChaosCacheFromObjectGuid(ObjectBinding, GetSequencer());
362 Если (ChaosCache)
364   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
366   Объявляет — auto SubMenuCallback = [this, ObjectBinding, Track]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); TArray<FGuid> ObjectBindings; ObjectBindings.Add(ObjectBinding); BuildChaosCacheTrack(ObjectBindings, Track); return MenuBuilder.MakeWidget(); };
378   Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("ChaosCacheText", "Chaos Cache"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
383 Иначе
385   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-218417"></a>

## FChaosCacheTrackEditor::BuildOutlinerEditWidget::__anonc2d5d9810102

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 367 · function

```
TSharedRef<SWidget> FChaosCacheTrackEditor::BuildOutlinerEditWidget::__anonc2d5d9810102()
```

Лямбда AST · строки 367–376

```
366 Захват лямбды — [this, ObjectBinding, Track]
368 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
370 Объявляет — TArray<FGuid> ObjectBindings;
371 Вызывает ObjectBindings.Add(ObjectBinding)
373 Вызывает BuildChaosCacheTrack(ObjectBindings, Track)
375 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-218418"></a>

## FChaosCacheTrackEditor::GetIconBrush

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/ChaosCacheTrackEditor.cpp, строка 390 · function

```
const FSlateBrush * FChaosCacheTrackEditor::GetIconBrush() const
```

AST · строки 390–393

```
392 Возвращает FSlateIconFinder::FindIconForClass(AChaosCacheManager::StaticClass()).GetIcon()
```

<a id="sym-218419"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::CanRecordObject

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 14 · function

```
bool FMovieSceneChaosCacheTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 14–17

```
16 Возвращает InObjectToRecord->IsA<AChaosCacheManager>()
```

<a id="sym-218420"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 19 · function

```
UMovieSceneTrackRecorder * FMovieSceneChaosCacheTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieSceneChaosCacheTrackRecorder>()
```

<a id="sym-218421"></a>

## UMovieSceneChaosCacheTrackRecorder::CreateTrackImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 24 · function

```
void UMovieSceneChaosCacheTrackRecorder::CreateTrackImpl()
```

AST · строки 24–42

```
26 Записывает в ChaosCacheTrack значение MovieScene->AddTrack<UMovieSceneChaosCacheTrack>(ObjectGuid)
27 Записывает в ChaosCacheManager значение Cast<AChaosCacheManager>(ObjectToRecord.Get())
29 Записывает в ChaosCacheSection значение Cast<UMovieSceneChaosCacheSection>(ChaosCacheTrack->CreateNewSection())
30 Если (ChaosCacheSection.IsValid())
32   Вызывает ChaosCacheSection->SetIsActive(false)
33   Вызывает ChaosCacheTrack->AddSection(*ChaosCacheSection)
34   Записывает в ChaosCacheSection->Params.CacheCollection значение ChaosCacheManager->CacheCollection
37   Вызывает ChaosCacheSection->SetRange(ChaosCacheSection->GetAutoSizeRange().Get(TRange<FFrameNumber>(0, 0)))
40   Вызывает ChaosCacheSection->ExpandToFrame(0)
```

<a id="sym-218422"></a>

## UMovieSceneChaosCacheTrackRecorder::SetSectionStartTimecodeImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 44 · function

```
void UMovieSceneChaosCacheTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 44–66

```
46 Если (ChaosCacheSection.IsValid() && ChaosCacheTrack.IsValid() && ChaosCacheManager)
48   Записывает в ChaosCacheSection->TimecodeSource значение FMovieSceneTimecodeSource(InSectionStartTimecode)
50   Объявляет — FTakeRecorderParameters Parameters;
51   Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
52   Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
54   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
55   Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
57   Записывает в RecordStartTime значение FApp::GetCurrentTime()
58   Записывает в RecordStartFrame значение Parameters.Project.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(InSectionStartTimecode.ToFrameNumber(DisplayRate)), DisplayRate, TickResolution).FloorToFrame() : MovieScene->GetPlaybackRange().GetLowerBoundValue()
62   Записывает в StoredCacheMode значение ChaosCacheManager->CacheMode
63   Записывает в ChaosCacheManager->CacheMode значение ECacheMode::Record
64   Вызывает ChaosCacheManager->BeginEvaluate()
```

<a id="sym-218423"></a>

## UMovieSceneChaosCacheTrackRecorder::GetMovieSceneSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 68 · function

```
UMovieSceneSection * UMovieSceneChaosCacheTrackRecorder::GetMovieSceneSection() const
```

AST · строки 68–71

```
70 Возвращает Cast<UMovieSceneSection>(ChaosCacheSection.Get())
```

<a id="sym-218424"></a>

## UMovieSceneChaosCacheTrackRecorder::StopRecordingImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 73 · function

```
void UMovieSceneChaosCacheTrackRecorder::StopRecordingImpl()
```

AST · строки 73–81

```
75 Если (ChaosCacheManager)
78   Вызывает ChaosCacheManager->EndEvaluate()
79   Записывает в ChaosCacheManager->CacheMode значение StoredCacheMode
```

<a id="sym-218425"></a>

## UMovieSceneChaosCacheTrackRecorder::FinalizeTrackImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 83 · function

```
void UMovieSceneChaosCacheTrackRecorder::FinalizeTrackImpl()
```

AST · строки 83–97

```
85 Если (ChaosCacheSection.IsValid())
88   Объявляет — TOptional<TRange<FFrameNumber> > DefaultSectionLength = ChaosCacheSection->GetAutoSizeRange();
89   Если (DefaultSectionLength.IsSet())
91     Вызывает ChaosCacheSection->SetRange(DefaultSectionLength.GetValue())
95   Вызывает ChaosCacheSection->SetIsActive(true)
```

<a id="sym-218426"></a>

## UMovieSceneChaosCacheTrackRecorder::RecordSampleImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 99 · function

```
void UMovieSceneChaosCacheTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 99–109

```
102 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
103 Объявляет — const FFrameNumber CurrentFrame = CurrentFrameTime.ConvertTo(TickResolution).FloorToFrame();
105 Если (ChaosCacheSection.IsValid())
107   Вызывает ChaosCacheSection->SetEndFrame(CurrentFrame)
```

<a id="sym-218427"></a>

## UMovieSceneChaosCacheTrackRecorder::LoadRecordedFile

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/MovieSceneChaosCacheTrackRecorder.cpp, строка 111 · function

```
bool UMovieSceneChaosCacheTrackRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-218428"></a>

## UTakeRecorderChaosCacheSource::UTakeRecorderChaosCacheSource

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 18 · function

```
UTakeRecorderChaosCacheSource::UTakeRecorderChaosCacheSource(const FObjectInitializer & ObjInit)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjInit) , ChaosCacheManager(nullptr)
22 Записывает в TrackTint значение FColor(0.0f, 125.0f, 255.0f, 65.0f)
```

<a id="sym-218429"></a>

## UTakeRecorderChaosCacheSource::PreRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 25 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderChaosCacheSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 25–43

```
27 Если (ChaosCacheManager)
29   Объявляет — UMovieScene* MovieScene = InRootSequence->GetMovieScene();
30   Записывает в TrackRecorder значение NewObject<UMovieSceneChaosCacheTrackRecorder>()
35   Объявляет — const FGuid ObjectGuid = MovieScene->AddPossessable(ChaosCacheManager->GetActorLabel(), ChaosCacheManager->GetClass());
36   Вызывает InRootSequence->BindPossessableObject(ObjectGuid, *ChaosCacheManager, ChaosCacheManager->GetWorld())
38   Вызывает TrackRecorder->CreateTrack(nullptr, ChaosCacheManager.Get(), MovieScene, nullptr, ObjectGuid)
39   Записывает в CachedChaosCacheTrack значение TrackRecorder->GetChaosCacheTrack()
42 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-218430"></a>

## UTakeRecorderChaosCacheSource::TickRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 45 · function

```
void UTakeRecorderChaosCacheSource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 45–51

```
47 Если (TrackRecorder)
49   Вызывает TrackRecorder->RecordSample(CurrentTime)
```

<a id="sym-218431"></a>

## UTakeRecorderChaosCacheSource::StartRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 53 · function

```
void UTakeRecorderChaosCacheSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 53–59

```
55 Если (TrackRecorder)
57   Вызывает TrackRecorder->SetSectionStartTimecode(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-218432"></a>

## UTakeRecorderChaosCacheSource::StopRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 61 · function

```
void UTakeRecorderChaosCacheSource::StopRecording(class ULevelSequence * InSequence)
```

AST · строки 61–67

```
63 Если (TrackRecorder)
65   Вызывает TrackRecorder->StopRecording()
```

<a id="sym-218433"></a>

## UTakeRecorderChaosCacheSource::PostRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 69 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderChaosCacheSource::PostRecording(class ULevelSequence * InSequence,ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 69–78

```
71 Если (TrackRecorder)
73   Вызывает TrackRecorder->FinalizeTrack()
76 Записывает в TrackRecorder значение nullptr
77 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-218434"></a>

## UTakeRecorderChaosCacheSource::AddContentsToFolder

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 80 · function

```
void UTakeRecorderChaosCacheSource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

AST · строки 80–86

```
82 Если (CachedChaosCacheTrack.IsValid())
84   Вызывает InFolder->AddChildTrack(CachedChaosCacheTrack.Get())
```

<a id="sym-218435"></a>

## UTakeRecorderChaosCacheSource::GetDisplayTextImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 88 · function

```
FText UTakeRecorderChaosCacheSource::GetDisplayTextImpl() const
```

AST · строки 88–96

```
90 Если (ChaosCacheManager != nullptr && ChaosCacheManager->IsValidLowLevelFast())
92   Возвращает FText::FromString(ChaosCacheManager->GetName())
95 Возвращает LOCTEXT("Display Text", "Chaos Cache")
```

<a id="sym-218436"></a>

## UTakeRecorderChaosCacheSource::GetAddSourceDisplayTextImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 98 · function

```
FText UTakeRecorderChaosCacheSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат LOCTEXT с аргументами "TakeRecorderDisplayName", "Chaos Recorder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает LOCTEXT("TakeRecorderDisplayName", "Chaos Recorder")
```

<a id="sym-218437"></a>

## UTakeRecorderChaosCacheSource::PostEditChangeProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 103 · function

```
void UTakeRecorderChaosCacheSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 103–108

```
105 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
107 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
```

<a id="sym-218438"></a>

## UTakeRecorderChaosCacheSource::PostLoad

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Private/Sequencer/TakeRecorderChaosCacheSource.cpp, строка 110 · function

```
void UTakeRecorderChaosCacheSource::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Super::PostLoad()
```

<a id="sym-218439"></a>

## UActorFactoryCacheManager::UActorFactoryCacheManager

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ActorFactoryCacheManager.h, строка 19 · prototype

```
UE_API UActorFactoryCacheManager::UActorFactoryCacheManager()
```

[Разбор связанной реализации](symbols-0219.md#sym-218319)

<a id="sym-218440"></a>

## UActorFactoryCacheManager::CanCreateActorFrom

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ActorFactoryCacheManager.h, строка 22 · prototype

```
UE_API bool UActorFactoryCacheManager::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0219.md#sym-218320)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-218441"></a>

## UActorFactoryCacheManager::PostSpawnActor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ActorFactoryCacheManager.h, строка 23 · prototype

```
UE_API void UActorFactoryCacheManager::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0219.md#sym-218321)

<a id="sym-218442"></a>

## UActorFactoryCacheManager::GetAssetFromActorInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ActorFactoryCacheManager.h, строка 24 · prototype

```
UE_API UObject * UActorFactoryCacheManager::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0219.md#sym-218322)

<a id="sym-218443"></a>

## FCacheCollectionDetails::MakeInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FCacheCollectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0219.md#sym-218328)

<a id="sym-218444"></a>

## FCacheCollectionDetails::CustomizeDetails

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 24 · prototype

```
void FCacheCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218329)

<a id="sym-218445"></a>

## FCacheCollectionDetails::GetSelectedCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 28 · prototype

```
UChaosCacheCollection * FCacheCollectionDetails::GetSelectedCollection()
```

[Разбор связанной реализации](symbols-0219.md#sym-218331)

<a id="sym-218446"></a>

## FCacheCollectionDetails::GetSelectedCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 29 · prototype

```
const UChaosCacheCollection * FCacheCollectionDetails::GetSelectedCollection() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218332)

<a id="sym-218447"></a>

## FCacheCollectionDetails::GetCacheCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 30 · prototype

```
const UChaosCache * FCacheCollectionDetails::GetCacheCollection(int32 Index) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218330)

<a id="sym-218448"></a>

## FCacheCollectionDetails::GetCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 31 · prototype

```
FText FCacheCollectionDetails::GetCacheName(int32 InCacheIndex) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218333)

<a id="sym-218449"></a>

## FCacheCollectionDetails::OnDeleteCache

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 32 · prototype

```
void FCacheCollectionDetails::OnDeleteCache(int32 InArrayIndex,IDetailLayoutBuilder * InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218334)

<a id="sym-218450"></a>

## FCacheCollectionDetails::OnChangeCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 34 · prototype

```
void FCacheCollectionDetails::OnChangeCacheName(const FText & InNewName,int32 InIndex)
```

[Разбор связанной реализации](symbols-0219.md#sym-218336)

<a id="sym-218451"></a>

## FCacheCollectionDetails::OnCommitCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 35 · prototype

```
void FCacheCollectionDetails::OnCommitCacheName(const FText & InNewName,ETextCommit::Type InTextCommit,int32 InIndex)
```

[Разбор связанной реализации](symbols-0219.md#sym-218337)

<a id="sym-218452"></a>

## FCacheCollectionDetails::GenerateCacheArrayElementWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionCustomization.h, строка 37 · prototype

```
void FCacheCollectionDetails::GenerateCacheArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

[Разбор связанной реализации](symbols-0219.md#sym-218338)

<a id="sym-218453"></a>

## UCacheCollectionFactory::UCacheCollectionFactory

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionFactory.h, строка 15 · prototype

```
UCacheCollectionFactory::UCacheCollectionFactory()
```

[Разбор связанной реализации](symbols-0219.md#sym-218339)

<a id="sym-218454"></a>

## UCacheCollectionFactory::CanCreateNew

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionFactory.h, строка 18 · prototype

```
bool UCacheCollectionFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218340)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-218455"></a>

## UCacheCollectionFactory::FactoryCanImport

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionFactory.h, строка 19 · prototype

```
bool UCacheCollectionFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0219.md#sym-218341)

<a id="sym-218456"></a>

## UCacheCollectionFactory::FactoryCreateNew

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionFactory.h, строка 20 · prototype

```
UObject * UCacheCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0219.md#sym-218342)

<a id="sym-218457"></a>

## UCacheCollectionFactory::ShouldShowInNewMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionFactory.h, строка 27 · prototype

```
bool UCacheCollectionFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218343)

<a id="sym-218458"></a>

## UCacheCollectionFactory::ConfigureProperties

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheCollectionFactory.h, строка 28 · prototype

```
bool UCacheCollectionFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0219.md#sym-218344)

<a id="sym-218459"></a>

## FCachingEditorCommands::FCachingEditorCommands

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheEditorCommands.h, строка 11 · function

```
FCachingEditorCommands::FCachingEditorCommands()
```

AST · строки 11–15

```
12 Инициализирует — : TCommands<FCachingEditorCommands>( TEXT("ChaosCacheEditor"), NSLOCTEXT("ChaosCacheEditorCommands", "ContextDesc", "Chaos Cache"), NAME_None, FAppStyle::GetAppStyleSetName())
14 Пустое тело функции.
```

<a id="sym-218460"></a>

## FCachingEditorCommands::~FCachingEditorCommands

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheEditorCommands.h, строка 17 · prototype

```
FCachingEditorCommands::~FCachingEditorCommands()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218461"></a>

## FCachingEditorCommands::RegisterCommands

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheEditorCommands.h, строка 19 · prototype

```
void FCachingEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0219.md#sym-218345)

<a id="sym-218462"></a>

## FCacheManagerDetails::MakeInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FCacheManagerDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0219.md#sym-218347)

<a id="sym-218463"></a>

## FCacheManagerDetails::CustomizeDetails

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 19 · prototype

```
void FCacheManagerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218348)

<a id="sym-218464"></a>

## FCacheManagerDetails::SetCacheModeOptions

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 22 · prototype

```
void FCacheManagerDetails::SetCacheModeOptions(bool bRecord)
```

[Разбор связанной реализации](symbols-0219.md#sym-218349)

<a id="sym-218465"></a>

## FCacheManagerDetails::GetClampedCacheModeIndex

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 23 · prototype

```
int32 FCacheManagerDetails::GetClampedCacheModeIndex() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218356)

<a id="sym-218466"></a>

## FCacheManagerDetails::GetCacheModeTextColor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 24 · prototype

```
FSlateColor FCacheManagerDetails::GetCacheModeTextColor() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218355)

<a id="sym-218467"></a>

## FCacheManagerDetails::GenerateCacheArrayElementWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 26 · prototype

```
void FCacheManagerDetails::GenerateCacheArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

[Разбор связанной реализации](symbols-0219.md#sym-218350)

<a id="sym-218468"></a>

## FCacheManagerDetails::GenerateCacheModeWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 27 · prototype

```
TSharedRef<SWidget> FCacheManagerDetails::GenerateCacheModeWidget(TSharedPtr<FText> InItem)
```

[Разбор связанной реализации](symbols-0219.md#sym-218351)

<a id="sym-218469"></a>

## FCacheManagerDetails::OnCacheModeChanged

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 28 · prototype

```
void FCacheManagerDetails::OnCacheModeChanged(TSharedPtr<FText> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0219.md#sym-218352)

<a id="sym-218470"></a>

## FCacheManagerDetails::GetCacheModeComboBoxContent

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 29 · prototype

```
FText FCacheManagerDetails::GetCacheModeComboBoxContent() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218353)

<a id="sym-218471"></a>

## FCacheManagerDetails::GetCurrentCacheMode

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 30 · prototype

```
TSharedPtr<FText> FCacheManagerDetails::GetCurrentCacheMode() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218354)

<a id="sym-218472"></a>

## FObservedComponentDetails::MakeInstance

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 40 · prototype

```
TSharedRef<IPropertyTypeCustomization> FObservedComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0219.md#sym-218357)

<a id="sym-218473"></a>

## FObservedComponentDetails::CustomizeHeader

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 41 · prototype

```
void FObservedComponentDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0219.md#sym-218358)

<a id="sym-218474"></a>

## FObservedComponentDetails::CustomizeChildren

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/CacheManagerCustomization.h, строка 42 · prototype

```
void FObservedComponentDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0219.md#sym-218361)

<a id="sym-218475"></a>

## IChaosCachingEditorPlugin::StartupModule

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 27 · prototype

```
void IChaosCachingEditorPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218371)

<a id="sym-218476"></a>

## IChaosCachingEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 28 · prototype

```
void IChaosCachingEditorPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218372)

<a id="sym-218477"></a>

## IChaosCachingEditorPlugin::Get

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 36 · function

```
IChaosCachingEditorPlugin & IChaosCachingEditorPlugin::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает FModuleManager::LoadModuleChecked<IChaosCachingEditorPlugin>("ChaosCachingEditorPlugin")
```

<a id="sym-218478"></a>

## IChaosCachingEditorPlugin::IsAvailable

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 46 · function

```
bool IChaosCachingEditorPlugin::IsAvailable()
```

AST · строки 46–46

```
46 Возвращает FModuleManager::Get().IsModuleLoaded("ChaosCachingEditorPlugin")
```

<a id="sym-218479"></a>

## IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 50 · prototype

```
TSharedRef<FExtender> IChaosCachingEditorPlugin::ExtendLevelViewportContextMenu(const TSharedRef<FUICommandList> InCommandList,const TArray<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0219.md#sym-218377)

<a id="sym-218480"></a>

## IChaosCachingEditorPlugin::RegisterCachingSubMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 51 · prototype

```
void IChaosCachingEditorPlugin::RegisterCachingSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218381)

<a id="sym-218481"></a>

## IChaosCachingEditorPlugin::OnCreateCacheManager

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Chaos/ChaosCachingEditorPlugin.h, строка 53 · prototype

```
void IChaosCachingEditorPlugin::OnCreateCacheManager()
```

[Разбор связанной реализации](symbols-0219.md#sym-218382)

<a id="sym-218482"></a>

## FChaosCacheTrackEditor::FChaosCacheTrackEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 21 · prototype

```
FChaosCacheTrackEditor::FChaosCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0219.md#sym-218407)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-218483"></a>

## FChaosCacheTrackEditor::~FChaosCacheTrackEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 24 · prototype

```
FChaosCacheTrackEditor::~FChaosCacheTrackEditor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218484"></a>

## FChaosCacheTrackEditor::CreateTrackEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 32 · prototype

```
TSharedRef<ISequencerTrackEditor> FChaosCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0219.md#sym-218408)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-218485"></a>

## FChaosCacheTrackEditor::GetDisplayName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 37 · prototype

```
FText FChaosCacheTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218412)

Комментарий исходника

```
~Begin ISequencerTrackEditor interface
```

<a id="sym-218486"></a>

## FChaosCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 38 · prototype

```
void FChaosCacheTrackEditor::BuildObjectBindingTrackMenu(class FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0219.md#sym-218413)

<a id="sym-218487"></a>

## FChaosCacheTrackEditor::MakeSectionInterface

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 39 · prototype

```
TSharedRef<ISequencerSection> FChaosCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0219.md#sym-218411)

<a id="sym-218488"></a>

## FChaosCacheTrackEditor::SupportsSequence

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 40 · prototype

```
bool FChaosCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218409)

<a id="sym-218489"></a>

## FChaosCacheTrackEditor::SupportsType

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 41 · prototype

```
bool FChaosCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218410)

<a id="sym-218490"></a>

## FChaosCacheTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 42 · prototype

```
TSharedPtr<SWidget> FChaosCacheTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0219.md#sym-218416)

<a id="sym-218491"></a>

## FChaosCacheTrackEditor::GetIconBrush

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 43 · prototype

```
const FSlateBrush * FChaosCacheTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218418)

<a id="sym-218492"></a>

## FChaosCacheTrackEditor::BuildChaosCacheTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 49 · prototype

```
void FChaosCacheTrackEditor::BuildChaosCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0219.md#sym-218414)

Комментарий исходника

```
Build an internal chaos cache track
```

<a id="sym-218493"></a>

## FChaosCacheTrackEditor::AddKeyInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 52 · prototype

```
FKeyPropertyResult FChaosCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,class AChaosCacheManager * ChaosCache,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0219.md#sym-218415)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-218494"></a>

## FChaosCacheSection::FChaosCacheSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 63 · prototype

```
FChaosCacheSection::FChaosCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0219.md#sym-218395)

Комментарий исходника

```
Constructor.
```

<a id="sym-218495"></a>

## FChaosCacheSection::~FChaosCacheSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 66 · prototype

```
FChaosCacheSection::~FChaosCacheSection()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218496"></a>

## FChaosCacheSection::GetSectionObject

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 71 · prototype

```
UMovieSceneSection * FChaosCacheSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0219.md#sym-218396)

Комментарий исходника

```
~Begin ISequencerSection interface
```

<a id="sym-218497"></a>

## FChaosCacheSection::GetSectionTitle

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 72 · prototype

```
FText FChaosCacheSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218397)

<a id="sym-218498"></a>

## FChaosCacheSection::GetSectionHeight

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 73 · prototype

```
float FChaosCacheSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218398)

<a id="sym-218499"></a>

## FChaosCacheSection::OnPaintSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 74 · prototype

```
int32 FChaosCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218399)

<a id="sym-218500"></a>

## FChaosCacheSection::BeginResizeSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 75 · prototype

```
void FChaosCacheSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-0219.md#sym-218400)

<a id="sym-218501"></a>

## FChaosCacheSection::ResizeSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 76 · prototype

```
void FChaosCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218402)

<a id="sym-218502"></a>

## FChaosCacheSection::BeginSlipSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 77 · prototype

```
void FChaosCacheSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-0219.md#sym-218403)

<a id="sym-218503"></a>

## FChaosCacheSection::SlipSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 78 · prototype

```
void FChaosCacheSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218404)

<a id="sym-218504"></a>

## FChaosCacheSection::BeginDilateSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 79 · prototype

```
void FChaosCacheSection::BeginDilateSection()
```

[Разбор связанной реализации](symbols-0219.md#sym-218405)

<a id="sym-218505"></a>

## FChaosCacheSection::DilateSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 80 · prototype

```
void FChaosCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-0219.md#sym-218406)

<a id="sym-218506"></a>

## FChaosCacheSection::UpdateSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/ChaosCacheTrackEditor.h, строка 85 · prototype

```
void FChaosCacheSection::UpdateSection(FFrameNumber & UpdateTime) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218401)

<a id="sym-218507"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::~FMovieSceneChaosCacheTrackRecorderFactory

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 25 · prototype

```
FMovieSceneChaosCacheTrackRecorderFactory::~FMovieSceneChaosCacheTrackRecorderFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218508"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::CanRecordObject

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 28 · prototype

```
UE_API bool FMovieSceneChaosCacheTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218419)

Комментарий исходника

```
~Begin IMovieSceneTrackRecorderFactory Interface
```

<a id="sym-218509"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 29 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneChaosCacheTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218420)

<a id="sym-218510"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::CanRecordProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 30 · function

```
bool FMovieSceneChaosCacheTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-218511"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 31 · function

```
UMovieSceneTrackRecorder * FMovieSceneChaosCacheTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-218512"></a>

## FMovieSceneChaosCacheTrackRecorderFactory::GetDisplayName

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 32 · function

```
FText FMovieSceneChaosCacheTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneChaosCacheTrackRecorderFactory", "DisplayName", "Chaos Cache Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("MovieSceneChaosCacheTrackRecorderFactory", "DisplayName", "Chaos Cache Track")
```

<a id="sym-218513"></a>

## UMovieSceneChaosCacheTrackRecorder::RecordSampleImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 47 · prototype

```
UE_API void UMovieSceneChaosCacheTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218426)

Комментарий исходника

```
~Begin UMovieSceneTrackRecorder Interface
```

<a id="sym-218514"></a>

## UMovieSceneChaosCacheTrackRecorder::FinalizeTrackImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 48 · prototype

```
UE_API void UMovieSceneChaosCacheTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0219.md#sym-218425)

<a id="sym-218515"></a>

## UMovieSceneChaosCacheTrackRecorder::SetSectionStartTimecodeImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 49 · prototype

```
UE_API void UMovieSceneChaosCacheTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

[Разбор связанной реализации](symbols-0219.md#sym-218422)

<a id="sym-218516"></a>

## UMovieSceneChaosCacheTrackRecorder::GetMovieSceneSection

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 50 · prototype

```
UE_API UMovieSceneSection * UMovieSceneChaosCacheTrackRecorder::GetMovieSceneSection() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218423)

<a id="sym-218517"></a>

## UMovieSceneChaosCacheTrackRecorder::StopRecordingImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 51 · prototype

```
UE_API void UMovieSceneChaosCacheTrackRecorder::StopRecordingImpl()
```

[Разбор связанной реализации](symbols-0219.md#sym-218424)

<a id="sym-218518"></a>

## UMovieSceneChaosCacheTrackRecorder::LoadRecordedFile

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 52 · prototype

```
UE_API bool UMovieSceneChaosCacheTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0219.md#sym-218427)

<a id="sym-218519"></a>

## UMovieSceneChaosCacheTrackRecorder::CreateTrackImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 53 · prototype

```
UE_API void UMovieSceneChaosCacheTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0219.md#sym-218421)

<a id="sym-218520"></a>

## UMovieSceneChaosCacheTrackRecorder::GetChaosCacheTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/MovieSceneChaosCacheTrackRecorder.h, строка 57 · function

```
TWeakObjectPtr<UMovieSceneChaosCacheTrack> UMovieSceneChaosCacheTrackRecorder::GetChaosCacheTrack() const
```

AST · строки 57–57

```
57 Возвращает ChaosCacheTrack
```

<a id="sym-218521"></a>

## UTakeRecorderChaosCacheSource::UTakeRecorderChaosCacheSource

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 26 · prototype

```
UTakeRecorderChaosCacheSource::UTakeRecorderChaosCacheSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218428)

<a id="sym-218522"></a>

## UTakeRecorderChaosCacheSource::PostEditChangeProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 33 · prototype

```
void UTakeRecorderChaosCacheSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218437)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-218523"></a>

## UTakeRecorderChaosCacheSource::PostLoad

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 34 · prototype

```
void UTakeRecorderChaosCacheSource::PostLoad()
```

[Разбор связанной реализации](symbols-0219.md#sym-218438)

<a id="sym-218524"></a>

## UTakeRecorderChaosCacheSource::SupportsSubscenes

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 39 · function

```
bool UTakeRecorderChaosCacheSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-218525"></a>

## UTakeRecorderChaosCacheSource::PreRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 44 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderChaosCacheSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0219.md#sym-218429)

Комментарий исходника

```
~Begin UTakeRecorderSource Interface
```

<a id="sym-218526"></a>

## UTakeRecorderChaosCacheSource::StartRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 45 · prototype

```
void UTakeRecorderChaosCacheSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0219.md#sym-218431)

<a id="sym-218527"></a>

## UTakeRecorderChaosCacheSource::StopRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 46 · prototype

```
void UTakeRecorderChaosCacheSource::StopRecording(class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0219.md#sym-218432)

<a id="sym-218528"></a>

## UTakeRecorderChaosCacheSource::TickRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 47 · prototype

```
void UTakeRecorderChaosCacheSource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218430)

<a id="sym-218529"></a>

## UTakeRecorderChaosCacheSource::PostRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 48 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderChaosCacheSource::PostRecording(class ULevelSequence * InSequence,ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0219.md#sym-218433)

<a id="sym-218530"></a>

## UTakeRecorderChaosCacheSource::AddContentsToFolder

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 49 · prototype

```
void UTakeRecorderChaosCacheSource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218434)

<a id="sym-218531"></a>

## UTakeRecorderChaosCacheSource::GetDisplayTextImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 50 · prototype

```
FText UTakeRecorderChaosCacheSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218435)

<a id="sym-218532"></a>

## UTakeRecorderChaosCacheSource::GetAddSourceDisplayTextImpl

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/Public/Sequencer/TakeRecorderChaosCacheSource.h, строка 51 · prototype

```
FText UTakeRecorderChaosCacheSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218436)

<a id="sym-218533"></a>

## IMPLEMENT_MODULE_USD

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Module.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE_USD(FChaosCachingUSDModule,ChaosCachingUSD)
```

[Одноимённые определения макроса](macros.md#macro-657)

<a id="sym-218534"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Module.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FChaosCachingUSDModule,ChaosCachingUSD)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-218535"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Module.cpp, строка 29 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS DEFINE_LOG_CATEGORY(LogChaosCacheUSD)
```

Границы Ctags · строки 29–56

```
34 Ветка препроцессора — #if USE_USD_SDK
36   Объявляет — IPluginManager& UEPluginManager = IPluginManager::Get();
37   Объявляет — FString USDImporterDir = UEPluginManager.FindPlugin(TEXT("USDImporter"))->GetBaseDir();
39   Объявляет — const FString ChaosCachingUSDResourcesDir = FPaths::ConvertRelativePathToFull( FPaths::Combine( USDImporterDir, FString(TEXT("ChaosCachingUSD")), FString(TEXT("Resources"))));
46   Вызывает UnrealUSDWrapper::RegisterPlugins(ChaosCachingUSDResourcesDir)
50   Объявляет — using namespace pxr;
51   Объявляет — FScopedUsdAllocs UEAllocs;
52   Вызывает TfType::Define<UEUsdGeomTetMesh, TfType::Bases<UsdGeomMesh> >()
53   Вызывает TfType::AddAlias<UsdSchemaBase, UEUsdGeomTetMesh>("UETetMesh")
```

<a id="sym-218536"></a>

## UE::ChaosCachingUSD::NewStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 38 · function

```
bool UE::ChaosCachingUSD::NewStage(const FString & StageName,UE::FUsdStage & UsdStage)
```

Границы Ctags · строки 38–89

```
40 Если (FPaths::FileExists(StageName))
42   Вызывает UE_LOGF(LogUsd, Error, "Cannot clobber existing file: '%ls'", *StageName)
43   Возвращает false
49 Объявляет — FString FileFormat = FPaths::GetExtension(StageName, false);
50 Объявляет — TArray<FString> SupportedFormats = UnrealUSDWrapper::GetNativeFileFormats();
51 Объявляет — bool bFound = false;
52 Перебор — for (const FString& Ext : SupportedFormats)
54   Если (FileFormat == Ext)
56     Записывает в bFound значение true
57     Выходит из ближайшего цикла или switch — break;
60 Если (!bFound)
62   Объявляет — FString Formats;
63   Цикл — for (int32 i=0; i < SupportedFormats.Num(); i++)
65     Объявляет — const FString& Ext = SupportedFormats[i];
66     Вызывает Formats.Append(Ext)
67     Если (i < SupportedFormats.Num() - 1)
67       Вызывает Formats.AppendChar(' ')
70   Вызывает UE_LOGF(LogUsd, Error, "Failed to create new USD stage: '%ls', file format '%ls' is not native to USD. Supported formats: '%ls'", *StageName, *FileFormat, *Formats)
73   Возвращает false
78 Записывает в UsdStage значение UnrealUSDWrapper::NewStage(*StageName)
79 Если (!UsdStage)
81   Вызывает UE_LOGF(LogUsd, Error, "Failed to create new USD stage: '%ls'", *StageName)
82   Возвращает false
87 Вызывает UsdUtils::SetUsdStageUpAxis(UsdStage, pxr::UsdGeomTokens->z)
88 Возвращает true
```

<a id="sym-218537"></a>

## UE::ChaosCachingUSD::OpenStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 92 · function

```
bool UE::ChaosCachingUSD::OpenStage(const FString & StageName,UE::FUsdStage & UsdStage)
```

Границы Ctags · строки 92–118

```
94 Если (!FPaths::FileExists(StageName))
96   Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
97   Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
98   Если (!PlatformFile.FileExists(*StageName))
100     Вызывает UE_LOGF(LogUsd, Error, "File not found: '%ls'", *StageName)
101     Возвращает false
107 Записывает в UsdStage значение UnrealUSDWrapper::OpenStage( *StageName, EUsdInitialLoadSet::LoadAll, // load payload? true, // use stage cache false)
112 Если (!UsdStage)
114   Вызывает UE_LOGF(LogUsd, Error, "Failed to open USD stage: '%ls'", *StageName)
115   Возвращает false
117 Возвращает true
```

<a id="sym-218538"></a>

## UE::ChaosCachingUSD::SaveStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 121 · function

```
bool UE::ChaosCachingUSD::SaveStage(UE::FUsdStage & Stage,const double FirstFrame,const double LastFrame)
```

Границы Ctags · строки 121–154

```
123 Объявляет — FScopedUsdAllocs UsdAllocs;
125 Если (FirstFrame != -TNumericLimits<double>::Max() && LastFrame != -TNumericLimits<double>::Max())
127   Объявляет — const double StageStart = Stage.GetStartTimeCode();
128   Объявляет — const double StageEnd = Stage.GetEndTimeCode();
129   Объявляет — const bool bHasRange = static_cast<pxr::UsdStageRefPtr>(Stage)->HasAuthoredTimeCodeRange();
130   Если (!bHasRange || FirstFrame < StageStart)
132     Вызывает Stage.SetStartTimeCode(FirstFrame)
134   Если (!bHasRange || LastFrame > StageEnd)
136     Вызывает Stage.SetEndTimeCode(LastFrame)
139 Если (UE::FSdfLayer RootLayer = Stage.GetRootLayer())
141   Вызывает UE_LOGF(LogUsd, Log, "Saving USD file: '%ls'", *RootLayer.GetRealPath())
142   Если (!RootLayer.Save())
144     Вызывает UE_LOGF(LogUsd, Error, "Failed to save USD file: '%ls'", *RootLayer.GetRealPath())
145     Возвращает false
147   Возвращает true
149 Иначе
151   Вызывает UE_LOGF(LogUsd, Error, "USD Stage has no root layer.")
152   Возвращает false
```

<a id="sym-218539"></a>

## UE::ChaosCachingUSD::CloseStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 157 · function

```
bool UE::ChaosCachingUSD::CloseStage(const UE::FUsdStage & Stage)
```

Границы Ctags · строки 157–161

```
159 Вызывает UnrealUSDWrapper::EraseStageFromCache(Stage)
160 Возвращает true
```

<a id="sym-218540"></a>

## UE::ChaosCachingUSD::CloseStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 164 · function

```
bool UE::ChaosCachingUSD::CloseStage(const FString & StageName)
```

Границы Ctags · строки 164–175

```
166 Объявляет — TArray<UE::FUsdStage> CachedStages = UnrealUSDWrapper::GetAllStagesFromCache();
167 Перебор — for (UE::FUsdStage& Stage : CachedStages)
169   Если (Stage.GetRootLayer().GetRealPath() == StageName)
171     Возвращает ChaosCachingUSD::CloseStage(Stage)
174 Возвращает true
```

<a id="sym-218541"></a>

## UE::ChaosCachingUSD::GenerateValueClipStageNames

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 178 · function

```
void UE::ChaosCachingUSD::GenerateValueClipStageNames(const FString & ParentName,FString & TopologyName,FString & TimeVaryingTemplate)
```

Границы Ctags · строки 178–190

```
183 Объявляет — FScopedUnrealAllocs UEAllocs;
184 Объявляет — std::string ParentNameStr(TCHAR_TO_ANSI(*ParentName));
185 Объявляет — std::string TopologyNameStr = pxr::UsdUtilsGenerateClipTopologyName(ParentNameStr);
186 Записывает в TopologyName значение FString(ANSI_TO_TCHAR(TopologyNameStr.c_str()))
189 Записывает в TimeVaryingTemplate значение TopologyName.Replace(TEXT("topology"), TEXT("###.###"))
```

<a id="sym-218542"></a>

## UE::ChaosCachingUSD::GenerateValueClipTimeVaryingStageName

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 193 · function

```
FString UE::ChaosCachingUSD::GenerateValueClipTimeVaryingStageName(const FString & TimeVaryingTemplate,const double Time)
```

Границы Ctags · строки 193–205

```
197 Объявляет — FScopedUnrealAllocs UEAllocs;
198 Если (Time == -TNumericLimits<double>::Max())
200   Возвращает TimeVaryingTemplate.Replace(TEXT("###.###"), TEXT("default"))
202 Объявляет — FString Template = TimeVaryingTemplate.Replace(TEXT("###.###"), TEXT("{0}"));
203 Объявляет — FString TimeStr = FString::Printf(TEXT("%06.3f"), Time);
204 Возвращает FString::Format(*Template, { TimeStr })
```

<a id="sym-218543"></a>

## UE::ChaosCachingUSD::NewValueClipsStages

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 208 · function

```
bool UE::ChaosCachingUSD::NewValueClipsStages(const FString & ParentStageName,const FString & TopologyStageName,UE::FUsdStage & ParentStage,UE::FUsdStage & TopologyStage)
```

Границы Ctags · строки 208–217

```
214 Если (!ChaosCachingUSD::NewStage(ParentStageName, ParentStage))
214   Возвращает false
215 Если (!ChaosCachingUSD::NewStage(TopologyStageName, TopologyStage))
215   Возвращает false
216 Возвращает true
```

<a id="sym-218544"></a>

## UE::ChaosCachingUSD::NewValueClipsFrameStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 220 · function

```
bool UE::ChaosCachingUSD::NewValueClipsFrameStage(const FString & TimeVaryingStageTemplate,const double Time,FString & FrameStageName,UE::FUsdStage & FrameStage)
```

Границы Ctags · строки 220–229

```
226 Записывает в FrameStageName значение ChaosCachingUSD::GenerateValueClipTimeVaryingStageName(TimeVaryingStageTemplate, Time)
228 Возвращает ChaosCachingUSD::NewStage(FrameStageName, FrameStage)
```

<a id="sym-218545"></a>

## UE::ChaosCachingUSD::InitValueClipsTemplate

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 232 · function

```
bool UE::ChaosCachingUSD::InitValueClipsTemplate(UE::FUsdStage & ParentStage,UE::FUsdStage & TopologyStage,const FString & ParentStageName,const FString & TopologyStageName,const FString & TimeVaryingStageTemplate,const TArray<FString> & PrimPaths,const double StartTime,const double EndTime,const double Stride)
```

Границы Ctags · строки 232–323

```
243 Объявляет — FScopedUsdAllocs UsdAllocs;
245 Объявляет — UE::FSdfLayer ParentLayer = ParentStage.GetRootLayer();
246 Объявляет — UE::FSdfLayer TopologyLayer = ParentStage.GetRootLayer();
248 Перебор — for (const FString& PrimPath : PrimPaths)
251   Объявляет — pxr::SdfPrimSpecHandle Prim = pxr::SdfCreatePrimInLayer(ParentLayer, UE::FSdfPath(*PrimPath));
254   Объявляет — pxr::VtDictionary Clips;
255   Объявляет — pxr::VtDictionary ClipSetDict;
256   Если (Prim->HasInfo(pxr::UsdTokens->clips))
258     Объявляет — pxr::VtValue PrevClipInfoValue = Prim->GetInfo(pxr::UsdTokens->clips);
259     Если (PrevClipInfoValue.IsHolding<pxr::VtDictionary>())
261       Записывает в Clips значение PrevClipInfoValue.Get<pxr::VtDictionary>()
262       Объявляет — auto it = Clips.find(pxr::UsdClipsAPISetNames->default_);
263       Если (it != Clips.end())
265         Объявляет — pxr::VtValue PrevClipsEntryValue = it->second;
266         Если (PrevClipsEntryValue.IsHolding<pxr::VtDictionary>())
268           Записывает в ClipSetDict значение PrevClipsEntryValue.Get<pxr::VtDictionary>()
275   Если (!ParentStageName.IsEmpty() && !TopologyStageName.IsEmpty() && TopologyLayer)
277     Объявляет — FString TopologyId = TopologyStageName;
278     Вызывает FPaths::MakePathRelativeTo(TopologyId, *ParentStageName)
279     Объявляет — std::string TopologyIdStr(TCHAR_TO_ANSI(*TopologyId));
282     Вызывает static_cast<pxr::SdfLayerRefPtr>(ParentLayer)->InsertSubLayerPath( TopologyIdStr, 0)
286     Записывает в ClipSetDict[pxr::UsdClipsAPIInfoKeys->manifestAssetPath] значение pxr::SdfAssetPath(TopologyIdStr)
291   Если (!TimeVaryingStageTemplate.IsEmpty())
293     Объявляет — std::string TimeVaryingStageTemplateStr(TCHAR_TO_ANSI(*TimeVaryingStageTemplate));
294     Записывает в ClipSetDict[pxr::UsdClipsAPIInfoKeys->templateAssetPath] значение TimeVaryingStageTemplateStr
299   Объявляет — std::string PrimPathStr(TCHAR_TO_ANSI(*PrimPath));
300   Записывает в ClipSetDict[pxr::UsdClipsAPIInfoKeys->primPath] значение PrimPathStr
303   Если (fabs(StartTime) != TNumericLimits<double>::Max() && fabs(EndTime) != TNumericLimits<double>::Max())
306     Записывает в ClipSetDict[pxr::UsdClipsAPIInfoKeys->templateStartTime] значение StartTime
307     Записывает в ClipSetDict[pxr::UsdClipsAPIInfoKeys->templateEndTime] значение EndTime
311   Если (Stride > 0.0)
313     Записывает в ClipSetDict[pxr::UsdClipsAPIInfoKeys->templateStride] значение Stride
317   Записывает в Clips[pxr::UsdClipsAPISetNames->default_] значение ClipSetDict
318   Вызывает Prim->SetInfo(pxr::UsdTokens->clips, pxr::VtValue::Take(Clips))
320 Вызывает ParentLayer.SetStartTimeCode(StartTime)
321 Вызывает ParentLayer.SetEndTimeCode(EndTime)
322 Возвращает true
```

<a id="sym-218546"></a>

## UE::ChaosCachingUSD::InitValueClipsTemplate

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 326 · function

```
bool UE::ChaosCachingUSD::InitValueClipsTemplate(const FString & ParentStageName,const FString & TopologyStageName,const FString & TimeVaryingStageTemplate,const TArray<FString> & PrimPaths,const double StartTime,const double EndTime,const double Stride)
```

Границы Ctags · строки 326–350

```
335 Объявляет — UE::FUsdStage ParentStage;
336 Если (!ChaosCachingUSD::OpenStage(ParentStageName, ParentStage))
336   Возвращает false
337 Объявляет — UE::FUsdStage TopologyStage;
338 Если (!ChaosCachingUSD::OpenStage(TopologyStageName, TopologyStage))
338   Возвращает false
340 Возвращает ChaosCachingUSD::InitValueClipsTemplate( ParentStage, TopologyStage, ParentStageName, TopologyStageName, TimeVaryingStageTemplate, PrimPaths, StartTime, EndTime, Stride)
```

<a id="sym-218547"></a>

## UE::ChaosCachingUSD::WriteTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 353 · function

```
bool UE::ChaosCachingUSD::WriteTetMesh(UE::FUsdStage & Stage,const FString & PrimPath,const FManagedArrayCollection & Collection,const int32 StructureIndex)
```

Границы Ctags · строки 353–503

```
359 Объявляет — FScopedUsdAllocs UsdAllocs;
361 Объявляет — const TManagedArray<FIntVector4>* Tetrahedron = Collection.FindAttribute<FIntVector4>( /*FTetrahedralCollection::TetrahedronAttribute*/FName("Tetrahedron"), /*FTetrahedralCollection::TetrahedralGroup*/FName("Tetrahedral"));
365 Объявляет — const TManagedArray<int32>* TetrahedronStart = Collection.FindAttribute<int32>( /*FTetrahedralCollection::TetrahedronStartAttribute*/FName("TetrahedronStart"), /*FGeometryCollection::GeometryGroup*/FName("Tetrahedral"));
369 Объявляет — const TManagedArray<int32>* TetrahedronCount = Collection.FindAttribute<int32>( /*FTetrahedralCollection::TetrahedronCountAttribute*/FName("TetrahedronCount"), /*FGeometryCollection::GeometryGroup*/FName("Geometry"));
374 Объявляет — const TManagedArray<FIntVector>* Triangle = Collection.FindAttribute<FIntVector>( "Indices", /*FGeometryCollection::FacesGroup*/FName("Faces"));
377 Объявляет — const TManagedArray<int32>* FacesStart = Collection.FindAttribute<int32>( "FaceStart", /*FGeometryCollection::GeometryGroup*/FName("Geometry"));
380 Объявляет — const TManagedArray<int32>* FacesCount = Collection.FindAttribute<int32>( "FaceCount", /*FGeometryCollection::GeometryGroup*/FName("Geometry"));
384 Объявляет — const TManagedArray<int32>* VertexStart = Collection.FindAttribute<int32>( "VertexStart", /*FGeometryCollection::GeometryGroup*/FName("Geometry"));
387 Объявляет — const TManagedArray<int32>* VertexCount = Collection.FindAttribute<int32>( "VertexCount", /*FGeometryCollection::GeometryGroup*/FName("Geometry"));
391 Объявляет — const TManagedArray<FVector3f>* Vertex = Collection.FindAttribute<FVector3f>( "Vertex", "Vertices");
395 Объявляет — int32 VertStart = 0;
396 Объявляет — int32 VertCount = Vertex->Num();
397 Объявляет — int32 TetMeshStart = 0;
398 Объявляет — int32 TetMeshCount = Tetrahedron->Num();
399 Объявляет — int32 TriMeshStart = 0;
400 Объявляет — int32 TriMeshCount = Triangle->Num();
401 Если (StructureIndex != INDEX_NONE)
403   Если (!VertexStart->IsValidIndex(StructureIndex) || !VertexCount->IsValidIndex(StructureIndex))
406     Вызывает UE_LOGF(LogUsd, Error, "Invalid vertex index: %d, valid range [0, %d).", StructureIndex, VertexStart->Num())
407     Возвращает false
409   Записывает в VertStart значение (*VertexStart)[StructureIndex]
410   Записывает в VertCount значение (*VertexCount)[StructureIndex]
411   Если (!TetrahedronStart->IsValidIndex(StructureIndex) || !TetrahedronCount->IsValidIndex(StructureIndex))
414     Вызывает UE_LOGF(LogUsd, Error, "Invalid tet mesh index: %d, valid range [0, %d).", StructureIndex, TetrahedronStart->Num())
415     Возвращает false
417   Записывает в TetMeshStart значение (*TetrahedronStart)[StructureIndex]
418   Записывает в TetMeshCount значение (*TetrahedronCount)[StructureIndex]
419   Если (!FacesStart->IsValidIndex(StructureIndex) || !FacesCount->IsValidIndex(StructureIndex))
423     Вызывает UE_LOGF(LogUsd, Warning, "Invalid tet mesh faces index: %d, valid range [0, %d),", StructureIndex, FacesStart->Num())
425   Иначе
427     Записывает в TriMeshStart значение (*FacesStart)[StructureIndex]
428     Записывает в TriMeshCount значение (*FacesCount)[StructureIndex]
431   Вызывает UE_LOGF(LogUsd, Log, "Extracting tetrahedral mesh %d of %d from collection; vertex range [%d, %d), tet [%d, %d), tri [%d, %d).", StructureIndex, VertexStart->Num(), VertStart, VertStart + VertCount, TetMeshStart, TetMeshStart + TetMeshCount, TriMeshStart, TriMeshStart + TriMeshCount)
438 Объявляет — UE::FSdfPath Path(*PrimPath);
441 Если (!UE::ChaosCachingUSD::WritePoints(Stage, PrimPath, -TNumericLimits<double>::Max(), Collection, StructureIndex))
443   Вызывает UE_LOGF(LogUsd, Error, "Failed to create UsdGeomPointBased at path: '%ls' on USD stage: '%ls'.", *PrimPath, *Stage.GetRootLayer().GetRealPath())
445   Возвращает false
449 Если (pxr::UsdGeomMesh Mesh = pxr::UsdGeomMesh::Define(Stage, Path))
451   Объявляет — pxr::UsdPrim Prim = Mesh.GetPrim();
454   Объявляет — pxr::VtArray<int> VtTriVerts(TriMeshCount * 3);
455   Объявляет — int32 k = 0;
456   Цикл — for (int32 i = 0; i < TriMeshCount; i++)
457     Цикл — for (int32 j = 0; j < 3; j++, k++)
458       Записывает в VtTriVerts[k] значение (*Triangle)[TriMeshStart + i][j] - VertStart
459   Вызывает Mesh.CreateFaceVertexIndicesAttr().Set(VtTriVerts)
460   Объявляет — pxr::VtArray<int> VtTriCounts(TriMeshCount);
461   Цикл — for (int32 i = 0; i < TriMeshCount; i++)
462     Записывает в VtTriCounts[i] значение 3
463   Вызывает Mesh.CreateFaceVertexCountsAttr().Set(VtTriCounts)
466   Вызывает Mesh.CreateSubdivisionSchemeAttr().Set(pxr::UsdGeomTokens->none)
468 Иначе
470   Вызывает UE_LOGF(LogUsd, Warning, "Failed to create UsdGeomMesh at path: '%ls' on USD stage: '%ls'.", *PrimPath, *Stage.GetRootLayer().GetRealPath())
483 Объявляет — pxr::UEUsdGeomTetMesh TetMesh = pxr::UEUsdGeomTetMesh::Define(Stage, Path);
484 Если (Tetrahedron->Num())
486   Объявляет — pxr::UsdPrim Prim = TetMesh.GetPrim();
489   Вызывает check(sizeof(pxr::GfVec4i) == sizeof(FIntVector4))
490   Объявляет — const pxr::GfVec4i* GfTets = reinterpret_cast<const pxr::GfVec4i*>(&(*Tetrahedron)[TetMeshStart]);
491   Объявляет — pxr::VtArray<pxr::GfVec4i> VtTets(TetMeshCount);
492   Цикл — for (int32 i = 0; i < TetMeshCount; i++)
493     Записывает в VtTets[i] значение GfTets[i] - pxr::GfVec4i(VertStart)
494   Вызывает TetMesh.CreateTetVertexIndicesAttr().Set(VtTets)
496 Иначе
498   Вызывает UE_LOGF(LogUsd, Warning, "Failed to create UEUsdGeomTetMesh at path: '%ls' on USD stage: '%ls'.", *PrimPath, *Stage.GetRootLayer().GetRealPath())
502 Возвращает true
```

<a id="sym-218548"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 506 · function

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<pxr::GfVec3f> & VtPoints,pxr::VtArray<pxr::GfVec3f> & VtVels)
```

Границы Ctags · строки 506–541

```
513 Объявляет — FScopedUsdAllocs UsdAllocs;
515 Объявляет — pxr::GfMatrix4d GfMat(1.0);
517 Объявляет — UE::FSdfPath Path(*PrimPath);
518 Объявляет — pxr::UsdPrim Prim = Stage.GetPrimAtPath(Path);
520 Если (!Prim)
523   Записывает в Prim значение Stage.OverridePrim(Path)
528   Вызывает UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms(Stage, Path)
530   Возвращает UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform( Prim, GfMat, VtPoints, VtVels, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
534 Иначе
537   Возвращает UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform( Prim, GfMat, VtPoints, VtVels, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
```

<a id="sym-218549"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 544 · function

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const FManagedArrayCollection & Collection,const int32 StructureIndex)
```

Границы Ctags · строки 544–607

```
551 Объявляет — FScopedUsdAllocs UsdAllocs;
553 Объявляет — const TManagedArray<int32>* VertexStart = Collection.FindAttribute<int32>( "VertexStart", /*FGeometryCollection::GeometryGroup*/ FName("Geometry"));
556 Объявляет — const TManagedArray<int32>* VertexCount = Collection.FindAttribute<int32>( "VertexCount", /*FGeometryCollection::GeometryGroup*/FName("Geometry"));
560 Объявляет — const TManagedArray<FVector3f>* Vertex = Collection.FindAttribute<FVector3f>( "Vertex", "Vertices");
564 Объявляет — int32 VertStart = 0;
565 Объявляет — int32 VertCount = Vertex->Num();
566 Если (StructureIndex != INDEX_NONE)
568   Если (!VertexStart->IsValidIndex(StructureIndex) || !VertexCount->IsValidIndex(StructureIndex))
571     Вызывает UE_LOGF(LogUsd, Error, "Invalid vertex index: %d, valid range [0, %d).", StructureIndex, VertexStart->Num())
572     Возвращает false
574   Записывает в VertStart значение (*VertexStart)[StructureIndex]
575   Записывает в VertCount значение (*VertexCount)[StructureIndex]
578 Вызывает check(sizeof(pxr::GfVec3f) == sizeof(FVector3f))
579 Объявляет — pxr::VtArray<pxr::GfVec3f> VtPoints(VertCount);
580 Цикл — for (int32 i = 0; i < VertCount; i++)
581   Записывает в VtPoints[i] значение *reinterpret_cast<const pxr::GfVec3f*>(&(*Vertex)[VertStart + i])
582 Объявляет — pxr::GfMatrix4d GfMat(1.0);
584 Объявляет — UE::FSdfPath Path(*PrimPath);
585 Объявляет — pxr::UsdPrim Prim = Stage.GetPrimAtPath(Path);
586 Если (!Prim)
589   Записывает в Prim значение Stage.OverridePrim(Path)
594   Вызывает UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms(Stage, Path)
596   Возвращает UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform( Prim, GfMat, VtPoints, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
600 Иначе
603   Возвращает UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform( Prim, GfMat, VtPoints, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
```

<a id="sym-218550"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 610 · function

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const TArray<Chaos::TVector<float,3>> & Points,const TArray<Chaos::TVector<float,3>> & Vels)
```

Границы Ctags · строки 610–625

```
617 Объявляет — FScopedUsdAllocs UsdAllocs;
619 Объявляет — pxr::VtArray<pxr::GfVec3f> VtPoints(static_cast<size_t>(Points.Num()));
620 Цикл — for (int32 i = 0; i < Points.Num(); i++)
620   Вызывает VtPoints[i].Set(Points[i][0], Points[i][1], Points[i][2])
621 Объявляет — pxr::VtArray<pxr::GfVec3f> VtVels(static_cast<size_t>(Vels.Num()));
622 Цикл — for (int32 i = 0; i < Vels.Num(); i++)
622   Вызывает VtVels[i].Set(Vels[i][0], Vels[i][1], Vels[i][2])
624 Возвращает WritePoints(Stage, PrimPath, Time, VtPoints, VtVels)
```

<a id="sym-218551"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 627 · function

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const TArray<Chaos::TVector<float,3>> & Points,const TArray<Chaos::TVector<float,3>> & Vels,const Chaos::FRange & PointsRange)
```

Границы Ctags · строки 627–650

```
635 Объявляет — FScopedUsdAllocs UsdAllocs;
637 Объявляет — const size_t NumPoints = PointsRange.Count;
639 Объявляет — pxr::VtArray<pxr::GfVec3f> VtPoints(NumPoints);
640 Объявляет — pxr::VtArray<pxr::GfVec3f> VtVels(NumPoints);
642 Объявляет — int32 GlobalIndex = PointsRange.Start;
643 Цикл — for (int32 LocalIndex = 0; LocalIndex < NumPoints; ++LocalIndex, ++GlobalIndex)
645   Вызывает VtPoints[LocalIndex].Set(Points[GlobalIndex][0], Points[GlobalIndex][1], Points[GlobalIndex][2])
646   Вызывает VtVels[LocalIndex].Set(Vels[GlobalIndex][0], Vels[GlobalIndex][1], Vels[GlobalIndex][2])
649 Возвращает WritePoints(Stage, PrimPath, Time, VtPoints, VtVels)
```

<a id="sym-218552"></a>

## UE::ChaosCachingUSD::WriteActivations

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 652 · function

```
bool UE::ChaosCachingUSD::WriteActivations(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<float> & VtActivations)
```

Границы Ctags · строки 652–672

```
658 Объявляет — FScopedUsdAllocs UsdAllocs;
660 Объявляет — pxr::GfMatrix4d GfMat(1.0);
662 Объявляет — UE::FSdfPath Path(*PrimPath);
663 Объявляет — pxr::UsdPrim Prim = Stage.GetPrimAtPath(Path);
664 Если (!Prim)
667   Записывает в Prim значение Stage.OverridePrim(Path)
669 Возвращает UE::ChaosCachingUSDUtil::Private::SetActivations( Prim, VtActivations, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
```

<a id="sym-218553"></a>

## UE::ChaosCachingUSD::WriteActivations

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 674 · function

```
bool UE::ChaosCachingUSD::WriteActivations(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const TArray<float> & Activations,const Chaos::FRange & PointsRange)
```

Границы Ctags · строки 674–694

```
681 Объявляет — FScopedUsdAllocs UsdAllocs;
683 Объявляет — const size_t NumPoints = PointsRange.Count;
685 Объявляет — pxr::VtArray<float> VtActivations(NumPoints);
687 Объявляет — int32 GlobalIndex = PointsRange.Start;
688 Цикл — for (int32 LocalIndex = 0; LocalIndex < NumPoints; ++LocalIndex, ++GlobalIndex)
690   Записывает в VtActivations[LocalIndex] значение Activations[GlobalIndex]
693 Возвращает WriteActivations(Stage, PrimPath, Time, VtActivations)
```

<a id="sym-218554"></a>

## UE::ChaosCachingUSD::ReadTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 697 · function

```
bool UE::ChaosCachingUSD::ReadTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,TArray<double> & TimeSamples)
```

Границы Ctags · строки 697–718

```
703 Объявляет — UE::FSdfPath Path(*PrimPath);
704 Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(Path);
705 Если (!Prim)
707   Вызывает UE_LOGF(LogUsd, Error, "No prim found at path '%ls'.", *PrimPath)
708   Возвращает false
710 Объявляет — UE::FUsdAttribute Attr = Prim.GetAttribute(*AttrName);
711 Если (!Attr)
713   Вызывает UE_LOGF(LogUsd, Error, "No attribute '%ls' found on prim '%ls'.", *AttrName, *PrimPath)
714   Возвращает false
716 Вызывает Attr.GetTimeSamples(TimeSamples)
717 Возвращает true
```

<a id="sym-218555"></a>

## UE::ChaosCachingUSD::GetNumTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 721 · function

```
uint64 UE::ChaosCachingUSD::GetNumTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName)
```

Границы Ctags · строки 721–740

```
726 Объявляет — UE::FSdfPath Path(*PrimPath);
727 Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(Path);
728 Если (!Prim)
730   Вызывает UE_LOGF(LogUsd, Error, "No prim found at path '%ls'.", *PrimPath)
731   Возвращает 0
733 Объявляет — UE::FUsdAttribute Attr = Prim.GetAttribute(*AttrName);
734 Если (!Attr)
736   Вызывает UE_LOGF(LogUsd, Error, "No attribute '%ls' found on prim '%ls'.", *AttrName, *PrimPath)
737   Возвращает 0
739 Возвращает Attr.GetNumTimeSamples()
```

<a id="sym-218556"></a>

## UE::ChaosCachingUSD::ReadTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 743 · function

```
bool UE::ChaosCachingUSD::ReadTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,TArray<double> & TimeSamples)
```

Границы Ctags · строки 743–749

```
748 Возвращает ChaosCachingUSD::ReadTimeSamples(Stage, PrimPath, FString(pxr::UsdGeomTokens->points.GetText()), TimeSamples)
```

<a id="sym-218557"></a>

## UE::ChaosCachingUSD::GetPointsAttrName

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 752 · function

```
FString UE::ChaosCachingUSD::GetPointsAttrName()
```

Границы Ctags · строки 752–756

```
754 Объявляет — FScopedUnrealAllocs UEAllocs;
755 Возвращает FString(pxr::UsdGeomTokens->points.GetText())
```

<a id="sym-218558"></a>

## UE::ChaosCachingUSD::GetVelocityAttrName

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 759 · function

```
FString UE::ChaosCachingUSD::GetVelocityAttrName()
```

Границы Ctags · строки 759–763

```
761 Объявляет — FScopedUnrealAllocs UEAllocs;
762 Возвращает FString(pxr::UsdGeomTokens->velocities.GetText())
```

<a id="sym-218559"></a>

## UE::ChaosCachingUSD::GetBracketingTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 766 · function

```
bool UE::ChaosCachingUSD::GetBracketingTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,const double TargetTime,double * Lower,double * Upper)
```

Границы Ctags · строки 766–793

```
774 Объявляет — FScopedUsdAllocs UsdAllocs;
776 Объявляет — UE::FSdfPath Path(*PrimPath);
777 Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(Path);
778 Если (!Prim)
780   Вызывает UE_LOGF(LogUsd, Error, "No prim found at path '%ls'.", *PrimPath)
781   Возвращает false
783 Объявляет — UE::FUsdAttribute Attr = Prim.GetAttribute(*AttrName);
784 Если (!Attr)
786   Вызывает UE_LOGF(LogUsd, Error, "No attribute '%ls' found on prim '%ls'.", *AttrName, *PrimPath)
787   Возвращает false
790 Объявляет — bool bHasTimeSamples = false;
791 Возвращает static_cast<pxr::UsdAttribute&>(Attr).GetBracketingTimeSamples( TargetTime, Lower, Upper, &bHasTimeSamples) && bHasTimeSamples
```

<a id="sym-218560"></a>

## UE::ChaosCachingUSD::ReadPoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 796 · function

```
bool UE::ChaosCachingUSD::ReadPoints(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,const double Time,pxr::VtArray<pxr::GfVec3f> & VtPoints)
```

Границы Ctags · строки 796–831

```
803 Объявляет — FScopedUsdAllocs UsdAllocs;
805 Объявляет — UE::FSdfPath Path(*PrimPath);
806 Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(Path);
807 Если (!Prim)
809   Вызывает UE_LOGF(LogUsd, Error, "No prim found at path '%ls'.", *PrimPath)
810   Возвращает false
812 Объявляет — UE::FUsdAttribute Attr = Prim.GetAttribute(*AttrName);
813 Если (!Attr)
815   Вызывает UE_LOGF(LogUsd, Error, "No attribute '%ls' found on prim '%ls'.", *AttrName, *PrimPath)
816   Возвращает false
820 Если (Attr)
822   Вызывает static_cast<pxr::UsdAttribute&>(Attr).Get( &VtPoints, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
825   Возвращает true
827 Иначе
829   Возвращает false
```

<a id="sym-218561"></a>

## UE::ChaosCachingUSD::ReadPoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 834 · function

```
bool UE::ChaosCachingUSD::ReadPoints(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrPath,const double Time,TArray<Chaos::TVector<Chaos::FRealSingle,3>> & Points)
```

Границы Ctags · строки 834–858

```
841 Объявляет — FScopedUsdAllocs UsdAllocs;
842 Объявляет — pxr::VtArray<pxr::GfVec3f> VtPoints;
843 Если (ReadPoints(Stage, PrimPath, AttrPath, Time, VtPoints))
846   Объявляет — FScopedUnrealAllocs UEAllocs;
847   Вызывает Points.SetNum(VtPoints.size())
849   Объявляет — int32 i = 0;
850   Цикл — for (pxr::VtArray<pxr::GfVec3f>::const_iterator it = VtPoints.cbegin(), itEnd = VtPoints.cend(); it != itEnd; ++it)
852     Объявляет — const pxr::GfVec3f& Pt = *it;
853     Вызывает Points[i++].Set(Pt[0], Pt[1], Pt[2])
855   Возвращает true
857 Возвращает false
```

<a id="sym-218562"></a>

## UE::ChaosCachingUSD::ReadPoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 861 · function

```
bool UE::ChaosCachingUSD::ReadPoints(const UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<pxr::GfVec3f> & VtPoints,pxr::VtArray<pxr::GfVec3f> & VtVels)
```

Границы Ctags · строки 861–871

```
869 Вызывает ChaosCachingUSD::ReadPoints(Stage, PrimPath, FString(pxr::UsdGeomTokens->velocities.GetText()), Time, VtVels)
870 Возвращает ChaosCachingUSD::ReadPoints(Stage, PrimPath, FString(pxr::UsdGeomTokens->points.GetText()), Time, VtPoints)
```

<a id="sym-218563"></a>

## UE::ChaosCachingUSD::ReadMuscleActivation

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 874 · function

```
bool UE::ChaosCachingUSD::ReadMuscleActivation(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,const double Time,pxr::VtArray<float> & VtActivations)
```

Границы Ctags · строки 874–902

```
881 Объявляет — FScopedUsdAllocs UsdAllocs;
883 Объявляет — UE::FSdfPath Path(*PrimPath);
884 Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(Path);
885 Если (!Prim)
887   Вызывает UE_LOGF(LogUsd, Error, "No prim found at path '%ls'.", *PrimPath)
888   Возвращает false
890 Объявляет — UE::FUsdAttribute Attr = Prim.GetAttribute(*AttrName);
891 Если (!Attr)
893   Возвращает false
897 Вызывает static_cast<pxr::UsdAttribute&>(Attr).Get( &VtActivations, Time == -TNumericLimits<double>::Max() ? pxr::UsdTimeCode::Default() : pxr::UsdTimeCode(Time))
901 Возвращает true
```

<a id="sym-218564"></a>

## UE::ChaosCachingUSD::ReadMuscleActivation

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 905 · function

```
bool UE::ChaosCachingUSD::ReadMuscleActivation(const UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<float> & VtActivations)
```

Границы Ctags · строки 905–912

```
911 Возвращает ChaosCachingUSD::ReadMuscleActivation(Stage, PrimPath, FString("activation"), Time, VtActivations)
```

<a id="sym-218565"></a>

## UE::ChaosCachingUSD::DeletePointsInTimeRange

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Operations.cpp, строка 915 · function

```
bool UE::ChaosCachingUSD::DeletePointsInTimeRange(UE::FUsdStage & Stage,const FString & PrimPath,const double StartTime,const double EndTime)
```

Границы Ctags · строки 915–929

```
917 Объявляет — FScopedUsdAllocs UsdAllocs;
919 Объявляет — UE::FSdfPath Path(*PrimPath);
920 Объявляет — pxr::UsdPrim Prim = Stage.GetPrimAtPath(Path);
921 Если (!Prim)
924   Записывает в Prim значение Stage.OverridePrim(Path)
925   Вызывает UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms(Stage, Path)
927 Возвращает UE::ChaosCachingUSDUtil::Private::DeletePointsInTimeRange( Prim, StartTime, EndTime)
```

<a id="sym-218566"></a>

## UEUsdGeomTetMesh::UEUsdGeomTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 15 · function

```
PXR_NAMESPACE_OPEN_SCOPE UEUsdGeomTetMesh::UEUsdGeomTetMesh(const UsdPrim & Prim)
```

AST · строки 15–22

```
16 Инициализирует — : UsdGeomMesh(Prim)
18 Если (pxr::UsdAttribute SubdivisionAttr = UsdGeomMesh::CreateSubdivisionSchemeAttr())
20   Вызывает SubdivisionAttr.Set(pxr::UsdGeomTokens->none)
```

<a id="sym-218567"></a>

## UEUsdGeomTetMesh::UEUsdGeomTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 24 · function

```
UEUsdGeomTetMesh::UEUsdGeomTetMesh(const UsdSchemaBase & SchemaObj)
```

AST · строки 24–31

```
25 Инициализирует — : UsdGeomMesh(SchemaObj)
27 Если (pxr::UsdAttribute SubdivisionAttr = UsdGeomMesh::CreateSubdivisionSchemeAttr())
29   Вызывает SubdivisionAttr.Set(pxr::UsdGeomTokens->none)
```

<a id="sym-218568"></a>

## UEUsdGeomTetMesh::~UEUsdGeomTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 33 · function

```
UEUsdGeomTetMesh::~UEUsdGeomTetMesh()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-218569"></a>

## UEUsdGeomTetMesh::Get

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 37 · function

```
UEUsdGeomTetMesh UEUsdGeomTetMesh::Get(const UsdStagePtr & Stage,const SdfPath & Path)
```

AST · строки 37–45

```
39 Если (!Stage)
41   Вызывает TF_CODING_ERROR("Invalid stage")
42   Возвращает UEUsdGeomTetMesh()
44 Возвращает UEUsdGeomTetMesh(Stage->GetPrimAtPath(Path))
```

<a id="sym-218570"></a>

## UEUsdGeomTetMesh::Define

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 48 · function

```
UEUsdGeomTetMesh UEUsdGeomTetMesh::Define(const UsdStagePtr & Stage,const SdfPath & Path)
```

AST · строки 48–57

```
50 Объявляет — static TfToken UsdPrimTypeName("UETetMesh");
51 Если (!Stage)
53   Вызывает TF_CODING_ERROR("Invalid stage")
54   Возвращает UEUsdGeomTetMesh()
56 Возвращает UEUsdGeomTetMesh(Stage->DefinePrim(Path, UsdPrimTypeName))
```

<a id="sym-218571"></a>

## UEUsdGeomTetMesh::_GetSchemaKind

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 60 · function

```
UsdSchemaKind UEUsdGeomTetMesh::_GetSchemaKind() const
```

AST · строки 60–63

```
62 Возвращает UEUsdGeomTetMesh::schemaKind
```

<a id="sym-218572"></a>

## UEUsdGeomTetMesh::_GetStaticTfType

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 66 · function

```
const TfType & UEUsdGeomTetMesh::_GetStaticTfType()
```

AST · строки 66–70

```
68 Объявляет — static TfType Type = TfType::Find<UEUsdGeomTetMesh>();
69 Возвращает Type
```

<a id="sym-218573"></a>

## UEUsdGeomTetMesh::_IsTypedSchema

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 73 · function

```
bool UEUsdGeomTetMesh::_IsTypedSchema()
```

AST · строки 73–77

```
75 Объявляет — static bool bIsTyped = _GetStaticTfType().IsA<UsdTyped>();
76 Возвращает bIsTyped
```

<a id="sym-218574"></a>

## UEUsdGeomTetMesh::_GetTfType

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 80 · function

```
const TfType & UEUsdGeomTetMesh::_GetTfType() const
```

Возвращает результат _GetStaticTfType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает _GetStaticTfType()
```

<a id="sym-218575"></a>

## UEUsdGeomTetMesh::GetTetVertexIndicesAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 86 · function

```
UsdAttribute UEUsdGeomTetMesh::GetTetVertexIndicesAttr() const
```

AST · строки 86–89

```
88 Возвращает GetPrim().GetAttribute(UEUsdGeomTokens->tetVertexIndices)
```

<a id="sym-218576"></a>

## UEUsdGeomTetMesh::CreateTetVertexIndicesAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 92 · function

```
UsdAttribute UEUsdGeomTetMesh::CreateTetVertexIndicesAttr(VtValue const & DefaultValue,bool bWriteSparsely) const
```

Возвращает результат UsdSchemaBase::_CreateAttr с аргументами  UEUsdGeomTokens->tetVertexIndices, SdfValueTypeNames->Int4Array, false, // custom SdfVariabilityVarying, DefaultValue, bWriteSparsely. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–101

```
94 Возвращает UsdSchemaBase::_CreateAttr( UEUsdGeomTokens->tetVertexIndices, SdfValueTypeNames->Int4Array, false, // custom SdfVariabilityVarying, DefaultValue, bWriteSparsely)
```

<a id="sym-218577"></a>

## UEUsdGeomTetMesh::GetTetOrientationAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 104 · function

```
UsdAttribute UEUsdGeomTetMesh::GetTetOrientationAttr() const
```

AST · строки 104–107

```
106 Возвращает GetPrim().GetAttribute(UEUsdGeomTokens->tetOrientation)
```

<a id="sym-218578"></a>

## UEUsdGeomTetMesh::CreateTetOrientationAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 110 · function

```
UsdAttribute UEUsdGeomTetMesh::CreateTetOrientationAttr(VtValue const & DefaultValue,bool bWriteSparsely) const
```

Возвращает результат UsdSchemaBase::_CreateAttr с аргументами  UEUsdGeomTokens->tetOrientation, SdfValueTypeNames->Token, false, // custom SdfVariabilityUniform, DefaultValue, bWriteSparsely. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–119

```
112 Возвращает UsdSchemaBase::_CreateAttr( UEUsdGeomTokens->tetOrientation, SdfValueTypeNames->Token, false, // custom SdfVariabilityUniform, DefaultValue, bWriteSparsely)
```

<a id="sym-218579"></a>

## __anonf92c69380111::_ConcatenateAttributeNames

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 123 · function

```
TfTokenVector __anonf92c69380111::_ConcatenateAttributeNames(const TfTokenVector & Left,const TfTokenVector & Right)
```

AST · строки 123–130

```
125 Объявляет — TfTokenVector Result;
126 Вызывает Result.reserve(Left.size() + Right.size())
127 Вызывает Result.insert(Result.end(), Left.begin(), Left.end())
128 Вызывает Result.insert(Result.end(), Right.begin(), Right.end())
129 Возвращает Result
```

<a id="sym-218580"></a>

## UEUsdGeomTetMesh::GetSchemaAttributeNames

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.cpp, строка 134 · function

```
const TfTokenVector & UEUsdGeomTetMesh::GetSchemaAttributeNames(bool bIncludeInerited)
```

AST · строки 134–145

```
136 Объявляет — static TfTokenVector LocalNames = { UEUsdGeomTokens->tetOrientation, UEUsdGeomTokens->tetVertexIndices, };
140 Объявляет — static TfTokenVector AllNames = _ConcatenateAttributeNames( UsdGeomPointBased::GetSchemaAttributeNames(true), LocalNames);
144 Возвращает bIncludeInerited ? AllNames : LocalNames
```

<a id="sym-218581"></a>

## UEUsdGeomTetMesh::UEUsdGeomTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 39 · prototype

```
UEUsdGeomTetMesh::UEUsdGeomTetMesh(const UsdPrim & Prim=UsdPrim ())
```

Комментарий исходника

```
Construct a UEUsdGeomTetMesh from a UsdPrim \p prim.
```

<a id="sym-218582"></a>

## UEUsdGeomTetMesh::UEUsdGeomTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 40 · prototype

```
UEUsdGeomTetMesh::UEUsdGeomTetMesh(const UsdSchemaBase & SchemaObj)
```

[Разбор связанной реализации](symbols-0219.md#sym-218567)

<a id="sym-218583"></a>

## UEUsdGeomTetMesh::~UEUsdGeomTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 42 · prototype

```
UEUsdGeomTetMesh::~UEUsdGeomTetMesh()
```

[Разбор связанной реализации](symbols-0219.md#sym-218568)

<a id="sym-218584"></a>

## UEUsdGeomTetMesh::GetSchemaAttributeNames

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 45 · prototype

```
const TfTokenVector & UEUsdGeomTetMesh::GetSchemaAttributeNames(bool bIncludeInherited=true)
```

[Разбор связанной реализации](symbols-0219.md#sym-218580)

<a id="sym-218585"></a>

## UEUsdGeomTetMesh::Get

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 48 · prototype

```
UEUsdGeomTetMesh UEUsdGeomTetMesh::Get(const UsdStagePtr & Stage,const SdfPath & Path)
```

[Разбор связанной реализации](symbols-0219.md#sym-218569)

<a id="sym-218586"></a>

## UEUsdGeomTetMesh::Define

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 51 · prototype

```
UEUsdGeomTetMesh UEUsdGeomTetMesh::Define(const UsdStagePtr & Stage,const SdfPath & Path)
```

[Разбор связанной реализации](symbols-0219.md#sym-218570)

<a id="sym-218587"></a>

## UEUsdGeomTetMesh::_GetSchemaKind

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 54 · prototype

```
UsdSchemaKind UEUsdGeomTetMesh::_GetSchemaKind() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218571)

<a id="sym-218588"></a>

## UEUsdGeomTetMesh::_GetStaticTfType

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 59 · prototype

```
const TfType & UEUsdGeomTetMesh::_GetStaticTfType()
```

[Разбор связанной реализации](symbols-0219.md#sym-218572)

<a id="sym-218589"></a>

## UEUsdGeomTetMesh::_IsTypedSchema

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 61 · prototype

```
bool UEUsdGeomTetMesh::_IsTypedSchema()
```

[Разбор связанной реализации](symbols-0219.md#sym-218573)

<a id="sym-218590"></a>

## UEUsdGeomTetMesh::_GetTfType

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 64 · prototype

```
const TfType & UEUsdGeomTetMesh::_GetTfType() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218574)

Комментарий исходника

```
Override SchemaBase virtuals.
```

<a id="sym-218591"></a>

## UEUsdGeomTetMesh::GetTetVertexIndicesAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 78 · prototype

```
UsdAttribute UEUsdGeomTetMesh::GetTetVertexIndicesAttr() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218575)

Комментарий исходника

```
Tetrahedron indices. Each element of this array contains the
indices of the vertices of a tetrahedron. The points are authored
into the "points" attribute, just as they are for other PointBased    
prims.

  C++ Type: VtArray<GfVec4i>
  Usd Type: SdfValueTypeNames->Int4Array
  Variability: SdfVariabilityVarying
  Fallback Value: No Fallback
```

<a id="sym-218592"></a>

## UEUsdGeomTetMesh::CreateTetVertexIndicesAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 87 · prototype

```
UsdAttribute UEUsdGeomTetMesh::CreateTetVertexIndicesAttr(VtValue const & DefaultValue=VtValue (),bool WriteSparsely=false) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218576)

Комментарий исходника

```
See GetTetVertexIndicesAttr(), and also
\ref Usd_Create_Or_Get_Property for when to use Get vs Create.
If specified, author \p DefaultValue as the attribute's default,
sparsely (when it makes sense to do so) if \p WriteSparsely is \c true -
the default for \p writeSparsely is \c false.
```

<a id="sym-218593"></a>

## UEUsdGeomTetMesh::GetTetOrientationAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 95 · prototype

```
UsdAttribute UEUsdGeomTetMesh::GetTetOrientationAttr() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218577)

Комментарий исходника

```
Tetrahedron orientation. Given [A,B,C,D] if your right hand 
is at A, if your fingers wrap to A-B, then A-C, and your thumb 
points at D.
```

<a id="sym-218594"></a>

## UEUsdGeomTetMesh::CreateTetOrientationAttr

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTetMesh.h, строка 100 · prototype

```
UsdAttribute UEUsdGeomTetMesh::CreateTetOrientationAttr(VtValue const & DefaultValue=VtValue (),bool WriteSparsely=false) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218578)

Комментарий исходника

```
See GetTetOrientationAttr().
```

<a id="sym-218595"></a>

## UEUsdGeomTokensType::UEUsdGeomTokensType

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTokens.cpp, строка 9 · function

```
PXR_NAMESPACE_OPEN_SCOPE UEUsdGeomTokensType::UEUsdGeomTokensType()
```

AST · строки 9–16

```
10 Инициализирует — : tetOrientation("tetOrientation", TfToken::Immortal) , tetVertexIndices("tetVertexIndices", TfToken::Immortal) , allTokens({ tetOrientation, tetVertexIndices })
16 Пустое тело функции.
```

<a id="sym-218596"></a>

## UEUsdGeomTokensType::UEUsdGeomTokensType

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/UEUsdGeomTokens.h, строка 17 · prototype

```
UEUsdGeomTokensType::UEUsdGeomTokensType()
```

Реализация для этой записи пока не установлена.

<a id="sym-218597"></a>

## UE::ChaosCachingUSDUtil::Private::SaveStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 13 · function

```
void UE::ChaosCachingUSDUtil::Private::SaveStage(const pxr::UsdStageRefPtr & Stage,const pxr::UsdTimeCode & FirstFrame,const pxr::UsdTimeCode & LastFrame)
```

Границы Ctags · строки 13–35

```
18 Объявляет — FScopedUsdAllocs UEAllocs;
19 Если (FirstFrame.IsNumeric() && LastFrame.IsNumeric())
22   Объявляет — const double StageStart = Stage->GetStartTimeCode();
23   Объявляет — const double StageEnd = Stage->GetEndTimeCode();
24   Объявляет — const bool HasRange = Stage->HasAuthoredTimeCodeRange();
25   Если (!HasRange || FirstFrame.GetValue() < StageStart)
27     Вызывает Stage->SetStartTimeCode(FirstFrame.GetValue())
29   Если (!HasRange || LastFrame.GetValue() > StageEnd)
31     Вызывает Stage->SetEndTimeCode(LastFrame.GetValue())
34 Вызывает Stage->GetRootLayer()->Save()
```

<a id="sym-218598"></a>

## UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 38 · function

```
void UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms(pxr::UsdStageRefPtr & Stage,const pxr::SdfPath & PrimPath)
```

Границы Ctags · строки 38–50

```
42 Объявляет — FScopedUsdAllocs UEAllocs;
43 Объявляет — pxr::SdfPath Path(PrimPath.GetParentPath());
45 Цикл с условием — while (!Path.IsAbsoluteRootPath())
47   Вызывает pxr::UsdGeomXform::Define(Stage, Path)
48   Записывает в Path значение Path.GetParentPath()
```

<a id="sym-218599"></a>

## UE::ChaosCachingUSDUtil::Private::ComputeExtent

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 53 · function

```
void UE::ChaosCachingUSDUtil::Private::ComputeExtent(const pxr::VtArray<pxr::GfVec3f> & Points,pxr::VtVec3fArray & Extent)
```

Границы Ctags · строки 53–65

```
57 Объявляет — FScopedUsdAllocs UEAllocs;
58 Объявляет — pxr::GfRange3f Bounds;
59 Цикл — for (size_t i = 0; i < Points.size(); i++)
61   Записывает в Bounds значение Bounds.UnionWith(Points[i])
63 Записывает в Extent[0] значение Bounds.GetMin()
64 Записывает в Extent[1] значение Bounds.GetMax()
```

<a id="sym-218600"></a>

## UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 68 · function

```
bool UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform(pxr::UsdPrim & Prim,const pxr::GfMatrix4d & PrimXf,const pxr::VtArray<pxr::GfVec3f> & Points,const pxr::VtArray<pxr::GfVec3f> & Vels,const pxr::UsdTimeCode & Time)
```

Границы Ctags · строки 68–86

```
75 Объявляет — FScopedUsdAllocs UEAllocs;
77 Объявляет — pxr::VtVec3fArray Extent(2);
78 Вызывает UE::ChaosCachingUSDUtil::Private::ComputeExtent(Points, Extent)
80 Объявляет — pxr::UsdGeomPointBased PointBased(Prim);
81 Вызывает PointBased.MakeMatrixXform().Set(PrimXf, Time)
82 Вызывает PointBased.CreateExtentAttr().Set(Extent, Time)
83 Если (!PointBased.CreatePointsAttr().Set(Points, Time))
83   Возвращает false
84 Если (!PointBased.CreateVelocitiesAttr().Set(Vels, Time))
84   Возвращает false
85 Возвращает true
```

<a id="sym-218601"></a>

## UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 89 · function

```
bool UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform(pxr::UsdPrim & Prim,const pxr::GfMatrix4d & PrimXf,const pxr::VtArray<pxr::GfVec3f> & Points,const pxr::UsdTimeCode & Time)
```

Границы Ctags · строки 89–98

```
95 Объявляет — FScopedUsdAllocs UEAllocs;
96 Объявляет — pxr::VtArray<pxr::GfVec3f> Vels;
97 Возвращает UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform(Prim, PrimXf, Points, Vels, Time)
```

<a id="sym-218602"></a>

## UE::ChaosCachingUSDUtil::Private::SetActivations

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 101 · function

```
bool UE::ChaosCachingUSDUtil::Private::SetActivations(pxr::UsdPrim & Prim,const pxr::VtArray<float> & Activations,const pxr::UsdTimeCode & Time)
```

Границы Ctags · строки 101–115

```
106 Объявляет — FScopedUsdAllocs UEAllocs;
108 Если (auto ActivationAttr = Prim.CreateAttribute( pxr::TfToken("activation"), pxr::SdfValueTypeNames->FloatArray))
111   Вызывает ActivationAttr.Set(Activations, Time)
112   Возвращает true
114 Возвращает false
```

<a id="sym-218603"></a>

## UE::ChaosCachingUSDUtil::Private::DeletePointsInTimeRange

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 118 · function

```
bool UE::ChaosCachingUSDUtil::Private::DeletePointsInTimeRange(pxr::UsdPrim & Prim,float StartTime,float EndTime)
```

Границы Ctags · строки 118–134

```
120 Объявляет — FScopedUsdAllocs UEAllocs;
122 Если (!Prim)
124   Возвращает false
127 Объявляет — pxr::UsdGeomPointBased PointBased(Prim);
129 Вызывает DeleteUsdAttributeInTimeRange(PointBased.MakeMatrixXform(), StartTime, EndTime)
130 Вызывает DeleteUsdAttributeInTimeRange(PointBased.GetExtentAttr(), StartTime, EndTime)
131 Вызывает DeleteUsdAttributeInTimeRange(PointBased.GetVelocitiesAttr(), StartTime, EndTime)
132 Вызывает DeleteUsdAttributeInTimeRange(Prim.GetAttribute(pxr::TfToken("activation")), StartTime, EndTime)
133 Возвращает DeleteUsdAttributeInTimeRange(PointBased.GetPointsAttr(), StartTime, EndTime)
```

<a id="sym-218604"></a>

## UE::ChaosCachingUSDUtil::Private::DeleteUsdAttributeInTimeRange

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.cpp, строка 137 · function

```
bool UE::ChaosCachingUSDUtil::Private::DeleteUsdAttributeInTimeRange(pxr::UsdAttribute Attribute,float StartTime,float EndTime)
```

Границы Ctags · строки 137–159

```
139 Если (!Attribute)
141   Возвращает false
144 Объявляет — std::vector<double> TimeSamples;
145 Если (!Attribute.GetTimeSamples(&TimeSamples))
147   Возвращает false
151 Перебор — for (double TimeSample : TimeSamples)
153   Если (TimeSample >= StartTime && TimeSample <= EndTime)
155     Вызывает Attribute.ClearAtTime(TimeSample)
158 Возвращает true
```

<a id="sym-218605"></a>

## UE::ChaosCachingUSDUtil::Private::CastConvert

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 31 · function

```
void UE::ChaosCachingUSDUtil::Private::CastConvert(const pxr::VtArray<T1> & VtArray,TArray<T2> & UEArray)
```

AST · строки 31–43

```
33 Вызывает check(sizeof(T1) == sizeof(T2))
34 Вызывает check(VtArray.size() <= TNumericLimits<int32>::Max())
35 Объявляет — FScopedUnrealAllocs UEAllocs;
36 Вызывает UEArray.SetNum(VtArray.size())
37 Объявляет — int32 i = 0;
38 Цикл — for (typename pxr::VtArray<T1>::const_iterator it = VtArray.cbegin(), itEnd = VtArray.cend(); it != itEnd; ++it)
41   Записывает в UEArray[i++] значение *reinterpret_cast<const T2*>(&*it)
```

<a id="sym-218606"></a>

## UE::ChaosCachingUSDUtil::Private::CastLerp

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 53 · function

```
void UE::ChaosCachingUSDUtil::Private::CastLerp(const pxr::VtArray<T1> & VtArray1,const pxr::VtArray<T1> & VtArray2,TArray<T2> & UEArray,const float Alpha)
```

AST · строки 53–91

```
55 Вызывает check(sizeof(T1) == sizeof(T2))
56 Вызывает check(VtArray1.size() <= TNumericLimits<int32>::Max())
57 Вызывает check(VtArray1.size() == VtArray2.size())
58 Объявляет — FScopedUnrealAllocs UEAllocs;
59 Вызывает UEArray.SetNum(VtArray1.size())
60 Объявляет — int32 i = 0;
61 Если (Alpha <= TNumericLimits<float>::Min())
63   Цикл — for (typename pxr::VtArray<T1>::const_iterator it1 = VtArray1.cbegin(), itEnd1 = VtArray1.end(); it1 != itEnd1; ++it1)
67     Записывает в UEArray[i++] значение *reinterpret_cast<const T2*>(&*it1)
70 Иначе
70   Если (Alpha >= 1.0 - TNumericLimits<float>::Min())
72     Цикл — for (typename pxr::VtArray<T1>::const_iterator it2 = VtArray2.cbegin(), itEnd2 = VtArray2.end(); it2 != itEnd2; ++it2)
76       Записывает в UEArray[i++] значение *reinterpret_cast<const T2*>(&*it2)
79   Иначе
81     Цикл — for (typename pxr::VtArray<T1>::const_iterator it1 = VtArray1.cbegin(), itEnd1 = VtArray1.end(), it2 = VtArray2.cbegin(), itEnd2 = VtArray2.cend(); it1 != itEnd1 && it2 != itEnd2; ++it1, ++it2)
86       Записывает в UEArray[i++] значение (1.0 - Alpha) * *reinterpret_cast<const T2*>(&*it1) + Alpha * *reinterpret_cast<const T2*>(&*it2)
```

<a id="sym-218607"></a>

## UE::ChaosCachingUSDUtil::Private::SaveStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 93 · prototype

```
void UE::ChaosCachingUSDUtil::Private::SaveStage(const pxr::UsdStageRefPtr & Stage,const pxr::UsdTimeCode & FirstFrame,const pxr::UsdTimeCode & LastFrame)
```

[Разбор связанной реализации](symbols-0219.md#sym-218597)

<a id="sym-218608"></a>

## UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 94 · prototype

```
void UE::ChaosCachingUSDUtil::Private::DefineAncestorTransforms(pxr::UsdStageRefPtr & Stage,const pxr::SdfPath & PrimPath)
```

[Разбор связанной реализации](symbols-0219.md#sym-218598)

<a id="sym-218609"></a>

## UE::ChaosCachingUSDUtil::Private::ComputeExtent

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 95 · prototype

```
void UE::ChaosCachingUSDUtil::Private::ComputeExtent(const pxr::VtArray<pxr::GfVec3f> & Points,pxr::VtVec3fArray & Extent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218599)

<a id="sym-218610"></a>

## UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 96 · prototype

```
bool UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform(pxr::UsdPrim & Prim,const pxr::GfMatrix4d & PrimXf,const pxr::VtArray<pxr::GfVec3f> & Points,const pxr::VtArray<pxr::GfVec3f> & Vels,const pxr::UsdTimeCode & Time=pxr::UsdTimeCode::Default ())
```

[Разбор связанной реализации](symbols-0219.md#sym-218600)

<a id="sym-218611"></a>

## UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 97 · prototype

```
bool UE::ChaosCachingUSDUtil::Private::SetPointsExtentAndPrimXform(pxr::UsdPrim & Prim,const pxr::GfMatrix4d & PrimXf,const pxr::VtArray<pxr::GfVec3f> & Points,const pxr::UsdTimeCode & Time=pxr::UsdTimeCode::Default ())
```

[Разбор связанной реализации](symbols-0219.md#sym-218601)

<a id="sym-218612"></a>

## UE::ChaosCachingUSDUtil::Private::SetActivations

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 98 · prototype

```
bool UE::ChaosCachingUSDUtil::Private::SetActivations(pxr::UsdPrim & Prim,const pxr::VtArray<float> & Activations,const pxr::UsdTimeCode & Time)
```

[Разбор связанной реализации](symbols-0219.md#sym-218602)

<a id="sym-218613"></a>

## UE::ChaosCachingUSDUtil::Private::DeletePointsInTimeRange

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 99 · prototype

```
bool UE::ChaosCachingUSDUtil::Private::DeletePointsInTimeRange(pxr::UsdPrim & Prim,float StartTime,float EndTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218603)

<a id="sym-218614"></a>

## UE::ChaosCachingUSDUtil::Private::DeleteUsdAttributeInTimeRange

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Private/ChaosCachingUSD/Util.h, строка 100 · prototype

```
bool UE::ChaosCachingUSDUtil::Private::DeleteUsdAttributeInTimeRange(pxr::UsdAttribute Attribute,float StartTime,float EndTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218604)

<a id="sym-218615"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Module.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosCacheUSD,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-218616"></a>

## FChaosCachingUSDModule::StartupModule

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Module.h, строка 15 · prototype

```
void FChaosCachingUSDModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface API
```

<a id="sym-218617"></a>

## UE::ChaosCachingUSD::ValuesDiffer

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 21 · function

```
bool UE::ChaosCachingUSD::ValuesDiffer(const pxr::VtArray<pxr::GfVec3f> & A,const pxr::VtArray<pxr::GfVec3f> & B,const float Tolerance=1.0e-8,const uint64 stride=1)
```

AST · строки 21–33

```
23 Если (A.size() != B.size())
23   Возвращает true
24 Цикл — for (size_t i = 0; i < A.size(); i += stride)
26   Цикл — for (size_t j = 0; j < 3; j++)
28     Если (!FMath::IsNearlyEqual(A[i][j], B[i][j], Tolerance))
29       Возвращает true
32 Возвращает false
```

<a id="sym-218618"></a>

## UE::ChaosCachingUSD::NewStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 36 · prototype

```
bool UE::ChaosCachingUSD::NewStage(const FString & StageName,UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0219.md#sym-218536)

Комментарий исходника

```
Create a new stage, resident in the USD stage cache.
```

<a id="sym-218619"></a>

## UE::ChaosCachingUSD::OpenStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 38 · prototype

```
bool UE::ChaosCachingUSD::OpenStage(const FString & StageName,UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0219.md#sym-218537)

Комментарий исходника

```
Opens an existing stage, resident in the USD stage cache.
```

<a id="sym-218620"></a>

## UE::ChaosCachingUSD::SaveStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 41 · prototype

```
bool UE::ChaosCachingUSD::SaveStage(UE::FUsdStage & Stage,const double FirstFrame,const double LastFrame)
```

[Разбор связанной реализации](symbols-0219.md#sym-218538)

Комментарий исходника

```
Save the stage and update the frame range (if not -DBL_MAX).
```

<a id="sym-218621"></a>

## UE::ChaosCachingUSD::CloseStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 44 · prototype

```
bool UE::ChaosCachingUSD::CloseStage(const UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0219.md#sym-218539)

Комментарий исходника

```
Close and remove a stage from the USD stage cache.
```

<a id="sym-218622"></a>

## UE::ChaosCachingUSD::CloseStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 45 · prototype

```
bool UE::ChaosCachingUSD::CloseStage(const FString & StageName)
```

[Разбор связанной реализации](symbols-0219.md#sym-218540)

<a id="sym-218623"></a>

## UE::ChaosCachingUSD::GenerateValueClipStageNames

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 62 · prototype

```
void UE::ChaosCachingUSD::GenerateValueClipStageNames(const FString & ParentName,FString & TopologyName,FString & TimeVaryingTemplate)
```

[Разбор связанной реализации](symbols-0219.md#sym-218541)

<a id="sym-218624"></a>

## UE::ChaosCachingUSD::GenerateValueClipTimeVaryingStageName

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 65 · prototype

```
FString UE::ChaosCachingUSD::GenerateValueClipTimeVaryingStageName(const FString & TimeVaryingTemplate,const double Time)
```

[Разбор связанной реализации](symbols-0219.md#sym-218542)

<a id="sym-218625"></a>

## UE::ChaosCachingUSD::NewValueClipsStages

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 69 · prototype

```
bool UE::ChaosCachingUSD::NewValueClipsStages(const FString & ParentStageName,const FString & TopologyStageName,UE::FUsdStage & ParentStage,UE::FUsdStage & TopologyStage)
```

[Разбор связанной реализации](symbols-0219.md#sym-218543)

<a id="sym-218626"></a>

## UE::ChaosCachingUSD::NewValueClipsFrameStage

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 76 · prototype

```
bool UE::ChaosCachingUSD::NewValueClipsFrameStage(const FString & TimeVaryingStageTemplate,const double Time,FString & FrameStageName,UE::FUsdStage & FrameStage)
```

[Разбор связанной реализации](symbols-0219.md#sym-218544)

<a id="sym-218627"></a>

## UE::ChaosCachingUSD::InitValueClipsTemplate

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 96 · prototype

```
bool UE::ChaosCachingUSD::InitValueClipsTemplate(UE::FUsdStage & ParentStage,UE::FUsdStage & TopologyStage,const FString & ParentStageName,const FString & TopologyStageName,const FString & TimeVaryingStageTemplate,const TArray<FString> & PrimPaths,const double StartTime,const double EndTime,const double Stride)
```

[Разбор связанной реализации](symbols-0219.md#sym-218545)

<a id="sym-218628"></a>

## UE::ChaosCachingUSD::InitValueClipsTemplate

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 108 · prototype

```
bool UE::ChaosCachingUSD::InitValueClipsTemplate(const FString & ParentStageName,const FString & TopologyStageName,const FString & TimeVaryingStageTemplate,const TArray<FString> & PrimPaths,const double StartTime,const double EndTime,const double Stride)
```

[Разбор связанной реализации](symbols-0219.md#sym-218546)

<a id="sym-218629"></a>

## UE::ChaosCachingUSD::WriteTetMesh

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 121 · prototype

```
bool UE::ChaosCachingUSD::WriteTetMesh(UE::FUsdStage & Stage,const FString & PrimPath,const FManagedArrayCollection & Collection,const int32 StructureIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0219.md#sym-218547)

Комментарий исходника

```
Define \c UEUsdGeomTetMesh at \c PrimPath with ancenstor transforms, and authors points at
usd "default" time from tet mesh \p StructureIndex (or all if \c INDEX_NONE) from \c Collection.
```

<a id="sym-218630"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 128 · prototype

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const FManagedArrayCollection & Collection,const int32 StructureIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0219.md#sym-218549)

Комментарий исходника

```
Define \c UsdGeomPointBased at \c PrimPath with ancestor transforms, and author points at 
\p Time (or usd "default" time if \c -DBL_MAX) from \p Collection vertices from geometry 
\p StructureIndex (or all if \c StructureIndex == \c INDEX_NONE).
```

<a id="sym-218631"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 130 · prototype

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<pxr::GfVec3f> & VtPoints,pxr::VtArray<pxr::GfVec3f> & VtVels)
```

[Разбор связанной реализации](symbols-0219.md#sym-218548)

Комментарий исходника

```
Write points and velocities to \c UsdGeomPointBased at \c PrimPath.
```

<a id="sym-218632"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 132 · prototype

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const TArray<Chaos::TVector<float,3>> & Points,const TArray<Chaos::TVector<float,3>> & Vels)
```

[Разбор связанной реализации](symbols-0219.md#sym-218550)

Комментарий исходника

```
Copy \p Points and \p Vels to \c VtArray (with USD memory allocator), then write to USD stage.
```

<a id="sym-218633"></a>

## UE::ChaosCachingUSD::WritePoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 135 · prototype

```
bool UE::ChaosCachingUSD::WritePoints(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const TArray<Chaos::TVector<float,3>> & Points,const TArray<Chaos::TVector<float,3>> & Vels,const Chaos::FRange & PointsRange)
```

[Разбор связанной реализации](symbols-0219.md#sym-218551)

Комментарий исходника

```
Copy \p Points and \p Vels within the specified indices range to \c VtArray (with USD memory allocator), then write to USD stage.
```

<a id="sym-218634"></a>

## UE::ChaosCachingUSD::WriteActivations

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 137 · prototype

```
bool UE::ChaosCachingUSD::WriteActivations(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<float> & VtActivations)
```

[Разбор связанной реализации](symbols-0219.md#sym-218552)

<a id="sym-218635"></a>

## UE::ChaosCachingUSD::WriteActivations

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 138 · prototype

```
bool UE::ChaosCachingUSD::WriteActivations(UE::FUsdStage & Stage,const FString & PrimPath,const double Time,const TArray<float> & Activations,const Chaos::FRange & PointsRange)
```

[Разбор связанной реализации](symbols-0219.md#sym-218553)

<a id="sym-218636"></a>

## UE::ChaosCachingUSD::ReadTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 141 · prototype

```
bool UE::ChaosCachingUSD::ReadTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,TArray<double> & TimeSamples)
```

[Разбор связанной реализации](symbols-0219.md#sym-218554)

Комментарий исходника

```
Get time samples for an attribute.
```

<a id="sym-218637"></a>

## UE::ChaosCachingUSD::ReadTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 143 · prototype

```
bool UE::ChaosCachingUSD::ReadTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,TArray<double> & TimeSamples)
```

[Разбор связанной реализации](symbols-0219.md#sym-218556)

Комментарий исходника

```
Get time samples for the points attribute.
```

<a id="sym-218638"></a>

## UE::ChaosCachingUSD::GetNumTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 144 · prototype

```
uint64 UE::ChaosCachingUSD::GetNumTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName)
```

[Разбор связанной реализации](symbols-0219.md#sym-218555)

<a id="sym-218639"></a>

## UE::ChaosCachingUSD::GetPointsAttrName

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 146 · prototype

```
FString UE::ChaosCachingUSD::GetPointsAttrName()
```

[Разбор связанной реализации](symbols-0219.md#sym-218557)

<a id="sym-218640"></a>

## UE::ChaosCachingUSD::GetVelocityAttrName

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 147 · prototype

```
FString UE::ChaosCachingUSD::GetVelocityAttrName()
```

[Разбор связанной реализации](symbols-0219.md#sym-218558)

<a id="sym-218641"></a>

## UE::ChaosCachingUSD::GetBracketingTimeSamples

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 148 · prototype

```
bool UE::ChaosCachingUSD::GetBracketingTimeSamples(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,const double TargetTime,double * Lower,double * Upper)
```

[Разбор связанной реализации](symbols-0219.md#sym-218559)

<a id="sym-218642"></a>

## UE::ChaosCachingUSD::ReadPoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 151 · prototype

```
bool UE::ChaosCachingUSD::ReadPoints(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrPath,const double Time,pxr::VtArray<pxr::GfVec3f> & Points)
```

[Разбор связанной реализации](symbols-0219.md#sym-218560)

Комментарий исходника

```
Get points from an attribute. Default time is used if \p Time is \c -DBL_MAX.
```

<a id="sym-218643"></a>

## UE::ChaosCachingUSD::ReadPoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 152 · prototype

```
bool UE::ChaosCachingUSD::ReadPoints(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrPath,const double Time,TArray<Chaos::TVector<Chaos::FRealSingle,3>> & Points)
```

[Разбор связанной реализации](symbols-0219.md#sym-218561)

<a id="sym-218644"></a>

## UE::ChaosCachingUSD::ReadPoints

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 155 · prototype

```
bool UE::ChaosCachingUSD::ReadPoints(const UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<pxr::GfVec3f> & Points,pxr::VtArray<pxr::GfVec3f> & VtVels)
```

[Разбор связанной реализации](symbols-0219.md#sym-218562)

Комментарий исходника

```
Get points from the points attribute. Default time is used if \p Time is \c -DBL_MAX.
```

<a id="sym-218645"></a>

## UE::ChaosCachingUSD::ReadMuscleActivation

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 157 · prototype

```
bool UE::ChaosCachingUSD::ReadMuscleActivation(const UE::FUsdStage & Stage,const FString & PrimPath,const FString & AttrName,const double Time,pxr::VtArray<float> & VtActivations)
```

[Разбор связанной реализации](symbols-0219.md#sym-218563)

<a id="sym-218646"></a>

## UE::ChaosCachingUSD::ReadMuscleActivation

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 158 · prototype

```
bool UE::ChaosCachingUSD::ReadMuscleActivation(const UE::FUsdStage & Stage,const FString & PrimPath,const double Time,pxr::VtArray<float> & VtActivations)
```

[Разбор связанной реализации](symbols-0219.md#sym-218564)

<a id="sym-218647"></a>

## UE::ChaosCachingUSD::DeletePointsInTimeRange

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/Public/ChaosCachingUSD/Operations.h, строка 160 · prototype

```
bool UE::ChaosCachingUSD::DeletePointsInTimeRange(UE::FUsdStage & Stage,const FString & PrimPath,const double StartTime,const double EndTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218565)

<a id="sym-218648"></a>

## FChaosDataflowSolverModule::StartupModule

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolver.cpp, строка 7 · function

```
void FChaosDataflowSolverModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-218649"></a>

## FChaosDataflowSolverModule::ShutdownModule

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolver.cpp, строка 11 · function

```
void FChaosDataflowSolverModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-218650"></a>

## AChaosDataflowSolverActor::AChaosDataflowSolverActor

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 33 · function

```
AChaosDataflowSolverActor::AChaosDataflowSolverActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–40

```
34 Инициализирует — : Super(ObjectInitializer)
36 Записывает в PrimaryActorTick.bCanEverTick значение true
37 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение false
38 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
39 Записывает в PrimaryActorTick.TickGroup значение TG_PrePhysics
```

<a id="sym-218651"></a>

## AChaosDataflowSolverActor::BeginPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 42 · function

```
void AChaosDataflowSolverActor::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Super::BeginPlay()
```

<a id="sym-218652"></a>

## AChaosDataflowSolverActor::EndPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 47 · function

```
void AChaosDataflowSolverActor::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

AST · строки 47–84

```
49 Вызывает Super::EndPlay(ReasonEnd)
51 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
52   Если (SolverContext)
54     Если (FRigidPhysicsSceneDataflowState* State = SolverContext->GetRigidState())
56       Если (UE::Physics::FRigidContextGameRW Context = State->Handle.LockRW())
58         Перебор — for (TWeakObjectPtr<UPrimitiveComponent> WeakComponent : RegisteredComponents)
60           Если (UPrimitiveComponent* Component = WeakComponent.Get())
62             Объявляет — URigidAssetUserData* RigidData = Component->GetAssetUserData<URigidAssetUserData>();
63             Если (RigidData)
65               Перебор — for (UE::Physics::FRigidBodyHandle& Handle : RigidData->Bodies)
67                 Вызывает Context->DestroyBody(Handle.Pin(Context))
71             Вызывает Component->RemoveUserDataOfClass(URigidAssetUserData::StaticClass())
75         Вызывает RegisteredComponents.Empty()
78       Объявляет — UE::Physics::FRigidPhysicsService& Service = UE::Physics::FRigidPhysicsService::GetInstance();
79       Вызывает Service.DestroyScene(State->Handle)
```

<a id="sym-218653"></a>

## AChaosDataflowSolverActor::BuildSimulationProxy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 86 · function

```
void AChaosDataflowSolverActor::BuildSimulationProxy()
```

AST · строки 86–89

```
87 Пустое тело функции.
```

<a id="sym-218654"></a>

## AChaosDataflowSolverActor::ResetSimulationProxy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 90 · function

```
void AChaosDataflowSolverActor::ResetSimulationProxy()
```

AST · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-218655"></a>

## AChaosDataflowSolverActor::WriteToSimulation

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 94 · function

```
void AChaosDataflowSolverActor::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-218656"></a>

## AChaosDataflowSolverActor::ReadFromSimulation

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 97 · function

```
void AChaosDataflowSolverActor::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 97–100

```
98 Пустое тело функции.
```

<a id="sym-218657"></a>

## AChaosDataflowSolverActor::Tick

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 102 · function

```
void AChaosDataflowSolverActor::Tick(float DeltaTime)
```

AST · строки 102–188

```
104 Вызывает Super::Tick(DeltaTime)
106 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
107   Если (SolverContext && SimulationAsset.DataflowAsset)
109     Если (FRigidPhysicsSceneDataflowState* State = SolverContext->GetRigidState())
111       Если (UE::Physics::FRigidContextGameRW Context = State->Handle.LockRW())
113         Перебор — for (TWeakObjectPtr<UPrimitiveComponent> WeakComponent: RegisteredComponents)
115           Если (UPrimitiveComponent* Component = WeakComponent.Get())
118             Объявляет — bool bBasicType = !Component->IsA<UInstancedStaticMeshComponent>() && !Component->IsA<ULandscapeHeightfieldCollisionComponent>() && !Component->IsA<USkeletalMeshComponent>();
120             Объявляет — URigidAssetUserData* RigidData = Component->GetAssetUserData<URigidAssetUserData>();
121             Если (bBasicType && RigidData && RigidData->Bodies.Num() > 0)
123               Если (UE::Physics::TRigidBodyPtr<UE::Physics::FRigidContextGameRW> BodyPtr = RigidData->Bodies[0].Pin(Context))
125                 Объявляет — FTransform Transform = Component->GetComponentToWorld();
127                 Если (!BodyPtr->GetTransform().EqualsNoScale(Transform))
129                   Если (BodyPtr->IsKinematic())
131                     Вызывает BodyPtr->SetKinematicTarget(Transform)
133                   Иначе
135                     Вызывает BodyPtr->UpdateTransform(Transform)
145       Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = SimulationAsset.DataflowAsset->GetDataflowGraph())
147         Объявляет — const TArray<UE::Dataflow::FGraph::FNodeSharedPtr>& Array = DataflowGraph->GetFilteredNodes(FSceneSimulationTerminalDataflowNode::StaticType());
149         Вызывает SolverContext->SetTimingInfos(DeltaTime, 0)
150         Вызывает SolverContext->ClearAllData()
152         Перебор — for (const TSharedPtr<FDataflowNode>& ExecutionNode : Array)
154           Вызывает SolverContext->Evaluate(ExecutionNode.Get(), nullptr)
158       Если (UE::Physics::FRigidContextGameRO Context = State->Handle.LockRO())
160         Перебор — for (TWeakObjectPtr<UPrimitiveComponent> WeakComponent : RegisteredComponents)
162           Если (UPrimitiveComponent* Component = WeakComponent.Get())
164             Если (URigidAssetUserData* RigidData = Component->GetAssetUserData<URigidAssetUserData>())
166               Если (UInstancedStaticMeshComponent* InstComponent = Cast<UInstancedStaticMeshComponent>(Component))
169               Иначе
169                 Если (ULandscapeHeightfieldCollisionComponent* LandscapeComponent = Cast<ULandscapeHeightfieldCollisionComponent>(Component))
172                 Иначе
172                   Если (USkeletalMeshComponent* SkelComponent = Cast<USkeletalMeshComponent>(Component))
174                     Вызывает SkeletalRigidComponentInterface::OnSolverEndFrame(SkelComponent, State->Handle, RigidData->Bodies)
176                   Иначе
178                     Вызывает PrimitiveRigidComponentInterface::OnSolverEndFrame(Component, State->Handle, RigidData->Bodies)
```

<a id="sym-218658"></a>

## AChaosDataflowSolverActor::SetSolverActive

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 190 · function

```
void AChaosDataflowSolverActor::SetSolverActive(bool bActive)
```

AST · строки 190–193

```
191 Пустое тело функции.
```

<a id="sym-218659"></a>

## AChaosDataflowSolverActor::PostInitializeComponents

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 195 · function

```
void AChaosDataflowSolverActor::PostInitializeComponents()
```

AST · строки 195–223

```
197 Вызывает Super::PostInitializeComponents()
199 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
200   Если (SimulationAsset.DataflowAsset)
202     Объявляет — const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = SimulationAsset.DataflowAsset->GetDataflowGraph();
204     Если (DataflowGraph)
206       Записывает в SolverContext значение MakeUnique<UE::Dataflow::FDataflowSimulationContext>(SimulationAsset.DataflowAsset)
208       Вызывает SolverContext->SetRigidSceneName(GetName())
210       Объявляет — const TArray<UE::Dataflow::FGraph::FNodeSharedPtr>& Array = DataflowGraph->GetFilteredNodes(FRigidSceneSetupTerminalDataflowNode::StaticType());
212       Если (!Array.IsEmpty())
214         Перебор — for (const TSharedPtr<FDataflowNode>& ExecutionNode : Array)
216           Вызывает SolverContext->Evaluate(ExecutionNode.Get(), nullptr)
```

<a id="sym-218660"></a>

## AChaosDataflowSolverActor::RegisterPhysicsComponent

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 225 · function

```
void AChaosDataflowSolverActor::RegisterPhysicsComponent(UPrimitiveComponent * Component)
```

AST · строки 225–260

```
228 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
229   Если (!Component || !SolverContext)
231     Завершает вызов без значения
234   Если (FRigidPhysicsSceneDataflowState* State = SolverContext->GetRigidState())
236     Объявляет — URigidAssetUserData* Data = NewObject<URigidAssetUserData>(Component, NAME_None, RF_Transient);
238     Если (UInstancedStaticMeshComponent* InstComponent = Cast<UInstancedStaticMeshComponent>(Component))
240       Вызывает InstancedRigidComponentInterface::OnCreateSolverBodies(InstComponent, State->Handle, Data->Bodies)
242     Иначе
242       Если (ULandscapeHeightfieldCollisionComponent* LandscapeComponent = Cast<ULandscapeHeightfieldCollisionComponent>(Component))
245       Иначе
245         Если (USkeletalMeshComponent* SkelComponent = Cast<USkeletalMeshComponent>(Component))
247           Вызывает SkeletalRigidComponentInterface::OnCreateSolverBodies(SkelComponent, State->Handle, Data->Bodies)
249         Иначе
251           Вызывает PrimitiveRigidComponentInterface::OnCreateSolverBodies(Component, State->Handle, Data->Bodies)
254     Вызывает Component->AddAssetUserData(Data)
256     Вызывает RegisteredComponents.Add(Component)
```

<a id="sym-218661"></a>

## AChaosDataflowSolverActor::UnregisterPhysicsComponent

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosDataflowSolverActor.cpp, строка 262 · function

```
void AChaosDataflowSolverActor::UnregisterPhysicsComponent(UPrimitiveComponent * Component)
```

AST · строки 262–295

```
265 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
266   Если (!Component || !SolverContext)
268     Завершает вызов без значения
271   Объявляет — int32 Index = RegisteredComponents.Find(Component);
273   Если (Index != INDEX_NONE)
275     Если (FRigidPhysicsSceneDataflowState* State = SolverContext->GetRigidState())
277       Если (UE::Physics::FRigidContextGameRW Context = State->Handle.LockRW())
279         Объявляет — URigidAssetUserData* RigidData = Component->GetAssetUserData<URigidAssetUserData>();
280         Если (RigidData)
282           Перебор — for (UE::Physics::FRigidBodyHandle& Handle : RigidData->Bodies)
284             Вызывает Context->DestroyBody(Handle.Pin(Context))
288         Вызывает Component->RemoveUserDataOfClass(URigidAssetUserData::StaticClass())
289         Вызывает RegisteredComponents.RemoveAtSwap(Index)
```

<a id="sym-218662"></a>

## UChaosSolverBindingComponent::UChaosSolverBindingComponent

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 22 · function

```
UChaosSolverBindingComponent::UChaosSolverBindingComponent()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-218663"></a>

## UChaosSolverBindingComponent::BeginDestroy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 26 · function

```
void UChaosSolverBindingComponent::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Super::BeginDestroy()
```

<a id="sym-218664"></a>

## UChaosSolverBindingComponent::BeginPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 31 · function

```
void UChaosSolverBindingComponent::BeginPlay()
```

AST · строки 31–55

```
33 Вызывает Super::BeginPlay()
34 Если (AActor* Owner = GetOwner())
36   Объявляет — TSet<UActorComponent*> Components = Owner->GetComponents();
38   Перебор — for (UActorComponent* Component : Components)
40     Если (TObjectPtr<UPrimitiveComponent> SimulatingComponent = Cast<UPrimitiveComponent>(Component))
42       Если (SimulationActor)
44         Вызывает SimulationActor->RegisterPhysicsComponent(SimulatingComponent)
46         Если (!bKeepKinematicInOriginal)
48           Вызывает Component->DestroyPhysicsState()
```

<a id="sym-218665"></a>

## UChaosSolverBindingComponent::EndPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 57 · function

```
void UChaosSolverBindingComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 57–76

```
59 Вызывает Super::EndPlay(EndPlayReason)
61 Если (AActor* Owner = GetOwner())
63   Объявляет — TSet<UActorComponent*> Components = Owner->GetComponents();
65   Перебор — for (UActorComponent* Component : Components)
67     Если (TObjectPtr<UPrimitiveComponent> SimulatingComponent = Cast<UPrimitiveComponent>(Component))
69       Если (SimulationActor)
71         Вызывает SimulationActor->UnregisterPhysicsComponent(SimulatingComponent)
```

<a id="sym-218666"></a>

## UChaosSolverBindingComponent::OnRegister

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 79 · function

```
void UChaosSolverBindingComponent::OnRegister()
```

Передаёт управление Super::OnRegister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Super::OnRegister()
```

<a id="sym-218667"></a>

## UChaosSolverBindingComponent::OnUnregister

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 84 · function

```
void UChaosSolverBindingComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Super::OnUnregister()
```

<a id="sym-218668"></a>

## UChaosSolverBindingComponent::BindWorldDelegates

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 90 · function

```
void UChaosSolverBindingComponent::BindWorldDelegates()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-218669"></a>

## UChaosSolverBindingComponent::HandlePostWorldInitialization

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/ChaosSolverBindingComponent.cpp, строка 94 · function

```
void UChaosSolverBindingComponent::HandlePostWorldInitialization(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-218670"></a>

## InstancedRigidComponentInterface::OnCreateSolverBodies

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/RigidComponents/InstancedRigidComponentInterface.h, строка 22 · function

```
void InstancedRigidComponentInterface::OnCreateSolverBodies(UInstancedStaticMeshComponent * Component,UE::Physics::FRigidSceneHandle & SceneHandle,TArray<UE::Physics::FRigidBodyHandle> & OutBodies)
```

AST · строки 22–88

```
24 Объявляет — using namespace Chaos;
25 Объявляет — AActor* Owner = Component->GetOwner();
27 Объявляет — const TArray<FBodyInstance*>& OriginalBodies = Component->GetInstanceBodies();
29 Цикл — for (int i = 0; i < OriginalBodies.Num(); i++)
31   Если (const FBodyInstance* OriginalBody = OriginalBodies[i])
33     Если (UBodySetup* BodySetup = OriginalBody->GetBodySetup())
35       Если (UE::Physics::FRigidContextGameRW Context = SceneHandle.LockRW())
37         Объявляет — UE::Physics::FRigidBodyHandle Body = Context->CreateBody(UE::Physics::FRigidDebugName(OriginalBody->GetBodyDebugName()), UE::Physics::ERigidMovementType::Static);
39         Если (UE::Physics::TRigidBodyPtr<UE::Physics::FRigidContextGameRW> BodyPtr = Body.Pin(Context))
41           Объявляет — FTransform Transform = FTransform::Identity;
43           Вызывает Component->GetInstanceTransform(i, Transform, true)
45           Объявляет — FBodyCollisionData BodyCollisionData;
46           Вызывает OriginalBody->BuildBodyFilterData(BodyCollisionData.CollisionFilterData)
47           Вызывает FBodyInstance::BuildBodyCollisionFlags(BodyCollisionData.CollisionFlags, OriginalBody->GetCollisionEnabled(), BodySetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple)
49           Объявляет — TArray<FPhysicalMaterialMaskParams> OutPhysMaterialMasks;
51           Объявляет — FGeometryAddParams AddParams;
52           Записывает в AddParams.bDoubleSided значение OriginalBody->GetBodySetup()->bDoubleSidedGeometry
53           Записывает в AddParams.CollisionData значение BodyCollisionData
54           Записывает в AddParams.CollisionTraceType значение BodySetup->GetCollisionTraceFlag()
55           Записывает в AddParams.SimpleMaterial значение OriginalBody->GetSimplePhysicalMaterial()
56           Записывает в AddParams.ComplexMaterials значение TArrayView<UPhysicalMaterial*>(OriginalBody->GetComplexPhysicalMaterials(OutPhysMaterialMasks))
57           Записывает в AddParams.ComplexMaterialMasks значение TArrayView<FPhysicalMaterialMaskParams>(OutPhysMaterialMasks)
58           Записывает в AddParams.Scale значение Transform.GetScale3D()
59           Записывает в AddParams.LocalTransform значение FTransform::Identity
60           Записывает в AddParams.WorldTransform значение Transform
61           Записывает в AddParams.Geometry значение &BodySetup->AggGeom
62           Записывает в AddParams.TriMeshGeometries значение MakeArrayView(BodySetup->TriMeshGeometries)
64           Объявляет — TArray<Chaos::FImplicitObjectPtr> Geoms;
65           Объявляет — Chaos::FShapesArray Shapes;
66           Вызывает ChaosInterface::CreateGeometry(AddParams, Geoms, Shapes)
68           Объявляет — const int32 NumShapes = Shapes.Num();
70           Цикл — for (int32 ShapeIndex = 0; ShapeIndex < NumShapes; ShapeIndex++)
72             Вызывает BodyPtr->CreateShape(MoveTemp(Shapes[ShapeIndex]))
75           Вызывает BodyPtr->InitTransform(Transform)
77           Вызывает BodyPtr->SetMass(OriginalBody->GetBodyMass())
78           Вызывает BodyPtr->SetInertia(OriginalBody->GetBodyInertiaTensor() * OriginalBody->InertiaTensorScale)
80           Вызывает BodyPtr->Activate()
83         Вызывает OutBodies.Add(Body)
```

<a id="sym-218671"></a>

## PrimitiveRigidComponentInterface::OnCreateSolverBodies

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/RigidComponents/PrimitiveRigidComponentInterface.h, строка 22 · function

```
void PrimitiveRigidComponentInterface::OnCreateSolverBodies(UPrimitiveComponent * Component,UE::Physics::FRigidSceneHandle & SceneHandle,TArray<UE::Physics::FRigidBodyHandle> & OutBodies)
```

AST · строки 22–95

```
24 Объявляет — using namespace Chaos;
25 Объявляет — AActor* Owner = Component->GetOwner();
27 Если (FBodyInstance* OriginalBody = Component->GetBodyInstance())
29   Если (UBodySetup* BodySetup = OriginalBody->GetBodySetup())
31     Если (UE::Physics::FRigidContextGameRW Context = SceneHandle.LockRW())
33       Объявляет — UE::Physics::ERigidMovementType MovementType;
35       Если (!OriginalBody->IsNonKinematic())
37         Записывает в MovementType значение UE::Physics::ERigidMovementType::Kinematic
39       Иначе
41         Записывает в MovementType значение UE::Physics::ERigidMovementType::Dynamic
44       Объявляет — UE::Physics::FRigidBodyHandle Body = Context->CreateBody(UE::Physics::FRigidDebugName(Component->GetName()), MovementType);
46       Если (UE::Physics::TRigidBodyPtr<UE::Physics::FRigidContextGameRW> BodyPtr = Body.Pin(Context))
48         Объявляет — FTransform Transform = OriginalBody->GetUnrealWorldTransform();
50         Объявляет — FBodyCollisionData BodyCollisionData;
51         Вызывает OriginalBody->BuildBodyFilterData(BodyCollisionData.CollisionFilterData)
52         Вызывает FBodyInstance::BuildBodyCollisionFlags(BodyCollisionData.CollisionFlags, OriginalBody->GetCollisionEnabled(), BodySetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple)
54         Объявляет — TArray<FPhysicalMaterialMaskParams> OutPhysMaterialMasks;
56         Объявляет — FGeometryAddParams AddParams;
57         Записывает в AddParams.bDoubleSided значение OriginalBody->GetBodySetup()->bDoubleSidedGeometry
58         Записывает в AddParams.CollisionData значение BodyCollisionData
59         Записывает в AddParams.CollisionTraceType значение BodySetup->GetCollisionTraceFlag()
60         Записывает в AddParams.SimpleMaterial значение OriginalBody->GetSimplePhysicalMaterial()
61         Записывает в AddParams.ComplexMaterials значение TArrayView<UPhysicalMaterial*>(OriginalBody->GetComplexPhysicalMaterials(OutPhysMaterialMasks))
62         Записывает в AddParams.ComplexMaterialMasks значение TArrayView<FPhysicalMaterialMaskParams>(OutPhysMaterialMasks)
63         Записывает в AddParams.Scale значение Component->GetComponentScale()
64         Записывает в AddParams.LocalTransform значение FTransform::Identity
65         Записывает в AddParams.WorldTransform значение Transform
66         Записывает в AddParams.Geometry значение &BodySetup->AggGeom
67         Записывает в AddParams.TriMeshGeometries значение MakeArrayView(BodySetup->TriMeshGeometries)
69         Объявляет — TArray<Chaos::FImplicitObjectPtr> Geoms;
70         Объявляет — Chaos::FShapesArray Shapes;
71         Вызывает ChaosInterface::CreateGeometry(AddParams, Geoms, Shapes)
73         Объявляет — const int32 NumShapes = Shapes.Num();
75         Цикл — for (int32 ShapeIndex = 0; ShapeIndex < NumShapes; ++ShapeIndex)
77           Вызывает BodyPtr->CreateShape(MoveTemp(Shapes[ShapeIndex]))
80         Вызывает Transform.SetScale3D(FVector(1.0f, 1.0f, 1.0f))
81         Вызывает BodyPtr->InitTransform(Transform)
83         Вызывает BodyPtr->SetMass(OriginalBody->GetBodyMass())
84         Вызывает BodyPtr->SetInertia(OriginalBody->GetBodyInertiaTensor() * OriginalBody->InertiaTensorScale)
86         Вызывает BodyPtr->Activate()
89       Вызывает OutBodies.Add(Body)
91       Вызывает OriginalBody->SetInstanceSimulatePhysics(false)
```

<a id="sym-218672"></a>

## PrimitiveRigidComponentInterface::OnSolverEndFrame

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/RigidComponents/PrimitiveRigidComponentInterface.h, строка 97 · function

```
void PrimitiveRigidComponentInterface::OnSolverEndFrame(UPrimitiveComponent * Component,UE::Physics::FRigidSceneHandle & SceneHandle,TArray<UE::Physics::FRigidBodyHandle> & Bodies)
```

AST · строки 97–124

```
99 Если (Bodies.IsEmpty())
101   Завершает вызов без значения
105 Объявляет — UE::Physics::FRigidBodyHandle BodyHandle = Bodies[0];
107 Если (UE::Physics::FRigidContextGameRO Context = SceneHandle.LockRO())
109   Если (UE::Physics::TRigidBodyPtr<UE::Physics::FRigidContextGameRO> BodyPtr = BodyHandle.Pin(Context))
111     Если (!BodyPtr->IsStatic())
113       Если (!BodyPtr->IsKinematic())
115         Объявляет — FTransform NewTransform = BodyPtr->GetTransform();
117         Объявляет — const FVector DesiredDelta = FTransform::SubtractTranslations(NewTransform, Component->GetComponentTransform());
119         Вызывает Component->MoveComponent(DesiredDelta, NewTransform.GetRotation(), false, NULL, MOVECOMP_SkipPhysicsMove)
```

<a id="sym-218673"></a>

## SkeletalRigidComponentInterface::OnCreateSolverBodies

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/RigidComponents/SkeletalRigidComponentInterface.h, строка 17 · function

```
void SkeletalRigidComponentInterface::OnCreateSolverBodies(USkeletalMeshComponent * Component,UE::Physics::FRigidSceneHandle & SceneHandle,TArray<UE::Physics::FRigidBodyHandle> & OutBodies)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-218674"></a>

## SkeletalRigidComponentInterface::OnSolverEndFrame

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Private/RigidComponents/SkeletalRigidComponentInterface.h, строка 21 · function

```
void SkeletalRigidComponentInterface::OnSolverEndFrame(USkeletalMeshComponent * Component,UE::Physics::FRigidSceneHandle & SceneHandle,TArray<UE::Physics::FRigidBodyHandle> & Bodies)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-218675"></a>

## FChaosDataflowSolverModule::StartupModule

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolver.h, строка 12 · prototype

```
void FChaosDataflowSolverModule::StartupModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218648)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-218676"></a>

## FChaosDataflowSolverModule::ShutdownModule

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolver.h, строка 13 · prototype

```
void FChaosDataflowSolverModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218649)

<a id="sym-218677"></a>

## AChaosDataflowSolverActor::PostInitializeComponents

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 30 · prototype

```
void AChaosDataflowSolverActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0219.md#sym-218659)

<a id="sym-218678"></a>

## AChaosDataflowSolverActor::BeginPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 31 · prototype

```
void AChaosDataflowSolverActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0219.md#sym-218651)

<a id="sym-218679"></a>

## AChaosDataflowSolverActor::EndPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 32 · prototype

```
void AChaosDataflowSolverActor::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

[Разбор связанной реализации](symbols-0219.md#sym-218652)

<a id="sym-218680"></a>

## AChaosDataflowSolverActor::SetSolverActive

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 35 · prototype

```
void AChaosDataflowSolverActor::SetSolverActive(bool bActive)
```

[Разбор связанной реализации](symbols-0219.md#sym-218658)

Комментарий исходника

```
Controls whether the solver is able to simulate particles it controls
```

<a id="sym-218681"></a>

## AChaosDataflowSolverActor::GetSimulationName

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 38 · function

```
FString AChaosDataflowSolverActor::GetSimulationName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает GetName()
```

<a id="sym-218682"></a>

## AChaosDataflowSolverActor::GetSimulationAsset

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 39 · function

```
FDataflowSimulationAsset & AChaosDataflowSolverActor::GetSimulationAsset()
```

Границы Ctags · строки 39–39

```
39 Возвращает SimulationAsset
```

<a id="sym-218683"></a>

## AChaosDataflowSolverActor::GetSimulationAsset

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 40 · function

```
const FDataflowSimulationAsset & AChaosDataflowSolverActor::GetSimulationAsset() const
```

Границы Ctags · строки 40–40

```
40 Возвращает SimulationAsset
```

<a id="sym-218684"></a>

## AChaosDataflowSolverActor::GetSimulationProxy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 41 · function

```
FDataflowSimulationProxy * AChaosDataflowSolverActor::GetSimulationProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-218685"></a>

## AChaosDataflowSolverActor::GetSimulationProxy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 42 · function

```
const FDataflowSimulationProxy * AChaosDataflowSolverActor::GetSimulationProxy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-218686"></a>

## AChaosDataflowSolverActor::BuildSimulationProxy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 43 · prototype

```
void AChaosDataflowSolverActor::BuildSimulationProxy()
```

[Разбор связанной реализации](symbols-0219.md#sym-218653)

<a id="sym-218687"></a>

## AChaosDataflowSolverActor::ResetSimulationProxy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 44 · prototype

```
void AChaosDataflowSolverActor::ResetSimulationProxy()
```

[Разбор связанной реализации](symbols-0219.md#sym-218654)

<a id="sym-218688"></a>

## AChaosDataflowSolverActor::WriteToSimulation

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 45 · prototype

```
void AChaosDataflowSolverActor::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-0219.md#sym-218655)

<a id="sym-218689"></a>

## AChaosDataflowSolverActor::ReadFromSimulation

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 46 · prototype

```
void AChaosDataflowSolverActor::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-0219.md#sym-218656)

<a id="sym-218690"></a>

## AChaosDataflowSolverActor::Tick

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 47 · prototype

```
void AChaosDataflowSolverActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218657)

<a id="sym-218691"></a>

## AChaosDataflowSolverActor::RegisterPhysicsComponent

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 49 · prototype

```
void AChaosDataflowSolverActor::RegisterPhysicsComponent(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0219.md#sym-218660)

<a id="sym-218692"></a>

## AChaosDataflowSolverActor::UnregisterPhysicsComponent

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosDataflowSolverActor.h, строка 50 · prototype

```
void AChaosDataflowSolverActor::UnregisterPhysicsComponent(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0219.md#sym-218661)

<a id="sym-218693"></a>

## UChaosSolverBindingComponent::UChaosSolverBindingComponent

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 20 · prototype

```
UChaosSolverBindingComponent::UChaosSolverBindingComponent()
```

[Разбор связанной реализации](symbols-0219.md#sym-218662)

<a id="sym-218694"></a>

## UChaosSolverBindingComponent::BeginPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 23 · prototype

```
void UChaosSolverBindingComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0219.md#sym-218664)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-218695"></a>

## UChaosSolverBindingComponent::EndPlay

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 24 · prototype

```
void UChaosSolverBindingComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0219.md#sym-218665)

<a id="sym-218696"></a>

## UChaosSolverBindingComponent::BeginDestroy

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 25 · prototype

```
void UChaosSolverBindingComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0219.md#sym-218663)

<a id="sym-218697"></a>

## UChaosSolverBindingComponent::BindWorldDelegates

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 28 · prototype

```
void UChaosSolverBindingComponent::BindWorldDelegates()
```

[Разбор связанной реализации](symbols-0219.md#sym-218668)

<a id="sym-218698"></a>

## UChaosSolverBindingComponent::OnRegister

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 32 · prototype

```
void UChaosSolverBindingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0219.md#sym-218666)

<a id="sym-218699"></a>

## UChaosSolverBindingComponent::OnUnregister

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 33 · prototype

```
void UChaosSolverBindingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0219.md#sym-218667)

<a id="sym-218700"></a>

## UChaosSolverBindingComponent::HandlePostWorldInitialization

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/Public/ChaosSolverBindingComponent.h, строка 37 · prototype

```
void UChaosSolverBindingComponent::HandlePostWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0219.md#sym-218669)

<a id="sym-218701"></a>

## FFractureEditorModule::StartupModule

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditor.cpp, строка 11 · function

```
void FFractureEditorModule::StartupModule()
```

AST · строки 11–22

```
13 Вызывает FFractureEditorStyle::Get()
18 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
20 Вызывает FFractureEditorCommands::Register()
```

<a id="sym-218702"></a>

## FFractureEditorModule::ShutdownModule

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditor.cpp, строка 24 · function

```
void FFractureEditorModule::ShutdownModule()
```

Передаёт управление FFractureEditorCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–31

```
30 Вызывает FFractureEditorCommands::Unregister()
```

<a id="sym-218703"></a>

## FFractureEditorModule::GetToolBarExtensibilityManager

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditor.cpp, строка 34 · function

```
TSharedPtr<FExtensibilityManager> FFractureEditorModule::GetToolBarExtensibilityManager() const
```

AST · строки 34–37

```
36 Возвращает ToolBarExtensibilityManager
```

<a id="sym-218704"></a>

## FFractureEditorCommands::FFractureEditorCommands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.cpp, строка 11 · function

```
FFractureEditorCommands::FFractureEditorCommands()
```

AST · строки 11–14

```
12 Инициализирует — : TCommands<FFractureEditorCommands>("FractureEditor", LOCTEXT("Fracture", "Fracture"), NAME_None, FFractureEditorStyle::StyleName)
13 Пустое тело функции.
```

<a id="sym-218705"></a>

## FFractureEditorCommands::FindToolByName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.cpp, строка 16 · function

```
TSharedPtr<FUICommandInfo> FFractureEditorCommands::FindToolByName(const FString & Name,bool & bFound) const
```

AST · строки 16–29

```
18 Записывает в bFound значение false
19 Перебор — for (const FToolCommandInfo& Command : RegisteredTools)
21   Если (Command.ToolUIName.ToString().Equals(Name, ESearchCase::IgnoreCase) || FTextInspector::GetSourceString(Command.ToolUIName)->Equals(Name, ESearchCase::IgnoreCase))
24     Записывает в bFound значение true
25     Возвращает Command.ToolCommand
28 Возвращает TSharedPtr<FUICommandInfo>()
```

<a id="sym-218706"></a>

## FFractureEditorCommands::RegisterCommands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.cpp, строка 31 · function

```
void FFractureEditorCommands::RegisterCommands()
```

AST · строки 31–65

```
34 Объявляет — auto RegisterCommandInfo = [this](const TSharedPtr<FUICommandInfo>& CommandInfo) -> void { RegisteredTools.Add(FToolCommandInfo{ CommandInfo->GetLabel(), CommandInfo }); };
40 Вызывает UI_COMMAND(ToggleShowBoneColors, "Colors", "Toggle Show Bone Colors", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::B) )
41 Вызывает RegisterCommandInfo(ToggleShowBoneColors)
42 Вызывает UI_COMMAND(ViewUpOneLevel, "ViewUpOneLevel", "View Up One Level", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::W) )
43 Вызывает RegisterCommandInfo(ViewUpOneLevel)
44 Вызывает UI_COMMAND(ViewDownOneLevel, "ViewDownOneLevel", "View Down One Level", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::S) )
45 Вызывает RegisterCommandInfo(ViewDownOneLevel)
46 Вызывает UI_COMMAND(ExplodeMore, "ExplodeMore", "Explode 10% More", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::E) )
47 Вызывает RegisterCommandInfo(ExplodeMore)
48 Вызывает UI_COMMAND(ExplodeLess, "ExplodeLess", "Explode 10% Less", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Q) )
49 Вызывает RegisterCommandInfo(ExplodeLess)
50 Вызывает UI_COMMAND(CancelTool, "CancelTool", "Exit Current Tool Mode", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
51 Вызывает RegisterCommandInfo(CancelTool)
54 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
56   Если (ClassIterator->IsChildOf(UFractureActionTool::StaticClass()) && !ClassIterator->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
58     Объявляет — TSubclassOf<UFractureActionTool> SubclassOf = (*ClassIterator);
59     Объявляет — UFractureActionTool* FractureTool = SubclassOf->GetDefaultObject<UFractureActionTool>();
60     Вызывает FractureTool->RegisterUICommand(this)
61     Вызывает RegisterCommandInfo(FractureTool->GetUICommandInfo())
```

<a id="sym-218707"></a>

## FFractureEditorCommands::RegisterCommands::__anon24f8cb790102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.cpp, строка 35 · function

```
void FFractureEditorCommands::RegisterCommands::__anon24f8cb790102(const TSharedPtr<FUICommandInfo>& CommandInfo)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this]
36 Вызывает RegisteredTools.Add(FToolCommandInfo{ CommandInfo->GetLabel(), CommandInfo })
```

<a id="sym-218708"></a>

## FFractureEditorCommands::FFractureEditorCommands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.h, строка 9 · prototype

```
FFractureEditorCommands::FFractureEditorCommands()
```

[Разбор связанной реализации](symbols-0219.md#sym-218704)

<a id="sym-218709"></a>

## FFractureEditorCommands::RegisterCommands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.h, строка 11 · prototype

```
void FFractureEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0219.md#sym-218706)

<a id="sym-218710"></a>

## FFractureEditorCommands::FindToolByName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorCommands.h, строка 25 · prototype

```
TSharedPtr<FUICommandInfo> FFractureEditorCommands::FindToolByName(const FString & Name,bool & bFound) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218705)

Комментарий исходника

```
Find Tool start-command below by registered name (tool icon name in Mode palette)
```

<a id="sym-218711"></a>

## UFractureEditorMode::UFractureEditorMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 49 · function

```
UFractureEditorMode::UFractureEditorMode()
```

AST · строки 49–57

```
51 Записывает в Info значение FEditorModeInfo( EM_FractureEditorModeId, LOCTEXT("FractureToolsEditorModeName", "Fracture"), FSlateIcon("FractureEditorStyle", "LevelEditor.FractureMode", "LevelEditor.FractureMode.Small"), true, 6000)
```

<a id="sym-218712"></a>

## UFractureEditorMode::~UFractureEditorMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 59 · function

```
UFractureEditorMode::~UFractureEditorMode()
```

AST · строки 59–62

```
60 Пустое тело функции.
```

<a id="sym-218713"></a>

## UFractureEditorMode::Enter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 64 · function

```
void UFractureEditorMode::Enter()
```

AST · строки 64–96

```
66 Вызывает Super::Enter()
68 Вызывает GEditor->RegisterForUndo(this)
70 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
71 Вызывает LevelEditorModule.OnActorSelectionChanged().AddUObject(this, &UFractureEditorMode::OnActorSelectionChanged)
73 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddUObject(this, &UFractureEditorMode::HandlePackageReloaded)
75 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(GetInteractiveToolsContext())
78 Вызывает UE::Geometry::RegisterSceneSnappingManager(GetInteractiveToolsContext())
81 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
83 Объявляет — TArray<UObject*> SelectedObjects;
84 Вызывает SelectedActors->GetSelectedObjects(SelectedObjects)
86 Если (FFractureEditorModeToolkit* FractureToolkit = static_cast<FFractureEditorModeToolkit*>(Toolkit.Get()))
88   Вызывает FractureToolkit->SetInitialPalette()
89   Вызывает FractureToolkit->OnHideUnselectedChanged()
92 Вызывает OnActorSelectionChanged(SelectedObjects, false)
94 Вызывает ConfigureRealTimeViewportsOverride(true)
```

<a id="sym-218714"></a>

## UFractureEditorMode::Exit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 98 · function

```
void UFractureEditorMode::Exit()
```

AST · строки 98–128

```
100 Вызывает GEditor->UnregisterForUndo(this)
106 Вызывает UE::Geometry::DeregisterSceneSnappingManager(GetInteractiveToolsContext())
109 Объявляет — TArray<UObject*> SelectedObjects;
110 Вызывает OnActorSelectionChanged(SelectedObjects, false)
112 Если (Toolkit.IsValid())
114   Вызывает static_cast<FFractureEditorModeToolkit*>(Toolkit.Get())->Shutdown()
117 Объявляет — FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
118 Если (LevelEditor)
120   Вызывает LevelEditor->OnActorSelectionChanged().RemoveAll(this)
121   Вызывает LevelEditor->OnMapChanged().RemoveAll( this )
124 Вызывает ConfigureRealTimeViewportsOverride(false)
127 Вызывает Super::Exit()
```

<a id="sym-218715"></a>

## UFractureEditorMode::MatchesContext

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 130 · function

```
bool UFractureEditorMode::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 130–140

```
132 Если (InContext.Context == FractureTransactionContexts::SelectBoneContext)
134   Возвращает true
139 Возвращает true
```

<a id="sym-218716"></a>

## UFractureEditorMode::PostUndo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 142 · function

```
void UFractureEditorMode::PostUndo(bool bSuccess)
```

Передаёт управление OnUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает OnUndoRedo()
```

<a id="sym-218717"></a>

## UFractureEditorMode::PostRedo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 147 · function

```
void UFractureEditorMode::PostRedo(bool bSuccess)
```

Передаёт управление OnUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает OnUndoRedo()
```

<a id="sym-218718"></a>

## UFractureEditorMode::ConfigureRealTimeViewportsOverride

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 152 · function

```
void UFractureEditorMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

AST · строки 152–176

```
154 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
155 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
156 Если (LevelEditor.IsValid())
158   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
159   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
161     Если (ViewportWindow.IsValid())
163       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
164       Объявляет — const FText SystemDisplayName = LOCTEXT("RealtimeOverrideMessage_FractureMode", "Fracture Mode");
165       Если (bEnable)
167         Вызывает Viewport.AddRealtimeOverride(bEnable, SystemDisplayName)
169       Иначе
171         Вызывает Viewport.RemoveRealtimeOverride(SystemDisplayName, false)
```

<a id="sym-218719"></a>

## UFractureEditorMode::Tick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 179 · function

```
void UFractureEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 179–217

```
181 Вызывает Super::Tick(ViewportClient, DeltaTime)
183 Если (!Toolkit.IsValid())
185   Завершает вызов без значения
190 Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
192 Если (FractureToolkit->IsCachedOutlinerGeometryStale(SelectedGeometryComponents))
195   Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> SelectedCompWeakPtr : SelectedGeometryComponents)
197     Если (UGeometryCollectionComponent* SelectedComp = SelectedCompWeakPtr.Get())
199       Объявляет — FScopedColorEdit Edit(SelectedComp);
200       Вызывает Edit.Sanitize()
204   Вызывает RefreshOutlinerWithCurrentSelection()
206   Если (UFractureModalTool* ActiveTool = FractureToolkit->GetActiveTool())
208     Вызывает FractureToolkit->ShutdownActiveTool()
209     Вызывает FractureToolkit->SetActiveTool(ActiveTool)
213 Если (UFractureModalTool* FractureTool = FractureToolkit->GetActiveTool())
215   Вызывает FractureTool->OnTick(DeltaTime)
```

<a id="sym-218720"></a>

## UFractureEditorMode::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 219 · function

```
void UFractureEditorMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 219–248

```
221 Вызывает Super::Render(View, Viewport, PDI)
223 Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
225 Если (UFractureModalTool* FractureTool = FractureToolkit->GetActiveTool())
227   Вызывает FractureTool->Render(View, Viewport, PDI)
230 Вызывает RenderSelectionAsBoxes(View, Viewport, PDI)
234 Если (const UFractureSettings* FractureSettings = GetDefault<UFractureSettings>())
236   Если (FractureSettings->SelectionDisplayMode != EFractureSelectionDisplayMode::Highlight)
238     Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> SelectedCompWeakPtr : SelectedGeometryComponents)
240       Если (UGeometryCollectionComponent* SelectedComp = SelectedCompWeakPtr.Get())
242         Объявляет — FScopedColorEdit EditBoneColor = SelectedComp->EditBoneSelection();
243         Вызывает EditBoneColor.ResetHighlightedBones()
```

<a id="sym-218721"></a>

## UFractureEditorMode::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 250 · function

```
void UFractureEditorMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 250–259

```
252 Вызывает Super::DrawHUD(ViewportClient, Viewport, View, Canvas)
253 Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
255 Если (UFractureModalTool* FractureTool = FractureToolkit->GetActiveTool())
257   Вызывает FractureTool->DrawHUD(ViewportClient, Viewport, View, Canvas)
```

<a id="sym-218722"></a>

## UFractureEditorMode::RenderSelectionAsBoxes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 261 · function

```
void UFractureEditorMode::RenderSelectionAsBoxes(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 261–365

```
264 Объявляет — bool bShouldDisplayBounds = false;
265 Если (const UFractureSettings* FractureSettings = GetDefault<UFractureSettings>())
268   Если (FractureSettings->SelectionDisplayMode == EFractureSelectionDisplayMode::None)
270     Завершает вызов без значения
273   Записывает в bShouldDisplayBounds значение (FractureSettings->SelectionDisplayMode == EFractureSelectionDisplayMode::BoundingBox)
276 Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> SelectedCompWeakPtr : SelectedGeometryComponents)
278   Если (UGeometryCollectionComponent* SelectedComp = SelectedCompWeakPtr.Get())
280     Объявляет — TSharedPtr<const FGeometryCollection> Collection = (SelectedComp->GetRestCollection()) ? SelectedComp->GetRestCollection()->GetGeometryCollection() : nullptr;
281     Если (!Collection)
283       Переходит к следующей итерации — continue;
286     Объявляет — const bool bUsesNanite = SelectedComp->GetSceneProxy() && SelectedComp->GetSceneProxy()->IsNaniteMesh();
287     Если (!bShouldDisplayBounds && !bUsesNanite)
289       Переходит к следующей итерации — continue;
292     Объявляет — const GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformFacade(*Collection);
293     Объявляет — const GeometryCollection::Facades::FBoundsFacade BoundsFacade(*Collection);
294     Если (!TransformFacade.IsValid() || !BoundsFacade.IsValid())
296       Переходит к следующей итерации — continue;
299     Объявляет — const FTransform& WorldTransform = SelectedComp->GetComponentToWorld();
300     Объявляет — const TArray<FTransform3f>& ComponentSpaceTransforms = SelectedComp->GetComponentSpaceTransforms3f();
302     Объявляет — const int32 NumTransforms = Collection->NumElements(FGeometryCollection::TransformGroup);
303     Объявляет — const TManagedArray<FBox>& GeometryBounds = BoundsFacade.GetBoundingBoxes();
304     Объявляет — const TManagedArray<int32>& TransformToGeometry = BoundsFacade.GetTransformToGeometryIndex();
306     Перебор — for (int32 SelectedBone : SelectedComp->GetSelectedBones())
308       Если (SelectedBone < 0 || SelectedBone >= NumTransforms)
310         Переходит к следующей итерации — continue;
313       Объявляет — FBox BoneExtent;
316       Объявляет — TArray<int32> LeafBoneIndices;
317       Вызывает TransformFacade.ConvertSelectionToRigidNodes(SelectedBone, LeafBoneIndices)
318       Перебор — for (const int32 LeafBoneIndex : LeafBoneIndices)
320         Объявляет — const int32 GeometryIndex = TransformToGeometry[LeafBoneIndex];
321         Если (GeometryBounds.IsValidIndex(GeometryIndex) && ComponentSpaceTransforms.IsValidIndex(LeafBoneIndex))
323           Обновляет BoneExtent операцией += с GeometryBounds[GeometryIndex].TransformBy(FTransform(ComponentSpaceTransforms[LeafBoneIndex]))
327       Если (!BoneExtent.IsValid)
329         Переходит к следующей итерации — continue;
332       Объявляет — const FVector BoxCenter = BoneExtent.GetCenter();
333       Объявляет — const FVector BoxHalfSize = BoneExtent.GetExtent();
334       Объявляет — const FVector Corners[] = { WorldTransform.TransformPosition(BoxCenter + FVector(-BoxHalfSize.X, -BoxHalfSize.Y, -BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(+BoxHalfSize.X, -BoxHalfSize.Y, -BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(-BoxHalfSize.X, +BoxHalfSize.Y, -BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(+BoxHalfSize.X, +BoxHalfSize.Y, -BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(-BoxHalfSize.X, -BoxHalfSize.Y, +BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(+BoxHalfSize.X, -BoxHalfSize.Y, +BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(-BoxHalfSize.X, +BoxHalfSize.Y, +BoxHalfSize.Z)), WorldTransform.TransformPosition(BoxCenter + FVector(+BoxHalfSize.X, +BoxHalfSize.Y, +BoxHalfSize.Z)), };
346       Вызывает PDI->DrawLine(Corners[0], Corners[1], FLinearColor::Yellow, 1.f, 0.0f)
347       Вызывает PDI->DrawLine(Corners[1], Corners[3], FLinearColor::Yellow, 1.f, 0.0f)
348       Вызывает PDI->DrawLine(Corners[3], Corners[2], FLinearColor::Yellow, 1.f, 0.0f)
349       Вызывает PDI->DrawLine(Corners[2], Corners[0], FLinearColor::Yellow, 1.f, 0.0f)
352       Вызывает PDI->DrawLine(Corners[4], Corners[5], FLinearColor::Yellow, 1.f, 0.0f)
353       Вызывает PDI->DrawLine(Corners[5], Corners[7], FLinearColor::Yellow, 1.f, 0.0f)
354       Вызывает PDI->DrawLine(Corners[7], Corners[6], FLinearColor::Yellow, 1.f, 0.0f)
355       Вызывает PDI->DrawLine(Corners[6], Corners[4], FLinearColor::Yellow, 1.f, 0.0f)
358       Вызывает PDI->DrawLine(Corners[0], Corners[4], FLinearColor::Yellow, 1.f, 0.0f)
359       Вызывает PDI->DrawLine(Corners[1], Corners[5], FLinearColor::Yellow, 1.f, 0.0f)
360       Вызывает PDI->DrawLine(Corners[2], Corners[6], FLinearColor::Yellow, 1.f, 0.0f)
361       Вызывает PDI->DrawLine(Corners[3], Corners[7], FLinearColor::Yellow, 1.f, 0.0f)
```

<a id="sym-218723"></a>

## UFractureEditorMode::CreateToolkit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 367 · function

```
void UFractureEditorMode::CreateToolkit()
```

AST · строки 367–373

```
369 Если (!Toolkit.IsValid() && UsesToolkits())
371   Записывает в Toolkit значение MakeShareable(new FFractureEditorModeToolkit)
```

<a id="sym-218724"></a>

## UFractureEditorMode::UsesToolkits

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 375 · function

```
bool UFractureEditorMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 375–378

```
377 Возвращает true
```

<a id="sym-218725"></a>

## UFractureEditorMode::InputKey

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 380 · function

```
bool UFractureEditorMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 380–391

```
383 Объявляет — bool bHandled = false;
384 Если ( Event == IE_Pressed )
386   Объявляет — FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
387   Объявляет — const TSharedRef<FUICommandList> CommandList = Toolkit.Get()->GetToolkitCommands();
388   Записывает в bHandled значение CommandList->ProcessCommandBindings( Key, ModifierKeysState, false )
390 Возвращает bHandled
```

<a id="sym-218726"></a>

## UFractureEditorMode::HandleClick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 393 · function

```
bool UFractureEditorMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 393–396

```
395 Возвращает SelectFromClick(HitProxy, Click.IsControlDown(), Click.IsShiftDown())
```

<a id="sym-218727"></a>

## UFractureEditorMode::SelectFromClick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 398 · function

```
bool UFractureEditorMode::SelectFromClick(HHitProxy * HitProxy,bool bCtrlDown,bool bShiftDown)
```

AST · строки 398–464

```
400 Если (HitProxy && HitProxy->IsA(HGeometryCollection::StaticGetType()))
402   Объявляет — HGeometryCollection* GeometryCollectionProxy = (HGeometryCollection*)HitProxy;
404   Если (GeometryCollectionProxy->Component)
406     Объявляет — int32 BoneIndex = GeometryCollectionProxy->BoneIndex;
408     Объявляет — int32 ViewLevel = -1;
409     Если (Toolkit.IsValid())
411       Записывает в ViewLevel значение ((FFractureEditorModeToolkit*)Toolkit.Get())->GetLevelViewValue()
412       Если (ViewLevel > -1)
414         Объявляет — const FGeometryCollection* GeometryCollection = GeometryCollectionProxy->Component->RestCollection->GetGeometryCollection().Get();
415         Записывает в BoneIndex значение FGeometryCollectionClusteringUtility::GetParentOfBoneAtSpecifiedLevel( GeometryCollection, BoneIndex, ViewLevel, true /*bSkipFiltered*/)
420     Объявляет — TArray<int32> BoneIndices({ BoneIndex });
422     Вызывает GeometryCollectionProxy->Component->Modify()
423     Вызывает FFractureSelectionTools::ToggleSelectedBones(GeometryCollectionProxy->Component, BoneIndices, !(bCtrlDown || bShiftDown), bShiftDown)
425     Если (Toolkit.IsValid())
427       Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
428       Вызывает FractureToolkit->SetBoneSelection(GeometryCollectionProxy->Component, GeometryCollectionProxy->Component->GetSelectedBones(), true, BoneIndex)
431     Возвращает true
434 Иначе
434   Если (HitProxy && HitProxy->IsA(HInstancedStaticMeshInstance::StaticGetType()))
436     Объявляет — HInstancedStaticMeshInstance* ISMProxy = ((HInstancedStaticMeshInstance*)HitProxy);
437     Если (ISMProxy->Component)
440       Если (UGeometryCollectionComponent* OwningGC = Cast<UGeometryCollectionComponent>(ISMProxy->Component->GetAttachParent()))
442         Объявляет — int32 TransformIdx = OwningGC->EmbeddedIndexToTransformIndex(ISMProxy->Component, ISMProxy->InstanceIndex);
443         Если (TransformIdx > INDEX_NONE)
445           Объявляет — TArray<int32> BoneIndices({ TransformIdx });
447           Вызывает OwningGC->Modify()
448           Вызывает FFractureSelectionTools::ToggleSelectedBones(OwningGC, BoneIndices, !(bCtrlDown || bShiftDown), bShiftDown)
450           Если (Toolkit.IsValid())
452             Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
453             Вызывает FractureToolkit->SetBoneSelection(OwningGC, OwningGC->GetSelectedBones(), true)
458       Возвращает true
462 Возвращает false
```

<a id="sym-218728"></a>

## UFractureEditorMode::InputAxis

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 467 · function

```
bool UFractureEditorMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

AST · строки 467–480

```
473 Объявляет — bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
474 Объявляет — bool bAltDown = InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt);
475 Если (bCtrlDown && !bAltDown)
477   Возвращает true
479 Возвращает UBaseLegacyWidgetEdMode::InputAxis(InViewportClient, InViewport, ControllerId, Key, Delta, DeltaTime)
```

<a id="sym-218729"></a>

## UFractureEditorMode::BoxSelect

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 483 · function

```
bool UFractureEditorMode::BoxSelect(FBox & InBox,bool InSelect)
```

AST · строки 483–487

```
485 Объявляет — FConvexVolume BoxVolume(GetVolumeFromBox(InBox));
486 Возвращает FrustumSelect(BoxVolume, nullptr, InSelect)
```

<a id="sym-218730"></a>

## UFractureEditorMode::FrustumSelect

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 489 · function

```
bool UFractureEditorMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

AST · строки 489–504

```
491 Объявляет — bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
492 Объявляет — bool bSelectedBones = false;
494 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
496   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
498     Объявляет — AActor* Actor = Cast<AActor>(*Iter);
499     Записывает в bSelectedBones значение UpdateSelectionInFrustum(InFrustum, Actor, bStrictDragSelection, false, false) || bSelectedBones
503 Возвращает bSelectedBones
```

<a id="sym-218731"></a>

## UFractureEditorMode::UpdateSelectionInFrustum

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 506 · function

```
bool UFractureEditorMode::UpdateSelectionInFrustum(const FConvexVolume & InFrustum,AActor * Actor,bool bStrictDragSelection,bool bAppend,bool bRemove)
```

AST · строки 506–570

```
508 Объявляет — TArray<UGeometryCollectionComponent*, TInlineAllocator<1>> GeometryComponents;
509 Вызывает Actor->GetComponents(GeometryComponents)
510 Если (GeometryComponents.Num() == 0)
512   Возвращает false
515 Объявляет — FTransform ActorTransform = Actor->GetTransform();
516 Объявляет — FMatrix InvActorMatrix(ActorTransform.ToInverseMatrixWithScale());
518 Объявляет — FConvexVolume SelectionFrustum(TransformFrustum(InFrustum, InvActorMatrix));
520 Объявляет — TArray<FBox> BoundsPerBone;
521 Объявляет — TArray<int32> SelectedBonesArray;
522 Объявляет — bool bSelectionWasUpdated = false;
524 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeometryComponents)
526   Вызывает BoundsPerBone.Reset()
527   Вызывает SelectedBonesArray.Reset()
529   Вызывает GetComponentGlobalBounds(GeometryCollectionComponent, BoundsPerBone)
531   Цикл — for (int32 Idx = 0; Idx < BoundsPerBone.Num(); Idx++)
533     Объявляет — const FBox& TransformedBoneBox = BoundsPerBone[Idx];
534     Если (!TransformedBoneBox.IsValid)
536       Переходит к следующей итерации — continue;
538     Объявляет — bool bFullyContained = false;
539     Объявляет — bool bIntersected = SelectionFrustum.IntersectBox(TransformedBoneBox.GetCenter(), TransformedBoneBox.GetExtent(), bFullyContained);
540     Если (bIntersected)
542       Если (!bStrictDragSelection || (bFullyContained && bStrictDragSelection))
544         Вызывает SelectedBonesArray.Add(Idx)
549   Объявляет — bool bNeedsUpdate = UpdateSelection(GeometryCollectionComponent->GetSelectedBones(), SelectedBonesArray, bAppend, bRemove);
550   Если (bNeedsUpdate)
552     Объявляет — FScopedColorEdit ColorEdit = GeometryCollectionComponent->EditBoneSelection();
553     Вызывает ColorEdit.SelectBones(GeometryCollection::ESelectionMode::None)
554     Вызывает ColorEdit.SetSelectedBones(SelectedBonesArray)
555     Вызывает ColorEdit.FilterSelectionToLevel(/*bPreferLowestOnly*/true)
556     Вызывает ColorEdit.SetHighlightedBones(ColorEdit.GetSelectedBones(), true)
558     Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
560     Если (FractureToolkit)
562       Вызывает FractureToolkit->SetBoneSelection(GeometryCollectionComponent, ColorEdit.GetSelectedBones(), true)
565     Записывает в bSelectionWasUpdated значение true
569 Возвращает bSelectionWasUpdated
```

<a id="sym-218732"></a>

## UFractureEditorMode::UpdateSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 572 · function

```
bool UFractureEditorMode::UpdateSelection(const TArray<int32> & PreviousSelection,TArray<int32> & SelectedBonesArray,bool bAppend,bool bRemove)
```

AST · строки 572–622

```
574 Если (SelectedBonesArray.Num() == 0)
576   Возвращает false
579 Если (!bAppend && !bRemove)
581   Возвращает true
584 Объявляет — TSet<int32> UpdateSelection(PreviousSelection);
585 Если (bAppend)
587   Объявляет — bool bSelectionChanged = false;
588   Перебор — for (int32 Bone : SelectedBonesArray)
590     Объявляет — bool bAlreadyHad = false;
591     Вызывает UpdateSelection.Add(Bone, &bAlreadyHad)
592     Если (bRemove && bAlreadyHad)
594       Вызывает UpdateSelection.Remove(Bone)
595       Записывает в bSelectionChanged значение true
597     Иначе
597       Если (!bAlreadyHad)
599         Записывает в bSelectionChanged значение true
602   Если (!bSelectionChanged)
604     Возвращает false
607 Иначе
607   Если (bRemove)
609     Объявляет — int32 NumRemoved = 0;
610     Перебор — for (int32 Bone : SelectedBonesArray)
612       Обновляет NumRemoved операцией += с UpdateSelection.Remove(Bone)
614     Если (NumRemoved == 0)
616       Возвращает false
619 Записывает в SelectedBonesArray значение UpdateSelection.Array()
621 Возвращает true
```

<a id="sym-218733"></a>

## UFractureEditorMode::ComputeBoundingBoxForViewportFocus

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 624 · function

```
bool UFractureEditorMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

AST · строки 624–645

```
626 Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(PrimitiveComponent);
627 Если (GeometryCollectionComponent && GeometryCollectionComponent->GetSelectedBones().Num() > 0 && SelectedGeometryComponents.Contains(GeometryCollectionComponent))
629   Объявляет — TArray<FBox> BoundsPerBone;
630   Вызывает GetComponentGlobalBounds(GeometryCollectionComponent, BoundsPerBone)
632   Объявляет — FBox TotalBoneBox(ForceInit);
633   Перебор — for (int32 BoneIndex : GeometryCollectionComponent->GetSelectedBones())
635     Обновляет TotalBoneBox операцией += с BoundsPerBone[BoneIndex]
638   Обновляет InOutBox операцией += с TotalBoneBox.TransformBy(GeometryCollectionComponent->GetComponentToWorld())
638   Операция — ;
640   Записывает в CustomOrbitPivot значение InOutBox.GetCenter()
641   Возвращает true
644 Возвращает false
```

<a id="sym-218734"></a>

## UFractureEditorMode::GetPivotForOrbit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 647 · function

```
bool UFractureEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 647–655

```
649 Если (CustomOrbitPivot.IsSet())
651   Записывает в OutPivot значение CustomOrbitPivot.GetValue()
654 Возвращает CustomOrbitPivot.IsSet()
```

<a id="sym-218735"></a>

## UFractureEditorMode::OnUndoRedo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 657 · function

```
void UFractureEditorMode::OnUndoRedo()
```

AST · строки 657–669

```
659 Вызывает RefreshOutlinerWithCurrentSelection()
660 Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> SelectedCompWeakPtr : SelectedGeometryComponents)
662   Если (UGeometryCollectionComponent* SelectedComp = SelectedCompWeakPtr.Get())
665     Объявляет — bool bForce = true;
666     Объявляет — FScopedColorEdit Edit(SelectedComp, bForce);
```

<a id="sym-218736"></a>

## UFractureEditorMode::OnActorSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 671 · function

```
void UFractureEditorMode::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 671–758

```
673 Вызывает CustomOrbitPivot.Reset()
674 Объявляет — TSet<UGeometryCollectionComponent*> NewGeomSelection;
676 Объявляет — int32 ViewLevel = -1;
677 Если (Toolkit.IsValid())
679   Записывает в ViewLevel значение ((FFractureEditorModeToolkit*)Toolkit.Get())->GetLevelViewValue()
684 Перебор — for (UObject* ActorObj : NewSelection)
686   Объявляет — AActor* Actor = CastChecked<AActor>(ActorObj);
687   Объявляет — TArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
688   Вызывает Actor->GetComponents(GeometryCollectionComponents)
690   Перебор — for(UGeometryCollectionComponent* GeometryCollectionComponent : GeometryCollectionComponents)
692     Вызывает GeometryCollectionComponent->SetEmbeddedGeometrySelectable(true)
693     Вызывает GeometryCollectionComponent->ForceNativeRendering(true)
695     Объявляет — FGeometryCollectionEdit RestCollectionEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::None);
696     Если (!RestCollectionEdit.GetRestCollection())
699       Переходит к следующей итерации — continue;
702     Если (!ensureMsgf(RestCollectionEdit.GetRestCollection()->GetGeometryCollection(), TEXT("UGeometryCollectionComponent had no FGeometryCollection")))
705       Переходит к следующей итерации — continue;
707     Вызывает ::GeometryCollection::GenerateTemporaryGuids(RestCollectionEdit.GetRestCollection()->GetGeometryCollection().Get())
709     Объявляет — constexpr bool bForceUpdate = true;
710     Объявляет — FScopedColorEdit ShowBoneColorsEdit(GeometryCollectionComponent, bForceUpdate);
711     Вызывает ShowBoneColorsEdit.SetEnableBoneSelection(true)
712     Если (ViewLevel != ShowBoneColorsEdit.GetViewLevel())
714       Вызывает ShowBoneColorsEdit.SetLevelViewMode(ViewLevel)
715       Вызывает ShowBoneColorsEdit.FilterSelectionToLevel()
717     Вызывает ShowBoneColorsEdit.Sanitize()
719     Вызывает NewGeomSelection.Add(GeometryCollectionComponent)
724 Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> ExistingSelectionWeakPtr : SelectedGeometryComponents)
726   Объявляет — UGeometryCollectionComponent* ExistingSelection = ExistingSelectionWeakPtr.Get();
727   Если (ExistingSelection && ExistingSelection->IsRegistered() && !ExistingSelection->IsBeingDestroyed() && !NewGeomSelection.Contains(ExistingSelection))
731     Объявляет — FScopedColorEdit ShowBoneColorsEdit(ExistingSelection);
732     Вызывает ShowBoneColorsEdit.SetEnableBoneSelection(false)
734     Вызывает ExistingSelection->SetEmbeddedGeometrySelectable(false)
735     Вызывает ExistingSelection->ForceNativeRendering(false)
738     Если (const UGeometryCollection* RestCollection = ExistingSelection->GetRestCollection())
740       Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollection = RestCollection->GetGeometryCollection();
741       Если (GeometryCollection->HasAttribute("Hide", FGeometryCollection::TransformGroup))
743         Вызывает GeometryCollection->RemoveAttribute("Hide", FGeometryCollection::TransformGroup)
747     Вызывает ExistingSelection->MarkRenderStateDirty()
751 Вызывает SelectedGeometryComponents.Reset(NewGeomSelection.Num())
752 Перебор — for (UGeometryCollectionComponent* Sel : NewGeomSelection)
754   Вызывает SelectedGeometryComponents.Emplace(Sel)
757 Вызывает RefreshOutlinerWithCurrentSelection()
```

<a id="sym-218737"></a>

## UFractureEditorMode::RefreshOutlinerWithCurrentSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 760 · function

```
void UFractureEditorMode::RefreshOutlinerWithCurrentSelection()
```

AST · строки 760–767

```
762 Если (Toolkit.IsValid())
764   Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
765   Вызывает FractureToolkit->SetOutlinerComponents(GetValidSelectedGeometryComponents())
```

<a id="sym-218738"></a>

## UFractureEditorMode::GetValidSelectedGeometryComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 769 · function

```
TArray<UGeometryCollectionComponent * > UFractureEditorMode::GetValidSelectedGeometryComponents()
```

AST · строки 769–781

```
771 Объявляет — TArray<UGeometryCollectionComponent*> Components;
772 Вызывает Components.Reserve(SelectedGeometryComponents.Num())
773 Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> ComponentWeakPtr : SelectedGeometryComponents)
775   Если (UGeometryCollectionComponent* Component = ComponentWeakPtr.Get())
777     Вызывает Components.Add(Component)
780 Возвращает Components
```

<a id="sym-218739"></a>

## UFractureEditorMode::GetComponentGlobalBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 784 · function

```
void UFractureEditorMode::GetComponentGlobalBounds(UGeometryCollectionComponent * GeometryCollectionComponent,TArray<FBox> & BoundsPerBone) const
```

AST · строки 784–821

```
786 Объявляет — FGeometryCollectionEdit RestCollection = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::None);
787 Объявляет — UGeometryCollection* GeometryCollection = RestCollection.GetRestCollection();
789 Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollection->GetGeometryCollection();
790 Объявляет — FGeometryCollection* OutGeometryCollection = GeometryCollectionPtr.Get();
792 Объявляет — const TManagedArray<FTransform3f>& Transform = OutGeometryCollection->Transform;
793 Объявляет — const TManagedArray<FBox>& BoundingBox = OutGeometryCollection->BoundingBox;
794 Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = OutGeometryCollection->TransformToGeometryIndex;
795 Объявляет — const TManagedArray<int32>& Parent = OutGeometryCollection->Parent;
797 Объявляет — TManagedArray<FVector3f>* ExplodedVectorsPtr = OutGeometryCollection->FindAttribute<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup);
799 Объявляет — TArray<FTransform> Transforms;
800 Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, OutGeometryCollection->Parent, Transforms)
802 Объявляет — FBox EmptyBounds(EForceInit::ForceInit);
803 Объявляет — int32 NumBones = OutGeometryCollection->NumElements(FGeometryCollection::TransformGroup);
804 Вызывает BoundsPerBone.Init(EmptyBounds, NumBones)
805 Объявляет — TArray<int32> BoneIndices = GeometryCollectionAlgo::ComputeRecursiveOrder(*OutGeometryCollection);
806 Перебор — for (int32 BoneIdx : BoneIndices)
808   Объявляет — int32 GeoIdx = TransformToGeometryIndex[BoneIdx];
809   Если (GeoIdx != INDEX_NONE)
811     Объявляет — const FVector3f& Offset = ExplodedVectorsPtr ? (*ExplodedVectorsPtr)[BoneIdx] : FVector3f::ZeroVector;
812     Объявляет — const FBox& Bounds = BoundingBox[TransformToGeometryIndex[BoneIdx]];
813     Обновляет BoundsPerBone[BoneIdx] операцией += с Bounds.ShiftBy((FVector)Offset).TransformBy(Transforms[BoneIdx])
815   Объявляет — int32 ParentIdx = Parent[BoneIdx];
816   Если (ParentIdx != INDEX_NONE)
818     Обновляет BoundsPerBone[ParentIdx] операцией += с BoundsPerBone[BoneIdx]
```

<a id="sym-218740"></a>

## UFractureEditorMode::SelectionStateChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 823 · function

```
void UFractureEditorMode::SelectionStateChanged()
```

AST · строки 823–826

```
824 Пустое тело функции.
```

<a id="sym-218741"></a>

## UFractureEditorMode::HandlePackageReloaded

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 828 · function

```
void UFractureEditorMode::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 828–859

```
830 Если (InPackageReloadPhase == EPackageReloadPhase::PostPackageFixup)
833   Объявляет — TMap<const UGeometryCollection*, UGeometryCollectionComponent*> ReferencedRestCollections;
834   Перебор — for (TWeakObjectPtr<UGeometryCollectionComponent> ExistingSelectionWeakPtr : SelectedGeometryComponents)
836     Если (UGeometryCollectionComponent* ExistingSelection = ExistingSelectionWeakPtr.Get())
838       Вызывает ReferencedRestCollections.Add(TPair<const UGeometryCollection*, UGeometryCollectionComponent*>(ExistingSelection->GetRestCollection(), ExistingSelection))
843   Перебор — for (const auto& RepointedObjectPair : InPackageReloadedEvent->GetRepointedObjects())
845     Если (UGeometryCollection* NewObject = Cast<UGeometryCollection>(RepointedObjectPair.Value))
847       Если (ReferencedRestCollections.Contains(NewObject))
849         Если (Toolkit.IsValid())
851           Объявляет — FFractureEditorModeToolkit* FractureToolkit = (FFractureEditorModeToolkit*)Toolkit.Get();
852           Вызывает FFractureSelectionTools::ClearSelectedBones(ReferencedRestCollections[NewObject])
853           Вызывает FractureToolkit->SetOutlinerComponents(GetValidSelectedGeometryComponents())
```

<a id="sym-218742"></a>

## UFractureEditorMode::TransformFrustum

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 861 · function

```
FConvexVolume UFractureEditorMode::TransformFrustum(const FConvexVolume & InFrustum,const FMatrix & InMatrix)
```

AST · строки 861–874

```
863 Объявляет — FConvexVolume NewFrustum;
864 Вызывает NewFrustum.Planes.Empty(6)
866 Цикл — for (int32 ii = 0, ni = InFrustum.Planes.Num() ; ii < ni ; ++ii)
868   Вызывает NewFrustum.Planes.Add(InFrustum.Planes[ii].TransformBy(InMatrix))
871 Вызывает NewFrustum.Init()
873 Возвращает NewFrustum
```

<a id="sym-218743"></a>

## UFractureEditorMode::GetVolumeFromBox

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorMode.cpp, строка 876 · function

```
FConvexVolume UFractureEditorMode::GetVolumeFromBox(const FBox & InBox)
```

AST · строки 876–891

```
878 Объявляет — FConvexVolume ConvexVolume;
879 Вызывает ConvexVolume.Planes.Empty(6)
881 Вызывает ConvexVolume.Planes.Add(FPlane(FVector::LeftVector, -InBox.Min.Y))
882 Вызывает ConvexVolume.Planes.Add(FPlane(FVector::RightVector, InBox.Max.Y))
883 Вызывает ConvexVolume.Planes.Add(FPlane(FVector::UpVector, InBox.Max.Z))
884 Вызывает ConvexVolume.Planes.Add(FPlane(FVector::DownVector, -InBox.Min.Z))
885 Вызывает ConvexVolume.Planes.Add(FPlane(FVector::ForwardVector, InBox.Max.X))
886 Вызывает ConvexVolume.Planes.Add(FPlane(FVector::BackwardVector, -InBox.Min.X))
888 Вызывает ConvexVolume.Init()
890 Возвращает ConvexVolume
```

<a id="sym-218744"></a>

## FindFractureToolClasses

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 99 · function

```
TArray<UClass * > FindFractureToolClasses()
```

AST · строки 99–112

```
101 Объявляет — TArray<UClass*> Classes;
103 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
105   Если (ClassIterator->IsChildOf(UFractureActionTool::StaticClass()) && !ClassIterator->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
107     Вызывает Classes.Add(*ClassIterator)
111 Возвращает Classes
```

<a id="sym-218745"></a>

## FFractureViewSettingsCustomization::FFractureViewSettingsCustomization

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 114 · function

```
FFractureViewSettingsCustomization::FFractureViewSettingsCustomization(FFractureEditorModeToolkit * InToolkit)
```

AST · строки 114–118

```
115 Инициализирует — : Toolkit(InToolkit)
116 Пустое тело функции.
```

<a id="sym-218746"></a>

## FFractureViewSettingsCustomization::MakeInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 120 · function

```
TSharedRef<IDetailCustomization> FFractureViewSettingsCustomization::MakeInstance(FFractureEditorModeToolkit * InToolkit)
```

AST · строки 120–123

```
122 Возвращает MakeShareable(new FFractureViewSettingsCustomization(InToolkit))
```

<a id="sym-218747"></a>

## FFractureViewSettingsCustomization::CustomizeDetails

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 126 · function

```
void FFractureViewSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 126–169

```
128 Объявляет — IDetailCategoryBuilder& ViewCategory = DetailBuilder.EditCategory("ViewSettings", FText::GetEmpty(), ECategoryPriority::TypeSpecific);
130 Объявляет — TSharedRef<IPropertyHandle> LevelProperty = DetailBuilder.GetProperty("FractureLevel");
132 Операция — ViewCategory.AddProperty(LevelProperty) .CustomWidget() .NameContent() .HAlign(HAlign_Left) [ SNew(STextBlock) .TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" ) ) .Text(LevelProperty->GetPropertyDisplayName()) ] .ValueContent() [ SNew( SComboButton) .ContentPadding(0) .OnGetMenuContent(Toolkit, &FFractureEditorModeToolkit::GetLevelViewMenuContent, LevelProperty) .ButtonContent() [ SNew(STextBlock) .Justification(ETextJustify::Left) .Text_Lambda( [=]() -> FText { int32 FractureLevel = 5; LevelProperty->GetValue(FractureLevel); if (FractureLevel < 0) { return LOCTEXT("FractureViewAllLevels", "All"); } else if (FractureLevel == 0) { return LOCTEXT("FractureViewRootLevel", "Root"); } return FText::Format(NSLOCTEXT("FractureEditor", "CurrentLevel", "{0}"), FText::AsNumber(FractureLevel)); }) ] ]
```

<a id="sym-218748"></a>

## FFractureViewSettingsCustomization::CustomizeDetails::__anon500a06520102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 150 · function

```
FText FFractureViewSettingsCustomization::CustomizeDetails::__anon500a06520102()
```

Лямбда AST · строки 150–166

```
150 Захват лямбды — [=]
152 Объявляет — int32 FractureLevel = 5;
153 Вызывает LevelProperty->GetValue(FractureLevel)
155 Если (FractureLevel < 0)
157   Возвращает LOCTEXT("FractureViewAllLevels", "All")
159 Иначе
159   Если (FractureLevel == 0)
161     Возвращает LOCTEXT("FractureViewRootLevel", "Root")
164 Возвращает FText::Format(NSLOCTEXT("FractureEditor", "CurrentLevel", "{0}"), FText::AsNumber(FractureLevel))
```

<a id="sym-218749"></a>

## FHistogramSettingsCustomization::FHistogramSettingsCustomization

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 171 · function

```
FHistogramSettingsCustomization::FHistogramSettingsCustomization(FFractureEditorModeToolkit * InToolkit)
```

AST · строки 171–175

```
172 Инициализирует — : Toolkit(InToolkit)
173 Пустое тело функции.
```

<a id="sym-218750"></a>

## FHistogramSettingsCustomization::MakeInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 177 · function

```
TSharedRef<IDetailCustomization> FHistogramSettingsCustomization::MakeInstance(FFractureEditorModeToolkit * InToolkit)
```

AST · строки 177–180

```
179 Возвращает MakeShareable(new FHistogramSettingsCustomization(InToolkit))
```

<a id="sym-218751"></a>

## FHistogramSettingsCustomization::CustomizeDetails

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 183 · function

```
void FHistogramSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-218752"></a>

## FOutlinerSettingsCustomization::FOutlinerSettingsCustomization

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 187 · function

```
FOutlinerSettingsCustomization::FOutlinerSettingsCustomization(FFractureEditorModeToolkit * InToolkit)
```

AST · строки 187–191

```
188 Инициализирует — : Toolkit(InToolkit)
189 Пустое тело функции.
```

<a id="sym-218753"></a>

## FOutlinerSettingsCustomization::MakeInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 193 · function

```
TSharedRef<IDetailCustomization> FOutlinerSettingsCustomization::MakeInstance(FFractureEditorModeToolkit * InToolkit)
```

AST · строки 193–196

```
195 Возвращает MakeShareable(new FOutlinerSettingsCustomization(InToolkit))
```

<a id="sym-218754"></a>

## FOutlinerSettingsCustomization::CustomizeDetails

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 199 · function

```
void FOutlinerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-218755"></a>

## FFractureEditorModeToolkit::FFractureEditorModeToolkit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 205 · function

```
FFractureEditorModeToolkit::FFractureEditorModeToolkit()
```

AST · строки 205–208

```
206 Инициализирует — : ActiveTool(nullptr)
207 Пустое тело функции.
```

<a id="sym-218756"></a>

## FFractureEditorModeToolkit::~FFractureEditorModeToolkit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 210 · function

```
FFractureEditorModeToolkit::~FFractureEditorModeToolkit()
```

AST · строки 210–227

```
212 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
214 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
216   Объявляет — auto& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
217   Вызывает LevelEditorModule.OnMapChanged().RemoveAll(this)
219 Если (UFractureModeSettings* Settings = GetMutableDefault<UFractureModeSettings>())
221   Вызывает Settings->OnModified.Remove(ProjectSettingsModifiedHandle)
223 Если (OverridesDetailsView)
225   Вызывает OverridesDetailsView->GetOnFinishedChangingPropertiesDelegate().RemoveAll(this)
```

<a id="sym-218757"></a>

## FFractureEditorModeToolkit::UpdateAssetLocationMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 229 · function

```
void FFractureEditorModeToolkit::UpdateAssetLocationMode(TSharedPtr<FString> NewString)
```

AST · строки 229–248

```
231 Объявляет — UFractureModeSettings* Settings = GetMutableDefault<UFractureModeSettings>();
232 Объявляет — EFractureModeNewAssetLocation NewAssetLocation = EFractureModeNewAssetLocation::SourceAssetFolder;
233 Если (NewString == AssetLocationModes[0])
235   Записывает в NewAssetLocation значение EFractureModeNewAssetLocation::SourceAssetFolder
237 Иначе
237   Если (NewString == AssetLocationModes[1])
239     Записывает в NewAssetLocation значение EFractureModeNewAssetLocation::LastUsedFolder
241   Иначе
241     Если (NewString == AssetLocationModes[2])
243       Записывает в NewAssetLocation значение EFractureModeNewAssetLocation::ContentBrowserFolder
246 Записывает в Settings->NewAssetLocation значение NewAssetLocation
247 Вызывает Settings->SaveConfig()
```

<a id="sym-218758"></a>

## FFractureEditorModeToolkit::UpdateAssetPanelFromSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 250 · function

```
void FFractureEditorModeToolkit::UpdateAssetPanelFromSettings()
```

AST · строки 250–267

```
252 Объявляет — const UFractureModeSettings* Settings = GetDefault<UFractureModeSettings>();
254 Выбор ветви — switch (Settings->NewAssetLocation)
256   Ветка EFractureModeNewAssetLocation::ContentBrowserFolder
257     Вызывает AssetLocationMode->SetSelectedItem(AssetLocationModes[2])
258     Выходит из ближайшего цикла или switch — break;
259   Ветка EFractureModeNewAssetLocation::LastUsedFolder
260     Вызывает AssetLocationMode->SetSelectedItem(AssetLocationModes[1])
261     Выходит из ближайшего цикла или switch — break;
262   Ветка EFractureModeNewAssetLocation::SourceAssetFolder
263   Ветка default
264     Вызывает AssetLocationMode->SetSelectedItem(AssetLocationModes[0])
265     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-218759"></a>

## FFractureEditorModeToolkit::CreateVariableOverrideDetailView

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 269 · function

```
void FFractureEditorModeToolkit::CreateVariableOverrideDetailView()
```

AST · строки 269–306

```
271 Объявляет — FDetailsViewArgs DetailsViewArgs;
273 Записывает в DetailsViewArgs.bAllowSearch значение false
274 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
275 Записывает в DetailsViewArgs.bHideSelectionTip значение true
276 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
277 Записывает в DetailsViewArgs.bShowOptions значение false
278 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
279 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
280 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
281 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
282 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
285 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
287 Записывает в StructureViewArgs.bShowObjects значение true
288 Записывает в StructureViewArgs.bShowAssets значение true
289 Записывает в StructureViewArgs.bShowClasses значение true
290 Записывает в StructureViewArgs.bShowInterfaces значение true
293 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
294 Записывает в OverridesDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
296 Объявляет — auto MakeDataflowInstanceDetailCustomizationLambda = []() { constexpr bool bOnlyShowVariableOverrides = true; return MakeShared<FDataflowInstanceDetailCustomization>(bOnlyShowVariableOverrides); };
301 Объявляет — FOnGetDetailCustomizationInstance DataflowInstanceDetailsCustomizationInstance = FOnGetDetailCustomizationInstance::CreateLambda(MakeDataflowInstanceDetailCustomizationLambda);
302 Вызывает OverridesDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyLayout(FDataflowInstance::StaticStruct(), DataflowInstanceDetailsCustomizationInstance)
303 Записывает в OnFinishedChangingVariableOverridesDelegateHandle значение OverridesDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &FFractureEditorModeToolkit::OnPropertyValueChanged)
305 Вызывает RefreshVariableOverrideDetailView(nullptr)
```

<a id="sym-218760"></a>

## FFractureEditorModeToolkit::CreateVariableOverrideDetailView::__anon500a06520202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 297 · function

```
FFractureEditorModeToolkit::CreateVariableOverrideDetailView::__anon500a06520202()
```

Лямбда AST · строки 297–300

```
296 Захват лямбды — []
298 Объявляет — constexpr bool bOnlyShowVariableOverrides = true;
299 Возвращает MakeShared<FDataflowInstanceDetailCustomization>(bOnlyShowVariableOverrides)
```

<a id="sym-218761"></a>

## FFractureEditorModeToolkit::OnPropertyValueChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 308 · function

```
void FFractureEditorModeToolkit::OnPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 308–322

```
310 Если (UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>())
312   Если (TStrongObjectPtr<const UGeometryCollection> RestCollection = FractureSettings->RestCollection.Pin())
315     Если (UGeometryCollection* EditableRestCollection = const_cast<UGeometryCollection*>(RestCollection.Get()))
318       Записывает в DataflowContext значение MakeShared<UE::Dataflow::FEngineContext>(EditableRestCollection)
```

<a id="sym-218762"></a>

## FFractureEditorModeToolkit::RefreshVariableOverrideDetailView

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 324 · function

```
void FFractureEditorModeToolkit::RefreshVariableOverrideDetailView(const UGeometryCollection * RestCollection)
```

AST · строки 324–346

```
326 Если (RestCollection == nullptr)
328   Вызывает OverridesDetailsView->GetDetailsView()->SetObject(nullptr)
329   Вызывает OverridesDetailsView->SetStructureData(nullptr)
330   Завершает вызов без значения
333 Объявляет — UGeometryCollection* EditableRestCollection = const_cast<UGeometryCollection*>(RestCollection);
334 Если (const IDataflowInstanceInterface* Interface = EditableRestCollection)
336   Вызывает OverridesDetailsView->GetDetailsView()->SetObject(EditableRestCollection)
337   Объявляет — TSharedPtr<FStructOnScope> StructOnScope = Interface->GetDataflowInstance().MakeStructOnScope();
338   Вызывает OverridesDetailsView->SetStructureData(StructOnScope)
341   Если (!DataflowContext.IsValid() || !IsValid(DataflowContext->Owner) || DataflowContext->Owner != EditableRestCollection)
343     Записывает в DataflowContext значение MakeShared<UE::Dataflow::FEngineContext>(EditableRestCollection)
```

<a id="sym-218763"></a>

## FFractureEditorModeToolkit::OnDataflowOverridesUpdateAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 348 · function

```
FReply FFractureEditorModeToolkit::OnDataflowOverridesUpdateAsset()
```

AST · строки 348–379

```
351 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
352 Если (FractureSettings && FractureSettings->RestCollection.IsValid())
354   Если (FractureEditorModeToolkit::Private::bUseNewDataflowEvaluator)
363     Вызывает DataflowEvaluator.Reset()
364     Если (DataflowContext)
366       Записывает в DataflowEvaluator значение DataflowContext->EvaluateGraph<UE::Dataflow::FDataflowTaskGraphEvaluator>(/*OnEvaluationCompleted*/{})
367       Если (!DataflowEvaluator.IsValid())
369         Вызывает UE_LOGF(LogFractureTool, Error, "FractureMode: Failed to start evaluating Dataflow graph for geometry collection %ls", *FractureSettings->RestCollection->GetFName().ToString())
373   Иначе
375     Вызывает FractureSettings->RestCollection->GetDataflowInstance().UpdateOwnerAsset(/* bUpdateDependentAssets */true)
378 Возвращает FReply::Handled()
```

<a id="sym-218764"></a>

## FFractureEditorModeToolkit::CanDataflowOverridesUpdateAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 381 · function

```
bool FFractureEditorModeToolkit::CanDataflowOverridesUpdateAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 381–384

```
383 Возвращает true
```

<a id="sym-218765"></a>

## FFractureEditorModeToolkit::GetDataflowOverridesUpdateAssetEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 386 · function

```
bool FFractureEditorModeToolkit::GetDataflowOverridesUpdateAssetEnabled() const
```

AST · строки 386–397

```
388 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
389 Если (FractureSettings && FractureSettings->RestCollection.IsValid())
391   Если (FractureSettings->RestCollection->GetDataflowInstance().GetDataflowAsset())
393     Возвращает true
396 Возвращает false
```

<a id="sym-218766"></a>

## FFractureEditorModeToolkit::Init

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 399 · function

```
void FFractureEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 399–642

```
401 Объявляет — FFractureEditorModule& FractureModule = FModuleManager::GetModuleChecked<FFractureEditorModule>("FractureEditor");
403 Объявляет — const FFractureEditorCommands& Commands = FFractureEditorCommands::Get();
405 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
407 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FFractureEditorModeToolkit::OnObjectPostEditChange)
409 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
410 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &FFractureEditorModeToolkit::HandleMapChanged)
412 Записывает в BeginPIEDelegateHandle значение FEditorDelegates::BeginPIE.AddLambda([this](bool bSimulating) { SetActiveTool(nullptr); })
417 Объявляет — FDetailsViewArgs DetailsViewArgs;
418 Записывает в DetailsViewArgs.bAllowSearch значение false
419 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
420 Записывает в DetailsViewArgs.bHideSelectionTip значение true
421 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
422 Записывает в DetailsViewArgs.bShowOptions значение false
423 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
424 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
425 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
426 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
427 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
429 Записывает в DetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
430 Записывает в FractureSettingsDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
431 Вызывает EditModule.RegisterCustomClassLayout("FractureSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FFractureViewSettingsCustomization::MakeInstance, this))
433 Объявляет — TArray<UObject*> Settings;
434 Вызывает Settings.Add(GetMutableDefault<UFractureSettings>())
435 Вызывает FractureSettingsDetailsView->SetObjects(Settings)
437 Записывает в HistogramDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
438 Вызывает EditModule.RegisterCustomClassLayout("HistogramSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FHistogramSettingsCustomization::MakeInstance, this))
439 Вызывает HistogramDetailsView->SetObject(GetMutableDefault<UHistogramSettings>())
441 Записывает в OutlinerDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
442 Вызывает EditModule.RegisterCustomClassLayout("OutlinerSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FOutlinerSettingsCustomization::MakeInstance, this))
443 Вызывает OutlinerDetailsView->SetObject(GetMutableDefault<UOutlinerSettings>())
445 Вызывает CreateVariableOverrideDetailView()
446 Вызывает CreateDataflowProgressBar()
448 Вызывает AssetLocationModes.Reset()
449 Вызывает AssetLocationModes.Add(MakeShared<FString>(TEXT("Source Asset Folder")))
450 Вызывает AssetLocationModes.Add(MakeShared<FString>(TEXT("Last Used Folder")))
451 Вызывает AssetLocationModes.Add(MakeShared<FString>(TEXT("Content Browser Folder")))
452 Записывает в AssetLocationMode значение SNew(STextComboBox) .OptionsSource(&AssetLocationModes) .OnSelectionChanged_Lambda([&](TSharedPtr<FString> String, ESelectInfo::Type) { UpdateAssetLocationMode(String); })
456 Объявляет — const TSharedPtr<SVerticalBox> Content = SNew(SVerticalBox) + SVerticalBox::Slot().HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().Padding(0).HAlign(HAlign_Left).VAlign(VAlign_Center).FillWidth(2.f) [ SNew(STextBlock) .Text(LOCTEXT("AssetLocationLabel", "New Asset Location")) ] + SHorizontalBox::Slot().Padding(0).FillWidth(4.0f) [ AssetLocationMode->AsShared() ] ];
471 Объявляет — TSharedPtr<SExpandableArea> AssetConfigPanel = SNew(SExpandableArea) .HeaderPadding(FMargin(0.f)) .Padding(FMargin(8.f)) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .AreaTitleFont(FAppStyle::Get().GetFontStyle("EditorModesPanel.CategoryFontStyle")) .BodyContent() [ Content->AsShared() ] .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().HAlign(HAlign_Left).VAlign(VAlign_Center).FillWidth(2.f) [ SNew(STextBlock) .Text(LOCTEXT("FractureSettingsPanelHeader", "Fracture Mode Quick Settings")) ] + SHorizontalBox::Slot().HAlign(HAlign_Right).VAlign(VAlign_Center).AutoWidth() [ SNew(SComboButton) .HasDownArrow(false) .MenuPlacement(EMenuPlacement::MenuPlacement_MenuRight) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(FOnGetContent::CreateLambda([this]() { return MakeMenu_FractureModeConfigSettings(); })) .ContentPadding(FMargin(3.0f, 1.0f)) .ButtonContent() [ SNew(SImage) .Image(FFractureEditorStyle::Get().GetBrush("FractureEditor.DefaultSettings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
511 Объявляет — TSharedPtr<SVerticalBox> DataflowOverrideWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SScrollBox) + SScrollBox::Slot() [ OverridesDetailsView->GetWidget().ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() [ DataflowProgressBar.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(4.0) .AutoWidth() [ SNew(SPrimaryButton) .OnClicked(this, &FFractureEditorModeToolkit::OnDataflowOverridesUpdateAsset) .IsEnabled(this, &FFractureEditorModeToolkit::CanDataflowOverridesUpdateAsset) .Text(LOCTEXT("DataflowOverrideUpdateAssetButton", "Update Asset From Dataflow")) .IsEnabled_Lambda([this]() -> bool { return GetDataflowOverridesUpdateAssetEnabled(); }) ] ];
548 Объявляет — const TSharedPtr<SVerticalBox> ToolkitWidgetVBox = SNew(SVerticalBox);
550 Объявляет — float Padding = 4.0f;
551 Объявляет — FMargin MorePadding = FMargin(10.0f, 2.0f);
552 Операция — SAssignNew(ToolkitWidget, SBorder).HAlign(HAlign_Fill) .Padding(4) [ ToolkitWidgetVBox->AsShared() ]
557 Операция — ToolkitWidgetVBox->AddSlot().HAlign(HAlign_Fill).FillHeight(1.f) [ SNew(SSplitter) .Orientation( Orient_Vertical ) +SSplitter::Slot() .SizeRule( TAttribute<SSplitter::ESizeRule>::Create( [this] () { return (GetActiveTool() != nullptr) ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; } ) ) .Value(1.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SScrollBox) +SScrollBox::Slot() [ FractureSettingsDetailsView.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() [ DataflowOverrideWidget.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SScrollBox) + SScrollBox::Slot() [ DetailsView.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .Padding(4.0) .AutoWidth() [ SNew(SPrimaryButton) .OnClicked(this, &FFractureEditorModeToolkit::OnModalClicked) .IsEnabled( this, &FFractureEditorModeToolkit::CanExecuteModal) .Text_Lambda( [this] () -> FText { return ActiveTool ? ActiveTool->GetApplyText() : LOCTEXT("FractureApplyButton", "Apply"); }) .Visibility_Lambda( [this] () -> EVisibility { return (GetActiveTool() == nullptr) ? EVisibility::Collapsed : EVisibility::Visible; }) ] + SHorizontalBox::Slot() .Padding(4.0) .AutoWidth() [ SNew(SButton) .OnClicked_Lambda( [this] () -> FReply { SetActiveTool(0); return FReply::Handled(); } ) .Text(FText(LOCTEXT("FractureCancelButton", "Cancel"))) .Visibility_Lambda( [this] () -> EVisibility { return (GetActiveTool() == nullptr) ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] ] ]
624 Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).VAlign(VAlign_Bottom).Padding(0) [ AssetConfigPanel->AsShared() ]
631 Объявляет — UFractureModeSettings* FractureModeSettings = GetMutableDefault<UFractureModeSettings>();
632 Записывает в ProjectSettingsModifiedHandle значение FractureModeSettings->OnModified.AddLambda([this](UObject*, FProperty*) { OnProjectSettingsModified(); })
635 Вызывает UpdateAssetPanelFromSettings()
638 Вызывает BindCommands()
640 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
```

<a id="sym-218767"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 413 · function

```
FFractureEditorModeToolkit::Init::__anon500a06520302(bool bSimulating)
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [this]
414 Вызывает SetActiveTool(nullptr)
```

<a id="sym-218768"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520402

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 454 · function

```
FFractureEditorModeToolkit::Init::__anon500a06520402(TSharedPtr<FString> String, ESelectInfo::Type)
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — [&]
454 Вызывает UpdateAssetLocationMode(String)
```

<a id="sym-218769"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520502

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 496 · function

```
FFractureEditorModeToolkit::Init::__anon500a06520502()
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [this]
497 Возвращает MakeMenu_FractureModeConfigSettings()
```

<a id="sym-218770"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520602

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 544 · function

```
bool FFractureEditorModeToolkit::Init::__anon500a06520602()
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [this]
544 Возвращает GetDataflowOverridesUpdateAssetEnabled()
```

<a id="sym-218771"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520702

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 563 · function

```
FFractureEditorModeToolkit::Init::__anon500a06520702()
```

Лямбда AST · строки 563–565

```
563 Захват лямбды — [this]
564 Возвращает (GetActiveTool() != nullptr) ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-218772"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520802

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 608 · function

```
FText FFractureEditorModeToolkit::Init::__anon500a06520802()
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — [this]
608 Возвращает ActiveTool ? ActiveTool->GetApplyText() : LOCTEXT("FractureApplyButton", "Apply")
```

<a id="sym-218773"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520902

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 609 · function

```
EVisibility FFractureEditorModeToolkit::Init::__anon500a06520902()
```

Лямбда AST · строки 609–609

```
609 Захват лямбды — [this]
609 Возвращает (GetActiveTool() == nullptr) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-218774"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520a02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 617 · function

```
FReply FFractureEditorModeToolkit::Init::__anon500a06520a02()
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — [this]
617 Вызывает SetActiveTool(0)
617 Возвращает FReply::Handled()
```

<a id="sym-218775"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520b02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 619 · function

```
EVisibility FFractureEditorModeToolkit::Init::__anon500a06520b02()
```

Лямбда AST · строки 619–619

```
619 Захват лямбды — [this]
619 Возвращает (GetActiveTool() == nullptr) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-218776"></a>

## FFractureEditorModeToolkit::Init::__anon500a06520c02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 632 · function

```
FFractureEditorModeToolkit::Init::__anon500a06520c02(UObject*, FProperty*)
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — [this]
632 Вызывает OnProjectSettingsModified()
```

<a id="sym-218777"></a>

## FFractureEditorModeToolkit::OnProjectSettingsModified

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 644 · function

```
void FFractureEditorModeToolkit::OnProjectSettingsModified()
```

Передаёт управление UpdateAssetPanelFromSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает UpdateAssetPanelFromSettings()
```

<a id="sym-218778"></a>

## __anon500a06520d11::MakeFractureQuickSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 652 · function

```
void __anon500a06520d11::MakeFractureQuickSettings(FMenuBuilder & MenuBuilder)
```

AST · строки 652–677

```
654 Объявляет — const FUIAction OpenFractureModeProjectSettings( FExecuteAction::CreateLambda([] { if (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings")) { SettingsModule->ShowViewer("Project", "Plugins", "FractureMode"); } }), FCanExecuteAction(), FIsActionChecked());
662 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FractureModeProjectSettings", "Project Settings"), LOCTEXT("FractureModeProjectSettings_Tooltip", "Jump to the Project Settings for Fracture Mode. Project Settings are Project-specific."), FSlateIcon(), OpenFractureModeProjectSettings, NAME_None, EUserInterfaceActionType::Button)
666 Объявляет — const FUIAction OpenFractureModeEditorSettings( FExecuteAction::CreateLambda([] { if (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings")) { SettingsModule->ShowViewer("Editor", "Plugins", "FractureEditor"); } }), FCanExecuteAction(), FIsActionChecked());
674 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FractureModeEditorSettings", "Editor Settings"), LOCTEXT("FractureModeEditorSettings_Tooltip", "Jump to the Editor Settings for Fracture Mode. Editor Settings apply across all Projects."), FSlateIcon(), OpenFractureModeEditorSettings, NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-218779"></a>

## __anon500a06520d11::MakeFractureQuickSettings::__anon500a06520e02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 656 · function

```
__anon500a06520d11::MakeFractureQuickSettings::__anon500a06520e02
```

Лямбда AST · строки 656–661

```
655 Захват лямбды — []
657 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
659   Вызывает SettingsModule->ShowViewer("Project", "Plugins", "FractureMode")
```

<a id="sym-218780"></a>

## __anon500a06520d11::MakeFractureQuickSettings::__anon500a06520f02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 668 · function

```
__anon500a06520d11::MakeFractureQuickSettings::__anon500a06520f02
```

Лямбда AST · строки 668–673

```
667 Захват лямбды — []
669 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
671   Вызывает SettingsModule->ShowViewer("Editor", "Plugins", "FractureEditor")
```

<a id="sym-218781"></a>

## FFractureEditorModeToolkit::MakeMenu_FractureModeConfigSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 680 · function

```
TSharedRef<SWidget> FFractureEditorModeToolkit::MakeMenu_FractureModeConfigSettings()
```

AST · строки 680–702

```
682 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>());
684 Вызывает MenuBuilder.BeginSection("Section_Settings", LOCTEXT("Section_Settings", "Quick Settings"))
685 Объявляет — constexpr bool bQuickSettingsInSubMenu = false;
686 Если (!bQuickSettingsInSubMenu)
688   Вызывает MakeFractureQuickSettings(MenuBuilder)
690 Иначе
692   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("QuickSettingsSubMenu", "Jump To Settings"), LOCTEXT("QuickSettingsSubMenu_ToolTip", "Jump to sections of the Settings dialogs relevant to Fracture Mode"), FNewMenuDelegate::CreateLambda([=](FMenuBuilder& SubMenuBuilder) { MakeFractureQuickSettings(SubMenuBuilder); }))
698 Вызывает MenuBuilder.EndSection()
700 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
701 Возвращает MenuWidget
```

<a id="sym-218782"></a>

## FFractureEditorModeToolkit::MakeMenu_FractureModeConfigSettings::__anon500a06521002

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 694 · function

```
FFractureEditorModeToolkit::MakeMenu_FractureModeConfigSettings::__anon500a06521002(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 694–696

```
694 Захват лямбды — [=]
695 Вызывает MakeFractureQuickSettings(SubMenuBuilder)
```

<a id="sym-218783"></a>

## FFractureEditorModeToolkit::RequestModeUITabs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 704 · function

```
void FFractureEditorModeToolkit::RequestModeUITabs()
```

AST · строки 704–728

```
706 Вызывает FModeToolkit::RequestModeUITabs()
707 Если (TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
709   Объявляет — TSharedPtr<FWorkspaceItem> MenuModeCategoryPtr = ModeUILayerPtr->GetModeMenuCategory();
711   Если (!MenuModeCategoryPtr)
713     Завершает вызов без значения
715   Записывает в HierarchyTabInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FFractureEditorModeToolkit::CreateHierarchyTab)
716   Записывает в HierarchyTabInfo.TabLabel значение LOCTEXT("FractureHierarchy", "Fracture Hierarchy")
717   Записывает в HierarchyTabInfo.TabTooltip значение LOCTEXT("ModesToolboxTabTooltipText", "Open the  Modes tab, which contains the active editor mode's settings.")
718   Записывает в HierarchyTabInfo.TabIcon значение GetEditorModeIcon()
719   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::TopRightTabID, HierarchyTabInfo)
722   Записывает в StatisticsTabInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FFractureEditorModeToolkit::CreateStatisticsTab)
723   Записывает в StatisticsTabInfo.TabLabel значение LOCTEXT("FractureStatistics", "Level Statistics")
724   Записывает в StatisticsTabInfo.TabTooltip значение LOCTEXT("ModesToolboxTabTooltipText", "Open the  Modes tab, which contains the active editor mode's settings.")
725   Записывает в StatisticsTabInfo.TabIcon значение GetEditorModeIcon()
726   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::BottomLeftTabID, StatisticsTabInfo)
```

<a id="sym-218784"></a>

## FFractureEditorModeToolkit::GetInlineContent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 730 · function

```
TSharedPtr<SWidget> FFractureEditorModeToolkit::GetInlineContent() const
```

AST · строки 730–739

```
732 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) [ ToolkitWidget.ToSharedRef() ]
```

<a id="sym-218785"></a>

## FFractureEditorModeToolkit::InvokeUI

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 741 · function

```
void FFractureEditorModeToolkit::InvokeUI()
```

AST · строки 741–941

```
743 Вызывает FModeToolkit::InvokeUI()
750 Вызывает InlineContentHolder->SetContent(GetInlineContent().ToSharedRef())
752 Если (TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
754   Объявляет — TSharedPtr<FTabManager> TabManagerPtr = ModeUILayerPtr->GetTabManager();
755   Если (!TabManagerPtr)
757     Завершает вызов без значения
759   Записывает в HierarchyTab значение TabManagerPtr->TryInvokeTab(UAssetEditorUISubsystem::TopRightTabID)
760   Записывает в StatisticsTab значение TabManagerPtr->TryInvokeTab(UAssetEditorUISubsystem::BottomLeftTabID)
770 Объявляет — UFractureModeCustomizationSettings* UISettings = GetMutableDefault<UFractureModeCustomizationSettings>();
773 Объявляет — FVector4 HeaderRadii(4, 4, 0, 0);
774 Объявляет — const FSlateBrush* BaseBrush = FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaHeader");
775 Если (BaseBrush != nullptr)
777   Записывает в HeaderRadii значение BaseBrush->OutlineSettings.CornerRadii
781 Объявляет — TMap<FString, FLinearColor> SectionIconColorMap;
782 Объявляет — TMap<FString, TMap<FString, FLinearColor>> SectionToolIconColorMap;
783 Перебор — for (const FFractureModeCustomToolColor& ToolColor : UISettings->ToolColors)
785   Объявляет — FString SectionName, ToolName;
786   Вызывает ToolColor.ToolName.Split(".", &SectionName, &ToolName)
787   Вызывает SectionName.ToLowerInline()
788   Если (ToolName.Len() > 0)
790     Если (!SectionToolIconColorMap.Contains(SectionName))
792       Вызывает SectionToolIconColorMap.Emplace(SectionName, TMap<FString, FLinearColor>())
794     Вызывает SectionToolIconColorMap[SectionName].Add(ToolName, ToolColor.Color)
796   Иначе
798     Вызывает SectionIconColorMap.Emplace(ToolColor.ToolName.ToLower(), ToolColor.Color)
802 Перебор — for (FEdModeToolbarRow& ToolbarRow : ActiveToolBarRows)
805   Перебор — for (FFractureModeCustomSectionColor ToolColor : UISettings->SectionColors)
807     Если (ToolColor.SectionName.Equals(ToolbarRow.DisplayName.ToString(), ESearchCase::IgnoreCase) || ToolColor.SectionName.Equals(ToolbarRow.PaletteName.ToString(), ESearchCase::IgnoreCase))
814       Объявляет — TSharedPtr<SWidget> ExpanderVBoxWidget = (ToolbarRow.ToolbarWidget.IsValid() && ToolbarRow.ToolbarWidget->GetParentWidget().IsValid()) ? ToolbarRow.ToolbarWidget->GetParentWidget()->GetParentWidget() : TSharedPtr<SWidget>();
816       Если (ExpanderVBoxWidget.IsValid() && ExpanderVBoxWidget->GetTypeAsString().Compare(TEXT("SVerticalBox")) == 0)
818         Объявляет — TSharedPtr<SVerticalBox> ExpanderVBox = StaticCastSharedPtr<SVerticalBox>(ExpanderVBoxWidget);
819         Если (ExpanderVBox.IsValid() && ExpanderVBox->NumSlots() > 0)
821           Объявляет — const TSharedRef<SWidget>& SlotWidgetRef = ExpanderVBox->GetSlot(0).GetWidget();
822           Объявляет — TSharedPtr<SWidget> SlotWidgetPtr(SlotWidgetRef);
823           Если (SlotWidgetPtr.IsValid() && SlotWidgetPtr->GetTypeAsString().Compare(TEXT("SBorder")) == 0)
825             Объявляет — TSharedPtr<SBorder> TopBorder = StaticCastSharedPtr<SBorder>(SlotWidgetPtr);
826             Если (TopBorder.IsValid())
828               Вызывает TopBorder->SetBorderImage(new FSlateRoundedBoxBrush(FSlateColor(ToolColor.Color), HeaderRadii))
833       Выходит из ближайшего цикла или switch — break;
838   Объявляет — FLinearColor* SectionIconColor = SectionIconColorMap.Find(ToolbarRow.PaletteName.ToString().ToLower());
839   Если (!SectionIconColor)
841     Записывает в SectionIconColor значение SectionIconColorMap.Find(ToolbarRow.DisplayName.ToString().ToLower())
843   Объявляет — TMap<FString, FLinearColor>* SectionToolIconColors = SectionToolIconColorMap.Find(ToolbarRow.PaletteName.ToString().ToLower());
844   Если (!SectionToolIconColors)
846     Записывает в SectionToolIconColors значение SectionToolIconColorMap.Find(ToolbarRow.DisplayName.ToString().ToLower())
848   Если (SectionIconColor || SectionToolIconColors)
853     Если (ToolbarRow.ToolbarWidget.IsValid() && ToolbarRow.ToolbarWidget->GetTypeAsString().Compare(TEXT("SMultiBoxWidget")) == 0)
855       Объявляет — auto FindFirstChildWidget = [](const TSharedPtr<SWidget>& Widget, const FString& WidgetType) { auto FindFirstChildWidgetImpl = [](const TSharedPtr<SWidget>& Widget, const FString& WidgetType, auto& FindRef) -> TSharedPtr<SWidget> { TSharedPtr<SWidget> Result; if (Widget.IsValid()) { FChildren* Children = Widget->GetChildren(); const int32 NumChild = Children ? Children->NumSlot() : 0; for (int32 ChildIdx = 0; ChildIdx < NumChild; ++ChildIdx) { const TSharedRef<SWidget> ChildWidgetRef = Children->GetChildAt(ChildIdx); TSharedPtr<SWidget> ChildWidgetPtr(ChildWidgetRef); if (ChildWidgetPtr.IsValid()) { if (ChildWidgetPtr->GetTypeAsString().Compare(WidgetType) == 0) { Result = ChildWidgetPtr; break; } Result = FindRef(ChildWidgetPtr, WidgetType, FindRef); if (Result.IsValid()) { break; } } } } return Result; }; return FindFirstChildWidgetImpl(Widget, WidgetType, FindFirstChildWidgetImpl); };
889       Объявляет — TSharedPtr<SWidget> PanelWidget = FindFirstChildWidget(ToolbarRow.ToolbarWidget, TEXT("SUniformWrapPanel"));
890       Если (PanelWidget.IsValid())
893         Объявляет — FChildren* PanelChildren = PanelWidget->GetChildren();
894         Объявляет — const int32 NumChild = PanelChildren ? PanelChildren->NumSlot() : 0;
895         Цикл — for (int32 ChildIdx = 0; ChildIdx < NumChild; ++ChildIdx)
897           Объявляет — const TSharedRef<SWidget> ChildWidgetRef = PanelChildren->GetChildAt(ChildIdx);
898           Объявляет — TSharedPtr<SWidget> ChildWidgetPtr(ChildWidgetRef);
899           Если (ChildWidgetPtr.IsValid() && ChildWidgetPtr->GetTypeAsString().Compare(TEXT("SToolBarButtonBlock")) == 0)
901             Объявляет — TSharedPtr<SToolBarButtonBlock> ToolBarButton = StaticCastSharedPtr<SToolBarButtonBlock>(ChildWidgetPtr);
902             Если (ToolBarButton.IsValid())
904               Объявляет — TSharedPtr<SWidget> LayeredImageWidget = FindFirstChildWidget(ToolBarButton, TEXT("SLayeredImage"));
905               Объявляет — TSharedPtr<SWidget> TextBlockWidget = FindFirstChildWidget(ToolBarButton, TEXT("STextBlock"));
906               Если (LayeredImageWidget.IsValid() && TextBlockWidget.IsValid())
908                 Объявляет — TSharedPtr<SImage> ImageWidget = StaticCastSharedPtr<SImage>(LayeredImageWidget);
909                 Объявляет — TSharedPtr<STextBlock> TextWidget = StaticCastSharedPtr<STextBlock>(TextBlockWidget);
912                 Объявляет — FLinearColor* TintColor = SectionToolIconColors ? SectionToolIconColors->Find(TextWidget->GetText().ToString()) : nullptr;
913                 Если (!TintColor)
915                   Объявляет — const FString* SourceText = FTextInspector::GetSourceString(TextWidget->GetText());
916                   Записывает в TintColor значение SectionToolIconColors && SourceText ? SectionToolIconColors->Find(*SourceText) : nullptr
917                   Если (!TintColor)
919                     Записывает в TintColor значение SectionIconColor
922                 Если (TintColor)
924                   Вызывает ImageWidget->SetColorAndOpacity(FSlateColor(*TintColor))
936 Объявляет — UFractureEditorMode* Mode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
937 Если (Mode)
939   Вызывает Mode->RefreshOutlinerWithCurrentSelection()
```

<a id="sym-218786"></a>

## FFractureEditorModeToolkit::InvokeUI::__anon500a06521102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 856 · function

```
FFractureEditorModeToolkit::InvokeUI::__anon500a06521102(const TSharedPtr<SWidget>& Widget, const FString& WidgetType)
```

Лямбда AST · строки 856–887

```
855 Захват лямбды — []
857 Объявляет — auto FindFirstChildWidgetImpl = [](const TSharedPtr<SWidget>& Widget, const FString& WidgetType, auto& FindRef) -> TSharedPtr<SWidget> { TSharedPtr<SWidget> Result; if (Widget.IsValid()) { FChildren* Children = Widget->GetChildren(); const int32 NumChild = Children ? Children->NumSlot() : 0; for (int32 ChildIdx = 0; ChildIdx < NumChild; ++ChildIdx) { const TSharedRef<SWidget> ChildWidgetRef = Children->GetChildAt(ChildIdx); TSharedPtr<SWidget> ChildWidgetPtr(ChildWidgetRef); if (ChildWidgetPtr.IsValid()) { if (ChildWidgetPtr->GetTypeAsString().Compare(WidgetType) == 0) { Result = ChildWidgetPtr; break; } Result = FindRef(ChildWidgetPtr, WidgetType, FindRef); if (Result.IsValid()) { break; } } } } return Result; };
886 Возвращает FindFirstChildWidgetImpl(Widget, WidgetType, FindFirstChildWidgetImpl)
```

<a id="sym-218787"></a>

## FFractureEditorModeToolkit::InvokeUI::__anon500a06521102::__anon500a06521202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 858 · function

```
TSharedPtr<SWidget> FFractureEditorModeToolkit::InvokeUI::__anon500a06521102::__anon500a06521202(const TSharedPtr<SWidget>& Widget, const FString& WidgetType, auto& FindRef)
```

Лямбда AST · строки 858–885

```
857 Захват лямбды — []
859 Объявляет — TSharedPtr<SWidget> Result;
860 Если (Widget.IsValid())
862   Объявляет — FChildren* Children = Widget->GetChildren();
863   Объявляет — const int32 NumChild = Children ? Children->NumSlot() : 0;
864   Цикл — for (int32 ChildIdx = 0; ChildIdx < NumChild; ++ChildIdx)
866     Объявляет — const TSharedRef<SWidget> ChildWidgetRef = Children->GetChildAt(ChildIdx);
867     Объявляет — TSharedPtr<SWidget> ChildWidgetPtr(ChildWidgetRef);
868     Если (ChildWidgetPtr.IsValid())
870       Если (ChildWidgetPtr->GetTypeAsString().Compare(WidgetType) == 0)
872         Записывает в Result значение ChildWidgetPtr
873         Выходит из ближайшего цикла или switch — break;
876       Записывает в Result значение FindRef(ChildWidgetPtr, WidgetType, FindRef)
877       Если (Result.IsValid())
879         Выходит из ближайшего цикла или switch — break;
884 Возвращает Result
```

<a id="sym-218788"></a>

## FFractureEditorModeToolkit::CreateHierarchyTab

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 943 · function

```
TSharedRef<SDockTab> FFractureEditorModeToolkit::CreateHierarchyTab(const FSpawnTabArgs & Args)
```

AST · строки 943–1042

```
945 Объявляет — float Padding = 4.0f;
946 Объявляет — FMargin MorePadding = FMargin(10.0f, 2.0f);
948 Объявляет — TSharedRef<SExpandableArea> HistogramExpander = SNew(SExpandableArea) .AreaTitle(FText(LOCTEXT("Histogram", "Histogram"))) .HeaderPadding(FMargin(2.0, 2.0)) .Padding(MorePadding) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .BodyBorderBackgroundColor(FLinearColor(1.0, 0.0, 0.0)) .AreaTitleFont(FAppStyle::Get().GetFontStyle("HistogramDetailsView.CategoryFontStyle")) .InitiallyCollapsed(true) .Clipping(EWidgetClipping::ClipToBounds) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ HistogramDetailsView.ToSharedRef() ] + SVerticalBox::Slot() [ SAssignNew(HistogramView, SGeometryCollectionHistogram) .OnBoneSelectionChanged(this, &FFractureEditorModeToolkit::OnHistogramBoneSelectionChanged) ] ];
972 Объявляет — TSharedRef<SExpandableArea> OutlinerExpander = SNew(SExpandableArea) .AreaTitle(FText(LOCTEXT("Outliner", "Outliner"))) .HeaderPadding(FMargin(2.0, 2.0)) .Padding(MorePadding) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .BodyBorderBackgroundColor(FLinearColor(1.0, 0.0, 0.0)) .AreaTitleFont(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>::Create([this, HistogramExpander]() { return HistogramExpander->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; })) .Value(1.f) [ HistogramExpander ] + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::FractionOfParent) .Value(1.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ OutlinerDetailsView.ToSharedRef() ] + SVerticalBox::Slot() [ SAssignNew(OutlinerView, SGeometryCollectionOutliner) .OnBoneSelectionChanged(this, &FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .HAlign(HAlign_Center) .OnClicked(this, &FFractureEditorModeToolkit::OnRefreshOutlinerButtonClicked) .Text(LOCTEXT("GCOUtliner_Refresh_Button_Text", "Refresh")) .ToolTipText(LOCTEXT("GCOUtliner_Refresh_Button_ToolTip", "Refresh the outliner")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &FFractureEditorModeToolkit::GetSelectionInfo) ] ] ] ];
1035 Объявляет — TSharedPtr<SDockTab> CreatedTab = SNew(SDockTab) [ OutlinerExpander ];
1040 Записывает в HierarchyTab значение CreatedTab
1041 Возвращает CreatedTab.ToSharedRef()
```

<a id="sym-218789"></a>

## FFractureEditorModeToolkit::CreateHierarchyTab::__anon500a06521302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 990 · function

```
FFractureEditorModeToolkit::CreateHierarchyTab::__anon500a06521302()
```

Лямбда AST · строки 990–992

```
990 Захват лямбды — [this, HistogramExpander]
991 Возвращает HistogramExpander->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-218790"></a>

## FFractureEditorModeToolkit::OnRefreshOutlinerButtonClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1044 · function

```
FReply FFractureEditorModeToolkit::OnRefreshOutlinerButtonClicked()
```

AST · строки 1044–1048

```
1046 Вызывает RefreshOutliner()
1047 Возвращает FReply::Handled()
```

<a id="sym-218791"></a>

## FFractureEditorModeToolkit::RefreshOutliner

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1050 · function

```
void FFractureEditorModeToolkit::RefreshOutliner()
```

AST · строки 1050–1056

```
1052 Если (OutlinerView)
1054   Вызывает OutlinerView->RegenerateItems()
```

<a id="sym-218792"></a>

## FFractureEditorModeToolkit::CreateStatisticsTab

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1058 · function

```
TSharedRef<SDockTab> FFractureEditorModeToolkit::CreateStatisticsTab(const FSpawnTabArgs & Args)
```

AST · строки 1058–1082

```
1060 Объявляет — FMargin MorePadding = FMargin(10.0f, 2.0f);
1061 Объявляет — TSharedRef<SExpandableArea> StatisticsExpander = SNew(SExpandableArea) .AreaTitle(FText(LOCTEXT("LevelStatistics", "Level Statistics"))) .HeaderPadding(FMargin(2.0, 2.0)) .Padding(MorePadding) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .BodyBorderBackgroundColor(FLinearColor(1.0, 0.0, 0.0)) .AreaTitleFont(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .BodyContent() [ SAssignNew(StatisticsView, SGeometryCollectionStatistics) //SNew(STextBlock) //.Text(LOCTEXT("Statt", "Statt")) //this, &FFractureEditorModeToolkit::GetStatisticsSummary) ];
1075 Объявляет — TSharedPtr<SDockTab> CreatedTab = SNew(SDockTab) [ StatisticsExpander ];
1080 Записывает в StatisticsTab значение CreatedTab
1081 Возвращает CreatedTab.ToSharedRef()
```

<a id="sym-218793"></a>

## FFractureEditorModeToolkit::SetOutlinerColumnMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1084 · function

```
void FFractureEditorModeToolkit::SetOutlinerColumnMode(EOutlinerColumnMode ColumnMode)
```

AST · строки 1084–1089

```
1086 Объявляет — UOutlinerSettings* OutlinerSettings = GetMutableDefault<UOutlinerSettings>();
1087 Записывает в OutlinerSettings->ColumnMode значение ColumnMode
1088 Вызывает UpdateOutlinerHeader()
```

<a id="sym-218794"></a>

## FFractureEditorModeToolkit::UpdateOutlinerHeader

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1091 · function

```
void FFractureEditorModeToolkit::UpdateOutlinerHeader()
```

AST · строки 1091–1097

```
1093 Вызывает OutlinerView->RegenerateHeader()
1094 Объявляет — FGeometryCollectionStatistics Stats;
1095 Вызывает GetStatisticsSummary(Stats)
1096 Вызывает StatisticsView->SetStatistics(Stats)
```

<a id="sym-218795"></a>

## FFractureEditorModeToolkit::OnObjectPostEditChange

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1099 · function

```
void FFractureEditorModeToolkit::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1099–1141

```
1101 Если (PropertyChangedEvent.Property)
1103   Если ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFractureSettings, ExplodeAmount))
1105     Вызывает OnExplodedViewValueChanged()
1107   Иначе
1107     Если ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFractureSettings, FractureLevel))
1109       Вызывает OnLevelViewValueChanged()
1111   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFractureSettings, bHideUnselected))
1113     Вызывает OnHideUnselectedChanged()
1115   Иначе
1115     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UHistogramSettings, bSorted))
1117       Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
1118       Вызывает HistogramView->RefreshView(HistogramSettings->bSorted)
1120     Иначе
1120       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UHistogramSettings, InspectedAttribute))
1122         Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
1123         Вызывает HistogramView->InspectAttribute(HistogramSettings->InspectedAttribute)
1125       Иначе
1125         Если ( (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UHistogramSettings, bShowRigids)) || (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UHistogramSettings, bShowClusters)) || (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UHistogramSettings, bShowEmbedded)) )
1129           Вызывает HistogramView->RegenerateNodes(GetLevelViewValue())
1131         Иначе
1131           Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UOutlinerSettings, ColorByLevel))
1133             Вызывает UpdateOutlinerHeader()
1134             Вызывает OutlinerView->RegenerateItems()
1136           Иначе
1136             Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UOutlinerSettings, ColumnMode))
1138               Вызывает UpdateOutlinerHeader()
```

<a id="sym-218796"></a>

## FFractureEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1167 · function

```
FText FFractureEditorModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

AST · строки 1167–1202

```
1169 Если (Palette == FractureEditorModeToolkit::GenerateTools)
1171   Возвращает LOCTEXT("FractureEditorModeTookit_GenerateTools", "Generate")
1173 Если (Palette == FractureEditorModeToolkit::SelectTools)
1175   Возвращает LOCTEXT("FractureEditorModeTookit_SelectTools", "Select")
1177 Если (Palette == FractureEditorModeToolkit::FractureTools)
1179   Возвращает LOCTEXT("FractureEditorModeTookit_FractureTools", "Fracture")
1181 Если (Palette == FractureEditorModeToolkit::EditTools)
1183   Возвращает LOCTEXT("FractureEditorModeTookit_EditTools", "Edit")
1185 Если (Palette == FractureEditorModeToolkit::ClusterTools)
1187   Возвращает LOCTEXT("FractureEditorModeTookit_ClusterTools", "Cluster")
1189 Если (Palette == FractureEditorModeToolkit::EmbedTools)
1191   Возвращает LOCTEXT("FractureEditorModeTookit_EmbedTools", "Embed")
1193 Если (Palette == FractureEditorModeToolkit::UtilitiesTools)
1195   Возвращает LOCTEXT("FractureEditorModeTookit_UtilitiesTools", "Utilities")
1197 Если (Palette == FractureEditorModeToolkit::FavoritesTools)
1199   Возвращает LOCTEXT("FractureEditorModeTookit_FavoritesTools", "Favorites")
1201 Возвращает FText::FromName(Palette)
```

<a id="sym-218797"></a>

## FFractureEditorModeToolkit::SetInitialPalette

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1204 · function

```
void FFractureEditorModeToolkit::SetInitialPalette()
```

AST · строки 1204–1215

```
1207 Если (IsGeometryCollectionSelected())
1209   Вызывает SetCurrentPalette(FractureEditorModeToolkit::SelectTools)
1211 Иначе
1213   Вызывает SetCurrentPalette(FractureEditorModeToolkit::GenerateTools)
```

<a id="sym-218798"></a>

## FFractureEditorModeToolkit::GetToolPaletteNames

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1217 · function

```
void FFractureEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNamesOut) const
```

AST · строки 1217–1249

```
1219 Записывает в PaletteNamesOut значение PaletteNames
1221 Объявляет — UFractureModeCustomizationSettings* UISettings = GetMutableDefault<UFractureModeCustomizationSettings>();
1224 Если (UISettings->ToolSectionOrder.Num() > 0)
1226   Объявляет — TArray<FName> NewPaletteNames;
1227   Перебор — for (FString SectionName : UISettings->ToolSectionOrder)
1229     Цикл — for (int32 k = 0; k < PaletteNamesOut.Num(); ++k)
1231       Если (SectionName.Equals(GetToolPaletteDisplayName(PaletteNamesOut[k]).ToString(), ESearchCase::IgnoreCase) || SectionName.Equals(PaletteNamesOut[k].ToString(), ESearchCase::IgnoreCase))
1234         Вызывает NewPaletteNames.Add(PaletteNamesOut[k])
1235         Вызывает PaletteNamesOut.RemoveAt(k)
1236         Выходит из ближайшего цикла или switch — break;
1240   Вызывает NewPaletteNames.Append(PaletteNamesOut)
1241   Записывает в PaletteNamesOut значение MoveTemp(NewPaletteNames)
1245 Если (UISettings->ToolFavorites.Num() > 0)
1247   Вызывает PaletteNamesOut.Insert(FractureEditorModeToolkit::FavoritesTools, 0)
```

<a id="sym-218799"></a>

## FFractureEditorModeToolkit::BuildToolPalette

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1251 · function

```
void FFractureEditorModeToolkit::BuildToolPalette(FName PaletteIndex,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 1251–1343

```
1253 Объявляет — const FFractureEditorCommands& Commands = FFractureEditorCommands::Get();
1255 Если (PaletteIndex == FractureEditorModeToolkit::FavoritesTools)
1257   Объявляет — UFractureModeCustomizationSettings* UISettings = GetMutableDefault<UFractureModeCustomizationSettings>();
1260   Перебор — for (FString ToolName : UISettings->ToolFavorites)
1262     Объявляет — bool bFound = false;
1263     Объявляет — TSharedPtr<FUICommandInfo> FoundToolCommand = Commands.FindToolByName(ToolName, bFound);
1264     Если (bFound)
1266       Вызывает ToolbarBuilder.AddToolBarButton(FoundToolCommand)
1268     Иначе
1270       Вызывает UE_LOGF(LogFractureTool, Display, "FractureMode: could not find Favorited Tool %ls", *ToolName)
1274 Иначе
1274   Если (PaletteIndex == FractureEditorModeToolkit::GenerateTools)
1276     Вызывает ToolbarBuilder.AddToolBarButton(Commands.GenerateAsset)
1277     Вызывает ToolbarBuilder.AddToolBarButton(Commands.ResetAsset)
1279   Иначе
1279     Если (PaletteIndex == FractureEditorModeToolkit::SelectTools)
1281       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectAll)
1282       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectInvert)
1283       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectNone)
1284       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectParent)
1285       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectChildren)
1286       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectSiblings)
1287       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectAllInLevel)
1288       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectNeighbors)
1289       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectLeaves)
1290       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectClusters)
1291       Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectCustom)
1293     Иначе
1293       Если (PaletteIndex == FractureEditorModeToolkit::FractureTools)
1295         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Uniform)
1296         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Clustered)
1297         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Radial)
1298         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Planar)
1299         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Slice)
1300         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Brick)
1301         Вызывает ToolbarBuilder.AddToolBarButton(Commands.Mesh)
1302         Вызывает ToolbarBuilder.AddToolBarButton(Commands.CustomVoronoi)
1304       Иначе
1304         Если (PaletteIndex == FractureEditorModeToolkit::EditTools)
1306           Вызывает ToolbarBuilder.AddToolBarButton(Commands.DeleteBranch)
1307           Вызывает ToolbarBuilder.AddToolBarButton(Commands.Hide)
1308           Вызывает ToolbarBuilder.AddToolBarButton(Commands.Unhide)
1309           Вызывает ToolbarBuilder.AddToolBarButton(Commands.MergeSelected)
1312         Иначе
1312           Если (PaletteIndex == FractureEditorModeToolkit::ClusterTools)
1314             Вызывает ToolbarBuilder.AddToolBarButton(Commands.AutoCluster)
1315             Вызывает ToolbarBuilder.AddToolBarButton(Commands.ClusterMagnet)
1316             Вызывает ToolbarBuilder.AddToolBarButton(Commands.Flatten)
1317             Вызывает ToolbarBuilder.AddToolBarButton(Commands.Cluster)
1318             Вызывает ToolbarBuilder.AddToolBarButton(Commands.Uncluster)
1319             Вызывает ToolbarBuilder.AddToolBarButton(Commands.MoveUp)
1320             Вызывает ToolbarBuilder.AddToolBarButton(Commands.ClusterMerge)
1322           Иначе
1322             Если (PaletteIndex == FractureEditorModeToolkit::EmbedTools)
1324               Вызывает ToolbarBuilder.AddToolBarButton(Commands.AddEmbeddedGeometry)
1325               Вызывает ToolbarBuilder.AddToolBarButton(Commands.AutoEmbedGeometry)
1326               Вызывает ToolbarBuilder.AddToolBarButton(Commands.FlushEmbeddedGeometry)
1328             Иначе
1328               Если (PaletteIndex == FractureEditorModeToolkit::UtilitiesTools)
1330                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.AutoUV)
1331                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Materials)
1332                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.RecomputeNormals)
1333                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Resample)
1334                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.ConvertToMesh)
1335                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Validate)
1336                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.MakeConvex)
1337                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Proximity)
1338                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.FixTinyGeo)
1339                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SplitIslands)
1340                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SetInitialDynamicState)
1341                 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SetRemoveOnBreak)
```

<a id="sym-218800"></a>

## FFractureEditorModeToolkit::BindCommands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1345 · function

```
void FFractureEditorModeToolkit::BindCommands()
```

AST · строки 1345–1433

```
1347 Объявляет — const FFractureEditorCommands& Commands = FFractureEditorCommands::Get();
1349 Вызывает ToolkitCommands->MapAction( Commands.ToggleShowBoneColors, FExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::ToggleShowBoneColors)//, )
1354 Вызывает ToolkitCommands->MapAction( Commands.ViewUpOneLevel, FExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::ViewUpOneLevel)//, )
1359 Вызывает ToolkitCommands->MapAction( Commands.ViewDownOneLevel, FExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::ViewDownOneLevel)//, )
1364 Вызывает ToolkitCommands->MapAction( Commands.ExplodeMore, FExecuteAction::CreateLambda([this]() { this->OnSetExplodedViewValue( FMath::Min(1.0, this->GetExplodedViewValue() + .1) ); } ), EUIActionRepeatMode::RepeatEnabled )
1370 Вызывает ToolkitCommands->MapAction( Commands.ExplodeLess, FExecuteAction::CreateLambda([this]() { this->OnSetExplodedViewValue( FMath::Max(0.0, this->GetExplodedViewValue() - .1) ); } ), EUIActionRepeatMode::RepeatEnabled )
1376 Вызывает ToolkitCommands->MapAction( Commands.CancelTool, FExecuteAction::CreateLambda([this]() { if (GetActiveTool()) { this->SetActiveTool(nullptr); } else { GEditor->SelectNone(true, true, false); } }), FCanExecuteAction::CreateLambda([this]() { // don't capture escape when in PIE or simulating return GEditor->PlayWorld == NULL && !GEditor->bIsSimulatingInEditor; }) )
1397 Объявляет — TArray<UClass*> SourceClasses = FindFractureToolClasses();
1398 Перебор — for (UClass* Class : SourceClasses)
1400   Если (Class->IsChildOf(UFractureModalTool::StaticClass()))
1402     Объявляет — TSubclassOf<UFractureModalTool> SubclassOf = Class;
1403     Объявляет — UFractureModalTool* FractureTool = SubclassOf->GetDefaultObject<UFractureModalTool>();
1406     Если (FractureTool->GetUICommandInfo())
1408       Вызывает ToolkitCommands->MapAction( FractureTool->GetUICommandInfo(), FExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::SetActiveTool, FractureTool), FCanExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::CanSetModalTool, FractureTool), FIsActionChecked::CreateSP(this, &FFractureEditorModeToolkit::IsActiveTool, FractureTool) )
1416   Иначе
1418     Объявляет — TSubclassOf<UFractureActionTool> SubclassOf = Class;
1419     Объявляет — UFractureActionTool* FractureTool = SubclassOf->GetDefaultObject<UFractureActionTool>();
1422     Если (FractureTool->GetUICommandInfo())
1424       Вызывает ToolkitCommands->MapAction( FractureTool->GetUICommandInfo(), FExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::ExecuteAction, FractureTool), FCanExecuteAction::CreateSP(this, &FFractureEditorModeToolkit::CanExecuteAction, FractureTool) )
```

<a id="sym-218801"></a>

## FFractureEditorModeToolkit::BindCommands::__anon500a06521402

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1366 · function

```
FFractureEditorModeToolkit::BindCommands::__anon500a06521402()
```

Лямбда AST · строки 1366–1366

```
1366 Захват лямбды — [this]
1366 Вызывает this->OnSetExplodedViewValue( FMath::Min(1.0, this->GetExplodedViewValue() + .1) )
```

<a id="sym-218802"></a>

## FFractureEditorModeToolkit::BindCommands::__anon500a06521502

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1372 · function

```
FFractureEditorModeToolkit::BindCommands::__anon500a06521502()
```

Лямбда AST · строки 1372–1372

```
1372 Захват лямбды — [this]
1372 Вызывает this->OnSetExplodedViewValue( FMath::Max(0.0, this->GetExplodedViewValue() - .1) )
```

<a id="sym-218803"></a>

## FFractureEditorModeToolkit::BindCommands::__anon500a06521602

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1379 · function

```
FFractureEditorModeToolkit::BindCommands::__anon500a06521602()
```

Лямбда AST · строки 1379–1388

```
1378 Захват лямбды — [this]
1380 Если (GetActiveTool())
1382   Вызывает this->SetActiveTool(nullptr)
1384 Иначе
1386   Вызывает GEditor->SelectNone(true, true, false)
```

<a id="sym-218804"></a>

## FFractureEditorModeToolkit::BindCommands::__anon500a06521702

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1390 · function

```
FFractureEditorModeToolkit::BindCommands::__anon500a06521702()
```

Лямбда AST · строки 1390–1393

```
1389 Захват лямбды — [this]
1392 Возвращает GEditor->PlayWorld == NULL && !GEditor->bIsSimulatingInEditor
```

<a id="sym-218805"></a>

## FFractureEditorModeToolkit::SetHideForUnselected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1435 · function

```
void FFractureEditorModeToolkit::SetHideForUnselected(UGeometryCollectionComponent * GCComp)
```

AST · строки 1435–1483

```
1437 Если (const UGeometryCollection* RestCollection = GCComp->GetRestCollection())
1439   Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollection = RestCollection->GetGeometryCollection();
1443   Если (GeometryCollection->HasAttribute("Hide", FGeometryCollection::TransformGroup))
1445     Объявляет — TManagedArray<bool>& Hide = GeometryCollection->ModifyAttribute<bool>("Hide", FGeometryCollection::TransformGroup);
1446     Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
1448     Объявляет — const TArray<int32>& SelectedBones = GCComp->GetSelectedBones();
1449     Если (SelectedBones.Num() > 0)
1451       Вызывает Hide.Fill(true)
1453       Перебор — for (int32 SelectedBone : SelectedBones)
1455         Если (!ensure(SelectedBone >= 0 && SelectedBone < Hide.Num()))
1458           Вызывает Hide.Fill(false)
1459           Выходит из ближайшего цикла или switch — break;
1461         Записывает в Hide[SelectedBone] значение false
1462         Если (Children[SelectedBone].Num() > 0)
1464           Объявляет — TArray<int32> BranchBones;
1465           Вызывает FGeometryCollectionClusteringUtility::RecursiveAddAllChildren(Children, SelectedBone, BranchBones)
1466           Перебор — for (int32 BranchBone : BranchBones)
1468             Записывает в Hide[BranchBone] значение false
1473     Иначе
1476       Вызывает Hide.Fill(false)
1479     Вызывает GCComp->RefreshEmbeddedGeometry()
```

<a id="sym-218806"></a>

## FFractureEditorModeToolkit::HandleMapChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1485 · function

```
void FFractureEditorModeToolkit::HandleMapChanged(class UWorld * NewWorld,EMapChangeType MapChangeType)
```

AST · строки 1485–1493

```
1487 Если ((MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap || MapChangeType == EMapChangeType::TearDownWorld))
1489   Вызывает ShutdownActiveTool()
1490   Объявляет — TArray<UGeometryCollectionComponent*> EmptySelection;
1491   Вызывает SetOutlinerComponents(EmptySelection)
```

<a id="sym-218807"></a>

## FFractureEditorModeToolkit::OnToolPaletteChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1495 · function

```
void FFractureEditorModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

AST · строки 1495–1501

```
1497 Если (GetActiveTool() != nullptr)
1499   Вызывает SetActiveTool(0)
```

<a id="sym-218808"></a>

## FFractureEditorModeToolkit::GetToolkitFName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1503 · function

```
FName FFractureEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "FractureEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1503–1506

```
1505 Возвращает FName("FractureEditorMode")
```

<a id="sym-218809"></a>

## FFractureEditorModeToolkit::GetBaseToolkitName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1508 · function

```
FText FFractureEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "FractureEditorModeToolkit", "DisplayName", "FractureEditorMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1511

```
1510 Возвращает NSLOCTEXT("FractureEditorModeToolkit", "DisplayName", "FractureEditorMode Tool")
```

<a id="sym-218810"></a>

## FFractureEditorModeToolkit::GetEditorMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1513 · function

```
class:FEdMode * FFractureEditorModeToolkit::GetEditorMode() const
```

AST · строки 1513–1516

```
1515 Возвращает GLevelEditorModeTools().GetActiveMode(UFractureEditorMode::EM_FractureEditorModeId)
```

<a id="sym-218811"></a>

## FFractureEditorModeToolkit::AddReferencedObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1518 · function

```
void FFractureEditorModeToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ActiveTool. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1521

```
1520 Вызывает Collector.AddReferencedObject(ActiveTool)
```

<a id="sym-218812"></a>

## FFractureEditorModeToolkit::GetExplodedViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1523 · function

```
float FFractureEditorModeToolkit::GetExplodedViewValue() const
```

AST · строки 1523–1527

```
1525 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1526 Возвращает FractureSettings->ExplodeAmount
```

<a id="sym-218813"></a>

## FFractureEditorModeToolkit::GetLevelViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1529 · function

```
int32 FFractureEditorModeToolkit::GetLevelViewValue() const
```

AST · строки 1529–1533

```
1531 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1532 Возвращает FractureSettings->FractureLevel
```

<a id="sym-218814"></a>

## FFractureEditorModeToolkit::GetHideUnselectedValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1535 · function

```
bool FFractureEditorModeToolkit::GetHideUnselectedValue() const
```

AST · строки 1535–1539

```
1537 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1538 Возвращает FractureSettings->bHideUnselected
```

<a id="sym-218815"></a>

## FFractureEditorModeToolkit::OnSetExplodedViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1541 · function

```
void FFractureEditorModeToolkit::OnSetExplodedViewValue(float NewValue)
```

AST · строки 1541–1551

```
1543 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetExplodedViewValue", "Adjust Exploded View"));
1545 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1546 Если ( FMath::Abs<float>( FractureSettings->ExplodeAmount - NewValue ) >= .01f)
1548   Записывает в FractureSettings->ExplodeAmount значение NewValue
1549   Вызывает OnExplodedViewValueChanged()
```

<a id="sym-218816"></a>

## FFractureEditorModeToolkit::OnExplodedViewValueChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1553 · function

```
void FFractureEditorModeToolkit::OnExplodedViewValueChanged()
```

AST · строки 1553–1578

```
1555 Объявляет — USelection* SelectionSet = GEditor->GetSelectedActors();
1557 Объявляет — TArray<AActor*> SelectedActors;
1558 Вызывает SelectedActors.Reserve(SelectionSet->Num())
1559 Вызывает SelectionSet->GetSelectedObjects(SelectedActors)
1561 Перебор — for (AActor* Actor : SelectedActors)
1563   Объявляет — TInlineComponentArray<UPrimitiveComponent*> Components;
1564   Вызывает Actor->GetComponents(Components)
1565   Перебор — for (UPrimitiveComponent* PrimitiveComponent : Components)
1567     Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(PrimitiveComponent))
1570       Вызывает UpdateExplodedVectors(GeometryCollectionComponent)
1572       Вызывает GeometryCollectionComponent->MarkRenderStateDirty()
1577 Вызывает GCurrentLevelEditingViewportClient->Invalidate()
```

<a id="sym-218817"></a>

## FFractureEditorModeToolkit::GetLevelCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1581 · function

```
int32 FFractureEditorModeToolkit::GetLevelCount()
```

AST · строки 1581–1615

```
1583 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
1584 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
1586 Объявляет — int32 ReturnLevel = -1;
1587 Перебор — for (UGeometryCollectionComponent* Comp : GeomCompSelection)
1589   Объявляет — FGeometryCollectionEdit GCEdit = Comp->EditRestCollection(GeometryCollection::EEditUpdate::None);
1590   Если (UGeometryCollection* GCObject = GCEdit.GetRestCollection())
1592     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GCObject->GetGeometryCollection();
1593     Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
1595       Объявляет — bool HasLevelAttribute = GeometryCollection->HasAttribute("Level", FTransformCollection::TransformGroup);
1596       Если (HasLevelAttribute)
1598         Объявляет — const TManagedArray<int32>& Levels = GeometryCollection->GetAttribute<int32>("Level", FTransformCollection::TransformGroup);
1600         Если (Levels.Num() > 0)
1602           Перебор — for (int32 Level : Levels)
1604             Если (Level > ReturnLevel)
1606               Записывает в ReturnLevel значение Level
1614 Возвращает ReturnLevel + 1
```

<a id="sym-218818"></a>

## FFractureEditorModeToolkit::OnSetLevelViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1618 · function

```
void FFractureEditorModeToolkit::OnSetLevelViewValue(int32 NewValue)
```

AST · строки 1618–1625

```
1620 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetLevelViewValue", "Adjust View Level"));
1622 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1623 Записывает в FractureSettings->FractureLevel значение NewValue
1624 Вызывает OnLevelViewValueChanged()
```

<a id="sym-218819"></a>

## FFractureEditorModeToolkit::OnLevelViewValueChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1627 · function

```
void FFractureEditorModeToolkit::OnLevelViewValueChanged()
```

AST · строки 1627–1658

```
1629 Объявляет — int32 FractureLevel = GetLevelViewValue();
1631 Объявляет — USelection* SelectionSet = GEditor->GetSelectedActors();
1633 Объявляет — TArray<AActor*> SelectedActors;
1634 Вызывает SelectedActors.Reserve(SelectionSet->Num())
1635 Вызывает SelectionSet->GetSelectedObjects(SelectedActors)
1637 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
1638 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
1640 Перебор — for (UGeometryCollectionComponent* Comp : GeomCompSelection)
1642   Объявляет — FScopedColorEdit EditBoneColor = Comp->EditBoneSelection();
1643   Если (EditBoneColor.GetViewLevel() != FractureLevel)
1645     Вызывает EditBoneColor.SetLevelViewMode(FractureLevel)
1648     Вызывает EditBoneColor.Sanitize()
1649     Вызывает EditBoneColor.FilterSelectionToLevel()
1650     Вызывает UpdateExplodedVectors(Comp)
1651     Вызывает Comp->MarkRenderStateDirty()
1652     Вызывает Comp->MarkRenderDynamicDataDirty()
1655 Вызывает SetOutlinerComponents(GeomCompSelection.Array())
1657 Вызывает GCurrentLevelEditingViewportClient->Invalidate()
```

<a id="sym-218820"></a>

## FFractureEditorModeToolkit::UpdateHideForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1660 · function

```
void FFractureEditorModeToolkit::UpdateHideForComponent(UGeometryCollectionComponent * Comp)
```

AST · строки 1660–1685

```
1662 Если (const UGeometryCollection* RestCollection = Comp->GetRestCollection())
1664   Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollection = RestCollection->GetGeometryCollection();
1666   Если (GetHideUnselectedValue())
1669     Если (!GeometryCollection->HasAttribute("Hide", FGeometryCollection::TransformGroup))
1671       Вызывает GeometryCollection->AddAttribute<bool>("Hide", FGeometryCollection::TransformGroup)
1673     Вызывает SetHideForUnselected(Comp)
1675   Иначе
1678     Если (GeometryCollection->HasAttribute("Hide", FGeometryCollection::TransformGroup))
1680       Вызывает GeometryCollection->RemoveAttribute("Hide", FGeometryCollection::TransformGroup)
1682     Вызывает Comp->RefreshEmbeddedGeometry()
```

<a id="sym-218821"></a>

## FFractureEditorModeToolkit::OnHideUnselectedChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1687 · function

```
void FFractureEditorModeToolkit::OnHideUnselectedChanged()
```

AST · строки 1687–1703

```
1689 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
1690 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
1692 Перебор — for (UGeometryCollectionComponent* Comp : GeomCompSelection)
1694   Если (const UGeometryCollection* RestCollection = Comp->GetRestCollection())
1696     Вызывает UpdateHideForComponent(Comp)
1699     Вызывает Comp->MarkRenderDynamicDataDirty()
1700     Вызывает Comp->MarkRenderStateDirty()
```

<a id="sym-218822"></a>

## FFractureEditorModeToolkit::ToggleShowBoneColors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1705 · function

```
void FFractureEditorModeToolkit::ToggleShowBoneColors()
```

AST · строки 1705–1715

```
1707 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
1708 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
1710 Перебор — for (UGeometryCollectionComponent* Comp : GeomCompSelection)
1712   Объявляет — FScopedColorEdit EditBoneColor(Comp, true /*bForceUpdate*/);
1713   Вызывает EditBoneColor.SetShowBoneColors(!EditBoneColor.GetShowBoneColors())
```

<a id="sym-218823"></a>

## FFractureEditorModeToolkit::ViewUpOneLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1717 · function

```
void FFractureEditorModeToolkit::ViewUpOneLevel()
```

AST · строки 1717–1722

```
1719 Объявляет — int32 CountMax = GetLevelCount() + 1;
1720 Объявляет — int32 NewLevel = ((GetLevelViewValue() + CountMax) % CountMax) - 1;
1721 Вызывает OnSetLevelViewValue(NewLevel)
```

<a id="sym-218824"></a>

## FFractureEditorModeToolkit::ViewDownOneLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1724 · function

```
void FFractureEditorModeToolkit::ViewDownOneLevel()
```

AST · строки 1724–1729

```
1726 Объявляет — int32 CountMax = GetLevelCount() + 1;
1727 Объявляет — int32 NewLevel = ((GetLevelViewValue() + CountMax + 2 ) % CountMax) - 1;
1728 Вызывает OnSetLevelViewValue(NewLevel)
```

<a id="sym-218825"></a>

## FFractureEditorModeToolkit::GetLevelViewMenuContent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1731 · function

```
TSharedRef<SWidget> FFractureEditorModeToolkit::GetLevelViewMenuContent(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 1731–1765

```
1733 Объявляет — int32 FractureLevel = GetLevelViewValue();
1735 Объявляет — FMenuBuilder MenuBuilder(true, GetToolkitCommands());
1737 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LevelMenuAll", "All Levels"), LOCTEXT("LevelMenuAllTooltip", "View All Leaf Bones in this Geometry Collection"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=] { PropertyHandle->SetValue(-1); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([=] {return FractureLevel == -1 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;}) ) )
1748 Вызывает MenuBuilder.AddMenuSeparator()
1750 Цикл — for (int32 i = 0; i < GetLevelCount(); i++)
1752   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("LevelMenuN", "Level {0}"), FText::AsNumber(i)), FText::Format(LOCTEXT("LevelMenuNTooltip", "View Level {0} in this Geometry Collection"), FText::AsNumber(i)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=] { PropertyHandle->SetValue(i); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([=] {return FractureLevel == i ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;}) ) )
1764 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-218826"></a>

## FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521802

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1742 · function

```
FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521802
```

Лямбда AST · строки 1742–1742

```
1742 Захват лямбды — [=]
1742 Вызывает PropertyHandle->SetValue(-1)
```

<a id="sym-218827"></a>

## FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521902

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1744 · function

```
FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521902
```

Лямбда AST · строки 1744–1744

```
1744 Захват лямбды — [=]
1744 Возвращает FractureLevel == -1 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-218828"></a>

## FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521a02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1757 · function

```
FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521a02
```

Лямбда AST · строки 1757–1757

```
1757 Захват лямбды — [=]
1757 Вызывает PropertyHandle->SetValue(i)
```

<a id="sym-218829"></a>

## FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521b02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1759 · function

```
FFractureEditorModeToolkit::GetLevelViewMenuContent::__anon500a06521b02
```

Лямбда AST · строки 1759–1759

```
1759 Захват лямбды — [=]
1759 Возвращает FractureLevel == i ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-218830"></a>

## FFractureEditorModeToolkit::GetViewMenuContent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1767 · function

```
TSharedRef<SWidget> FFractureEditorModeToolkit::GetViewMenuContent()
```

AST · строки 1767–1775

```
1769 Объявляет — const FFractureEditorCommands& Commands = FFractureEditorCommands::Get();
1771 Объявляет — FMenuBuilder MenuBuilder(false, GetToolkitCommands());
1772 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleShowBoneColors)
1774 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-218831"></a>

## FFractureEditorModeToolkit::ExecuteAction

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1777 · function

```
void FFractureEditorModeToolkit::ExecuteAction(UFractureActionTool * InActionTool)
```

AST · строки 1777–1785

```
1779 Если (InActionTool)
1781   Вызывает InActionTool->Execute(StaticCastSharedRef<FFractureEditorModeToolkit>(AsShared()))
1783   Вызывает InvalidateHitProxies()
```

<a id="sym-218832"></a>

## FFractureEditorModeToolkit::InvalidateHitProxies

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1787 · function

```
void FFractureEditorModeToolkit::InvalidateHitProxies()
```

AST · строки 1787–1796

```
1789 Если (GIsEditor)
1791   Перебор — for (FEditorViewportClient* Viewport : GEditor->GetLevelViewportClients())
1793     Вызывает Viewport->Invalidate()
```

<a id="sym-218833"></a>

## FFractureEditorModeToolkit::CanExecuteAction

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1798 · function

```
bool FFractureEditorModeToolkit::CanExecuteAction(UFractureActionTool * InActionTool) const
```

AST · строки 1798–1814

```
1801 Если (GEditor->PlayWorld || GIsPlayInEditorWorld)
1803   Возвращает false
1806 Если (InActionTool)
1808   Возвращает InActionTool->CanExecute()
1810 Иначе
1812   Возвращает false
```

<a id="sym-218834"></a>

## FFractureEditorModeToolkit::ShutdownActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1816 · function

```
void FFractureEditorModeToolkit::ShutdownActiveTool()
```

AST · строки 1816–1825

```
1818 Если (ActiveTool)
1820   Вызывает ActiveTool->Shutdown()
1821   Вызывает ActiveTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
1823   Записывает в ActiveTool значение nullptr
```

<a id="sym-218835"></a>

## FFractureEditorModeToolkit::CanSetModalTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1827 · function

```
bool FFractureEditorModeToolkit::CanSetModalTool(UFractureModalTool * InActiveTool) const
```

AST · строки 1827–1836

```
1830 Если (GEditor->PlayWorld || GIsPlayInEditorWorld)
1832   Возвращает false
1835 Возвращает true
```

<a id="sym-218836"></a>

## FFractureEditorModeToolkit::SetActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1838 · function

```
void FFractureEditorModeToolkit::SetActiveTool(UFractureModalTool * InActiveTool)
```

AST · строки 1838–1858

```
1840 Вызывает ShutdownActiveTool()
1842 Записывает в ActiveTool значение InActiveTool
1844 Объявляет — TArray<UObject*> ToolSettings;
1845 Если (ActiveTool != nullptr)
1847   Вызывает ActiveTool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FFractureEditorModeToolkit::InvalidateCachedDetailPanelState)
1849   Вызывает ActiveTool->Setup(StaticCastSharedRef<FFractureEditorModeToolkit>(AsShared()))
1851   Вызывает ToolSettings.Append(ActiveTool->GetSettingsObjects())
1853   Вызывает ActiveTool->SelectedBonesChanged()
1854   Вызывает ActiveTool->FractureContextChanged()
1857 Вызывает DetailsView->SetObjects(ToolSettings)
```

<a id="sym-218837"></a>

## FFractureEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1860 · function

```
void FFractureEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

Передаёт управление DetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1860–1863

```
1862 Вызывает DetailsView->InvalidateCachedState()
```

<a id="sym-218838"></a>

## FFractureEditorModeToolkit::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1865 · function

```
void FFractureEditorModeToolkit::Shutdown()
```

AST · строки 1865–1870

```
1867 Вызывает ShutdownActiveTool()
1869 Вызывает FEditorDelegates::BeginPIE.Remove(BeginPIEDelegateHandle)
```

<a id="sym-218839"></a>

## FFractureEditorModeToolkit::GetActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1873 · function

```
UFractureModalTool * FFractureEditorModeToolkit::GetActiveTool() const
```

AST · строки 1873–1876

```
1875 Возвращает ActiveTool
```

<a id="sym-218840"></a>

## FFractureEditorModeToolkit::IsActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1878 · function

```
bool FFractureEditorModeToolkit::IsActiveTool(UFractureModalTool * InActiveTool)
```

Возвращает результат bool с аргументами ActiveTool == InActiveTool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1878–1881

```
1880 Возвращает bool(ActiveTool == InActiveTool)
```

<a id="sym-218841"></a>

## FFractureEditorModeToolkit::GetActiveToolDisplayName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1883 · function

```
FText FFractureEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 1883–1890

```
1885 Если (ActiveTool != nullptr)
1887   Возвращает ActiveTool->GetDisplayText()
1889 Возвращает LOCTEXT("FractureNoTool", "Fracture Editor")
```

<a id="sym-218842"></a>

## FFractureEditorModeToolkit::GetActiveToolMessage

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1892 · function

```
FText FFractureEditorModeToolkit::GetActiveToolMessage() const
```

AST · строки 1892–1899

```
1894 Если (ActiveTool != nullptr)
1896   Возвращает ActiveTool->GetTooltipText()
1898 Возвращает LOCTEXT("FractureNoToolMessage", "Select geometry and use “New+” to create a new Geometry Collection to begin fracturing.  Choose one of the fracture tools to break apart the selected Geometry Collection.")
```

<a id="sym-218843"></a>

## UE::PrivateOutlinerCacheHelper::AddGeometryStatsForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1903 · function

```
void UE::PrivateOutlinerCacheHelper::AddGeometryStatsForComponent(const UGeometryCollectionComponent * Component,int64 & BoneCount,int64 & VertexCount,int64 & HullCount)
```

AST · строки 1903–1917

```
1905 Если (Component)
1907   Если (const UGeometryCollection* GeometryObject = Component->GetRestCollection())
1909     Если (const FGeometryCollection* Collection = GeometryObject->GetGeometryCollection().Get())
1911       Обновляет BoneCount операцией += с Collection->Transform.Num()
1912       Обновляет VertexCount операцией += с Collection->Vertex.Num()
1913       Обновляет HullCount операцией += с Collection->NumElements(FGeometryCollection::ConvexGroup)
```

<a id="sym-218844"></a>

## UE::PrivateOutlinerCacheHelper::ComputeGeometryStats

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1919 · function

```
void UE::PrivateOutlinerCacheHelper::ComputeGeometryStats(const TArray<UGeometryCollectionComponent * > & InNewComponents,int64 & BoneCount,int64 & VertexCount,int64 & HullCount)
```

AST · строки 1919–1926

```
1921 Записывает в BoneCount значение VertexCount = HullCount = 0
1922 Перебор — for (const UGeometryCollectionComponent* Component : InNewComponents)
1924   Вызывает AddGeometryStatsForComponent(Component, BoneCount, VertexCount, HullCount)
```

<a id="sym-218845"></a>

## UE::PrivateOutlinerCacheHelper::ComputeGeometryStats

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1928 · function

```
void UE::PrivateOutlinerCacheHelper::ComputeGeometryStats(const TArray<TWeakObjectPtr<UGeometryCollectionComponent>> & InNewComponents,int64 & BoneCount,int64 & VertexCount,int64 & HullCount)
```

AST · строки 1928–1935

```
1930 Записывает в BoneCount значение VertexCount = HullCount = 0
1931 Перебор — for (const TWeakObjectPtr<UGeometryCollectionComponent> Component : InNewComponents)
1933   Вызывает AddGeometryStatsForComponent(Component.Get(), BoneCount, VertexCount, HullCount)
```

<a id="sym-218846"></a>

## FFractureEditorModeToolkit::IsCachedOutlinerGeometryStale

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1938 · function

```
bool FFractureEditorModeToolkit::IsCachedOutlinerGeometryStale(const TArray<TWeakObjectPtr<UGeometryCollectionComponent>> & SelectedComponents) const
```

AST · строки 1938–1944

```
1941 Объявляет — int64 NewBoneCount, NewVertexCount, NewHullCount;
1942 Вызывает UE::PrivateOutlinerCacheHelper::ComputeGeometryStats(SelectedComponents, NewBoneCount, NewVertexCount, NewHullCount)
1943 Возвращает NewBoneCount != OutlinerCachedBoneCount || NewVertexCount != OutlinerCachedVertexCount || NewHullCount != OutlinerCachedHullCount
```

<a id="sym-218847"></a>

## FFractureEditorModeToolkit::SetOutlinerComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 1946 · function

```
void FFractureEditorModeToolkit::SetOutlinerComponents(const TArray<UGeometryCollectionComponent * > & InNewComponents)
```

AST · строки 1946–2011

```
1949 Вызывает UE::PrivateOutlinerCacheHelper::ComputeGeometryStats(InNewComponents, OutlinerCachedBoneCount, OutlinerCachedVertexCount, OutlinerCachedHullCount)
1951 Объявляет — TArray<UGeometryCollectionComponent*> ComponentsToEdit;
1952 Вызывает ComponentsToEdit.Reserve(InNewComponents.Num())
1953 Перебор — for (UGeometryCollectionComponent* Component : InNewComponents)
1955   Если (!Component)
1957     Переходит к следующей итерации — continue;
1959   Объявляет — FGeometryCollectionEdit RestCollection = Component->EditRestCollection(GeometryCollection::EEditUpdate::None);
1960   Объявляет — UGeometryCollection* FracturedGeometryCollection = RestCollection.GetRestCollection();
1962   Если (IsValid(FracturedGeometryCollection))
1964     Если (TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = FracturedGeometryCollection->GetGeometryCollection())
1966       Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(GeometryCollectionPtr.Get(), -1)
1967       Вызывает UpdateExplodedVectors(Component)
1968       Вызывает UpdateHideForComponent(Component)
1970       Вызывает UpdateGeometryComponentAttributes(Component)
1971       Вызывает ComponentsToEdit.Add(Component)
1973       Вызывает Component->MarkRenderStateDirty()
1978 Если (OutlinerView)
1980   Вызывает OutlinerView->SetComponents(ComponentsToEdit)
1983 Если (HistogramView)
1985   Вызывает HistogramView->SetComponents(ComponentsToEdit, GetLevelViewValue())
1988 Если (StatisticsView)
1990   Объявляет — FGeometryCollectionStatistics Stats;
1991   Вызывает GetStatisticsSummary(Stats)
1992   Вызывает StatisticsView->SetStatistics(Stats)
1996 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1997 Записывает в FractureSettings->RestCollection значение nullptr
1998 Если (InNewComponents.Num() > 0)
2000   Объявляет — UGeometryCollectionComponent* Component = InNewComponents[0];
2001   Записывает в FractureSettings->RestCollection значение Component->GetRestCollection()
2004 Вызывает RefreshVariableOverrideDetailView(FractureSettings->RestCollection.Get())
2006 Если (ActiveTool != nullptr)
2008   Вызывает ActiveTool->SelectedBonesChanged()
2009   Вызывает ActiveTool->FractureContextChanged()
```

<a id="sym-218848"></a>

## FFractureEditorModeToolkit::SetBoneSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2013 · function

```
void FFractureEditorModeToolkit::SetBoneSelection(UGeometryCollectionComponent * InRootComponent,const TArray<int32> & InSelectedBones,bool bClearCurrentSelection,int32 FocusBoneIdx)
```

AST · строки 2013–2025

```
2015 Вызывает OutlinerView->SetBoneSelection(InRootComponent, InSelectedBones, bClearCurrentSelection, FocusBoneIdx)
2016 Вызывает HistogramView->SetBoneSelection(InRootComponent, InSelectedBones, bClearCurrentSelection, FocusBoneIdx)
2018 Вызывает UpdateHideForComponent(InRootComponent)
2020 Если (ActiveTool != nullptr)
2022   Вызывает ActiveTool->SelectedBonesChanged()
2023   Вызывает ActiveTool->FractureContextChanged()
```

<a id="sym-218849"></a>

## FFractureEditorModeToolkit::OnModalClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2027 · function

```
FReply FFractureEditorModeToolkit::OnModalClicked()
```

AST · строки 2027–2044

```
2029 Если (ActiveTool)
2031   Объявляет — const double CacheStartTime = FPlatformTime::Seconds();
2033   Объявляет — FScopedTransaction Transaction(LOCTEXT("FractureMesh", "Fracture Mesh"));
2035   Вызывает ActiveTool->Execute(StaticCastSharedRef<FFractureEditorModeToolkit>(AsShared()))
2037   Объявляет — float ProcessingTime = static_cast<float>(FPlatformTime::Seconds() - CacheStartTime);
2039   Вызывает GCurrentLevelEditingViewportClient->Invalidate()
2043 Возвращает FReply::Handled()
```

<a id="sym-218850"></a>

## FFractureEditorModeToolkit::CanExecuteModal

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2046 · function

```
bool FFractureEditorModeToolkit::CanExecuteModal() const
```

AST · строки 2046–2064

```
2048 Если (GEditor->PlayWorld || GIsPlayInEditorWorld)
2050   Возвращает false
2053 Если (!IsSelectedActorsInEditorWorld())
2055   Возвращает false
2058 Если (ActiveTool != nullptr)
2060   Возвращает ActiveTool->CanExecute()
2063 Возвращает false
```

<a id="sym-218851"></a>

## FFractureEditorModeToolkit::GetSelectedGeometryCollectionComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2066 · function

```
void FFractureEditorModeToolkit::GetSelectedGeometryCollectionComponents(TSet<UGeometryCollectionComponent * > & GeomCompSelection)
```

AST · строки 2066–2081

```
2068 Объявляет — USelection* SelectionSet = GEditor->GetSelectedActors();
2069 Объявляет — TArray<AActor*> SelectedActors;
2070 Вызывает SelectedActors.Reserve(SelectionSet->Num())
2071 Вызывает SelectionSet->GetSelectedObjects(SelectedActors)
2073 Вызывает GeomCompSelection.Empty(SelectionSet->Num())
2075 Перебор — for (AActor* Actor : SelectedActors)
2077   Объявляет — TInlineComponentArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
2078   Вызывает Actor->GetComponents(GeometryCollectionComponents)
2079   Вызывает GeomCompSelection.Append(GeometryCollectionComponents)
```

<a id="sym-218852"></a>

## FFractureEditorModeToolkit::AddAdditionalAttributesIfRequired

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2083 · function

```
void FFractureEditorModeToolkit::AddAdditionalAttributesIfRequired(UGeometryCollection * GeometryCollectionObject)
```

AST · строки 2083–2093

```
2085 Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollectionObject->GetGeometryCollection();
2086 Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
2088   Если (!GeometryCollection->HasAttribute("Level", FGeometryCollection::TransformGroup))
2090     Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(GeometryCollection, -1)
```

<a id="sym-218853"></a>

## FFractureEditorModeToolkit::IsGeometryCollectionSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2095 · function

```
bool FFractureEditorModeToolkit::IsGeometryCollectionSelected()
```

AST · строки 2095–2111

```
2097 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
2098 Объявляет — TArray<ULevel*> UniqueLevels;
2099 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
2101   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
2102   Если (Actor)
2104     Если (Actor->FindComponentByClass<UGeometryCollectionComponent>())
2106       Возвращает true
2110 Возвращает false
```

<a id="sym-218854"></a>

## FFractureEditorModeToolkit::IsSelectedActorsInEditorWorld

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2113 · function

```
bool FFractureEditorModeToolkit::IsSelectedActorsInEditorWorld()
```

AST · строки 2113–2129

```
2115 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
2116 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
2118   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
2119   Если (Actor)
2121     Вызывает check(Actor->GetWorld())
2122     Если (Actor->GetWorld()->WorldType != EWorldType::Editor)
2124       Возвращает false
2128 Возвращает true
```

<a id="sym-218855"></a>

## FFractureEditorModeToolkit::UpdateGeometryComponentAttributes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2132 · function

```
void FFractureEditorModeToolkit::UpdateGeometryComponentAttributes(UGeometryCollectionComponent * Component)
```

AST · строки 2132–2152

```
2134 Если (Component)
2136   Объявляет — const UGeometryCollection* RestCollection = Component->GetRestCollection();
2137   Если (RestCollection && IsValidChecked(RestCollection))
2139     Объявляет — FGeometryCollectionPtr GeometryCollection = RestCollection->GetGeometryCollection();
2140     Если (!GeometryCollection->HasAttribute("Volume", FTransformCollection::TransformGroup))
2143       Вызывает UE_LOGF(LogFractureTool, Warning, "Added Volume attribute to GeometryCollection.")
2148     Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(GeometryCollection.Get())
```

<a id="sym-218856"></a>

## GetValidGeoCenter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2155 · function

```
bool GetValidGeoCenter(FGeometryCollection * Collection,const TManagedArray<int32> & TransformToGeometryIndex,const TArray<FTransform> & Transforms,const TManagedArray<TSet<int32>> & Children,const TManagedArray<FBox> & BoundingBox,int32 TransformIndex,FVector & OutGeoCenter)
```

AST · строки 2155–2206

```
2157 Если (Collection->IsRigid(TransformIndex))
2159   Записывает в OutGeoCenter значение Transforms[TransformIndex].TransformPosition(BoundingBox[TransformToGeometryIndex[TransformIndex]].GetCenter())
2161   Возвращает true
2163 Иначе
2163   Если (Collection->SimulationType[TransformIndex] == FGeometryCollection::ESimulationTypes::FST_None)
2165     Объявляет — int32 Parent = Collection->Parent[TransformIndex];
2166     Объявляет — int32 ParentGeo = Parent != INDEX_NONE ? TransformToGeometryIndex[Parent] : INDEX_NONE;
2167     Если (ensureMsgf(ParentGeo != INDEX_NONE, TEXT("Embedded geometry should always have a rigid geometry parent!  Geometry collection may be malformed.")))
2169       Записывает в OutGeoCenter значение Transforms[Collection->Parent[TransformIndex]].TransformPosition(BoundingBox[ParentGeo].GetCenter())
2171     Иначе
2173       Возвращает false
2176     Возвращает true
2178   Иначе
2180     Объявляет — FVector AverageCenter;
2181     Объявляет — int32 ValidVectors = 0;
2182     Перебор — for(int32 ChildIndex : Children[TransformIndex])
2185       Если (GetValidGeoCenter(Collection, TransformToGeometryIndex, Transforms, Children, BoundingBox, ChildIndex, OutGeoCenter))
2187         Если (ValidVectors == 0)
2189           Записывает в AverageCenter значение OutGeoCenter
2191         Иначе
2193           Обновляет AverageCenter операцией += с OutGeoCenter
2195         Операция — ++ValidVectors
2199     Если (ValidVectors > 0)
2201       Записывает в OutGeoCenter значение AverageCenter / ValidVectors
2202       Возвращает true
2205 Возвращает false
```

<a id="sym-218857"></a>

## FFractureEditorModeToolkit::UpdateExplodedVectors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2208 · function

```
void FFractureEditorModeToolkit::UpdateExplodedVectors(UGeometryCollectionComponent * GeometryCollectionComponent) const
```

AST · строки 2208–2320

```
2210 Ветка препроцессора — #if WITH_EDITOR
2212   Если (GEditor->bIsSimulatingInEditor || GEditor->GetPIEWorldContext() != nullptr)
2214     Завершает вызов без значения
2218 Если (GeometryCollectionComponent == nullptr || GeometryCollectionComponent->GetRestCollection() == nullptr)
2220   Завершает вызов без значения
2223 Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollectionComponent->GetRestCollection()->GetGeometryCollection();
2224 Объявляет — const FGeometryCollection* OutGeometryCollectionConst = GeometryCollectionPtr.Get();
2226 Объявляет — float ExplodeAmount = GetExplodedViewValue();
2228 Если (FMath::IsNearlyEqual(ExplodeAmount, 0.0f))
2230   Если (OutGeometryCollectionConst->HasAttribute("ExplodedVector", FGeometryCollection::TransformGroup))
2233     Объявляет — FGeometryCollectionEdit RestCollection = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::Dynamic);
2234     Объявляет — FGeometryCollection* OutGeometryCollection = GeometryCollectionPtr.Get();
2235     Вызывает OutGeometryCollection->RemoveAttribute("ExplodedVector", FGeometryCollection::TransformGroup)
2238 Иначе
2241   Объявляет — FGeometryCollectionEdit RestCollection = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::Dynamic);
2242   Объявляет — UGeometryCollection* GeometryCollection = RestCollection.GetRestCollection();
2243   Объявляет — FGeometryCollection* OutGeometryCollection = GeometryCollectionPtr.Get();
2245   Если (!OutGeometryCollection->HasAttribute("ExplodedVector", FGeometryCollection::TransformGroup))
2247     Вызывает OutGeometryCollection->AddAttribute<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup, FManagedArrayCollection::FConstructionParameters(FName(), false))
2250   Вызывает check(OutGeometryCollection->HasAttribute("ExplodedVector", FGeometryCollection::TransformGroup))
2252   Объявляет — TManagedArray<FVector3f>& ExplodedVectors = OutGeometryCollection->ModifyAttribute<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup);
2253   Объявляет — const TManagedArray<FTransform3f>& Transform = OutGeometryCollection->GetAttribute<FTransform3f>("Transform", FGeometryCollection::TransformGroup);
2254   Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = OutGeometryCollection->GetAttribute<int32>("TransformToGeometryIndex", FGeometryCollection::TransformGroup);
2255   Объявляет — const TManagedArray<FBox>& BoundingBox = OutGeometryCollection->GetAttribute<FBox>("BoundingBox", FGeometryCollection::GeometryGroup);
2258   Вызывает AddAdditionalAttributesIfRequired(GeometryCollection)
2260   Объявляет — const TManagedArray<int32>& Levels = OutGeometryCollection->GetAttribute<int32>("Level", FTransformCollection::TransformGroup);
2261   Объявляет — const TManagedArray<int32>& Parent = OutGeometryCollection->GetAttribute<int32>("Parent", FTransformCollection::TransformGroup);
2262   Объявляет — const TManagedArray<TSet<int32>>& Children = OutGeometryCollection->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
2264   Объявляет — int32 ViewFractureLevel = GetLevelViewValue();
2266   Объявляет — int32 MaxFractureLevel = ViewFractureLevel;
2267   Цикл — for (int32 Idx = 0, ni = GeometryCollection->NumElements(FGeometryCollection::TransformGroup); Idx < ni; ++Idx)
2269     Если (Levels[Idx] > MaxFractureLevel)
2270       Записывает в MaxFractureLevel значение Levels[Idx]
2273   Объявляет — TArray<FTransform> Transforms;
2274   Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, OutGeometryCollection->Parent, Transforms)
2276   Объявляет — TArray<FVector> TransformedCenters;
2277   Вызывает TransformedCenters.SetNumUninitialized(Transforms.Num())
2279   Объявляет — int32 TransformsCount = 0;
2281   Объявляет — FVector Center(ForceInitToZero);
2282   Цикл — for (int32 Idx = 0, ni = GeometryCollection->NumElements(FGeometryCollection::TransformGroup); Idx < ni; ++Idx)
2284     Записывает в ExplodedVectors[Idx] значение FVector3f::ZeroVector
2285     Объявляет — FVector GeoCenter;
2286     Если (GetValidGeoCenter(GeometryCollection->GetGeometryCollection().Get(), TransformToGeometryIndex, Transforms, Children, BoundingBox, Idx, GeoCenter))
2288       Записывает в TransformedCenters[Idx] значение GeoCenter
2289       Если ((ViewFractureLevel < 0) || Levels[Idx] == ViewFractureLevel)
2291         Обновляет Center операцией += с TransformedCenters[Idx]
2292         Операция — ++TransformsCount
2297   Обновляет Center операцией /= с TransformsCount
2299   Цикл — for (int Level = 1; Level <= MaxFractureLevel; Level++)
2301     Цикл — for (int32 Idx = 0, ni = GeometryCollection->NumElements(FGeometryCollection::TransformGroup); Idx < ni; ++Idx)
2303       Если ((ViewFractureLevel < 0) || Levels[Idx] == ViewFractureLevel)
2305         Записывает в ExplodedVectors[Idx] значение (FVector3f)(TransformedCenters[Idx] - Center) * ExplodeAmount
2307       Иначе
2309         Если (Parent[Idx] > -1)
2311           Записывает в ExplodedVectors[Idx] значение ExplodedVectors[Parent[Idx]]
2318 Вызывает GeometryCollectionComponent->RefreshEmbeddedGeometry()
2319 Вызывает GeometryCollectionComponent->UpdateCachedBounds()
```

<a id="sym-218858"></a>

## FFractureEditorModeToolkit::RegenerateOutliner

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2322 · function

```
void FFractureEditorModeToolkit::RegenerateOutliner()
```

Передаёт управление OutlinerView->UpdateGeometryCollection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2322–2325

```
2324 Вызывает OutlinerView->UpdateGeometryCollection()
```

<a id="sym-218859"></a>

## FFractureEditorModeToolkit::RegenerateHistogram

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2327 · function

```
void FFractureEditorModeToolkit::RegenerateHistogram()
```

AST · строки 2327–2330

```
2329 Вызывает HistogramView->RegenerateNodes(GetLevelViewValue())
```

<a id="sym-218860"></a>

## FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2332 · function

```
void FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged(UGeometryCollectionComponent * RootComponent,TArray<int32> & SelectedBones)
```

AST · строки 2332–2368

```
2334 Объявляет — const UGeometryCollection* RestCollection = RootComponent->GetRestCollection();
2335 Если (RestCollection && IsValidChecked(RestCollection))
2337   Объявляет — int32 NumValidBones = Algo::RemoveIf(SelectedBones, [&RestCollection](const int32& Bone) { return Bone < 0 || Bone >= RestCollection->GetGeometryCollection()->NumElements(FGeometryCollection::TransformGroup); });
2341   Если (!ensure(NumValidBones == SelectedBones.Num()))
2343     Вызывает SelectedBones.SetNum(NumValidBones)
2345   Если (SelectedBones.Num())
2348     Вызывает FFractureSelectionTools::ToggleSelectedBones(RootComponent, SelectedBones, true, false, false /*bSnapToLevel*/)
2349     Вызывает OutlinerView->SetBoneSelection(RootComponent, SelectedBones, true)
2350     Вызывает HistogramView->SetBoneSelection(RootComponent, SelectedBones, true)
2352   Иначе
2354     Вызывает FFractureSelectionTools::ClearSelectedBones(RootComponent)
2357   Если (ActiveTool != nullptr)
2359     Вызывает ActiveTool->SelectedBonesChanged()
2360     Вызывает ActiveTool->FractureContextChanged()
2363   Вызывает UpdateHideForComponent(RootComponent)
2365   Вызывает RootComponent->MarkRenderStateDirty()
2366   Вызывает RootComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-218861"></a>

## FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged::__anon500a06521c02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2338 · function

```
FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged::__anon500a06521c02(const int32& Bone)
```

Лямбда AST · строки 2338–2340

```
2337 Захват лямбды — [&RestCollection]
2339 Возвращает Bone < 0 || Bone >= RestCollection->GetGeometryCollection()->NumElements(FGeometryCollection::TransformGroup)
```

<a id="sym-218862"></a>

## FFractureEditorModeToolkit::OnHistogramBoneSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2370 · function

```
void FFractureEditorModeToolkit::OnHistogramBoneSelectionChanged(UGeometryCollectionComponent * RootComponent,TArray<int32> & SelectedBones)
```

AST · строки 2370–2399

```
2372 Объявляет — const UGeometryCollection* RestCollection = RootComponent->GetRestCollection();
2373 Если (RestCollection && IsValidChecked(RestCollection))
2375   Если (SelectedBones.Num())
2378     Вызывает FFractureSelectionTools::ToggleSelectedBones(RootComponent, SelectedBones, true, false)
2379     Вызывает OutlinerView->SetBoneSelection(RootComponent, SelectedBones, true)
2380     Вызывает HistogramView->SetBoneSelection(RootComponent, SelectedBones, true)
2382   Иначе
2384     Вызывает FFractureSelectionTools::ClearSelectedBones(RootComponent)
2387   Если (ActiveTool != nullptr)
2389     Вызывает ActiveTool->SelectedBonesChanged()
2390     Вызывает ActiveTool->FractureContextChanged()
2393   Вызывает UpdateHideForComponent(RootComponent)
2395   Вызывает RootComponent->MarkRenderStateDirty()
2396   Вызывает RootComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-218863"></a>

## FFractureEditorModeToolkit::GetSelectionInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2401 · function

```
FText FFractureEditorModeToolkit::GetSelectionInfo() const
```

AST · строки 2401–2404

```
2403 Возвращает FText::Format(LOCTEXT("FractureEditorModeToolkit_SelectionInfo", "Selected: {0} / {1}"), OutlinerView->GetBoneSelectionCount(), OutlinerView->GetBoneDisplayedCount())
```

<a id="sym-218864"></a>

## FFractureEditorModeToolkit::GetStatisticsSummary

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2407 · function

```
void FFractureEditorModeToolkit::GetStatisticsSummary(FGeometryCollectionStatistics & Stats) const
```

AST · строки 2407–2534

```
2409 Объявляет — TArray<const FGeometryCollection*> GeometryCollectionArray;
2410 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
2412   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
2414     Если (AActor* Actor = Cast<AActor>(*Iter))
2416       Объявляет — TInlineComponentArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
2417       Вызывает Actor->GetComponents(GeometryCollectionComponents)
2418       Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeometryCollectionComponents)
2420         Если (const UGeometryCollection* RestCollection = GeometryCollectionComponent->GetRestCollection())
2422           Если (RestCollection->GetGeometryCollection())
2424             Вызывает GeometryCollectionArray.Add(RestCollection->GetGeometryCollection().Get())
2432 Если (GeometryCollectionArray.Num() > 0)
2434   Объявляет — TArray<uint32> TransformCountPerLevel;
2435   Объявляет — TArray<uint32> ConvexCountPerLevel;
2436   Объявляет — int32 LevelMax = INT_MIN;
2437   Объявляет — int32 EmbeddedCount = 0;
2439   Цикл — for (int32 Idx = 0; Idx < GeometryCollectionArray.Num(); ++Idx)
2441     Объявляет — const FGeometryCollection* GeometryCollection = GeometryCollectionArray[Idx];
2443     Вызывает check(GeometryCollection)
2445     Если (const TManagedArray<int32>* Levels = GeometryCollection->FindAttribute<int32>("Level", FGeometryCollection::TransformGroup))
2449       Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
2451       Объявляет — TArray<int32> LevelTransforms;
2452       Цикл — for(int32 Element = 0, NumElement = Levels->Num(); Element < NumElement; ++Element)
2454         Если (SimulationType[Element] == FGeometryCollection::ESimulationTypes::FST_None)
2456           Операция — ++EmbeddedCount
2458         Иначе
2460           Объявляет — const int32 NodeLevel = (*Levels)[Element];
2461           Если (LevelTransforms.Num() <= NodeLevel)
2463             Вызывает LevelTransforms.SetNumZeroed(NodeLevel + 1)
2465           Операция — ++LevelTransforms[NodeLevel]
2469       Если (TransformCountPerLevel.Num() < LevelTransforms.Num())
2471         Вызывает TransformCountPerLevel.SetNumZeroed(LevelTransforms.Num())
2473       Цикл — for(int32 Level = 0; Level < LevelTransforms.Num(); ++Level)
2475         Обновляет TransformCountPerLevel[Level] операцией += с LevelTransforms[Level]
2478       Если (LevelTransforms.Num() > LevelMax)
2480         Записывает в LevelMax значение LevelTransforms.Num()
2485       Объявляет — TManagedArrayAccessor<TSet<int32>> GCTransformToConvexIndicesAttribute(*GeometryCollection, "TransformToConvexIndices", FGeometryCollection::TransformGroup);
2486       Если (GCTransformToConvexIndicesAttribute.IsValid())
2488         Объявляет — const TManagedArray<TSet<int32>>& GCTransformToConvexIndices = GCTransformToConvexIndicesAttribute.Get();
2490         Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(*GeometryCollection);
2491         Объявляет — const TArray<int32> TransformIndices = HierarchyFacade.GetTransformArrayInDepthFirstOrder();
2493         Объявляет — TArray<int32> ConvexCountArray;
2494         Вызывает ConvexCountArray.SetNumZeroed(TransformIndices.Num())
2496         Объявляет — int32 MaxLevel = 0;
2497         Перебор — for (int32 TransformIndex : TransformIndices)
2499           Объявляет — const int32 ConvexCount = GCTransformToConvexIndices[TransformIndex].Num();
2500           Если (ConvexCount > 0)
2502             Записывает в ConvexCountArray[TransformIndex] значение ConvexCount
2506           Объявляет — const int32 ParentTransformIndex = GeometryCollection->Parent[TransformIndex];
2507           Если (ParentTransformIndex != INDEX_NONE)
2510             Объявляет — const int32 ParentConvexCount = GCTransformToConvexIndices[ParentTransformIndex].Num();
2511             Если (ParentConvexCount == 0)
2513               Обновляет ConvexCountArray[ParentTransformIndex] операцией += с ConvexCountArray[TransformIndex]
2517           Объявляет — const int32 Level = (*Levels)[TransformIndex];
2518           Записывает в MaxLevel значение FMath::Max(MaxLevel, Level)
2520         Вызывает ConvexCountPerLevel.SetNumZeroed(MaxLevel + 1)
2521         Цикл — for (int32 TransformIndex = 0; TransformIndex < ConvexCountArray.Num(); TransformIndex++)
2523           Объявляет — const int32 Level = (*Levels)[TransformIndex];
2524           Обновляет ConvexCountPerLevel[Level] операцией += с ConvexCountArray[TransformIndex]
2530   Записывает в Stats.CountsPerLevel значение TransformCountPerLevel
2531   Записывает в Stats.ConvexCountPerLevel значение ConvexCountPerLevel
2532   Записывает в Stats.EmbeddedCount значение EmbeddedCount
```

<a id="sym-218865"></a>

## FFractureEditorModeToolkit::CreateDataflowProgressBar

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2536 · function

```
void FFractureEditorModeToolkit::CreateDataflowProgressBar()
```

AST · строки 2536–2630

```
2538 Объявляет — const FSlateBrush* OverlayBrush = FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush");
2540 Объявляет — auto GetBarVisibility = [this]() ->EVisibility { const bool bVisible = DataflowEvaluator ? DataflowEvaluator->IsRunning() : false; return bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; };
2546 Объявляет — auto GetProgressText = [this]() -> FText { if (DataflowEvaluator) { return FText::Format( LOCTEXT("DataflowGraphEditor_ProgressText", "Total Progress : {0}% - {1}") , DataflowEvaluator->GetProgress() * 100.f , DataflowEvaluator->GetProgressMessage() ); } return FText::GetEmpty(); };
2559 Объявляет — auto GetProgressPercent = [this]() -> float { return DataflowEvaluator ? DataflowEvaluator->GetProgress() : 0.f; };
2564 Объявляет — auto OnCancel = [this]() -> FReply { if (DataflowEvaluator) { DataflowEvaluator->Cancel(); } return FReply::Handled(); };
2573 Операция — SAssignNew(DataflowProgressBar, SHorizontalBox) .Visibility_Lambda(GetBarVisibility) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .FillWidth(1.0) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(OverlayBrush) [ SNew(SVerticalBox) // Text + SVerticalBox::Slot() .AutoHeight() .Padding(4) .VAlign(VAlign_Center) [ // Progress text SNew(STextBlock) .Text_Lambda(GetProgressText) ] // Progress Bar + Cancel button + SVerticalBox::Slot() .AutoHeight() .Padding(4) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // Progress bar + SHorizontalBox::Slot() .FillWidth(1.0) .Padding(4) [ SNew(SProgressBar) .Percent_Lambda(GetProgressPercent) ] // Cancel button + SHorizontalBox::Slot() .AutoWidth() .Padding(4) [ SNew(SButton) .Text(LOCTEXT("DataflowGraphEditor_CancelText", "Cancel")) .ToolTipText(LOCTEXT("DataflowGraphEditor_CancelTooltip", "Cancel current evaluation")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda(OnCancel) ] ] ] ]
```

<a id="sym-218866"></a>

## FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06521d02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2541 · function

```
EVisibility FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06521d02()
```

Лямбда AST · строки 2541–2544

```
2540 Захват лямбды — [this]
2542 Объявляет — const bool bVisible = DataflowEvaluator ? DataflowEvaluator->IsRunning() : false;
2543 Возвращает bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-218867"></a>

## FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06521e02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2547 · function

```
FText FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06521e02()
```

Лямбда AST · строки 2547–2557

```
2546 Захват лямбды — [this]
2548 Если (DataflowEvaluator)
2550   Возвращает FText::Format( LOCTEXT("DataflowGraphEditor_ProgressText", "Total Progress : {0}% - {1}") , DataflowEvaluator->GetProgress() * 100.f , DataflowEvaluator->GetProgressMessage() )
2556 Возвращает FText::GetEmpty()
```

<a id="sym-218868"></a>

## FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06521f02

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2560 · function

```
float FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06521f02()
```

Лямбда AST · строки 2560–2562

```
2559 Захват лямбды — [this]
2561 Возвращает DataflowEvaluator ? DataflowEvaluator->GetProgress() : 0.f
```

<a id="sym-218869"></a>

## FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06522002

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorModeToolkit.cpp, строка 2565 · function

```
FReply FFractureEditorModeToolkit::CreateDataflowProgressBar::__anon500a06522002()
```

Лямбда AST · строки 2565–2571

```
2564 Захват лямбды — [this]
2566 Если (DataflowEvaluator)
2568   Вызывает DataflowEvaluator->Cancel()
2570 Возвращает FReply::Handled()
```

<a id="sym-218870"></a>

## FFractureEditorStyle::FFractureEditorStyle

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorStyle.cpp, строка 12 · function

```
FFractureEditorStyle::FFractureEditorStyle()
```

AST · строки 12–108

```
13 Инициализирует — : FSlateStyleSet(StyleName)
15 Объявляет — const FVector2D IconSize(20.0f, 20.0f);
16 Объявляет — const FVector2D LabelIconSize(16.0f, 16.0f);
20 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/ChaosEditor/Content"))
21 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
23 Вызывает Set("FractureEditor.DefaultSettings", new FSlateImageBrush(RootToCoreContentDir(TEXT("../Editor/Slate/Icons/GeneralTools/Settings_40x.png")), IconSize))
25 Вызывает Set("FractureEditor.Slice", new IMAGE_BRUSH_SVG("FractureSliceCut", IconSize))
26 Вызывает Set("FractureEditor.Uniform", new IMAGE_BRUSH_SVG("FractureUniformVoronoi", IconSize))
27 Вызывает Set("FractureEditor.Radial", new IMAGE_BRUSH_SVG("FractureRadialVoronoi", IconSize))
28 Вызывает Set("FractureEditor.Clustered", new IMAGE_BRUSH_SVG("FractureClusterVoronoi", IconSize))
29 Вызывает Set("FractureEditor.Planar", new IMAGE_BRUSH_SVG("FracturePlanarCut", IconSize))
30 Вызывает Set("FractureEditor.Brick", new IMAGE_BRUSH_SVG("FractureBrick", IconSize))
31 Вызывает Set("FractureEditor.Texture", new IMAGE_BRUSH_SVG("FractureTexture", IconSize))
32 Вызывает Set("FractureEditor.Mesh", new IMAGE_BRUSH_SVG("FractureMesh", IconSize))
36 Вызывает Set("FractureEditor.SelectAll", new IMAGE_BRUSH_SVG("FractureSelectAll", IconSize))
37 Вызывает Set("FractureEditor.SelectNone", new IMAGE_BRUSH_SVG("FractureDeselectAll", IconSize))
38 Вызывает Set("FractureEditor.SelectNeighbors", new IMAGE_BRUSH_SVG("FractureSelectNeighbor", IconSize))
39 Вызывает Set("FractureEditor.SelectParent", new IMAGE_BRUSH_SVG("FractureSelectParent", IconSize))
40 Вызывает Set("FractureEditor.SelectChildren", new IMAGE_BRUSH_SVG("FractureSelectChildren", IconSize))
41 Вызывает Set("FractureEditor.SelectSiblings", new IMAGE_BRUSH_SVG("FractureSelectSiblings", IconSize))
42 Вызывает Set("FractureEditor.SelectAllInLevel", new IMAGE_BRUSH_SVG("FractureSelectLevel", IconSize))
43 Вызывает Set("FractureEditor.SelectInvert", new IMAGE_BRUSH_SVG("FractureSelectInvert", IconSize))
44 Вызывает Set("FractureEditor.SelectCustom", new IMAGE_BRUSH_SVG("FractureSelectInteractive", IconSize))
45 Вызывает Set("FractureEditor.SelectLeaf", new IMAGE_BRUSH_SVG("FractureSelectLeafNodes", IconSize))
46 Вызывает Set("FractureEditor.SelectCluster", new IMAGE_BRUSH_SVG("FractureSelectClusters", IconSize))
48 Вызывает Set("FractureEditor.AutoCluster", new IMAGE_BRUSH_SVG("FractureAutoCluster", IconSize))
49 Вызывает Set("FractureEditor.ClusterMagnet", new IMAGE_BRUSH_SVG("FractureMagnet", IconSize))
50 Вызывает Set("FractureEditor.Cluster", new IMAGE_BRUSH_SVG("FractureCluster", IconSize))
51 Вызывает Set("FractureEditor.Uncluster", new IMAGE_BRUSH_SVG("FractureUncluster", IconSize))
52 Вызывает Set("FractureEditor.FlattenToLevel", new IMAGE_BRUSH_SVG("FractureFlattenToLevel", IconSize))
53 Вызывает Set("FractureEditor.Flatten", new IMAGE_BRUSH_SVG("FractureFlatten", IconSize))
54 Вызывает Set("FractureEditor.Merge", new IMAGE_BRUSH_SVG("FractureMerge", IconSize))
55 Вызывает Set("FractureEditor.MoveUp", new IMAGE_BRUSH_SVG("FractureMoveUpRow", IconSize))
57 Вызывает Set("FractureEditor.AddEmbeddedGeometry", new IMAGE_BRUSH_SVG("FractureEmbed", IconSize))
58 Вызывает Set("FractureEditor.AutoEmbedGeometry", new IMAGE_BRUSH_SVG("FractureAutoEmbed", IconSize))
59 Вызывает Set("FractureEditor.FlushEmbeddedGeometry",new IMAGE_BRUSH_SVG("FractureFlush", IconSize))
61 Вызывает Set("FractureEditor.AutoUV", new IMAGE_BRUSH_SVG("FractureAutoUV", IconSize))
62 Вызывает Set("FractureEditor.Material", new IMAGE_BRUSH("EditMats_40x", IconSize))
64 Вызывает Set("FractureEditor.DeleteBranch", new IMAGE_BRUSH_SVG("FracturePrune", IconSize))
65 Вызывает Set("FractureEditor.Hide", new IMAGE_BRUSH_SVG("FractureHide", IconSize))
66 Вызывает Set("FractureEditor.Unhide", new IMAGE_BRUSH_SVG("FractureUnhide", IconSize))
67 Вызывает Set("FractureEditor.MergeSelected", new IMAGE_BRUSH_SVG("FractureGlue", IconSize))
69 Вызывает Set("FractureEditor.RecomputeNormals", new IMAGE_BRUSH_SVG("FractureNormals", IconSize))
70 Вызывает Set("FractureEditor.Resample", new IMAGE_BRUSH_SVG("FractureResample", IconSize))
72 Вызывает Set("FractureEditor.ToMesh", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/MakeStaticMesh", IconSize))
73 Вызывает Set("FractureEditor.Validate", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Test", IconSize))
75 Вызывает Set("FractureEditor.Convex", new IMAGE_BRUSH_SVG("FractureConvex", IconSize))
76 Вызывает Set("FractureEditor.CustomVoronoi", new IMAGE_BRUSH_SVG("FractureCustom", IconSize))
77 Вызывает Set("FractureEditor.FixTinyGeo", new IMAGE_BRUSH_SVG("FractureGeoMerge", IconSize))
78 Вызывает Set("FractureEditor.SetRemoveOnBreak", new IMAGE_BRUSH_SVG("FractureSetRemoval", IconSize))
79 Вызывает Set("FractureEditor.Proximity", new IMAGE_BRUSH_SVG("FractureProximity", IconSize))
82 Вызывает Set("FractureEditor.Exploded", new IMAGE_BRUSH_SVG("FractureMiniExploded", LabelIconSize))
83 Вызывает Set("FractureEditor.Levels", new IMAGE_BRUSH_SVG("FractureMiniLevel", LabelIconSize))
84 Вызывает Set("FractureEditor.Visibility", new IMAGE_BRUSH_SVG("FractureGeneralVisibility", IconSize))
85 Вызывает Set("FractureEditor.ToggleShowBoneColors", new IMAGE_BRUSH_SVG("FractureGeneralVisibility", IconSize))
86 Вызывает Set("FractureEditor.ViewUpOneLevel", new IMAGE_BRUSH_SVG("FractureLevelViewUp", IconSize))
87 Вызывает Set("FractureEditor.ViewDownOneLevel", new IMAGE_BRUSH_SVG("FractureLevelViewDown", IconSize))
89 Вызывает Set("FractureEditor.SetInitialDynamicState", new IMAGE_BRUSH_SVG("FractureState", IconSize))
91 Вызывает Set("FractureEditor.SpinBox", FSpinBoxStyle(FAppStyle::GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .SetTextPadding(FMargin(0)) .SetBackgroundBrush(FSlateNoResource()) .SetHoveredBackgroundBrush(FSlateNoResource()) .SetInactiveFillBrush(FSlateNoResource()) .SetActiveFillBrush(FSlateNoResource()) .SetForegroundColor(FSlateColor::UseSubduedForeground()) .SetArrowsImage(FSlateNoResource()) )
102 Вызывает Set("FractureEditor.GenerateAsset", new IMAGE_BRUSH_SVG("FractureGenerateAsset", IconSize))
103 Вызывает Set("FractureEditor.ResetAsset", new IMAGE_BRUSH_SVG("FractureReset", FVector2D(20.0f, 20.0f)))
105 Вызывает Set("LevelEditor.FractureMode", new IMAGE_BRUSH_SVG("fracture", FVector2D(20.0f, 20.0f)))
107 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-218871"></a>

## FFractureEditorStyle::~FFractureEditorStyle

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorStyle.cpp, строка 110 · function

```
FFractureEditorStyle::~FFractureEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-218872"></a>

## FFractureEditorStyle::Get

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorStyle.cpp, строка 115 · function

```
FFractureEditorStyle & FFractureEditorStyle::Get()
```

Границы Ctags · строки 115–119

```
117 Объявляет — static FFractureEditorStyle Inst;
118 Возвращает Inst
```

<a id="sym-218873"></a>

## FFractureEditorStyle::Get

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorStyle.h, строка 18 · prototype

```
FFractureEditorStyle & FFractureEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0219.md#sym-218872)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-218874"></a>

## FFractureEditorStyle::FFractureEditorStyle

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorStyle.h, строка 22 · prototype

```
FFractureEditorStyle::FFractureEditorStyle()
```

[Разбор связанной реализации](symbols-0219.md#sym-218870)

<a id="sym-218875"></a>

## FFractureEditorStyle::~FFractureEditorStyle

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureEditorStyle.h, строка 23 · prototype

```
FFractureEditorStyle::~FFractureEditorStyle()
```

[Разбор связанной реализации](symbols-0219.md#sym-218871)

<a id="sym-218876"></a>

## UFractureModeSettings::ApplyDefaultConvexSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureModeSettings.cpp, строка 11 · function

```
void UFractureModeSettings::ApplyDefaultConvexSettings(FGeometryCollection & GeometryCollection) const
```

AST · строки 11–20

```
13 Объявляет — FGeometryCollectionConvexPropertiesInterface::FConvexCreationProperties Properties = GeometryCollection.GetConvexProperties();
14 Записывает в Properties.FractionRemove значение ConvexFractionAllowRemove
15 Записывает в Properties.SimplificationThreshold значение ConvexSimplificationDistanceThreshold
16 Записывает в Properties.CanExceedFraction значение ConvexCanExceedFraction
17 Записывает в Properties.RemoveOverlaps значение ConvexRemoveOverlaps
18 Записывает в Properties.OverlapRemovalShrinkPercent значение ConvexOverlapRemovalShrinkPercent
19 Вызывает GeometryCollection.SetConvexProperties(Properties)
```

<a id="sym-218877"></a>

## UFractureModeSettings::ApplyDefaultProximitySettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureModeSettings.cpp, строка 22 · function

```
void UFractureModeSettings::ApplyDefaultProximitySettings(FGeometryCollection & GeometryCollection) const
```

AST · строки 22–32

```
24 Объявляет — FGeometryCollectionProximityPropertiesInterface::FProximityProperties Properties = GeometryCollection.GetProximityProperties();
25 Записывает в Properties.bUseAsConnectionGraph значение bProximityUseAsConnectionGraph
26 Записывает в Properties.DistanceThreshold значение ProximityDistanceThreshold
27 Записывает в Properties.Method значение ProximityMethod
28 Записывает в Properties.ContactMethod значение ProximityContactMethod
29 Записывает в Properties.ContactAreaMethod значение ProximityConnectionContactAreaMethod
30 Записывает в Properties.RequireContactAmount значение ProximityContactThreshold
31 Вызывает GeometryCollection.SetProximityProperties(Properties)
```

<a id="sym-218878"></a>

## UFractureModeSettings::ApplyDefaultSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureModeSettings.cpp, строка 34 · function

```
void UFractureModeSettings::ApplyDefaultSettings(FGeometryCollection & GeometryCollection) const
```

AST · строки 34–38

```
36 Вызывает ApplyDefaultProximitySettings(GeometryCollection)
37 Вызывает ApplyDefaultConvexSettings(GeometryCollection)
```

<a id="sym-218879"></a>

## FFractureSelectionTools::ToggleSelectedBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureSelectionTools.cpp, строка 9 · function

```
void FFractureSelectionTools::ToggleSelectedBones(UGeometryCollectionComponent * GeometryCollectionComponent,const TArray<int32> & BoneIndices,bool bClearCurrentSelection,bool bAdd,bool bSnapToLevel)
```

AST · строки 9–37

```
11 Если (GeometryCollectionComponent)
13   Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection();
15   Если (const UGeometryCollection* MeshGeometryCollection = GeometryCollectionComponent->RestCollection)
17     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = MeshGeometryCollection->GetGeometryCollection();
18     Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
20       Вызывает EditBoneColor.SetEnableBoneSelection(true)
23       Если (bClearCurrentSelection)
25         Вызывает EditBoneColor.ResetBoneSelection()
28       Вызывает EditBoneColor.ToggleSelectedBones(BoneIndices, bAdd, bSnapToLevel)
29       Вызывает EditBoneColor.SetHighlightedBones(EditBoneColor.GetSelectedBones(), true)
32     Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-218880"></a>

## FFractureSelectionTools::ClearSelectedBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureSelectionTools.cpp, строка 39 · function

```
void FFractureSelectionTools::ClearSelectedBones(UGeometryCollectionComponent * GeometryCollectionComponent)
```

AST · строки 39–44

```
41 Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection();
42 Вызывает EditBoneColor.ResetBoneSelection()
43 Вызывает EditBoneColor.ResetHighlightedBones()
```

<a id="sym-218881"></a>

## FFractureSelectionTools::SelectNeighbors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureSelectionTools.cpp, строка 47 · function

```
void FFractureSelectionTools::SelectNeighbors(UGeometryCollectionComponent * GeometryCollectionComponent)
```

AST · строки 47–54

```
49 Если (GeometryCollectionComponent)
51   Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection();
52   Вызывает EditBoneColor.SelectBones(GeometryCollection::ESelectionMode::Neighbors)
```

<a id="sym-218882"></a>

## UFractureSettings::UFractureSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureSettings.cpp, строка 9 · function

```
UFractureSettings::UFractureSettings(const FObjectInitializer & ObjInit)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjInit) , ExplodeAmount(0.0) , FractureLevel(-1) , bHideUnselected(false) , SelectionDisplayMode(EFractureSelectionDisplayMode::Highlight)
15 Пустое тело функции.
```

<a id="sym-218883"></a>

## UFractureToolAutoCluster::UFractureToolAutoCluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 21 · function

```
UFractureToolAutoCluster::UFractureToolAutoCluster(const FObjectInitializer & ObjInit)
```

AST · строки 21–26

```
22 Инициализирует — : Super(ObjInit)
24 Записывает в AutoClusterSettings значение NewObject<UFractureAutoClusterSettings>(GetTransientPackage(), UFractureAutoClusterSettings::StaticClass())
25 Записывает в AutoClusterSettings->OwnerTool значение this
```

<a id="sym-218884"></a>

## UFractureToolAutoCluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 30 · function

```
FText UFractureToolAutoCluster::GetDisplayText() const
```

AST · строки 30–33

```
32 Возвращает FText(NSLOCTEXT("FractureAutoCluster", "FractureToolAutoCluster", "Auto"))
```

<a id="sym-218885"></a>

## UFractureToolAutoCluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 36 · function

```
FText UFractureToolAutoCluster::GetTooltipText() const
```

AST · строки 36–39

```
38 Возвращает FText(NSLOCTEXT("FractureAutoCluster", "FractureToolAutoClusterToolTip", "Automatically group together pieces of a fractured mesh (based on your settings) and assign them within the Geometry Collection."))
```

<a id="sym-218886"></a>

## UFractureToolAutoCluster::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 41 · function

```
FText UFractureToolAutoCluster::GetApplyText() const
```

AST · строки 41–44

```
43 Возвращает FText(NSLOCTEXT("FractureAutoCluster", "ExecuteAutoCluster", "Auto Cluster"))
```

<a id="sym-218887"></a>

## UFractureToolAutoCluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 46 · function

```
FSlateIcon UFractureToolAutoCluster::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.AutoCluster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.AutoCluster")
```

<a id="sym-218888"></a>

## UFractureToolAutoCluster::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 52 · function

```
TArray<UObject * > UFractureToolAutoCluster::GetSettingsObjects() const
```

AST · строки 52–57

```
54 Объявляет — TArray<UObject*> AllSettings;
55 Вызывает AllSettings.Add(AutoClusterSettings)
56 Возвращает AllSettings
```

<a id="sym-218889"></a>

## UFractureToolAutoCluster::DrawBox

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 59 · function

```
void UFractureToolAutoCluster::DrawBox(FPrimitiveDrawInterface * PDI,FVector Center,float SideLength)
```

AST · строки 59–88

```
61 Объявляет — float SideBy2 = SideLength/2.;
63 Объявляет — FVector X(1., 0, 0);
64 Объявляет — FVector Y(0, 1., 0);
65 Объявляет — FVector Z(0, 0, 1.);
67 Объявляет — TArray<FVector> Verts;
68 Цикл — for (int i=-1; i<=1; i+=2)
70   Цикл — for (int j=-1; j<=1; j+=2)
72     Цикл — for (int k=-1; k<=1; k+=2)
74       Вызывает Verts.Emplace(Center + (X*i + Y*j + Z*k)*SideBy2)
79 Вызывает Verts.Swap(0,1)
80 Вызывает Verts.Swap(4,5)
82 Цикл — for (int i=0; i<4; i+=1)
84   Вызывает PDI->DrawLine(Verts[i], Verts[(i+1)%4], FLinearColor(255, 0, 0), SDPG_Foreground)
85   Вызывает PDI->DrawLine(Verts[4+i], Verts[4+((i+1)%4)], FLinearColor(255, 0, 0), SDPG_Foreground)
86   Вызывает PDI->DrawLine(Verts[i], Verts[i+4], FLinearColor(255, 0, 0), SDPG_Foreground)
```

<a id="sym-218890"></a>

## UFractureToolAutoCluster::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 90 · function

```
void UFractureToolAutoCluster::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 90–120

```
92 Если (AutoClusterSettings->ClusterSizeMethod == EClusterSizeMethod::ByGrid)
94   Вызывает EnumerateVisualizationMapping(GridPointsMappings, ShowGridPoints.Num(), [&](int32 Idx, FVector ExplodedVector) { FVector Pt = ShowGridPoints[Idx]; PDI->DrawPoint(Pt, FLinearColor(1.f, 0.f, 1.f), 5, SDPG_Foreground); })
100   Если (AutoClusterSettings->bShowGridLines)
102     Вызывает EnumerateVisualizationMapping(GridLinesMappings, ShowGridLines.Num(), [&](int32 Idx, FVector ExplodedVector) { TPair<FVector, FVector> Pts = ShowGridLines[Idx]; PDI->DrawLine(Pts.Key, Pts.Value, FLinearColor(1.f, 1.f, 0.f), SDPG_Foreground); })
111 Если (AutoClusterSettings->ClusterSizeMethod == EClusterSizeMethod::BySize)
113   Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
115   Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
117     Вызывает DrawBox(PDI, FractureContext.GetTransform().GetTranslation(), AutoClusterSettings->SiteSize)
```

<a id="sym-218891"></a>

## UFractureToolAutoCluster::Render::__anon7cce0ff90102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 96 · function

```
UFractureToolAutoCluster::Render::__anon7cce0ff90102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [&]
97 Объявляет — FVector Pt = ShowGridPoints[Idx];
98 Вызывает PDI->DrawPoint(Pt, FLinearColor(1.f, 0.f, 1.f), 5, SDPG_Foreground)
```

<a id="sym-218892"></a>

## UFractureToolAutoCluster::Render::__anon7cce0ff90202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 104 · function

```
UFractureToolAutoCluster::Render::__anon7cce0ff90202(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [&]
105 Объявляет — TPair<FVector, FVector> Pts = ShowGridLines[Idx];
106 Вызывает PDI->DrawLine(Pts.Key, Pts.Value, FLinearColor(1.f, 1.f, 0.f), SDPG_Foreground)
```

<a id="sym-218893"></a>

## UFractureToolAutoCluster::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 122 · function

```
void UFractureToolAutoCluster::FractureContextChanged()
```

AST · строки 122–184

```
124 Вызывает ClearVisualizations()
126 Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
128 Перебор — for (FFractureToolContext& Context : Contexts)
130   Если (Context.GetGeometryCollection())
132     Вызывает Context.ConvertSelectionToClusterNodes()
134     Если (const FGeometryCollection* GeometryCollection = Context.GetGeometryCollection().Get())
136       Объявляет — int CollectionIdx = VisualizedCollections.Emplace(Context.GetGeometryCollectionComponent());
137       Объявляет — FTransform ContextTransform = Context.GetTransform();
139       Перебор — for (const int32 ClusterIndex : Context.GetSelection())
141         Вызывает GridPointsMappings.AddMapping(CollectionIdx, ClusterIndex, ShowGridPoints.Num())
142         Объявляет — FBox Bounds;
143         Объявляет — TArray<FVector> LocalGridPoints = FFractureEngineClustering::GenerateGridSites( *GeometryCollection, ClusterIndex, AutoClusterSettings->ClusterGridWidth, AutoClusterSettings->ClusterGridDepth, AutoClusterSettings->ClusterGridHeight, &Bounds);
149         Перебор — for (FVector LocalPt : LocalGridPoints)
151           Вызывает ShowGridPoints.Add(ContextTransform.TransformPosition(LocalPt))
153         Вызывает GridLinesMappings.AddMapping(CollectionIdx, ClusterIndex, ShowGridLines.Num())
154         Объявляет — FIntVector3 Dims( AutoClusterSettings->ClusterGridWidth, AutoClusterSettings->ClusterGridDepth, AutoClusterSettings->ClusterGridHeight);
158         Объявляет — FVector InvDims(1.0 / double(Dims.X), 1.0 / double(Dims.Y), 1.0 / double(Dims.Z));
159         Объявляет — FVector Diag = Bounds.Max - Bounds.Min;
160         Цикл — for (int32 Dim = 0; Dim < 3; ++Dim)
162           Объявляет — FIntVector3 DMap(Dim, (Dim + 1) % 3, (Dim + 2) % 3);
163           Объявляет — FVector Start, End;
164           Записывает в Start[DMap.Z] значение Bounds.Min[DMap.Z]
165           Записывает в End[DMap.Z] значение Bounds.Max[DMap.Z]
166           Цикл — for (int32 W = 0; W <= Dims[DMap.X]; ++W)
168             Объявляет — double AlongW = W * InvDims[DMap.X];
169             Записывает в Start[DMap.X] значение Bounds.Min[DMap.X] + AlongW * Diag[DMap.X]
170             Записывает в End[DMap.X] значение Start[DMap.X]
171             Цикл — for (int32 H = 0; H <= Dims[DMap.Y]; ++H)
173               Объявляет — double AlongH = H * InvDims[DMap.Y];
174               Записывает в Start[DMap.Y] значение Bounds.Min[DMap.Y] + AlongH * Diag[DMap.Y]
175               Записывает в End[DMap.Y] значение Start[DMap.Y]
176               Вызывает ShowGridLines.Emplace(ContextTransform.TransformPosition(Start), ContextTransform.TransformPosition(End))
```

<a id="sym-218894"></a>

## UFractureToolAutoCluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 186 · function

```
void UFractureToolAutoCluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 186–190

```
188 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "AutoCluster", "Auto", "Automatically group pieces of a fractured mesh into a specified number of clusters.", EUserInterfaceActionType::ToggleButton, FInputChord() )
189 Записывает в BindingContext->AutoCluster значение UICommandInfo
```

<a id="sym-218895"></a>

## UFractureToolAutoCluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.cpp, строка 192 · function

```
void UFractureToolAutoCluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 192–243

```
194 Если (InToolkit.IsValid())
196   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
198   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
200   Перебор — for (FFractureToolContext& Context : Contexts)
202     Если (Context.GetGeometryCollection())
204       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
206       Вызывает Context.ConvertSelectionToClusterNodes()
207       Если (FGeometryCollection* GeometryCollection = Context.GetGeometryCollection().Get())
209         Объявляет — int32 StartTransformCount = GeometryCollection->Transform.Num();
211         Перебор — for (const int32 ClusterIndex : Context.GetSelection())
213           Объявляет — int32 KMeansIterations = AutoClusterSettings->ClusterSizeMethod == EClusterSizeMethod::ByGrid ? AutoClusterSettings->DriftIterations : 500;
215           Объявляет — bool bPreferConvexity = AutoClusterSettings->bPreferConvexity && AutoClusterSettings->ClusterSizeMethod != EClusterSizeMethod::ByGrid;
216           Вызывает FFractureEngineClustering::AutoCluster(*GeometryCollection, ClusterIndex, (EFractureEngineClusterSizeMethod)AutoClusterSettings->ClusterSizeMethod, AutoClusterSettings->SiteCount, AutoClusterSettings->SiteCountFraction, AutoClusterSettings->SiteSize, AutoClusterSettings->bEnforceConnectivity, AutoClusterSettings->bAvoidIsolated, AutoClusterSettings->bEnforceSiteParameters, AutoClusterSettings->ClusterGridWidth, AutoClusterSettings->ClusterGridDepth, AutoClusterSettings->ClusterGridHeight, AutoClusterSettings->MinimumSize, KMeansIterations, bPreferConvexity, AutoClusterSettings->ConcavityTolerance )
235         Вызывает Context.GenerateGuids(StartTransformCount)
238       Вызывает Refresh(Context, Toolkit)
241   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-218896"></a>

## UFractureAutoClusterSettings::UFractureAutoClusterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 46 · function

```
UFractureAutoClusterSettings::UFractureAutoClusterSettings(const FObjectInitializer & ObjInit)
```

AST · строки 46–48

```
47 Инициализирует — : Super(ObjInit)
48 Пустое тело функции.
```

<a id="sym-218897"></a>

## UFractureToolAutoCluster::UFractureToolAutoCluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 121 · prototype

```
UFractureToolAutoCluster::UFractureToolAutoCluster(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218883)

<a id="sym-218898"></a>

## UFractureToolAutoCluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 124 · prototype

```
FText UFractureToolAutoCluster::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218884)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-218899"></a>

## UFractureToolAutoCluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 125 · prototype

```
FText UFractureToolAutoCluster::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218885)

<a id="sym-218900"></a>

## UFractureToolAutoCluster::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 126 · prototype

```
FText UFractureToolAutoCluster::GetApplyText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218886)

<a id="sym-218901"></a>

## UFractureToolAutoCluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 127 · prototype

```
FSlateIcon UFractureToolAutoCluster::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218887)

<a id="sym-218902"></a>

## UFractureToolAutoCluster::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 128 · prototype

```
TArray<UObject * > UFractureToolAutoCluster::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218888)

<a id="sym-218903"></a>

## UFractureToolAutoCluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 129 · prototype

```
void UFractureToolAutoCluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218894)

<a id="sym-218904"></a>

## UFractureToolAutoCluster::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 130 · prototype

```
void UFractureToolAutoCluster::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0219.md#sym-218890)

<a id="sym-218905"></a>

## UFractureToolAutoCluster::DrawBox

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 131 · prototype

```
void UFractureToolAutoCluster::DrawBox(FPrimitiveDrawInterface * PDI,FVector Center,float SideLength)
```

[Разбор связанной реализации](symbols-0219.md#sym-218889)

<a id="sym-218906"></a>

## UFractureToolAutoCluster::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 133 · prototype

```
void UFractureToolAutoCluster::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0219.md#sym-218893)

<a id="sym-218907"></a>

## UFractureToolAutoCluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 135 · prototype

```
void UFractureToolAutoCluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218895)

<a id="sym-218908"></a>

## UFractureToolAutoCluster::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolAutoCluster.h, строка 141 · function

```
void UFractureToolAutoCluster::ClearVisualizations()
```

AST · строки 141–148

```
143 Вызывает Super::ClearVisualizations()
144 Вызывает ShowGridPoints.Empty()
145 Вызывает GridPointsMappings.Empty()
146 Вызывает ShowGridLines.Empty()
147 Вызывает GridLinesMappings.Empty()
```

<a id="sym-218909"></a>

## UE::Fracture::TGeometryCollectionOperator::TGeometryCollectionOperator

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 24 · function

```
UE::Fracture::TGeometryCollectionOperator::TGeometryCollectionOperator(const FGeometryCollection & SourceCollection)
```

AST · строки 24–28

```
24 Инициализирует — : UE::Geometry::TGenericDataOperator<ResultType>(false)
26 Записывает в CollectionCopy значение MakeUnique<FGeometryCollection>()
27 Вызывает CollectionCopy->CopyMatchingAttributesFrom(SourceCollection, nullptr)
```

<a id="sym-218910"></a>

## UE::Fracture::TGeometryCollectionOperator::~TGeometryCollectionOperator

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 30 · prototype

```
UE::Fracture::TGeometryCollectionOperator::~TGeometryCollectionOperator()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218911"></a>

## UE::Fracture::TGeometryCollectionOperator::GetResultGeometryIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 32 · function

```
int UE::Fracture::TGeometryCollectionOperator::GetResultGeometryIndex()
```

AST · строки 32–35

```
34 Возвращает ResultGeometryIndex
```

<a id="sym-218912"></a>

## UE::Fracture::TGeometryCollectionOperator::OnSuccess

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 38 · function

```
void UE::Fracture::TGeometryCollectionOperator::OnSuccess(ResultType & Collection)
```

AST · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-218913"></a>

## UE::Fracture::TGeometryCollectionOperator::SetSuccessIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 44 · function

```
void UE::Fracture::TGeometryCollectionOperator::SetSuccessIndex()
```

Выполняет присваивание ResultGeometryIndex из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в ResultGeometryIndex значение 0
```

<a id="sym-218914"></a>

## UE::Fracture::FGeometryCollectionFractureOperator::FGeometryCollectionFractureOperator

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 57 · function

```
UE::Fracture::FGeometryCollectionFractureOperator::FGeometryCollectionFractureOperator(const FGeometryCollection & SourceCollection)
```

AST · строки 57–59

```
57 Инициализирует — : FGeometryCollectionOperator(SourceCollection)
58 Пустое тело функции.
```

<a id="sym-218915"></a>

## UE::Fracture::FGeometryCollectionFractureOperator::~FGeometryCollectionFractureOperator

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 61 · prototype

```
UE::Fracture::FGeometryCollectionFractureOperator::~FGeometryCollectionFractureOperator()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218916"></a>

## UE::Fracture::FGeometryCollectionFractureOperator::OnSuccess

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 63 · function

```
void UE::Fracture::FGeometryCollectionFractureOperator::OnSuccess(FGeometryCollection & Collection)
```

AST · строки 63–70

```
66 Если (Collection.HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
68   Вызывает Collection.RemoveAttribute("Proximity", FGeometryCollection::GeometryGroup)
```

<a id="sym-218917"></a>

## UE::Fracture::StartBackgroundTask

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 81 · function

```
TUniquePtr<TBackgroundOpExecuter<OpType>> UE::Fracture::StartBackgroundTask(TUniquePtr<OpType> && NewOp)
```

AST · строки 81–86

```
83 Объявляет — TUniquePtr<TBackgroundOpExecuter<OpType>> BackgroundTask = MakeUnique<TBackgroundOpExecuter<OpType>>(MoveTemp(NewOp));
84 Вызывает BackgroundTask->StartBackgroundTask()
85 Возвращает BackgroundTask
```

<a id="sym-218918"></a>

## UE::Fracture::TickBackgroundTask

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 91 · function

```
bool UE::Fracture::TickBackgroundTask(TUniquePtr<TBackgroundOpExecuter<OpType>> & BackgroundTask,bool bCancel,TFunctionRef<bool (TUniquePtr<typename OpType::ResultTypeName> &&)> SuccessCallback)
```

AST · строки 91–123

```
93 Объявляет — bool bSuccess = false;
94 Если (bCancel)
96   Вызывает BackgroundTask.Release()->CancelAndDelete()
98 Иначе
98   Если (BackgroundTask->IsDone())
100     Записывает в bSuccess значение !BackgroundTask->GetTask().IsAborted()
103 Если (bSuccess)
105   Вызывает check(BackgroundTask != nullptr && BackgroundTask->IsDone())
106   Объявляет — TUniquePtr<OpType> Op = BackgroundTask->GetTask().ExtractOperator();
107   Если (!ensure(Op))
109     Возвращает false
112   Объявляет — TUniquePtr<typename OpType::ResultTypeName> Result = Op->ExtractResult();
113   Если (!Result.IsValid())
115     Возвращает false
117   Объявляет — bool bResult = SuccessCallback(MoveTemp(Result));
118   Вызывает BackgroundTask.Reset()
119   Возвращает bResult
122 Возвращает false
```

<a id="sym-218919"></a>

## UE::Fracture::CancelBackgroundTask

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 127 · function

```
void UE::Fracture::CancelBackgroundTask(TUniquePtr<TBackgroundOpExecuter<OpType>> & BackgroundTask)
```

AST · строки 127–133

```
129 Если (BackgroundTask)
131   Вызывает BackgroundTask.Release()->CancelAndDelete()
```

<a id="sym-218920"></a>

## UE::Fracture::RunCancellableGeometryCollectionOpGeneric

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 138 · function

```
int UE::Fracture::RunCancellableGeometryCollectionOpGeneric(ResultType & ToUpdate,TFunctionRef<void (ResultType &,ResultType &)> AssignResult,TUniquePtr<GeometryCollectionOpType> && NewOp,FText DefaultMessage,float DialogDelay=.5)
```

AST · строки 138–196

```
140 Операция — using FGeometryCollectionTask = UE::Geometry::TModelingOpTask<GeometryCollectionOpType>;
141 Операция — using FExecuter = UE::Geometry::FAsyncTaskExecuterWithProgressCancel<FGeometryCollectionTask>;
142 Объявляет — TUniquePtr<FExecuter> BackgroundTask = MakeUnique<FExecuter>(MoveTemp(NewOp));
143 Вызывает BackgroundTask->StartBackgroundTask()
145 Объявляет — FScopedSlowTask SlowTask(1, DefaultMessage);
146 Вызывает SlowTask.MakeDialogDelayed(DialogDelay, true)
148 Объявляет — bool bSuccess = false;
149 Цикл с условием — while (true)
151   Если (SlowTask.ShouldCancel())
154     Вызывает BackgroundTask.Release()->CancelAndDelete()
155     Выходит из ближайшего цикла или switch — break;
157   Если (BackgroundTask->IsDone())
159     Записывает в bSuccess значение !BackgroundTask->GetTask().IsAborted()
160     Выходит из ближайшего цикла или switch — break;
162   Вызывает FPlatformProcess::Sleep(.2f)
163   Объявляет — float ProgressFrac;
164   Объявляет — FText ProgressMessage;
165   Объявляет — bool bMadeProgress = BackgroundTask->PollProgress(ProgressFrac, ProgressMessage);
166   Если (bMadeProgress)
169     Записывает в SlowTask.CompletedWork значение ProgressFrac
170     Вызывает SlowTask.EnterProgressFrame(0, ProgressMessage)
172   Иначе
174     Вызывает SlowTask.TickProgress()
178 Если (bSuccess)
180   Вызывает check(BackgroundTask != nullptr && BackgroundTask->IsDone())
181   Объявляет — TUniquePtr<GeometryCollectionOpType> Op = BackgroundTask->GetTask().ExtractOperator();
183   Объявляет — TUniquePtr<ResultType> Result = Op->ExtractResult();
184   Если (!Result.IsValid())
186     Возвращает -1
189   Вызывает AssignResult(ToUpdate, *Result)
191   Вызывает Op->OnSuccess(ToUpdate)
192   Возвращает Op->GetResultGeometryIndex()
195 Возвращает -1
```

<a id="sym-218921"></a>

## UE::Fracture::RunCancellableGeometryCollectionOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 199 · function

```
int UE::Fracture::RunCancellableGeometryCollectionOp(FGeometryCollection & ToUpdate,TUniquePtr<GeometryCollectionOpType> && NewOp,FText DefaultMessage,float DialogDelay=.5)
```

AST · строки 199–206

```
201 Возвращает RunCancellableGeometryCollectionOpGeneric<GeometryCollectionOpType, FGeometryCollection>( ToUpdate, [](FGeometryCollection& ToUpdateIn, FGeometryCollection& ResultIn) { ToUpdateIn.CopyMatchingAttributesFrom(ResultIn, nullptr); }, MoveTemp(NewOp), DefaultMessage, DialogDelay)
```

<a id="sym-218922"></a>

## UE::Fracture::RunCancellableGeometryCollectionOp::__anoneeb312160102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBackgroundTask.h, строка 203 · function

```
UE::Fracture::RunCancellableGeometryCollectionOp::__anoneeb312160102(FGeometryCollection& ToUpdateIn, FGeometryCollection& ResultIn)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — []
204 Вызывает ToUpdateIn.CopyMatchingAttributesFrom(ResultIn, nullptr)
```

<a id="sym-218923"></a>

## UFractureToolBrick::UFractureToolBrick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 25 · function

```
UFractureToolBrick::UFractureToolBrick(const FObjectInitializer & ObjInit)
```

AST · строки 25–30

```
26 Инициализирует — : Super(ObjInit)
28 Записывает в BrickSettings значение NewObject<UFractureBrickSettings>(GetTransientPackage(), UFractureBrickSettings::StaticClass())
29 Записывает в BrickSettings->OwnerTool значение this
```

<a id="sym-218924"></a>

## UFractureToolBrick::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 32 · function

```
FText UFractureToolBrick::GetDisplayText() const
```

AST · строки 32–35

```
34 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolBrick", "Brick Fracture"))
```

<a id="sym-218925"></a>

## UFractureToolBrick::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 37 · function

```
FText UFractureToolBrick::GetTooltipText() const
```

AST · строки 37–40

```
39 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolBrickTooltip", "This type of fracture enables you to define a pattern to perform the fracture, along with the forward and up axis in which to fracture. You can also adjust the brick length, height, or depth to provide varying results.  Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-218926"></a>

## UFractureToolBrick::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 42 · function

```
FSlateIcon UFractureToolBrick::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Brick". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Brick")
```

<a id="sym-218927"></a>

## UFractureToolBrick::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 47 · function

```
void UFractureToolBrick::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 47–51

```
49 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Brick", "Brick", "Fracture with a customizable brick pattern. Note: Currently only supports fracturing with at least some (non-zero) Grout.", EUserInterfaceActionType::ToggleButton, FInputChord() )
50 Записывает в BindingContext->Brick значение UICommandInfo
```

<a id="sym-218928"></a>

## UFractureToolBrick::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 53 · function

```
TArray<UObject * > UFractureToolBrick::GetSettingsObjects() const
```

AST · строки 53–60

```
55 Объявляет — TArray<UObject*> Settings;
56 Вызывает Settings.Add(BrickSettings)
57 Вызывает Settings.Add(CutterSettings)
58 Вызывает Settings.Add(CollisionSettings)
59 Возвращает Settings
```

<a id="sym-218929"></a>

## FractureToolBrickLocals::CalculateNumBricks

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 72 · function

```
int64 FractureToolBrickLocals::CalculateNumBricks(const FVector & Dimensions,const FVector & Extents)
```

AST · строки 72–92

```
74 Если (Dimensions.GetMin() <= 0 || Extents.GetMin() <= 0)
76   Возвращает -1
79 Объявляет — const FVector NumBricksPerDim(ceil(Extents.X / Dimensions.X), ceil(Extents.Y / Dimensions.Y), ceil(Extents.Z / Dimensions.Z));
80 Если (NumBricksPerDim.ContainsNaN())
82   Возвращает -1
85 Объявляет — const double NumBricks = NumBricksPerDim.X * NumBricksPerDim.Y * NumBricksPerDim.Z;
86 Если (FMath::IsNaN(NumBricks))
88   Возвращает -1
91 Возвращает static_cast<int64>(NumBricks)
```

<a id="sym-218930"></a>

## FractureToolBrickLocals::GetBrickDimensions

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 94 · function

```
FVector FractureToolBrickLocals::GetBrickDimensions(const UFractureBrickSettings * BrickSettings,const FVector & Extents)
```

AST · строки 94–152

```
97 Объявляет — const int64 NumBricksLimit = 8192;
99 Объявляет — FVector Dimensions(BrickSettings->BrickLength, BrickSettings->BrickDepth, BrickSettings->BrickHeight);
103 Объявляет — int64 NumBricks = CalculateNumBricks(Dimensions, Extents);
104 Если (NumBricks < 0)
106   Возвращает FVector::ZeroVector
109 Если (NumBricks > NumBricksLimit)
111   Объявляет — const int64 InputNumBricks = NumBricks;
114   Объявляет — FVector SafeDimensions = Dimensions;
115   Объявляет — int64 SafeNumBricks;
116   Тело цикла — do
118     Обновляет SafeDimensions операцией *= с 2
119     Записывает в SafeNumBricks значение CalculateNumBricks(SafeDimensions, Extents)
116   Условие продолжения — (SafeNumBricks > NumBricksLimit)
123   Объявляет — const int32 IterationsMax = 10;
124   Объявляет — int32 Iterations = 0;
125   Тело цикла — do
127     Объявляет — const FVector MidDimensions = (Dimensions + SafeDimensions) / 2;
128     Объявляет — const int64 MidNumBricks = CalculateNumBricks(MidDimensions, Extents);
130     Если (MidNumBricks > NumBricksLimit)
132       Записывает в Dimensions значение MidDimensions
133       Записывает в NumBricks значение MidNumBricks
135     Иначе
137       Записывает в SafeDimensions значение MidDimensions
138       Записывает в SafeNumBricks значение MidNumBricks
125   Условие продолжения — (++Iterations < IterationsMax)
142   Записывает в Dimensions значение SafeDimensions
143   Записывает в NumBricks значение SafeNumBricks
145   Вызывает UE_LOGF(LogFractureTool, Warning, "Brick Fracture: Current brick dimensions of %f x %f x %f would result in %lld bricks. " "Reduced brick dimensions to %f x %f x %f resulting in %lld bricks to stay within maximum number of %lld bricks.", BrickSettings->BrickLength, BrickSettings->BrickDepth, BrickSettings->BrickHeight, InputNumBricks, Dimensions.X, Dimensions.Y, Dimensions.Z, NumBricks, NumBricksLimit)
151 Возвращает Dimensions
```

<a id="sym-218931"></a>

## UFractureToolBrick::GenerateBrickTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 155 · function

```
void UFractureToolBrick::GenerateBrickTransforms(const FBox & Bounds)
```

AST · строки 155–162

```
157 Вызывает FFractureEngineFracturing::GenerateBrickTransforms(Bounds, BrickTransforms, static_cast<EFractureBrickBondEnum>(BrickSettings->Bond), BrickSettings->BrickLength, BrickSettings->BrickHeight, BrickSettings->BrickDepth, Edges)
```

<a id="sym-218932"></a>

## UFractureToolBrick::UpdateBrickTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 164 · function

```
void UFractureToolBrick::UpdateBrickTransforms()
```

AST · строки 164–186

```
166 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
168 Вызывает ClearVisualizations()
170 Перебор — for (const FFractureToolContext& FractureContext : FractureContexts)
172   Если (!FractureContext.GetBounds().IsValid)
174     Переходит к следующей итерации — continue;
176   Объявляет — int32 CollectionIdx = VisualizedCollections.Emplace(FractureContext.GetGeometryCollectionComponent());
177   Объявляет — int32 BoneIdx = FractureContext.GetSelection().Num() == 1 ? FractureContext.GetSelection()[0] : INDEX_NONE;
178   Вызывает BricksMappings.AddMapping(CollectionIdx, BoneIdx, BrickTransforms.Num())
179   Вызывает EdgesMappings.AddMapping(CollectionIdx, BoneIdx, Edges.Num())
181   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
183   Объявляет — const FBox Bounds = FractureContext.GetWorldBounds();
184   Вызывает GenerateBrickTransforms(Bounds)
```

<a id="sym-218933"></a>

## UFractureToolBrick::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 188 · function

```
void UFractureToolBrick::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

Передаёт управление UpdateBrickTransforms без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает UpdateBrickTransforms()
```

<a id="sym-218934"></a>

## UFractureToolBrick::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 193 · function

```
void UFractureToolBrick::FractureContextChanged()
```

AST · строки 193–197

```
195 Вызывает UpdateDefaultRandomSeed()
196 Вызывает UpdateBrickTransforms()
```

<a id="sym-218935"></a>

## UFractureToolBrick::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 199 · function

```
void UFractureToolBrick::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 199–219

```
201 Если (CutterSettings->bDrawSites)
203   Вызывает EnumerateVisualizationMapping(BricksMappings, BrickTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { const FTransform& Transform = BrickTransforms[Idx]; PDI->DrawPoint(Transform.GetLocation() + ExplodedVector, FLinearColor::Green, 4.f, SDPG_Foreground); })
210 Если (CutterSettings->bDrawDiagram)
212   Вызывает PDI->AddReserveLines(SDPG_Foreground, Edges.Num(), false, false)
213   Вызывает EnumerateVisualizationMapping(EdgesMappings, Edges.Num(), [&](int32 Idx, FVector ExplodedVector) { PDI->DrawLine(Edges[Idx].Get<0>() + ExplodedVector, Edges[Idx].Get<1>() + ExplodedVector, FLinearColor(255, 0, 0), SDPG_Foreground); })
```

<a id="sym-218936"></a>

## UFractureToolBrick::Render::__anona6978f090102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 204 · function

```
UFractureToolBrick::Render::__anona6978f090102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 204–207

```
203 Захват лямбды — [&]
205 Объявляет — const FTransform& Transform = BrickTransforms[Idx];
206 Вызывает PDI->DrawPoint(Transform.GetLocation() + ExplodedVector, FLinearColor::Green, 4.f, SDPG_Foreground)
```

<a id="sym-218937"></a>

## UFractureToolBrick::Render::__anona6978f090202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 214 · function

```
UFractureToolBrick::Render::__anona6978f090202(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&]
215 Вызывает PDI->DrawLine(Edges[Idx].Get<0>() + ExplodedVector, Edges[Idx].Get<1>() + ExplodedVector, FLinearColor(255, 0, 0), SDPG_Foreground)
```

<a id="sym-218938"></a>

## UFractureToolBrick::AddBoxEdges

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 221 · function

```
void UFractureToolBrick::AddBoxEdges(const FVector & Min,const FVector & Max)
```

AST · строки 221–237

```
223 Вызывает Edges.Emplace(MakeTuple(Min, FVector(Min.X, Max.Y, Min.Z)))
224 Вызывает Edges.Emplace(MakeTuple(Min, FVector(Min.X, Min.Y, Max.Z)))
225 Вызывает Edges.Emplace(MakeTuple(FVector(Min.X, Max.Y, Max.Z), FVector(Min.X, Max.Y, Min.Z)))
226 Вызывает Edges.Emplace(MakeTuple(FVector(Min.X, Max.Y, Max.Z), FVector(Min.X, Min.Y, Max.Z)))
228 Вызывает Edges.Emplace(MakeTuple(FVector(Max.X, Min.Y, Min.Z), FVector(Max.X, Max.Y, Min.Z)))
229 Вызывает Edges.Emplace(MakeTuple(FVector(Max.X, Min.Y, Min.Z), FVector(Max.X, Min.Y, Max.Z)))
230 Вызывает Edges.Emplace(MakeTuple(Max, FVector(Max.X, Max.Y, Min.Z)))
231 Вызывает Edges.Emplace(MakeTuple(Max, FVector(Max.X, Min.Y, Max.Z)))
233 Вызывает Edges.Emplace(MakeTuple(Min, FVector(Max.X, Min.Y, Min.Z)))
234 Вызывает Edges.Emplace(MakeTuple(FVector(Min.X, Min.Y, Max.Z), FVector(Max.X, Min.Y, Max.Z)))
235 Вызывает Edges.Emplace(MakeTuple(FVector(Min.X, Max.Y, Min.Z), FVector(Max.X, Max.Y, Min.Z)))
236 Вызывает Edges.Emplace(MakeTuple(FVector(Min.X, Max.Y, Max.Z), Max))
```

<a id="sym-218939"></a>

## FCellsFractureOp::FCellsFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 242 · function

```
FCellsFractureOp::FCellsFractureOp(const FGeometryCollection & SourceCollection)
```

AST · строки 242–243

```
242 Инициализирует — : FGeometryCollectionFractureOperator(SourceCollection)
243 Пустое тело функции.
```

<a id="sym-218940"></a>

## FCellsFractureOp::~FCellsFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 245 · prototype

```
FCellsFractureOp::~FCellsFractureOp()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-218941"></a>

## FCellsFractureOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 259 · function

```
void FCellsFractureOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 259–269

```
261 Если (Progress && Progress->Cancelled())
263   Завершает вызов без значения
266 Записывает в ResultGeometryIndex значение CutMultipleWithPlanarCells(Cells, *CollectionCopy, Selection, Grout, PointSpacing, Seed, Transform, true, true, Progress, CellsOrigin, FIslandSplitSettings(bSplitIslands, CloseVertexDistance, VertexToSurfaceBridgeDistance))
268 Вызывает SetResult(MoveTemp(CollectionCopy))
```

<a id="sym-218942"></a>

## UFractureToolBrick::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.cpp, строка 272 · function

```
int32 UFractureToolBrick::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 272–332

```
274 Если (FractureContext.IsValid())
276   Вызывает BrickTransforms.Empty()
278   Объявляет — const FBox Bounds = FractureContext.GetWorldBounds();
279   Вызывает GenerateBrickTransforms(Bounds)
285   Объявляет — const FVector BrickDimensions = FractureToolBrickLocals::GetBrickDimensions(BrickSettings, Bounds.Max - Bounds.Min);
286   Объявляет — const FVector BrickHalfDimensions(BrickDimensions * 0.5);
288   Объявляет — const FQuat HeaderRotation(FVector::UpVector, 1.5708);
290   Объявляет — TArray<FBox> BricksToCut;
293   Объявляет — const float MinDim = FMath::Min3(BrickHalfDimensions.X, BrickHalfDimensions.Y, BrickHalfDimensions.Z);
294   Объявляет — const float HalfGrout = FMath::Clamp(0.5f * CutterSettings->Grout, 0, MinDim * 0.98f);
295   Объявляет — const FVector HalfBrick(BrickHalfDimensions - HalfGrout);
296   Объявляет — const FBox BrickBox(-HalfBrick, HalfBrick);
298   Объявляет — FTransform ContextTransform = FractureContext.GetTransform();
299   Объявляет — FVector Origin = ContextTransform.GetTranslation();
301   Перебор — for (const FTransform& Trans : BrickTransforms)
303     Объявляет — FTransform ToApply = Trans * FTransform(-Origin);
304     Вызывает BricksToCut.Add(BrickBox.TransformBy(ToApply))
307   Объявляет — TUniquePtr<FCellsFractureOp> BrickOp = MakeUnique<FCellsFractureOp>(*(FractureContext.GetGeometryCollection()));
308   Записывает в BrickOp->Selection значение FractureContext.GetSelection()
309   Записывает в BrickOp->Grout значение 0
310   Записывает в BrickOp->PointSpacing значение CollisionSettings->GetPointSpacing()
311   Записывает в BrickOp->bSplitIslands значение CutterSettings->bSplitIslands
312   Записывает в BrickOp->CloseVertexDistance значение CutterSettings->CloseVertexDistance
313   Записывает в BrickOp->VertexToSurfaceBridgeDistance значение CutterSettings->VertexToSurfaceBridgeDistance
314   Объявляет — const bool bBricksAreTouching = CutterSettings->Grout <= UE_KINDA_SMALL_NUMBER;
315   Записывает в BrickOp->Cells значение FPlanarCells(BricksToCut, bBricksAreTouching)
316   Если (CutterSettings->Amplitude > 0.0f)
318     Объявляет — FNoiseSettings Settings;
319     Вызывает CutterSettings->TransferNoiseSettings(Settings)
320     Записывает в BrickOp->Cells.InternalSurfaceMaterials.NoiseSettings значение Settings
322   Записывает в BrickOp->Seed значение FractureContext.GetSeed()
323   Записывает в BrickOp->Transform значение FractureContext.GetTransform()
324   Записывает в BrickOp->CellsOrigin значение Origin
326   Объявляет — int Result = RunCancellableGeometryCollectionOp<FCellsFractureOp>(*(FractureContext.GetGeometryCollection()), MoveTemp(BrickOp), LOCTEXT("ComputingBrickFractureMessage", "Computing Brick Fracture"));
328   Возвращает Result
331 Возвращает INDEX_NONE
```

<a id="sym-218943"></a>

## UFractureBrickSettings::UFractureBrickSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 46 · function

```
UFractureBrickSettings::UFractureBrickSettings(const FObjectInitializer & ObjInit)
```

AST · строки 46–52

```
47 Инициализирует — : Super(ObjInit) , Bond(EFractureBrickBond::Stretcher) , BrickLength(194.f) , BrickHeight(57.f) , BrickDepth(92.f)
52 Пустое тело функции.
```

<a id="sym-218944"></a>

## UFractureToolBrick::UFractureToolBrick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 86 · prototype

```
UFractureToolBrick::UFractureToolBrick(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218923)

<a id="sym-218945"></a>

## UFractureToolBrick::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 89 · prototype

```
FText UFractureToolBrick::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218924)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-218946"></a>

## UFractureToolBrick::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 90 · prototype

```
FText UFractureToolBrick::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218925)

<a id="sym-218947"></a>

## UFractureToolBrick::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 91 · prototype

```
FSlateIcon UFractureToolBrick::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218926)

<a id="sym-218948"></a>

## UFractureToolBrick::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 92 · prototype

```
void UFractureToolBrick::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218927)

<a id="sym-218949"></a>

## UFractureToolBrick::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 93 · prototype

```
TArray<UObject * > UFractureToolBrick::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218928)

<a id="sym-218950"></a>

## UFractureToolBrick::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 94 · prototype

```
void UFractureToolBrick::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218933)

<a id="sym-218951"></a>

## UFractureToolBrick::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 95 · prototype

```
void UFractureToolBrick::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0219.md#sym-218934)

<a id="sym-218952"></a>

## UFractureToolBrick::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 96 · prototype

```
void UFractureToolBrick::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0219.md#sym-218935)

<a id="sym-218953"></a>

## UFractureToolBrick::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 97 · prototype

```
int32 UFractureToolBrick::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218942)

<a id="sym-218954"></a>

## UFractureToolBrick::GenerateBrickTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 99 · prototype

```
void UFractureToolBrick::GenerateBrickTransforms(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-0219.md#sym-218931)

<a id="sym-218955"></a>

## UFractureToolBrick::ConfigureCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 101 · function

```
void UFractureToolBrick::ConfigureCutterSettings()
```

AST · строки 101–105

```
103 Записывает в CutterSettings->bGroupFractureToggleEnabled значение true
104 Записывает в CutterSettings->bNoisePreviewToggleEnabled значение false
```

<a id="sym-218956"></a>

## UFractureToolBrick::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 108 · function

```
void UFractureToolBrick::ClearVisualizations()
```

AST · строки 108–116

```
110 Вызывает Super::ClearVisualizations()
111 Вызывает BrickTransforms.Empty()
112 Вызывает Edges.Empty()
113 Вызывает Boxes.Empty()
114 Вызывает BricksMappings.Empty()
115 Вызывает EdgesMappings.Empty()
```

<a id="sym-218957"></a>

## UFractureToolBrick::AddBoxEdges

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 122 · prototype

```
void UFractureToolBrick::AddBoxEdges(const FVector & Min,const FVector & Max)
```

[Разбор связанной реализации](symbols-0219.md#sym-218938)

<a id="sym-218958"></a>

## UFractureToolBrick::UpdateBrickTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolBrick.h, строка 124 · prototype

```
void UFractureToolBrick::UpdateBrickTransforms()
```

[Разбор связанной реализации](symbols-0219.md#sym-218932)

<a id="sym-218959"></a>

## UFractureToolClusterCutter::UFractureToolClusterCutter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 13 · function

```
UFractureToolClusterCutter::UFractureToolClusterCutter(const FObjectInitializer & ObjInit)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjInit)
16 Записывает в ClusterSettings значение NewObject<UFractureClusterCutterSettings>(GetTransientPackage(), UFractureClusterCutterSettings::StaticClass())
17 Записывает в ClusterSettings->OwnerTool значение this
```

<a id="sym-218960"></a>

## UFractureToolClusterCutter::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 20 · function

```
FText UFractureToolClusterCutter::GetDisplayText() const
```

AST · строки 20–23

```
22 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolCluster", "Cluster Voronoi Fracture"))
```

<a id="sym-218961"></a>

## UFractureToolClusterCutter::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 25 · function

```
FText UFractureToolClusterCutter::GetTooltipText() const
```

AST · строки 25–28

```
27 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolClusterTooltip", "Cluster Voronoi Fracture creates additional points around a base Voronoi pattern, creating more variation.  Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-218962"></a>

## UFractureToolClusterCutter::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 30 · function

```
FSlateIcon UFractureToolClusterCutter::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Clustered". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Clustered")
```

<a id="sym-218963"></a>

## UFractureToolClusterCutter::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 35 · function

```
void UFractureToolClusterCutter::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 35–39

```
37 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Clustered", "Cluster", "Fracture using a Voronoi diagram with a 'clustered' pattern, creating varied fracture density across the shape.", EUserInterfaceActionType::ToggleButton, FInputChord() )
38 Записывает в BindingContext->Clustered значение UICommandInfo
```

<a id="sym-218964"></a>

## UFractureToolClusterCutter::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 41 · function

```
TArray<UObject * > UFractureToolClusterCutter::GetSettingsObjects() const
```

AST · строки 41–48

```
43 Объявляет — TArray<UObject*> ReturnSettings;
44 Вызывает ReturnSettings.Add(ClusterSettings)
45 Вызывает ReturnSettings.Add(CutterSettings)
46 Вызывает ReturnSettings.Add(CollisionSettings)
47 Возвращает ReturnSettings
```

<a id="sym-218965"></a>

## UFractureToolClusterCutter::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.cpp, строка 50 · function

```
void UFractureToolClusterCutter::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

AST · строки 50–79

```
52 Объявляет — FRandomStream RandStream(Context.GetSeed());
53 Объявляет — const int32 SiteCount = RandStream.RandRange(ClusterSettings->NumberClustersMin, ClusterSettings->NumberClustersMax);
55 Объявляет — FBox Bounds = Context.GetWorldBounds();
56 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
58 Объявляет — TArray<FVector> CenterSites;
60 Вызывает Sites.Reserve(Sites.Num() + SiteCount)
61 Цикл — for (int32 ii = 0; ii < SiteCount; ++ii)
63   Вызывает CenterSites.Emplace(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
66 Цикл — for (int32 kk = 0, nk = CenterSites.Num(); kk < nk; ++kk)
68   Объявляет — const int32 SubSiteCount = RandStream.RandRange(ClusterSettings->SitesPerClusterMin, ClusterSettings->SitesPerClusterMax);
70   Цикл — for (int32 ii = 0; ii < SubSiteCount; ++ii)
72     Объявляет — FVector V(RandStream.VRand());
73     Вызывает V.Normalize()
74     Обновляет V операцией *= с ClusterSettings->ClusterRadiusOffset + (RandStream.FRandRange(ClusterSettings->ClusterRadiusFractionMin, ClusterSettings->ClusterRadiusFractionMax) * Bounds.GetExtent().GetAbsMax())
75     Обновляет V операцией += с CenterSites[kk]
76     Вызывает Sites.Emplace(V)
```

<a id="sym-218966"></a>

## UFractureClusterCutterSettings::UFractureClusterCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 18 · function

```
UFractureClusterCutterSettings::UFractureClusterCutterSettings(const FObjectInitializer & ObjInit)
```

AST · строки 18–27

```
19 Инициализирует — : Super(ObjInit) , NumberClustersMin(8) , NumberClustersMax(8) , SitesPerClusterMin(2) , SitesPerClusterMax(30) , ClusterRadiusFractionMin(0.1f) , ClusterRadiusFractionMax(0.2f) , ClusterRadiusOffset(0.0f)
27 Пустое тело функции.
```

<a id="sym-218967"></a>

## UFractureToolClusterCutter::UFractureToolClusterCutter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 71 · prototype

```
UFractureToolClusterCutter::UFractureToolClusterCutter(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218959)

<a id="sym-218968"></a>

## UFractureToolClusterCutter::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 74 · prototype

```
FText UFractureToolClusterCutter::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218960)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-218969"></a>

## UFractureToolClusterCutter::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 75 · prototype

```
FText UFractureToolClusterCutter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218961)

<a id="sym-218970"></a>

## UFractureToolClusterCutter::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 76 · prototype

```
FSlateIcon UFractureToolClusterCutter::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218962)

<a id="sym-218971"></a>

## UFractureToolClusterCutter::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 77 · prototype

```
TArray<UObject * > UFractureToolClusterCutter::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218964)

<a id="sym-218972"></a>

## UFractureToolClusterCutter::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 79 · prototype

```
void UFractureToolClusterCutter::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218963)

<a id="sym-218973"></a>

## UFractureToolClusterCutter::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterCutter.h, строка 86 · prototype

```
void UFractureToolClusterCutter::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

[Разбор связанной реализации](symbols-0219.md#sym-218965)

<a id="sym-218974"></a>

## UFractureToolClusterMagnet::UFractureToolClusterMagnet

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 30 · function

```
UFractureToolClusterMagnet::UFractureToolClusterMagnet(const FObjectInitializer & ObjInit)
```

AST · строки 30–35

```
31 Инициализирует — : Super(ObjInit)
33 Записывает в ClusterMagnetSettings значение NewObject<UFractureClusterMagnetSettings>(GetTransientPackage(), UFractureClusterMagnetSettings::StaticClass())
34 Записывает в ClusterMagnetSettings->OwnerTool значение this
```

<a id="sym-218975"></a>

## UFractureToolClusterMagnet::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 38 · function

```
FText UFractureToolClusterMagnet::GetDisplayText() const
```

AST · строки 38–41

```
40 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolClusterMagnet", "Magnet"))
```

<a id="sym-218976"></a>

## UFractureToolClusterMagnet::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 44 · function

```
FText UFractureToolClusterMagnet::GetTooltipText() const
```

AST · строки 44–47

```
46 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolClusterMagnetToolTip", "Builds clusters by grouping the selected bones with their adjacent, neighboring bones. Can iteratively expand to a larger set of neighbors-of-neighbors."))
```

<a id="sym-218977"></a>

## UFractureToolClusterMagnet::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 49 · function

```
FText UFractureToolClusterMagnet::GetApplyText() const
```

AST · строки 49–52

```
51 Возвращает FText(NSLOCTEXT("Fracture", "ExecuteClusterMagnet", "Cluster Magnet"))
```

<a id="sym-218978"></a>

## UFractureToolClusterMagnet::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 54 · function

```
FSlateIcon UFractureToolClusterMagnet::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.ClusterMagnet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.ClusterMagnet")
```

<a id="sym-218979"></a>

## UFractureToolClusterMagnet::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 60 · function

```
TArray<UObject * > UFractureToolClusterMagnet::GetSettingsObjects() const
```

AST · строки 60–65

```
62 Объявляет — TArray<UObject*> Settings;
63 Вызывает Settings.Add(ClusterMagnetSettings)
64 Возвращает Settings
```

<a id="sym-218980"></a>

## UFractureToolClusterMagnet::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 67 · function

```
void UFractureToolClusterMagnet::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 67–71

```
69 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "ClusterMagnet", "Magnet", "Builds clusters by grouping the selected bones with their adjacent, neighboring bones. Can iteratively expand to a larger set of neighbors-of-neighbors.", EUserInterfaceActionType::ToggleButton, FInputChord())
70 Записывает в BindingContext->ClusterMagnet значение UICommandInfo
```

<a id="sym-218981"></a>

## UFractureToolClusterMagnet::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.cpp, строка 74 · function

```
void UFractureToolClusterMagnet::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 74–103

```
76 Если (InToolkit.IsValid())
78   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
80   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
82   Перебор — for (FFractureToolContext& Context : Contexts)
84     Если (Context.GetGeometryCollection())
86       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
88       Объявляет — TArray<int32> Selection = Context.GetSelection();
89       Объявляет — int32 StartTransformCount = Context.GetGeometryCollection()->NumElements(FGeometryCollection::TransformGroup);
90       Вызывает FFractureEngineClustering::ClusterMagnet( *Context.GetGeometryCollection(), Selection, ClusterMagnetSettings->Iterations)
95       Вызывает Context.GenerateGuids(StartTransformCount)
97       Вызывает Refresh(Context, Toolkit)
101   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-218982"></a>

## UFractureClusterMagnetSettings::UFractureClusterMagnetSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 24 · function

```
UFractureClusterMagnetSettings::UFractureClusterMagnetSettings(const FObjectInitializer & ObjInit)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjInit) , Iterations(1)
27 Пустое тело функции.
```

<a id="sym-218983"></a>

## UFractureToolClusterMagnet::UFractureToolClusterMagnet

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 44 · prototype

```
UFractureToolClusterMagnet::UFractureToolClusterMagnet(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218974)

<a id="sym-218984"></a>

## UFractureToolClusterMagnet::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 47 · prototype

```
FText UFractureToolClusterMagnet::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218975)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-218985"></a>

## UFractureToolClusterMagnet::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 48 · prototype

```
FText UFractureToolClusterMagnet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218976)

<a id="sym-218986"></a>

## UFractureToolClusterMagnet::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 49 · prototype

```
FText UFractureToolClusterMagnet::GetApplyText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218977)

<a id="sym-218987"></a>

## UFractureToolClusterMagnet::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 50 · prototype

```
FSlateIcon UFractureToolClusterMagnet::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218978)

<a id="sym-218988"></a>

## UFractureToolClusterMagnet::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 51 · prototype

```
TArray<UObject * > UFractureToolClusterMagnet::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218979)

<a id="sym-218989"></a>

## UFractureToolClusterMagnet::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 52 · prototype

```
void UFractureToolClusterMagnet::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218980)

<a id="sym-218990"></a>

## UFractureToolClusterMagnet::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClusterMagnet.h, строка 54 · prototype

```
void UFractureToolClusterMagnet::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218981)

<a id="sym-218991"></a>

## UFractureToolFlattenAll::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 17 · function

```
FText UFractureToolFlattenAll::GetDisplayText() const
```

AST · строки 17–20

```
19 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolFlattenAll", "Flatten"))
```

<a id="sym-218992"></a>

## UFractureToolFlattenAll::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 22 · function

```
FText UFractureToolFlattenAll::GetTooltipText() const
```

AST · строки 22–25

```
24 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolFlattenAllTooltip", "Flattens all bones to level 1"))
```

<a id="sym-218993"></a>

## UFractureToolFlattenAll::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 27 · function

```
FSlateIcon UFractureToolFlattenAll::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Flatten". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Flatten")
```

<a id="sym-218994"></a>

## UFractureToolFlattenAll::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 32 · function

```
void UFractureToolFlattenAll::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 32–36

```
34 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Flatten", "Flatten", "Flattens all bones to level 1.", EUserInterfaceActionType::Button, FInputChord())
35 Записывает в BindingContext->Flatten значение UICommandInfo
```

<a id="sym-218995"></a>

## UFractureToolFlattenAll::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 38 · function

```
void UFractureToolFlattenAll::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 38–87

```
40 Если (InToolkit.IsValid())
42   Объявляет — FScopedTransaction Transaction(LOCTEXT("FlattenAll", "Flatten All"));
44   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
46   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
48   Перебор — for (FFractureToolContext& Context : Contexts)
50     Если (Context.GetGeometryCollection())
52       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
54       Если (!Context.GetGeometryCollection()->HasAttribute("Level", FGeometryCollection::TransformGroup))
56         Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(Edit.GetRestCollection()->GetGeometryCollection().Get(), -1)
58       Объявляет — const TManagedArray<int32>& Levels = Context.GetGeometryCollection()->GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
60       Вызывает Context.Sanitize()
61       Вызывает Context.FilterSelectionBySimulationType(FGeometryCollection::FST_Clustered)
63       Объявляет — int32 MaxClusterLevel = -1;
64       Перебор — for (int32 ClusterIndex : Context.GetSelection())
66         Объявляет — TArray<int32> LeafBones;
67         Записывает в MaxClusterLevel значение FMath::Max(MaxClusterLevel, Levels[ClusterIndex])
68         Вызывает FGeometryCollectionClusteringUtility::GetLeafBones(Context.GetGeometryCollection().Get(), ClusterIndex, true, LeafBones)
69         Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(Context.GetGeometryCollection().Get(), ClusterIndex, LeafBones)
73       Если (Toolkit->GetLevelViewValue() != -1 && MaxClusterLevel != -1)
75         Вызывает Toolkit->OnSetLevelViewValue(MaxClusterLevel + 1)
79       Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(Context.GetGeometryCollection().Get())
81       Вызывает Refresh(Context, Toolkit, true)
85   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-218996"></a>

## UFractureToolCluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 91 · function

```
FText UFractureToolCluster::GetDisplayText() const
```

AST · строки 91–94

```
93 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolCluster", "Cluster"))
```

<a id="sym-218997"></a>

## UFractureToolCluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 96 · function

```
FText UFractureToolCluster::GetTooltipText() const
```

AST · строки 96–99

```
98 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolClusterTooltip", "Clusters selected bones under a new parent."))
```

<a id="sym-218998"></a>

## UFractureToolCluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 101 · function

```
FSlateIcon UFractureToolCluster::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Cluster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Cluster")
```

<a id="sym-218999"></a>

## UFractureToolCluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 106 · function

```
void UFractureToolCluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 106–110

```
108 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Cluster", "Cluster", "Clusters selected bones under a new parent.", EUserInterfaceActionType::Button, FInputChord())
109 Записывает в BindingContext->Cluster значение UICommandInfo
```

<a id="sym-219000"></a>

## UFractureToolCluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 112 · function

```
void UFractureToolCluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 112–145

```
115 Если (InToolkit.IsValid())
117   Объявляет — FScopedTransaction Transaction(LOCTEXT("Cluster", "Cluster"));
119   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
121   Объявляет — int32 CurrentLevelView = Toolkit->GetLevelViewValue();
123   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
125   Перебор — for (FFractureToolContext& Context : Contexts)
127     Если (Context.GetGeometryCollection())
129       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
131       Если (FFractureEngineClustering::ClusterSelected(*Context.GetGeometryCollection(), Context.GetSelection()))
133         Вызывает Refresh(Context, Toolkit)
138   Если (CurrentLevelView != Toolkit->GetLevelViewValue())
140     Вызывает Toolkit->OnSetLevelViewValue(CurrentLevelView)
143   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

