# Записи 1283001–1284000

[По модулям](README.md) · [Предыдущий том](symbols-1283.md) · [Следующий том](symbols-1285.md)

<a id="sym-1283001"></a>

## FAnimNode_LinkedAnimLayer::OnInstanceChanged

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 58 · function

```
FSimpleMulticastDelegate & FAnimNode_LinkedAnimLayer::OnInstanceChanged()
```

Границы Ctags · строки 58–58

```
58 Возвращает OnInstanceChangedEvent
```

<a id="sym-1283002"></a>

## FAnimNode_LinkedAnimLayer::HandleObjectsReinstanced_Impl

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 59 · prototype

```
void FAnimNode_LinkedAnimLayer::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314362)

<a id="sym-1283003"></a>

## FAnimNode_LinkedAnimLayer::InitializeSelfLayer

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 63 · prototype

```
void FAnimNode_LinkedAnimLayer::InitializeSelfLayer(const UAnimInstance * SelfAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314357)

<a id="sym-1283004"></a>

## FAnimNode_LinkedAnimLayer::InitializeSourceProperties

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 66 · prototype

```
void FAnimNode_LinkedAnimLayer::InitializeSourceProperties(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314354)

Комментарий исходника

```
Initialize the source properties to copy from
```

<a id="sym-1283005"></a>

## FAnimNode_LinkedAnimLayer::CanTeardownLinkedInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 68 · prototype

```
bool FAnimNode_LinkedAnimLayer::CanTeardownLinkedInstance(const UAnimInstance * LinkedInstance) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314360)

<a id="sym-1283006"></a>

## FAnimNode_LinkedAnimLayer::CleanupSharedLinkedLayersData

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 71 · prototype

```
void FAnimNode_LinkedAnimLayer::CleanupSharedLinkedLayersData(const UAnimInstance * InOwningAnimInstance,UAnimInstance * InPreviousTargetInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314361)

Комментарий исходника

```
Cleanup Shared LinkedLayers Data associated with InPreviousTargetInstance
```

<a id="sym-1283007"></a>

## FAnimNode_LinkedAnimLayer::InitializeStatID

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 80 · prototype

```
void FAnimNode_LinkedAnimLayer::InitializeStatID()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314363)

<a id="sym-1283008"></a>

## FAnimNode_LinkedInputPose::FAnimNode_LinkedInputPose

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 20 · function

```
FAnimNode_LinkedInputPose::FAnimNode_LinkedInputPose()
```

AST · строки 20–28

```
21 Инициализирует — : Name(DefaultInputPoseName) , Graph(NAME_None) , bIsCachedInputPoseInitialized(false) , bIsOutputLinked(true) , OuterGraphNodeIndex(INDEX_NONE) , InputProxy(nullptr)
27 Пустое тело функции.
```

<a id="sym-1283009"></a>

## FAnimNode_LinkedInputPose::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 65 · prototype

```
void FAnimNode_LinkedInputPose::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314364)

<a id="sym-1283010"></a>

## FAnimNode_LinkedInputPose::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 66 · prototype

```
void FAnimNode_LinkedInputPose::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314365)

<a id="sym-1283011"></a>

## FAnimNode_LinkedInputPose::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 68 · prototype

```
void FAnimNode_LinkedInputPose::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314366)

<a id="sym-1283012"></a>

## FAnimNode_LinkedInputPose::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 69 · prototype

```
void FAnimNode_LinkedInputPose::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314367)

<a id="sym-1283013"></a>

## FAnimNode_LinkedInputPose::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 70 · prototype

```
void FAnimNode_LinkedInputPose::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314368)

<a id="sym-1283014"></a>

## FAnimNode_LinkedInputPose::DynamicLink

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 74 · prototype

```
void FAnimNode_LinkedInputPose::DynamicLink(FAnimInstanceProxy * InInputProxy,FPoseLinkBase * InPoseLink,int32 InOuterGraphNodeIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314369)

Комментарий исходника

```
Called by linked instance nodes to dynamically link this to an outer graph
```

<a id="sym-1283015"></a>

## FAnimNode_LinkedInputPose::DynamicUnlink

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedInputPose.h, строка 77 · prototype

```
void FAnimNode_LinkedInputPose::DynamicUnlink()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314370)

Комментарий исходника

```
Called by linked instance nodes to dynamically unlink this to an outer graph
```

<a id="sym-1283016"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetAnimAsset

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 19 · prototype

```
class:UAnimationAsset * FAnimNode_AssetPlayerRelevancyBase::GetAnimAsset() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314371)

Комментарий исходника

```
Get the animation asset associated with the node, derived classes should implement this
```

<a id="sym-1283017"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetAccumulatedTime

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 22 · prototype

```
float FAnimNode_AssetPlayerRelevancyBase::GetAccumulatedTime() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314372)

Комментарий исходника

```
Get the currently referenced time within the asset player node
```

<a id="sym-1283018"></a>

## FAnimNode_AssetPlayerRelevancyBase::SetAccumulatedTime

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 25 · prototype

```
void FAnimNode_AssetPlayerRelevancyBase::SetAccumulatedTime(float NewTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314373)

Комментарий исходника

```
Override the currently accumulated time
```

<a id="sym-1283019"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetCurrentAssetLength

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 28 · prototype

```
float FAnimNode_AssetPlayerRelevancyBase::GetCurrentAssetLength() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314374)

Комментарий исходника

```
Functions to report data to getters, this is required for all asset players (but can't be pure abstract because of struct instantiation generated code).
```

<a id="sym-1283020"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetCurrentAssetTime

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 29 · prototype

```
float FAnimNode_AssetPlayerRelevancyBase::GetCurrentAssetTime() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314375)

<a id="sym-1283021"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetCurrentAssetTimePlayRateAdjusted

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 30 · prototype

```
float FAnimNode_AssetPlayerRelevancyBase::GetCurrentAssetTimePlayRateAdjusted() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314376)

<a id="sym-1283022"></a>

## FAnimNode_AssetPlayerRelevancyBase::IsLooping

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 33 · prototype

```
bool FAnimNode_AssetPlayerRelevancyBase::IsLooping() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314377)

Комментарий исходника

```
Does this asset player loop back to the start when it reaches the end?
```

<a id="sym-1283023"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetIgnoreForRelevancyTest

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 36 · prototype

```
bool FAnimNode_AssetPlayerRelevancyBase::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314378)

Комментарий исходника

```
Check whether this node should be ignored when testing for relevancy in state machines
```

<a id="sym-1283024"></a>

## FAnimNode_AssetPlayerRelevancyBase::SetIgnoreForRelevancyTest

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 39 · prototype

```
bool FAnimNode_AssetPlayerRelevancyBase::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314379)

Комментарий исходника

```
Set whether this node should be ignored when testing for relevancy in state machines
```

<a id="sym-1283025"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetCachedBlendWeight

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 42 · prototype

```
float FAnimNode_AssetPlayerRelevancyBase::GetCachedBlendWeight() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314380)

Комментарий исходника

```
Get the last encountered blend weight for this node
```

<a id="sym-1283026"></a>

## FAnimNode_AssetPlayerRelevancyBase::ClearCachedBlendWeight

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 45 · prototype

```
void FAnimNode_AssetPlayerRelevancyBase::ClearCachedBlendWeight()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314381)

Комментарий исходника

```
Set the cached blendweight to zero
```

<a id="sym-1283027"></a>

## FAnimNode_AssetPlayerRelevancyBase::GetDeltaTimeRecord

Source/Runtime/Engine/Classes/Animation/AnimNode_RelevantAssetPlayerBase.h, строка 48 · prototype

```
const FDeltaTimeRecord * FAnimNode_AssetPlayerRelevancyBase::GetDeltaTimeRecord() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314382)

Комментарий исходника

```
Get the delta time record owned by this asset player (or null)
```

<a id="sym-1283028"></a>

## FAnimNode_Root::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 14 · prototype

```
FAnimNode_Root::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283029"></a>

## FAnimNode_Root::FAnimNode_Root

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 34 · prototype

```
FAnimNode_Root::FAnimNode_Root()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314383)

<a id="sym-1283030"></a>

## FAnimNode_Root::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 37 · prototype

```
void FAnimNode_Root::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314384)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283031"></a>

## FAnimNode_Root::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 38 · prototype

```
void FAnimNode_Root::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314385)

<a id="sym-1283032"></a>

## FAnimNode_Root::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 39 · prototype

```
void FAnimNode_Root::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314386)

<a id="sym-1283033"></a>

## FAnimNode_Root::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 40 · prototype

```
void FAnimNode_Root::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314387)

<a id="sym-1283034"></a>

## FAnimNode_Root::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 41 · prototype

```
void FAnimNode_Root::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314388)

<a id="sym-1283035"></a>

## FAnimNode_Root::SetName

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 46 · function

```
void FAnimNode_Root::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в Name значение InName
```

<a id="sym-1283036"></a>

## FAnimNode_Root::SetGroup

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 49 · function

```
void FAnimNode_Root::SetGroup(FName InGroup)
```

Выполняет присваивание LayerGroup из InGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в LayerGroup значение InGroup
```

<a id="sym-1283037"></a>

## FAnimNode_Root::GetName

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 54 · prototype

```
FName FAnimNode_Root::GetName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314389)

Комментарий исходника

```
Get the name of this root node, used to identify the output of this graph
```

<a id="sym-1283038"></a>

## FAnimNode_Root::GetGroup

Source/Runtime/Engine/Classes/Animation/AnimNode_Root.h, строка 57 · prototype

```
FName FAnimNode_Root::GetGroup() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314390)

Комментарий исходника

```
Get the group of this root node, used to group this output with others when used in a layer.
```

<a id="sym-1283039"></a>

## UE::Anim::FCachedPoseSkippedUpdateHandler::DECLARE_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 21 · prototype

```
UE::Anim::FCachedPoseSkippedUpdateHandler::DECLARE_ANIMGRAPH_MESSAGE(FCachedPoseSkippedUpdateHandler)
```

[Одноимённые определения макроса](macros.md#macro-227)

<a id="sym-1283040"></a>

## UE::Anim::FCachedPoseSkippedUpdateHandler::FCachedPoseSkippedUpdateHandler

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 24 · function

```
UE::Anim::FCachedPoseSkippedUpdateHandler::FCachedPoseSkippedUpdateHandler(TUniqueFunction<void (TArrayView<const FMessageStack>)> InFunction)
```

AST · строки 24–26

```
25 Инициализирует — : Function(MoveTemp(InFunction))
26 Пустое тело функции.
```

<a id="sym-1283041"></a>

## UE::Anim::FCachedPoseSkippedUpdateHandler::OnUpdatesSkipped

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 29 · function

```
void UE::Anim::FCachedPoseSkippedUpdateHandler::OnUpdatesSkipped(TArrayView<const FMessageStack> InSkippedUpdates)
```

Передаёт управление Function с аргументами InSkippedUpdates. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает Function(InSkippedUpdates)
```

<a id="sym-1283042"></a>

## UE::Anim::FCachedPoseScope::FCachedPoseScope

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 39 · prototype

```
UE::Anim::FCachedPoseScope::FCachedPoseScope()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314394)

<a id="sym-1283043"></a>

## UE::Anim::FCachedPoseScope::~FCachedPoseScope

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 40 · prototype

```
UE::Anim::FCachedPoseScope::~FCachedPoseScope()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314395)

<a id="sym-1283044"></a>

## FAnimNode_SaveCachedPose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 48 · prototype

```
FAnimNode_SaveCachedPose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283045"></a>

## FAnimNode_SaveCachedPose::FCachedUpdateContext::FCachedUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 62 · prototype

```
FAnimNode_SaveCachedPose::FCachedUpdateContext::FCachedUpdateContext()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283046"></a>

## FAnimNode_SaveCachedPose::FCachedUpdateContext::~FCachedUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 63 · prototype

```
FAnimNode_SaveCachedPose::FCachedUpdateContext::~FCachedUpdateContext()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283047"></a>

## FAnimNode_SaveCachedPose::FCachedUpdateContext::FCachedUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 64 · prototype

```
FAnimNode_SaveCachedPose::FCachedUpdateContext::FCachedUpdateContext(FCachedUpdateContext &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283048"></a>

## FAnimNode_SaveCachedPose::FCachedUpdateContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 65 · prototype

```
FCachedUpdateContext & FAnimNode_SaveCachedPose::FCachedUpdateContext::operator =(FCachedUpdateContext &&)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1283049"></a>

## FAnimNode_SaveCachedPose::FCachedUpdateContext::FCachedUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 67 · prototype

```
FAnimNode_SaveCachedPose::FCachedUpdateContext::FCachedUpdateContext(FCachedUpdateContext &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1283050"></a>

## FAnimNode_SaveCachedPose::FCachedUpdateContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 68 · prototype

```
FCachedUpdateContext & FAnimNode_SaveCachedPose::FCachedUpdateContext::operator =(const FCachedUpdateContext &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1283051"></a>

## FAnimNode_SaveCachedPose::FAnimNode_SaveCachedPose

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 82 · prototype

```
FAnimNode_SaveCachedPose::FAnimNode_SaveCachedPose()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314396)

<a id="sym-1283052"></a>

## FAnimNode_SaveCachedPose::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 85 · prototype

```
void FAnimNode_SaveCachedPose::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314397)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283053"></a>

## FAnimNode_SaveCachedPose::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 86 · prototype

```
void FAnimNode_SaveCachedPose::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314398)

<a id="sym-1283054"></a>

## FAnimNode_SaveCachedPose::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 87 · prototype

```
void FAnimNode_SaveCachedPose::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314399)

<a id="sym-1283055"></a>

## FAnimNode_SaveCachedPose::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 88 · prototype

```
void FAnimNode_SaveCachedPose::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314400)

<a id="sym-1283056"></a>

## FAnimNode_SaveCachedPose::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 89 · prototype

```
void FAnimNode_SaveCachedPose::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314401)

<a id="sym-1283057"></a>

## FAnimNode_SaveCachedPose::PostGraphUpdate

Source/Runtime/Engine/Classes/Animation/AnimNode_SaveCachedPose.h, строка 92 · prototype

```
void FAnimNode_SaveCachedPose::PostGraphUpdate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314402)

<a id="sym-1283058"></a>

## FAnimNode_SequencePlayerBase::GetCurrentAssetTime

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 26 · prototype

```
float FAnimNode_SequencePlayerBase::GetCurrentAssetTime() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314404)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-1283059"></a>

## FAnimNode_SequencePlayerBase::GetCurrentAssetTimePlayRateAdjusted

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 27 · prototype

```
float FAnimNode_SequencePlayerBase::GetCurrentAssetTimePlayRateAdjusted() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314405)

<a id="sym-1283060"></a>

## FAnimNode_SequencePlayerBase::GetCurrentAssetLength

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 28 · prototype

```
float FAnimNode_SequencePlayerBase::GetCurrentAssetLength() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314406)

<a id="sym-1283061"></a>

## FAnimNode_SequencePlayerBase::GetAnimAsset

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 29 · function

```
UAnimationAsset * FAnimNode_SequencePlayerBase::GetAnimAsset() const
```

Возвращает результат GetSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает GetSequence()
```

<a id="sym-1283062"></a>

## FAnimNode_SequencePlayerBase::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 33 · prototype

```
void FAnimNode_SequencePlayerBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314407)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283063"></a>

## FAnimNode_SequencePlayerBase::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 34 · prototype

```
void FAnimNode_SequencePlayerBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314408)

<a id="sym-1283064"></a>

## FAnimNode_SequencePlayerBase::UpdateAssetPlayer

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 35 · prototype

```
void FAnimNode_SequencePlayerBase::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314409)

<a id="sym-1283065"></a>

## FAnimNode_SequencePlayerBase::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 36 · prototype

```
void FAnimNode_SequencePlayerBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314410)

<a id="sym-1283066"></a>

## FAnimNode_SequencePlayerBase::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 37 · prototype

```
void FAnimNode_SequencePlayerBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314411)

<a id="sym-1283067"></a>

## FAnimNode_SequencePlayerBase::GetTimeFromEnd

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 40 · prototype

```
float FAnimNode_SequencePlayerBase::GetTimeFromEnd(float CurrentNodeTime) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314412)

<a id="sym-1283068"></a>

## FAnimNode_SequencePlayerBase::GetEffectiveStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 41 · prototype

```
float FAnimNode_SequencePlayerBase::GetEffectiveStartPosition(const FAnimationBaseContext & Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314413)

<a id="sym-1283069"></a>

## FAnimNode_SequencePlayerBase::GetSequence

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 44 · function

```
UAnimSequenceBase * FAnimNode_SequencePlayerBase::GetSequence() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1283070"></a>

## FAnimNode_SequencePlayerBase::SetSequence

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 48 · function

```
bool FAnimNode_SequencePlayerBase::SetSequence(UAnimSequenceBase * InSequence)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1283071"></a>

## FAnimNode_SequencePlayerBase::SetLoopAnimation

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 51 · function

```
bool FAnimNode_SequencePlayerBase::SetLoopAnimation(bool bInLoopAnimation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1283072"></a>

## FAnimNode_SequencePlayerBase::GetPlayRateBasis

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 55 · function

```
float FAnimNode_SequencePlayerBase::GetPlayRateBasis() const
```

AST · строки 55–55

```
55 Возвращает 1.0f
```

<a id="sym-1283073"></a>

## FAnimNode_SequencePlayerBase::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 58 · function

```
float FAnimNode_SequencePlayerBase::GetPlayRate() const
```

AST · строки 58–58

```
58 Возвращает 1.0f
```

<a id="sym-1283074"></a>

## FAnimNode_SequencePlayerBase::GetPlayRateScaleBiasClampConstants

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 62 · function

```
const FInputScaleBiasClampConstants & FAnimNode_SequencePlayerBase::GetPlayRateScaleBiasClampConstants() const
```

Границы Ctags · строки 62–62

```
62 Объявляет — static FInputScaleBiasClampConstants Dummy;
62 Возвращает Dummy
```

<a id="sym-1283075"></a>

## FAnimNode_SequencePlayerBase::GetStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 65 · function

```
float FAnimNode_SequencePlayerBase::GetStartPosition() const
```

AST · строки 65–65

```
65 Возвращает 0.0f
```

<a id="sym-1283076"></a>

## FAnimNode_SequencePlayerBase::GetStartFromMatchingPose

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 68 · function

```
bool FAnimNode_SequencePlayerBase::GetStartFromMatchingPose() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1283077"></a>

## FAnimNode_SequencePlayerBase::SetStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 72 · function

```
bool FAnimNode_SequencePlayerBase::SetStartPosition(float InStartPosition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-1283078"></a>

## FAnimNode_SequencePlayerBase::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 76 · function

```
bool FAnimNode_SequencePlayerBase::SetPlayRate(float InPlayRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1283079"></a>

## FAnimNode_SequencePlayer::SetSequence

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 147 · prototype

```
bool FAnimNode_SequencePlayer::SetSequence(UAnimSequenceBase * InSequence)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314414)

Комментарий исходника

```
FAnimNode_SequencePlayerBase interface
```

<a id="sym-1283080"></a>

## FAnimNode_SequencePlayer::SetLoopAnimation

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 148 · prototype

```
bool FAnimNode_SequencePlayer::SetLoopAnimation(bool bInLoopAnimation)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314415)

<a id="sym-1283081"></a>

## FAnimNode_SequencePlayer::GetSequence

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 149 · prototype

```
UAnimSequenceBase * FAnimNode_SequencePlayer::GetSequence() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314416)

<a id="sym-1283082"></a>

## FAnimNode_SequencePlayer::GetPlayRateBasis

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 150 · prototype

```
float FAnimNode_SequencePlayer::GetPlayRateBasis() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314417)

<a id="sym-1283083"></a>

## FAnimNode_SequencePlayer::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 151 · prototype

```
float FAnimNode_SequencePlayer::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314418)

<a id="sym-1283084"></a>

## FAnimNode_SequencePlayer::GetPlayRateScaleBiasClampConstants

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 152 · prototype

```
const FInputScaleBiasClampConstants & FAnimNode_SequencePlayer::GetPlayRateScaleBiasClampConstants() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314419)

<a id="sym-1283085"></a>

## FAnimNode_SequencePlayer::GetStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 153 · prototype

```
float FAnimNode_SequencePlayer::GetStartPosition() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314420)

<a id="sym-1283086"></a>

## FAnimNode_SequencePlayer::GetStartFromMatchingPose

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 154 · prototype

```
bool FAnimNode_SequencePlayer::GetStartFromMatchingPose() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314422)

<a id="sym-1283087"></a>

## FAnimNode_SequencePlayer::SetStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 155 · prototype

```
bool FAnimNode_SequencePlayer::SetStartPosition(float InStartPosition)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314433)

<a id="sym-1283088"></a>

## FAnimNode_SequencePlayer::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 156 · prototype

```
bool FAnimNode_SequencePlayer::SetPlayRate(float InPlayRate)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314434)

<a id="sym-1283089"></a>

## FAnimNode_SequencePlayer::GetGroupName

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 159 · prototype

```
FName FAnimNode_SequencePlayer::GetGroupName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314423)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-1283090"></a>

## FAnimNode_SequencePlayer::GetGroupRole

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 160 · prototype

```
EAnimGroupRole::Type FAnimNode_SequencePlayer::GetGroupRole() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314424)

<a id="sym-1283091"></a>

## FAnimNode_SequencePlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 161 · prototype

```
bool FAnimNode_SequencePlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314425)

<a id="sym-1283092"></a>

## FAnimNode_SequencePlayer::GetGroupMethod

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 162 · prototype

```
EAnimSyncMethod FAnimNode_SequencePlayer::GetGroupMethod() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314426)

<a id="sym-1283093"></a>

## FAnimNode_SequencePlayer::IsLooping

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 163 · prototype

```
bool FAnimNode_SequencePlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314421)

<a id="sym-1283094"></a>

## FAnimNode_SequencePlayer::GetIgnoreForRelevancyTest

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 164 · prototype

```
bool FAnimNode_SequencePlayer::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314427)

<a id="sym-1283095"></a>

## FAnimNode_SequencePlayer::SetGroupName

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 165 · prototype

```
bool FAnimNode_SequencePlayer::SetGroupName(FName InGroupName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314428)

<a id="sym-1283096"></a>

## FAnimNode_SequencePlayer::SetGroupRole

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 166 · prototype

```
bool FAnimNode_SequencePlayer::SetGroupRole(EAnimGroupRole::Type InRole)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314429)

<a id="sym-1283097"></a>

## FAnimNode_SequencePlayer::SetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 167 · prototype

```
bool FAnimNode_SequencePlayer::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314430)

<a id="sym-1283098"></a>

## FAnimNode_SequencePlayer::SetGroupMethod

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 168 · prototype

```
bool FAnimNode_SequencePlayer::SetGroupMethod(EAnimSyncMethod InMethod)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314431)

<a id="sym-1283099"></a>

## FAnimNode_SequencePlayer::SetIgnoreForRelevancyTest

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 169 · prototype

```
bool FAnimNode_SequencePlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314432)

<a id="sym-1283100"></a>

## FAnimNode_SequencePlayer_Standalone::SetSequence

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 231 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetSequence(UAnimSequenceBase * InSequence)
```

AST · строки 231–231

```
231 Записывает в Sequence значение InSequence
231 Возвращает true
```

<a id="sym-1283101"></a>

## FAnimNode_SequencePlayer_Standalone::SetLoopAnimation

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 232 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetLoopAnimation(bool bInLoopAnimation)
```

AST · строки 232–232

```
232 Записывает в bLoopAnimation значение bInLoopAnimation
232 Возвращает true
```

<a id="sym-1283102"></a>

## FAnimNode_SequencePlayer_Standalone::GetSequence

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 233 · function

```
UAnimSequenceBase * FAnimNode_SequencePlayer_Standalone::GetSequence() const
```

AST · строки 233–233

```
233 Возвращает Sequence
```

<a id="sym-1283103"></a>

## FAnimNode_SequencePlayer_Standalone::GetPlayRateBasis

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 234 · function

```
float FAnimNode_SequencePlayer_Standalone::GetPlayRateBasis() const
```

AST · строки 234–234

```
234 Возвращает PlayRateBasis
```

<a id="sym-1283104"></a>

## FAnimNode_SequencePlayer_Standalone::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 235 · function

```
float FAnimNode_SequencePlayer_Standalone::GetPlayRate() const
```

AST · строки 235–235

```
235 Возвращает PlayRate
```

<a id="sym-1283105"></a>

## FAnimNode_SequencePlayer_Standalone::GetPlayRateScaleBiasClampConstants

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 236 · function

```
const FInputScaleBiasClampConstants & FAnimNode_SequencePlayer_Standalone::GetPlayRateScaleBiasClampConstants() const
```

Границы Ctags · строки 236–236

```
236 Возвращает PlayRateScaleBiasClampConstants
```

<a id="sym-1283106"></a>

## FAnimNode_SequencePlayer_Standalone::GetStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 237 · function

```
float FAnimNode_SequencePlayer_Standalone::GetStartPosition() const
```

AST · строки 237–237

```
237 Возвращает StartPosition
```

<a id="sym-1283107"></a>

## FAnimNode_SequencePlayer_Standalone::GetStartFromMatchingPose

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 238 · function

```
bool FAnimNode_SequencePlayer_Standalone::GetStartFromMatchingPose() const
```

AST · строки 238–238

```
238 Возвращает bStartFromMatchingPose
```

<a id="sym-1283108"></a>

## FAnimNode_SequencePlayer_Standalone::GetGroupName

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 241 · function

```
FName FAnimNode_SequencePlayer_Standalone::GetGroupName() const
```

AST · строки 241–241

```
241 Возвращает GroupName
```

<a id="sym-1283109"></a>

## FAnimNode_SequencePlayer_Standalone::GetGroupRole

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 242 · function

```
EAnimGroupRole::Type FAnimNode_SequencePlayer_Standalone::GetGroupRole() const
```

AST · строки 242–242

```
242 Возвращает GroupRole
```

<a id="sym-1283110"></a>

## FAnimNode_SequencePlayer_Standalone::GetGroupMethod

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 243 · function

```
EAnimSyncMethod FAnimNode_SequencePlayer_Standalone::GetGroupMethod() const
```

AST · строки 243–243

```
243 Возвращает Method
```

<a id="sym-1283111"></a>

## FAnimNode_SequencePlayer_Standalone::GetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 244 · function

```
bool FAnimNode_SequencePlayer_Standalone::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

AST · строки 244–244

```
244 Возвращает bOverridePositionWhenJoiningSyncGroupAsLeader
```

<a id="sym-1283112"></a>

## FAnimNode_SequencePlayer_Standalone::IsLooping

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 245 · function

```
bool FAnimNode_SequencePlayer_Standalone::IsLooping() const
```

AST · строки 245–245

```
245 Возвращает bLoopAnimation
```

<a id="sym-1283113"></a>

## FAnimNode_SequencePlayer_Standalone::GetIgnoreForRelevancyTest

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 246 · function

```
bool FAnimNode_SequencePlayer_Standalone::GetIgnoreForRelevancyTest() const
```

AST · строки 246–246

```
246 Возвращает bIgnoreForRelevancyTest
```

<a id="sym-1283114"></a>

## FAnimNode_SequencePlayer_Standalone::SetGroupName

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 247 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetGroupName(FName InGroupName)
```

AST · строки 247–247

```
247 Записывает в GroupName значение InGroupName
247 Возвращает true
```

<a id="sym-1283115"></a>

## FAnimNode_SequencePlayer_Standalone::SetGroupRole

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 248 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 248–248

```
248 Записывает в GroupRole значение InRole
248 Возвращает true
```

<a id="sym-1283116"></a>

## FAnimNode_SequencePlayer_Standalone::SetGroupMethod

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 249 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 249–249

```
249 Записывает в Method значение InMethod
249 Возвращает true
```

<a id="sym-1283117"></a>

## FAnimNode_SequencePlayer_Standalone::SetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 250 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

AST · строки 250–250

```
250 Записывает в bOverridePositionWhenJoiningSyncGroupAsLeader значение InOverridePositionWhenJoiningSyncGroupAsLeader
250 Возвращает true
```

<a id="sym-1283118"></a>

## FAnimNode_SequencePlayer_Standalone::SetIgnoreForRelevancyTest

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 251 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST · строки 251–251

```
251 Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
251 Возвращает true
```

<a id="sym-1283119"></a>

## FAnimNode_SequencePlayer_Standalone::SetStartPosition

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 252 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetStartPosition(float InStartPosition)
```

AST · строки 252–252

```
252 Записывает в StartPosition значение InStartPosition
252 Возвращает true
```

<a id="sym-1283120"></a>

## FAnimNode_SequencePlayer_Standalone::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimNode_SequencePlayer.h, строка 253 · function

```
bool FAnimNode_SequencePlayer_Standalone::SetPlayRate(float InPlayRate)
```

AST · строки 253–253

```
253 Записывает в PlayRate значение InPlayRate
253 Возвращает true
```

<a id="sym-1283121"></a>

## FAnimationActiveTransitionEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 26 · prototype

```
FAnimationActiveTransitionEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283122"></a>

## FAnimationActiveTransitionEntry::FAnimationActiveTransitionEntry

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 80 · prototype

```
FAnimationActiveTransitionEntry::FAnimationActiveTransitionEntry()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314436)

<a id="sym-1283123"></a>

## FAnimationActiveTransitionEntry::FAnimationActiveTransitionEntry

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 81 · prototype

```
FAnimationActiveTransitionEntry::FAnimationActiveTransitionEntry(int32 NextStateID,float ExistingWeightOfNextState,int32 PreviousStateID,const FAnimationTransitionBetweenStates & ReferenceTransitionInfo,float CrossfadeTimeAdjustment)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314437)

<a id="sym-1283124"></a>

## FAnimationActiveTransitionEntry::InitializeCustomGraphLinks

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 83 · prototype

```
void FAnimationActiveTransitionEntry::InitializeCustomGraphLinks(const FAnimationUpdateContext & Context,const FBakedStateExitTransition & TransitionRule)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314439)

<a id="sym-1283125"></a>

## FAnimationActiveTransitionEntry::Update

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 85 · prototype

```
void FAnimationActiveTransitionEntry::Update(const FAnimationUpdateContext & Context,int32 CurrentStateIndex,bool & OutFinished)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314440)

<a id="sym-1283126"></a>

## FAnimationActiveTransitionEntry::UpdateCustomTransitionGraph

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 87 · prototype

```
void FAnimationActiveTransitionEntry::UpdateCustomTransitionGraph(const FAnimationUpdateContext & Context,FAnimNode_StateMachine & StateMachine,int32 ActiveTransitionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1283127"></a>

## FAnimationActiveTransitionEntry::EvaluateCustomTransitionGraph

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 88 · prototype

```
void FAnimationActiveTransitionEntry::EvaluateCustomTransitionGraph(FPoseContext & Output,FAnimNode_StateMachine & StateMachine,bool IntermediatePoseIsValid,int32 ActiveTransitionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1283128"></a>

## FAnimationActiveTransitionEntry::Serialize

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 90 · prototype

```
bool FAnimationActiveTransitionEntry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314441)

<a id="sym-1283129"></a>

## FAnimationActiveTransitionEntry::CalculateInverseAlpha

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 93 · prototype

```
float FAnimationActiveTransitionEntry::CalculateInverseAlpha(EAlphaBlendOption BlendMode,float InFraction) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314438)

<a id="sym-1283130"></a>

## FAnimationActiveTransitionEntry::CalculateAlpha

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 94 · prototype

```
float FAnimationActiveTransitionEntry::CalculateAlpha(float InFraction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1283131"></a>

## FAnimationPotentialTransition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 100 · prototype

```
FAnimationPotentialTransition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283132"></a>

## FAnimationPotentialTransition::FAnimationPotentialTransition

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 110 · prototype

```
FAnimationPotentialTransition::FAnimationPotentialTransition()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314442)

<a id="sym-1283133"></a>

## FAnimationPotentialTransition::IsValid

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 111 · prototype

```
bool FAnimationPotentialTransition::IsValid() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314443)

<a id="sym-1283134"></a>

## FAnimationPotentialTransition::Clear

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 112 · prototype

```
void FAnimationPotentialTransition::Clear()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314444)

<a id="sym-1283135"></a>

## FAnimNode_StateMachine::GetCurrentState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 165 · function

```
int32 FAnimNode_StateMachine::GetCurrentState() const
```

AST · строки 165–168

```
167 Возвращает CurrentState
```

<a id="sym-1283136"></a>

## FAnimNode_StateMachine::GetCurrentStateElapsedTime

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 170 · function

```
float FAnimNode_StateMachine::GetCurrentStateElapsedTime() const
```

AST · строки 170–173

```
172 Возвращает ElapsedTime
```

<a id="sym-1283137"></a>

## FAnimNode_StateMachine::GetCurrentStateName

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 175 · prototype

```
FName FAnimNode_StateMachine::GetCurrentStateName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314489)

<a id="sym-1283138"></a>

## FAnimNode_StateMachine::IsTransitionActive

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 177 · prototype

```
bool FAnimNode_StateMachine::IsTransitionActive(int32 TransIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314475)

<a id="sym-1283139"></a>

## FAnimNode_StateMachine::FAnimNode_StateMachine

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 230 · function

```
FAnimNode_StateMachine::FAnimNode_StateMachine()
```

AST · строки 230–242

```
231 Инициализирует — : StateMachineIndexInClass(0) , MaxTransitionsPerFrame(3) , bSkipFirstUpdateTransition(true) , bReinitializeOnBecomingRelevant(true) , bCreateNotifyMetaData(true) , bAllowConduitEntryStates(false) , bFirstUpdate(true) , CurrentState(INDEX_NONE) , ElapsedTime(0.0f) , PRIVATE_MachineDescription(NULL)
241 Пустое тело функции.
```

<a id="sym-1283140"></a>

## FAnimNode_StateMachine::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 245 · prototype

```
void FAnimNode_StateMachine::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314446)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283141"></a>

## FAnimNode_StateMachine::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 246 · prototype

```
void FAnimNode_StateMachine::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314447)

<a id="sym-1283142"></a>

## FAnimNode_StateMachine::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 247 · prototype

```
void FAnimNode_StateMachine::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314455)

<a id="sym-1283143"></a>

## FAnimNode_StateMachine::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 248 · prototype

```
void FAnimNode_StateMachine::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314465)

<a id="sym-1283144"></a>

## FAnimNode_StateMachine::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 249 · prototype

```
void FAnimNode_StateMachine::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314469)

<a id="sym-1283145"></a>

## FAnimNode_StateMachine::ConditionallyCacheBonesForState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 252 · prototype

```
void FAnimNode_StateMachine::ConditionallyCacheBonesForState(int32 StateIndex,FAnimationBaseContext Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314448)

<a id="sym-1283146"></a>

## FAnimNode_StateMachine::GetStateWeight

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 255 · prototype

```
float FAnimNode_StateMachine::GetStateWeight(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314474)

Комментарий исходника

```
Returns the blend weight of the specified state, as calculated by the last call to Update()
```

<a id="sym-1283147"></a>

## FAnimNode_StateMachine::GetStateInfo

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 257 · prototype

```
const FBakedAnimationState & FAnimNode_StateMachine::GetStateInfo(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314450)

<a id="sym-1283148"></a>

## FAnimNode_StateMachine::GetTransitionInfo

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 258 · prototype

```
const FAnimationTransitionBetweenStates & FAnimNode_StateMachine::GetTransitionInfo(int32 TransIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314453)

<a id="sym-1283149"></a>

## FAnimNode_StateMachine::IsValidTransitionIndex

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 260 · prototype

```
bool FAnimNode_StateMachine::IsValidTransitionIndex(int32 TransitionIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314488)

<a id="sym-1283150"></a>

## FAnimNode_StateMachine::CacheMachineDescription

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 263 · prototype

```
void FAnimNode_StateMachine::CacheMachineDescription(IAnimClassInterface * AnimBlueprintClass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314490)

Комментарий исходника

```
Cache the internal machine description
```

<a id="sym-1283151"></a>

## FAnimNode_StateMachine::SetState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 265 · prototype

```
void FAnimNode_StateMachine::SetState(const FAnimationBaseContext & Context,int32 NewStateIndex,bool bAllowReEntry)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314471)

<a id="sym-1283152"></a>

## FAnimNode_StateMachine::TransitionToState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 266 · prototype

```
void FAnimNode_StateMachine::TransitionToState(const FAnimationUpdateContext & Context,const FAnimationTransitionBetweenStates & TransitionInfo,const FAnimationPotentialTransition * BakedTransitionInfo=nullptr)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314472)

