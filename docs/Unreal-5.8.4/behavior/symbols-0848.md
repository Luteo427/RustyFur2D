# Записи 847001–848000

[По модулям](README.md) · [Предыдущий том](symbols-0847.md) · [Следующий том](symbols-0849.md)

<a id="sym-847001"></a>

## UE::MovieScene::ResolveChannelsToData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 30 · prototype

```
void UE::MovieScene::ResolveChannelsToData(const FMultiChannelShapeRectCorner & In,FAvaShapeRectangleCornerSettings & Out)
```

[Разбор связанной реализации](symbols-0847.md#sym-846993)

<a id="sym-847002"></a>

## UE::MovieScene::FBlendableShapeRectCorner::FBlendableShapeRectCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 35 · function

```
UE::MovieScene::FBlendableShapeRectCorner::FBlendableShapeRectCorner()
```

AST · строки 35–39

```
38 Вызывает FMemory::Memzero(&AbsoluteWeights, sizeof(AbsoluteWeights))
```

<a id="sym-847003"></a>

## UE::MovieScene::FBlendableShapeRectCorner::Resolve

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 48 · function

```
FAvaShapeRectangleCornerSettings UE::MovieScene::FBlendableShapeRectCorner::Resolve(TMovieSceneInitialValueStore<FAvaShapeRectangleCornerSettings> & InitialValueStore)
```

AST · строки 48–110

```
50 Объявляет — TOptional<FMultiChannelShapeRectCorner> CurrentValue;
51 Объявляет — FMultiChannelShapeRectCorner Result;
54 Цикл — for (uint8 Channel = 0; Channel < 1; ++Channel)
57   Объявляет — const bool bUseInitialValue = (Absolute.BevelSize.IsSet(Channel) && AbsoluteWeights[Channel] == 0.f) || (!Absolute.BevelSize.IsSet(Channel) && Additive.BevelSize.IsSet(Channel));
60   Если (bUseInitialValue)
62     Если (!InitialValue.IsSet())
64       Вызывает InitialValue.Emplace()
65       Вызывает UE::MovieScene::MultiChannelFromData(InitialValueStore.GetInitialValue(), InitialValue.GetValue())
68     Вызывает Result.BevelSize.Set(Channel, InitialValue.GetValue()[Channel])
69     Записывает в Result.BevelSubdivisions значение InitialValue.GetValue().BevelSubdivisions
70     Записывает в Result.Type значение InitialValue.GetValue().Type
72   Иначе
72     Если (Absolute.BevelSize.IsSet(Channel))
75       Вызывает Result.BevelSize.Set(Channel, Absolute[Channel] / AbsoluteWeights[Channel])
76       Записывает в Result.BevelSubdivisions значение Absolute.BevelSubdivisions
77       Записывает в Result.Type значение Absolute.Type
81   Если (Additive.BevelSize.IsSet(Channel))
83     Вызывает Result.BevelSize.Increment(Channel, Additive[Channel])
84     Записывает в Result.BevelSubdivisions значение Additive.BevelSubdivisions
85     Записывает в Result.Type значение Additive.Type
89   Если (!Result.BevelSize.IsSet(Channel))
91     Если (!CurrentValue.IsSet())
93       Вызывает CurrentValue.Emplace()
94       Вызывает UE::MovieScene::MultiChannelFromData(InitialValueStore.RetrieveCurrentValue(), CurrentValue.GetValue())
97     Вызывает Result.BevelSize.Set(Channel, CurrentValue.GetValue()[Channel])
98     Записывает в Result.BevelSubdivisions значение CurrentValue.GetValue().BevelSubdivisions
99     Записывает в Result.Type значение CurrentValue.GetValue().Type
103 Вызывает ensureMsgf(Result.BevelSize.IsFull() , TEXT("Attempting to apply a compound data type with some channels uninitialized."))
107 Объявляет — FAvaShapeRectangleCornerSettings FinalResult;
108 Вызывает UE::MovieScene::ResolveChannelsToData(Result, FinalResult)
109 Возвращает FinalResult
```

<a id="sym-847004"></a>

## UE::MovieScene::BlendValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 113 · prototype

```
void UE::MovieScene::BlendValue(FBlendableShapeRectCorner & OutBlend,const FMultiChannelShapeRectCorner & InValue,float Weight,EMovieSceneBlendType BlendType,TMovieSceneInitialValueStore<FAvaShapeRectangleCornerSettings> & InitialValueStore)
```

[Разбор связанной реализации](symbols-0847.md#sym-846994)

<a id="sym-847005"></a>

## GetBlendingDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 120 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

[Разбор связанной реализации](symbols-0847.md#sym-846995)

<a id="sym-847006"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::FMovieSceneAvaShapeRectCornerSectionTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 134 · function

```
FMovieSceneAvaShapeRectCornerSectionTemplate::FMovieSceneAvaShapeRectCornerSectionTemplate()
```

AST · строки 134–137

```
135 Инициализирует — : BlendType(EMovieSceneBlendType::Absolute)
136 Пустое тело функции.
```

<a id="sym-847007"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::FMovieSceneAvaShapeRectCornerSectionTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 139 · prototype

```
FMovieSceneAvaShapeRectCornerSectionTemplate::FMovieSceneAvaShapeRectCornerSectionTemplate(const class UMovieSceneAvaShapeRectCornerSection & Section,const UMovieScenePropertyTrack & Track)
```

[Разбор связанной реализации](symbols-0847.md#sym-846996)

<a id="sym-847008"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::GetScriptStructImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 144 · function

```
UScriptStruct & FMovieSceneAvaShapeRectCornerSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 144–144

```
144 Возвращает *StaticStruct()
```

<a id="sym-847009"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::SetupOverrides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 145 · function

```
void FMovieSceneAvaShapeRectCornerSectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresSetupFlag. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает EnableOverrides(RequiresSetupFlag)
```

<a id="sym-847010"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::Evaluate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 146 · prototype

```
void FMovieSceneAvaShapeRectCornerSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846997)

<a id="sym-847011"></a>

## UMovieSceneAvaShapeRectCornerTrack::UMovieSceneAvaShapeRectCornerTrack

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.cpp, строка 8 · function

```
UMovieSceneAvaShapeRectCornerTrack::UMovieSceneAvaShapeRectCornerTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12   Записывает в TrackTint значение FColor(174, 201, 255, 65)
14 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-847012"></a>

## UMovieSceneAvaShapeRectCornerTrack::SupportsType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.cpp, строка 17 · function

```
bool UMovieSceneAvaShapeRectCornerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 17–20

```
19 Возвращает SectionClass == UMovieSceneAvaShapeRectCornerSection::StaticClass()
```

<a id="sym-847013"></a>

## UMovieSceneAvaShapeRectCornerTrack::CreateNewSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.cpp, строка 22 · function

```
UMovieSceneSection * UMovieSceneAvaShapeRectCornerTrack::CreateNewSection()
```

AST · строки 22–25

```
24 Возвращает NewObject<UMovieSceneAvaShapeRectCornerSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-847014"></a>

## UMovieSceneAvaShapeRectCornerTrack::CreateTemplateForSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.cpp, строка 27 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneAvaShapeRectCornerTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 27–32

```
30 Возвращает FMovieSceneAvaShapeRectCornerSectionTemplate(*CastChecked<const UMovieSceneAvaShapeRectCornerSection>(&InSection) , *this)
```

<a id="sym-847015"></a>

## AAvaShapeActor::AAvaShapeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 22 · prototype

```
AAvaShapeActor::AAvaShapeActor()
```

[Разбор связанной реализации](symbols-0847.md#sym-846448)

<a id="sym-847016"></a>

## AAvaShapeActor::HasFinishedCreation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 24 · function

```
bool AAvaShapeActor::HasFinishedCreation() const
```

AST · строки 24–24

```
24 Возвращает bFinishedCreation
```

<a id="sym-847017"></a>

## AAvaShapeActor::FinishCreation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 25 · function

```
void AAvaShapeActor::FinishCreation()
```

Выполняет присваивание bFinishedCreation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bFinishedCreation значение true
```

<a id="sym-847018"></a>

## AAvaShapeActor::GetDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 27 · function

```
UAvaShapeDynamicMeshBase * AAvaShapeActor::GetDynamicMesh() const
```

AST · строки 27–27

```
27 Возвращает DynamicMesh
```

<a id="sym-847019"></a>

## AAvaShapeActor::SetDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 28 · prototype

```
void AAvaShapeActor::SetDynamicMesh(UAvaShapeDynamicMeshBase * NewDynamicMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846449)

<a id="sym-847020"></a>

## AAvaShapeActor::GetShapeMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 30 · function

```
UDynamicMeshComponent * AAvaShapeActor::GetShapeMeshComponent() const
```

AST · строки 30–30

```
30 Возвращает ShapeMeshComponent
```

<a id="sym-847021"></a>

## AAvaShapeActor::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 33 · prototype

```
FString AAvaShapeActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846450)

<a id="sym-847022"></a>

## AAvaShapeActor::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 34 · prototype

```
void AAvaShapeActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0847.md#sym-846451)

<a id="sym-847023"></a>

## AAvaShapeActor::GetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 37 · prototype

```
FAvaColorChangeData AAvaShapeActor::GetColorData() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846452)

<a id="sym-847024"></a>

## AAvaShapeActor::SetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 38 · prototype

```
void AAvaShapeActor::SetColorData(const FAvaColorChangeData & NewColorData)
```

[Разбор связанной реализации](symbols-0847.md#sym-846453)

<a id="sym-847025"></a>

## AAvaShapeActor::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 41 · prototype

```
void AAvaShapeActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0847.md#sym-846454)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-847026"></a>

## AAvaShapeActor::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 45 · prototype

```
TArray<FAvaSnapPoint> AAvaShapeActor::GetLocalSnapPoints() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846455)

Комментарий исходника

```
~ Begin IAvaSnapPointGenerator
```

<a id="sym-847027"></a>

## AAvaShapeActor::GetModeDetailsObject_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 49 · prototype

```
UObject * AAvaShapeActor::GetModeDetailsObject_Implementation() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846456)

Комментарий исходника

```
~ Begin IAvaInteractiveToolsModeDetailsObjectProvider
```

<a id="sym-847028"></a>

## AAvaShapeActor::RefreshParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeActor.h, строка 54 · prototype

```
void AAvaShapeActor::RefreshParametricMaterial()
```

[Разбор связанной реализации](symbols-0847.md#sym-846457)

Комментарий исходника

```
Used to trigger a refresh of the parametric material if needed through RC or blueprint
```

<a id="sym-847029"></a>

## UE::Ava::FShapeMaterialWriteSlot::FShapeMaterialWriteSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 51 · prototype

```
UE_API UE::Ava::FShapeMaterialWriteSlot::FShapeMaterialWriteSlot(TNotNull<UAvaShapeDynamicMeshBase * > InShape,int32 InMeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846477)

<a id="sym-847030"></a>

## UE::Ava::FShapeMaterialWriteSlot::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 55 · prototype

```
UE_API void UE::Ava::FShapeMaterialWriteSlot::OnMaterialChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846478)

Комментарий исходника

```
~ Begin FMaterialBridgeSlot
```

<a id="sym-847031"></a>

## UE::Ava::FShapeMaterialWriteSlot::OnFeatureRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 56 · prototype

```
UE_API bool UE::Ava::FShapeMaterialWriteSlot::OnFeatureRequest(TConstStructView<FAvaMaterialBridgeFeature> InFeature)
```

[Разбор связанной реализации](symbols-0847.md#sym-846479)

<a id="sym-847032"></a>

## UE::Ava::FShapeMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 74 · prototype

```
UE_API const UStruct * UE::Ava::FShapeMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846480)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-847033"></a>

## UE::Ava::FShapeMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 75 · prototype

```
UE_API EControlFlow UE::Ava::FShapeMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846481)

<a id="sym-847034"></a>

## UE::Ava::FShapeMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 76 · prototype

```
UE_API EControlFlow UE::Ava::FShapeMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846482)

<a id="sym-847035"></a>

## UE::Ava::FShapeMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 77 · prototype

```
UE_API TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FShapeMaterialBridge::OnGetContainerStateType() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846483)

<a id="sym-847036"></a>

## UE::Ava::FShapeMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 78 · prototype

```
UE_API void UE::Ava::FShapeMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846484)

<a id="sym-847037"></a>

## UE::Ava::FShapeMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMaterialBridge.h, строка 79 · prototype

```
UE_API void UE::Ava::FShapeMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846485)

<a id="sym-847038"></a>

## FAvaShapeMesh::FAvaShapeMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 22 · function

```
FAvaShapeMesh::FAvaShapeMesh()
```

AST · строки 22–24

```
23 Инициализирует — : FAvaShapeMesh(INDEX_NONE)
24 Пустое тело функции.
```

<a id="sym-847039"></a>

## FAvaShapeMesh::FAvaShapeMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 26 · function

```
FAvaShapeMesh::FAvaShapeMesh(int32 InMeshIndex)
```

AST · строки 26–29

```
27 Инициализирует — : MeshIndex(InMeshIndex) , bUpdateRequired(false)
29 Пустое тело функции.
```

<a id="sym-847040"></a>

## FAvaShapeMesh::Clear

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 32 · prototype

```
void FAvaShapeMesh::Clear()
```

[Разбор связанной реализации](symbols-0847.md#sym-846486)

Комментарий исходника

```
clear the cached data only
```

<a id="sym-847041"></a>

## FAvaShapeMesh::ClearIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 35 · prototype

```
void FAvaShapeMesh::ClearIds()
```

[Разбор связанной реализации](symbols-0847.md#sym-846487)

Комментарий исходника

```
clear the mesh ids only
```

<a id="sym-847042"></a>

## FAvaShapeMesh::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 37 · prototype

```
void FAvaShapeMesh::AddTriangle(int32 A,int32 B,int32 C)
```

[Разбор связанной реализации](symbols-0847.md#sym-846488)

<a id="sym-847043"></a>

## FAvaShapeMesh::EnqueueTriangleIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 39 · prototype

```
void FAvaShapeMesh::EnqueueTriangleIndex(int32 A)
```

[Разбор связанной реализации](symbols-0847.md#sym-846489)

<a id="sym-847044"></a>

## FAvaShapeMesh::GetMeshIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 41 · function

```
int32 FAvaShapeMesh::GetMeshIndex() const
```

AST · строки 41–44

```
43 Возвращает MeshIndex
```

<a id="sym-847045"></a>

## FAvaShapeMeshData::FAvaShapeMeshData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 92 · function

```
FAvaShapeMeshData::FAvaShapeMeshData(int32 InMeshIndex,FName InMeshName,bool InbMeshVisible)
```

AST · строки 92–104

```
93 Инициализирует — : bMeshVisible(InbMeshVisible) , bUsesPrimaryMaterialParams(InMeshIndex != 0) , MaterialType(EMaterialType::Parametric) , Material(nullptr) , ParametricMaterial(FAvaShapeParametricMaterial()) , bOverridePrimaryUVParams(InMeshIndex == 0) , MaterialUVParams(FAvaShapeMaterialUVParameters()) , MeshIndex(InMeshIndex) , MeshName(InMeshName) , Mesh(FAvaShapeMesh(InMeshIndex)) , bMeshDirty(true)
104 Пустое тело функции.
```

<a id="sym-847046"></a>

## FAvaShapeMeshData::FAvaShapeMeshData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 106 · function

```
FAvaShapeMeshData::FAvaShapeMeshData()
```

AST · строки 106–108

```
107 Инициализирует — : FAvaShapeMeshData(0, TEXT("PRIMARY"), true)
108 Пустое тело функции.
```

<a id="sym-847047"></a>

## FAvaShapeMeshData::GetMeshIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 110 · function

```
int32 FAvaShapeMeshData::GetMeshIndex() const
```

Возвращает результат Mesh.GetMeshIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Mesh.GetMeshIndex()
```

<a id="sym-847048"></a>

## FAvaShapeMeshData::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 115 · function

```
FName FAvaShapeMeshData::GetMeshName() const
```

AST · строки 115–118

```
117 Возвращает MeshName
```

<a id="sym-847049"></a>

## FAvaShapeMeshData::GetMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 120 · function

```
EMaterialType FAvaShapeMeshData::GetMaterialType() const
```

AST · строки 120–123

```
122 Возвращает MaterialType
```

<a id="sym-847050"></a>

## FAvaShapeMeshData::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 125 · function

```
UMaterialInterface * FAvaShapeMeshData::GetMaterial() const
```

AST · строки 125–128

```
127 Возвращает Material
```

<a id="sym-847051"></a>

## FAvaShapeMeshData::GetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMesh.h, строка 130 · function

```
const FAvaShapeParametricMaterial & FAvaShapeMeshData::GetParametricMaterial() const
```

Границы Ctags · строки 130–133

```
132 Возвращает ParametricMaterial
```

<a id="sym-847052"></a>

## UE::Ava::FShapeMeshComponentMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMeshComponentMaterialBridge.h, строка 20 · prototype

```
UE_API const UStruct * UE::Ava::FShapeMeshComponentMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846490)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-847053"></a>

## UE::Ava::FShapeMeshComponentMaterialBridge::OnIsMaterialContainerSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeMeshComponentMaterialBridge.h, строка 21 · prototype

```
UE_API bool UE::Ava::FShapeMeshComponentMaterialBridge::OnIsMaterialContainerSupported(FConstDataView InMaterialContainer) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846491)

<a id="sym-847054"></a>

## FAvaShapeParametricMaterial::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 49 · prototype

```
FAvaShapeParametricMaterial::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialChanged,const FAvaShapeParametricMaterial &)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialChanged,const FAvaShapeParametricMaterial &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-847055"></a>

## FAvaShapeParametricMaterial::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 60 · prototype

```
FOnMaterialChanged::RegistrationType & FAvaShapeParametricMaterial::OnMaterialChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846511)

Комментарий исходника

```
Called when active material changed
```

<a id="sym-847056"></a>

## FAvaShapeParametricMaterial::OnMaterialParameterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 63 · prototype

```
FOnMaterialParameterChanged::RegistrationType & FAvaShapeParametricMaterial::OnMaterialParameterChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846510)

Комментарий исходника

```
Called when active material parameters changed
```

<a id="sym-847057"></a>

## FAvaShapeParametricMaterial::FAvaShapeParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 65 · prototype

```
FAvaShapeParametricMaterial::FAvaShapeParametricMaterial()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-847058"></a>

## FAvaShapeParametricMaterial::FAvaShapeParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 66 · prototype

```
FAvaShapeParametricMaterial::FAvaShapeParametricMaterial(const FAvaShapeParametricMaterial & Other)
```

[Разбор связанной реализации](symbols-0847.md#sym-846492)

<a id="sym-847059"></a>

## FAvaShapeParametricMaterial::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 67 · prototype

```
FAvaShapeParametricMaterial & FAvaShapeParametricMaterial::operator =(const FAvaShapeParametricMaterial & Other)
```

[Разбор связанной реализации](symbols-0847.md#sym-846493)

<a id="sym-847060"></a>

## FAvaShapeParametricMaterial::CopyFromMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 69 · prototype

```
bool FAvaShapeParametricMaterial::CopyFromMaterialParameters(UMaterialInstance * InMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846503)

<a id="sym-847061"></a>

## FAvaShapeParametricMaterial::IsParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 72 · prototype

```
bool FAvaShapeParametricMaterial::IsParametricMaterial(UMaterialInterface * InMaterial,const bool bCheckIfDefault=false) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846504)

Комментарий исходника

```
Check if input material is a parametric material
```

<a id="sym-847062"></a>

## FAvaShapeParametricMaterial::GetDefaultMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 75 · prototype

```
UMaterialInterface * FAvaShapeParametricMaterial::GetDefaultMaterial() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846494)

Комментарий исходника

```
Get default parent material currently active
```

<a id="sym-847063"></a>

## FAvaShapeParametricMaterial::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 78 · prototype

```
UMaterialInstanceDynamic * FAvaShapeParametricMaterial::GetMaterial() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846508)

Комментарий исходника

```
Get active up to date material instance
```

<a id="sym-847064"></a>

## FAvaShapeParametricMaterial::GetOrCreateMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 81 · prototype

```
UMaterialInstanceDynamic * FAvaShapeParametricMaterial::GetOrCreateMaterial(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0847.md#sym-846509)

Комментарий исходника

```
Get active up to date material instance or creates it
```

<a id="sym-847065"></a>

## FAvaShapeParametricMaterial::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 84 · prototype

```
void FAvaShapeParametricMaterial::SetMaterial(UMaterialInstanceDynamic * InMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846512)

Комментарий исходника

```
Set instanced material currently active
```

<a id="sym-847066"></a>

## FAvaShapeParametricMaterial::SetTranslucency

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 86 · prototype

```
void FAvaShapeParametricMaterial::SetTranslucency(EAvaShapeParametricMaterialTranslucency InTranslucency)
```

[Разбор связанной реализации](symbols-0847.md#sym-846513)

<a id="sym-847067"></a>

## FAvaShapeParametricMaterial::GetTranslucency

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 88 · function

```
EAvaShapeParametricMaterialTranslucency FAvaShapeParametricMaterial::GetTranslucency() const
```

AST · строки 88–91

```
90 Возвращает Translucency
```

<a id="sym-847068"></a>

## FAvaShapeParametricMaterial::ShouldUseTranslucentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 93 · prototype

```
bool FAvaShapeParametricMaterial::ShouldUseTranslucentMaterial() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846499)

<a id="sym-847069"></a>

## FAvaShapeParametricMaterial::GetStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 95 · function

```
EAvaShapeParametricMaterialStyle FAvaShapeParametricMaterial::GetStyle() const
```

AST · строки 95–98

```
97 Возвращает Style
```

<a id="sym-847070"></a>

## FAvaShapeParametricMaterial::SetStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 100 · prototype

```
void FAvaShapeParametricMaterial::SetStyle(EAvaShapeParametricMaterialStyle InStyle)
```

[Разбор связанной реализации](symbols-0847.md#sym-846514)

<a id="sym-847071"></a>

## FAvaShapeParametricMaterial::GetPrimaryColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 102 · function

```
const FLinearColor & FAvaShapeParametricMaterial::GetPrimaryColor() const
```

Границы Ctags · строки 102–105

```
104 Возвращает ColorA
```

<a id="sym-847072"></a>

## FAvaShapeParametricMaterial::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 107 · prototype

```
void FAvaShapeParametricMaterial::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0847.md#sym-846515)

<a id="sym-847073"></a>

## FAvaShapeParametricMaterial::GetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 109 · function

```
UTexture * FAvaShapeParametricMaterial::GetTexture() const
```

AST · строки 109–112

```
111 Возвращает Texture
```

<a id="sym-847074"></a>

## FAvaShapeParametricMaterial::SetPrimaryColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 114 · prototype

```
void FAvaShapeParametricMaterial::SetPrimaryColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0847.md#sym-846516)

<a id="sym-847075"></a>

## FAvaShapeParametricMaterial::GetSecondaryColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 116 · function

```
const FLinearColor & FAvaShapeParametricMaterial::GetSecondaryColor() const
```

Границы Ctags · строки 116–119

```
118 Возвращает ColorB
```

<a id="sym-847076"></a>

## FAvaShapeParametricMaterial::SetSecondaryColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 121 · prototype

```
void FAvaShapeParametricMaterial::SetSecondaryColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0847.md#sym-846517)

<a id="sym-847077"></a>

## FAvaShapeParametricMaterial::GetGradientOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 123 · function

```
float FAvaShapeParametricMaterial::GetGradientOffset() const
```

AST · строки 123–126

```
125 Возвращает GradientOffset
```

<a id="sym-847078"></a>

## FAvaShapeParametricMaterial::SetGradientOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 128 · prototype

```
void FAvaShapeParametricMaterial::SetGradientOffset(float InOffset)
```

[Разбор связанной реализации](symbols-0847.md#sym-846518)

<a id="sym-847079"></a>

## FAvaShapeParametricMaterial::GetGradientRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 130 · function

```
float FAvaShapeParametricMaterial::GetGradientRotation() const
```

AST · строки 130–133

```
132 Возвращает GradientRotation
```

<a id="sym-847080"></a>

## FAvaShapeParametricMaterial::SetGradientRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 135 · prototype

```
void FAvaShapeParametricMaterial::SetGradientRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0847.md#sym-846519)

<a id="sym-847081"></a>

## FAvaShapeParametricMaterial::GetUseUnlitMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 137 · function

```
bool FAvaShapeParametricMaterial::GetUseUnlitMaterial() const
```

AST · строки 137–140

```
139 Возвращает bUseUnlitMaterial
```

<a id="sym-847082"></a>

## FAvaShapeParametricMaterial::SetUseUnlitMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 142 · prototype

```
void FAvaShapeParametricMaterial::SetUseUnlitMaterial(bool bInUse)
```

[Разбор связанной реализации](symbols-0847.md#sym-846520)

<a id="sym-847083"></a>

## FAvaShapeParametricMaterial::GetUseTwoSidedMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 144 · function

```
bool FAvaShapeParametricMaterial::GetUseTwoSidedMaterial() const
```

AST · строки 144–147

```
146 Возвращает bUseTwoSidedMaterial
```

<a id="sym-847084"></a>

## FAvaShapeParametricMaterial::SetUseTwoSidedMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 149 · prototype

```
void FAvaShapeParametricMaterial::SetUseTwoSidedMaterial(bool bInUse)
```

[Разбор связанной реализации](symbols-0847.md#sym-846496)

<a id="sym-847085"></a>

## FAvaShapeParametricMaterial::SetMaterialParameterValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 152 · prototype

```
void FAvaShapeParametricMaterial::SetMaterialParameterValues(UMaterialInstanceDynamic * InMaterialInstance,bool bInNotifyUpdate=false) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846497)

Комментарий исходника

```
Set parameter values on a material instance
```

<a id="sym-847086"></a>

## FAvaShapeParametricMaterial::PostEditChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 154 · prototype

```
void FAvaShapeParametricMaterial::PostEditChange(TConstArrayView<FName> InPropertyNames)
```

[Разбор связанной реализации](symbols-0847.md#sym-846498)

<a id="sym-847087"></a>

## FAvaShapeParametricMaterial::LoadDefaultMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 220 · prototype

```
void FAvaShapeParametricMaterial::LoadDefaultMaterials() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846495)

Комментарий исходника

```
Load parents materials to create instance materials
```

<a id="sym-847088"></a>

## FAvaShapeParametricMaterial::CreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 223 · prototype

```
UMaterialInstanceDynamic * FAvaShapeParametricMaterial::CreateMaterialInstance(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0847.md#sym-846502)

Комментарий исходника

```
Create an instance material based on the current active parent
```

<a id="sym-847089"></a>

## FAvaShapeParametricMaterial::OnMaterialParameterUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 226 · prototype

```
void FAvaShapeParametricMaterial::OnMaterialParameterUpdated()
```

[Разбор связанной реализации](symbols-0847.md#sym-846500)

Комментарий исходника

```
Update parameter values on all instance materials
```

<a id="sym-847090"></a>

## FAvaShapeParametricMaterial::GetActiveInstanceIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeParametricMaterial.h, строка 229 · prototype

```
int32 FAvaShapeParametricMaterial::GetActiveInstanceIndex() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846501)

Комментарий исходника

```
Get the active material index
```

<a id="sym-847091"></a>

## UAvaShapeMeshFunctions::SetRectangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapePrimitiveFunctions.h, строка 21 · prototype

```
UAvaShapeRectangleDynamicMesh * UAvaShapeMeshFunctions::SetRectangle(AAvaShapeActor * ShapeActor,const FVector2D & Size,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0847.md#sym-846521)

Комментарий исходника

```
Sets the Shape Actor mesh to Rectangle.
```

<a id="sym-847092"></a>

## UAvaShapeMeshFunctions::SetMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapePrimitiveFunctions.h, строка 26 · prototype

```
UAvaShapeDynamicMeshBase * UAvaShapeMeshFunctions::SetMesh(AAvaShapeActor * InShapeActor,const TSubclassOf<UAvaShapeDynamicMeshBase> & InMeshClass,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0847.md#sym-846522)

<a id="sym-847093"></a>

## UAvaShapeMeshFunctions::SetMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapePrimitiveFunctions.h, строка 30 · function

```
InMeshType * UAvaShapeMeshFunctions::SetMesh(AAvaShapeActor * InShapeActor,const FTransform & InTransform=FTransform::Identity)
```

AST · строки 30–33

```
32 Возвращает Cast<InMeshType>(SetMesh(InShapeActor, InMeshType::StaticClass(), InTransform))
```

<a id="sym-847094"></a>

## UAvaShapeSettings::UAvaShapeSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeSettings.h, строка 16 · prototype

```
UAvaShapeSettings::UAvaShapeSettings()
```

[Разбор связанной реализации](symbols-0847.md#sym-846523)

<a id="sym-847095"></a>

## UAvaShapeSettings::ShouldForceDisableShapeCollision

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeSettings.h, строка 19 · prototype

```
UE_API bool UAvaShapeSettings::ShouldForceDisableShapeCollision() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846524)

Комментарий исходника

```
Returns whether shape collision should be force disabled
```

<a id="sym-847096"></a>

## UAvaShapeSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeSettings.h, строка 22 · prototype

```
void UAvaShapeSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0847.md#sym-846525)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-847097"></a>

## UAvaShapeSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeSettings.h, строка 24 · prototype

```
void UAvaShapeSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846526)

<a id="sym-847098"></a>

## FAvaShapeMaterialUVParameters::FAvaShapeMaterialUVParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 17 · function

```
FAvaShapeMaterialUVParameters::FAvaShapeMaterialUVParameters()
```

AST · строки 17–27

```
18 Инициализирует — : Mode(EAvaShapeUVMode::Uniform) , AnchorPreset(EAvaAnchors::Center) , Anchor(FVector2D(0.5f, 0.5f)) , Scale(FVector2D(1.f, 1.f)) , Offset(FVector2D::ZeroVector) , Rotation(0.f) , bFlipHorizontal(false) , bFlipVertical(false) , bUVsDirty(false)
27 Пустое тело функции.
```

<a id="sym-847099"></a>

## FAvaShapeMaterialUVParameters::GetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 29 · function

```
EAvaShapeUVMode FAvaShapeMaterialUVParameters::GetMode() const
```

AST · строки 29–32

```
31 Возвращает Mode
```

<a id="sym-847100"></a>

## FAvaShapeMaterialUVParameters::GetAnchorPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 34 · function

```
EAvaAnchors FAvaShapeMaterialUVParameters::GetAnchorPreset() const
```

AST · строки 34–37

```
36 Возвращает AnchorPreset
```

<a id="sym-847101"></a>

## FAvaShapeMaterialUVParameters::GetAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 39 · function

```
FVector2D FAvaShapeMaterialUVParameters::GetAnchor() const
```

AST · строки 39–42

```
41 Возвращает Anchor
```

<a id="sym-847102"></a>

## FAvaShapeMaterialUVParameters::GetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 44 · function

```
FVector2D FAvaShapeMaterialUVParameters::GetScale() const
```

AST · строки 44–47

```
46 Возвращает Scale
```

<a id="sym-847103"></a>

## FAvaShapeMaterialUVParameters::GetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 49 · function

```
FVector2D FAvaShapeMaterialUVParameters::GetOffset() const
```

AST · строки 49–52

```
51 Возвращает Offset
```

<a id="sym-847104"></a>

## FAvaShapeMaterialUVParameters::GetRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 54 · function

```
float FAvaShapeMaterialUVParameters::GetRotation() const
```

AST · строки 54–57

```
56 Возвращает Rotation
```

<a id="sym-847105"></a>

## FAvaShapeMaterialUVParameters::GetFlipHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 59 · function

```
bool FAvaShapeMaterialUVParameters::GetFlipHorizontal() const
```

AST · строки 59–62

```
61 Возвращает bFlipHorizontal
```

<a id="sym-847106"></a>

## FAvaShapeMaterialUVParameters::GetFlipVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeUVParameters.h, строка 64 · function

```
bool FAvaShapeMaterialUVParameters::GetFlipVertical() const
```

AST · строки 64–67

```
66 Возвращает bFlipVertical
```

<a id="sym-847107"></a>

## FAvaShapeCachedVertex2D::FAvaShapeCachedVertex2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 14 · function

```
FAvaShapeCachedVertex2D::FAvaShapeCachedVertex2D()
```

AST · строки 14–17

```
15 Инициализирует — : FAvaShapeCachedVertex2D(FVector2D::ZeroVector)
16 Пустое тело функции.
```

<a id="sym-847108"></a>

## FAvaShapeCachedVertex2D::FAvaShapeCachedVertex2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 19 · function

```
FAvaShapeCachedVertex2D::FAvaShapeCachedVertex2D(const FVector2D & InLocation,int32 InIndex=INDEX_NONE)
```

AST · строки 19–23

```
21 Записывает в Location значение InLocation
22 Записывает в Index значение InIndex
```

<a id="sym-847109"></a>

## FAvaShapeCachedVertex2D::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 25 · function

```
bool FAvaShapeCachedVertex2D::operator ==(const FAvaShapeCachedVertex2D & CachedVertex) const
```

Результат определяет оператор == для левого операнда Location и правого операнда CachedVertex.Location.

AST · строки 25–28

```
27 Возвращает Location == CachedVertex.Location
```

<a id="sym-847110"></a>

## FAvaShapeCachedVertex2D::operator !=

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 30 · function

```
bool FAvaShapeCachedVertex2D::operator !=(const FAvaShapeCachedVertex2D & CachedVertex) const
```

Результат определяет оператор != для левого операнда Location и правого операнда CachedVertex.Location.

AST · строки 30–33

```
32 Возвращает Location != CachedVertex.Location
```

<a id="sym-847111"></a>

## FAvaShapeCachedVertex2D::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 35 · function

```
FAvaShapeCachedVertex2D & FAvaShapeCachedVertex2D::operator =(const FVector2D & InLocation)
```

Границы Ctags · строки 35–41

```
37 Записывает в Location значение InLocation
38 Записывает в Index значение INDEX_NONE
40 Возвращает *this
```

<a id="sym-847112"></a>

## FAvaShapeCachedVertex2D::operator +

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 43 · function

```
FVector2D FAvaShapeCachedVertex2D::operator +(const FAvaShapeCachedVertex2D & Value) const
```

AST · строки 43–43

```
43 Возвращает Location + Value.Location
```

<a id="sym-847113"></a>

## FAvaShapeCachedVertex2D::operator +

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 44 · function

```
FVector2D FAvaShapeCachedVertex2D::operator +(const FVector2D & Value) const
```

AST · строки 44–44

```
44 Возвращает Location + Value
```

<a id="sym-847114"></a>

## FAvaShapeCachedVertex2D::operator +

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 45 · function

```
FVector2D FAvaShapeCachedVertex2D::operator +(const float & Value) const
```

AST · строки 45–45

```
45 Возвращает Location + Value
```

<a id="sym-847115"></a>

## FAvaShapeCachedVertex2D::operator -

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 46 · function

```
FVector2D FAvaShapeCachedVertex2D::operator -(const FAvaShapeCachedVertex2D & Value) const
```

AST · строки 46–46

```
46 Возвращает Location - Value.Location
```

<a id="sym-847116"></a>

## FAvaShapeCachedVertex2D::operator -

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 47 · function

```
FVector2D FAvaShapeCachedVertex2D::operator -(const FVector2D & Value) const
```

AST · строки 47–47

```
47 Возвращает Location - Value
```

<a id="sym-847117"></a>

## FAvaShapeCachedVertex2D::operator -

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 48 · function

```
FVector2D FAvaShapeCachedVertex2D::operator -(const float & Value) const
```

AST · строки 48–48

```
48 Возвращает Location - Value
```

<a id="sym-847118"></a>

## FAvaShapeCachedVertex2D::operator *

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 49 · function

```
FVector2D FAvaShapeCachedVertex2D::operator *(const FAvaShapeCachedVertex2D & Value) const
```

AST · строки 49–49

```
49 Возвращает Location * Value.Location
```

<a id="sym-847119"></a>

## FAvaShapeCachedVertex2D::operator *

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 50 · function

```
FVector2D FAvaShapeCachedVertex2D::operator *(const FVector2D & Value) const
```

AST · строки 50–50

```
50 Возвращает Location * Value
```

<a id="sym-847120"></a>

## FAvaShapeCachedVertex2D::operator *

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 51 · function

```
FVector2D FAvaShapeCachedVertex2D::operator *(const float & Value) const
```

AST · строки 51–51

```
51 Возвращает Location * Value
```

<a id="sym-847121"></a>

## FAvaShapeCachedVertex2D::operator /

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 52 · function

```
FVector2D FAvaShapeCachedVertex2D::operator /(const FAvaShapeCachedVertex2D & Value) const
```

AST · строки 52–52

```
52 Возвращает Location / Value.Location
```

<a id="sym-847122"></a>

## FAvaShapeCachedVertex2D::operator /

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 53 · function

```
FVector2D FAvaShapeCachedVertex2D::operator /(const FVector2D & Value) const
```

AST · строки 53–53

```
53 Возвращает Location / Value
```

<a id="sym-847123"></a>

## FAvaShapeCachedVertex2D::operator /

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 54 · function

```
FVector2D FAvaShapeCachedVertex2D::operator /(const float & Value) const
```

AST · строки 54–54

```
54 Возвращает Location / Value
```

<a id="sym-847124"></a>

## FAvaShapeCachedVertex2D::operator FVector2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 56 · function

```
FAvaShapeCachedVertex2D::operator FVector2D() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Location
```

<a id="sym-847125"></a>

## FAvaShapeCachedVertex2D::HasIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 61 · function

```
bool FAvaShapeCachedVertex2D::HasIndex() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 61–61

```
61 Возвращает Index != INDEX_NONE
```

<a id="sym-847126"></a>

## FAvaShapeCachedVertex2D::ClearIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 62 · function

```
void FAvaShapeCachedVertex2D::ClearIndex()
```

Выполняет присваивание Index из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в Index значение INDEX_NONE
```

<a id="sym-847127"></a>

## FAvaShapeCachedVertex3D::FAvaShapeCachedVertex3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 72 · function

```
FAvaShapeCachedVertex3D::FAvaShapeCachedVertex3D(const FVector & InLocation,const FVector & InNormal,const FVector2D & InUV,int32 InIndex=INDEX_NONE)
```

AST · строки 72–78

```
74 Записывает в Location значение InLocation
75 Записывает в Normal значение InNormal
76 Записывает в UV значение InUV
77 Записывает в Index значение InIndex
```

<a id="sym-847128"></a>

## FAvaShapeCachedVertex3D::FAvaShapeCachedVertex3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 80 · function

```
FAvaShapeCachedVertex3D::FAvaShapeCachedVertex3D(const FAvaShapeCachedVertex2D & CachedVertex,int32 InIndex=INDEX_NONE)
```

AST · строки 80–86

```
82 Записывает в Location значение {0.f, CachedVertex.Location.X, CachedVertex.Location.Y}
84 Записывает в Normal значение {-1.f, 0.f, 0.f}
85 Записывает в Index значение InIndex
```

<a id="sym-847129"></a>

## FAvaShapeCachedVertex3D::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 88 · function

```
bool FAvaShapeCachedVertex3D::operator ==(const FAvaShapeCachedVertex3D & CachedVertex) const
```

AST · строки 88–91

```
90 Возвращает Location == CachedVertex.Location && Normal == CachedVertex.Normal && UV == CachedVertex.UV
```

<a id="sym-847130"></a>

## FAvaShapeCachedVertex3D::operator !=

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 93 · function

```
bool FAvaShapeCachedVertex3D::operator !=(const FAvaShapeCachedVertex3D & CachedVertex) const
```

AST · строки 93–96

```
95 Возвращает Location != CachedVertex.Location || Normal != CachedVertex.Normal || UV != CachedVertex.UV
```

<a id="sym-847131"></a>

## FAvaShapeCachedVertex3D::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 98 · function

```
FAvaShapeCachedVertex3D & FAvaShapeCachedVertex3D::operator =(const FAvaShapeCachedVertex3D & CachedVertex)
```

Границы Ctags · строки 98–106

```
100 Записывает в Location значение CachedVertex.Location
101 Записывает в Normal значение CachedVertex.Normal
102 Записывает в UV значение CachedVertex.UV
103 Записывает в Index значение CachedVertex.Index
105 Возвращает *this
```

<a id="sym-847132"></a>

## FAvaShapeCachedVertex3D::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 108 · function

```
FAvaShapeCachedVertex3D & FAvaShapeCachedVertex3D::operator =(const FVector & InLocation)
```

Границы Ctags · строки 108–116

```
110 Записывает в Location значение InLocation
112 Записывает в Normal значение {-1.f, 0.f, 0.f}
113 Записывает в Index значение INDEX_NONE
115 Возвращает *this
```

<a id="sym-847133"></a>

## FAvaShapeCachedVertex3D::operator +

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 118 · function

```
FVector FAvaShapeCachedVertex3D::operator +(const FAvaShapeCachedVertex3D & Value) const
```

AST · строки 118–118

```
118 Возвращает Location + Value.Location
```

<a id="sym-847134"></a>

## FAvaShapeCachedVertex3D::operator +

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 119 · function

```
FVector FAvaShapeCachedVertex3D::operator +(const FVector & Value) const
```

AST · строки 119–119

```
119 Возвращает Location + Value
```

<a id="sym-847135"></a>

## FAvaShapeCachedVertex3D::operator +

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 120 · function

```
FVector FAvaShapeCachedVertex3D::operator +(const float & Value) const
```

AST · строки 120–120

```
120 Возвращает Location + Value
```

<a id="sym-847136"></a>

## FAvaShapeCachedVertex3D::operator -

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 121 · function

```
FVector FAvaShapeCachedVertex3D::operator -(const FAvaShapeCachedVertex3D & Value) const
```

AST · строки 121–121

```
121 Возвращает Location - Value.Location
```

<a id="sym-847137"></a>

## FAvaShapeCachedVertex3D::operator -

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 122 · function

```
FVector FAvaShapeCachedVertex3D::operator -(const FVector & Value) const
```

AST · строки 122–122

```
122 Возвращает Location - Value
```

<a id="sym-847138"></a>

## FAvaShapeCachedVertex3D::operator -

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 123 · function

```
FVector FAvaShapeCachedVertex3D::operator -(const float & Value) const
```

AST · строки 123–123

```
123 Возвращает Location - Value
```

<a id="sym-847139"></a>

## FAvaShapeCachedVertex3D::operator *

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 124 · function

```
FVector FAvaShapeCachedVertex3D::operator *(const FAvaShapeCachedVertex3D & Value) const
```

AST · строки 124–124

```
124 Возвращает Location * Value.Location
```

<a id="sym-847140"></a>

## FAvaShapeCachedVertex3D::operator *

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 125 · function

```
FVector FAvaShapeCachedVertex3D::operator *(const FVector & Value) const
```

AST · строки 125–125

```
125 Возвращает Location * Value
```

<a id="sym-847141"></a>

## FAvaShapeCachedVertex3D::operator *

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 126 · function

```
FVector FAvaShapeCachedVertex3D::operator *(const float & Value) const
```

AST · строки 126–126

```
126 Возвращает Location * Value
```

<a id="sym-847142"></a>

## FAvaShapeCachedVertex3D::operator /

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 127 · function

```
FVector FAvaShapeCachedVertex3D::operator /(const FAvaShapeCachedVertex3D & Value) const
```

AST · строки 127–127

```
127 Возвращает Location / Value.Location
```

<a id="sym-847143"></a>

## FAvaShapeCachedVertex3D::operator /

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 128 · function

```
FVector FAvaShapeCachedVertex3D::operator /(const FVector & Value) const
```

AST · строки 128–128

```
128 Возвращает Location / Value
```

<a id="sym-847144"></a>

## FAvaShapeCachedVertex3D::operator /

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 129 · function

```
FVector FAvaShapeCachedVertex3D::operator /(const float & Value) const
```

AST · строки 129–129

```
129 Возвращает Location / Value
```

<a id="sym-847145"></a>

## FAvaShapeCachedVertex3D::operator FVector

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 131 · function

```
FAvaShapeCachedVertex3D::operator FVector() const
```

Границы Ctags · строки 131–134

```
133 Возвращает Location
```

<a id="sym-847146"></a>

## FAvaShapeCachedVertex3D::HasIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapeVertices.h, строка 136 · function

```
bool FAvaShapeCachedVertex3D::HasIndex() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 136–136

```
136 Возвращает Index != INDEX_NONE
```

<a id="sym-847147"></a>

## UE::AvaShapes::FindClosestPointOnLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapesDefs.h, строка 18 · prototype

```
FVector2D UE::AvaShapes::FindClosestPointOnLine(const FVector2D & LineStart,const FVector2D & LineEnd,const FVector2D & TestPoint)
```

[Разбор связанной реализации](symbols-0847.md#sym-846527)

<a id="sym-847148"></a>

## UE::AvaShapes::TransformMeshUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/AvaShapesDefs.h, строка 20 · prototype

```
bool UE::AvaShapes::TransformMeshUVs(UE::Geometry::FDynamicMesh3 & InEditMesh,const TArray<int32> & UVIds,const FAvaShapeMaterialUVParameters & InParams,const FVector2D & InShapeSize,const FVector2D & InUVOffset,float InUVFixRotation)
```

[Разбор связанной реализации](symbols-0847.md#sym-846528)

<a id="sym-847149"></a>

## UAvaShape2DArrowDynamicMesh::UAvaShape2DArrowDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 16 · function

```
UAvaShape2DArrowDynamicMesh::UAvaShape2DArrowDynamicMesh()
```

AST · строки 16–18

```
17 Инициализирует — : UAvaShape2DArrowDynamicMesh(FVector2D(50.f, 50.f))
18 Пустое тело функции.
```

<a id="sym-847150"></a>

## UAvaShape2DArrowDynamicMesh::UAvaShape2DArrowDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 20 · function

```
UAvaShape2DArrowDynamicMesh::UAvaShape2DArrowDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White)
```

AST · строки 20–27

```
21 Инициализирует — : UAvaShape2DDynMeshBase(Size2D, InVertexColor) , RatioArrowLine(0.5f) , RatioLineHeight(0.5f) , RatioArrowY(0.5f) , RatioLineY(0.5f) , bBothSideArrows(false)
27 Пустое тело функции.
```

<a id="sym-847151"></a>

## UAvaShape2DArrowDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 29 · function

```
const FString & UAvaShape2DArrowDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 29–29

```
29 Возвращает MeshName
```

<a id="sym-847152"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioArrowLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 31 · prototype

```
void UAvaShape2DArrowDynamicMesh::SetRatioArrowLine(float InRatio)
```

[Разбор связанной реализации](symbols-0847.md#sym-846531)

<a id="sym-847153"></a>

## UAvaShape2DArrowDynamicMesh::GetRatioArrowLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 32 · function

```
float UAvaShape2DArrowDynamicMesh::GetRatioArrowLine() const
```

AST · строки 32–32

```
32 Возвращает RatioArrowLine
```

<a id="sym-847154"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioLineHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 34 · prototype

```
void UAvaShape2DArrowDynamicMesh::SetRatioLineHeight(float InRatio)
```

[Разбор связанной реализации](symbols-0847.md#sym-846532)

<a id="sym-847155"></a>

## UAvaShape2DArrowDynamicMesh::GetRatioLineHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 35 · function

```
float UAvaShape2DArrowDynamicMesh::GetRatioLineHeight() const
```

AST · строки 35–35

```
35 Возвращает RatioLineHeight
```

<a id="sym-847156"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioArrowY

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 37 · prototype

```
void UAvaShape2DArrowDynamicMesh::SetRatioArrowY(float InRatio)
```

[Разбор связанной реализации](symbols-0847.md#sym-846533)

<a id="sym-847157"></a>

## UAvaShape2DArrowDynamicMesh::GetRatioArrowY

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 38 · function

```
float UAvaShape2DArrowDynamicMesh::GetRatioArrowY() const
```

AST · строки 38–38

```
38 Возвращает RatioArrowY
```

<a id="sym-847158"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioLineY

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 40 · prototype

```
void UAvaShape2DArrowDynamicMesh::SetRatioLineY(float InRatio)
```

[Разбор связанной реализации](symbols-0847.md#sym-846534)

<a id="sym-847159"></a>

## UAvaShape2DArrowDynamicMesh::GetRatioLineY

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 41 · function

```
float UAvaShape2DArrowDynamicMesh::GetRatioLineY() const
```

AST · строки 41–41

```
41 Возвращает RatioLineY
```

<a id="sym-847160"></a>

## UAvaShape2DArrowDynamicMesh::SetBothSideArrows

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 43 · prototype

```
void UAvaShape2DArrowDynamicMesh::SetBothSideArrows(bool bBothSide)
```

[Разбор связанной реализации](symbols-0847.md#sym-846535)

<a id="sym-847161"></a>

## UAvaShape2DArrowDynamicMesh::IsBothSideArrows

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 44 · function

```
bool UAvaShape2DArrowDynamicMesh::IsBothSideArrows() const
```

AST · строки 44–44

```
44 Возвращает bBothSideArrows
```

<a id="sym-847162"></a>

## UAvaShape2DArrowDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 49 · prototype

```
void UAvaShape2DArrowDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846536)

<a id="sym-847163"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioArrowLineChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 53 · prototype

```
void UAvaShape2DArrowDynamicMesh::OnRatioArrowLineChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846537)

<a id="sym-847164"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioLineHeightChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 54 · prototype

```
void UAvaShape2DArrowDynamicMesh::OnRatioLineHeightChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846538)

<a id="sym-847165"></a>

## UAvaShape2DArrowDynamicMesh::OnBothSideArrowsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 55 · prototype

```
void UAvaShape2DArrowDynamicMesh::OnBothSideArrowsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846539)

<a id="sym-847166"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioArrowYChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 56 · prototype

```
void UAvaShape2DArrowDynamicMesh::OnRatioArrowYChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846540)

<a id="sym-847167"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioLineYChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 57 · prototype

```
void UAvaShape2DArrowDynamicMesh::OnRatioLineYChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846541)

<a id="sym-847168"></a>

## UAvaShape2DArrowDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 59 · prototype

```
bool UAvaShape2DArrowDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846542)

<a id="sym-847169"></a>

## UAvaShape2DArrowDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 60 · prototype

```
bool UAvaShape2DArrowDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846543)

<a id="sym-847170"></a>

## UAvaShape2DArrowDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DArrowDynMesh.h, строка 61 · prototype

```
bool UAvaShape2DArrowDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846544)

<a id="sym-847171"></a>

## UAvaShape2DDynMeshBase::UAvaShape2DDynMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 21 · function

```
UAvaShape2DDynMeshBase::UAvaShape2DDynMeshBase()
```

AST · строки 21–23

```
22 Инициализирует — : UAvaShape2DDynMeshBase(FVector2D(50.f, 50.f))
23 Пустое тело функции.
```

<a id="sym-847172"></a>

## UAvaShape2DDynMeshBase::UAvaShape2DDynMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 25 · function

```
UAvaShape2DDynMeshBase::UAvaShape2DDynMeshBase(const FVector2D & InExtent,const FLinearColor & InVertexColor=FLinearColor::White)
```

AST · строки 25–31

```
27 Инициализирует — : UAvaShapeDynamicMeshBase(InVertexColor) , bDoNotRecenterVertices(false) , Size2D(InExtent) , Size3D(FVector(0.f, InExtent.X, InExtent.Y))
31 Пустое тело функции.
```

<a id="sym-847173"></a>

## UAvaShape2DDynMeshBase::~UAvaShape2DDynMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 33 · prototype

```
UAvaShape2DDynMeshBase::~UAvaShape2DDynMeshBase()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-847174"></a>

## UAvaShape2DDynMeshBase::SetPixelSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 35 · prototype

```
void UAvaShape2DDynMeshBase::SetPixelSize2D(const FVector2D & InPixelSize2D)
```

[Разбор связанной реализации](symbols-0847.md#sym-846557)

<a id="sym-847175"></a>

## UAvaShape2DDynMeshBase::GetPixelSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 36 · function

```
const FVector2D & UAvaShape2DDynMeshBase::GetPixelSize2D() const
```

Границы Ctags · строки 36–39

```
38 Возвращает PixelSize2D
```

<a id="sym-847176"></a>

## UAvaShape2DDynMeshBase::SetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 41 · prototype

```
void UAvaShape2DDynMeshBase::SetSize2D(const FVector2D & InSize2D)
```

[Разбор связанной реализации](symbols-0847.md#sym-846558)

<a id="sym-847177"></a>

## UAvaShape2DDynMeshBase::GetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 42 · function

```
FVector2D UAvaShape2DDynMeshBase::GetSize2D() const
```

AST · строки 42–45

```
44 Возвращает Size2D
```

<a id="sym-847178"></a>

## UAvaShape2DDynMeshBase::SetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 47 · prototype

```
void UAvaShape2DDynMeshBase::SetSize3D(const FVector & InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846545)

<a id="sym-847179"></a>

## UAvaShape2DDynMeshBase::GetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 48 · function

```
FVector UAvaShape2DDynMeshBase::GetSize3D() const
```

AST · строки 48–51

```
50 Возвращает Size3D
```

<a id="sym-847180"></a>

## UAvaShape2DDynMeshBase::GetBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 53 · prototype

```
void UAvaShape2DDynMeshBase::GetBounds(FVector & Origin,FVector & BoxExtent,FVector & Pivot) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846564)

<a id="sym-847181"></a>

## UAvaShape2DDynMeshBase::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 57 · prototype

```
void UAvaShape2DDynMeshBase::PostLoad()
```

[Разбор связанной реализации](symbols-0847.md#sym-846546)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-847182"></a>

## UAvaShape2DDynMeshBase::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 59 · prototype

```
void UAvaShape2DDynMeshBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846565)

<a id="sym-847183"></a>

## UAvaShape2DDynMeshBase::OnRegisteredMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 63 · prototype

```
void UAvaShape2DDynMeshBase::OnRegisteredMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846559)

<a id="sym-847184"></a>

## UAvaShape2DDynMeshBase::OnPixelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 64 · prototype

```
void UAvaShape2DDynMeshBase::OnPixelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846560)

<a id="sym-847185"></a>

## UAvaShape2DDynMeshBase::OnScaledSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 65 · prototype

```
void UAvaShape2DDynMeshBase::OnScaledSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846561)

<a id="sym-847186"></a>

## UAvaShape2DDynMeshBase::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 66 · prototype

```
void UAvaShape2DDynMeshBase::OnSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846562)

<a id="sym-847187"></a>

## UAvaShape2DDynMeshBase::AddVertexRaw

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 70 · prototype

```
int32 UAvaShape2DDynMeshBase::AddVertexRaw(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846547)

Комментарий исходника

```
For every 3rd vertex added, a new triangle is added. To add existing vertices to the queue,
add it via the index. This is skipped if bAddToTriangle is false.
```

<a id="sym-847188"></a>

## UAvaShape2DDynMeshBase::AddVertexCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 72 · prototype

```
FAvaShapeCachedVertex2D UAvaShape2DDynMeshBase::AddVertexCreate(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846548)

<a id="sym-847189"></a>

## UAvaShape2DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 75 · prototype

```
bool UAvaShape2DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex2D & Vertex,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846549)

<a id="sym-847190"></a>

## UAvaShape2DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 79 · prototype

```
bool UAvaShape2DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846550)

Комментарий исходника

```
Adds an already existing vertex to the triangle queue.
```

<a id="sym-847191"></a>

## UAvaShape2DDynMeshBase::CacheVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 89 · prototype

```
int32 UAvaShape2DDynMeshBase::CacheVertex(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846551)

Комментарий исходника

```
Adds a vertex to the Mesh. Converted from the XY to YZ plane.
X and Y should be in the range 0->Width/Height, they will be changed to be centered around 0.
UVs are generated. Normals point towards the negative X direction.

Vertices are checked for duplicates. This is skipped if bForceNew is true.
Returns the new vertex index
```

<a id="sym-847192"></a>

## UAvaShape2DDynMeshBase::CacheVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 91 · prototype

```
bool UAvaShape2DDynMeshBase::CacheVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex2D & Vertex,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846552)

<a id="sym-847193"></a>

## UAvaShape2DDynMeshBase::CacheVertexCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 94 · prototype

```
FAvaShapeCachedVertex2D UAvaShape2DDynMeshBase::CacheVertexCreate(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846553)

<a id="sym-847194"></a>

## UAvaShape2DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 97 · prototype

```
void UAvaShape2DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex2D & A,const FAvaShapeCachedVertex2D & B,const FAvaShapeCachedVertex2D & C)
```

[Разбор связанной реализации](symbols-0847.md#sym-846554)

<a id="sym-847195"></a>

## UAvaShape2DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 100 · prototype

```
void UAvaShape2DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,int32 A,int32 B,int32 C)
```

[Разбор связанной реализации](symbols-0847.md#sym-846555)

<a id="sym-847196"></a>

## UAvaShape2DDynMeshBase::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 103 · prototype

```
bool UAvaShape2DDynMeshBase::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846556)

Комментарий исходника

```
Creates the mesh and updates the local snap points
```

<a id="sym-847197"></a>

## UAvaShape2DDynMeshBase::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape2DDynMeshBase.h, строка 105 · prototype

```
bool UAvaShape2DDynMeshBase::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846563)

<a id="sym-847198"></a>

## UAvaShape3DDynMeshBase::UAvaShape3DDynMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 19 · function

```
UAvaShape3DDynMeshBase::UAvaShape3DDynMeshBase()
```

AST · строки 19–21

```
20 Инициализирует — : UAvaShape3DDynMeshBase(FVector(50.f, 50.f, 50.f))
21 Пустое тело функции.
```

<a id="sym-847199"></a>

## UAvaShape3DDynMeshBase::UAvaShape3DDynMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 23 · function

```
UAvaShape3DDynMeshBase::UAvaShape3DDynMeshBase(const FVector & InSize,const FLinearColor & InVertexColor=FLinearColor::White)
```

AST · строки 23–26

```
24 Инициализирует — : UAvaShapeDynamicMeshBase(InVertexColor) , Size3D(InSize)
26 Пустое тело функции.
```

<a id="sym-847200"></a>

## UAvaShape3DDynMeshBase::SetPixelSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 28 · prototype

```
void UAvaShape3DDynMeshBase::SetPixelSize3D(const FVector & InPixelSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846575)

<a id="sym-847201"></a>

## UAvaShape3DDynMeshBase::GetPixelSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 29 · function

```
const FVector & UAvaShape3DDynMeshBase::GetPixelSize3D() const
```

Границы Ctags · строки 29–32

```
31 Возвращает PixelSize3D
```

<a id="sym-847202"></a>

## UAvaShape3DDynMeshBase::SetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 34 · prototype

```
void UAvaShape3DDynMeshBase::SetSize3D(const FVector & InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846576)

<a id="sym-847203"></a>

## UAvaShape3DDynMeshBase::GetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 35 · function

```
FVector UAvaShape3DDynMeshBase::GetSize3D() const
```

AST · строки 35–38

```
37 Возвращает Size3D
```

<a id="sym-847204"></a>

## UAvaShape3DDynMeshBase::GetBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 40 · prototype

```
void UAvaShape3DDynMeshBase::GetBounds(FVector & Origin,FVector & BoxExtent,FVector & Pivot) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846573)

<a id="sym-847205"></a>

## UAvaShape3DDynMeshBase::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 44 · prototype

```
void UAvaShape3DDynMeshBase::PostLoad()
```

[Разбор связанной реализации](symbols-0847.md#sym-846574)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-847206"></a>

## UAvaShape3DDynMeshBase::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 46 · prototype

```
void UAvaShape3DDynMeshBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846581)

<a id="sym-847207"></a>

## UAvaShape3DDynMeshBase::OnRegisteredMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 50 · prototype

```
void UAvaShape3DDynMeshBase::OnRegisteredMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846577)

<a id="sym-847208"></a>

## UAvaShape3DDynMeshBase::OnPixelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 51 · prototype

```
void UAvaShape3DDynMeshBase::OnPixelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846578)

<a id="sym-847209"></a>

## UAvaShape3DDynMeshBase::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 52 · prototype

```
void UAvaShape3DDynMeshBase::OnSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846579)

<a id="sym-847210"></a>

## UAvaShape3DDynMeshBase::OnScaledSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 53 · prototype

```
void UAvaShape3DDynMeshBase::OnScaledSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846580)

<a id="sym-847211"></a>

## UAvaShape3DDynMeshBase::AddVertexRaw

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 57 · prototype

```
int32 UAvaShape3DDynMeshBase::AddVertexRaw(FAvaShapeMesh & InMesh,const FVector & Location,const FVector & Normal,bool bAddToTriangle=true)
```

[Разбор связанной реализации](symbols-0847.md#sym-846566)

Комментарий исходника

```
Adds a vertex to the Mesh even if it already exists, X, Y and Z should be centered around 0. Normal and UV need to be specified. Adds it to triangle queue by default
```

<a id="sym-847212"></a>

## UAvaShape3DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 61 · prototype

```
bool UAvaShape3DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex3D & Vertex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846567)

Комментарий исходника

```
Adds an already existing cached vertex by its index to the triangle queue.
```

<a id="sym-847213"></a>

## UAvaShape3DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 65 · prototype

```
bool UAvaShape3DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846568)

Комментарий исходника

```
Adds an already existing vertex by its index to the triangle queue.
```

<a id="sym-847214"></a>

## UAvaShape3DDynMeshBase::CacheVertexCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 69 · prototype

```
FAvaShapeCachedVertex3D UAvaShape3DDynMeshBase::CacheVertexCreate(FAvaShapeMesh & InMesh,const FVector & Location,const FVector & Normal,bool bAddToTriangle=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846569)

Комментарий исходника

```
Creates a cache vertex that can be reused to create another triangle, does not add the vertice to the triangle by default
```

<a id="sym-847215"></a>

## UAvaShape3DDynMeshBase::CacheVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 74 · prototype

```
bool UAvaShape3DDynMeshBase::CacheVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex3D & Vertex,bool bAddToTriangle=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846570)

Комментарий исходника

```
Adds a cache vertex that can be reused to create another triangle, does not add the vertice to the triangle by default
```

<a id="sym-847216"></a>

## UAvaShape3DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 79 · prototype

```
void UAvaShape3DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex3D & A,const FAvaShapeCachedVertex3D & B,const FAvaShapeCachedVertex3D & C)
```

[Разбор связанной реализации](symbols-0847.md#sym-846571)

Комментарий исходника

```
Adds a triangle based on valid cached vertex
```

<a id="sym-847217"></a>

## UAvaShape3DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShape3DDynMeshBase.h, строка 84 · prototype

```
void UAvaShape3DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,int32 A,int32 B,int32 C)
```

[Разбор связанной реализации](symbols-0847.md#sym-846572)

Комментарий исходника

```
Adds a triangle based on valid indexes
```

<a id="sym-847218"></a>

## UAvaShapeChevronDynamicMesh::UAvaShapeChevronDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 16 · function

```
UAvaShapeChevronDynamicMesh::UAvaShapeChevronDynamicMesh()
```

AST · строки 16–18

```
17 Инициализирует — : UAvaShapeChevronDynamicMesh(FVector2D(50.f, 50.f))
18 Пустое тело функции.
```

<a id="sym-847219"></a>

## UAvaShapeChevronDynamicMesh::UAvaShapeChevronDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 20 · function

```
UAvaShapeChevronDynamicMesh::UAvaShapeChevronDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,const float InRatioChevron=0.5)
```

AST · строки 20–26

```
24 Инициализирует — : UAvaShape2DDynMeshBase(Size2D, InVertexColor) , RatioChevron(InRatioChevron)
26 Пустое тело функции.
```

<a id="sym-847220"></a>

## UAvaShapeChevronDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 28 · function

```
const FString & UAvaShapeChevronDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 28–31

```
30 Возвращает MeshName
```

<a id="sym-847221"></a>

## UAvaShapeChevronDynamicMesh::SetRatioChevron

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 33 · prototype

```
void UAvaShapeChevronDynamicMesh::SetRatioChevron(float InRatio)
```

[Разбор связанной реализации](symbols-0847.md#sym-846583)

<a id="sym-847222"></a>

## UAvaShapeChevronDynamicMesh::GetRatioChevron

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 34 · function

```
float UAvaShapeChevronDynamicMesh::GetRatioChevron() const
```

AST · строки 34–37

```
36 Возвращает RatioChevron
```

<a id="sym-847223"></a>

## UAvaShapeChevronDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 42 · prototype

```
void UAvaShapeChevronDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846582)

<a id="sym-847224"></a>

## UAvaShapeChevronDynamicMesh::OnRatioChevronChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 46 · prototype

```
void UAvaShapeChevronDynamicMesh::OnRatioChevronChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846584)

<a id="sym-847225"></a>

## UAvaShapeChevronDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 48 · prototype

```
bool UAvaShapeChevronDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846585)

<a id="sym-847226"></a>

## UAvaShapeChevronDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 49 · prototype

```
bool UAvaShapeChevronDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846586)

<a id="sym-847227"></a>

## UAvaShapeChevronDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeChevronDynMesh.h, строка 50 · prototype

```
bool UAvaShapeChevronDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846587)

<a id="sym-847228"></a>

## UAvaShapeConeDynamicMesh::UAvaShapeConeDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 26 · function

```
UAvaShapeConeDynamicMesh::UAvaShapeConeDynamicMesh()
```

AST · строки 26–28

```
27 Инициализирует — : UAvaShapeConeDynamicMesh(FVector(50.f, 50.f, 50.f))
28 Пустое тело функции.
```

<a id="sym-847229"></a>

## UAvaShapeConeDynamicMesh::UAvaShapeConeDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 30 · function

```
UAvaShapeConeDynamicMesh::UAvaShapeConeDynamicMesh(const FVector & InSize,const FLinearColor & InVertexColor=FLinearColor::White,float InHeight=1,float InBaseRadius=0.5,float InTopRadius=0,uint8 InNumSides=32,float InAngleDegree=360.f,float InStartDegree=0.f)
```

AST · строки 30–46

```
39 Инициализирует — : UAvaShape3DDynMeshBase(InSize, InVertexColor) , NumSides(InNumSides) , TopRadius(InTopRadius) , AngleDegree(InAngleDegree) , StartDegree(InStartDegree) , Height(InHeight) , BaseRadius(InBaseRadius)
46 Пустое тело функции.
```

<a id="sym-847230"></a>

## UAvaShapeConeDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 48 · function

```
const FString & UAvaShapeConeDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 48–51

```
50 Возвращает MeshName
```

<a id="sym-847231"></a>

## UAvaShapeConeDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 53 · prototype

```
void UAvaShapeConeDynamicMesh::SetNumSides(uint8 InNumSides)
```

[Разбор связанной реализации](symbols-0847.md#sym-846588)

<a id="sym-847232"></a>

## UAvaShapeConeDynamicMesh::GetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 54 · function

```
uint8 UAvaShapeConeDynamicMesh::GetNumSides() const
```

AST · строки 54–57

```
56 Возвращает NumSides
```

<a id="sym-847233"></a>

## UAvaShapeConeDynamicMesh::SetTopRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 59 · prototype

```
void UAvaShapeConeDynamicMesh::SetTopRadius(float InTopRadius)
```

[Разбор связанной реализации](symbols-0847.md#sym-846589)

<a id="sym-847234"></a>

## UAvaShapeConeDynamicMesh::GetTopRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 60 · function

```
float UAvaShapeConeDynamicMesh::GetTopRadius() const
```

AST · строки 60–63

```
62 Возвращает TopRadius
```

<a id="sym-847235"></a>

## UAvaShapeConeDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 65 · prototype

```
void UAvaShapeConeDynamicMesh::SetAngleDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846590)

<a id="sym-847236"></a>

## UAvaShapeConeDynamicMesh::GetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 66 · function

```
float UAvaShapeConeDynamicMesh::GetAngleDegree() const
```

AST · строки 66–69

```
68 Возвращает AngleDegree
```

<a id="sym-847237"></a>

## UAvaShapeConeDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 71 · prototype

```
void UAvaShapeConeDynamicMesh::SetStartDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846591)

<a id="sym-847238"></a>

## UAvaShapeConeDynamicMesh::GetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 72 · function

```
float UAvaShapeConeDynamicMesh::GetStartDegree() const
```

AST · строки 72–75

```
74 Возвращает StartDegree
```

<a id="sym-847239"></a>

## UAvaShapeConeDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 80 · prototype

```
void UAvaShapeConeDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846592)

<a id="sym-847240"></a>

## UAvaShapeConeDynamicMesh::OnHeightChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 84 · prototype

```
void UAvaShapeConeDynamicMesh::OnHeightChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846595)

<a id="sym-847241"></a>

## UAvaShapeConeDynamicMesh::OnBaseRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 85 · prototype

```
void UAvaShapeConeDynamicMesh::OnBaseRadiusChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846596)

<a id="sym-847242"></a>

## UAvaShapeConeDynamicMesh::OnTopRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 86 · prototype

```
void UAvaShapeConeDynamicMesh::OnTopRadiusChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846600)

<a id="sym-847243"></a>

## UAvaShapeConeDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 87 · prototype

```
void UAvaShapeConeDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846597)

<a id="sym-847244"></a>

## UAvaShapeConeDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 88 · prototype

```
void UAvaShapeConeDynamicMesh::OnAngleDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846598)

<a id="sym-847245"></a>

## UAvaShapeConeDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 89 · prototype

```
void UAvaShapeConeDynamicMesh::OnStartDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846599)

<a id="sym-847246"></a>

## UAvaShapeConeDynamicMesh::CreateBaseUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 91 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateBaseUVs(FAvaShapeMesh & BaseMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846601)

<a id="sym-847247"></a>

## UAvaShapeConeDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 92 · prototype

```
bool UAvaShapeConeDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BottomMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846602)

<a id="sym-847248"></a>

## UAvaShapeConeDynamicMesh::CreateTopUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 94 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateTopUVs(FAvaShapeMesh & TopMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846603)

<a id="sym-847249"></a>

## UAvaShapeConeDynamicMesh::GenerateTopMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 95 · prototype

```
bool UAvaShapeConeDynamicMesh::GenerateTopMeshSections(FAvaShapeMesh & TopMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846604)

<a id="sym-847250"></a>

## UAvaShapeConeDynamicMesh::CreateConeUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 97 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateConeUVs(FAvaShapeMesh & ConeMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846610)

<a id="sym-847251"></a>

## UAvaShapeConeDynamicMesh::GenerateConeMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 98 · prototype

```
bool UAvaShapeConeDynamicMesh::GenerateConeMeshSections(FAvaShapeMesh & ConeMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846605)

<a id="sym-847252"></a>

## UAvaShapeConeDynamicMesh::CreateStartUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 100 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateStartUVs(FAvaShapeMesh & StartMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846606)

<a id="sym-847253"></a>

## UAvaShapeConeDynamicMesh::GenerateStartMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 101 · prototype

```
bool UAvaShapeConeDynamicMesh::GenerateStartMeshSections(FAvaShapeMesh & StartMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846607)

<a id="sym-847254"></a>

## UAvaShapeConeDynamicMesh::CreateEndUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 103 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateEndUVs(FAvaShapeMesh & EndMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846608)

<a id="sym-847255"></a>

## UAvaShapeConeDynamicMesh::GenerateEndMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 104 · prototype

```
bool UAvaShapeConeDynamicMesh::GenerateEndMeshSections(FAvaShapeMesh & EndMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846609)

<a id="sym-847256"></a>

## UAvaShapeConeDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 106 · prototype

```
void UAvaShapeConeDynamicMesh::RegisterMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846593)

<a id="sym-847257"></a>

## UAvaShapeConeDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 107 · prototype

```
bool UAvaShapeConeDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846594)

<a id="sym-847258"></a>

## UAvaShapeConeDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 108 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846613)

<a id="sym-847259"></a>

## UAvaShapeConeDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 109 · prototype

```
bool UAvaShapeConeDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846611)

<a id="sym-847260"></a>

## UAvaShapeConeDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeConeDynMesh.h, строка 110 · prototype

```
bool UAvaShapeConeDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846612)

<a id="sym-847261"></a>

## UAvaShapeCubeDynamicMesh::UAvaShapeCubeDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 27 · function

```
UAvaShapeCubeDynamicMesh::UAvaShapeCubeDynamicMesh()
```

AST · строки 27–29

```
28 Инициализирует — : UAvaShapeCubeDynamicMesh(FVector(50.f, 50.f, 50.f))
29 Пустое тело функции.
```

<a id="sym-847262"></a>

## UAvaShapeCubeDynamicMesh::UAvaShapeCubeDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 31 · function

```
UAvaShapeCubeDynamicMesh::UAvaShapeCubeDynamicMesh(const FVector & InSize,const FLinearColor & InVertexColor=FLinearColor::White,float InSegment=1.f,float InBevel=0.f,uint8 InBevelNum=1)
```

AST · строки 31–41

```
37 Инициализирует — : UAvaShape3DDynMeshBase(InSize, InVertexColor) , BevelSizeRatio(InBevel) , BevelNum(InBevelNum) , Segment(InSegment)
41 Пустое тело функции.
```

<a id="sym-847263"></a>

## UAvaShapeCubeDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 43 · function

```
const FString & UAvaShapeCubeDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 43–46

```
45 Возвращает MeshName
```

<a id="sym-847264"></a>

## UAvaShapeCubeDynamicMesh::SetSegment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 48 · prototype

```
void UAvaShapeCubeDynamicMesh::SetSegment(float InSegment)
```

[Разбор связанной реализации](symbols-0847.md#sym-846614)

<a id="sym-847265"></a>

## UAvaShapeCubeDynamicMesh::GetSegment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 49 · function

```
float UAvaShapeCubeDynamicMesh::GetSegment() const
```

AST · строки 49–52

```
51 Возвращает Segment
```

<a id="sym-847266"></a>

## UAvaShapeCubeDynamicMesh::SetBevelSizeRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 54 · prototype

```
void UAvaShapeCubeDynamicMesh::SetBevelSizeRatio(float InBevel)
```

[Разбор связанной реализации](symbols-0847.md#sym-846615)

<a id="sym-847267"></a>

## UAvaShapeCubeDynamicMesh::GetBevelSizeRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 55 · function

```
float UAvaShapeCubeDynamicMesh::GetBevelSizeRatio() const
```

AST · строки 55–58

```
57 Возвращает BevelSizeRatio
```

<a id="sym-847268"></a>

## UAvaShapeCubeDynamicMesh::SetBevelNum

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 60 · prototype

```
void UAvaShapeCubeDynamicMesh::SetBevelNum(uint8 InBevel)
```

[Разбор связанной реализации](symbols-0847.md#sym-846616)

<a id="sym-847269"></a>

## UAvaShapeCubeDynamicMesh::GetBevelNum

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 61 · function

```
uint8 UAvaShapeCubeDynamicMesh::GetBevelNum() const
```

AST · строки 61–64

```
63 Возвращает BevelNum
```

<a id="sym-847270"></a>

## UAvaShapeCubeDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 69 · prototype

```
void UAvaShapeCubeDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846617)

<a id="sym-847271"></a>

## UAvaShapeCubeDynamicMesh::OnSegmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 73 · prototype

```
void UAvaShapeCubeDynamicMesh::OnSegmentChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846622)

<a id="sym-847272"></a>

## UAvaShapeCubeDynamicMesh::OnBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 74 · prototype

```
void UAvaShapeCubeDynamicMesh::OnBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846623)

<a id="sym-847273"></a>

## UAvaShapeCubeDynamicMesh::OnBevelNumChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 75 · prototype

```
void UAvaShapeCubeDynamicMesh::OnBevelNumChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846624)

<a id="sym-847274"></a>

## UAvaShapeCubeDynamicMesh::GetMaxBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 77 · prototype

```
float UAvaShapeCubeDynamicMesh::GetMaxBevelSize() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846625)

<a id="sym-847275"></a>

## UAvaShapeCubeDynamicMesh::GetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 78 · prototype

```
FVector UAvaShapeCubeDynamicMesh::GetBevelSize() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846626)

<a id="sym-847276"></a>

## UAvaShapeCubeDynamicMesh::GetSegmentSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 79 · prototype

```
FVector UAvaShapeCubeDynamicMesh::GetSegmentSize() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846627)

<a id="sym-847277"></a>

## UAvaShapeCubeDynamicMesh::GetScaleSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 80 · prototype

```
FVector UAvaShapeCubeDynamicMesh::GetScaleSize() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846628)

<a id="sym-847278"></a>

## UAvaShapeCubeDynamicMesh::CreateBevelCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 82 · prototype

```
void UAvaShapeCubeDynamicMesh::CreateBevelCorner(FAvaShapeMesh & InMesh,const FVector & CornerStartLoc,const FVector & CornerEndLoc,const FVector & StartNormal,int32 PrevStartIdx,int32 PrevEndIdx,const FVector & BevelSize,const FVector & Scale,const FVector & CornerStartVtxLoc,const FVector & CornerEndVtxLoc)
```

[Разбор связанной реализации](symbols-0847.md#sym-846629)

<a id="sym-847279"></a>

## UAvaShapeCubeDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 85 · prototype

```
void UAvaShapeCubeDynamicMesh::RegisterMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846618)

<a id="sym-847280"></a>

## UAvaShapeCubeDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 86 · prototype

```
bool UAvaShapeCubeDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846619)

<a id="sym-847281"></a>

## UAvaShapeCubeDynamicMesh::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 87 · prototype

```
void UAvaShapeCubeDynamicMesh::OnSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846620)

<a id="sym-847282"></a>

## UAvaShapeCubeDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 88 · prototype

```
bool UAvaShapeCubeDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846621)

<a id="sym-847283"></a>

## UAvaShapeCubeDynamicMesh::GenerateBottomMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 90 · prototype

```
bool UAvaShapeCubeDynamicMesh::GenerateBottomMeshSections(FAvaShapeMesh & BottomMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846630)

<a id="sym-847284"></a>

## UAvaShapeCubeDynamicMesh::GenerateTopMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 92 · prototype

```
bool UAvaShapeCubeDynamicMesh::GenerateTopMeshSections(FAvaShapeMesh & TopMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846631)

<a id="sym-847285"></a>

## UAvaShapeCubeDynamicMesh::GenerateFrontMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 94 · prototype

```
bool UAvaShapeCubeDynamicMesh::GenerateFrontMeshSections(FAvaShapeMesh & FrontMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846632)

<a id="sym-847286"></a>

## UAvaShapeCubeDynamicMesh::GenerateBackMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 96 · prototype

```
bool UAvaShapeCubeDynamicMesh::GenerateBackMeshSections(FAvaShapeMesh & BackMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846633)

<a id="sym-847287"></a>

## UAvaShapeCubeDynamicMesh::GenerateLeftMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 98 · prototype

```
bool UAvaShapeCubeDynamicMesh::GenerateLeftMeshSections(FAvaShapeMesh & LeftMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846634)

<a id="sym-847288"></a>

## UAvaShapeCubeDynamicMesh::GenerateRightMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 100 · prototype

```
bool UAvaShapeCubeDynamicMesh::GenerateRightMeshSections(FAvaShapeMesh & RightMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846635)

<a id="sym-847289"></a>

## UAvaShapeCubeDynamicMesh::CreateFaceUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 102 · prototype

```
bool UAvaShapeCubeDynamicMesh::CreateFaceUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InUseParams,FRotator ProjectionDirection,FVector2D UVScale,FVector2D UVOffset)
```

[Разбор связанной реализации](symbols-0847.md#sym-846636)

<a id="sym-847290"></a>

## UAvaShapeCubeDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 104 · prototype

```
bool UAvaShapeCubeDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846638)

<a id="sym-847291"></a>

## UAvaShapeCubeDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeCubeDynMesh.h, строка 106 · prototype

```
bool UAvaShapeCubeDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846637)

<a id="sym-847292"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMaskEnabledDelegate,AActor *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FMaskEnabledDelegate,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-847293"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMaskDisabledDelegate,AActor *)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FMaskDisabledDelegate,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-847294"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMaskVisibilityDelegate,const UWorld *,bool)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FMaskVisibilityDelegate,const UWorld *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-847295"></a>

## UAvaShapeDynamicMeshBase::UAvaShapeDynamicMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 57 · function

```
UAvaShapeDynamicMeshBase::UAvaShapeDynamicMeshBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 57–59

```
58 Инициализирует — : UAvaShapeDynamicMeshBase(FLinearColor::White)
59 Пустое тело функции.
```

<a id="sym-847296"></a>

## UAvaShapeDynamicMeshBase::UAvaShapeDynamicMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 61 · prototype

```
UAvaShapeDynamicMeshBase::UAvaShapeDynamicMeshBase(const FLinearColor & InVertexColor=FLinearColor::White,float InUniformScaledSize=1.f,bool bInAllowEditSize=true)
```

[Разбор связанной реализации](symbols-0847.md#sym-846641)

<a id="sym-847297"></a>

## UAvaShapeDynamicMeshBase::GetShapeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 65 · prototype

```
AAvaShapeActor * UAvaShapeDynamicMeshBase::GetShapeActor() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846665)

Комментарий исходника

```
Converts the Outer of this object to a AAvaShapeActor.
```

<a id="sym-847298"></a>

## UAvaShapeDynamicMeshBase::GetShapeMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 68 · prototype

```
UDynamicMeshComponent * UAvaShapeDynamicMeshBase::GetShapeMeshComponent() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846666)

Комментарий исходника

```
Gets the Dynamic Mesh component from the Shape actor, this will load it if its nullptr
```

<a id="sym-847299"></a>

## UAvaShapeDynamicMeshBase::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 71 · prototype

```
const FString & UAvaShapeDynamicMeshBase::GetMeshName() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846667)

Комментарий исходника

```
Get the name of the shape
```

<a id="sym-847300"></a>

## UAvaShapeDynamicMeshBase::GetMeshSectionNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 75 · prototype

```
TArray<FName> UAvaShapeDynamicMeshBase::GetMeshSectionNames() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846776)

Комментарий исходника

```
Returns the name of the sections composing this mesh
```

<a id="sym-847301"></a>

## UAvaShapeDynamicMeshBase::GetAllowEditSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 79 · function

```
bool UAvaShapeDynamicMeshBase::GetAllowEditSize() const
```

AST · строки 79–82

```
81 Возвращает bAllowEditSize
```

<a id="sym-847302"></a>

## UAvaShapeDynamicMeshBase::SetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 85 · function

```
void UAvaShapeDynamicMeshBase::SetSize3D(const FVector & InSize)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-847303"></a>

## UAvaShapeDynamicMeshBase::GetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 88 · function

```
FVector UAvaShapeDynamicMeshBase::GetSize3D() const
```

AST · строки 88–91

```
90 Возвращает FVector::ZeroVector
```

<a id="sym-847304"></a>

## UAvaShapeDynamicMeshBase::SetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 94 · prototype

```
void UAvaShapeDynamicMeshBase::SetSize2D(const FVector2D & InSize2D)
```

[Разбор связанной реализации](symbols-0847.md#sym-846668)

<a id="sym-847305"></a>

## UAvaShapeDynamicMeshBase::GetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 97 · prototype

```
FVector2D UAvaShapeDynamicMeshBase::GetSize2D() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846669)

<a id="sym-847306"></a>

## UAvaShapeDynamicMeshBase::IsMeshSectionVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 101 · prototype

```
bool UAvaShapeDynamicMeshBase::IsMeshSectionVisible(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846670)

Комментарий исходника

```
Checks if a mesh section is currently visible
```

<a id="sym-847307"></a>

## UAvaShapeDynamicMeshBase::SetUsePrimaryMaterialEverywhere

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 105 · prototype

```
void UAvaShapeDynamicMeshBase::SetUsePrimaryMaterialEverywhere(bool bInUse)
```

[Разбор связанной реализации](symbols-0847.md#sym-846671)

Комментарий исходника

```
Set Primary material override
```

<a id="sym-847308"></a>

## UAvaShapeDynamicMeshBase::GetUsePrimaryMaterialEverywhere

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 108 · function

```
bool UAvaShapeDynamicMeshBase::GetUsePrimaryMaterialEverywhere() const
```

AST · строки 108–111

```
110 Возвращает bUsePrimaryMaterialEverywhere
```

<a id="sym-847309"></a>

## UAvaShapeDynamicMeshBase::SetUniformScaledSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 114 · prototype

```
void UAvaShapeDynamicMeshBase::SetUniformScaledSize(float InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846672)

<a id="sym-847310"></a>

## UAvaShapeDynamicMeshBase::GetUniformScaledSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 117 · function

```
float UAvaShapeDynamicMeshBase::GetUniformScaledSize() const
```

AST · строки 117–120

```
119 Возвращает UniformScaledSize
```

<a id="sym-847311"></a>

## UAvaShapeDynamicMeshBase::IsValidMeshIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 124 · prototype

```
bool UAvaShapeDynamicMeshBase::IsValidMeshIndex(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846684)

Комментарий исходника

```
Checks if the mesh section is valid
```

<a id="sym-847312"></a>

## UAvaShapeDynamicMeshBase::SetMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 127 · prototype

```
void UAvaShapeDynamicMeshBase::SetMaterialType(int32 InMeshIndex,EMaterialType InType)
```

[Разбор связанной реализации](symbols-0847.md#sym-846643)

<a id="sym-847313"></a>

## UAvaShapeDynamicMeshBase::GetMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 130 · prototype

```
EMaterialType UAvaShapeDynamicMeshBase::GetMaterialType(int32 InMeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846642)

<a id="sym-847314"></a>

## UAvaShapeDynamicMeshBase::IsMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 132 · prototype

```
bool UAvaShapeDynamicMeshBase::IsMaterialType(int32 MeshIndex,EMaterialType Type)
```

[Разбор связанной реализации](symbols-0847.md#sym-846644)

<a id="sym-847315"></a>

## UAvaShapeDynamicMeshBase::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 136 · prototype

```
UMaterialInterface * UAvaShapeDynamicMeshBase::GetMaterial(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846690)

Комментарий исходника

```
Get the material of a mesh section
```

<a id="sym-847316"></a>

## UAvaShapeDynamicMeshBase::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 140 · prototype

```
void UAvaShapeDynamicMeshBase::SetMaterial(int32 InMeshIndex,UMaterialInterface * InNewMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846685)

Комментарий исходника

```
Set the material of a mesh section
```

<a id="sym-847317"></a>

## UAvaShapeDynamicMeshBase::SetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 144 · prototype

```
void UAvaShapeDynamicMeshBase::SetParametricMaterial(int32 InMeshIndex,const FAvaShapeParametricMaterial & InNewMaterialParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846689)

Комментарий исходника

```
Set parametric material of a section, internal materials are not copied over, only settings
```

<a id="sym-847318"></a>

## UAvaShapeDynamicMeshBase::GetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 148 · prototype

```
const FAvaShapeParametricMaterial & UAvaShapeDynamicMeshBase::GetParametricMaterial(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846687)

Комментарий исходника

```
Get parametric material of a mesh section
```

<a id="sym-847319"></a>

## UAvaShapeDynamicMeshBase::GetParametricMaterialPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 150 · prototype

```
FAvaShapeParametricMaterial * UAvaShapeDynamicMeshBase::GetParametricMaterialPtr(int32 InMeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846688)

<a id="sym-847320"></a>

## UAvaShapeDynamicMeshBase::SetOverridePrimaryUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 154 · prototype

```
void UAvaShapeDynamicMeshBase::SetOverridePrimaryUVParams(int32 InMeshIndex,bool bInOverride)
```

[Разбор связанной реализации](symbols-0847.md#sym-846675)

Комментарий исходника

```
Use custom uv params per mesh section instead of using the primary one
```

<a id="sym-847321"></a>

## UAvaShapeDynamicMeshBase::GetOverridePrimaryUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 157 · prototype

```
bool UAvaShapeDynamicMeshBase::GetOverridePrimaryUVParams(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846676)

<a id="sym-847322"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 160 · prototype

```
void UAvaShapeDynamicMeshBase::SetMaterialUVParams(int32 InMeshIndex,const FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846695)

<a id="sym-847323"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 163 · prototype

```
const FAvaShapeMaterialUVParameters & UAvaShapeDynamicMeshBase::GetMaterialUVParams(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846692)

<a id="sym-847324"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVParamsPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 165 · prototype

```
FAvaShapeMaterialUVParameters * UAvaShapeDynamicMeshBase::GetMaterialUVParamsPtr(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846694)

<a id="sym-847325"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 169 · prototype

```
EAvaShapeUVMode UAvaShapeDynamicMeshBase::GetMaterialUVMode(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846696)

<a id="sym-847326"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 170 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVMode(int32 MeshIndex,EAvaShapeUVMode InUVMode)
```

[Разбор связанной реализации](symbols-0847.md#sym-846697)

<a id="sym-847327"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVAnchorPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 172 · prototype

```
EAvaAnchors UAvaShapeDynamicMeshBase::GetMaterialUVAnchorPreset(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846698)

<a id="sym-847328"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVAnchorPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 173 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVAnchorPreset(int32 MeshIndex,EAvaAnchors InUVAnchorPreset)
```

[Разбор связанной реализации](symbols-0847.md#sym-846699)

<a id="sym-847329"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 175 · prototype

```
float UAvaShapeDynamicMeshBase::GetMaterialUVRotation(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846700)

<a id="sym-847330"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 176 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVRotation(int32 MeshIndex,float InUVRotation)
```

[Разбор связанной реализации](symbols-0847.md#sym-846701)

<a id="sym-847331"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 178 · prototype

```
const FVector2D & UAvaShapeDynamicMeshBase::GetMaterialUVAnchor(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846702)

<a id="sym-847332"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 179 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVAnchor(int32 MeshIndex,const FVector2D & InUVAnchor)
```

[Разбор связанной реализации](symbols-0847.md#sym-846703)

<a id="sym-847333"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 181 · prototype

```
const FVector2D & UAvaShapeDynamicMeshBase::GetMaterialUVScale(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846704)

<a id="sym-847334"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 182 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVScale(int32 MeshIndex,const FVector2D & InUVScale)
```

[Разбор связанной реализации](symbols-0847.md#sym-846705)

<a id="sym-847335"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 184 · prototype

```
const FVector2D & UAvaShapeDynamicMeshBase::GetMaterialUVOffset(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846706)

<a id="sym-847336"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 185 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVOffset(int32 MeshIndex,const FVector2D & InUVOffset)
```

[Разбор связанной реализации](symbols-0847.md#sym-846707)

<a id="sym-847337"></a>

## UAvaShapeDynamicMeshBase::GetMaterialHorizontalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 187 · prototype

```
bool UAvaShapeDynamicMeshBase::GetMaterialHorizontalFlip(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846708)

<a id="sym-847338"></a>

## UAvaShapeDynamicMeshBase::SetMaterialHorizontalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 188 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialHorizontalFlip(int32 MeshIndex,bool InHorizontalFlip)
```

[Разбор связанной реализации](symbols-0847.md#sym-846709)

<a id="sym-847339"></a>

## UAvaShapeDynamicMeshBase::GetMaterialVerticalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 190 · prototype

```
bool UAvaShapeDynamicMeshBase::GetMaterialVerticalFlip(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846710)

<a id="sym-847340"></a>

## UAvaShapeDynamicMeshBase::SetMaterialVerticalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 191 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialVerticalFlip(int32 MeshIndex,bool InVerticalFlip)
```

[Разбор связанной реализации](symbols-0847.md#sym-846711)

<a id="sym-847341"></a>

## UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 193 · prototype

```
const FAvaShapeMaterialUVParameters * UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846691)

<a id="sym-847342"></a>

## UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 194 · prototype

```
FAvaShapeMaterialUVParameters * UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846693)

<a id="sym-847343"></a>

## UAvaShapeDynamicMeshBase::HasMeshRegenWorldLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 196 · function

```
bool UAvaShapeDynamicMeshBase::HasMeshRegenWorldLocation() const
```

AST · строки 196–196

```
196 Возвращает bHasNewMeshRegenWorldLocation
```

<a id="sym-847344"></a>

## UAvaShapeDynamicMeshBase::GetMeshRegenWorldLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 197 · function

```
const FVector & UAvaShapeDynamicMeshBase::GetMeshRegenWorldLocation() const
```

Границы Ctags · строки 197–197

```
197 Возвращает MeshRegenWorldLocation
```

<a id="sym-847345"></a>

## UAvaShapeDynamicMeshBase::SetMeshRegenWorldLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 198 · prototype

```
void UAvaShapeDynamicMeshBase::SetMeshRegenWorldLocation(const FVector & NewLocation,bool bImmediateUpdate=false)
```

[Разбор связанной реализации](symbols-0847.md#sym-846746)

<a id="sym-847346"></a>

## UAvaShapeDynamicMeshBase::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 201 · prototype

```
TArray<FAvaSnapPoint> UAvaShapeDynamicMeshBase::GetLocalSnapPoints() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846780)

Комментарий исходника

```
Generate a list of 3d-space snap points for this shape
```

<a id="sym-847347"></a>

## UAvaShapeDynamicMeshBase::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 202 · prototype

```
void UAvaShapeDynamicMeshBase::GetLocalSnapPoints(TArray<FAvaSnapPoint> & Points) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846781)

<a id="sym-847348"></a>

## UAvaShapeDynamicMeshBase::GetTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 204 · prototype

```
FTransform UAvaShapeDynamicMeshBase::GetTransform() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846782)

<a id="sym-847349"></a>

## UAvaShapeDynamicMeshBase::ClearDynamicMeshSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 207 · prototype

```
bool UAvaShapeDynamicMeshBase::ClearDynamicMeshSection(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846783)

Комментарий исходника

```
Clear the dynamic mesh section with a specific index
```

<a id="sym-847350"></a>

## UAvaShapeDynamicMeshBase::ClearDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 210 · prototype

```
bool UAvaShapeDynamicMeshBase::ClearDynamicMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846785)

Комментарий исходника

```
Clear the whole dynamic mesh
```

<a id="sym-847351"></a>

## UAvaShapeDynamicMeshBase::ExportToStaticMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 213 · prototype

```
bool UAvaShapeDynamicMeshBase::ExportToStaticMesh(UStaticMesh * DestinationMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846787)

Комментарий исходника

```
Converts dynamic mesh to static mesh
```

<a id="sym-847352"></a>

## UAvaShapeDynamicMeshBase::GetBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 217 · function

```
void UAvaShapeDynamicMeshBase::GetBounds(FVector & Origin,FVector & BoxExtent,FVector & Pivot) const
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-847353"></a>

## UAvaShapeDynamicMeshBase::OnColorPicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 219 · prototype

```
void UAvaShapeDynamicMeshBase::OnColorPicked(const FAvaColorChangeData & InNewColorData)
```

[Разбор связанной реализации](symbols-0847.md#sym-846788)

<a id="sym-847354"></a>

## UAvaShapeDynamicMeshBase::GetActiveColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 220 · prototype

```
FAvaColorChangeData UAvaShapeDynamicMeshBase::GetActiveColor() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846789)

<a id="sym-847355"></a>

## UAvaShapeDynamicMeshBase::GetMeshesIndexes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 223 · prototype

```
TSet<int32> UAvaShapeDynamicMeshBase::GetMeshesIndexes() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846770)

Комментарий исходника

```
Get the registered meshes indexes
```

<a id="sym-847356"></a>

## UAvaShapeDynamicMeshBase::GetMeshData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 226 · prototype

```
FAvaShapeMeshData * UAvaShapeDynamicMeshBase::GetMeshData(int32 InMeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846768)

Комментарий исходника

```
find a registered mesh and gets a pointer to it
```

<a id="sym-847357"></a>

## UAvaShapeDynamicMeshBase::GetMeshData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 229 · prototype

```
const FAvaShapeMeshData * UAvaShapeDynamicMeshBase::GetMeshData(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846767)

Комментарий исходника

```
find a registered mesh and gets a pointer to it
```

<a id="sym-847358"></a>

## UAvaShapeDynamicMeshBase::GetMeshDatas

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 231 · function

```
const TMap<int32,FAvaShapeMeshData> & UAvaShapeDynamicMeshBase::GetMeshDatas() const
```

Границы Ctags · строки 231–234

```
233 Возвращает MeshDatas
```

<a id="sym-847359"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 237 · prototype

```
bool UAvaShapeDynamicMeshBase::ApplyUVsTransform(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams,FVector2D ShapeSize,FVector2D UVFixOffset,float UVFixRotation=0.f)
```

[Разбор связанной реализации](symbols-0847.md#sym-846755)

Комментарий исходника

```
apply scale, offset, rotation on dynamic mesh section
```

<a id="sym-847360"></a>

## UAvaShapeDynamicMeshBase::SetRunAsync

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 240 · prototype

```
void UAvaShapeDynamicMeshBase::SetRunAsync(bool bInAsync)
```

[Разбор связанной реализации](symbols-0847.md#sym-846757)

Комментарий исходника

```
Set whether mesh update should run async or not
```

<a id="sym-847361"></a>

## UAvaShapeDynamicMeshBase::GetRunAsync

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 241 · function

```
bool UAvaShapeDynamicMeshBase::GetRunAsync() const
```

AST · строки 241–244

```
243 Возвращает bRunAsync
```

<a id="sym-847362"></a>

## UAvaShapeDynamicMeshBase::RefreshParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 247 · prototype

```
void UAvaShapeDynamicMeshBase::RefreshParametricMaterial()
```

[Разбор связанной реализации](symbols-0847.md#sym-846646)

Комментарий исходника

```
Updates parametric material by reapplying parameters
```

<a id="sym-847363"></a>

## UAvaShapeDynamicMeshBase::SetAlignmentSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 250 · prototype

```
bool UAvaShapeDynamicMeshBase::SetAlignmentSize(AActor * InActor,const FVector & InSizeMultiplier)
```

[Разбор связанной реализации](symbols-0847.md#sym-846647)

<a id="sym-847364"></a>

## UAvaShapeDynamicMeshBase::GetAnchorFromNumerics

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 251 · prototype

```
EAvaAnchors UAvaShapeDynamicMeshBase::GetAnchorFromNumerics(const FVector2D & AnchorNumeric)
```

[Разбор связанной реализации](symbols-0847.md#sym-846726)

<a id="sym-847365"></a>

## UAvaShapeDynamicMeshBase::GetNumericsFromAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 252 · prototype

```
FVector2D UAvaShapeDynamicMeshBase::GetNumericsFromAnchor(EAvaAnchors AnchorEnum)
```

[Разбор связанной реализации](symbols-0847.md#sym-846727)

<a id="sym-847366"></a>

## UAvaShapeDynamicMeshBase::OnRegister

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 255 · prototype

```
void UAvaShapeDynamicMeshBase::OnRegister()
```

[Разбор связанной реализации](symbols-0847.md#sym-846648)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-847367"></a>

## UAvaShapeDynamicMeshBase::OnComponentCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 256 · prototype

```
void UAvaShapeDynamicMeshBase::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0847.md#sym-846649)

<a id="sym-847368"></a>

## UAvaShapeDynamicMeshBase::OnComponentDestroyed

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 257 · prototype

```
void UAvaShapeDynamicMeshBase::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0847.md#sym-846651)

<a id="sym-847369"></a>

## UAvaShapeDynamicMeshBase::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 261 · prototype

```
void UAvaShapeDynamicMeshBase::PostLoad()
```

[Разбор связанной реализации](symbols-0847.md#sym-846650)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-847370"></a>

## UAvaShapeDynamicMeshBase::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 263 · prototype

```
void UAvaShapeDynamicMeshBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846734)

<a id="sym-847371"></a>

## UAvaShapeDynamicMeshBase::PostEditChangeChainProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 264 · prototype

```
void UAvaShapeDynamicMeshBase::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846735)

<a id="sym-847372"></a>

## UAvaShapeDynamicMeshBase::PreEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 265 · prototype

```
void UAvaShapeDynamicMeshBase::PreEditUndo()
```

[Разбор связанной реализации](symbols-0847.md#sym-846737)

<a id="sym-847373"></a>

## UAvaShapeDynamicMeshBase::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 266 · prototype

```
void UAvaShapeDynamicMeshBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0847.md#sym-846738)

<a id="sym-847374"></a>

## UAvaShapeDynamicMeshBase::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 267 · prototype

```
void UAvaShapeDynamicMeshBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0847.md#sym-846740)

<a id="sym-847375"></a>

## UAvaShapeDynamicMeshBase::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 268 · prototype

```
void UAvaShapeDynamicMeshBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0847.md#sym-846741)

<a id="sym-847376"></a>

## UAvaShapeDynamicMeshBase::OnAssetDropped

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 272 · prototype

```
void UAvaShapeDynamicMeshBase::OnAssetDropped(UObject * DroppedObj,AActor * TargetActor)
```

[Разбор связанной реализации](symbols-0847.md#sym-846739)

Комментарий исходника

```
triggers when we drop an asset (material) onto our actor
```

<a id="sym-847377"></a>

## UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 276 · prototype

```
void UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation(const UAvaGizmoComponent * InGizmoComponent,const bool bShowAsGizmo)
```

[Разбор связанной реализации](symbols-0847.md#sym-846652)

Комментарий исходника

```
~Begin IAvaGizmoObjectInterface
```

<a id="sym-847378"></a>

## UAvaShapeDynamicMeshBase::GetMeshUpdateStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 279 · function

```
EAvaDynamicMeshUpdateState UAvaShapeDynamicMeshBase::GetMeshUpdateStatus() const
```

AST · строки 279–279

```
279 Возвращает MeshUpdateStatus
```

<a id="sym-847379"></a>

## UAvaShapeDynamicMeshBase::IsMeshSizeValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 282 · prototype

```
bool UAvaShapeDynamicMeshBase::IsMeshSizeValid() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846677)

Комментарий исходника

```
Checks if shape size is render-able and not minimal
```

<a id="sym-847380"></a>

## UAvaShapeDynamicMeshBase::MarkAllMeshesDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 285 · prototype

```
void UAvaShapeDynamicMeshBase::MarkAllMeshesDirty()
```

[Разбор связанной реализации](symbols-0847.md#sym-846773)

Комментарий исходника

```
Flag all mesh sections dirty to regenerate them
```

<a id="sym-847381"></a>

## UAvaShapeDynamicMeshBase::MarkVerticesDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 288 · prototype

```
void UAvaShapeDynamicMeshBase::MarkVerticesDirty()
```

[Разбор связанной реализации](symbols-0847.md#sym-846774)

Комментарий исходника

```
Only update vertices from mesh
```

<a id="sym-847382"></a>

## UAvaShapeDynamicMeshBase::SetupMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 291 · prototype

```
void UAvaShapeDynamicMeshBase::SetupMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846645)

Комментарий исходника

```
Register all meshes once, calls RegisterMeshes()
```

<a id="sym-847383"></a>

## UAvaShapeDynamicMeshBase::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 294 · function

```
void UAvaShapeDynamicMeshBase::RegisterMeshes()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-847384"></a>

## UAvaShapeDynamicMeshBase::RegisterMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 297 · prototype

```
bool UAvaShapeDynamicMeshBase::RegisterMesh(FAvaShapeMeshData & NewMeshData)
```

[Разбор связанной реализации](symbols-0847.md#sym-846766)

Комментарий исходника

```
Call to register meshes used for this shape, call this inside RegisterMeshes()
```

<a id="sym-847385"></a>

## UAvaShapeDynamicMeshBase::OnRegisteredMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 300 · function

```
void UAvaShapeDynamicMeshBase::OnRegisteredMesh(int32 MeshIndex)
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-847386"></a>

## UAvaShapeDynamicMeshBase::OnRegisteredMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 303 · function

```
void UAvaShapeDynamicMeshBase::OnRegisteredMeshes()
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-847387"></a>

## UAvaShapeDynamicMeshBase::IsMeshDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 306 · prototype

```
bool UAvaShapeDynamicMeshBase::IsMeshDirty(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846771)

Комментарий исходника

```
Returns whether the mesh is dirty, called before creating mesh if visible
```

<a id="sym-847388"></a>

## UAvaShapeDynamicMeshBase::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 309 · prototype

```
bool UAvaShapeDynamicMeshBase::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846769)

Комментарий исходника

```
override this in child classes, called before creating mesh if visible
```

<a id="sym-847389"></a>

## UAvaShapeDynamicMeshBase::GetMeshSectionName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 312 · prototype

```
FName UAvaShapeDynamicMeshBase::GetMeshSectionName(int32 InMeshIndex) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846775)

Комментарий исходника

```
Returns the name of the mesh
```

<a id="sym-847390"></a>

## UAvaShapeDynamicMeshBase::GetMeshDataMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 315 · prototype

```
const TArray<UMaterialInterface * > UAvaShapeDynamicMeshBase::GetMeshDataMaterials()
```

[Разбор связанной реализации](symbols-0847.md#sym-846777)

Комментарий исходника

```
Returns the materials used by every mesh
```

<a id="sym-847391"></a>

## UAvaShapeDynamicMeshBase::IsDynamicMeshInitialized

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 318 · prototype

```
bool UAvaShapeDynamicMeshBase::IsDynamicMeshInitialized() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846722)

Комментарий исходника

```
Checks to see if attributes are initialized and mesh is ready
```

<a id="sym-847392"></a>

## UAvaShapeDynamicMeshBase::InitializeDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 321 · prototype

```
void UAvaShapeDynamicMeshBase::InitializeDynamicMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846778)

Комментарий исходника

```
Clears everything and reinitialize the DM to use it properly
```

<a id="sym-847393"></a>

## UAvaShapeDynamicMeshBase::SetMaterialDirect

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 323 · prototype

```
bool UAvaShapeDynamicMeshBase::SetMaterialDirect(int32 MeshIndex,UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846686)

<a id="sym-847394"></a>

## UAvaShapeDynamicMeshBase::OnMeshUpdateFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 326 · prototype

```
void UAvaShapeDynamicMeshBase::OnMeshUpdateFinished()
```

[Разбор связанной реализации](symbols-0847.md#sym-846680)

Комментарий исходника

```
called once the mesh is done updating
```

<a id="sym-847395"></a>

## UAvaShapeDynamicMeshBase::OnPixelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 329 · function

```
void UAvaShapeDynamicMeshBase::OnPixelSizeChanged()
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-847396"></a>

## UAvaShapeDynamicMeshBase::OnMeshChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 331 · prototype

```
void UAvaShapeDynamicMeshBase::OnMeshChanged(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846717)

<a id="sym-847397"></a>

## UAvaShapeDynamicMeshBase::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 332 · prototype

```
void UAvaShapeDynamicMeshBase::OnMaterialChanged(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846718)

<a id="sym-847398"></a>

## UAvaShapeDynamicMeshBase::OnMaterialTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 333 · prototype

```
void UAvaShapeDynamicMeshBase::OnMaterialTypeChanged(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846719)

<a id="sym-847399"></a>

## UAvaShapeDynamicMeshBase::OnParametricMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 334 · prototype

```
void UAvaShapeDynamicMeshBase::OnParametricMaterialChanged(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846720)

<a id="sym-847400"></a>

## UAvaShapeDynamicMeshBase::OnUVParamsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 335 · prototype

```
void UAvaShapeDynamicMeshBase::OnUVParamsChanged(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846715)

<a id="sym-847401"></a>

## UAvaShapeDynamicMeshBase::OnUsesPrimaryUVParamsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 336 · prototype

```
void UAvaShapeDynamicMeshBase::OnUsesPrimaryUVParamsChanged(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846716)

<a id="sym-847402"></a>

## UAvaShapeDynamicMeshBase::OnMeshSectionUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 338 · prototype

```
bool UAvaShapeDynamicMeshBase::OnMeshSectionUpdated(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846725)

<a id="sym-847403"></a>

## UAvaShapeDynamicMeshBase::OnScaledSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 341 · function

```
void UAvaShapeDynamicMeshBase::OnScaledSizeChanged()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-847404"></a>

## UAvaShapeDynamicMeshBase::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 344 · function

```
void UAvaShapeDynamicMeshBase::OnSizeChanged()
```

AST · строки 344–344

```
344 Пустое тело функции.
```

<a id="sym-847405"></a>

## UAvaShapeDynamicMeshBase::ClearMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 347 · prototype

```
bool UAvaShapeDynamicMeshBase::ClearMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846721)

Комментарий исходника

```
Clears the mesh sections that are dirty
```

<a id="sym-847406"></a>

## UAvaShapeDynamicMeshBase::UpdateVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 350 · prototype

```
void UAvaShapeDynamicMeshBase::UpdateVertices()
```

[Разбор связанной реализации](symbols-0847.md#sym-846724)

Комментарий исходника

```
Special case when the mesh is scaled, rather than reconfigured.
```

<a id="sym-847407"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsManually

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 353 · prototype

```
bool UAvaShapeDynamicMeshBase::ApplyUVsManually(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846747)

Комментарий исходника

```
sets the uvs manually on a dynamic mesh section
```

<a id="sym-847408"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 356 · prototype

```
bool UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection(FAvaShapeMesh & InMesh,FRotator PlaneRotation,FVector2D PlaneSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846749)

Комментарий исходника

```
apply a planar projection on a dynamic mesh section
```

<a id="sym-847409"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 359 · prototype

```
bool UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection(FAvaShapeMesh & InMesh,FRotator BoxRotation,FVector BoxSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846752)

Комментарий исходника

```
apply a box projection on a dynamic mesh section
```

<a id="sym-847410"></a>

## UAvaShapeDynamicMeshBase::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 362 · prototype

```
bool UAvaShapeDynamicMeshBase::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846764)

Комментарий исходника

```
override this in child classes when you create UV for a specific mesh
```

<a id="sym-847411"></a>

## UAvaShapeDynamicMeshBase::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 365 · function

```
bool UAvaShapeDynamicMeshBase::CreateMesh(FAvaShapeMesh & InMesh)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–365

```
365 Возвращает true
```

<a id="sym-847412"></a>

## UAvaShapeDynamicMeshBase::HasSameTopology

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 368 · prototype

```
bool UAvaShapeDynamicMeshBase::HasSameTopology(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846728)

Комментарий исходника

```
checks whether the topology of the mesh has changed (different vertices count and different triangles count than current)
```

<a id="sym-847413"></a>

## UAvaShapeDynamicMeshBase::CreateDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 371 · prototype

```
bool UAvaShapeDynamicMeshBase::CreateDynamicMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846729)

Комментарий исходника

```
Creates a section in the dynamic mesh component
```

<a id="sym-847414"></a>

## UAvaShapeDynamicMeshBase::UpdateDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 374 · prototype

```
bool UAvaShapeDynamicMeshBase::UpdateDynamicMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846731)

Комментарий исходника

```
Updates a section in the dynamic mesh component
```

<a id="sym-847415"></a>

## UAvaShapeDynamicMeshBase::InvalidateSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 377 · prototype

```
void UAvaShapeDynamicMeshBase::InvalidateSection(bool & bInvalidatedSection,bool bRequireUpdate=true)
```

[Разбор связанной реализации](symbols-0847.md#sym-846765)

Комментарий исходника

```
Invalidates a section and runs the mesh update if necessary
```

<a id="sym-847416"></a>

## UAvaShapeDynamicMeshBase::MarkMeshDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 380 · prototype

```
void UAvaShapeDynamicMeshBase::MarkMeshDirty(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846772)

Комментарий исходника

```
Flag a mesh section dirty to regenerate it
```

<a id="sym-847417"></a>

## UAvaShapeDynamicMeshBase::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 386 · function

```
bool UAvaShapeDynamicMeshBase::CanUpdateMeshInAnyThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–389

```
388 Возвращает false
```

<a id="sym-847418"></a>

## UAvaShapeDynamicMeshBase::UpdateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 397 · prototype

```
void UAvaShapeDynamicMeshBase::UpdateMesh(const FMeshUpdateContext & InUpdateContext)
```

[Разбор связанной реализации](symbols-0847.md#sym-846656)

Комментарий исходника

```
Takes all dirty flags, regenerate whatever is needed and updates the DMC, called by RunUpdate or RequireUpdate
```

<a id="sym-847419"></a>

## UAvaShapeDynamicMeshBase::OffsetActorToAlign

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 400 · prototype

```
void UAvaShapeDynamicMeshBase::OffsetActorToAlign()
```

[Разбор связанной реализации](symbols-0847.md#sym-846657)

Комментарий исходника

```
Offsets actor to account for the mesh generated location
```

<a id="sym-847420"></a>

## UAvaShapeDynamicMeshBase::PreUpdateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 403 · prototype

```
void UAvaShapeDynamicMeshBase::PreUpdateMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846658)

Комментарий исходника

```
Part of update flow that can only be performed safely on the game thread. Should be called before UpdateMesh_AnyThread
```

<a id="sym-847421"></a>

## UAvaShapeDynamicMeshBase::PostUpdateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 406 · prototype

```
void UAvaShapeDynamicMeshBase::PostUpdateMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846659)

Комментарий исходника

```
Part of update flow that can only be performed safely on the game thread. Should be called after UpdateMesh_AnyThread
```

<a id="sym-847422"></a>

## UAvaShapeDynamicMeshBase::ApplyMeshSectionChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 409 · prototype

```
void UAvaShapeDynamicMeshBase::ApplyMeshSectionChanges()
```

[Разбор связанной реализации](symbols-0847.md#sym-846661)

Комментарий исходника

```
Pushed mesh section data updates to dynamic mesh and creates/updates geometry data
```

<a id="sym-847423"></a>

## UAvaShapeDynamicMeshBase::RequestUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 412 · prototype

```
void UAvaShapeDynamicMeshBase::RequestUpdate()
```

[Разбор связанной реализации](symbols-0847.md#sym-846664)

Комментарий исходника

```
runs the update for this mesh, async by default
```

<a id="sym-847424"></a>

## UAvaShapeDynamicMeshBase::CheckMaterialSlotChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 415 · prototype

```
bool UAvaShapeDynamicMeshBase::CheckMaterialSlotChanges()
```

[Разбор связанной реализации](symbols-0847.md#sym-846742)

Комментарий исходника

```
used to check for material changes in slot of DMC to match with our current material settings
```

<a id="sym-847425"></a>

## UAvaShapeDynamicMeshBase::SetShapeComponentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 418 · prototype

```
void UAvaShapeDynamicMeshBase::SetShapeComponentMaterial(int32 InMaterialIndex,UMaterialInterface * InNewMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846743)

Комментарий исходника

```
Changes the material on the shape component and keeps the MDI up to date.
```

<a id="sym-847426"></a>

## UAvaShapeDynamicMeshBase::ScaleVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 421 · prototype

```
void UAvaShapeDynamicMeshBase::ScaleVertices(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0847.md#sym-846744)

Комментарий исходника

```
Scale the vertices on all sections of the mesh
```

<a id="sym-847427"></a>

## UAvaShapeDynamicMeshBase::ScaleVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 422 · prototype

```
void UAvaShapeDynamicMeshBase::ScaleVertices(const FVector2D & InScale)
```

[Разбор связанной реализации](symbols-0847.md#sym-846745)

<a id="sym-847428"></a>

## UAvaShapeDynamicMeshBase::GetTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 448 · prototype

```
FTSTicker & UAvaShapeDynamicMeshBase::GetTicker() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846682)

Комментарий исходника

```
Gets the ticker to use for shapes
```

<a id="sym-847429"></a>

## UAvaShapeDynamicMeshBase::GetMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 450 · prototype

```
FAvaShapeMesh * UAvaShapeDynamicMeshBase::GetMesh(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846683)

<a id="sym-847430"></a>

## UAvaShapeDynamicMeshBase::MarkMeshRenderStateDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 453 · prototype

```
void UAvaShapeDynamicMeshBase::MarkMeshRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846790)

Комментарий исходника

```
Update render state (materials)
```

<a id="sym-847431"></a>

## UAvaShapeDynamicMeshBase::GenerateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 456 · prototype

```
bool UAvaShapeDynamicMeshBase::GenerateMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846678)

Комментарий исходника

```
Generates the dirty mesh sections
```

<a id="sym-847432"></a>

## UAvaShapeDynamicMeshBase::GenerateUV

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 459 · prototype

```
bool UAvaShapeDynamicMeshBase::GenerateUV()
```

[Разбор связанной реализации](symbols-0847.md#sym-846679)

Комментарий исходника

```
Generates the uvs for the mesh (all sections)
```

<a id="sym-847433"></a>

## UAvaShapeDynamicMeshBase::GenerateTangents

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 462 · prototype

```
bool UAvaShapeDynamicMeshBase::GenerateTangents()
```

[Разбор связанной реализации](symbols-0847.md#sym-846712)

Комментарий исходника

```
Generates the tangents for the mesh (all sections)
```

<a id="sym-847434"></a>

## UAvaShapeDynamicMeshBase::GenerateNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 465 · prototype

```
bool UAvaShapeDynamicMeshBase::GenerateNormals()
```

[Разбор связанной реализации](symbols-0847.md#sym-846714)

Комментарий исходника

```
Generates the normals for the mesh (all sections), needs the uv set on the mesh
```

<a id="sym-847435"></a>

## UAvaShapeDynamicMeshBase::RunUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 468 · prototype

```
void UAvaShapeDynamicMeshBase::RunUpdate()
```

[Разбор связанной реализации](symbols-0847.md#sym-846662)

Комментарий исходника

```
runs the update for this mesh only if it's required (mesh is not up to date)
```

<a id="sym-847436"></a>

## UAvaShapeDynamicMeshBase::RestoreCachedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 471 · prototype

```
void UAvaShapeDynamicMeshBase::RestoreCachedMesh(bool bInReset)
```

[Разбор связанной реализации](symbols-0847.md#sym-846760)

Комментарий исходника

```
Restore the existing saved cached mesh on the component
```

<a id="sym-847437"></a>

## UAvaShapeDynamicMeshBase::SaveCachedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 474 · prototype

```
void UAvaShapeDynamicMeshBase::SaveCachedMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846762)

Комментарий исходника

```
Save the existing component mesh into a saved cached mesh
```

<a id="sym-847438"></a>

## UAvaShapeDynamicMeshBase::OnUsePrimaryMaterialEverywhereChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 477 · prototype

```
void UAvaShapeDynamicMeshBase::OnUsePrimaryMaterialEverywhereChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846673)

Комментарий исходника

```
Apply primary material everywhere
```

<a id="sym-847439"></a>

## UAvaShapeDynamicMeshBase::OnMeshTransformChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 479 · prototype

```
void UAvaShapeDynamicMeshBase::OnMeshTransformChanged(USceneComponent * InComponent,EUpdateTransformFlags InTransformFlags,ETeleportType InTeleport)
```

[Разбор связанной реализации](symbols-0847.md#sym-846674)

<a id="sym-847440"></a>

## UAvaShapeDynamicMeshBase::OnParametricMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 482 · prototype

```
void UAvaShapeDynamicMeshBase::OnParametricMaterialChanged(const FAvaShapeParametricMaterial & InMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846758)

Комментарий исходника

```
When a parametric material is updated, eg: opaque -> translucent
```

<a id="sym-847441"></a>

## UAvaShapeDynamicMeshBase::OnParametricMaterialParameterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeDynMeshBase.h, строка 485 · prototype

```
void UAvaShapeDynamicMeshBase::OnParametricMaterialParameterChanged(const FAvaShapeParametricMaterial & InMaterial)
```

[Разбор связанной реализации](symbols-0847.md#sym-846759)

Комментарий исходника

```
When a parametric material parameter is updated
```

<a id="sym-847442"></a>

## UAvaShapeEllipseDynamicMesh::UAvaShapeEllipseDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 20 · function

```
UAvaShapeEllipseDynamicMesh::UAvaShapeEllipseDynamicMesh()
```

AST · строки 20–22

```
21 Инициализирует — : UAvaShapeEllipseDynamicMesh(FVector2D(50.f, 50.f))
22 Пустое тело функции.
```

<a id="sym-847443"></a>

## UAvaShapeEllipseDynamicMesh::UAvaShapeEllipseDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 24 · function

```
UAvaShapeEllipseDynamicMesh::UAvaShapeEllipseDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,uint8 InNumSides=64,float InAngleDegree=360.f,float InStartDegree=0.f)
```

AST · строки 24–32

```
26 Инициализирует — : UAvaShape2DDynMeshBase(Size2D, InVertexColor) , NumSides(InNumSides) , AngleDegree(InAngleDegree) , StartDegree(InStartDegree)
31 Записывает в bDoNotRecenterVertices значение true
```

<a id="sym-847444"></a>

## UAvaShapeEllipseDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 34 · function

```
const FString & UAvaShapeEllipseDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 34–37

```
36 Возвращает MeshName
```

<a id="sym-847445"></a>

## UAvaShapeEllipseDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 39 · prototype

```
void UAvaShapeEllipseDynamicMesh::SetNumSides(uint8 InNumSides)
```

[Разбор связанной реализации](symbols-0847.md#sym-846791)

<a id="sym-847446"></a>

## UAvaShapeEllipseDynamicMesh::GetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 40 · function

```
uint8 UAvaShapeEllipseDynamicMesh::GetNumSides() const
```

AST · строки 40–43

```
42 Возвращает NumSides
```

<a id="sym-847447"></a>

## UAvaShapeEllipseDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 45 · prototype

```
void UAvaShapeEllipseDynamicMesh::SetAngleDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846792)

<a id="sym-847448"></a>

## UAvaShapeEllipseDynamicMesh::GetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 46 · function

```
float UAvaShapeEllipseDynamicMesh::GetAngleDegree() const
```

AST · строки 46–49

```
48 Возвращает AngleDegree
```

<a id="sym-847449"></a>

## UAvaShapeEllipseDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 51 · prototype

```
void UAvaShapeEllipseDynamicMesh::SetStartDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846793)

<a id="sym-847450"></a>

## UAvaShapeEllipseDynamicMesh::GetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 52 · function

```
float UAvaShapeEllipseDynamicMesh::GetStartDegree() const
```

AST · строки 52–55

```
54 Возвращает StartDegree
```

<a id="sym-847451"></a>

## UAvaShapeEllipseDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 60 · prototype

```
void UAvaShapeEllipseDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846794)

<a id="sym-847452"></a>

## UAvaShapeEllipseDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 64 · prototype

```
void UAvaShapeEllipseDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846795)

<a id="sym-847453"></a>

## UAvaShapeEllipseDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 65 · prototype

```
void UAvaShapeEllipseDynamicMesh::OnAngleDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846796)

<a id="sym-847454"></a>

## UAvaShapeEllipseDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 66 · prototype

```
void UAvaShapeEllipseDynamicMesh::OnStartDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846797)

<a id="sym-847455"></a>

## UAvaShapeEllipseDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 68 · prototype

```
bool UAvaShapeEllipseDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846798)

<a id="sym-847456"></a>

## UAvaShapeEllipseDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 69 · prototype

```
bool UAvaShapeEllipseDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846799)

<a id="sym-847457"></a>

## UAvaShapeEllipseDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeEllipseDynMesh.h, строка 70 · prototype

```
bool UAvaShapeEllipseDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846800)

<a id="sym-847458"></a>

## FAvaShapeRoundedCorner::FAvaShapeRoundedCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 26 · function

```
FAvaShapeRoundedCorner::FAvaShapeRoundedCorner()
```

AST · строки 26–28

```
27 Инициализирует — : FAvaShapeRoundedCorner(FVector2D::ZeroVector)
28 Пустое тело функции.
```

<a id="sym-847459"></a>

## FAvaShapeRoundedCorner::FAvaShapeRoundedCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 30 · function

```
FAvaShapeRoundedCorner::FAvaShapeRoundedCorner(const FVector2D & InLocation)
```

AST · строки 30–36

```
32 Записывает в Location значение InLocation
33 Записывает в CornerMetrics значение { 0.f, FVector2D::ZeroVector, FVector2D::ZeroVector, FVector2D::ZeroVector, true, FVector2D::ZeroVector, false }
35 Записывает в Settings значение { 0.f, 0 }
```

<a id="sym-847460"></a>

## UAvaShapeIrregularPolygonDynamicMesh::DoLinesIntersect

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 58 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::DoLinesIntersect(const FVector2D Origin1,const FVector2D End1,const FVector2D Origin2,const FVector2D End2)
```

[Разбор связанной реализации](symbols-0847.md#sym-846804)

<a id="sym-847461"></a>

## UAvaShapeIrregularPolygonDynamicMesh::UAvaShapeIrregularPolygonDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 60 · function

```
UAvaShapeIrregularPolygonDynamicMesh::UAvaShapeIrregularPolygonDynamicMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 60–62

```
61 Инициализирует — : UAvaShapeIrregularPolygonDynamicMesh(FLinearColor::White)
62 Пустое тело функции.
```

<a id="sym-847462"></a>

## UAvaShapeIrregularPolygonDynamicMesh::UAvaShapeIrregularPolygonDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 64 · function

```
UAvaShapeIrregularPolygonDynamicMesh::UAvaShapeIrregularPolygonDynamicMesh(const FLinearColor & InVertexColor)
```

AST · строки 64–69

```
65 Инициализирует — : UAvaShape2DDynMeshBase(FVector2D::Zero(), InVertexColor)
67 Записывает в bDoNotRecenterVertices значение true
68 Записывает в bAllowEditSize значение false
```

<a id="sym-847463"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 71 · function

```
const FString & UAvaShapeIrregularPolygonDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 71–74

```
73 Возвращает MeshName
```

<a id="sym-847464"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 76 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSize(float InBevelSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846825)

<a id="sym-847465"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetGlobalBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 77 · function

```
float UAvaShapeIrregularPolygonDynamicMesh::GetGlobalBevelSize() const
```

AST · строки 77–80

```
79 Возвращает GlobalBevelSize
```

<a id="sym-847466"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 82 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSubdivisions(uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846826)

<a id="sym-847467"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetGlobalBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 83 · function

```
uint8 UAvaShapeIrregularPolygonDynamicMesh::GetGlobalBevelSubdivisions() const
```

AST · строки 83–86

```
85 Возвращает GlobalBevelSubdivisions
```

<a id="sym-847468"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 88 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::SetPoints(const TArray<FVector2D> & InPoints)
```

[Разбор связанной реализации](symbols-0847.md#sym-846817)

<a id="sym-847469"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 89 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::SetPoints(const TArray<FAvaShapeRoundedCorner> & InPoints)
```

[Разбор связанной реализации](symbols-0847.md#sym-846818)

<a id="sym-847470"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 90 · function

```
const TArray<FAvaShapeRoundedCorner> & UAvaShapeIrregularPolygonDynamicMesh::GetPoints() const
```

Границы Ctags · строки 90–93

```
92 Возвращает Points
```

<a id="sym-847471"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 95 · function

```
const FAvaShapeRoundedCorner & UAvaShapeIrregularPolygonDynamicMesh::GetPoint(int32 PointIdx) const
```

Возвращает результат индексирования Points значением PointIdx. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 95–98

```
97 Возвращает Points[PointIdx]
```

<a id="sym-847472"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetNumPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 100 · function

```
int32 UAvaShapeIrregularPolygonDynamicMesh::GetNumPoints() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Points.Num()
```

<a id="sym-847473"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CanAddPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 105 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::CanAddPoint(const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0847.md#sym-846803)

<a id="sym-847474"></a>

## UAvaShapeIrregularPolygonDynamicMesh::AddPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 106 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::AddPoint(const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0847.md#sym-846810)

<a id="sym-847475"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemovePoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 107 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemovePoint(int32 PointIdx)
```

[Разбор связанной реализации](symbols-0847.md#sym-846811)

<a id="sym-847476"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemoveFirstPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 108 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemoveFirstPoint()
```

[Разбор связанной реализации](symbols-0847.md#sym-846812)

<a id="sym-847477"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemoveLastPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 109 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemoveLastPoint()
```

[Разбор связанной реализации](symbols-0847.md#sym-846813)

<a id="sym-847478"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemoveAllPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 110 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemoveAllPoints()
```

[Разбор связанной реализации](symbols-0847.md#sym-846814)

<a id="sym-847479"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RecalculateActorPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 111 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::RecalculateActorPosition()
```

[Разбор связанной реализации](symbols-0847.md#sym-846802)

<a id="sym-847480"></a>

## UAvaShapeIrregularPolygonDynamicMesh::PreEditChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 116 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0847.md#sym-846827)

<a id="sym-847481"></a>

## UAvaShapeIrregularPolygonDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 117 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846828)

<a id="sym-847482"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RecalculateExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 121 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::RecalculateExtent()
```

[Разбор связанной реализации](symbols-0847.md#sym-846801)

<a id="sym-847483"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 123 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::SetLocation(int32 PointIdx,const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0847.md#sym-846819)

<a id="sym-847484"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 124 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::SetBevelSize(int32 PointIdx,float InBevelSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846822)

<a id="sym-847485"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 125 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::SetBevelSubdivisions(int32 PointIdx,uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846823)

<a id="sym-847486"></a>

## UAvaShapeIrregularPolygonDynamicMesh::ShiftPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 127 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::ShiftPoints(const FVector2D & Amount)
```

[Разбор связанной реализации](symbols-0847.md#sym-846824)

<a id="sym-847487"></a>

## UAvaShapeIrregularPolygonDynamicMesh::DoesLineIntersectBorder

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 129 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::DoesLineIntersectBorder(const FVector2D CheckOrigin,const FVector2D CheckEnd) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846805)

<a id="sym-847488"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToAnotherPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 132 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToAnotherPoint(const FVector2D & InPoint,bool bAllowExactlyOneMatch=false) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846806)

Комментарий исходника

```
Checks to see if this point is too near to other points.
```

<a id="sym-847489"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToALine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 133 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToALine(const FVector2D & InPoint) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846807)

<a id="sym-847490"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsLineTooCloseToAPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 134 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsLineTooCloseToAPoint(const FVector2D & Start,const FVector2D & End) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846808)

<a id="sym-847491"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CanBeGenerated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 135 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::CanBeGenerated() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846809)

<a id="sym-847492"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsLocationInsideShape

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 137 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsLocationInsideShape(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-0847.md#sym-846840)

<a id="sym-847493"></a>

## UAvaShapeIrregularPolygonDynamicMesh::BackupPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 139 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::BackupPoints()
```

[Разбор связанной реализации](symbols-0847.md#sym-846815)

<a id="sym-847494"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetMaxBevelSizeForPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 141 · prototype

```
float UAvaShapeIrregularPolygonDynamicMesh::GetMaxBevelSizeForPoint(int32 PointIdx) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846820)

<a id="sym-847495"></a>

## UAvaShapeIrregularPolygonDynamicMesh::BreakSide

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 144 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::BreakSide(int32 InPointIdx)
```

[Разбор связанной реализации](symbols-0847.md#sym-846821)

Комментарий исходника

```
Breaks the line, adding a new point, in between InPointIdx and InPointIdx+1
```

<a id="sym-847496"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RestorePoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 146 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::RestorePoints()
```

[Разбор связанной реализации](symbols-0847.md#sym-846816)

<a id="sym-847497"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CheckNewPointsArray

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 147 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::CheckNewPointsArray()
```

[Разбор связанной реализации](symbols-0847.md#sym-846829)

<a id="sym-847498"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnPointsUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 148 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnPointsUpdated()
```

[Разбор связанной реализации](symbols-0847.md#sym-846830)

<a id="sym-847499"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnLocationsUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 149 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnLocationsUpdated()
```

[Разбор связанной реализации](symbols-0847.md#sym-846831)

<a id="sym-847500"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 150 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846833)

<a id="sym-847501"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 151 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846835)

<a id="sym-847502"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 152 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846838)

<a id="sym-847503"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 153 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846837)

<a id="sym-847504"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnLocationUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 155 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnLocationUpdated(int32 InPointIdx)
```

[Разбор связанной реализации](symbols-0847.md#sym-846832)

<a id="sym-847505"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 156 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged(int32 PointIdx)
```

[Разбор связанной реализации](symbols-0847.md#sym-846834)

<a id="sym-847506"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 157 · prototype

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged(int32 PointIdx)
```

[Разбор связанной реализации](symbols-0847.md#sym-846836)

<a id="sym-847507"></a>

## UAvaShapeIrregularPolygonDynamicMesh::ScreenToWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 159 · prototype

```
FVector UAvaShapeIrregularPolygonDynamicMesh::ScreenToWorld(const FVector2D & ScreenLocation) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846839)

<a id="sym-847508"></a>

## UAvaShapeIrregularPolygonDynamicMesh::ClearMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 161 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::ClearMesh()
```

[Разбор связанной реализации](symbols-0847.md#sym-846841)

<a id="sym-847509"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 162 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846842)

<a id="sym-847510"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.h, строка 163 · prototype

```
bool UAvaShapeIrregularPolygonDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846843)

<a id="sym-847511"></a>

## UAvaShapeLineDynamicMesh::UAvaShapeLineDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 18 · function

```
UAvaShapeLineDynamicMesh::UAvaShapeLineDynamicMesh()
```

AST · строки 18–20

```
19 Инициализирует — : UAvaShapeLineDynamicMesh(FVector2D(50.f, 1.f))
20 Пустое тело функции.
```

<a id="sym-847512"></a>

## UAvaShapeLineDynamicMesh::UAvaShapeLineDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 22 · function

```
UAvaShapeLineDynamicMesh::UAvaShapeLineDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,float InBevelSize=0.f,uint8 InBevelSubdivisions=0,float InLineWidth=5.f)
```

AST · строки 22–29

```
24 Инициализирует — : UAvaShapeRoundedPolygonDynamicMesh(Size2D, InVertexColor, InBevelSize, InBevelSubdivisions) , LineWidth(InLineWidth) , Vector(FVector2D(50.f, 0.f))
28 Записывает в bAllowEditSize значение false
```

<a id="sym-847513"></a>

## UAvaShapeLineDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 31 · function

```
const FString & UAvaShapeLineDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 31–34

```
33 Возвращает MeshName
```

<a id="sym-847514"></a>

## UAvaShapeLineDynamicMesh::SetLineWidth

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 36 · prototype

```
void UAvaShapeLineDynamicMesh::SetLineWidth(float InLineWidth)
```

[Разбор связанной реализации](symbols-0847.md#sym-846844)

<a id="sym-847515"></a>

## UAvaShapeLineDynamicMesh::GetLineWidth

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 37 · function

```
float UAvaShapeLineDynamicMesh::GetLineWidth() const
```

AST · строки 37–40

```
39 Возвращает LineWidth
```

<a id="sym-847516"></a>

## UAvaShapeLineDynamicMesh::SetVector

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 42 · prototype

```
void UAvaShapeLineDynamicMesh::SetVector(const FVector2D & InVector)
```

[Разбор связанной реализации](symbols-0847.md#sym-846845)

<a id="sym-847517"></a>

## UAvaShapeLineDynamicMesh::GetVector

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 43 · function

```
const FVector2D & UAvaShapeLineDynamicMesh::GetVector() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Vector
```

<a id="sym-847518"></a>

## UAvaShapeLineDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 51 · prototype

```
void UAvaShapeLineDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846853)

<a id="sym-847519"></a>

## UAvaShapeLineDynamicMesh::OnLineWidthChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 55 · prototype

```
void UAvaShapeLineDynamicMesh::OnLineWidthChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846848)

<a id="sym-847520"></a>

## UAvaShapeLineDynamicMesh::OnVectorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 56 · prototype

```
void UAvaShapeLineDynamicMesh::OnVectorChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846849)

<a id="sym-847521"></a>

## UAvaShapeLineDynamicMesh::UpdateExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 58 · prototype

```
void UAvaShapeLineDynamicMesh::UpdateExtent()
```

[Разбор связанной реализации](symbols-0847.md#sym-846850)

<a id="sym-847522"></a>

## UAvaShapeLineDynamicMesh::GenerateLineVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 60 · prototype

```
TArray<FVector2D> UAvaShapeLineDynamicMesh::GenerateLineVertices() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846851)

<a id="sym-847523"></a>

## UAvaShapeLineDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 62 · prototype

```
bool UAvaShapeLineDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846852)

<a id="sym-847524"></a>

## UAvaShapeLineDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 63 · prototype

```
void UAvaShapeLineDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

[Разбор связанной реализации](symbols-0847.md#sym-846846)

<a id="sym-847525"></a>

## UAvaShapeLineDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeLineDynMesh.h, строка 64 · prototype

```
bool UAvaShapeLineDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846847)

<a id="sym-847526"></a>

## UAvaShapeNGonDynamicMesh::UAvaShapeNGonDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 20 · function

```
UAvaShapeNGonDynamicMesh::UAvaShapeNGonDynamicMesh()
```

AST · строки 20–22

```
21 Инициализирует — : UAvaShapeNGonDynamicMesh(FVector2D(50.f, 50.f))
22 Пустое тело функции.
```

<a id="sym-847527"></a>

## UAvaShapeNGonDynamicMesh::UAvaShapeNGonDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 24 · function

```
UAvaShapeNGonDynamicMesh::UAvaShapeNGonDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,float InBevelSize=0.f,uint8 InBevelSubdivisions=0,uint8 InNumSides=5)
```

AST · строки 24–28

```
26 Инициализирует — : UAvaShapeRoundedPolygonDynamicMesh(Size2D, InVertexColor, InBevelSize, InBevelSubdivisions) , NumSides(InNumSides)
28 Пустое тело функции.
```

<a id="sym-847528"></a>

## UAvaShapeNGonDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 30 · function

```
const FString & UAvaShapeNGonDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 30–33

```
32 Возвращает MeshName
```

<a id="sym-847529"></a>

## UAvaShapeNGonDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 35 · prototype

```
void UAvaShapeNGonDynamicMesh::SetNumSides(uint8 InNumSides)
```

[Разбор связанной реализации](symbols-0847.md#sym-846854)

<a id="sym-847530"></a>

## UAvaShapeNGonDynamicMesh::GetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 36 · function

```
uint8 UAvaShapeNGonDynamicMesh::GetNumSides() const
```

AST · строки 36–39

```
38 Возвращает NumSides
```

<a id="sym-847531"></a>

## UAvaShapeNGonDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 44 · prototype

```
void UAvaShapeNGonDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846855)

<a id="sym-847532"></a>

## UAvaShapeNGonDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 48 · prototype

```
void UAvaShapeNGonDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846856)

<a id="sym-847533"></a>

## UAvaShapeNGonDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 49 · prototype

```
void UAvaShapeNGonDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

[Разбор связанной реализации](symbols-0847.md#sym-846857)

<a id="sym-847534"></a>

## UAvaShapeNGonDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeNGonDynMesh.h, строка 50 · prototype

```
bool UAvaShapeNGonDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846858)

<a id="sym-847535"></a>

## FAvaShapeRectangleCornerSettings::IsBeveled

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 13 · function

```
bool FAvaShapeRectangleCornerSettings::IsBeveled() const
```

AST · строки 13–16

```
15 Возвращает Type != EAvaShapeCornerType::Point && BevelSize > 0.f
```

<a id="sym-847536"></a>

## UAvaShapeRectangleDynamicMesh::UAvaShapeRectangleDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 44 · function

```
UAvaShapeRectangleDynamicMesh::UAvaShapeRectangleDynamicMesh()
```

AST · строки 44–46

```
45 Инициализирует — : UAvaShapeRectangleDynamicMesh(FVector2D(50.f, 50.f))
46 Пустое тело функции.
```

<a id="sym-847537"></a>

## UAvaShapeRectangleDynamicMesh::UAvaShapeRectangleDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 48 · function

```
UAvaShapeRectangleDynamicMesh::UAvaShapeRectangleDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White)
```

AST · строки 48–50

```
49 Инициализирует — : UAvaShape2DDynMeshBase(Size2D, InVertexColor)
50 Пустое тело функции.
```

<a id="sym-847538"></a>

## UAvaShapeRectangleDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 52 · function

```
const FString & UAvaShapeRectangleDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 52–55

```
54 Возвращает MeshName
```

<a id="sym-847539"></a>

## UAvaShapeRectangleDynamicMesh::SetHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 57 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetHorizontalAlignment(EAvaHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-0847.md#sym-846859)

<a id="sym-847540"></a>

## UAvaShapeRectangleDynamicMesh::GetHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 58 · function

```
EAvaHorizontalAlignment UAvaShapeRectangleDynamicMesh::GetHorizontalAlignment() const
```

AST · строки 58–61

```
60 Возвращает HorizontalAlignment
```

<a id="sym-847541"></a>

## UAvaShapeRectangleDynamicMesh::SetVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 63 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetVerticalAlignment(EAvaVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-0847.md#sym-846860)

<a id="sym-847542"></a>

## UAvaShapeRectangleDynamicMesh::GetVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 64 · function

```
EAvaVerticalAlignment UAvaShapeRectangleDynamicMesh::GetVerticalAlignment() const
```

AST · строки 64–67

```
66 Возвращает VerticalAlignment
```

<a id="sym-847543"></a>

## UAvaShapeRectangleDynamicMesh::SetLeftSlant

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 69 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetLeftSlant(float InSlant)
```

[Разбор связанной реализации](symbols-0847.md#sym-846867)

<a id="sym-847544"></a>

## UAvaShapeRectangleDynamicMesh::GetLeftSlant

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 70 · function

```
float UAvaShapeRectangleDynamicMesh::GetLeftSlant() const
```

AST · строки 70–73

```
72 Возвращает LeftSlant
```

<a id="sym-847545"></a>

## UAvaShapeRectangleDynamicMesh::SetRightSlant

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 75 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetRightSlant(float InSlant)
```

[Разбор связанной реализации](symbols-0847.md#sym-846868)

<a id="sym-847546"></a>

## UAvaShapeRectangleDynamicMesh::GetRightSlant

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 76 · function

```
float UAvaShapeRectangleDynamicMesh::GetRightSlant() const
```

AST · строки 76–79

```
78 Возвращает RightSlant
```

<a id="sym-847547"></a>

## UAvaShapeRectangleDynamicMesh::SetGlobalBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 81 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetGlobalBevelSize(float InBevelSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846869)

<a id="sym-847548"></a>

## UAvaShapeRectangleDynamicMesh::GetGlobalBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 82 · function

```
float UAvaShapeRectangleDynamicMesh::GetGlobalBevelSize() const
```

AST · строки 82–85

```
84 Возвращает GlobalBevelSize
```

<a id="sym-847549"></a>

## UAvaShapeRectangleDynamicMesh::SetGlobalBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 88 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetGlobalBevelSubdivisions(uint8 InGlobalBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846870)

Комментарий исходника

```
Controls all corners bevel subdivisions
```

<a id="sym-847550"></a>

## UAvaShapeRectangleDynamicMesh::GetGlobalBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 89 · function

```
uint8 UAvaShapeRectangleDynamicMesh::GetGlobalBevelSubdivisions() const
```

AST · строки 89–92

```
91 Возвращает GlobalBevelSubdivisions
```

<a id="sym-847551"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 94 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopLeft(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

[Разбор связанной реализации](symbols-0847.md#sym-846871)

<a id="sym-847552"></a>

## UAvaShapeRectangleDynamicMesh::GetTopLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 95 · function

```
const FAvaShapeRectangleCornerSettings & UAvaShapeRectangleDynamicMesh::GetTopLeft() const
```

Границы Ctags · строки 95–98

```
97 Возвращает TopLeft
```

<a id="sym-847553"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 100 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopRight(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

[Разбор связанной реализации](symbols-0847.md#sym-846872)

<a id="sym-847554"></a>

## UAvaShapeRectangleDynamicMesh::GetTopRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 101 · function

```
const FAvaShapeRectangleCornerSettings & UAvaShapeRectangleDynamicMesh::GetTopRight() const
```

Границы Ctags · строки 101–104

```
103 Возвращает TopRight
```

<a id="sym-847555"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 106 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeft(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

[Разбор связанной реализации](symbols-0847.md#sym-846873)

<a id="sym-847556"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 107 · function

```
const FAvaShapeRectangleCornerSettings & UAvaShapeRectangleDynamicMesh::GetBottomLeft() const
```

Границы Ctags · строки 107–110

```
109 Возвращает BottomLeft
```

<a id="sym-847557"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 112 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomRight(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

[Разбор связанной реализации](symbols-0847.md#sym-846874)

<a id="sym-847558"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 113 · function

```
const FAvaShapeRectangleCornerSettings & UAvaShapeRectangleDynamicMesh::GetBottomRight() const
```

Границы Ctags · строки 113–116

```
115 Возвращает BottomRight
```

<a id="sym-847559"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeftCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 118 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopLeftCornerType(EAvaShapeCornerType InType)
```

[Разбор связанной реализации](symbols-0847.md#sym-846875)

<a id="sym-847560"></a>

## UAvaShapeRectangleDynamicMesh::GetTopLeftCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 119 · function

```
EAvaShapeCornerType UAvaShapeRectangleDynamicMesh::GetTopLeftCornerType() const
```

AST · строки 119–122

```
121 Возвращает TopLeft.Type
```

<a id="sym-847561"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 124 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSize(float InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846876)

<a id="sym-847562"></a>

## UAvaShapeRectangleDynamicMesh::GetTopLeftBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 125 · function

```
float UAvaShapeRectangleDynamicMesh::GetTopLeftBevelSize() const
```

AST · строки 125–128

```
127 Возвращает TopLeft.BevelSize
```

<a id="sym-847563"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 131 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSubdivisions(uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846877)

Комментарий исходника

```
Bevel subdivisions for top left corner
```

<a id="sym-847564"></a>

## UAvaShapeRectangleDynamicMesh::GetTopLeftBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 132 · function

```
uint8 UAvaShapeRectangleDynamicMesh::GetTopLeftBevelSubdivisions() const
```

AST · строки 132–135

```
134 Возвращает TopLeft.BevelSubdivisions
```

<a id="sym-847565"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeftCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 137 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeftCornerType(EAvaShapeCornerType InType)
```

[Разбор связанной реализации](symbols-0847.md#sym-846881)

<a id="sym-847566"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomLeftCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 138 · function

```
EAvaShapeCornerType UAvaShapeRectangleDynamicMesh::GetBottomLeftCornerType() const
```

AST · строки 138–141

```
140 Возвращает BottomLeft.Type
```

<a id="sym-847567"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 143 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSize(float InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846882)

<a id="sym-847568"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomLeftBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 144 · function

```
float UAvaShapeRectangleDynamicMesh::GetBottomLeftBevelSize() const
```

AST · строки 144–147

```
146 Возвращает BottomLeft.BevelSize
```

<a id="sym-847569"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 150 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSubdivisions(uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846883)

Комментарий исходника

```
Bevel subdivisions for bottom left corner
```

<a id="sym-847570"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomLeftBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 151 · function

```
uint8 UAvaShapeRectangleDynamicMesh::GetBottomLeftBevelSubdivisions() const
```

AST · строки 151–154

```
153 Возвращает BottomLeft.BevelSubdivisions
```

<a id="sym-847571"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRightCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 156 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopRightCornerType(EAvaShapeCornerType InType)
```

[Разбор связанной реализации](symbols-0847.md#sym-846878)

<a id="sym-847572"></a>

## UAvaShapeRectangleDynamicMesh::GetTopRightCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 157 · function

```
EAvaShapeCornerType UAvaShapeRectangleDynamicMesh::GetTopRightCornerType() const
```

AST · строки 157–160

```
159 Возвращает TopRight.Type
```

<a id="sym-847573"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRightBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 162 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopRightBevelSize(float InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846879)

<a id="sym-847574"></a>

## UAvaShapeRectangleDynamicMesh::GetTopRightBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 163 · function

```
float UAvaShapeRectangleDynamicMesh::GetTopRightBevelSize() const
```

AST · строки 163–166

```
165 Возвращает TopRight.BevelSize
```

<a id="sym-847575"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRightBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 169 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetTopRightBevelSubdivisions(uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846880)

Комментарий исходника

```
Bevel subdivisions for top right corner
```

<a id="sym-847576"></a>

## UAvaShapeRectangleDynamicMesh::GetTopRightBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 170 · function

```
uint8 UAvaShapeRectangleDynamicMesh::GetTopRightBevelSubdivisions() const
```

AST · строки 170–173

```
172 Возвращает TopRight.BevelSubdivisions
```

<a id="sym-847577"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRightCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 175 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomRightCornerType(EAvaShapeCornerType InType)
```

[Разбор связанной реализации](symbols-0847.md#sym-846884)

<a id="sym-847578"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomRightCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 176 · function

```
EAvaShapeCornerType UAvaShapeRectangleDynamicMesh::GetBottomRightCornerType() const
```

AST · строки 176–179

```
178 Возвращает BottomRight.Type
```

<a id="sym-847579"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 181 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSize(float InSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846885)

<a id="sym-847580"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomRightBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 182 · function

```
float UAvaShapeRectangleDynamicMesh::GetBottomRightBevelSize() const
```

AST · строки 182–185

```
184 Возвращает BottomRight.BevelSize
```

<a id="sym-847581"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 188 · prototype

```
void UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSubdivisions(uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846861)

Комментарий исходника

```
Bevel subdivisions for bottom right corner
```

<a id="sym-847582"></a>

## UAvaShapeRectangleDynamicMesh::GetBottomRightBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 189 · function

```
uint8 UAvaShapeRectangleDynamicMesh::GetBottomRightBevelSubdivisions() const
```

AST · строки 189–192

```
191 Возвращает BottomRight.BevelSubdivisions
```

<a id="sym-847583"></a>

## UAvaShapeRectangleDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 197 · prototype

```
void UAvaShapeRectangleDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846904)

<a id="sym-847584"></a>

## UAvaShapeRectangleDynamicMesh::GetMaximumBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 201 · prototype

```
float UAvaShapeRectangleDynamicMesh::GetMaximumBevelSize() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846862)

<a id="sym-847585"></a>

## UAvaShapeRectangleDynamicMesh::IsSlantAngleValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 203 · prototype

```
bool UAvaShapeRectangleDynamicMesh::IsSlantAngleValid() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846863)

<a id="sym-847586"></a>

## UAvaShapeRectangleDynamicMesh::GetValidRangeLeftSlantAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 204 · prototype

```
FVector2D UAvaShapeRectangleDynamicMesh::GetValidRangeLeftSlantAngle() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846864)

<a id="sym-847587"></a>

## UAvaShapeRectangleDynamicMesh::GetValidRangeRightSlantAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 205 · prototype

```
FVector2D UAvaShapeRectangleDynamicMesh::GetValidRangeRightSlantAngle() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846865)

<a id="sym-847588"></a>

## UAvaShapeRectangleDynamicMesh::GetValidSlantAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 206 · prototype

```
void UAvaShapeRectangleDynamicMesh::GetValidSlantAngle(float & OutLeftSlant,float & OutRightSlant) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846866)

<a id="sym-847589"></a>

## UAvaShapeRectangleDynamicMesh::OnAlignmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 208 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnAlignmentChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846886)

<a id="sym-847590"></a>

## UAvaShapeRectangleDynamicMesh::OnLeftSlantChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 210 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnLeftSlantChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846887)

<a id="sym-847591"></a>

## UAvaShapeRectangleDynamicMesh::OnRightSlantChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 211 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnRightSlantChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846888)

<a id="sym-847592"></a>

## UAvaShapeRectangleDynamicMesh::OnGlobalBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 213 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnGlobalBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846889)

<a id="sym-847593"></a>

## UAvaShapeRectangleDynamicMesh::OnGlobalBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 214 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnGlobalBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846890)

<a id="sym-847594"></a>

## UAvaShapeRectangleDynamicMesh::OnTopLeftCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 216 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnTopLeftCornerTypeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846892)

<a id="sym-847595"></a>

## UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 217 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846891)

<a id="sym-847596"></a>

## UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 218 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846893)

<a id="sym-847597"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomLeftCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 220 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnBottomLeftCornerTypeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846895)

<a id="sym-847598"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 221 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846894)

<a id="sym-847599"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 222 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846896)

<a id="sym-847600"></a>

## UAvaShapeRectangleDynamicMesh::OnTopRightCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 224 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnTopRightCornerTypeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846898)

<a id="sym-847601"></a>

## UAvaShapeRectangleDynamicMesh::OnTopRightBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 225 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnTopRightBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846897)

<a id="sym-847602"></a>

## UAvaShapeRectangleDynamicMesh::OnTopRightBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 226 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnTopRightBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846899)

<a id="sym-847603"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomRightCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 228 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnBottomRightCornerTypeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846901)

<a id="sym-847604"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 229 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846900)

<a id="sym-847605"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 230 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846902)

<a id="sym-847606"></a>

## UAvaShapeRectangleDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 232 · prototype

```
bool UAvaShapeRectangleDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BaseMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846903)

<a id="sym-847607"></a>

## UAvaShapeRectangleDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 234 · prototype

```
bool UAvaShapeRectangleDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846907)

<a id="sym-847608"></a>

## UAvaShapeRectangleDynamicMesh::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 235 · prototype

```
void UAvaShapeRectangleDynamicMesh::OnSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846905)

<a id="sym-847609"></a>

## UAvaShapeRectangleDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRectangleDynMesh.h, строка 236 · prototype

```
bool UAvaShapeRectangleDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846906)

<a id="sym-847610"></a>

## UAvaShapeRingDynamicMesh::UAvaShapeRingDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 20 · function

```
UAvaShapeRingDynamicMesh::UAvaShapeRingDynamicMesh()
```

AST · строки 20–22

```
21 Инициализирует — : UAvaShapeRingDynamicMesh(FVector2D(50.f, 50.f))
22 Пустое тело функции.
```

<a id="sym-847611"></a>

## UAvaShapeRingDynamicMesh::UAvaShapeRingDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 24 · function

```
UAvaShapeRingDynamicMesh::UAvaShapeRingDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,uint8 InNumSides=64,float InInnerSize=0.8f,float InAngleDegree=360.f,float InStartDegree=0.f)
```

AST · строки 24–33

```
26 Инициализирует — : UAvaShape2DDynMeshBase(Size2D, InVertexColor) , NumSides(InNumSides) , InnerSize(InInnerSize) , AngleDegree(InAngleDegree) , StartDegree (InStartDegree)
32 Записывает в bDoNotRecenterVertices значение true
```

<a id="sym-847612"></a>

## UAvaShapeRingDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 35 · function

```
const FString & UAvaShapeRingDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 35–38

```
37 Возвращает MeshName
```

<a id="sym-847613"></a>

## UAvaShapeRingDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 40 · prototype

```
void UAvaShapeRingDynamicMesh::SetNumSides(uint8 InNumSides)
```

[Разбор связанной реализации](symbols-0847.md#sym-846908)

<a id="sym-847614"></a>

## UAvaShapeRingDynamicMesh::GetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 41 · function

```
uint8 UAvaShapeRingDynamicMesh::GetNumSides() const
```

AST · строки 41–44

```
43 Возвращает NumSides
```

<a id="sym-847615"></a>

## UAvaShapeRingDynamicMesh::SetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 46 · prototype

```
void UAvaShapeRingDynamicMesh::SetInnerSize(float InInnerSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846909)

<a id="sym-847616"></a>

## UAvaShapeRingDynamicMesh::GetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 47 · function

```
float UAvaShapeRingDynamicMesh::GetInnerSize() const
```

AST · строки 47–50

```
49 Возвращает InnerSize
```

<a id="sym-847617"></a>

## UAvaShapeRingDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 52 · prototype

```
void UAvaShapeRingDynamicMesh::SetAngleDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846910)

<a id="sym-847618"></a>

## UAvaShapeRingDynamicMesh::GetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 53 · function

```
float UAvaShapeRingDynamicMesh::GetAngleDegree() const
```

AST · строки 53–56

```
55 Возвращает AngleDegree
```

<a id="sym-847619"></a>

## UAvaShapeRingDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 58 · prototype

```
void UAvaShapeRingDynamicMesh::SetStartDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846911)

<a id="sym-847620"></a>

## UAvaShapeRingDynamicMesh::GetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 59 · function

```
float UAvaShapeRingDynamicMesh::GetStartDegree() const
```

AST · строки 59–62

```
61 Возвращает StartDegree
```

<a id="sym-847621"></a>

## UAvaShapeRingDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 67 · prototype

```
void UAvaShapeRingDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846912)

<a id="sym-847622"></a>

## UAvaShapeRingDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 71 · prototype

```
void UAvaShapeRingDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846913)

<a id="sym-847623"></a>

## UAvaShapeRingDynamicMesh::OnInnerSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 72 · prototype

```
void UAvaShapeRingDynamicMesh::OnInnerSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846914)

<a id="sym-847624"></a>

## UAvaShapeRingDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 73 · prototype

```
void UAvaShapeRingDynamicMesh::OnAngleDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846915)

<a id="sym-847625"></a>

## UAvaShapeRingDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 74 · prototype

```
void UAvaShapeRingDynamicMesh::OnStartDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846916)

<a id="sym-847626"></a>

## UAvaShapeRingDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 76 · prototype

```
bool UAvaShapeRingDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846917)

<a id="sym-847627"></a>

## UAvaShapeRingDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 77 · prototype

```
bool UAvaShapeRingDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846918)

<a id="sym-847628"></a>

## UAvaShapeRingDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRingDynMesh.h, строка 78 · prototype

```
bool UAvaShapeRingDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846919)

<a id="sym-847629"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 29 · prototype

```
FAvaShapeRoundedCornerMetrics UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo(const FVector2D & LineIn,const FVector2D LineOut,const FVector2D & CornerVertex,float Radius,uint8 BevelSubdivisions,bool bConvex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846930)

<a id="sym-847630"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 32 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(UAvaShape2DDynMeshBase * InDynamicMesh,FAvaShapeMesh & InMesh,const FVector2D & CornerVertex,const FAvaShapeRoundedCornerMetrics & CornerInfo,bool bAddConcaveCornerInsert=true)
```

[Разбор связанной реализации](symbols-0847.md#sym-846931)

<a id="sym-847631"></a>

## UAvaShapeRoundedPolygonDynamicMesh::UAvaShapeRoundedPolygonDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 36 · function

```
UAvaShapeRoundedPolygonDynamicMesh::UAvaShapeRoundedPolygonDynamicMesh()
```

AST · строки 36–38

```
37 Инициализирует — : UAvaShapeRoundedPolygonDynamicMesh(FVector2D(50.f, 50.f))
38 Пустое тело функции.
```

<a id="sym-847632"></a>

## UAvaShapeRoundedPolygonDynamicMesh::UAvaShapeRoundedPolygonDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 40 · function

```
UAvaShapeRoundedPolygonDynamicMesh::UAvaShapeRoundedPolygonDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,float InBevelSize=0.f,uint8 InBevelSubdivisions=0)
```

AST · строки 40–45

```
42 Инициализирует — : UAvaShape2DDynMeshBase(Size2D, InVertexColor) , BevelSize(InBevelSize) , BevelSubdivisions(InBevelSubdivisions)
45 Пустое тело функции.
```

<a id="sym-847633"></a>

## UAvaShapeRoundedPolygonDynamicMesh::SetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 47 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::SetBevelSize(float InBevelSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846920)

<a id="sym-847634"></a>

## UAvaShapeRoundedPolygonDynamicMesh::GetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 48 · function

```
float UAvaShapeRoundedPolygonDynamicMesh::GetBevelSize() const
```

AST · строки 48–51

```
50 Возвращает BevelSize
```

<a id="sym-847635"></a>

## UAvaShapeRoundedPolygonDynamicMesh::SetBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 53 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::SetBevelSubdivisions(uint8 InBevelSubdivisions)
```

[Разбор связанной реализации](symbols-0847.md#sym-846921)

<a id="sym-847636"></a>

## UAvaShapeRoundedPolygonDynamicMesh::GetBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 54 · function

```
uint8 UAvaShapeRoundedPolygonDynamicMesh::GetBevelSubdivisions() const
```

AST · строки 54–57

```
56 Возвращает BevelSubdivisions
```

<a id="sym-847637"></a>

## UAvaShapeRoundedPolygonDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 62 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846924)

<a id="sym-847638"></a>

## UAvaShapeRoundedPolygonDynamicMesh::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 66 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::OnSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846925)

<a id="sym-847639"></a>

## UAvaShapeRoundedPolygonDynamicMesh::OnRoundedRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 68 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::OnRoundedRadiusChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846922)

<a id="sym-847640"></a>

## UAvaShapeRoundedPolygonDynamicMesh::OnBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 69 · prototype

```
void UAvaShapeRoundedPolygonDynamicMesh::OnBevelSubdivisionsChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846923)

<a id="sym-847641"></a>

## UAvaShapeRoundedPolygonDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 75 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-847642"></a>

## UAvaShapeRoundedPolygonDynamicMesh::UseCenteredVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 77 · function

```
bool UAvaShapeRoundedPolygonDynamicMesh::UseCenteredVertex()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-847643"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.h, строка 78 · prototype

```
bool UAvaShapeRoundedPolygonDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846926)

<a id="sym-847644"></a>

## UAvaShapeSphereDynamicMesh::UAvaShapeSphereDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 25 · function

```
UAvaShapeSphereDynamicMesh::UAvaShapeSphereDynamicMesh()
```

AST · строки 25–27

```
26 Инициализирует — : UAvaShapeSphereDynamicMesh(FVector(50.f, 50.f, 50.f))
27 Пустое тело функции.
```

<a id="sym-847645"></a>

## UAvaShapeSphereDynamicMesh::UAvaShapeSphereDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 29 · function

```
UAvaShapeSphereDynamicMesh::UAvaShapeSphereDynamicMesh(const FVector & InSize,const FLinearColor & InVertexColor=FLinearColor::White,float InStartLongitude=0.f,float InEndLongitude=180.f,float InStartLatitude=0.f,float InLatitudeDegree=360.f,uint8 InNumSides=32,float InRadius=1.f)
```

AST · строки 29–47

```
38 Инициализирует — : UAvaShape3DDynMeshBase(InSize, InVertexColor) , StartLongitude(InStartLongitude) , PreEditStartLongitude(0) , EndLongitude(InEndLongitude) , PreEditEndLongitude(0) , StartLatitude(InStartLatitude) , LatitudeDegree(InLatitudeDegree) , NumSides(InNumSides) , Radius(InRadius)
47 Пустое тело функции.
```

<a id="sym-847646"></a>

## UAvaShapeSphereDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 49 · function

```
const FString & UAvaShapeSphereDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 49–52

```
51 Возвращает MeshName
```

<a id="sym-847647"></a>

## UAvaShapeSphereDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 54 · prototype

```
void UAvaShapeSphereDynamicMesh::SetNumSides(uint8 InNumSides)
```

[Разбор связанной реализации](symbols-0847.md#sym-846932)

<a id="sym-847648"></a>

## UAvaShapeSphereDynamicMesh::GetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 55 · function

```
uint8 UAvaShapeSphereDynamicMesh::GetNumSides() const
```

AST · строки 55–58

```
57 Возвращает NumSides
```

<a id="sym-847649"></a>

## UAvaShapeSphereDynamicMesh::SetStartLatitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 60 · prototype

```
void UAvaShapeSphereDynamicMesh::SetStartLatitude(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846933)

<a id="sym-847650"></a>

## UAvaShapeSphereDynamicMesh::GetStartLatitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 61 · function

```
float UAvaShapeSphereDynamicMesh::GetStartLatitude() const
```

AST · строки 61–64

```
63 Возвращает StartLatitude
```

<a id="sym-847651"></a>

## UAvaShapeSphereDynamicMesh::SetLatitudeDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 66 · prototype

```
void UAvaShapeSphereDynamicMesh::SetLatitudeDegree(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846934)

<a id="sym-847652"></a>

## UAvaShapeSphereDynamicMesh::GetLatitudeDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 67 · function

```
float UAvaShapeSphereDynamicMesh::GetLatitudeDegree() const
```

AST · строки 67–70

```
69 Возвращает LatitudeDegree
```

<a id="sym-847653"></a>

## UAvaShapeSphereDynamicMesh::SetStartLongitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 72 · prototype

```
void UAvaShapeSphereDynamicMesh::SetStartLongitude(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846935)

<a id="sym-847654"></a>

## UAvaShapeSphereDynamicMesh::GetStartLongitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 73 · function

```
float UAvaShapeSphereDynamicMesh::GetStartLongitude() const
```

AST · строки 73–76

```
75 Возвращает StartLongitude
```

<a id="sym-847655"></a>

## UAvaShapeSphereDynamicMesh::SetEndLongitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 78 · prototype

```
void UAvaShapeSphereDynamicMesh::SetEndLongitude(float InDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846936)

<a id="sym-847656"></a>

## UAvaShapeSphereDynamicMesh::GetEndLongitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 79 · function

```
float UAvaShapeSphereDynamicMesh::GetEndLongitude() const
```

AST · строки 79–82

```
81 Возвращает EndLongitude
```

<a id="sym-847657"></a>

## UAvaShapeSphereDynamicMesh::PreEditChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 87 · prototype

```
void UAvaShapeSphereDynamicMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0847.md#sym-846937)

<a id="sym-847658"></a>

## UAvaShapeSphereDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 88 · prototype

```
void UAvaShapeSphereDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846938)

<a id="sym-847659"></a>

## UAvaShapeSphereDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 92 · prototype

```
void UAvaShapeSphereDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846941)

<a id="sym-847660"></a>

## UAvaShapeSphereDynamicMesh::OnRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 93 · prototype

```
void UAvaShapeSphereDynamicMesh::OnRadiusChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846942)

<a id="sym-847661"></a>

## UAvaShapeSphereDynamicMesh::OnStartLatitudeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 94 · prototype

```
void UAvaShapeSphereDynamicMesh::OnStartLatitudeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846943)

<a id="sym-847662"></a>

## UAvaShapeSphereDynamicMesh::OnLatitudeDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 95 · prototype

```
void UAvaShapeSphereDynamicMesh::OnLatitudeDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846944)

<a id="sym-847663"></a>

## UAvaShapeSphereDynamicMesh::OnStartLongitudeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 96 · prototype

```
void UAvaShapeSphereDynamicMesh::OnStartLongitudeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846945)

<a id="sym-847664"></a>

## UAvaShapeSphereDynamicMesh::OnEndLongitudeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 97 · prototype

```
void UAvaShapeSphereDynamicMesh::OnEndLongitudeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846946)

<a id="sym-847665"></a>

## UAvaShapeSphereDynamicMesh::CreateBaseUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 99 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateBaseUVs(FAvaShapeMesh & BaseMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846947)

<a id="sym-847666"></a>

## UAvaShapeSphereDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 100 · prototype

```
bool UAvaShapeSphereDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BaseMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846948)

<a id="sym-847667"></a>

## UAvaShapeSphereDynamicMesh::CreateTopUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 102 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateTopUVs(FAvaShapeMesh & TopMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846952)

<a id="sym-847668"></a>

## UAvaShapeSphereDynamicMesh::GenerateTopMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 103 · prototype

```
bool UAvaShapeSphereDynamicMesh::GenerateTopMeshSections(FAvaShapeMesh & TopMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846953)

<a id="sym-847669"></a>

## UAvaShapeSphereDynamicMesh::CreateBottomUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 105 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateBottomUVs(FAvaShapeMesh & BottomMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846954)

<a id="sym-847670"></a>

## UAvaShapeSphereDynamicMesh::GenerateBottomMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 106 · prototype

```
bool UAvaShapeSphereDynamicMesh::GenerateBottomMeshSections(FAvaShapeMesh & BottomMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846955)

<a id="sym-847671"></a>

## UAvaShapeSphereDynamicMesh::CreateStartUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 108 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateStartUVs(FAvaShapeMesh & StartMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846956)

<a id="sym-847672"></a>

## UAvaShapeSphereDynamicMesh::GenerateStartMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 109 · prototype

```
bool UAvaShapeSphereDynamicMesh::GenerateStartMeshSections(FAvaShapeMesh & StartMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846957)

<a id="sym-847673"></a>

## UAvaShapeSphereDynamicMesh::CreateEndUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 111 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateEndUVs(FAvaShapeMesh & EndMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846958)

<a id="sym-847674"></a>

## UAvaShapeSphereDynamicMesh::GenerateEndMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 112 · prototype

```
bool UAvaShapeSphereDynamicMesh::GenerateEndMeshSections(FAvaShapeMesh & EndMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846959)

<a id="sym-847675"></a>

## UAvaShapeSphereDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 114 · prototype

```
void UAvaShapeSphereDynamicMesh::RegisterMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846939)

<a id="sym-847676"></a>

## UAvaShapeSphereDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 115 · prototype

```
bool UAvaShapeSphereDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846940)

<a id="sym-847677"></a>

## UAvaShapeSphereDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 116 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846951)

<a id="sym-847678"></a>

## UAvaShapeSphereDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 117 · prototype

```
bool UAvaShapeSphereDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846949)

<a id="sym-847679"></a>

## UAvaShapeSphereDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeSphereDynMesh.h, строка 118 · prototype

```
bool UAvaShapeSphereDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846950)

<a id="sym-847680"></a>

## UAvaShapeStarDynamicMesh::UAvaShapeStarDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 20 · function

```
UAvaShapeStarDynamicMesh::UAvaShapeStarDynamicMesh()
```

AST · строки 20–22

```
21 Инициализирует — : UAvaShapeStarDynamicMesh(FVector2D(50.f, 50.f))
22 Пустое тело функции.
```

<a id="sym-847681"></a>

## UAvaShapeStarDynamicMesh::UAvaShapeStarDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 24 · function

```
UAvaShapeStarDynamicMesh::UAvaShapeStarDynamicMesh(const FVector2D & Size2D,const FLinearColor & InVertexColor=FLinearColor::White,float InBevelSize=0.f,uint8 InBevelSubdivisions=0,uint8 InNumPoints=5,float InInnerSize=0.5f)
```

AST · строки 24–29

```
26 Инициализирует — : UAvaShapeRoundedPolygonDynamicMesh(Size2D, InVertexColor, InBevelSize, InBevelSubdivisions) , NumPoints(InNumPoints) , InnerSize(InInnerSize)
29 Пустое тело функции.
```

<a id="sym-847682"></a>

## UAvaShapeStarDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 31 · function

```
const FString & UAvaShapeStarDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 31–34

```
33 Возвращает MeshName
```

<a id="sym-847683"></a>

## UAvaShapeStarDynamicMesh::SetNumPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 36 · prototype

```
void UAvaShapeStarDynamicMesh::SetNumPoints(uint8 InNumPoints)
```

[Разбор связанной реализации](symbols-0847.md#sym-846960)

<a id="sym-847684"></a>

## UAvaShapeStarDynamicMesh::GetNumPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 37 · function

```
uint8 UAvaShapeStarDynamicMesh::GetNumPoints() const
```

AST · строки 37–40

```
39 Возвращает NumPoints
```

<a id="sym-847685"></a>

## UAvaShapeStarDynamicMesh::SetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 42 · prototype

```
void UAvaShapeStarDynamicMesh::SetInnerSize(float InInnerSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846961)

<a id="sym-847686"></a>

## UAvaShapeStarDynamicMesh::GetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 43 · function

```
float UAvaShapeStarDynamicMesh::GetInnerSize() const
```

AST · строки 43–46

```
45 Возвращает InnerSize
```

<a id="sym-847687"></a>

## UAvaShapeStarDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 51 · prototype

```
void UAvaShapeStarDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846962)

<a id="sym-847688"></a>

## UAvaShapeStarDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 55 · prototype

```
void UAvaShapeStarDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846963)

<a id="sym-847689"></a>

## UAvaShapeStarDynamicMesh::OnInnerSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 56 · prototype

```
void UAvaShapeStarDynamicMesh::OnInnerSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846964)

<a id="sym-847690"></a>

## UAvaShapeStarDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 58 · prototype

```
void UAvaShapeStarDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

[Разбор связанной реализации](symbols-0847.md#sym-846965)

<a id="sym-847691"></a>

## UAvaShapeStarDynamicMesh::UseCenteredVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 60 · function

```
bool UAvaShapeStarDynamicMesh::UseCenteredVertex()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-847692"></a>

## UAvaShapeStarDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 61 · prototype

```
bool UAvaShapeStarDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846966)

<a id="sym-847693"></a>

## UAvaShapeStarDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeStarDynMesh.h, строка 62 · prototype

```
bool UAvaShapeStarDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846967)

<a id="sym-847694"></a>

## UAvaShapeTorusDynamicMesh::UAvaShapeTorusDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 25 · function

```
UAvaShapeTorusDynamicMesh::UAvaShapeTorusDynamicMesh()
```

AST · строки 25–27

```
26 Инициализирует — : UAvaShapeTorusDynamicMesh(FVector(50.f, 50.f, 50.f))
27 Пустое тело функции.
```

<a id="sym-847695"></a>

## UAvaShapeTorusDynamicMesh::UAvaShapeTorusDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 29 · function

```
UAvaShapeTorusDynamicMesh::UAvaShapeTorusDynamicMesh(const FVector & InSize,const FLinearColor & InVertexColor=FLinearColor::White,uint8 InNumSlices=32,uint8 InNumSides=32,float InInnerSize=0.75,float InAngleDegree=360.f,float InStartDegree=0.f)
```

AST · строки 29–43

```
37 Инициализирует — : UAvaShape3DDynMeshBase(InSize, InVertexColor) , NumSlices(InNumSlices) , NumSides(InNumSides) , InnerSize(InInnerSize) , AngleDegree(InAngleDegree) , StartDegree(InStartDegree)
43 Пустое тело функции.
```

<a id="sym-847696"></a>

## UAvaShapeTorusDynamicMesh::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 45 · function

```
const FString & UAvaShapeTorusDynamicMesh::GetMeshName() const
```

Границы Ctags · строки 45–48

```
47 Возвращает MeshName
```

<a id="sym-847697"></a>

## UAvaShapeTorusDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 50 · prototype

```
void UAvaShapeTorusDynamicMesh::SetNumSides(uint8 InNumSides)
```

[Разбор связанной реализации](symbols-0847.md#sym-846968)

<a id="sym-847698"></a>

## UAvaShapeTorusDynamicMesh::GetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 51 · function

```
uint8 UAvaShapeTorusDynamicMesh::GetNumSides() const
```

AST · строки 51–54

```
53 Возвращает NumSides
```

<a id="sym-847699"></a>

## UAvaShapeTorusDynamicMesh::SetNumSlices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 56 · prototype

```
void UAvaShapeTorusDynamicMesh::SetNumSlices(uint8 InNumSlices)
```

[Разбор связанной реализации](symbols-0847.md#sym-846969)

<a id="sym-847700"></a>

## UAvaShapeTorusDynamicMesh::GetNumSlices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 57 · function

```
uint8 UAvaShapeTorusDynamicMesh::GetNumSlices() const
```

AST · строки 57–60

```
59 Возвращает NumSlices
```

<a id="sym-847701"></a>

## UAvaShapeTorusDynamicMesh::SetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 62 · prototype

```
void UAvaShapeTorusDynamicMesh::SetInnerSize(float InInnerSize)
```

[Разбор связанной реализации](symbols-0847.md#sym-846970)

<a id="sym-847702"></a>

## UAvaShapeTorusDynamicMesh::GetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 63 · function

```
float UAvaShapeTorusDynamicMesh::GetInnerSize() const
```

AST · строки 63–66

```
65 Возвращает InnerSize
```

<a id="sym-847703"></a>

## UAvaShapeTorusDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 68 · prototype

```
void UAvaShapeTorusDynamicMesh::SetAngleDegree(float InAngleDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846971)

<a id="sym-847704"></a>

## UAvaShapeTorusDynamicMesh::GetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 69 · function

```
float UAvaShapeTorusDynamicMesh::GetAngleDegree() const
```

AST · строки 69–72

```
71 Возвращает AngleDegree
```

<a id="sym-847705"></a>

## UAvaShapeTorusDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 74 · prototype

```
void UAvaShapeTorusDynamicMesh::SetStartDegree(float InStartDegree)
```

[Разбор связанной реализации](symbols-0847.md#sym-846972)

<a id="sym-847706"></a>

## UAvaShapeTorusDynamicMesh::GetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 75 · function

```
float UAvaShapeTorusDynamicMesh::GetStartDegree() const
```

AST · строки 75–78

```
77 Возвращает StartDegree
```

<a id="sym-847707"></a>

## UAvaShapeTorusDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 83 · prototype

```
void UAvaShapeTorusDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846973)

<a id="sym-847708"></a>

## UAvaShapeTorusDynamicMesh::CreateBaseUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 87 · prototype

```
bool UAvaShapeTorusDynamicMesh::CreateBaseUVs(FAvaShapeMesh & BaseMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846980)

<a id="sym-847709"></a>

## UAvaShapeTorusDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 88 · prototype

```
bool UAvaShapeTorusDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BaseMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846981)

<a id="sym-847710"></a>

## UAvaShapeTorusDynamicMesh::CreateStartUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 90 · prototype

```
bool UAvaShapeTorusDynamicMesh::CreateStartUVs(FAvaShapeMesh & StartMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846976)

<a id="sym-847711"></a>

## UAvaShapeTorusDynamicMesh::GenerateStartMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 91 · prototype

```
bool UAvaShapeTorusDynamicMesh::GenerateStartMeshSections(FAvaShapeMesh & StartMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846977)

<a id="sym-847712"></a>

## UAvaShapeTorusDynamicMesh::CreateEndUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 93 · prototype

```
bool UAvaShapeTorusDynamicMesh::CreateEndUVs(FAvaShapeMesh & EndMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846978)

<a id="sym-847713"></a>

## UAvaShapeTorusDynamicMesh::GenerateEndMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 94 · prototype

```
bool UAvaShapeTorusDynamicMesh::GenerateEndMeshSections(FAvaShapeMesh & EndMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846979)

<a id="sym-847714"></a>

## UAvaShapeTorusDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 96 · prototype

```
void UAvaShapeTorusDynamicMesh::OnNumSidesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846982)

<a id="sym-847715"></a>

## UAvaShapeTorusDynamicMesh::OnNumSlicesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 97 · prototype

```
void UAvaShapeTorusDynamicMesh::OnNumSlicesChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846983)

<a id="sym-847716"></a>

## UAvaShapeTorusDynamicMesh::OnInnerSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 98 · prototype

```
void UAvaShapeTorusDynamicMesh::OnInnerSizeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846984)

<a id="sym-847717"></a>

## UAvaShapeTorusDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 99 · prototype

```
void UAvaShapeTorusDynamicMesh::OnAngleDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846985)

<a id="sym-847718"></a>

## UAvaShapeTorusDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 100 · prototype

```
void UAvaShapeTorusDynamicMesh::OnStartDegreeChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846986)

<a id="sym-847719"></a>

## UAvaShapeTorusDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 102 · prototype

```
void UAvaShapeTorusDynamicMesh::RegisterMeshes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846974)

<a id="sym-847720"></a>

## UAvaShapeTorusDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 103 · prototype

```
bool UAvaShapeTorusDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0847.md#sym-846975)

<a id="sym-847721"></a>

## UAvaShapeTorusDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 104 · prototype

```
bool UAvaShapeTorusDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

[Разбор связанной реализации](symbols-0847.md#sym-846989)

<a id="sym-847722"></a>

## UAvaShapeTorusDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 105 · prototype

```
bool UAvaShapeTorusDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

[Разбор связанной реализации](symbols-0847.md#sym-846987)

<a id="sym-847723"></a>

## UAvaShapeTorusDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/DynamicMeshes/AvaShapeTorusDynMesh.h, строка 106 · prototype

```
bool UAvaShapeTorusDynamicMesh::CanUpdateMeshInAnyThread() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846988)

<a id="sym-847724"></a>

## UMovieSceneAvaShapeRectCornerSection::UMovieSceneAvaShapeRectCornerSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSection.h, строка 17 · prototype

```
UMovieSceneAvaShapeRectCornerSection::UMovieSceneAvaShapeRectCornerSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0847.md#sym-846991)

<a id="sym-847725"></a>

## UMovieSceneAvaShapeRectCornerTrack::UMovieSceneAvaShapeRectCornerTrack

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.h, строка 20 · prototype

```
UMovieSceneAvaShapeRectCornerTrack::UMovieSceneAvaShapeRectCornerTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0848.md#sym-847011)

<a id="sym-847726"></a>

## UMovieSceneAvaShapeRectCornerTrack::SupportsType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.h, строка 23 · prototype

```
bool UMovieSceneAvaShapeRectCornerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847012)

Комментарий исходника

```
UMovieSceneTrack Interface
```

<a id="sym-847727"></a>

## UMovieSceneAvaShapeRectCornerTrack::CreateNewSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.h, строка 24 · prototype

```
UMovieSceneSection * UMovieSceneAvaShapeRectCornerTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0848.md#sym-847013)

<a id="sym-847728"></a>

## UMovieSceneAvaShapeRectCornerTrack::CreateTemplateForSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Public/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerTrack.h, строка 25 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneAvaShapeRectCornerTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847014)

<a id="sym-847729"></a>

## UAvaShapeFactory::UAvaShapeFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 14 · function

```
UAvaShapeFactory::UAvaShapeFactory()
```

AST · строки 14–18

```
16 Записывает в NewActorClass значение AAvaShapeActor::StaticClass()
17 Записывает в MeshSize значение UAvaShapesEditorShapeToolBase::DefaultParameters.Size
```

<a id="sym-847730"></a>

## UAvaShapeFactory::SetMeshClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 20 · function

```
void UAvaShapeFactory::SetMeshClass(TSubclassOf<UAvaShapeDynamicMeshBase> InMeshClass)
```

Выполняет присваивание MeshClass из InMeshClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в MeshClass значение InMeshClass
```

<a id="sym-847731"></a>

## UAvaShapeFactory::SetMeshSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 25 · function

```
void UAvaShapeFactory::SetMeshSize(const FVector & InMeshSize)
```

Выполняет присваивание MeshSize из InMeshSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в MeshSize значение InMeshSize
```

<a id="sym-847732"></a>

## UAvaShapeFactory::SetMeshFunction

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 30 · function

```
void UAvaShapeFactory::SetMeshFunction(TFunction<void (UAvaShapeDynamicMeshBase *)> InFunction)
```

Выполняет присваивание MeshFunction из InFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в MeshFunction значение InFunction
```

<a id="sym-847733"></a>

## UAvaShapeFactory::SetMeshNameOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 35 · function

```
void UAvaShapeFactory::SetMeshNameOverride(const TOptional<FString> & InMeshNameOverride)
```

Выполняет присваивание MeshNameOverride из InMeshNameOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в MeshNameOverride значение InMeshNameOverride
```

<a id="sym-847734"></a>

## UAvaShapeFactory::CanCreateActorFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 40 · function

```
bool UAvaShapeFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 40–53

```
42 Если (!MeshClass)
44   Возвращает false
47 Если (const UClass* AssetClass = AssetData.GetClass(EResolveClass::Yes))
49   Возвращает AssetClass->IsChildOf(NewActorClass)
52 Возвращает false
```

<a id="sym-847735"></a>

## UAvaShapeFactory::GetDefaultActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 55 · function

```
AActor * UAvaShapeFactory::GetDefaultActor(const FAssetData & AssetData)
```

AST · строки 55–58

```
57 Возвращает Cast<AActor>(AAvaShapeActor::StaticClass()->GetDefaultObject())
```

<a id="sym-847736"></a>

## UAvaShapeFactory::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 60 · function

```
AActor * UAvaShapeFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 60–91

```
62 Объявляет — UWorld* World = InLevel->GetWorld();
64 Если (!World)
66   Возвращает nullptr
69 Объявляет — FActorSpawnParameters Params;
70 Записывает в Params.OverrideLevel значение InLevel
71 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
72 Записывает в Params.bNoFail значение true
73 Записывает в Params.ObjectFlags значение RF_Transactional
75 Объявляет — AAvaShapeActor* ShapeActor = World->SpawnActor<AAvaShapeActor>(AAvaShapeActor::StaticClass(), InTransform, Params);
77 Объявляет — UAvaShapeDynamicMeshBase* MeshBase = NewObject<UAvaShapeDynamicMeshBase>(ShapeActor, MeshClass.Get());
78 Вызывает MeshBase->SetSize3D(MeshSize)
80 Объявляет — const FAvaShapeParametricMaterial DefaultParametricMaterial;
81 Вызывает MeshBase->SetParametricMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, DefaultParametricMaterial)
83 Если (MeshFunction.IsSet())
85   Вызывает MeshFunction(MeshBase)
88 Вызывает ShapeActor->SetDynamicMesh(MeshBase)
90 Возвращает ShapeActor
```

<a id="sym-847737"></a>

## UAvaShapeFactory::PostSpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 93 · function

```
void UAvaShapeFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

AST · строки 93–101

```
95 Вызывает Super::PostSpawnActor(InAsset, InNewActor)
97 Если (AAvaShapeActor* NewShapeActor = Cast<AAvaShapeActor>(InNewActor))
99   Вызывает FActorLabelUtilities::RenameExistingActor(NewShapeActor, MeshNameOverride.Get(NewShapeActor->GetDefaultActorLabel()), /** Unique*/true)
```

<a id="sym-847738"></a>

## UAvaShapeFactory::PostPlaceAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 103 · function

```
void UAvaShapeFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 103–116

```
105 Вызывает Super::PostPlaceAsset(InHandle, InPlacementInfo, InPlacementOptions)
107 Если (!InPlacementOptions.bIsCreatingPreviewElements && FEngineAnalytics::IsAvailable())
109   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
110   Вызывает Attributes.Reserve(3)
111   Вызывает Attributes.Emplace(TEXT("ToolClass"), GetNameSafe(GetClass()))
112   Вызывает Attributes.Emplace(TEXT("ActorClass"), GetNameSafe(NewActorClass))
113   Вызывает Attributes.Emplace(TEXT("SubobjectClass"), GetNameSafe(MeshClass))
114   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.PlaceActor"), Attributes)
```

<a id="sym-847739"></a>

## UAvaShapeFactory::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.cpp, строка 118 · function

```
FString UAvaShapeFactory::GetDefaultActorLabel(UObject * InAsset) const
```

AST · строки 118–129

```
120 Если (const UClass* AssetClass = Cast<UClass>(InAsset))
122   Если (const AAvaShapeActor* CDO = AssetClass->GetDefaultObject<AAvaShapeActor>())
124     Возвращает MeshNameOverride.Get(CDO->GetDefaultActorLabel())
128 Возвращает Super::GetDefaultActorLabel(InAsset)
```

<a id="sym-847740"></a>

## UAvaShapeFactory::UAvaShapeFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 18 · prototype

```
UAvaShapeFactory::UAvaShapeFactory()
```

[Разбор связанной реализации](symbols-0848.md#sym-847729)

<a id="sym-847741"></a>

## UAvaShapeFactory::SetMeshClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 20 · prototype

```
void UAvaShapeFactory::SetMeshClass(TSubclassOf<UAvaShapeDynamicMeshBase> InMeshClass)
```

[Разбор связанной реализации](symbols-0848.md#sym-847730)

<a id="sym-847742"></a>

## UAvaShapeFactory::SetMeshSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 21 · prototype

```
void UAvaShapeFactory::SetMeshSize(const FVector & InMeshSize)
```

[Разбор связанной реализации](symbols-0848.md#sym-847731)

<a id="sym-847743"></a>

## UAvaShapeFactory::SetMeshFunction

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 22 · prototype

```
void UAvaShapeFactory::SetMeshFunction(TFunction<void (UAvaShapeDynamicMeshBase *)> InFunction)
```

[Разбор связанной реализации](symbols-0848.md#sym-847732)

<a id="sym-847744"></a>

## UAvaShapeFactory::SetMeshNameOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 23 · prototype

```
void UAvaShapeFactory::SetMeshNameOverride(const TOptional<FString> & InMeshNameOverride)
```

[Разбор связанной реализации](symbols-0848.md#sym-847733)

<a id="sym-847745"></a>

## UAvaShapeFactory::CanCreateActorFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 27 · prototype

```
bool UAvaShapeFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0848.md#sym-847734)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-847746"></a>

## UAvaShapeFactory::GetDefaultActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 28 · prototype

```
AActor * UAvaShapeFactory::GetDefaultActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0848.md#sym-847735)

<a id="sym-847747"></a>

## UAvaShapeFactory::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 29 · prototype

```
AActor * UAvaShapeFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0848.md#sym-847736)

<a id="sym-847748"></a>

## UAvaShapeFactory::PostSpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 30 · prototype

```
void UAvaShapeFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0848.md#sym-847737)

<a id="sym-847749"></a>

## UAvaShapeFactory::PostPlaceAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 31 · prototype

```
void UAvaShapeFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-0848.md#sym-847738)

<a id="sym-847750"></a>

## UAvaShapeFactory::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapeFactory.h, строка 32 · prototype

```
FString UAvaShapeFactory::GetDefaultActorLabel(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847739)

<a id="sym-847751"></a>

## FAvaShapesEditorCommands::FAvaShapesEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.cpp, строка 8 · function

```
FAvaShapesEditorCommands::FAvaShapesEditorCommands()
```

AST · строки 8–16

```
9 Инициализирует — : TCommands<FAvaShapesEditorCommands>( TEXT("AvaShapesEditor") , LOCTEXT("MotionDesignShapesEditor", "Motion Design Shapes Editor") , NAME_None , FAvaShapesEditorStyle::Get().GetStyleSetName() )
15 Пустое тело функции.
```

<a id="sym-847752"></a>

## FAvaShapesEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.cpp, строка 18 · function

```
void FAvaShapesEditorCommands::RegisterCommands()
```

AST · строки 18–22

```
20 Вызывает Register2DCommands()
21 Вызывает Register3DCommands()
```

<a id="sym-847753"></a>

## FAvaShapesEditorCommands::Register2DCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.cpp, строка 24 · function

```
void FAvaShapesEditorCommands::Register2DCommands()
```

AST · строки 24–85

```
26 Вызывает UI_COMMAND(Tool_Shape_2DArrow , "Arrow" , "Create a 2D Arrow Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
32 Вызывает UI_COMMAND(Tool_Shape_Chevron , "Chevron" , "Create a 2D Chevron Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
38 Вызывает UI_COMMAND(Tool_Shape_Ellipse , "Ellipse" , "Create an 2D Ellipse Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
44 Вызывает UI_COMMAND(Tool_Shape_IrregularPoly , "Freehand Polygon" , "Create a 2D Freehand Polygon Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
50 Вызывает UI_COMMAND(Tool_Shape_Line , "Line" , "Create a 2D Line Shape in the viewport.\n\n- Holding shift will snap the line to 15 degree increments." , EUserInterfaceActionType::ToggleButton , FInputChord())
56 Вызывает UI_COMMAND(Tool_Shape_NGon , "Regular Polygon" , "Create a 2D Regular Polygon Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
62 Вызывает UI_COMMAND(Tool_Shape_Rectangle , "Rectangle" , "Create a 2D Rectangle Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
68 Вызывает UI_COMMAND(Tool_Shape_Square , "Square" , "Create a 2D Square Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
74 Вызывает UI_COMMAND(Tool_Shape_Ring , "Ring" , "Create a 2D Ring Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
80 Вызывает UI_COMMAND(Tool_Shape_Star , "Star" , "Create a 2D Star Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-847754"></a>

## FAvaShapesEditorCommands::Register3DCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.cpp, строка 87 · function

```
void FAvaShapesEditorCommands::Register3DCommands()
```

AST · строки 87–118

```
89 Вызывает UI_COMMAND(Tool_Shape_Cone , "Cone" , "Create a Cone Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
95 Вызывает UI_COMMAND(Tool_Shape_Cylinder , "Cylinder" , "Create a Cylinder Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
101 Вызывает UI_COMMAND(Tool_Shape_Cube , "Cube" , "Create a Cube Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
107 Вызывает UI_COMMAND(Tool_Shape_Sphere , "Sphere" , "Create a Sphere Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
113 Вызывает UI_COMMAND(Tool_Shape_Torus , "Torus" , "Create a Torus Shape in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-847755"></a>

## FAvaShapesEditorCommands::FAvaShapesEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.h, строка 10 · prototype

```
FAvaShapesEditorCommands::FAvaShapesEditorCommands()
```

[Разбор связанной реализации](symbols-0848.md#sym-847751)

<a id="sym-847756"></a>

## FAvaShapesEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.h, строка 13 · prototype

```
void FAvaShapesEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0848.md#sym-847752)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-847757"></a>

## FAvaShapesEditorCommands::Register2DCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.h, строка 16 · prototype

```
void FAvaShapesEditorCommands::Register2DCommands()
```

[Разбор связанной реализации](symbols-0848.md#sym-847753)

<a id="sym-847758"></a>

## FAvaShapesEditorCommands::Register3DCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorCommands.h, строка 17 · prototype

```
void FAvaShapesEditorCommands::Register3DCommands()
```

[Разбор связанной реализации](symbols-0848.md#sym-847754)

<a id="sym-847759"></a>

## FAvaShapesEditorStyle::FAvaShapesEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorStyle.cpp, строка 11 · function

```
FAvaShapesEditorStyle::FAvaShapesEditorStyle()
```

AST · строки 11–58

```
12 Инициализирует — : FSlateStyleSet(TEXT("AvaShapesEditor"))
14 Объявляет — const FVector2f Icon16x16(16.0f, 16.0f);
16 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
17 Вызывает check(Plugin.IsValid())
19 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
22 Вызывает Set("ClassIcon.AvaShape2DArrowDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/arrow", Icon16x16))
23 Вызывает Set("ClassIcon.AvaShapeChevronDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/chevron", Icon16x16))
24 Вызывает Set("ClassIcon.AvaShapeConeDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/cone", Icon16x16))
25 Вызывает Set("ClassIcon.AvaShapeCubeDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/cube", Icon16x16))
26 Вызывает Set("ClassIcon.AvaShapeRoundedPolygonDynamicMesh", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Toolbar_Primitive", Icon16x16))
27 Вызывает Set("ClassIcon.AvaShapeSphereDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/sphere", Icon16x16))
28 Вызывает Set("ClassIcon.AvaShapeTorusDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/torus", Icon16x16))
29 Вызывает Set("ClassIcon.AvaShapeStarDynamicMesh", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Favorite", Icon16x16))
30 Вызывает Set("ClassIcon.AvaShapeLineDynamicMesh", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/minus", Icon16x16))
31 Вызывает Set("ClassIcon.AvaShapeRectangleDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/rectangle", Icon16x16))
32 Вызывает Set("ClassIcon.AvaShapeNGonDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/regularpolygon", Icon16x16))
33 Вызывает Set("ClassIcon.AvaShapeIrregularPolygonDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/irregularpolygon", Icon16x16))
34 Вызывает Set("ClassIcon.AvaShapeEllipseDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/circle", Icon16x16))
35 Вызывает Set("ClassIcon.AvaShapeRingDynamicMesh", new IMAGE_BRUSH("Icons/ToolboxIcons/ring", Icon16x16))
36 Вызывает Set("ClassIcon.AvaShapeShapeActor", new IMAGE_BRUSH("Icons/ToolboxIcons/regularpolygon", Icon16x16))
39 Вызывает Set("AvaShapesEditor.Tool_Shape_2DArrow", new IMAGE_BRUSH("Icons/ToolboxIcons/arrow", Icon16x16))
40 Вызывает Set("AvaShapesEditor.Tool_Shape_Chevron", new IMAGE_BRUSH("Icons/ToolboxIcons/chevron", Icon16x16))
41 Вызывает Set("AvaShapesEditor.Tool_Shape_Ellipse", new IMAGE_BRUSH("Icons/ToolboxIcons/circle", Icon16x16))
42 Вызывает Set("AvaShapesEditor.Tool_Shape_IrregularPoly", new IMAGE_BRUSH("Icons/ToolboxIcons/irregularpolygon", Icon16x16))
43 Вызывает Set("AvaShapesEditor.Tool_Shape_Line", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/minus", Icon16x16))
44 Вызывает Set("AvaShapesEditor.Tool_Shape_NGon", new IMAGE_BRUSH("Icons/ToolboxIcons/regularpolygon", Icon16x16))
45 Вызывает Set("AvaShapesEditor.Tool_Shape_Rectangle", new IMAGE_BRUSH("Icons/ToolboxIcons/rectangle", Icon16x16))
46 Вызывает Set("AvaShapesEditor.Tool_Shape_Square", new IMAGE_BRUSH("Icons/ToolboxIcons/roundedsquare", Icon16x16))
47 Вызывает Set("AvaShapesEditor.Tool_Shape_Ring", new IMAGE_BRUSH("Icons/ToolboxIcons/ring", Icon16x16))
48 Вызывает Set("AvaShapesEditor.Tool_Shape_Star", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Favorite", Icon16x16))
51 Вызывает Set("AvaShapesEditor.Tool_Shape_Cone", new IMAGE_BRUSH("Icons/ToolboxIcons/cone", Icon16x16))
52 Вызывает Set("AvaShapesEditor.Tool_Shape_Cylinder", new IMAGE_BRUSH("Icons/ToolboxIcons/cylinder", Icon16x16))
53 Вызывает Set("AvaShapesEditor.Tool_Shape_Cube", new IMAGE_BRUSH("Icons/ToolboxIcons/cube", Icon16x16))
54 Вызывает Set("AvaShapesEditor.Tool_Shape_Sphere", new IMAGE_BRUSH("Icons/ToolboxIcons/sphere", Icon16x16))
55 Вызывает Set("AvaShapesEditor.Tool_Shape_Torus", new IMAGE_BRUSH("Icons/ToolboxIcons/torus", Icon16x16))
57 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-847760"></a>

## FAvaShapesEditorStyle::~FAvaShapesEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorStyle.cpp, строка 60 · function

```
FAvaShapesEditorStyle::~FAvaShapesEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-847761"></a>

## FAvaShapesEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorStyle.h, строка 10 · function

```
FAvaShapesEditorStyle & FAvaShapesEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaShapesEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-847762"></a>

## FAvaShapesEditorStyle::FAvaShapesEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvaShapesEditorStyle.h, строка 16 · prototype

```
FAvaShapesEditorStyle::FAvaShapesEditorStyle()
```

[Разбор связанной реализации](symbols-0848.md#sym-847759)

<a id="sym-847763"></a>

## FAvalancheShapesEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.cpp, строка 64 · function

```
void FAvalancheShapesEditorModule::StartupModule()
```

AST · строки 64–98

```
66 Вызывает FAvaShapesEditorCommands::Register()
68 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvalancheShapesEditorModule::RegisterVisualizers)
70 Объявляет — IAvaComponentVisualizersSettings* AvaVisSettings = IAvalancheComponentVisualizersModule::Get().GetSettings();
72 Объявляет — auto RegisterDefaultSprite = [AvaVisSettings](FName InName, const TCHAR* InPath) { UTexture2D* Sprite = LoadObject<UTexture2D>(nullptr, InPath); AvaVisSettings->SetDefaultVisualizerSprite(InName, Sprite); };
78 Вызывает RegisterDefaultSprite(UE::AvaShapes::BevelSprite, TEXT("Texture2D'/Avalanche/EditorResources/NewBevelHandle.NewBevelHandle'"))
79 Вызывает RegisterDefaultSprite(UE::AvaShapes::BreakSideSprite, TEXT("Texture2D'/Engine/EditorResources/S_Emitter.S_Emitter'"))
80 Вызывает RegisterDefaultSprite(UE::AvaShapes::ColorSelectionSprite, TEXT("Texture2D'/Engine/EditorResources/S_ReflActorIcon.S_ReflActorIcon'"))
81 Вызывает RegisterDefaultSprite(UE::AvaShapes::CornerSprite, TEXT("Texture2D'/Avalanche/EditorResources/Bevel.Bevel'"))
82 Вызывает RegisterDefaultSprite(UE::AvaShapes::DepthSprite, TEXT("Texture2D'/Engine/EditorResources/S_Terrain.S_Terrain'"))
83 Вызывает RegisterDefaultSprite(UE::AvaShapes::InnerSizeSprite, TEXT("Texture2D'/Engine/EditorResources/S_RadForce.S_RadForce'"))
84 Вызывает RegisterDefaultSprite(UE::AvaShapes::LinearGradientSprite, TEXT("Texture2D'/Avalanche/EditorResources/LinearGradient.LinearGradient'"))
85 Вызывает RegisterDefaultSprite(UE::AvaShapes::NumPointsSprite, TEXT("Texture2D'/Engine/EditorResources/S_Emitter.S_Emitter'"))
86 Вызывает RegisterDefaultSprite(UE::AvaShapes::NumSidesSprite, TEXT("Texture2D'/Engine/EditorResources/S_Emitter.S_Emitter'"))
87 Вызывает RegisterDefaultSprite(UE::AvaShapes::SizeSprite, TEXT("Texture2D'/Avalanche/EditorResources/NewSizeHandle.NewSizeHandle'"))
88 Вызывает RegisterDefaultSprite(UE::AvaShapes::SlantSprite, TEXT("Texture2D'/Avalanche/EditorResources/Slant.Slant'"))
89 Вызывает RegisterDefaultSprite(UE::AvaShapes::TextMaxHeightSprite, TEXT("Texture2D'/Engine/EngineResources/Cursors/SplitterVert.SplitterVert'"))
90 Вызывает RegisterDefaultSprite(UE::AvaShapes::TextMaxWidthSprite, TEXT("Texture2D'/Engine/EngineResources/Cursors/SplitterHorz.SplitterHorz'"))
91 Вызывает RegisterDefaultSprite(UE::AvaShapes::TextScaleProportionallySprite, TEXT("Texture2D'/Engine/EditorResources/S_TextRenderActorIcon.S_TextRenderActorIcon'"))
92 Вызывает RegisterDefaultSprite(UE::AvaShapes::UVSprite, TEXT("Texture2D'/Engine/EditorResources/MatInstActSprite.MatInstActSprite'"))
94 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
95 Записывает в TrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FAvaShapeRectCornerTrackEditor::CreateTrackEditor))
97 Вызывает FAvaViewportColorPickerActorClassRegistry::RegisterDefaultClassAdapter<AAvaShapeActor>()
```

<a id="sym-847764"></a>

## FAvalancheShapesEditorModule::StartupModule::__anonf6a7ee510102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.cpp, строка 73 · function

```
FAvalancheShapesEditorModule::StartupModule::__anonf6a7ee510102(FName InName, const TCHAR* InPath)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [AvaVisSettings]
74 Объявляет — UTexture2D* Sprite = LoadObject<UTexture2D>(nullptr, InPath);
75 Вызывает AvaVisSettings->SetDefaultVisualizerSprite(InName, Sprite)
```

<a id="sym-847765"></a>

## FAvalancheShapesEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.cpp, строка 100 · function

```
void FAvalancheShapesEditorModule::ShutdownModule()
```

AST · строки 100–112

```
102 Вызывает FAvaShapesEditorCommands::Unregister()
104 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
106 Если (FModuleManager::Get().IsModuleLoaded("Sequencer"))
108   Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
109   Вызывает SequencerModule.UnRegisterTrackEditor(TrackEditorHandle)
110   Вызывает TrackEditorHandle.Reset()
```

<a id="sym-847766"></a>

## FAvalancheShapesEditorModule::RegisterVisualizers

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.cpp, строка 114 · function

```
void FAvalancheShapesEditorModule::RegisterVisualizers()
```

AST · строки 114–132

```
117 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShape2DArrowDynamicMesh, FAvaShape2DDynamicMeshVisualizer>(&Visualizers)
118 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeChevronDynamicMesh, FAvaShape2DDynamicMeshVisualizer>(&Visualizers)
119 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeEllipseDynamicMesh, FAvaShapeEllipseDynamicMeshVisualizer>(&Visualizers)
120 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeIrregularPolygonDynamicMesh, FAvaShapeIrregularPolygonDynamicMeshVisualizer>(&Visualizers)
121 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeLineDynamicMesh, FAvaShapeLineDynamicMeshVisualizer>(&Visualizers)
122 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeNGonDynamicMesh, FAvaShapeNGonDynamicMeshVisualizer>(&Visualizers)
123 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeRectangleDynamicMesh, FAvaShapeRectangleDynamicMeshVisualizer>(&Visualizers)
124 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeRingDynamicMesh, FAvaShapeRingDynamicMeshVisualizer>(&Visualizers)
125 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeStarDynamicMesh, FAvaShapeStarDynamicMeshVisualizer>(&Visualizers)
128 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeConeDynamicMesh, FAvaShapeConeDynamicMeshVisualizer>(&Visualizers)
129 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeCubeDynamicMesh, FAvaShapeCubeDynamicMeshVisualizer>(&Visualizers)
130 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeSphereDynamicMesh, FAvaShapeSphereDynamicMeshVisualizer>(&Visualizers)
131 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UAvaShapeTorusDynamicMesh, FAvaShapeTorusDynamicMeshVisualizer>(&Visualizers)
```

<a id="sym-847767"></a>

## FAvalancheShapesEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.h, строка 16 · prototype

```
void FAvalancheShapesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0848.md#sym-847763)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-847768"></a>

## FAvalancheShapesEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.h, строка 17 · prototype

```
void FAvalancheShapesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0848.md#sym-847765)

<a id="sym-847769"></a>

## FAvalancheShapesEditorModule::RegisterVisualizers

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/AvalancheShapesEditorModule.h, строка 22 · prototype

```
void FAvalancheShapesEditorModule::RegisterVisualizers()
```

[Разбор связанной реализации](symbols-0848.md#sym-847766)

<a id="sym-847770"></a>

## UAvaShapesEditorShapeAreaToolBase::UAvaShapesEditorShapeAreaToolBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.cpp, строка 14 · function

```
UAvaShapesEditorShapeAreaToolBase::UAvaShapesEditorShapeAreaToolBase()
```

AST · строки 14–17

```
16 Записывает в ViewportPlannerClass значение UAvaInteractiveToolsToolViewportAreaPlanner::StaticClass()
```

<a id="sym-847771"></a>

## UAvaShapesEditorShapeAreaToolBase::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.cpp, строка 19 · function

```
AActor * UAvaShapesEditorShapeAreaToolBase::SpawnActor(TSubclassOf<AActor> InActorClass,EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,bool bInPreview,FString * InActorLabelOverride)
```

AST · строки 19–30

```
22 Объявляет — AActor* NewActor = Super::SpawnActor(InActorClass, InViewportStatus, InViewportPosition, bInPreview, InActorLabelOverride);
24 Если (!bPerformingDefaultAction)
26   Вызывает UpdateShapeSize(Cast<AAvaShapeActor>(NewActor))
29 Возвращает NewActor
```

<a id="sym-847772"></a>

## UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.cpp, строка 32 · function

```
void UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerUpdate()
```

AST · строки 32–70

```
34 Вызывает Super::OnViewportPlannerUpdate()
36 Если (UAvaInteractiveToolsToolViewportAreaPlanner* AreaPlanner = Cast<UAvaInteractiveToolsToolViewportAreaPlanner>(ViewportPlanner))
38   Если (AreaPlanner->HasStarted())
40     Если (!PreviewActor)
42       Записывает в PreviewActor значение SpawnActor(ActorClass, true)
45     Если (PreviewActor)
47       Объявляет — const FVector2f ViewportPosition = AreaPlanner->GetCenterPosition();
49       Объявляет — UWorld* World;
50       Объявляет — FVector NewLocation;
51       Объявляет — FRotator NewRotation;
53       Если (ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, ViewportPosition, World, NewLocation, NewRotation))
55         Вызывает PreviewActor->SetActorRotation(NewRotation)
57         Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(PreviewActor))
59           Если (UAvaShapeDynamicMeshBase* DynMesh = ShapeActor->GetDynamicMesh())
61             Вызывает DynMesh->SetMeshRegenWorldLocation(NewLocation)
66       Вызывает UpdateShapeSize(Cast<AAvaShapeActor>(PreviewActor))
```

<a id="sym-847773"></a>

## UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.cpp, строка 72 · function

```
void UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerComplete()
```

AST · строки 72–80

```
74 Если (UAvaInteractiveToolsToolViewportAreaPlanner* AreaPlanner = Cast<UAvaInteractiveToolsToolViewportAreaPlanner>(ViewportPlanner))
76   Записывает в SpawnedActor значение SpawnActor(ActorClass, EAvaViewportStatus::Focused, AreaPlanner->GetCenterPosition(), /* Preview */ false)
79 Вызывает Super::OnViewportPlannerComplete()
```

<a id="sym-847774"></a>

## UAvaShapesEditorShapeAreaToolBase::UpdateShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.cpp, строка 82 · function

```
void UAvaShapesEditorShapeAreaToolBase::UpdateShapeSize(AAvaShapeActor * InShapeActor) const
```

AST · строки 82–96

```
84 Если (!InShapeActor)
86   Завершает вызов без значения
89 Если (UAvaInteractiveToolsToolViewportAreaPlanner* AreaPlanner = Cast<UAvaInteractiveToolsToolViewportAreaPlanner>(ViewportPlanner))
91   Если (AreaPlanner->HasStarted())
93     Вызывает SetShapeSize(InShapeActor, AreaPlanner->GetWorldSize())
```

<a id="sym-847775"></a>

## UAvaShapesEditorShapeAreaToolBase::UAvaShapesEditorShapeAreaToolBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.h, строка 19 · prototype

```
UAvaShapesEditorShapeAreaToolBase::UAvaShapesEditorShapeAreaToolBase()
```

[Разбор связанной реализации](symbols-0848.md#sym-847770)

<a id="sym-847776"></a>

## UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.h, строка 22 · prototype

```
void UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerUpdate()
```

[Разбор связанной реализации](symbols-0848.md#sym-847772)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847777"></a>

## UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.h, строка 23 · prototype

```
void UAvaShapesEditorShapeAreaToolBase::OnViewportPlannerComplete()
```

[Разбор связанной реализации](symbols-0848.md#sym-847773)

<a id="sym-847778"></a>

## UAvaShapesEditorShapeAreaToolBase::UpdateShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.h, строка 27 · prototype

```
void UAvaShapesEditorShapeAreaToolBase::UpdateShapeSize(AAvaShapeActor * InShapeActor) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847774)

<a id="sym-847779"></a>

## UAvaShapesEditorShapeAreaToolBase::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeAreaToolBase.h, строка 30 · prototype

```
AActor * UAvaShapesEditorShapeAreaToolBase::SpawnActor(TSubclassOf<AActor> InActorClass,EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,bool bInPreview,FString * InActorLabelOverride=nullptr)
```

[Разбор связанной реализации](symbols-0848.md#sym-847771)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847780"></a>

## UAvaShapesEditorShapeTool2DArrow::UAvaShapesEditorShapeTool2DArrow

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeTool2DArrow.cpp, строка 9 · function

```
UAvaShapesEditorShapeTool2DArrow::UAvaShapesEditorShapeTool2DArrow()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShape2DArrowDynamicMesh::StaticClass()
```

<a id="sym-847781"></a>

## UAvaShapesEditorShapeTool2DArrow::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeTool2DArrow.cpp, строка 14 · function

```
void UAvaShapesEditorShapeTool2DArrow::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_2DArrow
20 Записывает в ToolParameters.Priority значение 7000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShape2DArrowDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847782"></a>

## UAvaShapesEditorShapeTool2DArrow::UAvaShapesEditorShapeTool2DArrow

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeTool2DArrow.h, строка 14 · prototype

```
UAvaShapesEditorShapeTool2DArrow::UAvaShapesEditorShapeTool2DArrow()
```

[Разбор связанной реализации](symbols-0848.md#sym-847780)

<a id="sym-847783"></a>

## UAvaShapesEditorShapeTool2DArrow::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeTool2DArrow.h, строка 18 · prototype

```
void UAvaShapesEditorShapeTool2DArrow::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847781)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847784"></a>

## UAvaShapesEditorShapeToolBase::UAvaShapesEditorShapeToolBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.cpp, строка 16 · function

```
UAvaShapesEditorShapeToolBase::UAvaShapesEditorShapeToolBase()
```

AST · строки 16–19

```
18 Записывает в ActorClass значение AAvaShapeActor::StaticClass()
```

<a id="sym-847785"></a>

## UAvaShapesEditorShapeToolBase::OnBegin

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.cpp, строка 21 · function

```
bool UAvaShapesEditorShapeToolBase::OnBegin()
```

AST · строки 21–29

```
23 Если (ShapeClass == nullptr)
25   Возвращает false
28 Возвращает Super::OnBegin()
```

<a id="sym-847786"></a>

## UAvaShapesEditorShapeToolBase::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.cpp, строка 31 · function

```
void UAvaShapesEditorShapeToolBase::OnActorSpawned(AActor * InActor)
```

AST · строки 31–39

```
33 Вызывает Super::OnActorSpawned(InActor)
35 Если (const AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(InActor))
37   Вызывает SetToolkitSettingsObject(ShapeActor->GetDynamicMesh())
```

<a id="sym-847787"></a>

## UAvaShapesEditorShapeToolBase::SetShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.cpp, строка 41 · function

```
void UAvaShapesEditorShapeToolBase::SetShapeSize(AAvaShapeActor * InShapeActor,const FVector2D & InShapeSize) const
```

AST · строки 41–68

```
43 Если (!InShapeActor)
45   Завершает вызов без значения
48 Объявляет — UAvaShapeDynamicMeshBase* MeshBase = InShapeActor->GetDynamicMesh();
50 Если (!MeshBase)
52   Завершает вызов без значения
55 Если (UAvaShape2DDynMeshBase* Mesh2D = Cast<UAvaShape2DDynMeshBase>(MeshBase))
57   Вызывает Mesh2D->SetSize2D(InShapeSize)
59 Иначе
59   Если (UAvaShape3DDynMeshBase* Mesh3D = Cast<UAvaShape3DDynMeshBase>(MeshBase))
61     Объявляет — const FVector Size3D = Mesh3D->GetSize3D();
62     Вызывает Mesh3D->SetSize3D({Size3D.X, InShapeSize.X, InShapeSize.Y})
64   Иначе
66     Вызывает checkNoEntry()
```

<a id="sym-847788"></a>

## UAvaShapesEditorShapeToolBase::UseIdentityLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.cpp, строка 70 · function

```
bool UAvaShapesEditorShapeToolBase::UseIdentityLocation() const
```

AST · строки 70–73

```
72 Возвращает bPerformingDefaultAction
```

<a id="sym-847789"></a>

## UAvaShapesEditorShapeToolBase::FShapeFactoryParameters::__anon5b3fd5af0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 24 · function

```
UAvaShapesEditorShapeToolBase::FShapeFactoryParameters::__anon5b3fd5af0102(UAvaShapeDynamicMeshBase*)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Пустое тело функции.
```

<a id="sym-847790"></a>

## UAvaShapesEditorShapeToolBase::UAvaShapesEditorShapeToolBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 30 · prototype

```
UAvaShapesEditorShapeToolBase::UAvaShapesEditorShapeToolBase()
```

[Разбор связанной реализации](symbols-0848.md#sym-847784)

<a id="sym-847791"></a>

## UAvaShapesEditorShapeToolBase::CreateFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 35 · function

```
UAvaShapeFactory * UAvaShapesEditorShapeToolBase::CreateFactory(const FShapeFactoryParameters & InParameters=DefaultParameters)
```

AST · строки 35–43

```
37 Объявляет — UAvaShapeFactory* Factory = CreateActorFactory<UAvaShapeFactory>();
38 Вызывает Factory->SetMeshClass(InMeshClass::StaticClass())
39 Вызывает Factory->SetMeshSize(InParameters.Size)
40 Вызывает Factory->SetMeshFunction(InParameters.Functor)
41 Вызывает Factory->SetMeshNameOverride(InParameters.NameOverride)
42 Возвращает Factory
```

<a id="sym-847792"></a>

## UAvaShapesEditorShapeToolBase::OnBegin

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 46 · prototype

```
bool UAvaShapesEditorShapeToolBase::OnBegin()
```

[Разбор связанной реализации](symbols-0848.md#sym-847785)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847793"></a>

## UAvaShapesEditorShapeToolBase::UseIdentityLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 50 · prototype

```
bool UAvaShapesEditorShapeToolBase::UseIdentityLocation() const
```

[Разбор связанной реализации](symbols-0848.md#sym-847788)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847794"></a>

## UAvaShapesEditorShapeToolBase::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 51 · prototype

```
void UAvaShapesEditorShapeToolBase::OnActorSpawned(AActor * InActor)
```

[Разбор связанной реализации](symbols-0848.md#sym-847786)

<a id="sym-847795"></a>

## UAvaShapesEditorShapeToolBase::SetShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolBase.h, строка 54 · prototype

```
void UAvaShapesEditorShapeToolBase::SetShapeSize(AAvaShapeActor * InShapeActor,const FVector2D & InShapeSize) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847787)

<a id="sym-847796"></a>

## UAvaShapesEditorShapeToolChevron::UAvaShapesEditorShapeToolChevron

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolChevron.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolChevron::UAvaShapesEditorShapeToolChevron()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeChevronDynamicMesh::StaticClass()
```

<a id="sym-847797"></a>

## UAvaShapesEditorShapeToolChevron::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolChevron.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolChevron::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Chevron
20 Записывает в ToolParameters.Priority значение 8000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeChevronDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847798"></a>

## UAvaShapesEditorShapeToolChevron::UAvaShapesEditorShapeToolChevron

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolChevron.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolChevron::UAvaShapesEditorShapeToolChevron()
```

[Разбор связанной реализации](symbols-0848.md#sym-847796)

<a id="sym-847799"></a>

## UAvaShapesEditorShapeToolChevron::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolChevron.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolChevron::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847797)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847800"></a>

## UAvaShapesEditorShapeToolCone::UAvaShapesEditorShapeToolCone

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCone.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolCone::UAvaShapesEditorShapeToolCone()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeConeDynamicMesh::StaticClass()
```

<a id="sym-847801"></a>

## UAvaShapesEditorShapeToolCone::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCone.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolCone::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–43

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ConeToolParameters = CreateDefaultToolParameters();
19 Записывает в ConeToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Cone
20 Записывает в ConeToolParameters.Priority значение 3000
21 Вызывает ConeToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeConeDynamicMesh>())
22 Записывает в ConeToolParameters.ToolIdentifier значение TEXT("Parametric Cone Tool")
24 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName3D, MoveTemp(ConeToolParameters))
26 Объявляет — const FShapeFactoryParameters CylinderFactoryParameters = { .Functor = [](UAvaShapeDynamicMeshBase* InMesh) { UAvaShapeConeDynamicMesh* Cone = Cast<UAvaShapeConeDynamicMesh>(InMesh); Cone->SetTopRadius(1.f); }, .NameOverride = FString("Cylinder"), };
36 Объявляет — FAvaInteractiveToolsToolParameters CylinderToolParameters = CreateDefaultToolParameters();
37 Записывает в CylinderToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Cylinder
38 Записывает в CylinderToolParameters.Priority значение 3000
39 Вызывает CylinderToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeConeDynamicMesh>(CylinderFactoryParameters))
40 Записывает в CylinderToolParameters.ToolIdentifier значение TEXT("Parametric Cylinder Tool")
42 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName3D, MoveTemp(CylinderToolParameters))
```

<a id="sym-847802"></a>

## UAvaShapesEditorShapeToolCone::OnRegisterTool::__anon40d353540102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCone.cpp, строка 29 · function

```
UAvaShapesEditorShapeToolCone::OnRegisterTool::__anon40d353540102()
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — []
30 Объявляет — UAvaShapeConeDynamicMesh* Cone = Cast<UAvaShapeConeDynamicMesh>(InMesh);
31 Вызывает Cone->SetTopRadius(1.f)
```

<a id="sym-847803"></a>

## UAvaShapesEditorShapeToolCone::UAvaShapesEditorShapeToolCone

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCone.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolCone::UAvaShapesEditorShapeToolCone()
```

[Разбор связанной реализации](symbols-0848.md#sym-847800)

<a id="sym-847804"></a>

## UAvaShapesEditorShapeToolCone::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCone.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolCone::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847801)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847805"></a>

## UAvaShapesEditorShapeToolCube::UAvaShapesEditorShapeToolCube

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCube.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolCube::UAvaShapesEditorShapeToolCube()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeCubeDynamicMesh::StaticClass()
```

<a id="sym-847806"></a>

## UAvaShapesEditorShapeToolCube::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCube.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolCube::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–25

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Cube
20 Записывает в ToolParameters.Priority значение 1000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeCubeDynamicMesh>())
22 Записывает в ToolParameters.ToolIdentifier значение TEXT("Parametric Cube Tool")
24 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName3D, MoveTemp(ToolParameters))
```

<a id="sym-847807"></a>

## UAvaShapesEditorShapeToolCube::UAvaShapesEditorShapeToolCube

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCube.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolCube::UAvaShapesEditorShapeToolCube()
```

[Разбор связанной реализации](symbols-0848.md#sym-847805)

<a id="sym-847808"></a>

## UAvaShapesEditorShapeToolCube::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolCube.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolCube::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847806)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847809"></a>

## UAvaShapesEditorShapeToolEllipse::UAvaShapesEditorShapeToolEllipse

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolEllipse.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolEllipse::UAvaShapesEditorShapeToolEllipse()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeEllipseDynamicMesh::StaticClass()
```

<a id="sym-847810"></a>

## UAvaShapesEditorShapeToolEllipse::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolEllipse.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolEllipse::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Ellipse
20 Записывает в ToolParameters.Priority значение 2000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeEllipseDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847811"></a>

## UAvaShapesEditorShapeToolEllipse::UAvaShapesEditorShapeToolEllipse

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolEllipse.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolEllipse::UAvaShapesEditorShapeToolEllipse()
```

[Разбор связанной реализации](symbols-0848.md#sym-847809)

<a id="sym-847812"></a>

## UAvaShapesEditorShapeToolEllipse::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolEllipse.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolEllipse::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847810)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847813"></a>

## UAvaShapesEditorShapeToolIrregularPoly::UAvaShapesEditorShapeToolIrregularPoly

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 18 · function

```
UAvaShapesEditorShapeToolIrregularPoly::UAvaShapesEditorShapeToolIrregularPoly()
```

AST · строки 18–22

```
20 Записывает в ViewportPlannerClass значение UAvaInteractiveToolsToolViewportPointListPlanner::StaticClass()
21 Записывает в ShapeClass значение UAvaShapeIrregularPolygonDynamicMesh::StaticClass()
```

<a id="sym-847814"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 24 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 24–34

```
26 Вызывает Super::OnRegisterTool(InAITModule)
28 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
29 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_IrregularPoly
30 Записывает в ToolParameters.Priority значение 4000
31 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeIrregularPolygonDynamicMesh>())
33 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847815"></a>

## UAvaShapesEditorShapeToolIrregularPoly::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 36 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 36–85

```
38 Вызывает Super::DrawHUD(InCanvas, InRenderAPI)
40 Объявляет — UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner);
42 Если (!PointListPlanner)
44   Завершает вызов без значения
47 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(GetViewport(EAvaViewportStatus::Focused));
49 Если (!AvaViewportClient.IsValid())
51   Завершает вызов без значения
54 Объявляет — const FAvaVisibleArea VisibleArea = AvaViewportClient->GetZoomedVisibleArea();
55 Объявляет — const FVector2f Offset = AvaViewportClient->GetViewportOffset();
56 Объявляет — const FVector2f& LastPosition = PointListPlanner->GetCurrentViewportPosition();
57 Объявляет — const TArray<FVector2f>& ViewportPositions = PointListPlanner->GetViewportPositions();
58 Объявляет — const int32 OverlappedIndex = FindOverlappingPointIndex(LastPosition);
60 Объявляет — static const FLinearColor NeutralColor = FStyleColors::AccentBlue.GetSpecifiedColor();
61 Объявляет — static const FLinearColor CompleteColor = FStyleColors::AccentGreen.GetSpecifiedColor();
62 Объявляет — static const FLinearColor RemoveColor = FStyleColors::AccentRed.GetSpecifiedColor();
63 Объявляет — static const FVector2D PointSize(5.0, 5.0);
64 Объявляет — const float AppScale = FSlateApplication::Get().GetApplicationScale();
66 Цикл — for (int32 PointIdx = 0; PointIdx < ViewportPositions.Num(); ++PointIdx)
68   Объявляет — const FVector2f VisiblePosition = (VisibleArea.GetVisiblePosition(ViewportPositions[PointIdx]) * AppScale) + Offset;
69   Объявляет — FCanvasNGonItem PointItem(static_cast<FVector2D>(VisiblePosition), PointSize, 8, NeutralColor);
71   Если (PointIdx == OverlappedIndex)
73     Если (PointIdx == 0 && ViewportPositions.Num() > 2)
75       Вызывает PointItem.SetColor(CompleteColor)
77     Иначе
79       Вызывает PointItem.SetColor(RemoveColor)
83   Вызывает InCanvas->DrawItem(PointItem)
```

<a id="sym-847816"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 87 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::OnViewportPlannerUpdate()
```

AST · строки 87–123

```
89 Вызывает Super::OnViewportPlannerUpdate()
91 Если (UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner))
93   Объявляет — const TArray<FVector2f>& Positions = PointListPlanner->GetViewportPositions();
95   Если (Positions.IsEmpty())
97     Завершает вызов без значения
100   Если (!PreviewActor)
102     Записывает в PreviewActor значение SpawnActor(ActorClass, /* Preview */ true)
104     Если (!PreviewActor)
106       Завершает вызов без значения
110   Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(PreviewActor))
112     Если (UAvaShapeIrregularPolygonDynamicMesh* IrregularPoly = Cast<UAvaShapeIrregularPolygonDynamicMesh>(ShapeActor->GetDynamicMesh()))
114       Цикл с условием — while (IrregularPoly->GetPoints().Num() < Positions.Num())
116         Вызывает OnNewPointAdded()
119       Вызывает UpdateTransientLineColor()
```

<a id="sym-847817"></a>

## UAvaShapesEditorShapeToolIrregularPoly::FindOverlappingPointIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 125 · function

```
int32 UAvaShapesEditorShapeToolIrregularPoly::FindOverlappingPointIndex(const FVector2f & InPosition) const
```

AST · строки 125–144

```
127 Объявляет — int32 Index = INDEX_NONE;
129 Если (UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner))
131   Объявляет — const TArray<FVector2f>& ViewportPositions = PointListPlanner->GetViewportPositions();
132   Объявляет — constexpr float MinDimSq = MinDim * MinDim;
134   Цикл — for (int32 PointIdx = 0; PointIdx < ViewportPositions.Num(); ++PointIdx)
136     Если ((ViewportPositions[PointIdx] - InPosition).SizeSquared() < MinDimSq)
138       Возвращает PointIdx
143 Возвращает Index
```

<a id="sym-847818"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnNewPointAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 146 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::OnNewPointAdded()
```

AST · строки 146–214

```
148 Если (UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner))
150   Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(PreviewActor))
152     Если (UAvaShapeIrregularPolygonDynamicMesh* IrregularPoly = Cast<UAvaShapeIrregularPolygonDynamicMesh>(ShapeActor->GetDynamicMesh()))
154       Объявляет — const TArray<FVector2f>& ViewportPositions = PointListPlanner->GetViewportPositions();
155       Объявляет — const TArray<FAvaShapeRoundedCorner>& Corners = IrregularPoly->GetPoints();
157       Если (Corners.Num() < ViewportPositions.Num())
159         Если (ViewportPositions.Num() > 1)
161           Объявляет — const FVector2f& LastPosition = ViewportPositions.Last();
162           Объявляет — const int32 OverlappedIndex = FindOverlappingPointIndex(LastPosition);
163           Объявляет — const bool bOverlapped = OverlappedIndex != INDEX_NONE && OverlappedIndex < ViewportPositions.Num() - 1;
165           Если (bOverlapped)
168             Если (OverlappedIndex == 0 && Corners.Num() > 2)
171               Вызывает PointListPlanner->GetViewportPositions().SetNum(Corners.Num())
173               Вызывает AddFinishedShape()
176             Иначе
178               Объявляет — TArray<FVector2D> NewPoints;
179               Вызывает NewPoints.Reserve(OverlappedIndex)
181               Цикл — for (int32 PointIdx = 0; PointIdx < OverlappedIndex; ++PointIdx)
183                 Вызывает NewPoints.Add(Corners[PointIdx].Location)
186               Вызывает IrregularPoly->SetPoints(NewPoints)
187               Вызывает PointListPlanner->GetViewportPositions().SetNum(Corners.Num())
190             Завершает вызов без значения
194         Объявляет — UWorld* TempWorld;
195         Объявляет — FVector TempVector;
196         Объявляет — FRotator TempRotator;
198         Если (ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, ViewportPositions[Corners.Num()], TempWorld, TempVector, TempRotator))
200           Обновляет TempVector операцией -= с ShapeActor->GetActorLocation()
201           Записывает в TempVector значение TempRotator.UnrotateVector(TempVector)
203           Объявляет — const bool bAddedSuccessfully = IrregularPoly->AddPoint({TempVector.Y, TempVector.Z});
205           Если (!bAddedSuccessfully)
207             Вызывает PointListPlanner->GetViewportPositions().SetNum(Corners.Num())
```

<a id="sym-847819"></a>

## UAvaShapesEditorShapeToolIrregularPoly::UpdateTransientLineColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 216 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::UpdateTransientLineColor()
```

AST · строки 216–255

```
218 Если (UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner))
220   Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(PreviewActor))
222     Если (UAvaShapeIrregularPolygonDynamicMesh* IrregularPoly = Cast<UAvaShapeIrregularPolygonDynamicMesh>(ShapeActor->GetDynamicMesh()))
224       Объявляет — const TArray<FVector2f>& ViewportPositions = PointListPlanner->GetViewportPositions();
225       Объявляет — const FVector2f& LastPosition = PointListPlanner->GetCurrentViewportPosition();
226       Объявляет — const int32 OverlappedIndex = FindOverlappingPointIndex(LastPosition);
227       Объявляет — const bool bOverlapped = OverlappedIndex != INDEX_NONE;
229       Если (bOverlapped)
231         Вызывает PointListPlanner->SetLineStatus(EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Neutral)
232         Завершает вызов без значения
235       Объявляет — UWorld* World;
236       Объявляет — FVector Vector;
237       Объявляет — FRotator Rotator;
239       Если (ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, PointListPlanner->GetCurrentViewportPosition(), World, Vector, Rotator))
241         Обновляет Vector операцией -= с ShapeActor->GetActorLocation()
242         Записывает в Vector значение Rotator.UnrotateVector(Vector)
244         Если (IrregularPoly->CanAddPoint({Vector.Y, Vector.Z}))
246           Вызывает PointListPlanner->SetLineStatus(EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Allowed)
247           Завершает вызов без значения
253   Вызывает PointListPlanner->SetLineStatus(EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Disallowed)
```

<a id="sym-847820"></a>

## UAvaShapesEditorShapeToolIrregularPoly::AddFinishedShape

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.cpp, строка 257 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::AddFinishedShape()
```

AST · строки 257–329

```
259 Если (UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner))
261   Если (AAvaShapeActor* PreviewShapeActor = Cast<AAvaShapeActor>(PreviewActor))
263     Если (UAvaShapeIrregularPolygonDynamicMesh* PreviewIrregularPoly = Cast<UAvaShapeIrregularPolygonDynamicMesh>(PreviewShapeActor->GetDynamicMesh()))
265       Если (AAvaShapeActor* NewShapeActor = Cast<AAvaShapeActor>(SpawnActor(ActorClass, /* Preview */ false)))
267         Если (UAvaShapeIrregularPolygonDynamicMesh* NewIrregularPoly = Cast<UAvaShapeIrregularPolygonDynamicMesh>(NewShapeActor->GetDynamicMesh()))
269           Вызывает NewShapeActor->SetActorTransform(PreviewShapeActor->GetTransform())
271           Объявляет — const TArray<FAvaShapeRoundedCorner>& Corners = PreviewIrregularPoly->GetPoints();
272           Объявляет — TArray<FVector2D> NewPoints;
273           Вызывает NewPoints.Reserve(Corners.Num())
274           Объявляет — FVector2D MinWorld = Corners[0].Location;
275           Объявляет — FVector2D MaxWorld = Corners[0].Location;
277           Перебор — for (const FAvaShapeRoundedCorner& Corner : Corners)
279             Вызывает NewPoints.Add(Corner.Location)
281             Записывает в MinWorld.X значение FMath::Min(MinWorld.X, Corner.Location.X)
282             Записывает в MinWorld.Y значение FMath::Min(MinWorld.Y, Corner.Location.Y)
283             Записывает в MaxWorld.X значение FMath::Max(MaxWorld.X, Corner.Location.X)
284             Записывает в MaxWorld.Y значение FMath::Max(MaxWorld.Y, Corner.Location.Y)
288           Объявляет — FVector2D CenterWorld = MinWorld * 0.5 + MaxWorld * 0.5;
290           Перебор — for (FVector2D& Point : NewPoints)
292             Обновляет Point операцией -= с CenterWorld
295           Вызывает NewIrregularPoly->SetPoints(NewPoints)
297           Объявляет — const TArray<FVector2f>& ViewportPositions = PointListPlanner->GetViewportPositions();
298           Объявляет — FVector2f MinViewport = ViewportPositions[0];
299           Объявляет — FVector2f MaxViewport = ViewportPositions[0];
301           Перебор — for (const FVector2f& Position : ViewportPositions)
303             Записывает в MinViewport.X значение FMath::Min(MinViewport.X, Position.X)
304             Записывает в MinViewport.Y значение FMath::Min(MinViewport.Y, Position.Y)
305             Записывает в MaxViewport.X значение FMath::Max(MaxViewport.X, Position.X)
306             Записывает в MaxViewport.Y значение FMath::Max(MaxViewport.Y, Position.Y)
309           Объявляет — const FVector2f CenterViewport = static_cast<FVector2f>(MinViewport * 0.5 + MaxViewport * 0.5);
311           Объявляет — UWorld* World;
312           Объявляет — FVector Vector;
313           Объявляет — FRotator Rotator;
315           Если (ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, CenterViewport, World, Vector, Rotator))
317             Вызывает NewShapeActor->SetActorLocation(Vector)
320           Вызывает RequestShutdown(EToolShutdownType::Completed)
321           Завершает вызов без значения
328 Вызывает RequestShutdown(EToolShutdownType::Cancel)
```

<a id="sym-847821"></a>

## UAvaShapesEditorShapeToolIrregularPoly::UAvaShapesEditorShapeToolIrregularPoly

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolIrregularPoly::UAvaShapesEditorShapeToolIrregularPoly()
```

[Разбор связанной реализации](symbols-0848.md#sym-847813)

<a id="sym-847822"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 21 · prototype

```
void UAvaShapesEditorShapeToolIrregularPoly::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847814)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847823"></a>

## UAvaShapesEditorShapeToolIrregularPoly::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 22 · prototype

```
void UAvaShapesEditorShapeToolIrregularPoly::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-0848.md#sym-847815)

<a id="sym-847824"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 23 · prototype

```
void UAvaShapesEditorShapeToolIrregularPoly::OnViewportPlannerUpdate()
```

[Разбор связанной реализации](symbols-0848.md#sym-847816)

<a id="sym-847825"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 24 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::OnViewportPlannerComplete()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-847826"></a>

## UAvaShapesEditorShapeToolIrregularPoly::SetShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 28 · function

```
void UAvaShapesEditorShapeToolIrregularPoly::SetShapeSize(AAvaShapeActor * InShapeActor,const FVector2D & InShapeSize) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-847827"></a>

## UAvaShapesEditorShapeToolIrregularPoly::FindOverlappingPointIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 31 · prototype

```
int32 UAvaShapesEditorShapeToolIrregularPoly::FindOverlappingPointIndex(const FVector2f & InPosition) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847817)

<a id="sym-847828"></a>

## UAvaShapesEditorShapeToolIrregularPoly::OnNewPointAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 33 · prototype

```
void UAvaShapesEditorShapeToolIrregularPoly::OnNewPointAdded()
```

[Разбор связанной реализации](symbols-0848.md#sym-847818)

<a id="sym-847829"></a>

## UAvaShapesEditorShapeToolIrregularPoly::UpdateTransientLineColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 34 · prototype

```
void UAvaShapesEditorShapeToolIrregularPoly::UpdateTransientLineColor()
```

[Разбор связанной реализации](symbols-0848.md#sym-847819)

<a id="sym-847830"></a>

## UAvaShapesEditorShapeToolIrregularPoly::AddFinishedShape

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolIrregularPoly.h, строка 35 · prototype

```
void UAvaShapesEditorShapeToolIrregularPoly::AddFinishedShape()
```

[Разбор связанной реализации](symbols-0848.md#sym-847820)

<a id="sym-847831"></a>

## UE::AvaShapesEditor::Private::SnapToNearestAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 16 · function

```
FVector2f UE::AvaShapesEditor::Private::SnapToNearestAngle(const FVector2f & InStartPosition,const FVector2f & InEndPosition,float InSnapAngle)
```

AST · строки 16–53

```
18 Если (InSnapAngle < 1 || InSnapAngle > 90)
20   Возвращает InEndPosition
23 Объявляет — static const FVector2f UpVector = FVector2f(1, 0);
25 Объявляет — const FVector2f Vector = InEndPosition - InStartPosition;
26 Объявляет — const FVector2f UnitVector = Vector.GetSafeNormal();
27 Объявляет — const float DotProduct = UpVector.Dot(UnitVector);
28 Объявляет — float Angle = FMath::RadiansToDegrees(FMath::Acos(DotProduct));
29 Объявляет — const float Mod = FMath::Fmod(Angle, InSnapAngle);
31 Если (FMath::IsNearlyZero(Mod))
33   Возвращает InEndPosition
36 Обновляет Angle операцией -= с Mod
38 Если (FMath::Abs(Mod) >= (InSnapAngle * 0.5f))
40   Обновляет Angle операцией += с InSnapAngle
43 Объявляет — const float AngleRadians = FMath::DegreesToRadians(Angle);
47 Объявляет — FVector2f SnappedVector = { FMath::Cos(AngleRadians), FMath::Sin(AngleRadians) * (Vector.Y >= 0 ? 1.f : -1.f) };
52 Возвращает InStartPosition + (SnappedVector * Vector.Length())
```

<a id="sym-847832"></a>

## UAvaShapesEditorShapeToolLine::UAvaShapesEditorShapeToolLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 56 · function

```
UAvaShapesEditorShapeToolLine::UAvaShapesEditorShapeToolLine()
```

AST · строки 56–60

```
58 Записывает в ViewportPlannerClass значение UAvaInteractiveToolsToolViewportPointListPlanner::StaticClass()
59 Записывает в ShapeClass значение UAvaShapeLineDynamicMesh::StaticClass()
```

<a id="sym-847833"></a>

## UAvaShapesEditorShapeToolLine::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 62 · function

```
void UAvaShapesEditorShapeToolLine::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 62–81

```
64 Вызывает Super::OnRegisterTool(InAITModule)
66 Объявляет — const FShapeFactoryParameters LineFactoryParameters = { .Functor = [](UAvaShapeDynamicMeshBase* InMesh) { UAvaShapeLineDynamicMesh* Line = Cast<UAvaShapeLineDynamicMesh>(InMesh); Line->SetLineWidth(3.f); } };
75 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
76 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Line
77 Записывает в ToolParameters.Priority значение 9000
78 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeLineDynamicMesh>(LineFactoryParameters))
80 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847834"></a>

## UAvaShapesEditorShapeToolLine::OnRegisterTool::__anonc14662b70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 69 · function

```
UAvaShapesEditorShapeToolLine::OnRegisterTool::__anonc14662b70102()
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — []
70 Объявляет — UAvaShapeLineDynamicMesh* Line = Cast<UAvaShapeLineDynamicMesh>(InMesh);
71 Вызывает Line->SetLineWidth(3.f)
```

<a id="sym-847835"></a>

## UAvaShapesEditorShapeToolLine::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 83 · function

```
void UAvaShapesEditorShapeToolLine::OnViewportPlannerUpdate()
```

AST · строки 83–130

```
85 Вызывает Super::OnViewportPlannerUpdate()
87 Если (UAvaInteractiveToolsToolViewportPointListPlanner* PointListPlanner = Cast<UAvaInteractiveToolsToolViewportPointListPlanner>(ViewportPlanner))
89   Объявляет — const TArray<FVector2f>& Positions = PointListPlanner->GetViewportPositions();
91   Выбор ветви — switch (Positions.Num())
93     Ветка 0
94       Завершает вызов без значения
96     Ветка 1
97       Если (!PreviewActor)
99         Записывает в PreviewActor значение SpawnActor(ActorClass, true)
102       Если (PreviewActor)
104         Записывает в LineEndLocation значение PointListPlanner->GetCurrentViewportPosition()
106         Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
108           Объявляет — using namespace UE::AvaShapesEditor::Private;
110           Записывает в LineEndLocation значение SnapToNearestAngle(Positions[0], LineEndLocation, LineSnapAngle)
111           Вызывает PointListPlanner->OverrideCurrentViewportPosition(LineEndLocation)
114         Вызывает SetLineEnds(Cast<AAvaShapeActor>(PreviewActor), Positions[0], LineEndLocation)
116       Выходит из ближайшего цикла или switch — break;
118     Ветка 2
120       Объявляет — const FVector2f& Center = Positions[0] * 0.5f + Positions[1] * 0.5f;
121       Записывает в SpawnedActor значение SpawnActor(ActorClass, EAvaViewportStatus::Focused, Center, /* Preview */ false)
122       Вызывает SetLineEnds(Cast<AAvaShapeActor>(SpawnedActor), Positions[0], Positions[1])
123       Вызывает RequestShutdown(EToolShutdownType::Completed)
124       Выходит из ближайшего цикла или switch — break;
126     Ветка default
127       Вызывает checkNoEntry()
```

<a id="sym-847836"></a>

## UAvaShapesEditorShapeToolLine::SetShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 132 · function

```
void UAvaShapesEditorShapeToolLine::SetShapeSize(AAvaShapeActor * InShapeActor,const FVector2D & InShapeSize) const
```

AST · строки 132–143

```
134 Вызывает Super::SetShapeSize(InShapeActor, InShapeSize)
136 Если (InShapeActor)
138   Если (UAvaShapeLineDynamicMesh* LineMesh = Cast<UAvaShapeLineDynamicMesh>(InShapeActor->GetDynamicMesh()))
140     Вызывает LineMesh->SetVector({InShapeSize.X, 0})
```

<a id="sym-847837"></a>

## UAvaShapesEditorShapeToolLine::SetLineEnds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.cpp, строка 145 · function

```
void UAvaShapesEditorShapeToolLine::SetLineEnds(AAvaShapeActor * InActor,const FVector2f & Start,const FVector2f & End)
```

AST · строки 145–202

```
147 Если (!InActor)
149   Завершает вызов без значения
152 Объявляет — FVector2f ActualEnd = End;
154 Если ((FMath::Abs(Start.X - End.X) + FMath::Abs(Start.Y - End.Y)) < (MinDim * 2))
156   Цикл — for (int32 Component = 0; Component < 2; ++Component)
158     Если (FMath::Abs(Start[Component] - End[Component]) < MinDim)
160       Если (Start[Component] < End[Component])
162         Записывает в ActualEnd[Component] значение Start[Component] + MinDim
164       Иначе
166         Записывает в ActualEnd[Component] значение Start[Component] - MinDim
169     Иначе
171       Записывает в ActualEnd[Component] значение End[Component]
176 Объявляет — const FVector2f& Center = Start * 0.5 + ActualEnd * 0.5;
177 Объявляет — UWorld* TempWorld;
178 Объявляет — FVector TempVector;
179 Объявляет — FRotator TempRotator;
180 Объявляет — bool bValid = true;
182 Обновляет bValid операцией &= с ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, Center, TempWorld, TempVector, TempRotator)
183 Объявляет — FVector CenterWorld = TempVector;
185 Обновляет bValid операцией &= с ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, Start, TempWorld, TempVector, TempRotator)
186 Объявляет — FVector StartWorld = TempVector;
188 Обновляет bValid операцией &= с ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, ActualEnd, TempWorld, TempVector, TempRotator)
189 Объявляет — FVector EndWorld = TempVector;
191 Если (bValid)
193   Если (UAvaShapeLineDynamicMesh* LineMesh = Cast<UAvaShapeLineDynamicMesh>(InActor->GetDynamicMesh()))
195     Объявляет — FVector Vector = EndWorld - StartWorld;
196     Записывает в Vector значение TempRotator.UnrotateVector(Vector)
198     Вызывает LineMesh->SetMeshRegenWorldLocation(CenterWorld)
199     Вызывает LineMesh->SetVector({Vector.Y, Vector.Z})
```

<a id="sym-847838"></a>

## UAvaShapesEditorShapeToolLine::UAvaShapesEditorShapeToolLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolLine::UAvaShapesEditorShapeToolLine()
```

[Разбор связанной реализации](symbols-0848.md#sym-847832)

<a id="sym-847839"></a>

## UAvaShapesEditorShapeToolLine::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.h, строка 21 · prototype

```
void UAvaShapesEditorShapeToolLine::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847833)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847840"></a>

## UAvaShapesEditorShapeToolLine::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.h, строка 22 · prototype

```
void UAvaShapesEditorShapeToolLine::OnViewportPlannerUpdate()
```

[Разбор связанной реализации](symbols-0848.md#sym-847835)

<a id="sym-847841"></a>

## UAvaShapesEditorShapeToolLine::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.h, строка 23 · function

```
void UAvaShapesEditorShapeToolLine::OnViewportPlannerComplete()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-847842"></a>

## UAvaShapesEditorShapeToolLine::SetShapeSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.h, строка 27 · prototype

```
void UAvaShapesEditorShapeToolLine::SetShapeSize(AAvaShapeActor * InShapeActor,const FVector2D & InShapeSize) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847836)

Комментарий исходника

```
~ Begin UAvaShapesEditorShapeToolBase
```

<a id="sym-847843"></a>

## UAvaShapesEditorShapeToolLine::SetLineEnds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolLine.h, строка 30 · prototype

```
void UAvaShapesEditorShapeToolLine::SetLineEnds(AAvaShapeActor * InShapeActor,const FVector2f & Start,const FVector2f & End)
```

[Разбор связанной реализации](symbols-0848.md#sym-847837)

<a id="sym-847844"></a>

## UAvaShapesEditorShapeToolNGon::UAvaShapesEditorShapeToolNGon

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolNGon.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolNGon::UAvaShapesEditorShapeToolNGon()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeNGonDynamicMesh::StaticClass()
```

<a id="sym-847845"></a>

## UAvaShapesEditorShapeToolNGon::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolNGon.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolNGon::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_NGon
20 Записывает в ToolParameters.Priority значение 3000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeNGonDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847846"></a>

## UAvaShapesEditorShapeToolNGon::UAvaShapesEditorShapeToolNGon

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolNGon.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolNGon::UAvaShapesEditorShapeToolNGon()
```

[Разбор связанной реализации](symbols-0848.md#sym-847844)

<a id="sym-847847"></a>

## UAvaShapesEditorShapeToolNGon::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolNGon.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolNGon::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847845)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847848"></a>

## UAvaShapesEditorShapeToolRectangle::UAvaShapesEditorShapeToolRectangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRectangle.cpp, строка 11 · function

```
UAvaShapesEditorShapeToolRectangle::UAvaShapesEditorShapeToolRectangle()
```

AST · строки 11–14

```
13 Записывает в ShapeClass значение UAvaShapeRectangleDynamicMesh::StaticClass()
```

<a id="sym-847849"></a>

## UAvaShapesEditorShapeToolRectangle::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRectangle.cpp, строка 16 · function

```
void UAvaShapesEditorShapeToolRectangle::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 16–49

```
18 Вызывает Super::OnRegisterTool(InAITModule)
20 Объявляет — FShapeFactoryParameters RectangleFactoryParameters = { .Size = FVector(0, 160, 90), .Functor = [](UAvaShapeDynamicMeshBase* InMesh) { InMesh->SetMaterialUVMode(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, EAvaShapeUVMode::Stretch); } };
29 Объявляет — FAvaInteractiveToolsToolParameters RectangleToolParameters = CreateDefaultToolParameters();
30 Записывает в RectangleToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Rectangle
31 Записывает в RectangleToolParameters.Priority значение 1000
32 Вызывает RectangleToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeRectangleDynamicMesh>(RectangleFactoryParameters))
33 Записывает в RectangleToolParameters.ToolIdentifier значение TEXT("Parametric Rectangle Tool")
35 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(RectangleToolParameters))
37 Объявляет — FShapeFactoryParameters SquareFactoryParameters = { .NameOverride = FString("Square") };
42 Объявляет — FAvaInteractiveToolsToolParameters SquareToolParameters = CreateDefaultToolParameters();
43 Записывает в SquareToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Square
44 Записывает в SquareToolParameters.Priority значение 1100
45 Вызывает SquareToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeRectangleDynamicMesh>(SquareFactoryParameters))
46 Записывает в SquareToolParameters.ToolIdentifier значение TEXT("Parametric Square Tool")
48 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(SquareToolParameters))
```

<a id="sym-847850"></a>

## UAvaShapesEditorShapeToolRectangle::OnRegisterTool::__anon003fa3a40102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRectangle.cpp, строка 24 · function

```
UAvaShapesEditorShapeToolRectangle::OnRegisterTool::__anon003fa3a40102()
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Вызывает InMesh->SetMaterialUVMode(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, EAvaShapeUVMode::Stretch)
```

<a id="sym-847851"></a>

## UAvaShapesEditorShapeToolRectangle::UAvaShapesEditorShapeToolRectangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRectangle.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolRectangle::UAvaShapesEditorShapeToolRectangle()
```

[Разбор связанной реализации](symbols-0848.md#sym-847848)

<a id="sym-847852"></a>

## UAvaShapesEditorShapeToolRectangle::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRectangle.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolRectangle::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847849)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847853"></a>

## UAvaShapesEditorShapeToolRing::UAvaShapesEditorShapeToolRing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRing.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolRing::UAvaShapesEditorShapeToolRing()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeRingDynamicMesh::StaticClass()
```

<a id="sym-847854"></a>

## UAvaShapesEditorShapeToolRing::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRing.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolRing::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Ring
20 Записывает в ToolParameters.Priority значение 5000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeRingDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847855"></a>

## UAvaShapesEditorShapeToolRing::UAvaShapesEditorShapeToolRing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRing.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolRing::UAvaShapesEditorShapeToolRing()
```

[Разбор связанной реализации](symbols-0848.md#sym-847853)

<a id="sym-847856"></a>

## UAvaShapesEditorShapeToolRing::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolRing.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolRing::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847854)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847857"></a>

## UAvaShapesEditorShapeToolSphere::UAvaShapesEditorShapeToolSphere

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolSphere.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolSphere::UAvaShapesEditorShapeToolSphere()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeSphereDynamicMesh::StaticClass()
```

<a id="sym-847858"></a>

## UAvaShapesEditorShapeToolSphere::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolSphere.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolSphere::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Sphere
20 Записывает в ToolParameters.Priority значение 2000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeSphereDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName3D, MoveTemp(ToolParameters))
```

<a id="sym-847859"></a>

## UAvaShapesEditorShapeToolSphere::UAvaShapesEditorShapeToolSphere

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolSphere.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolSphere::UAvaShapesEditorShapeToolSphere()
```

[Разбор связанной реализации](symbols-0848.md#sym-847857)

<a id="sym-847860"></a>

## UAvaShapesEditorShapeToolSphere::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolSphere.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolSphere::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847858)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847861"></a>

## UAvaShapesEditorShapeToolStar::UAvaShapesEditorShapeToolStar

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolStar.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolStar::UAvaShapesEditorShapeToolStar()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeStarDynamicMesh::StaticClass()
```

<a id="sym-847862"></a>

## UAvaShapesEditorShapeToolStar::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolStar.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolStar::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Star
20 Записывает в ToolParameters.Priority значение 6000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeStarDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName2D, MoveTemp(ToolParameters))
```

<a id="sym-847863"></a>

## UAvaShapesEditorShapeToolStar::UAvaShapesEditorShapeToolStar

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolStar.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolStar::UAvaShapesEditorShapeToolStar()
```

[Разбор связанной реализации](symbols-0848.md#sym-847861)

<a id="sym-847864"></a>

## UAvaShapesEditorShapeToolStar::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolStar.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolStar::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847862)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847865"></a>

## UAvaShapesEditorShapeToolTorus::UAvaShapesEditorShapeToolTorus

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolTorus.cpp, строка 9 · function

```
UAvaShapesEditorShapeToolTorus::UAvaShapesEditorShapeToolTorus()
```

AST · строки 9–12

```
11 Записывает в ShapeClass значение UAvaShapeTorusDynamicMesh::StaticClass()
```

<a id="sym-847866"></a>

## UAvaShapesEditorShapeToolTorus::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolTorus.cpp, строка 14 · function

```
void UAvaShapesEditorShapeToolTorus::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–24

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaShapesEditorCommands::Get().Tool_Shape_Torus
20 Записывает в ToolParameters.Priority значение 4000
21 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateFactory<UAvaShapeTorusDynamicMesh>())
23 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryName3D, MoveTemp(ToolParameters))
```

<a id="sym-847867"></a>

## UAvaShapesEditorShapeToolTorus::UAvaShapesEditorShapeToolTorus

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolTorus.h, строка 14 · prototype

```
UAvaShapesEditorShapeToolTorus::UAvaShapesEditorShapeToolTorus()
```

[Разбор связанной реализации](symbols-0848.md#sym-847865)

<a id="sym-847868"></a>

## UAvaShapesEditorShapeToolTorus::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Tools/AvaShapesEditorShapeToolTorus.h, строка 18 · prototype

```
void UAvaShapesEditorShapeToolTorus::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0848.md#sym-847866)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-847869"></a>

## FAvaShapeRectCornerTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.cpp, строка 9 · function

```
TSharedRef<ISequencerTrackEditor> FAvaShapeRectCornerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

AST · строки 9–12

```
11 Возвращает MakeShared<FAvaShapeRectCornerTrackEditor>(InOwningSequencer)
```

<a id="sym-847870"></a>

## FAvaShapeRectCornerTrackEditor::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.cpp, строка 14 · function

```
FText FAvaShapeRectCornerTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AvaShapeRectCornerTrackEditor_DisplayName", "Shape Rect Corner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("AvaShapeRectCornerTrackEditor_DisplayName", "Shape Rect Corner")
```

<a id="sym-847871"></a>

## FAvaShapeRectCornerTrackEditor::GenerateKeysFromPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.cpp, строка 19 · function

```
void FAvaShapeRectCornerTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & InPropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 19–48

```
23 Объявляет — const FPropertyPath& StructPath = InPropertyChangedParams.StructPathToKey;
25 Объявляет — const FName ChannelName = StructPath.GetNumProperties() != 0 ? StructPath.GetLeafMostProperty().Property->GetFName() : NAME_None;
29 Объявляет — FAvaShapeRectangleCornerSettings CornerSettings = InPropertyChangedParams.GetPropertyValue<FAvaShapeRectangleCornerSettings>();
31 Объявляет — const bool bKeyType = ChannelName == GET_MEMBER_NAME_CHECKED(FAvaShapeRectangleCornerSettings, Type) || ChannelName == NAME_None;
32 Объявляет — const bool bKeyBevelSize = ChannelName == GET_MEMBER_NAME_CHECKED(FAvaShapeRectangleCornerSettings, BevelSize) || ChannelName == NAME_None;
33 Объявляет — const bool bKeySubdivisions = ChannelName == GET_MEMBER_NAME_CHECKED(FAvaShapeRectangleCornerSettings, BevelSubdivisions) || ChannelName == NAME_None;
35 Объявляет — int32 ChannelIndex = 0;
37 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(ChannelIndex++ , CornerSettings.BevelSize , bKeyBevelSize))
41 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneByteChannel>(ChannelIndex++ , CornerSettings.BevelSubdivisions , bKeySubdivisions))
45 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneByteChannel>(ChannelIndex++ , static_cast<uint8>(CornerSettings.Type) , bKeyType))
```

<a id="sym-847872"></a>

## FAvaShapeRectCornerTrackEditor::FAvaShapeRectCornerTrackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.h, строка 15 · function

```
FAvaShapeRectCornerTrackEditor::FAvaShapeRectCornerTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 15–18

```
16 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
17 Пустое тело функции.
```

<a id="sym-847873"></a>

## FAvaShapeRectCornerTrackEditor::GetAnimatedPropertyTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.h, строка 23 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FAvaShapeRectCornerTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 23–27

```
25 Объявляет — UStruct* const StaticStruct = FAvaShapeRectangleCornerSettings::StaticStruct();
26 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromStructType(StaticStruct) })
```

<a id="sym-847874"></a>

## FAvaShapeRectCornerTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.h, строка 34 · prototype

```
TSharedRef<ISequencerTrackEditor> FAvaShapeRectCornerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

[Разбор связанной реализации](symbols-0848.md#sym-847869)

Комментарий исходника

```
Creates an instance of this class (called by a sequence).
@param InOwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-847875"></a>

## FAvaShapeRectCornerTrackEditor::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.h, строка 38 · prototype

```
FText FAvaShapeRectCornerTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0848.md#sym-847870)

Комментарий исходника

```
~ Begin FPropertyTrackEditor
```

<a id="sym-847876"></a>

## FAvaShapeRectCornerTrackEditor::GenerateKeysFromPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/TrackEditors/AvaShapeRectCornerTrackEditor.h, строка 40 · prototype

```
void FAvaShapeRectCornerTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & InPropertyChangedParams,UMovieSceneSection * InSectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-0848.md#sym-847871)

<a id="sym-847877"></a>

## FAvaShape2DDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 14 · function

```
bool FAvaShape2DDynamicMeshVisualizer::IsEditing() const
```

AST · строки 14–22

```
16 Если (UVSectionIdx != INDEX_NONE || SizeDragAnchor != INDEX_NONE)
18   Возвращает true
21 Возвращает Super::IsEditing()
```

<a id="sym-847878"></a>

## FAvaShape2DDynamicMeshVisualizer::FAvaShape2DDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 24 · function

```
FAvaShape2DDynamicMeshVisualizer::FAvaShape2DDynamicMeshVisualizer()
```

AST · строки 24–33

```
25 Инициализирует — : FAvaShapeDynamicMeshVisualizer() , SizeDragAnchor(INDEX_NONE) , UVSectionIdx(INDEX_NONE) , bEditingUVAnchor(false) , InitialPrimaryUVRotation(0)
31 Объявляет — using namespace UE::AvaCore;
32 Записывает в SizeProperty значение GetProperty<FMeshType>(GET_MEMBER_NAME_CHECKED(FMeshType, Size2D))
```

<a id="sym-847879"></a>

## FAvaShape2DDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 35 · function

```
TMap<UObject *,TArray<FProperty * >> FAvaShape2DDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

AST · строки 35–45

```
37 Объявляет — TMap<UObject*, TArray<FProperty*>> Properties = Super::GatherEditableProperties(InObject);
39 Если (FMeshType* DynMesh = Cast<FMeshType>(InObject))
41   Вызывает Properties.FindOrAdd(DynMesh).Add(SizeProperty)
44 Возвращает Properties
```

<a id="sym-847880"></a>

## FAvaShape2DDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 47 · function

```
bool FAvaShape2DDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 47–91

```
50 Если (InClick.GetKey() != EKeys::LeftMouseButton)
52   Вызывает EndEditing()
53   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
56 Объявляет — FMeshType* DynMesh = Cast<FMeshType>(const_cast<UActorComponent*>(InVisProxy->Component.Get()));
58 Если (DynMesh == nullptr)
60   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
63 Если (InVisProxy->IsA(HAvaShapeSizeHitProxy::StaticGetType()))
65   Если (!DynMesh->GetAllowEditSize())
67     Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
70   Вызывает EndEditing()
71   Записывает в SizeDragAnchor значение static_cast<HAvaShapeSizeHitProxy*>(InVisProxy)->DragAnchor
72   Вызывает StartEditing(InViewportClient, DynMesh)
74   Возвращает true
77 Если (InVisProxy->IsA(HAvaShapeUVHitProxy::StaticGetType()))
79   Объявляет — const int32 SectionIdx = static_cast<HAvaShapeUVHitProxy*>(InVisProxy)->SectionIdx;
80   Объявляет — const bool bEditingUVAnchorTemp = !bEditingUVAnchor && DynamicMeshComponent.Get() == DynMesh && UVSectionIdx == SectionIdx;
82   Вызывает EndEditing()
83   Записывает в UVSectionIdx значение SectionIdx
84   Записывает в bEditingUVAnchor значение bEditingUVAnchorTemp
85   Вызывает StartEditing(InViewportClient, DynMesh)
87   Возвращает true
90 Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
```

<a id="sym-847881"></a>

## FAvaShape2DDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 93 · function

```
void FAvaShape2DDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 93–112

```
96 Вызывает Super::DrawVisualizationNotEditing(InComponent, InView, InPDI, InOutIconIndex)
98 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
100 Если (!DynMesh)
102   Завершает вызов без значения
105 Вызывает DrawUVButton(DynMesh, InView, InPDI, InOutIconIndex, 0, GetIconColor(false))
106 Операция — ++InOutIconIndex
108 Если (DynMesh->GetAllowEditSize())
110   Вызывает DrawSizeButtons(DynMesh, InView, InPDI)
```

<a id="sym-847882"></a>

## FAvaShape2DDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 114 · function

```
void FAvaShape2DDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 114–133

```
117 Вызывает Super::DrawVisualizationEditing(Component, View, InPDI, InOutIconIndex)
119 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(Component);
121 Если (!DynMesh)
123   Завершает вызов без значения
126 Вызывает DrawUVButton(DynMesh, View, InPDI, InOutIconIndex, 0, GetIconColor(UVSectionIdx == 0, bEditingUVAnchor))
127 Операция — ++InOutIconIndex
129 Если (DynMesh->GetAllowEditSize())
131   Вызывает DrawSizeButtons(DynMesh, View, InPDI)
```

<a id="sym-847883"></a>

## FAvaShape2DDynamicMeshVisualizer::DrawSizeButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 135 · function

```
void FAvaShape2DDynamicMeshVisualizer::DrawSizeButtons(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

AST · строки 135–144

```
137 Перебор — for (const AvaAlignment Alignment : SupportedAlignments)
139   Если (SizeDragAnchor != Alignment)
141     Вызывает DrawSizeButton(InDynMesh, InView, InPDI, Alignment)
```

<a id="sym-847884"></a>

## FAvaShape2DDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 146 · function

```
bool FAvaShape2DDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 146–186

```
148 Объявляет — const FMeshType* DynMesh2D = Cast<FMeshType>(DynamicMeshComponent.Get());
150 Если (!DynMesh2D)
152   Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
155 Если (UVSectionIdx == UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY)
157   Объявляет — const FVector2D Size2D = DynMesh2D->GetSize2D();
159   Если (!bEditingUVAnchor)
161     Объявляет — const FVector2D UVOffset = -DynMesh2D->GetMaterialUVOffset(UVSectionIdx);
162     Записывает в OutLocation значение FVector(-1.f, UVOffset.X * Size2D.X, -UVOffset.Y * Size2D.Y)
163     Записывает в OutLocation значение DynMesh2D->GetShapeActor()->GetTransform().TransformPosition(OutLocation)
165   Иначе
167     Объявляет — const FVector2D UVAnchor = DynMesh2D->GetMaterialUVAnchor(UVSectionIdx);
168     Записывает в OutLocation значение FVector(-1.f, UVAnchor.X * Size2D.X - Size2D.X / 2.f, -UVAnchor.Y * Size2D.Y + Size2D.Y / 2.f)
169     Записывает в OutLocation значение DynMesh2D->GetShapeActor()->GetTransform().TransformPosition(OutLocation)
172   Возвращает true
175 Если (SizeDragAnchor != INDEX_NONE)
181   Записывает в OutLocation значение GetFinalAnchorLocation(DynMesh2D, SizeDragAnchor)
182   Возвращает true
185 Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
```

<a id="sym-847885"></a>

## FAvaShape2DDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 188 · function

```
bool FAvaShape2DDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

AST · строки 188–204

```
191 Если (UVSectionIdx != INDEX_NONE && bEditingUVAnchor)
193   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Translate
194   Возвращает true
197 Если (SupportedAlignments.Contains(SizeDragAnchor))
199   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Translate
200   Возвращает true
203 Возвращает Super::GetWidgetMode(InViewportClient, OutMode)
```

<a id="sym-847886"></a>

## FAvaShape2DDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 206 · function

```
bool FAvaShape2DDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 206–245

```
209 Если (UVSectionIdx != INDEX_NONE)
211   Если (!bEditingUVAnchor && InWidgetMode == UE::Widget::WM_Rotate)
213     Записывает в OutAxisList значение EAxisList::Type::X
214     Возвращает true
217   Записывает в OutAxisList значение EAxisList::Type::YZ
218   Возвращает true
221 Если (SizeDragAnchor != INDEX_NONE)
223   Объявляет — const EAvaDepthAlignment Depth = GetDAlignment(SizeDragAnchor);
224   Объявляет — const EAvaHorizontalAlignment Horizontal = GetHAlignment(SizeDragAnchor);
225   Объявляет — const EAvaVerticalAlignment Vertical = GetVAlignment(SizeDragAnchor);
227   Объявляет — uint8 AxisAllowed = EAxisList::Type::None;
229   Если (Horizontal != EAvaHorizontalAlignment::Center)
231     Обновляет AxisAllowed операцией |= с EAxisList::Type::Y
234   Если (Vertical != EAvaVerticalAlignment::Center)
236     Обновляет AxisAllowed операцией |= с EAxisList::Type::Z
239   Записывает в OutAxisList значение static_cast<EAxisList::Type>(AxisAllowed)
241   Возвращает true
244 Возвращает Super::GetWidgetAxisList(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-847887"></a>

## FAvaShape2DDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 247 · function

```
void FAvaShape2DDynamicMeshVisualizer::StoreInitialValues()
```

AST · строки 247–263

```
249 Вызывает Super::StoreInitialValues()
251 Объявляет — const FMeshType* DynMesh2D = Cast<FMeshType>(DynamicMeshComponent.Get());
253 Если (!DynMesh2D)
255   Завершает вызов без значения
258 Записывает в InitialSize значение DynMesh2D->GetSize2D()
259 Записывает в InitialPrimaryUVOffset значение DynMesh2D->GetMaterialUVOffset(FMeshType::MESH_INDEX_PRIMARY)
260 Записывает в InitialPrimaryUVScale значение DynMesh2D->GetMaterialUVScale(FMeshType::MESH_INDEX_PRIMARY)
261 Записывает в InitialPrimaryUVRotation значение DynMesh2D->GetMaterialUVRotation(FMeshType::MESH_INDEX_PRIMARY)
262 Записывает в InitialPrimaryUVAnchor значение DynMesh2D->GetMaterialUVAnchor(FMeshType::MESH_INDEX_PRIMARY)
```

<a id="sym-847888"></a>

## FAvaShape2DDynamicMeshVisualizer::SnapLocation2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 265 · function

```
void FAvaShape2DDynamicMeshVisualizer::SnapLocation2D(FEditorViewportClient * ViewportClient,const FTransform & InActorTransform,FVector2D & OutLocation2D) const
```

AST · строки 265–316

```
268 Если (!SnapOperation.IsValid())
270   Завершает вызов без значения
273 Если (!this->DynamicMeshComponent.IsValid())
275   Завершает вызов без значения
278 Если (!this->DynamicMeshComponent->GetShapeActor())
280   Завершает вызов без значения
283 Объявляет — const FVector OriginalLocation3D = InActorTransform.TransformPosition(FVector(0.f, OutLocation2D.X, OutLocation2D.Y));
284 Объявляет — FVector Location3D = OriginalLocation3D;
286 Вызывает SnapOperation->SnapLocation(Location3D)
286 Объявляет — FVector SnapOffset = Location3D - OriginalLocation3D;
287 Объявляет — const FMatrix WidgetTransform = ViewportClient->GetWidgetCoordSystem();
288 Объявляет — const EAxisList::Type AxisList = GetViewportWidgetAxisList(ViewportClient);
290 Записывает в SnapOffset значение WidgetTransform.InverseTransformVector(SnapOffset)
292 Если (!(AxisList & EAxisList::X))
294   Записывает в SnapOffset.X значение 0.f
297 Если (!(AxisList & EAxisList::Y))
299   Записывает в SnapOffset.Y значение 0.f
300   Вызывает SnapOperation->SetSnappedToX(false)
303 Если (!(AxisList & EAxisList::Z))
305   Записывает в SnapOffset.Z значение 0.f
306   Вызывает SnapOperation->SetSnappedToY(false)
309 Записывает в SnapOffset значение WidgetTransform.TransformVector(SnapOffset)
311 Записывает в Location3D значение OriginalLocation3D + SnapOffset
312 Записывает в Location3D значение InActorTransform.InverseTransformPosition(Location3D)
314 Записывает в OutLocation2D.X значение Location3D.Y
315 Записывает в OutLocation2D.Y значение Location3D.Z
```

<a id="sym-847889"></a>

## FAvaShape2DDynamicMeshVisualizer::IsExtendBothSidesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 318 · function

```
bool FAvaShape2DDynamicMeshVisualizer::IsExtendBothSidesEnabled(FMeshType * InDynMesh) const
```

AST · строки 318–321

```
320 Возвращает FSlateApplication::Get().GetModifierKeys().IsAltDown()
```

<a id="sym-847890"></a>

## FAvaShape2DDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 323 · function

```
bool FAvaShape2DDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

AST · строки 323–571

```
326 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
328   Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
331 Объявляет — FMeshType* DynMesh2D = Cast<FMeshType>(DynamicMeshComponent.Get());
333 Если (!DynMesh2D)
335   Вызывает EndEditing()
336   Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
339 Если (UVSectionIdx == FMeshType::MESH_INDEX_PRIMARY)
341   Если (!bEditingUVAnchor)
344     Объявляет — constexpr float UVPanDeltaScale = 1.f;
347     Объявляет — const bool bUniformScale = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
349     Объявляет — const FVector2D& Size2D = DynMesh2D->GetSize2D();
351     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
353       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::YZ)
355         Объявляет — FVector2D UVOffset = InitialPrimaryUVOffset;
357         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
359           Обновляет UVOffset.X операцией -= с InAccumulatedTranslation.Y * UVPanDeltaScale / Size2D.X
362         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
364           Обновляет UVOffset.Y операцией += с InAccumulatedTranslation.Z * UVPanDeltaScale / Size2D.Y
367         Вызывает DynMesh2D->Modify()
368         Если (DynMesh2D->SetMaterialUVOffset(UVSectionIdx, UVOffset))
370           Записывает в bHasBeenModified значение true
371           Вызывает NotifyPropertyChainModified(DynMesh2D, UVOffsetProperty, EPropertyChangeType::Interactive, UVSectionIdx, {UVParamsProperty, MeshDataProperty})
376     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Rotate)
378       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::X)
380         Объявляет — float UVRotation = InitialPrimaryUVRotation;
381         Обновляет UVRotation операцией -= с InAccumulatedRotation.Roll
383         Вызывает DynMesh2D->Modify()
384         Если (DynMesh2D->SetMaterialUVRotation(UVSectionIdx, UVRotation))
386           Записывает в bHasBeenModified значение true
387           Вызывает NotifyPropertyChainModified(DynMesh2D, UVRotationProperty, EPropertyChangeType::Interactive, UVSectionIdx, {UVParamsProperty, MeshDataProperty})
392     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Scale)
394       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::YZ)
396         Объявляет — FVector2D UVScale = InitialPrimaryUVScale;
398         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
400           Обновляет UVScale.X операцией -= с InAccumulatedScale.Y * UVPanDeltaScale
402           Если (bUniformScale)
404             Обновляет UVScale.Y операцией -= с InAccumulatedScale.Y * UVPanDeltaScale
408         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
410           Обновляет UVScale.Y операцией -= с InAccumulatedScale.Z * UVPanDeltaScale
412           Если (bUniformScale)
414             Обновляет UVScale.X операцией -= с InAccumulatedScale.Z * UVPanDeltaScale
418         Вызывает DynMesh2D->Modify()
419         Если (DynMesh2D->SetMaterialUVScale(UVSectionIdx, UVScale))
421           Записывает в bHasBeenModified значение true
422           Вызывает NotifyPropertyChainModified(DynMesh2D, UVScaleProperty, EPropertyChangeType::Interactive, UVSectionIdx, {UVParamsProperty, MeshDataProperty})
427   Иначе
429     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
431       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::YZ)
433         Объявляет — FVector2D Size2D = DynMesh2D->GetSize2D();
434         Объявляет — FVector2D UVAnchor = InitialPrimaryUVAnchor;
436         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
438           Записывает в UVAnchor.X значение FMath::Clamp(UVAnchor.X + InAccumulatedTranslation.Y / Size2D.X, 0.f, 1.f)
441         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
443           Записывает в UVAnchor.Y значение FMath::Clamp(UVAnchor.Y - InAccumulatedTranslation.Z / Size2D.Y, 0.f, 1.f)
446         Вызывает DynMesh2D->Modify()
447         Если (DynMesh2D->SetMaterialUVAnchor(UVSectionIdx, UVAnchor))
449           Записывает в bHasBeenModified значение true
450           Вызывает NotifyPropertyChainModified(DynMesh2D, UVAnchorProperty, EPropertyChangeType::Interactive, UVSectionIdx, {UVParamsProperty, MeshDataProperty})
456   Возвращает true
460 Объявляет — const bool bExtendBothSide = IsExtendBothSidesEnabled(DynMesh2D);
462 Если (SizeDragAnchor != INDEX_NONE)
464   Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
466     Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::YZ)
468       Объявляет — FVector2D Size2D = InitialSize;
469       Объявляет — const FTransform Transform = InitialTransform;
470       Объявляет — FVector Location = FVector::ZeroVector;
472       Объявляет — const FVector SizePosition3D = GetLocationFromAlignment(SizeDragAnchor, FVector(0.f, InitialSize.X, InitialSize.Y));
473       Объявляет — FVector2D SizePosition = FVector2D(SizePosition3D.Y, SizePosition3D.Z);
474       Объявляет — const FVector2D InitialSizePosition = SizePosition;
476       Объявляет — const EAvaDepthAlignment Depth = GetDAlignment(SizeDragAnchor);
477       Объявляет — const EAvaHorizontalAlignment Horizontal = GetHAlignment(SizeDragAnchor);
478       Объявляет — const EAvaVerticalAlignment Vertical = GetVAlignment(SizeDragAnchor);
482       Если (Horizontal != EAvaHorizontalAlignment::Center)
485         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
487           Обновляет SizePosition.X операцией += с InAccumulatedTranslation.Y
491       Если (Vertical != EAvaVerticalAlignment::Center)
494         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
496           Обновляет SizePosition.Y операцией += с InAccumulatedTranslation.Z
500       Вызывает SnapLocation2D(InViewportClient, InitialTransform, SizePosition)
502       Объявляет — FVector2D SizePositionChange = SizePosition - InitialSizePosition;
506       Если (Horizontal != EAvaHorizontalAlignment::Center)
509         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
511           Обновляет Size2D.X операцией += с SizePositionChange.X * (Horizontal == EAvaHorizontalAlignment::Left ? -1 : 1)
515       Если (Vertical != EAvaVerticalAlignment::Center)
518         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
520           Обновляет Size2D.Y операцией += с SizePositionChange.Y * (Vertical == EAvaVerticalAlignment::Bottom ? -1 : 1)
526       Если (!bExtendBothSide)
528         Объявляет — FVector2D SizeChange = (Size2D - InitialSize) / 2.f;
530         Если (Horizontal != EAvaHorizontalAlignment::Center)
533           Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
535             Обновляет Location.Y операцией += с SizeChange.X * (Horizontal == EAvaHorizontalAlignment::Left ? -1 : 1)
539         Если (Vertical != EAvaVerticalAlignment::Center)
542           Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
544             Обновляет Location.Z операцией += с SizeChange.Y * (Vertical == EAvaVerticalAlignment::Bottom ? -1 : 1)
549       Записывает в Size2D значение FVector2D::Max(Size2D, UAvaShapeDynamicMeshBase::MinSize2D)
550       Вызывает DynMesh2D->Modify()
551       Вызывает DynMesh2D->SetSize2D(Size2D)
553       Если (DynMesh2D->GetSize2D() != PrevShapeSize)
555         Записывает в PrevShapeSize значение Size2D
556         Если (!bExtendBothSide)
558           Записывает в Location значение Transform.TransformPosition(Location)
559           Вызывает DynMesh2D->SetMeshRegenWorldLocation(Location, true)
560           Записывает в bHasBeenModified значение true
561           Вызывает NotifyPropertiesModified(DynMesh2D, {MeshRegenWorldLocationProperty}, EPropertyChangeType::Interactive)
567   Возвращает true
570 Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
```

<a id="sym-847891"></a>

## FAvaShape2DDynamicMeshVisualizer::HandleModifiedClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 573 · function

```
bool FAvaShape2DDynamicMeshVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

AST · строки 573–650

```
576 Если (!InHitProxy->IsA(HAvaShapeUVHitProxy::StaticGetType()))
578   Возвращает Super::HandleModifiedClick(InViewportClient, InHitProxy, InClick)
582 Если (InClick.IsAltDown() || InClick.IsControlDown() == InClick.IsShiftDown())
584   Возвращает Super::HandleModifiedClick(InViewportClient, InHitProxy, InClick)
587 Объявляет — const HAvaShapeUVHitProxy* UVHitProxy = static_cast<HAvaShapeUVHitProxy*>(InHitProxy);
588 Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>(const_cast<UActorComponent*>(UVHitProxy->Component.Get()));
590 Если (HitProxyDynamicMesh && UVHitProxy->SectionIdx != INDEX_NONE)
592   Если (InClick.IsControlDown())
594     Объявляет — const EAvaShapeUVMode UVMode = HitProxyDynamicMesh->GetMaterialUVMode(UVHitProxy->SectionIdx);
596     Выбор ветви — switch (UVMode)
598       Ветка EAvaShapeUVMode::Stretch
599         Вызывает HitProxyDynamicMesh->Modify()
600         Вызывает HitProxyDynamicMesh->SetMaterialUVMode(UVHitProxy->SectionIdx, EAvaShapeUVMode::Uniform)
602         Выходит из ближайшего цикла или switch — break;
604       Ветка EAvaShapeUVMode::Uniform
605         Вызывает HitProxyDynamicMesh->Modify()
606         Вызывает HitProxyDynamicMesh->SetMaterialUVMode(UVHitProxy->SectionIdx, EAvaShapeUVMode::Stretch)
607         Выходит из ближайшего цикла или switch — break;
609       Ветка default
611         Выходит из ближайшего цикла или switch — break;
614     Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVModeProperty, EPropertyChangeType::Interactive, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
617   Иначе
617     Если (InClick.IsShiftDown())
619       Объявляет — const bool bHorizFlip = HitProxyDynamicMesh->GetMaterialHorizontalFlip(UVHitProxy->SectionIdx);
620       Объявляет — const bool bVerticalFlip = HitProxyDynamicMesh->GetMaterialVerticalFlip(UVHitProxy->SectionIdx);
622       Если (!bHorizFlip && !bVerticalFlip)
624         Вызывает HitProxyDynamicMesh->Modify()
625         Вызывает HitProxyDynamicMesh->SetMaterialHorizontalFlip(UVHitProxy->SectionIdx, true)
626         Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVHorizFlipProperty, EPropertyChangeType::Interactive, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
628       Иначе
628         Если (bHorizFlip && !bVerticalFlip)
630           Вызывает HitProxyDynamicMesh->Modify()
631           Вызывает HitProxyDynamicMesh->SetMaterialVerticalFlip(UVHitProxy->SectionIdx, true)
632           Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVVertFlipProperty, EPropertyChangeType::Interactive, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
634         Иначе
634           Если (bHorizFlip && bVerticalFlip)
636             Вызывает HitProxyDynamicMesh->Modify()
637             Вызывает HitProxyDynamicMesh->SetMaterialHorizontalFlip(UVHitProxy->SectionIdx, false)
638             Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVHorizFlipProperty, EPropertyChangeType::Interactive, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
640           Иначе
642             Вызывает HitProxyDynamicMesh->Modify()
643             Вызывает HitProxyDynamicMesh->SetMaterialVerticalFlip(UVHitProxy->SectionIdx, false)
644             Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVVertFlipProperty, EPropertyChangeType::Interactive, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
649 Возвращает true
```

<a id="sym-847892"></a>

## FAvaShape2DDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 652 · function

```
bool FAvaShape2DDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

AST · строки 652–709

```
655 Если (!InHitProxy->IsA(HAvaShapeUVHitProxy::StaticGetType()))
657   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
660 Объявляет — const HAvaShapeUVHitProxy* UVHitProxy = static_cast<HAvaShapeUVHitProxy*>(InHitProxy);
662 Если (UVHitProxy->SectionIdx != UVSectionIdx)
664   Возвращает true
667 Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>(const_cast<UActorComponent*>(UVHitProxy->Component.Get()));
669 Если (!HitProxyDynamicMesh)
671   Возвращает false
674 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AvaShapeVisualizer", "VisualizerResetValue", "Visualizer Reset Value"));
675 Вызывает HitProxyDynamicMesh->SetFlags(RF_Transactional)
676 Вызывает HitProxyDynamicMesh->Modify()
678 Если (bEditingUVAnchor)
680   Вызывает HitProxyDynamicMesh->SetMaterialUVAnchor(UVHitProxy->SectionIdx, FVector2D::ZeroVector)
681   Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVAnchorProperty, EPropertyChangeType::ValueSet, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
683 Иначе
685   Выбор ветви — switch (InViewportClient->GetWidgetMode())
687     Ветка UE::Widget::WM_Translate
688       Вызывает HitProxyDynamicMesh->SetMaterialUVOffset(UVHitProxy->SectionIdx, FVector2D::ZeroVector)
689       Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVOffsetProperty, EPropertyChangeType::ValueSet, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
690       Выходит из ближайшего цикла или switch — break;
692     Ветка UE::Widget::WM_Rotate
693       Вызывает HitProxyDynamicMesh->SetMaterialUVRotation(UVHitProxy->SectionIdx, 0.f)
694       Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVRotationProperty, EPropertyChangeType::ValueSet, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
695       Выходит из ближайшего цикла или switch — break;
697     Ветка UE::Widget::WM_Scale
698       Вызывает HitProxyDynamicMesh->SetMaterialUVScale(UVHitProxy->SectionIdx, FVector2D(1.f, 1.f))
699       Вызывает NotifyPropertyChainModified(HitProxyDynamicMesh, UVScaleProperty, EPropertyChangeType::ValueSet, UVHitProxy->SectionIdx, {UVParamsProperty, MeshDataProperty})
700       Выходит из ближайшего цикла или switch — break;
702     Ветка default
704       Выходит из ближайшего цикла или switch — break;
708 Возвращает true
```

<a id="sym-847893"></a>

## FAvaShape2DDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.cpp, строка 711 · function

```
void FAvaShape2DDynamicMeshVisualizer::EndEditing()
```

AST · строки 711–718

```
713 Вызывает Super::EndEditing()
715 Записывает в UVSectionIdx значение INDEX_NONE
716 Записывает в bEditingUVAnchor значение false
717 Записывает в SizeDragAnchor значение INDEX_NONE
```

<a id="sym-847894"></a>

## FAvaShape2DDynamicMeshVisualizer::FAvaShape2DDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 16 · prototype

```
FAvaShape2DDynamicMeshVisualizer::FAvaShape2DDynamicMeshVisualizer()
```

[Разбор связанной реализации](symbols-0848.md#sym-847878)

<a id="sym-847895"></a>

## FAvaShape2DDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 19 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaShape2DDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847879)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-847896"></a>

## FAvaShape2DDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 20 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0848.md#sym-847880)

<a id="sym-847897"></a>

## FAvaShape2DDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 22 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847884)

<a id="sym-847898"></a>

## FAvaShape2DDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 23 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847885)

<a id="sym-847899"></a>

## FAvaShape2DDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 24 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847886)

<a id="sym-847900"></a>

## FAvaShape2DDynamicMeshVisualizer::HandleModifiedClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 26 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0848.md#sym-847891)

<a id="sym-847901"></a>

## FAvaShape2DDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 27 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0848.md#sym-847892)

<a id="sym-847902"></a>

## FAvaShape2DDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 28 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0848.md#sym-847877)

<a id="sym-847903"></a>

## FAvaShape2DDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 29 · prototype

```
void FAvaShape2DDynamicMeshVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0848.md#sym-847893)

<a id="sym-847904"></a>

## FAvaShape2DDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 55 · prototype

```
void FAvaShape2DDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0848.md#sym-847881)

<a id="sym-847905"></a>

## FAvaShape2DDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 57 · prototype

```
void FAvaShape2DDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0848.md#sym-847882)

<a id="sym-847906"></a>

## FAvaShape2DDynamicMeshVisualizer::DrawSizeButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 60 · prototype

```
void FAvaShape2DDynamicMeshVisualizer::DrawSizeButtons(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

[Разбор связанной реализации](symbols-0848.md#sym-847883)

<a id="sym-847907"></a>

## FAvaShape2DDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 62 · prototype

```
void FAvaShape2DDynamicMeshVisualizer::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0848.md#sym-847887)

<a id="sym-847908"></a>

## FAvaShape2DDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 64 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

[Разбор связанной реализации](symbols-0848.md#sym-847890)

<a id="sym-847909"></a>

## FAvaShape2DDynamicMeshVisualizer::SnapLocation2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 67 · prototype

```
void FAvaShape2DDynamicMeshVisualizer::SnapLocation2D(FEditorViewportClient * InViewportClient,const FTransform & InActorTransform,FVector2D & OutLocation2D) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847888)

<a id="sym-847910"></a>

## FAvaShape2DDynamicMeshVisualizer::IsExtendBothSidesEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape2DDynMeshVis.h, строка 69 · prototype

```
bool FAvaShape2DDynamicMeshVisualizer::IsExtendBothSidesEnabled(FMeshType * InDynMesh) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847889)

<a id="sym-847911"></a>

## FAvaShape3DDynamicMeshVisualizer::FAvaShape3DDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 12 · function

```
FAvaShape3DDynamicMeshVisualizer::FAvaShape3DDynamicMeshVisualizer()
```

AST · строки 12–18

```
13 Инициализирует — : FAvaShapeDynamicMeshVisualizer() , SizeDragAnchor(INDEX_NONE)
16 Объявляет — using namespace UE::AvaCore;
17 Записывает в SizeProperty значение GetProperty<FMeshType>(GET_MEMBER_NAME_CHECKED(FMeshType, Size3D))
```

<a id="sym-847912"></a>

## FAvaShape3DDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 20 · function

```
TMap<UObject *,TArray<FProperty * >> FAvaShape3DDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

AST · строки 20–30

```
22 Объявляет — TMap<UObject*, TArray<FProperty*>> Properties = Super::GatherEditableProperties(InObject);
24 Если (FMeshType* DynMesh = Cast<FMeshType>(InObject))
26   Вызывает Properties.FindOrAdd(DynMesh).Add(SizeProperty)
29 Возвращает Properties
```

<a id="sym-847913"></a>

## FAvaShape3DDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 32 · function

```
bool FAvaShape3DDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 32–64

```
35 Если (InClick.GetKey() != EKeys::LeftMouseButton)
37   Вызывает EndEditing()
38   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
41 Объявляет — FMeshType* DynMesh = Cast<FMeshType>(const_cast<UActorComponent*>(InVisProxy->Component.Get()));
43 Если (DynMesh == nullptr)
45   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
49 Если (InVisProxy->IsA(HAvaShapeSizeHitProxy::StaticGetType()))
51   Если (!DynMesh->GetAllowEditSize())
53     Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
56   Вызывает EndEditing()
57   Записывает в SizeDragAnchor значение static_cast<HAvaShapeSizeHitProxy*>(InVisProxy)->DragAnchor
58   Вызывает StartEditing(InViewportClient, DynMesh)
60   Возвращает true
63 Возвращает FAvaShapeDynamicMeshVisualizer::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
```

<a id="sym-847914"></a>

## FAvaShape3DDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 66 · function

```
bool FAvaShape3DDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 66–87

```
68 Объявляет — const FMeshType* DynMesh3D = Cast<FMeshType>(DynamicMeshComponent.Get());
70 Если (!DynMesh3D)
72   Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
75 Если (SizeDragAnchor != INDEX_NONE)
82   Записывает в OutLocation значение GetFinalAnchorLocation(DynMesh3D, SizeDragAnchor)
83   Возвращает true
86 Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
```

<a id="sym-847915"></a>

## FAvaShape3DDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 89 · function

```
bool FAvaShape3DDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

Возвращает результат FAvaShapeDynamicMeshVisualizer::GetWidgetMode с аргументами InViewportClient, OutMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает FAvaShapeDynamicMeshVisualizer::GetWidgetMode(InViewportClient, OutMode)
```

<a id="sym-847916"></a>

## FAvaShape3DDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 95 · function

```
bool FAvaShape3DDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 95–127

```
98 Если (SizeDragAnchor != INDEX_NONE)
100   Объявляет — const EAvaDepthAlignment Depth = GetDAlignment(SizeDragAnchor);
101   Объявляет — const EAvaHorizontalAlignment Horizontal = GetHAlignment(SizeDragAnchor);
102   Объявляет — const EAvaVerticalAlignment Vertical = GetVAlignment(SizeDragAnchor);
104   Объявляет — uint8 AxisAllowed = EAxisList::Type::None;
106   Если (Depth != EAvaDepthAlignment::Center)
108     Обновляет AxisAllowed операцией |= с EAxisList::Type::X
111   Если (Horizontal != EAvaHorizontalAlignment::Center)
113     Обновляет AxisAllowed операцией |= с EAxisList::Type::Y
116   Если (Vertical != EAvaVerticalAlignment::Center)
118     Обновляет AxisAllowed операцией |= с EAxisList::Type::Z
121   Записывает в OutAxisList значение static_cast<EAxisList::Type>(AxisAllowed)
123   Возвращает true
126 Возвращает Super::GetWidgetAxisList(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-847917"></a>

## FAvaShape3DDynamicMeshVisualizer::HandleModifiedClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 129 · function

```
bool FAvaShape3DDynamicMeshVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

Возвращает результат FAvaShapeDynamicMeshVisualizer::HandleModifiedClick с аргументами InViewportClient, InHitProxy, InClick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–133

```
132 Возвращает FAvaShapeDynamicMeshVisualizer::HandleModifiedClick(InViewportClient, InHitProxy, InClick)
```

<a id="sym-847918"></a>

## FAvaShape3DDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 135 · function

```
bool FAvaShape3DDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

Возвращает результат FAvaShapeDynamicMeshVisualizer::ResetValue с аргументами InViewportClient, InHitProxy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FAvaShapeDynamicMeshVisualizer::ResetValue(InViewportClient, InHitProxy)
```

<a id="sym-847919"></a>

## FAvaShape3DDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 140 · function

```
bool FAvaShape3DDynamicMeshVisualizer::IsEditing() const
```

AST · строки 140–148

```
142 Если (SizeDragAnchor != INDEX_NONE)
144   Возвращает true
147 Возвращает Super::IsEditing()
```

<a id="sym-847920"></a>

## FAvaShape3DDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 150 · function

```
void FAvaShape3DDynamicMeshVisualizer::EndEditing()
```

AST · строки 150–155

```
152 Вызывает Super::EndEditing()
154 Записывает в SizeDragAnchor значение INDEX_NONE
```

<a id="sym-847921"></a>

## FAvaShape3DDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 157 · function

```
void FAvaShape3DDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 157–176

```
160 Вызывает Super::DrawVisualizationNotEditing(InComponent, InView, InPDI, InOutIconIndex)
162 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
164 Если (!DynMesh)
166   Завершает вызов без значения
169 Если (DynMesh->GetAllowEditSize())
171   Перебор — for (const AvaAlignment Alignment : SupportedAlignments)
173     Вызывает DrawSizeButton(DynMesh, InView, InPDI, Alignment)
```

<a id="sym-847922"></a>

## FAvaShape3DDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 178 · function

```
void FAvaShape3DDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 178–197

```
181 Вызывает Super::DrawVisualizationEditing(InComponent, InView, InPDI, InOutIconIndex)
183 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
185 Если (!DynMesh)
187   Завершает вызов без значения
190 Если (DynMesh->GetAllowEditSize())
192   Перебор — for (const AvaAlignment Alignment : SupportedAlignments)
194     Вызывает DrawSizeButton(DynMesh, InView, InPDI, Alignment)
```

<a id="sym-847923"></a>

## FAvaShape3DDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 199 · function

```
void FAvaShape3DDynamicMeshVisualizer::StoreInitialValues()
```

AST · строки 199–211

```
201 Вызывает Super::StoreInitialValues()
203 Объявляет — const FMeshType* DynMesh3D = Cast<FMeshType>(DynamicMeshComponent.Get());
205 Если (!DynMesh3D)
207   Завершает вызов без значения
210 Записывает в InitialSize значение DynMesh3D->GetSize3D()
```

<a id="sym-847924"></a>

## FAvaShape3DDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 213 · function

```
bool FAvaShape3DDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

AST · строки 213–368

```
216 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
218   Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
221 Объявляет — FMeshType* DynMesh3D = Cast<FMeshType>(DynamicMeshComponent.Get());
223 Если (!DynMesh3D)
225   Вызывает EndEditing()
226   Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
230 Объявляет — bool bExtendBothSide = false;
232 Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
234   Записывает в bExtendBothSide значение true
237 Если (SizeDragAnchor != INDEX_NONE)
239   Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
241     Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::XYZ)
243       Объявляет — FVector Size3D = InitialSize;
244       Объявляет — const FTransform Transform = InitialTransform;
245       Объявляет — FVector Location = FVector::ZeroVector;
247       Объявляет — FVector SizePosition = GetLocationFromAlignment(SizeDragAnchor, InitialSize);
248       Объявляет — const FVector InitialSizePosition = SizePosition;
250       Объявляет — const EAvaDepthAlignment Depth = GetDAlignment(SizeDragAnchor);
251       Объявляет — const EAvaHorizontalAlignment Horizontal = GetHAlignment(SizeDragAnchor);
252       Объявляет — const EAvaVerticalAlignment Vertical = GetVAlignment(SizeDragAnchor);
256       Если (Depth != EAvaDepthAlignment::Center)
259         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::X)
261           Обновляет SizePosition.X операцией += с InAccumulatedTranslation.X
265       Если (Horizontal != EAvaHorizontalAlignment::Center)
268         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
270           Обновляет SizePosition.Y операцией += с InAccumulatedTranslation.Y
274       Если (Vertical != EAvaVerticalAlignment::Center)
277         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
279           Обновляет SizePosition.Z операцией += с InAccumulatedTranslation.Z
283       Вызывает SnapLocation3D(InViewportClient, InitialTransform, SizePosition)
285       Объявляет — const FVector SizePositionChange = SizePosition - InitialSizePosition;
289       Если (Depth != EAvaDepthAlignment::Center)
292         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::X)
294           Обновляет Size3D.X операцией += с SizePositionChange.X * (Depth == EAvaDepthAlignment::Back ? -1 : 1)
298       Если (Horizontal != EAvaHorizontalAlignment::Center)
301         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
303           Обновляет Size3D.Y операцией += с SizePositionChange.Y * (Horizontal == EAvaHorizontalAlignment::Left ? -1 : 1)
307       Если (Vertical != EAvaVerticalAlignment::Center)
310         Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
312           Обновляет Size3D.Z операцией += с SizePositionChange.Z * (Vertical == EAvaVerticalAlignment::Bottom ? -1 : 1)
318       Если (!bExtendBothSide)
320         Объявляет — const FVector SizeChange = (Size3D - InitialSize) / 2.f;
322         Если (Depth != EAvaDepthAlignment::Center)
325           Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::X)
327             Обновляет Location.X операцией += с SizeChange.X * (Depth == EAvaDepthAlignment::Back ? -1 : 1)
331         Если (Horizontal != EAvaHorizontalAlignment::Center)
334           Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
336             Обновляет Location.Y операцией += с SizeChange.Y * (Horizontal == EAvaHorizontalAlignment::Left ? -1 : 1)
340         Если (Vertical != EAvaVerticalAlignment::Center)
343           Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
345             Обновляет Location.Z операцией += с SizeChange.Z * (Vertical == EAvaVerticalAlignment::Bottom ? -1 : 1)
350       Записывает в Size3D значение FVector::Max(Size3D, UAvaShapeDynamicMeshBase::MinSize3D)
351       Вызывает DynMesh3D->Modify()
352       Вызывает DynMesh3D->SetSize3D(Size3D)
354       Если (!bExtendBothSide)
356         Записывает в Location значение Transform.TransformPosition(Location)
357         Вызывает DynMesh3D->SetMeshRegenWorldLocation(Location, true)
358         Записывает в bHasBeenModified значение true
359         Вызывает NotifyPropertiesModified(DynMesh3D, {MeshRegenWorldLocationProperty}, EPropertyChangeType::Interactive)
364   Возвращает true
367 Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
```

<a id="sym-847925"></a>

## FAvaShape3DDynamicMeshVisualizer::SnapLocation3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.cpp, строка 370 · function

```
void FAvaShape3DDynamicMeshVisualizer::SnapLocation3D(FEditorViewportClient * InViewportClient,const FTransform & InActorTransform,FVector & OutLocation) const
```

AST · строки 370–422

```
373 Если (!SnapOperation.IsValid())
375   Завершает вызов без значения
378 Если (!this->DynamicMeshComponent.IsValid())
380   Завершает вызов без значения
383 Если (!this->DynamicMeshComponent->GetShapeActor())
385   Завершает вызов без значения
388 Объявляет — const FVector OriginalLocation3D = InActorTransform.TransformPosition(OutLocation);
389 Объявляет — FVector Location3D = OriginalLocation3D;
391 Вызывает SnapOperation->SnapLocation(Location3D)
393 Объявляет — FVector SnapOffset = Location3D - OriginalLocation3D;
394 Объявляет — const FMatrix WidgetTransform = InViewportClient->GetWidgetCoordSystem();
395 Объявляет — const EAxisList::Type AxisList = GetViewportWidgetAxisList(InViewportClient);
397 Записывает в SnapOffset значение WidgetTransform.InverseTransformVector(SnapOffset)
399 Если (!(AxisList & EAxisList::X))
401   Записывает в SnapOffset.X значение 0.f
404 Если (!(AxisList & EAxisList::Y))
406   Записывает в SnapOffset.Y значение 0.f
407   Вызывает SnapOperation->SetSnappedToX(false)
410 Если (!(AxisList & EAxisList::Z))
412   Записывает в SnapOffset.Z значение 0.f
413   Вызывает SnapOperation->SetSnappedToY(false)
416 Записывает в SnapOffset значение WidgetTransform.TransformVector(SnapOffset)
418 Записывает в Location3D значение OriginalLocation3D + SnapOffset
419 Записывает в Location3D значение InActorTransform.InverseTransformPosition(Location3D)
421 Записывает в OutLocation значение Location3D
```

<a id="sym-847926"></a>

## FAvaShape3DDynamicMeshVisualizer::FAvaShape3DDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 15 · prototype

```
FAvaShape3DDynamicMeshVisualizer::FAvaShape3DDynamicMeshVisualizer()
```

[Разбор связанной реализации](symbols-0848.md#sym-847911)

<a id="sym-847927"></a>

## FAvaShape3DDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 18 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaShape3DDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847912)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-847928"></a>

## FAvaShape3DDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 19 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0848.md#sym-847913)

<a id="sym-847929"></a>

## FAvaShape3DDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 21 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847914)

<a id="sym-847930"></a>

## FAvaShape3DDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 22 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847915)

<a id="sym-847931"></a>

## FAvaShape3DDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 23 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847916)

<a id="sym-847932"></a>

## FAvaShape3DDynamicMeshVisualizer::HandleModifiedClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 25 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0848.md#sym-847917)

<a id="sym-847933"></a>

## FAvaShape3DDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 26 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0848.md#sym-847918)

<a id="sym-847934"></a>

## FAvaShape3DDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 27 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0848.md#sym-847919)

<a id="sym-847935"></a>

## FAvaShape3DDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 28 · prototype

```
void FAvaShape3DDynamicMeshVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0848.md#sym-847920)

<a id="sym-847936"></a>

## FAvaShape3DDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 55 · prototype

```
void FAvaShape3DDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0848.md#sym-847921)

<a id="sym-847937"></a>

## FAvaShape3DDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 57 · prototype

```
void FAvaShape3DDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0848.md#sym-847922)

<a id="sym-847938"></a>

## FAvaShape3DDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 59 · prototype

```
void FAvaShape3DDynamicMeshVisualizer::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0848.md#sym-847923)

<a id="sym-847939"></a>

## FAvaShape3DDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 60 · prototype

```
bool FAvaShape3DDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

[Разбор связанной реализации](symbols-0848.md#sym-847924)

<a id="sym-847940"></a>

## FAvaShape3DDynamicMeshVisualizer::SnapLocation3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShape3DDynMeshVis.h, строка 63 · prototype

```
void FAvaShape3DDynamicMeshVisualizer::SnapLocation3D(FEditorViewportClient * InViewportClient,const FTransform & InActorTransform,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847925)

<a id="sym-847941"></a>

## FAvaShapeConeDynamicMeshVisualizer::FAvaShapeConeDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 16 · function

```
FAvaShapeConeDynamicMeshVisualizer::FAvaShapeConeDynamicMeshVisualizer()
```

AST · строки 16–29

```
17 Инициализирует — : FAvaShape3DDynamicMeshVisualizer() , bEditingTopRadius(false) , InitialTopRadius(0) , bEditingNumSides(false) , InitialNumSides(0) , bEditingAngleDegree(false) , InitialAngleDegree(0)
25 Объявляет — using namespace UE::AvaCore;
26 Записывает в TopRadiusProperty значение GetProperty<UAvaShapeConeDynamicMesh>(GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, TopRadius))
27 Записывает в NumSidesProperty значение GetProperty<UAvaShapeConeDynamicMesh>(GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, NumSides))
28 Записывает в AngleDegreeProperty значение GetProperty<UAvaShapeConeDynamicMesh>(GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, AngleDegree))
```

<a id="sym-847942"></a>

## FAvaShapeConeDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 31 · function

```
TMap<UObject *,TArray<FProperty * >> FAvaShapeConeDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

AST · строки 31–43

```
33 Объявляет — TMap<UObject*, TArray<FProperty*>> Properties = Super::GatherEditableProperties(InObject);
35 Если (FMeshType* DynMesh = Cast<FMeshType>(InObject))
37   Вызывает Properties.FindOrAdd(DynMesh).Add(TopRadiusProperty)
38   Вызывает Properties.FindOrAdd(DynMesh).Add(NumSidesProperty)
39   Вызывает Properties.FindOrAdd(DynMesh).Add(AngleDegreeProperty)
42 Возвращает Properties
```

<a id="sym-847943"></a>

## FAvaShapeConeDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 45 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 45–87

```
48 Если (InClick.GetKey() != EKeys::LeftMouseButton)
50   Вызывает EndEditing()
51   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
54 Объявляет — FMeshType* DynMesh = Cast<FMeshType>(const_cast<UActorComponent*>(InVisProxy->Component.Get()));
56 Если (DynMesh == nullptr)
58   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
62 Если (InVisProxy->IsA(HAvaShapeNumSidesHitProxy::StaticGetType()))
64   Вызывает EndEditing()
65   Записывает в bEditingNumSides значение true
66   Вызывает StartEditing(InViewportClient, DynMesh)
67   Возвращает true
70 Если (InVisProxy->IsA(HAvaShapeInnerSizeHitProxy::StaticGetType()))
72   Вызывает EndEditing()
73   Записывает в bEditingTopRadius значение true
74   Вызывает StartEditing(InViewportClient, DynMesh)
75   Возвращает true
78 Если (InVisProxy->IsA(HAvaShapeAngleDegreeHitProxy::StaticGetType()))
80   Вызывает EndEditing()
81   Записывает в bEditingAngleDegree значение true
82   Вызывает StartEditing(InViewportClient, DynMesh)
83   Возвращает true
86 Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
```

<a id="sym-847944"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 89 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 89–121

```
92 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(DynamicMeshComponent.Get());
94 Если (DynMesh)
96   Если (bEditingNumSides)
98     Записывает в OutLocation значение DynMesh->GetShapeActor()->GetActorLocation()
99     Возвращает true
102   Если (bEditingTopRadius)
104     Объявляет — const float OffsetY = DynMesh->GetSize3D().X * DynMesh->GetTopRadius() / 2.f;
105     Объявляет — const float OffsetZ = DynMesh->GetSize3D().Z / 2.f;
106     Объявляет — const FVector Offset = FVector(0.f, OffsetY, OffsetZ);
107     Записывает в OutLocation значение DynamicMeshComponent->GetShapeActor()->GetTransform().TransformPosition(Offset)
108     Возвращает true
111   Если (bEditingAngleDegree)
113     Объявляет — const float OffsetZ = DynMesh->GetSize3D().Z / 2.f;
114     Объявляет — const FVector Offset = FVector(0.f, 0.f, -OffsetZ);
115     Записывает в OutLocation значение DynamicMeshComponent->GetShapeActor()->GetTransform().TransformPosition(Offset)
116     Возвращает true
120 Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
```

<a id="sym-847945"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 123 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

AST · строки 123–145

```
126 Если (bEditingNumSides)
128   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Scale
129   Возвращает true
132 Если (bEditingTopRadius)
134   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Translate
135   Возвращает true
138 Если (bEditingAngleDegree)
140   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Rotate
141   Возвращает true
144 Возвращает Super::GetWidgetMode(InViewportClient, OutMode)
```

<a id="sym-847946"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 147 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 147–169

```
150 Если (bEditingNumSides)
152   Записывает в OutAxisList значение EAxisList::Type::Y
153   Возвращает true
156 Если (bEditingTopRadius)
158   Записывает в OutAxisList значение EAxisList::Type::Screen
159   Возвращает true
162 Если (bEditingAngleDegree)
164   Записывает в OutAxisList значение EAxisList::Type::Z
165   Возвращает true
168 Возвращает Super::GetWidgetAxisList(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-847947"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 171 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 171–181

```
174 Если (bEditingTopRadius)
176   Записывает в OutAxisList значение EAxisList::Type::Y
177   Возвращает true
180 Возвращает Super::GetWidgetAxisListDragOverride(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-847948"></a>

## FAvaShapeConeDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 183 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

AST · строки 183–254

```
185 Если (!InHitProxy->IsA(HAvaShapeNumSidesHitProxy::StaticGetType()) && !InHitProxy->IsA(HAvaShapeInnerSizeHitProxy::StaticGetType()) && !InHitProxy->IsA(HAvaShapeAngleDegreeHitProxy::StaticGetType()) )
189   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
193 Если (InHitProxy->IsA(HAvaShapeNumSidesHitProxy::StaticGetType()))
195   Объявляет — const HAvaShapeNumSidesHitProxy* NumSidesHitProxy = static_cast<HAvaShapeNumSidesHitProxy*>(InHitProxy);
197   Если (NumSidesHitProxy->Component.IsValid())
199     Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>( const_cast<UActorComponent*>(NumSidesHitProxy->Component.Get()));
202     Если (HitProxyDynamicMesh)
204       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AvaShapeVisualizer", "VisualizerResetValue", "Visualizer Reset Value"));
205       Вызывает HitProxyDynamicMesh->SetFlags(RF_Transactional)
206       Вызывает HitProxyDynamicMesh->Modify()
207       Вызывает HitProxyDynamicMesh->SetNumSides(64)
208       Вызывает NotifyPropertyModified(HitProxyDynamicMesh, NumSidesProperty, EPropertyChangeType::ValueSet)
213 Иначе
213   Если (InHitProxy->IsA(HAvaShapeInnerSizeHitProxy::StaticGetType()))
215     Объявляет — const HAvaShapeInnerSizeHitProxy* TopRadiusHitProxy = static_cast<HAvaShapeInnerSizeHitProxy*>(InHitProxy);
217     Если (TopRadiusHitProxy->Component.IsValid())
219       Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>( const_cast<UActorComponent*>(TopRadiusHitProxy->Component.Get()));
222       Если (HitProxyDynamicMesh)
224         Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AvaShapeVisualizer", "VisualizerResetValue", "Visualizer Reset Value"));
225         Вызывает HitProxyDynamicMesh->SetFlags(RF_Transactional)
226         Вызывает HitProxyDynamicMesh->Modify()
227         Вызывает HitProxyDynamicMesh->SetTopRadius(0.f)
228         Вызывает NotifyPropertyModified(HitProxyDynamicMesh, TopRadiusProperty, EPropertyChangeType::ValueSet)
233   Иначе
233     Если (InHitProxy->IsA(HAvaShapeAngleDegreeHitProxy::StaticGetType()))
235       Объявляет — const HAvaShapeAngleDegreeHitProxy* AngleDegreeHitProxy = static_cast<HAvaShapeAngleDegreeHitProxy*>(InHitProxy);
237       Если (AngleDegreeHitProxy->Component.IsValid())
239         Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>( const_cast<UActorComponent*>(AngleDegreeHitProxy->Component.Get()));
242         Если (HitProxyDynamicMesh)
244           Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AvaShapeVisualizer", "VisualizerResetValue", "Visualizer Reset Value"));
245           Вызывает HitProxyDynamicMesh->SetFlags(RF_Transactional)
246           Вызывает HitProxyDynamicMesh->Modify()
247           Вызывает HitProxyDynamicMesh->SetAngleDegree(360.f)
248           Вызывает NotifyPropertyModified(HitProxyDynamicMesh, AngleDegreeProperty, EPropertyChangeType::ValueSet)
253 Возвращает true
```

<a id="sym-847949"></a>

## FAvaShapeConeDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 256 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::IsEditing() const
```

AST · строки 256–264

```
258 Если (bEditingAngleDegree || bEditingNumSides || bEditingTopRadius)
260   Возвращает true
263 Возвращает Super::IsEditing()
```

<a id="sym-847950"></a>

## FAvaShapeConeDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 266 · function

```
void FAvaShapeConeDynamicMeshVisualizer::EndEditing()
```

AST · строки 266–273

```
268 Вызывает Super::EndEditing()
270 Записывает в bEditingAngleDegree значение false
271 Записывает в bEditingNumSides значение false
272 Записывает в bEditingTopRadius значение false
```

<a id="sym-847951"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 275 · function

```
void FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 275–295

```
278 Вызывает Super::DrawVisualizationNotEditing(InComponent, InView, InPDI, InOutIconIndex)
280 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
282 Если (!DynMesh)
284   Завершает вызов без значения
287 Вызывает DrawNumSidesButton(DynMesh, InView, InPDI, InOutIconIndex, Inactive)
288 Операция — ++InOutIconIndex
290 Вызывает DrawTopRadiusButton(DynMesh, InView, InPDI, InOutIconIndex, Inactive)
291 Операция — ++InOutIconIndex
293 Вызывает DrawAngleDegreeButton(DynMesh, InView, InPDI, InOutIconIndex, Inactive)
294 Операция — ++InOutIconIndex
```

<a id="sym-847952"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 297 · function

```
void FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 297–317

```
300 Вызывает Super::DrawVisualizationEditing(InComponent, InView, InPDI, InOutIconIndex)
302 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
304 Если (!DynMesh)
306   Завершает вызов без значения
309 Вызывает DrawNumSidesButton(DynMesh, InView, InPDI, InOutIconIndex, bEditingNumSides ? Active : Inactive)
310 Операция — ++InOutIconIndex
312 Вызывает DrawTopRadiusButton(DynMesh, InView, InPDI, InOutIconIndex, bEditingTopRadius ? Active : Inactive)
313 Операция — ++InOutIconIndex
315 Вызывает DrawAngleDegreeButton(DynMesh, InView, InPDI, InOutIconIndex, bEditingAngleDegree ? Active : Inactive)
316 Операция — ++InOutIconIndex
```

<a id="sym-847953"></a>

## FAvaShapeConeDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 319 · function

```
bool FAvaShapeConeDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

AST · строки 319–388

```
322 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
324   Возвращает false
327 Объявляет — FMeshType* DynMesh = Cast<FMeshType>(DynamicMeshComponent.Get());
329 Если (DynMesh)
331   Если (bEditingNumSides)
333     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Scale)
335       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
337         Объявляет — int32 NumSides = InitialNumSides;
338         Записывает в NumSides значение FMath::Clamp(NumSides + static_cast<int32>(InAccumulatedScale.Y), 1, 128)
339         Вызывает DynMesh->Modify()
340         Вызывает DynMesh->SetNumSides(NumSides)
342         Записывает в bHasBeenModified значение true
343         Вызывает NotifyPropertyModified(DynMesh, NumSidesProperty, EPropertyChangeType::Interactive)
346     Возвращает true
348   Если (bEditingTopRadius)
350     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
352       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
354         Объявляет — float TopRadius = InitialTopRadius;
355         Записывает в TopRadius значение FMath::Clamp(TopRadius + (InAccumulatedTranslation.Y / DynMesh->GetSize3D().X * 2.f), 0.0, 1.f)
356         Вызывает DynMesh->Modify()
357         Вызывает DynMesh->SetTopRadius(TopRadius)
359         Записывает в bHasBeenModified значение true
360         Вызывает NotifyPropertyModified(DynMesh, TopRadiusProperty, EPropertyChangeType::Interactive)
363     Возвращает true
365   Если (bEditingAngleDegree)
367     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Rotate)
369       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
371         Объявляет — float AngleDegree = InitialAngleDegree;
372         Записывает в AngleDegree значение FMath::Clamp(AngleDegree + static_cast<int32>(InAccumulatedRotation.Yaw), 0.f, 360.f)
373         Вызывает DynMesh->Modify()
374         Вызывает DynMesh->SetAngleDegree(AngleDegree)
376         Записывает в bHasBeenModified значение true
377         Вызывает NotifyPropertyModified(DynMesh, AngleDegreeProperty, EPropertyChangeType::Interactive)
382 Иначе
384   Вызывает EndEditing()
387 Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
```

<a id="sym-847954"></a>

## FAvaShapeConeDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 390 · function

```
void FAvaShapeConeDynamicMeshVisualizer::StoreInitialValues()
```

AST · строки 390–404

```
392 Вызывает Super::StoreInitialValues()
394 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(DynamicMeshComponent.Get());
396 Если (!DynMesh)
398   Завершает вызов без значения
401 Записывает в InitialNumSides значение DynMesh->GetNumSides()
402 Записывает в InitialTopRadius значение DynMesh->GetTopRadius()
403 Записывает в InitialAngleDegree значение DynMesh->GetAngleDegree()
```

<a id="sym-847955"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawTopRadiusButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 406 · function

```
void FAvaShapeConeDynamicMeshVisualizer::DrawTopRadiusButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

AST · строки 406–424

```
409 Объявляет — UTexture2D* CornerSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::CornerSprite);
411 Если (!CornerSprite || !CornerSprite->GetResource())
413   Завершает вызов без значения
416 Объявляет — FVector IconLocation;
417 Объявляет — float IconSize;
418 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
420 Вызывает InPDI->SetHitProxy(new HAvaShapeInnerSizeHitProxy(InDynMesh))
421 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, CornerSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
423 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-847956"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawNumSidesButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 426 · function

```
void FAvaShapeConeDynamicMeshVisualizer::DrawNumSidesButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

AST · строки 426–444

```
429 Объявляет — UTexture2D* NumSidesSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::NumSidesSprite);
431 Если (!NumSidesSprite || !NumSidesSprite->GetResource())
433   Завершает вызов без значения
436 Объявляет — FVector IconLocation;
437 Объявляет — float IconSize;
438 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
440 Вызывает InPDI->SetHitProxy(new HAvaShapeNumSidesHitProxy(InDynMesh))
441 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, NumSidesSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
443 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-847957"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawAngleDegreeButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.cpp, строка 446 · function

```
void FAvaShapeConeDynamicMeshVisualizer::DrawAngleDegreeButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

AST · строки 446–464

```
449 Объявляет — UTexture2D* InnerSizeSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::InnerSizeSprite);
451 Если (!InnerSizeSprite || !InnerSizeSprite->GetResource())
453   Завершает вызов без значения
456 Объявляет — FVector IconLocation;
457 Объявляет — float IconSize;
458 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
460 Вызывает InPDI->SetHitProxy(new HAvaShapeAngleDegreeHitProxy(InDynMesh, MakeAlignment(EAvaDepthAlignment::Center, EAvaHorizontalAlignment::Center, EAvaVerticalAlignment::Center)))
461 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, InnerSizeSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
463 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-847958"></a>

## FAvaShapeConeDynamicMeshVisualizer::FAvaShapeConeDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 15 · prototype

```
FAvaShapeConeDynamicMeshVisualizer::FAvaShapeConeDynamicMeshVisualizer()
```

[Разбор связанной реализации](symbols-0848.md#sym-847941)

<a id="sym-847959"></a>

## FAvaShapeConeDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 18 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaShapeConeDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847942)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-847960"></a>

## FAvaShapeConeDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 19 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0848.md#sym-847943)

<a id="sym-847961"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 21 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847944)

<a id="sym-847962"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 22 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847945)

<a id="sym-847963"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 23 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847946)

<a id="sym-847964"></a>

## FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 25 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847947)

<a id="sym-847965"></a>

## FAvaShapeConeDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 27 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0848.md#sym-847948)

<a id="sym-847966"></a>

## FAvaShapeConeDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 28 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0848.md#sym-847949)

<a id="sym-847967"></a>

## FAvaShapeConeDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 29 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0848.md#sym-847950)

<a id="sym-847968"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 44 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0848.md#sym-847951)

<a id="sym-847969"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 46 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0848.md#sym-847952)

<a id="sym-847970"></a>

## FAvaShapeConeDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 48 · prototype

```
bool FAvaShapeConeDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

[Разбор связанной реализации](symbols-0848.md#sym-847953)

<a id="sym-847971"></a>

## FAvaShapeConeDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 50 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0848.md#sym-847954)

<a id="sym-847972"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawTopRadiusButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 52 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::DrawTopRadiusButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847955)

<a id="sym-847973"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawNumSidesButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 54 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::DrawNumSidesButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847956)

<a id="sym-847974"></a>

## FAvaShapeConeDynamicMeshVisualizer::DrawAngleDegreeButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeConeDynMeshVis.h, строка 56 · prototype

```
void FAvaShapeConeDynamicMeshVisualizer::DrawAngleDegreeButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847957)

<a id="sym-847975"></a>

## FAvaShapeCubeDynamicMeshVisualizer::FAvaShapeCubeDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 16 · function

```
FAvaShapeCubeDynamicMeshVisualizer::FAvaShapeCubeDynamicMeshVisualizer()
```

AST · строки 16–26

```
17 Инициализирует — : FAvaShape3DDynamicMeshVisualizer() , bEditingBevelSizeRatio(false) , InitialBevelSizeRatio(0) , bEditingBevelNum(false) , InitialBevelNum(0)
23 Объявляет — using namespace UE::AvaCore;
24 Записывает в BevelNumProperty значение GetProperty<FMeshType>(GET_MEMBER_NAME_CHECKED(FMeshType, BevelNum))
25 Записывает в BevelSizeRatioProperty значение GetProperty<FMeshType>(GET_MEMBER_NAME_CHECKED(FMeshType, BevelSizeRatio))
```

<a id="sym-847976"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 28 · function

```
TMap<UObject *,TArray<FProperty * >> FAvaShapeCubeDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

AST · строки 28–39

```
30 Объявляет — TMap<UObject*, TArray<FProperty*>> Properties = Super::GatherEditableProperties(InObject);
32 Если (FMeshType* DynMesh = Cast<FMeshType>(InObject))
34   Вызывает Properties.FindOrAdd(DynMesh).Add(BevelNumProperty)
35   Вызывает Properties.FindOrAdd(DynMesh).Add(BevelSizeRatioProperty)
38 Возвращает Properties
```

<a id="sym-847977"></a>

## FAvaShapeCubeDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 41 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 41–74

```
44 Если (InClick.GetKey() != EKeys::LeftMouseButton)
46   Вызывает EndEditing()
47   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
50 Объявляет — FMeshType* DynMesh = Cast<FMeshType>(const_cast<UActorComponent*>(InVisProxy->Component.Get()));
52 Если (DynMesh == nullptr)
54   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
57 Если (InVisProxy->IsA(HAvaShapeNumSidesHitProxy::StaticGetType()))
59   Вызывает EndEditing()
60   Записывает в bEditingBevelNum значение true
61   Вызывает StartEditing(InViewportClient, DynMesh)
62   Возвращает true
65 Если (InVisProxy->IsA(HAvaShapeCornersHitProxy::StaticGetType()))
67   Вызывает EndEditing()
68   Записывает в bEditingBevelSizeRatio значение true
69   Вызывает StartEditing(InViewportClient, DynMesh)
70   Возвращает true
73 Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
```

<a id="sym-847978"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 76 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 76–99

```
79 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(DynamicMeshComponent.Get());
81 Если (DynMesh)
83   Если (bEditingBevelNum)
85     Записывает в OutLocation значение DynMesh->GetShapeActor()->GetActorLocation()
86     Возвращает true
89   Если (bEditingBevelSizeRatio)
91     Объявляет — const float OffsetY = DynMesh->GetBevelSizeRatio();
92     Объявляет — const FVector Offset = FVector(0.f, OffsetY, 0.f);
93     Записывает в OutLocation значение DynamicMeshComponent->GetShapeActor()->GetTransform().TransformPosition(Offset)
94     Возвращает true
98 Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
```

<a id="sym-847979"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 101 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

AST · строки 101–117

```
104 Если (bEditingBevelNum)
106   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Scale
107   Возвращает true
110 Если (bEditingBevelSizeRatio)
112   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Translate
113   Возвращает true
116 Возвращает Super::GetWidgetMode(InViewportClient, OutMode)
```

<a id="sym-847980"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 119 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 119–135

```
122 Если (bEditingBevelNum)
124   Записывает в OutAxisList значение EAxisList::Type::Y
125   Возвращает true
128 Если (bEditingBevelSizeRatio)
130   Записывает в OutAxisList значение EAxisList::Type::Screen
131   Возвращает true
134 Возвращает Super::GetWidgetAxisList(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-847981"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 137 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 137–147

```
140 Если (bEditingBevelSizeRatio)
142   Записывает в OutAxisList значение EAxisList::Type::Y
143   Возвращает true
146 Возвращает Super::GetWidgetAxisListDragOverride(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-847982"></a>

## FAvaShapeCubeDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 149 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

AST · строки 149–197

```
151 Если (!InHitProxy->IsA(HAvaShapeNumSidesHitProxy::StaticGetType()) && !InHitProxy->IsA(HAvaShapeCornersHitProxy::StaticGetType()))
154   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
157 Если (InHitProxy->IsA(HAvaShapeNumSidesHitProxy::StaticGetType()))
159   Объявляет — const HAvaShapeNumSidesHitProxy* NumBevelHitProxy = static_cast<HAvaShapeNumSidesHitProxy*>(InHitProxy);
161   Если (NumBevelHitProxy->Component.IsValid())
163     Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>( const_cast<UActorComponent*>(NumBevelHitProxy->Component.Get()));
166     Если (HitProxyDynamicMesh)
168       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AvaShapeVisualizer", "VisualizerResetValue", "Visualizer Reset Value"));
169       Вызывает HitProxyDynamicMesh->SetFlags(RF_Transactional)
170       Вызывает HitProxyDynamicMesh->Modify()
171       Вызывает HitProxyDynamicMesh->SetBevelNum(1)
172       Вызывает NotifyPropertyModified(HitProxyDynamicMesh, BevelNumProperty, EPropertyChangeType::ValueSet)
176 Иначе
176   Если (InHitProxy->IsA(HAvaShapeCornersHitProxy::StaticGetType()))
178     Объявляет — const HAvaShapeCornersHitProxy* BevelSizeHitProxy = static_cast<HAvaShapeCornersHitProxy*>(InHitProxy);
180     Если (BevelSizeHitProxy->Component.IsValid())
182       Объявляет — FMeshType* HitProxyDynamicMesh = Cast<FMeshType>( const_cast<UActorComponent*>(BevelSizeHitProxy->Component.Get()));
185       Если (HitProxyDynamicMesh)
187         Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AvaShapeVisualizer", "VisualizerResetValue", "Visualizer Reset Value"));
188         Вызывает HitProxyDynamicMesh->SetFlags(RF_Transactional)
189         Вызывает HitProxyDynamicMesh->Modify()
190         Вызывает HitProxyDynamicMesh->SetBevelSizeRatio(0.f)
191         Вызывает NotifyPropertyModified(HitProxyDynamicMesh, BevelSizeRatioProperty, EPropertyChangeType::ValueSet)
196 Возвращает true
```

<a id="sym-847983"></a>

## FAvaShapeCubeDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 199 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::IsEditing() const
```

AST · строки 199–207

```
201 Если (bEditingBevelNum || bEditingBevelSizeRatio)
203   Возвращает true
206 Возвращает Super::IsEditing()
```

<a id="sym-847984"></a>

## FAvaShapeCubeDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 209 · function

```
void FAvaShapeCubeDynamicMeshVisualizer::EndEditing()
```

AST · строки 209–215

```
211 Вызывает Super::EndEditing()
213 Записывает в bEditingBevelNum значение false
214 Записывает в bEditingBevelSizeRatio значение false
```

<a id="sym-847985"></a>

## FAvaShapeCubeDynamicMeshVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 217 · function

```
void FAvaShapeCubeDynamicMeshVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 217–234

```
220 Вызывает Super::DrawVisualizationNotEditing(InComponent, InView, InPDI, InOutIconIndex)
222 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
224 Если (!DynMesh)
226   Завершает вызов без значения
229 Вызывает DrawBevelSizeRatioButton(DynMesh, InView, InPDI, InOutIconIndex, Inactive)
230 Операция — ++InOutIconIndex
232 Вызывает DrawBevelNumButton(DynMesh, InView, InPDI, InOutIconIndex, Inactive)
233 Операция — ++InOutIconIndex
```

<a id="sym-847986"></a>

## FAvaShapeCubeDynamicMeshVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 236 · function

```
void FAvaShapeCubeDynamicMeshVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 236–253

```
239 Вызывает Super::DrawVisualizationEditing(InComponent, InView, InPDI, InOutIconIndex)
241 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(InComponent);
243 Если (!DynMesh)
245   Завершает вызов без значения
248 Вызывает DrawBevelSizeRatioButton(DynMesh, InView, InPDI, InOutIconIndex, bEditingBevelSizeRatio ? Active : Inactive)
249 Операция — ++InOutIconIndex
251 Вызывает DrawBevelNumButton(DynMesh, InView, InPDI, InOutIconIndex, bEditingBevelNum ? Active : Inactive)
252 Операция — ++InOutIconIndex
```

<a id="sym-847987"></a>

## FAvaShapeCubeDynamicMeshVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 255 · function

```
bool FAvaShapeCubeDynamicMeshVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

AST · строки 255–311

```
258 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
260   Возвращает false
263 Объявляет — FMeshType* DynMesh = Cast<FMeshType>(DynamicMeshComponent.Get());
265 Если (DynMesh)
267   Если (bEditingBevelNum)
269     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Scale)
271       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
273         Объявляет — int32 BevelNum = InitialBevelNum;
274         Записывает в BevelNum значение FMath::Clamp(BevelNum + static_cast<int32>(InAccumulatedScale.Y), 1, 255)
275         Вызывает DynMesh->Modify()
276         Вызывает DynMesh->SetBevelNum(BevelNum)
278         Записывает в bHasBeenModified значение true
279         Вызывает NotifyPropertyModified(DynMesh, BevelNumProperty, EPropertyChangeType::Interactive)
283     Возвращает true
286   Если (bEditingBevelSizeRatio)
288     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
290       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
292         Объявляет — float BevelSize = InitialBevelSizeRatio;
293         Записывает в BevelSize значение FMath::Clamp(BevelSize + InAccumulatedTranslation.Y, 0.f, DynMesh->GetMaxBevelSize())
294         Вызывает DynMesh->Modify()
295         Вызывает DynMesh->SetBevelSizeRatio(BevelSize)
297         Записывает в bHasBeenModified значение true
298         Вызывает NotifyPropertyModified(DynMesh, BevelSizeRatioProperty, EPropertyChangeType::Interactive)
302     Возвращает true
305 Иначе
307   Вызывает EndEditing()
310 Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
```

<a id="sym-847988"></a>

## FAvaShapeCubeDynamicMeshVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 313 · function

```
void FAvaShapeCubeDynamicMeshVisualizer::StoreInitialValues()
```

AST · строки 313–326

```
315 Вызывает Super::StoreInitialValues()
317 Объявляет — const FMeshType* DynMesh = Cast<FMeshType>(DynamicMeshComponent.Get());
319 Если (!DynMesh)
321   Завершает вызов без значения
324 Записывает в InitialBevelNum значение DynMesh->GetBevelNum()
325 Записывает в InitialBevelSizeRatio значение DynMesh->GetBevelSizeRatio()
```

<a id="sym-847989"></a>

## FAvaShapeCubeDynamicMeshVisualizer::DrawBevelSizeRatioButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 328 · function

```
void FAvaShapeCubeDynamicMeshVisualizer::DrawBevelSizeRatioButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

AST · строки 328–346

```
331 Объявляет — UTexture2D* CornerSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::CornerSprite);
333 Если (!CornerSprite || !CornerSprite->GetResource())
335   Завершает вызов без значения
338 Объявляет — FVector IconLocation;
339 Объявляет — float IconSize;
340 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
342 Вызывает InPDI->SetHitProxy(new HAvaShapeCornersHitProxy(InDynMesh))
343 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, CornerSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
345 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-847990"></a>

## FAvaShapeCubeDynamicMeshVisualizer::DrawBevelNumButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.cpp, строка 348 · function

```
void FAvaShapeCubeDynamicMeshVisualizer::DrawBevelNumButton(const FMeshType * InDynMesh,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,const FLinearColor & InColor) const
```

AST · строки 348–366

```
351 Объявляет — UTexture2D* NumSidesSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::NumSidesSprite);
353 Если (!NumSidesSprite || !NumSidesSprite->GetResource())
355   Завершает вызов без значения
358 Объявляет — FVector IconLocation;
359 Объявляет — float IconSize;
360 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
362 Вызывает InPDI->SetHitProxy(new HAvaShapeNumSidesHitProxy(InDynMesh))
363 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, NumSidesSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
365 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-847991"></a>

## FAvaShapeCubeDynamicMeshVisualizer::FAvaShapeCubeDynamicMeshVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 15 · prototype

```
FAvaShapeCubeDynamicMeshVisualizer::FAvaShapeCubeDynamicMeshVisualizer()
```

[Разбор связанной реализации](symbols-0848.md#sym-847975)

<a id="sym-847992"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 18 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaShapeCubeDynamicMeshVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847976)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-847993"></a>

## FAvaShapeCubeDynamicMeshVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 19 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0848.md#sym-847977)

<a id="sym-847994"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 21 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847978)

<a id="sym-847995"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 22 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847979)

<a id="sym-847996"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 23 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847980)

<a id="sym-847997"></a>

## FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 25 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0848.md#sym-847981)

<a id="sym-847998"></a>

## FAvaShapeCubeDynamicMeshVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 27 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0848.md#sym-847982)

<a id="sym-847999"></a>

## FAvaShapeCubeDynamicMeshVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 28 · prototype

```
bool FAvaShapeCubeDynamicMeshVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0848.md#sym-847983)

<a id="sym-848000"></a>

## FAvaShapeCubeDynamicMeshVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/Private/Visualizers/AvaShapeCubeDynMeshVis.h, строка 29 · prototype

```
void FAvaShapeCubeDynamicMeshVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0848.md#sym-847984)