<a id="sym-1283153"></a>

## FAnimNode_StateMachine::GetStateIndex

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 267 · prototype

```
const int32 FAnimNode_StateMachine::GetStateIndex(FName StateName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314452)

<a id="sym-1283154"></a>

## FAnimNode_StateMachine::GetMachineDescription

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 271 · prototype

```
const FBakedAnimationStateMachine * FAnimNode_StateMachine::GetMachineDescription() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314445)

Комментарий исходника

```
Tries to get the instance information for the state machine
```

<a id="sym-1283155"></a>

## FAnimNode_StateMachine::SetStateInternal

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 273 · prototype

```
void FAnimNode_StateMachine::SetStateInternal(int32 NewStateIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314470)

<a id="sym-1283156"></a>

## FAnimNode_StateMachine::GetStateInfo

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 275 · prototype

```
const FBakedAnimationState & FAnimNode_StateMachine::GetStateInfo() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314449)

<a id="sym-1283157"></a>

## FAnimNode_StateMachine::GetStateIndex

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 276 · prototype

```
const int32 FAnimNode_StateMachine::GetStateIndex(const FBakedAnimationState & StateInfo) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314451)

<a id="sym-1283158"></a>

## FAnimNode_StateMachine::FindValidTransition

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 280 · prototype

```
bool FAnimNode_StateMachine::FindValidTransition(const FAnimationUpdateContext & Context,const FBakedAnimationState & StateInfo,FAnimationPotentialTransition & OutPotentialTransition,TArray<int32,TInlineAllocator<4>> & OutVisitedStateIndices)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314463)

Комментарий исходника

```
finds the highest priority valid transition, information pass via the OutPotentialTransition variable.
OutVisitedStateIndices will let you know what states were checked, but is also used to make sure we don't get stuck in an infinite loop or recheck states
```

<a id="sym-1283159"></a>

## FAnimNode_StateMachine::UpdateTransitionStates

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 286 · prototype

```
void FAnimNode_StateMachine::UpdateTransitionStates(const FAnimationUpdateContext & Context,FAnimationActiveTransitionEntry & Transition)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314464)

Комментарий исходника

```
Helper function that will update the states associated with a transition
```

<a id="sym-1283160"></a>

## FAnimNode_StateMachine::IsAConduitState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 289 · prototype

```
bool FAnimNode_StateMachine::IsAConduitState(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314487)

Комментарий исходника

```
helper function to test if a state is a conduit
```

<a id="sym-1283161"></a>

## FAnimNode_StateMachine::UpdateState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 292 · prototype

```
void FAnimNode_StateMachine::UpdateState(int32 StateIndex,const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314485)

Комментарий исходника

```
helper functions for calling update and evaluate on state nodes
```

<a id="sym-1283162"></a>

## FAnimNode_StateMachine::EvaluateState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 293 · prototype

```
const FPoseContext & FAnimNode_StateMachine::EvaluateState(int32 StateIndex,const FPoseContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314486)

<a id="sym-1283163"></a>

## FAnimNode_StateMachine::EvaluateTransitionStandardBlend

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 296 · prototype

```
void FAnimNode_StateMachine::EvaluateTransitionStandardBlend(FPoseContext & Output,FAnimationActiveTransitionEntry & Transition,bool bIntermediatePoseIsValid)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314466)

Комментарий исходника

```
transition type evaluation functions
```

<a id="sym-1283164"></a>

## FAnimNode_StateMachine::EvaluateTransitionStandardBlendInternal

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 297 · prototype

```
void FAnimNode_StateMachine::EvaluateTransitionStandardBlendInternal(FPoseContext & Output,FAnimationActiveTransitionEntry & Transition,const FPoseContext & PreviousStateResult,const FPoseContext & NextStateResult)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314467)

<a id="sym-1283165"></a>

## FAnimNode_StateMachine::EvaluateTransitionCustomBlend

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 298 · prototype

```
void FAnimNode_StateMachine::EvaluateTransitionCustomBlend(FPoseContext & Output,FAnimationActiveTransitionEntry & Transition,bool bIntermediatePoseIsValid)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314468)

<a id="sym-1283166"></a>

## FAnimNode_StateMachine::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 301 · prototype

```
float FAnimNode_StateMachine::GetRelevantAnimTimeRemaining(const FAnimInstanceProxy * InAnimInstanceProxy,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314459)

Комментарий исходника

```
Get the time remaining in seconds for the most relevant animation in the source state
```

<a id="sym-1283167"></a>

## FAnimNode_StateMachine::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 302 · function

```
float FAnimNode_StateMachine::GetRelevantAnimTimeRemaining(const FAnimationUpdateContext & Context,int32 StateIndex) const
```

Возвращает результат GetRelevantAnimTimeRemaining с аргументами Context.AnimInstanceProxy, StateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает GetRelevantAnimTimeRemaining(Context.AnimInstanceProxy, StateIndex)
```

<a id="sym-1283168"></a>

## FAnimNode_StateMachine::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 308 · prototype

```
float FAnimNode_StateMachine::GetRelevantAnimTimeRemainingFraction(const FAnimInstanceProxy * InAnimInstanceProxy,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314460)

Комментарий исходника

```
Get the time remaining as a fraction of the duration for the most relevant animation in the source state
```

<a id="sym-1283169"></a>

## FAnimNode_StateMachine::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 309 · function

```
float FAnimNode_StateMachine::GetRelevantAnimTimeRemainingFraction(const FAnimationUpdateContext & Context,int32 StateIndex) const
```

Возвращает результат GetRelevantAnimTimeRemainingFraction с аргументами Context.AnimInstanceProxy, StateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает GetRelevantAnimTimeRemainingFraction(Context.AnimInstanceProxy, StateIndex)
```

<a id="sym-1283170"></a>

## FAnimNode_StateMachine::GetRelevantAssetPlayerInterfaceFromState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 314 · prototype

```
const FAnimNode_AssetPlayerRelevancyBase * FAnimNode_StateMachine::GetRelevantAssetPlayerInterfaceFromState(const FAnimInstanceProxy * InAnimInstanceProxy,const FBakedAnimationState & StateInfo) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314461)

<a id="sym-1283171"></a>

## FAnimNode_StateMachine::GetRelevantAssetPlayerInterfaceFromState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 315 · function

```
const FAnimNode_AssetPlayerRelevancyBase * FAnimNode_StateMachine::GetRelevantAssetPlayerInterfaceFromState(const FAnimationUpdateContext & Context,const FBakedAnimationState & StateInfo) const
```

Возвращает результат GetRelevantAssetPlayerInterfaceFromState с аргументами Context.AnimInstanceProxy, StateInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает GetRelevantAssetPlayerInterfaceFromState(Context.AnimInstanceProxy, StateInfo)
```

<a id="sym-1283172"></a>

## FAnimNode_StateMachine::LogInertializationRequestError

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 320 · prototype

```
void FAnimNode_StateMachine::LogInertializationRequestError(const FAnimationUpdateContext & Context,int32 PreviousState,int32 NextState)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314454)

<a id="sym-1283173"></a>

## FAnimNode_StateMachine::RequestTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 323 · prototype

```
bool FAnimNode_StateMachine::RequestTransitionEvent(const FTransitionEvent & InTransitionEvent)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314476)

Комментарий исходника

```
Queues a new transition request, returns true if the transition request was successfully queued
```

<a id="sym-1283174"></a>

## FAnimNode_StateMachine::ClearTransitionEvents

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 326 · prototype

```
void FAnimNode_StateMachine::ClearTransitionEvents(const FName & EventName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314478)

Комментарий исходника

```
Removes all queued transition requests with the given event name
```

<a id="sym-1283175"></a>

## FAnimNode_StateMachine::ClearAllTransitionEvents

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 329 · prototype

```
void FAnimNode_StateMachine::ClearAllTransitionEvents()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314479)

Комментарий исходника

```
Removes all queued transition requests
```

<a id="sym-1283176"></a>

## FAnimNode_StateMachine::QueryTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 332 · prototype

```
bool FAnimNode_StateMachine::QueryTransitionEvent(const int32 TransitionIndex,const FName & EventName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314480)

Комментарий исходника

```
Returns whether or not the given event transition request has been queued
```

<a id="sym-1283177"></a>

## FAnimNode_StateMachine::QueryAndMarkTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 335 · prototype

```
bool FAnimNode_StateMachine::QueryAndMarkTransitionEvent(const int32 TransitionIndex,const FName & EventName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314482)

Комментарий исходника

```
Behaves like QueryTransitionEvent but additionally marks the event for consumption
```

<a id="sym-1283178"></a>

## FAnimNode_StateMachine::ConsumeMarkedTransitionEvents

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 338 · prototype

```
void FAnimNode_StateMachine::ConsumeMarkedTransitionEvents()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314484)

Комментарий исходника

```
Removes all marked events that are queued
```

<a id="sym-1283179"></a>

## FAnimNode_StateMachine::DebugForceState

Source/Runtime/Engine/Classes/Animation/AnimNode_StateMachine.h, строка 341 · function

```
void FAnimNode_StateMachine::DebugForceState(int32 InStateIndex)
```

Выполняет присваивание DebugForcedStateIndex из InStateIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в DebugForcedStateIndex значение InStateIndex
```

<a id="sym-1283180"></a>

## FAnimNode_TransitionPoseEvaluator::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 47 · prototype

```
FAnimNode_TransitionPoseEvaluator::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283181"></a>

## FAnimNode_TransitionPoseEvaluator::FAnimNode_TransitionPoseEvaluator

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 67 · prototype

```
FAnimNode_TransitionPoseEvaluator::FAnimNode_TransitionPoseEvaluator()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314497)

<a id="sym-1283182"></a>

## FAnimNode_TransitionPoseEvaluator::SetupCacheFrames

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 68 · prototype

```
void FAnimNode_TransitionPoseEvaluator::SetupCacheFrames()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314498)

<a id="sym-1283183"></a>

## FAnimNode_TransitionPoseEvaluator::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 71 · prototype

```
void FAnimNode_TransitionPoseEvaluator::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314499)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283184"></a>

## FAnimNode_TransitionPoseEvaluator::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 72 · prototype

```
void FAnimNode_TransitionPoseEvaluator::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314500)

<a id="sym-1283185"></a>

## FAnimNode_TransitionPoseEvaluator::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 73 · prototype

```
void FAnimNode_TransitionPoseEvaluator::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314501)

<a id="sym-1283186"></a>

## FAnimNode_TransitionPoseEvaluator::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 74 · prototype

```
void FAnimNode_TransitionPoseEvaluator::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314502)

<a id="sym-1283187"></a>

## FAnimNode_TransitionPoseEvaluator::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 75 · prototype

```
void FAnimNode_TransitionPoseEvaluator::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314503)

<a id="sym-1283188"></a>

## FAnimNode_TransitionPoseEvaluator::InputNodeNeedsUpdate

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 78 · prototype

```
bool FAnimNode_TransitionPoseEvaluator::InputNodeNeedsUpdate(const FAnimationUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314504)

<a id="sym-1283189"></a>

## FAnimNode_TransitionPoseEvaluator::InputNodeNeedsEvaluate

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 79 · prototype

```
bool FAnimNode_TransitionPoseEvaluator::InputNodeNeedsEvaluate() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314505)

<a id="sym-1283190"></a>

## FAnimNode_TransitionPoseEvaluator::CachePose

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionPoseEvaluator.h, строка 80 · prototype

```
void FAnimNode_TransitionPoseEvaluator::CachePose(const FPoseContext & PoseToCache)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314506)

<a id="sym-1283191"></a>

## FAnimNode_TransitionResult::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 15 · prototype

```
FAnimNode_TransitionResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283192"></a>

## FAnimNode_TransitionResult::FAnimNode_TransitionResult

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 24 · prototype

```
FAnimNode_TransitionResult::FAnimNode_TransitionResult()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314507)

<a id="sym-1283193"></a>

## FAnimNode_TransitionResult::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 27 · prototype

```
void FAnimNode_TransitionResult::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314508)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283194"></a>

## FAnimNode_TransitionResult::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 28 · prototype

```
void FAnimNode_TransitionResult::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314509)

<a id="sym-1283195"></a>

## FAnimNode_TransitionResult::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 29 · prototype

```
void FAnimNode_TransitionResult::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314510)

<a id="sym-1283196"></a>

## FAnimNode_TransitionResult::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 30 · prototype

```
void FAnimNode_TransitionResult::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314511)

<a id="sym-1283197"></a>

## FAnimNode_TransitionResult::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_TransitionResult.h, строка 31 · prototype

```
void FAnimNode_TransitionResult::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314512)

<a id="sym-1283198"></a>

## FAnimNode_UseCachedPose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 13 · prototype

```
FAnimNode_UseCachedPose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283199"></a>

## FAnimNode_UseCachedPose::FAnimNode_UseCachedPose

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 24 · prototype

```
FAnimNode_UseCachedPose::FAnimNode_UseCachedPose()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314513)

<a id="sym-1283200"></a>

## FAnimNode_UseCachedPose::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 27 · prototype

```
void FAnimNode_UseCachedPose::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314514)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1283201"></a>

## FAnimNode_UseCachedPose::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 28 · prototype

```
void FAnimNode_UseCachedPose::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314515)

<a id="sym-1283202"></a>

## FAnimNode_UseCachedPose::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 29 · prototype

```
void FAnimNode_UseCachedPose::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314516)

<a id="sym-1283203"></a>

## FAnimNode_UseCachedPose::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 30 · prototype

```
void FAnimNode_UseCachedPose::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314517)

<a id="sym-1283204"></a>

## FAnimNode_UseCachedPose::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_UseCachedPose.h, строка 31 · prototype

```
void FAnimNode_UseCachedPose::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314518)

<a id="sym-1283205"></a>

## FBranchingPointNotifyPayload::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 26 · prototype

```
FBranchingPointNotifyPayload::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283206"></a>

## FBranchingPointNotifyPayload::FBranchingPointNotifyPayload

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 34 · function

```
FBranchingPointNotifyPayload::FBranchingPointNotifyPayload()
```

AST · строки 34–39

```
35 Инициализирует — : SkelMeshComponent(nullptr) , SequenceAsset(nullptr) , NotifyEvent(nullptr) , MontageInstanceID(INDEX_NONE)
39 Пустое тело функции.
```

<a id="sym-1283207"></a>

## FBranchingPointNotifyPayload::FBranchingPointNotifyPayload

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 41 · function

```
FBranchingPointNotifyPayload::FBranchingPointNotifyPayload(USkeletalMeshComponent * InSkelMeshComponent,UAnimSequenceBase * InSequenceAsset,FAnimNotifyEvent * InNotifyEvent,int32 InMontageInstanceID,bool bInReachedEnd=false)
```

AST · строки 41–47

```
42 Инициализирует — : SkelMeshComponent(InSkelMeshComponent) , SequenceAsset(InSequenceAsset) , NotifyEvent(InNotifyEvent) , MontageInstanceID(InMontageInstanceID) , bReachedEnd(bInReachedEnd)
47 Пустое тело функции.
```

<a id="sym-1283208"></a>

## UAnimNotify::GetNotifyName

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 59 · prototype

```
FString UAnimNotify::GetNotifyName() const
```

Явное объявление · строки 59–59

```
59 Событие UAnimNotify::GetNotifyName допускает переопределение в Blueprint. Нативная точка реализации — GetNotifyName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1315.md#sym-1314523)

<a id="sym-1283209"></a>

## UAnimNotify::Received_Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 62 · prototype

```
bool UAnimNotify::Received_Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference) const
```

Явное объявление · строки 62–62

```
62 Объявляет событие UAnimNotify::Received_Notify для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1283210"></a>

## UAnimNotify::OnAnimNotifyCreatedInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 75 · function

```
void UAnimNotify::OnAnimNotifyCreatedInEditor(FAnimNotifyEvent & ContainingAnimNotifyEvent)
```

Границы Ctags · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1283211"></a>

## UAnimNotify::CanBePlaced

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 76 · function

```
bool UAnimNotify::CanBePlaced(UAnimSequenceBase * Animation) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-1283212"></a>

## UAnimNotify::ValidateAssociatedAssets

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 77 · function

```
void UAnimNotify::ValidateAssociatedAssets()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1283213"></a>

## UAnimNotify::DrawInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 78 · function

```
void UAnimNotify::DrawInEditor(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1283214"></a>

## UAnimNotify::DrawCanvasInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 79 · function

```
void UAnimNotify::DrawCanvasInEditor(FCanvas & Canvas,FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1283215"></a>

## UAnimNotify::ShouldFireInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 82 · function

```
bool UAnimNotify::ShouldFireInEditor()
```

AST · строки 82–82

```
82 Возвращает bShouldFireInEditor
```

<a id="sym-1283216"></a>

## UAnimNotify::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 85 · prototype

```
void UAnimNotify::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314520)

<a id="sym-1283217"></a>

## UAnimNotify::BranchingPointNotify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 86 · prototype

```
void UAnimNotify::BranchingPointNotify(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314521)

<a id="sym-1283218"></a>

## UAnimNotify::GetEditorComment

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 89 · function

```
FString UAnimNotify::GetEditorComment()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT("")
```

<a id="sym-1283219"></a>

## UAnimNotify::GetDefaultTriggerWeightThreshold

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 96 · prototype

```
float UAnimNotify::GetDefaultTriggerWeightThreshold() const
```

Явное объявление · строки 96–96

```
96 Событие UAnimNotify::GetDefaultTriggerWeightThreshold допускает переопределение в Blueprint. Нативная точка реализации — GetDefaultTriggerWeightThreshold_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1315.md#sym-1314524)

<a id="sym-1283220"></a>

## UAnimNotify::GetEditorColor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 99 · function

```
FLinearColor UAnimNotify::GetEditorColor()
```

AST · строки 99–106

```
101 Ветка препроцессора — #if WITH_EDITORONLY_DATA
102   Возвращает FLinearColor(NotifyColor)
103   Ветка препроцессора — #else
104     Возвращает FLinearColor::Black
```

<a id="sym-1283221"></a>

## UAnimNotify::GetWorld

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 115 · prototype

```
class:UWorld * UAnimNotify::GetWorld() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314522)

Комментарий исходника

```
We don't instance UAnimNotify objects along with the animations they belong to, but
we still need a way to see which world this UAnimNotify is currently operating on.
So this retrieves a contextual world pointer, from the triggering animation/mesh.  

@return NULL if this isn't in the middle of a Received_Notify(), otherwise it's the world belonging to the Mesh passed to Received_Notify()
```

<a id="sym-1283222"></a>

## UAnimNotify::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 118 · prototype

```
void UAnimNotify::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314525)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1283223"></a>

## UAnimNotify::PreSave

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 119 · prototype

```
void UAnimNotify::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314526)

<a id="sym-1283224"></a>

## UAnimNotify::GetContainingAsset

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify.h, строка 126 · prototype

```
UObject * UAnimNotify::GetContainingAsset() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314527)

<a id="sym-1283225"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EAnimNotifyStateBehaviorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1283226"></a>

## UAnimNotifyState::GetNotifyName

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 42 · prototype

```
FString UAnimNotifyState::GetNotifyName() const
```

Явное объявление · строки 42–42

```
42 Событие UAnimNotifyState::GetNotifyName допускает переопределение в Blueprint. Нативная точка реализации — GetNotifyName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1315.md#sym-1314557)

<a id="sym-1283227"></a>

## UAnimNotifyState::Received_NotifyBegin

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 45 · prototype

```
bool UAnimNotifyState::Received_NotifyBegin(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference) const
```

Явное объявление · строки 45–45

```
45 Объявляет событие UAnimNotifyState::Received_NotifyBegin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1283228"></a>

## UAnimNotifyState::Received_NotifyTick

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 48 · prototype

```
bool UAnimNotifyState::Received_NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference) const
```

Явное объявление · строки 48–48

```
48 Объявляет событие UAnimNotifyState::Received_NotifyTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1283229"></a>

## UAnimNotifyState::Received_NotifyEnd

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 51 · prototype

```
bool UAnimNotifyState::Received_NotifyEnd(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference) const
```

Явное объявление · строки 51–51

```
51 Объявляет событие UAnimNotifyState::Received_NotifyEnd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1283230"></a>

## UAnimNotifyState::OnAnimNotifyCreatedInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 64 · function

```
void UAnimNotifyState::OnAnimNotifyCreatedInEditor(FAnimNotifyEvent & ContainingAnimNotifyEvent)
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1283231"></a>

## UAnimNotifyState::CanBePlaced

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 65 · function

```
bool UAnimNotifyState::CanBePlaced(UAnimSequenceBase * Animation) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-1283232"></a>

## UAnimNotifyState::ValidateAssociatedAssets

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 66 · function

```
void UAnimNotifyState::ValidateAssociatedAssets()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1283233"></a>

## UAnimNotifyState::DrawInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 67 · function

```
void UAnimNotifyState::DrawInEditor(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1283234"></a>

## UAnimNotifyState::DrawCanvasInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 68 · function

```
void UAnimNotifyState::DrawCanvasInEditor(FCanvas & Canvas,FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1283235"></a>

## UAnimNotifyState::ShouldFireInEditor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 71 · function

```
bool UAnimNotifyState::ShouldFireInEditor()
```

AST · строки 71–71

```
71 Возвращает bShouldFireInEditor
```

<a id="sym-1283236"></a>

## UAnimNotifyState::NotifyBegin

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 74 · prototype

```
void UAnimNotifyState::NotifyBegin(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314551)

<a id="sym-1283237"></a>

## UAnimNotifyState::NotifyTick

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 75 · prototype

```
void UAnimNotifyState::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314552)

<a id="sym-1283238"></a>

## UAnimNotifyState::NotifyEnd

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 76 · prototype

```
void UAnimNotifyState::NotifyEnd(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314553)

<a id="sym-1283239"></a>

## UAnimNotifyState::BranchingPointNotifyBegin

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 78 · prototype

```
void UAnimNotifyState::BranchingPointNotifyBegin(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314554)

<a id="sym-1283240"></a>

## UAnimNotifyState::BranchingPointNotifyTick

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 79 · prototype

```
void UAnimNotifyState::BranchingPointNotifyTick(FBranchingPointNotifyPayload & BranchingPointPayload,float FrameDeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314555)

<a id="sym-1283241"></a>

## UAnimNotifyState::BranchingPointNotifyEnd

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 80 · prototype

```
void UAnimNotifyState::BranchingPointNotifyEnd(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314556)

<a id="sym-1283242"></a>

## UAnimNotifyState::GetEditorComment

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 83 · function

```
FString UAnimNotifyState::GetEditorComment()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("")
```

<a id="sym-1283243"></a>

## UAnimNotifyState::GetDefaultTriggerWeightThreshold

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 90 · prototype

```
float UAnimNotifyState::GetDefaultTriggerWeightThreshold() const
```

Явное объявление · строки 90–90

```
90 Событие UAnimNotifyState::GetDefaultTriggerWeightThreshold допускает переопределение в Blueprint. Нативная точка реализации — GetDefaultTriggerWeightThreshold_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1315.md#sym-1314558)

<a id="sym-1283244"></a>

## UAnimNotifyState::GetEditorColor

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 93 · function

```
FLinearColor UAnimNotifyState::GetEditorColor()
```

AST · строки 93–100

```
95 Ветка препроцессора — #if WITH_EDITORONLY_DATA
96   Возвращает FLinearColor(NotifyColor)
97   Ветка препроцессора — #else
98     Возвращает FLinearColor::Black
```

<a id="sym-1283245"></a>

## UAnimNotifyState::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 103 · prototype

```
void UAnimNotifyState::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314559)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1283246"></a>

## UAnimNotifyState::PreSave

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 104 · prototype

```
void UAnimNotifyState::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314560)

<a id="sym-1283247"></a>

## UAnimNotifyState::GetContainingAsset

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState.h, строка 114 · prototype

```
UObject * UAnimNotifyState::GetContainingAsset() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314561)

<a id="sym-1283248"></a>

## UAnimNotifyState_DisableRootMotion::BranchingPointNotifyBegin

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_DisableRootMotion.h, строка 13 · prototype

```
void UAnimNotifyState_DisableRootMotion::BranchingPointNotifyBegin(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314569)

<a id="sym-1283249"></a>

## UAnimNotifyState_DisableRootMotion::BranchingPointNotifyEnd

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_DisableRootMotion.h, строка 14 · prototype

```
void UAnimNotifyState_DisableRootMotion::BranchingPointNotifyEnd(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314570)

<a id="sym-1283250"></a>

## UAnimNotifyState_DisableRootMotion::CanBePlaced

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_DisableRootMotion.h, строка 17 · prototype

```
bool UAnimNotifyState_DisableRootMotion::CanBePlaced(UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314571)

<a id="sym-1283251"></a>

## UAnimNotifyState_TimedParticleEffect::PreEditChange

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_TimedParticleEffect.h, строка 57 · prototype

```
void UAnimNotifyState_TimedParticleEffect::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314578)

<a id="sym-1283252"></a>

## UAnimNotifyState_TimedParticleEffect::NotifyBegin

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_TimedParticleEffect.h, строка 60 · prototype

```
void UAnimNotifyState_TimedParticleEffect::NotifyBegin(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314573)

<a id="sym-1283253"></a>

## UAnimNotifyState_TimedParticleEffect::NotifyTick

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_TimedParticleEffect.h, строка 61 · prototype

```
void UAnimNotifyState_TimedParticleEffect::NotifyTick(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314574)

<a id="sym-1283254"></a>

## UAnimNotifyState_TimedParticleEffect::NotifyEnd

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_TimedParticleEffect.h, строка 62 · prototype

```
void UAnimNotifyState_TimedParticleEffect::NotifyEnd(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314575)

<a id="sym-1283255"></a>

## UAnimNotifyState_TimedParticleEffect::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_TimedParticleEffect.h, строка 65 · prototype

```
FString UAnimNotifyState_TimedParticleEffect::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314577)

Комментарий исходника

```
Overridden from UAnimNotifyState to provide custom notify name.
```

<a id="sym-1283256"></a>

## UAnimNotifyState_TimedParticleEffect::ValidateParameters

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_TimedParticleEffect.h, строка 68 · prototype

```
bool UAnimNotifyState_TimedParticleEffect::ValidateParameters(USkeletalMeshComponent * MeshComp)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314576)

<a id="sym-1283257"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimTrails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1283258"></a>

## UAnimNotifyState_Trail::OverridePSTemplate

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 28 · prototype

```
UParticleSystem * UAnimNotifyState_Trail::OverridePSTemplate(USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation) const
```

Явное объявление · строки 28–28

```
28 Объявляет событие UAnimNotifyState_Trail::OverridePSTemplate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1283259"></a>

## UAnimNotifyState_Trail::GetOverridenPSTemplate

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 30 · prototype

```
UParticleSystem * UAnimNotifyState_Trail::GetOverridenPSTemplate(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314583)

<a id="sym-1283260"></a>

## UAnimNotifyState_Trail::GetCurveWidth

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 32 · prototype

```
float UAnimNotifyState_Trail::GetCurveWidth(USkeletalMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314584)

<a id="sym-1283261"></a>

## UAnimNotifyState_Trail::GetParticleSystemComponent

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 77 · prototype

```
UParticleSystemComponent * UAnimNotifyState_Trail::GetParticleSystemComponent(USkeletalMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314588)

Комментарий исходника

```
Helper function for outside code to get PSC that we are using
```

<a id="sym-1283262"></a>

## UAnimNotifyState_Trail::NotifyBegin

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 79 · prototype

```
void UAnimNotifyState_Trail::NotifyBegin(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314585)

<a id="sym-1283263"></a>

## UAnimNotifyState_Trail::NotifyTick

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 80 · prototype

```
void UAnimNotifyState_Trail::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314586)

<a id="sym-1283264"></a>

## UAnimNotifyState_Trail::NotifyEnd

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 81 · prototype

```
void UAnimNotifyState_Trail::NotifyEnd(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314587)

<a id="sym-1283265"></a>

## UAnimNotifyState_Trail::ValidateInput

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotifyState_Trail.h, строка 83 · prototype

```
bool UAnimNotifyState_Trail::ValidateInput(USkeletalMeshComponent * MeshComp,bool bReportErrors=false)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314589)

<a id="sym-1283266"></a>

## UAnimNotify_PauseClothingSimulation::UAnimNotify_PauseClothingSimulation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PauseClothingSimulation.h, строка 16 · prototype

```
UAnimNotify_PauseClothingSimulation::UAnimNotify_PauseClothingSimulation()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314590)

<a id="sym-1283267"></a>

## UAnimNotify_PauseClothingSimulation::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PauseClothingSimulation.h, строка 19 · prototype

```
FString UAnimNotify_PauseClothingSimulation::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314592)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-1283268"></a>

## UAnimNotify_PauseClothingSimulation::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PauseClothingSimulation.h, строка 21 · prototype

```
void UAnimNotify_PauseClothingSimulation::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314591)

<a id="sym-1283269"></a>

## UAnimNotify_PlayParticleEffect::UAnimNotify_PlayParticleEffect

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 23 · prototype

```
UAnimNotify_PlayParticleEffect::UAnimNotify_PlayParticleEffect()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314593)

<a id="sym-1283270"></a>

## UAnimNotify_PlayParticleEffect::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 26 · prototype

```
void UAnimNotify_PlayParticleEffect::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314594)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-1283271"></a>

## UAnimNotify_PlayParticleEffect::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 28 · prototype

```
void UAnimNotify_PlayParticleEffect::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314595)

<a id="sym-1283272"></a>

## UAnimNotify_PlayParticleEffect::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 33 · prototype

```
FString UAnimNotify_PlayParticleEffect::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314598)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-1283273"></a>

## UAnimNotify_PlayParticleEffect::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 35 · prototype

```
void UAnimNotify_PlayParticleEffect::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314597)

<a id="sym-1283274"></a>

## UAnimNotify_PlayParticleEffect::ValidateAssociatedAssets

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 37 · prototype

```
void UAnimNotify_PlayParticleEffect::ValidateAssociatedAssets()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314596)

<a id="sym-1283275"></a>

## UAnimNotify_PlayParticleEffect::SpawnParticleSystem

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlayParticleEffect.h, строка 63 · prototype

```
UParticleSystemComponent * UAnimNotify_PlayParticleEffect::SpawnParticleSystem(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314599)

Комментарий исходника

```
Spawns the ParticleSystemComponent. Called from Notify.
```

<a id="sym-1283276"></a>

## UAnimNotify_PlaySound::UAnimNotify_PlaySound

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlaySound.h, строка 22 · prototype

```
UAnimNotify_PlaySound::UAnimNotify_PlaySound()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314600)

<a id="sym-1283277"></a>

## UAnimNotify_PlaySound::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlaySound.h, строка 25 · prototype

```
FString UAnimNotify_PlaySound::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314602)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-1283278"></a>

## UAnimNotify_PlaySound::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlaySound.h, строка 26 · prototype

```
void UAnimNotify_PlaySound::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314601)

<a id="sym-1283279"></a>

## UAnimNotify_PlaySound::ValidateAssociatedAssets

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlaySound.h, строка 28 · prototype

```
void UAnimNotify_PlaySound::ValidateAssociatedAssets()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314603)

<a id="sym-1283280"></a>

## UAnimNotify_PlaySound::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlaySound.h, строка 32 · prototype

```
void UAnimNotify_PlaySound::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314604)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1283281"></a>

## UAnimNotify_PlaySound::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_PlaySound.h, строка 33 · prototype

```
void UAnimNotify_PlaySound::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314605)

<a id="sym-1283282"></a>

## UAnimNotify_ResetClothingSimulation::UAnimNotify_ResetClothingSimulation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResetClothingSimulation.h, строка 16 · prototype

```
UAnimNotify_ResetClothingSimulation::UAnimNotify_ResetClothingSimulation()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314606)

<a id="sym-1283283"></a>

## UAnimNotify_ResetClothingSimulation::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResetClothingSimulation.h, строка 19 · prototype

```
FString UAnimNotify_ResetClothingSimulation::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314608)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-1283284"></a>

## UAnimNotify_ResetClothingSimulation::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResetClothingSimulation.h, строка 20 · prototype

```
void UAnimNotify_ResetClothingSimulation::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314607)

<a id="sym-1283285"></a>

## UAnimNotify_ResetDynamics::UAnimNotify_ResetDynamics

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResetDynamics.h, строка 16 · prototype

```
UAnimNotify_ResetDynamics::UAnimNotify_ResetDynamics()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314609)

<a id="sym-1283286"></a>

## UAnimNotify_ResetDynamics::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResetDynamics.h, строка 19 · prototype

```
FString UAnimNotify_ResetDynamics::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314611)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-1283287"></a>

## UAnimNotify_ResetDynamics::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResetDynamics.h, строка 20 · prototype

```
void UAnimNotify_ResetDynamics::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314610)

<a id="sym-1283288"></a>

## UAnimNotify_ResumeClothingSimulation::UAnimNotify_ResumeClothingSimulation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResumeClothingSimulation.h, строка 16 · prototype

```
UAnimNotify_ResumeClothingSimulation::UAnimNotify_ResumeClothingSimulation()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314612)

<a id="sym-1283289"></a>

## UAnimNotify_ResumeClothingSimulation::GetNotifyName_Implementation

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResumeClothingSimulation.h, строка 19 · prototype

```
FString UAnimNotify_ResumeClothingSimulation::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314614)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-1283290"></a>

## UAnimNotify_ResumeClothingSimulation::Notify

Source/Runtime/Engine/Classes/Animation/AnimNotifies/AnimNotify_ResumeClothingSimulation.h, строка 20 · prototype

```
void UAnimNotify_ResumeClothingSimulation::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314613)

<a id="sym-1283291"></a>

## FAnimRuntimeTrackTransformData::~FAnimRuntimeTrackTransformData

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 20 · function

```
FAnimRuntimeTrackTransformData::~FAnimRuntimeTrackTransformData()
```

AST · строки 20–23

```
22 Вызывает check(!IsInList())
```

<a id="sym-1283292"></a>

## FAnimRuntimeTrackTransformData::FAnimRuntimeTrackTransformData

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 25 · function

```
FAnimRuntimeTrackTransformData::FAnimRuntimeTrackTransformData(int32 NumTransforms)
```

Передаёт управление Transforms.SetNumUninitialized с аргументами NumTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Transforms.SetNumUninitialized(NumTransforms)
```

<a id="sym-1283293"></a>

## FAnimRuntimeTrackTransformData::GetTransforms

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 30 · function

```
TArrayView<FCompressedBoneTransform> FAnimRuntimeTrackTransformData::GetTransforms()
```

AST · строки 30–33

```
32 Возвращает Transforms
```

<a id="sym-1283294"></a>

## FAnimRuntimeTrackTransformData::GetTransforms

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 35 · function

```
TConstArrayView<FCompressedBoneTransform> FAnimRuntimeTrackTransformData::GetTransforms() const
```

AST · строки 35–38

```
37 Возвращает Transforms
```

<a id="sym-1283295"></a>

## FAnimRuntimeTrackTransformData::Num

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 40 · function

```
int32 FAnimRuntimeTrackTransformData::Num() const
```

Возвращает результат Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Transforms.Num()
```

<a id="sym-1283296"></a>

## FAnimRuntimeTrackTransformData::operator [] 

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 45 · function

```
const FCompressedBoneTransform & FAnimRuntimeTrackTransformData::operator [] (int32 Index) const
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 45–48

```
47 Возвращает Transforms[Index]
```

<a id="sym-1283297"></a>

## FAnimRuntimeTrackTransformData::operator [] 

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 50 · function

```
FCompressedBoneTransform & FAnimRuntimeTrackTransformData::operator [] (int32 Index)
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 50–53

```
52 Возвращает Transforms[Index]
```

<a id="sym-1283298"></a>

## FAnimRuntimeTrackTransformData::SetRevisionNumber

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 55 · function

```
void FAnimRuntimeTrackTransformData::SetRevisionNumber(uint32 InRevisionNumber)
```

Выполняет присваивание RevisionNumber из InRevisionNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в RevisionNumber значение InRevisionNumber
```

<a id="sym-1283299"></a>

## FAnimRuntimeTrackTransformData::GetRevisionNumber

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 60 · function

```
uint32 FAnimRuntimeTrackTransformData::GetRevisionNumber() const
```

AST · строки 60–63

```
62 Возвращает RevisionNumber
```

<a id="sym-1283300"></a>

## FAnimRuntimeTrackData::SetData

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 77 · function

```
void FAnimRuntimeTrackData::SetData(const FAnimRuntimeTrackData & RHS)
```

AST · строки 77–80

```
79 Записывает в *this значение RHS
```

<a id="sym-1283301"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 83 · function

```
FArchive & operator <<(FArchive & Ar,FAnimRuntimeTrackData & Data)
```

Границы Ctags · строки 83–87

```
86 Возвращает Ar
```

<a id="sym-1283302"></a>

## FAnimRuntimeTransformProviderRenderData::~FAnimRuntimeTransformProviderRenderData

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 94 · prototype

```
FAnimRuntimeTransformProviderRenderData::~FAnimRuntimeTransformProviderRenderData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314680)

<a id="sym-1283303"></a>

## FAnimRuntimeTransformProviderRenderData::Patch

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 97 · prototype

```
void FAnimRuntimeTransformProviderRenderData::Patch(FAnimRuntimeTrackPool::FPatch && Patch)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314683)

<a id="sym-1283304"></a>

## FAnimRuntimeTransformProviderRenderData::InsertProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 98 · prototype

```
void FAnimRuntimeTransformProviderRenderData::InsertProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314681)

<a id="sym-1283305"></a>

## FAnimRuntimeTransformProviderRenderData::RemoveProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 99 · prototype

```
void FAnimRuntimeTransformProviderRenderData::RemoveProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314682)

<a id="sym-1283306"></a>

## FAnimRuntimeTrackAllocation::IsValid

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 113 · function

```
bool FAnimRuntimeTrackAllocation::IsValid() const
```

AST · строки 113–116

```
115 Возвращает Index != INDEX_NONE && Current != nullptr
```

<a id="sym-1283307"></a>

## FAnimRuntimeTransformProviderProxy::FAnimRuntimeTransformProviderProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 125 · function

```
FAnimRuntimeTransformProviderProxy::FAnimRuntimeTransformProviderProxy(FInstancedSkinningSceneExtensionProxy * InSceneExtensionProxy,FAnimRuntimeTransformProviderRenderData & InRenderData)
```

AST · строки 125–129

```
126 Инициализирует — : SceneExtensionProxy(InSceneExtensionProxy) , RenderData(InRenderData) , Tracks(InRenderData.Tracks)
129 Пустое тело функции.
```

<a id="sym-1283308"></a>

## FAnimRuntimeTransformProviderProxy::CreateRenderThreadResources

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 132 · prototype

```
void FAnimRuntimeTransformProviderProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314686)

<a id="sym-1283309"></a>

## FAnimRuntimeTransformProviderProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 133 · prototype

```
void FAnimRuntimeTransformProviderProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314687)

<a id="sym-1283310"></a>

## FAnimRuntimeTransformProviderProxy::GetTracks

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 135 · function

```
FAnimRuntimeTrackPool & FAnimRuntimeTransformProviderProxy::GetTracks()
```

Границы Ctags · строки 135–138

```
137 Возвращает Tracks
```

<a id="sym-1283311"></a>

## FAnimRuntimeTransformProviderProxy::GetSceneExtensionProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 140 · function

```
const FInstancedSkinningSceneExtensionProxy * FAnimRuntimeTransformProviderProxy::GetSceneExtensionProxy() const
```

AST · строки 140–143

```
142 Возвращает SceneExtensionProxy
```

<a id="sym-1283312"></a>

## IAnimRuntimeTransformProvider::~IAnimRuntimeTransformProvider

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 157 · prototype

```
IAnimRuntimeTransformProvider::~IAnimRuntimeTransformProvider()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283313"></a>

## IAnimRuntimeTransformProvider::RegisterProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 159 · function

```
void IAnimRuntimeTransformProvider::RegisterProxy(FAnimRuntimeTransformProviderProxy * Proxy)
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1283314"></a>

## IAnimRuntimeTransformProvider::UnregisterProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 160 · function

```
void IAnimRuntimeTransformProvider::UnregisterProxy(FAnimRuntimeTransformProviderProxy * Proxy)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1283315"></a>

## UAnimRuntimeTransformProviderData::IsEnabled

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 169 · prototype

```
bool UAnimRuntimeTransformProviderData::IsEnabled() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314688)

<a id="sym-1283316"></a>

## UAnimRuntimeTransformProviderData::GetTransformProviderID

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 170 · prototype

```
const FGuid & UAnimRuntimeTransformProviderData::GetTransformProviderID() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314689)

<a id="sym-1283317"></a>

## UAnimRuntimeTransformProviderData::GetUniqueAnimationCount

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 171 · prototype

```
uint32 UAnimRuntimeTransformProviderData::GetUniqueAnimationCount() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314690)

<a id="sym-1283318"></a>

## UAnimRuntimeTransformProviderData::UsesSkeletonBatching

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 172 · prototype

```
bool UAnimRuntimeTransformProviderData::UsesSkeletonBatching() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314691)

<a id="sym-1283319"></a>

## UAnimRuntimeTransformProviderData::HasAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 173 · prototype

```
bool UAnimRuntimeTransformProviderData::HasAnimationBounds() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314692)

<a id="sym-1283320"></a>

## UAnimRuntimeTransformProviderData::GetAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 174 · prototype

```
bool UAnimRuntimeTransformProviderData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314693)

<a id="sym-1283321"></a>

## UAnimRuntimeTransformProviderData::GetSkinningDataOffset

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 175 · prototype

```
uint32 UAnimRuntimeTransformProviderData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314694)

<a id="sym-1283322"></a>

## UAnimRuntimeTransformProviderData::BeginDestroy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 176 · prototype

```
void UAnimRuntimeTransformProviderData::BeginDestroy()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314695)

<a id="sym-1283323"></a>

## UAnimRuntimeTransformProviderData::Serialize

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 177 · prototype

```
void UAnimRuntimeTransformProviderData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314698)

<a id="sym-1283324"></a>

## UAnimRuntimeTransformProviderData::CreateRenderProxy

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 179 · prototype

```
FTransformProviderRenderProxy * UAnimRuntimeTransformProviderData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314699)

<a id="sym-1283325"></a>

## UAnimRuntimeTransformProviderData::CreateAnimRuntimeTransformProviderData

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 183 · prototype

```
UAnimRuntimeTransformProviderData * UAnimRuntimeTransformProviderData::CreateAnimRuntimeTransformProviderData(UInstancedSkinnedMeshComponent * Owner)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314700)

<a id="sym-1283326"></a>

## UAnimRuntimeTransformProviderData::AllocateTrack

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 187 · prototype

```
int32 UAnimRuntimeTransformProviderData::AllocateTrack()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314705)

Комментарий исходника

```
Allocates a new track and returns a set of current and (optionally) previous transforms. The data should be filled prior to calling SubmitChanges.
```

<a id="sym-1283327"></a>

## UAnimRuntimeTransformProviderData::AllocateTrack

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 190 · prototype

```
FAnimRuntimeTrackAllocation UAnimRuntimeTransformProviderData::AllocateTrack(EPreviousBoneTransformUpdateMode UpdateMode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314706)

Комментарий исходника

```
Allocates a new track and returns a set of current and (optionally) previous transforms. The data should be filled prior to calling SubmitChanges.
```

<a id="sym-1283328"></a>

## UAnimRuntimeTransformProviderData::UpdateTrack

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 193 · prototype

```
FAnimRuntimeTrackAllocation UAnimRuntimeTransformProviderData::UpdateTrack(int32 TrackIndex,EPreviousBoneTransformUpdateMode UpdateMode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314707)

Комментарий исходника

```
Updates an existing track and returns a set of current and (optionally) previous transforms. The data should be filled prior to calling SubmitChanges.
```

<a id="sym-1283329"></a>

## UAnimRuntimeTransformProviderData::DeallocateTrack

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 197 · prototype

```
bool UAnimRuntimeTransformProviderData::DeallocateTrack(int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314708)

Комментарий исходника

```
Deallocates a track. Returns whether the deallocation succeeded.
```

<a id="sym-1283330"></a>

## UAnimRuntimeTransformProviderData::SubmitChanges

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 201 · prototype

```
void UAnimRuntimeTransformProviderData::SubmitChanges()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314701)

Комментарий исходника

```
Submits all pending changes to rendering.
```

<a id="sym-1283331"></a>

## UAnimRuntimeTransformProviderData::IsValidIndex

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 204 · function

```
bool UAnimRuntimeTransformProviderData::IsValidIndex(int32 TrackIndex) const
```

Возвращает результат Tracks.IsValidIndex с аргументами TrackIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Tracks.IsValidIndex(TrackIndex)
```

<a id="sym-1283332"></a>

## UAnimRuntimeTransformProviderData::AcquireTrackData

Source/Runtime/Engine/Classes/Animation/AnimRuntimeTransformProviderData.h, строка 210 · prototype

```
FAnimRuntimeTrackData UAnimRuntimeTransformProviderData::AcquireTrackData(EPreviousBoneTransformUpdateMode UpdateMode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314703)

<a id="sym-1283333"></a>

## FAnimSequenceTrackContainer::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 54 · prototype

```
FAnimSequenceTrackContainer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283334"></a>

## FAnimSequenceTrackContainer::Initialize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 63 · function

```
void FAnimSequenceTrackContainer::Initialize(int32 NumNode)
```

AST · строки 63–69

```
65 Вызывает AnimationTracks.Empty(NumNode)
66 Вызывает AnimationTracks.AddZeroed(NumNode)
67 Вызывает TrackNames.Empty(NumNode)
68 Вызывает TrackNames.AddZeroed(NumNode)
```

<a id="sym-1283335"></a>

## FAnimSequenceTrackContainer::Initialize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 71 · function

```
void FAnimSequenceTrackContainer::Initialize(TArray<FName> InTrackNames)
```

AST · строки 71–77

```
73 Записывает в TrackNames значение MoveTemp(InTrackNames)
74 Объявляет — const int32 NumNode = TrackNames.Num();
75 Вызывает AnimationTracks.Empty(NumNode)
76 Вызывает AnimationTracks.AddZeroed(NumNode)
```

<a id="sym-1283336"></a>

## FAnimSequenceTrackContainer::GetNum

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 79 · function

```
int32 FAnimSequenceTrackContainer::GetNum() const
```

AST · строки 79–83

```
81 Вызывает check (TrackNames.Num() == AnimationTracks.Num())
82 Возвращает (AnimationTracks.Num())
```

<a id="sym-1283337"></a>

## FTranslationTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 92 · prototype

```
FTranslationTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283338"></a>

## FRotationTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 107 · prototype

```
FRotationTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283339"></a>

## FScaleTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 122 · prototype

```
FScaleTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283340"></a>

## FCurveTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 140 · prototype

```
FCurveTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283341"></a>

## FCurveTrack::IsValidCurveTrack

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 149 · prototype

```
bool FCurveTrack::IsValidCurveTrack()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314718)

Комментарий исходника

```
Returns true if valid curve weight exists in the array
```

<a id="sym-1283342"></a>

## FCurveTrack::CompressCurveWeights

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 154 · prototype

```
bool FCurveTrack::CompressCurveWeights()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314719)

Комментарий исходника

```
This is very simple cut to 1 key method if all is same since I see so many redundant same value in every frame 
 Eventually this can get more complicated 
 Will return true if compressed to 1. Return false otherwise *
```

<a id="sym-1283343"></a>

## FCompressedTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 160 · prototype

```
FCompressedTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283344"></a>

## FCompressedTrack::FCompressedTrack

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 175 · function

```
FCompressedTrack::FCompressedTrack()
```

AST · строки 175–185

```
177 Цикл — for (int32 ElementIndex = 0; ElementIndex < 3; ElementIndex++)
179   Записывает в Mins[ElementIndex] значение 0
181 Цикл — for (int32 ElementIndex = 0; ElementIndex < 3; ElementIndex++)
183   Записывает в Ranges[ElementIndex] значение 0
```

<a id="sym-1283345"></a>

## UAnimSequence::Serialize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 373 · prototype

```
void UAnimSequence::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314737)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1283346"></a>

## UAnimSequence::PostInitProperties

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 374 · prototype

```
void UAnimSequence::PostInitProperties()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314721)

<a id="sym-1283347"></a>

## UAnimSequence::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 375 · prototype

```
void UAnimSequence::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314747)

<a id="sym-1283348"></a>

## UAnimSequence::PreSave

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 376 · prototype

```
void UAnimSequence::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314746)

<a id="sym-1283349"></a>

## UAnimSequence::GetPreloadDependencies

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 377 · prototype

```
void UAnimSequence::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314743)

<a id="sym-1283350"></a>

## UAnimSequence::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 379 · prototype

```
void UAnimSequence::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314752)

<a id="sym-1283351"></a>

## UAnimSequence::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 380 · prototype

```
void UAnimSequence::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314753)

<a id="sym-1283352"></a>

## UAnimSequence::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 381 · prototype

```
bool UAnimSequence::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314755)

<a id="sym-1283353"></a>

## UAnimSequence::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 382 · prototype

```
void UAnimSequence::WillNeverCacheCookedPlatformDataAgain()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314725)

<a id="sym-1283354"></a>

## UAnimSequence::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 383 · prototype

```
void UAnimSequence::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314726)

<a id="sym-1283355"></a>

## UAnimSequence::IsDataValid

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 384 · prototype

```
EDataValidationResult UAnimSequence::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314749)

<a id="sym-1283356"></a>

## UAnimSequence::BeginDestroy

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 386 · prototype

```
void UAnimSequence::BeginDestroy()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314750)

<a id="sym-1283357"></a>

## UAnimSequence::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 387 · prototype

```
bool UAnimSequence::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314751)

<a id="sym-1283358"></a>

## UAnimSequence::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 388 · prototype

```
void UAnimSequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314722)

<a id="sym-1283359"></a>

## UAnimSequence::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 390 · prototype

```
void UAnimSequence::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314723)

<a id="sym-1283360"></a>

## UAnimSequence::AddReferencedObjects

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 392 · prototype

```
void UAnimSequence::AddReferencedObjects(UObject * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314724)

<a id="sym-1283361"></a>

## UAnimSequence::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 396 · prototype

```
bool UAnimSequence::IsValidAdditive() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314802)

Комментарий исходника

```
~ Begin UAnimationAsset Interface
```

<a id="sym-1283362"></a>

## UAnimSequence::GetUniqueMarkerNames

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 397 · function

```
TArray<FName> * UAnimSequence::GetUniqueMarkerNames()
```

Применяет унарный оператор & к UniqueMarkerNames и возвращает результат.

AST · строки 397–397

```
397 Возвращает &UniqueMarkerNames
```

<a id="sym-1283363"></a>

## UAnimSequence::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 399 · prototype

```
bool UAnimSequence::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314807)

<a id="sym-1283364"></a>

## UAnimSequence::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 400 · prototype

```
void UAnimSequence::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314809)

<a id="sym-1283365"></a>

## UAnimSequence::OnSetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 401 · prototype

```
void UAnimSequence::OnSetSkeleton(USkeleton * NewSkeleton)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314836)

<a id="sym-1283366"></a>

## UAnimSequence::HandleAssetPlayerTickedInternal

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 406 · prototype

```
void UAnimSequence::HandleAssetPlayerTickedInternal(FAnimAssetTickContext & Context,const float PreviousTime,const float MoveDelta,const FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314759)

Комментарий исходника

```
~ Begin UAnimSequenceBase Interface
```

<a id="sym-1283367"></a>

## UAnimSequence::HasRootMotion

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 407 · function

```
bool UAnimSequence::HasRootMotion() const
```

AST · строки 407–407

```
407 Возвращает bEnableRootMotion
```

<a id="sym-1283368"></a>

## UAnimSequence::RefreshCacheData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 408 · prototype

```
void UAnimSequence::RefreshCacheData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314817)

<a id="sym-1283369"></a>

## UAnimSequence::GetAdditiveAnimType

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 409 · function

```
EAdditiveAnimationType UAnimSequence::GetAdditiveAnimType() const
```

AST · строки 409–409

```
409 Возвращает AdditiveAnimType
```

<a id="sym-1283370"></a>

## UAnimSequence::GetNumberOfSampledKeys

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 410 · prototype

```
int32 UAnimSequence::GetNumberOfSampledKeys() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314818)

<a id="sym-1283371"></a>

## UAnimSequence::GetSamplingFrameRate

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 411 · function

```
FFrameRate UAnimSequence::GetSamplingFrameRate() const
```

AST · строки 411–411

```
411 Возвращает PlatformTargetFrameRate.Default
```

<a id="sym-1283372"></a>

## UAnimSequence::EvaluateCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 412 · prototype

```
void UAnimSequence::EvaluateCurveData(FBlendedCurve & OutCurve,const FAnimExtractContext & AnimExtractContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314819)

<a id="sym-1283373"></a>

## UAnimSequence::EvaluateCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 413 · prototype

```
float UAnimSequence::EvaluateCurveData(FName CurveName,const FAnimExtractContext & AnimExtractContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314821)

<a id="sym-1283374"></a>

## UAnimSequence::HasCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 415 · prototype

```
bool UAnimSequence::HasCurveData(FName CurveName,bool bForceUseRawData) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314823)

Комментарий исходника

```
This will only check the current platform its compressed data (if valid)
```

<a id="sym-1283375"></a>

## UAnimSequence::ExtractRootMotion

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 420 · prototype

```
FTransform UAnimSequence::ExtractRootMotion(const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314761)

Комментарий исходника

```
Extract Root Motion transform from the animation
```

<a id="sym-1283376"></a>

## UAnimSequence::ExtractRootMotionFromRange

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 422 · prototype

```
FTransform UAnimSequence::ExtractRootMotionFromRange(double StartTime,double EndTime,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314762)

Комментарий исходника

```
Extract Root Motion transform from a contiguous position range (no looping)
```

<a id="sym-1283377"></a>

## UAnimSequence::ExtractRootTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 424 · prototype

```
FTransform UAnimSequence::ExtractRootTrackTransform(const FAnimExtractContext & ExtractionContext,const FBoneContainer * RequiredBones) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314760)

Комментарий исходника

```
Extract the transform from the root track for the given animation position
```

<a id="sym-1283378"></a>

## UAnimSequence::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 427 · prototype

```
void UAnimSequence::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314764)

Комментарий исходника

```
Begin Transform related functions
```

<a id="sym-1283379"></a>

## UAnimSequence::GetBonePose

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 437 · prototype

```
void UAnimSequence::GetBonePose(struct FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314765)

Комментарий исходника

```
Get Bone Transform of the Time given, relative to Parent for all RequiredBones
This returns different transform based on additive or not. Or what kind of additive.

@param	OutAnimationPoseData  [out] Animation Pose related data to populate
@param	ExtractionContext	  Extraction Context (position, looping, root motion, etc.)
@param	bForceUseRawData	  Whether or not to forcefully try to sample the animation data model
```

<a id="sym-1283380"></a>

## UAnimSequence::UpdateCompressedCurveName

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 441 · prototype

```
void UAnimSequence::UpdateCompressedCurveName(const FName & OldCurveName,const FName & NewCurveName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314776)

<a id="sym-1283381"></a>

## UAnimSequence::SetRetargetSourceAsset

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 448 · prototype

```
void UAnimSequence::SetRetargetSourceAsset(USkeletalMesh * InRetargetSourceAsset)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314780)

Комментарий исходника

```
Assigns the passed skeletal mesh to the retarget source
```

<a id="sym-1283382"></a>

## UAnimSequence::ClearRetargetSourceAsset

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 452 · prototype

```
void UAnimSequence::ClearRetargetSourceAsset()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314782)

Комментарий исходника

```
Resets the retarget source asset
```

<a id="sym-1283383"></a>

## UAnimSequence::GetRetargetSourceAsset

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 456 · prototype

```
const TSoftObjectPtr<USkeletalMesh> & UAnimSequence::GetRetargetSourceAsset() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314781)

Комментарий исходника

```
Returns the retarget source asset soft object pointer.
```

<a id="sym-1283384"></a>

## UAnimSequence::UpdateRetargetSourceAssetData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 461 · prototype

```
void UAnimSequence::UpdateRetargetSourceAssetData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314783)

Комментарий исходника

```
Update the retarget data pose from the source, if it exist, else clears the retarget data pose saved in RetargetSourceAssetReferencePose.
Warning : This function calls LoadSynchronous at the retarget source asset soft object pointer, so it can not be used at PostLoad
```

<a id="sym-1283385"></a>

## UAnimSequence::UpdateFrameRate_DeprecatedLoad

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 467 · prototype

```
void UAnimSequence::UpdateFrameRate_DeprecatedLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314739)

Комментарий исходника

```
Updates the stored sampling frame-rate using the sequence length and number of sampling keys
```

<a id="sym-1283386"></a>

## UAnimSequence::GetRetargetTransforms

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 471 · prototype

```
const TArray<FTransform> & UAnimSequence::GetRetargetTransforms() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314784)

<a id="sym-1283387"></a>

## UAnimSequence::GetRetargetTransformsSourceName

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 472 · prototype

```
FName UAnimSequence::GetRetargetTransformsSourceName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314785)

<a id="sym-1283388"></a>

## UAnimSequence::RetargetBoneTransform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 482 · prototype

```
void UAnimSequence::RetargetBoneTransform(FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FBoneContainer & RequiredBones,const bool bIsBakedAdditive) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314786)

Комментарий исходника

```
Retarget a single bone transform, to apply right after extraction.

@param	BoneTransform		BoneTransform to read/write from.
@param	SkeletonBoneIndex	Bone Index in USkeleton.
@param	BoneIndex			Bone Index in Bone Transform array.
@param	RequiredBones		BoneContainer
```

<a id="sym-1283389"></a>

## UAnimSequence::GetBonePose_Additive

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 490 · prototype

```
void UAnimSequence::GetBonePose_Additive(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314766)

Комментарий исходника

```
Get Bone Transform of the additive animation for the Time given, relative to Parent for all RequiredBones

@param	OutAnimationPoseData	[out] Output pose data
@param	ExtractionContext		Extraction Context (position, looping, root motion, etc.)
```

<a id="sym-1283390"></a>

## UAnimSequence::GetAdditiveBasePose

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 498 · prototype

```
void UAnimSequence::GetAdditiveBasePose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314768)

Комментарий исходника

```
Get Bone Transform of the base (reference) pose of the additive animation for the Time given, relative to Parent for all RequiredBones

@param	OutAnimationPoseData	[out] Output pose data
@param	ExtractionContext	Extraction Context (position, looping, root motion, etc.)
```

<a id="sym-1283391"></a>

## UAnimSequence::GetBoneTransform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 508 · prototype

```
void UAnimSequence::GetBoneTransform(FTransform & OutAtom,FSkeletonPoseBoneIndex BoneIndex,const FAnimExtractContext & ExtractionContext,bool bUseRawData) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314757)

Комментарий исходника

```
Get Bone Transform of the Time given, relative to Parent for the Track Given

@param	OutAtom					[out] Output bone transform.
@param	BoneIndex				Index of bone to evaluate.
@param	ExtractionContext		Extraction context containing time and interpolation info.
@param	bUseRawData		If true, use raw animation data instead of compressed data.
```

<a id="sym-1283392"></a>

## UAnimSequence::GetUncompressedRawSize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 516 · prototype

```
int64 UAnimSequence::GetUncompressedRawSize() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314727)

<a id="sym-1283393"></a>

## UAnimSequence::GetApproxRawSize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 521 · prototype

```
int64 UAnimSequence::GetApproxRawSize() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314728)

Комментарий исходника

```
@return		The approximate size of raw animation data.
```

<a id="sym-1283394"></a>

## UAnimSequence::GetApproxBoneRawSize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 526 · prototype

```
int64 UAnimSequence::GetApproxBoneRawSize() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314729)

Комментарий исходника

```
@return		The approximate size of raw bone animation data.
```

<a id="sym-1283395"></a>

## UAnimSequence::GetApproxCurveRawSize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 531 · prototype

```
int64 UAnimSequence::GetApproxCurveRawSize() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314730)

Комментарий исходника

```
@return		The approximate size of raw curve animation data.
```

<a id="sym-1283396"></a>

## UAnimSequence::GetApproxBoneCompressedSize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 537 · prototype

```
int32 UAnimSequence::GetApproxBoneCompressedSize() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314731)

Комментарий исходника

```
@return		The approximate size of compressed animation data for only bones.
```

<a id="sym-1283397"></a>

## UAnimSequence::GetApproxCompressedSize

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 542 · prototype

```
int32 UAnimSequence::GetApproxCompressedSize() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314732)

Комментарий исходника

```
@return		The approximate size of compressed animation data.
```

<a id="sym-1283398"></a>

## UAnimSequence::GetApproxBoneCompressedSize_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 547 · prototype

```
int32 UAnimSequence::GetApproxBoneCompressedSize_Lockless() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314733)

Комментарий исходника

```
@return		The approximate size of compressed animation data for only bones.
```

<a id="sym-1283399"></a>

## UAnimSequence::GetApproxCompressedSize_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 552 · prototype

```
int32 UAnimSequence::GetApproxCompressedSize_Lockless() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314734)

Комментарий исходника

```
@return		The approximate size of compressed animation data.
```

<a id="sym-1283400"></a>

## UAnimSequence::EvaluateCurveData_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 554 · prototype

```
void UAnimSequence::EvaluateCurveData_Lockless(FBlendedCurve & OutCurve,const FAnimExtractContext & AnimExtractContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314820)

<a id="sym-1283401"></a>

## UAnimSequence::EvaluateCurveData_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 555 · prototype

```
float UAnimSequence::EvaluateCurveData_Lockless(FName CurveName,const FAnimExtractContext & AnimExtractContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314822)

<a id="sym-1283402"></a>

## UAnimSequence::ExtractRootTrackTransform_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 556 · prototype

```
FTransform UAnimSequence::ExtractRootTrackTransform_Lockless(const FAnimExtractContext & ExtractionContext,const FBoneContainer * RequiredBones) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314777)

<a id="sym-1283403"></a>

## UAnimSequence::GetBoneTransform_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 558 · prototype

```
void UAnimSequence::GetBoneTransform_Lockless(FTransform & OutAtom,FSkeletonPoseBoneIndex BoneIndex,const FAnimExtractContext & ExtractionContext,bool bForceUseRawData) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314758)

<a id="sym-1283404"></a>

## UAnimSequence::ShouldPerformStripping

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 561 · prototype

```
bool UAnimSequence::ShouldPerformStripping(const bool bPerformFrameStripping,const bool bPerformStrippingOnOddFramedAnims) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314787)

<a id="sym-1283405"></a>

## UAnimSequence::SerializeCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 567 · prototype

```
void UAnimSequence::SerializeCompressedData(FArchive & Ar,bool bDDCData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314789)

Комментарий исходника

```
Write the compressed data to the supplied FArchive
```

<a id="sym-1283406"></a>

## UAnimSequence::SerializeCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 568 · prototype

```
void UAnimSequence::SerializeCompressedData(FArchive & Ar,FCompressedAnimSequence & CompressedData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314790)

<a id="sym-1283407"></a>

## UAnimSequence::OnAnimModelLoaded

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 570 · prototype

```
void UAnimSequence::OnAnimModelLoaded()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314791)

<a id="sym-1283408"></a>

## UAnimSequence::IsCompressedDataValid

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 573 · prototype

```
bool UAnimSequence::IsCompressedDataValid() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314854)

<a id="sym-1283409"></a>

## UAnimSequence::IsBoneCompressedDataValid

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 574 · prototype

```
bool UAnimSequence::IsBoneCompressedDataValid() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314855)

<a id="sym-1283410"></a>

## UAnimSequence::IsCurveCompressedDataValid

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 575 · prototype

```
bool UAnimSequence::IsCurveCompressedDataValid() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314856)

<a id="sym-1283411"></a>

## UAnimSequence::AddKeyToSequence

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 581 · prototype

```
void UAnimSequence::AddKeyToSequence(float Time,const FName & BoneName,const FTransform & AdditiveTransform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314811)

Комментарий исходника

```
Add Key to Transform Curves
```

<a id="sym-1283412"></a>

## UAnimSequence::IsCompressedDataOutOfDate

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 586 · prototype

```
bool UAnimSequence::IsCompressedDataOutOfDate() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314813)

Комментарий исходника

```
Return true if compressed data is invalid or if it is not in sync with the skeleton
```

<a id="sym-1283413"></a>

## UAnimSequence::CreateAnimation

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 591 · prototype

```
bool UAnimSequence::CreateAnimation(class USkeletalMesh * Mesh)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314814)

Комментарий исходника

```
Create Animation Sequence from Reference Pose of the Mesh
```

<a id="sym-1283414"></a>

## UAnimSequence::CreateAnimation

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 595 · prototype

```
bool UAnimSequence::CreateAnimation(class USkeletalMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314815)

Комментарий исходника

```
Create Animation Sequence from the Mesh Component's current bone transform
```

<a id="sym-1283415"></a>

## UAnimSequence::CreateAnimation

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 599 · prototype

```
bool UAnimSequence::CreateAnimation(class UAnimSequence * Sequence)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314816)

Комментарий исходника

```
Create Animation Sequence from the given animation
```

<a id="sym-1283416"></a>

## UAnimSequence::IsValidToPlay

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 604 · prototype

```
bool UAnimSequence::IsValidToPlay() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314738)

Комментарий исходника

```
Add validation check to see if it's being ready to play or not
```

<a id="sym-1283417"></a>

## UAnimSequence::FindSyncMarkerPropertyData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 607 · prototype

```
uint8 * UAnimSequence::FindSyncMarkerPropertyData(int32 SyncMarkerIndex,FArrayProperty * & ArrayProperty)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314812)

Комментарий исходника

```
Get a pointer to the data for a given Anim Notify
```

<a id="sym-1283418"></a>

## UAnimSequence::GetMarkerUpdateCounter

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 609 · function

```
int32 UAnimSequence::GetMarkerUpdateCounter() const
```

AST · строки 609–609

```
609 Возвращает MarkerDataUpdateCounter
```

<a id="sym-1283419"></a>

## UAnimSequence::SortSyncMarkers

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 613 · prototype

```
void UAnimSequence::SortSyncMarkers()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314740)

Комментарий исходника

```
Sort the sync markers array by time, earliest first.
```

<a id="sym-1283420"></a>

## UAnimSequence::RemoveSyncMarkers

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 617 · prototype

```
bool UAnimSequence::RemoveSyncMarkers(const TArray<FName> & MarkersToRemove)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314741)

Комментарий исходника

```
Remove all markers with the specified names
```

<a id="sym-1283421"></a>

## UAnimSequence::RenameSyncMarkers

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 620 · prototype

```
bool UAnimSequence::RenameSyncMarkers(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314742)

Комментарий исходника

```
Rename the markers with the specified name
```

<a id="sym-1283422"></a>

## UAnimSequence::GetCurrentTimeFromMarkers

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 624 · prototype

```
float UAnimSequence::GetCurrentTimeFromMarkers(FMarkerPair & PrevMarker,FMarkerPair & NextMarker,float PositionBetweenMarkers) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314846)

Комментарий исходника

```
Advancing based on markers
```

<a id="sym-1283423"></a>

## UAnimSequence::AdvanceMarkerPhaseAsLeader

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 625 · prototype

```
void UAnimSequence::AdvanceMarkerPhaseAsLeader(bool bLooping,float MoveDelta,const TArray<FName> & ValidMarkerNames,float & CurrentTime,FMarkerPair & PrevMarker,FMarkerPair & NextMarker,TArray<FPassedMarker> & MarkersPassed,const UMirrorDataTable * MirrorTable) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314826)

<a id="sym-1283424"></a>

## UAnimSequence::AdvanceMarkerPhaseAsFollower

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 626 · prototype

```
void UAnimSequence::AdvanceMarkerPhaseAsFollower(const FMarkerTickContext & Context,float DeltaRemaining,bool bLooping,float & CurrentTime,FMarkerPair & PreviousMarker,FMarkerPair & NextMarker,const UMirrorDataTable * MirrorTable) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314843)

<a id="sym-1283425"></a>

## UAnimSequence::GetMarkerIndicesForTime

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 627 · prototype

```
void UAnimSequence::GetMarkerIndicesForTime(float CurrentTime,bool bLooping,const TArray<FName> & ValidMarkerNames,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314844)

<a id="sym-1283426"></a>

## UAnimSequence::GetMarkerSyncPositionFromMarkerIndicies

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 629 · prototype

```
FMarkerSyncAnimPosition UAnimSequence::GetMarkerSyncPositionFromMarkerIndicies(int32 PrevMarker,int32 NextMarker,float CurrentTime,const UMirrorDataTable * MirrorTable) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314845)

<a id="sym-1283427"></a>

## UAnimSequence::GetMarkerIndicesForPosition

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 630 · prototype

```
void UAnimSequence::GetMarkerIndicesForPosition(const FMarkerSyncAnimPosition & SyncPosition,bool bLooping,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker,float & CurrentTime,const UMirrorDataTable * MirrorTable) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314847)

<a id="sym-1283428"></a>

## UAnimSequence::GetFirstMatchingPosFromMarkerSyncPos

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 632 · prototype

```
float UAnimSequence::GetFirstMatchingPosFromMarkerSyncPos(const FMarkerSyncAnimPosition & InMarkerSyncGroupPosition) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314849)

<a id="sym-1283429"></a>

## UAnimSequence::GetNextMatchingPosFromMarkerSyncPos

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 633 · prototype

```
float UAnimSequence::GetNextMatchingPosFromMarkerSyncPos(const FMarkerSyncAnimPosition & InMarkerSyncGroupPosition,const float & StartingPosition) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314850)

<a id="sym-1283430"></a>

## UAnimSequence::GetPrevMatchingPosFromMarkerSyncPos

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 634 · prototype

```
float UAnimSequence::GetPrevMatchingPosFromMarkerSyncPos(const FMarkerSyncAnimPosition & InMarkerSyncGroupPosition,const float & StartingPosition) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314851)

<a id="sym-1283431"></a>

## UAnimSequence::EnableRootMotionSettingFromMontage

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 637 · prototype

```
void UAnimSequence::EnableRootMotionSettingFromMontage(bool bInEnableRootMotion,const ERootMotionRootLock::Type InRootMotionRootLock)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314852)

Комментарий исходника

```
to support anim sequence base to all montages
```

<a id="sym-1283432"></a>

## UAnimSequence::GetEnableRootMotionSettingFromMontage

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 638 · prototype

```
bool UAnimSequence::GetEnableRootMotionSettingFromMontage() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314853)

<a id="sym-1283433"></a>

## UAnimSequence::GetAdditiveBasePose

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 641 · function

```
class:UAnimSequence * UAnimSequence::GetAdditiveBasePose() const
```

AST · строки 641–649

```
643 Если (IsValidAdditive())
645   Возвращает RefPoseSeq
648 Возвращает nullptr
```

<a id="sym-1283434"></a>

## UAnimSequence::CanBakeAdditive

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 652 · prototype

```
bool UAnimSequence::CanBakeAdditive() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314792)

Комментарий исходника

```
Is this animation valid for baking into additive
```

<a id="sym-1283435"></a>

## UAnimSequence::DoesSequenceContainZeroScale

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 655 · prototype

```
bool UAnimSequence::DoesSequenceContainZeroScale() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314793)

Комментарий исходника

```
Test whether at any point we will scale a bone to 0 (needed for validating additive anims)
```

<a id="sym-1283436"></a>

## UAnimSequence::FlagDependentAnimationsAsRawDataOnly

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 658 · prototype

```
void UAnimSequence::FlagDependentAnimationsAsRawDataOnly() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314795)

Комментарий исходника

```
Helper function to allow us to notify animations that depend on us that they need to update
```

<a id="sym-1283437"></a>

## UAnimSequence::UpdateDependentStreamingAnimations

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 661 · prototype

```
void UAnimSequence::UpdateDependentStreamingAnimations() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314796)

Комментарий исходника

```
Helper function to allow us to update streaming animations that depend on us with our data when we are updated
```

<a id="sym-1283438"></a>

## UAnimSequence::ResetAnimation

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 664 · prototype

```
void UAnimSequence::ResetAnimation()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314797)

Комментарий исходника

```
Resets Bone Animation, Curve data and Notify tracks *
```

<a id="sym-1283439"></a>

## UAnimSequence::GetBonePose_AdditiveMeshRotationOnly

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 675 · prototype

```
void UAnimSequence::GetBonePose_AdditiveMeshRotationOnly(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314769)

Комментарий исходника

```
Get Bone Transform of the animation for the Time given, relative to Parent for all RequiredBones
This return mesh rotation only additive pose

@param	OutAnimationPoseData	[out] Output pose data
@param	ExtractionContext		Extraction Context (position, looping, root motion, etc.)
```

<a id="sym-1283440"></a>

## UAnimSequence::CanEvaluateRawAnimationData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 679 · prototype

```
bool UAnimSequence::CanEvaluateRawAnimationData() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314770)

Комментарий исходника

```
Returns whether or not evaluation of the raw (source) animation data is possible according to whether or not the (editor only) data has been stripped
```

<a id="sym-1283441"></a>

## UAnimSequence::RemapTracksToNewSkeleton

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 686 · prototype

```
void UAnimSequence::RemapTracksToNewSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314805)

Комментарий исходника

```
Remap Tracks to New Skeleton
```

<a id="sym-1283442"></a>

## UAnimSequence::GetSpaceBasedAnimationData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 689 · prototype

```
int32 UAnimSequence::GetSpaceBasedAnimationData(TArray<TArray<FTransform>> & AnimationDataInComponentSpace) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314810)

Комментарий исходника

```
Retargeting functions
```

<a id="sym-1283443"></a>

## UAnimSequence::RefreshSyncMarkerDataFromAuthored

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 694 · prototype

```
void UAnimSequence::RefreshSyncMarkerDataFromAuthored()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314824)

Комментарий исходника

```
Refresh sync marker data
```

<a id="sym-1283444"></a>

## UAnimSequence::ValidateCurrentPosition

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 697 · prototype

```
void UAnimSequence::ValidateCurrentPosition(const FMarkerSyncAnimPosition & Position,bool bPlayingForwards,bool bLooping,float & CurrentTime,FMarkerPair & PreviousMarker,FMarkerPair & NextMarker,const UMirrorDataTable * MirrorTable=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314831)

Комментарий исходника

```
Take a set of marker positions and validates them against a requested start position, updating them as desired
```

<a id="sym-1283445"></a>

## UAnimSequence::EvaluateAttributes

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 708 · prototype

```
void UAnimSequence::EvaluateAttributes(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext,bool bUseRawData) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314835)

<a id="sym-1283446"></a>

## UAnimSequence::SynchronousAnimatedBoneAttributesCompression

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 711 · prototype

```
void UAnimSequence::SynchronousAnimatedBoneAttributesCompression()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314837)

<a id="sym-1283447"></a>

## UAnimSequence::MoveAttributesToModel

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 712 · prototype

```
void UAnimSequence::MoveAttributesToModel()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314841)

<a id="sym-1283448"></a>

## UAnimSequence::OnModelModified

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 715 · prototype

```
void UAnimSequence::OnModelModified(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & Payload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314860)

Комментарий исходника

```
Begin UAnimSequenceBase virtual overrides
```

<a id="sym-1283449"></a>

## UAnimSequence::PopulateModel

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 716 · prototype

```
void UAnimSequence::PopulateModel()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314858)

<a id="sym-1283450"></a>

## UAnimSequence::EnsureValidRawDataGuid

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 719 · prototype

```
void UAnimSequence::EnsureValidRawDataGuid()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314857)

<a id="sym-1283451"></a>

## UAnimSequence::CalculateNumberOfSampledKeys

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 720 · prototype

```
void UAnimSequence::CalculateNumberOfSampledKeys()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314864)

<a id="sym-1283452"></a>

## UAnimSequence::DeleteBoneAnimationData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 721 · prototype

```
void UAnimSequence::DeleteBoneAnimationData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314801)

<a id="sym-1283453"></a>

## UAnimSequence::DeleteDeprecatedRawAnimationData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 722 · prototype

```
void UAnimSequence::DeleteDeprecatedRawAnimationData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314798)

<a id="sym-1283454"></a>

## UAnimSequence::DeleteNotifyTrackData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 724 · prototype

```
void UAnimSequence::DeleteNotifyTrackData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314799)

<a id="sym-1283455"></a>

## UAnimSequence::ResetCompressionSettings

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 726 · prototype

```
void UAnimSequence::ResetCompressionSettings()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314800)

Комментарий исходника

```
Resets the bone and curve compression settings to the project default
```

<a id="sym-1283456"></a>

## UAnimSequence::CreateDerivedDataKeyHash

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 757 · prototype

```
FIoHash UAnimSequence::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314866)

<a id="sym-1283457"></a>

## UAnimSequence::CreateDerivedDataKeyString

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 758 · prototype

```
FString UAnimSequence::CreateDerivedDataKeyString(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314869)

<a id="sym-1283458"></a>

## UAnimSequence::CreateDerivedDataKey

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 760 · prototype

```
bool UAnimSequence::CreateDerivedDataKey(const ITargetPlatform * TargetPlatform,FArchive & Output) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314867)

Комментарий исходника

```
Archive-based key generation — writes key data directly to archive without allocating an intermediate FString. Opt-in via a.AnimSequence.UseBinaryDDCKey.
```

<a id="sym-1283459"></a>

## UAnimSequence::BeginCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 762 · prototype

```
FIoHash UAnimSequence::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314872)

<a id="sym-1283460"></a>

## UAnimSequence::PollCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 763 · prototype

```
bool UAnimSequence::PollCacheDerivedData(const FIoHash & KeyHash) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314873)

<a id="sym-1283461"></a>

## UAnimSequence::EndCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 764 · prototype

```
void UAnimSequence::EndCacheDerivedData(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314874)

<a id="sym-1283462"></a>

## UAnimSequence::TryCancelAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 784 · prototype

```
bool UAnimSequence::TryCancelAsyncTasks()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314888)

<a id="sym-1283463"></a>

## UAnimSequence::WaitForAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 785 · prototype

```
bool UAnimSequence::WaitForAsyncTasks(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314889)

<a id="sym-1283464"></a>

## UAnimSequence::FinishAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 786 · prototype

```
void UAnimSequence::FinishAsyncTasks()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314891)

<a id="sym-1283465"></a>

## UAnimSequence::Reschedule

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 787 · prototype

```
void UAnimSequence::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314893)

<a id="sym-1283466"></a>

## UAnimSequence::IsAsyncTaskComplete

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 788 · prototype

```
bool UAnimSequence::IsAsyncTaskComplete() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314890)

<a id="sym-1283467"></a>

## UAnimSequence::IsCompiling

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 789 · prototype

```
bool UAnimSequence::IsCompiling() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314879)

<a id="sym-1283468"></a>

## UAnimSequence::RequiresResidency

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 790 · prototype

```
bool UAnimSequence::RequiresResidency(const FIoHash & InKeyHash) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314882)

<a id="sym-1283469"></a>

## UAnimSequence::ValidateCompressionSettings

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 792 · prototype

```
void UAnimSequence::ValidateCompressionSettings()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314870)

<a id="sym-1283470"></a>

## UAnimSequence::GetPlatformCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 794 · prototype

```
const FCompressedAnimSequence & UAnimSequence::GetPlatformCompressedData(const ITargetPlatform * InTargetPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314775)

<a id="sym-1283471"></a>

## UAnimSequence::ShouldUseRawDataForPoseExtraction

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 798 · prototype

```
bool UAnimSequence::ShouldUseRawDataForPoseExtraction(const FBoneContainer & RequiredBones,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314832)

Комментарий исходника

```
Whether or not RawData should be sampled during pose extraction, either because compressed data is not available or through user directive
```

<a id="sym-1283472"></a>

## UAnimSequence::ShouldUseRawDataForPoseExtraction_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 799 · prototype

```
bool UAnimSequence::ShouldUseRawDataForPoseExtraction_Lockless(const FBoneContainer & RequiredBones,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314833)

<a id="sym-1283473"></a>

## UAnimSequence::ShouldUseRawDataForPoseExtraction_Lockless

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 800 · prototype

```
bool UAnimSequence::ShouldUseRawDataForPoseExtraction_Lockless(const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314834)

<a id="sym-1283474"></a>

## UAnimSequence::ClearAllCompressionData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 803 · prototype

```
void UAnimSequence::ClearAllCompressionData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314880)

Комментарий исходника

```
Clears all currently cached compressed data (all platform data)
```

<a id="sym-1283475"></a>

## UAnimSequence::ClearCompressionData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 805 · prototype

```
void UAnimSequence::ClearCompressionData(const FIoHash & InKeyHash)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314881)

Комментарий исходника

```
Clears compressed data, if currently cached, for specified hash
```

<a id="sym-1283476"></a>

## UAnimSequence::HasCompressedDataForHash

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 807 · prototype

```
bool UAnimSequence::HasCompressedDataForHash(const FIoHash & InKeyHash) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314754)

Комментарий исходника

```
Whether or not compressed data, for specified hash, is currently cached
```

<a id="sym-1283477"></a>

## UAnimSequence::GetPlatformCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 811 · prototype

```
const FCompressedAnimSequence & UAnimSequence::GetPlatformCompressedData(const FAnimExtractContext & AnimExtractContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314772)

Комментарий исходника

```
Returns compressed animation data for specified Hash or TargetPlatform (not thread-safe see FCompressedAnimationDataReadScope and FCompressedAnimationResidencyScope)
```

<a id="sym-1283478"></a>

## UAnimSequence::GetPlatformCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 812 · prototype

```
FCompressedAnimSequence & UAnimSequence::GetPlatformCompressedData(const FAnimExtractContext & AnimExtractContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314773)

<a id="sym-1283479"></a>

## UAnimSequence::GetPlatformCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 813 · prototype

```
FCompressedAnimSequence & UAnimSequence::GetPlatformCompressedData(const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314774)

<a id="sym-1283480"></a>

## UAnimSequence::GetCompressedData_Internal

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 816 · prototype

```
const FCompressedAnimSequence & UAnimSequence::GetCompressedData_Internal() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314771)

Комментарий исходника

```
Returns compressed animation data for the current platform (not thread-safe in editor-builds see FCompressedAnimationDataReadScope and FCompressedAnimationResidencyScope)
```

<a id="sym-1283481"></a>

## UAnimSequence::GetCompressedData_Internal

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 818 · prototype

```
FCompressedAnimSequence & UAnimSequence::GetCompressedData_Internal()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314779)

Комментарий исходника

```
Returns compressed animation data for the current platform (not thread-safe in editor-builds see FCompressedAnimationDataReadScope and FCompressedAnimationResidencyScope)
```

<a id="sym-1283482"></a>

## UAnimSequence::BeginCacheDerivedDataForCurrentPlatform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 821 · prototype

```
void UAnimSequence::BeginCacheDerivedDataForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314877)

<a id="sym-1283483"></a>

## UAnimSequence::CacheDerivedDataForCurrentPlatform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 822 · prototype

```
void UAnimSequence::CacheDerivedDataForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314878)

<a id="sym-1283484"></a>

## UAnimSequence::WaitOnExistingCompression

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 824 · prototype

```
void UAnimSequence::WaitOnExistingCompression(const bool bWantResults=true)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314788)

<a id="sym-1283485"></a>

## UAnimSequence::GetDerivedDataKeyHash

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 827 · prototype

```
FIoHash UAnimSequence::GetDerivedDataKeyHash(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314865)

Комментарий исходника

```
Returns hash identifying compressed animation data with the specified target platform its settings (these can overlap between different platforms due to the settings matching)
```

<a id="sym-1283486"></a>

## UAnimSequence::HasCompressedDataForPlatform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 830 · prototype

```
bool UAnimSequence::HasCompressedDataForPlatform(const ITargetPlatform * InPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314887)

Комментарий исходника

```
Whether or not compressed data, for specified platform, is currently cached
```

<a id="sym-1283487"></a>

## UAnimSequence::CacheDerivedDataForPlatform

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 832 · prototype

```
void UAnimSequence::CacheDerivedDataForPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314875)

Комментарий исходника

```
Synchronous caching of compressed animation data for provided target platform
```

<a id="sym-1283488"></a>

## UAnimSequence::CanBeCompressed

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 835 · prototype

```
bool UAnimSequence::CanBeCompressed() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314871)

Комментарий исходника

```
Whether or not animation sequence can be compressed (dependent on loading state)
```

<a id="sym-1283489"></a>

## UAnimSequence::HasResidency

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 838 · prototype

```
bool UAnimSequence::HasResidency(const ITargetPlatform * InPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314883)

Комментарий исходника

```
Whether or not compressed animation data has been requested to stay resident until released
```

<a id="sym-1283490"></a>

## UAnimSequence::HasResidency

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 839 · prototype

```
bool UAnimSequence::HasResidency(uint32 InReferencerHash) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314884)

<a id="sym-1283491"></a>

## UAnimSequence::RequestResidency

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 841 · prototype

```
void UAnimSequence::RequestResidency(const ITargetPlatform * InPlatform,uint32 InReferencerHash)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314885)

Комментарий исходника

```
Fetches and keeps resident the compressed animation data for the provided target platform (until released)
```

<a id="sym-1283492"></a>

## UAnimSequence::ReleaseResidency

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 843 · prototype

```
void UAnimSequence::ReleaseResidency(const ITargetPlatform * InPlatform,uint32 InReferencerHash)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314886)

Комментарий исходника

```
Releases previously requested residency of compressed animation data
```

<a id="sym-1283493"></a>

## UAnimSequence::GetTargetSamplingFrameRate

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 845 · prototype

```
FFrameRate UAnimSequence::GetTargetSamplingFrameRate(const ITargetPlatform * InPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314876)

<a id="sym-1283494"></a>

## UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 852 · prototype

```
UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence()
```

Явное объявление · строки 852–852

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1283495"></a>

## UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 853 · prototype

```
UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence(const FScopedCompressedAnimSequence &)
```

Явное объявление · строки 853–853

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1283496"></a>

## UAnimSequence::FScopedCompressedAnimSequence::operator =

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 854 · prototype

```
FScopedCompressedAnimSequence & UAnimSequence::FScopedCompressedAnimSequence::operator =(const FScopedCompressedAnimSequence &)
```

Явное объявление · строки 854–854

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1283497"></a>

## UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 855 · prototype

```
UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence(FScopedCompressedAnimSequence &&)
```

Явное объявление · строки 855–855

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1283498"></a>

## UAnimSequence::FScopedCompressedAnimSequence::operator =

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 856 · prototype

```
FScopedCompressedAnimSequence & UAnimSequence::FScopedCompressedAnimSequence::operator =(FScopedCompressedAnimSequence &&)
```

Явное объявление · строки 856–856

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1283499"></a>

## UAnimSequence::FScopedCompressedAnimSequence::operator ->

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 858 · function

```
const FCompressedAnimSequence & UAnimSequence::FScopedCompressedAnimSequence::operator ->() const
```

Границы Ctags · строки 858–858

```
858 Возвращает *CompressedData
```

<a id="sym-1283500"></a>

## UAnimSequence::FScopedCompressedAnimSequence::Get

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 859 · function

```
const FCompressedAnimSequence & UAnimSequence::FScopedCompressedAnimSequence::Get() const
```

Границы Ctags · строки 859–859

```
859 Возвращает *CompressedData
```

<a id="sym-1283501"></a>

## UAnimSequence::FScopedCompressedAnimSequence::~FScopedCompressedAnimSequence

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 861 · function

```
UAnimSequence::FScopedCompressedAnimSequence::~FScopedCompressedAnimSequence()
```

Передаёт управление SharedLock.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 861–864

```
863 Вызывает SharedLock.Reset()
```

<a id="sym-1283502"></a>

## UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 868 · function

```
UAnimSequence::FScopedCompressedAnimSequence::FScopedCompressedAnimSequence(const UAnimSequence * InAnimSequence,const FCompressedAnimSequence * InCompressedData)
```

AST · строки 868–875

```
868 Инициализирует — : CompressedData(InCompressedData)
871 Вызывает check(CompressedData && InAnimSequence)
872 Ветка препроцессора — #if WITH_EDITOR
873   Записывает в SharedLock значение MakeUnique<UE::TSharedLock<UE::FSharedRecursiveMutex>>(InAnimSequence->SharedCompressedDataMutex)
```

<a id="sym-1283503"></a>

## UAnimSequence::GetCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 885 · prototype

```
FScopedCompressedAnimSequence UAnimSequence::GetCompressedData() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314735)

Комментарий исходника

```
Returns scoped version of the compressed AnimSequence, only valid to read when FScopedConstCompressedAnimSequence is in scope (this internally locks CompressedDataLock)
```

<a id="sym-1283504"></a>

## UAnimSequence::GetCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 886 · prototype

```
FScopedCompressedAnimSequence UAnimSequence::GetCompressedData(const FAnimExtractContext & AnimExtractContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314803)

<a id="sym-1283505"></a>

## UAnimSequence::GetCompressedData

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 889 · prototype

```
FScopedCompressedAnimSequence UAnimSequence::GetCompressedData(const ITargetPlatform * InTargetPlatform) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314808)

<a id="sym-1283506"></a>

## UAnimSequence::FCompressedAnimationDataReadScope::FCompressedAnimationDataReadScope

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 894 · function

```
UAnimSequence::FCompressedAnimationDataReadScope::FCompressedAnimationDataReadScope(const UAnimSequence * InAnimSequence)
```

AST · строки 894–898

```
896 Вызывает check(InAnimSequence)
897 Записывает в SharedLock значение MakeUnique<UE::TSharedLock<UE::FSharedRecursiveMutex>>(InAnimSequence->SharedCompressedDataMutex)
```

<a id="sym-1283507"></a>

## UAnimSequence::FCompressedAnimationDataWriteScope::FCompressedAnimationDataWriteScope

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 905 · function

```
UAnimSequence::FCompressedAnimationDataWriteScope::FCompressedAnimationDataWriteScope(const UAnimSequence * InAnimSequence)
```

AST · строки 905–909

```
905 Инициализирует — : AnimSequence(InAnimSequence)
907 Вызывает check(InAnimSequence)
908 Вызывает InAnimSequence->SharedCompressedDataMutex.Lock()
```

<a id="sym-1283508"></a>

## UAnimSequence::FCompressedAnimationDataWriteScope::~FCompressedAnimationDataWriteScope

Source/Runtime/Engine/Classes/Animation/AnimSequence.h, строка 910 · function

```
UAnimSequence::FCompressedAnimationDataWriteScope::~FCompressedAnimationDataWriteScope()
```

Передаёт управление AnimSequence->SharedCompressedDataMutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает AnimSequence->SharedCompressedDataMutex.Unlock()
```

<a id="sym-1283509"></a>

## UAnimSequenceBase::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 76 · prototype

```
void UAnimSequenceBase::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314900)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1283510"></a>

## UAnimSequenceBase::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 77 · prototype

```
bool UAnimSequenceBase::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314897)

<a id="sym-1283511"></a>

## UAnimSequenceBase::PostDuplicate

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 78 · prototype

```
void UAnimSequenceBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314902)

<a id="sym-1283512"></a>

## UAnimSequenceBase::DeclareConstructClasses

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 80 · prototype

```
void UAnimSequenceBase::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314898)

<a id="sym-1283513"></a>

## UAnimSequenceBase::GetResourceSizeEx

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 82 · prototype

```
void UAnimSequenceBase::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314899)

<a id="sym-1283514"></a>

## UAnimSequenceBase::GetPlayLength

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 86 · prototype

```
float UAnimSequenceBase::GetPlayLength() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314903)

Комментарий исходника

```
Returns the total play length of the montage, if played back with a speed of 1.0.
```

<a id="sym-1283515"></a>

## UAnimSequenceBase::SortNotifies

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 89 · prototype

```
void UAnimSequenceBase::SortNotifies()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314904)

Комментарий исходника

```
Sort the Notifies array by time, earliest first.
```

<a id="sym-1283516"></a>

## UAnimSequenceBase::RemoveNotifies

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 92 · prototype

```
bool UAnimSequenceBase::RemoveNotifies(const TArray<FName> & NotifiesToRemove)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314905)

Комментарий исходника

```
Remove the notifies specified
```

<a id="sym-1283517"></a>

## UAnimSequenceBase::RemoveNotifies

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 95 · prototype

```
void UAnimSequenceBase::RemoveNotifies()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314906)

Комментарий исходника

```
Remove all notifies
```

<a id="sym-1283518"></a>

## UAnimSequenceBase::RenameNotifies

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 99 · prototype

```
void UAnimSequenceBase::RenameNotifies(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314907)

Комментарий исходника

```
Renames all named notifies with InOldName to InNewName
```

<a id="sym-1283519"></a>

## UAnimSequenceBase::GetAnimNotifies

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 108 · prototype

```
void UAnimSequenceBase::GetAnimNotifies(const float & StartTime,const float & DeltaTime,FAnimNotifyContext & NotifyContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314909)

Комментарий исходника

```
Retrieves AnimNotifies given a StartTime and a DeltaTime.
Time will be advanced and support looping if bAllowLooping is true.
Supports playing backwards (DeltaTime<0).
Returns notifies between StartTime (exclusive) and StartTime+DeltaTime (inclusive)
```

<a id="sym-1283520"></a>

## UAnimSequenceBase::GetAnimNotifiesFromDeltaPositions

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 116 · prototype

```
void UAnimSequenceBase::GetAnimNotifiesFromDeltaPositions(const float & PreviousPosition,const float & CurrentPosition,FAnimNotifyContext & NotifyContext) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314910)

Комментарий исходника

```
Retrieves AnimNotifies between two time positions. ]PreviousPosition, CurrentPosition]
Between PreviousPosition (exclusive) and CurrentPosition (inclusive).
Supports playing backwards (CurrentPosition<PreviousPosition).
Only supports contiguous range, does NOT support looping and wrapping over.
```

<a id="sym-1283521"></a>

## UAnimSequenceBase::EvaluateCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 119 · prototype

```
void UAnimSequenceBase::EvaluateCurveData(FBlendedCurve & OutCurve,const FAnimExtractContext & AnimExtractContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314930)

Комментарий исходника

```
Evaluate curve data to Instance at the time of CurrentTime *
```

<a id="sym-1283522"></a>

## UAnimSequenceBase::EvaluateCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 121 · prototype

```
float UAnimSequenceBase::EvaluateCurveData(FName CurveName,const FAnimExtractContext & AnimExtractContext,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314931)

<a id="sym-1283523"></a>

## UAnimSequenceBase::GetCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 123 · prototype

```
const FRawCurveTracks & UAnimSequenceBase::GetCurveData() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314932)

<a id="sym-1283524"></a>

## UAnimSequenceBase::HasCurveData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 125 · prototype

```
bool UAnimSequenceBase::HasCurveData(FName CurveName,bool bForceUseRawData=false) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314933)

<a id="sym-1283525"></a>

## UAnimSequenceBase::GetNumberOfSampledKeys

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 128 · prototype

```
int32 UAnimSequenceBase::GetNumberOfSampledKeys() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314917)

Комментарий исходника

```
Return the total number of keys sampled for this animation, including the T0 key *
```

<a id="sym-1283526"></a>

## UAnimSequenceBase::GetSamplingFrameRate

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 131 · prototype

```
FFrameRate UAnimSequenceBase::GetSamplingFrameRate() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314918)

Комментарий исходника

```
Return rate at which the animation is sampled *
```

<a id="sym-1283527"></a>

## UAnimSequenceBase::GetTimeAtFrame

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 134 · prototype

```
float UAnimSequenceBase::GetTimeAtFrame(const int32 Frame) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314919)

Комментарий исходника

```
Get the time at the given frame
```

<a id="sym-1283528"></a>

## UAnimSequenceBase::GetFrameAtTime

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 138 · prototype

```
int32 UAnimSequenceBase::GetFrameAtTime(const float Time) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314921)

Комментарий исходника

```
Get the frame number for the provided time
```

<a id="sym-1283529"></a>

## UAnimSequenceBase::InitializeNotifyTrack

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 141 · prototype

```
void UAnimSequenceBase::InitializeNotifyTrack()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314920)

Комментарий исходника

```
@todo document
```

<a id="sym-1283530"></a>

## UAnimSequenceBase::ClampNotifiesAtEndOfSequence

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 144 · prototype

```
void UAnimSequenceBase::ClampNotifiesAtEndOfSequence()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314924)

Комментарий исходника

```
Fix up any notifies that are positioned beyond the end of the sequence
```

<a id="sym-1283531"></a>

## UAnimSequenceBase::CalculateOffsetForNotify

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 147 · prototype

```
EAnimEventTriggerOffsets::Type UAnimSequenceBase::CalculateOffsetForNotify(float NotifyDisplayTime) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314925)

Комментарий исходника

```
Calculates what (if any) offset should be applied to the trigger time of a notify given its display time
```

<a id="sym-1283532"></a>

## UAnimSequenceBase::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 149 · prototype

```
void UAnimSequenceBase::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314926)

<a id="sym-1283533"></a>

## UAnimSequenceBase::FindNotifyPropertyData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 152 · prototype

```
uint8 * UAnimSequenceBase::FindNotifyPropertyData(int32 NotifyIndex,FArrayProperty * & ArrayProperty)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314927)

Комментарий исходника

```
Get a pointer to the data for a given Anim Notify
```

<a id="sym-1283534"></a>

## UAnimSequenceBase::FindArrayProperty

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 155 · prototype

```
uint8 * UAnimSequenceBase::FindArrayProperty(const TCHAR * PropName,FArrayProperty * & ArrayProperty,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314928)

Комментарий исходника

```
Get a pointer to the data for a given array property item
```

<a id="sym-1283535"></a>

## UAnimSequenceBase::RefreshParentAssetData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 158 · prototype

```
void UAnimSequenceBase::RefreshParentAssetData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314929)

<a id="sym-1283536"></a>

## UAnimSequenceBase::RefreshCacheData

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 162 · prototype

```
void UAnimSequenceBase::RefreshCacheData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314916)

Комментарий исходника

```
update cache data (notify tracks, sync markers)
```

<a id="sym-1283537"></a>

## UAnimSequenceBase::TickAssetPlayer

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 165 · prototype

```
void UAnimSequenceBase::TickAssetPlayer(FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue,FAnimAssetTickContext & Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314911)

Комментарий исходника

```
~ Begin UAnimationAsset Interface
```

<a id="sym-1283538"></a>

## UAnimSequenceBase::TickByMarkerAsFollower

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 168 · prototype

```
void UAnimSequenceBase::TickByMarkerAsFollower(FMarkerTickRecord & Instance,FMarkerTickContext & MarkerContext,float & CurrentTime,float & OutPreviousTime,const float MoveDelta,const bool bLooping,const UMirrorDataTable * MirrorTable=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314912)

<a id="sym-1283539"></a>

## UAnimSequenceBase::TickByMarkerAsLeader

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 169 · prototype

```
void UAnimSequenceBase::TickByMarkerAsLeader(FMarkerTickRecord & Instance,FMarkerTickContext & MarkerContext,float & CurrentTime,float & OutPreviousTime,const float MoveDelta,const bool bLooping,const UMirrorDataTable * MirrorTable=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314913)

<a id="sym-1283540"></a>

## UAnimSequenceBase::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 179 · prototype

```
void UAnimSequenceBase::GetAnimationPose(FAnimationPoseData & OutPoseData,const FAnimExtractContext & ExtractionContext) const
```

Явное объявление · строки 179–179

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1283541"></a>

## UAnimSequenceBase::HandleAssetPlayerTickedInternal

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 182 · prototype

```
void UAnimSequenceBase::HandleAssetPlayerTickedInternal(FAnimAssetTickContext & Context,const float PreviousTime,const float MoveDelta,const FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314935)

<a id="sym-1283542"></a>

## UAnimSequenceBase::HasRootMotion

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 184 · function

```
bool UAnimSequenceBase::HasRootMotion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–184

```
184 Возвращает false
```

<a id="sym-1283543"></a>

## UAnimSequenceBase::ExtractRootMotion

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 187 · function

```
FTransform UAnimSequenceBase::ExtractRootMotion(const FAnimExtractContext & ExtractionContext) const
```

AST · строки 187–187

```
187 Возвращает {}
```

<a id="sym-1283544"></a>

## UAnimSequenceBase::ExtractRootMotionFromRange

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 190 · function

```
FTransform UAnimSequenceBase::ExtractRootMotionFromRange(double StartTime,double EndTime,const FAnimExtractContext & ExtractionContext) const
```

AST · строки 190–190

```
190 Возвращает {}
```

<a id="sym-1283545"></a>

## UAnimSequenceBase::ExtractRootTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 193 · function

```
FTransform UAnimSequenceBase::ExtractRootTrackTransform(const FAnimExtractContext & ExtractionContext,const FBoneContainer * RequiredBones) const
```

AST · строки 193–193

```
193 Возвращает {}
```

<a id="sym-1283546"></a>

## UAnimSequenceBase::Serialize

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 195 · prototype

```
void UAnimSequenceBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314934)

<a id="sym-1283547"></a>

## UAnimSequenceBase::AdvanceMarkerPhaseAsLeader

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 197 · function

```
void UAnimSequenceBase::AdvanceMarkerPhaseAsLeader(bool bLooping,float MoveDelta,const TArray<FName> & ValidMarkerNames,float & CurrentTime,FMarkerPair & PrevMarker,FMarkerPair & NextMarker,TArray<FPassedMarker> & MarkersPassed,const UMirrorDataTable * MirrorTable) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает check(false)
```

<a id="sym-1283548"></a>

## UAnimSequenceBase::AdvanceMarkerPhaseAsFollower

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 199 · function

```
void UAnimSequenceBase::AdvanceMarkerPhaseAsFollower(const FMarkerTickContext & Context,float DeltaRemaining,bool bLooping,float & CurrentTime,FMarkerPair & PreviousMarker,FMarkerPair & NextMarker,const UMirrorDataTable * MirrorTable) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает check(false)
```

<a id="sym-1283549"></a>

## UAnimSequenceBase::GetMarkerIndicesForTime

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 201 · function

```
void UAnimSequenceBase::GetMarkerIndicesForTime(float CurrentTime,bool bLooping,const TArray<FName> & ValidMarkerNames,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает check(false)
```

<a id="sym-1283550"></a>

## UAnimSequenceBase::GetMarkerSyncPositionFromMarkerIndicies

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 203 · function

```
FMarkerSyncAnimPosition UAnimSequenceBase::GetMarkerSyncPositionFromMarkerIndicies(int32 PrevMarker,int32 NextMarker,float CurrentTime,const UMirrorDataTable * MirrorTable) const
```

AST · строки 203–203

```
203 Вызывает check(false)
203 Возвращает FMarkerSyncAnimPosition()
```

<a id="sym-1283551"></a>

## UAnimSequenceBase::GetMarkerIndicesForPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 205 · function

```
void UAnimSequenceBase::GetMarkerIndicesForPosition(const FMarkerSyncAnimPosition & SyncPosition,bool bLooping,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker,float & CurrentTime,const UMirrorDataTable * MirrorTable) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает check(false)
```

<a id="sym-1283552"></a>

## UAnimSequenceBase::GetFirstMatchingPosFromMarkerSyncPos

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 207 · function

```
float UAnimSequenceBase::GetFirstMatchingPosFromMarkerSyncPos(const FMarkerSyncAnimPosition & InMarkerSyncGroupPosition) const
```

AST · строки 207–207

```
207 Возвращает 0.f
```

<a id="sym-1283553"></a>

## UAnimSequenceBase::GetNextMatchingPosFromMarkerSyncPos

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 208 · function

```
float UAnimSequenceBase::GetNextMatchingPosFromMarkerSyncPos(const FMarkerSyncAnimPosition & InMarkerSyncGroupPosition,const float & StartingPosition) const
```

AST · строки 208–208

```
208 Возвращает 0.f
```

<a id="sym-1283554"></a>

## UAnimSequenceBase::GetPrevMatchingPosFromMarkerSyncPos

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 209 · function

```
float UAnimSequenceBase::GetPrevMatchingPosFromMarkerSyncPos(const FMarkerSyncAnimPosition & InMarkerSyncGroupPosition,const float & StartingPosition) const
```

AST · строки 209–209

```
209 Возвращает 0.f
```

<a id="sym-1283555"></a>

## UAnimSequenceBase::GetAdditiveAnimType

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 212 · function

```
EAdditiveAnimationType UAnimSequenceBase::GetAdditiveAnimType() const
```

AST · строки 212–212

```
212 Возвращает AAT_None
```

<a id="sym-1283556"></a>

## UAnimSequenceBase::CanBeUsedInComposition

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 213 · function

```
bool UAnimSequenceBase::CanBeUsedInComposition() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 213–213

```
213 Возвращает true
```

<a id="sym-1283557"></a>

## UAnimSequenceBase::EnableRootMotionSettingFromMontage

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 216 · function

```
void UAnimSequenceBase::EnableRootMotionSettingFromMontage(bool bInEnableRootMotion,const ERootMotionRootLock::Type InRootMotionRootLock)
```

Границы Ctags · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1283558"></a>

## UAnimSequenceBase::GetEnableRootMotionSettingFromMontage

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 217 · function

```
bool UAnimSequenceBase::GetEnableRootMotionSettingFromMontage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–217

```
217 Возвращает false
```

<a id="sym-1283559"></a>

## UAnimSequenceBase::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 221 · prototype

```
UAnimSequenceBase::DECLARE_MULTICAST_DELEGATE(FOnNotifyChangedMulticaster)
```

Явное объявление · строки 221–221

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNotifyChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1283560"></a>

## UAnimSequenceBase::RegisterOnNotifyChanged

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 228 · prototype

```
void UAnimSequenceBase::RegisterOnNotifyChanged(const FOnNotifyChanged & Delegate)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314922)

Комментарий исходника

```
Registers a delegate to be called after notification has changed
```

<a id="sym-1283561"></a>

## UAnimSequenceBase::UnregisterOnNotifyChanged

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 229 · prototype

```
void UAnimSequenceBase::UnregisterOnNotifyChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314923)

<a id="sym-1283562"></a>

## UAnimSequenceBase::IsValidToPlay

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 230 · function

```
bool UAnimSequenceBase::IsValidToPlay() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 230–230

```
230 Возвращает true
```

<a id="sym-1283563"></a>

## UAnimSequenceBase::GetAdditiveBasePose

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 232 · function

```
class:UAnimSequence * UAnimSequenceBase::GetAdditiveBasePose() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 232–232

```
232 Возвращает nullptr
```

<a id="sym-1283564"></a>

## UAnimSequenceBase::IsNotifyAvailable

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 236 · prototype

```
bool UAnimSequenceBase::IsNotifyAvailable() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314908)

Комментарий исходника

```
return true if anim notify is available
```

<a id="sym-1283565"></a>

## UAnimSequenceBase::OnEndLoadPackage

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 239 · prototype

```
void UAnimSequenceBase::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314952)

<a id="sym-1283566"></a>

## UAnimSequenceBase::OnAnimModelLoaded

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 240 · prototype

```
void UAnimSequenceBase::OnAnimModelLoaded()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314953)

<a id="sym-1283567"></a>

## UAnimSequenceBase::GetDataModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 243 · prototype

```
IAnimationDataModel * UAnimSequenceBase::GetDataModel() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314942)

Комментарий исходника

```
Returns the IAnimationDataModel object embedded in this UAnimSequenceBase
```

<a id="sym-1283568"></a>

## UAnimSequenceBase::GetDataModelInterface

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 246 · prototype

```
TScriptInterface<IAnimationDataModel> UAnimSequenceBase::GetDataModelInterface() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314943)

Комментарий исходника

```
Returns the IAnimationDataModel as a script-interface, provides access to UObject and Interface
```

<a id="sym-1283569"></a>

## UAnimSequenceBase::GetController

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 249 · prototype

```
IAnimationDataController & UAnimSequenceBase::GetController()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314944)

Комментарий исходника

```
Returns the transient UAnimDataController set to operate on DataModel
```

<a id="sym-1283570"></a>

## UAnimSequenceBase::PopulateModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 252 · prototype

```
void UAnimSequenceBase::PopulateModel()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314945)

Комментарий исходника

```
Populates the UAnimDataModel object according to any pre-existing data. (overrides expect to populate the model according to their data)
```

<a id="sym-1283571"></a>

## UAnimSequenceBase::PopulateWithExistingModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 253 · prototype

```
void UAnimSequenceBase::PopulateWithExistingModel(TScriptInterface<IAnimationDataModel> ExistingDataModel)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314946)

<a id="sym-1283572"></a>

## UAnimSequenceBase::OnModelModified

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 256 · prototype

```
void UAnimSequenceBase::OnModelModified(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & Payload)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314936)

Комментарий исходника

```
Callback registered to UAnimDatModel::GetModifiedEvent for the embedded object
```

<a id="sym-1283573"></a>

## UAnimSequenceBase::ValidateModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 259 · prototype

```
void UAnimSequenceBase::ValidateModel() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314950)

Комментарий исходника

```
Validates that DataModel contains a valid UAnimDataModel object
```

<a id="sym-1283574"></a>

## UAnimSequenceBase::BindToModelModificationEvent

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 262 · prototype

```
void UAnimSequenceBase::BindToModelModificationEvent()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314947)

Комментарий исходника

```
Binds to DataModel its modification delegate
```

<a id="sym-1283575"></a>

## UAnimSequenceBase::CopyDataModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 265 · prototype

```
void UAnimSequenceBase::CopyDataModel(const TScriptInterface<IAnimationDataModel> & ModelToDuplicate)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314948)

Комментарий исходника

```
Replaces the current DataModel, if any, with the provided one
```

<a id="sym-1283576"></a>

## UAnimSequenceBase::CreateModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 268 · prototype

```
void UAnimSequenceBase::CreateModel()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314949)

Комментарий исходника

```
Creates a new UAnimDataModel instance and sets DataModel accordingly
```

<a id="sym-1283577"></a>

## UAnimSequenceBase::ShouldDataModelBeValid

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 271 · prototype

```
bool UAnimSequenceBase::ShouldDataModelBeValid() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314951)

<a id="sym-1283578"></a>

## UAnimSequenceBase::IsDataModelValid

Source/Runtime/Engine/Classes/Animation/AnimSequenceBase.h, строка 272 · function

```
bool UAnimSequenceBase::IsDataModelValid() const
```

AST · строки 272–280

```
274 Если (ShouldDataModelBeValid())
276   Возвращает DataModelInterface != nullptr
279 Возвращает false
```

<a id="sym-1283579"></a>

## UE::Anim::BuildPoseFromModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 42 · prototype

```
void UE::Anim::BuildPoseFromModel(const IAnimationDataModel * Model,FAnimationPoseData & OutPoseData,const double Time,const EAnimInterpolationType & InterpolationType,const FName & RetargetSource,const TArray<FTransform> & RetargetTransforms)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314954)

Комментарий исходника

```
Populates a FAnimationPoseData according to the data stored within a IAnimationDataModel provided a time to sample.

@param	Model				Model to sample from
@param	OutPoseData			[out] Pose data to be populated using the model
@param	Time				Time value to sample at
@param	InterpolationType	Method to be used to interpolate between different sample points
@param	RetargetSource		Name of the retarget source to retrieve from the skeleton
@param	RetargetTransforms	Base transforms to use when retargetting the pose
```

<a id="sym-1283580"></a>

## UE::Anim::EvaluateFloatCurvesFromModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 51 · prototype

```
void UE::Anim::EvaluateFloatCurvesFromModel(const IAnimationDataModel * Model,FBlendedCurve & OutCurves,double Time)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314955)

Комментарий исходника

```
Populates float curves according to the data stored within a IAnimationDataModel provided a time to sample.

@param	Model				Model to sample from
@param	OutCurves			[out] Curves to be populated using the model
@param	Time				Time value to sample at
```

<a id="sym-1283581"></a>

## UE::Anim::EvaluateTransformCurvesFromModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 61 · prototype

```
void UE::Anim::EvaluateTransformCurvesFromModel(const IAnimationDataModel * Model,TMap<FName,FTransform> & OutCurves,double Time,float BlendWeight)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314958)

Комментарий исходника

```
Populates transform curves according to the data stored within a IAnimationDataModel provided a time to sample.

@param	Model				Model to sample from
@param	OutCurves			[out] Curves which were sampled from the model, key-ed with their equivalent name
@param	Time				Time value to sample at
@param	BlendWeight			Blending weight to apply when sampling
```

<a id="sym-1283582"></a>

## UE::Anim::CopyCurveDataToModel

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 70 · prototype

```
void UE::Anim::CopyCurveDataToModel(const FRawCurveTracks & CurveData,const USkeleton * Skeleton,IAnimationDataController & Controller)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314959)

Комментарий исходника

```
Copies over any individual curve from FRawCurveTracks to a IAnimationDataModel instance targeted by the provided controller.

@param	CurveData			Container of the curves to be copied over
@param	Skeleton			Skeleton to use for verifying and or add the curve names
@param	Controller			Controller to use for adding curve data to a model
```

<a id="sym-1283583"></a>

## UE::Anim::CopyNotifies

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 82 · prototype

```
bool UE::Anim::CopyNotifies(const UAnimSequenceBase * SourceAnimSeq,UAnimSequenceBase * DestAnimSeq,bool bShowDialogs=true,bool bDeleteExistingNotifies=false)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314968)

Комментарий исходника

```
Copies over any individual curve from FRawCurveTracks to a IAnimationDataModel instance targeted by the provided controller.

@param	SourceAnimSeq				Animation Sequence to copy the notifies from
@param	DestAnimSeq					Animation Sequence to copy the notifies to
@param	bShowDialogs				Whether or not to show any user-facing dialogs for confirmation of the copy
@param	bDeleteExistingNotifies		Whether or not to delete all notifies found on the destination sequence

@return Whether or not the copy was succesful
```

<a id="sym-1283584"></a>

## UE::Anim::AnimationData::AddLoopingInterpolation

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 93 · prototype

```
bool UE::Anim::AnimationData::AddLoopingInterpolation(UAnimSequence * InSequence)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314974)

Комментарий исходника

```
Adds an additional animated frame to match with the first animated frame, attempting to make it loop

@param	InSequence		Animation Sequence to add the animated frame to

@return Whether or not the operation was succesful
```

<a id="sym-1283585"></a>

## UE::Anim::AnimationData::Trim

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 103 · prototype

```
bool UE::Anim::AnimationData::Trim(UAnimSequence * InSequence,TRange<FFrameNumber> TrimRange)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314976)

Комментарий исходника

```
Trim a specific window from the animation data

@param	InSequence		Animation Sequence to add the animated frame to
@param	TrimRange		Range of _frame numbers_ to remove

@return Whether or not the operation was succesful
```

<a id="sym-1283586"></a>

## UE::Anim::AnimationData::DuplicateKeys

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 113 · prototype

```
void UE::Anim::AnimationData::DuplicateKeys(UAnimSequence * InSequence,int32 StartKeyIndex,int32 NumDuplicates,int32 SourceKeyIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314977)

Комментарий исходника

```
Insert duplicate key(s) for all tracks for the provided Animation Sequence

@param	InSequence			Animation Sequence to add the duplicated animation frames
@param	StartKeyIndex		Key index after which the duplicate keys should be inserted
@param	NumDuplicates		Number of duplicated keys to insert
@param	SourceKeyIndex		Specific key index to use as a source for the duplicated keys, otherwise uses key at StartKeyIndex
```

<a id="sym-1283587"></a>

## UE::Anim::AnimationData::RemoveKeys

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 122 · prototype

```
void UE::Anim::AnimationData::RemoveKeys(UAnimSequence * InSequence,int32 StartKeyIndex,int32 NumKeysToRemove)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314979)

Комментарий исходника

```
Remove a number of keys for all tracks for the provided Animation Sequence

@param	InSequence			Animation Sequence to remove the animated frames from
@param	StartKeyIndex		Key index at which the key removal should start
@param	NumKeysToRemove		Number of keys to remove
```

<a id="sym-1283588"></a>

## UE::Anim::AnimationData::FindFirstChildTrackName

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 133 · prototype

```
FName UE::Anim::AnimationData::FindFirstChildTrackName(const UAnimSequence * InSequence,const USkeleton * Skeleton,const FName & BoneName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314981)

Комментарий исходника

```
Finds the name of the first child track (bone) for the provided bone name

@param	InSequence			Animation Sequence to remove the animated frames from
@param	Skeleton			Skeleton to use for retrieving child bone names
@param	BoneName			Name of the bone to find the child track index for

@return The first child track name for the provided bone name, if none found will return NAME_None
```

<a id="sym-1283589"></a>

## UE::Anim::ExtractBoneTransform

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 145 · prototype

```
void UE::Anim::ExtractBoneTransform(const struct FRawAnimSequenceTrack & RawTrack,FTransform & OutTransform,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314960)

Комментарий исходника

```
Extract Bone Transform of the Time given, from the provided FRawAnimSequenceTrack

@param	RawTrack		RawAnimationTrack it extracts bone transform from
@param	OutAtom			[out] Output bone transform.
@param	KeyIndex		Key index to retrieve from the track.
```

<a id="sym-1283590"></a>

## UE::Anim::MirrorTransform

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 155 · prototype

```
FTransform UE::Anim::MirrorTransform(const FTransform & Transform,const UMirrorDataTable & MirrorDataTable)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314961)

Комментарий исходника

```
Mirrors transform based on the specified mirror table.

@param	Transform		Transform to mirror
@param	MirrorDataTable	Animation data mirroring data table.
@returns Transform mirrored based on the mirror data table.
```

<a id="sym-1283591"></a>

## UE::Anim::ExtractRootMotionFromAnimationAsset

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 167 · prototype

```
FTransform UE::Anim::ExtractRootMotionFromAnimationAsset(const UAnimationAsset * Animation,const UMirrorDataTable * MirrorDataTable,float StartTime,float DeltaTime,bool bAllowLooping)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314962)

Комментарий исходника

```
Extract relative root motion between start and end position of the animation asset. With optional looping if applicable.
NOTE WELL: Our second time param is a delta time, not an end like like other variations of this API.

@param	Animation		Animation asset to extract the root motion from.
@param	MirrorDataTable	[optional] Animation data mirroring data table.
@param	StartTime		Start Position of the animation.
@param	DeltaTime		Delta time to Advance, can be negative.
@param	bAllowLooping	True if we should accumulate and loop.
```

<a id="sym-1283592"></a>

## UE::Anim::ExtractRootMotionFromAnimationAsset

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 177 · prototype

```
FTransform UE::Anim::ExtractRootMotionFromAnimationAsset(const UAnimationAsset * Animation,const UMirrorDataTable * MirrorDataTable,float StartPosition,float EndPosition)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314963)

Комментарий исходника

```
Extract relative root motion between start and end position of the animation asset.

@param	Animation		Animation asset to extract the root motion from.
@param	MirrorDataTable	[optional] Animation data mirroring data table.
@param	StartPosition	Start Position of the animation.
@param	EndPosition		End Position of the animation.
```

<a id="sym-1283593"></a>

## UE::Anim::ExtractRootTransformFromAnimationAsset

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 186 · prototype

```
FTransform UE::Anim::ExtractRootTransformFromAnimationAsset(const UAnimationAsset * Animation,float Position)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314964)

Комментарий исходника

```
Extract absolute root transform at specific position in time from the animation asset.
Note: this function applies skeleton reference pose the transform (similar to ExtractRootMotionFromAnimationAsset, but unlike UAnimSequence::ExtractRootTrackTransform()). 

@param	Animation		Animation asset to extract the root motion from.
@param	Position		Start Position of the animation.
```

<a id="sym-1283594"></a>

## UE::Anim::Compression::CompressAnimationDataTracks

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 203 · prototype

```
bool UE::Anim::Compression::CompressAnimationDataTracks(const USkeleton * Skeleton,const TArray<FTrackToSkeletonMap> & TrackToSkeleton,TArray<FRawAnimSequenceTrack> & RawAnimationData,int32 NumberOfKeys,FName ErrorName,float MaxPosDiff=0.0001f,float MaxAngleDiff=0.0003f,float MaxScaleDiff=0.0001f)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314969)

Комментарий исходника

```
Compress the provided tracks using two methods.
1. Checking for uniform key data according to the provided error metrics
2. Setting number of scale keys to 0 if it is uniform, equal to FVector::OneVector and matches the Skeleton reference bone pose(s)

@param	RawAnimationData	Set of tracks to apply the reduction to
@param	NumberOfKeys		Expected number of keys for each component within the tracks
@param	ErrorName			Identifier for outer callsite when failing to reduce the data
@param	MaxPosDiff			Maximum positional delta when determining whether or not two positional keys are identical
@param	MaxAngleDiff		Maximum rotational delta when determining whether or not two rotational keys are identical

@return Whether or not the operation was succesful
```

<a id="sym-1283595"></a>

## UE::Anim::Compression::CompressRawAnimSequenceTrack

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 217 · prototype

```
bool UE::Anim::Compression::CompressRawAnimSequenceTrack(FRawAnimSequenceTrack & RawTrack,int32 NumberOfKeys,FName ErrorName,float MaxPosDiff,float MaxAngleDiff,float MaxScaleDiff)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314970)

Комментарий исходника

```
Compress the provided track by checking for uniform key data according to the provided error metrics

@param	RawTrack			Individual track to apply the reduction to
@param	NumberOfKeys		Expected number of keys for each component within the tracks
@param	ErrorName			Identifier for outer callsite when failing to reduce the data
@param	MaxPosDiff			Maximum positional delta when determining whether or not two positional keys are identical
@param	MaxAngleDiff		Maximum rotational delta when determining whether or not two rotational keys are identical
@param	MaxScaleDiff		Maximum scale delta when determining whether or not two scale keys are identical

@return Whether or not the operation was succesful
```

<a id="sym-1283596"></a>

## UE::Anim::Compression::SanitizeRawAnimSequenceTrack

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 224 · prototype

```
void UE::Anim::Compression::SanitizeRawAnimSequenceTrack(FRawAnimSequenceTrack & RawTrack)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314971)

Комментарий исходника

```
Sanitize the provided track by snapping small scale values to 0, and normalizing any rotational keys

@param	RawTrack			Individual track to sanitize
```

<a id="sym-1283597"></a>

## UE::Anim::Compression::FScopedCompressionGuard::FScopedCompressionGuard

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 230 · prototype

```
UE::Anim::Compression::FScopedCompressionGuard::FScopedCompressionGuard()
```

Явное объявление · строки 230–230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1283598"></a>

## UE::Anim::Compression::FScopedCompressionGuard::FScopedCompressionGuard

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 231 · prototype

```
UE::Anim::Compression::FScopedCompressionGuard::FScopedCompressionGuard(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314972)

<a id="sym-1283599"></a>

## UE::Anim::Compression::FScopedCompressionGuard::~FScopedCompressionGuard

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 232 · prototype

```
UE::Anim::Compression::FScopedCompressionGuard::~FScopedCompressionGuard()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314973)

<a id="sym-1283600"></a>

## UE::Anim::Retargeting::FRetargetTracking::FRetargetTracking

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 247 · function

```
UE::Anim::Retargeting::FRetargetTracking::FRetargetTracking(const FCompactPoseBoneIndex InPoseBoneIndex,const int32 InSkeletonBoneIndex)
```

AST · строки 247–247

```
247 Инициализирует — : PoseBoneIndex(InPoseBoneIndex), SkeletonBoneIndex(InSkeletonBoneIndex)
247 Пустое тело функции.
```

<a id="sym-1283601"></a>

## UE::Anim::Retargeting::FRetargetingScope::FRetargetingScope

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 252 · prototype

```
UE::Anim::Retargeting::FRetargetingScope::FRetargetingScope(const USkeleton * InSourceSkeleton,FCompactPose & ToRetargetPose,const DataModel::FEvaluationContext & InEvaluationContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314965)

<a id="sym-1283602"></a>

## UE::Anim::Retargeting::FRetargetingScope::~FRetargetingScope

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 253 · prototype

```
UE::Anim::Retargeting::FRetargetingScope::~FRetargetingScope()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314967)

<a id="sym-1283603"></a>

## UE::Anim::Retargeting::FRetargetingScope::AddTrackedBone

Source/Runtime/Engine/Classes/Animation/AnimSequenceHelpers.h, строка 255 · prototype

```
void UE::Anim::Retargeting::FRetargetingScope::AddTrackedBone(FCompactPoseBoneIndex CompactBoneIndex,int32 SkeletonBoneIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314966)

<a id="sym-1283604"></a>

## FAnimSequenceTrackPosition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 53 · prototype

```
FAnimSequenceTrackPosition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283605"></a>

## FAnimSequenceTrackPosition::IsBlending

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 67 · function

```
bool FAnimSequenceTrackPosition::IsBlending() const
```

AST · строки 67–70

```
69 Возвращает BlendWeight > 0.0f && BlendWeight < 1.0f
```

<a id="sym-1283606"></a>

## FAnimSequenceTransformProviderLayer::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 86 · prototype

```
FAnimSequenceTransformProviderLayer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283607"></a>

## FAnimSequenceTrackAutoPlayData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 106 · prototype

```
FAnimSequenceTrackAutoPlayData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283608"></a>

## FAnimSequenceTrackManualData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 132 · prototype

```
FAnimSequenceTrackManualData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283609"></a>

## FAnimSequenceTrackBlendSpaceData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 154 · prototype

```
FAnimSequenceTrackBlendSpaceData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283610"></a>

## FAnimSequenceTransformProviderSequence::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 184 · prototype

```
FAnimSequenceTransformProviderSequence::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283611"></a>

## FAnimSequenceTransformProviderBlendSpace::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 201 · prototype

```
FAnimSequenceTransformProviderBlendSpace::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283612"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 217 · prototype

```
ENUM_CLASS_FLAGS(EAnimSequenceTrackPatchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1283613"></a>

## FAnimSequenceTrackPackedData::Pack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 225 · function

```
FAnimSequenceTrackPackedData FAnimSequenceTrackPackedData::Pack(FAnimSequenceTrackAutoPlayData AutoPlayData,double WorldTime)
```

AST · строки 225–237

```
227 Объявляет — FAnimSequenceTrackPackedData Data;
228 Записывает в Data.SequenceIndex значение AutoPlayData.SequenceIndex
229 Записывает в Data.bAutoPlay значение 1
230 Записывает в Data.LoopMode значение static_cast<uint32>(AutoPlayData.LoopMode)
231 Записывает в Data.PatchFlags значение static_cast<uint32>(EAnimSequenceTrackPatchFlags::All)
232 Записывает в Data.Auto.ReferenceTimestamp значение GetTimestamp(WorldTime, AutoPlayData.Position, AutoPlayData.PlayRate)
233 Записывает в Data.Auto.Position значение AutoPlayData.Position
234 Записывает в Data.Auto.PlayRate значение FFloat16(AutoPlayData.PlayRate)
235 Записывает в Data.BlendTime значение FFloat16(AutoPlayData.BlendTime)
236 Возвращает Data
```

<a id="sym-1283614"></a>

## FAnimSequenceTrackPackedData::IsAutoPlay

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 239 · function

```
bool FAnimSequenceTrackPackedData::IsAutoPlay() const
```

AST · строки 239–242

```
241 Возвращает bAutoPlay
```

<a id="sym-1283615"></a>

## FAnimSequenceTrackPackedData::Pack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 247 · function

```
FAnimSequenceTrackPackedData FAnimSequenceTrackPackedData::Pack(FAnimSequenceTrackManualData ManualData,float SequenceLength)
```

AST · строки 247–257

```
249 Объявляет — FAnimSequenceTrackPackedData Data;
250 Записывает в Data.SequenceIndex значение ManualData.SequenceIndex
251 Записывает в Data.bAutoPlay значение 0
252 Записывает в Data.LoopMode значение static_cast<uint32>(ManualData.LoopMode)
253 Записывает в Data.PatchFlags значение static_cast<uint32>(EAnimSequenceTrackPatchFlags::All)
254 Записывает в Data.Manual.Position значение WrapPosition(ManualData.LoopMode, ManualData.Position, SequenceLength)
255 Записывает в Data.BlendTime значение FFloat16(ManualData.BlendTime)
256 Возвращает Data
```

<a id="sym-1283616"></a>

## FAnimSequenceTrackPackedData::Pack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 262 · function

```
FAnimSequenceTrackPackedData FAnimSequenceTrackPackedData::Pack(const FAnimSequenceTrackBlendSpaceData & BlendSpaceData,double WorldTime)
```

AST · строки 262–280

```
264 Объявляет — FAnimSequenceTrackPackedData Data;
265 Записывает в Data.bBlendSpace значение 1
266 Записывает в Data.bAutoPlay значение 0
267 Записывает в Data.LoopMode значение static_cast<uint32>(BlendSpaceData.LoopMode)
268 Записывает в Data.PatchFlags значение static_cast<uint32>(EAnimSequenceTrackPatchFlags::All)
269 Записывает в Data.BlendSpace.ReferenceTimestamp значение GetTimestamp(WorldTime, BlendSpaceData.Position, BlendSpaceData.PlayRate)
270 Записывает в Data.BlendSpace.Position значение BlendSpaceData.Position
271 Записывает в Data.BlendSpace.PlayRate значение FFloat16(BlendSpaceData.PlayRate)
272 Записывает в Data.BlendSpace.BlendPosition[0] значение FFloat16(BlendSpaceData.BlendPosition.X)
273 Записывает в Data.BlendSpace.BlendPosition[1] значение FFloat16(BlendSpaceData.BlendPosition.Y)
274 Записывает в Data.BlendSpace.Samples[0] значение 0
275 Записывает в Data.BlendSpace.Samples[1] значение 0
276 Записывает в Data.BlendSpace.Samples[2] значение 0
277 Записывает в Data.BlendSpace.BlendSpaceIndex значение static_cast<uint8>(BlendSpaceData.BlendSpaceIndex)
278 Записывает в Data.BlendTime значение FFloat16(BlendSpaceData.BlendTime)
279 Возвращает Data
```

<a id="sym-1283617"></a>

## FAnimSequenceTrackPackedData::IsBlendSpace

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 282 · function

```
bool FAnimSequenceTrackPackedData::IsBlendSpace() const
```

AST · строки 282–285

```
284 Возвращает bBlendSpace
```

<a id="sym-1283618"></a>

## FAnimSequenceTrackPackedData::GetBlendSpacePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 287 · function

```
FVector2f FAnimSequenceTrackPackedData::GetBlendSpacePosition() const
```

AST · строки 287–290

```
289 Возвращает FVector2f(BlendSpace.BlendPosition[0].GetFloat(), BlendSpace.BlendPosition[1].GetFloat())
```

<a id="sym-1283619"></a>

## FAnimSequenceTrackPackedData::SetBlendSpacePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 292 · function

```
void FAnimSequenceTrackPackedData::SetBlendSpacePosition(FVector2f InPosition)
```

AST · строки 292–296

```
294 Записывает в BlendSpace.BlendPosition[0] значение FFloat16(InPosition.X)
295 Записывает в BlendSpace.BlendPosition[1] значение FFloat16(InPosition.Y)
```

<a id="sym-1283620"></a>

## FAnimSequenceTrackPackedData::SetManualPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 298 · function

```
void FAnimSequenceTrackPackedData::SetManualPosition(float InPosition)
```

Выполняет присваивание Manual.Position из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в Manual.Position значение InPosition
```

<a id="sym-1283621"></a>

## FAnimSequenceTrackPackedData::GetNumSamples

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 303 · function

```
uint32 FAnimSequenceTrackPackedData::GetNumSamples() const
```

Выбирает возвращаемое выражение по условию bBlendSpace. При истинном условии вычисляется BlendSpace.NumSamples, при ложном — 1.

AST · строки 303–306

```
305 Возвращает bBlendSpace ? BlendSpace.NumSamples : 1
```

<a id="sym-1283622"></a>

## FAnimSequenceTrackPackedData::SetSampleData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 308 · function

```
void FAnimSequenceTrackPackedData::SetSampleData(uint32 SampleIndex,uint16 InSequenceIndex,FFloat16 Weight)
```

AST · строки 308–311

```
310 Записывает в BlendSpace.Samples[SampleIndex] значение (uint32(InSequenceIndex) & 0xFFFF) | (uint32(Weight.Encoded) << 16)
```

<a id="sym-1283623"></a>

## FAnimSequenceTrackPackedData::GetSampleSequenceIndex

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 313 · function

```
uint16 FAnimSequenceTrackPackedData::GetSampleSequenceIndex(uint32 SampleIndex) const
```

AST · строки 313–316

```
315 Возвращает BlendSpace.Samples[SampleIndex] & 0xFFFF
```

<a id="sym-1283624"></a>

## FAnimSequenceTrackPackedData::GetSampleWeight

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 318 · function

```
FFloat16 FAnimSequenceTrackPackedData::GetSampleWeight(uint32 SampleIndex) const
```

AST · строки 318–323

```
320 Объявляет — FFloat16 Result;
321 Записывает в Result.Encoded значение BlendSpace.Samples[SampleIndex] >> 16
322 Возвращает Result
```

<a id="sym-1283625"></a>

## FAnimSequenceTrackPackedData::SetNumSamples

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 325 · function

```
void FAnimSequenceTrackPackedData::SetNumSamples(uint32 InNumSamples)
```

AST · строки 325–328

```
327 Записывает в BlendSpace.NumSamples значение static_cast<uint8>(InNumSamples)
```

<a id="sym-1283626"></a>

## FAnimSequenceTrackPackedData::GetBlendSpaceIndex

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 330 · function

```
uint8 FAnimSequenceTrackPackedData::GetBlendSpaceIndex() const
```

AST · строки 330–333

```
332 Возвращает BlendSpace.BlendSpaceIndex
```

<a id="sym-1283627"></a>

## FAnimSequenceTrackPackedData::IsManual

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 335 · function

```
bool FAnimSequenceTrackPackedData::IsManual() const
```

AST · строки 335–338

```
337 Возвращает !bAutoPlay && !bBlendSpace
```

<a id="sym-1283628"></a>

## FAnimSequenceTrackPackedData::GetSequenceIndex

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 342 · function

```
int32 FAnimSequenceTrackPackedData::GetSequenceIndex() const
```

AST · строки 342–345

```
344 Возвращает bBlendSpace ? INDEX_NONE : static_cast<int32>(SequenceIndex)
```

<a id="sym-1283629"></a>

## FAnimSequenceTrackPackedData::GetTimePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 348 · function

```
double FAnimSequenceTrackPackedData::GetTimePosition(double WorldTime) const
```

AST · строки 348–361

```
350 Если (IsManual())
352   Возвращает static_cast<double>(Manual.Position)
355 Если (IsBlendSpace())
357   Возвращает (WorldTime - BlendSpace.ReferenceTimestamp) * BlendSpace.PlayRate.GetFloat()
360 Возвращает (WorldTime - Auto.ReferenceTimestamp) * Auto.PlayRate.GetFloat()
```

<a id="sym-1283630"></a>

## FAnimSequenceTrackPackedData::GetReferenceTimestamp

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 363 · function

```
double FAnimSequenceTrackPackedData::GetReferenceTimestamp() const
```

AST · строки 363–367

```
365 Вызывает check(!IsManual())
366 Возвращает bBlendSpace ? BlendSpace.ReferenceTimestamp : Auto.ReferenceTimestamp
```

<a id="sym-1283631"></a>

## FAnimSequenceTrackPackedData::GetManualPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 369 · function

```
float FAnimSequenceTrackPackedData::GetManualPosition() const
```

AST · строки 369–372

```
371 Возвращает Manual.Position
```

<a id="sym-1283632"></a>

## FAnimSequenceTrackPackedData::SetLoopMode

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 374 · function

```
void FAnimSequenceTrackPackedData::SetLoopMode(EAnimSequenceTrackLoopMode NewLoopMode)
```

AST · строки 374–378

```
376 Записывает в LoopMode значение static_cast<uint32>(NewLoopMode)
377 Обновляет PatchFlags операцией |= с (uint32)EAnimSequenceTrackPatchFlags::LoopMode
```

<a id="sym-1283633"></a>

## FAnimSequenceTrackPackedData::GetLoopMode

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 380 · function

```
EAnimSequenceTrackLoopMode FAnimSequenceTrackPackedData::GetLoopMode() const
```

AST · строки 380–383

```
382 Возвращает static_cast<EAnimSequenceTrackLoopMode>(LoopMode)
```

<a id="sym-1283634"></a>

## FAnimSequenceTrackPackedData::GetBlendTime

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 385 · function

```
float FAnimSequenceTrackPackedData::GetBlendTime() const
```

Возвращает результат BlendTime.GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает BlendTime.GetFloat()
```

<a id="sym-1283635"></a>

## FAnimSequenceTrackPackedData::ResetPatchFlags

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 390 · function

```
void FAnimSequenceTrackPackedData::ResetPatchFlags()
```

Выполняет присваивание PatchFlags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–393

```
392 Записывает в PatchFlags значение 0
```

<a id="sym-1283636"></a>

## FAnimSequenceTrackPackedData::GetPatchFlags

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 395 · function

```
EAnimSequenceTrackPatchFlags FAnimSequenceTrackPackedData::GetPatchFlags() const
```

AST · строки 395–398

```
397 Возвращает static_cast<EAnimSequenceTrackPatchFlags>(PatchFlags)
```

<a id="sym-1283637"></a>

## FAnimSequenceTrackPackedData::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 400 · function

```
void FAnimSequenceTrackPackedData::SetPlayRate(float NewPlayRate,double WorldTime)
```

AST · строки 400–418

```
402 Вызывает check(IsAutoPlay() || IsBlendSpace())
404 Если (IsBlendSpace())
406   Объявляет — const double Position = (WorldTime - BlendSpace.ReferenceTimestamp) * BlendSpace.PlayRate.GetFloat();
407   Записывает в BlendSpace.ReferenceTimestamp значение GetTimestamp(WorldTime, static_cast<float>(Position), NewPlayRate)
408   Записывает в BlendSpace.PlayRate значение FFloat16(NewPlayRate)
410 Иначе
412   Объявляет — const double Position = (WorldTime - Auto.ReferenceTimestamp) * Auto.PlayRate.GetFloat();
413   Записывает в Auto.ReferenceTimestamp значение GetTimestamp(WorldTime, static_cast<float>(Position), NewPlayRate)
414   Записывает в Auto.PlayRate значение FFloat16(NewPlayRate)
417 Обновляет PatchFlags операцией |= с (uint32)EAnimSequenceTrackPatchFlags::PlayRate
```

<a id="sym-1283638"></a>

## FAnimSequenceTrackPackedData::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 420 · function

```
float FAnimSequenceTrackPackedData::GetPlayRate() const
```

AST · строки 420–427

```
422 Если (IsBlendSpace())
424   Возвращает BlendSpace.PlayRate.GetFloat()
426 Возвращает IsAutoPlay() ? Auto.PlayRate.GetFloat() : 0.0f
```

<a id="sym-1283639"></a>

## FAnimSequenceTrackPackedData::Serialize

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 429 · prototype

```
void FAnimSequenceTrackPackedData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315067)

<a id="sym-1283640"></a>

## FAnimSequenceTrackPackedData::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 431 · function

```
void FAnimSequenceTrackPackedData::PostLoad(double WorldTime)
```

AST · строки 431–441

```
433 Если (IsBlendSpace())
435   Записывает в BlendSpace.ReferenceTimestamp значение GetTimestamp(WorldTime, BlendSpace.Position, BlendSpace.PlayRate.GetFloat())
437 Иначе
437   Если (IsAutoPlay())
439     Записывает в Auto.ReferenceTimestamp значение GetTimestamp(WorldTime, Auto.Position, Auto.PlayRate.GetFloat())
```

<a id="sym-1283641"></a>

## FAnimSequenceTrackPackedData::SetLayerWeight

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 443 · function

```
void FAnimSequenceTrackPackedData::SetLayerWeight(float Weight)
```

AST · строки 443–446

```
445 Записывает в LayerWeight значение FFloat16(Weight)
```

<a id="sym-1283642"></a>

## FAnimSequenceTrackPackedData::GetLayerWeight

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 448 · function

```
float FAnimSequenceTrackPackedData::GetLayerWeight() const
```

Возвращает результат LayerWeight.GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает LayerWeight.GetFloat()
```

<a id="sym-1283643"></a>

## FAnimSequenceTrackPackedData::SetData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 453 · function

```
void FAnimSequenceTrackPackedData::SetData(const FAnimSequenceTrackPackedData & RHS)
```

AST · строки 453–458

```
455 Объявляет — const FFloat16 PrevLayerWeight = LayerWeight;
456 Записывает в *this значение RHS
457 Записывает в LayerWeight значение PrevLayerWeight
```

<a id="sym-1283644"></a>

## FAnimSequenceTrackPackedData::WrapPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 460 · function

```
float FAnimSequenceTrackPackedData::WrapPosition(EAnimSequenceTrackLoopMode LoopMode,double Position,double SequenceLength)
```

AST · строки 460–484

```
462 Если (LoopMode == EAnimSequenceTrackLoopMode::Loop)
464   Если (SequenceLength > 0.0)
466     Записывает в Position значение FMath::Fmod(Position, SequenceLength)
468     Если (Position < 0.0)
470       Обновляет Position операцией += с SequenceLength
473   Иначе
475     Записывает в Position значение 0.0
478 Иначе
480   Записывает в Position значение FMath::Clamp(Position, 0.0, SequenceLength)
483 Возвращает static_cast<float>(Position)
```

<a id="sym-1283645"></a>

## FAnimSequenceTrackPackedData::GetTimestamp

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 487 · function

```
double FAnimSequenceTrackPackedData::GetTimestamp(double WorldTime,float Position,float PlayRate)
```

AST · строки 487–494

```
489 Если (FMath::Abs(PlayRate) > UE_SMALL_NUMBER)
491   Возвращает WorldTime - static_cast<double>(Position / PlayRate)
493 Возвращает WorldTime
```

<a id="sym-1283646"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 534 · function

```
FArchive & operator <<(FArchive & Ar,FAnimSequenceTrackPackedData & Data)
```

Границы Ctags · строки 534–538

```
536 Вызывает Data.Serialize(Ar)
537 Возвращает Ar
```

<a id="sym-1283647"></a>

## FAnimSequenceTrackRenderData::FAnimSequenceTrackRenderData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 545 · prototype

```
FAnimSequenceTrackRenderData::FAnimSequenceTrackRenderData()
```

Явное объявление · строки 545–545

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283648"></a>

## FAnimSequenceTrackRenderData::FAnimSequenceTrackRenderData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 546 · prototype

```
FAnimSequenceTrackRenderData::FAnimSequenceTrackRenderData(const FAnimSequenceTrackRenderData &)
```

Явное объявление · строки 546–546

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283649"></a>

## FAnimSequenceTrackRenderData::operator =

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 547 · prototype

```
FAnimSequenceTrackRenderData & FAnimSequenceTrackRenderData::operator =(const FAnimSequenceTrackRenderData &)
```

Явное объявление · строки 547–547

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1283650"></a>

## FAnimSequenceTrackRenderData::FAnimSequenceTrackRenderData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 549 · function

```
FAnimSequenceTrackRenderData::FAnimSequenceTrackRenderData(const FAnimSequenceTrackPackedData & Data)
```

AST · строки 549–552

```
551 Записывает в *this значение Data
```

<a id="sym-1283651"></a>

## FAnimSequenceTrackRenderData::operator =

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 554 · function

```
FAnimSequenceTrackRenderData & FAnimSequenceTrackRenderData::operator =(const FAnimSequenceTrackPackedData & PackedData)
```

Границы Ctags · строки 554–560

```
556 Записывает в Source значение PackedData
557 Записывает в Target значение PackedData
558 Записывает в BlendWeight значение FFloat16(0.0f)
559 Возвращает *this
```

<a id="sym-1283652"></a>

## FAnimSequenceTrackRenderData::IsBlending

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 562 · function

```
bool FAnimSequenceTrackRenderData::IsBlending() const
```

Результат определяет оператор != для левого операнда BlendWeight.Encoded и правого операнда 0.

AST · строки 562–565

```
564 Возвращает BlendWeight.Encoded != 0
```

<a id="sym-1283653"></a>

## FAnimSequenceTrackRenderData::GetBlendWeight

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 567 · function

```
float FAnimSequenceTrackRenderData::GetBlendWeight(bool bPrevious=false) const
```

AST · строки 567–570

```
569 Возвращает bPrevious ? PreviousBlendWeight.GetFloat() : BlendWeight.GetFloat()
```

<a id="sym-1283654"></a>

## FAnimSequenceTrackRenderData::GetTotalSampleCount

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 572 · function

```
uint32 FAnimSequenceTrackRenderData::GetTotalSampleCount(EPreviousBoneTransformUpdateMode UpdateMode=EPreviousBoneTransformUpdateMode::None) const
```

AST · строки 572–581

```
574 Объявляет — const bool bUpdatePrevious = (UpdateMode == EPreviousBoneTransformUpdateMode::UpdatePrevious);
575 Объявляет — const uint32 SourceSamples = Source.GetNumSamples();
576 Объявляет — const uint32 TargetSamples = Target.GetNumSamples();
577 Объявляет — const uint32 CurrentSamples = SourceSamples + ((BlendWeight.Encoded != 0) ? TargetSamples : 0);
578 Объявляет — const uint32 PreviousSamples = SourceSamples + ((PreviousBlendWeight.Encoded != 0) ? TargetSamples : 0);
580 Возвращает CurrentSamples + (bUpdatePrevious ? PreviousSamples : 0)
```

<a id="sym-1283655"></a>

## FAnimSequenceTrackRenderData::GetSource

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 583 · function

```
const FAnimSequenceTrackPackedData & FAnimSequenceTrackRenderData::GetSource() const
```

Границы Ctags · строки 583–586

```
585 Возвращает Source
```

<a id="sym-1283656"></a>

## FAnimSequenceTrackRenderData::GetTarget

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 588 · function

```
const FAnimSequenceTrackPackedData & FAnimSequenceTrackRenderData::GetTarget() const
```

Границы Ctags · строки 588–591

```
590 Возвращает Target
```

<a id="sym-1283657"></a>

## FAnimSequenceTrackRenderData::Patch

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 593 · prototype

```
void FAnimSequenceTrackRenderData::Patch(const FAnimSequenceTrackPackedData & Request,double WorldTime,bool bWasActive)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315069)

<a id="sym-1283658"></a>

## FAnimSequenceTrackRenderData::Tick

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 595 · prototype

```
void FAnimSequenceTrackRenderData::Tick(float DeltaTime,double WorldTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315070)

<a id="sym-1283659"></a>

## FAnimSequenceTrackRenderData::HasPreviousPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 597 · function

```
bool FAnimSequenceTrackRenderData::HasPreviousPosition() const
```

AST · строки 597–600

```
599 Возвращает bHasPreviousPosition
```

<a id="sym-1283660"></a>

## FAnimSequenceTrackRenderData::GetPreviousTimePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 602 · function

```
double FAnimSequenceTrackRenderData::GetPreviousTimePosition() const
```

AST · строки 602–605

```
604 Возвращает PreviousTimePosition
```

<a id="sym-1283661"></a>

## FAnimSequenceTrackRenderData::GetPreviousBlendSpacePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 607 · function

```
FVector2f FAnimSequenceTrackRenderData::GetPreviousBlendSpacePosition() const
```

AST · строки 607–610

```
609 Возвращает FVector2f(PreviousBlendSpacePosition[0].GetFloat(), PreviousBlendSpacePosition[1].GetFloat())
```

<a id="sym-1283662"></a>

## UAnimSequenceTransformProviderLayerStack::UAnimSequenceTransformProviderLayerStack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 631 · function

```
UAnimSequenceTransformProviderLayerStack::UAnimSequenceTransformProviderLayerStack()
```

Передаёт управление Layers.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 631–634

```
633 Вызывает Layers.Emplace()
```

<a id="sym-1283663"></a>

## UAnimSequenceTransformProviderLayerStack::GetLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 636 · function

```
const TArray<FAnimSequenceTransformProviderLayer> & UAnimSequenceTransformProviderLayerStack::GetLayers() const
```

Границы Ctags · строки 636–639

```
638 Возвращает Layers
```

<a id="sym-1283664"></a>

## UAnimSequenceTransformProviderLayerStack::SetLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 641 · function

```
void UAnimSequenceTransformProviderLayerStack::SetLayers(const TArray<FAnimSequenceTransformProviderLayer> & InLayers)
```

Выполняет присваивание Layers из InLayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 641–644

```
643 Записывает в Layers значение InLayers
```

<a id="sym-1283665"></a>

## UAnimSequenceTransformProviderLayerStack::GetNumLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 646 · function

```
int32 UAnimSequenceTransformProviderLayerStack::GetNumLayers() const
```

Возвращает результат Layers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает Layers.Num()
```

<a id="sym-1283666"></a>

## UAnimSequenceTransformProviderLayerStack::GetDisplayNameText

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 652 · function

```
FText UAnimSequenceTransformProviderLayerStack::GetDisplayNameText() const
```

Возвращает результат NSLOCTEXT с аргументами "AnimSequenceTransformProvider", "LayerStackDesc", "Animation Layer Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает NSLOCTEXT("AnimSequenceTransformProvider", "LayerStackDesc", "Animation Layer Stack")
```

<a id="sym-1283667"></a>

## UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 657 · prototype

```
void UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315101)

<a id="sym-1283668"></a>

## UAnimSequenceTransformProviderSequenceList::GetSequences

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 671 · function

```
const TArray<FAnimSequenceTransformProviderSequence> & UAnimSequenceTransformProviderSequenceList::GetSequences() const
```

Границы Ctags · строки 671–674

```
673 Возвращает Sequences
```

<a id="sym-1283669"></a>

## UAnimSequenceTransformProviderSequenceList::SetSequences

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 676 · function

```
void UAnimSequenceTransformProviderSequenceList::SetSequences(const TArray<FAnimSequenceTransformProviderSequence> & InSequences)
```

Выполняет присваивание Sequences из InSequences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 676–679

```
678 Записывает в Sequences значение InSequences
```

<a id="sym-1283670"></a>

## UAnimSequenceTransformProviderSequenceList::GetDisplayNameText

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 682 · function

```
FText UAnimSequenceTransformProviderSequenceList::GetDisplayNameText() const
```

Возвращает результат NSLOCTEXT с аргументами "AnimSequenceTransformProvider", "SequenceListDesc", "Animation Sequence List". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает NSLOCTEXT("AnimSequenceTransformProvider", "SequenceListDesc", "Animation Sequence List")
```

<a id="sym-1283671"></a>

## UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 687 · prototype

```
void UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315104)

<a id="sym-1283672"></a>

## UAnimSequenceTransformProviderBlendSpaceList::GetBlendSpaces

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 701 · function

```
const TArray<FAnimSequenceTransformProviderBlendSpace> & UAnimSequenceTransformProviderBlendSpaceList::GetBlendSpaces() const
```

Границы Ctags · строки 701–704

```
703 Возвращает BlendSpaces
```

<a id="sym-1283673"></a>

## UAnimSequenceTransformProviderBlendSpaceList::SetBlendSpaces

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 706 · function

```
void UAnimSequenceTransformProviderBlendSpaceList::SetBlendSpaces(const TArray<FAnimSequenceTransformProviderBlendSpace> & InBlendSpaces)
```

Выполняет присваивание BlendSpaces из InBlendSpaces. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 706–709

```
708 Записывает в BlendSpaces значение InBlendSpaces
```

<a id="sym-1283674"></a>

## UAnimSequenceTransformProviderBlendSpaceList::GetDisplayNameText

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 712 · function

```
FText UAnimSequenceTransformProviderBlendSpaceList::GetDisplayNameText() const
```

Возвращает результат NSLOCTEXT с аргументами "AnimSequenceTransformProvider", "BlendSpaceListDesc", "Animation Blend Space List". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает NSLOCTEXT("AnimSequenceTransformProvider", "BlendSpaceListDesc", "Animation Blend Space List")
```

<a id="sym-1283675"></a>

## UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 717 · prototype

```
void UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315107)

<a id="sym-1283676"></a>

## FAnimSequenceTransformProviderRenderData::~FAnimSequenceTransformProviderRenderData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 735 · prototype

```
FAnimSequenceTransformProviderRenderData::~FAnimSequenceTransformProviderRenderData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315071)

<a id="sym-1283677"></a>

## FAnimSequenceTransformProviderRenderData::GetLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 737 · function

```
TArrayView<FAnimSequenceTransformProviderRenderLayer> FAnimSequenceTransformProviderRenderData::GetLayers()
```

AST · строки 737–740

```
739 Возвращает Layers
```

<a id="sym-1283678"></a>

## FAnimSequenceTransformProviderRenderData::GetLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 742 · function

```
TConstArrayView<FAnimSequenceTransformProviderRenderLayer> FAnimSequenceTransformProviderRenderData::GetLayers() const
```

AST · строки 742–745

```
744 Возвращает Layers
```

<a id="sym-1283679"></a>

## FAnimSequenceTransformProviderRenderData::GetNumLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 747 · function

```
int32 FAnimSequenceTransformProviderRenderData::GetNumLayers() const
```

Возвращает результат Layers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает Layers.Num()
```

<a id="sym-1283680"></a>

## FAnimSequenceTransformProviderRenderData::GetMeshSpaceMask

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 752 · function

```
uint32 FAnimSequenceTransformProviderRenderData::GetMeshSpaceMask() const
```

AST · строки 752–755

```
754 Возвращает MeshSpaceMask
```

<a id="sym-1283681"></a>

## FAnimSequenceTransformProviderRenderData::GetLayerModeMask

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 757 · function

```
uint32 FAnimSequenceTransformProviderRenderData::GetLayerModeMask() const
```

AST · строки 757–760

```
759 Возвращает LayerModeMask
```

<a id="sym-1283682"></a>

## FAnimSequenceTransformProviderRenderData::IsTrackActive

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 762 · function

```
bool FAnimSequenceTransformProviderRenderData::IsTrackActive(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 762–765

```
764 Возвращает (LayerIndex == 0 || Layers[LayerIndex].Weight > 0.0f) && Layers[LayerIndex].Tracks.IsActiveIndex(TrackIndex)
```

<a id="sym-1283683"></a>

## FAnimSequenceTransformProviderRenderData::GetNumActiveLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 767 · function

```
int32 FAnimSequenceTransformProviderRenderData::GetNumActiveLayers(int32 TrackIndex) const
```

AST · строки 767–775

```
769 Объявляет — int32 Count = 0;
770 Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); LayerIndex++)
772   Обновляет Count операцией += с IsTrackActive(TrackIndex, LayerIndex) ? 1 : 0
774 Возвращает Count
```

<a id="sym-1283684"></a>

## FAnimSequenceTransformProviderRenderData::Patch

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 778 · prototype

```
void FAnimSequenceTransformProviderRenderData::Patch(TArray<FAnimSequenceTrackPool::FPatch> && InPatches,TArray<FAnimSequenceTransformProviderRenderLayer> && InLayers,double WorldTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315074)

<a id="sym-1283685"></a>

## FAnimSequenceTransformProviderRenderData::InsertProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 779 · prototype

```
void FAnimSequenceTransformProviderRenderData::InsertProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315072)

<a id="sym-1283686"></a>

## FAnimSequenceTransformProviderRenderData::RemoveProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 780 · prototype

```
void FAnimSequenceTransformProviderRenderData::RemoveProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315073)

<a id="sym-1283687"></a>

## FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 796 · prototype

```
FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy(TConstArrayView<FAnimSequenceTransformProviderSequence> Sequences,FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315076)

<a id="sym-1283688"></a>

## FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 797 · prototype

```
FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy(TConstArrayView<FAnimSequenceTransformProviderSequence> Sequences,FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy,FAnimSequenceTransformProviderRenderData & RenderData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315077)

<a id="sym-1283689"></a>

## FAnimSequenceTransformProviderProxy::~FAnimSequenceTransformProviderProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 798 · prototype

```
FAnimSequenceTransformProviderProxy::~FAnimSequenceTransformProviderProxy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315078)

<a id="sym-1283690"></a>

## FAnimSequenceTransformProviderProxy::CreateRenderThreadResources

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 801 · prototype

```
void FAnimSequenceTransformProviderProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315079)

<a id="sym-1283691"></a>

## FAnimSequenceTransformProviderProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 802 · prototype

```
void FAnimSequenceTransformProviderProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315080)

<a id="sym-1283692"></a>

## FAnimSequenceTransformProviderProxy::GetSequences

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 804 · function

```
TConstArrayView<FAnimSequenceTransformProviderSequence> FAnimSequenceTransformProviderProxy::GetSequences() const
```

AST · строки 804–807

```
806 Возвращает Sequences
```

<a id="sym-1283693"></a>

## FAnimSequenceTransformProviderProxy::GetSceneExtensionProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 809 · function

```
FInstancedSkinningSceneExtensionProxy * FAnimSequenceTransformProviderProxy::GetSceneExtensionProxy() const
```

AST · строки 809–812

```
811 Возвращает SceneExtensionProxy
```

<a id="sym-1283694"></a>

## FAnimSequenceTransformProviderProxy::GetRenderData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 814 · function

```
FAnimSequenceTransformProviderRenderData * FAnimSequenceTransformProviderProxy::GetRenderData() const
```

AST · строки 814–817

```
816 Возвращает RenderData
```

<a id="sym-1283695"></a>

## FAnimSequenceTransformProviderProxy::GetLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 819 · function

```
TConstArrayView<FAnimSequenceTransformProviderRenderLayer> FAnimSequenceTransformProviderProxy::GetLayers() const
```

Возвращает результат RenderData->GetLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает RenderData->GetLayers()
```

<a id="sym-1283696"></a>

## FAnimSequenceTransformProviderProxy::GetNumLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 824 · function

```
int32 FAnimSequenceTransformProviderProxy::GetNumLayers() const
```

Возвращает результат RenderData->GetNumLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает RenderData->GetNumLayers()
```

<a id="sym-1283697"></a>

## IAnimSequenceTransformProvider::~IAnimSequenceTransformProvider

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 841 · prototype

```
IAnimSequenceTransformProvider::~IAnimSequenceTransformProvider()
```

Явное объявление · строки 841–841

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283698"></a>

## IAnimSequenceTransformProvider::RegisterProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 843 · function

```
void IAnimSequenceTransformProvider::RegisterProxy(FAnimSequenceTransformProviderProxy * Proxy)
```

AST · строки 843–843

```
843 Пустое тело функции.
```

<a id="sym-1283699"></a>

## IAnimSequenceTransformProvider::UnregisterProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 844 · function

```
void IAnimSequenceTransformProvider::UnregisterProxy(FAnimSequenceTransformProviderProxy * Proxy)
```

AST · строки 844–844

```
844 Пустое тело функции.
```

<a id="sym-1283700"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 853 · function

```
FArchive & operator <<(FArchive & Ar,FAnimSequenceTransformProviderCachedData & CachedData)
```

Границы Ctags · строки 853–869

```
855 Операция — Ar << CachedData.SequenceBounds
858 Если (Ar.IsLoading())
860   Записывает в CachedData.ConservativeBounds значение FBoxSphereBounds(ForceInit)
861   Цикл — for (int32 Index = 0; Index < CachedData.SequenceBounds.Num(); Index++)
863     Записывает в CachedData.ConservativeBounds значение (Index == 0) ? CachedData.SequenceBounds[Index] : CachedData.ConservativeBounds + CachedData.SequenceBounds[Index]
868 Возвращает Ar
```

<a id="sym-1283701"></a>

## UAnimSequenceTransformProviderData::IsEnabled

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 877 · prototype

```
bool UAnimSequenceTransformProviderData::IsEnabled() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315081)

<a id="sym-1283702"></a>

## UAnimSequenceTransformProviderData::IsGpuOnly

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 878 · function

```
bool UAnimSequenceTransformProviderData::IsGpuOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 878–878

```
878 Возвращает true
```

<a id="sym-1283703"></a>

## UAnimSequenceTransformProviderData::GetTransformProviderID

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 879 · prototype

```
const FGuid & UAnimSequenceTransformProviderData::GetTransformProviderID() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315082)

<a id="sym-1283704"></a>

## UAnimSequenceTransformProviderData::GetUniqueAnimationCount

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 880 · prototype

```
uint32 UAnimSequenceTransformProviderData::GetUniqueAnimationCount() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315083)

<a id="sym-1283705"></a>

## UAnimSequenceTransformProviderData::UsesSkeletonBatching

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 881 · prototype

```
bool UAnimSequenceTransformProviderData::UsesSkeletonBatching() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315084)

<a id="sym-1283706"></a>

## UAnimSequenceTransformProviderData::HasAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 882 · prototype

```
bool UAnimSequenceTransformProviderData::HasAnimationBounds() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315085)

<a id="sym-1283707"></a>

## UAnimSequenceTransformProviderData::GetAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 883 · prototype

```
bool UAnimSequenceTransformProviderData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315086)

<a id="sym-1283708"></a>

## UAnimSequenceTransformProviderData::IsCompiling

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 884 · prototype

```
bool UAnimSequenceTransformProviderData::IsCompiling() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315087)

<a id="sym-1283709"></a>

## UAnimSequenceTransformProviderData::GetSkinningDataOffset

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 885 · prototype

```
uint32 UAnimSequenceTransformProviderData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315088)

<a id="sym-1283710"></a>

## UAnimSequenceTransformProviderData::CreateRenderProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 886 · prototype

```
FTransformProviderRenderProxy * UAnimSequenceTransformProviderData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315093)

<a id="sym-1283711"></a>

## UAnimSequenceTransformProviderData::BeginDestroy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 887 · prototype

```
void UAnimSequenceTransformProviderData::BeginDestroy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315089)

<a id="sym-1283712"></a>

## UAnimSequenceTransformProviderData::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 888 · prototype

```
bool UAnimSequenceTransformProviderData::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315090)

<a id="sym-1283713"></a>

## UAnimSequenceTransformProviderData::GetRootTransformProvider

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 889 · prototype

```
UTransformProviderData * UAnimSequenceTransformProviderData::GetRootTransformProvider()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315098)

<a id="sym-1283714"></a>

## UAnimSequenceTransformProviderData::Serialize

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 890 · prototype

```
void UAnimSequenceTransformProviderData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315110)

<a id="sym-1283715"></a>

## UAnimSequenceTransformProviderData::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 891 · prototype

```
void UAnimSequenceTransformProviderData::PostLoad()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315111)

<a id="sym-1283716"></a>

## UAnimSequenceTransformProviderData::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 894 · prototype

```
void UAnimSequenceTransformProviderData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315112)

<a id="sym-1283717"></a>

## UAnimSequenceTransformProviderData::IsDataValid

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 895 · prototype

```
EDataValidationResult UAnimSequenceTransformProviderData::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315116)

<a id="sym-1283718"></a>

## UAnimSequenceTransformProviderData::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 896 · prototype

```
void UAnimSequenceTransformProviderData::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315043)

<a id="sym-1283719"></a>

## UAnimSequenceTransformProviderData::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 897 · prototype

```
bool UAnimSequenceTransformProviderData::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315044)

<a id="sym-1283720"></a>

## UAnimSequenceTransformProviderData::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 898 · prototype

```
void UAnimSequenceTransformProviderData::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315045)

<a id="sym-1283721"></a>

## UAnimSequenceTransformProviderData::TryCancelAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 901 · prototype

```
bool UAnimSequenceTransformProviderData::TryCancelAsyncTasks()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315046)

Комментарий исходника

```
Try to cancel any pending async tasks. Returns true if there is no more async tasks pending, false otherwise.
```

<a id="sym-1283722"></a>

## UAnimSequenceTransformProviderData::IsAsyncTaskComplete

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 904 · prototype

```
bool UAnimSequenceTransformProviderData::IsAsyncTaskComplete() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315047)

Комментарий исходника

```
Returns false if there is currently an async task running
```

<a id="sym-1283723"></a>

## UAnimSequenceTransformProviderData::WaitForAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 907 · prototype

```
bool UAnimSequenceTransformProviderData::WaitForAsyncTasks(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315048)

Комментарий исходника

```
Wait until all async tasks are complete, up to a time limit. Returns true if all tasks are completed.
```

<a id="sym-1283724"></a>

## UAnimSequenceTransformProviderData::GetSkinnedAsset

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 913 · function

```
USkinnedAsset * UAnimSequenceTransformProviderData::GetSkinnedAsset() const
```

AST · строки 913–916

```
915 Возвращает SkinnedAsset
```

<a id="sym-1283725"></a>

## UAnimSequenceTransformProviderData::GetSequences

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 919 · function

```
const TArray<struct FAnimSequenceTransformProviderSequence> & UAnimSequenceTransformProviderData::GetSequences() const
```

Границы Ctags · строки 919–922

```
921 Возвращает Sequences
```

<a id="sym-1283726"></a>

## UAnimSequenceTransformProviderData::GetSequencePlayLength

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 926 · prototype

```
float UAnimSequenceTransformProviderData::GetSequencePlayLength(int32 SequenceIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315094)

Комментарий исходника

```
Returns the play length for a sequence.
```

<a id="sym-1283727"></a>

## UAnimSequenceTransformProviderData::GetLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 929 · function

```
const TArray<struct FAnimSequenceTransformProviderLayer> & UAnimSequenceTransformProviderData::GetLayers() const
```

Границы Ctags · строки 929–932

```
931 Возвращает Layers
```

<a id="sym-1283728"></a>

## UAnimSequenceTransformProviderData::GetBlendSpaces

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 935 · function

```
const TArray<FAnimSequenceTransformProviderBlendSpace> & UAnimSequenceTransformProviderData::GetBlendSpaces() const
```

Границы Ctags · строки 935–938

```
937 Возвращает BlendSpaces
```

<a id="sym-1283729"></a>

## UAnimSequenceTransformProviderData::GetLayerStack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 941 · function

```
UAnimSequenceTransformProviderLayerStack * UAnimSequenceTransformProviderData::GetLayerStack() const
```

AST · строки 941–944

```
943 Возвращает LayerStack
```

<a id="sym-1283730"></a>

## UAnimSequenceTransformProviderData::GetSequenceList

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 946 · function

```
UAnimSequenceTransformProviderSequenceList * UAnimSequenceTransformProviderData::GetSequenceList() const
```

AST · строки 946–949

```
948 Возвращает SequenceList
```

<a id="sym-1283731"></a>

## UAnimSequenceTransformProviderData::GetNumLayers

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 954 · function

```
int32 UAnimSequenceTransformProviderData::GetNumLayers() const
```

AST · строки 954–957

```
956 Возвращает GetLayers().Num()
```

<a id="sym-1283732"></a>

## UAnimSequenceTransformProviderData::CreateFromAnimBankData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 962 · prototype

```
UAnimSequenceTransformProviderData * UAnimSequenceTransformProviderData::CreateFromAnimBankData(UAnimBankData * InAnimBankData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315114)

Комментарий исходника

```
Creates a transform provider data asset from an AnimBankData asset.
```

<a id="sym-1283733"></a>

## UAnimSequenceTransformProviderData::CreateFromAnimBank

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 966 · prototype

```
UAnimSequenceTransformProviderData * UAnimSequenceTransformProviderData::CreateFromAnimBank(UAnimBank * InAnimBank)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315115)

Комментарий исходника

```
Creates a transform provider data asset from an AnimBank asset.
```

<a id="sym-1283734"></a>

## UAnimSequenceTransformProviderData::IsValidFor

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 970 · prototype

```
bool UAnimSequenceTransformProviderData::IsValidFor(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315091)

<a id="sym-1283735"></a>

## UAnimSequenceTransformProviderData::ForEachReferencingProvider

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 974 · prototype

```
void UAnimSequenceTransformProviderData::ForEachReferencingProvider(TFunctionRef<bool (const UAnimSequenceTransformProviderData *)> Predicate,TFunctionRef<void (UAnimSequenceTransformProviderData *)> Action)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315099)

<a id="sym-1283736"></a>

## UAnimSequenceTransformProviderData::GetWorldTime

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1010 · prototype

```
double UAnimSequenceTransformProviderData::GetWorldTime() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315097)

<a id="sym-1283737"></a>

## UAnimSequenceTransformProviderData::CreateDerivedDataKeyHash

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1017 · prototype

```
FIoHash UAnimSequenceTransformProviderData::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315036)

<a id="sym-1283738"></a>

## UAnimSequenceTransformProviderData::BeginCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1018 · prototype

```
FIoHash UAnimSequenceTransformProviderData::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315037)

<a id="sym-1283739"></a>

## UAnimSequenceTransformProviderData::CacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1019 · prototype

```
FAnimSequenceTransformProviderCachedData * UAnimSequenceTransformProviderData::CacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315041)

<a id="sym-1283740"></a>

## UAnimSequenceTransformProviderData::PollCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1020 · prototype

```
bool UAnimSequenceTransformProviderData::PollCacheDerivedData(const FIoHash & KeyHash) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315038)

<a id="sym-1283741"></a>

## UAnimSequenceTransformProviderData::PollCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1021 · prototype

```
bool UAnimSequenceTransformProviderData::PollCacheDerivedData() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315039)

<a id="sym-1283742"></a>

## UAnimSequenceTransformProviderData::EndCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1022 · prototype

```
void UAnimSequenceTransformProviderData::EndCacheDerivedData(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315040)

<a id="sym-1283743"></a>

## UAnimSequenceTransformProviderData::FinishCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1023 · prototype

```
void UAnimSequenceTransformProviderData::FinishCacheDerivedData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315042)

<a id="sym-1283744"></a>

## UAnimSequenceTransformProviderDataInstance::IsEnabled

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1043 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::IsEnabled() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315128)

<a id="sym-1283745"></a>

## UAnimSequenceTransformProviderDataInstance::GetUniqueAnimationCount

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1044 · prototype

```
uint32 UAnimSequenceTransformProviderDataInstance::GetUniqueAnimationCount() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315129)

<a id="sym-1283746"></a>

## UAnimSequenceTransformProviderDataInstance::GetSkinningDataOffset

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1045 · prototype

```
uint32 UAnimSequenceTransformProviderDataInstance::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315130)

<a id="sym-1283747"></a>

## UAnimSequenceTransformProviderDataInstance::HasAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1046 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::HasAnimationBounds() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315131)

<a id="sym-1283748"></a>

## UAnimSequenceTransformProviderDataInstance::GetAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1047 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315132)

<a id="sym-1283749"></a>

## UAnimSequenceTransformProviderDataInstance::IsCompiling

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1048 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::IsCompiling() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315134)

<a id="sym-1283750"></a>

## UAnimSequenceTransformProviderDataInstance::GetRootTransformProvider

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1049 · prototype

```
UTransformProviderData * UAnimSequenceTransformProviderDataInstance::GetRootTransformProvider()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315133)

<a id="sym-1283751"></a>

## UAnimSequenceTransformProviderDataInstance::CreateRenderProxy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1050 · prototype

```
FTransformProviderRenderProxy * UAnimSequenceTransformProviderDataInstance::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315135)

<a id="sym-1283752"></a>

## UAnimSequenceTransformProviderDataInstance::BeginDestroy

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1051 · prototype

```
void UAnimSequenceTransformProviderDataInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315136)

<a id="sym-1283753"></a>

## UAnimSequenceTransformProviderDataInstance::Serialize

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1052 · prototype

```
void UAnimSequenceTransformProviderDataInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315149)

<a id="sym-1283754"></a>

## UAnimSequenceTransformProviderDataInstance::SubmitChanges

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1053 · prototype

```
void UAnimSequenceTransformProviderDataInstance::SubmitChanges()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315144)

<a id="sym-1283755"></a>

## UAnimSequenceTransformProviderDataInstance::CreateAnimSequenceTransformProviderDataInstance

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1057 · prototype

```
UAnimSequenceTransformProviderDataInstance * UAnimSequenceTransformProviderDataInstance::CreateAnimSequenceTransformProviderDataInstance(UAnimSequenceTransformProviderData * ProviderData,UInstancedSkinnedMeshComponent * Owner)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315126)

Комментарий исходника

```
Creates an instance from a provider data asset.
```

<a id="sym-1283756"></a>

## UAnimSequenceTransformProviderDataInstance::SetLayerWeight

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1061 · prototype

```
void UAnimSequenceTransformProviderDataInstance::SetLayerWeight(int32 TrackIndex,int32 LayerIndex,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315150)

Комментарий исходника

```
Sets the per-track weight for a layer. Multiplied with the asset's layer weight.
```

<a id="sym-1283757"></a>

## UAnimSequenceTransformProviderDataInstance::GetLayerWeight

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1065 · prototype

```
float UAnimSequenceTransformProviderDataInstance::GetLayerWeight(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315151)

Комментарий исходника

```
Returns the per-track weight for a layer, or 1.0 if invalid.
```

<a id="sym-1283758"></a>

## UAnimSequenceTransformProviderDataInstance::AllocateTrack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1069 · prototype

```
int32 UAnimSequenceTransformProviderDataInstance::AllocateTrack()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315152)

Комментарий исходника

```
Allocates a track slot across all layer pools with no animation data.
```

<a id="sym-1283759"></a>

## UAnimSequenceTransformProviderDataInstance::DeallocateTrack

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1073 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::DeallocateTrack(int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315153)

Комментарий исходника

```
Deallocates a track across all layer pools.
```

<a id="sym-1283760"></a>

## UAnimSequenceTransformProviderDataInstance::SetAutoPlayData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1077 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetAutoPlayData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackAutoPlayData & Data)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315154)

Комментарий исходника

```
Sets auto play animation data on a track layer.
```

<a id="sym-1283761"></a>

## UAnimSequenceTransformProviderDataInstance::SetManualData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1081 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetManualData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackManualData & Data)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315155)

Комментарий исходника

```
Sets manual animation data on a track layer.
```

<a id="sym-1283762"></a>

## UAnimSequenceTransformProviderDataInstance::SetBlendSpaceData

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1085 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetBlendSpaceData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackBlendSpaceData & Data)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315163)

Комментарий исходника

```
Sets the blend space data for a track layer. The blend space index must reference a valid entry in the BlendSpaces array.
```

<a id="sym-1283763"></a>

## UAnimSequenceTransformProviderDataInstance::SetBlendSpacePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1089 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetBlendSpacePosition(int32 TrackIndex,int32 LayerIndex,FVector2f Position)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315164)

Комментарий исходника

```
Updates the blend space 2D position on a track layer without resetting the animation.
```

<a id="sym-1283764"></a>

## UAnimSequenceTransformProviderDataInstance::SetManualPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1093 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetManualPosition(int32 TrackIndex,int32 LayerIndex,float Position)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315165)

Комментарий исходника

```
Updates the manual position on a track layer without resetting the animation.
```

<a id="sym-1283765"></a>

## UAnimSequenceTransformProviderDataInstance::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1097 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetPlayRate(int32 TrackIndex,int32 LayerIndex,float PlayRate)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315156)

Комментарий исходника

```
Sets the play rate on a track layer. Works for auto-play and blend space modes.
```

<a id="sym-1283766"></a>

## UAnimSequenceTransformProviderDataInstance::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1101 · prototype

```
float UAnimSequenceTransformProviderDataInstance::GetPlayRate(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315157)

Комментарий исходника

```
Returns the play rate for a track layer, or 0.0 for manual mode, or 1.0 if invalid.
```

<a id="sym-1283767"></a>

## UAnimSequenceTransformProviderDataInstance::SetLoopMode

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1105 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::SetLoopMode(int32 TrackIndex,int32 LayerIndex,EAnimSequenceTrackLoopMode LoopMode)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315158)

Комментарий исходника

```
Sets the loop mode on a track layer.
```

<a id="sym-1283768"></a>

## UAnimSequenceTransformProviderDataInstance::GetLoopMode

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1109 · prototype

```
EAnimSequenceTrackLoopMode UAnimSequenceTransformProviderDataInstance::GetLoopMode(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315159)

Комментарий исходника

```
Returns the loop mode for a track layer.
```

<a id="sym-1283769"></a>

## UAnimSequenceTransformProviderDataInstance::GetPosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1113 · prototype

```
FAnimSequenceTrackPosition UAnimSequenceTransformProviderDataInstance::GetPosition(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315162)

Комментарий исходника

```
Returns the current playback position state for a track layer. Source/target blend info requires bEnableBlendTracking.
```

<a id="sym-1283770"></a>

## UAnimSequenceTransformProviderDataInstance::GetBlendSpacePosition

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1117 · prototype

```
FVector2f UAnimSequenceTransformProviderDataInstance::GetBlendSpacePosition(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315166)

Комментарий исходника

```
Returns the 2D blend space position for a track layer, or zero if not in blend space mode.
```

<a id="sym-1283771"></a>

## UAnimSequenceTransformProviderDataInstance::GetSequenceIndex

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1121 · prototype

```
int32 UAnimSequenceTransformProviderDataInstance::GetSequenceIndex(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315160)

Комментарий исходника

```
Returns the sequence index for a track layer. Returns INDEX_NONE for blend space mode.
```

<a id="sym-1283772"></a>

## UAnimSequenceTransformProviderDataInstance::GetTrackMode

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1125 · prototype

```
EAnimSequenceTrackMode UAnimSequenceTransformProviderDataInstance::GetTrackMode(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315161)

Комментарий исходника

```
Returns the current playback mode for a track layer.
```

<a id="sym-1283773"></a>

## UAnimSequenceTransformProviderDataInstance::MarkOwnerRenderStateDirty

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1128 · prototype

```
void UAnimSequenceTransformProviderDataInstance::MarkOwnerRenderStateDirty()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315138)

<a id="sym-1283774"></a>

## UAnimSequenceTransformProviderDataInstance::InitLayerPools

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1129 · prototype

```
void UAnimSequenceTransformProviderDataInstance::InitLayerPools(bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315139)

<a id="sym-1283775"></a>

## UAnimSequenceTransformProviderDataInstance::SetParentProvider

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1130 · prototype

```
void UAnimSequenceTransformProviderDataInstance::SetParentProvider(UAnimSequenceTransformProviderData * ProviderData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315127)

<a id="sym-1283776"></a>

## UAnimSequenceTransformProviderDataInstance::IsValidTrackAndLayer

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1131 · prototype

```
bool UAnimSequenceTransformProviderDataInstance::IsValidTrackAndLayer(int32 TrackIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315141)

<a id="sym-1283777"></a>

## UAnimSequenceTransformProviderDataInstance::BuildBlendSpaceCaches

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1152 · prototype

```
void UAnimSequenceTransformProviderDataInstance::BuildBlendSpaceCaches()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315142)

<a id="sym-1283778"></a>

## UAnimSequenceTransformProviderDataInstance::ResolveBlendSpaceSamples

Source/Runtime/Engine/Classes/Animation/AnimSequenceTransformProviderData.h, строка 1153 · prototype

```
void UAnimSequenceTransformProviderDataInstance::ResolveBlendSpaceSamples(FAnimSequenceTrackPackedData & Data) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315143)

<a id="sym-1283779"></a>

## FAnimSetMeshLinkup::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 23 · prototype

```
FAnimSetMeshLinkup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283780"></a>

## FAnimSetMeshLinkup::BuildLinkup

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 36 · prototype

```
void FAnimSetMeshLinkup::BuildLinkup(USkeletalMesh * InSkelMesh,class UAnimSet * InAnimSet)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315176)

Комментарий исходника

```
Reset this linkup and re-create between the provided skeletal mesh and anim set.
```

<a id="sym-1283781"></a>

## UAnimSet::GetMeshLinkupIndex

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 112 · prototype

```
int32 UAnimSet::GetMeshLinkupIndex(class USkeletalMesh * SkelMesh)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315172)

Комментарий исходника

```
Find a mesh linkup table (mapping of sequence tracks to bone indices) for a particular SkeletalMesh
If one does not already exist, create it now.

@param SkelMesh SkeletalMesh to look for linkup with.

@return Index of Linkup between mesh and animation set.
```

<a id="sym-1283782"></a>

## UAnimSet::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 120 · prototype

```
void UAnimSet::PostLoad()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315168)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1283783"></a>

## UAnimSet::CanPlayOnSkeletalMesh

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 132 · prototype

```
bool UAnimSet::CanPlayOnSkeletalMesh(USkeletalMesh * SkelMesh) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315169)

Комментарий исходника

```
See if we can play sequences from this AnimSet on the provided USkeletalMesh.
Returns true if there is a bone in SkelMesh for every track in the AnimSet,
or there is a track of animation for every bone of the SkelMesh.

@param	SkelMesh	USkeletalMesh to compare the AnimSet against.
@return				true if animation set can play on supplied USkeletalMesh, false if not.
```

<a id="sym-1283784"></a>

## UAnimSet::GetSkeletalMeshMatchRatio

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 135 · prototype

```
float UAnimSet::GetSkeletalMeshMatchRatio(USkeletalMesh * SkelMesh) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315170)

Комментарий исходника

```
Get Ratio of how much that mesh fits that animation set
```

<a id="sym-1283785"></a>

## UAnimSet::FindAnimSequence

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 143 · prototype

```
UAnimSequence * UAnimSet::FindAnimSequence(FName SequenceName)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315171)

Комментарий исходника

```
Returns the AnimSequence with the specified name in this set.

@param		SequenceName	Name of sequence to find.
@return						Pointer to AnimSequence with desired name, or NULL if sequence was not found.
```

<a id="sym-1283786"></a>

## UAnimSet::FindTrackWithName

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 148 · function

```
int32 UAnimSet::FindTrackWithName(FName BoneName) const
```

Возвращает результат TrackBoneNames.Find с аргументами  BoneName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TrackBoneNames.Find( BoneName )
```

<a id="sym-1283787"></a>

## UAnimSet::ResetAnimSet

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 156 · prototype

```
void UAnimSet::ResetAnimSet()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315173)

Комментарий исходника

```
Clears all sequences and resets the TrackBoneNames table.
```

<a id="sym-1283788"></a>

## UAnimSet::RemoveAnimSequenceFromAnimSet

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 162 · prototype

```
bool UAnimSet::RemoveAnimSequenceFromAnimSet(UAnimSequence * AnimSeq)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315174)

Комментарий исходника

```
Properly remove an AnimSequence from an AnimSet, and updates references it might have.
@return true if AnimSequence was properly removed, false if it wasn't found.
```

<a id="sym-1283789"></a>

## UAnimSet::ClearAllAnimSetLinkupCaches

Source/Runtime/Engine/Classes/Animation/AnimSet.h, строка 165 · prototype

```
void UAnimSet::ClearAllAnimSetLinkupCaches()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315175)

Комментарий исходника

```
Util that finds all AnimSets and flushes their LinkupCache, then calls InitAnimTree on all SkeletalMeshComponents.
```

<a id="sym-1283790"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 20 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FPostEvaluateAnimEvent)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostEvaluateAnimEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1283791"></a>

## UAnimSingleNodeInstance::~UAnimSingleNodeInstance

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UAnimSingleNodeInstance::~UAnimSingleNodeInstance()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283792"></a>

## UAnimSingleNodeInstance::NativeInitializeAnimation

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 40 · prototype

```
void UAnimSingleNodeInstance::NativeInitializeAnimation()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315186)

Комментарий исходника

```
~ Begin UAnimInstance Interface
```

<a id="sym-1283793"></a>

## UAnimSingleNodeInstance::NativePostEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 41 · prototype

```
void UAnimSingleNodeInstance::NativePostEvaluateAnimation()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315187)

<a id="sym-1283794"></a>

## UAnimSingleNodeInstance::OnMontageInstanceStopped

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 42 · prototype

```
void UAnimSingleNodeInstance::OnMontageInstanceStopped(FAnimMontageInstance & StoppedMontageInstance)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315188)

<a id="sym-1283795"></a>

## UAnimSingleNodeInstance::Montage_Advance

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 45 · prototype

```
void UAnimSingleNodeInstance::Montage_Advance(float DeltaTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315189)

<a id="sym-1283796"></a>

## UAnimSingleNodeInstance::SetMirrorDataTable

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 49 · prototype

```
void UAnimSingleNodeInstance::SetMirrorDataTable(const UMirrorDataTable * MirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315190)

<a id="sym-1283797"></a>

## UAnimSingleNodeInstance::GetMirrorDataTable

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 51 · prototype

```
const UMirrorDataTable * UAnimSingleNodeInstance::GetMirrorDataTable()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315191)

<a id="sym-1283798"></a>

## UAnimSingleNodeInstance::SetLooping

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 53 · prototype

```
void UAnimSingleNodeInstance::SetLooping(bool bIsLooping)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315194)

<a id="sym-1283799"></a>

## UAnimSingleNodeInstance::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 55 · prototype

```
void UAnimSingleNodeInstance::SetPlayRate(float InPlayRate)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315200)

<a id="sym-1283800"></a>

## UAnimSingleNodeInstance::SetReverse

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 57 · prototype

```
void UAnimSingleNodeInstance::SetReverse(bool bInReverse)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315203)

<a id="sym-1283801"></a>

## UAnimSingleNodeInstance::SetPosition

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 59 · prototype

```
void UAnimSingleNodeInstance::SetPosition(float InPosition,bool bFireNotifies=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315205)

<a id="sym-1283802"></a>

## UAnimSingleNodeInstance::SetPositionWithPreviousTime

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 61 · prototype

```
void UAnimSingleNodeInstance::SetPositionWithPreviousTime(float InPosition,float InPreviousTime,bool bFireNotifies=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315204)

<a id="sym-1283803"></a>

## UAnimSingleNodeInstance::SetBlendSpacePosition

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 63 · prototype

```
void UAnimSingleNodeInstance::SetBlendSpacePosition(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315206)

<a id="sym-1283804"></a>

## UAnimSingleNodeInstance::SetPlaying

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 65 · prototype

```
void UAnimSingleNodeInstance::SetPlaying(bool bIsPlaying)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315195)

<a id="sym-1283805"></a>

## UAnimSingleNodeInstance::GetLength

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 67 · prototype

```
float UAnimSingleNodeInstance::GetLength()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315210)

<a id="sym-1283806"></a>

## UAnimSingleNodeInstance::PlayAnim

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 70 · prototype

```
void UAnimSingleNodeInstance::PlayAnim(bool bIsLooping=false,float InPlayRate=1.f,float InStartPosition=0.f)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315192)

Комментарий исходника

```
For AnimSequence specific *
```

<a id="sym-1283807"></a>

## UAnimSingleNodeInstance::StopAnim

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 72 · prototype

```
void UAnimSingleNodeInstance::StopAnim()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315193)

<a id="sym-1283808"></a>

## UAnimSingleNodeInstance::SetAnimationAsset

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 75 · prototype

```
void UAnimSingleNodeInstance::SetAnimationAsset(UAnimationAsset * NewAsset,bool bIsLooping=true,float InPlayRate=1.f)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315178)

Комментарий исходника

```
Set New Asset - calls InitializeAnimation, for now we need MeshComponent *
```

<a id="sym-1283809"></a>

## UAnimSingleNodeInstance::GetAnimationAsset

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 78 · prototype

```
UAnimationAsset * UAnimSingleNodeInstance::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315179)

Комментарий исходника

```
Get the currently used asset
```

<a id="sym-1283810"></a>

## UAnimSingleNodeInstance::SetPreviewCurveOverride

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 81 · prototype

```
void UAnimSingleNodeInstance::SetPreviewCurveOverride(const FName & PoseName,float Value,bool bRemoveIfZero)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315180)

Комментарий исходника

```
Set pose value
```

<a id="sym-1283811"></a>

## UAnimSingleNodeInstance::GetBlendSpaceState

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 85 · prototype

```
void UAnimSingleNodeInstance::GetBlendSpaceState(FVector & OutPosition,FVector & OutFilteredPosition) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315209)

Комментарий исходника

```
Gets the current state of any BlendSpace
```

<a id="sym-1283812"></a>

## UAnimSingleNodeInstance::StepForward

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 88 · prototype

```
void UAnimSingleNodeInstance::StepForward()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315211)

Комментарий исходника

```
AnimSequence specific *
```

<a id="sym-1283813"></a>

## UAnimSingleNodeInstance::StepBackward

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 89 · prototype

```
void UAnimSingleNodeInstance::StepBackward()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315212)

<a id="sym-1283814"></a>

## UAnimSingleNodeInstance::RestartMontage

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 92 · prototype

```
void UAnimSingleNodeInstance::RestartMontage(UAnimMontage * Montage,FName FromSection=FName ())
```

[Разбор связанной реализации](symbols-1316.md#sym-1315185)

Комментарий исходника

```
custom evaluate pose *
```

<a id="sym-1283815"></a>

## UAnimSingleNodeInstance::SetMontageLoop

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 93 · prototype

```
void UAnimSingleNodeInstance::SetMontageLoop(UAnimMontage * Montage,bool bIsLooping,FName StartingSection=FName ())
```

[Разбор связанной реализации](symbols-1316.md#sym-1315181)

<a id="sym-1283816"></a>

## UAnimSingleNodeInstance::SetMontagePreviewSlot

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 96 · prototype

```
void UAnimSingleNodeInstance::SetMontagePreviewSlot(FName PreviewSlot)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315182)

Комментарий исходника

```
Set the montage slot to preview
```

<a id="sym-1283817"></a>

## UAnimSingleNodeInstance::UpdateMontageWeightForTimeSkip

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 99 · prototype

```
void UAnimSingleNodeInstance::UpdateMontageWeightForTimeSkip(float TimeDifference)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315183)

Комментарий исходника

```
Updates montage weights based on a jump in time (as this wont be handled by SetPosition)
```

<a id="sym-1283818"></a>

## UAnimSingleNodeInstance::UpdateBlendspaceSamples

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 102 · prototype

```
void UAnimSingleNodeInstance::UpdateBlendspaceSamples(FVector InBlendInput)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315184)

Комментарий исходника

```
Updates the blendspace samples list in the case of our asset being a blendspace
```

<a id="sym-1283819"></a>

## UAnimSingleNodeInstance::IsPlaying

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 105 · prototype

```
bool UAnimSingleNodeInstance::IsPlaying() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315196)

Комментарий исходника

```
Check whether we are currently playing
```

<a id="sym-1283820"></a>

## UAnimSingleNodeInstance::IsReverse

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 108 · prototype

```
bool UAnimSingleNodeInstance::IsReverse() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315197)

Комментарий исходника

```
Check whether we are currently playing in reverse
```

<a id="sym-1283821"></a>

## UAnimSingleNodeInstance::IsLooping

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 111 · prototype

```
bool UAnimSingleNodeInstance::IsLooping() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315198)

Комментарий исходника

```
Check whether we are currently looping
```

<a id="sym-1283822"></a>

## UAnimSingleNodeInstance::GetCurrentTime

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 114 · prototype

```
float UAnimSingleNodeInstance::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315202)

Комментарий исходника

```
Get the current playback time
```

<a id="sym-1283823"></a>

## UAnimSingleNodeInstance::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 117 · prototype

```
float UAnimSingleNodeInstance::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315199)

Комментарий исходника

```
Get the current play rate multiplier
```

<a id="sym-1283824"></a>

## UAnimSingleNodeInstance::GetCurrentAsset

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 120 · prototype

```
UAnimationAsset * UAnimSingleNodeInstance::GetCurrentAsset()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315201)

Комментарий исходника

```
Get the currently playing asset. Can return NULL
```

<a id="sym-1283825"></a>

## UAnimSingleNodeInstance::GetFilterLastOutput

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 123 · prototype

```
FVector UAnimSingleNodeInstance::GetFilterLastOutput()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315214)

Комментарий исходника

```
Get the last filter output
```

<a id="sym-1283826"></a>

## UAnimSingleNodeInstance::SetInterpolationOverride

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 126 · prototype

```
void UAnimSingleNodeInstance::SetInterpolationOverride(TOptional<EAnimInterpolationType> InterpolationType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315207)

Комментарий исходника

```
Set animation interpolation type override. If not set, it will not override.
```

<a id="sym-1283827"></a>

## UAnimSingleNodeInstance::GetInterpolationOverride

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 129 · prototype

```
TOptional<EAnimInterpolationType> UAnimSingleNodeInstance::GetInterpolationOverride() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315208)

Комментарий исходника

```
Get animation interpolation type override. If not set, it will not override.
```

<a id="sym-1283828"></a>

## UAnimSingleNodeInstance::CreateAnimInstanceProxy

Source/Runtime/Engine/Classes/Animation/AnimSingleNodeInstance.h, строка 133 · prototype

```
FAnimInstanceProxy * UAnimSingleNodeInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315213)

<a id="sym-1283829"></a>

## FSlotEvaluationPose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimSlotEvaluationPose.h, строка 15 · prototype

```
FSlotEvaluationPose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283830"></a>

## FSlotEvaluationPose::FSlotEvaluationPose

Source/Runtime/Engine/Classes/Animation/AnimSlotEvaluationPose.h, строка 31 · function

```
FSlotEvaluationPose::FSlotEvaluationPose()
```

AST · строки 31–35

```
32 Инициализирует — : AdditiveType(AAT_None) , Weight(0.0f)
34 Пустое тело функции.
```

<a id="sym-1283831"></a>

## FSlotEvaluationPose::FSlotEvaluationPose

Source/Runtime/Engine/Classes/Animation/AnimSlotEvaluationPose.h, строка 37 · function

```
FSlotEvaluationPose::FSlotEvaluationPose(float InWeight,EAdditiveAnimationType InAdditiveType)
```

AST · строки 37–41

```
38 Инициализирует — : AdditiveType(InAdditiveType) , Weight(InWeight)
40 Пустое тело функции.
```

<a id="sym-1283832"></a>

## FSlotEvaluationPose::FSlotEvaluationPose

Source/Runtime/Engine/Classes/Animation/AnimSlotEvaluationPose.h, строка 43 · function

```
FSlotEvaluationPose::FSlotEvaluationPose(FSlotEvaluationPose && InEvaluationPose)
```

AST · строки 43–50

```
44 Инициализирует — : AdditiveType(InEvaluationPose.AdditiveType) , Weight(InEvaluationPose.Weight)
47 Вызывает Pose.MoveBonesFrom(InEvaluationPose.Pose)
48 Вызывает Curve.MoveFrom(InEvaluationPose.Curve)
49 Вызывает Attributes.MoveFrom(InEvaluationPose.Attributes)
```

<a id="sym-1283833"></a>

## FSlotEvaluationPose::FSlotEvaluationPose

Source/Runtime/Engine/Classes/Animation/AnimSlotEvaluationPose.h, строка 52 · prototype

```
FSlotEvaluationPose::FSlotEvaluationPose(const FSlotEvaluationPose & InEvaluationPose)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283834"></a>

## FSlotEvaluationPose::operator =

Source/Runtime/Engine/Classes/Animation/AnimSlotEvaluationPose.h, строка 53 · prototype

```
FSlotEvaluationPose & FSlotEvaluationPose::operator =(const FSlotEvaluationPose & InEvaluationPose)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1283835"></a>

## FTransitionEvent::FTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 63 · function

```
FTransitionEvent::FTransitionEvent(const FName & InEventName,const double InTimeToLive,const ETransitionRequestQueueMode & InQueueMode,const ETransitionRequestOverwriteMode & InOverwriteMode)
```

AST · строки 63–70

```
64 Инициализирует — : TimeToLive(InTimeToLive) , EventName(InEventName) , QueueMode(InQueueMode) , OverwriteMode(InOverwriteMode)
69 Записывает в CreationTime значение FPlatformTime::Seconds()
```

<a id="sym-1283836"></a>

## FTransitionEvent::IsValidRequest

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 72 · function

```
bool FTransitionEvent::IsValidRequest() const
```

Результат определяет оператор > для левого операнда TimeToLive и правого операнда 0.0.

AST · строки 72–75

```
74 Возвращает TimeToLive > 0.0
```

<a id="sym-1283837"></a>

## FTransitionEvent::GetRemainingTime

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 77 · function

```
double FTransitionEvent::GetRemainingTime() const
```

AST · строки 77–80

```
79 Возвращает TimeToLive - (FPlatformTime::Seconds() - CreationTime)
```

<a id="sym-1283838"></a>

## FTransitionEvent::HasExpired

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 82 · function

```
bool FTransitionEvent::HasExpired() const
```

AST · строки 82–85

```
84 Возвращает GetRemainingTime() <= 0.0
```

<a id="sym-1283839"></a>

## FTransitionEvent::ToBeConsumed

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 87 · function

```
bool FTransitionEvent::ToBeConsumed() const
```

AST · строки 87–94

```
89 Если (QueueMode == ETransitionRequestQueueMode::Shared && ConsumedTransitions.Num() > 0)
91   Возвращает true
93 Возвращает false
```

<a id="sym-1283840"></a>

## FTransitionEvent::HasBeenHandled

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 96 · function

```
bool FTransitionEvent::HasBeenHandled() const
```

AST · строки 96–99

```
98 Возвращает ConsumedTransitions.Num() > 0
```

<a id="sym-1283841"></a>

## FTransitionEvent::ToDebugString

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 101 · function

```
FString FTransitionEvent::ToDebugString() const
```

AST · строки 101–105

```
103 Объявляет — FString HandledByString = *FString::JoinBy(ConsumedTransitions, TEXT(", "), [](const int32& TransitionIndex) { return FString::Printf(TEXT("%d"), TransitionIndex); });
104 Возвращает FString::Printf(TEXT("%s (%.2fs) [Handled by: %s]"), *EventName.ToString(), GetRemainingTime(), *HandledByString)
```

<a id="sym-1283842"></a>

## FTransitionEvent::ToDebugString::__anone7fb194f0102

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 103 · function

```
FTransitionEvent::ToDebugString::__anone7fb194f0102(const int32& TransitionIndex)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Возвращает FString::Printf(TEXT("%d"), TransitionIndex)
```

<a id="sym-1283843"></a>

## FAnimationTransitionRule::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 112 · prototype

```
FAnimationTransitionRule::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283844"></a>

## FAnimationTransitionRule::FAnimationTransitionRule

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 124 · function

```
FAnimationTransitionRule::FAnimationTransitionRule()
```

AST · строки 124–127

```
125 Инициализирует — : TransitionReturnVal(true) , TransitionIndex(INDEX_NONE)
127 Пустое тело функции.
```

<a id="sym-1283845"></a>

## FAnimationTransitionRule::FAnimationTransitionRule

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 129 · function

```
FAnimationTransitionRule::FAnimationTransitionRule(int32 InTransitionState)
```

AST · строки 129–132

```
130 Инициализирует — : TransitionIndex(InTransitionState)
131 Пустое тело функции.
```

<a id="sym-1283846"></a>

## FAnimationStateBase::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 139 · prototype

```
FAnimationStateBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283847"></a>

## FAnimationStateBase::FAnimationStateBase

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 145 · function

```
FAnimationStateBase::FAnimationStateBase()
```

AST · строки 145–146

```
146 Пустое тело функции.
```

<a id="sym-1283848"></a>

## FAnimationState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 153 · prototype

```
FAnimationState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283849"></a>

## FAnimationState::FAnimationState

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 175 · function

```
FAnimationState::FAnimationState()
```

AST · строки 175–181

```
176 Инициализирует — : FAnimationStateBase() , StateRootNodeIndex(INDEX_NONE) , StartNotify(INDEX_NONE) , EndNotify(INDEX_NONE) , FullyBlendedNotify(INDEX_NONE)
181 Пустое тело функции.
```

<a id="sym-1283850"></a>

## FAnimationTransitionBetweenStates::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 188 · prototype

```
FAnimationTransitionBetweenStates::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283851"></a>

## FAnimationTransitionBetweenStates::FAnimationTransitionBetweenStates

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 233 · function

```
FAnimationTransitionBetweenStates::FAnimationTransitionBetweenStates()
```

AST · строки 233–250

```
234 Инициализирует — : FAnimationStateBase() , CustomCurve(nullptr) , BlendProfile(nullptr) , PreviousState(INDEX_NONE) , NextState(INDEX_NONE) , CrossfadeDuration(-1.0f) , MinTimeBeforeReentry(-1.0f) , StartNotify(INDEX_NONE) , EndNotify(INDEX_NONE) , InterruptNotify(INDEX_NONE) , BlendMode(EAlphaBlendOption::CubicInOut) , LogicType(ETransitionLogicType::TLT_StandardBlend) , bAllowInertializationForSelfTransitions(false) #if WITH_EDITOR , ReverseTransition(false)
250 Пустое тело функции.
```

<a id="sym-1283852"></a>

## FBakedStateExitTransition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 257 · prototype

```
FBakedStateExitTransition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283853"></a>

## FBakedStateExitTransition::FBakedStateExitTransition

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 296 · function

```
FBakedStateExitTransition::FBakedStateExitTransition()
```

AST · строки 296–306

```
297 Инициализирует — : CanTakeDelegateIndex(INDEX_NONE) , CustomResultNodeIndex(INDEX_NONE) , TransitionIndex(INDEX_NONE) , bDesiredTransitionReturnValue(true) , bAutomaticRemainingTimeRule(false) , bOnlyEvaluateWhenActive(false) , AutomaticRuleTriggerTime(-1.f) , SyncGroupNameToRequireValidMarkersRule(NAME_None)
305 Пустое тело функции.
```

<a id="sym-1283854"></a>

## FBakedAnimationState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 314 · prototype

```
FBakedAnimationState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283855"></a>

## FBakedAnimationState::FBakedAnimationState

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 356 · function

```
FBakedAnimationState::FBakedAnimationState()
```

AST · строки 356–364

```
357 Инициализирует — : StateRootNodeIndex(INDEX_NONE) , StartNotify(INDEX_NONE) , EndNotify(INDEX_NONE) , FullyBlendedNotify(INDEX_NONE) , EntryRuleNodeIndex(INDEX_NONE) , bAlwaysResetOnEntry(false) , bIsAConduit(false)
364 Пустое тело функции.
```

<a id="sym-1283856"></a>

## FBakedAnimationStateMachine::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 370 · prototype

```
FBakedAnimationStateMachine::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283857"></a>

## FBakedAnimationStateMachine::FBakedAnimationStateMachine

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 392 · function

```
FBakedAnimationStateMachine::FBakedAnimationStateMachine()
```

AST · строки 392–394

```
393 Инициализирует — : InitialState(INDEX_NONE)
394 Пустое тело функции.
```

<a id="sym-1283858"></a>

## FBakedAnimationStateMachine::FindStateIndex

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 397 · prototype

```
int32 FBakedAnimationStateMachine::FindStateIndex(const FName & StateName) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315239)

Комментарий исходника

```
Finds a state by name or INDEX_NONE if no such state exists
```

<a id="sym-1283859"></a>

## FBakedAnimationStateMachine::FindTransitionIndex

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 400 · prototype

```
int32 FBakedAnimationStateMachine::FindTransitionIndex(const FName & InStateNameFrom,const FName & InStateNameTo) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315240)

Комментарий исходника

```
Find the index of a transition from StateNameFrom to StateNameTo
```

<a id="sym-1283860"></a>

## FBakedAnimationStateMachine::FindTransitionIndex

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 401 · prototype

```
int32 FBakedAnimationStateMachine::FindTransitionIndex(const int32 InStateIdxFrom,const int32 InStateIdxTo) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315241)

<a id="sym-1283861"></a>

## FBakedAnimationStateMachine::GetStatID

Source/Runtime/Engine/Classes/Animation/AnimStateMachineTypes.h, строка 405 · function

```
TStatId FBakedAnimationStateMachine::GetStatID() const
```

AST · строки 405–412

```
407 Если (!StatID.IsValidStat())
409   Записывает в StatID значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_Anim>(MachineName)
411 Возвращает StatID
```

<a id="sym-1283862"></a>

## FAnimStreamableChunk::FAnimStreamableChunk

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 28 · function

```
FAnimStreamableChunk::FAnimStreamableChunk()
```

AST · строки 28–28

```
28 Инициализирует — : StartTime(0.f), SequenceLength(0.f), CompressedAnimSequence(nullptr)
28 Пустое тело функции.
```

<a id="sym-1283863"></a>

## FAnimStreamableChunk::~FAnimStreamableChunk

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 29 · function

```
FAnimStreamableChunk::~FAnimStreamableChunk()
```

AST · строки 29–36

```
31 Если (CompressedAnimSequence)
33   Операция — delete CompressedAnimSequence
34   Записывает в CompressedAnimSequence значение nullptr
```

<a id="sym-1283864"></a>

## FAnimStreamableChunk::GetMemorySize

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 49 · function

```
SIZE_T FAnimStreamableChunk::GetMemorySize() const
```

AST · строки 49–59

```
51 Объявляет — static const SIZE_T ClassSize = sizeof(FAnimStreamableChunk);
52 Объявляет — SIZE_T CurrentSize = ClassSize;
54 Если (CompressedAnimSequence)
56   Обновляет CurrentSize операцией += с CompressedAnimSequence->GetMemorySize()
58 Возвращает CurrentSize
```

<a id="sym-1283865"></a>

## FAnimStreamableChunk::Serialize

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 62 · prototype

```
void FAnimStreamableChunk::Serialize(FArchive & Ar,UAnimStreamable * Owner,int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315243)

Комментарий исходника

```
Serialization.
```

<a id="sym-1283866"></a>

## FStreamableAnimPlatformData::Serialize

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 70 · prototype

```
void FStreamableAnimPlatformData::Serialize(FArchive & Ar,class UAnimStreamable * Owner)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315244)

<a id="sym-1283867"></a>

## FStreamableAnimPlatformData::Reset

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 72 · function

```
void FStreamableAnimPlatformData::Reset()
```

Передаёт управление Chunks.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Chunks.Reset()
```

<a id="sym-1283868"></a>

## FStreamableAnimPlatformData::GetMemorySize

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 77 · function

```
SIZE_T FStreamableAnimPlatformData::GetMemorySize() const
```

AST · строки 77–85

```
79 Объявляет — SIZE_T ChunkSize = 0;
80 Перебор — for (const FAnimStreamableChunk& Chunk : Chunks)
82   Обновляет ChunkSize операцией += с Chunk.GetMemorySize()
84 Возвращает sizeof(FStreamableAnimPlatformData) + ChunkSize
```

<a id="sym-1283869"></a>

## UAnimStreamable::HasRunningPlatformData

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 153 · function

```
bool UAnimStreamable::HasRunningPlatformData() const
```

AST · строки 153–160

```
155 Ветка препроцессора — #if WITH_EDITOR
156   Возвращает RunningAnimPlatformData != nullptr
157   Ветка препроцессора — #else
158     Возвращает true
```

<a id="sym-1283870"></a>

## UAnimStreamable::GetRunningPlatformData

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 162 · function

```
FStreamableAnimPlatformData & UAnimStreamable::GetRunningPlatformData()
```

Границы Ctags · строки 162–170

```
164 Ветка препроцессора — #if WITH_EDITOR
165   Вызывает check(RunningAnimPlatformData)
166   Возвращает *RunningAnimPlatformData
167   Ветка препроцессора — #else
168     Возвращает RunningAnimPlatformData
```

<a id="sym-1283871"></a>

## UAnimStreamable::GetRunningPlatformData

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 172 · function

```
const FStreamableAnimPlatformData & UAnimStreamable::GetRunningPlatformData() const
```

Границы Ctags · строки 172–180

```
174 Ветка препроцессора — #if WITH_EDITOR
175   Вызывает check(RunningAnimPlatformData)
176   Возвращает *RunningAnimPlatformData
177   Ветка препроцессора — #else
178     Возвращает RunningAnimPlatformData
```

<a id="sym-1283872"></a>

## UAnimStreamable::PreSave

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 211 · prototype

```
void UAnimStreamable::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315246)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1283873"></a>

## UAnimStreamable::Serialize

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 212 · prototype

```
void UAnimStreamable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315247)

<a id="sym-1283874"></a>

## UAnimStreamable::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 213 · prototype

```
void UAnimStreamable::PostLoad()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315251)

<a id="sym-1283875"></a>

## UAnimStreamable::FinishDestroy

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 214 · prototype

```
void UAnimStreamable::FinishDestroy()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315252)

<a id="sym-1283876"></a>

## UAnimStreamable::GetResourceSizeEx

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 215 · prototype

```
void UAnimStreamable::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315253)

<a id="sym-1283877"></a>

## UAnimStreamable::HandleAssetPlayerTickedInternal

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 219 · prototype

```
void UAnimStreamable::HandleAssetPlayerTickedInternal(FAnimAssetTickContext & Context,const float PreviousTime,const float MoveDelta,const FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315248)

Комментарий исходника

```
~ Begin UAnimSequenceBase Interface
```

<a id="sym-1283878"></a>

## UAnimStreamable::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 220 · prototype

```
void UAnimStreamable::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315250)

<a id="sym-1283879"></a>

## UAnimStreamable::GetNumberOfSampledKeys

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 221 · function

```
int32 UAnimStreamable::GetNumberOfSampledKeys() const
```

AST · строки 221–221

```
221 Возвращает NumberOfKeys
```

<a id="sym-1283880"></a>

## UAnimStreamable::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 225 · prototype

```
void UAnimStreamable::InitFrom(const UAnimSequence * InSourceSequence)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315255)

<a id="sym-1283881"></a>

## UAnimStreamable::GetStreamingAnimPlatformData

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 228 · prototype

```
FStreamableAnimPlatformData & UAnimStreamable::GetStreamingAnimPlatformData(const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315266)

<a id="sym-1283882"></a>

## UAnimStreamable::GetChunkSizeSeconds

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 230 · prototype

```
float UAnimStreamable::GetChunkSizeSeconds(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315258)

<a id="sym-1283883"></a>

## UAnimStreamable::RequestCompressedData

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 235 · prototype

```
void UAnimStreamable::RequestCompressedData(const ITargetPlatform * Platform=nullptr)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315257)

<a id="sym-1283884"></a>

## UAnimStreamable::UpdateRawData

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 237 · prototype

```
void UAnimStreamable::UpdateRawData()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315264)

<a id="sym-1283885"></a>

## UAnimStreamable::GetBaseDDCKey

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 239 · prototype

```
FString UAnimStreamable::GetBaseDDCKey(uint32 NumChunks,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315265)

<a id="sym-1283886"></a>

## UAnimStreamable::RequestCompressedDataForChunk

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 241 · prototype

```
void UAnimStreamable::RequestCompressedDataForChunk(const FString & ChunkDDCKey,FAnimStreamableChunk & Chunk,const int32 ChunkIndex,const uint32 FrameStart,const uint32 FrameEnd,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315260)

<a id="sym-1283887"></a>

## UAnimStreamable::GetChunkIndexForTime

Source/Runtime/Engine/Classes/Animation/AnimStreamable.h, строка 245 · prototype

```
int32 UAnimStreamable::GetChunkIndexForTime(const TArray<FAnimStreamableChunk> & Chunks,const float CurrentTime) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315254)

<a id="sym-1283888"></a>

## TAnimTrackPool::TAnimTrackPool

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 17 · prototype

```
TAnimTrackPool::TAnimTrackPool()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283889"></a>

## TAnimTrackPool::TAnimTrackPool

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 18 · prototype

```
TAnimTrackPool::TAnimTrackPool(const TAnimTrackPool &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283890"></a>

## TAnimTrackPool::TAnimTrackPool

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 19 · prototype

```
TAnimTrackPool::TAnimTrackPool(TAnimTrackPool &&)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283891"></a>

## TAnimTrackPool::operator =

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 20 · prototype

```
TAnimTrackPool & TAnimTrackPool::operator =(const TAnimTrackPool &)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1283892"></a>

## TAnimTrackPool::operator =

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 21 · prototype

```
TAnimTrackPool & TAnimTrackPool::operator =(TAnimTrackPool &&)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1283893"></a>

## TAnimTrackPool::operator =

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 24 · function

```
TAnimTrackPool & TAnimTrackPool::operator =(const TAnimTrackPool<SourceTrackDataType> & Other)
```

Границы Ctags · строки 24–43

```
26 Объявляет — const int32 NumTracks = Other.GetNumTracks();
28 Вызывает Datas.SetNum(NumTracks)
29 Вызывает ActiveBits.Init(false, NumTracks)
30 Вызывает DirtyBits.Init(false, NumTracks)
31 Записывает в NumActiveTracks значение Other.GetNumActiveTracks()
33 Цикл — for (int32 Index = 0; Index < NumTracks; ++Index)
35   Если (Other.IsActiveIndex(Index))
37     Записывает в Datas[Index] значение Other.GetData(Index)
38     Записывает в ActiveBits[Index] значение true
42 Возвращает *this
```

<a id="sym-1283894"></a>

## TAnimTrackPool::FPatch::GetNumTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 48 · function

```
int32 TAnimTrackPool::FPatch::GetNumTracks() const
```

AST · строки 48–51

```
50 Возвращает NumTracks
```

<a id="sym-1283895"></a>

## TAnimTrackPool::FPatch::FActivateOp::FActivateOp

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 55 · function

```
TAnimTrackPool::FPatch::FActivateOp::FActivateOp(int32 InIndex,const DataType & InData)
```

AST · строки 55–58

```
56 Инициализирует — : Index(InIndex) , Data(InData)
58 Пустое тело функции.
```

<a id="sym-1283896"></a>

## TAnimTrackPool::FPatch::FDeactivateOp::FDeactivateOp

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 66 · function

```
TAnimTrackPool::FPatch::FDeactivateOp::FDeactivateOp(int32 InIndex)
```

AST · строки 66–68

```
67 Инициализирует — : Index(InIndex)
68 Пустое тело функции.
```

<a id="sym-1283897"></a>

## TAnimTrackPool::Reserve

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 79 · function

```
void TAnimTrackPool::Reserve(int32 Num)
```

AST · строки 79–84

```
81 Вызывает Datas.Reserve(Num)
82 Вызывает ActiveBits.Reserve(Num)
83 Вызывает DirtyBits.Reserve(Num)
```

<a id="sym-1283898"></a>

## TAnimTrackPool::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 88 · function

```
void TAnimTrackPool::InitFrom(const TAnimTrackPool & Source,InitFunctionType InitFunction)
```

AST · строки 88–100

```
90 Вызывает Datas.SetNum(Source.Datas.Num())
91 Записывает в ActiveBits значение Source.ActiveBits
92 Записывает в NumActiveTracks значение Source.NumActiveTracks
93 Записывает в DirtyBits значение Source.ActiveBits
94 Записывает в NumDirtyTracks значение Source.NumActiveTracks
96 Цикл — for (TConstSetBitIterator<> BitIt(ActiveBits); BitIt; ++BitIt)
98   Записывает в Datas[BitIt.GetIndex()] значение InitFunction(BitIt.GetIndex())
```

<a id="sym-1283899"></a>

## TAnimTrackPool::AllocateTrack

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 102 · function

```
int32 TAnimTrackPool::AllocateTrack(const DataType & Data)
```

AST · строки 102–120

```
104 Объявляет — const int32 Index = ActiveBits.FindAndSetFirstZeroBit();
105 Операция — NumActiveTracks++
107 Если (Index != INDEX_NONE)
109   Вызывает SetDirty(Index)
110   Записывает в Datas[Index] значение Data
111   Возвращает Index
114 Вызывает Datas.Emplace(Data)
115 Вызывает ActiveBits.Add(true)
116 Вызывает DirtyBits.Add(true)
117 Операция — NumDirtyTracks++
119 Возвращает Datas.Num() - 1
```

<a id="sym-1283900"></a>

## TAnimTrackPool::AllocateTrackAt

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 122 · function

```
int32 TAnimTrackPool::AllocateTrackAt(int32 Index,const DataType & Data)
```

AST · строки 122–148

```
124 Если (Index < 0)
126   Возвращает INDEX_NONE
129 Если (Index >= Datas.Num())
131   Объявляет — const int32 OldNum = Datas.Num();
132   Объявляет — const int32 NewNum = Index + 1;
133   Вызывает Datas.SetNum(NewNum)
134   Вызывает ActiveBits.Add(false, NewNum - OldNum)
135   Вызывает DirtyBits.Add(false, NewNum - OldNum)
138 Если (ActiveBits[Index])
140   Возвращает INDEX_NONE
143 Записывает в ActiveBits[Index] значение true
144 Операция — NumActiveTracks++
145 Вызывает SetDirty(Index)
146 Записывает в Datas[Index] значение Data
147 Возвращает Index
```

<a id="sym-1283901"></a>

## TAnimTrackPool::UpdateTrack

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 150 · function

```
bool TAnimTrackPool::UpdateTrack(int32 Index,const DataType & Data)
```

AST · строки 150–159

```
152 Если (IsActiveIndex(Index))
154   Вызывает SetDirty(Index)
155   Вызывает Datas[Index].SetData(Data)
156   Возвращает true
158 Возвращает false
```

<a id="sym-1283902"></a>

## TAnimTrackPool::DeallocateTrack

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 161 · function

```
bool TAnimTrackPool::DeallocateTrack(int32 Index)
```

AST · строки 161–172

```
163 Если (IsActiveIndex(Index))
165   Вызывает SetDirty(Index)
166   Записывает в Datas[Index] значение {}
167   Записывает в ActiveBits[Index] значение false
168   Операция — NumActiveTracks--
169   Возвращает true
171 Возвращает false
```

<a id="sym-1283903"></a>

## TAnimTrackPool::FDefaultDeactivate::operator ()

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 176 · function

```
void TAnimTrackPool::FDefaultDeactivate::operator ()(DataType &,int32) const
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1283904"></a>

## TAnimTrackPool::FDefaultAssign::operator ()

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 183 · function

```
void TAnimTrackPool::FDefaultAssign::operator ()(DataType & Out,const DataType & In) const
```

Выполняет присваивание Out из In. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в Out значение In
```

<a id="sym-1283905"></a>

## TAnimTrackPool::FDefaultReset::operator ()

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 191 · function

```
void TAnimTrackPool::FDefaultReset::operator ()(DataType & InOut) const
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-1283906"></a>

## TAnimTrackPool::Finalize

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 197 · function

```
FPatch TAnimTrackPool::Finalize(ResetFunctionType ResetFunction=FDefaultReset ())
```

AST · строки 197–230

```
199 Объявляет — FPatch Patch;
200 Записывает в Patch.NumTracks значение Datas.Num()
201 Записывает в Patch.NumActiveTracks значение NumActiveTracks
206 Если (NumDirtyTracks == 0)
208   Возвращает Patch
211 Вызывает Patch.DeactivateOps.Reserve(NumDirtyTracks)
212 Вызывает Patch.ActivateOps.Reserve(NumDirtyTracks)
214 Цикл — for (TConstSetBitIterator<> BitIt(DirtyBits); BitIt; ++BitIt)
216   Объявляет — const uint32 Index = BitIt.GetIndex();
217   Если (ActiveBits[Index])
219     Вызывает Patch.ActivateOps.Emplace(Index, Datas[Index])
220     Вызывает ResetFunction(Datas[Index])
222   Иначе
224     Вызывает Patch.DeactivateOps.Emplace(Index)
227 Вызывает SetAllClean()
229 Возвращает Patch
```

<a id="sym-1283907"></a>

## TAnimTrackPool::Patch

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 233 · function

```
void TAnimTrackPool::Patch(typename TAnimTrackPool<SourceTrackData>::FPatch && Patch,AssignFunctionType AssignFunction,DeactivateFunctionType DeactivateFunction=FDefaultDeactivate{})
```

AST · строки 233–259

```
238 Операция — using FSourcePatch = typename TAnimTrackPool<SourceTrackData>::FPatch;
240 Вызывает Datas.SetNum(Patch.NumTracks)
241 Вызывает ActiveBits.SetNum(Patch.NumTracks, false)
242 Вызывает DirtyBits.SetNum(Patch.NumTracks, false)
243 Записывает в NumActiveTracks значение Patch.NumActiveTracks
245 Перебор — for (typename FSourcePatch::FDeactivateOp Op : Patch.DeactivateOps)
247   Вызывает DeactivateFunction(Datas[Op.Index], int32(Op.Index))
248   Записывает в ActiveBits[Op.Index] значение false
249   Вызывает SetDirty(Op.Index)
252 Перебор — for (const typename FSourcePatch::FActivateOp& Op : Patch.ActivateOps)
254   Объявляет — auto Bit = ActiveBits[Op.Index];
255   Вызывает AssignFunction(Datas[Op.Index], Op.Data, Bit, int32(Op.Index))
256   Вызывает SetDirty(Op.Index)
257   Записывает в Bit значение true
```

<a id="sym-1283908"></a>

## TAnimTrackPool::Serialize

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 261 · function

```
void TAnimTrackPool::Serialize(FArchive & Ar)
```

AST · строки 261–272

```
263 Операция — Ar << NumActiveTracks
264 Операция — Ar << Datas
265 Операция — Ar << ActiveBits
267 Если (Ar.IsLoading())
269   Вызывает DirtyBits.Init(false, GetNumTracks())
270   Записывает в NumDirtyTracks значение 0
```

<a id="sym-1283909"></a>

## TAnimTrackPool::GetNumTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 274 · function

```
int32 TAnimTrackPool::GetNumTracks() const
```

Возвращает результат Datas.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает Datas.Num()
```

<a id="sym-1283910"></a>

## TAnimTrackPool::GetNumActiveTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 279 · function

```
int32 TAnimTrackPool::GetNumActiveTracks() const
```

AST · строки 279–282

```
281 Возвращает NumActiveTracks
```

<a id="sym-1283911"></a>

## TAnimTrackPool::GetNumDirtyTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 284 · function

```
int32 TAnimTrackPool::GetNumDirtyTracks() const
```

AST · строки 284–287

```
286 Возвращает NumDirtyTracks
```

<a id="sym-1283912"></a>

## TAnimTrackPool::EnumerateDirtyTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 290 · function

```
void TAnimTrackPool::EnumerateDirtyTracks(LambdaType && Lambda)
```

AST · строки 290–296

```
292 Цикл — for (TConstSetBitIterator<> BitIt(DirtyBits); BitIt; ++BitIt)
294   Вызывает Lambda(BitIt.GetIndex())
```

<a id="sym-1283913"></a>

## TAnimTrackPool::EnumerateDirtyTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 299 · function

```
void TAnimTrackPool::EnumerateDirtyTracks(LambdaType && Lambda) const
```

AST · строки 299–305

```
301 Цикл — for (TConstSetBitIterator<> BitIt(DirtyBits); BitIt; ++BitIt)
303   Вызывает Lambda(BitIt.GetIndex())
```

<a id="sym-1283914"></a>

## TAnimTrackPool::EnumerateActiveTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 308 · function

```
void TAnimTrackPool::EnumerateActiveTracks(LambdaType && Lambda)
```

AST · строки 308–314

```
310 Цикл — for (TConstSetBitIterator<> BitIt(ActiveBits); BitIt; ++BitIt)
312   Вызывает Lambda(BitIt.GetIndex())
```

<a id="sym-1283915"></a>

## TAnimTrackPool::EnumerateActiveTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 317 · function

```
void TAnimTrackPool::EnumerateActiveTracks(LambdaType && Lambda) const
```

AST · строки 317–323

```
319 Цикл — for (TConstSetBitIterator<> BitIt(ActiveBits); BitIt; ++BitIt)
321   Вызывает Lambda(BitIt.GetIndex())
```

<a id="sym-1283916"></a>

## TAnimTrackPool::EnumerateActiveDirtyTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 326 · function

```
void TAnimTrackPool::EnumerateActiveDirtyTracks(LambdaType && Lambda)
```

AST · строки 326–332

```
328 Цикл — for (TConstDualSetBitIterator<> BitIt(ActiveBits, DirtyBits); BitIt; ++BitIt)
330   Вызывает Lambda(BitIt.GetIndex())
```

<a id="sym-1283917"></a>

## TAnimTrackPool::EnumerateActiveDirtyTracks

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 335 · function

```
void TAnimTrackPool::EnumerateActiveDirtyTracks(LambdaType && Lambda) const
```

AST · строки 335–341

```
337 Цикл — for (TConstDualSetBitIterator<> BitIt(ActiveBits, DirtyBits); BitIt; ++BitIt)
339   Вызывает Lambda(BitIt.GetIndex())
```

<a id="sym-1283918"></a>

## TAnimTrackPool::IsValidIndex

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 343 · function

```
bool TAnimTrackPool::IsValidIndex(int32 Index) const
```

Возвращает результат Datas.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает Datas.IsValidIndex(Index)
```

<a id="sym-1283919"></a>

## TAnimTrackPool::IsActiveIndex

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 348 · function

```
bool TAnimTrackPool::IsActiveIndex(int32 Index) const
```

AST · строки 348–351

```
350 Возвращает IsValidIndex(Index) && ActiveBits[Index]
```

<a id="sym-1283920"></a>

## TAnimTrackPool::IsActiveIndexChecked

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 353 · function

```
bool TAnimTrackPool::IsActiveIndexChecked(int32 Index) const
```

Возвращает результат индексирования ActiveBits значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ActiveBits.

AST · строки 353–356

```
355 Возвращает ActiveBits[Index]
```

<a id="sym-1283921"></a>

## TAnimTrackPool::IsDirtyIndex

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 358 · function

```
bool TAnimTrackPool::IsDirtyIndex(int32 Index) const
```

AST · строки 358–361

```
360 Возвращает IsValidIndex(Index) && DirtyBits[Index]
```

<a id="sym-1283922"></a>

## TAnimTrackPool::IsDirtyIndexChecked

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 363 · function

```
bool TAnimTrackPool::IsDirtyIndexChecked(int32 Index) const
```

Возвращает результат индексирования DirtyBits значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа DirtyBits.

AST · строки 363–366

```
365 Возвращает DirtyBits[Index]
```

<a id="sym-1283923"></a>

## TAnimTrackPool::GetData

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 368 · function

```
DataType & TAnimTrackPool::GetData(int32 Index)
```

Границы Ctags · строки 368–372

```
370 Вызывает check(IsActiveIndex(Index))
371 Возвращает Datas[Index]
```

<a id="sym-1283924"></a>

## TAnimTrackPool::GetData

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 374 · function

```
const DataType & TAnimTrackPool::GetData(int32 Index) const
```

Границы Ctags · строки 374–378

```
376 Вызывает check(IsActiveIndex(Index))
377 Возвращает Datas[Index]
```

<a id="sym-1283925"></a>

## TAnimTrackPool::SetAllDirty

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 380 · function

```
void TAnimTrackPool::SetAllDirty()
```

AST · строки 380–384

```
382 Записывает в NumDirtyTracks значение DirtyBits.Num()
383 Вызывает DirtyBits.Init(true, NumDirtyTracks)
```

<a id="sym-1283926"></a>

## TAnimTrackPool::SetDirty

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 386 · function

```
void TAnimTrackPool::SetDirty(int32 Index)
```

AST · строки 386–391

```
388 Объявляет — FBitReference Bit = DirtyBits[Index];
389 Обновляет NumDirtyTracks операцией += с Bit ? 0 : 1
390 Записывает в Bit значение true
```

<a id="sym-1283927"></a>

## TAnimTrackPool::SetClean

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 393 · function

```
bool TAnimTrackPool::SetClean(int32 Index)
```

AST · строки 393–400

```
395 Объявляет — FBitReference Bit = DirtyBits[Index];
396 Объявляет — bool bWasDirty = Bit;
397 Обновляет NumDirtyTracks операцией -= с bWasDirty ? 1 : 0
398 Записывает в Bit значение false
399 Возвращает bWasDirty
```

<a id="sym-1283928"></a>

## TAnimTrackPool::SetAllClean

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 402 · function

```
void TAnimTrackPool::SetAllClean()
```

AST · строки 402–409

```
404 Если (NumDirtyTracks > 0)
406   Записывает в NumDirtyTracks значение 0
407   Вызывает DirtyBits.Init(false, DirtyBits.Num())
```

<a id="sym-1283929"></a>

## TAnimTrackPool::Empty

Source/Runtime/Engine/Classes/Animation/AnimTrackPool.h, строка 411 · function

```
void TAnimTrackPool::Empty()
```

AST · строки 411–418

```
413 Вызывает Datas.Empty()
414 Вызывает ActiveBits.Empty()
415 Вызывает DirtyBits.Empty()
416 Записывает в NumDirtyTracks значение 0
417 Записывает в NumActiveTracks значение 0
```

<a id="sym-1283930"></a>

## FMarkerPair::FMarkerPair

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 63 · function

```
FMarkerPair::FMarkerPair()
```

AST · строки 63–63

```
63 Инициализирует — : MarkerIndex(MarkerIndexSpecialValues::Uninitialized)
63 Пустое тело функции.
```

<a id="sym-1283931"></a>

## FMarkerPair::FMarkerPair

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 64 · function

```
FMarkerPair::FMarkerPair(int32 InMarkerIndex,float InTimeToMarker)
```

AST · строки 64–64

```
64 Инициализирует — : MarkerIndex(InMarkerIndex), TimeToMarker(InTimeToMarker)
64 Пустое тело функции.
```

<a id="sym-1283932"></a>

## FMarkerPair::Reset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 66 · function

```
void FMarkerPair::Reset()
```

Выполняет присваивание MarkerIndex из MarkerIndexSpecialValues::Uninitialized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в MarkerIndex значение MarkerIndexSpecialValues::Uninitialized
```

<a id="sym-1283933"></a>

## FMarkerTickRecord::IsValid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 75 · function

```
bool FMarkerTickRecord::IsValid(bool bLooping) const
```

AST · строки 75–79

```
77 Объявляет — int32 Threshold = bLooping ? MarkerIndexSpecialValues::AnimationBoundary : MarkerIndexSpecialValues::Uninitialized;
78 Возвращает PreviousMarker.MarkerIndex > Threshold && NextMarker.MarkerIndex > Threshold
```

<a id="sym-1283934"></a>

## FMarkerTickRecord::Reset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 81 · function

```
void FMarkerTickRecord::Reset()
```

AST · строки 81–81

```
81 Вызывает PreviousMarker.Reset()
81 Вызывает NextMarker.Reset()
```

<a id="sym-1283935"></a>

## FMarkerTickRecord::ToString

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 84 · function

```
FString FMarkerTickRecord::ToString() const
```

AST · строки 84–87

```
86 Возвращает FString::Printf(TEXT("[PreviousMarker Index/Time %i/%.2f, NextMarker Index/Time %i/%.2f]"), PreviousMarker.MarkerIndex, PreviousMarker.TimeToMarker, NextMarker.MarkerIndex, NextMarker.TimeToMarker)
```

<a id="sym-1283936"></a>

## FDeltaTimeRecord::Set

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 103 · function

```
void FDeltaTimeRecord::Set(float InPrevious,float InDelta)
```

AST · строки 103–108

```
105 Записывает в Previous значение InPrevious
106 Записывает в Delta значение InDelta
107 Записывает в bPreviousIsValid значение true
```

<a id="sym-1283937"></a>

## FDeltaTimeRecord::SetPrevious

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 109 · function

```
void FDeltaTimeRecord::SetPrevious(float InPrevious)
```

AST · строки 109–109

```
109 Записывает в Previous значение InPrevious
109 Записывает в bPreviousIsValid значение true
```

<a id="sym-1283938"></a>

## FDeltaTimeRecord::GetPrevious

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 110 · function

```
float FDeltaTimeRecord::GetPrevious() const
```

AST · строки 110–110

```
110 Возвращает Previous
```

<a id="sym-1283939"></a>

## FDeltaTimeRecord::IsPreviousValid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 111 · function

```
bool FDeltaTimeRecord::IsPreviousValid() const
```

AST · строки 111–111

```
111 Возвращает bPreviousIsValid
```

<a id="sym-1283940"></a>

## FDeltaTimeRecord::FDeltaTimeRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 115 · prototype

```
FDeltaTimeRecord::FDeltaTimeRecord()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283941"></a>

## FDeltaTimeRecord::FDeltaTimeRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 116 · function

```
FDeltaTimeRecord::FDeltaTimeRecord(float InDeltaTime)
```

AST · строки 116–116

```
116 Инициализирует — : Delta(InDeltaTime), Previous(0.f)
116 Пустое тело функции.
```

<a id="sym-1283942"></a>

## FBlendSampleData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 126 · prototype

```
FBlendSampleData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283943"></a>

## FBlendSampleData::FBlendSampleData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 162 · function

```
FBlendSampleData::FBlendSampleData()
```

AST · строки 162–172

```
163 Инициализирует — : SampleDataIndex(0) , Animation(nullptr) , TotalWeight(0.f) , WeightRate(0.f) , Time(0.f) , PreviousTime(0.f) , SamplePlayRate(0.0f) , DeltaTimeRecord()
171 Пустое тело функции.
```

<a id="sym-1283944"></a>

## FBlendSampleData::FBlendSampleData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 174 · function

```
FBlendSampleData::FBlendSampleData(int32 Index)
```

AST · строки 174–184

```
175 Инициализирует — : SampleDataIndex(Index) , Animation(nullptr) , TotalWeight(0.f) , WeightRate(0.f) , Time(0.f) , PreviousTime(0.f) , SamplePlayRate(0.0f) , DeltaTimeRecord()
183 Пустое тело функции.
```

<a id="sym-1283945"></a>

## FBlendSampleData::operator ==

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 186 · function

```
bool FBlendSampleData::operator ==(const FBlendSampleData & Other) const
```

AST · строки 186–190

```
189 Возвращает (Other.SampleDataIndex== SampleDataIndex)
```

<a id="sym-1283946"></a>

## FBlendSampleData::AddWeight

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 191 · function

```
void FBlendSampleData::AddWeight(float Weight)
```

AST · строки 191–194

```
193 Обновляет TotalWeight операцией += с Weight
```

<a id="sym-1283947"></a>

## FBlendSampleData::GetClampedWeight

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 196 · function

```
float FBlendSampleData::GetClampedWeight() const
```

AST · строки 196–199

```
198 Возвращает FMath::Clamp<float>(TotalWeight, 0.f, 1.f)
```

<a id="sym-1283948"></a>

## FBlendSampleData::NormalizeDataWeight

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 201 · prototype

```
void FBlendSampleData::NormalizeDataWeight(TArray<FBlendSampleData> & SampleDataList)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316602)

<a id="sym-1283949"></a>

## FBlendSampleData::NormalizeDataWeight

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 202 · prototype

```
void FBlendSampleData::NormalizeDataWeight(const TArrayView<FBlendSampleData * > & SampleDataList)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316603)

<a id="sym-1283950"></a>

## FBlendFilter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 208 · prototype

```
FBlendFilter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283951"></a>

## FBlendFilter::FBlendFilter

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 212 · function

```
FBlendFilter::FBlendFilter()
```

AST · строки 212–214

```
213 Пустое тело функции.
```

<a id="sym-1283952"></a>

## FBlendFilter::GetFilterLastOutput

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 216 · function

```
FVector FBlendFilter::GetFilterLastOutput() const
```

AST · строки 216–222

```
218 Возвращает FVector( FilterPerAxis.Num() > 0 ? FilterPerAxis[0].LastOutput : 0.0f, FilterPerAxis.Num() > 1 ? FilterPerAxis[1].LastOutput : 0.0f, FilterPerAxis.Num() > 2 ? FilterPerAxis[2].LastOutput : 0.0f)
```

<a id="sym-1283953"></a>

## FPoseCurve::FPoseCurve

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 240 · function

```
FPoseCurve::FPoseCurve()
```

AST · строки 240–244

```
241 Инициализирует — : Name(NAME_None) , PoseIndex(INDEX_NONE) , Value(0.f)
244 Пустое тело функции.
```

<a id="sym-1283954"></a>

## FPoseCurve::FPoseCurve

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 246 · function

```
FPoseCurve::FPoseCurve(int32 InPoseIndex,FName InName,float InValue)
```

AST · строки 246–250

```
247 Инициализирует — : Name(InName) , PoseIndex(InPoseIndex) , Value(InValue)
250 Пустое тело функции.
```

<a id="sym-1283955"></a>

## FAnimExtractContext::FAnimExtractContext

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 303 · function

```
FAnimExtractContext::FAnimExtractContext(double InCurrentTime=0.0,bool InbExtractRootMotion=false,FDeltaTimeRecord InDeltaTimeRecord={},bool InbLooping=false)
```

AST · строки 303–316

```
304 Инициализирует — : CurrentTime(InCurrentTime) , bExtractRootMotion(InbExtractRootMotion) , DeltaTimeRecord(InDeltaTimeRecord) , bLooping(InbLooping) , PoseCurves() , BonesRequired() , InterpolationOverride() #if WITH_EDITOR , bIgnoreRootLock(false) , bExtractWithRootMotionProvider(true)
315 Пустое тело функции.
```

<a id="sym-1283956"></a>

## FAnimExtractContext::IsBoneRequired

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 318 · function

```
bool FAnimExtractContext::IsBoneRequired(int32 BoneIndex) const
```

AST · строки 318–326

```
320 Если (BoneIndex >= BonesRequired.Num())
322   Возвращает true
325 Возвращает BonesRequired[BoneIndex]
```

<a id="sym-1283957"></a>

## FMarkerSyncAnimPosition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 334 · prototype

```
FMarkerSyncAnimPosition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283958"></a>

## FMarkerSyncAnimPosition::IsValid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 352 · function

```
bool FMarkerSyncAnimPosition::IsValid() const
```

AST · строки 352–352

```
352 Возвращает (PreviousMarkerName != NAME_None && NextMarkerName != NAME_None)
```

<a id="sym-1283959"></a>

## FMarkerSyncAnimPosition::FMarkerSyncAnimPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 354 · function

```
FMarkerSyncAnimPosition::FMarkerSyncAnimPosition()
```

AST · строки 354–356

```
355 Инициализирует — : PositionBetweenMarkers(0.0f)
356 Пустое тело функции.
```

<a id="sym-1283960"></a>

## FMarkerSyncAnimPosition::FMarkerSyncAnimPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 358 · function

```
FMarkerSyncAnimPosition::FMarkerSyncAnimPosition(const FName & InPrevMarkerName,const FName & InNextMarkerName,const float & InAlpha)
```

AST · строки 358–362

```
359 Инициализирует — : PreviousMarkerName(InPrevMarkerName) , NextMarkerName(InNextMarkerName) , PositionBetweenMarkers(InAlpha)
362 Пустое тело функции.
```

<a id="sym-1283961"></a>

## FMarkerSyncAnimPosition::ToString

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 365 · function

```
FString FMarkerSyncAnimPosition::ToString() const
```

AST · строки 365–368

```
367 Возвращает FString::Printf(TEXT("[PreviousMarker %s, NextMarker %s] : %0.2f "), *PreviousMarkerName.ToString(), *NextMarkerName.ToString(), PositionBetweenMarkers)
```

<a id="sym-1283962"></a>

## FAnimTickRecord::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 384 · prototype

```
FAnimTickRecord::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1283963"></a>

## FAnimTickRecord::GetRootMotionWeight

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 441 · function

```
float FAnimTickRecord::GetRootMotionWeight() const
```

AST · строки 441–441

```
441 Возвращает EffectiveBlendWeight * RootMotionWeightModifier
```

<a id="sym-1283964"></a>

## FAnimTickRecord::AllocateContextDataContainer

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 444 · prototype

```
void FAnimTickRecord::AllocateContextDataContainer()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316567)

<a id="sym-1283965"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 447 · prototype

```
FAnimTickRecord::FAnimTickRecord()
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1283966"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 450 · prototype

```
FAnimTickRecord::FAnimTickRecord(UAnimSequenceBase * InSequence,bool bInLooping,float InPlayRate,bool bInIsEvaluator,float InFinalBlendWeight,float & InCurrentTime,FMarkerTickRecord & InMarkerTickRecord)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316568)

Комментарий исходника

```
Create a tick record for an anim sequence
```

<a id="sym-1283967"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 453 · prototype

```
FAnimTickRecord::FAnimTickRecord(UBlendSpace * InBlendSpace,const FVector & InBlendInput,TArray<FBlendSampleData> & InBlendSampleDataCache,FBlendFilter & InBlendFilter,bool bInLooping,float InPlayRate,bool bShouldTeleportToTime,bool bInIsEvaluator,float InFinalBlendWeight,float & InCurrentTime,FMarkerTickRecord & InMarkerTickRecord)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316569)

Комментарий исходника

```
Create a tick record for a blendspace
```

<a id="sym-1283968"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 458 · prototype

```
FAnimTickRecord::FAnimTickRecord(UAnimMontage * InMontage,float InCurrentPosition,float InWeight,TArray<FPassedMarker> & InMarkersPassedThisTick,FMarkerTickRecord & InMarkerTickRecord)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316570)

Комментарий исходника

```
Create a tick record for a montage
```

<a id="sym-1283969"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 461 · prototype

```
FAnimTickRecord::FAnimTickRecord(UPoseAsset * InPoseAsset,float InFinalBlendWeight)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316571)

Комментарий исходника

```
Create a tick record for a pose asset
```

<a id="sym-1283970"></a>

## FAnimTickRecord::GatherContextData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 464 · prototype

```
void FAnimTickRecord::GatherContextData(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316572)

Комментарий исходника

```
Gather any data from the current update context
```

<a id="sym-1283971"></a>

## FAnimTickRecord::MakeContextData

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 468 · function

```
void FAnimTickRecord::MakeContextData(TArgs &&...Args)
```

AST · строки 468–477

```
470 Операция — static_assert(TPointerIsConvertibleFromTo<Type, const UE::Anim::IAnimNotifyEventContextDataInterface>::Value, "'Type' template parameter to MakeContextData must be derived from IAnimNotifyEventContextDataInterface");
471 Если (!ContextData.IsValid())
473   Вызывает AllocateContextDataContainer()
476 Вызывает ContextData->Add(MakeUnique<Type>(Forward<TArgs>(Args)...))
```

<a id="sym-1283972"></a>

## FAnimTickRecord::operator <

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 480 · function

```
bool FAnimTickRecord::operator <(const FAnimTickRecord & Other) const
```

Результат определяет оператор > для левого операнда LeaderScore и правого операнда Other.LeaderScore.

AST · строки 480–480

```
480 Возвращает LeaderScore > Other.LeaderScore
```

<a id="sym-1283973"></a>

## FMarkerTickContext::FMarkerTickContext

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 489 · function

```
FMarkerTickContext::FMarkerTickContext(const TArray<FName> & ValidMarkerNames)
```

AST · строки 489–491

```
490 Инициализирует — : ValidMarkers(&ValidMarkerNames)
491 Пустое тело функции.
```

<a id="sym-1283974"></a>

## FMarkerTickContext::FMarkerTickContext

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 493 · function

```
FMarkerTickContext::FMarkerTickContext()
```

AST · строки 493–495

```
494 Инициализирует — : ValidMarkers(&DefaultMarkerNames)
495 Пустое тело функции.
```

<a id="sym-1283975"></a>

## FMarkerTickContext::SetMarkerSyncStartPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 497 · function

```
void FMarkerTickContext::SetMarkerSyncStartPosition(const FMarkerSyncAnimPosition & SyncPosition)
```

Выполняет присваивание MarkerSyncStartPostion из SyncPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–500

```
499 Записывает в MarkerSyncStartPostion значение SyncPosition
```

<a id="sym-1283976"></a>

## FMarkerTickContext::SetMarkerSyncEndPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 502 · function

```
void FMarkerTickContext::SetMarkerSyncEndPosition(const FMarkerSyncAnimPosition & SyncPosition)
```

Выполняет присваивание MarkerSyncEndPostion из SyncPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 502–505

```
504 Записывает в MarkerSyncEndPostion значение SyncPosition
```

<a id="sym-1283977"></a>

## FMarkerTickContext::GetMarkerSyncStartPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 507 · function

```
const FMarkerSyncAnimPosition & FMarkerTickContext::GetMarkerSyncStartPosition() const
```

Границы Ctags · строки 507–510

```
509 Возвращает MarkerSyncStartPostion
```

<a id="sym-1283978"></a>

## FMarkerTickContext::GetMarkerSyncEndPosition

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 512 · function

```
const FMarkerSyncAnimPosition & FMarkerTickContext::GetMarkerSyncEndPosition() const
```

Границы Ctags · строки 512–515

```
514 Возвращает MarkerSyncEndPostion
```

<a id="sym-1283979"></a>

## FMarkerTickContext::GetValidMarkerNames

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 517 · function

```
const TArray<FName> & FMarkerTickContext::GetValidMarkerNames() const
```

Границы Ctags · строки 517–520

```
519 Возвращает *ValidMarkers
```

<a id="sym-1283980"></a>

## FMarkerTickContext::IsMarkerSyncStartValid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 522 · function

```
bool FMarkerTickContext::IsMarkerSyncStartValid() const
```

Возвращает результат MarkerSyncStartPostion.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает MarkerSyncStartPostion.IsValid()
```

<a id="sym-1283981"></a>

## FMarkerTickContext::IsMarkerSyncEndValid

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 527 · function

```
bool FMarkerTickContext::IsMarkerSyncEndValid() const
```

Возвращает результат MarkerSyncEndPostion.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–531

```
530 Возвращает MarkerSyncEndPostion.IsValid()
```

<a id="sym-1283982"></a>

## FMarkerTickContext::ToString

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 536 · function

```
FString FMarkerTickContext::ToString() const
```

AST · строки 536–547

```
538 Объявляет — FString MarkerString;
540 Перебор — for (const auto& ValidMarker : *ValidMarkers)
542   Вызывает MarkerString.Append(FString::Printf(TEXT("%s,"), *ValidMarker.ToString()))
545 Возвращает FString::Printf(TEXT(" - Sync Start Position : %s\n - Sync End Position : %s\n - Markers : %s"), *MarkerSyncStartPostion.ToString(), *MarkerSyncEndPostion.ToString(), *MarkerString)
```

<a id="sym-1283983"></a>

## FAnimGroupInstance::FAnimGroupInstance

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 645 · function

```
FAnimGroupInstance::FAnimGroupInstance()
```

AST · строки 645–652

```
646 Инициализирует — : GroupLeaderIndex(INDEX_NONE) , bCanUseMarkerSync(false) , MontageLeaderWeight(0.f) , PreviousAnimLengthRatio(0.f) , AnimLengthRatio(0.f)
651 Пустое тело функции.
```

<a id="sym-1283984"></a>

## FAnimGroupInstance::Reset

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 654 · function

```
void FAnimGroupInstance::Reset()
```

AST · строки 654–663

```
656 Записывает в GroupLeaderIndex значение INDEX_NONE
657 Вызывает ActivePlayers.Reset()
658 Записывает в bCanUseMarkerSync значение false
659 Записывает в MontageLeaderWeight значение 0.f
660 Записывает в MarkerTickContext значение FMarkerTickContext()
661 Записывает в PreviousAnimLengthRatio значение 0.f
662 Записывает в AnimLengthRatio значение 0.f
```

<a id="sym-1283985"></a>

## FAnimGroupInstance::TestTickRecordForLeadership

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 667 · prototype

```
void FAnimGroupInstance::TestTickRecordForLeadership(EAnimGroupRole::Type MembershipType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316564)

Комментарий исходника

```
Checks the last tick record in the ActivePlayers array to see if it's a better leader than the current candidate.
This should be called once for each record added to ActivePlayers, after the record is setup.
```

<a id="sym-1283986"></a>

## FAnimGroupInstance::Finalize

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 670 · prototype

```
void FAnimGroupInstance::Finalize(const FAnimGroupInstance * PreviousGroup)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316565)

Комментарий исходника

```
Called after leader has been ticked and decided
```

<a id="sym-1283987"></a>

## FAnimGroupInstance::Prepare

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 673 · prototype

```
void FAnimGroupInstance::Prepare(const FAnimGroupInstance * PreviousGroup)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316566)

Комментарий исходника

```
Called after all tick records have been added but before assets are actually ticked
```

<a id="sym-1283988"></a>

## FRootMotionMovementParams::FRootMotionMovementParams

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 698 · function

```
FRootMotionMovementParams::FRootMotionMovementParams()
```

AST · строки 698–702

```
699 Инициализирует — : bHasRootMotion(false) , BlendWeight(0.f)
701 Пустое тело функции.
```

<a id="sym-1283989"></a>

## FRootMotionMovementParams::FRootMotionMovementParams

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 706 · function

```
FRootMotionMovementParams::FRootMotionMovementParams(const FRootMotionMovementParams & Other)
```

AST · строки 706–711

```
707 Инициализирует — : bHasRootMotion(Other.bHasRootMotion) , BlendWeight(Other.BlendWeight)
710 Записывает в RootMotionTransform значение Other.RootMotionTransform
```

<a id="sym-1283990"></a>

## FRootMotionMovementParams::FRootMotionMovementParams

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 713 · function

```
FRootMotionMovementParams::FRootMotionMovementParams(const FRootMotionMovementParams && Other)
```

AST · строки 713–718

```
714 Инициализирует — : bHasRootMotion(Other.bHasRootMotion) , BlendWeight(Other.BlendWeight)
717 Записывает в RootMotionTransform значение Other.RootMotionTransform
```

<a id="sym-1283991"></a>

## FRootMotionMovementParams::operator =

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 720 · function

```
FRootMotionMovementParams & FRootMotionMovementParams::operator =(const FRootMotionMovementParams & Other)
```

Границы Ctags · строки 720–726

```
722 Записывает в bHasRootMotion значение Other.bHasRootMotion
723 Записывает в BlendWeight значение Other.BlendWeight
724 Записывает в RootMotionTransform значение Other.RootMotionTransform
725 Возвращает *this
```

<a id="sym-1283992"></a>

## FRootMotionMovementParams::Set

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 728 · function

```
void FRootMotionMovementParams::Set(const FTransform & InTransform)
```

AST · строки 728–734

```
730 Записывает в bHasRootMotion значение true
731 Записывает в RootMotionTransform значение InTransform
732 Вызывает RootMotionTransform.SetScale3D(RootMotionScale)
733 Записывает в BlendWeight значение 1.f
```

<a id="sym-1283993"></a>

## FRootMotionMovementParams::Accumulate

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 736 · function

```
void FRootMotionMovementParams::Accumulate(const FTransform & InTransform)
```

AST · строки 736–747

```
738 Если (!bHasRootMotion)
740   Вызывает Set(InTransform)
742 Иначе
744   Записывает в RootMotionTransform значение InTransform * RootMotionTransform
745   Вызывает RootMotionTransform.SetScale3D(RootMotionScale)
```

<a id="sym-1283994"></a>

## FRootMotionMovementParams::Accumulate

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 749 · function

```
void FRootMotionMovementParams::Accumulate(const FRootMotionMovementParams & MovementParams)
```

AST · строки 749–755

```
751 Если (MovementParams.bHasRootMotion)
753   Вызывает Accumulate(MovementParams.RootMotionTransform)
```

<a id="sym-1283995"></a>

## FRootMotionMovementParams::AccumulateWithBlend

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 757 · function

```
void FRootMotionMovementParams::AccumulateWithBlend(const FTransform & InTransform,float InBlendWeight)
```

AST · строки 757–771

```
759 Объявляет — const ScalarRegister VBlendWeight(InBlendWeight);
760 Если (bHasRootMotion)
762   Вызывает RootMotionTransform.AccumulateWithShortestRotation(InTransform, VBlendWeight)
763   Вызывает RootMotionTransform.SetScale3D(RootMotionScale)
764   Обновляет BlendWeight операцией += с InBlendWeight
766 Иначе
768   Вызывает Set(InTransform * VBlendWeight)
769   Записывает в BlendWeight значение InBlendWeight
```

<a id="sym-1283996"></a>

## FRootMotionMovementParams::AccumulateWithBlend

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 773 · function

```
void FRootMotionMovementParams::AccumulateWithBlend(const FRootMotionMovementParams & MovementParams,float InBlendWeight)
```

AST · строки 773–779

```
775 Если (MovementParams.bHasRootMotion)
777   Вызывает AccumulateWithBlend(MovementParams.RootMotionTransform, InBlendWeight)
```

<a id="sym-1283997"></a>

## FRootMotionMovementParams::Clear

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 781 · function

```
void FRootMotionMovementParams::Clear()
```

AST · строки 781–785

```
783 Записывает в bHasRootMotion значение false
784 Записывает в BlendWeight значение 0.f
```

<a id="sym-1283998"></a>

## FRootMotionMovementParams::MakeUpToFullWeight

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 787 · function

```
void FRootMotionMovementParams::MakeUpToFullWeight()
```

AST · строки 787–795

```
789 Объявляет — float WeightLeft = FMath::Max(1.f - BlendWeight, 0.f);
790 Если (WeightLeft > UE_KINDA_SMALL_NUMBER)
792   Вызывает AccumulateWithBlend(FTransform(), WeightLeft)
794 Вызывает RootMotionTransform.NormalizeRotation()
```

<a id="sym-1283999"></a>

## FRootMotionMovementParams::ConsumeRootMotion

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 797 · function

```
FRootMotionMovementParams FRootMotionMovementParams::ConsumeRootMotion(float Alpha)
```

AST · строки 797–810

```
799 Объявляет — FTransform PartialRootMotion(FQuat::Slerp(FQuat::Identity, RootMotionTransform.GetRotation(), Alpha), RootMotionTransform.GetTranslation()*Alpha, RootMotionScale);
802 Записывает в RootMotionTransform значение RootMotionTransform.GetRelativeTransform(PartialRootMotion)
804 Объявляет — FRootMotionMovementParams ReturnParams;
805 Вызывает ReturnParams.Set(PartialRootMotion)
807 Вызывает check(PartialRootMotion.IsRotationNormalized())
808 Вызывает check(RootMotionTransform.IsRotationNormalized())
809 Возвращает ReturnParams
```

<a id="sym-1284000"></a>

## FRootMotionMovementParams::GetRootMotionTransform

Source/Runtime/Engine/Classes/Animation/AnimationAsset.h, строка 812 · function

```
const FTransform & FRootMotionMovementParams::GetRootMotionTransform() const
```

Границы Ctags · строки 812–812

```
812 Возвращает RootMotionTransform
```

