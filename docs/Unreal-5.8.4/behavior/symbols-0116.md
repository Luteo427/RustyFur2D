# Записи 115001–116000

[По модулям](README.md) · [Предыдущий том](symbols-0115.md) · [Следующий том](symbols-0117.md)

<a id="sym-115001"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::SetBoneData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.cpp, строка 15 · function

```
void UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::SetBoneData()
```

AST · строки 15–33

```
17 Объявляет — TConstArrayView<TArray<int32>> SimBoneIndices = AccessoryMeshFacade.GetSimAccessoryMeshBoneIndices();
18 Объявляет — TConstArrayView<TArray<float>> SimBoneWeights = AccessoryMeshFacade.GetSimAccessoryMeshBoneWeights();
19 Вызывает check(SimBoneIndices.Num() == SimBoneWeights.Num())
20 Вызывает BoneData.SetNum(SimBoneIndices.Num())
21 Цикл — for (int32 VertexIndex = 0; VertexIndex < SimBoneIndices.Num(); ++VertexIndex)
23   Вызывает check(SimBoneIndices[VertexIndex].Num() == SimBoneWeights[VertexIndex].Num())
24   Вызывает check(SimBoneIndices[VertexIndex].Num() <= FClothVertBoneData::MaxTotalInfluences)
26   Записывает в BoneData[VertexIndex].NumInfluences значение FMath::Min(SimBoneIndices[VertexIndex].Num(), FClothVertBoneData::MaxTotalInfluences)
27   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneData[VertexIndex].NumInfluences; ++BoneIndex)
29     Записывает в BoneData[VertexIndex].BoneIndices[BoneIndex] значение SimBoneIndices[VertexIndex][BoneIndex]
30     Записывает в BoneData[VertexIndex].BoneWeights[BoneIndex] значение SimBoneWeights[VertexIndex][BoneIndex]
```

<a id="sym-115002"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::~FClothSimulationAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.cpp, строка 35 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::~FClothSimulationAccessoryMesh()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115003"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNumPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.cpp, строка 37 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNumPoints() const
```

AST · строки 37–40

```
39 Возвращает AccessoryMeshFacade.GetSimAccessoryMeshPosition3D().Num()
```

<a id="sym-115004"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.cpp, строка 42 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetPositions() const
```

Возвращает результат AccessoryMeshFacade.GetSimAccessoryMeshPosition3D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает AccessoryMeshFacade.GetSimAccessoryMeshPosition3D()
```

<a id="sym-115005"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNormals

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.cpp, строка 47 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNormals() const
```

Возвращает результат AccessoryMeshFacade.GetSimAccessoryMeshNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает AccessoryMeshFacade.GetSimAccessoryMeshNormal()
```

<a id="sym-115006"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::FClothSimulationAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 15 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::FClothSimulationAccessoryMesh(const TSharedRef<FCollectionClothConstFacade> & InClothFacade,const::Chaos::FClothingSimulationMesh & InMesh,const int32 InAccessoryMeshIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-115000)

<a id="sym-115007"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::~FClothSimulationAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 17 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::~FClothSimulationAccessoryMesh()
```

[Разбор связанной реализации](symbols-0116.md#sym-115002)

<a id="sym-115008"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNumPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 20 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115003)

Комментарий исходника

```
Return the number of points.
```

<a id="sym-115009"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNumPatternPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 23 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNumPatternPoints() const
```

AST · строки 23–26

```
25 Возвращает 0
```

<a id="sym-115010"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 29 · prototype

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetPositions() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115004)

Комментарий исходника

```
Return the source mesh positions (pre-skinning).
```

<a id="sym-115011"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetPatternPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 32 · function

```
TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetPatternPositions() const
```

AST · строки 32–35

```
34 Возвращает TConstArrayView<FVector2f>()
```

<a id="sym-115012"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNormals

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 38 · prototype

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetNormals() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115005)

Комментарий исходника

```
Return the source mesh normals (pre-skinning).
```

<a id="sym-115013"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetBoneData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 41 · function

```
TConstArrayView<FClothVertBoneData> UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::GetBoneData() const
```

AST · строки 41–44

```
43 Возвращает BoneData
```

<a id="sym-115014"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::SetBoneData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.h, строка 48 · prototype

```
void UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::SetBoneData()
```

[Разбор связанной реализации](symbols-0116.md#sym-115001)

<a id="sym-115015"></a>

## UE::Chaos::ClothAsset::FClothSimulationContext::Fill

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationContext.cpp, строка 16 · function

```
void UE::Chaos::ClothAsset::FClothSimulationContext::Fill(const IClothComponentAdapter & ClothComponentAdapter,float InDeltaTime,float MaxDeltaTime,bool bIsInitialization,FClothingSimulationCacheData * InCacheData)
```

AST · строки 16–186

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothSimulationContext_Fill)
20 Записывает в DeltaTime значение FMath::Min(InDeltaTime, MaxDeltaTime)
23 Записывает в LodIndex значение ClothComponentAdapter.GetOwnerComponent().GetPredictedLODLevel()
25 Если (!bIsInitialization && !ClothComponentAdapter.HasAnySimulationMeshData(LodIndex))
27   Завершает вызов без значения
31 Объявляет — const TArray<const UChaosClothAssetBase*> Assets = ClothComponentAdapter.GetAssets();
34 Объявляет — static const IConsoleVariable* const CVarMaxDeltaTimeTeleportMultiplier = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Cloth.MaxDeltaTimeTeleportMultiplier"));
35 Объявляет — constexpr float MaxDeltaTimeTeleportMultiplierDefault = 1.5f;
36 Объявляет — const float MaxDeltaTimeTeleportMultiplier = CVarMaxDeltaTimeTeleportMultiplier ? CVarMaxDeltaTimeTeleportMultiplier->GetFloat() : MaxDeltaTimeTeleportMultiplierDefault;
38 Объявляет — const EClothingTeleportMode ComponentTeleportMode = ClothComponentAdapter.GetClothTeleportMode();
40 Записывает в bTeleport значение (InDeltaTime > MaxDeltaTime * MaxDeltaTimeTeleportMultiplier) ? true : (ComponentTeleportMode >= EClothingTeleportMode::Teleport)
42 Записывает в bReset значение ComponentTeleportMode == EClothingTeleportMode::TeleportAndReset
44 Записывает в bResetRestLengthsWithMorphTarget значение ClothComponentAdapter.NeedsResetRestLengths()
45 Если (bResetRestLengthsWithMorphTarget)
47   Записывает в ResetRestLengthsMorphTargetName значение ClothComponentAdapter.GetRestLengthsMorphTargetName()
50 Записывает в VelocityScale значение (!bTeleport && !bReset && InDeltaTime > 0.f) ? FMath::Min(InDeltaTime, MaxDeltaTime) / InDeltaTime : bReset ? 1.f : 0.f
55 Записывает в ComponentTransform значение ClothComponentAdapter.GetOwnerComponent().GetComponentTransform()
58 Записывает в SolverGeometryScale значение ClothComponentAdapter.GetClothGeometryScale()
61 Объявляет — const FReferenceSkeleton* const ReferenceSkeleton = ClothComponentAdapter.GetReferenceSkeleton();
62 Объявляет — int32 NumBones = ReferenceSkeleton ? ReferenceSkeleton->GetNum() : 0;
64 Если (USkinnedMeshComponent* const LeaderComponent = ClothComponentAdapter.GetOwnerComponent().LeaderPoseComponent.Get())
66   Объявляет — const TArray<int32>& LeaderBoneMap = ClothComponentAdapter.GetOwnerComponent().GetLeaderBoneMap();
67   Если (!LeaderBoneMap.Num())
70     Вызывает BoneTransforms.Empty(NumBones)
71     Вызывает BoneTransforms.AddDefaulted(NumBones)
73   Иначе
75     Записывает в NumBones значение LeaderBoneMap.Num()
76     Вызывает BoneTransforms.Reset(NumBones)
77     Вызывает BoneTransforms.AddDefaulted(NumBones)
79     Если (!bIsInitialization)
81       Объявляет — const TArray<FTransform>& LeaderTransforms = LeaderComponent->GetComponentSpaceTransforms();
82       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
84         Объявляет — bool bFoundLeader = false;
85         Если (LeaderBoneMap.IsValidIndex(BoneIndex))
87           Объявляет — const int32 LeaderIndex = LeaderBoneMap[BoneIndex];
88           Если (LeaderIndex != INDEX_NONE && LeaderIndex < LeaderTransforms.Num())
90             Записывает в BoneTransforms[BoneIndex] значение LeaderTransforms[LeaderIndex]
91             Записывает в bFoundLeader значение true
95         Если (!bFoundLeader && ReferenceSkeleton)
97           Объявляет — const int32 ParentIndex = ReferenceSkeleton->GetParentIndex(BoneIndex);
99           Записывает в BoneTransforms[BoneIndex] значение BoneTransforms.IsValidIndex(ParentIndex) && ParentIndex < BoneIndex ? BoneTransforms[ParentIndex] * ReferenceSkeleton->GetRefBonePose()[BoneIndex] : ReferenceSkeleton->GetRefBonePose()[BoneIndex]
108 Иначе
108   Если (!bIsInitialization)
110     Записывает в BoneTransforms значение ClothComponentAdapter.GetOwnerComponent().GetComponentSpaceTransforms()
112   Иначе
114     Вызывает BoneTransforms.Reset(NumBones)
115     Вызывает BoneTransforms.AddDefaulted(NumBones)
119 Вызывает RefToLocalMatrices.Reset(NumBones)
120 Вызывает RequiredExtraBones.Reset()
122 Объявляет — bool bSetRefToLocalMatricesToIdentity = true;
123 Если (!bIsInitialization)
125   Перебор — for (const UChaosClothAssetBase* const Asset : Assets)
127     Если (Asset)
129       Цикл — for (int32 ModelIndex = 0; ModelIndex < Asset->GetNumClothSimulationModels(); ++ModelIndex)
131         Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothModel = ClothComponentAdapter.GetActiveClothSimulationModel(Asset, ModelIndex);
132         Если (ClothModel && ClothModel->IsValidLodIndex(LodIndex))
134           Вызывает RequiredExtraBones.Append(ClothModel->ClothSimulationLodModels[LodIndex].RequiredExtraBoneIndices)
137       Записывает в bSetRefToLocalMatricesToIdentity значение false
142 Если (bSetRefToLocalMatricesToIdentity)
144   Вызывает RefToLocalMatrices.AddUninitialized(NumBones)
146   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
148     Записывает в RefToLocalMatrices[BoneIndex] значение FMatrix44f::Identity
151 Иначе
153   Вызывает ClothComponentAdapter.GetOwnerComponent().GetCurrentRefToLocalMatrices(RefToLocalMatrices, LodIndex, &RequiredExtraBones)
157 Объявляет — const UWorld* const World = ClothComponentAdapter.GetOwnerComponent().GetWorld();
158 Объявляет — constexpr float EarthGravity = -981.f;
159 Записывает в WorldGravity значение FVector(0.f, 0.f, World ? World->GetGravityZ() : EarthGravity)
162 Если (World && World->Scene)
164   Объявляет — const FVector Position = ClothComponentAdapter.GetOwnerComponent().GetComponentTransform().GetTranslation();
166   Объявляет — float WindSpeed;
167   Объявляет — float WindMinGust;
168   Объявляет — float WindMaxGust;
169   Вызывает World->Scene->GetWindParameters_GameThread(Position, WindVelocity, WindSpeed, WindMinGust, WindMaxGust)
171   Обновляет WindVelocity операцией *= с WindSpeed
173 Иначе
175   Записывает в WindVelocity значение FVector::ZeroVector
178 Если (InCacheData)
180   Записывает в CacheData значение MoveTemp(*InCacheData)
182 Иначе
184   Вызывает CacheData.Reset()
```

<a id="sym-115016"></a>

## UE::Chaos::ClothAsset::FClothSimulationContext::Fill

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationContext.h, строка 62 · prototype

```
void UE::Chaos::ClothAsset::FClothSimulationContext::Fill(const IClothComponentAdapter & ClothComponentAdapter,float InDeltaTime,float MaxDeltaTime,bool bIsInitialization=false,FClothingSimulationCacheData * CacheData=nullptr)
```

[Разбор связанной реализации](symbols-0116.md#sym-115015)

Комментарий исходника

```
Fill the context from data collected from the specified component.
```

<a id="sym-115017"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 14 · function

```
UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh(const FChaosClothSimulationModel & InClothSimulationModel,const FClothSimulationContext & InClothSimulationContext,const TArray<TSharedRef<const FManagedArrayCollection>> & InManagedArrayCollections,const FString & DebugName)
```

AST · строки 14–44

```
19 Инициализирует — : ::Chaos::FClothingSimulationMesh(DebugName) , ClothSimulationModel(InClothSimulationModel) , ClothSimulationContext(InClothSimulationContext) , ManagedArrayCollections(InManagedArrayCollections)
24 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
25   Объявляет — const int32 ReferenceBoneIndex = GetReferenceBoneIndex();
26   Объявляет — const int32 UsedBoneNameIndex = ClothSimulationModel.UsedBoneIndices.Find(ReferenceBoneIndex);
27   Если (ClothSimulationModel.UsedBoneNames.IsValidIndex(UsedBoneNameIndex))
29     Записывает в ReferenceBoneName значение ClothSimulationModel.UsedBoneNames[UsedBoneNameIndex]
32 Вызывает ClothFacades.Reserve(ManagedArrayCollections.Num())
33 Вызывает AccessoryMeshes.Reserve(ManagedArrayCollections.Num())
34 Перебор — for (const TSharedRef<const FManagedArrayCollection>& Collection : ManagedArrayCollections)
36   Объявляет — const TSharedRef<FCollectionClothConstFacade>& ClothFacade = ClothFacades.Emplace_GetRef(MakeShared<FCollectionClothConstFacade>(Collection));
37   Объявляет — TMap<FName, TUniquePtr<FClothSimulationAccessoryMesh>>& LODAccessoryMeshes = AccessoryMeshes.AddDefaulted_GetRef();
38   Цикл — for (int32 AccessoryIndex = 0; AccessoryIndex < ClothFacade->GetNumSimAccessoryMeshes(); ++AccessoryIndex)
40     Объявляет — const FCollectionClothSimAccessoryMeshConstFacade AccessoryFacade = ClothFacade->GetSimAccessoryMesh(AccessoryIndex);
41     Вызывает LODAccessoryMeshes.Add(AccessoryFacade.GetSimAccessoryMeshName(), MakeUnique<FClothSimulationAccessoryMesh>(ClothFacade, *this, AccessoryIndex))
```

<a id="sym-115018"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumLODs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 46 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumLODs() const
```

Возвращает результат ClothSimulationModel.GetNumLods без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ClothSimulationModel.GetNumLods()
```

<a id="sym-115019"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 51 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetLODIndex() const
```

AST · строки 51–54

```
53 Возвращает FMath::Min(ClothSimulationContext.LodIndex, GetNumLODs() - 1)
```

<a id="sym-115020"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetOwnerLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 56 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetOwnerLODIndex(int32 LODIndex) const
```

AST · строки 56–59

```
58 Возвращает LODIndex
```

<a id="sym-115021"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::IsValidLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 61 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationMesh::IsValidLODIndex(int32 LODIndex) const
```

AST · строки 61–64

```
63 Возвращает LODIndex >= 0 && LODIndex < GetNumLODs()
```

<a id="sym-115022"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 66 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPoints(int32 LODIndex) const
```

AST · строки 66–69

```
68 Возвращает ClothSimulationModel.GetPositions(LODIndex).Num()
```

<a id="sym-115023"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPatternPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 71 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPatternPoints(int32 LODIndex) const
```

AST · строки 71–74

```
73 Возвращает ClothSimulationModel.GetPatternPositions(LODIndex).Num()
```

<a id="sym-115024"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 76 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPositions(int32 LODIndex) const
```

AST · строки 76–79

```
78 Возвращает TConstArrayView<FVector3f>(ClothSimulationModel.GetPositions(LODIndex))
```

<a id="sym-115025"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 81 · function

```
TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternPositions(int32 LODIndex) const
```

AST · строки 81–84

```
83 Возвращает TConstArrayView<FVector2f>(ClothSimulationModel.GetPatternPositions(LODIndex))
```

<a id="sym-115026"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNormals

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 86 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetNormals(int32 LODIndex) const
```

AST · строки 86–89

```
88 Возвращает TConstArrayView<FVector3f>(ClothSimulationModel.GetNormals(LODIndex))
```

<a id="sym-115027"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 91 · function

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetIndices(int32 LODIndex) const
```

AST · строки 91–94

```
93 Возвращает TConstArrayView<uint32>(ClothSimulationModel.GetIndices(LODIndex))
```

<a id="sym-115028"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 96 · function

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternIndices(int32 LODIndex) const
```

AST · строки 96–99

```
98 Возвращает TConstArrayView<uint32>(ClothSimulationModel.GetPatternIndices(LODIndex))
```

<a id="sym-115029"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternToWeldedIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 101 · function

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternToWeldedIndices(int32 LODIndex) const
```

AST · строки 101–104

```
103 Возвращает TConstArrayView<uint32>(ClothSimulationModel.GetPatternToWeldedIndices(LODIndex))
```

<a id="sym-115030"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 106 · function

```
TArray<FName> UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapNames(int32 LODIndex) const
```

AST · строки 106–114

```
108 Объявляет — TArray<FName> WeightMapNames;
109 Если (ClothSimulationModel.ClothSimulationLodModels.IsValidIndex(LODIndex))
111   Вызывает ClothSimulationModel.ClothSimulationLodModels[LODIndex].WeightMaps.GetKeys(WeightMapNames)
113 Возвращает WeightMapNames
```

<a id="sym-115031"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 116 · function

```
TMap<FString,int32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapIndices(int32 LODIndex) const
```

AST · строки 116–130

```
118 Объявляет — TMap<FString, int32> WeightMapIndices;
121 Объявляет — const TArray<FName> WeightMapNames = GetWeightMapNames(LODIndex);
122 Вызывает WeightMapIndices.Reserve(WeightMapNames.Num())
124 Цикл — for (int32 WeightMapIndex = 0; WeightMapIndex < WeightMapNames.Num(); ++WeightMapIndex)
126   Объявляет — const FName& WeightMapName = WeightMapNames[WeightMapIndex];
127   Вызывает WeightMapIndices.Emplace(WeightMapName.ToString(), WeightMapIndex)
129 Возвращает WeightMapIndices
```

<a id="sym-115032"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMaps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 132 · function

```
TArray<TConstArrayView<::Chaos::FRealSingle>> UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMaps(int32 LODIndex) const
```

AST · строки 132–150

```
134 Объявляет — TArray<TConstArrayView<::Chaos::FRealSingle>> WeightMaps;
137 Объявляет — const TArray<FName> WeightMapNames = GetWeightMapNames(LODIndex);
138 Вызывает WeightMaps.Reserve(WeightMapNames.Num())
140 Цикл — for (int32 WeightMapIndex = 0; WeightMapIndex < WeightMapNames.Num(); ++WeightMapIndex)
142   Объявляет — const FName& WeightMapName = WeightMapNames[WeightMapIndex];
144   Объявляет — const TArray<float>& WeightMap = ClothSimulationModel.ClothSimulationLodModels[LODIndex].WeightMaps.FindChecked(WeightMapName);
145   Операция — static_assert(std::is_same_v<::Chaos::FRealSingle, float>, "FRealSingle must be same as float for the Array View to match.");
147   Вызывает WeightMaps.Emplace(TConstArrayView<::Chaos::FRealSingle>(WeightMap))
149 Возвращает WeightMaps
```

<a id="sym-115033"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetVertexSets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 152 · function

```
TMap<FString,const TSet<int32> * > UE::Chaos::ClothAsset::FClothSimulationMesh::GetVertexSets(int32 LODIndex) const
```

AST · строки 152–164

```
154 Объявляет — TMap<FString, const TSet<int32>*> VertexSets;
155 Если (ClothSimulationModel.ClothSimulationLodModels.IsValidIndex(LODIndex))
157   Вызывает VertexSets.Reserve(ClothSimulationModel.ClothSimulationLodModels[LODIndex].VertexSets.Num())
158   Цикл — for (TMap<FName, TSet<int32>>::TConstIterator Iter = ClothSimulationModel.ClothSimulationLodModels[LODIndex].VertexSets.CreateConstIterator(); Iter; ++Iter)
160     Вызывает VertexSets.Emplace(Iter.Key().ToString(), &Iter.Value())
163 Возвращает VertexSets
```

<a id="sym-115034"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceSets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 166 · function

```
TMap<FString,const TSet<int32> * > UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceSets(int32 LODIndex) const
```

AST · строки 166–178

```
168 Объявляет — TMap<FString, const TSet<int32>*> FaceSets;
169 Если (ClothSimulationModel.ClothSimulationLodModels.IsValidIndex(LODIndex))
171   Вызывает FaceSets.Reserve(ClothSimulationModel.ClothSimulationLodModels[LODIndex].FaceSets.Num())
172   Цикл — for (TMap<FName, TSet<int32>>::TConstIterator Iter = ClothSimulationModel.ClothSimulationLodModels[LODIndex].FaceSets.CreateConstIterator(); Iter; ++Iter)
174     Вызывает FaceSets.Emplace(Iter.Key().ToString(), &Iter.Value())
177 Возвращает FaceSets
```

<a id="sym-115035"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceIntMaps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 180 · function

```
TMap<FString,TConstArrayView<int32>> UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceIntMaps(int32 LODIndex) const
```

AST · строки 180–192

```
182 Объявляет — TMap<FString, TConstArrayView<int32>> FaceIntMaps;
183 Если (ClothSimulationModel.ClothSimulationLodModels.IsValidIndex(LODIndex))
185   Вызывает FaceIntMaps.Reserve(ClothSimulationModel.ClothSimulationLodModels[LODIndex].FaceIntMaps.Num())
186   Цикл — for (TMap<FName, TArray<int32>>::TConstIterator Iter = ClothSimulationModel.ClothSimulationLodModels[LODIndex].FaceIntMaps.CreateConstIterator(); Iter; ++Iter)
188     Вызывает FaceIntMaps.Emplace(Iter.Key().ToString(), TConstArrayView<int32>(Iter.Value()))
191 Возвращает FaceIntMaps
```

<a id="sym-115036"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetTethers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 194 · function

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> UE::Chaos::ClothAsset::FClothSimulationMesh::GetTethers(int32 LODIndex,bool) const
```

Возвращает результат ClothSimulationModel.GetTethers с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает ClothSimulationModel.GetTethers(LODIndex)
```

<a id="sym-115037"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 199 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneIndex() const
```

AST · строки 199–202

```
201 Возвращает ClothSimulationModel.ReferenceBoneIndex
```

<a id="sym-115038"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneTransform

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 204 · function

```
FTransform UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneTransform() const
```

AST · строки 204–214

```
207 Объявляет — const TArray<FTransform>& BoneTransforms = ClothSimulationContext.BoneTransforms;
209 Если (BoneTransforms.IsValidIndex(ClothSimulationModel.ReferenceBoneIndex))
211   Возвращает BoneTransforms[ClothSimulationModel.ReferenceBoneIndex] * GetComponentToWorldTransform()
213 Возвращает GetComponentToWorldTransform()
```

<a id="sym-115039"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneTransforms

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 216 · function

```
const TArray<FTransform> & UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneTransforms() const
```

Границы Ctags · строки 216–220

```
219 Возвращает ClothSimulationContext.BoneTransforms
```

<a id="sym-115040"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetComponentToWorldTransform

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 222 · function

```
const FTransform & UE::Chaos::ClothAsset::FClothSimulationMesh::GetComponentToWorldTransform() const
```

Границы Ctags · строки 222–225

```
224 Возвращает ClothSimulationContext.ComponentTransform
```

<a id="sym-115041"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetRefToLocalMatrices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 227 · function

```
const TArray<FMatrix44f> & UE::Chaos::ClothAsset::FClothSimulationMesh::GetRefToLocalMatrices() const
```

Границы Ctags · строки 227–230

```
229 Возвращает ClothSimulationContext.RefToLocalMatrices
```

<a id="sym-115042"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneMap

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 232 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneMap() const
```

AST · строки 232–235

```
234 Возвращает ClothSimulationModel.UsedBoneIndices
```

<a id="sym-115043"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 237 · function

```
TConstArrayView<FClothVertBoneData> UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneData(int32 LODIndex) const
```

Возвращает результат ClothSimulationModel.GetBoneData с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ClothSimulationModel.GetBoneData(LODIndex)
```

<a id="sym-115044"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionUpSkinData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 242 · function

```
TConstArrayView<FMeshToMeshVertData> UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionUpSkinData(int32 LODIndex) const
```

AST · строки 242–245

```
244 Возвращает ClothSimulationModel.ClothSimulationLodModels[LODIndex].LODTransitionUpData
```

<a id="sym-115045"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionDownSkinData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 247 · function

```
TConstArrayView<FMeshToMeshVertData> UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionDownSkinData(int32 LODIndex) const
```

AST · строки 247–250

```
249 Возвращает ClothSimulationModel.ClothSimulationLodModels[LODIndex].LODTransitionDownData
```

<a id="sym-115046"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetManagedArrayCollection

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 252 · function

```
TSharedPtr<const FManagedArrayCollection> UE::Chaos::ClothAsset::FClothSimulationMesh::GetManagedArrayCollection(int32 LODIndex) const
```

AST · строки 252–255

```
254 Возвращает ManagedArrayCollections.IsValidIndex(LODIndex) ? ManagedArrayCollections[LODIndex] : TSharedPtr<const FManagedArrayCollection>()
```

<a id="sym-115047"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::FindMorphTargetByName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 257 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::FindMorphTargetByName(int32 LODIndex,const FString & Name) const
```

AST · строки 257–260

```
259 Возвращает ClothFacades.IsValidIndex(LODIndex) ? ClothFacades[LODIndex]->FindSimMorphTargetIndexByName(Name) : INDEX_NONE
```

<a id="sym-115048"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllMorphTargetNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 262 · function

```
TConstArrayView<FString> UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllMorphTargetNames(int32 LODIndex) const
```

AST · строки 262–269

```
264 Если (ClothFacades.IsValidIndex(LODIndex))
266   Возвращает ClothFacades[LODIndex]->GetSimMorphTargetName()
268 Возвращает TConstArrayView<FString>()
```

<a id="sym-115049"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetPositionDeltas

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 271 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetPositionDeltas(int32 LODIndex,int32 MorphTargetIndex) const
```

AST · строки 271–279

```
273 Если (ClothFacades.IsValidIndex(LODIndex) && (MorphTargetIndex >= 0 && MorphTargetIndex < ClothFacades[LODIndex]->GetNumSimMorphTargets()))
275   Объявляет — FCollectionClothSimMorphTargetConstFacade MorphTargetFacade = ClothFacades[LODIndex]->GetSimMorphTarget(MorphTargetIndex);
276   Возвращает MorphTargetFacade.GetSimMorphTargetPositionDelta()
278 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-115050"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetTangentZDeltas

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 281 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetTangentZDeltas(int32 LODIndex,int32 MorphTargetIndex) const
```

AST · строки 281–289

```
283 Если (ClothFacades.IsValidIndex(LODIndex) && (MorphTargetIndex >= 0 && MorphTargetIndex < ClothFacades[LODIndex]->GetNumSimMorphTargets()))
285   Объявляет — FCollectionClothSimMorphTargetConstFacade MorphTargetFacade = ClothFacades[LODIndex]->GetSimMorphTarget(MorphTargetIndex);
286   Возвращает MorphTargetFacade.GetSimMorphTargetTangentZDelta()
288 Возвращает TConstArrayView<FVector3f>()
```

<a id="sym-115051"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 291 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetIndices(int32 LODIndex,int32 MorphTargetIndex) const
```

AST · строки 291–299

```
293 Если (ClothFacades.IsValidIndex(LODIndex) && (MorphTargetIndex >= 0 && MorphTargetIndex < ClothFacades[LODIndex]->GetNumSimMorphTargets()))
295   Объявляет — FCollectionClothSimMorphTargetConstFacade MorphTargetFacade = ClothFacades[LODIndex]->GetSimMorphTarget(MorphTargetIndex);
296   Возвращает MorphTargetFacade.GetSimMorphTargetSimVertex3DIndex()
298 Возвращает TConstArrayView<int32>()
```

<a id="sym-115052"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllAccessoryMeshNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 301 · function

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllAccessoryMeshNames(int32 LODIndex) const
```

AST · строки 301–308

```
303 Если (ClothFacades.IsValidIndex(LODIndex))
305   Возвращает ClothFacades[LODIndex]->GetSimAccessoryMeshName()
307 Возвращает TConstArrayView<FName>()
```

<a id="sym-115053"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.cpp, строка 310 · function

```
const::Chaos::FClothingSimulationAccessoryMesh * UE::Chaos::ClothAsset::FClothSimulationMesh::GetAccessoryMesh(int32 LODIndex,const FName & AccessoryMeshName) const
```

AST · строки 310–320

```
312 Если (AccessoryMeshes.IsValidIndex(LODIndex))
314   Если (const TUniquePtr<FClothSimulationAccessoryMesh>* FoundMesh = AccessoryMeshes[LODIndex].Find(AccessoryMeshName))
316     Возвращает FoundMesh->Get()
319 Возвращает nullptr
```

<a id="sym-115054"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 18 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh(const FChaosClothSimulationModel & InClothSimulationModel,const FClothSimulationContext & InClothSimulationContext,const TArray<TSharedRef<const FManagedArrayCollection>> & InManagedArrayCollections,const FString & DebugName)
```

[Разбор связанной реализации](symbols-0116.md#sym-115017)

<a id="sym-115055"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::~FClothSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 24 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationMesh::~FClothSimulationMesh()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115056"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 26 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh(const FClothSimulationMesh &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-115057"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 27 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationMesh::FClothSimulationMesh(FClothSimulationMesh &&)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-115058"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 28 · prototype

```
FClothSimulationMesh & UE::Chaos::ClothAsset::FClothSimulationMesh::operator =(const FClothSimulationMesh &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-115059"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 29 · prototype

```
FClothSimulationMesh & UE::Chaos::ClothAsset::FClothSimulationMesh::operator =(FClothSimulationMesh &&)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-115060"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumLODs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 32 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumLODs() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115018)

Комментарий исходника

```
~ Begin FClothingSimulationMesh Interface
```

<a id="sym-115061"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 33 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetLODIndex() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115019)

<a id="sym-115062"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetOwnerLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 34 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetOwnerLODIndex(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115020)

<a id="sym-115063"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::IsValidLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 35 · prototype

```
bool UE::Chaos::ClothAsset::FClothSimulationMesh::IsValidLODIndex(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115021)

<a id="sym-115064"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 36 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPoints(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115022)

<a id="sym-115065"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPatternPoints

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 37 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetNumPatternPoints(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115023)

<a id="sym-115066"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 38 · prototype

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPositions(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115024)

<a id="sym-115067"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 39 · prototype

```
TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternPositions(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115025)

<a id="sym-115068"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetNormals

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 40 · prototype

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetNormals(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115026)

<a id="sym-115069"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 41 · prototype

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115027)

<a id="sym-115070"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 42 · prototype

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115028)

<a id="sym-115071"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternToWeldedIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 43 · prototype

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetPatternToWeldedIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115029)

<a id="sym-115072"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 44 · prototype

```
TArray<FName> UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapNames(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115030)

<a id="sym-115073"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 45 · prototype

```
TMap<FString,int32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMapIndices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115031)

<a id="sym-115074"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMaps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 46 · prototype

```
TArray<TConstArrayView<::Chaos::FRealSingle>> UE::Chaos::ClothAsset::FClothSimulationMesh::GetWeightMaps(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115032)

<a id="sym-115075"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetVertexSets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 47 · prototype

```
TMap<FString,const TSet<int32> * > UE::Chaos::ClothAsset::FClothSimulationMesh::GetVertexSets(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115033)

<a id="sym-115076"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceSets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 48 · prototype

```
TMap<FString,const TSet<int32> * > UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceSets(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115034)

<a id="sym-115077"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceIntMaps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 49 · prototype

```
TMap<FString,TConstArrayView<int32>> UE::Chaos::ClothAsset::FClothSimulationMesh::GetFaceIntMaps(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115035)

<a id="sym-115078"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetTethers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 51 · prototype

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> UE::Chaos::ClothAsset::FClothSimulationMesh::GetTethers(int32 LODIndex,bool) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115036)

Комментарий исходника

```
Note: there is only one set of tethers stored on ClothSimulationMesh assets
```

<a id="sym-115079"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 52 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneIndex() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115037)

<a id="sym-115080"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneTransform

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 53 · prototype

```
FTransform UE::Chaos::ClothAsset::FClothSimulationMesh::GetReferenceBoneTransform() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115038)

<a id="sym-115081"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneTransforms

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 54 · prototype

```
const TArray<FTransform> & UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115039)

<a id="sym-115082"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetComponentToWorldTransform

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 55 · prototype

```
const FTransform & UE::Chaos::ClothAsset::FClothSimulationMesh::GetComponentToWorldTransform() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115040)

<a id="sym-115083"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetRefToLocalMatrices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 56 · prototype

```
const TArray<FMatrix44f> & UE::Chaos::ClothAsset::FClothSimulationMesh::GetRefToLocalMatrices() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115041)

<a id="sym-115084"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneMap

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 57 · prototype

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneMap() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115042)

<a id="sym-115085"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 58 · prototype

```
TConstArrayView<FClothVertBoneData> UE::Chaos::ClothAsset::FClothSimulationMesh::GetBoneData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115043)

<a id="sym-115086"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionUpSkinData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 59 · prototype

```
TConstArrayView<FMeshToMeshVertData> UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionUpSkinData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115044)

<a id="sym-115087"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionDownSkinData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 60 · prototype

```
TConstArrayView<FMeshToMeshVertData> UE::Chaos::ClothAsset::FClothSimulationMesh::GetTransitionDownSkinData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115045)

<a id="sym-115088"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetManagedArrayCollection

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 61 · prototype

```
TSharedPtr<const FManagedArrayCollection> UE::Chaos::ClothAsset::FClothSimulationMesh::GetManagedArrayCollection(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115046)

<a id="sym-115089"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::FindMorphTargetByName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 62 · prototype

```
int32 UE::Chaos::ClothAsset::FClothSimulationMesh::FindMorphTargetByName(int32 LODIndex,const FString & Name) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115047)

<a id="sym-115090"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllMorphTargetNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 63 · prototype

```
TConstArrayView<FString> UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllMorphTargetNames(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115048)

<a id="sym-115091"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetPositionDeltas

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 64 · prototype

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetPositionDeltas(int32 LODIndex,int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115049)

<a id="sym-115092"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetTangentZDeltas

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 65 · prototype

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetTangentZDeltas(int32 LODIndex,int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115050)

<a id="sym-115093"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 66 · prototype

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FClothSimulationMesh::GetMorphTargetIndices(int32 LODIndex,int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115051)

<a id="sym-115094"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllAccessoryMeshNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 67 · prototype

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FClothSimulationMesh::GetAllAccessoryMeshNames(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115052)

<a id="sym-115095"></a>

## UE::Chaos::ClothAsset::FClothSimulationMesh::GetAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationMesh.h, строка 68 · prototype

```
const::Chaos::FClothingSimulationAccessoryMesh * UE::Chaos::ClothAsset::FClothSimulationMesh::GetAccessoryMesh(int32 LODIndex,const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115053)

<a id="sym-115096"></a>

## UE::Chaos::ClothAsset::Private::FMemoryCounterArchive::FMemoryCounterArchive

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 23 · function

```
UE::Chaos::ClothAsset::Private::FMemoryCounterArchive::FMemoryCounterArchive()
```

AST · строки 23–29

```
24 Инициализирует — : Size(0)
26 Вызывает SetIsSaving(true)
27 Вызывает SetIsPersistent(true)
28 Записывает в ArIsCountingMemory значение true
```

<a id="sym-115097"></a>

## UE::Chaos::ClothAsset::Private::FMemoryCounterArchive::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 31 · function

```
void UE::Chaos::ClothAsset::Private::FMemoryCounterArchive::Serialize(void *,int64 Length)
```

AST · строки 31–31

```
31 Обновляет Size операцией += с Length
```

<a id="sym-115098"></a>

## UE::Chaos::ClothAsset::Private::FMemoryCounterArchive::TotalSize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 32 · function

```
int64 UE::Chaos::ClothAsset::Private::FMemoryCounterArchive::TotalSize()
```

AST · строки 32–32

```
32 Возвращает Size
```

<a id="sym-115099"></a>

## UE::Chaos::ClothAsset::Private::CalculateReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 39 · function

```
int32 UE::Chaos::ClothAsset::Private::CalculateReferenceBoneIndex(const TArray<FChaosClothSimulationLodModel> ClothSimulationLodModels,const FReferenceSkeleton & ReferenceSkeleton,const TArray<int32> & UsedBoneIndices)
```

AST · строки 39–66

```
42 Объявляет — TArray<int32> WeightedBones;
44 Перебор — for (const FChaosClothSimulationLodModel& ClothSimulationLodModel : ClothSimulationLodModels)
46   Перебор — for (const FClothVertBoneData& VertBoneData : ClothSimulationLodModel.BoneData)
48     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < VertBoneData.NumInfluences; ++InfluenceIndex)
50       Если (VertBoneData.BoneWeights[InfluenceIndex] > SMALL_NUMBER)
52         Объявляет — const int32 UnmappedBoneIndex = VertBoneData.BoneIndices[InfluenceIndex];
53         Вызывает check(UsedBoneIndices.IsValidIndex(UnmappedBoneIndex))
54         Вызывает WeightedBones.AddUnique(UsedBoneIndices[UnmappedBoneIndex])
56       Иначе
59         Выходит из ближайшего цикла или switch — break;
65 Возвращает FClothEngineTools::CalculateReferenceBoneIndex(WeightedBones, ReferenceSkeleton)
```

<a id="sym-115100"></a>

## UE::Chaos::ClothAsset::Private::CalculateTransitionDataHash

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 68 · function

```
FMD5Hash UE::Chaos::ClothAsset::Private::CalculateTransitionDataHash(const FChaosClothSimulationLodModel & CurrModel)
```

AST · строки 68–86

```
70 Объявляет — FMD5 MD5;
71 Объявляет — const TArray<FVector3f>& Positions = CurrModel.Positions;
72 Объявляет — const int32 NumPositions = Positions.Num();
73 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&NumPositions), sizeof(NumPositions))
74 Вызывает MD5.Update(reinterpret_cast<const uint8*>(Positions.GetData()), NumPositions * sizeof(FVector3f))
77 Объявляет — const TArray<uint32>& Indices = CurrModel.Indices;
78 Объявляет — const int32 NumIndices = Indices.Num();
79 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&NumIndices), sizeof(NumIndices))
80 Вызывает MD5.Update(reinterpret_cast<const uint8*>(Indices.GetData()), NumIndices * sizeof(uint32))
82 Объявляет — FMD5Hash MD5Hash;
83 Вызывает MD5Hash.Set(MD5)
85 Возвращает MD5Hash
```

<a id="sym-115101"></a>

## FChaosClothSimulationLodModel::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 89 · function

```
bool FChaosClothSimulationLodModel::Serialize(FArchive & Ar)
```

AST · строки 89–177

```
91 Объявляет — using namespace UE::Chaos::ClothAsset;
94 Если (Ar.IsLoading() || Ar.IsSaving() || Ar.IsCountingMemory())
96   Объявляет — UScriptStruct* const Struct = FChaosClothSimulationLodModel::StaticStruct();
97   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
100 Объявляет — bool bCooked = Ar.IsCooking();
101 Операция — Ar << bCooked
103 Ветка препроцессора — #if WITH_EDITORONLY_DATA
104   Если (bCooked && Ar.IsSaving())
106     Объявляет — const FString AssetPath = FClothEngineTools::GetCookedAssetPath(Ar);
108     Объявляет — TArray<FName> WeightMapsToRemove;
109     Перебор — for (TPair<FName, TArray<float>>& WeightMap : WeightMaps)
111       Если (WeightMap.Key.ToString().StartsWith(TEXT("_")))
113         Вызывает WeightMapsToRemove.Add(WeightMap.Key)
116     Перебор — for (const FName Key : WeightMapsToRemove)
118       Объявляет — TArray<float>& Value = WeightMaps.FindChecked(Key);
119       Вызывает Value.Shrink()
120       Объявляет — const uint64 Size = (uint64)Value.GetAllocatedSize();
121       Вызывает WeightMaps.Remove(Key)
122       Вызывает UE_LOGF(LogChaosClothAsset, Display, "TrimOnCook %ls WeightMap[%ls] [%llu -> 0, saved %llu bytes]", *AssetPath, *Key.ToString(), Size, Size)
126     Объявляет — TArray<FName> VertexSetsToRemove;
127     Перебор — for (TPair<FName, TSet<int32>>& VertexSet : VertexSets)
129       Если (VertexSet.Key.ToString().StartsWith(TEXT("_")))
131         Вызывает VertexSetsToRemove.Add(VertexSet.Key)
134     Перебор — for (const FName Key : VertexSetsToRemove)
136       Объявляет — TSet<int32>& Value = VertexSets.FindChecked(Key);
137       Вызывает Value.Shrink()
138       Объявляет — const uint64 Size = (uint64)Value.GetAllocatedSize();
139       Вызывает VertexSets.Remove(Key)
140       Вызывает UE_LOGF(LogChaosClothAsset, Display, "TrimOnCook %ls VertexSet[%ls] [%llu -> 0, saved %llu bytes]", *AssetPath, *Key.ToString(), Size, Size)
144     Объявляет — TArray<FName> FaceSetsToRemove;
145     Перебор — for (TPair<FName, TSet<int32>>& FaceSet : FaceSets)
147       Если (FaceSet.Key.ToString().StartsWith(TEXT("_")))
149         Вызывает FaceSetsToRemove.Add(FaceSet.Key)
152     Перебор — for (const FName Key : FaceSetsToRemove)
154       Объявляет — TSet<int32>& Value = FaceSets.FindChecked(Key);
155       Вызывает Value.Shrink()
156       Объявляет — const uint64 Size = (uint64)Value.GetAllocatedSize();
157       Вызывает FaceSets.Remove(Key)
158       Вызывает UE_LOGF(LogChaosClothAsset, Display, "TrimOnCook %ls FaceSet[%ls] [%llu -> 0, saved %llu bytes]", *AssetPath, *Key.ToString(), Size, Size)
165 Операция — Ar << WeightMaps
167 Операция — Ar << LODTransitionUpData
168 Операция — Ar << LODTransitionDownData
170 Операция — Ar << VertexSets
171 Операция — Ar << FaceIntMaps
172 Операция — Ar << FaceSets
176 Возвращает true
```

<a id="sym-115102"></a>

## FChaosClothSimulationLodModel::GetResourceSizeEx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 179 · function

```
void FChaosClothSimulationLodModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 179–184

```
181 Объявляет — UE::Chaos::ClothAsset::Private::FMemoryCounterArchive Ar;
182 Вызывает Serialize(Ar)
183 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Ar.TotalSize())
```

<a id="sym-115103"></a>

## FChaosClothSimulationLodModel::CalcMaxBoneInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 186 · function

```
int32 FChaosClothSimulationLodModel::CalcMaxBoneInfluences() const
```

AST · строки 186–194

```
188 Объявляет — int32 MaxBoneInfluences = 0;
189 Перебор — for (const FClothVertBoneData& ClothVertBoneData : BoneData)
191   Записывает в MaxBoneInfluences значение FMath::Max(MaxBoneInfluences, ClothVertBoneData.NumInfluences)
193 Возвращает MaxBoneInfluences
```

<a id="sym-115104"></a>

## FChaosClothSimulationModel::FChaosClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 196 · function

```
FChaosClothSimulationModel::FChaosClothSimulationModel(const TArray<TSharedRef<const FManagedArrayCollection>> & ClothCollections,const FReferenceSkeleton & ReferenceSkeleton,TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache)
```

AST · строки 196–372

```
200 Объявляет — using namespace UE::Chaos::ClothAsset;
203 Объявляет — const int32 NumLods = ClothCollections.Num();
204 Вызывает ClothSimulationLodModels.SetNum(NumLods)
206 Записывает в ReferenceBoneIndex значение INDEX_NONE
207 Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
209   Объявляет — const FCollectionClothConstFacade Cloth(ClothCollections[LodIndex]);
211   Если (LodIndex == 0)
214     Объявляет — const FName ReferenceBoneName = Cloth.GetReferenceBoneName();
216     Записывает в ReferenceBoneIndex значение ReferenceSkeleton.FindRawBoneIndex(ReferenceBoneName)
220   Объявляет — const TArray<FName> WeightMapNames = Cloth.GetWeightMapNames();
222   Объявляет — FChaosClothSimulationLodModel& LodModel = ClothSimulationLodModels[LodIndex];
224   Объявляет — TArray<TArray<int32>> WeldedToPatternIndices;
225   Вызывает Cloth.BuildSimulationMesh(LodModel.Positions, LodModel.Normals, LodModel.Indices, LodModel.PatternPositions, LodModel.PatternIndices, LodModel.PatternToWeldedIndices, &WeldedToPatternIndices)
227   Объявляет — const ::Chaos::Softs::FCollectionPropertyConstFacade Properties(ClothCollections[LodIndex]);
228   Объявляет — const bool bCopyAllUserAttributes = Cloth.GetCopyAllUserAttributesToSimModel();
231   Вызывает LodModel.WeightMaps.Reserve(WeightMapNames.Num())
232   Перебор — for (const FName& WeightMapName : WeightMapNames)
235     Записывает в LodModel.WeightMaps.Add(WeightMapName) значение Cloth.GetWeightMap(WeightMapName)
238   Объявляет — auto IsNameUsedInProperties = [&Properties](const FName& WeightMapName)->bool { for (int32 PropertyIndex = 0; PropertyIndex < Properties.Num(); ++PropertyIndex) { if (Properties.GetStringValue(PropertyIndex) == WeightMapName) { return true; } } return false; };
250   Объявляет — auto IsNameReserved = [&Properties](const FName& WeightMapName)->bool { return WeightMapName.ToString().StartsWith(TEXT("_")); };
256   Объявляет — FCollectionClothSelectionConstFacade Selection(ClothCollections[LodIndex]);
257   Объявляет — const TArray<FName> SelectionNames = Selection.GetNames();
258   Вызывает LodModel.VertexSets.Reserve(SelectionNames.Num())
259   Вызывает LodModel.FaceSets.Reserve(SelectionNames.Num())
260   Перебор — for (const FName& SelectionName : SelectionNames)
262     Если (bCopyAllUserAttributes || IsNameUsedInProperties(SelectionName) || IsNameReserved(SelectionName))
264       Объявляет — const FName SelectionGroup = Selection.GetSelectionGroup(SelectionName);
265       Если (SelectionGroup == ClothCollectionGroup::SimVertices3D)
267         Записывает в LodModel.VertexSets.Add(SelectionName) значение Selection.GetSelectionSet(SelectionName)
269       Иначе
269         Если (SelectionGroup == ClothCollectionGroup::SimFaces)
271           Записывает в LodModel.FaceSets.Add(SelectionName) значение Selection.GetSelectionSet(SelectionName)
277   Объявляет — const TArray<FName> FaceIntMapNames = Cloth.GetUserDefinedAttributeNames<int32>(ClothCollectionGroup::SimFaces);
278   Вызывает LodModel.FaceIntMaps.Reserve(FaceIntMapNames.Num())
279   Перебор — for (const FName& FaceIntMapName : FaceIntMapNames)
281     Если (bCopyAllUserAttributes || IsNameUsedInProperties(FaceIntMapName) || IsNameReserved(FaceIntMapName))
283       Записывает в LodModel.FaceIntMaps.Add(FaceIntMapName) значение Cloth.GetUserDefinedAttribute<int32>(FaceIntMapName, ClothCollectionGroup::SimFaces)
288   Объявляет — const int32 NumSimVertices3D = Cloth.GetNumSimVertices3D();
289   Объявляет — TConstArrayView<TArray<int32>> SimBoneIndices = Cloth.GetSimBoneIndices();
290   Объявляет — TConstArrayView<TArray<float>> SimBoneWeights = Cloth.GetSimBoneWeights();
291   Объявляет — TConstArrayView<TArray<int32>> TetherKinematicIndex = Cloth.GetTetherKinematicIndex();
292   Объявляет — TConstArrayView<TArray<float>> TetherReferenceLength = Cloth.GetTetherReferenceLength();
293   Объявляет — TArray<TArray<TPair<float, int32>>> MergedTetherData;
294   Вызывает LodModel.BoneData.SetNum(NumSimVertices3D)
295   Вызывает MergedTetherData.SetNum(NumSimVertices3D)
296   Объявляет — TSet<FBoneIndexType> RequiredExtraSimBones;
297   Вызывает RequiredExtraSimBones.Reserve(ReferenceSkeleton.GetRawBoneNum())
298   Если (ReferenceBoneIndex != INDEX_NONE)
300     Вызывает RequiredExtraSimBones.Add(ReferenceBoneIndex)
303   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumSimVertices3D; ++VertexIndex)
305     Вызывает check(SimBoneIndices[VertexIndex].Num() == SimBoneWeights[VertexIndex].Num())
306     Вызывает check(SimBoneIndices[VertexIndex].Num() <= FClothVertBoneData::MaxTotalInfluences)
307     Записывает в LodModel.BoneData[VertexIndex].NumInfluences значение SimBoneIndices[VertexIndex].Num()
308     Цикл — for (int32 BoneIndex = 0; BoneIndex < LodModel.BoneData[VertexIndex].NumInfluences; ++BoneIndex)
310       Записывает в LodModel.BoneData[VertexIndex].BoneIndices[BoneIndex] значение SimBoneIndices[VertexIndex][BoneIndex]
311       Записывает в LodModel.BoneData[VertexIndex].BoneWeights[BoneIndex] значение SimBoneWeights[VertexIndex][BoneIndex]
312       Вызывает RequiredExtraSimBones.Add(LodModel.BoneData[VertexIndex].BoneIndices[BoneIndex])
315     Вызывает check(TetherKinematicIndex[VertexIndex].Num() == TetherReferenceLength[VertexIndex].Num())
316     Вызывает MergedTetherData[VertexIndex].Reserve(TetherKinematicIndex[VertexIndex].Num())
317     Цикл — for (int32 TetherIdx = 0; TetherIdx < TetherKinematicIndex[VertexIndex].Num(); ++TetherIdx)
319       Вызывает MergedTetherData[VertexIndex].Emplace(TetherReferenceLength[VertexIndex][TetherIdx], TetherKinematicIndex[VertexIndex][TetherIdx])
324   Цикл — for (int32 AccessoryMeshIndex = 0; AccessoryMeshIndex < Cloth.GetNumSimAccessoryMeshes(); ++AccessoryMeshIndex)
326     Объявляет — FCollectionClothSimAccessoryMeshConstFacade AccessoryMesh = Cloth.GetSimAccessoryMesh(AccessoryMeshIndex);
328     Объявляет — TConstArrayView<TArray<int32>> AccessoryBoneIndices = AccessoryMesh.GetSimAccessoryMeshBoneIndices();
329     Перебор — for (const TArray<int32>& BoneIndices : AccessoryBoneIndices)
331       Перебор — for (const int32 BoneIndex : BoneIndices)
333         Если (BoneIndex != INDEX_NONE)
335           Вызывает RequiredExtraSimBones.Add(BoneIndex)
342   Вызывает LodModel.TetherData.GenerateTethers(MoveTemp(MergedTetherData))
345   Объявляет — TSet<FBoneIndexType> UsedRenderBones;
346   Объявляет — TConstArrayView<TArray<int32>> RenderBoneIndices = Cloth.GetRenderBoneIndices();
347   Перебор — for (const TArray<int32>& Indices : RenderBoneIndices)
349     Перебор — for (const int32 Index : Indices)
351       Вызывает UsedRenderBones.Add((FBoneIndexType)Index)
355   Записывает в LodModel.RequiredExtraBoneIndices значение RequiredExtraSimBones.Difference(UsedRenderBones).Array()
359 Цикл — for (int32 Index = 0; Index < ReferenceSkeleton.GetRawBoneNum(); ++Index)
361   Вызывает UsedBoneNames.Add(ReferenceSkeleton.GetRawRefBoneInfo()[Index].Name)
362   Вызывает UsedBoneIndices.Add(Index)
366 Если (ReferenceBoneIndex == INDEX_NONE)
368   Записывает в ReferenceBoneIndex значение Private::CalculateReferenceBoneIndex(ClothSimulationLodModels, ReferenceSkeleton, UsedBoneIndices)
371 Вызывает CalculateLODTransitionUpDownData(InOutTransitionCache)
```

<a id="sym-115105"></a>

## FChaosClothSimulationModel::FChaosClothSimulationModel::__anon2a38109c0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 239 · function

```
bool FChaosClothSimulationModel::FChaosClothSimulationModel::__anon2a38109c0102(const FName& WeightMapName)
```

Лямбда AST · строки 239–248

```
238 Захват лямбды — [&Properties]
240 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < Properties.Num(); ++PropertyIndex)
242   Если (Properties.GetStringValue(PropertyIndex) == WeightMapName)
244     Возвращает true
247 Возвращает false
```

<a id="sym-115106"></a>

## FChaosClothSimulationModel::FChaosClothSimulationModel::__anon2a38109c0202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 251 · function

```
bool FChaosClothSimulationModel::FChaosClothSimulationModel::__anon2a38109c0202(const FName& WeightMapName)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [&Properties]
252 Возвращает WeightMapName.ToString().StartsWith(TEXT("_"))
```

<a id="sym-115107"></a>

## FChaosClothSimulationModel::GetTethers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 374 · function

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> FChaosClothSimulationModel::GetTethers(int32 LODIndex) const
```

AST · строки 374–389

```
376 Объявляет — TArray<TConstArrayView<TTuple<int32, int32, float>>> Tethers;
377 Если (IsValidLodIndex(LODIndex))
379   Объявляет — const FClothTetherData& ClothTetherData = ClothSimulationLodModels[LODIndex].TetherData;
381   Объявляет — const int32 NumTetherBatches = ClothTetherData.Tethers.Num();
382   Вызывает Tethers.Reserve(NumTetherBatches)
383   Цикл — for (int32 Index = 0; Index < NumTetherBatches; ++Index)
385     Вызывает Tethers.Emplace(TConstArrayView<TTuple<int32, int32, float>>(ClothTetherData.Tethers[Index]))
388 Возвращает Tethers
```

<a id="sym-115108"></a>

## FChaosClothSimulationModel::CalculateLODTransitionUpDownData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 391 · function

```
void FChaosClothSimulationModel::CalculateLODTransitionUpDownData(TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache)
```

AST · строки 391–464

```
394 Объявляет — const FPointWeightMap* const MaxDistances = nullptr;
395 Объявляет — constexpr bool bUseSmoothTransitions = false;
396 Объявляет — constexpr bool bUseMultipleInfluences = false;
397 Объявляет — constexpr float SkinningKernelRadius = 0.f;
400 Объявляет — TArray<bool> TransitionCacheHashValid;
401 Вызывает TransitionCacheHashValid.SetNumZeroed(ClothSimulationLodModels.Num())
402 Если (InOutTransitionCache)
404   Вызывает InOutTransitionCache->SetNum(ClothSimulationLodModels.Num())
406   Цикл — for (int32 LODIndex = 0; LODIndex < ClothSimulationLodModels.Num(); ++LODIndex)
408     Объявляет — const FMD5Hash CurrCacheHash = UE::Chaos::ClothAsset::Private::CalculateTransitionDataHash(ClothSimulationLodModels[LODIndex]);
409     Записывает в TransitionCacheHashValid[LODIndex] значение (CurrCacheHash == (*InOutTransitionCache)[LODIndex].ModelHash)
410     Записывает в (*InOutTransitionCache)[LODIndex].ModelHash значение CurrCacheHash
414 Цикл — for (int32 LODIndex = 0; LODIndex < ClothSimulationLodModels.Num(); ++LODIndex)
416   Объявляет — const int32 PrevLODIndex = LODIndex - 1;
417   Объявляет — const int32 NextLODIndex = LODIndex + 1;
419   Объявляет — FChaosClothSimulationLodModel& CurrModel = ClothSimulationLodModels[LODIndex];
420   Объявляет — const ClothingMeshUtils::ClothMeshDesc CurrentMeshDesc(CurrModel.Positions, CurrModel.Indices);
422   Если (ClothSimulationLodModels.IsValidIndex(PrevLODIndex))
424     Если (TransitionCacheHashValid[LODIndex] && TransitionCacheHashValid[PrevLODIndex])
426       Записывает в CurrModel.LODTransitionUpData значение (*InOutTransitionCache)[LODIndex].LODTransitionUpData
428     Иначе
430       Объявляет — const FChaosClothSimulationLodModel& PrevModel = ClothSimulationLodModels[PrevLODIndex];
431       Объявляет — const ClothingMeshUtils::ClothMeshDesc PrevMeshDesc(PrevModel.Positions, PrevModel.Indices);
433       Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData(CurrModel.LODTransitionUpData, CurrentMeshDesc, PrevMeshDesc, MaxDistances, bUseSmoothTransitions, bUseMultipleInfluences, SkinningKernelRadius)
436       Если (InOutTransitionCache)
438         Записывает в (*InOutTransitionCache)[LODIndex].LODTransitionUpData значение CurrModel.LODTransitionUpData
443   Если (ClothSimulationLodModels.IsValidIndex(NextLODIndex))
445     Если (TransitionCacheHashValid[LODIndex] && TransitionCacheHashValid[NextLODIndex])
447       Записывает в CurrModel.LODTransitionDownData значение (*InOutTransitionCache)[LODIndex].LODTransitionDownData
449     Иначе
451       Объявляет — const FChaosClothSimulationLodModel& NextModel = ClothSimulationLodModels[NextLODIndex];
452       Объявляет — const ClothingMeshUtils::ClothMeshDesc NextMeshDesc(NextModel.Positions, NextModel.Indices);
454       Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData(CurrModel.LODTransitionDownData, CurrentMeshDesc, NextMeshDesc, MaxDistances, bUseSmoothTransitions, bUseMultipleInfluences, SkinningKernelRadius)
457       Если (InOutTransitionCache)
459         Записывает в (*InOutTransitionCache)[LODIndex].LODTransitionDownData значение CurrModel.LODTransitionDownData
```

<a id="sym-115109"></a>

## FChaosClothSimulationModel::GetResourceSizeEx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 466 · function

```
void FChaosClothSimulationModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 466–474

```
468 Объявляет — UE::Chaos::ClothAsset::Private::FMemoryCounterArchive Ar;
470 Объявляет — UScriptStruct* const Struct = FChaosClothSimulationModel::StaticStruct();
471 Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
473 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Ar.TotalSize())
```

<a id="sym-115110"></a>

## FChaosClothSimulationModel::RemapBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationModel.cpp, строка 476 · function

```
void FChaosClothSimulationModel::RemapBoneIndices(const TArray<int32> & BoneMap)
```

AST · строки 476–489

```
479 Объявляет — constexpr int32 RootBoneIndex = 0;
482 Записывает в ReferenceBoneIndex значение BoneMap.IsValidIndex(ReferenceBoneIndex) ? BoneMap[ReferenceBoneIndex] : RootBoneIndex
485 Перебор — for (int32& UsedBoneIndex : UsedBoneIndices)
487   Записывает в UsedBoneIndex значение BoneMap.IsValidIndex(UsedBoneIndex) ? BoneMap[UsedBoneIndex] : RootBoneIndex
```

<a id="sym-115111"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::FClothSimulationProxyParallelTask

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 76 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::FClothSimulationProxyParallelTask(FClothSimulationProxy & InClothSimulationProxy,EType InType=EType::Tick)
```

AST · строки 76–80

```
77 Инициализирует — : ClothSimulationProxy(InClothSimulationProxy) , Type(InType)
79 Пустое тело функции.
```

<a id="sym-115112"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::GetStatId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 82 · function

```
TStatId UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FClothSimulationProxyParallelTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FClothSimulationProxyParallelTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-115113"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::GetDesiredThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 87 · function

```
ENamedThreads::Type UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::GetDesiredThread()
```

AST · строки 87–96

```
89 Объявляет — static IConsoleVariable* const CVarClothPhysicsUseTaskThread = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ClothPhysics.UseTaskThread"));
91 Если (CVarClothPhysicsUseTaskThread && CVarClothPhysicsUseTaskThread->GetBool())
93   Возвращает CPrio_ClothSimulationProxyParallelTask.Get()
95 Возвращает ENamedThreads::GameThread
```

<a id="sym-115114"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::GetSubsequentsMode

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 98 · function

```
ESubsequentsMode::Type UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::GetSubsequentsMode()
```

AST · строки 98–101

```
100 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-115115"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::DoTask

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 103 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxyParallelTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 103–118

```
105 Объявляет — FScopeCycleCounterUObject ContextScope(ClothSimulationProxy.ClothComponentAdapter.GetOwnerComponent().GetSkinnedAsset());
106 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothTotalTime)
107 Вызывает CSV_SCOPED_TIMING_STAT(Animation, Cloth)
108 Выбор ветви — switch (Type)
110   Ветка EType::Initialization
111     Вызывает ClothSimulationProxy.ExecuteInitialization()
112     Выходит из ближайшего цикла или switch — break;
113   Ветка EType::Tick
114   Ветка default
115     Вызывает ClothSimulationProxy.Tick()
116     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-115116"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 125 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy(const IClothComponentAdapter & ClothComponentAdapter)
```

AST · строки 125–133

```
126 Инициализирует — : ClothComponentAdapter(ClothComponentAdapter) , ClothSimulationContext(MakeUnique<FClothSimulationContext>()) , CollisionSourcesProxy(MakeUnique<FCollisionSourcesProxy>(ClothComponentAdapter.GetCollisionSources())) , Solver(nullptr) , Visualization(nullptr) , MaxDeltaTime(UPhysicsSettings::Get()->MaxPhysicsDeltaTime)
132 Пустое тело функции.
```

<a id="sym-115117"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::~FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 135 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxy::~FClothSimulationProxy()
```

AST · строки 135–139

```
137 Вызывает WaitForParallelInitialization_GameThread()
138 Вызывает CompleteParallelSimulation_GameThread()
```

<a id="sym-115118"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 141 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructor()
```

Передаёт управление PostConstructorInternal с аргументами bEnableAsyncClothInitialization. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает PostConstructorInternal(bEnableAsyncClothInitialization)
```

<a id="sym-115119"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructorInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 146 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructorInternal(bool bAsyncInitialization)
```

AST · строки 146–159

```
148 Вызывает BeginInitialization_GameThread()
149 Если (bAsyncInitialization)
151   Записывает в ParallelInitializationTask значение TGraphTask<FClothSimulationProxyParallelTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(*this, FClothSimulationProxyParallelTask::EType::Initialization)
154 Иначе
156   Вызывает ExecuteInitialization()
157   Вызывает CompleteInitialization_GameThread()
```

<a id="sym-115120"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 161 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread()
```

AST · строки 161–257

```
163 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/Cloth"))
164 Объявляет — using namespace ::Chaos;
166 Вызывает check(IsInGameThread())
169 Вызывает Configs.Reset()
170 Вызывает Meshes.Reset()
171 Вызывает Colliders.Reset()
172 Вызывает Cloths.Reset()
173 Вызывает ClothSimulationModels.Reset()
176 Объявляет — const int32 SolverConfigIndex = Configs.Emplace(MakeUnique<FClothingSimulationConfig>(ClothComponentAdapter.GetSolverPropertyCollections()));
179 Объявляет — constexpr bool bUseLegacySolver = false;
180 Записывает в Solver значение MakeUnique<::Chaos::FClothingSimulationSolver>(Configs[SolverConfigIndex].Get(), bUseLegacySolver)
182 Записывает в Visualization значение MakeUnique<::Chaos::FClothVisualizationNoGC>(Solver.Get())
185 Объявляет — constexpr bool bIsInitialization = true;
186 Объявляет — constexpr Softs::FSolverReal NoAdvanceDt = 0.f;
187 Вызывает ClothSimulationContext->Fill(ClothComponentAdapter, NoAdvanceDt, MaxDeltaTime, bIsInitialization)
190 Объявляет — constexpr bool bNeedsReset = true;
191 Объявляет — const FReal LocalSpaceScale = 1. / FMath::Max(ClothSimulationContext->SolverGeometryScale, UE_SMALL_NUMBER);
192 Вызывает Solver->SetLocalSpaceScale(LocalSpaceScale, bNeedsReset)
193 Вызывает Solver->SetLocalSpaceLocation((FVec3)ClothSimulationContext->ComponentTransform.GetLocation(), bNeedsReset)
194 Вызывает Solver->SetLocalSpaceRotation((FQuat)ClothSimulationContext->ComponentTransform.GetRotation())
198 Перебор — for (const UChaosClothAssetBase* const Asset : ClothComponentAdapter.GetAssets())
200   Объявляет — const int32 NumClothSimulationModels = Asset ? Asset->GetNumClothSimulationModels() : 0;
201   Цикл — for (int32 ModelIndex = 0; ModelIndex < NumClothSimulationModels; ++ModelIndex)
203     Объявляет — const int32 SimulationGroupId = ClothComponentAdapter.GetSimulationGroupId(Asset, ModelIndex);
204     Если (SimulationGroupId != INDEX_NONE)
206       Вызывает checkf(Algo::NoneOf(Cloths, [&SimulationGroupId](const TUniquePtr<::Chaos::FClothingSimulationCloth>& Cloth) { return Cloth && Cloth->GetGroupId() == SimulationGroupId; }), TEXT("The ClothComponentAdapter cannot return the same SimulationGroupId for two different Asset/ModelIndex pairs (unless INDEX_NONE)."))
211       Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = ClothComponentAdapter.GetActiveClothSimulationModel(Asset, ModelIndex);
212       Если (Algo::NoneOf(ClothSimulationModels, [&ClothSimulationModel](const TSharedPtr<const FChaosClothSimulationModel>& InClothSimulationModel) { return InClothSimulationModel.Get() == ClothSimulationModel.Get(); }))
217         Вызывает ClothSimulationModels.Emplace(ClothSimulationModel)
220       Объявляет — FString DebugName;
221       Ветка препроцессора — #if !UE_BUILD_SHIPPING
222         Записывает в DebugName значение ClothComponentAdapter.GetOwnerComponent().GetOwner() ? FString::Format(TEXT("{0}|{1}|{2}|Model[{3}]"), { ClothComponentAdapter.GetOwnerComponent().GetOwner()->GetActorNameOrLabel(), ClothComponentAdapter.GetOwnerComponent().GetName(), Asset->GetName(), ModelIndex }) : FString::Format(TEXT("{0}|{1}|Model[{2}]"), { ClothComponentAdapter.GetOwnerComponent().GetName(), Asset->GetName(), ModelIndex })
237       Объявляет — const int32 MeshIndex = Meshes.Emplace(MakeUnique<FClothSimulationMesh>(*ClothSimulationModel, *ClothSimulationContext, Asset->GetCollections(ModelIndex), DebugName));
240       Объявляет — const FReferenceSkeleton* const ContextReferenceSkeleton = ClothComponentAdapter.GetReferenceSkeleton();
241       Объявляет — const FReferenceSkeleton* const ColliderReferenceSkeleton = ContextReferenceSkeleton ? ContextReferenceSkeleton : &Asset->GetRefSkeleton();
242       Объявляет — const int32 ColliderIndex = Colliders.Emplace(MakeUnique<FClothingSimulationCollider>(Asset->GetPhysicsAssetForModel(ModelIndex), ColliderReferenceSkeleton));
243       Вызывает Colliders[ColliderIndex]->SetCollisionData(&CollisionSourcesProxy->GetCollisionData())
246       Объявляет — const int32 ClothConfigIndex = Configs.Emplace(MakeUnique<FClothingSimulationConfig>(ClothComponentAdapter.GetPropertyCollections(Asset, ModelIndex)));
249       Объявляет — const int32 ClothIndex = Cloths.Emplace(MakeUnique<FClothingSimulationCloth>( Configs[ClothConfigIndex].Get(), Meshes[MeshIndex].Get(), ColliderIndex != INDEX_NONE ? TArray<FClothingSimulationCollider*>({ Colliders[ColliderIndex].Get() }) : TArray<FClothingSimulationCollider*>(), SimulationGroupId));
```

<a id="sym-115121"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread::__anonc870c10d0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 207 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread::__anonc870c10d0102(const TUniquePtr<::Chaos::FClothingSimulationCloth>& Cloth)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&SimulationGroupId]
208 Возвращает Cloth && Cloth->GetGroupId() == SimulationGroupId
```

<a id="sym-115122"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread::__anonc870c10d0202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 213 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread::__anonc870c10d0202(const TSharedPtr<const FChaosClothSimulationModel>& InClothSimulationModel)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [&ClothSimulationModel]
214 Возвращает InClothSimulationModel.Get() == ClothSimulationModel.Get()
```

<a id="sym-115123"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::ExecuteInitialization

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 259 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::ExecuteInitialization()
```

AST · строки 259–279

```
261 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClothSimulationProxy_ExecuteInitialization)
262 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/Cloth"))
263 Объявляет — int32 LocalNumCloths = 0;
264 Объявляет — int32 LocalNumKinematicParticles = 0;
265 Объявляет — int32 LocalNumDynamicParticles = 0;
266 Перебор — for (TUniquePtr<::Chaos::FClothingSimulationCloth>& Cloth : Cloths)
268   Вызывает Solver->AddCloth(Cloth.Get())
269   Вызывает Cloth->Reset()
270   Операция — ++LocalNumCloths
271   Обновляет LocalNumKinematicParticles операцией += с Cloth->GetNumActiveKinematicParticles()
272   Обновляет LocalNumDynamicParticles операцией += с Cloth->GetNumActiveDynamicParticles()
276 Записывает в NumCloths значение LocalNumCloths
277 Записывает в NumKinematicParticles значение LocalNumKinematicParticles
278 Записывает в NumDynamicParticles значение LocalNumDynamicParticles
```

<a id="sym-115124"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::WaitForParallelInitialization_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 281 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::WaitForParallelInitialization_GameThread()
```

AST · строки 281–295

```
283 Вызывает check(IsInGameThread())
284 Объявляет — using namespace ::Chaos;
285 Если (IsValidRef(ParallelInitializationTask))
287   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClothSimulationProxy_CompleteInitialization)
288   Вызывает CSV_SCOPED_SET_WAIT_STAT(Cloth)
290   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ParallelInitializationTask, ENamedThreads::GameThread)
293   Вызывает ParallelInitializationTask.SafeRelease()
```

<a id="sym-115125"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteInitialization_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 297 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteInitialization_GameThread()
```

AST · строки 297–309

```
299 Вызывает check(IsInGameThread())
300 Объявляет — using namespace ::Chaos;
302 Вызывает WaitForParallelInitialization_GameThread()
305 Объявляет — constexpr Softs::FSolverReal NoAdvanceDt = 0.f;
306 Вызывает ClothSimulationContext->Fill(ClothComponentAdapter, NoAdvanceDt, MaxDeltaTime)
307 Вызывает Solver->Update((Softs::FSolverReal)ClothSimulationContext->DeltaTime)
308 Записывает в bIsInitialized значение true
```

<a id="sym-115126"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::HardResetSimulation_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 311 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::HardResetSimulation_GameThread()
```

AST · строки 311–384

```
314 Объявляет — using namespace ::Chaos;
316 Вызывает check(IsInGameThread())
319 Объявляет — constexpr bool bIsInitialization = true;
320 Объявляет — constexpr Softs::FSolverReal NoAdvanceDt = 0.f;
321 Вызывает ClothSimulationContext->Fill(ClothComponentAdapter, NoAdvanceDt, MaxDeltaTime, bIsInitialization)
324 Объявляет — constexpr bool bNeedsReset = true;
325 Объявляет — const FReal LocalSpaceScale = 1. / FMath::Max(ClothSimulationContext->SolverGeometryScale, UE_SMALL_NUMBER);
326 Вызывает Solver->SetLocalSpaceScale(LocalSpaceScale, bNeedsReset)
327 Вызывает Solver->SetLocalSpaceLocation((FVec3)ClothSimulationContext->ComponentTransform.GetLocation(), bNeedsReset)
328 Вызывает Solver->SetLocalSpaceRotation((FQuat)ClothSimulationContext->ComponentTransform.GetRotation())
331 Объявляет — int32 LocalNumCloths = 0;
332 Объявляет — int32 LocalNumKinematicParticles = 0;
333 Объявляет — int32 LocalNumDynamicParticles = 0;
336 Вызывает Solver->RemoveCloths()
340 Объявляет — int32 ClothIndex = 0;
341 Перебор — for (const UChaosClothAssetBase* const Asset : ClothComponentAdapter.GetAssets())
343   Объявляет — const int32 NumClothSimulationModels = Asset ? Asset->GetNumClothSimulationModels() : 0;
344   Цикл — for (int32 ModelIndex = 0; ModelIndex < NumClothSimulationModels; ++ModelIndex)
346     Объявляет — const int32 SimulationGroupId = ClothComponentAdapter.GetSimulationGroupId(Asset, ModelIndex);
347     Если (SimulationGroupId != INDEX_NONE)
349       Вызывает check(Cloths.IsValidIndex(ClothIndex))
351       Объявляет — TUniquePtr<FClothingSimulationCloth>& Cloth = Cloths[ClothIndex++];
352       Вызывает check(SimulationGroupId == Cloth->GetGroupId())
354       Объявляет — FClothSimulationMesh* const Mesh = static_cast<FClothSimulationMesh*>(Cloth->GetMesh());
355       Объявляет — TArray<FClothingSimulationCollider*> ClothColliders = Cloth->GetColliders();
358       Объявляет — FClothingSimulationConfig* const Config = Cloth->GetConfig();
359       Вызывает Config->Initialize(ClothComponentAdapter.GetPropertyCollections(Asset, ModelIndex))
362       Записывает в Cloth значение MakeUnique<FClothingSimulationCloth>( Config, Mesh, MoveTemp(ClothColliders), SimulationGroupId)
369       Вызывает Solver->AddCloth(Cloth.Get())
372       Операция — ++LocalNumCloths
373       Обновляет LocalNumKinematicParticles операцией += с Cloth->GetNumActiveKinematicParticles()
374       Обновляет LocalNumDynamicParticles операцией += с Cloth->GetNumActiveDynamicParticles()
378 Вызывает check(ClothIndex == Cloths.Num())
381 Записывает в NumCloths значение LocalNumCloths
382 Записывает в NumKinematicParticles значение LocalNumKinematicParticles
383 Записывает в NumDynamicParticles значение LocalNumDynamicParticles
```

<a id="sym-115127"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 386 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_GameThread(float DeltaTime,bool bForceWaitForInitialization)
```

AST · строки 386–403

```
388 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothSimulationProxy_PreProcess_GameThread)
391 Записывает в bIsSimulating значение false
392 Записывает в bIsPreProcessed значение false
393 Если (IsValidRef(ParallelInitializationTask))
395   Если (!bForceWaitForInitialization && !bWaitForAsyncClothInitialization && !ParallelInitializationTask->IsComplete())
397     Завершает вызов без значения
399   Вызывает CompleteInitialization_GameThread()
402 Вызывает PreProcess_Internal(DeltaTime)
```

<a id="sym-115128"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_Internal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 405 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_Internal(float DeltaTime)
```

AST · строки 405–430

```
407 Вызывает check(bIsInitialized)
409 Записывает в bIsPreProcessed значение true
411 Если (!ClothComponentAdapter.IsSimulationEnabled())
413   Завершает вызов без значения
417 Объявляет — constexpr bool bIsInitializationFalse = false;
418 Вызывает FillSimulationContext(DeltaTime, bIsInitializationFalse)
421 Объявляет — const bool bShouldEnableSolver = ShouldEnableSolver(Solver->GetEnableSolver());
422 Вызывает Solver->SetEnableSolver(bShouldEnableSolver)
425 Если (!bShouldEnableSolver && ClothSimulationContext->CacheData.HasData())
428   Вызывает Tick()
```

<a id="sym-115129"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PreSimulate_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 432 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationProxy::PreSimulate_GameThread(float DeltaTime)
```

AST · строки 432–491

```
434 Если (!bIsPreProcessed)
436   Возвращает false
440 Объявляет — const bool bIsSolverEnabled = Solver->GetEnableSolver();
441 Если (!bIsSolverEnabled && ClothSimulationContext->CacheData.HasData())
443   Возвращает false
447 Если (!ClothComponentAdapter.HasAnySimulationMeshData(ClothSimulationContext->LodIndex))
449   Возвращает false
453 Записывает в bIsSimulating значение (DeltaTime > 0.f && !ClothComponentAdapter.IsSimulationSuspended() && bIsSolverEnabled)
454 Если (!bIsSimulating)
456   Возвращает false
460 Вызывает InitializeConfigs()
463 Если (UWorld* const World = ClothComponentAdapter.GetOwnerComponent().GetWorld())
465   Объявляет — const bool bUsesBuoyancy = Solver->UsesBuoyancy();
467   Объявляет — FBox BoundingBox;
468   Если (World->PhysicsField || bUsesBuoyancy)
470     Записывает в BoundingBox значение CalculateBounds_AnyThread().GetBox().TransformBy(ClothComponentAdapter.GetOwnerComponent().GetComponentTransform())
473   Если (UPhysicsFieldComponent* const PhysicsField = World->PhysicsField)
475     Вызывает PhysicsField->FillTransientCommands(false, BoundingBox, Solver->GetTime(), Solver->GetPerSolverField().GetTransientCommands())
476     Вызывает PhysicsField->FillPersistentCommands(false, BoundingBox, Solver->GetTime(), Solver->GetPerSolverField().GetPersistentCommands())
480   Если (bUsesBuoyancy)
483     Вызывает Solver->PreSimulateBuoyancyField_GameThread(DeltaTime, World, BoundingBox)
488 Вызывает CollisionSourcesProxy->ExtractCollisionData()
490 Возвращает bIsSimulating
```

<a id="sym-115130"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostSimulate_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 493 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::PostSimulate_GameThread(TMap<int32,FClothSimulData> * ExternalClothSimulData)
```

AST · строки 493–510

```
495 Если (bIsSimulating)
497   Вызывает WriteSimulationData(ExternalClothSimulData)
501   Перебор — for (TUniquePtr<::Chaos::FClothingSimulationConfig>& Config : Configs)
503     Объявляет — const int32 LODIndex = Solver->GetSolverLOD();
504     Если (LODIndex < Config->GetNumLODs())
506       Вызывает Config->GetProperties(LODIndex).ClearDirtyFlags()
```

<a id="sym-115131"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostProcess_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 512 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::PostProcess_GameThread(TMap<int32,FClothSimulData> * ExternalClothSimulData)
```

AST · строки 512–533

```
514 Если (!bIsPreProcessed)
516   Вызывает CurrentSimulationData.Reset()
517   Завершает вызов без значения
519 Если (!bIsSimulating)
522   Если (ClothComponentAdapter.IsSimulationEnabled())
525     Вызывает UpdateClothLODs()
526     Вызывает WriteSimulationData(ExternalClothSimulData)
528   Иначе
530     Вызывает CurrentSimulationData.Reset()
```

<a id="sym-115132"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::ForcePendingReset_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 535 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::ForcePendingReset_GameThread()
```

AST · строки 535–556

```
538 Если (IsValidRef(ParallelInitializationTask))
540   Если (!bWaitForAsyncClothInitialization && !ParallelInitializationTask->IsComplete())
542     Завершает вызов без значения
544   Вызывает CompleteInitialization_GameThread()
547 Вызывает check(bIsInitialized)
549 Вызывает CompleteParallelSimulation_GameThread()
551 Объявляет — using namespace ::Chaos;
552 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
554   Вызывает Cloth->Reset()
```

<a id="sym-115133"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::Tick_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 558 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationProxy::Tick_GameThread(float DeltaTime)
```

AST · строки 558–576

```
560 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothSimulationProxy_TickGame)
562 Вызывает PreProcess_GameThread(DeltaTime)
563 Вызывает PreSimulate_GameThread(DeltaTime)
565 Если (bIsSimulating)
567   Записывает в ParallelTask значение TGraphTask<FClothSimulationProxyParallelTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(*this)
569   Возвращает true
572 Вызывает PostSimulate_GameThread()
573 Вызывает PostProcess_GameThread()
575 Возвращает bIsSimulating
```

<a id="sym-115134"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::Tick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 578 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::Tick()
```

AST · строки 578–758

```
580 Объявляет — using namespace ::Chaos;
582 Если (!bIsPreProcessed)
584   Завершает вызов без значения
587 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothSimulationProxy_TickPhysics)
588 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothSimulationProxy_TickPhysics)
589 Объявляет — const bool bUseCache = ClothSimulationContext->CacheData.HasData();
591 Если (ClothSimulationContext->DeltaTime == 0.f && !bUseCache)
593   Завершает вызов без значения
596 Объявляет — static IConsoleVariable* const UseTimeStepSmoothingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ChaosCloth.UseTimeStepSmoothing"));
597 Объявляет — const bool bUseTimeStepSmoothing = UseTimeStepSmoothingCVar ? UseTimeStepSmoothingCVar->GetBool() : true;
598 Объявляет — const Softs::FSolverReal DeltaTime = (Softs::FSolverReal)ClothSimulationContext->DeltaTime;
599 Объявляет — const Softs::FSolverReal PrevDeltaTime = Solver->GetDeltaTime() > 0.f ? Solver->GetDeltaTime() : DeltaTime;
600 Объявляет — const Softs::FSolverReal SmoothedDeltaTime = PrevDeltaTime + (DeltaTime - PrevDeltaTime) * (bUseTimeStepSmoothing ? (Softs::FSolverReal)DeltaTimeDecay : 1.f);
602 Объявляет — const double StartTime = FPlatformTime::Seconds();
603 Объявляет — const float PrevSimulationTime = SimulationTime;
605 Объявляет — const bool bNeedsReset = (bNeedResetClothFromNanCheck || ClothSimulationContext->bReset || PrevSimulationTime == 0.f);
606 Объявляет — const bool bNeedsTeleport = ClothSimulationContext->bTeleport;
607 Записывает в bIsTeleported значение bNeedsTeleport
610 Вызывает Solver->SetLocalSpaceLocation((FVec3)ClothSimulationContext->ComponentTransform.GetLocation(), bNeedsReset)
611 Вызывает Solver->SetLocalSpaceRotation((FQuat)ClothSimulationContext->ComponentTransform.GetRotation())
612 Вызывает Solver->SetWindVelocity(ClothSimulationContext->WindVelocity)
613 Вызывает Solver->SetGravity(ClothSimulationContext->WorldGravity)
614 Вызывает Solver->EnableClothGravityOverride(true)
615 Вызывает Solver->SetVelocityScale(!bNeedsReset ? (FReal)ClothSimulationContext->VelocityScale * (FReal)SmoothedDeltaTime / DeltaTime : 1.f)
618 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
621   Если (bNeedsReset)
623     Вызывает Cloth->Reset()
625   Если (bNeedsTeleport)
627     Вызывает Cloth->Teleport()
629   Если (ClothSimulationContext->bResetRestLengthsWithMorphTarget)
631     Вызывает Cloth->ResetRestLengthsWithMorphTarget(ClothSimulationContext->ResetRestLengthsMorphTargetName)
636 Если (Solver->GetEnableSolver() || !bUseCache)
638   Вызывает Solver->Update(SmoothedDeltaTime)
640 Иначе
642   Вызывает Solver->UpdateFromCache(ClothSimulationContext->CacheData)
646 Записывает в NumIterations значение Solver->GetNumUsedIterations()
647 Записывает в NumSubsteps значение Solver->GetNumUsedSubsteps()
650 Объявляет — const float CurrSimulationTime = (float)((FPlatformTime::Seconds() - StartTime) * 1000.);
651 Объявляет — static const float SimulationTimeDecay = 0.03f;
652 Записывает в SimulationTime значение PrevSimulationTime ? PrevSimulationTime + (CurrSimulationTime - PrevSimulationTime) * SimulationTimeDecay : CurrSimulationTime
655 Записывает в NumKinematicParticles значение 0
656 Записывает в NumDynamicParticles значение 0
657 Объявляет — int32 FirstActiveClothParticleRangeId = INDEX_NONE;
658 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
660   Обновляет NumKinematicParticles операцией += с Cloth->GetNumActiveKinematicParticles()
661   Обновляет NumDynamicParticles операцией += с Cloth->GetNumActiveDynamicParticles()
662   Если (FirstActiveClothParticleRangeId == INDEX_NONE && Cloth->GetNumActiveDynamicParticles() > 0)
664     Записывает в FirstActiveClothParticleRangeId значение Cloth->GetParticleRangeId(Solver.Get())
667 Если (FirstActiveClothParticleRangeId != INDEX_NONE)
669   Записывает в LastLinearSolveError значение Solver->GetLinearSolverError(FirstActiveClothParticleRangeId)
670   Записывает в LastLinearSolveIterations значение Solver->GetNumLinearSolverIterations(FirstActiveClothParticleRangeId)
672 Иначе
674   Записывает в LastLinearSolveError значение 0.f
675   Записывает в LastLinearSolveIterations значение 0
678 Записывает в bNeedResetClothFromNanCheck значение false
681 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
682   Объявляет — const UWorld* const World = ClothComponentAdapter.GetOwnerComponent().GetWorld();
683   Если (World && World->WorldType != EWorldType::EditorPreview)
685     Объявляет — static const TConsoleVariableData<int32>* const DebugDrawSingleVertexCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("p.ChaosCloth.DebugDrawSingleVertex"));
686     Объявляет — static const TConsoleVariableData<FString>* const DebugDrawFilterSetCVar = IConsoleManager::Get().FindTConsoleVariableDataString(TEXT("p.ChaosCloth.DebugDrawFilterSet"));
687     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawLocalSpaceCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawLocalSpace"));
688     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawBoundsCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawBounds"));
689     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawGravityCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawGravity"));
690     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawPhysMeshWiredCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawPhysMeshWired"));
691     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawAnimMeshWiredCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawAnimMeshWired"));
692     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawPointVelocitiesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawPointVelocities"));
693     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawAnimNormalsCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawAnimNormals"));
694     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawPointNormalsCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawPointNormals"));
695     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawCollisionCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawCollision"));
696     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawBackstopsCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawBackstops"));
697     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawBackstopDistancesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawBackstopDistances"));
698     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawMaxDistancesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawMaxDistances"));
699     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawMaxDistanceValuesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawMaxDistanceValues"));
700     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawAnimDriveCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawAnimDrive"));
701     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawEdgeConstraintCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawEdgeConstraint"));
702     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawBendingConstraintCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawBendingConstraint"));
703     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawLongRangeConstraintCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawLongRangeConstraint"));
704     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawWindForcesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawWindForces"));
705     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawWindVelocityCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawWindVelocity"));
706     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawSelfCollisionCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawSelfCollision"));
707     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawSelfIntersectionCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawSelfIntersection"));
708     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawSelfCollisionThicknessCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawSelfCollisionThickness"));
709     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawClothCollisionThicknessCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawClothCollisionThickness"));
710     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawInnerCollisionThicknessCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawInnerCollisionThickness"));
711     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawParticleIndicesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawParticleIndices"));
712     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawElementIndicesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawElementIndices"));
713     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawClothClothConstraintsCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawClothClothConstraints"));
714     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawTeleportResetCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawTeleportReset"));
715     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawExtremlyDeformedEdgesCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawExtremlyDeformedEdges"));
716     Объявляет — static const TConsoleVariableData<bool>* const DebugDrawVelocityScaleCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("p.ChaosCloth.DebugDrawVelocityScale"));
718     Объявляет — FClothVisualizationNoGC::FDrawContext DrawContext;
719     Записывает в DrawContext.Filter.SingleVertex значение DebugDrawSingleVertexCVar ? DebugDrawSingleVertexCVar->GetValueOnAnyThread() : INDEX_NONE
720     Записывает в DrawContext.Filter.VertexSet значение DebugDrawFilterSetCVar ? DebugDrawFilterSetCVar->GetValueOnAnyThread() : FString()
721     Объявляет — FClothVisualizationNoGC::FDrawTextsContext DrawTextsContext;
722     Записывает в DrawTextsContext.Filter значение DrawContext.Filter
724     Если (DebugDrawParticleIndicesCVar && DebugDrawParticleIndicesCVar->GetValueOnAnyThread())
724       Вызывает Visualization->DrawParticleIndices(DrawTextsContext)
725     Если (DebugDrawElementIndicesCVar && DebugDrawElementIndicesCVar->GetValueOnAnyThread())
725       Вызывает Visualization->DrawElementIndices(DrawTextsContext)
726     Если (DebugDrawLocalSpaceCVar && DebugDrawLocalSpaceCVar->GetValueOnAnyThread())
726       Вызывает Visualization->DrawLocalSpace(DrawContext)
727     Если (DebugDrawBoundsCVar && DebugDrawBoundsCVar->GetValueOnAnyThread())
727       Вызывает Visualization->DrawBounds(DrawContext)
728     Если (DebugDrawGravityCVar && DebugDrawGravityCVar->GetValueOnAnyThread())
728       Вызывает Visualization->DrawGravity(DrawContext)
729     Если (DebugDrawPhysMeshWiredCVar && DebugDrawPhysMeshWiredCVar->GetValueOnAnyThread())
729       Вызывает Visualization->DrawPhysMeshWired(DrawContext)
730     Если (DebugDrawAnimMeshWiredCVar && DebugDrawAnimMeshWiredCVar->GetValueOnAnyThread())
730       Вызывает Visualization->DrawAnimMeshWired(DrawContext)
731     Если (DebugDrawPointVelocitiesCVar && DebugDrawPointVelocitiesCVar->GetValueOnAnyThread())
731       Вызывает Visualization->DrawPointVelocities(DrawContext)
732     Если (DebugDrawAnimNormalsCVar && DebugDrawAnimNormalsCVar->GetValueOnAnyThread())
732       Вызывает Visualization->DrawAnimNormals(DrawContext)
733     Если (DebugDrawPointNormalsCVar && DebugDrawPointNormalsCVar->GetValueOnAnyThread())
733       Вызывает Visualization->DrawPointNormals(DrawContext)
734     Если (DebugDrawCollisionCVar && DebugDrawCollisionCVar->GetValueOnAnyThread())
734       Вызывает Visualization->DrawCollision(DrawContext)
735     Если (DebugDrawBackstopsCVar && DebugDrawBackstopsCVar->GetValueOnAnyThread())
735       Вызывает Visualization->DrawBackstops(DrawContext)
736     Если (DebugDrawBackstopDistancesCVar && DebugDrawBackstopDistancesCVar->GetValueOnAnyThread())
736       Вызывает Visualization->DrawBackstopDistances(DrawContext)
737     Если (DebugDrawMaxDistancesCVar && DebugDrawMaxDistancesCVar->GetValueOnAnyThread())
737       Вызывает Visualization->DrawMaxDistances(DrawContext)
738     Если (DebugDrawMaxDistanceValuesCVar && DebugDrawMaxDistanceValuesCVar->GetValueOnAnyThread())
738       Вызывает Visualization->DrawMaxDistanceValues(DrawTextsContext)
739     Если (DebugDrawAnimDriveCVar && DebugDrawAnimDriveCVar->GetValueOnAnyThread())
739       Вызывает Visualization->DrawAnimDrive(DrawContext)
740     Если (DebugDrawEdgeConstraintCVar && DebugDrawEdgeConstraintCVar->GetValueOnAnyThread())
740       Вызывает Visualization->DrawEdgeConstraint(DrawContext)
741     Если (DebugDrawBendingConstraintCVar && DebugDrawBendingConstraintCVar->GetValueOnAnyThread())
741       Вызывает Visualization->DrawBendingConstraint(DrawContext)
742     Если (DebugDrawLongRangeConstraintCVar && DebugDrawLongRangeConstraintCVar->GetValueOnAnyThread())
742       Вызывает Visualization->DrawLongRangeConstraint(DrawContext)
743     Если (DebugDrawWindForcesCVar && DebugDrawWindForcesCVar->GetValueOnAnyThread())
743       Вызывает Visualization->DrawWindAndPressureForces(DrawContext)
744     Если (DebugDrawWindVelocityCVar && DebugDrawWindVelocityCVar->GetValueOnAnyThread())
744       Вызывает Visualization->DrawWindVelocity(DrawContext)
745     Если (DebugDrawSelfCollisionCVar && DebugDrawSelfCollisionCVar->GetValueOnAnyThread())
745       Вызывает Visualization->DrawSelfCollision(DrawContext)
746     Если (DebugDrawSelfIntersectionCVar && DebugDrawSelfIntersectionCVar->GetValueOnAnyThread())
746       Вызывает Visualization->DrawSelfIntersection(DrawContext)
747     Если (DebugDrawSelfCollisionThicknessCVar && DebugDrawSelfCollisionThicknessCVar->GetValueOnAnyThread())
747       Вызывает Visualization->DrawSelfCollisionThickness(DrawContext)
748     Если (DebugDrawClothCollisionThicknessCVar && DebugDrawClothCollisionThicknessCVar->GetValueOnAnyThread())
748       Вызывает Visualization->DrawClothCollisionThickness(DrawContext)
749     Если (DebugDrawInnerCollisionThicknessCVar && DebugDrawInnerCollisionThicknessCVar->GetValueOnAnyThread())
749       Вызывает Visualization->DrawInnerCollisionThickness(DrawContext)
750     Если (DebugDrawParticleIndicesCVar && DebugDrawParticleIndicesCVar->GetValueOnAnyThread())
750       Вызывает Visualization->DrawParticleIndices(DrawTextsContext)
751     Если (DebugDrawElementIndicesCVar && DebugDrawElementIndicesCVar->GetValueOnAnyThread())
751       Вызывает Visualization->DrawElementIndices(DrawTextsContext)
752     Если (DebugDrawClothClothConstraintsCVar && DebugDrawClothClothConstraintsCVar->GetValueOnAnyThread())
752       Вызывает Visualization->DrawClothClothConstraints(DrawContext)
753     Если (DebugDrawTeleportResetCVar && DebugDrawTeleportResetCVar->GetValueOnAnyThread())
753       Вызывает Visualization->DrawTeleportReset(DrawContext)
754     Если (DebugDrawExtremlyDeformedEdgesCVar && DebugDrawExtremlyDeformedEdgesCVar->GetValueOnAnyThread())
754       Вызывает Visualization->DrawExtremlyDeformedEdges(DrawContext)
755     Если (DebugDrawVelocityScaleCVar && DebugDrawVelocityScaleCVar->GetValueOnAnyThread())
755       Вызывает Visualization->DrawVelocityScale(DrawContext)
```

<a id="sym-115135"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteParallelSimulation_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 760 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteParallelSimulation_GameThread()
```

AST · строки 760–779

```
762 Вызывает check(IsInGameThread())
764 Если (IsValidRef(ParallelTask))
766   Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothSimulationProxy_EndParallelClothTask)
767   Вызывает CSV_SCOPED_SET_WAIT_STAT(Cloth)
770   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ParallelTask, ENamedThreads::GameThread)
773   Вызывает ParallelTask.SafeRelease()
776   Вызывает PostSimulate_GameThread()
777   Вызывает PostProcess_GameThread()
```

<a id="sym-115136"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::UpdateClothLODs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 781 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::UpdateClothLODs()
```

AST · строки 781–813

```
783 Объявляет — using namespace ::Chaos;
784 Вызывает check(!IsValidRef(ParallelInitializationTask))
785 Вызывает check(bIsPreProcessed)
787 Объявляет — bool bAnyLODsChanged = false;
788 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
790   Объявляет — const int32 AssetIndex = Cloth->GetGroupId();
792   Если (!Cloth->GetMesh())
794     Переходит к следующей итерации — continue;
798   Объявляет — const int32 LODIndex = Cloth->GetMesh()->GetLODIndex();
799   Если (LODIndex != Cloth->GetLODIndex(Solver.Get()))
801     Если (!ClothComponentAdapter.IsSimulationEnabled())
804       Вызывает Cloth->Reset()
806     Записывает в bAnyLODsChanged значение true
809 Если (bAnyLODsChanged)
811   Вызывает Solver->Update(Softs::FSolverReal(0.))
```

<a id="sym-115137"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 815 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData(TMap<int32,FClothSimulData> * OutClothSimulDataOverride)
```

AST с фрагментами · строки 815–1012

```
817 Объявляет — using namespace ::Chaos;
818 Вызывает check(!IsValidRef(ParallelInitializationTask))
819 Вызывает check(bIsPreProcessed)
821 Вызывает CSV_SCOPED_TIMING_STAT(Animation, Cloth)
822 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothSimulationProxy_WriteSimulationData)
823 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothSimulationProxy_WriteSimulationData)
824 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothWriteback)
827 Если (!OutClothSimulDataOverride)
829   Записывает в OutClothSimulDataOverride значение &CurrentSimulationData
833 Объявляет — TBitArray<TInlineAllocator<16>> SimulationGroupIdsToRemove;
834 Объявляет — auto FlagForRemovalOnExit = [&SimulationGroupIdsToRemove](const int32 SimulationGroupId, bool bRemove) { constexpr bool bRemoveDefault = false; // Only remove owned data SimulationGroupIdsToRemove.SetNum(FMath::Max(SimulationGroupIdsToRemove.Num(), SimulationGroupId + 1), bRemoveDefault); SimulationGroupIdsToRemove[SimulationGroupId] = bRemove; };
841 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
843   Цикл — for (int32 SimulationGroupId = Cloth ? Cloth->GetGroupId() : INDEX_NONE; SimulationGroupId != INDEX_NONE; SimulationGroupId = ClothComponentAdapter.GetNextLinkedSimulationGroupId(SimulationGroupId))
847     Вызывает FlagForRemovalOnExit(SimulationGroupId, true)
851 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT { for (TMap<int32, FClothSimulData>::TIterator It = OutClothSimulDataOverride->CreateIterator(); It; ++It) {
855 Объявляет — const int32 SimulationGroupId = It.Key();
856 Если (SimulationGroupIdsToRemove.IsValidIndex(SimulationGroupId) && SimulationGroupIdsToRemove[SimulationGroupId])
858   Вызывает It.RemoveCurrent()
```

<a id="sym-115138"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData::__anonc870c10d0302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 835 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData::__anonc870c10d0302(const int32 SimulationGroupId, bool bRemove)
```

Лямбда AST · строки 835–839

```
834 Захват лямбды — [&SimulationGroupIdsToRemove]
836 Объявляет — constexpr bool bRemoveDefault = false;
837 Вызывает SimulationGroupIdsToRemove.SetNum(FMath::Max(SimulationGroupIdsToRemove.Num(), SimulationGroupId + 1), bRemoveDefault)
838 Записывает в SimulationGroupIdsToRemove[SimulationGroupId] значение bRemove
```

<a id="sym-115139"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData::__anonc870c10d0402

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 967 · function

```
UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData::__anonc870c10d0402(const FSolverVec3& Vector)
```

Лямбда AST · строки 967–969

```
966 Захват лямбды — []
968 Возвращает FMath::IsFinite(Vector.X) && FMath::IsFinite(Vector.Y) && FMath::IsFinite(Vector.Z)
```

<a id="sym-115140"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetCurrentSimulationData_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 1014 · function

```
const TMap<int32,FClothSimulData> & UE::Chaos::ClothAsset::FClothSimulationProxy::GetCurrentSimulationData_AnyThread() const
```

Границы Ctags · строки 1014–1025

```
1019 Если (bIsPreProcessed && (!IsValidRef(ParallelTask) || ParallelTask->IsComplete()))
1021   Возвращает CurrentSimulationData
1023 Объявляет — static const TMap<int32, FClothSimulData> EmptyClothSimulationData;
1024 Возвращает EmptyClothSimulationData
```

<a id="sym-115141"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::CalculateBounds_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 1027 · function

```
FBoxSphereBounds UE::Chaos::ClothAsset::FClothSimulationProxy::CalculateBounds_AnyThread() const
```

AST · строки 1027–1046

```
1029 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothSimulationProxy_CalculateBounds)
1031 Если (bIsPreProcessed && (!IsValidRef(ParallelTask) || ParallelTask->IsComplete()))
1033   Вызывает check(Solver)
1034   Объявляет — FBoxSphereBounds Bounds = Solver->CalculateBounds();
1041   Записывает в Bounds значение Bounds.TransformBy(FTransform((FQuat)Solver->GetLocalSpaceRotation(), (FVector)Solver->GetLocalSpaceLocation()).Inverse())
1043   Возвращает Bounds
1045 Возвращает FBoxSphereBounds(ForceInit)
```

<a id="sym-115142"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetClothVisualization

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 1048 · function

```
const::Chaos::FClothVisualizationNoGC * UE::Chaos::ClothAsset::FClothSimulationProxy::GetClothVisualization() const
```

Возвращает результат Visualization.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1048–1051

```
1050 Возвращает Visualization.Get()
```

<a id="sym-115143"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::InitializeConfigs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 1053 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::InitializeConfigs()
```

AST · строки 1053–1084

```
1055 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothSimulationProxy_InitializeConfigs)
1057 Объявляет — const int32 LodIndex = ClothSimulationContext->LodIndex;
1058 Вызывает Solver->SetSolverLOD(LodIndex)
1060 Если (Configs.Num())
1063   Объявляет — constexpr bool bForceDirty = false;
1064   Объявляет — int32 ConfigIndex = 0;
1065   Вызывает Configs[ConfigIndex++]->Initialize(ClothComponentAdapter.GetSolverPropertyCollections(), bForceDirty, LodIndex)
1067   Перебор — for (const UChaosClothAssetBase* const Asset : ClothComponentAdapter.GetAssets())
1069     Если (Asset)
1071       Цикл — for (int32 ModelIndex = 0; ModelIndex < Asset->GetNumClothSimulationModels(); ++ModelIndex)
1073         Объявляет — const int32 SimulationGroupId = ClothComponentAdapter.GetSimulationGroupId(Asset, ModelIndex);
1074         Если (SimulationGroupId != INDEX_NONE && // INDEX_NONE means this model hasn't been added to the simulation ensure(Configs.IsValidIndex(ConfigIndex)))
1077           Вызывает Configs[ConfigIndex++]->Initialize(ClothComponentAdapter.GetPropertyCollections(Asset, ModelIndex), bForceDirty, LodIndex)
1082   Вызывает ClothComponentAdapter.ClearPropertyCollectionsDirtyFlags(LodIndex)
```

<a id="sym-115144"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FillSimulationContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 1086 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::FillSimulationContext(float DeltaTime,bool bIsInitialization)
```

AST · строки 1086–1090

```
1088 Вызывает ClothSimulationContext->Fill(ClothComponentAdapter, DeltaTime, MaxDeltaTime, bIsInitialization, CacheData.Get())
1089 Вызывает CacheData.Reset()
```

<a id="sym-115145"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::ShouldEnableSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationProxy.cpp, строка 1092 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationProxy::ShouldEnableSolver(bool bSolverCurrentlyEnabled) const
```

AST · строки 1092–1108

```
1094 Выбор ветви — switch (SolverMode)
1096   Ветка ESolverMode::EnableSolverForSimulateRecord
1097     Возвращает true
1098   Ветка ESolverMode::DisableSolverForPlayback
1099     Возвращает false
1100   Ветка ESolverMode::Default
1101   Ветка default
1102     Если (ClothSimulationContext->CacheData.HasData())
1104       Возвращает false
1107 Возвращает bSolverCurrentlyEnabled
```

<a id="sym-115146"></a>

## UE::Chaos::ClothAsset::FCollisionSources::FCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 12 · function

```
UE::Chaos::ClothAsset::FCollisionSources::FCollisionSources(USkinnedMeshComponent * InOwnerComponent,bool bInCollideWithEnvironment)
```

AST · строки 12–15

```
13 Инициализирует — : OwnerComponent(InOwnerComponent) , bCollideWithEnvironment(bInCollideWithEnvironment)
15 Пустое тело функции.
```

<a id="sym-115147"></a>

## UE::Chaos::ClothAsset::FCollisionSources::~FCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 17 · prototype

```
UE::Chaos::ClothAsset::FCollisionSources::~FCollisionSources()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115148"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Add

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 19 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::Add(USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset,bool bUseSphylsOnly)
```

AST · строки 19–44

```
21 Объявляет — using namespace UE::Chaos::ClothAsset;
23 Если (OwnerComponent.IsValid() && SourceComponent && SourcePhysicsAsset)
25   Объявляет — FCollisionSource* const FoundCollisionSource = CollisionSources.FindByPredicate( [SourceComponent, SourcePhysicsAsset](const FCollisionSource& CollisionSource) { return CollisionSource.SourceComponent == SourceComponent && CollisionSource.SourcePhysicsAsset == SourcePhysicsAsset; } );
32   Если (!FoundCollisionSource)
35     Вызывает CollisionSources.Emplace(SourceComponent, SourcePhysicsAsset, bUseSphylsOnly)
38     Вызывает OwnerComponent->PrimaryComponentTick.AddPrerequisite(SourceComponent, SourceComponent->PrimaryComponentTick)
41     Операция — ++Version
```

<a id="sym-115149"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Add::__anon1d4943bc0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 27 · function

```
UE::Chaos::ClothAsset::FCollisionSources::Add::__anon1d4943bc0102(const FCollisionSource& CollisionSource)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [SourceComponent, SourcePhysicsAsset]
28 Возвращает CollisionSource.SourceComponent == SourceComponent && CollisionSource.SourcePhysicsAsset == SourcePhysicsAsset
```

<a id="sym-115150"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Remove

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 46 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::Remove(const USkinnedMeshComponent * SourceComponent)
```

AST · строки 46–64

```
48 Объявляет — using namespace UE::Chaos::ClothAsset;
50 Если (SourceComponent)
53   Объявляет — const int32 NumRemoved = CollisionSources.RemoveAll([SourceComponent](const FCollisionSource& CollisionSource) { return !CollisionSource.SourceComponent.IsValid() || CollisionSource.SourceComponent == SourceComponent; });
59   Если (NumRemoved > 0)
61     Операция — ++Version
```

<a id="sym-115151"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Remove::__anon1d4943bc0202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 54 · function

```
UE::Chaos::ClothAsset::FCollisionSources::Remove::__anon1d4943bc0202(const FCollisionSource& CollisionSource)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [SourceComponent]
55 Возвращает !CollisionSource.SourceComponent.IsValid() || CollisionSource.SourceComponent == SourceComponent
```

<a id="sym-115152"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Remove

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 66 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::Remove(const USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset)
```

AST · строки 66–85

```
68 Объявляет — using namespace UE::Chaos::ClothAsset;
70 Если (SourceComponent)
73   Объявляет — const int32 NumRemoved = CollisionSources.RemoveAll([SourceComponent, SourcePhysicsAsset](const FCollisionSource& CollisionSource) { return !CollisionSource.SourceComponent.IsValid() || (CollisionSource.SourceComponent == SourceComponent && CollisionSource.SourcePhysicsAsset == SourcePhysicsAsset); });
80   Если (NumRemoved > 0)
82     Операция — ++Version
```

<a id="sym-115153"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Remove::__anon1d4943bc0302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 74 · function

```
UE::Chaos::ClothAsset::FCollisionSources::Remove::__anon1d4943bc0302(const FCollisionSource& CollisionSource)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [SourceComponent, SourcePhysicsAsset]
75 Возвращает !CollisionSource.SourceComponent.IsValid() || (CollisionSource.SourceComponent == SourceComponent && CollisionSource.SourcePhysicsAsset == SourcePhysicsAsset)
```

<a id="sym-115154"></a>

## UE::Chaos::ClothAsset::FCollisionSources::AddExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 87 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::AddExternalCollisions(const FClothCollisionData & InExternalCollisions)
```

Передаёт управление ExternalCollisions.Append с аргументами InExternalCollisions. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ExternalCollisions.Append(InExternalCollisions)
```

<a id="sym-115155"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ClearExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 92 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::ClearExternalCollisions()
```

Передаёт управление ExternalCollisions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает ExternalCollisions.Reset()
```

<a id="sym-115156"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 97 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::Reset()
```

AST · строки 97–101

```
99 Вызывает CollisionSources.Reset()
100 Операция — ++Version
```

<a id="sym-115157"></a>

## UE::Chaos::ClothAsset::FCollisionSources::SetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 103 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::SetOwnerComponent(USkinnedMeshComponent * InOwnerComponent)
```

AST · строки 103–106

```
105 Записывает в OwnerComponent значение MakeWeakObjectPtr(InOwnerComponent)
```

<a id="sym-115158"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ExtractSkinnedMeshCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 108 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::ExtractSkinnedMeshCollisionData(FClothCollisionData & CollisionData)
```

AST · строки 108–119

```
110 Вызывает CollisionData.Reset()
111 Если (OwnerComponent.IsValid())
113   Перебор — for (FCollisionSource& CollisionSource : CollisionSources)
115     Вызывает CollisionSource.ExtractCollisionData(*OwnerComponent, CollisionData)
```

<a id="sym-115159"></a>

## UE::Chaos::ClothAsset::FCollisionSources::IsCollisionDataUpToDate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 121 · function

```
bool UE::Chaos::ClothAsset::FCollisionSources::IsCollisionDataUpToDate(int32 InVersion) const
```

AST · строки 121–140

```
123 Если (InVersion != Version)
125   Возвращает false
128 Перебор — for (const FCollisionSource& CollisionSource : CollisionSources)
130   Если (CollisionSource.ResolvedSourceComponent)
132     Если (CollisionSource.BoneTransformRevisionNumber != CollisionSource.ResolvedSourceComponent->GetBoneTransformRevisionNumber())
134       Возвращает false
139 Возвращает true
```

<a id="sym-115160"></a>

## UE::Chaos::ClothAsset::FCollisionSources::MarkCollisionDataUpToDate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 142 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::MarkCollisionDataUpToDate(int32 InVersion)
```

AST · строки 142–153

```
144 Записывает в Version значение InVersion
146 Перебор — for (FCollisionSource& CollisionSource : CollisionSources)
148   Если (CollisionSource.ResolvedSourceComponent)
150     Записывает в CollisionSource.BoneTransformRevisionNumber значение CollisionSource.ResolvedSourceComponent->GetBoneTransformRevisionNumber()
```

<a id="sym-115161"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ResolveWeakComponentPtrs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 155 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::ResolveWeakComponentPtrs()
```

AST · строки 155–161

```
157 Перебор — for (FCollisionSource& CollisionSource : CollisionSources)
159   Записывает в CollisionSource.ResolvedSourceComponent значение CollisionSource.SourceComponent.Get()
```

<a id="sym-115162"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ExtractEnvironmentalCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 163 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::ExtractEnvironmentalCollisionData(FClothCollisionData & CollisionData)
```

AST · строки 163–173

```
165 Вызывает CollisionData.Reset()
166 Если (OwnerComponent.IsValid())
168   Если (bCollideWithEnvironment)
170     Вызывает FEnvironmentalCollisions::AppendCollisionDataFromEnvironment(OwnerComponent.Get(), CollisionData)
```

<a id="sym-115163"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ExtractExternalCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 175 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::ExtractExternalCollisionData(FClothCollisionData & CollisionData)
```

Выполняет присваивание CollisionData из ExternalCollisions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в CollisionData значение ExternalCollisions
```

<a id="sym-115164"></a>

## UE::Chaos::ClothAsset::FCollisionSourcesProxy::ExtractCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 180 · function

```
void UE::Chaos::ClothAsset::FCollisionSourcesProxy::ExtractCollisionData()
```

AST · строки 180–211

```
182 Объявляет — bool bCollisionDataChanged = false;
184 Вызывает CollisionSources.ResolveWeakComponentPtrs()
186 Если (!CollisionSources.IsCollisionDataUpToDate(Version))
188   Вызывает CollisionSources.ExtractSkinnedMeshCollisionData(SkinnedMeshCollisionData)
189   Вызывает CollisionSources.MarkCollisionDataUpToDate(Version)
190   Записывает в bCollisionDataChanged значение true
194 Обновляет bCollisionDataChanged операцией |= с !EnvironmentalCollisionData.IsEmpty()
196 Вызывает CollisionSources.ExtractEnvironmentalCollisionData(EnvironmentalCollisionData)
197 Обновляет bCollisionDataChanged операцией |= с !EnvironmentalCollisionData.IsEmpty()
200 Обновляет bCollisionDataChanged операцией |= с !ExternalCollisionData.IsEmpty()
202 Вызывает CollisionSources.ExtractExternalCollisionData(ExternalCollisionData)
203 Обновляет bCollisionDataChanged операцией |= с !ExternalCollisionData.IsEmpty()
205 Если (bCollisionDataChanged)
207   Записывает в CollisionData значение SkinnedMeshCollisionData
208   Вызывает CollisionData.Append(EnvironmentalCollisionData)
209   Вызывает CollisionData.Append(ExternalCollisionData)
```

<a id="sym-115165"></a>

## UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::FCollisionSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 213 · function

```
UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::FCollisionSource(USkinnedMeshComponent * InSourceComponent,const UPhysicsAsset * InSourcePhysicsAsset,bool bInUseSphylsOnly)
```

Границы Ctags · строки 213–225

```
221 Если (InSourceComponent)
223   Записывает в BoneTransformRevisionNumber значение InSourceComponent->GetBoneTransformRevisionNumber()
```

<a id="sym-115166"></a>

## UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::ExtractCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.cpp, строка 227 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::ExtractCollisionData(const USkinnedMeshComponent & InOwnerComponent,FClothCollisionData & CollisionData)
```

Границы Ctags · строки 227–286

```
229 Если (ResolvedSourceComponent)
231   Объявляет — const USkinnedAsset* SkinnedAsset = ResolvedSourceComponent->GetSkinnedAsset();
234   Если (CachedSkinnedAsset != SkinnedAsset)
236     Записывает в CachedSkinnedAsset значение SkinnedAsset
237     Вызывает CachedCollisionData.Reset()
238     Вызывает CachedUsedBoneIndices.Reset()
240     Объявляет — const UPhysicsAsset* const PhysicsAsset = SourcePhysicsAsset.Get();
242     Если (SkinnedAsset && PhysicsAsset)
246       Объявляет — ::Chaos::FClothCollisionDataExtended ExtendedData;
247       Объявляет — TArray<int32> UsedSubBoneIndices;
249       Объявляет — constexpr bool bSkipMissingBones = true;
250       Вызывает ::Chaos::FClothingSimulationCollider::ExtractPhysicsAssetCollision( PhysicsAsset, &SkinnedAsset->GetRefSkeleton(), CachedCollisionData, ExtendedData, CachedUsedBoneIndices, UsedSubBoneIndices, bUseSphylsOnly, bSkipMissingBones)
263   Если (CachedUsedBoneIndices.Num())
266     Объявляет — FTransform ComponentToComponentTransform;
267     Если (SourceComponent != &InOwnerComponent)
269       Объявляет — FTransform DestClothComponentTransform = InOwnerComponent.GetComponentTransform();
270       Вызывает DestClothComponentTransform.RemoveScaling()
271       Записывает в ComponentToComponentTransform значение SourceComponent->GetComponentTransform() * DestClothComponentTransform.Inverse()
275     Объявляет — TArray<FTransform> BoneTransforms;
276     Вызывает BoneTransforms.Reserve(CachedUsedBoneIndices.Num())
277     Перебор — for (const int32 UsedBoneIndex : CachedUsedBoneIndices)
279       Вызывает BoneTransforms.Emplace(SourceComponent->GetBoneTransform(UsedBoneIndex, ComponentToComponentTransform))
283     Вызывает CollisionData.AppendTransformed(CachedCollisionData, BoneTransforms)
```

<a id="sym-115167"></a>

## UE::Chaos::ClothAsset::FCollisionSources::FCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 20 · prototype

```
UE::Chaos::ClothAsset::FCollisionSources::FCollisionSources(USkinnedMeshComponent * InOwnerComponent=nullptr,bool bInCollideWithEnvironment=false)
```

[Разбор связанной реализации](symbols-0116.md#sym-115146)

<a id="sym-115168"></a>

## UE::Chaos::ClothAsset::FCollisionSources::~FCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 21 · prototype

```
UE::Chaos::ClothAsset::FCollisionSources::~FCollisionSources()
```

[Разбор связанной реализации](symbols-0116.md#sym-115147)

<a id="sym-115169"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Add

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 23 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::Add(USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset,bool bUseSphylsOnly=false)
```

[Разбор связанной реализации](symbols-0116.md#sym-115148)

<a id="sym-115170"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Remove

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 25 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::Remove(const USkinnedMeshComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0116.md#sym-115150)

<a id="sym-115171"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Remove

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 27 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::Remove(const USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset)
```

[Разбор связанной реализации](symbols-0116.md#sym-115152)

<a id="sym-115172"></a>

## UE::Chaos::ClothAsset::FCollisionSources::AddExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 29 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::AddExternalCollisions(const FClothCollisionData & InExternalCollisions)
```

[Разбор связанной реализации](symbols-0116.md#sym-115154)

<a id="sym-115173"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ClearExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 31 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::ClearExternalCollisions()
```

[Разбор связанной реализации](symbols-0116.md#sym-115155)

<a id="sym-115174"></a>

## UE::Chaos::ClothAsset::FCollisionSources::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 33 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::Reset()
```

[Разбор связанной реализации](symbols-0116.md#sym-115156)

<a id="sym-115175"></a>

## UE::Chaos::ClothAsset::FCollisionSources::SetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 35 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::SetOwnerComponent(USkinnedMeshComponent * InOwnerComponent)
```

[Разбор связанной реализации](symbols-0116.md#sym-115157)

<a id="sym-115176"></a>

## UE::Chaos::ClothAsset::FCollisionSources::GetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 37 · function

```
USkinnedMeshComponent * UE::Chaos::ClothAsset::FCollisionSources::GetOwnerComponent() const
```

Возвращает результат OwnerComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает OwnerComponent.Get()
```

<a id="sym-115177"></a>

## UE::Chaos::ClothAsset::FCollisionSources::SetCollideWithEnvironment

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 42 · function

```
void UE::Chaos::ClothAsset::FCollisionSources::SetCollideWithEnvironment(bool bCollide)
```

Выполняет присваивание bCollideWithEnvironment из bCollide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в bCollideWithEnvironment значение bCollide
```

<a id="sym-115178"></a>

## UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::FCollisionSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 62 · prototype

```
UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::FCollisionSource(USkinnedMeshComponent * InSourceComponent,const UPhysicsAsset * InSourcePhysicsAsset,bool bInUseSphylsOnly)
```

[Разбор связанной реализации](symbols-0116.md#sym-115165)

<a id="sym-115179"></a>

## UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::ExtractCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 67 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::FCollisionSource::ExtractCollisionData(const USkinnedMeshComponent & InOwnerComponent,FClothCollisionData & CollisionData)
```

[Разбор связанной реализации](symbols-0116.md#sym-115166)

<a id="sym-115180"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ExtractSkinnedMeshCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 70 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::ExtractSkinnedMeshCollisionData(FClothCollisionData & CollisionData)
```

[Разбор связанной реализации](symbols-0116.md#sym-115158)

<a id="sym-115181"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ExtractEnvironmentalCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 71 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::ExtractEnvironmentalCollisionData(FClothCollisionData & CollisionData)
```

[Разбор связанной реализации](symbols-0116.md#sym-115162)

<a id="sym-115182"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ExtractExternalCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 72 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::ExtractExternalCollisionData(FClothCollisionData & CollisionData)
```

[Разбор связанной реализации](symbols-0116.md#sym-115163)

<a id="sym-115183"></a>

## UE::Chaos::ClothAsset::FCollisionSources::IsCollisionDataUpToDate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 73 · prototype

```
bool UE::Chaos::ClothAsset::FCollisionSources::IsCollisionDataUpToDate(int32 InVersion) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115159)

<a id="sym-115184"></a>

## UE::Chaos::ClothAsset::FCollisionSources::MarkCollisionDataUpToDate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 74 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::MarkCollisionDataUpToDate(int32 InVersion)
```

[Разбор связанной реализации](symbols-0116.md#sym-115160)

<a id="sym-115185"></a>

## UE::Chaos::ClothAsset::FCollisionSources::ResolveWeakComponentPtrs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 75 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSources::ResolveWeakComponentPtrs()
```

[Разбор связанной реализации](symbols-0116.md#sym-115161)

<a id="sym-115186"></a>

## UE::Chaos::ClothAsset::FCollisionSourcesProxy::FCollisionSourcesProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 92 · function

```
UE::Chaos::ClothAsset::FCollisionSourcesProxy::FCollisionSourcesProxy(FCollisionSources & InCollisionSources)
```

AST · строки 92–92

```
92 Инициализирует — : CollisionSources(InCollisionSources)
92 Пустое тело функции.
```

<a id="sym-115187"></a>

## UE::Chaos::ClothAsset::FCollisionSourcesProxy::GetCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 94 · function

```
const FClothCollisionData & UE::Chaos::ClothAsset::FCollisionSourcesProxy::GetCollisionData() const
```

Границы Ctags · строки 94–94

```
94 Возвращает CollisionData
```

<a id="sym-115188"></a>

## UE::Chaos::ClothAsset::FCollisionSourcesProxy::ExtractCollisionData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/CollisionSources.h, строка 96 · prototype

```
void UE::Chaos::ClothAsset::FCollisionSourcesProxy::ExtractCollisionData()
```

[Разбор связанной реализации](symbols-0116.md#sym-115164)

<a id="sym-115189"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(EClothAssetAsyncProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-115190"></a>

## UChaosClothAsset::UChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 45 · prototype

```
UE_API UChaosClothAsset::UChaosClothAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0115.md#sym-114611)

<a id="sym-115191"></a>

## UChaosClothAsset::UChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 46 · prototype

```
UE_API UChaosClothAsset::UChaosClothAsset(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0115.md#sym-114612)

<a id="sym-115192"></a>

## UChaosClothAsset::~UChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 47 · prototype

```
UE_API UChaosClothAsset::~UChaosClothAsset()
```

[Разбор связанной реализации](symbols-0115.md#sym-114613)

<a id="sym-115193"></a>

## UChaosClothAsset::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 50 · prototype

```
UE_API void UChaosClothAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0115.md#sym-114614)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-115194"></a>

## UChaosClothAsset::PostLoad

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 51 · prototype

```
UE_API void UChaosClothAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0115.md#sym-114615)

<a id="sym-115195"></a>

## UChaosClothAsset::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 53 · prototype

```
UE_API void UChaosClothAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114616)

<a id="sym-115196"></a>

## UChaosClothAsset::GetPhysicsAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 58 · function

```
UPhysicsAsset * UChaosClothAsset::GetPhysicsAsset() const
```

AST · строки 58–58

```
58 Возвращает PhysicsAsset
```

<a id="sym-115197"></a>

## UChaosClothAsset::GetSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 59 · function

```
USkeleton * UChaosClothAsset::GetSkeleton()
```

AST · строки 59–59

```
59 Возвращает Skeleton
```

<a id="sym-115198"></a>

## UChaosClothAsset::GetSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 60 · function

```
const USkeleton * UChaosClothAsset::GetSkeleton() const
```

AST · строки 60–60

```
60 Возвращает Skeleton
```

<a id="sym-115199"></a>

## UChaosClothAsset::SetSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 61 · function

```
void UChaosClothAsset::SetSkeleton(USkeleton * InSkeleton)
```

Выполняет присваивание Skeleton из InSkeleton. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в Skeleton значение InSkeleton
```

<a id="sym-115200"></a>

## UChaosClothAsset::BuildLODModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 65 · prototype

```
UE_API void UChaosClothAsset::BuildLODModel(FSkeletalMeshRenderData & RenderData,const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114630)

Комментарий исходника

```
Build a LOD model for the targeted platform.
```

<a id="sym-115201"></a>

## UChaosClothAsset::BuildDerivedDataKey

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 66 · prototype

```
UE_API FString UChaosClothAsset::BuildDerivedDataKey(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0115.md#sym-114631)

<a id="sym-115202"></a>

## UChaosClothAsset::GetDerivedDataPrefix

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 67 · function

```
const TCHAR * UChaosClothAsset::GetDerivedDataPrefix() const
```

Возвращает результат TEXT с аргументами "CHAOSCLOTH". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TEXT("CHAOSCLOTH")
```

<a id="sym-115203"></a>

## UChaosClothAsset::GetDerivedDataVersion

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 71 · prototype

```
UE_API const TCHAR * UChaosClothAsset::GetDerivedDataVersion() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114627)

<a id="sym-115204"></a>

## UChaosClothAsset::PrepareMeshModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 72 · prototype

```
UE_API void UChaosClothAsset::PrepareMeshModel()
```

[Разбор связанной реализации](symbols-0115.md#sym-114629)

<a id="sym-115205"></a>

## UChaosClothAsset::GetImportedModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 75 · function

```
FSkeletalMeshModel * UChaosClothAsset::GetImportedModel() const
```

AST · строки 75–79

```
77 Вызывает WaitUntilAsyncPropertyReleased(EClothAssetAsyncProperties::ImportedModel)
78 Возвращает MeshModel.Get()
```

<a id="sym-115206"></a>

## UChaosClothAsset::GetClothCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 84 · function

```
TArray<TSharedRef<const FManagedArrayCollection>> & UChaosClothAsset::GetClothCollections()
```

Возвращает результат GetClothCollectionsInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–87

```
86 Возвращает GetClothCollectionsInternal()
```

<a id="sym-115207"></a>

## UChaosClothAsset::GetClothCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 90 · function

```
const TArray<TSharedRef<const FManagedArrayCollection>> & UChaosClothAsset::GetClothCollections() const
```

Границы Ctags с фрагментами · строки 90–96

```
92 Вызывает WaitUntilAsyncPropertyReleased(EClothAssetAsyncProperties::ClothCollection, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
93 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ClothCollections;
95 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-115208"></a>

## UChaosClothAsset::SetClothCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 103 · prototype

```
UE_API void UChaosClothAsset::SetClothCollections(TArray<TSharedRef<const FManagedArrayCollection>> && InClothCollections,bool bReregisterComponents=false)
```

[Разбор связанной реализации](symbols-0115.md#sym-114622)

Комментарий исходника

```
Set new Cloth Collections for this Cloth Asset.
@param InClothCollections The source managed array collections to set to the asset.
@param bReregisterComponents Whether to reregister all components using this asset. This is the safe way to hard reset all simulations.
```

<a id="sym-115209"></a>

## UChaosClothAsset::Build

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 112 · prototype

```
UE_API void UChaosClothAsset::Build(const TArray<TSharedRef<const FManagedArrayCollection>> & InClothCollections,TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache=nullptr,FText * ErrorText=nullptr,FText * VerboseText=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114623)

Комментарий исходника

```
Rebuild this asset from the specified managed array collection data.
@param InClothCollections The source managed array collections to build/rebuild the asset with.
@param InOutTransitionCache The LOD transition cache to speed up the build process, if available.
@param ErrorText The headline error text if any error occurs, an empty text otherwise.
@param VerboseText The verbose description of the error if any.
```

<a id="sym-115210"></a>

## UChaosClothAsset::Build

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 119 · prototype

```
UE_API void UChaosClothAsset::Build(TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114624)

<a id="sym-115211"></a>

## UChaosClothAsset::CopySimMeshToRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 127 · prototype

```
UE_API void UChaosClothAsset::CopySimMeshToRenderMesh(UMaterialInterface * Material=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114636)

Комментарий исходника

```
Copy the draped simulation mesh patterns into the render mesh data.
This is useful to visualize the simulation mesh, or when the simulation mesh can be used for both simulation and rendering.
@param Material The material used to render. If none is specified the default debug cloth material will be used.
```

<a id="sym-115212"></a>

## UChaosClothAsset::SetPhysicsAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 130 · prototype

```
UE_API void UChaosClothAsset::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114633)

Комментарий исходника

```
Set the physics asset for this cloth.
```

<a id="sym-115213"></a>

## UChaosClothAsset::UpdateSkeletonFromCollection

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 133 · prototype

```
UE_API void UChaosClothAsset::UpdateSkeletonFromCollection(bool bRebuildModels)
```

[Разбор связанной реализации](symbols-0115.md#sym-114635)

<a id="sym-115214"></a>

## UChaosClothAsset::SetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 136 · prototype

```
UE_API void UChaosClothAsset::SetReferenceSkeleton(const FReferenceSkeleton * ReferenceSkeleton,bool bRebuildModels,bool bRebindMeshes)
```

[Разбор связанной реализации](symbols-0115.md#sym-114634)

<a id="sym-115215"></a>

## UChaosClothAsset::OnLodStrippingQualityLevelChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 139 · function

```
void UChaosClothAsset::OnLodStrippingQualityLevelChanged(IConsoleVariable *)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-115216"></a>

## UChaosClothAsset::SetDataflowTerminal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 146 · function

```
void UChaosClothAsset::SetDataflowTerminal(const FString & InDataflowTerminal)
```

AST с фрагментами · строки 146–151

```
148 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DataflowInstance.SetDataflowTerminal(FName(*InDataflowTerminal));
150 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-115217"></a>

## UChaosClothAsset::GetDataflowTerminal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 155 · function

```
FString UChaosClothAsset::GetDataflowTerminal() const
```

AST с фрагментами · строки 155–160

```
157 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DataflowInstance.GetDataflowTerminal().ToString();
159 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-115218"></a>

## UChaosClothAsset::GetClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 164 · function

```
TSharedPtr<const FChaosClothSimulationModel> UChaosClothAsset::GetClothSimulationModel(int32=0) const
```

AST · строки 164–167

```
166 Возвращает ClothSimulationModel
```

<a id="sym-115219"></a>

## UChaosClothAsset::HasValidClothSimulationModels

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 168 · prototype

```
UE_API bool UChaosClothAsset::HasValidClothSimulationModels() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114632)

<a id="sym-115220"></a>

## UChaosClothAsset::GetNumClothSimulationModels

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 169 · function

```
int32 UChaosClothAsset::GetNumClothSimulationModels() const
```

AST · строки 169–172

```
171 Возвращает ClothSimulationModel.IsValid() ? 1 : 0
```

<a id="sym-115221"></a>

## UChaosClothAsset::GetClothSimulationModelName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 173 · function

```
FName UChaosClothAsset::GetClothSimulationModelName(int32) const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает GetFName()
```

<a id="sym-115222"></a>

## UChaosClothAsset::GetCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 177 · function

```
const TArray<TSharedRef<const FManagedArrayCollection>> & UChaosClothAsset::GetCollections(int32) const
```

Возвращает результат GetClothCollections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–180

```
179 Возвращает GetClothCollections()
```

<a id="sym-115223"></a>

## UChaosClothAsset::GetPhysicsAssetForModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 181 · function

```
const UPhysicsAsset * UChaosClothAsset::GetPhysicsAssetForModel(int32) const
```

AST · строки 181–184

```
183 Возвращает PhysicsAsset
```

<a id="sym-115224"></a>

## UChaosClothAsset::CacheDerivedData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 187 · prototype

```
UE_API void UChaosClothAsset::CacheDerivedData(FSkinnedAssetCompilationContext * Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114628)

Комментарий исходника

```
Load render data from DDC if the data is cached, otherwise generate render data and save into DDC
```

<a id="sym-115225"></a>

## UChaosClothAsset::CreatePreviewAssetCopy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 188 · prototype

```
UE_API UChaosClothAssetBase * UChaosClothAsset::CreatePreviewAssetCopy(UObject * Outer,EObjectFlags Flags) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114637)

<a id="sym-115226"></a>

## UChaosClothAsset::SetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 191 · function

```
void UChaosClothAsset::SetReferenceSkeleton(const FReferenceSkeleton * ReferenceSkeleton)
```

Передаёт управление Super::SetReferenceSkeleton с аргументами ReferenceSkeleton. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Super::SetReferenceSkeleton(ReferenceSkeleton)
```

<a id="sym-115227"></a>

## UChaosClothAsset::GetAssetGuid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 195 · function

```
FGuid UChaosClothAsset::GetAssetGuid(int32) const
```

AST · строки 195–198

```
197 Возвращает AssetGuid
```

<a id="sym-115228"></a>

## UChaosClothAsset::BeginBuildInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 205 · prototype

```
UE_API void UChaosClothAsset::BeginBuildInternal(FSkinnedAssetBuildContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114618)

Комментарий исходника

```
Initial step for the building process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-115229"></a>

## UChaosClothAsset::ExecuteBuildInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 207 · prototype

```
UE_API void UChaosClothAsset::ExecuteBuildInternal(FSkinnedAssetBuildContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114617)

Комментарий исходника

```
Thread-safe part. USkinnedAsset Interface.
```

<a id="sym-115230"></a>

## UChaosClothAsset::FinishBuildInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 209 · prototype

```
UE_API void UChaosClothAsset::FinishBuildInternal(FSkinnedAssetBuildContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114619)

Комментарий исходника

```
Complete the building process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-115231"></a>

## UChaosClothAsset::BeginPostLoadAssetImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 210 · prototype

```
void UChaosClothAsset::BeginPostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114620)

<a id="sym-115232"></a>

## UChaosClothAsset::ExecutePostLoadAssetImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 211 · prototype

```
void UChaosClothAsset::ExecutePostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114621)

<a id="sym-115233"></a>

## UChaosClothAsset::GetAsyncPropertyName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 214 · prototype

```
UE_API FString UChaosClothAsset::GetAsyncPropertyName(uint64 Property) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114626)

Комментарий исходника

```
Convert async property from enum value to string.
```

<a id="sym-115234"></a>

## UChaosClothAsset::BuildClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 218 · prototype

```
UE_API void UChaosClothAsset::BuildClothSimulationModel(TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114625)

Комментарий исходника

```
Build the clothing simulation meshes from the Cloth Collection.
```

<a id="sym-115235"></a>

## UChaosClothAsset::GetClothCollectionsInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAsset.h, строка 221 · function

```
TArray<TSharedRef<const FManagedArrayCollection>> & UChaosClothAsset::GetClothCollectionsInternal()
```

Границы Ctags с фрагментами · строки 221–227

```
223 Вызывает WaitUntilAsyncPropertyReleased(EClothAssetAsyncProperties::ClothCollection)
224 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ClothCollections;
226 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-115236"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(EChaosClothAssetBaseAsyncProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-115237"></a>

## UChaosClothAssetBase::UChaosClothAssetBase

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 55 · prototype

```
UE_API UChaosClothAssetBase::UChaosClothAssetBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0115.md#sym-114640)

<a id="sym-115238"></a>

## UChaosClothAssetBase::HasValidClothSimulationModels

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 59 · prototype

```
bool UChaosClothAssetBase::HasValidClothSimulationModels() const
```

Явное объявление · строки 59–59

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115239"></a>

## UChaosClothAssetBase::GetNumClothSimulationModels

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 63 · prototype

```
int32 UChaosClothAssetBase::GetNumClothSimulationModels() const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115240"></a>

## UChaosClothAssetBase::GetClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 67 · prototype

```
TSharedPtr<const FChaosClothSimulationModel> UChaosClothAssetBase::GetClothSimulationModel(int32 ModelIndex) const
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115241"></a>

## UChaosClothAssetBase::GetClothSimulationModelName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 71 · prototype

```
FName UChaosClothAssetBase::GetClothSimulationModelName(int32 ModelIndex) const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115242"></a>

## UChaosClothAssetBase::GetCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 75 · prototype

```
const TArray<TSharedRef<const FManagedArrayCollection>> & UChaosClothAssetBase::GetCollections(int32 ModelIndex) const
```

Явное объявление · строки 75–75

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115243"></a>

## UChaosClothAssetBase::GetPhysicsAssetForModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 79 · prototype

```
const UPhysicsAsset * UChaosClothAssetBase::GetPhysicsAssetForModel(int32 ModelIndex) const
```

Явное объявление · строки 79–79

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115244"></a>

## UChaosClothAssetBase::GetAssetGuid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 83 · prototype

```
FGuid UChaosClothAssetBase::GetAssetGuid(int32 ModelIndex) const
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115245"></a>

## UChaosClothAssetBase::CacheDerivedData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 88 · prototype

```
UE_API void UChaosClothAssetBase::CacheDerivedData(FSkinnedAssetCompilationContext * Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114694)

Комментарий исходника

```
Load the running-platform render data from the DDC if cached, otherwise leave the render data untouched for the caller to rebuild.
```

<a id="sym-115246"></a>

## UChaosClothAssetBase::CreatePreviewAssetCopy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 96 · function

```
UChaosClothAssetBase * UChaosClothAssetBase::CreatePreviewAssetCopy(UObject * Outer,EObjectFlags Flags) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 96–96

```
96 Возвращает nullptr
```

<a id="sym-115247"></a>

## UChaosClothAssetBase::CreateSimModelPreviewAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 108 · prototype

```
UE_API UChaosClothAssetBase * UChaosClothAssetBase::CreateSimModelPreviewAsset(const UChaosClothAssetBase & SourceAsset,UObject * Outer,EObjectFlags Flags,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0115.md#sym-114705)

Комментарий исходника

```
Create a transient asset with render data built from the source asset's simulation models.
Used for preview rendering when an asset has no render data, or for rendering the
sim model specifically (e.g. Cloth3DSimView).
@param SourceAsset Asset to read simulation models from.
@param Outer The outer object for the preview asset.
@param Flags Object flags for the preview asset.
@param Material Material to apply. Use FClothEngineTools::GetSimPreviewMaterial() for the default.
@return A transient asset, or nullptr if the source has no valid simulation models.
```

<a id="sym-115248"></a>

## UChaosClothAssetBase::SetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 116 · prototype

```
UE_API void UChaosClothAssetBase::SetReferenceSkeleton(const FReferenceSkeleton * ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-0115.md#sym-114641)

Комментарий исходника

```
Set the specified reference skeleton or a default reference skeleton with a simple root if ReferenceSkeleton is nullptr.
```

<a id="sym-115249"></a>

## UChaosClothAssetBase::CreateDataflowContent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 120 · prototype

```
UE_API TObjectPtr<UDataflowBaseContent> UChaosClothAssetBase::CreateDataflowContent()
```

[Разбор связанной реализации](symbols-0115.md#sym-114642)

Комментарий исходника

```
~ Begin IDataflowContentOwner interface
```

<a id="sym-115250"></a>

## UChaosClothAssetBase::WriteDataflowContent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 121 · prototype

```
UE_API void UChaosClothAssetBase::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114643)

<a id="sym-115251"></a>

## UChaosClothAssetBase::ReadDataflowContent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 122 · prototype

```
UE_API void UChaosClothAssetBase::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114644)

<a id="sym-115252"></a>

## UChaosClothAssetBase::GetDataflowInstance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 126 · prototype

```
UE_API const FDataflowInstance & UChaosClothAssetBase::GetDataflowInstance() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114649)

Комментарий исходника

```
~ Begin IDataflowInstanceInterface interface
```

<a id="sym-115253"></a>

## UChaosClothAssetBase::GetDataflowInstance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 127 · prototype

```
UE_API FDataflowInstance & UChaosClothAssetBase::GetDataflowInstance()
```

[Разбор связанной реализации](symbols-0115.md#sym-114650)

<a id="sym-115254"></a>

## UChaosClothAssetBase::BeginDestroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 131 · prototype

```
UE_API void UChaosClothAssetBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114651)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-115255"></a>

## UChaosClothAssetBase::IsReadyForFinishDestroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 132 · prototype

```
UE_API bool UChaosClothAssetBase::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114652)

<a id="sym-115256"></a>

## UChaosClothAssetBase::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 133 · prototype

```
UE_API void UChaosClothAssetBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0115.md#sym-114653)

<a id="sym-115257"></a>

## UChaosClothAssetBase::PostLoad

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 134 · prototype

```
UE_API void UChaosClothAssetBase::PostLoad()
```

[Разбор связанной реализации](symbols-0115.md#sym-114656)

<a id="sym-115258"></a>

## UChaosClothAssetBase::PostInitProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 135 · prototype

```
UE_API void UChaosClothAssetBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0115.md#sym-114657)

<a id="sym-115259"></a>

## UChaosClothAssetBase::GetAssetRegistryTags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 136 · prototype

```
UE_API void UChaosClothAssetBase::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114658)

<a id="sym-115260"></a>

## UChaosClothAssetBase::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 138 · prototype

```
UE_API void UChaosClothAssetBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114659)

<a id="sym-115261"></a>

## UChaosClothAssetBase::BeginCacheForCookedPlatformData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 139 · prototype

```
UE_API void UChaosClothAssetBase::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0115.md#sym-114701)

<a id="sym-115262"></a>

## UChaosClothAssetBase::IsCachedCookedPlatformDataLoaded

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 140 · prototype

```
UE_API bool UChaosClothAssetBase::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0115.md#sym-114702)

<a id="sym-115263"></a>

## UChaosClothAssetBase::ClearAllCachedCookedPlatformData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 141 · prototype

```
UE_API void UChaosClothAssetBase::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0115.md#sym-114703)

<a id="sym-115264"></a>

## UChaosClothAssetBase::GetResourceSizeEx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 143 · prototype

```
UE_API void UChaosClothAssetBase::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0115.md#sym-114660)

<a id="sym-115265"></a>

## UChaosClothAssetBase::GetRefSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 147 · prototype

```
UE_API FReferenceSkeleton & UChaosClothAssetBase::GetRefSkeleton()
```

[Разбор связанной реализации](symbols-0115.md#sym-114663)

Комментарий исходника

```
~ Begin USkinnedAsset interface
```

<a id="sym-115266"></a>

## UChaosClothAssetBase::GetRefSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 148 · prototype

```
UE_API const FReferenceSkeleton & UChaosClothAssetBase::GetRefSkeleton() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114664)

<a id="sym-115267"></a>

## UChaosClothAssetBase::GetLODInfo

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 149 · prototype

```
UE_API FSkeletalMeshLODInfo * UChaosClothAssetBase::GetLODInfo(int32 Index)
```

[Разбор связанной реализации](symbols-0115.md#sym-114661)

<a id="sym-115268"></a>

## UChaosClothAssetBase::GetLODInfo

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 150 · prototype

```
UE_API const FSkeletalMeshLODInfo * UChaosClothAssetBase::GetLODInfo(int32 Index) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114662)

<a id="sym-115269"></a>

## UChaosClothAssetBase::GetShadowPhysicsAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 152 · function

```
class:UPhysicsAsset * UChaosClothAssetBase::GetShadowPhysicsAsset() const
```

AST · строки 152–155

```
154 Возвращает ShadowPhysicsAsset
```

<a id="sym-115270"></a>

## UChaosClothAssetBase::GetComposedRefPoseMatrix

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 156 · function

```
FMatrix UChaosClothAssetBase::GetComposedRefPoseMatrix(FName BoneName) const
```

AST · строки 156–159

```
158 Возвращает FMatrix::Identity
```

<a id="sym-115271"></a>

## UChaosClothAssetBase::GetComposedRefPoseMatrix

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 160 · function

```
FMatrix UChaosClothAssetBase::GetComposedRefPoseMatrix(int32 BoneIndex) const
```

AST · строки 160–163

```
162 Возвращает FMatrix::Identity
```

<a id="sym-115272"></a>

## UChaosClothAssetBase::GetUVChannelData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 164 · prototype

```
UE_API const FMeshUVChannelInfo * UChaosClothAssetBase::GetUVChannelData(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114668)

<a id="sym-115273"></a>

## UChaosClothAssetBase::GetSupportRayTracing

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 165 · function

```
bool UChaosClothAssetBase::GetSupportRayTracing() const
```

AST · строки 165–168

```
167 Возвращает bSupportRayTracing
```

<a id="sym-115274"></a>

## UChaosClothAssetBase::GetRayTracingMinLOD

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 169 · function

```
int32 UChaosClothAssetBase::GetRayTracingMinLOD() const
```

AST · строки 169–172

```
171 Возвращает RayTracingMinLOD
```

<a id="sym-115275"></a>

## UChaosClothAssetBase::GetRefBasesInvMatrix

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 173 · function

```
TArray<FMatrix44f> & UChaosClothAssetBase::GetRefBasesInvMatrix()
```

Границы Ctags · строки 173–176

```
175 Возвращает RefBasesInvMatrix
```

<a id="sym-115276"></a>

## UChaosClothAssetBase::GetRefBasesInvMatrix

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 177 · function

```
const TArray<FMatrix44f> & UChaosClothAssetBase::GetRefBasesInvMatrix() const
```

Границы Ctags · строки 177–180

```
179 Возвращает RefBasesInvMatrix
```

<a id="sym-115277"></a>

## UChaosClothAssetBase::GetLODInfoArray

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 181 · function

```
TArray<FSkeletalMeshLODInfo> & UChaosClothAssetBase::GetLODInfoArray()
```

Границы Ctags · строки 181–184

```
183 Возвращает LODInfo
```

<a id="sym-115278"></a>

## UChaosClothAssetBase::GetLODInfoArray

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 185 · function

```
const TArray<FSkeletalMeshLODInfo> & UChaosClothAssetBase::GetLODInfoArray() const
```

Границы Ctags · строки 185–188

```
187 Возвращает LODInfo
```

<a id="sym-115279"></a>

## UChaosClothAssetBase::GetResourceForRendering

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 189 · prototype

```
UE_API FSkeletalMeshRenderData * UChaosClothAssetBase::GetResourceForRendering() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114665)

<a id="sym-115280"></a>

## UChaosClothAssetBase::GetDefaultMinLod

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 190 · function

```
int32 UChaosClothAssetBase::GetDefaultMinLod() const
```

AST · строки 190–193

```
192 Возвращает 0
```

<a id="sym-115281"></a>

## UChaosClothAssetBase::GetMinLod

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 194 · function

```
const FPerPlatformInt & UChaosClothAssetBase::GetMinLod() const
```

Границы Ctags · строки 194–197

```
196 Возвращает MinLod
```

<a id="sym-115282"></a>

## UChaosClothAssetBase::GetMaterials

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 198 · function

```
TArray<FSkeletalMaterial> & UChaosClothAssetBase::GetMaterials()
```

Границы Ctags · строки 198–201

```
200 Возвращает Materials
```

<a id="sym-115283"></a>

## UChaosClothAssetBase::GetMaterials

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 202 · function

```
const TArray<FSkeletalMaterial> & UChaosClothAssetBase::GetMaterials() const
```

Границы Ctags · строки 202–205

```
204 Возвращает Materials
```

<a id="sym-115284"></a>

## UChaosClothAssetBase::IsMaterialUsed

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 206 · function

```
bool UChaosClothAssetBase::IsMaterialUsed(int32 MaterialIndex) const
```

Возвращает результат Materials.IsValidIndex с аргументами MaterialIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Materials.IsValidIndex(MaterialIndex)
```

<a id="sym-115285"></a>

## UChaosClothAssetBase::GetLODNum

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 210 · function

```
int32 UChaosClothAssetBase::GetLODNum() const
```

Возвращает результат LODInfo.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает LODInfo.Num()
```

<a id="sym-115286"></a>

## UChaosClothAssetBase::GetBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 214 · function

```
FBoxSphereBounds UChaosClothAssetBase::GetBounds() const
```

AST · строки 214–217

```
216 Возвращает Bounds
```

<a id="sym-115287"></a>

## UChaosClothAssetBase::GetActiveSocketList

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 218 · function

```
TArray<class USkeletalMeshSocket * > UChaosClothAssetBase::GetActiveSocketList() const
```

AST · строки 218–221

```
220 Возвращает TArray<class USkeletalMeshSocket*>()
```

<a id="sym-115288"></a>

## UChaosClothAssetBase::FindSocket

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 222 · function

```
USkeletalMeshSocket * UChaosClothAssetBase::FindSocket(FName InSocketName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 222–225

```
224 Возвращает nullptr
```

<a id="sym-115289"></a>

## UChaosClothAssetBase::FindSocketInfo

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 226 · function

```
USkeletalMeshSocket * UChaosClothAssetBase::FindSocketInfo(FName InSocketName,FTransform & OutTransform,int32 & OutBoneIndex,int32 & OutIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 226–229

```
228 Возвращает nullptr
```

<a id="sym-115290"></a>

## UChaosClothAssetBase::GetDefaultMeshDeformer

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 230 · function

```
UMeshDeformer * UChaosClothAssetBase::GetDefaultMeshDeformer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 230–233

```
232 Возвращает nullptr
```

<a id="sym-115291"></a>

## UChaosClothAssetBase::GetTargetMeshDeformers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 234 · function

```
UMeshDeformerCollection * UChaosClothAssetBase::GetTargetMeshDeformers() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–237

```
236 Возвращает nullptr
```

<a id="sym-115292"></a>

## UChaosClothAssetBase::HasHalfEdgeBuffer

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 238 · function

```
bool UChaosClothAssetBase::HasHalfEdgeBuffer(int32 LODIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–241

```
240 Возвращает false
```

<a id="sym-115293"></a>

## UChaosClothAssetBase::GetOverlayMaterial

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 245 · prototype

```
UE_API class UMaterialInterface * UChaosClothAssetBase::GetOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114666)

Комментарий исходника

```
Get the default overlay material used by this mesh
```

<a id="sym-115294"></a>

## UChaosClothAssetBase::GetOverlayMaterialMaxDrawDistance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 248 · prototype

```
UE_API float UChaosClothAssetBase::GetOverlayMaterialMaxDrawDistance() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114667)

Комментарий исходника

```
Get the default overlay material max draw distance used by this mesh
```

<a id="sym-115295"></a>

## UChaosClothAssetBase::IsValidLODIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 249 · function

```
bool UChaosClothAssetBase::IsValidLODIndex(int32 Index) const
```

Возвращает результат LODInfo.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает LODInfo.IsValidIndex(Index)
```

<a id="sym-115296"></a>

## UChaosClothAssetBase::GetMinLodIdx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 253 · prototype

```
UE_API int32 UChaosClothAssetBase::GetMinLodIdx(bool bForceLowestLODIdx=false) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114669)

<a id="sym-115297"></a>

## UChaosClothAssetBase::NeedCPUData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 254 · function

```
bool UChaosClothAssetBase::NeedCPUData(int32 LODIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–257

```
256 Возвращает false
```

<a id="sym-115298"></a>

## UChaosClothAssetBase::GetHasVertexColors

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 258 · prototype

```
UE_API bool UChaosClothAssetBase::GetHasVertexColors() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114670)

<a id="sym-115299"></a>

## UChaosClothAssetBase::GetPlatformMinLODIdx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 259 · prototype

```
UE_API int32 UChaosClothAssetBase::GetPlatformMinLODIdx(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114671)

<a id="sym-115300"></a>

## UChaosClothAssetBase::GetDisableBelowMinLodStripping

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 260 · function

```
const FPerPlatformBool & UChaosClothAssetBase::GetDisableBelowMinLodStripping() const
```

Границы Ctags · строки 260–263

```
262 Возвращает DisableBelowMinLodStripping
```

<a id="sym-115301"></a>

## UChaosClothAssetBase::IsMinLodQualityLevelEnable

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 264 · prototype

```
UE_API bool UChaosClothAssetBase::IsMinLodQualityLevelEnable() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114672)

<a id="sym-115302"></a>

## UChaosClothAssetBase::GetEnableLODStreaming

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 267 · function

```
bool UChaosClothAssetBase::GetEnableLODStreaming(const class ITargetPlatform * TargetPlatform) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–270

```
269 Возвращает false
```

<a id="sym-115303"></a>

## UChaosClothAssetBase::GetMaxNumStreamedLODs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 271 · function

```
int32 UChaosClothAssetBase::GetMaxNumStreamedLODs(const class ITargetPlatform * TargetPlatform) const
```

AST · строки 271–274

```
273 Возвращает 0
```

<a id="sym-115304"></a>

## UChaosClothAssetBase::GetMaxNumOptionalLODs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 275 · function

```
int32 UChaosClothAssetBase::GetMaxNumOptionalLODs(const ITargetPlatform * TargetPlatform) const
```

AST · строки 275–278

```
277 Возвращает 0
```

<a id="sym-115305"></a>

## UChaosClothAssetBase::GetImportedModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 282 · function

```
FSkeletalMeshModel * UChaosClothAssetBase::GetImportedModel() const
```

Возвращает результат MeshModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает MeshModel.Get()
```

<a id="sym-115306"></a>

## UChaosClothAssetBase::GetQualityLevelMinLod

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 289 · function

```
const FPerQualityLevelInt & UChaosClothAssetBase::GetQualityLevelMinLod() const
```

Границы Ctags · строки 289–292

```
291 Возвращает MinQualityLevelLOD
```

<a id="sym-115307"></a>

## UChaosClothAssetBase::SetQualityLevelMinLod

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 293 · function

```
void UChaosClothAssetBase::SetQualityLevelMinLod(FPerQualityLevelInt InMinLod)
```

AST · строки 293–296

```
295 Записывает в MinQualityLevelLOD значение MoveTemp(InMinLod)
```

<a id="sym-115308"></a>

## UChaosClothAssetBase::SetOverlayMaterial

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 300 · prototype

```
UE_API void UChaosClothAssetBase::SetOverlayMaterial(class UMaterialInterface * NewOverlayMaterial)
```

[Разбор связанной реализации](symbols-0115.md#sym-114673)

Комментарий исходника

```
Change the default overlay material used by this mesh
```

<a id="sym-115309"></a>

## UChaosClothAssetBase::SetOverlayMaterialMaxDrawDistance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 303 · prototype

```
UE_API void UChaosClothAssetBase::SetOverlayMaterialMaxDrawDistance(float InMaxDrawDistance)
```

[Разбор связанной реализации](symbols-0115.md#sym-114674)

Комментарий исходника

```
Change the default overlay material max draw distance used by this mesh
```

<a id="sym-115310"></a>

## UChaosClothAssetBase::SetDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 309 · prototype

```
UE_API void UChaosClothAssetBase::SetDataflow(UDataflow * InDataflow)
```

[Разбор связанной реализации](symbols-0115.md#sym-114675)

Комментарий исходника

```
Set the Dataflow graph asset for this asset.
@param InDataflow The new dataflow asset.
```

<a id="sym-115311"></a>

## UChaosClothAssetBase::GetDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 312 · prototype

```
UE_API UDataflow * UChaosClothAssetBase::GetDataflow()
```

[Разбор связанной реализации](symbols-0115.md#sym-114676)

Комментарий исходника

```
Return the Dataflow graph asset associated to this asset if any.
```

<a id="sym-115312"></a>

## UChaosClothAssetBase::GetDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 315 · prototype

```
UE_API const UDataflow * UChaosClothAssetBase::GetDataflow() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114677)

Комментарий исходника

```
Return the Dataflow graph asset associated to this asset if any, const version.
```

<a id="sym-115313"></a>

## UChaosClothAssetBase::HasDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 322 · function

```
bool UChaosClothAssetBase::HasDataflow() const
```

AST · строки 322–325

```
324 Возвращает GetDataflow() != nullptr
```

<a id="sym-115314"></a>

## UChaosClothAssetBase::SetPreviewSceneSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 328 · prototype

```
UE_API void UChaosClothAssetBase::SetPreviewSceneSkeletalMesh(class USkeletalMesh * Mesh)
```

[Разбор связанной реализации](symbols-0115.md#sym-114683)

<a id="sym-115315"></a>

## UChaosClothAssetBase::GetPreviewSceneSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 329 · prototype

```
UE_API class USkeletalMesh * UChaosClothAssetBase::GetPreviewSceneSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114684)

<a id="sym-115316"></a>

## UChaosClothAssetBase::SetPreviewSceneAnimation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 331 · prototype

```
UE_API void UChaosClothAssetBase::SetPreviewSceneAnimation(class UAnimationAsset * Animation)
```

[Разбор связанной реализации](symbols-0115.md#sym-114685)

<a id="sym-115317"></a>

## UChaosClothAssetBase::GetPreviewSceneAnimation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 332 · prototype

```
UE_API class UAnimationAsset * UChaosClothAssetBase::GetPreviewSceneAnimation() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114686)

<a id="sym-115318"></a>

## UChaosClothAssetBase::GetAssetImportData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 334 · function

```
class:UAssetImportData * UChaosClothAssetBase::GetAssetImportData() const
```

AST · строки 334–337

```
336 Возвращает AssetImportData
```

<a id="sym-115319"></a>

## UChaosClothAssetBase::SetAssetImportData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 339 · function

```
void UChaosClothAssetBase::SetAssetImportData(class UAssetImportData * InAssetImportData)
```

Выполняет присваивание AssetImportData из InAssetImportData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в AssetImportData значение InAssetImportData
```

<a id="sym-115320"></a>

## UChaosClothAssetBase::GetAssetImportDataMemberName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 344 · function

```
FName UChaosClothAssetBase::GetAssetImportDataMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UChaosClothAssetBase, AssetImportData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает GET_MEMBER_NAME_CHECKED(UChaosClothAssetBase, AssetImportData)
```

<a id="sym-115321"></a>

## UChaosClothAssetBase::SetHasVertexColors

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 350 · prototype

```
UE_API void UChaosClothAssetBase::SetHasVertexColors(bool InbHasVertexColors)
```

[Разбор связанной реализации](symbols-0115.md#sym-114687)

<a id="sym-115322"></a>

## UChaosClothAssetBase::ExportToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 359 · prototype

```
UE_API bool UChaosClothAssetBase::ExportToSkeletalMesh(USkeletalMesh & SkeletalMesh) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114704)

Комментарий исходника

```
Export the graphical representation of this asset to a SkeletalMesh asset.
Includes skinning, but excludes all clothing simulation data since it isn't compatible with the Cloth Asset.
@param SkeletalMesh The empty skeletal mesh asset to be written to.
@return Whether the initialization of the skeletal mesh has succeeded or not.
```

<a id="sym-115323"></a>

## UChaosClothAssetBase::GetDerivedDataPrefix

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 365 · prototype

```
const TCHAR * UChaosClothAssetBase::GetDerivedDataPrefix() const
```

Явное объявление · строки 365–365

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115324"></a>

## UChaosClothAssetBase::GetDerivedDataVersion

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 369 · prototype

```
const TCHAR * UChaosClothAssetBase::GetDerivedDataVersion() const
```

Явное объявление · строки 369–369

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115325"></a>

## UChaosClothAssetBase::AppendBuildSettingsToDDCKey

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 373 · prototype

```
UE_API void UChaosClothAssetBase::AppendBuildSettingsToDDCKey(FString & InOutKeySuffix,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0115.md#sym-114693)

Комментарий исходника

```
Append build settings to a DDC key suffix: GPU bone limits, bone influences, LODInfo GUIDs.
```

<a id="sym-115326"></a>

## UChaosClothAssetBase::StoreDerivedData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 376 · prototype

```
UE_API void UChaosClothAssetBase::StoreDerivedData()
```

[Разбор связанной реализации](symbols-0115.md#sym-114695)

Комментарий исходника

```
Store the current running-platform render data to DDC and set the head DerivedDataKey.
```

<a id="sym-115327"></a>

## UChaosClothAssetBase::IsInitialBuildDone

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 379 · prototype

```
UE_API bool UChaosClothAssetBase::IsInitialBuildDone() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114697)

Комментарий исходника

```
True once the head render data carries a DerivedDataKey: set by Build->Store, DDC hit, or cooked-load.
```

<a id="sym-115328"></a>

## UChaosClothAssetBase::PrepareMeshModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 382 · prototype

```
UE_API void UChaosClothAssetBase::PrepareMeshModel()
```

[Разбор связанной реализации](symbols-0115.md#sym-114696)

Комментарий исходника

```
Prepare an empty FSkeletalMeshModel sized to the current head render data, used by BuildLODModel on a Cache miss.
```

<a id="sym-115329"></a>

## UChaosClothAssetBase::EstablishCookedHeadKey

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 385 · prototype

```
UE_API void UChaosClothAssetBase::EstablishCookedHeadKey()
```

[Разбор связанной реализации](symbols-0115.md#sym-114699)

Комментарий исходника

```
Maintain the cooked-load head invariant: head holds running-platform render data with matching DerivedDataKey.
```

<a id="sym-115330"></a>

## UChaosClothAssetBase::GetSerializeRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 388 · prototype

```
UE_API FSkeletalMeshRenderData * UChaosClothAssetBase::GetSerializeRenderData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0115.md#sym-114700)

Комментарий исходника

```
Cooked-save render data switch on Ar.CookingTarget(); builds the per-platform variant on miss.
```

<a id="sym-115331"></a>

## UChaosClothAssetBase::BeginPostLoadAssetImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 391 · function

```
void UChaosClothAssetBase::BeginPostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-115332"></a>

## UChaosClothAssetBase::ExecutePostLoadAssetImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 394 · function

```
void UChaosClothAssetBase::ExecutePostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-115333"></a>

## UChaosClothAssetBase::GetAsyncPropertyName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 398 · prototype

```
UE_API FString UChaosClothAssetBase::GetAsyncPropertyName(uint64 Property) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114688)

Комментарий исходника

```
Resolve the names of base-class async property bits (bits 0-31) for diagnostic logging.
```

<a id="sym-115334"></a>

## UChaosClothAssetBase::OnPropertyChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 401 · prototype

```
UE_API void UChaosClothAssetBase::OnPropertyChanged(const bool bReregisterComponents=false) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114706)

Комментарий исходника

```
Update all properties for components currently using this asset.
```

<a id="sym-115335"></a>

## UChaosClothAssetBase::OnAssetChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 404 · prototype

```
UE_API void UChaosClothAssetBase::OnAssetChanged(const bool bReregisterComponents=true) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114707)

Комментарий исходника

```
Update all components currently using this asset.
```

<a id="sym-115336"></a>

## UChaosClothAssetBase::ReregisterComponents

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 408 · prototype

```
UE_API void UChaosClothAssetBase::ReregisterComponents() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114708)

Комментарий исходника

```
Reregister all components using this asset to reset the simulation in case anything has changed.
```

<a id="sym-115337"></a>

## UChaosClothAssetBase::GetDependentComponents

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 411 · prototype

```
UE_API TArray<UActorComponent * > UChaosClothAssetBase::GetDependentComponents() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114709)

Комментарий исходника

```
Return all components currently using this asset.
```

<a id="sym-115338"></a>

## UChaosClothAssetBase::AcquireAsyncProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 415 · function

```
void UChaosClothAssetBase::AcquireAsyncProperty(const EnumType AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite)
```

AST · строки 415–419

```
417 Вызывает checkf((uint64)AsyncProperties <= (uint64)TNumericLimits<uint32>::Max(), TEXT("Cannot have more than 32 async properties per derived class."))
418 Вызывает Super::AcquireAsyncProperty((uint64)AsyncProperties << 32ull, LockType)
```

<a id="sym-115339"></a>

## UChaosClothAssetBase::ReleaseAsyncProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 423 · function

```
void UChaosClothAssetBase::ReleaseAsyncProperty(const EnumType AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite)
```

AST · строки 423–427

```
425 Вызывает checkf((uint64)AsyncProperties <= (uint64)TNumericLimits<uint32>::Max(), TEXT("Cannot have more than 32 async properties per derived class."))
426 Вызывает Super::ReleaseAsyncProperty((uint64)AsyncProperties << 32ull, LockType)
```

<a id="sym-115340"></a>

## UChaosClothAssetBase::WaitUntilAsyncPropertyReleased

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 434 · function

```
void UChaosClothAssetBase::WaitUntilAsyncPropertyReleased(const EnumType AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite) const
```

AST · строки 434–438

```
436 Вызывает checkf((uint64)AsyncProperties <= (uint64)TNumericLimits<uint32>::Max(), TEXT("Cannot have more than 32 async properties per derived class."))
437 Вызывает WaitUntilAsyncPropertyReleasedInternal((uint64)AsyncProperties << 32ull, LockType)
```

<a id="sym-115341"></a>

## UChaosClothAssetBase::SetResourceForRendering

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 441 · prototype

```
UE_API void UChaosClothAssetBase::SetResourceForRendering(TUniquePtr<FSkeletalMeshRenderData> && InSkeletalMeshRenderData)
```

[Разбор связанной реализации](symbols-0115.md#sym-114682)

Комментарий исходника

```
Set render data.
```

<a id="sym-115342"></a>

## UChaosClothAssetBase::InitResources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 444 · prototype

```
UE_API void UChaosClothAssetBase::InitResources()
```

[Разбор связанной реализации](symbols-0115.md#sym-114678)

Комментарий исходника

```
Initialize all render resources.
```

<a id="sym-115343"></a>

## UChaosClothAssetBase::ReleaseResources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 447 · prototype

```
UE_API void UChaosClothAssetBase::ReleaseResources()
```

[Разбор связанной реализации](symbols-0115.md#sym-114679)

Комментарий исходника

```
Safely release the render data.
```

<a id="sym-115344"></a>

## UChaosClothAssetBase::CalculateInvRefMatrices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 450 · prototype

```
UE_API void UChaosClothAssetBase::CalculateInvRefMatrices()
```

[Разбор связанной реализации](symbols-0115.md#sym-114680)

Комментарий исходника

```
Pre-calculate refpose-to-local transforms.
```

<a id="sym-115345"></a>

## UChaosClothAssetBase::CalculateBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 453 · prototype

```
UE_API void UChaosClothAssetBase::CalculateBounds()
```

[Разбор связанной реализации](symbols-0115.md#sym-114710)

Комментарий исходника

```
Calculate bounds from the render data's position vertex buffer.
```

<a id="sym-115346"></a>

## UChaosClothAssetBase::AcquireAsyncProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 530 · function

```
void UChaosClothAssetBase::AcquireAsyncProperty(const EChaosClothAssetBaseAsyncProperties AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType)
```

AST · строки 530–533

```
532 Вызывает Super::AcquireAsyncProperty((uint64)AsyncProperties, LockType)
```

<a id="sym-115347"></a>

## UChaosClothAssetBase::ReleaseAsyncProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 537 · function

```
void UChaosClothAssetBase::ReleaseAsyncProperty(const EChaosClothAssetBaseAsyncProperties AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType)
```

AST · строки 537–540

```
539 Вызывает Super::ReleaseAsyncProperty((uint64)AsyncProperties, LockType)
```

<a id="sym-115348"></a>

## UChaosClothAssetBase::WaitUntilAsyncPropertyReleased

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 544 · function

```
void UChaosClothAssetBase::WaitUntilAsyncPropertyReleased(const EChaosClothAssetBaseAsyncProperties AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType) const
```

AST · строки 544–547

```
546 Вызывает WaitUntilAsyncPropertyReleasedInternal((uint64)AsyncProperties, LockType)
```

<a id="sym-115349"></a>

## UChaosClothAssetBase::BeginPostLoadInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 550 · prototype

```
UE_API void UChaosClothAssetBase::BeginPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114689)

Комментарий исходника

```
~ Begin USkinnedAsset interface
```

<a id="sym-115350"></a>

## UChaosClothAssetBase::ExecutePostLoadInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 551 · prototype

```
UE_API void UChaosClothAssetBase::ExecutePostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114690)

<a id="sym-115351"></a>

## UChaosClothAssetBase::FinishPostLoadInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 553 · prototype

```
UE_API void UChaosClothAssetBase::FinishPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114691)

Комментарий исходника

```
Complete the postload process - shared by all cloth asset types.
```

<a id="sym-115352"></a>

## UChaosClothAssetBase::UpdateSimulationActor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 557 · prototype

```
void UChaosClothAssetBase::UpdateSimulationActor(TObjectPtr<AActor> & SimulationActor) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114645)

Комментарий исходника

```
Update simulation actor/components from the asset data
```

<a id="sym-115353"></a>

## UChaosClothAssetBase::RegisterOnPackageReloadedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 561 · prototype

```
void UChaosClothAssetBase::RegisterOnPackageReloadedDelegate()
```

[Разбор связанной реализации](symbols-0115.md#sym-114646)

Комментарий исходника

```
Register the OnPackageReloaded delegate to call OnAssetChanged() when reloading this asset.
```

<a id="sym-115354"></a>

## UChaosClothAssetBase::UnregisterOnPackageReloadedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 563 · prototype

```
void UChaosClothAssetBase::UnregisterOnPackageReloadedDelegate()
```

[Разбор связанной реализации](symbols-0115.md#sym-114648)

Комментарий исходника

```
Unregister the OnPackageReloaded delegate.
```

<a id="sym-115355"></a>

## UChaosClothAssetBase::GetPlatformSkeletalMeshRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 566 · prototype

```
UE_API FSkeletalMeshRenderData & UChaosClothAssetBase::GetPlatformSkeletalMeshRenderData(const ITargetPlatform * TargetPlatform,bool bIsSerializeSaving)
```

[Разбор связанной реализации](symbols-0115.md#sym-114698)

Комментарий исходника

```
Get or build platform-specific render data for cooking via the linked-list pattern.
```

<a id="sym-115356"></a>

## UChaosClothAssetBase::SyncBPPreviewAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetBase.h, строка 572 · prototype

```
void UChaosClothAssetBase::SyncBPPreviewAsset(TSoftObjectPtr<T> & PreviewAsset,const TCHAR * const VarName)
```

[Разбор связанной реализации](symbols-0115.md#sym-114654)

Комментарий исходника

```
Helper function to move deprecated Cloth Editor preview assets to the new BP variable system.
```

<a id="sym-115357"></a>

## UChaosClothAssetInteractor::SetProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 22 · prototype

```
void UChaosClothAssetInteractor::SetProperties(const TArray<TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>> & InCollectionPropertyFacades)
```

[Разбор связанной реализации](symbols-0115.md#sym-114722)

Комментарий исходника

```
Set properties this interactor references.
```

<a id="sym-115358"></a>

## UChaosClothAssetInteractor::ResetProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 25 · prototype

```
void UChaosClothAssetInteractor::ResetProperties()
```

[Разбор связанной реализации](symbols-0115.md#sym-114723)

Комментарий исходника

```
Empty references to all properties.
```

<a id="sym-115359"></a>

## UChaosClothAssetInteractor::GetAllPropertyNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 29 · prototype

```
TArray<FName> UChaosClothAssetInteractor::GetAllPropertyNames(int32 LODIndex=-1) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114724)

Комментарий исходника

```
Generate a list of all properties held by this interactor. Properties for all LODs will be returned if LODIndex = -1.
```

<a id="sym-115360"></a>

## UChaosClothAssetInteractor::GetFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 33 · prototype

```
float UChaosClothAssetInteractor::GetFloatPropertyValue(const FName PropertyName,int32 LODIndex=0,float DefaultValue=0.f) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114726)

Комментарий исходника

```
Get the value for a property cast to float. DefaultValue will be returned if the property is not found.
```

<a id="sym-115361"></a>

## UChaosClothAssetInteractor::GetLowFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 37 · prototype

```
float UChaosClothAssetInteractor::GetLowFloatPropertyValue(const FName PropertyName,int32 LODIndex=0,float DefaultValue=0.f) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114728)

Комментарий исходника

```
Get the low value for a weighted property value (same as GetFloatValue). DefaultValue will be returned if the property is not found.
```

<a id="sym-115362"></a>

## UChaosClothAssetInteractor::GetHighFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 41 · prototype

```
float UChaosClothAssetInteractor::GetHighFloatPropertyValue(const FName PropertyName,int32 LODIndex=0,float DefaultValue=0.f) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114730)

Комментарий исходника

```
Get the high value for a weighted property value. DefaultValue will be returned if the property is not found.
```

<a id="sym-115363"></a>

## UChaosClothAssetInteractor::GetWeightedFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 45 · prototype

```
FVector2D UChaosClothAssetInteractor::GetWeightedFloatPropertyValue(const FName PropertyName,int32 LODIndex=0,FVector2D DefaultValue=FVector2D (0.,0.)) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114732)

Комментарий исходника

```
Get the low and high values for a weighted property value. DefaultValue will be returned if the property is not found.
```

<a id="sym-115364"></a>

## UChaosClothAssetInteractor::GetIntPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 49 · prototype

```
int32 UChaosClothAssetInteractor::GetIntPropertyValue(const FName PropertyName,int32 LODIndex=0,int32 DefaultValue=0) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114734)

Комментарий исходника

```
Get the value for a property cast to int. DefaultValue will be returned if the property is not found.
```

<a id="sym-115365"></a>

## UChaosClothAssetInteractor::GetVectorPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 53 · prototype

```
FVector UChaosClothAssetInteractor::GetVectorPropertyValue(const FName PropertyName,int32 LODIndex=0,FVector DefaultValue=FVector (0.)) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114736)

Комментарий исходника

```
Get the value for a property cast to vector. DefaultValue will be returned if the property is not found.
```

<a id="sym-115366"></a>

## UChaosClothAssetInteractor::GetStringPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 57 · prototype

```
FString UChaosClothAssetInteractor::GetStringPropertyValue(const FName PropertyName,int32 LODIndex=0,const FString & DefaultValue="") const
```

[Разбор связанной реализации](symbols-0115.md#sym-114738)

Комментарий исходника

```
Get the string value for a property (typically the associated map name for weighted values). DefaultValue will be returned if the property is not found.
```

<a id="sym-115367"></a>

## UChaosClothAssetInteractor::SetPropertySet

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 61 · prototype

```
void UChaosClothAssetInteractor::SetPropertySet(const FClothAssetInteractorPropertyBag & PropertySet,int32 LODIndex=-1)
```

[Разбор связанной реализации](symbols-0115.md#sym-114740)

Комментарий исходника

```
Set properties from an interactor data set
```

<a id="sym-115368"></a>

## UChaosClothAssetInteractor::SetFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 65 · prototype

```
void UChaosClothAssetInteractor::SetFloatPropertyValue(const FName PropertyName,int32 LODIndex=-1,float Value=0.f)
```

[Разбор связанной реализации](symbols-0115.md#sym-114741)

Комментарий исходника

```
Set the value for a property (if it exists). This sets the Low and High values for weighted values. All LODs will be set when LODIndex = -1.
```

<a id="sym-115369"></a>

## UChaosClothAssetInteractor::SetLowFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 69 · prototype

```
void UChaosClothAssetInteractor::SetLowFloatPropertyValue(const FName PropertyName,int32 LODIndex=-1,float Value=0.f)
```

[Разбор связанной реализации](symbols-0115.md#sym-114744)

Комментарий исходника

```
Set the low value for a weighted property (if it exists). All LODs will be set when LODIndex = -1.
```

<a id="sym-115370"></a>

## UChaosClothAssetInteractor::SetHighFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 73 · prototype

```
void UChaosClothAssetInteractor::SetHighFloatPropertyValue(const FName PropertyName,int32 LODIndex=-1,float Value=0.f)
```

[Разбор связанной реализации](symbols-0115.md#sym-114747)

Комментарий исходника

```
Set the high value for a weighted property (if it exists). All LODs will be set when LODIndex = -1.
```

<a id="sym-115371"></a>

## UChaosClothAssetInteractor::SetWeightedFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 77 · prototype

```
void UChaosClothAssetInteractor::SetWeightedFloatPropertyValue(const FName PropertyName,int32 LODIndex=-1,FVector2D Value=FVector2D (0.,0.))
```

[Разбор связанной реализации](symbols-0115.md#sym-114750)

Комментарий исходника

```
Set the low and high values for a weighted property (if it exists). All LODs will be set when LODIndex = -1.
```

<a id="sym-115372"></a>

## UChaosClothAssetInteractor::SetIntPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 81 · prototype

```
void UChaosClothAssetInteractor::SetIntPropertyValue(const FName PropertyName,int32 LODIndex=-1,int32 Value=0)
```

[Разбор связанной реализации](symbols-0115.md#sym-114753)

Комментарий исходника

```
Set the value for a property (if it exists). All LODs will be set when LODIndex = -1.
```

<a id="sym-115373"></a>

## UChaosClothAssetInteractor::SetVectorPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 85 · prototype

```
void UChaosClothAssetInteractor::SetVectorPropertyValue(const FName PropertyName,int32 LODIndex=-1,FVector Value=FVector (0.))
```

[Разбор связанной реализации](symbols-0115.md#sym-114756)

Комментарий исходника

```
Set the value for a property (if it exists). All LODs will be set when LODIndex = -1.
```

<a id="sym-115374"></a>

## UChaosClothAssetInteractor::SetStringPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 89 · prototype

```
void UChaosClothAssetInteractor::SetStringPropertyValue(const FName PropertyName,int32 LODIndex=-1,const FString & Value="")
```

[Разбор связанной реализации](symbols-0115.md#sym-114759)

Комментарий исходника

```
Set the string value for a property (if it exists). This is typically the map name associated with a property. All LODs will be set when LODIndex = -1.
```

<a id="sym-115375"></a>

## UChaosClothAssetInteractor::GetAllProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 94 · prototype

```
TArray<FString> UChaosClothAssetInteractor::GetAllProperties(int32 LODIndex=-1) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114725)

Комментарий исходника

```
Generate a list of all properties held by this interactor. Properties for all LODs will be returned if LODIndex = -1.
```

<a id="sym-115376"></a>

## UChaosClothAssetInteractor::GetFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 99 · function

```
float UChaosClothAssetInteractor::GetFloatValue(const FString & PropertyName,int32 LODIndex=0,float DefaultValue=0.f) const
```

AST · строки 99–102

```
101 Возвращает GetFloatPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115377"></a>

## UChaosClothAssetInteractor::GetLowFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 107 · function

```
float UChaosClothAssetInteractor::GetLowFloatValue(const FString & PropertyName,int32 LODIndex=0,float DefaultValue=0.f) const
```

AST · строки 107–110

```
109 Возвращает GetLowFloatPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115378"></a>

## UChaosClothAssetInteractor::GetHighFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 115 · function

```
float UChaosClothAssetInteractor::GetHighFloatValue(const FString & PropertyName,int32 LODIndex=0,float DefaultValue=0.f) const
```

AST · строки 115–118

```
117 Возвращает GetHighFloatPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115379"></a>

## UChaosClothAssetInteractor::GetWeightedFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 123 · function

```
FVector2D UChaosClothAssetInteractor::GetWeightedFloatValue(const FString & PropertyName,int32 LODIndex=0,FVector2D DefaultValue=FVector2D (0.,0.)) const
```

AST · строки 123–126

```
125 Возвращает GetWeightedFloatPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115380"></a>

## UChaosClothAssetInteractor::GetIntValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 131 · function

```
int32 UChaosClothAssetInteractor::GetIntValue(const FString & PropertyName,int32 LODIndex=0,int32 DefaultValue=0) const
```

AST · строки 131–134

```
133 Возвращает GetIntPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115381"></a>

## UChaosClothAssetInteractor::GetVectorValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 139 · function

```
FVector UChaosClothAssetInteractor::GetVectorValue(const FString & PropertyName,int32 LODIndex=0,FVector DefaultValue=FVector (0.)) const
```

AST · строки 139–142

```
141 Возвращает GetVectorPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115382"></a>

## UChaosClothAssetInteractor::GetStringValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 147 · function

```
FString UChaosClothAssetInteractor::GetStringValue(const FString & PropertyName,int32 LODIndex=0,const FString & DefaultValue="") const
```

AST · строки 147–150

```
149 Возвращает GetStringPropertyValue(FName(PropertyName), LODIndex, DefaultValue)
```

<a id="sym-115383"></a>

## UChaosClothAssetInteractor::SetFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 155 · function

```
void UChaosClothAssetInteractor::SetFloatValue(const FString & PropertyName,int32 LODIndex=-1,float Value=0.f)
```

AST · строки 155–158

```
157 Вызывает SetFloatPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115384"></a>

## UChaosClothAssetInteractor::SetLowFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 163 · function

```
void UChaosClothAssetInteractor::SetLowFloatValue(const FString & PropertyName,int32 LODIndex=-1,float Value=0.f)
```

AST · строки 163–166

```
165 Вызывает SetLowFloatPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115385"></a>

## UChaosClothAssetInteractor::SetHighFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 171 · function

```
void UChaosClothAssetInteractor::SetHighFloatValue(const FString & PropertyName,int32 LODIndex=-1,float Value=0.f)
```

AST · строки 171–174

```
173 Вызывает SetHighFloatPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115386"></a>

## UChaosClothAssetInteractor::SetWeightedFloatValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 179 · function

```
void UChaosClothAssetInteractor::SetWeightedFloatValue(const FString & PropertyName,int32 LODIndex=-1,FVector2D Value=FVector2D (0.,0.))
```

AST · строки 179–182

```
181 Вызывает SetWeightedFloatPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115387"></a>

## UChaosClothAssetInteractor::SetIntValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 187 · function

```
void UChaosClothAssetInteractor::SetIntValue(const FString & PropertyName,int32 LODIndex=-1,int32 Value=0)
```

AST · строки 187–190

```
189 Вызывает SetIntPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115388"></a>

## UChaosClothAssetInteractor::SetVectorValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 195 · function

```
void UChaosClothAssetInteractor::SetVectorValue(const FString & PropertyName,int32 LODIndex=-1,FVector Value=FVector (0.))
```

AST · строки 195–198

```
197 Вызывает SetVectorPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115389"></a>

## UChaosClothAssetInteractor::SetStringValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetInteractor.h, строка 203 · function

```
void UChaosClothAssetInteractor::SetStringValue(const FString & PropertyName,int32 LODIndex=-1,const FString & Value="")
```

AST · строки 203–206

```
205 Вызывает SetStringPropertyValue(FName(PropertyName), LODIndex, Value)
```

<a id="sym-115390"></a>

## UChaosClothAssetSKMClothingAsset::UChaosClothAssetSKMClothingAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 22 · prototype

```
UE_API UChaosClothAssetSKMClothingAsset::UChaosClothAssetSKMClothingAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0115.md#sym-114773)

<a id="sym-115391"></a>

## UChaosClothAssetSKMClothingAsset::SetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 30 · prototype

```
UE_API void UChaosClothAssetSKMClothingAsset::SetAsset(const UChaosClothAssetBase * InAsset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114774)

Комментарий исходника

```
Assign a Cloth or an Outfit Asset to this clothing data.
@note This is only possible WITH_EDITOR since the Skeletal Mesh might need to be rebuild when the asset is changed.
@param InAsset The new asset to set.
```

<a id="sym-115392"></a>

## UChaosClothAssetSKMClothingAsset::OnAssetChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 36 · prototype

```
UE_API void UChaosClothAssetSKMClothingAsset::OnAssetChanged(const bool bReregisterComponents=true)
```

[Разбор связанной реализации](symbols-0115.md#sym-114775)

Комментарий исходника

```
Call this function whenever the Cloth or Outfit Asset has changed (e.g. once rebuilt in Dataflow).
@param bReregisterComponents Whether to reregister the dependent components. When set to false, the registration must be carried outside of this function call.
```

<a id="sym-115393"></a>

## UChaosClothAssetSKMClothingAsset::GetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 40 · function

```
const UChaosClothAssetBase * UChaosClothAssetSKMClothingAsset::GetAsset() const
```

AST · строки 40–43

```
42 Возвращает Asset
```

<a id="sym-115394"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 46 · function

```
int32 UChaosClothAssetSKMClothingAsset::GetClothSimulationModelIndex() const
```

AST · строки 46–49

```
48 Возвращает ClothSimulationModelIndex
```

<a id="sym-115395"></a>

## UChaosClothAssetSKMClothingAsset::GetTransientSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 51 · prototype

```
const TSharedPtr<const FChaosClothSimulationModel> & UChaosClothAssetSKMClothingAsset::GetTransientSimulationModel() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114788)

<a id="sym-115396"></a>

## UChaosClothAssetSKMClothingAsset::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 53 · prototype

```
bool UChaosClothAssetSKMClothingAsset::HasAnySimulationMeshData(const int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114787)

<a id="sym-115397"></a>

## UChaosClothAssetSKMClothingAsset::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 58 · prototype

```
void UChaosClothAssetSKMClothingAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114776)

<a id="sym-115398"></a>

## UChaosClothAssetSKMClothingAsset::BindToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 62 · prototype

```
bool UChaosClothAssetSKMClothingAsset::BindToSkeletalMesh(USkeletalMesh * SkeletalMesh,const int32 MeshLodIndex,const int32 SectionIndex,const int32 AssetLodIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114778)

Комментарий исходника

```
~ Begin UClothingAssetBase Interface
```

<a id="sym-115399"></a>

## UChaosClothAssetSKMClothingAsset::UnbindFromSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 63 · prototype

```
void UChaosClothAssetSKMClothingAsset::UnbindFromSkeletalMesh(USkeletalMesh * SkeletalMesh,const int32 MeshLodIndexx,const int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114779)

<a id="sym-115400"></a>

## UChaosClothAssetSKMClothingAsset::UpdateAllLODBiasMappings

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 64 · prototype

```
void UChaosClothAssetSKMClothingAsset::UpdateAllLODBiasMappings(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0115.md#sym-114780)

<a id="sym-115401"></a>

## UChaosClothAssetSKMClothingAsset::GetSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 65 · prototype

```
void UChaosClothAssetSKMClothingAsset::GetSimulationMesh(const int32 InMeshLodIndex,TArray<FVector3f> & OutPositions,TArray<uint32> & OutIndices,TArray<float> & OutMaxDistances) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114781)

<a id="sym-115402"></a>

## UChaosClothAssetSKMClothingAsset::GetStats

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 66 · prototype

```
TArray<TPair<FText,FText>> UChaosClothAssetSKMClothingAsset::GetStats() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114782)

<a id="sym-115403"></a>

## UChaosClothAssetSKMClothingAsset::GetSkinnedAssetDependency

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 67 · prototype

```
USkinnedAsset * UChaosClothAssetSKMClothingAsset::GetSkinnedAssetDependency() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114777)

<a id="sym-115404"></a>

## UChaosClothAssetSKMClothingAsset::RefreshBoneMapping

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 69 · prototype

```
void UChaosClothAssetSKMClothingAsset::RefreshBoneMapping(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0115.md#sym-114789)

<a id="sym-115405"></a>

## UChaosClothAssetSKMClothingAsset::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 70 · function

```
bool UChaosClothAssetSKMClothingAsset::IsValid() const
```

AST · строки 70–73

```
72 Возвращает GetClothSimulationModelIndex() != INDEX_NONE
```

<a id="sym-115406"></a>

## UChaosClothAssetSKMClothingAsset::PostUpdateAllAssets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 74 · function

```
void UChaosClothAssetSKMClothingAsset::PostUpdateAllAssets()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-115407"></a>

## UChaosClothAssetSKMClothingAsset::OnModelChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 78 · prototype

```
void UChaosClothAssetSKMClothingAsset::OnModelChanged()
```

[Разбор связанной реализации](symbols-0115.md#sym-114783)

<a id="sym-115408"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 80 · prototype

```
FName UChaosClothAssetSKMClothingAsset::GetClothSimulationModelName() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114785)

<a id="sym-115409"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelGuid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 81 · prototype

```
FGuid UChaosClothAssetSKMClothingAsset::GetClothSimulationModelGuid() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114784)

<a id="sym-115410"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelIds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingAsset.h, строка 85 · prototype

```
TArray<FString> UChaosClothAssetSKMClothingAsset::GetClothSimulationModelIds() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114786)

<a id="sym-115411"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulationContext::FSKMClothingSimulationContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 36 · function

```
UE::Chaos::ClothAsset::FSKMClothingSimulationContext::FSKMClothingSimulationContext()
```

AST · строки 36–36

```
36 Инициализирует — : IClothingSimulationContext()
36 Пустое тело функции.
```

<a id="sym-115412"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulationContext::~FSKMClothingSimulationContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 37 · prototype

```
UE::Chaos::ClothAsset::FSKMClothingSimulationContext::~FSKMClothingSimulationContext()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115413"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::FSKMClothingSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 50 · prototype

```
UE::Chaos::ClothAsset::FSKMClothingSimulation::FSKMClothingSimulation()
```

[Разбор связанной реализации](symbols-0115.md#sym-114790)

<a id="sym-115414"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ResetConfigProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 54 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ResetConfigProperties()
```

[Разбор связанной реализации](symbols-0115.md#sym-114792)

Комментарий исходника

```
Reset all cloth simulation config properties to the values stored in the original cloth asset. Game thread only.
```

<a id="sym-115415"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::RecreateClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 57 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::RecreateClothSimulationProxy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114793)

Комментарий исходника

```
Hard reset the cloth simulation by recreating the proxy.
```

<a id="sym-115416"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 60 · prototype

```
UChaosClothAssetInteractor * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyInteractor(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114794)

Комментарий исходника

```
Return a property interactor for the specified asset and model.
```

<a id="sym-115417"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothVisualization

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 63 · function

```
const::Chaos::FClothVisualizationNoGC * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothVisualization() const
```

AST · строки 63–66

```
65 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetClothVisualization() : nullptr
```

<a id="sym-115418"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 71 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumIterations(int32 NumIterations)
```

[Разбор связанной реализации](symbols-0115.md#sym-114810)

<a id="sym-115419"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::SetMaxNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 72 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::SetMaxNumIterations(int32 MaxNumIterations)
```

[Разбор связанной реализации](symbols-0115.md#sym-114811)

<a id="sym-115420"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumSubsteps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 73 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumSubsteps(int32 NumSubsteps)
```

[Разбор связанной реализации](symbols-0115.md#sym-114812)

<a id="sym-115421"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 76 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::Initialize()
```

[Разбор связанной реализации](symbols-0115.md#sym-114795)

Комментарий исходника

```
~ Begin IClothingSimulationInterface Interface
```

<a id="sym-115422"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::Shutdown

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 77 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::Shutdown()
```

[Разбор связанной реализации](symbols-0115.md#sym-114796)

<a id="sym-115423"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 79 · function

```
IClothingSimulationContext * UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateContext()
```

AST · строки 79–82

```
81 Возвращает new FSKMClothingSimulationContext()
```

<a id="sym-115424"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::FillContextAndPrepareTick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 83 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

[Разбор связанной реализации](symbols-0115.md#sym-114797)

<a id="sym-115425"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::DestroyContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 84 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::DestroyContext(IClothingSimulationContext * Context)
```

AST · строки 84–87

```
86 Операция — delete Context
```

<a id="sym-115426"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateActor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 89 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateActor(USkeletalMeshComponent * InOwnerComponent,const UClothingAssetBase * ClothingAsset,int32 SimDataIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114798)

<a id="sym-115427"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::EndCreateActor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 90 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::EndCreateActor()
```

[Разбор связанной реализации](symbols-0115.md#sym-114800)

<a id="sym-115428"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::DestroyActors

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 91 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::DestroyActors()
```

[Разбор связанной реализации](symbols-0115.md#sym-114801)

<a id="sym-115429"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ShouldSimulateLOD

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 93 · prototype

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::ShouldSimulateLOD(int32 OwnerLODIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114802)

<a id="sym-115430"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::Simulate_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 94 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::Simulate_AnyThread(const IClothingSimulationContext * Context)
```

[Разбор связанной реализации](symbols-0115.md#sym-114803)

<a id="sym-115431"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 95 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread()
```

[Разбор связанной реализации](symbols-0115.md#sym-114804)

<a id="sym-115432"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::HardResetSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 96 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::HardResetSimulation(const IClothingSimulationContext * InContext)
```

[Разбор связанной реализации](symbols-0115.md#sym-114805)

<a id="sym-115433"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::AppendSimulationData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 97 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::AppendSimulationData(TMap<int32,FClothSimulData> & OutData,const USkeletalMeshComponent * OwnerComponent,const USkinnedMeshComponent * OverrideComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114806)

<a id="sym-115434"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 99 · prototype

```
FBoxSphereBounds UE::Chaos::ClothAsset::FSKMClothingSimulation::GetBounds(const USkeletalMeshComponent * OwnerComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114807)

<a id="sym-115435"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::AddExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 101 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::AddExternalCollisions(const FClothCollisionData & Data)
```

[Разбор связанной реализации](symbols-0115.md#sym-114808)

<a id="sym-115436"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 102 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearExternalCollisions()
```

[Разбор связанной реализации](symbols-0115.md#sym-114809)

<a id="sym-115437"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumCloths

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 103 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumCloths() const
```

AST · строки 103–103

```
103 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetNumCloths() : 0
```

<a id="sym-115438"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumKinematicParticles

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 104 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumKinematicParticles() const
```

AST · строки 104–104

```
104 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetNumKinematicParticles() : 0
```

<a id="sym-115439"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumDynamicParticles

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 105 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumDynamicParticles() const
```

AST · строки 105–105

```
105 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetNumDynamicParticles() : 0
```

<a id="sym-115440"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 106 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumIterations() const
```

AST · строки 106–106

```
106 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetNumIterations() : 0
```

<a id="sym-115441"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumSubsteps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 107 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNumSubsteps() const
```

AST · строки 107–107

```
107 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetNumSubsteps() : 0
```

<a id="sym-115442"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSimulationTime

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 108 · function

```
float UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSimulationTime() const
```

AST · строки 108–108

```
108 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->GetSimulationTime() : 0.f
```

<a id="sym-115443"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::IsTeleported

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 109 · function

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::IsTeleported() const
```

AST · строки 109–109

```
109 Возвращает ClothSimulationProxy.IsValid() ? ClothSimulationProxy->IsTeleported() : false
```

<a id="sym-115444"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 113 · prototype

```
const USkinnedMeshComponent & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetOwnerComponent() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114813)

Комментарий исходника

```
~ Begin IClothComponentAdapter Interface
```

<a id="sym-115445"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 114 · function

```
FCollisionSources & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetCollisionSources() const
```

Границы Ctags · строки 114–117

```
116 Возвращает *CollisionSources
```

<a id="sym-115446"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetAssets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 118 · prototype

```
TArray<const UChaosClothAssetBase * > UE::Chaos::ClothAsset::FSKMClothingSimulation::GetAssets() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114814)

<a id="sym-115447"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetActiveClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 119 · prototype

```
TSharedPtr<const FChaosClothSimulationModel> UE::Chaos::ClothAsset::FSKMClothingSimulation::GetActiveClothSimulationModel(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114815)

<a id="sym-115448"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 120 · prototype

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSimulationGroupId(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114816)

<a id="sym-115449"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNextLinkedSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 121 · prototype

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNextLinkedSimulationGroupId(int32 PrevSimulationGroupId) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114817)

<a id="sym-115450"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 122 · prototype

```
const FReferenceSkeleton * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114818)

<a id="sym-115451"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothTeleportMode

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 123 · prototype

```
EClothingTeleportMode UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothTeleportMode() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114819)

<a id="sym-115452"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 124 · prototype

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationEnabled() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114820)

<a id="sym-115453"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationSuspended

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 125 · prototype

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationSuspended() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114821)

<a id="sym-115454"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::NeedsResetRestLengths

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 127 · function

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::NeedsResetRestLengths() const
```

AST · строки 127–130

```
129 Возвращает bNeedsResetRestLengths
```

<a id="sym-115455"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetRestLengthsMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 131 · function

```
const FString & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetRestLengthsMorphTargetName() const
```

Границы Ctags · строки 131–134

```
133 Возвращает RestLengthsMorphTargetName
```

<a id="sym-115456"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothGeometryScale

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 135 · prototype

```
float UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothGeometryScale() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114822)

<a id="sym-115457"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 136 · prototype

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyCollections(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114823)

<a id="sym-115458"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 137 · prototype

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyCollections() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114824)

<a id="sym-115459"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearPropertyCollectionsDirtyFlags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 138 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearPropertyCollectionsDirtyFlags(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114825)

<a id="sym-115460"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 139 · prototype

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::HasAnySimulationMeshData(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114826)

<a id="sym-115461"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::AddReferencedObjects

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 143 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0115.md#sym-114827)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-115462"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferencerName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 144 · prototype

```
FString UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114828)

<a id="sym-115463"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 147 · prototype

```
const FChaosClothSimulationProperties * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverProperties() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114829)

<a id="sym-115464"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyFacades

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 148 · prototype

```
const TArray<TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>> & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyFacades() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114830)

<a id="sym-115465"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::CalculateLODHasAnyRenderClothMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 150 · prototype

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::CalculateLODHasAnyRenderClothMappingData()
```

[Разбор связанной реализации](symbols-0115.md#sym-114831)

<a id="sym-115466"></a>

## UChaosClothAssetSKMClothingSimulationFactory::UChaosClothAssetSKMClothingSimulationFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 172 · prototype

```
UChaosClothAssetSKMClothingSimulationFactory::UChaosClothAssetSKMClothingSimulationFactory()
```

[Разбор связанной реализации](symbols-0115.md#sym-114832)

<a id="sym-115467"></a>

## UChaosClothAssetSKMClothingSimulationFactory::CreateSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 177 · function

```
IClothingSimulationInterface * UChaosClothAssetSKMClothingSimulationFactory::CreateSimulation() const
```

AST · строки 177–180

```
179 Возвращает static_cast<IClothingSimulationInterface*>(new UE::Chaos::ClothAsset::FSKMClothingSimulation())
```

<a id="sym-115468"></a>

## UChaosClothAssetSKMClothingSimulationFactory::DestroySimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 182 · function

```
void UChaosClothAssetSKMClothingSimulationFactory::DestroySimulation(IClothingSimulationInterface * Simulation) const
```

AST · строки 182–185

```
184 Операция — delete Simulation
```

<a id="sym-115469"></a>

## UChaosClothAssetSKMClothingSimulationFactory::SupportsAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 187 · prototype

```
bool UChaosClothAssetSKMClothingSimulationFactory::SupportsAsset(const UClothingAssetBase * Asset) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114834)

<a id="sym-115470"></a>

## UChaosClothAssetSKMClothingSimulationFactory::SupportsRuntimeInteraction

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 189 · function

```
bool UChaosClothAssetSKMClothingSimulationFactory::SupportsRuntimeInteraction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 189–192

```
191 Возвращает true
```

<a id="sym-115471"></a>

## UChaosClothAssetSKMClothingSimulationFactory::CreateInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 194 · prototype

```
UClothingSimulationInteractor * UChaosClothAssetSKMClothingSimulationFactory::CreateInteractor()
```

[Разбор связанной реализации](symbols-0115.md#sym-114835)

<a id="sym-115472"></a>

## UChaosClothAssetSKMClothingSimulationFactory::GetClothConfigClasses

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 196 · function

```
TArrayView<const TSubclassOf<UClothConfigBase>> UChaosClothAssetSKMClothingSimulationFactory::GetClothConfigClasses() const
```

AST · строки 196–199

```
198 Возвращает TArrayView<const TSubclassOf<UClothConfigBase>>()
```

<a id="sym-115473"></a>

## UChaosClothAssetSKMClothingSimulationFactory::GetWeightMapTargetEnum

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothAssetSKMClothingSimulation.h, строка 201 · function

```
const UEnum * UChaosClothAssetSKMClothingSimulationFactory::GetWeightMapTargetEnum() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 201–204

```
203 Возвращает nullptr
```

<a id="sym-115474"></a>

## FChaosClothSimulationProperties::FChaosClothSimulationProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 48 · prototype

```
FChaosClothSimulationProperties::FChaosClothSimulationProperties()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115475"></a>

## FChaosClothSimulationProperties::FChaosClothSimulationProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 49 · function

```
FChaosClothSimulationProperties::FChaosClothSimulationProperties(const TArray<TSharedRef<const FManagedArrayCollection>> & AssetPropertyCollections)
```

Передаёт управление Initialize с аргументами AssetPropertyCollections. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Initialize(AssetPropertyCollections)
```

<a id="sym-115476"></a>

## FChaosClothSimulationProperties::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 53 · prototype

```
void FChaosClothSimulationProperties::Initialize(const TArray<TSharedRef<const FManagedArrayCollection>> & AssetPropertyCollections)
```

[Разбор связанной реализации](symbols-0115.md#sym-114863)

<a id="sym-115477"></a>

## FChaosClothComponentEndTickFunction::GENERATED_USTRUCT_BODY

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 60 · prototype

```
FChaosClothComponentEndTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-115478"></a>

## FChaosClothComponentEndTickFunction::ExecuteTick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 64 · prototype

```
void FChaosClothComponentEndTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114892)

<a id="sym-115479"></a>

## FChaosClothComponentEndTickFunction::DiagnosticMessage

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 65 · prototype

```
FString FChaosClothComponentEndTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0115.md#sym-114893)

<a id="sym-115480"></a>

## FChaosClothComponentEndTickFunction::DiagnosticContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 66 · prototype

```
FName FChaosClothComponentEndTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0115.md#sym-114894)

<a id="sym-115481"></a>

## UChaosClothComponent::UChaosClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 93 · prototype

```
UE_API UChaosClothComponent::UChaosClothComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0115.md#sym-114864)

<a id="sym-115482"></a>

## UChaosClothComponent::UChaosClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 94 · prototype

```
UE_API UChaosClothComponent::UChaosClothComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0115.md#sym-114865)

<a id="sym-115483"></a>

## UChaosClothComponent::~UChaosClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 95 · prototype

```
UE_API UChaosClothComponent::~UChaosClothComponent()
```

[Разбор связанной реализации](symbols-0115.md#sym-114866)

<a id="sym-115484"></a>

## UChaosClothComponent::SetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 99 · prototype

```
UE_API void UChaosClothComponent::SetAsset(UChaosClothAssetBase * InAsset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114867)

Комментарий исходника

```
Set the cloth object used by this component, could be a cloth asset, an outfit asset, or any other type of asset inheriting from UChaosClothAssetBase.
```

<a id="sym-115485"></a>

## UChaosClothComponent::GetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 103 · prototype

```
UE_API UChaosClothAssetBase * UChaosClothComponent::GetAsset() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114868)

Комментарий исходника

```
Get the cloth object used by this component, could be a cloth asset, an outfit asset, or any other type of asset inheriting from UChaosClothAssetBase.
```

<a id="sym-115486"></a>

## UChaosClothComponent::SetClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 108 · prototype

```
UE_API void UChaosClothComponent::SetClothAsset(UChaosClothAsset * InClothAsset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114869)

Комментарий исходника

```
Set the cloth asset used by this component.
```

<a id="sym-115487"></a>

## UChaosClothComponent::GetClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 113 · prototype

```
UE_API UChaosClothAsset * UChaosClothComponent::GetClothAsset() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114870)

Комментарий исходника

```
Get the cloth asset used by this component.
```

<a id="sym-115488"></a>

## UChaosClothComponent::ResetTeleportMode

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 117 · function

```
void UChaosClothComponent::ResetTeleportMode()
```

AST · строки 117–117

```
117 Записывает в bTeleport значение bReset = false
```

<a id="sym-115489"></a>

## UChaosClothComponent::ForceNextUpdateTeleport

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 121 · function

```
void UChaosClothComponent::ForceNextUpdateTeleport()
```

AST · строки 121–121

```
121 Записывает в bTeleportOnce значение true
121 Записывает в bResetOnce значение false
```

<a id="sym-115490"></a>

## UChaosClothComponent::ForceNextUpdateTeleportAndReset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 125 · function

```
void UChaosClothComponent::ForceNextUpdateTeleportAndReset()
```

AST · строки 125–125

```
125 Записывает в bTeleportOnce значение bResetOnce = true
```

<a id="sym-115491"></a>

## UChaosClothComponent::ResetRestLengthsWithMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 129 · function

```
void UChaosClothComponent::ResetRestLengthsWithMorphTarget(const FString & MorphTargetName)
```

AST · строки 129–129

```
129 Записывает в bResetRestLengthsFromMorphTarget значение true
129 Записывает в ResetRestLengthsMorphTargetName значение MorphTargetName
```

<a id="sym-115492"></a>

## UChaosClothComponent::NeedsTeleport

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 132 · function

```
bool UChaosClothComponent::NeedsTeleport() const
```

AST · строки 132–132

```
132 Возвращает bTeleport || bTeleportOnce
```

<a id="sym-115493"></a>

## UChaosClothComponent::NeedsReset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 135 · function

```
bool UChaosClothComponent::NeedsReset() const
```

AST · строки 135–135

```
135 Возвращает bReset || bResetOnce
```

<a id="sym-115494"></a>

## UChaosClothComponent::NeedsResetRestLengths

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 138 · function

```
bool UChaosClothComponent::NeedsResetRestLengths() const
```

AST · строки 138–138

```
138 Возвращает bResetRestLengthsFromMorphTarget
```

<a id="sym-115495"></a>

## UChaosClothComponent::GetRestLengthsMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 139 · function

```
const FString & UChaosClothComponent::GetRestLengthsMorphTargetName() const
```

Границы Ctags · строки 139–139

```
139 Возвращает ResetRestLengthsMorphTargetName
```

<a id="sym-115496"></a>

## UChaosClothComponent::GetClothTeleportMode

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 145 · function

```
EClothingTeleportMode UChaosClothComponent::GetClothTeleportMode() const
```

AST · строки 145–145

```
145 Возвращает ClothTeleportMode
```

<a id="sym-115497"></a>

## UChaosClothComponent::SuspendSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 149 · function

```
void UChaosClothComponent::SuspendSimulation()
```

Выполняет присваивание bSuspendSimulation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в bSuspendSimulation значение true
```

<a id="sym-115498"></a>

## UChaosClothComponent::ResumeSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 153 · function

```
void UChaosClothComponent::ResumeSimulation()
```

Выполняет присваивание bSuspendSimulation из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в bSuspendSimulation значение false
```

<a id="sym-115499"></a>

## UChaosClothComponent::IsSimulationSuspended

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 160 · prototype

```
UE_API bool UChaosClothComponent::IsSimulationSuspended() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114871)

Комментарий исходника

```
Return whether or not the simulation is currently suspended.
Part of the IClothComponentAdapter implementation.
```

<a id="sym-115500"></a>

## UChaosClothComponent::SetEnableSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 164 · function

```
void UChaosClothComponent::SetEnableSimulation(bool bEnable)
```

Выполняет присваивание bEnableSimulation из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в bEnableSimulation значение bEnable
```

<a id="sym-115501"></a>

## UChaosClothComponent::IsSimulationEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 171 · prototype

```
UE_API bool UChaosClothComponent::IsSimulationEnabled() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114872)

Комментарий исходника

```
Return whether or not the simulation is currently enabled.
Part of the IClothComponentAdapter implementation.
```

<a id="sym-115502"></a>

## UChaosClothComponent::ResetConfigProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 175 · prototype

```
UE_API void UChaosClothComponent::ResetConfigProperties()
```

[Разбор связанной реализации](symbols-0115.md#sym-114873)

Комментарий исходника

```
Reset all cloth simulation config properties to the values stored in the original cloth asset.
```

<a id="sym-115503"></a>

## UChaosClothComponent::RecreateClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 179 · prototype

```
UE_API void UChaosClothComponent::RecreateClothSimulationProxy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114876)

Комментарий исходника

```
Hard reset the cloth simulation by recreating the proxy.
```

<a id="sym-115504"></a>

## UChaosClothComponent::GetClothOutfitInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 190 · prototype

```
UE_API UChaosClothAssetInteractor * UChaosClothComponent::GetClothOutfitInteractor(int32 ModelIndex=0,const FName ClothSimulationModelName=NAME_None)
```

[Разбор связанной реализации](symbols-0115.md#sym-114922)

Комментарий исходника

```
Find the current interactor for the cloth outfit associated with this cloth component.
The default parameter values will always find the interactor when the cloth component is using a cloth asset.
When using an outfit asset, an interactor from each cloth simulation models can be chosen by specifying either the model index or the model name.
The solver properties interactor can also be obtained on model index 0 as it is shared across all models, but only set on the first one.
@param ModelIndex The index of the outfit simulation model to retrieve the interactor for. Can be ignored or used as a fallback when seraching by name. Must be 0 for the solver interactor.
@param ClothSimulationModelName The name of the outfit model to retrieve the interactor for. Leave it empty to use the ModelIndex instead of when retieving the solver interactor.
```

<a id="sym-115505"></a>

## UChaosClothComponent::AddCollisionSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 200 · prototype

```
UE_API void UChaosClothComponent::AddCollisionSource(USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset,bool bUseSphylsOnly=false)
```

[Разбор связанной реализации](symbols-0115.md#sym-114909)

Комментарий исходника

```
Add a collision source for the cloth on this component.
Each cloth tick, the collision defined by the physics asset, transformed by the bones in the source component, will be applied to the simulation.
@param SourceComponent The component to extract collision transforms from.
@param SourcePhysicsAsset The physics asset that defines the collision primitives (that will be transformed by the SourceComponent's bones).
@param bUseSphylsOnly Whether to only use spheres and capsules from the collision sources (which is faster and matches the legacy behavior).
```

<a id="sym-115506"></a>

## UChaosClothComponent::RemoveCollisionSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 204 · prototype

```
UE_API void UChaosClothComponent::RemoveCollisionSource(const USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114911)

Комментарий исходника

```
Remove a cloth collision source matching the specified component and physics asset,
```

<a id="sym-115507"></a>

## UChaosClothComponent::RemoveCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 208 · prototype

```
UE_API void UChaosClothComponent::RemoveCollisionSources(const USkinnedMeshComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114910)

Комментарий исходника

```
Remove all cloth collision sources matching the specified component.
```

<a id="sym-115508"></a>

## UChaosClothComponent::ResetCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 212 · prototype

```
UE_API void UChaosClothComponent::ResetCollisionSources()
```

[Разбор связанной реализации](symbols-0115.md#sym-114912)

Комментарий исходника

```
Remove all cloth collision sources.
```

<a id="sym-115509"></a>

## UChaosClothComponent::GetCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 218 · function

```
UE::Chaos::ClothAsset::FCollisionSources & UChaosClothComponent::GetCollisionSources() const
```

Границы Ctags · строки 218–218

```
218 Возвращает *CollisionSources
```

<a id="sym-115510"></a>

## UChaosClothComponent::SetCollideWithEnvironment

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 222 · prototype

```
UE_API void UChaosClothComponent::SetCollideWithEnvironment(bool bCollide)
```

[Разбор связанной реализации](symbols-0115.md#sym-114913)

Комментарий исходника

```
Set whether or not to collide with the environment.
```

<a id="sym-115511"></a>

## UChaosClothComponent::GetCollideWithEnvironment

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 226 · function

```
bool UChaosClothComponent::GetCollideWithEnvironment() const
```

AST · строки 226–226

```
226 Возвращает bCollideWithEnvironment
```

<a id="sym-115512"></a>

## UChaosClothComponent::SetSimulateInEditor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 233 · prototype

```
UE_API void UChaosClothComponent::SetSimulateInEditor(const bool bInSimulateInEditor)
```

[Разбор связанной реализации](symbols-0115.md#sym-114914)

Комментарий исходника

```
Sets whether or not to simulate cloth in the editor.
This is supported only in the editor
```

<a id="sym-115513"></a>

## UChaosClothComponent::GetSimulateInEditor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 237 · function

```
bool UChaosClothComponent::GetSimulateInEditor() const
```

AST · строки 237–237

```
237 Возвращает bSimulateInEditor
```

<a id="sym-115514"></a>

## UChaosClothComponent::GetPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 245 · function

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UChaosClothComponent::GetPropertyCollections(int32 ModelIndex) const
```

Границы Ctags · строки 245–248

```
247 Возвращает ClothSimulationProperties[ModelIndex].PropertyCollections
```

<a id="sym-115515"></a>

## UChaosClothComponent::GetSolverPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 253 · function

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UChaosClothComponent::GetSolverPropertyCollections() const
```

Границы Ctags · строки 253–256

```
255 Возвращает ClothSimulationProperties[0].PropertyCollections
```

<a id="sym-115516"></a>

## UChaosClothComponent::GetPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 258 · function

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UChaosClothComponent::GetPropertyCollections() const
```

Границы Ctags · строки 258–261

```
260 Возвращает reinterpret_cast<const TArray<TSharedPtr<const FManagedArrayCollection>>&>(ClothSimulationProperties[0].PropertyCollections)
```

<a id="sym-115517"></a>

## UChaosClothComponent::GetClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 263 · function

```
const UE::Chaos::ClothAsset::FClothSimulationProxy * UChaosClothComponent::GetClothSimulationProxy() const
```

Возвращает результат ClothSimulationProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает ClothSimulationProxy.Get()
```

<a id="sym-115518"></a>

## UChaosClothComponent::GetClothGeometryScale

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 271 · function

```
float UChaosClothComponent::GetClothGeometryScale() const
```

AST · строки 271–271

```
271 Возвращает ClothGeometryScale
```

<a id="sym-115519"></a>

## UChaosClothComponent::SetClothGeometryScale

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 272 · function

```
void UChaosClothComponent::SetClothGeometryScale(float Scale)
```

Выполняет присваивание ClothGeometryScale из Scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–272

```
272 Записывает в ClothGeometryScale значение Scale
```

<a id="sym-115520"></a>

## UChaosClothComponent::GetTeleportDistanceThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 280 · prototype

```
UE_API float UChaosClothComponent::GetTeleportDistanceThreshold() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114935)

Комментарий исходника

```
Gets the teleportation distance threshold.

@return Threshold value.
```

<a id="sym-115521"></a>

## UChaosClothComponent::SetTeleportDistanceThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 288 · prototype

```
UE_API void UChaosClothComponent::SetTeleportDistanceThreshold(float Threshold)
```

[Разбор связанной реализации](symbols-0115.md#sym-114936)

Комментарий исходника

```
Sets the teleportation distance threshold.

@param threshold Threshold value.
```

<a id="sym-115522"></a>

## UChaosClothComponent::GetTeleportRotationThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 296 · prototype

```
UE_API float UChaosClothComponent::GetTeleportRotationThreshold() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114933)

Комментарий исходника

```
Gets the teleportation rotation threshold.

@return Threshold in degrees.
```

<a id="sym-115523"></a>

## UChaosClothComponent::SetBindToLeaderComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 298 · function

```
void UChaosClothComponent::SetBindToLeaderComponent(bool bValue)
```

Выполняет присваивание bBindToLeaderComponent из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в bBindToLeaderComponent значение bValue
```

<a id="sym-115524"></a>

## UChaosClothComponent::GetBindToLeaderComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 303 · function

```
bool UChaosClothComponent::GetBindToLeaderComponent() const
```

AST · строки 303–306

```
305 Возвращает bBindToLeaderComponent
```

<a id="sym-115525"></a>

## UChaosClothComponent::SetTeleportRotationThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 314 · prototype

```
UE_API void UChaosClothComponent::SetTeleportRotationThreshold(float Threshold)
```

[Разбор связанной реализации](symbols-0115.md#sym-114934)

Комментарий исходника

```
Sets the teleportation rotation threshold.

@param threshold Threshold in degrees.
```

<a id="sym-115526"></a>

## UChaosClothComponent::UpdateConfigProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 317 · prototype

```
UE_API void UChaosClothComponent::UpdateConfigProperties()
```

[Разбор связанной реализации](symbols-0115.md#sym-114874)

Комментарий исходника

```
Update config properties from the asset. Will only update existing values.
```

<a id="sym-115527"></a>

## UChaosClothComponent::WaitForExistingParallelClothSimulation_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 320 · prototype

```
UE_API void UChaosClothComponent::WaitForExistingParallelClothSimulation_GameThread()
```

[Разбор связанной реализации](symbols-0115.md#sym-114875)

Комментарий исходника

```
Stalls on any currently running clothing simulations.
```

<a id="sym-115528"></a>

## UChaosClothComponent::SetTickOnceInEditor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 324 · function

```
void UChaosClothComponent::SetTickOnceInEditor()
```

AST · строки 324–324

```
324 Записывает в bTickOnceInEditor значение true
324 Записывает в bTickInEditor значение true
```

<a id="sym-115529"></a>

## UChaosClothComponent::GetThumbnailInfo

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 328 · function

```
UThumbnailInfo * UChaosClothComponent::GetThumbnailInfo()
```

AST · строки 328–331

```
330 Возвращает ThumbnailInfo
```

<a id="sym-115530"></a>

## UChaosClothComponent::PostLoad

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 337 · prototype

```
UE_API void UChaosClothComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0115.md#sym-114877)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-115531"></a>

## UChaosClothComponent::PostDuplicate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 338 · prototype

```
UE_API void UChaosClothComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0115.md#sym-114878)

<a id="sym-115532"></a>

## UChaosClothComponent::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 340 · prototype

```
UE_API void UChaosClothComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114880)

<a id="sym-115533"></a>

## UChaosClothComponent::PostEditImport

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 341 · prototype

```
UE_API void UChaosClothComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0115.md#sym-114881)

<a id="sym-115534"></a>

## UChaosClothComponent::CanEditChange

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 342 · prototype

```
UE_API bool UChaosClothComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114882)

<a id="sym-115535"></a>

## UChaosClothComponent::OnRegister

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 347 · prototype

```
UE_API void UChaosClothComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0115.md#sym-114884)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-115536"></a>

## UChaosClothComponent::OnUnregister

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 348 · prototype

```
UE_API void UChaosClothComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0115.md#sym-114886)

<a id="sym-115537"></a>

## UChaosClothComponent::SetComponentTickEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 349 · prototype

```
UE_API void UChaosClothComponent::SetComponentTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0115.md#sym-114885)

<a id="sym-115538"></a>

## UChaosClothComponent::IsComponentTickEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 350 · prototype

```
UE_API bool UChaosClothComponent::IsComponentTickEnabled() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114887)

<a id="sym-115539"></a>

## UChaosClothComponent::TickComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 351 · prototype

```
UE_API void UChaosClothComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0115.md#sym-114888)

<a id="sym-115540"></a>

## UChaosClothComponent::RequiresPreEndOfFrameSync

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 352 · prototype

```
UE_API bool UChaosClothComponent::RequiresPreEndOfFrameSync() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114889)

<a id="sym-115541"></a>

## UChaosClothComponent::OnPreEndOfFrameSync

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 353 · prototype

```
UE_API void UChaosClothComponent::OnPreEndOfFrameSync()
```

[Разбор связанной реализации](symbols-0115.md#sym-114890)

<a id="sym-115542"></a>

## UChaosClothComponent::GetComponentInstanceData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 355 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> UChaosClothComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114883)

<a id="sym-115543"></a>

## UChaosClothComponent::CalcBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 360 · prototype

```
UE_API FBoxSphereBounds UChaosClothComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114896)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-115544"></a>

## UChaosClothComponent::OnAttachmentChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 361 · prototype

```
UE_API void UChaosClothComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0115.md#sym-114897)

<a id="sym-115545"></a>

## UChaosClothComponent::IsVisible

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 362 · prototype

```
UE_API bool UChaosClothComponent::IsVisible() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114898)

<a id="sym-115546"></a>

## UChaosClothComponent::RefreshBoneTransforms

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 366 · prototype

```
UE_API void UChaosClothComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114899)

Комментарий исходника

```
~ Begin USkinnedMeshComponent Interface
```

<a id="sym-115547"></a>

## UChaosClothComponent::GetUpdateClothSimulationData_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 367 · prototype

```
UE_API void UChaosClothComponent::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutBlendWeight) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114900)

<a id="sym-115548"></a>

## UChaosClothComponent::SetSkinnedAssetAndUpdate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 368 · prototype

```
UE_API void UChaosClothComponent::SetSkinnedAssetAndUpdate(USkinnedAsset * InSkinnedAsset,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-0115.md#sym-114901)

<a id="sym-115549"></a>

## UChaosClothComponent::GetAdditionalRequiredBonesForLeader

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 369 · prototype

```
UE_API void UChaosClothComponent::GetAdditionalRequiredBonesForLeader(int32 LODIndex,TArray<FBoneIndexType> & InOutRequiredBones) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114902)

<a id="sym-115550"></a>

## UChaosClothComponent::FinalizeBoneTransform

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 370 · prototype

```
UE_API void UChaosClothComponent::FinalizeBoneTransform()
```

[Разбор связанной реализации](symbols-0115.md#sym-114903)

<a id="sym-115551"></a>

## UChaosClothComponent::RegisterOnBoneTransformsFinalizedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 371 · prototype

```
UE_API FDelegateHandle UChaosClothComponent::RegisterOnBoneTransformsFinalizedDelegate(const FOnBoneTransformsFinalizedMultiCast::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0115.md#sym-114904)

<a id="sym-115552"></a>

## UChaosClothComponent::UnregisterOnBoneTransformsFinalizedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 372 · prototype

```
UE_API void UChaosClothComponent::UnregisterOnBoneTransformsFinalizedDelegate(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-0115.md#sym-114905)

<a id="sym-115553"></a>

## UChaosClothComponent::GetSimulationName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 376 · function

```
FString UChaosClothComponent::GetSimulationName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–376

```
376 Возвращает GetName()
```

<a id="sym-115554"></a>

## UChaosClothComponent::GetSimulationAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 377 · function

```
FDataflowSimulationAsset & UChaosClothComponent::GetSimulationAsset()
```

Границы Ctags · строки 377–377

```
377 Возвращает SimulationAsset
```

<a id="sym-115555"></a>

## UChaosClothComponent::GetSimulationAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 378 · function

```
const FDataflowSimulationAsset & UChaosClothComponent::GetSimulationAsset() const
```

Границы Ctags · строки 378–378

```
378 Возвращает SimulationAsset
```

<a id="sym-115556"></a>

## UChaosClothComponent::GetSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 379 · prototype

```
UE_API FDataflowSimulationProxy * UChaosClothComponent::GetSimulationProxy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114931)

<a id="sym-115557"></a>

## UChaosClothComponent::GetSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 380 · prototype

```
UE_API const FDataflowSimulationProxy * UChaosClothComponent::GetSimulationProxy() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114932)

<a id="sym-115558"></a>

## UChaosClothComponent::BuildSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 381 · prototype

```
UE_API void UChaosClothComponent::BuildSimulationProxy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114923)

<a id="sym-115559"></a>

## UChaosClothComponent::ResetSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 382 · prototype

```
UE_API void UChaosClothComponent::ResetSimulationProxy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114924)

<a id="sym-115560"></a>

## UChaosClothComponent::WriteToSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 383 · prototype

```
UE_API void UChaosClothComponent::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-0115.md#sym-114926)

<a id="sym-115561"></a>

## UChaosClothComponent::ReadFromSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 384 · prototype

```
UE_API void UChaosClothComponent::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-0115.md#sym-114927)

<a id="sym-115562"></a>

## UChaosClothComponent::PreProcessSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 385 · prototype

```
UE_API void UChaosClothComponent::PreProcessSimulation(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0115.md#sym-114925)

<a id="sym-115563"></a>

## UChaosClothComponent::PostProcessSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 386 · prototype

```
UE_API void UChaosClothComponent::PostProcessSimulation(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0115.md#sym-114928)

<a id="sym-115564"></a>

## UChaosClothComponent::GetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 390 · function

```
const USkinnedMeshComponent & UChaosClothComponent::GetOwnerComponent() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 390–393

```
392 Возвращает *this
```

<a id="sym-115565"></a>

## UChaosClothComponent::GetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 394 · prototype

```
UE_API const FReferenceSkeleton * UChaosClothComponent::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114929)

<a id="sym-115566"></a>

## UChaosClothComponent::GetAssets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 395 · function

```
TArray<const UChaosClothAssetBase * > UChaosClothComponent::GetAssets() const
```

AST · строки 395–398

```
397 Возвращает GetAsset() ? TArray<const UChaosClothAssetBase*>{ GetAsset() } : TArray<const UChaosClothAssetBase*>{}
```

<a id="sym-115567"></a>

## UChaosClothComponent::GetSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 399 · prototype

```
UE_API int32 UChaosClothComponent::GetSimulationGroupId(const UChaosClothAssetBase * InAsset,int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114930)

<a id="sym-115568"></a>

## UChaosClothComponent::GetPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 400 · function

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UChaosClothComponent::GetPropertyCollections(const UChaosClothAssetBase * InAsset,int32 ModelIndex) const
```

Границы Ctags · строки 400–404

```
402 Вызывает checkf(GetSimulationGroupId(InAsset, ModelIndex) != INDEX_NONE, TEXT("Invalid arguments"))
403 Возвращает GetPropertyCollections(ModelIndex)
```

<a id="sym-115569"></a>

## UChaosClothComponent::ClearPropertyCollectionsDirtyFlags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 405 · prototype

```
UE_API void UChaosClothComponent::ClearPropertyCollectionsDirtyFlags(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114916)

<a id="sym-115570"></a>

## UChaosClothComponent::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 406 · prototype

```
UE_API bool UChaosClothComponent::HasAnySimulationMeshData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114906)

<a id="sym-115571"></a>

## UChaosClothComponent::CreateClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 410 · prototype

```
UE_API TSharedPtr<UE::Chaos::ClothAsset::FClothSimulationProxy> UChaosClothComponent::CreateClothSimulationProxy()
```

[Разбор связанной реализации](symbols-0115.md#sym-114907)

Комментарий исходника

```
Override this function for setting up custom simulation proxies when the component is registered.
```

<a id="sym-115572"></a>

## UChaosClothComponent::CreateClothSimulationProxyImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 413 · prototype

```
UE_API void UChaosClothComponent::CreateClothSimulationProxyImpl()
```

[Разбор связанной реализации](symbols-0115.md#sym-114908)

<a id="sym-115573"></a>

## UChaosClothComponent::StartNewParallelSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 414 · prototype

```
UE_API void UChaosClothComponent::StartNewParallelSimulation(float DeltaTime)
```

[Разбор связанной реализации](symbols-0115.md#sym-114915)

<a id="sym-115574"></a>

## UChaosClothComponent::HandleExistingParallelSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 415 · prototype

```
UE_API void UChaosClothComponent::HandleExistingParallelSimulation()
```

[Разбор связанной реализации](symbols-0115.md#sym-114918)

<a id="sym-115575"></a>

## UChaosClothComponent::ShouldWaitForParallelSimulationInTickComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 416 · prototype

```
UE_API bool UChaosClothComponent::ShouldWaitForParallelSimulationInTickComponent() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114919)

<a id="sym-115576"></a>

## UChaosClothComponent::ShouldUseEndTickWait

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 417 · prototype

```
bool UChaosClothComponent::ShouldUseEndTickWait() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114891)

<a id="sym-115577"></a>

## UChaosClothComponent::UpdateComponentSpaceTransforms

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 418 · prototype

```
UE_API void UChaosClothComponent::UpdateComponentSpaceTransforms()
```

[Разбор связанной реализации](symbols-0115.md#sym-114920)

<a id="sym-115578"></a>

## UChaosClothComponent::UpdateVisibility

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 419 · prototype

```
UE_API void UChaosClothComponent::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0115.md#sym-114921)

<a id="sym-115579"></a>

## UChaosClothComponent::UpdateClothTeleport

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 420 · prototype

```
UE_API void UChaosClothComponent::UpdateClothTeleport()
```

[Разбор связанной реализации](symbols-0115.md#sym-114917)

<a id="sym-115580"></a>

## UChaosClothComponent::RefreshAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 423 · prototype

```
void UChaosClothComponent::RefreshAsset()
```

[Разбор связанной реализации](symbols-0115.md#sym-114879)

Комментарий исходника

```
Sync the editor-only Asset alias from the underlying SkinnedAsset.
```

<a id="sym-115581"></a>

## UChaosClothComponent::RegisterEndTick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponent.h, строка 426 · prototype

```
void UChaosClothComponent::RegisterEndTick(bool bRegister)
```

[Разбор связанной реализации](symbols-0115.md#sym-114895)

Комментарий исходника

```
Register/unregister the TG_LastDemotable wait tick. Drives registration from the in-tick wait CVar gate.
```

<a id="sym-115582"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 27 · prototype

```
const USkinnedMeshComponent & UE::Chaos::ClothAsset::IClothComponentAdapter::GetOwnerComponent() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115583"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 30 · prototype

```
FCollisionSources & UE::Chaos::ClothAsset::IClothComponentAdapter::GetCollisionSources() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115584"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetAssets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 33 · prototype

```
TArray<const UChaosClothAssetBase * > UE::Chaos::ClothAsset::IClothComponentAdapter::GetAssets() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115585"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetActiveClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 36 · function

```
TSharedPtr<const FChaosClothSimulationModel> UE::Chaos::ClothAsset::IClothComponentAdapter::GetActiveClothSimulationModel(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

AST · строки 36–39

```
38 Возвращает Asset ? Asset->GetClothSimulationModel(ModelIndex) : nullptr
```

<a id="sym-115586"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 42 · prototype

```
int32 UE::Chaos::ClothAsset::IClothComponentAdapter::GetSimulationGroupId(const UChaosClothAssetBase * Asset,int32 ModelId) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115587"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetNextLinkedSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 51 · function

```
int32 UE::Chaos::ClothAsset::IClothComponentAdapter::GetNextLinkedSimulationGroupId(int32 PrevSimulationGroupId) const
```

AST · строки 51–51

```
51 Возвращает INDEX_NONE
```

<a id="sym-115588"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 54 · prototype

```
const FReferenceSkeleton * UE::Chaos::ClothAsset::IClothComponentAdapter::GetReferenceSkeleton() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115589"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetClothTeleportMode

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 57 · prototype

```
EClothingTeleportMode UE::Chaos::ClothAsset::IClothComponentAdapter::GetClothTeleportMode() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115590"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::IsSimulationEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 60 · prototype

```
bool UE::Chaos::ClothAsset::IClothComponentAdapter::IsSimulationEnabled() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115591"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::IsSimulationSuspended

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 63 · prototype

```
bool UE::Chaos::ClothAsset::IClothComponentAdapter::IsSimulationSuspended() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115592"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::NeedsResetRestLengths

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 66 · prototype

```
bool UE::Chaos::ClothAsset::IClothComponentAdapter::NeedsResetRestLengths() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115593"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetRestLengthsMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 69 · prototype

```
const FString & UE::Chaos::ClothAsset::IClothComponentAdapter::GetRestLengthsMorphTargetName() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115594"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetClothGeometryScale

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 72 · prototype

```
float UE::Chaos::ClothAsset::IClothComponentAdapter::GetClothGeometryScale() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115595"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 75 · prototype

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UE::Chaos::ClothAsset::IClothComponentAdapter::GetPropertyCollections(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115596"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::GetSolverPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 78 · prototype

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UE::Chaos::ClothAsset::IClothComponentAdapter::GetSolverPropertyCollections() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115597"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::ClearPropertyCollectionsDirtyFlags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 81 · function

```
void UE::Chaos::ClothAsset::IClothComponentAdapter::ClearPropertyCollectionsDirtyFlags(int32 LodIndex) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-115598"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 84 · prototype

```
bool UE::Chaos::ClothAsset::IClothComponentAdapter::HasAnySimulationMeshData(int32 LodIndex) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115599"></a>

## UE::Chaos::ClothAsset::IClothComponentAdapter::~IClothComponentAdapter

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothComponentAdapter.h, строка 87 · prototype

```
UE::Chaos::ClothAsset::IClothComponentAdapter::~IClothComponentAdapter()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115600"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 40 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethers(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & WeightMap,const bool bGeodesicTethers,const FVector2f & MaxDistanceValue=FVector2f (0.f,1.f))
```

[Разбор связанной реализации](symbols-0115.md#sym-114980)

Комментарий исходника

```
Generate tether data.
```

<a id="sym-115601"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 41 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromSelectionSet(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & FixedEndSet,const bool bGeodesicTethers)
```

[Разбор связанной реализации](symbols-0115.md#sym-114981)

<a id="sym-115602"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromCustomSelectionSets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 43 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromCustomSelectionSets(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & FixedEndSet,const TArray<TPair<FName,FName>> & CustomTetherEndSets,const bool bGeodesicTethers)
```

[Разбор связанной реализации](symbols-0115.md#sym-114982)

Комментарий исходника

```
@param CustomTetherEndSets: First element of each pair is DynamicSet, second is FixedSet
```

<a id="sym-115603"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 46 · prototype

```
FPointWeightMap UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap(const FCollectionClothConstFacade & ClothFacade,const::Chaos::Softs::FCollectionPropertyConstFacade & PropertyFacade,const int32 NumLodSimVertices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114984)

Комментарий исходника

```
Retrieve the MaxDistance weight map from the cloth facades. Return an empty map if the collection doesn't match the requested NumLodSimVertices.
```

<a id="sym-115604"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 48 · prototype

```
FPointWeightMap UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const int32 NumLodSimVertices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114983)

Комментарий исходника

```
Retrieve the MaxDistance weight map from the cloth collection. Return an empty map if the collection doesn't match the requested NumLodSimVertices.
```

<a id="sym-115605"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 51 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex(const TArray<int32> & UsedBones,const FReferenceSkeleton & ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-0115.md#sym-114985)

Комментарий исходника

```
Calculate ReferenceBone from bone closest to the root of all used bones
```

<a id="sym-115606"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 53 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const FReferenceSkeleton & ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-0115.md#sym-114986)

Комментарий исходника

```
Calculate ReferenceBone from bone closest to the root of all used weighted sim bones in a collection
```

<a id="sym-115607"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 66 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible(const FCollectionClothConstFacade & Cloth1,const FCollectionClothConstFacade & Cloth2,FSoftObjectPath & OutMergedSkeletalMeshPath,TArray<int32> & OutBoneIndicesRemapCloth1,TArray<int32> & OutBoneIndicesRemapCloth2,FText * OutIncompatibleErrorDetails=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114987)

Комментарий исходника

```
Determine if skeletal meshes on two different cloth collections are compatible (one's reference skeleton is a subset of the other).
 If they are, determine which skeletal mesh is the superset, and calculate remap indices that can be used to remap bone indices from
 the subset collection to the superset skeletal mesh.
 @param Cloth1 The cloth facade for the first cloth collection.
 @param Cloth2 The cloth facade for the second cloth collection.
 @param OutMergedSkeletalMeshPath The superset skeletal mesh used as reference skeleton, either Cloth1 or Cloth2's skeletal mesh path.
 @param OutBoneIndicesRemapCloth1 Remap indices to convert Cloth1 BoneIndices to OutMergedSkeletalMeshPath's ref skeleton. Empty if no remapping is required.
 @param OutBoneIndicesRemapCloth2 Remap indices to convert Cloth2 BoneIndices to OutMergedSkeletalMeshPath's ref skeleton. Empty if no remapping is required.
 @param OutIncompatibleErrorDetails optional text describing why the skeletal meshes aren't compatible (empty if no error).
 @return Whether or not the collections are compatible.
```

<a id="sym-115608"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::RemapBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 77 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothEngineTools::RemapBoneIndices(FCollectionClothFacade & Cloth,const TArray<int32> & BoneIndicesRemap,const int32 SimVertex3DOffset=0,const int32 RenderVertexOffset=0)
```

[Разбор связанной реализации](symbols-0115.md#sym-114992)

Комментарий исходника

```
Remap Bone indices for a cloth collection using remap array calculated by CalculateRemappedBoneIndicesIfCompatible. 
Only vertices beginning with the provided Offsets will be remapped (can be set to non-zero to remap after merging collections)
```

<a id="sym-115609"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::BuildSimPreviewRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 86 · prototype

```
UE_API TUniquePtr<FSkeletalMeshRenderData> UE::Chaos::ClothAsset::FClothEngineTools::BuildSimPreviewRenderData(const UChaosClothAssetBase & Asset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114995)

Комментарий исходника

```
Build a FSkeletalMeshRenderData from the asset's simulation model vertex data.
Used for preview rendering (thumbnails) when the asset has no render data.
@param Asset The cloth asset base to build preview render data from.
@return The built render data, or nullptr if the asset has no valid simulation models.
```

<a id="sym-115610"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetSimPreviewMaterial

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 89 · prototype

```
UE_API UMaterialInterface * UE::Chaos::ClothAsset::FClothEngineTools::GetSimPreviewMaterial()
```

[Разбор связанной реализации](symbols-0115.md#sym-114996)

Комментарий исходника

```
Load the default material for sim-model preview rendering (CameraLitDoubleSided).
```

<a id="sym-115611"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CopySimMeshToSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 96 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FClothEngineTools::CopySimMeshToSimAccessoryMesh(const FName & AccessoryMeshName,FCollectionClothFacade & ToCloth,const FCollectionClothConstFacade & FromCloth,bool bUseSimImportVertexID,FText * OutIncompatibleErrorDetails=nullptr)
```

[Разбор связанной реализации](symbols-0115.md#sym-114993)

Комментарий исходника

```
Create a new SimAccessoryMesh by copying the SimMesh data from one collection into another.
 Optionally use SimImportVertexID to match data rather than a straight copy of SimVertices3D.
 Any unmatched vertices will copy the data from the existing Sim Mesh.
 Returns the newly created accessory mesh's index
```

<a id="sym-115612"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::TrimClothCollectionOnCook

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 107 · prototype

```
UE_API TSharedRef<const FManagedArrayCollection> UE::Chaos::ClothAsset::FClothEngineTools::TrimClothCollectionOnCook(const FString & AssetName,const TSharedRef<const FManagedArrayCollection> & ClothCollection,bool bLog)
```

[Разбор связанной реализации](symbols-0115.md#sym-114997)

Комментарий исходника

```
Return a cook-trimmed copy of a cloth collection, or the cloth collection itself when trimming is disabled.
Falls back to the input collection when p.ClothCollectionOnlyCookRequiredFacades is disabled.
@param AssetName Label used when logging the trim result.
@param ClothCollection Source collection to trim.
@param bLog Pass false to avoid log entries (the cooker calls Serialize twice per package).
@return The trimmed collection, or the input collection when trimming is disabled.
```

<a id="sym-115613"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetCookedAssetPath

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothEngineTools.h, строка 117 · prototype

```
UE_API FString UE::Chaos::ClothAsset::FClothEngineTools::GetCookedAssetPath(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0115.md#sym-114998)

Комментарий исходника

```
Return the underlying asset path for a save archive, stripping the PackageHarvester wrapper where necessary.
@param Ar Cook save archive to inspect.
@return The unwrapped asset path, or Ar.GetArchiveName() unchanged when no wrapper is present.
```

<a id="sym-115614"></a>

## FChaosClothAssetLodTransitionDataCache::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothLodTransitionDataCache.h, строка 21 · prototype

```
bool FChaosClothAssetLodTransitionDataCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0115.md#sym-114999)

Комментарий исходника

```
Custom serialize for MD5Hash
```

<a id="sym-115615"></a>

## FChaosClothSimulationLodModel::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 79 · prototype

```
bool FChaosClothSimulationLodModel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0116.md#sym-115101)

Комментарий исходника

```
Custom serialize for weight maps
```

<a id="sym-115616"></a>

## FChaosClothSimulationLodModel::GetResourceSizeEx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 81 · prototype

```
void FChaosClothSimulationLodModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0116.md#sym-115102)

<a id="sym-115617"></a>

## FChaosClothSimulationLodModel::CalcMaxBoneInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 84 · prototype

```
int32 FChaosClothSimulationLodModel::CalcMaxBoneInfluences() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115103)

Комментарий исходника

```
Calculate the maximum number of bone influences used by the skinning weights.
```

<a id="sym-115618"></a>

## FChaosClothSimulationModel::FChaosClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 121 · prototype

```
FChaosClothSimulationModel::FChaosClothSimulationModel()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115619"></a>

## FChaosClothSimulationModel::FChaosClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 122 · prototype

```
FChaosClothSimulationModel::FChaosClothSimulationModel(const TArray<TSharedRef<const FManagedArrayCollection>> & ClothCollections,const FReferenceSkeleton & ReferenceSkeleton,TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache=nullptr)
```

[Разбор связанной реализации](symbols-0116.md#sym-115104)

<a id="sym-115620"></a>

## FChaosClothSimulationModel::GetNumLods

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 124 · function

```
int32 FChaosClothSimulationModel::GetNumLods() const
```

Возвращает результат ClothSimulationLodModels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает ClothSimulationLodModels.Num()
```

<a id="sym-115621"></a>

## FChaosClothSimulationModel::IsValidLodIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 126 · function

```
bool FChaosClothSimulationModel::IsValidLodIndex(int32 LodIndex) const
```

Возвращает результат ClothSimulationLodModels.IsValidIndex с аргументами LodIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает ClothSimulationLodModels.IsValidIndex(LodIndex)
```

<a id="sym-115622"></a>

## FChaosClothSimulationModel::GetNumVertices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 128 · function

```
int32 FChaosClothSimulationModel::GetNumVertices(int32 LodIndex) const
```

AST · строки 128–128

```
128 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].Positions.Num() : 0
```

<a id="sym-115623"></a>

## FChaosClothSimulationModel::GetNumTriangles

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 129 · function

```
int32 FChaosClothSimulationModel::GetNumTriangles(int32 LodIndex) const
```

AST · строки 129–129

```
129 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].Indices.Num() / 3 : 0
```

<a id="sym-115624"></a>

## FChaosClothSimulationModel::GetPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 131 · function

```
TConstArrayView<FVector3f> FChaosClothSimulationModel::GetPositions(int32 LodIndex) const
```

AST · строки 131–131

```
131 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].Positions : TConstArrayView<FVector3f>()
```

<a id="sym-115625"></a>

## FChaosClothSimulationModel::GetPatternPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 132 · function

```
TConstArrayView<FVector2f> FChaosClothSimulationModel::GetPatternPositions(int32 LodIndex) const
```

AST · строки 132–132

```
132 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].PatternPositions : TConstArrayView<FVector2f>()
```

<a id="sym-115626"></a>

## FChaosClothSimulationModel::GetNormals

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 133 · function

```
TConstArrayView<FVector3f> FChaosClothSimulationModel::GetNormals(int32 LodIndex) const
```

AST · строки 133–133

```
133 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].Normals : TConstArrayView<FVector3f>()
```

<a id="sym-115627"></a>

## FChaosClothSimulationModel::GetIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 134 · function

```
TConstArrayView<uint32> FChaosClothSimulationModel::GetIndices(int32 LodIndex) const
```

AST · строки 134–134

```
134 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].Indices : TConstArrayView<uint32>()
```

<a id="sym-115628"></a>

## FChaosClothSimulationModel::GetPatternIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 135 · function

```
TConstArrayView<uint32> FChaosClothSimulationModel::GetPatternIndices(int32 LodIndex) const
```

AST · строки 135–135

```
135 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].PatternIndices : TConstArrayView<uint32>()
```

<a id="sym-115629"></a>

## FChaosClothSimulationModel::GetPatternToWeldedIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 136 · function

```
TConstArrayView<uint32> FChaosClothSimulationModel::GetPatternToWeldedIndices(int32 LodIndex) const
```

AST · строки 136–136

```
136 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].PatternToWeldedIndices : TConstArrayView<uint32>()
```

<a id="sym-115630"></a>

## FChaosClothSimulationModel::GetBoneData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 137 · function

```
TConstArrayView<FClothVertBoneData> FChaosClothSimulationModel::GetBoneData(int32 LodIndex) const
```

AST · строки 137–137

```
137 Возвращает IsValidLodIndex(LodIndex) ? ClothSimulationLodModels[LodIndex].BoneData : TConstArrayView<FClothVertBoneData>()
```

<a id="sym-115631"></a>

## FChaosClothSimulationModel::GetTethers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 138 · prototype

```
TArray<TConstArrayView<TTuple<int32,int32,float>>> FChaosClothSimulationModel::GetTethers(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115107)

<a id="sym-115632"></a>

## FChaosClothSimulationModel::CalculateLODTransitionUpDownData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 140 · prototype

```
void FChaosClothSimulationModel::CalculateLODTransitionUpDownData(TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache=nullptr)
```

[Разбор связанной реализации](symbols-0116.md#sym-115108)

<a id="sym-115633"></a>

## FChaosClothSimulationModel::GetResourceSizeEx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 142 · prototype

```
void FChaosClothSimulationModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0116.md#sym-115109)

<a id="sym-115634"></a>

## FChaosClothSimulationModel::RemapBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationModel.h, строка 145 · prototype

```
void FChaosClothSimulationModel::RemapBoneIndices(const TArray<int32> & BoneMap)
```

[Разбор связанной реализации](symbols-0116.md#sym-115110)

Комментарий исходника

```
Remap used bones to a new skeleton.
```

<a id="sym-115635"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 51 · prototype

```
UE_API UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy(const IClothComponentAdapter & ClothComponentAdapter)
```

[Разбор связанной реализации](symbols-0116.md#sym-115116)

<a id="sym-115636"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::~FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 52 · prototype

```
UE_API UE::Chaos::ClothAsset::FClothSimulationProxy::~FClothSimulationProxy()
```

[Разбор связанной реализации](symbols-0116.md#sym-115117)

<a id="sym-115637"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 54 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-115638"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 55 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy(const FClothSimulationProxy &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-115639"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 56 · prototype

```
UE::Chaos::ClothAsset::FClothSimulationProxy::FClothSimulationProxy(FClothSimulationProxy &&)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-115640"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 57 · prototype

```
FClothSimulationProxy & UE::Chaos::ClothAsset::FClothSimulationProxy::operator =(const FClothSimulationProxy &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-115641"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 58 · prototype

```
FClothSimulationProxy & UE::Chaos::ClothAsset::FClothSimulationProxy::operator =(FClothSimulationProxy &&)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-115642"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 60 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructor()
```

[Разбор связанной реализации](symbols-0116.md#sym-115118)

<a id="sym-115643"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::Tick_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 63 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothSimulationProxy::Tick_GameThread(float DeltaTime)
```

[Разбор связанной реализации](symbols-0116.md#sym-115133)

Комментарий исходника

```
Start the simulation if it isn't paused or suspended and return true, or simply update the existing simulation data and return false otherwise.
```

<a id="sym-115644"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteParallelSimulation_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 66 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteParallelSimulation_GameThread()
```

[Разбор связанной реализации](symbols-0116.md#sym-115135)

Комментарий исходника

```
Wait for the parallel task to complete if one was running, and update the simulation data.
```

<a id="sym-115645"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::IsParallelSimulationTaskValid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 69 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationProxy::IsParallelSimulationTaskValid() const
```

Возвращает результат IsValidRef с аргументами ParallelTask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает IsValidRef(ParallelTask)
```

<a id="sym-115646"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 76 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_GameThread(float DeltaTime,bool bForceWaitForInitialization=false)
```

[Разбор связанной реализации](symbols-0116.md#sym-115127)

Комментарий исходника

```
Prepare the proxy before the simulation is setup. For specialized usage when not calling Tick_GameThread. 
@param bForceWaitForInitialization will ignore the value of p.ChaosClothAsset.WaitForAsyncClothInitialization and force waiting for any in flight initialization, guaranteeing successful preprocessing..
```

<a id="sym-115647"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PreSimulate_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 78 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothSimulationProxy::PreSimulate_GameThread(float DeltaTime)
```

[Разбор связанной реализации](symbols-0116.md#sym-115129)

Комментарий исходника

```
Prepare the simulation data. For specialized usage when not calling Tick_GameThread.
```

<a id="sym-115648"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostSimulate_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 84 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::PostSimulate_GameThread(TMap<int32,FClothSimulData> * OutClothSimulDataOverride=nullptr)
```

[Разбор связанной реализации](symbols-0116.md#sym-115130)

Комментарий исходника

```
Write data back onto the game thread once the simulation is done.
For specialized usage when not calling Tick_GameThread.
@param OutClothSimulDataOverride An optional override to store the resulting simulation data, or nullptr to use the internally owned map insted.
```

<a id="sym-115649"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostProcess_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 90 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::PostProcess_GameThread(TMap<int32,FClothSimulData> * OutClothSimulDataOverride=nullptr)
```

[Разбор связанной реализации](symbols-0116.md#sym-115131)

Комментарий исходника

```
Post setup, required for when the simulation didn't run.
For specialized usage when not calling Tick_GameThread.
@param OutClothSimulDataOverride An optional override to store the resulting simulation data, or nullptr to use the internally owned map insted.
```

<a id="sym-115650"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::ForcePendingReset_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 93 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::ForcePendingReset_GameThread()
```

[Разбор связанной реализации](symbols-0116.md#sym-115132)

Комментарий исходника

```
Force a pending cloth reset. For specialized usage when not calling Tick_GameThread.
```

<a id="sym-115651"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::HardResetSimulation_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 96 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::HardResetSimulation_GameThread()
```

[Разбор связанной реализации](symbols-0116.md#sym-115126)

Комментарий исходника

```
Hard reset the simulation after config changes.
```

<a id="sym-115652"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetCurrentSimulationData_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 103 · prototype

```
UE_API const TMap<int32,FClothSimulData> & UE::Chaos::ClothAsset::FClothSimulationProxy::GetCurrentSimulationData_AnyThread() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115140)

Комментарий исходника

```
Return a map of all simulation data as used by the skeletal rendering code.
The map key is the rendering section's cloth index as set in FSkelMeshRenderSection::CorrespondClothAssetIndex,
which is 0 for the entire cloth component since all of its sections share the same simulation data.
```

<a id="sym-115653"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::CalculateBounds_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 105 · prototype

```
UE_API FBoxSphereBounds UE::Chaos::ClothAsset::FClothSimulationProxy::CalculateBounds_AnyThread() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115141)

<a id="sym-115654"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetClothVisualization

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 107 · prototype

```
UE_API const::Chaos::FClothVisualizationNoGC * UE::Chaos::ClothAsset::FClothSimulationProxy::GetClothVisualization() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115142)

<a id="sym-115655"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumCloths

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 109 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumCloths() const
```

AST · строки 109–109

```
109 Возвращает NumCloths
```

<a id="sym-115656"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumKinematicParticles

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 110 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumKinematicParticles() const
```

AST · строки 110–110

```
110 Возвращает NumKinematicParticles
```

<a id="sym-115657"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumDynamicParticles

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 111 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumDynamicParticles() const
```

AST · строки 111–111

```
111 Возвращает NumDynamicParticles
```

<a id="sym-115658"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 112 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumIterations() const
```

AST · строки 112–112

```
112 Возвращает NumIterations
```

<a id="sym-115659"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumSubsteps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 113 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumSubsteps() const
```

AST · строки 113–113

```
113 Возвращает NumSubsteps
```

<a id="sym-115660"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumLinearSolveIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 114 · function

```
int32 UE::Chaos::ClothAsset::FClothSimulationProxy::GetNumLinearSolveIterations() const
```

AST · строки 114–114

```
114 Возвращает LastLinearSolveIterations
```

<a id="sym-115661"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetLinearSolveError

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 115 · function

```
float UE::Chaos::ClothAsset::FClothSimulationProxy::GetLinearSolveError() const
```

AST · строки 115–115

```
115 Возвращает LastLinearSolveError
```

<a id="sym-115662"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::GetSimulationTime

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 116 · function

```
float UE::Chaos::ClothAsset::FClothSimulationProxy::GetSimulationTime() const
```

AST · строки 116–116

```
116 Возвращает SimulationTime
```

<a id="sym-115663"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::IsTeleported

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 117 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationProxy::IsTeleported() const
```

AST · строки 117–117

```
117 Возвращает bIsTeleported
```

<a id="sym-115664"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::HasCacheData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 119 · function

```
bool UE::Chaos::ClothAsset::FClothSimulationProxy::HasCacheData() const
```

Возвращает результат CacheData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает CacheData.IsValid()
```

<a id="sym-115665"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructorInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 122 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::PostConstructorInternal(bool bAsyncInitialization)
```

[Разбор связанной реализации](symbols-0116.md#sym-115119)

<a id="sym-115666"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::Tick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 123 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::Tick()
```

[Разбор связанной реализации](symbols-0116.md#sym-115134)

<a id="sym-115667"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 124 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::WriteSimulationData(TMap<int32,FClothSimulData> * OutClothSimulDataOverride=nullptr)
```

[Разбор связанной реализации](symbols-0116.md#sym-115137)

<a id="sym-115668"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::InitializeConfigs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 125 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::InitializeConfigs()
```

[Разбор связанной реализации](symbols-0116.md#sym-115143)

<a id="sym-115669"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_Internal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 127 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::PreProcess_Internal(float DeltaTime)
```

[Разбор связанной реализации](symbols-0116.md#sym-115128)

<a id="sym-115670"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::FillSimulationContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 130 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::FillSimulationContext(float DeltaTime,bool bIsInitialization=false)
```

[Разбор связанной реализации](symbols-0116.md#sym-115144)

<a id="sym-115671"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 133 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::BeginInitialization_GameThread()
```

[Разбор связанной реализации](symbols-0116.md#sym-115120)

Комментарий исходника

```
Begin proxy initialization. Can't be done in parallel.
```

<a id="sym-115672"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::ExecuteInitialization

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 135 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::ExecuteInitialization()
```

[Разбор связанной реализации](symbols-0116.md#sym-115123)

Комментарий исходника

```
Thread-safe part of Initialization.
```

<a id="sym-115673"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::WaitForParallelInitialization_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 137 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::WaitForParallelInitialization_GameThread()
```

[Разбор связанной реализации](symbols-0116.md#sym-115124)

Комментарий исходника

```
Wait for any in-flight initialization.
```

<a id="sym-115674"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteInitialization_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 139 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::CompleteInitialization_GameThread()
```

[Разбор связанной реализации](symbols-0116.md#sym-115125)

Комментарий исходника

```
Wait for any in-flight initialization and complete the initialization process. Can't be done in parallel.
```

<a id="sym-115675"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::ShouldEnableSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 141 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothSimulationProxy::ShouldEnableSolver(bool bSolverCurrentlyEnabled) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115145)

<a id="sym-115676"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::UpdateClothLODs

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 142 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothSimulationProxy::UpdateClothLODs()
```

[Разбор связанной реализации](symbols-0116.md#sym-115136)

<a id="sym-115677"></a>

## UE::Chaos::ClothAsset::FClothSimulationProxy::AdvanceSolverDatas

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/ClothSimulationProxy.h, строка 145 · function

```
void UE::Chaos::ClothAsset::FClothSimulationProxy::AdvanceSolverDatas(const float DeltaTime)
```

Передаёт управление Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Tick()
```

<a id="sym-115678"></a>

## UClothAssetSkeletalMeshConverter::ExportToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/SkeletalMeshConverterClassProvider.h, строка 18 · prototype

```
bool UClothAssetSkeletalMeshConverter::ExportToSkeletalMesh(const class UChaosClothAssetBase & ClothAssetBase,class USkeletalMesh & SkeletalMesh) const
```

Явное объявление · строки 18–18

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-115679"></a>

## IClothAssetSkeletalMeshConverterClassProvider::GetClothAssetSkeletalMeshConverter

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Public/ChaosClothAsset/SkeletalMeshConverterClassProvider.h, строка 32 · prototype

```
TSubclassOf<UClothAssetSkeletalMeshConverter> IClothAssetSkeletalMeshConverterClassProvider::GetClothAssetSkeletalMeshConverter() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115680"></a>

## AChaosClothPreviewActor_Internal::AChaosClothPreviewActor_Internal

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 21 · prototype

```
AChaosClothPreviewActor_Internal::AChaosClothPreviewActor_Internal()
```

[Разбор связанной реализации](symbols-0116.md#sym-115722)

<a id="sym-115681"></a>

## AChaosClothPreviewActor_Internal::GetClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 23 · function

```
UChaosClothComponent * AChaosClothPreviewActor_Internal::GetClothComponent() const
```

AST · строки 23–26

```
25 Возвращает ClothComponent
```

<a id="sym-115682"></a>

## UE::Chaos::ClothAsset::FThumbnailScene_Internal::FThumbnailScene_Internal

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 41 · prototype

```
UE::Chaos::ClothAsset::FThumbnailScene_Internal::FThumbnailScene_Internal()
```

[Разбор связанной реализации](symbols-0116.md#sym-115723)

<a id="sym-115683"></a>

## UE::Chaos::ClothAsset::FThumbnailScene_Internal::SetClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 43 · prototype

```
void UE::Chaos::ClothAsset::FThumbnailScene_Internal::SetClothAsset(UChaosClothAssetBase * InClothAsset)
```

[Разбор связанной реализации](symbols-0116.md#sym-115724)

<a id="sym-115684"></a>

## UE::Chaos::ClothAsset::FThumbnailScene_Internal::GetViewMatrixParameters

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 45 · prototype

```
void UE::Chaos::ClothAsset::FThumbnailScene_Internal::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115725)

<a id="sym-115685"></a>

## UChaosClothAssetThumbnailRenderer_Internal::Draw

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 61 · prototype

```
void UChaosClothAssetThumbnailRenderer_Internal::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * Viewport,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0116.md#sym-115726)

<a id="sym-115686"></a>

## UChaosClothAssetThumbnailRenderer_Internal::CanVisualizeAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 62 · prototype

```
bool UChaosClothAssetThumbnailRenderer_Internal::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0116.md#sym-115727)

<a id="sym-115687"></a>

## UChaosClothAssetThumbnailRenderer_Internal::GetThumbnailRenderFrequency

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 63 · prototype

```
EThumbnailRenderFrequency UChaosClothAssetThumbnailRenderer_Internal::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115728)

<a id="sym-115688"></a>

## UChaosClothAssetThumbnailRenderer_Internal::BeginDestroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Internal/ChaosClothAsset/ClothAssetThumbnailRenderer.h, строка 65 · prototype

```
void UChaosClothAssetThumbnailRenderer_Internal::BeginDestroy()
```

[Разбор связанной реализации](symbols-0116.md#sym-115729)

<a id="sym-115689"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::StartupModule

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ChaosClothAssetToolsModule.cpp, строка 27 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::StartupModule()
```

AST · строки 27–41

```
30 Вызывает FClothAssetEditorStyle::Get()
31 Вызывает FClothComponentEditorStyle::Get()
34 Вызывает IModularFeatures::Get().RegisterModularFeature(IClothingAssetExporterClassProvider::FeatureName, static_cast<IClothingAssetExporterClassProvider*>(this))
35 Вызывает IModularFeatures::Get().RegisterModularFeature(IClothAssetSkeletalMeshConverterClassProvider::FeatureName, static_cast<IClothAssetSkeletalMeshConverterClassProvider*>(this))
36 Вызывает IModularFeatures::Get().RegisterModularFeature(IClothingAssetFactoryProvider::FeatureName, static_cast<IClothingAssetFactoryProvider*>(this))
37 Вызывает IModularFeatures::Get().RegisterModularFeature(FClothingSystemEditorInterfaceModule::ExtenderFeatureName, &SKMSimulationEditorExtender)
40 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UChaosClothAsset::StaticClass(), UChaosClothAssetThumbnailRenderer_Internal::StaticClass())
```

<a id="sym-115690"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::ShutdownModule

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ChaosClothAssetToolsModule.cpp, строка 43 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::ShutdownModule()
```

AST · строки 43–56

```
45 Если (UObjectInitialized())
48   Вызывает IModularFeatures::Get().UnregisterModularFeature(IClothingAssetExporterClassProvider::FeatureName, static_cast<IClothingAssetExporterClassProvider*>(this))
49   Вызывает IModularFeatures::Get().UnregisterModularFeature(IClothAssetSkeletalMeshConverterClassProvider::FeatureName, static_cast<IClothAssetSkeletalMeshConverterClassProvider*>(this))
50   Вызывает IModularFeatures::Get().UnregisterModularFeature(IClothingAssetFactoryProvider::FeatureName, static_cast<IClothingAssetFactoryProvider*>(this))
51   Вызывает IModularFeatures::Get().UnregisterModularFeature(FClothingSystemEditorInterfaceModule::ExtenderFeatureName, &SKMSimulationEditorExtender)
54   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UChaosClothAsset::StaticClass())
```

<a id="sym-115691"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::GetClothingAssetExporterClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ChaosClothAssetToolsModule.cpp, строка 59 · function

```
TSubclassOf<UClothingAssetExporter> UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::GetClothingAssetExporterClass() const
```

Возвращает результат UClothingAssetToChaosClothAssetExporter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает UClothingAssetToChaosClothAssetExporter::StaticClass()
```

<a id="sym-115692"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::GetClothAssetSkeletalMeshConverter

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ChaosClothAssetToolsModule.cpp, строка 66 · function

```
TSubclassOf<UClothAssetSkeletalMeshConverter> UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::GetClothAssetSkeletalMeshConverter() const
```

Возвращает результат UClothAssetEditorSkeletalMeshConverter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает UClothAssetEditorSkeletalMeshConverter::StaticClass()
```

<a id="sym-115693"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::GetFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ChaosClothAssetToolsModule.cpp, строка 73 · function

```
UClothingAssetFactoryBase * UE::Chaos::ClothAsset::FChaosClothAssetToolsModule::GetFactory()
```

AST · строки 73–76

```
75 Возвращает UChaosClothAssetSKMClothingAssetFactory::StaticClass()->GetDefaultObject<UClothingAssetFactoryBase>()
```

<a id="sym-115694"></a>

## IMPLEMENT_MODULE

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ChaosClothAssetToolsModule.cpp, строка 84 · prototype

```
IMPLEMENT_MODULE(UE::Chaos::ClothAsset::FChaosClothAssetToolsModule,ChaosClothAssetTools)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-115695"></a>

## UE::Chaos::ClothAsset::FClothAssetEditorStyle::FClothAssetEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetEditorStyle.cpp, строка 11 · function

```
UE::Chaos::ClothAsset::FClothAssetEditorStyle::FClothAssetEditorStyle()
```

AST · строки 11–25

```
12 Инициализирует — : FSlateStyleSet("ClothAssetEditorStyle")
14 Если (const TSharedPtr<IPlugin> ChaosClothAssetPlugin = IPluginManager::Get().GetModuleOwnerPlugin(UE_MODULE_NAME))
16   Вызывает SetContentRoot(ChaosClothAssetPlugin->GetBaseDir() / TEXT("Resources"))
18   Вызывает Set("ClassIcon.ChaosClothAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("ClothAsset_16.svg")), FVector2D(16)))
19   Вызывает Set("ClassThumbnail.ChaosClothAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("ClothAsset_64.svg")), FVector2D(64)))
21   Вызывает Set("ClassIcon.ChaosClothPreset", new FSlateVectorImageBrush(RootToContentDir(TEXT("ClothPreset_16.svg")), FVector2D(16)))
22   Вызывает Set("ClassThumbnail.ChaosClothPreset", new FSlateVectorImageBrush(RootToContentDir(TEXT("ClothPreset_64.svg")), FVector2D(64)))
24 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-115696"></a>

## UE::Chaos::ClothAsset::FClothAssetEditorStyle::~FClothAssetEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetEditorStyle.cpp, строка 27 · function

```
UE::Chaos::ClothAsset::FClothAssetEditorStyle::~FClothAssetEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-115697"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetFactory.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChaosClothAssetFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-115698"></a>

## UChaosClothAssetFactory::UChaosClothAssetFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetFactory.cpp, строка 15 · function

```
UChaosClothAssetFactory::UChaosClothAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bEditorImport значение true
19 Записывает в bEditAfterNew значение true
20 Записывает в SupportedClass значение UChaosClothAsset::StaticClass()
```

<a id="sym-115699"></a>

## UChaosClothAssetFactory::CreateClothAssetFromTemplate

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetFactory.cpp, строка 23 · function

```
UObject * UChaosClothAssetFactory::CreateClothAssetFromTemplate(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,const FString * TemplatePath,bool bEmbedDataflow)
```

AST · строки 23–27

```
25 Объявляет — static const TCHAR* AssetPrefix = TEXT("CA_");
26 Возвращает UE::DataflowAssetDefinitionHelpers::FactoryCreateNew(Class, Parent, Name, Flags, TemplatePath, bEmbedDataflow, AssetPrefix)
```

<a id="sym-115700"></a>

## UChaosClothAssetFactory::FactoryCreateNew

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetFactory.cpp, строка 29 · function

```
UObject * UChaosClothAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject *,FFeedbackContext *)
```

AST · строки 29–53

```
31 Объявляет — const bool bIsNotInteractive = GIsAutomationTesting || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript;
32 Если (bIsNotInteractive)
35   Объявляет — static const FString EmptyClothTemplatePath(TEXT("/ChaosClothAsset/DF_EmptyClothAssetTemplate.DF_EmptyClothAssetTemplate"));
36   Объявляет — static const TCHAR* AssetPrefix = TEXT("CA_");
37   Объявляет — constexpr bool bEmbedDataflow = true;
38   Возвращает UE::DataflowAssetDefinitionHelpers::FactoryCreateNew(Class, Parent, Name, Flags, &EmptyClothTemplatePath, bEmbedDataflow, AssetPrefix)
41 Объявляет — UObject* const NewAsset = NewObject<UObject>(Parent, Class, Name, Flags | RF_Transactional | RF_Public | RF_Standalone);
42 Если (!NewAsset)
44   Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("ErrorCreatingNewAsset", "Failed to create a new asset {0}."), FText::FromName(Name));
45   Вызывает UE_LOGF(LogChaosClothAssetFactory, Error, "%ls", *ErrorMessage.ToString())
46   Возвращает nullptr
48 Вызывает NewAsset->MarkPackageDirty()
51 Вызывает UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(NewAsset, /*bShowDefaultBlankOption*/ false)
52 Возвращает NewAsset
```

<a id="sym-115701"></a>

## UChaosClothAssetFactory::GetDefaultNewAssetName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetFactory.cpp, строка 55 · function

```
FString UChaosClothAssetFactory::GetDefaultNewAssetName() const
```

AST · строки 55–58

```
57 Возвращает FString(TEXT("CA_NewChaosClothAsset"))
```

<a id="sym-115702"></a>

## UChaosClothAssetSKMClothingAssetFactory::UChaosClothAssetSKMClothingAssetFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.cpp, строка 10 · function

```
UChaosClothAssetSKMClothingAssetFactory::UChaosClothAssetSKMClothingAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-115703"></a>

## UChaosClothAssetSKMClothingAssetFactory::GetSupportedSourceAssetType

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.cpp, строка 15 · function

```
const UClass * UChaosClothAssetSKMClothingAssetFactory::GetSupportedSourceAssetType() const
```

Возвращает результат UChaosClothAssetBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UChaosClothAssetBase::StaticClass()
```

<a id="sym-115704"></a>

## UChaosClothAssetSKMClothingAssetFactory::CreateFromSourceAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.cpp, строка 20 · function

```
TArray<UClothingAssetBase * > UChaosClothAssetSKMClothingAssetFactory::CreateFromSourceAsset(USkeletalMesh * TargetMesh,const UObject * SourceAsset) const
```

AST · строки 20–33

```
22 Объявляет — TArray<UClothingAssetBase*> ClothingAssets;
23 Если (const UChaosClothAssetBase* const ClothAsset = Cast<UChaosClothAssetBase>(SourceAsset))
25   Объявляет — const FName AssetName = StaticFindObject(UClothingAssetBase::StaticClass(), TargetMesh, *ClothAsset->GetName()) ? MakeUniqueObjectName(TargetMesh, UClothingAssetBase::StaticClass(), ClothAsset->GetFName()) : ClothAsset->GetFName();
28   Объявляет — UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = NewObject<UChaosClothAssetSKMClothingAsset>(TargetMesh, AssetName);
29   Вызывает ClothAssetSKMClothingAsset->SetAsset(Cast<UChaosClothAssetBase>(SourceAsset))
30   Вызывает ClothingAssets.Emplace(ClothAssetSKMClothingAsset)
32 Возвращает ClothingAssets
```

<a id="sym-115705"></a>

## UChaosClothAssetSKMClothingAssetFactory::UChaosClothAssetSKMClothingAssetFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.h, строка 13 · prototype

```
UChaosClothAssetSKMClothingAssetFactory::UChaosClothAssetSKMClothingAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0116.md#sym-115702)

<a id="sym-115706"></a>

## UChaosClothAssetSKMClothingAssetFactory::GetSupportedSourceAssetType

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.h, строка 16 · prototype

```
const UClass * UChaosClothAssetSKMClothingAssetFactory::GetSupportedSourceAssetType() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115703)

Комментарий исходника

```
~ Begin UClothingAssetFactoryBase Interface
```

<a id="sym-115707"></a>

## UChaosClothAssetSKMClothingAssetFactory::CreateFromSourceAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.h, строка 18 · prototype

```
TArray<UClothingAssetBase * > UChaosClothAssetSKMClothingAssetFactory::CreateFromSourceAsset(USkeletalMesh * TargetMesh,const UObject * SourceAsset) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115704)

<a id="sym-115708"></a>

## UChaosClothAssetSKMClothingAssetFactory::CreateFromSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.h, строка 20 · function

```
UClothingAssetBase * UChaosClothAssetSKMClothingAssetFactory::CreateFromSkeletalMesh(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–23

```
22 Возвращает nullptr
```

<a id="sym-115709"></a>

## UChaosClothAssetSKMClothingAssetFactory::CreateFromExistingCloth

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.h, строка 25 · function

```
UClothingAssetBase * UChaosClothAssetSKMClothingAssetFactory::CreateFromExistingCloth(USkeletalMesh *,USkeletalMesh *,UClothingAssetBase *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-115710"></a>

## UChaosClothAssetSKMClothingAssetFactory::ImportLodToClothing

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMClothingAssetFactory.h, строка 30 · function

```
UClothingAssetBase * UChaosClothAssetSKMClothingAssetFactory::ImportLodToClothing(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–33

```
32 Возвращает nullptr
```

<a id="sym-115711"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::FSKMSimulationEditorExtender

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.cpp, строка 10 · function

```
UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::FSKMSimulationEditorExtender()
```

AST · строки 10–13

```
11 Инициализирует — : ::Chaos::FSimulationEditorExtender()
12 Пустое тело функции.
```

<a id="sym-115712"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::~FSKMSimulationEditorExtender

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.cpp, строка 15 · prototype

```
UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::~FSKMSimulationEditorExtender()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115713"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSupportedSimulationFactoryClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.cpp, строка 17 · function

```
UClass * UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSupportedSimulationFactoryClass()
```

Возвращает результат UChaosClothAssetSKMClothingSimulationFactory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UChaosClothAssetSKMClothingSimulationFactory::StaticClass()
```

<a id="sym-115714"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.cpp, строка 22 · function

```
FName UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionName() const
```

Возвращает результат FName с аргументами "ClothAsset_Visualizations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FName("ClothAsset_Visualizations")
```

<a id="sym-115715"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionHeadingText

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.cpp, строка 27 · function

```
FText UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionHeadingText() const
```

AST · строки 27–30

```
29 Возвращает FText(LOCTEXT("ClothAssetVisualizationSection", "Cloth Asset Visualization"))
```

<a id="sym-115716"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetClothVisualization

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.cpp, строка 32 · function

```
const::Chaos::FClothVisualizationNoGC * UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetClothVisualization(const IClothingSimulationInterface * Simulation) const
```

AST · строки 32–35

```
34 Возвращает Simulation ? static_cast<const FSKMClothingSimulation*>(Simulation)->GetClothVisualization() : nullptr
```

<a id="sym-115717"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::FSKMSimulationEditorExtender

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.h, строка 18 · prototype

```
UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::FSKMSimulationEditorExtender()
```

[Разбор связанной реализации](symbols-0116.md#sym-115711)

<a id="sym-115718"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSupportedSimulationFactoryClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.h, строка 23 · prototype

```
UClass * UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSupportedSimulationFactoryClass()
```

[Разбор связанной реализации](symbols-0116.md#sym-115713)

Комментарий исходника

```
~ Begin ISimulationEditorExtender Interface
```

<a id="sym-115719"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.h, строка 27 · prototype

```
FName UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionName() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115714)

Комментарий исходника

```
~ Begin ::Chaos::FSimulationEditorExtender Interface
```

<a id="sym-115720"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionHeadingText

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.h, строка 28 · prototype

```
FText UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetSectionHeadingText() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115715)

<a id="sym-115721"></a>

## UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetClothVisualization

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetSKMSimulationEditorExtender.h, строка 29 · prototype

```
const::Chaos::FClothVisualizationNoGC * UE::Chaos::ClothAsset::FSKMSimulationEditorExtender::GetClothVisualization(const IClothingSimulationInterface * Simulation) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115716)

<a id="sym-115722"></a>

## AChaosClothPreviewActor_Internal::AChaosClothPreviewActor_Internal

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 17 · function

```
AChaosClothPreviewActor_Internal::AChaosClothPreviewActor_Internal()
```

AST · строки 17–21

```
19 Записывает в ClothComponent значение CreateDefaultSubobject<UChaosClothComponent>(TEXT("ClothComponent0"))
20 Записывает в RootComponent значение ClothComponent
```

<a id="sym-115723"></a>

## UE::Chaos::ClothAsset::FThumbnailScene_Internal::FThumbnailScene_Internal

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 30 · function

```
UE::Chaos::ClothAsset::FThumbnailScene_Internal::FThumbnailScene_Internal()
```

AST · строки 30–44

```
30 Инициализирует — : FThumbnailPreviewScene()
32 Записывает в bForceAllUsedMipsResident значение false
34 Если (GetWorld())
36   Объявляет — FActorSpawnParameters SpawnInfo;
37   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
38   Записывает в SpawnInfo.bNoFail значение true
39   Записывает в SpawnInfo.ObjectFlags значение RF_Transient
41   Записывает в PreviewActor значение GetWorld()->SpawnActor<AChaosClothPreviewActor_Internal>(SpawnInfo)
42   Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-115724"></a>

## UE::Chaos::ClothAsset::FThumbnailScene_Internal::SetClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 46 · function

```
void UE::Chaos::ClothAsset::FThumbnailScene_Internal::SetClothAsset(UChaosClothAssetBase * InClothAsset)
```

AST · строки 46–53

```
48 Если (UChaosClothComponent* const ClothComponent = PreviewActor ? PreviewActor->GetClothComponent() : nullptr; ensure(ClothComponent))
51   Вызывает ClothComponent->SetAsset(InClothAsset)
```

<a id="sym-115725"></a>

## UE::Chaos::ClothAsset::FThumbnailScene_Internal::GetViewMatrixParameters

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 55 · function

```
void UE::Chaos::ClothAsset::FThumbnailScene_Internal::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 55–97

```
62 Если (UChaosClothComponent* const ClothComponent = PreviewActor ? PreviewActor->GetClothComponent() : nullptr; ensure(ClothComponent))
65   Объявляет — FBoxSphereBounds Bounds = ClothComponent->Bounds;
66   Записывает в Bounds значение Bounds.ExpandBy(2.0f)
68   Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
69   Объявляет — const float HalfMeshSize = static_cast<float>(Bounds.SphereRadius);
70   Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
72   Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(ClothComponent->GetThumbnailInfo());
73   Если (ThumbnailInfo)
75     Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0 )
77       Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
80   Иначе
82     Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
85   Записывает в OutOrigin значение -Bounds.Origin
86   Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
87   Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
88   Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
90 Иначе
92   Записывает в OutOrigin значение FVector::ZeroVector
93   Записывает в OutOrbitPitch значение 0.f
94   Записывает в OutOrbitYaw значение 0.f
95   Записывает в OutOrbitZoom значение 0.f
```

<a id="sym-115726"></a>

## UChaosClothAssetThumbnailRenderer_Internal::Draw

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 100 · function

```
void UChaosClothAssetThumbnailRenderer_Internal::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * Viewport,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 100–125

```
102 Объявляет — UChaosClothAssetBase* const ClothAsset = Cast<UChaosClothAssetBase>(Object);
103 Если (!ClothAsset)
105   Завершает вызов без значения
108 Объявляет — const TSharedRef<UE::Chaos::ClothAsset::FThumbnailScene_Internal> ThumbnailScene = ClothThumbnailSceneCache.EnsureThumbnailScene(Object);
111 Объявляет — UChaosClothAssetBase* const PreviewCopy = ClothAsset->CreatePreviewAssetCopy(GetTransientPackage(), RF_Transient | RF_TextExportTransient | RF_DuplicateTransient);
113 Вызывает ThumbnailScene->SetClothAsset(PreviewCopy ? PreviewCopy : ClothAsset)
115 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(Viewport, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
119 Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
120 Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
121 Записывает в ViewFamily.EngineShowFlags.LOD значение 0
123 Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
124 Вызывает ThumbnailScene->SetClothAsset(nullptr)
```

<a id="sym-115727"></a>

## UChaosClothAssetThumbnailRenderer_Internal::CanVisualizeAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 127 · function

```
bool UChaosClothAssetThumbnailRenderer_Internal::CanVisualizeAsset(UObject * Object)
```

AST · строки 127–132

```
129 Возвращает UE::Chaos::ClothAsset::Private::CVarThumbnailEnable.GetValueOnAnyThread() && Cast<UChaosClothAssetBase>(Object) != nullptr
```

<a id="sym-115728"></a>

## UChaosClothAssetThumbnailRenderer_Internal::GetThumbnailRenderFrequency

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 134 · function

```
EThumbnailRenderFrequency UChaosClothAssetThumbnailRenderer_Internal::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 134–138

```
137 Возвращает EThumbnailRenderFrequency::OnAssetSave
```

<a id="sym-115729"></a>

## UChaosClothAssetThumbnailRenderer_Internal::BeginDestroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothAssetThumbnailRenderer.cpp, строка 140 · function

```
void UChaosClothAssetThumbnailRenderer_Internal::BeginDestroy()
```

AST · строки 140–144

```
142 Вызывает ClothThumbnailSceneCache.Clear()
143 Вызывает Super::BeginDestroy()
```

<a id="sym-115730"></a>

## UE::Chaos::ClothAsset::FClothComponentEditorStyle::FClothComponentEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothComponentEditorStyle.cpp, строка 11 · function

```
UE::Chaos::ClothAsset::FClothComponentEditorStyle::FClothComponentEditorStyle()
```

AST · строки 11–23

```
12 Инициализирует — : FSlateStyleSet("ClothComponentEditorStyle")
14 Если (const TSharedPtr<IPlugin> ChaosClothAssetPlugin = IPluginManager::Get().GetModuleOwnerPlugin(UE_MODULE_NAME))
16   Вызывает SetContentRoot(ChaosClothAssetPlugin->GetBaseDir() / TEXT("Resources"))
18   Вызывает Set("ClassIcon.ChaosClothComponent", new FSlateVectorImageBrush(RootToContentDir(TEXT("ClothAsset_16.svg")), FVector2D(16)))
19   Вызывает Set("ClassThumbnail.ChaosClothComponent", new FSlateVectorImageBrush(RootToContentDir(TEXT("ClothAsset_64.svg")), FVector2D(64)))
22 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-115731"></a>

## UE::Chaos::ClothAsset::FClothComponentEditorStyle::~FClothComponentEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothComponentEditorStyle.cpp, строка 25 · function

```
UE::Chaos::ClothAsset::FClothComponentEditorStyle::~FClothComponentEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-115732"></a>

## UE::Chaos::ClothAsset::FClothComponentEditorStyle::FClothComponentEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothComponentEditorStyle.h, строка 16 · prototype

```
UE::Chaos::ClothAsset::FClothComponentEditorStyle::FClothComponentEditorStyle()
```

[Разбор связанной реализации](symbols-0116.md#sym-115730)

<a id="sym-115733"></a>

## UE::Chaos::ClothAsset::FClothComponentEditorStyle::Get

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothComponentEditorStyle.h, строка 20 · function

```
FClothComponentEditorStyle & UE::Chaos::ClothAsset::FClothComponentEditorStyle::Get()
```

Границы Ctags · строки 20–27

```
22 Если (!Singleton.IsSet())
24   Вызывает Singleton.Emplace()
26 Возвращает Singleton.GetValue()
```

<a id="sym-115734"></a>

## UE::Chaos::ClothAsset::FClothComponentEditorStyle::Destroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothComponentEditorStyle.h, строка 29 · function

```
void UE::Chaos::ClothAsset::FClothComponentEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Singleton.Reset()
```

<a id="sym-115735"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::FClothPatternWrapper

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 35 · function

```
UE::Chaos::ClothAsset::Private::FClothPatternWrapper::FClothPatternWrapper(const FCollectionClothConstFacade & ClothFacade,int32 PatternIndex,EClothPatternVertexType VertexDataType,bool bInFlip2DSimFaces=false,bool bInConvertWeightMaps=true)
```

AST · строки 35–247

```
41 Инициализирует — : VertexDataType(VertexDataType) , Cloth(ClothFacade) , bFlip2DSimFaces(bInFlip2DSimFaces) , bConvertWeightMaps(bInConvertWeightMaps)
46 Записывает в NumTexCoords значение 0
47 Если (PatternIndex == INDEX_NONE)
50   Выбор ветви — switch (VertexDataType)
52     Ветка EClothPatternVertexType::Render
54       Объявляет — const int32 NumVertices = Cloth.GetNumRenderVertices();
55       Вызывает VertIDs.SetNum(NumVertices)
56       Объявляет — TConstArrayView<TArray<FVector2f>> UVs = Cloth.GetRenderUVs();
57       Цикл — for (int32 VtxIndex = 0; VtxIndex < NumVertices; ++VtxIndex)
59         Записывает в VertIDs[VtxIndex] значение VtxIndex
60         Записывает в NumTexCoords значение FMath::Max(NumTexCoords, UVs[VtxIndex].Num())
62       Записывает в NormalIDs значение VertIDs
64       Объявляет — const TConstArrayView<FIntVector3> Indices = Cloth.GetRenderIndices();
65       Объявляет — const int32 NumFaces = Cloth.GetNumRenderFaces();
66       Вызывает TriIDs.Reserve(NumFaces)
67       Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
69         Если (Indices[TriIndex][0] != INDEX_NONE && Indices[TriIndex][1] != INDEX_NONE && Indices[TriIndex][2] != INDEX_NONE)
73           Вызывает TriIDs.Add(TriIndex)
76       Выходит из ближайшего цикла или switch — break;
77     Ветка EClothPatternVertexType::Sim2D
79       Объявляет — const int32 NumVertices = Cloth.GetNumSimVertices2D();
80       Объявляет — const TConstArrayView<int32> SimVertex3DLookup = Cloth.GetSimVertex3DLookup();
81       Вызывает VertIDs.Reserve(NumVertices)
82       Вызывает NormalIDs.Reserve(NumVertices)
83       Цикл — for (int32 VtxIndex = 0; VtxIndex < NumVertices; ++VtxIndex)
85         Если (SimVertex3DLookup[VtxIndex] != INDEX_NONE)
87           Вызывает VertIDs.Add(VtxIndex)
88           Вызывает NormalIDs.Add(SimVertex3DLookup[VtxIndex])
92       Объявляет — const TConstArrayView<FIntVector3> Indices = Cloth.GetSimIndices2D();
93       Объявляет — const int32 NumFaces = Cloth.GetNumSimFaces();
94       Вызывает TriIDs.Reserve(NumFaces)
95       Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
97         Если (Indices[TriIndex][0] != INDEX_NONE && Indices[TriIndex][1] != INDEX_NONE && Indices[TriIndex][2] != INDEX_NONE && SimVertex3DLookup[Indices[TriIndex][0]] != INDEX_NONE && SimVertex3DLookup[Indices[TriIndex][1]] != INDEX_NONE && SimVertex3DLookup[Indices[TriIndex][2]] != INDEX_NONE)
104           Вызывает TriIDs.Add(TriIndex)
107       Выходит из ближайшего цикла или switch — break;
108     Ветка EClothPatternVertexType::Sim3D
110       Объявляет — const int32 NumVertices = Cloth.GetNumSimVertices3D();
111       Вызывает VertIDs.SetNum(NumVertices)
112       Цикл — for (int32 VtxIndex = 0; VtxIndex < NumVertices; ++VtxIndex)
114         Записывает в VertIDs[VtxIndex] значение VtxIndex
116       Записывает в NormalIDs значение VertIDs
118       Объявляет — const TConstArrayView<FIntVector3> Indices = Cloth.GetSimIndices3D();
119       Объявляет — const int32 NumFaces = Cloth.GetNumSimFaces();
120       Вызывает TriIDs.Reserve(NumFaces)
121       Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
123         Если (Indices[TriIndex][0] != INDEX_NONE && Indices[TriIndex][1] != INDEX_NONE && Indices[TriIndex][2] != INDEX_NONE)
127           Вызывает TriIDs.Add(TriIndex)
130       Записывает в NumTexCoords значение 1
131       Выходит из ближайшего цикла или switch — break;
132     Ветка default
133       Вызывает checkNoEntry()
136 Иначе
138   Выбор ветви — switch (VertexDataType)
140     Ветка EClothPatternVertexType::Render
142       Объявляет — FCollectionClothRenderPatternConstFacade Pattern = Cloth.GetRenderPattern(PatternIndex);
143       Объявляет — const int32 NumVertices = Pattern.GetNumRenderVertices();
144       Объявляет — const int32 VertexOffset = Pattern.GetRenderVerticesOffset();
145       Вызывает VertIDs.SetNum(NumVertices)
146       Объявляет — TConstArrayView<TArray<FVector2f>> UVs = Pattern.GetRenderUVs();
147       Цикл — for (int32 VtxIndex = 0; VtxIndex < NumVertices; ++VtxIndex)
149         Записывает в VertIDs[VtxIndex] значение VtxIndex + VertexOffset
150         Записывает в NumTexCoords значение FMath::Max(NumTexCoords, UVs[VtxIndex].Num())
152       Записывает в NormalIDs значение VertIDs
154       Объявляет — const TConstArrayView<FIntVector3> Indices = Pattern.GetRenderIndices();
155       Объявляет — const int32 NumFaces = Pattern.GetNumRenderFaces();
156       Объявляет — const int32 FaceOffset = Pattern.GetRenderFacesOffset();
157       Вызывает TriIDs.Reserve(NumFaces)
158       Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
160         Если (Indices[TriIndex][0] != INDEX_NONE && Indices[TriIndex][1] != INDEX_NONE && Indices[TriIndex][2] != INDEX_NONE)
164           Вызывает TriIDs.Add(TriIndex + FaceOffset)
167       Выходит из ближайшего цикла или switch — break;
168     Ветка EClothPatternVertexType::Sim2D
170       Объявляет — FCollectionClothSimPatternConstFacade Pattern = Cloth.GetSimPattern(PatternIndex);
171       Объявляет — const int32 NumVertices = Pattern.GetNumSimVertices2D();
172       Объявляет — const TConstArrayView<int32> SimVertex3DLookup = Pattern.GetSimVertex3DLookup();
173       Объявляет — const int32 VertexOffset = Pattern.GetSimVertices2DOffset();
174       Вызывает VertIDs.Reserve(NumVertices)
175       Вызывает NormalIDs.Reserve(NumVertices)
176       Цикл — for (int32 VtxIndex = 0; VtxIndex < NumVertices; ++VtxIndex)
178         Если (SimVertex3DLookup[VtxIndex] != INDEX_NONE)
180           Вызывает VertIDs.Add(VtxIndex + VertexOffset)
181           Вызывает NormalIDs.Add(SimVertex3DLookup[VtxIndex])
185       Объявляет — const TConstArrayView<FIntVector3> Indices = Pattern.GetSimIndices2D();
186       Объявляет — const int32 NumFaces = Pattern.GetNumSimFaces();
187       Объявляет — const int32 FaceOffset = Pattern.GetSimFacesOffset();
188       Вызывает TriIDs.Reserve(NumFaces)
189       Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
191         Если (Indices[TriIndex][0] != INDEX_NONE && Indices[TriIndex][1] != INDEX_NONE && Indices[TriIndex][2] != INDEX_NONE && SimVertex3DLookup[Indices[TriIndex][0] - VertexOffset] != INDEX_NONE && SimVertex3DLookup[Indices[TriIndex][1] - VertexOffset] != INDEX_NONE && SimVertex3DLookup[Indices[TriIndex][2] - VertexOffset] != INDEX_NONE)
198           Вызывает TriIDs.Add(TriIndex + FaceOffset)
201       Выходит из ближайшего цикла или switch — break;
202     Ветка EClothPatternVertexType::Sim3D
204       Объявляет — FCollectionClothSimPatternConstFacade Pattern = Cloth.GetSimPattern(PatternIndex);
205       Записывает в VertIDs значение Pattern.GetSimVertex3DLookup()
206       Записывает в NormalIDs значение Pattern.GetSimVertex3DLookup()
208       Объявляет — const TConstArrayView<FIntVector3> Indices = Pattern.GetSimIndices3D();
209       Объявляет — const int32 NumFaces = Pattern.GetNumSimFaces();
210       Объявляет — const int32 FaceOffset = Pattern.GetSimFacesOffset();
211       Вызывает TriIDs.Reserve(NumFaces)
212       Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
214         Если (Indices[TriIndex][0] != INDEX_NONE && Indices[TriIndex][1] != INDEX_NONE && Indices[TriIndex][2] != INDEX_NONE)
218           Вызывает TriIDs.Add(TriIndex + FaceOffset)
221       Записывает в NumTexCoords значение 1
222       Выходит из ближайшего цикла или switch — break;
223     Ветка default
224       Вызывает checkNoEntry()
231 Если (bConvertWeightMaps)
233   Если (VertexDataType != EClothPatternVertexType::Render)
235     Записывает в WeightMapNames значение Cloth.GetWeightMapNames()
237   Иначе
239     Записывает в WeightMapNames значение Cloth.GetUserDefinedAttributeNames<float>(ClothCollectionGroup::RenderVertices)
244 Объявляет — const FSoftObjectPath& SkeletalMeshPathName = ClothFacade.GetSkeletalMeshSoftObjectPathName();
245 Объявляет — const USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(SkeletalMeshPathName.TryLoad());
246 Записывает в RefSkeleton значение SkeletalMesh ? &SkeletalMesh->GetRefSkeleton() : nullptr
```

<a id="sym-115736"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumTris

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 249 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumTris() const
```

Возвращает результат TriIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает TriIDs.Num()
```

<a id="sym-115737"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumVerts

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 254 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumVerts() const
```

Возвращает результат VertIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает VertIDs.Num()
```

<a id="sym-115738"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumUVLayers

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 259 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumUVLayers() const
```

AST · строки 259–262

```
261 Возвращает NumTexCoords
```

<a id="sym-115739"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumWeightMapLayers

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 264 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumWeightMapLayers() const
```

Возвращает результат WeightMapNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает WeightMapNames.Num()
```

<a id="sym-115740"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWeightMapName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 269 · function

```
FName UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWeightMapName(int32 LayerIndex) const
```

AST · строки 269–273

```
271 Вызывает checkSlow(WeightMapNames.IsValidIndex(LayerIndex))
272 Возвращает WeightMapNames[LayerIndex]
```

<a id="sym-115741"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetVertexWeight

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 275 · function

```
float UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetVertexWeight(int32 LayerIndex,VertIDType VertexIndex) const
```

AST · строки 275–302

```
277 Вызывает checkSlow(LayerIndex < WeightMapNames.Num())
280 Объявляет — const int32 VertexWeightIndex = (VertexDataType == EClothPatternVertexType::Sim2D) ? Cloth.GetSimVertex3DLookup()[VertexIndex] : VertexIndex;
282 Объявляет — TConstArrayView<float> WeightMap;
284 Если (VertexDataType != EClothPatternVertexType::Render)
286   Записывает в WeightMap значение Cloth.GetWeightMap(WeightMapNames[LayerIndex])
288 Иначе
290   Записывает в WeightMap значение Cloth.GetUserDefinedAttribute<float>(WeightMapNames[LayerIndex], ClothCollectionGroup::RenderVertices)
293 Вызывает checkSlow(VertexWeightIndex < WeightMap.Num())
294 Если (VertexWeightIndex < WeightMap.Num())
296   Возвращает WeightMap[VertexWeightIndex]
298 Иначе
300   Возвращает 0
```

<a id="sym-115742"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetVertIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 305 · function

```
const TArray<VertIDType> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetVertIDs() const
```

Границы Ctags · строки 305–308

```
307 Возвращает VertIDs
```

<a id="sym-115743"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetPosition

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 310 · function

```
FVector3d UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetPosition(VertIDType VtxID) const
```

AST · строки 310–335

```
312 Выбор ветви — switch (VertexDataType)
314   Ветка EClothPatternVertexType::Render
316     Объявляет — const TConstArrayView<FVector3f> RenderPositions = Cloth.GetRenderPosition();
317     Возвращает FVector3d(RenderPositions[VtxID])
319   Ветка EClothPatternVertexType::Sim2D
321     Объявляет — const TConstArrayView<FVector2f> SimPositions = Cloth.GetSimPosition2D();
322     Объявляет — const FVector2f& Pos = SimPositions[VtxID];
323     Возвращает FVector3d(Pos[0], Pos[1], 0.0)
325   Ветка EClothPatternVertexType::Sim3D
327     Объявляет — const TConstArrayView<FVector3f> SimPositions = Cloth.GetSimPosition3D();
328     Объявляет — const FVector3f& Pos = SimPositions[VtxID];
329     Возвращает FVector3d(Pos[0], Pos[1], Pos[2])
331   Ветка default
332     Вызывает checkNoEntry()
333     Возвращает FVector3d()
334 Операция — ;
```

<a id="sym-115744"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTriIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 338 · function

```
const TArray<TriIDType> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTriIDs() const
```

Границы Ctags · строки 338–341

```
340 Возвращает TriIDs
```

<a id="sym-115745"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 343 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTri(TriIDType TriID,VertIDType & VID0,VertIDType & VID1,VertIDType & VID2) const
```

AST · строки 343–371

```
345 Объявляет — FIntVector Face;
347 Выбор ветви — switch (VertexDataType)
349   Ветка EClothPatternVertexType::Render
350     Записывает в Face значение Cloth.GetRenderIndices()[TriID]
351     Выходит из ближайшего цикла или switch — break;
352   Ветка EClothPatternVertexType::Sim2D
353     Записывает в Face значение Cloth.GetSimIndices2D()[TriID]
354     Если (bFlip2DSimFaces)
356       Вызывает Swap(Face[0], Face[1])
358     Выходит из ближайшего цикла или switch — break;
359   Ветка EClothPatternVertexType::Sim3D
360     Записывает в Face значение Cloth.GetSimIndices3D()[TriID]
361     Выходит из ближайшего цикла или switch — break;
362   Ветка default
363     Вызывает checkNoEntry()
366 Записывает в VID0 значение Face[0]
367 Записывает в VID1 значение Face[1]
368 Записывает в VID2 значение Face[2]
370 Возвращает true
```

<a id="sym-115746"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasNormals

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 373 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasNormals() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 373–376

```
375 Возвращает true
```

<a id="sym-115747"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasTangents

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 378 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasTangents() const
```

Результат определяет оператор == для левого операнда VertexDataType и правого операнда EClothPatternVertexType::Render.

AST · строки 378–381

```
380 Возвращает VertexDataType == EClothPatternVertexType::Render
```

<a id="sym-115748"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasBiTangents

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 383 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasBiTangents() const
```

Результат определяет оператор == для левого операнда VertexDataType и правого операнда EClothPatternVertexType::Render.

AST · строки 383–386

```
385 Возвращает VertexDataType == EClothPatternVertexType::Render
```

<a id="sym-115749"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasColors

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 388 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::HasColors() const
```

Результат определяет оператор == для левого операнда VertexDataType и правого операнда EClothPatternVertexType::Render.

AST · строки 388–391

```
390 Возвращает VertexDataType == EClothPatternVertexType::Render
```

<a id="sym-115750"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 394 · function

```
void UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeIDs(const TriIDType & TriID,WedgeIDType & WID0,WedgeIDType & WID1,WedgeIDType & WID2) const
```

AST · строки 394–402

```
396 Вызывает check(VertexDataType == EClothPatternVertexType::Sim3D)
397 Объявляет — const FIntVector& Face = Cloth.GetSimIndices2D()[TriID];
399 Записывает в WID0 значение Face[0]
400 Записывает в WID1 значение Face[1]
401 Записывает в WID2 значение Face[2]
```

<a id="sym-115751"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeUV

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 404 · function

```
FVector2f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeUV(int32 UVLayerIndex,WedgeIDType WID) const
```

AST · строки 404–408

```
406 Вызывает check(VertexDataType == EClothPatternVertexType::Sim3D)
407 Возвращает Cloth.GetSimPosition2D()[WID]
```

<a id="sym-115752"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeNormal

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 410 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeNormal(WedgeIDType WID) const
```

AST · строки 410–414

```
412 Вызывает checkf(false, TEXT("FClothPatternWrapper: ClothPatterns are not expected to use Wedges"))
413 Возвращает FVector3f()
```

<a id="sym-115753"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeTangent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 416 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeTangent(WedgeIDType WID) const
```

AST · строки 416–420

```
418 Вызывает checkf(false, TEXT("FClothPatternWrapper: ClothPatterns are not expected to use Wedges"))
419 Возвращает FVector3f()
```

<a id="sym-115754"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeBiTangent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 422 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeBiTangent(WedgeIDType WID) const
```

AST · строки 422–426

```
424 Вызывает checkf(false, TEXT("FClothPatternWrapper: ClothPatterns are not expected to use Wedges"))
425 Возвращает FVector3f()
```

<a id="sym-115755"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeColor

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 428 · function

```
FVector4f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetWedgeColor(WedgeIDType WID) const
```

AST · строки 428–432

```
430 Вызывает checkf(false, TEXT("FClothPatternWrapper: ClothPatterns are not expected to use Wedges"))
431 Возвращает FVector4f()
```

<a id="sym-115756"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetMaterialIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 435 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetMaterialIndex(TriIDType TriID) const
```

AST · строки 435–439

```
437 Вызывает checkf(false, TEXT("FClothPatternWrapper: Material indexing should be accomplished by passing a function into Convert"))
438 Возвращает 0
```

<a id="sym-115757"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumSkinWeightAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 441 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::NumSkinWeightAttributes() const
```

AST · строки 441–444

```
443 Возвращает 1
```

<a id="sym-115758"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetVertexSkinWeight

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 446 · function

```
UE::AnimationCore::FBoneWeights UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetVertexSkinWeight(int32 SkinWeightAttributeIndex,VertIDType InVertexID) const
```

AST · строки 446–480

```
448 Объявляет — using namespace UE::AnimationCore;
450 Вызывает checkfSlow(SkinWeightAttributeIndex == 0, TEXT("Cloth assets should only have one skin weight profile"))
452 Объявляет — const bool bGetRenderMeshData = (VertexDataType == EClothPatternVertexType::Render);
453 Объявляет — const TConstArrayView<TArray<int32>> BoneIndices = bGetRenderMeshData ? Cloth.GetRenderBoneIndices() : Cloth.GetSimBoneIndices();
454 Объявляет — const TConstArrayView<TArray<float>> BoneWeights = bGetRenderMeshData ? Cloth.GetRenderBoneWeights() : Cloth.GetSimBoneWeights();
457 Объявляет — const VertIDType VertexID = (VertexDataType == EClothPatternVertexType::Sim2D) ? Cloth.GetSimVertex3DLookup()[InVertexID] : InVertexID;
459 Если (ensure(VertexID >= 0 && VertexID < BoneIndices.Num()))
461   Объявляет — const TArray<int32> Indices = BoneIndices[VertexID];
462   Объявляет — const TArray<float> Weights = BoneWeights[VertexID];
463   Объявляет — const int32 NumInfluences = Indices.Num();
464   Вызывает check(Weights.Num() == NumInfluences)
466   Объявляет — TArray<FBoneWeight> BoneWeightArray;
467   Вызывает BoneWeightArray.SetNumUninitialized(NumInfluences)
469   Цикл — for (int32 Idx = 0; Idx < NumInfluences; ++Idx)
471     Записывает в BoneWeightArray[Idx] значение FBoneWeight(static_cast<FBoneIndexType>(Indices[Idx]), Weights[Idx])
474   Возвращает FBoneWeights::Create(BoneWeightArray, FBoneWeightsSettings())
476 Иначе
478   Возвращает FBoneWeights()
```

<a id="sym-115759"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetSkinWeightAttributeName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 482 · function

```
FName UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetSkinWeightAttributeName(int32 SkinWeightAttributeIndex) const
```

AST · строки 482–487

```
484 Вызывает checkfSlow(SkinWeightAttributeIndex == 0, TEXT("Cloth assets should only have one skin weight profile"))
486 Возвращает FSkeletalMeshAttributes::DefaultSkinWeightProfileName
```

<a id="sym-115760"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNumBones

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 489 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNumBones() const
```

AST · строки 489–492

```
491 Возвращает RefSkeleton ? RefSkeleton->GetRawBoneNum() : 0
```

<a id="sym-115761"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 494 · function

```
FName UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBoneName(int32 BoneIdx) const
```

AST · строки 494–502

```
496 Если (ensure(BoneIdx >= 0 && BoneIdx < GetNumBones()) && RefSkeleton)
498   Возвращает RefSkeleton->GetRawRefBoneInfo()[BoneIdx].Name
501 Возвращает NAME_None
```

<a id="sym-115762"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBoneParentIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 504 · function

```
int32 UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBoneParentIndex(int32 BoneIdx) const
```

AST · строки 504–512

```
506 Если (ensure(BoneIdx >= 0 && BoneIdx < GetNumBones()) && RefSkeleton)
508   Возвращает RefSkeleton->GetRawRefBoneInfo()[BoneIdx].ParentIndex
511 Возвращает INDEX_NONE
```

<a id="sym-115763"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBonePose

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 514 · function

```
FTransform UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBonePose(int32 BoneIdx) const
```

AST · строки 514–522

```
516 Если (ensure(BoneIdx >= 0 && BoneIdx < GetNumBones()) && RefSkeleton)
518   Возвращает RefSkeleton->GetRawRefBonePose()[BoneIdx]
521 Возвращает FTransform::Identity
```

<a id="sym-115764"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBoneColor

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 524 · function

```
FVector4f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBoneColor(int32 BoneIdx) const
```

Возвращает результат FVector4f::One без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает FVector4f::One()
```

<a id="sym-115765"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNormalIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 529 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNormalIDs() const
```

Границы Ctags · строки 529–532

```
531 Возвращает NormalIDs
```

<a id="sym-115766"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNormal

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 534 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNormal(NormalIDType ID) const
```

AST · строки 534–537

```
536 Возвращает (VertexDataType == EClothPatternVertexType::Render) ? Cloth.GetRenderNormal()[ID] : Cloth.GetSimNormal()[ID]
```

<a id="sym-115767"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNormalTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 539 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetNormalTri(const TriIDType & TriID,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 539–560

```
541 Если (VertexDataType == EClothPatternVertexType::Sim2D)
544   Объявляет — const FIntVector Face = Cloth.GetSimIndices3D()[TriID];
546   Записывает в ID0 значение Face[0]
547   Записывает в ID1 значение Face[1]
548   Записывает в ID2 значение Face[2]
549   Если (bFlip2DSimFaces)
551     Вызывает Swap(ID0, ID1)
554   Возвращает true
556 Иначе
558   Возвращает GetTri(TriID, ID0, ID1, ID2)
```

<a id="sym-115768"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetUVIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 562 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetUVIDs(int32 LayerID) const
```

Границы Ctags · строки 562–565

```
564 Возвращает (VertexDataType == EClothPatternVertexType::Render) ? NormalIDs : EmptyArray
```

<a id="sym-115769"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetUV

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 567 · function

```
FVector2f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetUV(int32 LayerID,UVIDType UVID) const
```

AST · строки 567–572

```
569 Вызывает checkf(VertexDataType == EClothPatternVertexType::Render, TEXT("Requested UVs from a Sim mesh"))
570 Объявляет — const TConstArrayView<FVector2f> VertexUVs = Cloth.GetRenderUVs()[UVID];
571 Возвращает VertexUVs.IsValidIndex(LayerID) ? VertexUVs[LayerID] : FVector2f(0.f)
```

<a id="sym-115770"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetUVTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 574 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetUVTri(int32 LayerID,const TriIDType & TriID,UVIDType & ID0,UVIDType & ID1,UVIDType & ID2) const
```

Возвращает результат GetTri с аргументами TriID, ID0, ID1, ID2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает GetTri(TriID, ID0, ID1, ID2)
```

<a id="sym-115771"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTangentIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 579 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTangentIDs() const
```

Границы Ctags · строки 579–582

```
581 Возвращает (VertexDataType == EClothPatternVertexType::Render) ? NormalIDs : EmptyArray
```

<a id="sym-115772"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTangent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 584 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTangent(NormalIDType ID) const
```

AST · строки 584–588

```
586 Вызывает checkf(VertexDataType == EClothPatternVertexType::Render, TEXT("Requested Tangent from a Sim mesh"))
587 Возвращает Cloth.GetRenderTangentU()[ID]
```

<a id="sym-115773"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTangentTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 590 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetTangentTri(const TriIDType & TriID,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

Возвращает результат GetNormalTri с аргументами TriID, ID0, ID1, ID2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает GetNormalTri(TriID, ID0, ID1, ID2)
```

<a id="sym-115774"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBiTangentIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 595 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBiTangentIDs() const
```

Границы Ctags · строки 595–598

```
597 Возвращает (VertexDataType == EClothPatternVertexType::Render) ? NormalIDs : EmptyArray
```

<a id="sym-115775"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBiTangent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 600 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBiTangent(NormalIDType ID) const
```

AST · строки 600–604

```
602 Вызывает checkf(VertexDataType == EClothPatternVertexType::Render, TEXT("Requested Bitangent from a Sim mesh"))
603 Возвращает Cloth.GetRenderTangentV()[ID]
```

<a id="sym-115776"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBiTangentTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 606 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetBiTangentTri(const TriIDType & TriID,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

Возвращает результат GetNormalTri с аргументами TriID, ID0, ID1, ID2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает GetNormalTri(TriID, ID0, ID1, ID2)
```

<a id="sym-115777"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetColorIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 611 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetColorIDs() const
```

Границы Ctags · строки 611–614

```
613 Возвращает (VertexDataType == EClothPatternVertexType::Render) ? NormalIDs : EmptyArray
```

<a id="sym-115778"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetColor

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 616 · function

```
FVector4f UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetColor(ColorIDType VID) const
```

AST · строки 616–620

```
618 Вызывает checkf(VertexDataType == EClothPatternVertexType::Render, TEXT("Requested color from a Sim mesh"))
619 Возвращает Cloth.GetRenderColor()[VID]
```

<a id="sym-115779"></a>

## UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetColorTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 622 · function

```
bool UE::Chaos::ClothAsset::Private::FClothPatternWrapper::GetColorTri(const TriIDType & TriID,ColorIDType & ID0,ColorIDType & ID1,ColorIDType & ID2) const
```

Возвращает результат GetNormalTri с аргументами TriID, ID0, ID1, ID2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает GetNormalTri(TriID, ID0, ID1, ID2)
```

<a id="sym-115780"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 647 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert(const TSharedRef<const FManagedArrayCollection> ClothCollection,int32 PatternIndex,EClothPatternVertexType VertexDataType,UE::Geometry::FDynamicMesh3 & MeshOut,bool bDisableAttributes,int32 MaterialOffset,bool bFlip2DSimFaces,bool bConvertWeightMaps)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 647–753

```
657 Объявляет — const FCollectionClothConstFacade ClothFacade(ClothCollection);
660 Объявляет — UE::Geometry::TToDynamicMesh<Private::FClothPatternWrapper> PatternToDynamicMesh;
661 Объявляет — Private::FClothPatternWrapper PatternWrapper(ClothFacade, PatternIndex, VertexDataType, bFlip2DSimFaces, bConvertWeightMaps);
663 Объявляет — auto TriangleToGroupFunction = [](Private::FClothPatternWrapper::TriIDType) { return 0; };
665 Если (bDisableAttributes)
667   Вызывает PatternToDynamicMesh.ConvertWOAttributes(MeshOut, PatternWrapper, TriangleToGroupFunction)
669 Иначе
671   Объявляет — constexpr bool bCopyTangents = false;
672   Объявляет — const bool bIsRenderType = VertexDataType == EClothPatternVertexType::Render;
673   Объявляет — auto TriangleToMaterialFunction = [PatternIndex, bIsRenderType, &ClothFacade](Private::FClothPatternWrapper::TriIDType TriID)->int32 { if (bIsRenderType) { if (PatternIndex != INDEX_NONE) { return PatternIndex; } const int32 FoundPattern = ClothFacade.FindRenderPatternByFaceIndex(TriID); check(FoundPattern != INDEX_NONE); return FoundPattern; } // Sim meshes will have a default material with MaterialID zero applied return 0; };
690   Вызывает PatternToDynamicMesh.Convert(MeshOut, PatternWrapper, TriangleToGroupFunction, TriangleToMaterialFunction, bCopyTangents)
694 Объявляет — const int32 NumVertices = VertexDataType == EClothPatternVertexType::Render ? ClothFacade.GetNumRenderVertices() : VertexDataType == EClothPatternVertexType::Sim2D ? ClothFacade.GetNumSimVertices2D() : ClothFacade.GetNumSimVertices3D();
696 Объявляет — bool bVertexIndicesMatch = false;
697 Если (PatternToDynamicMesh.ToSrcVertIDMap.Num() == NumVertices)
699   Записывает в bVertexIndicesMatch значение true
700   Цикл — for (int32 VertId = 0; VertId < NumVertices; ++VertId)
702     Если (PatternToDynamicMesh.ToSrcVertIDMap[VertId] != VertId)
704       Записывает в bVertexIndicesMatch значение false
705       Выходит из ближайшего цикла или switch — break;
709 Если (!bVertexIndicesMatch)
711   Вызывает MeshOut.EnableAttributes()
712   Вызывает FClothPatternToDynamicMeshMappingSupport::AttachVertexMappingData(PatternToDynamicMesh.ToSrcVertIDMap, MeshOut)
714 Объявляет — const int32 NumTriangles = VertexDataType == EClothPatternVertexType::Render ? ClothFacade.GetNumRenderFaces() : ClothFacade.GetNumSimFaces();
715 Объявляет — bool bTriangleIndicesMatch = false;
716 Если (PatternToDynamicMesh.ToSrcTriIDMap.Num() == NumTriangles)
718   Записывает в bTriangleIndicesMatch значение true
719   Цикл — for (int32 TriId = 0; TriId < NumTriangles; ++TriId)
721     Если (PatternToDynamicMesh.ToSrcTriIDMap[TriId] != TriId)
723       Записывает в bTriangleIndicesMatch значение false
724       Выходит из ближайшего цикла или switch — break;
728 Если (!bTriangleIndicesMatch)
730   Вызывает MeshOut.EnableAttributes()
731   Вызывает FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData(PatternToDynamicMesh.ToSrcTriIDMap, MeshOut)
735 Если (VertexDataType == EClothPatternVertexType::Render && MaterialOffset != INDEX_NONE)
737   Объявляет — const TConstArrayView<FSoftObjectPath> MaterialPaths = ClothFacade.GetRenderMaterialSoftObjectPathName();
738   Объявляет — int32 DefaultMaterialID = 0;
739   Перебор — for (const int32 TriID : MeshOut.TriangleIndicesItr())
741     Объявляет — int32 MaterialID;
742     Вызывает MeshOut.Attributes()->GetMaterialID()->GetValue(TriID, &MaterialID)
743     Если (!MaterialPaths.IsValidIndex(MaterialID))
745       Вызывает MeshOut.Attributes()->GetMaterialID()->SetValue(TriID, DefaultMaterialID)
747     Иначе
749       Вызывает MeshOut.Attributes()->GetMaterialID()->SetValue(TriID, MaterialID + MaterialOffset)
```

<a id="sym-115781"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert::__anonc07d59f40102

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 663 · function

```
UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert::__anonc07d59f40102(Private::FClothPatternWrapper::TriIDType)
```

Лямбда AST · строки 663–663

```
663 Захват лямбды — []
663 Возвращает 0
```

<a id="sym-115782"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert::__anonc07d59f40202

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 674 · function

```
int32 UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert::__anonc07d59f40202(Private::FClothPatternWrapper::TriIDType TriID)
```

Лямбда AST · строки 674–688

```
673 Захват лямбды — [PatternIndex, bIsRenderType, &ClothFacade]
675 Если (bIsRenderType)
677   Если (PatternIndex != INDEX_NONE)
679     Возвращает PatternIndex
681   Объявляет — const int32 FoundPattern = ClothFacade.FindRenderPatternByFaceIndex(TriID);
682   Вызывает check(FoundPattern != INDEX_NONE)
683   Возвращает FoundPattern
687 Возвращает 0
```

<a id="sym-115783"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 755 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert(const UChaosClothAsset * ClothAssetMeshIn,int32 LODIndex,int32 PatternIndex,EClothPatternVertexType VertexDataType,UE::Geometry::FDynamicMesh3 & MeshOut,int32 MaterialOffset,bool bFlip2DSimFaces,bool bConvertWeightMaps)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 755–770

```
765 Объявляет — const TArray<TSharedRef<const FManagedArrayCollection>>& ClothCollections = ClothAssetMeshIn->GetClothCollections();
766 Вызывает check(ClothCollections.IsValidIndex(LODIndex))
768 Объявляет — constexpr bool bDisableAttributes = false;
769 Вызывает Convert(ClothCollections[LODIndex], PatternIndex, VertexDataType, MeshOut, bDisableAttributes, MaterialOffset, bFlip2DSimFaces, bConvertWeightMaps)
```

<a id="sym-115784"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 777 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert(const TSharedRef<const FManagedArrayCollection> ClothCollection,int32 PatternIndex,EClothPatternVertexType VertexDataType,UE::Geometry::FDynamicMesh3 & MeshOut,bool bDisableAttributes,int32 MaterialOffset,bool bFlip2DSimFaces,bool bConvertWeightMaps)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else // #if WITH_EDITOR
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 777–789

```
788 Вызывает check(0)
```

<a id="sym-115785"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMesh.cpp, строка 791 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert(const UChaosClothAsset * ClothAssetMeshIn,int32 LODIndex,int32 PatternIndex,EClothPatternVertexType VertexDataType,UE::Geometry::FDynamicMesh3 & MeshOut,int32 MaterialOffset,bool bFlip2DSimFaces,bool bConvertWeightMaps)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else // #if WITH_EDITOR
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 791–803

```
802 Вызывает check(0)
```

<a id="sym-115786"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::FDynamicMeshSourceTriangleIdAttributeChange

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 19 · prototype

```
UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::FDynamicMeshSourceTriangleIdAttributeChange()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115787"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::~FDynamicMeshSourceTriangleIdAttributeChange

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 21 · prototype

```
UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::~FDynamicMeshSourceTriangleIdAttributeChange()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115788"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::SaveInitialTriangle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 23 · prototype

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::SaveInitialTriangle(const UE::Geometry::FDynamicMeshAttributeBase * Attribute,int TriangleID)
```

[Разбор связанной реализации](symbols-0116.md#sym-115821)

<a id="sym-115789"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::StoreAllFinalTriangles

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 25 · prototype

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::StoreAllFinalTriangles(const UE::Geometry::FDynamicMeshAttributeBase * Attribute,const TArray<int> & TriangleIDs)
```

[Разбор связанной реализации](symbols-0116.md#sym-115822)

<a id="sym-115790"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::Apply

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 27 · prototype

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::Apply(UE::Geometry::FDynamicMeshAttributeBase * Attribute,bool bRevert) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115823)

<a id="sym-115791"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::FDynamicMeshSourceTriangleIdAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 42 · prototype

```
UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::FDynamicMeshSourceTriangleIdAttribute()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115792"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::FDynamicMeshSourceTriangleIdAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 44 · function

```
UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::FDynamicMeshSourceTriangleIdAttribute(UE::Geometry::FDynamicMesh3 * InParent)
```

AST · строки 44–46

```
44 Инициализирует — : Parent(InParent)
45 Пустое тело функции.
```

<a id="sym-115793"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::~FDynamicMeshSourceTriangleIdAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 48 · prototype

```
UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::~FDynamicMeshSourceTriangleIdAttribute()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115794"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::GetParent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 50 · function

```
const UE::Geometry::FDynamicMesh3 * UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::GetParent() const
```

AST · строки 50–53

```
52 Возвращает Parent
```

<a id="sym-115795"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::GetParent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 54 · function

```
UE::Geometry::FDynamicMesh3 * UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::GetParent()
```

AST · строки 54–57

```
56 Возвращает Parent
```

<a id="sym-115796"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 59 · function

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::IsValid() const
```

AST · строки 59–62

```
61 Возвращает bValid
```

<a id="sym-115797"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::MakeCopy

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 64 · function

```
UE::Geometry::FDynamicMeshAttributeBase * UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::MakeCopy(UE::Geometry::FDynamicMesh3 * ParentIn) const
```

AST · строки 64–69

```
66 Объявляет — FDynamicMeshSourceTriangleIdAttribute* Attribute = new FDynamicMeshSourceTriangleIdAttribute(ParentIn);
67 Вызывает Attribute->Copy(*this)
68 Возвращает Attribute
```

<a id="sym-115798"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::MakeNew

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 71 · function

```
UE::Geometry::FDynamicMeshAttributeBase * UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::MakeNew(UE::Geometry::FDynamicMesh3 * ParentIn) const
```

AST · строки 71–76

```
73 Объявляет — FDynamicMeshSourceTriangleIdAttribute* Attribute = new FDynamicMeshSourceTriangleIdAttribute(ParentIn);
74 Вызывает Attribute->Initialize()
75 Возвращает Attribute
```

<a id="sym-115799"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CompactInPlace

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 78 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CompactInPlace(const UE::Geometry::FCompactMaps & CompactMaps)
```

AST · строки 78–93

```
80 Цикл — for (int32 FromTID = 0, NumTID = CompactMaps.NumTriangleMappings(); FromTID < NumTID; FromTID++)
82   Объявляет — const int32 ToTID = CompactMaps.GetTriangleMapping(FromTID);
83   Если (ToTID == UE::Geometry::FCompactMaps::InvalidID)
85     Переходит к следующей итерации — continue;
87   Если (ensure(ToTID <= FromTID))
89     Записывает в SourceTriangleIds[ToTID] значение SourceTriangleIds[FromTID]
92 Вызывает SourceTriangleIds.Resize(Parent->MaxTriangleID())
```

<a id="sym-115800"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Reparent

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 95 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Reparent(UE::Geometry::FDynamicMesh3 * NewParent)
```

Выполняет присваивание Parent из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в Parent значение NewParent
```

<a id="sym-115801"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CopyThroughMapping

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 100 · function

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CopyThroughMapping(const UE::Geometry::TDynamicAttributeBase<UE::Geometry::FDynamicMesh3> * Source,const UE::Geometry::FMeshIndexMappings & Mapping)
```

AST · строки 100–112

```
102 Перебор — for (const TPair<int32, int32>& MapTID : Mapping.GetTriangleMap().GetForwardMap())
104   Объявляет — int32 SourceTId;
105   Если (!ensure(Source->CopyOut(MapTID.Key, &SourceTId, sizeof(SourceTId))))
107     Возвращает false
109   Вызывает SetValue(MapTID.Value, SourceTId)
111 Возвращает true
```

<a id="sym-115802"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Append

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 114 · function

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Append(const TDynamicAttributeBase & Source,const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 114–136

```
116 Объявляет — int32 NewMaxID = Info.NumTriangle + Info.TriangleOffset;
117 Если (NewMaxID > SourceTriangleIds.Num())
119   Вызывает SourceTriangleIds.SetNum(NewMaxID)
121 Цикл — for (int32 Idx = 0; Idx < Info.NumTriangle; ++Idx)
123   Объявляет — int32 TargetID = Idx + Info.TriangleOffset;
124   Если (!Parent->IsTriangle(TargetID))
126     Переходит к следующей итерации — continue;
128   Объявляет — int32 SourceTID;
129   Если (!ensure(Source.CopyOut(Idx, &SourceTID, sizeof(SourceTID))))
131     Возвращает false
133   Вызывает SetValue(Idx + Info.TriangleOffset, SourceTID)
135 Возвращает true
```

<a id="sym-115803"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::AppendDefaulted

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 138 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::AppendDefaulted(const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 138–145

```
140 Объявляет — int32 NewMaxID = Info.NumTriangle + Info.TriangleOffset;
141 Если (NewMaxID > SourceTriangleIds.Num())
143   Вызывает SourceTriangleIds.Resize(NewMaxID, INDEX_NONE)
```

<a id="sym-115804"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CopyOut

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 147 · function

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CopyOut(int RawID,void * Buffer,int BufferSize) const
```

AST · строки 147–156

```
149 Если (BufferSize != sizeof(int32) || !Parent->IsTriangle(RawID))
151   Возвращает false
154 Записывает в *static_cast<int32*>(Buffer) значение SourceTriangleIds[RawID]
155 Возвращает true
```

<a id="sym-115805"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CopyIn

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 158 · function

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::CopyIn(int RawID,void * Buffer,int BufferSize)
```

AST · строки 158–167

```
160 Если (BufferSize != sizeof(int32) || !Parent->IsTriangle(RawID))
162   Возвращает false
165 Записывает в SourceTriangleIds[RawID] значение *static_cast<int32*>(Buffer)
166 Возвращает true
```

<a id="sym-115806"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::NewBlankChange

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 169 · function

```
TUniquePtr<UE::Geometry::TDynamicAttributeChangeBase<UE::Geometry::FDynamicMesh3>> UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::NewBlankChange() const
```

AST · строки 169–172

```
171 Возвращает MakeUnique<FDynamicMeshSourceTriangleIdAttributeChange>()
```

<a id="sym-115807"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 174 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Initialize()
```

AST · строки 174–178

```
176 Вызывает SourceTriangleIds.Resize(Parent->MaxTriangleID())
177 Вызывает SourceTriangleIds.Fill(INDEX_NONE)
```

<a id="sym-115808"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::InitializeFromArray

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 180 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::InitializeFromArray(TConstArrayView<int32> TriangleToNonManifoldVertexIDMap)
```

AST · строки 180–190

```
182 Вызывает check(TriangleToNonManifoldVertexIDMap.Num() == Parent->MaxTriangleID())
183 Вызывает SourceTriangleIds.Resize(Parent->MaxTriangleID())
185 Перебор — for (int32 TriangleID : Parent->TriangleIndicesItr())
187   Вызывает SetValue(TriangleID, TriangleToNonManifoldVertexIDMap[TriangleID])
189 Записывает в bValid значение true
```

<a id="sym-115809"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Copy

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 192 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::Copy(const FDynamicMeshSourceTriangleIdAttribute & Copy)
```

AST · строки 192–197

```
194 Вызывает UE::Geometry::FDynamicMeshAttributeBase::CopyParentClassData(Copy)
195 Записывает в SourceTriangleIds значение Copy.SourceTriangleIds
196 Записывает в bValid значение Copy.bValid
```

<a id="sym-115810"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::GetValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 199 · function

```
int32 UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::GetValue(int32 InTriangleId) const
```

Возвращает результат индексирования SourceTriangleIds значением InTriangleId. Проверка допустимости индекса внутри оператора [] зависит от типа SourceTriangleIds.

AST · строки 199–202

```
201 Возвращает SourceTriangleIds[InTriangleId]
```

<a id="sym-115811"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::SetValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 204 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::SetValue(int32 InTriangleId,int32 InSourceTriangled)
```

AST · строки 204–207

```
206 Записывает в SourceTriangleIds[InTriangleId] значение InSourceTriangled
```

<a id="sym-115812"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnSplitEdge

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 210 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnSplitEdge(const DynamicMeshInfo::FEdgeSplitInfo &)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в bValid значение false
```

<a id="sym-115813"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnFlipEdge

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 215 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnFlipEdge(const DynamicMeshInfo::FEdgeFlipInfo & FlipInfo)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в bValid значение false
```

<a id="sym-115814"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnCollapseEdge

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 220 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnCollapseEdge(const DynamicMeshInfo::FEdgeCollapseInfo &)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в bValid значение false
```

<a id="sym-115815"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnPokeTriangle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 225 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnPokeTriangle(const DynamicMeshInfo::FPokeTriangleInfo &)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в bValid значение false
```

<a id="sym-115816"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnMergeEdges

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 230 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnMergeEdges(const DynamicMeshInfo::FMergeEdgesInfo &)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в bValid значение false
```

<a id="sym-115817"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnMergeVertices

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 235 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnMergeVertices(const DynamicMeshInfo::FMergeVerticesInfo &)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в bValid значение false
```

<a id="sym-115818"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnSplitVertex

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 240 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnSplitVertex(const DynamicMeshInfo::FVertexSplitInfo &,const TArrayView<const int> &)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в bValid значение false
```

<a id="sym-115819"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnNewVertex

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 245 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnNewVertex(int VertexID,bool bInserted)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в bValid значение false
```

<a id="sym-115820"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnRemoveVertex

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 250 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttribute::OnRemoveVertex(int VertexID)
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в bValid значение false
```

<a id="sym-115821"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::SaveInitialTriangle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 257 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::SaveInitialTriangle(const UE::Geometry::FDynamicMeshAttributeBase * Attribute,int TriangleID)
```

AST · строки 257–266

```
259 Объявляет — const FDynamicMeshSourceTriangleIdAttribute* SourceAttribute = static_cast<const FDynamicMeshSourceTriangleIdAttribute*>(Attribute);
260 Если (OldSourceTriangleIds.IsEmpty())
262   Записывает в bOldInvalidState значение SourceAttribute->IsValid()
265 Вызывает OldSourceTriangleIds.Emplace(TriangleID, SourceAttribute->GetValue(TriangleID))
```

<a id="sym-115822"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::StoreAllFinalTriangles

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 268 · function

```
void UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::StoreAllFinalTriangles(const UE::Geometry::FDynamicMeshAttributeBase * Attribute,const TArray<int> & TriangleIDs)
```

AST · строки 268–279

```
270 Вызывает NewSourceTriangleIds.Reserve(NewSourceTriangleIds.Num() + TriangleIDs.Num())
271 Объявляет — const FDynamicMeshSourceTriangleIdAttribute* SourceAttribute = static_cast<const FDynamicMeshSourceTriangleIdAttribute*>(Attribute);
272 Перебор — for (int32 TriangleID : TriangleIDs)
274   Вызывает NewSourceTriangleIds.Emplace(TriangleID, SourceAttribute->GetValue(TriangleID))
278 Записывает в bNewInvalidState значение SourceAttribute->IsValid()
```

<a id="sym-115823"></a>

## UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::Apply

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 281 · function

```
bool UE::Chaos::ClothAsset::FDynamicMeshSourceTriangleIdAttributeChange::Apply(UE::Geometry::FDynamicMeshAttributeBase * Attribute,bool bRevert) const
```

AST · строки 281–297

```
283 Объявляет — const TArray<TPair<int32, int32>>& Changes = bRevert ? OldSourceTriangleIds : NewSourceTriangleIds;
284 Объявляет — FDynamicMeshSourceTriangleIdAttribute* SourceAttribute = static_cast<FDynamicMeshSourceTriangleIdAttribute*>(Attribute);
285 Перебор — for (const TPair<int32, int32>& Item : Changes)
287   Если (ensure(SourceAttribute->GetParent()->IsTriangle(Item.Key)))
289     Вызывает SourceAttribute->SetValue(Item.Key, Item.Value)
294 Записывает в SourceAttribute->bValid значение bRevert ? bOldInvalidState : bNewInvalidState
296 Возвращает true
```

<a id="sym-115824"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::FClothPatternToDynamicMeshMappingSupport

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 299 · function

```
UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::FClothPatternToDynamicMeshMappingSupport(const UE::Geometry::FDynamicMesh3 & Mesh)
```

AST · строки 299–303

```
300 Инициализирует — : UE::Geometry::FNonManifoldMappingSupport(Mesh)
302 Вызывает Reset(Mesh)
```

<a id="sym-115825"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 307 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::Reset(const UE::Geometry::FDynamicMesh3 & Mesh)
```

AST · строки 307–318

```
309 Вызывает UE::Geometry::FNonManifoldMappingSupport::Reset(Mesh)
311 Если (const UE::Geometry::FDynamicMeshAttributeSet* Attributes = DynamicMesh->Attributes())
313   Если (Attributes->HasAttachedAttribute(ClothMeshTIDsAttrName))
315     Записывает в SrcTIDsAttribute значение static_cast<const FDynamicMeshSourceTriangleIdAttribute*>(Attributes->GetAttachedAttribute(ClothMeshTIDsAttrName))
```

<a id="sym-115826"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedTriangleInSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 320 · function

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedTriangleInSource() const
```

AST · строки 320–323

```
322 Возвращает SrcTIDsAttribute != nullptr && SrcTIDsAttribute->IsValid()
```

<a id="sym-115827"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::GetOriginalTriangleID

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 325 · function

```
int32 UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::GetOriginalTriangleID(const int32 Tid) const
```

AST · строки 325–335

```
327 Вызывает checkSlow(DynamicMesh->IsTriangle(Tid))
329 Объявляет — int32 Result = Tid;
330 Если (SrcTIDsAttribute)
332   Записывает в Result значение SrcTIDsAttribute->GetValue(Tid)
334 Возвращает Result
```

<a id="sym-115828"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 337 · function

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData(const TArray<int32> & TriangleToOriginalVertexIDMap,UE::Geometry::FDynamicMesh3 & InOutMesh)
```

AST · строки 337–362

```
339 Объявляет — const int32 MaxTID = InOutMesh.MaxTriangleID();
340 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* const Attributes = InOutMesh.Attributes();
342 Если (TriangleToOriginalVertexIDMap.Num() < MaxTID || !Attributes)
344   Возвращает false
348 Объявляет — FDynamicMeshSourceTriangleIdAttribute* TIDAttr = [&Attributes, &InOutMesh] { // replace existing buffer. we *should* be able to re-use it if (Attributes->HasAttachedAttribute(ClothMeshTIDsAttrName)) { Attributes->RemoveAttribute(ClothMeshTIDsAttrName); } FDynamicMeshSourceTriangleIdAttribute* SrcMeshTIDAttr = new FDynamicMeshSourceTriangleIdAttribute(&InOutMesh); SrcMeshTIDAttr->SetName(ClothMeshTIDsAttrName); InOutMesh.Attributes()->AttachAttribute(ClothMeshTIDsAttrName, SrcMeshTIDAttr); return SrcMeshTIDAttr; }();
360 Вызывает TIDAttr->InitializeFromArray(TriangleToOriginalVertexIDMap)
361 Возвращает true
```

<a id="sym-115829"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData::__anon71687fbd0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 348 · function

```
UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData::__anon71687fbd0102
```

Лямбда AST · строки 348–358

```
348 Захват лямбды — [&Attributes, &InOutMesh]
350 Если (Attributes->HasAttachedAttribute(ClothMeshTIDsAttrName))
352   Вызывает Attributes->RemoveAttribute(ClothMeshTIDsAttrName)
354 Объявляет — FDynamicMeshSourceTriangleIdAttribute* SrcMeshTIDAttr = new FDynamicMeshSourceTriangleIdAttribute(&InOutMesh);
355 Вызывает SrcMeshTIDAttr->SetName(ClothMeshTIDsAttrName)
356 Вызывает InOutMesh.Attributes()->AttachAttribute(ClothMeshTIDsAttrName, SrcMeshTIDAttr)
357 Возвращает SrcMeshTIDAttr
```

<a id="sym-115830"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveTriangleMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.cpp, строка 364 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveTriangleMappingData(UE::Geometry::FDynamicMesh3 & InOutMesh)
```

AST · строки 364–372

```
366 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* Attributes = InOutMesh.Attributes();
368 Если (Attributes && Attributes->HasAttachedAttribute(ClothMeshTIDsAttrName))
370   Вызывает Attributes->RemoveAttribute(ClothMeshTIDsAttrName)
```

<a id="sym-115831"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::FSimpleSrcMeshInterface

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 33 · function

```
UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::FSimpleSrcMeshInterface(const TArray<FVector3f> & InPositions,const TArray<uint32> & InIndices)
```

AST · строки 33–49

```
34 Инициализирует — :Positions(InPositions), Indices(InIndices)
36 Вызывает VertIDs.SetNumUninitialized(Positions.Num())
37 Цикл — for (int32 VtxIndex = 0; VtxIndex < Positions.Num(); ++VtxIndex)
39   Записывает в VertIDs[VtxIndex] значение VtxIndex
42 Вызывает check(Indices.Num() % 3 == 0)
43 Объявляет — const int32 NumFaces = Indices.Num() / 3;
44 Вызывает TriIDs.SetNumUninitialized(NumFaces)
45 Цикл — for (int32 TriIndex = 0; TriIndex < NumFaces; ++TriIndex)
47   Записывает в TriIDs[TriIndex] значение 3 * TriIndex
```

<a id="sym-115832"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::NumTris

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 52 · function

```
int32 UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::NumTris() const
```

Возвращает результат TriIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TriIDs.Num()
```

<a id="sym-115833"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::NumVerts

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 53 · function

```
int32 UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::NumVerts() const
```

Возвращает результат VertIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает VertIDs.Num()
```

<a id="sym-115834"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetVertIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 56 · function

```
const TArray<VertIDType> & UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetVertIDs() const
```

Границы Ctags · строки 56–56

```
56 Возвращает VertIDs
```

<a id="sym-115835"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetPosition

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 57 · function

```
const FVector UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetPosition(const VertIDType VtxID) const
```

Возвращает результат FVector с аргументами Positions[VtxID]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FVector(Positions[VtxID])
```

<a id="sym-115836"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetTriIDs

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 60 · function

```
const TArray<TriIDType> & UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetTriIDs() const
```

Границы Ctags · строки 60–60

```
60 Возвращает TriIDs
```

<a id="sym-115837"></a>

## UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetTri

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 62 · function

```
bool UE::Chaos::ClothAsset::Private::FSimpleSrcMeshInterface::GetTri(const TriIDType TriID,VertIDType & VID0,VertIDType & VID1,VertIDType & VID2) const
```

AST · строки 62–69

```
64 Записывает в VID0 значение Indices[TriID + 0]
65 Записывает в VID1 значение Indices[TriID + 1]
66 Записывает в VID2 значение Indices[TriID + 2]
68 Возвращает true
```

<a id="sym-115838"></a>

## UClothingAssetToChaosClothAssetExporter::GetExportedType

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 81 · function

```
UClass * UClothingAssetToChaosClothAssetExporter::GetExportedType() const
```

Возвращает результат UChaosClothAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает UChaosClothAsset::StaticClass()
```

<a id="sym-115839"></a>

## UClothingAssetToChaosClothAssetExporter::Export

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 86 · function

```
void UClothingAssetToChaosClothAssetExporter::Export(const UClothingAssetBase * ClothingAsset,UObject * ExportedAsset)
```

AST · строки 86–187

```
88 Объявляет — using namespace UE::Chaos::ClothAsset;
90 Объявляет — const UClothingAssetCommon* const ClothingAssetCommon = ExactCast<UClothingAssetCommon>(ClothingAsset);
91 Если (!ClothingAssetCommon)
93   Объявляет — const FText TitleMessage = LOCTEXT("ClothingAssetExporterTitle", "Error Exporting Clothing Asset");
94   Объявляет — const FText ErrorMessage = LOCTEXT("ClothingAssetExporterError", "Can only export from known ClothingAssetCommon types.");
95   Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, ErrorMessage, TitleMessage)
96   Завершает вызов без значения
99 Объявляет — UChaosClothAsset* const ClothAsset = CastChecked<UChaosClothAsset>(ExportedAsset);
100 Вызывает check(ClothAsset)
108 Объявляет — const TArray<ILegacyClothingConverterProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ILegacyClothingConverterProvider>( ILegacyClothingConverterProvider::FeatureName);
111 Если (Providers.Num() > 0 && Providers[0])
113   Если (Providers[0]->ConvertInto(ClothingAssetCommon, ClothAsset))
115     Завершает вызов без значения
119   Объявляет — const FText TitleMessage = LOCTEXT("ClothingAssetExporterTitle", "Error Exporting Clothing Asset");
120   Объявляет — const FText ErrorMessage = LOCTEXT("ClothingAssetConverterFailed", "Legacy clothing asset conversion failed. See the Output Log for details.");
121   Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, ErrorMessage, TitleMessage)
122   Завершает вызов без значения
125 Объявляет — static const FString DefaultMaterialPathName = FString(TEXT("/Engine/EditorMaterials/Cloth/CameraLitDoubleSided.CameraLitDoubleSided"));
126 Объявляет — const FString PhysicsAssetPathName = ClothingAssetCommon->PhysicsAsset ? ClothingAssetCommon->PhysicsAsset->GetPathName() : FString();
127 Объявляет — const FString SkeletalMeshPathName = CastChecked<USkeletalMesh>(ClothingAssetCommon->GetOuter())->GetPathName();
129 Объявляет — const int32 NumLods = ClothingAssetCommon->LodData.Num();
130 Объявляет — TArray<TSharedRef<const FManagedArrayCollection>> ClothCollections;
131 Вызывает ClothCollections.Reset(NumLods)
134 Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
136   Объявляет — const FClothLODDataCommon& ClothLODData = ClothingAssetCommon->LodData[LodIndex];
137   Объявляет — const FClothPhysicalMeshData& PhysicalMeshData = ClothLODData.PhysicalMeshData;
139   Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
140   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
141   Вызывает ClothFacade.DefineSchema()
143   Объявляет — using namespace UE::Chaos::ClothAsset::Private;
146   Объявляет — UE::Geometry::TToDynamicMeshBase<FSimpleSrcMeshInterface> ToDynamicMesh;
147   Объявляет — FSimpleSrcMeshInterface SimpleSrc(PhysicalMeshData.Vertices, PhysicalMeshData.Indices);
149   Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
150   Вызывает ToDynamicMesh.Convert(DynamicMesh, SimpleSrc, [](FSimpleSrcMeshInterface::TriIDType) {return 0; })
151   Вызывает UE::Geometry::FNonManifoldMappingSupport::AttachNonManifoldVertexMappingData(ToDynamicMesh.ToSrcVertIDMap, DynamicMesh)
153   Объявляет — constexpr int32 UVChannelIndexNone = INDEX_NONE;
154   Объявляет — constexpr bool bAppend = false;
155   Вызывает FClothGeometryTools::BuildSimMeshFromDynamicMesh(ClothCollection, DynamicMesh, UVChannelIndexNone, FVector2f(1.f), bAppend)
158   Вызывает ClothFacade.SetPhysicsAssetSoftObjectPathName(PhysicsAssetPathName)
160   Вызывает ClothFacade.SetSkeletalMeshSoftObjectPathName(SkeletalMeshPathName)
163   Объявляет — constexpr bool bBindSimMesh = true;
164   Объявляет — constexpr bool bBindRenderMesh = false;
165   Вызывает FClothGeometryTools::BindMeshToRootBone(ClothCollection, bBindSimMesh, bBindRenderMesh)
168   Объявляет — constexpr bool bSingleRenderPattern = true;
169   Вызывает FClothGeometryTools::CopySimMeshToRenderMesh(ClothCollection, DefaultMaterialPathName, bSingleRenderPattern)
171   Вызывает ClothCollections.Emplace(MoveTemp(ClothCollection))
174 Если (!NumLods)
177   Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
178   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
179   Вызывает ClothFacade.DefineSchema()
180   Вызывает ClothFacade.SetPhysicsAssetSoftObjectPathName(PhysicsAssetPathName)
181   Вызывает ClothFacade.SetSkeletalMeshSoftObjectPathName(SkeletalMeshPathName)
182   Вызывает ClothCollections.Emplace(MoveTemp(ClothCollection))
186 Вызывает ClothAsset->Build(ClothCollections)
```

<a id="sym-115840"></a>

## UClothingAssetToChaosClothAssetExporter::Export::__anond4533b350102

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.cpp, строка 150 · function

```
UClothingAssetToChaosClothAssetExporter::Export::__anond4533b350102(FSimpleSrcMeshInterface::TriIDType)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает 0
```

<a id="sym-115841"></a>

## UClothingAssetToChaosClothAssetExporter::GetExportedType

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.h, строка 18 · prototype

```
UClass * UClothingAssetToChaosClothAssetExporter::GetExportedType() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115838)

Комментарий исходника

```
Return the class of the exported asset type.
```

<a id="sym-115842"></a>

## UClothingAssetToChaosClothAssetExporter::Export

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/ClothingAssetToClothAssetExporter.h, строка 25 · prototype

```
void UClothingAssetToChaosClothAssetExporter::Export(const UClothingAssetBase * ClothingAsset,UObject * ExportedAsset)
```

[Разбор связанной реализации](symbols-0116.md#sym-115839)

Комментарий исходника

```
Export the specified asset.
\param ClothingAsset the source clothing asset to be exported.
\param ExportedAsset the destination asset object in the exported type provided by the caller, ready to be filled by the Export function.
```

<a id="sym-115843"></a>

## UClothAssetEditorSkeletalMeshConverter::ExportToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/SkeletalMeshConverter.cpp, строка 19 · function

```
bool UClothAssetEditorSkeletalMeshConverter::ExportToSkeletalMesh(const UChaosClothAssetBase & ClothAssetBase,USkeletalMesh & SkeletalMesh) const
```

AST · строки 19–143

```
21 Объявляет — using namespace UE::Chaos::ClothAsset;
24 Объявляет — TArray<UMaterialInterface*> RenderMaterials;
25 Объявляет — TArray<FDynamicMesh3> DynamicMeshes;
27 Объявляет — const int32 NumLods = ClothAssetBase.GetLODNum();
28 Вызывает DynamicMeshes.SetNum(NumLods)
30 Объявляет — int32 MaterialOffset = 0;
32 Объявляет — const int32 NumModels = ClothAssetBase.GetNumClothSimulationModels();
34 Цикл — for (int32 ModelIndex = 0; ModelIndex < NumModels; ++ModelIndex)
36   Объявляет — const TArray<TSharedRef<const FManagedArrayCollection>>& ClothCollections = ClothAssetBase.GetCollections(ModelIndex);
38   Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
40     Если (!ClothCollections.IsValidIndex(LodIndex))
42       Переходит к следующей итерации — continue;
44     Объявляет — const TSharedRef<const FManagedArrayCollection>& ClothCollection = ClothCollections[LodIndex];
45     Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
47     Если (ClothFacade.IsValid())
49       Объявляет — FDynamicMesh3 DynamicMeshPiece;
51       Объявляет — constexpr bool bDisableAttributes = false;
52       Объявляет — constexpr bool bFlip2DSimFaces = false;
53       Объявляет — constexpr bool bConvertWeightMaps = false;
54       Объявляет — const int32 PatternIndex = INDEX_NONE;
55       Вызывает DynamicMeshPiece.EnableAttributes()
56       Вызывает DynamicMeshPiece.Attributes()->EnableMaterialID()
57       Объявляет — FClothPatternToDynamicMesh ClothPatternToDynamicMesh;
58       Вызывает ClothPatternToDynamicMesh.Convert( ClothCollection, PatternIndex, EClothPatternVertexType::Render, DynamicMeshPiece, bDisableAttributes, MaterialOffset, bFlip2DSimFaces, bConvertWeightMaps)
68       Если (!DynamicMeshes[LodIndex].VertexCount() || !DynamicMeshes[LodIndex].TriangleCount())
70         Записывает в DynamicMeshes[LodIndex] значение MoveTemp(DynamicMeshPiece)
72       Иначе
74         Вызывает DynamicMeshes[LodIndex].AppendWithOffsets(DynamicMeshPiece)
77       Объявляет — const TArrayView<const FSoftObjectPath> MaterialPaths = ClothFacade.GetRenderMaterialSoftObjectPathName();
78       Вызывает RenderMaterials.Reserve(RenderMaterials.Num() + MaterialPaths.Num())
79       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialPaths.Num(); ++MaterialIndex)
81         Вызывает RenderMaterials.Emplace(Cast<UMaterialInterface>(MaterialPaths[MaterialIndex].TryLoad()))
83       Обновляет MaterialOffset операцией += с MaterialPaths.Num()
89 Объявляет — TArray<const FMeshDescription*> MeshDescriptions;
91 Вызывает SkeletalMesh.PreEditChange(nullptr)
92 Вызывает SkeletalMesh.GetImportedModel()->LODModels.Empty()
93 Вызывает SkeletalMesh.SetNumSourceModels(0)
95 Объявляет — TArray<FMeshDescription> LocalDescriptions;
96 Перебор — for (const FDynamicMesh3& DynamicMesh : DynamicMeshes)
99   Объявляет — FMeshDescription& MeshDescription = LocalDescriptions.AddDefaulted_GetRef();
102   Объявляет — FSkeletalMeshAttributes Attributes(MeshDescription);
103   Вызывает Attributes.Register()
106   Объявляет — FConversionToMeshDescriptionOptions ConverterOptions;
107   Объявляет — FDynamicMeshToMeshDescription Converter(ConverterOptions);
108   Объявляет — constexpr bool bCopyTangents = true;
109   Вызывает Converter.Convert(&DynamicMesh, MeshDescription, bCopyTangents)
112   Вызывает MeshDescriptions.Add(&MeshDescription)
115 Объявляет — TArray<FSkeletalMaterial> SkeletalMaterials;
116 Вызывает SkeletalMaterials.Reserve(RenderMaterials.Num())
117 Перебор — for (UMaterialInterface* RenderMaterial : RenderMaterials)
119   Если (RenderMaterial)
121     Вызывает SkeletalMaterials.Emplace(RenderMaterial, RenderMaterial->GetFName())
123   Иначе
125     Вызывает SkeletalMaterials.Emplace(UMaterial::GetDefaultMaterial(MD_Surface))
128 Если (!SkeletalMaterials.Num())
130   Вызывает SkeletalMaterials.Emplace(UMaterial::GetDefaultMaterial(MD_Surface))
133 Объявляет — FStaticToSkeletalMeshConverter::FInitializationParams Parameters;
134 Записывает в Parameters.Materials значение SkeletalMaterials
135 Записывает в Parameters.bRecomputeNormals значение false
136 Записывает в Parameters.bRecomputeTangents значение false
138 Возвращает FStaticToSkeletalMeshConverter::InitializeSkeletalMeshFromMeshDescriptions( &SkeletalMesh, MeshDescriptions, ClothAssetBase.GetRefSkeleton(), Parameters)
```

<a id="sym-115844"></a>

## UClothAssetEditorSkeletalMeshConverter::ExportToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Private/ChaosClothAsset/SkeletalMeshConverter.h, строка 15 · prototype

```
bool UClothAssetEditorSkeletalMeshConverter::ExportToSkeletalMesh(const class UChaosClothAssetBase & ClothAssetBase,class USkeletalMesh & SkeletalMesh) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115843)

Комментарий исходника

```
Build a skeletal mesh from the specified Cloth Asset.
```

<a id="sym-115845"></a>

## UE::Chaos::ClothAsset::FClothAssetEditorStyle::FClothAssetEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetEditorStyle.h, строка 17 · prototype

```
UE_API UE::Chaos::ClothAsset::FClothAssetEditorStyle::FClothAssetEditorStyle()
```

[Разбор связанной реализации](symbols-0116.md#sym-115695)

<a id="sym-115846"></a>

## UE::Chaos::ClothAsset::FClothAssetEditorStyle::~FClothAssetEditorStyle

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetEditorStyle.h, строка 18 · prototype

```
UE_API UE::Chaos::ClothAsset::FClothAssetEditorStyle::~FClothAssetEditorStyle()
```

[Разбор связанной реализации](symbols-0116.md#sym-115696)

<a id="sym-115847"></a>

## UE::Chaos::ClothAsset::FClothAssetEditorStyle::Get

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetEditorStyle.h, строка 21 · function

```
FClothAssetEditorStyle & UE::Chaos::ClothAsset::FClothAssetEditorStyle::Get()
```

Границы Ctags · строки 21–28

```
23 Если (!Singleton.IsSet())
25   Вызывает Singleton.Emplace()
27 Возвращает Singleton.GetValue()
```

<a id="sym-115848"></a>

## UE::Chaos::ClothAsset::FClothAssetEditorStyle::Destroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetEditorStyle.h, строка 30 · function

```
void UE::Chaos::ClothAsset::FClothAssetEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Singleton.Reset()
```

<a id="sym-115849"></a>

## UChaosClothAssetFactory::UChaosClothAssetFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 21 · prototype

```
UE_API UChaosClothAssetFactory::UChaosClothAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0116.md#sym-115698)

<a id="sym-115850"></a>

## UChaosClothAssetFactory::CanCreateNew

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 24 · function

```
bool UChaosClothAssetFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-115851"></a>

## UChaosClothAssetFactory::FactoryCanImport

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 25 · function

```
bool UChaosClothAssetFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-115852"></a>

## UChaosClothAssetFactory::ShouldShowInNewMenu

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 26 · function

```
bool UChaosClothAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-115853"></a>

## UChaosClothAssetFactory::FactoryCreateNew

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 27 · prototype

```
UE_API UObject * UChaosClothAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0116.md#sym-115700)

<a id="sym-115854"></a>

## UChaosClothAssetFactory::GetDefaultNewAssetName

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 28 · prototype

```
UE_API FString UChaosClothAssetFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115701)

<a id="sym-115855"></a>

## UChaosClothAssetFactory::CreateClothAssetFromTemplate

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothAssetFactory.h, строка 41 · prototype

```
UE_API UObject * UChaosClothAssetFactory::CreateClothAssetFromTemplate(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,const FString * TemplatePath,bool bEmbedDataflow)
```

[Разбор связанной реализации](symbols-0116.md#sym-115699)

Комментарий исходника

```
Non-modal helper that creates a new cloth asset from a Dataflow template asset path,
bypassing the template-picker dialog. Use from scripted / agent-driven flows.
@param Class           Asset class to create (typically UChaosClothAsset::StaticClass()).
@param Parent          Outer package for the new asset.
@param Name            Asset name.
@param Flags           Object flags.
@param TemplatePath    Object path of the Dataflow template to clone (may be nullptr for "no Dataflow").
@param bEmbedDataflow  Whether to embed the Dataflow graph in the asset or keep it external.
```

<a id="sym-115856"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMesh.h, строка 31 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert(const TSharedRef<const FManagedArrayCollection> ClothCollection,int32 PatternIndex,EClothPatternVertexType VertexDataType,UE::Geometry::FDynamicMesh3 & MeshOut,bool bDisableAttributes=false,int32 MaterialOffset=INDEX_NONE,bool bFlip2DSimFaces=false,bool bConvertWeightMaps=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0116.md#sym-115780) · [вариант 2](symbols-0116.md#sym-115784)

<a id="sym-115857"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMesh.h, строка 41 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothPatternToDynamicMesh::Convert(const UChaosClothAsset * ClothAssetMeshIn,int32 LODIndex,int32 PatternIndex,EClothPatternVertexType VertexDataType,UE::Geometry::FDynamicMesh3 & MeshOut,int32 MaterialOffset=INDEX_NONE,bool bFlip2DSimFaces=false,bool bConvertWeightMaps=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0116.md#sym-115783) · [вариант 2](symbols-0116.md#sym-115785)

<a id="sym-115858"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::FClothPatternToDynamicMeshMappingSupport

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 20 · prototype

```
UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::FClothPatternToDynamicMeshMappingSupport(const UE::Geometry::FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0116.md#sym-115824)

<a id="sym-115859"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 25 · prototype

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::Reset(const UE::Geometry::FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0116.md#sym-115825)

Комментарий исходника

```
Update the support for a new DynamicMesh.
```

<a id="sym-115860"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedVertexInSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 30 · function

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedVertexInSource() const
```

Возвращает результат IsNonManifoldVertexInSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает IsNonManifoldVertexInSource()
```

<a id="sym-115861"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedTriangleInSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 38 · prototype

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedTriangleInSource() const
```

[Разбор связанной реализации](symbols-0116.md#sym-115826)

Комментарий исходника

```
Return true if attribute data indicates that the source data that was converted to this DynamicMesh contained mapped triangles.
```

<a id="sym-115862"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 46 · function

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedVertexID(const int32 vid) const
```

AST · строки 46–49

```
48 Возвращает !(vid == GetOriginalNonManifoldVertexID(vid))
```

<a id="sym-115863"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedTriangleID

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 57 · function

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::IsMappedTriangleID(const int32 Tid) const
```

AST · строки 57–60

```
59 Возвращает !(Tid == GetOriginalTriangleID(Tid))
```

<a id="sym-115864"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::GetOriginalVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 69 · function

```
int32 UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::GetOriginalVertexID(const int32 vid) const
```

Возвращает результат GetOriginalNonManifoldVertexID с аргументами vid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает GetOriginalNonManifoldVertexID(vid)
```

<a id="sym-115865"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::GetOriginalTriangleID

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 81 · prototype

```
int32 UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::GetOriginalTriangleID(const int32 Tid) const
```

[Разбор связанной реализации](symbols-0116.md#sym-115827)

Комментарий исходника

```
Return the triangle ID in the original cloth data used to generate this DynamicMesh associated with the provided triangle id.
In the case that the source data was actually manifold the returned triangle id will be identical to the DynamicMesh triangle id.
@param Tid - the id of a triangle in the DynamicMesh.

Note: the code assumes but does not check that Tid is a valid triangle id
```

<a id="sym-115866"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachVertexMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 93 · function

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachVertexMappingData(const TArray<int32> & VertexToOriginalVertexIDMap,UE::Geometry::FDynamicMesh3 & InOutMesh)
```

Возвращает результат AttachNonManifoldVertexMappingData с аргументами VertexToOriginalVertexIDMap, InOutMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает AttachNonManifoldVertexMappingData(VertexToOriginalVertexIDMap, InOutMesh)
```

<a id="sym-115867"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 105 · prototype

```
bool UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::AttachTriangleMappingData(const TArray<int32> & TriangleToOriginalVertexIDMap,UE::Geometry::FDynamicMesh3 & InOutMesh)
```

[Разбор связанной реализации](symbols-0116.md#sym-115828)

Комментарий исходника

```
Attaches or replaces  triangle mapping data to the provided mesh.
@param TriangleToOriginalVertexIDMap - an array that maps each DynamicMesh triangle id to the associated original triangle id.
@return false on failure (no attribute will be attached to the DynamicMesh in this case)

Note: Failure occurs if the DynamicMesh does not have attributes enabled or if the provided array is not long enough to provide a mapping value for each DynamicMesh triangle id.
```

<a id="sym-115868"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveVertexMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 113 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveVertexMappingData(UE::Geometry::FDynamicMesh3 & InOutMesh)
```

Передаёт управление RemoveNonManifoldVertexMappingData с аргументами InOutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает RemoveNonManifoldVertexMappingData(InOutMesh)
```

<a id="sym-115869"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveTriangleMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 118 · prototype

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveTriangleMappingData(UE::Geometry::FDynamicMesh3 & InOutMesh)
```

[Разбор связанной реализации](symbols-0116.md#sym-115830)

<a id="sym-115870"></a>

## UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveAllMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/ClothPatternToDynamicMeshMappingSupport.h, строка 126 · function

```
void UE::Chaos::ClothAsset::FClothPatternToDynamicMeshMappingSupport::RemoveAllMappingData(UE::Geometry::FDynamicMesh3 & InOutMesh)
```

AST · строки 126–130

```
128 Вызывает RemoveAllNonManifoldMappingData(InOutMesh)
129 Вызывает RemoveTriangleMappingData(InOutMesh)
```

<a id="sym-115871"></a>

## UE::Chaos::ClothAsset::ILegacyClothingConverterProvider::ConvertInto

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/Public/ChaosClothAsset/LegacyClothingConverterProvider.h, строка 30 · prototype

```
bool UE::Chaos::ClothAsset::ILegacyClothingConverterProvider::ConvertInto(const UClothingAssetCommon * Source,UChaosClothAsset * Target) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-115872"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::AddRenderPatternFromSkeletalMeshSection

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 33 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::AddRenderPatternFromSkeletalMeshSection(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FSkeletalMeshLODModel & SkeletalMeshModel,const int32 SectionIndex,const FSoftObjectPath & RenderMaterialPathName)
```

[Разбор связанной реализации](symbols-0117.md#sym-116012)

<a id="sym-115873"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::AddSimPatternsFromSkeletalMeshSection

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 35 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::AddSimPatternsFromSkeletalMeshSection(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FSkeletalMeshLODModel & SkeletalMeshModel,const int32 SectionIndex,const int32 UVChannelIndex,const FVector2f & UVScale,bool bImportNormals=false,TArray<int32> * OutSim2DToSourceVertex=nullptr)
```

[Разбор связанной реализации](symbols-0117.md#sym-116013)

<a id="sym-115874"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 37 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(const FDataflowNode & DataflowNode,const FText & Headline,const FText & Details)
```

[Разбор связанной реализации](symbols-0117.md#sym-116016)

<a id="sym-115875"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::MakeCollectionName

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 47 · prototype

```
bool UE::Chaos::ClothAsset::FClothDataflowTools::MakeCollectionName(FString & InOutString)
```

[Разбор связанной реализации](symbols-0117.md#sym-116017)

Комментарий исходника

```
Turn a string into a valid collection group or attribute name.
The resulting name won't contains spaces and any other special characters as listed in
INVALID_OBJECTNAME_CHARACTERS (currently "',/.:|&!~\n\r\t@#(){}[]=;^%$`).
It will also have all leading underscore removed, as these names are reserved for internal use.
@param InOutString The string to turn into a valid collection name.
@return Whether the InOutString was already a valid collection name.
```

<a id="sym-115876"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::BuildSkeletalMeshModelFromMeshDescription

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 49 · prototype

```
bool UE::Chaos::ClothAsset::FClothDataflowTools::BuildSkeletalMeshModelFromMeshDescription(const FMeshDescription * const InMeshDescription,const FMeshBuildSettings & InBuildSettings,FSkeletalMeshLODModel & SkeletalMeshModel)
```

[Разбор связанной реализации](symbols-0117.md#sym-116019)

<a id="sym-115877"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::GetPropertyOwnerDataflowNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 53 · function

```
T * UE::Chaos::ClothAsset::FClothDataflowTools::GetPropertyOwnerDataflowNode(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 53–56

```
55 Возвращает static_cast<FDataflowNode*>(GetPropertyOwnerDataflowNode(PropertyHandle, T::StaticStruct()))
```

<a id="sym-115878"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::FSimMeshCleanup::FSimMeshCleanup

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 67 · prototype

```
UE_API UE::Chaos::ClothAsset::FClothDataflowTools::FSimMeshCleanup::FSimMeshCleanup(const TArray<FIntVector3> & InTriangleToVertexIndex,const TArray<FVector2f> & InRestPositions2D,const TArray<FVector3f> & InDrapedPositions3D)
```

[Разбор связанной реализации](symbols-0117.md#sym-116021)

<a id="sym-115879"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::FSimMeshCleanup::RemoveDegenerateTriangles

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 72 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothDataflowTools::FSimMeshCleanup::RemoveDegenerateTriangles()
```

[Разбор связанной реализации](symbols-0117.md#sym-116022)

<a id="sym-115880"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::FSimMeshCleanup::RemoveDuplicateTriangles

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 73 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothDataflowTools::FSimMeshCleanup::RemoveDuplicateTriangles()
```

[Разбор связанной реализации](symbols-0117.md#sym-116024)

<a id="sym-115881"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::GetOriginalToNewIndices

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 78 · prototype

```
UE_API TArray<int32> UE::Chaos::ClothAsset::FClothDataflowTools::GetOriginalToNewIndices(const TConstArrayView<T> & NewToOriginals,int32 NumOriginalIndices)
```

[Разбор связанной реализации](symbols-0117.md#sym-116026)

Комментарий исходника

```
Returns the inverse mapping from a reduced set of original indices to the new indices.
```

<a id="sym-115882"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::RemoveDegenerateTriangles

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 81 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothDataflowTools::RemoveDegenerateTriangles(const TArray<FIntVector3> & TriangleToVertexIndex,const TArray<FVector2f> & RestPositions2D,const TArray<FVector3f> & DrapedPositions3D,TArray<FIntVector3> & OutTriangleToVertexIndex,TArray<FVector2f> & OutRestPositions2D,TArray<FVector3f> & OutDrapedPositions3D,TArray<int32> & OutIndices)
```

[Разбор связанной реализации](symbols-0117.md#sym-116029)

<a id="sym-115883"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::RemoveDuplicateTriangles

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 91 · function

```
bool UE::Chaos::ClothAsset::FClothDataflowTools::RemoveDuplicateTriangles(TArray<FIntVector3> & TriangleToVertexIndex)
```

AST · строки 91–97

```
93 Объявляет — FSimMeshCleanup SimMeshCleanup(TriangleToVertexIndex, TArray<FVector2f>(), TArray<FVector3f>());
94 Объявляет — const bool bHasDuplicateTriangles = SimMeshCleanup.RemoveDuplicateTriangles();
95 Записывает в TriangleToVertexIndex значение MoveTemp(SimMeshCleanup.TriangleToVertexIndex)
96 Возвращает bHasDuplicateTriangles
```

<a id="sym-115884"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::RemoveDuplicateStitches

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 99 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothDataflowTools::RemoveDuplicateStitches(TArray<TArray<FIntVector2>> & SeamStitches)
```

[Разбор связанной реализации](symbols-0117.md#sym-116030)

<a id="sym-115885"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::SetGroupResizingData

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 104 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::SetGroupResizingData(const TSharedRef<FManagedArrayCollection> & ClothCollection,const TConstArrayView<FName> & SetNames,const TConstArrayView<int32> & SetTypes)
```

[Разбор связанной реализации](symbols-0117.md#sym-116031)

Комментарий исходника

```
Set Group Resizing data from supplied sets and types.
```

<a id="sym-115886"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::GenerateSimMeshResizingGroupData

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 109 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::GenerateSimMeshResizingGroupData(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FMeshDescription & SourceMesh,TArray<FMeshResizingCustomRegion> & OutResizingGroupData)
```

[Разбор связанной реализации](symbols-0117.md#sym-116032)

Комментарий исходника

```
Generate FMeshResizingCustomRegion data from Sim Mesh Group Resizing data
```

<a id="sym-115887"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::GenerateRenderMeshResizingGroupData

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 114 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::GenerateRenderMeshResizingGroupData(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FMeshDescription & SourceMesh,TArray<FMeshResizingCustomRegion> & OutResizingGroupData)
```

[Разбор связанной реализации](symbols-0117.md#sym-116033)

Комментарий исходника

```
Generate FMeshResizingCustomRegion data from Render Mesh Group Resizing data
```

<a id="sym-115888"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::ApplySimGroupResizing

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 119 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::ApplySimGroupResizing(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,const TArray<FMeshResizingCustomRegion> & ResizingGroupData)
```

[Разбор связанной реализации](symbols-0117.md#sym-116034)

Комментарий исходника

```
Apply Group Resizing to the sim mesh.
```

<a id="sym-115889"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::ApplyRenderGroupResizing

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 124 · prototype

```
void UE::Chaos::ClothAsset::FClothDataflowTools::ApplyRenderGroupResizing(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FMeshDescription & TargetMesh,const FMeshResizingRBFInterpolationData & InterpolationData,const TArray<FMeshResizingCustomRegion> & ResizingGroupData)
```

[Разбор связанной реализации](symbols-0117.md#sym-116035)

Комментарий исходника

```
Apply Group Resizing to the render mesh.
```

<a id="sym-115890"></a>

## UE::Chaos::ClothAsset::FClothDataflowTools::GetPropertyOwnerDataflowNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 128 · prototype

```
FDataflowNode * UE::Chaos::ClothAsset::FClothDataflowTools::GetPropertyOwnerDataflowNode(const TSharedPtr<IPropertyHandle> & PropertyHandle,const UStruct * DataflowNodeStruct)
```

[Разбор связанной реализации](symbols-0117.md#sym-116020)

Комментарий исходника

```
Return the Dataflow node owning by this property.
```

<a id="sym-115891"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ClothDataflowTools.h, строка 132 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogChaosClothAssetDataflowNodes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-115892"></a>

## FChaosClothAssetReferenceBoneSelection::GENERATED_USTRUCT_BODY

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ReferenceBoneNode.h, строка 17 · prototype

```
FChaosClothAssetReferenceBoneSelection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-115893"></a>

## FChaosClothAssetReferenceBoneNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ReferenceBoneNode.h, строка 38 · prototype

```
void FChaosClothAssetReferenceBoneNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0117.md#sym-116237)

<a id="sym-115894"></a>

## FChaosClothAssetReferenceBoneNode::OnCalculateDefaultReferenceBone

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/ReferenceBoneNode.h, строка 39 · prototype

```
void FChaosClothAssetReferenceBoneNode::OnCalculateDefaultReferenceBone(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-0117.md#sym-116238)

<a id="sym-115895"></a>

## UE::Chaos::ClothAsset::FRenderMeshImport::FRenderMeshImport

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/RenderMeshImport.h, строка 50 · prototype

```
UE_API UE::Chaos::ClothAsset::FRenderMeshImport::FRenderMeshImport(const FMeshDescription & InMeshDescription,const FMeshBuildSettings & BuildSettings)
```

[Разбор связанной реализации](symbols-0117.md#sym-116298)

<a id="sym-115896"></a>

## UE::Chaos::ClothAsset::FRenderMeshImport::AddRenderSections

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/RenderMeshImport.h, строка 52 · prototype

```
UE_API void UE::Chaos::ClothAsset::FRenderMeshImport::AddRenderSections(const TSharedRef<FManagedArrayCollection> ClothCollection,const TArray<FStaticMaterial> & Materials,const FName OriginalTrianglesName,const FName OriginalVerticesName)
```

[Разбор связанной реализации](symbols-0117.md#sym-116300)

<a id="sym-115897"></a>

## UE::Chaos::ClothAsset::FRenderMeshImport::AddRenderSections

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/RenderMeshImport.h, строка 58 · prototype

```
UE_API void UE::Chaos::ClothAsset::FRenderMeshImport::AddRenderSections(const TSharedRef<FManagedArrayCollection> ClothCollection,const TArray<FSoftObjectPath> & Materials,const FName OriginalTrianglesName,const FName OriginalVerticesName)
```

[Разбор связанной реализации](symbols-0117.md#sym-116301)

<a id="sym-115898"></a>

## UE::Chaos::ClothAsset::FRenderMeshImport::AddRenderPatternSelectionSets

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Internal/ChaosClothAsset/RenderMeshImport.h, строка 64 · prototype

```
UE_API void UE::Chaos::ClothAsset::FRenderMeshImport::AddRenderPatternSelectionSets(const TSharedRef<FManagedArrayCollection> ClothCollection,const TMap<FName,TSet<int32>> & PatternNamesToIndices,const FName OriginalTrianglesName)
```

[Разбор связанной реализации](symbols-0117.md#sym-116302)

<a id="sym-115899"></a>

## FChaosClothAssetAddStitchNode::FChaosClothAssetAddStitchNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddStitchNode.cpp, строка 16 · function

```
FChaosClothAssetAddStitchNode::FChaosClothAssetAddStitchNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 16–22

```
17 Инициализирует — : FDataflowNode(InParam, InGuid)
19 Вызывает RegisterInputConnection(&Collection)
20 Вызывает RegisterOutputConnection(&Collection, &Collection)
21 Вызывает RegisterInputConnection(&MergeToSingleVertexSelection.StringValue, GET_MEMBER_NAME_CHECKED(FChaosClothAssetConnectableIStringValue, StringValue))
```

<a id="sym-115900"></a>

## FChaosClothAssetAddStitchNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddStitchNode.cpp, строка 24 · function

```
void FChaosClothAssetAddStitchNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 24–100

```
26 Если (Out->IsA<FManagedArrayCollection>(&Collection))
28   Объявляет — using namespace UE::Chaos::ClothAsset;
31   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
32   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
34   Объявляет — FCollectionClothFacade Cloth(ClothCollection);
35   Объявляет — FCollectionClothSelectionConstFacade SelectionFacade(ClothCollection);
36   Объявляет — const FName InSelectionName(*GetValue<FString>(Context, &MergeToSingleVertexSelection.StringValue));
38   Если (Cloth.IsValid() && SelectionFacade.IsValid() && InSelectionName != NAME_None)
40     Объявляет — const TSet<int32>* const SelectionSet = SelectionFacade.FindSelectionSet(InSelectionName);
41     Если (SelectionSet && SelectionSet->Num() > 1)
43       Объявляет — const FName& SelectionGroup = SelectionFacade.GetSelectionGroup(InSelectionName);
44       Объявляет — TArray<FIntVector2> StitchPairs;
45       Если (SelectionGroup == ClothCollectionGroup::SimVertices2D)
47         Вызывает StitchPairs.Reserve(SelectionSet->Num() - 1)
49         Объявляет — int32 PrevIndex = INDEX_NONE;
50         Перебор — for (const int32 Index : *SelectionSet)
52           Если (PrevIndex != INDEX_NONE)
54             Вызывает StitchPairs.Add({ PrevIndex, Index })
56           Записывает в PrevIndex значение Index
59       Иначе
59         Если (SelectionGroup == ClothCollectionGroup::SimVertices3D)
61           Объявляет — TConstArrayView<TArray<int32>> SimVertex2DLookup = Cloth.GetSimVertex2DLookup();
62           Вызывает StitchPairs.Reserve(SelectionSet->Num() - 1)
63           Объявляет — int32 PrevIndex = INDEX_NONE;
64           Перебор — for (const int32 Index : *SelectionSet)
66             Если (SimVertex2DLookup.IsValidIndex(Index) && !SimVertex2DLookup[Index].IsEmpty())
69               Объявляет — const int32 Index2D = SimVertex2DLookup[Index][0];
70               Если (PrevIndex != INDEX_NONE && Index2D != INDEX_NONE)
72                 Вызывает StitchPairs.Add({ PrevIndex, Index2D })
74               Записывает в PrevIndex значение Index2D
78         Иначе
80           Вызывает Context.Warning( FText::Format(LOCTEXT("SelectionTypeNotCorrectDetails", "Selection \"{0}\" does not have its index dependency group set to \"{1}\" or \"{2}\"."), FText::FromName(InSelectionName), FText::FromName(ClothCollectionGroup::SimVertices2D), FText::FromName(ClothCollectionGroup::SimVertices3D)) ,this, Out )
89       Если (!StitchPairs.IsEmpty())
91         Объявляет — FCollectionClothSeamFacade Seam = Cloth.AddGetSeam();
92         Вызывает Seam.Initialize(TConstArrayView<FIntVector2>(StitchPairs))
94         Вызывает FClothGeometryTools::CleanupAndCompactMesh(ClothCollection)
98   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
```

<a id="sym-115901"></a>

## UE::Chaos::ClothAsset::Private::TransferWeightMap

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 20 · function

```
void UE::Chaos::ClothAsset::Private::TransferWeightMap(const TConstArrayView<FVector2f> & InSourcePositions,const TConstArrayView<FIntVector3> & SourceIndices,const TConstArrayView<int32> SourceWeightsLookup,const TConstArrayView<float> & InSourceWeights,const TConstArrayView<FVector2f> & InTargetPositions,const TConstArrayView<FIntVector3> & TargetIndices,const TConstArrayView<int32> TargetWeightsLookup,TArray<float> & OutTargetWeights)
```

AST · строки 20–63

```
30 Объявляет — TArray<FVector3f> SourcePositions;
31 Вызывает SourcePositions.SetNumUninitialized(InSourcePositions.Num())
32 Цикл — for (int32 Index = 0; Index < SourcePositions.Num(); ++Index)
34   Записывает в SourcePositions[Index] значение FVector3f(InSourcePositions[Index], 0.f)
37 Объявляет — TArray<float> SourceWeights;
38 Вызывает SourceWeights.SetNumUninitialized(InSourcePositions.Num())
39 Цикл — for (int32 Index = 0; Index < SourceWeights.Num(); ++Index)
41   Записывает в SourceWeights[Index] значение InSourceWeights[SourceWeightsLookup[Index]]
44 Объявляет — TArray<FVector3f> TargetPositions;
45 Объявляет — TArray<FVector3f> TargetNormals;
46 Вызывает TargetPositions.SetNumUninitialized(InTargetPositions.Num())
47 Вызывает TargetNormals.SetNumUninitialized(InTargetPositions.Num())
48 Цикл — for (int32 Index = 0; Index < TargetPositions.Num(); ++Index)
50   Записывает в TargetPositions[Index] значение FVector3f(InTargetPositions[Index], 0.f)
51   Записывает в TargetNormals[Index] значение FVector3f::ZAxisVector
54 Объявляет — TArray<float> TargetWeights;
55 Вызывает TargetWeights.SetNumUninitialized(TargetPositions.Num())
57 Вызывает FClothGeometryTools::TransferWeightMap(SourcePositions, SourceIndices, SourceWeights, TargetPositions, TargetNormals, TargetIndices, TArrayView<float>(TargetWeights))
59 Цикл — for (int32 Index = 0; Index < TargetWeights.Num(); ++Index)
61   Записывает в OutTargetWeights[TargetWeightsLookup[Index]] значение TargetWeights[Index]
```

<a id="sym-115902"></a>

## UE::Chaos::ClothAsset::Private::SetVertexWeights

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 66 · function

```
void UE::Chaos::ClothAsset::Private::SetVertexWeights(const TConstArrayView<float> InputMap,const TArray<float> & FinalValues,EChaosClothAssetWeightMapOverrideType OverrideType,TArray<float> & SourceVertexWeights)
```

AST с фрагментами · строки 66–99

```
68 Если (InputMap.IsEmpty() || OverrideType == EChaosClothAssetWeightMapOverrideType::ReplaceAll)
71   Записывает в SourceVertexWeights значение FinalValues
72   Завершает вызов без значения
75 Вызывает check(InputMap.Num() == FinalValues.Num())
76 Вызывает SourceVertexWeights.SetNumUninitialized(FinalValues.Num())
77 Цикл — for (int32 Index = 0; Index < FinalValues.Num(); ++Index)
79   Выбор ветви — switch (OverrideType)
81     Ветка EChaosClothAssetWeightMapOverrideType::ReplaceChanged
82       Если (InputMap[Index] == FinalValues[Index])
84         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SourceVertexWeights[Index] = FChaosClothAssetAddWeightMapNode::ReplaceChangedPassthroughValue;
86         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
88       Иначе
90         Записывает в SourceVertexWeights[Index] значение FinalValues[Index]
92       Выходит из ближайшего цикла или switch — break;
93     Ветка EChaosClothAssetWeightMapOverrideType::Add
94       Записывает в SourceVertexWeights[Index] значение FinalValues[Index] - InputMap[Index]
95       Выходит из ближайшего цикла или switch — break;
96     Ветка default
96       Вызывает unimplemented()
```

<a id="sym-115903"></a>

## UE::Chaos::ClothAsset::Private::CalculateFinalVertexWeightValues

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 101 · function

```
void UE::Chaos::ClothAsset::Private::CalculateFinalVertexWeightValues(const TConstArrayView<float> InputMap,TArrayView<float> FinalOutputMap,EChaosClothAssetWeightMapOverrideType OverrideType,const TArray<float> & SourceVertexWeights)
```

AST с фрагментами · строки 101–149

```
103 Объявляет — const int32 EndWeightIndex = FMath::Min(FinalOutputMap.Num(), SourceVertexWeights.Num());
104 Если (InputMap.IsEmpty())
106   Цикл — for (int32 Index = 0; Index < EndWeightIndex; ++Index)
108     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FinalOutputMap[Index] = FMath::Clamp(SourceVertexWeights[Index] == FChaosClothAssetAddWeightMapNode::ReplaceChangedPassthroughValue ? 0.f : SourceVertexWeights[Index], 0.f, 1.f);
111     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
113   Завершает вызов без значения
116 Вызывает check(InputMap.Num() == FinalOutputMap.Num())
117 Цикл — for (int32 Index = 0; Index < EndWeightIndex; ++Index)
119   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if(SourceVertexWeights[Index] == FChaosClothAssetAddWeightMapNode::ReplaceChangedPassthroughValue)
121   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // This value is only set when OverrideType == ReplaceChanged, but it's possible the override type changed. FinalOutputMap[Index] = FMath::Clamp(InputMap[Index], 0.f, 1.f)
126 Фрагмент с неоднозначным синтаксисом — else { switch (OverrideType) {
130 Ветка EChaosClothAssetWeightMapOverrideType::ReplaceAll
131 Ветка EChaosClothAssetWeightMapOverrideType::ReplaceChanged
132   Записывает в FinalOutputMap[Index] значение FMath::Clamp(SourceVertexWeights[Index], 0.f, 1.f)
133   Выходит из ближайшего цикла или switch — break;
134 Ветка EChaosClothAssetWeightMapOverrideType::Add
135   Записывает в FinalOutputMap[Index] значение FMath::Clamp(InputMap[Index] + SourceVertexWeights[Index], 0.f, 1.f)
136   Выходит из ближайшего цикла или switch — break;
137 Ветка default
137   Вызывает unimplemented()
```

<a id="sym-115904"></a>

## FChaosClothAssetAddWeightMapNode::FChaosClothAssetAddWeightMapNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 152 · function

```
FChaosClothAssetAddWeightMapNode::FChaosClothAssetAddWeightMapNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 152–164

```
153 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
155 Вызывает RegisterInputConnection(&Collection)
156 Вызывает RegisterInputConnection(&InputName.StringValue, GET_MEMBER_NAME_CHECKED(FChaosClothAssetConnectableIStringValue, StringValue)) .SetCanHidePin(true) .SetPinIsHidden(true)
159 Вызывает RegisterInputConnection(&TransferCollection) .SetCanHidePin(true) .SetPinIsHidden(true)
162 Вызывает RegisterOutputConnection(&Collection, &Collection)
163 Вызывает RegisterOutputConnection(&Name)
```

<a id="sym-115905"></a>

## FChaosClothAssetAddWeightMapNode::SetAssetValue

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 166 · function

```
void FChaosClothAssetAddWeightMapNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 166–244

```
168 Объявляет — using namespace UE::Chaos::ClothAsset;
170 Если (UChaosClothAsset* const ClothAsset = Cast<UChaosClothAsset>(Asset.Get()))
172   Если (UDataflow* const DataflowAsset = ClothAsset->GetDataflow())
174     Объявляет — const TSharedPtr<UE::Dataflow::FGraph, ESPMode::ThreadSafe> Dataflow = DataflowAsset->GetDataflow();
175     Если (const TSharedPtr<FDataflowNode> BaseNode = Dataflow->FindBaseNode(this->GetGuid()))
177       Объявляет — FChaosClothAssetAddWeightMapNode* const MutableThis = static_cast<FChaosClothAssetAddWeightMapNode*>(BaseNode.Get());
178       Вызывает check(MutableThis == this)
181       Вызывает FWeightMapTools::MakeWeightMapName(MutableThis->Name)
184       Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
185       Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
186       Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
187       Если (ClothFacade.IsValid())
189         Объявляет — FManagedArrayCollection InTransferCollection = GetValue<FManagedArrayCollection>(Context, &TransferCollection);
190         Объявляет — const TSharedRef<const FManagedArrayCollection> TransferClothCollection = MakeShared<const FManagedArrayCollection>(MoveTemp(InTransferCollection));
191         Объявляет — FCollectionClothConstFacade TransferClothFacade(TransferClothCollection);
193         Объявляет — const FName InInputName = GetInputName(Context);
194         Объявляет — const uint32 NameTypeHash = HashCombineFast(GetTypeHash(InInputName), (uint32)TransferType);
195         Объявляет — const uint32 InTransferCollectionHash = (TransferClothFacade.HasValidSimulationData() && InInputName != NAME_None) ? HashCombineFast(TransferClothFacade.CalculateWeightMapTypeHash(), NameTypeHash) : 0;
198         Если (TransferCollectionHash != InTransferCollectionHash)
200           Записывает в MutableThis->TransferCollectionHash значение InTransferCollectionHash
202           Если (TransferCollectionHash)
204             Если (TransferClothFacade.HasWeightMap(InInputName))
207               Объявляет — TArray<float> RemappedWeights;
208               Вызывает RemappedWeights.SetNumZeroed(ClothFacade.GetNumSimVertices3D())
210               Выбор ветви — switch (TransferType)
212                 Ветка EChaosClothAssetWeightMapTransferType::Use2DSimMesh
213                   Вызывает Private::TransferWeightMap( TransferClothFacade.GetSimPosition2D(), TransferClothFacade.GetSimIndices2D(), TransferClothFacade.GetSimVertex3DLookup(), TransferClothFacade.GetWeightMap(InInputName), ClothFacade.GetSimPosition2D(), ClothFacade.GetSimIndices2D(), ClothFacade.GetSimVertex3DLookup(), RemappedWeights)
222                   Выходит из ближайшего цикла или switch — break;
223                 Ветка EChaosClothAssetWeightMapTransferType::Use3DSimMesh
224                   Вызывает FClothGeometryTools::TransferWeightMap( TransferClothFacade.GetSimPosition3D(), TransferClothFacade.GetSimIndices3D(), TransferClothFacade.GetWeightMap(InInputName), ClothFacade.GetSimPosition3D(), ClothFacade.GetSimNormal(), ClothFacade.GetSimIndices3D(), TArrayView<float>(RemappedWeights))
232                   Выходит из ближайшего цикла или switch — break;
233                 Ветка default
233                   Вызывает unimplemented()
236               Вызывает MutableThis->SetVertexWeights(ClothFacade.GetWeightMap(InInputName), RemappedWeights)
```

<a id="sym-115906"></a>

## FChaosClothAssetAddWeightMapNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 246 · function

```
void FChaosClothAssetAddWeightMapNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 246–334

```
248 Объявляет — using namespace UE::Chaos::ClothAsset;
250 Объявляет — auto CheckSourceVertexWeights = [this, &Context, Out](TArrayView<float>& ClothWeights, const TArray<float>& SourceVertexWeights, bool bIsSim) { if (SourceVertexWeights.Num() > 0 && SourceVertexWeights.Num() != ClothWeights.Num()) { Context.Warning( FText::Format(LOCTEXT("VertexCountMismatchDetails", "{0} vertex weights in the node: {1}\n{0} vertices in the cloth: {2}"), bIsSim ? FText::FromString("Sim") : FText::FromString("Render"), SourceVertexWeights.Num(), ClothWeights.Num()) , this, Out ); } };
264 Если (Out->IsA<FManagedArrayCollection>(&Collection))
267   Объявляет — const FName InInputName = GetInputName(Context);
270   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
271   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
272   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
273   Если (ClothFacade.IsValid())
275     Объявляет — const FName InName(Name.IsEmpty() ? InInputName : FName(Name));
279     Если (MeshTarget == EChaosClothAssetWeightMapMeshType::Simulation || MeshTarget == EChaosClothAssetWeightMapMeshType::Both)
281       Вызывает ClothFacade.AddWeightMap(InName)
282       Объявляет — TArrayView<float> ClothSimWeights = ClothFacade.GetWeightMap(InName);
284       Если (ClothSimWeights.Num() != ClothFacade.GetNumSimVertices3D())
286         Вызывает check(ClothSimWeights.Num() == 0)
287         Вызывает Context.Warning( FText::Format(LOCTEXT("InvalidSimWeightMapNameDetails", "Could not create a sim weight map with name \"{0}\" (reserved name? wrong type?)."), FText::FromName(InName)) , this, Out )
293       Иначе
295         Объявляет — constexpr bool bIsSim = true;
296         Вызывает CheckSourceVertexWeights(ClothSimWeights, GetVertexWeights(), bIsSim)
297         Вызывает CalculateFinalVertexWeightValues(ClothFacade.GetWeightMap(InInputName), ClothSimWeights)
303     Если (MeshTarget == EChaosClothAssetWeightMapMeshType::Render || MeshTarget == EChaosClothAssetWeightMapMeshType::Both)
305       Вызывает ClothFacade.AddUserDefinedAttribute<float>(InName, ClothCollectionGroup::RenderVertices)
306       Объявляет — TArrayView<float> ClothRenderWeights = ClothFacade.GetUserDefinedAttribute<float>(InName, ClothCollectionGroup::RenderVertices);
308       Если (ClothRenderWeights.Num() != ClothFacade.GetNumRenderVertices())
310         Вызывает check(ClothRenderWeights.Num() == 0)
311         Вызывает Context.Warning( FText::Format(LOCTEXT("InvalidRenderWeightMapNameDetails", "Could not create a render weight map with name \"{0}\" (reserved name? wrong type?)."), FText::FromName(InName)) ,this, Out )
317       Иначе
319         Объявляет — constexpr bool bIsSim = false;
320         Вызывает CheckSourceVertexWeights(ClothRenderWeights, GetRenderVertexWeights(), bIsSim)
321         Вызывает CalculateFinalRenderVertexWeightValues(ClothFacade.GetUserDefinedAttribute<float>(InInputName, ClothCollectionGroup::RenderVertices), ClothRenderWeights)
326   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
328 Иначе
328   Если (Out->IsA<FString>(&Name))
330     Объявляет — FString InputNameString = GetValue<FString>(Context, &InputName.StringValue);
331     Вызывает UE::Chaos::ClothAsset::FWeightMapTools::MakeWeightMapName(InputNameString)
332     Вызывает SetValue(Context, Name.IsEmpty() ? InputNameString : Name, &Name)
```

<a id="sym-115907"></a>

## FChaosClothAssetAddWeightMapNode::Evaluate::__anon450771810102

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 251 · function

```
FChaosClothAssetAddWeightMapNode::Evaluate::__anon450771810102(TArrayView<float>& ClothWeights, const TArray<float>& SourceVertexWeights, bool bIsSim)
```

Лямбда AST · строки 251–262

```
250 Захват лямбды — [this, &Context, Out]
252 Если (SourceVertexWeights.Num() > 0 && SourceVertexWeights.Num() != ClothWeights.Num())
254   Вызывает Context.Warning( FText::Format(LOCTEXT("VertexCountMismatchDetails", "{0} vertex weights in the node: {1}\n{0} vertices in the cloth: {2}"), bIsSim ? FText::FromString("Sim") : FText::FromString("Render"), SourceVertexWeights.Num(), ClothWeights.Num()) , this, Out )
```

<a id="sym-115908"></a>

## FChaosClothAssetAddWeightMapNode::GetInputName

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 336 · function

```
FName FChaosClothAssetAddWeightMapNode::GetInputName(UE::Dataflow::FContext & Context) const
```

AST · строки 336–342

```
338 Объявляет — FString InputNameString = GetValue<FString>(Context, &InputName.StringValue);
339 Вызывает UE::Chaos::ClothAsset::FWeightMapTools::MakeWeightMapName(InputNameString)
340 Объявляет — const FName InInputName(*InputNameString);
341 Возвращает InInputName != NAME_None ? InInputName : FName(Name)
```

<a id="sym-115909"></a>

## FChaosClothAssetAddWeightMapNode::SetVertexWeights

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 344 · function

```
void FChaosClothAssetAddWeightMapNode::SetVertexWeights(const TConstArrayView<float> InputMap,const TArray<float> & FinalValues)
```

AST · строки 344–347

```
346 Вызывает UE::Chaos::ClothAsset::Private::SetVertexWeights(InputMap, FinalValues, MapOverrideType, GetVertexWeights())
```

<a id="sym-115910"></a>

## FChaosClothAssetAddWeightMapNode::SetRenderVertexWeights

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 349 · function

```
void FChaosClothAssetAddWeightMapNode::SetRenderVertexWeights(const TConstArrayView<float> InputMap,const TArray<float> & FinalValues)
```

AST · строки 349–352

```
351 Вызывает UE::Chaos::ClothAsset::Private::SetVertexWeights(InputMap, FinalValues, MapOverrideType, GetRenderVertexWeights())
```

<a id="sym-115911"></a>

## FChaosClothAssetAddWeightMapNode::CalculateFinalVertexWeightValues

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 354 · function

```
void FChaosClothAssetAddWeightMapNode::CalculateFinalVertexWeightValues(const TConstArrayView<float> InputMap,TArrayView<float> FinalOutputMap) const
```

AST · строки 354–357

```
356 Вызывает UE::Chaos::ClothAsset::Private::CalculateFinalVertexWeightValues(InputMap, FinalOutputMap, MapOverrideType, GetVertexWeights())
```

<a id="sym-115912"></a>

## FChaosClothAssetAddWeightMapNode::CalculateFinalRenderVertexWeightValues

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 359 · function

```
void FChaosClothAssetAddWeightMapNode::CalculateFinalRenderVertexWeightValues(const TConstArrayView<float> InputMap,TArrayView<float> FinalOutputMap) const
```

AST · строки 359–362

```
361 Вызывает UE::Chaos::ClothAsset::Private::CalculateFinalVertexWeightValues(InputMap, FinalOutputMap, MapOverrideType, GetRenderVertexWeights())
```

<a id="sym-115913"></a>

## FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::FWeightMapNodeChange

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 372 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::FWeightMapNodeChange(const FChaosClothAssetAddWeightMapNode & Node)
```

AST · строки 372–379

```
372 Инициализирует — : PRAGMA_ENABLE_DEPRECATION_WARNINGS NodeGuid(Node.GetGuid()), SavedWeights(Node.GetVertexWeights()), SavedRenderWeights(Node.GetRenderVertexWeights()), SavedMapOverrideType(Node.MapOverrideType), SavedWeightMapName(Node.Name)
379 Пустое тело функции.
```

<a id="sym-115914"></a>

## FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::ToString

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 393 · function

```
FString FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::ToString() const
```

Возвращает результат TEXT с аргументами "ChaosClothAssetAddWeightMapNodeChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает TEXT("ChaosClothAssetAddWeightMapNodeChange")
```

<a id="sym-115915"></a>

## FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::Apply

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 398 · function

```
void FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::Apply(UObject * Object)
```

Передаёт управление SwapApplyRevert с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает SwapApplyRevert(Object)
```

<a id="sym-115916"></a>

## FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::Revert

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 403 · function

```
void FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::Revert(UObject * Object)
```

Передаёт управление SwapApplyRevert с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает SwapApplyRevert(Object)
```

<a id="sym-115917"></a>

## FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::SwapApplyRevert

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 408 · function

```
void FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange::SwapApplyRevert(UObject * Object)
```

AST с фрагментами · строки 408–427

```
410 Если (UDataflow* const Dataflow = Cast<UDataflow>(Object))
412   Если (const TSharedPtr<FDataflowNode> BaseNode = Dataflow->GetDataflow()->FindBaseNode(NodeGuid))
414     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-115918"></a>

## FChaosClothAssetAddWeightMapNode::MakeWeightMapNodeChange

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AddWeightMapNode.cpp, строка 431 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FToolCommandChange> FChaosClothAssetAddWeightMapNode::MakeWeightMapNodeChange(const FChaosClothAssetAddWeightMapNode & Node)
```

AST · строки 431–434

```
433 Возвращает MakeUnique<FChaosClothAssetAddWeightMapNode::FWeightMapNodeChange>(Node)
```

<a id="sym-115919"></a>

## FChaosClothAssetApplyProxyDeformerNode::FChaosClothAssetApplyProxyDeformerNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ApplyProxyDeformerNode.cpp, строка 11 · function

```
FChaosClothAssetApplyProxyDeformerNode::FChaosClothAssetApplyProxyDeformerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–16

```
12 Инициализирует — : FDataflowNode(InParam, InGuid)
14 Вызывает RegisterInputConnection(&Collection)
15 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-115920"></a>

## FChaosClothAssetApplyProxyDeformerNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ApplyProxyDeformerNode.cpp, строка 18 · function

```
void FChaosClothAssetApplyProxyDeformerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 18–31

```
20 Если (Out->IsA<FManagedArrayCollection>(&Collection))
22   Объявляет — using namespace UE::Chaos::ClothAsset;
24   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
25   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
27   Вызывает FClothGeometryTools::ApplyProxyDeformer(ClothCollection, bIgnoreSkinningBlendWeights)
29   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
```

<a id="sym-115921"></a>

## FChaosClothAssetApplyResizingNode::FChaosClothAssetApplyResizingNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ApplyResizingNode.cpp, строка 15 · function

```
FChaosClothAssetApplyResizingNode::FChaosClothAssetApplyResizingNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 15–37

```
16 Инициализирует — : FChaosClothAssetSimulationBaseConfigNode(InParam, InGuid)
18 Вызывает RegisterInputConnection(&Collection)
19 Вызывает RegisterOutputConnection(&Collection, &Collection)
20 Вызывает RegisterInputConnection(&TargetSkeletalMesh)
21 Вызывает RegisterInputConnection(&InterpolationData)
22 Вызывает RegisterInputConnection(&SkeletalMeshLODIndex) .SetCanHidePin(true) .SetPinIsHidden(true)
25 Вызывает RegisterInputConnection(&bForceApplyToRenderMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
28 Вызывает RegisterInputConnection(&SourceSkeletalMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
31 Вызывает RegisterInputConnection(&bSkipCustomRegionResizing) .SetCanHidePin(true) .SetPinIsHidden(true)
34 Вызывает RegisterInputConnection(&bSavePreResizedSimPosition3D) .SetCanHidePin(true) .SetPinIsHidden(true)
```

<a id="sym-115922"></a>

## FChaosClothAssetApplyResizingNode::EvaluateClothCollection

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ApplyResizingNode.cpp, строка 39 · function

```
void FChaosClothAssetApplyResizingNode::EvaluateClothCollection(UE::Dataflow::FContext & Context,const TSharedRef<FManagedArrayCollection> & ClothCollection) const
```

AST · строки 39–119

```
41 Объявляет — using namespace UE::Chaos::ClothAsset;
42 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
43 Если (ClothFacade.IsValid())
45   Если (TObjectPtr<const USkeletalMesh> InTargetSKM = GetValue(Context, &TargetSkeletalMesh))
47     Объявляет — const int32 InLODIndex = GetValue(Context, &SkeletalMeshLODIndex);
48     Если (InTargetSKM->IsValidLODIndex(InLODIndex) && InTargetSKM->HasMeshDescription(InLODIndex))
50       Если (const FMeshDescription* const TargetMeshDescription = InTargetSKM->GetMeshDescription(InLODIndex))
52         Объявляет — const FMeshResizingRBFInterpolationData& InInterpolationData = GetValue(Context, &InterpolationData);
53         Если (InInterpolationData.SampleIndices.Num())
55           Если (!GetValue(Context, &bForceApplyToRenderMesh) && ClothFacade.HasValidSimulationData())
57             Если (bSavePreResizedSimPosition3D)
59               Если (!ClothFacade.IsValid(EClothCollectionExtendedSchemas::Resizing))
61                 Вызывает ClothFacade.DefineSchema(EClothCollectionExtendedSchemas::Resizing)
63               Объявляет — TArrayView<FVector3f> PreResizedView = ClothFacade.GetPreResizedSimPosition3D();
64               Объявляет — const TConstArrayView<FVector3f> SimPosView = ClothFacade.GetSimPosition3D();
66               Если (ensure(PreResizedView.Num() == SimPosView.Num()))
68                 Цикл — for (int32 i = 0; i < SimPosView.Num(); ++i)
70                   Записывает в PreResizedView[i] значение SimPosView[i]
74             Объявляет — TArray<FMeshResizingCustomRegion> ResizingGroupData;
75             Если (!GetValue(Context, &bSkipCustomRegionResizing))
77               Если (TObjectPtr<const USkeletalMesh> InSourceSKM = GetValue(Context, &SourceSkeletalMesh))
79                 Если (const FMeshDescription* const SourceMeshDescription = InTargetSKM->GetMeshDescription(InLODIndex))
81                   Вызывает FClothDataflowTools::GenerateSimMeshResizingGroupData(ClothCollection, *SourceMeshDescription, ResizingGroupData)
86             Вызывает UE::MeshResizing::FRBFInterpolation::DeformPoints(*TargetMeshDescription, InInterpolationData, ClothFacade.GetSimPosition3D(), ClothFacade.GetSimNormal())
88             Если (!ResizingGroupData.IsEmpty())
90               Вызывает FClothDataflowTools::ApplySimGroupResizing(ClothCollection, *TargetMeshDescription, InInterpolationData, ResizingGroupData)
93           Иначе
93             Если (ClothFacade.HasValidRenderData())
95               Объявляет — TArray<FMeshResizingCustomRegion> ResizingGroupData;
96               Если (!GetValue(Context, &bSkipCustomRegionResizing))
98                 Если (TObjectPtr<const USkeletalMesh> InSourceSKM = GetValue(Context, &SourceSkeletalMesh))
100                   Если (const FMeshDescription* const SourceMeshDescription = InTargetSKM->GetMeshDescription(InLODIndex))
102                     Вызывает FClothDataflowTools::GenerateRenderMeshResizingGroupData(ClothCollection, *SourceMeshDescription, ResizingGroupData)
107               Вызывает UE::MeshResizing::FRBFInterpolation::DeformPoints(*TargetMeshDescription, InInterpolationData, ClothFacade.GetRenderPosition(), ClothFacade.GetRenderNormal(), ClothFacade.GetRenderTangentU(), ClothFacade.GetRenderTangentV())
109               Если (!ResizingGroupData.IsEmpty())
111                 Вызывает FClothDataflowTools::ApplyRenderGroupResizing(ClothCollection, *TargetMeshDescription, InInterpolationData, ResizingGroupData)
```

<a id="sym-115923"></a>

## FChaosClothAssetApplyResizingNode::AddProperties

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ApplyResizingNode.cpp, строка 121 · function

```
void FChaosClothAssetApplyResizingNode::AddProperties(FPropertyHelper & PropertyHelper) const
```

Передаёт управление PropertyHelper.SetPropertyBool с аргументами this, &bSavePreResizedSimPosition3D. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает PropertyHelper.SetPropertyBool(this, &bSavePreResizedSimPosition3D)
```

<a id="sym-115924"></a>

## FChaosClothAssetAttributeNode_v2::FChaosClothAssetAttributeNode_v2

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AttributeNode.cpp, строка 14 · function

```
FChaosClothAssetAttributeNode_v2::FChaosClothAssetAttributeNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 14–21

```
15 Инициализирует — : FDataflowNode(InParam, InGuid)
17 Вызывает RegisterInputConnection(&Collection)
18 Вызывает RegisterInputConnection(&Name.StringValue, GET_MEMBER_NAME_CHECKED(FChaosClothAssetConnectableIOStringValue, StringValue))
19 Вызывает RegisterOutputConnection(&Collection, &Collection)
20 Вызывает RegisterOutputConnection(&Name.StringValue, &Name.StringValue, GET_MEMBER_NAME_CHECKED(FChaosClothAssetConnectableIOStringValue, StringValue))
```

<a id="sym-115925"></a>

## FChaosClothAssetAttributeNode_v2::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AttributeNode.cpp, строка 23 · function

```
void FChaosClothAssetAttributeNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 23–91

```
25 Если (Out->IsA<FManagedArrayCollection>(&Collection))
27   Объявляет — using namespace UE::Chaos::ClothAsset;
30   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
31   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
33   Объявляет — FCollectionClothFacade Cloth(ClothCollection);
34   Объявляет — const FName GroupName = *Group.Name;
36   Объявляет — const FString& InName = GetValue(Context, &Name.StringValue);
38   Если (Cloth.IsValid() && !InName.IsEmpty())
40     Если (ClothCollection->HasGroup(GroupName))
42       Выбор ветви — switch (Type)
44         Ветка EChaosClothAssetNodeAttributeType::Integer
45           Вызывает Cloth.AddUserDefinedAttribute<int32>(*InName, GroupName)
47           Объявляет — TArrayView<int32> Values = Cloth.GetUserDefinedAttribute<int32>(*InName, GroupName);
48           Перебор — for (int32& Value : Values)
50             Записывает в Value значение IntValue
53           Выходит из ближайшего цикла или switch — break;
54         Ветка EChaosClothAssetNodeAttributeType::Float
55           Вызывает Cloth.AddUserDefinedAttribute<float>(*InName, GroupName)
57           Объявляет — TArrayView<float> Values = Cloth.GetUserDefinedAttribute<float>(*InName, GroupName);
58           Перебор — for (float& Value : Values)
60             Записывает в Value значение FloatValue
63           Выходит из ближайшего цикла или switch — break;
64         Ветка EChaosClothAssetNodeAttributeType::Vector
65           Вызывает Cloth.AddUserDefinedAttribute<FVector3f>(*InName, GroupName)
67           Объявляет — TArrayView<FVector3f> Values = Cloth.GetUserDefinedAttribute<FVector3f>(*InName, GroupName);
68           Перебор — for (FVector3f& Value : Values)
70             Записывает в Value значение VectorValue
73           Выходит из ближайшего цикла или switch — break;
76     Иначе
76       Если (!GroupName.IsNone())
78         Вызывает Context.Warning( FText::Format(LOCTEXT("CreateAttributeDetail", "No group \"{0}\" currently exists on the input collection"), FText::FromName(GroupName)) , this, Out )
84   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
86 Иначе
86   Если (Out->IsA<FString>(&Name.StringValue))
88     Объявляет — const FString& InName = GetValue(Context, &Name.StringValue);
89     Вызывает SetValue(Context, InName, &Name.StringValue)
```

<a id="sym-115926"></a>

## FChaosClothAssetAttributeNode::FChaosClothAssetAttributeNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AttributeNode.cpp, строка 93 · function

```
FChaosClothAssetAttributeNode::FChaosClothAssetAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 93–99

```
94 Инициализирует — : FDataflowNode(InParam, InGuid)
96 Вызывает RegisterInputConnection(&Collection)
97 Вызывает RegisterOutputConnection(&Collection, &Collection)
98 Вызывает RegisterOutputConnection(&Name)
```

<a id="sym-115927"></a>

## FChaosClothAssetAttributeNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/AttributeNode.cpp, строка 101 · function

```
void FChaosClothAssetAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 101–166

```
103 Если (Out->IsA<FManagedArrayCollection>(&Collection))
105   Объявляет — using namespace UE::Chaos::ClothAsset;
108   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
109   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
111   Объявляет — FCollectionClothFacade Cloth(ClothCollection);
112   Объявляет — const FName GroupName = *Group.Name;
114   Если (Cloth.IsValid() && !Name.IsEmpty())
116     Если (ClothCollection->HasGroup(GroupName))
118       Выбор ветви — switch (Type)
120         Ветка EChaosClothAssetNodeAttributeType::Integer
121           Вызывает Cloth.AddUserDefinedAttribute<int32>(*Name, GroupName)
123           Объявляет — TArrayView<int32> Values = Cloth.GetUserDefinedAttribute<int32>(*Name, GroupName);
124           Перебор — for (int32& Value : Values)
126             Записывает в Value значение IntValue
129           Выходит из ближайшего цикла или switch — break;
130         Ветка EChaosClothAssetNodeAttributeType::Float
131           Вызывает Cloth.AddUserDefinedAttribute<float>(*Name, GroupName)
133           Объявляет — TArrayView<float> Values = Cloth.GetUserDefinedAttribute<float>(*Name, GroupName);
134           Перебор — for (float& Value : Values)
136             Записывает в Value значение FloatValue
139           Выходит из ближайшего цикла или switch — break;
140         Ветка EChaosClothAssetNodeAttributeType::Vector
141           Вызывает Cloth.AddUserDefinedAttribute<FVector3f>(*Name, GroupName)
143           Объявляет — TArrayView<FVector3f> Values = Cloth.GetUserDefinedAttribute<FVector3f>(*Name, GroupName);
144           Перебор — for (FVector3f& Value : Values)
146             Записывает в Value значение VectorValue
149           Выходит из ближайшего цикла или switch — break;
152     Иначе
152       Если (!GroupName.IsNone())
154         Вызывает Context.Warning( FText::Format(LOCTEXT("CreateAttributeDetail", "No group \"{0}\" currently exists on the input collection"), FText::FromName(GroupName)) , this, Out )
160   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
162 Иначе
162   Если (Out->IsA<FString>(&Name))
164     Вызывает SetValue(Context, Name, &Name)
```

<a id="sym-115928"></a>

## FChaosClothAssetBindToRootBoneNode::FChaosClothAssetBindToRootBoneNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BindToRootBoneNode.cpp, строка 12 · function

```
FChaosClothAssetBindToRootBoneNode::FChaosClothAssetBindToRootBoneNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 12–17

```
13 Инициализирует — : FDataflowNode(InParam, InGuid)
15 Вызывает RegisterInputConnection(&Collection)
16 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-115929"></a>

## FChaosClothAssetBindToRootBoneNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BindToRootBoneNode.cpp, строка 19 · function

```
void FChaosClothAssetBindToRootBoneNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 19–36

```
21 Если (Out->IsA<FManagedArrayCollection>(&Collection))
23   Объявляет — using namespace UE::Chaos::ClothAsset;
26   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
27   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
29   Если (FCollectionClothFacade(ClothCollection).IsValid())
31     Вызывает FClothGeometryTools::BindMeshToRootBone(ClothCollection, bBindSimMesh, bBindRenderMesh)
34   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
```

<a id="sym-115930"></a>

## UE::Chaos::ClothAsset::Private::BlendValues

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BlendVerticesNode.cpp, строка 15 · function

```
void UE::Chaos::ClothAsset::Private::BlendValues(float BlendingWeight,const TArrayView<T> & Values,const TConstArrayView<T> & BlendingValues)
```

AST · строки 15–23

```
17 Объявляет — const int32 NumValues = FMath::Min(Values.Num(), BlendingValues.Num());
18 Объявляет — const float OneMinusScalar = 1.f - BlendingWeight;
19 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
21   Записывает в Values[Index] значение OneMinusScalar * Values[Index] + BlendingWeight * BlendingValues[Index]
```

<a id="sym-115931"></a>

## UE::Chaos::ClothAsset::Private::BlendNormalizedValues

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BlendVerticesNode.cpp, строка 26 · function

```
void UE::Chaos::ClothAsset::Private::BlendNormalizedValues(float BlendingWeight,const TArrayView<T> & Values,const TConstArrayView<T> & BlendingValues)
```

AST · строки 26–34

```
28 Объявляет — const int32 NumValues = FMath::Min(Values.Num(), BlendingValues.Num());
29 Объявляет — const float OneMinusScalar = 1.f - BlendingWeight;
30 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
32   Записывает в Values[Index] значение (OneMinusScalar * Values[Index] + BlendingWeight * BlendingValues[Index]).GetSafeNormal()
```

<a id="sym-115932"></a>

## UE::Chaos::ClothAsset::Private::BlendUVSets

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BlendVerticesNode.cpp, строка 36 · function

```
void UE::Chaos::ClothAsset::Private::BlendUVSets(float BlendingWeight,const TArrayView<TArray<FVector2f>> & Values,const TConstArrayView<TArray<FVector2f>> & BlendingValues)
```

AST · строки 36–43

```
38 Объявляет — const int32 NumValues = FMath::Min(Values.Num(), BlendingValues.Num());
39 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
41   Вызывает BlendValues(BlendingWeight, TArrayView<FVector2f>(Values[Index]), TConstArrayView<FVector2f>(BlendingValues[Index]))
```

<a id="sym-115933"></a>

## FChaosClothAssetBlendVerticesNode::FChaosClothAssetBlendVerticesNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BlendVerticesNode.cpp, строка 46 · function

```
FChaosClothAssetBlendVerticesNode::FChaosClothAssetBlendVerticesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 46–52

```
47 Инициализирует — : FDataflowNode(InParam, InGuid)
49 Вызывает RegisterInputConnection(&Collection)
50 Вызывает RegisterInputConnection(&BlendCollection)
51 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-115934"></a>

## FChaosClothAssetBlendVerticesNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BlendVerticesNode.cpp, строка 54 · function

```
void FChaosClothAssetBlendVerticesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 54–206

```
56 Если (Out->IsA<FManagedArrayCollection>(&Collection))
58   Объявляет — using namespace UE::Chaos::ClothAsset;
60   Если (BlendingWeight == 0.f)
62     Вызывает SafeForwardInput(Context, &Collection, &Collection)
63     Завершает вызов без значения
67   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
68   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
70   Объявляет — FManagedArrayCollection InBlendCollection = GetValue<FManagedArrayCollection>(Context, &BlendCollection);
71   Объявляет — const TSharedRef<const FManagedArrayCollection> BlendClothCollection = MakeShared<const FManagedArrayCollection>(MoveTemp(InBlendCollection));
74   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
75   Объявляет — const FCollectionClothConstFacade BlendClothFacade(BlendClothCollection);
77   Объявляет — auto LogVertexCountMismatch = [this, &Context, Out](const FText& VertexType, int32 CollectionCount, int32 BlendCollectionCount) { Context.Warning( FText::Format(LOCTEXT("VertexCountMismatchDetails", "{0} Vertex count mismatch {1} != {2}. Set 'Require Same Vertex Counts' to false to disable this check."), VertexType, CollectionCount, BlendCollectionCount) , this, Out ); };
86   Если (ClothFacade.IsValid())
88     Если (BlendClothFacade.IsValid())
90       Если (bBlendSimMesh)
92         Если (bBlend2DSimPositions)
94           Объявляет — const int32 NumSimVertices2D = ClothFacade.GetNumSimVertices2D();
95           Объявляет — const int32 NumBlendSimVertices2D = BlendClothFacade.GetNumSimVertices2D();
96           Если (!bRequireSameVertexCounts || NumSimVertices2D == NumBlendSimVertices2D)
98             Объявляет — TArrayView<FVector2f> SimPosition2D = ClothFacade.GetSimPosition2D();
99             Объявляет — TConstArrayView<FVector2f> BlendSimPosition2D = BlendClothFacade.GetSimPosition2D();
100             Вызывает ensure(SimPosition2D.Num() == NumSimVertices2D)
101             Вызывает ensure(BlendSimPosition2D.Num() == NumBlendSimVertices2D)
102             Вызывает Private::BlendValues(BlendingWeight, SimPosition2D, BlendSimPosition2D)
104           Иначе
106             Вызывает LogVertexCountMismatch(FText::FromString(TEXT("Sim Vertices 2D")), NumSimVertices2D, NumBlendSimVertices2D)
110         Если (bBlend3DSimPositions || bBlendSimNormals)
112           Объявляет — const int32 NumSimVertices3D = ClothFacade.GetNumSimVertices3D();
113           Объявляет — const int32 NumBlendSimVertices3D = BlendClothFacade.GetNumSimVertices3D();
114           Если (!bRequireSameVertexCounts || NumSimVertices3D == NumBlendSimVertices3D)
116             Если (bBlend3DSimPositions)
118               Объявляет — TArrayView<FVector3f> SimPosition3D = ClothFacade.GetSimPosition3D();
119               Объявляет — TConstArrayView<FVector3f> BlendSimPosition3D = BlendClothFacade.GetSimPosition3D();
120               Вызывает ensure(SimPosition3D.Num() == NumSimVertices3D)
121               Вызывает ensure(BlendSimPosition3D.Num() == NumBlendSimVertices3D)
122               Вызывает Private::BlendValues(BlendingWeight, SimPosition3D, BlendSimPosition3D)
124             Если (bBlendSimNormals)
126               Объявляет — TArrayView<FVector3f> SimNormal = ClothFacade.GetSimNormal();
127               Объявляет — TConstArrayView<FVector3f> BlendSimNormal = BlendClothFacade.GetSimNormal();
128               Вызывает ensure(SimNormal.Num() == NumSimVertices3D)
129               Вызывает ensure(BlendSimNormal.Num() == NumBlendSimVertices3D)
130               Вызывает Private::BlendNormalizedValues(BlendingWeight, SimNormal, BlendSimNormal)
133           Иначе
135             Вызывает LogVertexCountMismatch(FText::FromString(TEXT("Sim Vertices 3D")), NumSimVertices3D, NumBlendSimVertices3D)
140       Если (bBlendRenderMesh)
142         Объявляет — const int32 NumRenderVertices = ClothFacade.GetNumRenderVertices();
143         Объявляет — const int32 NumBlendRenderVertices = BlendClothFacade.GetNumRenderVertices();
144         Если (!bRequireSameVertexCounts || NumRenderVertices == NumBlendRenderVertices)
146           Если (bBlendRenderPositions)
148             Объявляет — TArrayView<FVector3f> RenderPosition = ClothFacade.GetRenderPosition();
149             Объявляет — TConstArrayView<FVector3f> BlendRenderPosition = BlendClothFacade.GetRenderPosition();
150             Вызывает ensure(RenderPosition.Num() == NumRenderVertices)
151             Вызывает ensure(BlendRenderPosition.Num() == NumBlendRenderVertices)
152             Вызывает Private::BlendValues(BlendingWeight, RenderPosition, BlendRenderPosition)
155           Если (bBlendRenderNormalsAndTangents)
157             Объявляет — TArrayView<FVector3f> RenderNormal = ClothFacade.GetRenderNormal();
158             Объявляет — TConstArrayView<FVector3f> BlendRenderNormal = BlendClothFacade.GetRenderNormal();
159             Вызывает ensure(RenderNormal.Num() == NumRenderVertices)
160             Вызывает ensure(BlendRenderNormal.Num() == NumBlendRenderVertices)
161             Вызывает Private::BlendNormalizedValues(BlendingWeight, RenderNormal, BlendRenderNormal)
162             Объявляет — TArrayView<FVector3f> RenderTangentU = ClothFacade.GetRenderTangentU();
163             Объявляет — TConstArrayView<FVector3f> BlendRenderTangentU = BlendClothFacade.GetRenderTangentU();
164             Вызывает ensure(RenderTangentU.Num() == NumRenderVertices)
165             Вызывает ensure(BlendRenderTangentU.Num() == NumBlendRenderVertices)
166             Вызывает Private::BlendNormalizedValues(BlendingWeight, RenderTangentU, BlendRenderTangentU)
167             Объявляет — TArrayView<FVector3f> RenderTangentV = ClothFacade.GetRenderTangentV();
168             Объявляет — TConstArrayView<FVector3f> BlendRenderTangentV = BlendClothFacade.GetRenderTangentV();
169             Вызывает ensure(RenderTangentV.Num() == NumRenderVertices)
170             Вызывает ensure(BlendRenderTangentV.Num() == NumBlendRenderVertices)
171             Вызывает Private::BlendNormalizedValues(BlendingWeight, RenderTangentV, BlendRenderTangentV)
174           Если (bBlendRenderUVs)
176             Объявляет — TArrayView<TArray<FVector2f>> RenderUVs = ClothFacade.GetRenderUVs();
177             Объявляет — TConstArrayView<TArray<FVector2f>> BlendRenderUVs = BlendClothFacade.GetRenderUVs();
178             Вызывает ensure(RenderUVs.Num() == NumRenderVertices)
179             Вызывает ensure(BlendRenderUVs.Num() == NumBlendRenderVertices)
180             Вызывает Private::BlendUVSets(BlendingWeight, RenderUVs, BlendRenderUVs)
183           Если (bBlendRenderColors)
185             Объявляет — TArrayView<FLinearColor> RenderColor = ClothFacade.GetRenderColor();
186             Объявляет — TConstArrayView<FLinearColor> BlendRenderColor = BlendClothFacade.GetRenderColor();
187             Вызывает ensure(RenderColor.Num() == NumRenderVertices)
188             Вызывает ensure(BlendRenderColor.Num() == NumBlendRenderVertices)
189             Вызывает Private::BlendValues(BlendingWeight, RenderColor, BlendRenderColor)
192         Иначе
194           Вызывает LogVertexCountMismatch(FText::FromString(TEXT("Render Vertices")), NumRenderVertices, NumBlendRenderVertices)
198     Иначе
200       Вызывает Context.Warning(LOCTEXT("InvalidBlendCollectionDetails", "Input Blend Collection is not a valid Cloth Collection."), this, Out)
204   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
```

<a id="sym-115935"></a>

## FChaosClothAssetBlendVerticesNode::Evaluate::__anon26cff2bc0102

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/BlendVerticesNode.cpp, строка 78 · function

```
FChaosClothAssetBlendVerticesNode::Evaluate::__anon26cff2bc0102(const FText& VertexType, int32 CollectionCount, int32 BlendCollectionCount)
```

Лямбда AST · строки 78–84

```
77 Захват лямбды — [this, &Context, Out]
79 Вызывает Context.Warning( FText::Format(LOCTEXT("VertexCountMismatchDetails", "{0} Vertex count mismatch {1} != {2}. Set 'Require Same Vertex Counts' to false to disable this check."), VertexType, CollectionCount, BlendCollectionCount) , this, Out )
```

<a id="sym-115936"></a>

## UE::Chaos::ClothAsset::Private::RegisterDataflowNodes

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 107 · function

```
void UE::Chaos::ClothAsset::Private::RegisterDataflowNodes()
```

AST с фрагментами · строки 107–204

```
109 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Cloth", FColorScheme::NodeHeader, FColorScheme::NodeBody)
110 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetAddStitchNode)
111 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetWeightMapNode)
112 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetAttributeNode_v2)
113 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetApplyProxyDeformerNode)
114 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetApplyResizingNode)
115 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetBindToRootBoneNode)
116 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetBlendVerticesNode)
117 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetCollectionToDynamicMeshNode)
118 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetCollectionQueryNode)
119 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetCopySimulationToRenderMeshNode)
120 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetCustomRegionResizingNode)
121 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetDatasmithImportNode)
122 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetDeleteElementNode)
123 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetEnableUVResizingNode)
124 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetExtractWeightMapNode)
125 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetExtractSelectionSetNode)
126 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetGenerateSimMorphTargetNode)
127 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetImportNode)
128 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetImportSimulationCacheNode)
129 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetMakeClothAssetNode)
130 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetMergeClothCollectionsNode_v2)
131 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetProceduralSelectionNode)
132 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetProxyDeformerNode_v3)
133 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetReferenceBoneNode)
134 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetRemeshNode_v2)
135 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetReverseNormalsNode)
136 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetRecalculateNormalsNode)
137 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSelectionNode_v2)
138 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSelectionToIntMapNode)
139 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSelectionToWeightMapNode)
140 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSetPhysicsAssetNode)
141 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimAccessoryMeshNode)
142 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationAerodynamicsConfigNode)
143 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationAnimDriveConfigNode)
144 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationBackstopConfigNode)
145 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationClothVertexSpringConfigNode)
146 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationClothVertexFaceSpringConfigNode)
147 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationCollisionConfigNode)
148 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationBendingConfigNode)
149 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationBendingOverrideConfigNode)
150 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationStretchConfigNode)
151 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationStretchOverrideConfigNode)
152 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationDampingConfigNode)
153 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationDefaultConfigNode)
154 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationGravityConfigNode)
155 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationLongRangeAttachmentConfigNode_v2)
156 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationMassConfigNode)
157 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationMaxDistanceConfigNode)
158 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationMorphTargetConfigNode)
159 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationPBDAreaSpringConfigNode)
160 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationPBDBendingElementConfigNode)
161 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationPBDBendingSpringConfigNode)
162 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationPBDEdgeSpringConfigNode)
163 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationPressureConfigNode)
164 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationSelfCollisionConfigNode_v2)
165 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationSelfCollisionSpheresConfigNode)
166 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationSolverConfigNode)
167 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationVelocityScaleConfigNode)
168 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDAnisoBendingConfigNode)
169 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDAnisoSpringConfigNode)
170 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDAnisoStretchConfigNode)
171 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDAreaSpringConfigNode)
172 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDBendingElementConfigNode)
173 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDBendingSpringConfigNode)
174 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationXPBDEdgeSpringConfigNode)
175 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationResolveExtremeDeformationConfigNode)
176 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSkeletalMeshImportNode_v2)
177 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSkinningBlendNode)
178 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetStaticMeshImportNode_v2)
179 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothStripUserAttributesNode)
180 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetTerminalNode_v2)
181 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetTransferSkinWeightsNode)
182 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetTransformPositionsNode)
183 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetTransformUVsNode)
184 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetUpdateClothFromDynamicMeshNode)
185 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetWeightMapToSelectionNode)
187 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetAttributeNode);
189 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetAddWeightMapNode)
190 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetMergeClothCollectionsNode)
191 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetProxyDeformerNode)
192 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetProxyDeformerNode_v2)
193 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetRemeshNode)
194 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSelectionNode)
195 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationLongRangeAttachmentConfigNode)
196 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationMultiResConfigNode)
197 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSimulationSelfCollisionConfigNode)
198 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetSkeletalMeshImportNode)
199 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetStaticMeshImportNode)
200 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetTerminalNode)
201 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetUSDImportNode)
202 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetUSDImportNode_v2)
203 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-115937"></a>

## UE::Chaos::ClothAsset::Private::GetReferenceBoneNamesFromCollection

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 206 · function

```
TArray<FName> UE::Chaos::ClothAsset::Private::GetReferenceBoneNamesFromCollection(const FManagedArrayCollection & Collection)
```

AST · строки 206–218

```
208 Объявляет — TSharedRef<FManagedArrayCollection> CollectionPtr = MakeShared<FManagedArrayCollection>(Collection);
209 Объявляет — FCollectionClothConstFacade ClothFacade(CollectionPtr);
210 Объявляет — const FSoftObjectPath& SkeletalMeshPathName = ClothFacade.GetSkeletalMeshSoftObjectPathName();
211 Объявляет — TArray<FName> BoneNames;
212 Если (const USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(SkeletalMeshPathName.TryLoad()))
214   Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
215   Возвращает RefSkeleton.GetRawRefBoneNames()
217 Возвращает TArray<FName>()
```

<a id="sym-115938"></a>

## UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::GetRenderKey

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 228 · function

```
UE::Dataflow::FRenderKey UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 228–231

```
230 Возвращает RenderKey
```

<a id="sym-115939"></a>

## UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::CanRender

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 233 · function

```
bool UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 233–241

```
235 Объявляет — const FName& ViewModeName = ViewMode.GetName();
236 Возвращает (ViewModeName == FCloth2DSimViewMode::Name || ViewModeName == FCloth3DSimViewMode::Name || ViewModeName == FClothRenderViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction3DViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction2DViewMode::Name)
```

<a id="sym-115940"></a>

## UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::CanRenderFromState

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 243 · function

```
bool UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::CanRenderFromState(const UE::Dataflow::FGraphRenderingState & State) const
```

AST · строки 243–275

```
245 Если (State.GetRenderOutputs().Num())
247   Объявляет — const FManagedArrayCollection Default;
248   Объявляет — const FName PrimaryOutput = State.GetRenderOutputs()[0];
249   Объявляет — FManagedArrayCollection Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
250   Объявляет — const TSharedRef<const FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
251   Объявляет — const FCollectionClothConstFacade ClothFacade(ClothCollection);
252   Если (ClothFacade.IsValid())
254     Объявляет — const FName& ViewModeName = State.GetViewMode().GetName();
255     Объявляет — const bool bHasSimData = ClothFacade.HasValidSimulationData();
256     Объявляет — const bool bHasRenderData = ClothFacade.HasValidRenderData();
258     Если (bHasSimData && (ViewModeName == FCloth2DSimViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction2DViewMode::Name))
260       Возвращает true
262     Если (bHasSimData && (ViewModeName == FCloth3DSimViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction3DViewMode::Name))
264       Возвращает true
266     Если (bHasRenderData && (ViewModeName == FClothRenderViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction3DViewMode::Name))
268       Возвращает true
271     Возвращает false
274 Возвращает CanRender(State.GetViewMode())
```

<a id="sym-115941"></a>

## UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::Render

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 277 · function

```
void UE::Chaos::ClothAsset::Private::FClothSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const UE::Dataflow::FGraphRenderingState & State)
```

AST · строки 277–404

```
279 Если (State.GetRenderOutputs().Num())
281   Объявляет — const FManagedArrayCollection Default;
282   Вызывает checkf(State.GetRenderOutputs().Num() == 1, TEXT("Expected FGraphRenderingState object to have one render output"))
283   Объявляет — const FName PrimaryOutput = State.GetRenderOutputs()[0];
284   Объявляет — FManagedArrayCollection Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
286   Объявляет — const TSharedRef<const FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
287   Объявляет — const FCollectionClothConstFacade ClothFacade(ClothCollection);
288   Если (!ClothFacade.IsValid())
291     Завершает вызов без значения
294   Объявляет — TArray<FVector3f> Vertices;
295   Объявляет — TArray<FVector3f> Normals;
296   Объявляет — TArray<FIntVector> Indices;
297   Объявляет — TArray<TArray<FVector2f>> UVs;
298   Объявляет — TArray<int32> RenderMaterialIDs;
299   Объявляет — TArray<TArray<float>> BoneWeights;
300   Объявляет — TArray<TArray<int32>> BoneIndices;
303   Объявляет — const FName& ViewModeName = State.GetViewMode().GetName();
304   Объявляет — const bool bHasSimData = ClothFacade.HasValidSimulationData();
305   Объявляет — const bool bHasRenderData = ClothFacade.HasValidRenderData();
307   Если (bHasSimData && (ViewModeName == FCloth3DSimViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction3DViewMode::Name))
309     Записывает в Vertices значение ClothFacade.GetSimPosition3D()
310     Записывает в Indices значение ClothFacade.GetSimIndices3D()
311     Записывает в Normals значение ClothFacade.GetSimNormal()
313     Записывает в BoneWeights значение TArray<TArray<float>>(ClothFacade.GetSimBoneWeights())
314     Записывает в BoneIndices значение TArray<TArray<int32>>(ClothFacade.GetSimBoneIndices())
316   Иначе
316     Если (bHasSimData && (ViewModeName == FCloth2DSimViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction2DViewMode::Name))
321       Объявляет — float MinY = UE_BIG_NUMBER;
322       Объявляет — float MaxY = -UE_BIG_NUMBER;
323       Перебор — for (const FVector2f& Vertex2D : ClothFacade.GetSimPosition2D())
325         Записывает в MinY значение FMath::Min(MinY, Vertex2D[1])
326         Записывает в MaxY значение FMath::Max(MaxY, Vertex2D[1])
328       Перебор — for (const FVector2f& Vertex2D : ClothFacade.GetSimPosition2D())
330         Вызывает Vertices.Add({ Vertex2D[0], MinY + (MaxY - Vertex2D[1]), 0.0 })
333       Записывает в Indices значение ClothFacade.GetSimIndices2D()
335       Объявляет — FVector3f Normal2D(0.0f, 0.0f, 0.0f);
336       Перебор — for (const FIntVector3& Tri : ClothFacade.GetSimIndices2D())
338         Объявляет — const FVector2f AC = ClothFacade.GetSimPosition2D()[Tri[2]] - ClothFacade.GetSimPosition2D()[Tri[0]];
339         Объявляет — const FVector2f AB = ClothFacade.GetSimPosition2D()[Tri[1]] - ClothFacade.GetSimPosition2D()[Tri[0]];
340         Объявляет — const float Det = AB[0] * AC[1] - AC[0] * AB[1];
341         Если (FMath::Abs(Det) < UE_SMALL_NUMBER)
343           Переходит к следующей итерации — continue;
345         Записывает в Normal2D значение Det > 0 ? FVector3f(0.0f, 0.0f, 1.0f) : FVector3f(0.0f, 0.0f, -1.0f)
346         Выходит из ближайшего цикла или switch — break;
348       Вызывает Normals.Init(Normal2D, ClothFacade.GetNumSimVertices2D())
350     Иначе
350       Если (bHasRenderData && (ViewModeName == FClothRenderViewMode::Name || ViewModeName == Dataflow::FDataflowConstruction3DViewMode::Name))
352         Записывает в Vertices значение ClothFacade.GetRenderPosition()
353         Записывает в Indices значение ClothFacade.GetRenderIndices()
354         Записывает в Normals значение ClothFacade.GetRenderNormal()
356         Записывает в BoneWeights значение TArray<TArray<float>>(ClothFacade.GetRenderBoneWeights())
357         Записывает в BoneIndices значение TArray<TArray<int32>>(ClothFacade.GetRenderBoneIndices())
359         Объявляет — const TConstArrayView<TArray<FVector2f>> AllClothUVs = ClothFacade.GetRenderUVs();
360         Вызывает check(AllClothUVs.Num() == Vertices.Num())
361         Записывает в UVs значение TArray<TArray<FVector2f>>(AllClothUVs)
363         Вызывает RenderMaterialIDs.SetNumUninitialized(Indices.Num())
365         Цикл — for (int32 PatternIndex = 0; PatternIndex < ClothFacade.GetNumRenderPatterns(); ++PatternIndex)
367           Объявляет — const FCollectionClothRenderPatternConstFacade& Pattern = ClothFacade.GetRenderPattern(PatternIndex);
368           Объявляет — const int32 PatternFaceIndexOffset = Pattern.GetRenderFacesOffset();
369           Цикл — for (int32 PatternFaceIndex = 0; PatternFaceIndex < Pattern.GetNumRenderFaces(); ++PatternFaceIndex)
371             Записывает в RenderMaterialIDs[PatternFaceIndexOffset + PatternFaceIndex] значение PatternIndex
376   Объявляет — TArray<FLinearColor> Colors;
377   Вызывает Colors.Init(FLinearColor::Gray, Vertices.Num())
379   Объявляет — const FString GeometryName = FString::Printf(TEXT("%s_%s"), *State.GetNodeName().ToString(), *PrimaryOutput.ToString());
380   Объявляет — const int32 GeometryIndex = RenderCollection.StartGeometryGroup(GeometryName);
382   Если (RenderMaterialIDs.Num() > 0)
384     Объявляет — TArray<FString> MaterialArray;
385     Вызывает MaterialArray.Reserve(ClothFacade.GetRenderMaterialSoftObjectPathName().Num())
386     Перебор — for (const FSoftObjectPath& MaterialName : ClothFacade.GetRenderMaterialSoftObjectPathName())
388       Вызывает MaterialArray.Emplace(MaterialName.ToString())
390     Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Indices), MoveTemp(Normals), MoveTemp(Colors), MoveTemp(UVs), MoveTemp(RenderMaterialIDs), MoveTemp(MaterialArray))
392   Иначе
394     Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Indices), MoveTemp(Normals), MoveTemp(Colors))
397   Если (!BoneWeights.IsEmpty() && !BoneIndices.IsEmpty())
399     Вызывает RenderCollection.AddSurfaceBoneWeightsAndIndices(MoveTemp(BoneWeights), MoveTemp(BoneIndices))
402   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-115942"></a>

## UE::Chaos::ClothAsset::Private::RegisterRenderingCallbacks

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 409 · function

```
void UE::Chaos::ClothAsset::Private::RegisterRenderingCallbacks()
```

AST · строки 409–418

```
411 Вызывает UE::Dataflow::FRenderingViewModeFactory::GetInstance().RegisterViewMode(MakeUnique<FCloth2DSimViewMode>())
412 Вызывает UE::Dataflow::FRenderingViewModeFactory::GetInstance().RegisterViewMode(MakeUnique<FCloth3DSimViewMode>())
413 Вызывает UE::Dataflow::FRenderingViewModeFactory::GetInstance().RegisterViewMode(MakeUnique<FClothRenderViewMode>())
415 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FClothSurfaceRenderCallbacks>())
417 Вызывает UE::Chaos::ClothAsset::RegisterClothRenderableTypes()
```

<a id="sym-115943"></a>

## UE::Chaos::ClothAsset::Private::DeregisterRenderingCallbacks

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 420 · function

```
void UE::Chaos::ClothAsset::Private::DeregisterRenderingCallbacks()
```

AST · строки 420–427

```
422 Вызывает UE::Dataflow::FRenderingFactory::GetInstance()->DeregisterCallbacks(FClothSurfaceRenderCallbacks::RenderKey)
424 Вызывает UE::Dataflow::FRenderingViewModeFactory::GetInstance().DeregisterViewMode(FCloth2DSimViewMode::Name)
425 Вызывает UE::Dataflow::FRenderingViewModeFactory::GetInstance().DeregisterViewMode(FCloth3DSimViewMode::Name)
426 Вызывает UE::Dataflow::FRenderingViewModeFactory::GetInstance().DeregisterViewMode(FClothRenderViewMode::Name)
```

<a id="sym-115944"></a>

## UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::~FClothCollectionAddScalarVertexPropertyCallbacks

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 437 · prototype

```
UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::~FClothCollectionAddScalarVertexPropertyCallbacks()
```

Явное объявление · строки 437–437

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-115945"></a>

## UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetName

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 439 · function

```
FName UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetName() const
```

AST · строки 439–442

```
441 Возвращает Name
```

<a id="sym-115946"></a>

## UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupNames

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 444 · function

```
TArray<FName> UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupNames() const
```

AST · строки 444–447

```
446 Возвращает { ClothCollectionGroup::SimVertices2D, ClothCollectionGroup::SimVertices3D, ClothCollectionGroup::RenderVertices }
```

<a id="sym-115947"></a>

## UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupInfos

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 449 · function

```
void UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupInfos(TArray<FTargetGroupInfo> & OutInfos) const
```

AST · строки 449–470

```
451 Вызывает OutInfos.Add({ .TargetGroup = ClothCollectionGroup::SimVertices2D, .PositionAttributeKey = { ClothCollectionAttribute::SimPosition3D, ClothCollectionGroup::SimVertices3D }, .IndicesAttributeKey = { ClothCollectionAttribute::SimIndices3D, ClothCollectionGroup::SimFaces }, .MappingFrom2DTo3DAttributeKey = { ClothCollectionAttribute::SimVertex3DLookup, ClothCollectionGroup::SimVertices2D }, })
457 Вызывает OutInfos.Add({ .TargetGroup = ClothCollectionGroup::SimVertices3D, .PositionAttributeKey = { ClothCollectionAttribute::SimPosition3D, ClothCollectionGroup::SimVertices3D }, .IndicesAttributeKey = { ClothCollectionAttribute::SimIndices3D, ClothCollectionGroup::SimFaces }, .MappingFrom2DTo3DAttributeKey = {}, })
463 Вызывает OutInfos.Add({ .TargetGroup = ClothCollectionGroup::RenderVertices, .PositionAttributeKey = { ClothCollectionAttribute::RenderPosition, ClothCollectionGroup::RenderVertices }, .IndicesAttributeKey = { ClothCollectionAttribute::RenderIndices, ClothCollectionGroup::RenderFaces }, .MappingFrom2DTo3DAttributeKey = {}, })
```

<a id="sym-115948"></a>

## UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetRenderingParameters

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 472 · function

```
TArray<UE::Dataflow::FRenderingParameter> UE::Chaos::ClothAsset::Private::FClothCollectionAddScalarVertexPropertyCallbacks::GetRenderingParameters() const
```

AST · строки 472–477

```
474 Возвращает { {TEXT("SurfaceRender"), FName("FClothCollection"), {TEXT("Collection")}, FCloth2DSimViewMode::Name}, {TEXT("SurfaceRender"), FName("FClothCollection"), {TEXT("Collection")}, FCloth3DSimViewMode::Name}, {TEXT("SurfaceRender"), FName("FClothCollection"), {TEXT("Collection")}, FClothRenderViewMode::Name} }
```

<a id="sym-115949"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetDataflowNodesModule::StartupModule

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 487 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetDataflowNodesModule::StartupModule()
```

AST · строки 487–520

```
489 Объявляет — using namespace UE::Chaos::ClothAsset;
491 Вызывает Private::RegisterDataflowNodes()
493 Вызывает UE_DATAFLOW_REGISTER_CATEGORY_FORASSET_TYPE("Cloth", UChaosClothAsset)
496 Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
498   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWeightedValueCustomization::MakeInstance))
499   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValueNonAnimatable::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWeightedValueCustomization::MakeInstance))
500   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValueNonAnimatableNoLowHighRange::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWeightedValueCustomization::MakeInstance))
501   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValueOverride::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWeightedValueCustomization::MakeInstance))
502   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetConnectableStringValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConnectableValueCustomization::MakeInstance))
503   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetConnectableIStringValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConnectableValueCustomization::MakeInstance))
504   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetConnectableOStringValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConnectableValueCustomization::MakeInstance))
505   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetConnectableIOStringValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConnectableValueCustomization::MakeInstance))
506   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetNodeSelectionGroup::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSelectionGroupCustomization::MakeInstance))
507   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetNodeAttributeGroup::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSelectionGroupCustomization::MakeInstance))
508   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetReferenceBoneSelection::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { return MakeShareable(new UE::Dataflow::FPropertyListCustomization(UE::Dataflow::FPropertyListCustomization::FOnGetListNames::CreateStatic(&Private::GetReferenceBoneNamesFromCollection))); }))
512   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetImportedVectorValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FImportedValueCustomization::MakeInstance))
513   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetImportedFloatValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FImportedValueCustomization::MakeInstance))
514   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetImportedIntValue::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FImportedValueCustomization::MakeInstance))
517 Вызывает Private::RegisterRenderingCallbacks()
519 Вызывает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().RegisterCallbacks(MakeUnique<Private::FClothCollectionAddScalarVertexPropertyCallbacks>())
```

<a id="sym-115950"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetDataflowNodesModule::StartupModule::__anon6b6f5d050102

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 509 · function

```
UE::Chaos::ClothAsset::FChaosClothAssetDataflowNodesModule::StartupModule::__anon6b6f5d050102()
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — []
510 Возвращает MakeShareable(new UE::Dataflow::FPropertyListCustomization(UE::Dataflow::FPropertyListCustomization::FOnGetListNames::CreateStatic(&Private::GetReferenceBoneNamesFromCollection)))
```

<a id="sym-115951"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetDataflowNodesModule::ShutdownModule

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetDataflowNodesModule.cpp, строка 522 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetDataflowNodesModule::ShutdownModule()
```

AST · строки 522–549

```
524 Вызывает Private::DeregisterRenderingCallbacks()
527 Если (UObjectInitialized() && !IsEngineExitRequested())
529   Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
531     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValue::StaticStruct()->GetFName())
532     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValueNonAnimatable::StaticStruct()->GetFName())
533     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValueNonAnimatableNoLowHighRange::StaticStruct()->GetFName())
534     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetWeightedValueOverride::StaticStruct()->GetFName())
535     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetConnectableStringValue::StaticStruct()->GetFName())
536     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetConnectableIStringValue::StaticStruct()->GetFName())
537     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetConnectableOStringValue::StaticStruct()->GetFName())
538     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetConnectableIOStringValue::StaticStruct()->GetFName())
539     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetNodeSelectionGroup::StaticStruct()->GetFName())
540     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetNodeAttributeGroup::StaticStruct()->GetFName())
541     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetReferenceBoneSelection::StaticStruct()->GetFName())
542     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetImportedVectorValue::StaticStruct()->GetFName())
543     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetImportedFloatValue::StaticStruct()->GetFName())
544     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetImportedIntValue::StaticStruct()->GetFName())
548 Вызывает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().DeregisterCallbacks(Private::FClothCollectionAddScalarVertexPropertyCallbacks::Name)
```

<a id="sym-115952"></a>

## FChaosClothAssetCollectionQueryNode::FChaosClothAssetCollectionQueryNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionQueryNode.cpp, строка 12 · function

```
FChaosClothAssetCollectionQueryNode::FChaosClothAssetCollectionQueryNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 12–22

```
13 Инициализирует — : FDataflowNode(InParam, InGuid)
15 Вызывает RegisterInputConnection(&Collection)
16 Вызывает RegisterOutputConnection(&Collection, &Collection)
17 Вызывает RegisterOutputConnection(&bIsClothCollection)
18 Вызывает RegisterOutputConnection(&bHasClothSimMesh)
19 Вызывает RegisterOutputConnection(&bHasClothRenderMesh)
20 Вызывает RegisterOutputConnection(&bHasClothProxyDeformer)
21 Вызывает RegisterOutputConnection(&bBooleanPropertyValue)
```

<a id="sym-115953"></a>

## FChaosClothAssetCollectionQueryNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionQueryNode.cpp, строка 24 · function

```
void FChaosClothAssetCollectionQueryNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 24–55

```
26 Объявляет — using namespace UE::Chaos::ClothAsset;
27 Если (Out->IsA<FManagedArrayCollection>(&Collection))
29   Вызывает SafeForwardInput(Context, &Collection, &Collection)
31 Иначе
31   Если (Out->IsA<bool>(&bIsClothCollection) || Out->IsA<bool>(&bHasClothSimMesh) || Out->IsA<bool>(&bHasClothRenderMesh) || Out->IsA<bool>(&bHasClothProxyDeformer) || Out->IsA<bool>(&bBooleanPropertyValue))
38     Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
39     Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
40     Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
42     Вызывает SetValue(Context, ClothFacade.IsValid(), &bIsClothCollection)
43     Вызывает SetValue(Context, FClothGeometryTools::HasSimMesh(ClothCollection), &bHasClothSimMesh)
44     Вызывает SetValue(Context, FClothGeometryTools::HasRenderMesh(ClothCollection), &bHasClothRenderMesh)
45     Вызывает SetValue(Context, ClothFacade.IsValid(EClothCollectionExtendedSchemas::RenderDeformer), &bHasClothProxyDeformer)
47     Объявляет — Chaos::Softs::FCollectionPropertyConstFacade PropertyFacade(ClothCollection);
48     Объявляет — bool bBooleanPropertyResult = bBooleanPropertyValue;
49     Если (PropertyFacade.IsValid())
51       Записывает в bBooleanPropertyResult значение PropertyFacade.GetValue(FName(BooleanPropertyName), bBooleanPropertyValue)
53     Вызывает SetValue(Context, bBooleanPropertyResult, &bBooleanPropertyValue)
```

<a id="sym-115954"></a>

## FChaosClothAssetCollectionToDynamicMeshNode::FChaosClothAssetCollectionToDynamicMeshNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 18 · function

```
FChaosClothAssetCollectionToDynamicMeshNode::FChaosClothAssetCollectionToDynamicMeshNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 18–25

```
19 Инициализирует — : FDataflowNode(InParam, InGuid)
21 Вызывает RegisterInputConnection(&Collection)
22 Вызывает RegisterOutputConnection(&SimDynamicMesh)
23 Вызывает RegisterOutputConnection(&RenderDynamicMesh)
24 Вызывает RegisterOutputConnection(&RenderMaterials)
```

<a id="sym-115955"></a>

## FChaosClothAssetCollectionToDynamicMeshNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 27 · function

```
void FChaosClothAssetCollectionToDynamicMeshNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 27–79

```
29 Объявляет — using namespace UE::Geometry;
30 Объявляет — using namespace UE::Chaos::ClothAsset;
32 Если (Out->IsA(&SimDynamicMesh))
34   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
35   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
36   Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
37   Если (ClothFacade.IsValid())
39     Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
40     Вызывает NewMesh->Reset()
41     Объявляет — FDynamicMesh3& DynamicMesh = NewMesh->GetMeshRef();
42     Объявляет — FClothPatternToDynamicMesh Converter;
43     Вызывает Converter.Convert(ClothCollection, INDEX_NONE, EClothPatternVertexType::Sim3D, DynamicMesh)
44     Вызывает SetValue(Context, NewMesh, &SimDynamicMesh)
45     Завершает вызов без значения
48   Вызывает SetValue(Context, TObjectPtr<UDynamicMesh>(NewObject<UDynamicMesh>()), &SimDynamicMesh)
50 Если (Out->IsA(&RenderDynamicMesh) || Out->IsA(&RenderMaterials))
52   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
53   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
54   Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
55   Если (ClothFacade.IsValid())
57     Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
58     Вызывает NewMesh->Reset()
59     Объявляет — FDynamicMesh3& DynamicMesh = NewMesh->GetMeshRef();
60     Объявляет — FClothPatternToDynamicMesh Converter;
61     Вызывает Converter.Convert(ClothCollection, INDEX_NONE, EClothPatternVertexType::Render, DynamicMesh)
62     Вызывает SetValue(Context, NewMesh, &RenderDynamicMesh)
64     Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
65     Объявляет — const TConstArrayView<FSoftObjectPath> RenderMaterialPathNames = ClothFacade.GetRenderMaterialSoftObjectPathName();
66     Вызывает OutMaterials.Reserve(RenderMaterialPathNames.Num())
67     Цикл — for (int32 RenderPatternIndex = 0; RenderPatternIndex < RenderMaterialPathNames.Num(); ++RenderPatternIndex)
69       Объявляет — const FSoftObjectPath& RenderMaterialPathName = RenderMaterialPathNames[RenderPatternIndex];
70       Вызывает OutMaterials.Add(Cast<UMaterialInterface>(RenderMaterialPathName.TryLoad()))
72     Вызывает SetValue(Context, OutMaterials, &RenderMaterials)
73     Завершает вызов без значения
76   Вызывает SetValue(Context, TObjectPtr<UDynamicMesh>(NewObject<UDynamicMesh>()), &RenderDynamicMesh)
77   Вызывает SetValue(Context, TArray<TObjectPtr<UMaterialInterface>>(), &RenderMaterials)
```

<a id="sym-115956"></a>

## FChaosClothAssetUpdateClothFromDynamicMeshNode::FChaosClothAssetUpdateClothFromDynamicMeshNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 81 · function

```
FChaosClothAssetUpdateClothFromDynamicMeshNode::FChaosClothAssetUpdateClothFromDynamicMeshNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 81–88

```
82 Инициализирует — : FDataflowNode(InParam, InGuid)
84 Вызывает RegisterInputConnection(&Collection)
85 Вызывает RegisterInputConnection(&DynamicMesh)
86 Вызывает RegisterInputConnection(&Materials)
87 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-115957"></a>

## FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 90 · function

```
void FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 90–284

```
92 Если (Out->IsA(&Collection))
94   Объявляет — using namespace UE::Chaos::ClothAsset;
96   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
97   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
98   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
99   Если (ClothFacade.IsValid())
101     Если (bCopyToRenderMaterials)
103       Объявляет — const TArray<TObjectPtr<const UMaterialInterface>> InMaterials = GetValue(Context, &Materials);
104       Объявляет — TArrayView<FSoftObjectPath> RenderMaterialPathNames = ClothFacade.GetRenderMaterialSoftObjectPathName();
105       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < FMath::Min(RenderMaterialPathNames.Num(), InMaterials.Num()); ++MaterialIndex)
107         Записывает в RenderMaterialPathNames[MaterialIndex] значение InMaterials[MaterialIndex]->GetPathName()
110     Если (const TObjectPtr<const UDynamicMesh> InMesh = GetValue(Context, &DynamicMesh))
112       Объявляет — const UE::Geometry::FDynamicMesh3& DynMesh = InMesh->GetMeshRef();
113       Объявляет — FClothPatternToDynamicMeshMappingSupport ClothMapping(DynMesh);
115       Объявляет — auto CopyNormals = [&DynMesh, &ClothMapping](const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay, const TConstArrayView<FIntVector>& TriangleIndices, TArrayView<FVector3f> Normals) { for (int32 VertexID : DynMesh.VertexIndicesItr()) { const int32 ClothVertexID = ClothMapping.GetOriginalVertexID(VertexID); if (Normals.IsValidIndex(ClothVertexID)) { // Get the UV values corresponding to VertexID in the dynamic mesh NormalOverlay->EnumerateVertexElements(VertexID, [&Normals, &ClothMapping, &TriangleIndices, ClothVertexID](int32 TriangleID, int32 ElementID, const FVector3f& NormalValue)->bool { const int32 ClothMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID); const FIntVector& ClothTri = TriangleIndices[ClothMeshTriID]; for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex) { if (ClothTri[LocalIndex] == ClothVertexID) { Normals[ClothTri[LocalIndex]] = NormalValue; } } return true; }); } } };
141       Если (bCopyToRenderPositions)
143         Объявляет — TArrayView<FVector3f> RenderPositions = ClothFacade.GetRenderPosition();
144         Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
146           Объявляет — const int32 RenderMeshID = ClothMapping.GetOriginalVertexID(VertexID);
147           Если (RenderPositions.IsValidIndex(RenderMeshID))
149             Записывает в RenderPositions[RenderMeshID] значение FVector3f(DynMesh.GetVertexRef(VertexID))
153       Если (bCopyToRendeNormalsAndTangents)
155         Если (const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynMesh.Attributes())
157           Объявляет — TConstArrayView<FIntVector> RenderTriangles = ClothFacade.GetRenderIndices();
159           Если (const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = AttributeSet->PrimaryNormals())
161             Вызывает CopyNormals(NormalOverlay, RenderTriangles, ClothFacade.GetRenderNormal())
163           Если (const UE::Geometry::FDynamicMeshNormalOverlay* const TangentOverlay = AttributeSet->PrimaryTangents())
165             Вызывает CopyNormals(TangentOverlay, RenderTriangles, ClothFacade.GetRenderTangentU())
167           Если (const UE::Geometry::FDynamicMeshNormalOverlay* const TangentOverlay = AttributeSet->PrimaryBiTangents())
169             Вызывает CopyNormals(TangentOverlay, RenderTriangles, ClothFacade.GetRenderTangentV())
173       Если (bCopyUVsToRenderUVs)
175         Если (const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynMesh.Attributes())
177           Объявляет — const int32 UVStart = (UVChannelIndex == -1) ? 0: UVChannelIndex;
178           Объявляет — const int32 UVCount = (UVChannelIndex == -1) ? AttributeSet->NumUVLayers() : 1;
180           Цикл — for (int32 UVIndex = UVStart; UVIndex < UVStart + UVCount; ++UVIndex)
182             Если (const UE::Geometry::FDynamicMeshUVOverlay* const UVOverlay = AttributeSet->GetUVLayer(UVIndex))
184               Объявляет — TArrayView<TArray<FVector2f>> RenderUVs = ClothFacade.GetRenderUVs();
185               Объявляет — TConstArrayView<FIntVector> RenderTriangles = ClothFacade.GetRenderIndices();
186               Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
188                 Объявляет — const int32 RenderMeshVertexID = ClothMapping.GetOriginalVertexID(VertexID);
189                 Если (RenderUVs.IsValidIndex(RenderMeshVertexID))
191                   Цикл с условием — while (UVIndex >= RenderUVs[RenderMeshVertexID].Num())
193                     Вызывает RenderUVs[RenderMeshVertexID].AddZeroed()
196                   Вызывает UVOverlay->EnumerateVertexElements(VertexID, [&RenderUVs, &ClothMapping, &RenderTriangles, RenderMeshVertexID, UVIndex](int32 TriangleID, int32 ElementID, const FVector2f& UVValue)->bool { const int32 RenderMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID); const FIntVector& RenderTri = RenderTriangles[RenderMeshTriID]; for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex) { if (RenderTri[LocalIndex] == RenderMeshVertexID) { RenderUVs[RenderTri[LocalIndex]][UVIndex] = UVValue; } } return true; })
216       Если (bCopyToSim3DPositions)
218         Объявляет — TArrayView<FVector3f> SimPositions = ClothFacade.GetSimPosition3D();
219         Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
221           Объявляет — const int32 SimMeshID = ClothMapping.GetOriginalVertexID(VertexID);
222           Если (SimPositions.IsValidIndex(SimMeshID))
224             Записывает в SimPositions[SimMeshID] значение FVector3f(DynMesh.GetVertexRef(VertexID))
228       Если (bCopyToSimNormals)
230         Если (const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynMesh.Attributes())
232           Если (const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = AttributeSet->PrimaryNormals())
234             Вызывает CopyNormals(NormalOverlay, ClothFacade.GetSimIndices3D(), ClothFacade.GetSimNormal())
238       Если (bCopyUVsToSim2DPositions)
240         Если (const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynMesh.Attributes())
242           Если (const UE::Geometry::FDynamicMeshUVOverlay* const UVOverlay = AttributeSet->GetUVLayer(UVChannelIndex))
244             Объявляет — TArrayView<FVector2f> SimPositions = ClothFacade.GetSimPosition2D();
245             Объявляет — const int32 NumSimVertices3D = ClothFacade.GetNumSimVertices3D();
246             Объявляет — TConstArrayView<FIntVector> SimIndices2D = ClothFacade.GetSimIndices2D();
247             Объявляет — TConstArrayView<FIntVector> SimIndices3D = ClothFacade.GetSimIndices3D();
248             Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
250               Объявляет — const int32 SimMeshVertID = ClothMapping.GetOriginalVertexID(VertexID);
251               Если (SimMeshVertID >= 0 && SimMeshVertID < NumSimVertices3D)
253                 Вызывает UVOverlay->EnumerateVertexElements(VertexID, [&SimPositions, &SimIndices2D, &SimIndices3D, &ClothMapping, SimMeshVertID](int32 TriangleID, int32 ElementID, const FVector2f& UVValue)->bool { const int32 SimMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID); if (SimIndices3D.IsValidIndex(SimMeshTriID)) { const FIntVector& Index3D = SimIndices3D[SimMeshTriID]; const FIntVector& Index2D = SimIndices2D[SimMeshTriID]; for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex) { if (Index3D[LocalIndex] == SimMeshVertID) { if (SimPositions.IsValidIndex(Index2D[LocalIndex])) { SimPositions[Index2D[LocalIndex]] = UVValue; } break; } } } return true; })
282   Вызывает SetValue(Context, MoveTemp(*ClothCollection), &Collection)
```

<a id="sym-115958"></a>

## FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0102

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 116 · function

```
FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0102(const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay, const TConstArrayView<FIntVector>& TriangleIndices, TArrayView<FVector3f> Normals)
```

Лямбда AST · строки 116–139

```
115 Захват лямбды — [&DynMesh, &ClothMapping]
117 Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
119   Объявляет — const int32 ClothVertexID = ClothMapping.GetOriginalVertexID(VertexID);
120   Если (Normals.IsValidIndex(ClothVertexID))
123     Вызывает NormalOverlay->EnumerateVertexElements(VertexID, [&Normals, &ClothMapping, &TriangleIndices, ClothVertexID](int32 TriangleID, int32 ElementID, const FVector3f& NormalValue)->bool { const int32 ClothMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID); const FIntVector& ClothTri = TriangleIndices[ClothMeshTriID]; for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex) { if (ClothTri[LocalIndex] == ClothVertexID) { Normals[ClothTri[LocalIndex]] = NormalValue; } } return true; })
```

<a id="sym-115959"></a>

## FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0102::__anon327fb26d0202

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 125 · function

```
bool FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0102::__anon327fb26d0202(int32 TriangleID, int32 ElementID, const FVector3f& NormalValue)
```

Лямбда AST · строки 125–136

```
124 Захват лямбды — [&Normals, &ClothMapping, &TriangleIndices, ClothVertexID]
126 Объявляет — const int32 ClothMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID);
127 Объявляет — const FIntVector& ClothTri = TriangleIndices[ClothMeshTriID];
128 Цикл — for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex)
130   Если (ClothTri[LocalIndex] == ClothVertexID)
132     Записывает в Normals[ClothTri[LocalIndex]] значение NormalValue
135 Возвращает true
```

<a id="sym-115960"></a>

## FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0302

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 198 · function

```
bool FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0302(int32 TriangleID, int32 ElementID, const FVector2f& UVValue)
```

Лямбда AST · строки 198–209

```
197 Захват лямбды — [&RenderUVs, &ClothMapping, &RenderTriangles, RenderMeshVertexID, UVIndex]
199 Объявляет — const int32 RenderMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID);
200 Объявляет — const FIntVector& RenderTri = RenderTriangles[RenderMeshTriID];
201 Цикл — for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex)
203   Если (RenderTri[LocalIndex] == RenderMeshVertexID)
205     Записывает в RenderUVs[RenderTri[LocalIndex]][UVIndex] значение UVValue
208 Возвращает true
```

<a id="sym-115961"></a>

## FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0402

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 255 · function

```
bool FChaosClothAssetUpdateClothFromDynamicMeshNode::Evaluate::__anon327fb26d0402(int32 TriangleID, int32 ElementID, const FVector2f& UVValue)
```

Лямбда AST · строки 255–274

```
254 Захват лямбды — [&SimPositions, &SimIndices2D, &SimIndices3D, &ClothMapping, SimMeshVertID]
256 Объявляет — const int32 SimMeshTriID = ClothMapping.GetOriginalTriangleID(TriangleID);
257 Если (SimIndices3D.IsValidIndex(SimMeshTriID))
259   Объявляет — const FIntVector& Index3D = SimIndices3D[SimMeshTriID];
260   Объявляет — const FIntVector& Index2D = SimIndices2D[SimMeshTriID];
261   Цикл — for (int32 LocalIndex = 0; LocalIndex < 3; ++LocalIndex)
263     Если (Index3D[LocalIndex] == SimMeshVertID)
265       Если (SimPositions.IsValidIndex(Index2D[LocalIndex]))
267         Записывает в SimPositions[Index2D[LocalIndex]] значение UVValue
269       Выходит из ближайшего цикла или switch — break;
273 Возвращает true
```

<a id="sym-115962"></a>

## FChaosClothAssetExtractWeightMapNode::FChaosClothAssetExtractWeightMapNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 286 · function

```
FChaosClothAssetExtractWeightMapNode::FChaosClothAssetExtractWeightMapNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 286–295

```
287 Инициализирует — : FDataflowNode(InParam, InGuid)
289 Вызывает RegisterInputConnection(&Collection)
290 Вызывает RegisterInputConnection(&WeightMap.StringValue, GET_MEMBER_NAME_CHECKED(FChaosClothAssetConnectableIStringValue, StringValue))
291 Вызывает RegisterInputConnection(&DynamicMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
294 Вызывает RegisterOutputConnection(&ExtractedWeightMap)
```

<a id="sym-115963"></a>

## FChaosClothAssetExtractWeightMapNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 297 · function

```
void FChaosClothAssetExtractWeightMapNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 297–352

```
299 Если (Out->IsA(&ExtractedWeightMap))
301   Объявляет — using namespace UE::Chaos::ClothAsset;
303   Объявляет — TArray<float> Result;
305   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
306   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
307   Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
308   Если (ClothFacade.IsValid())
310     Объявляет — const FName WeightMapName(*GetValue<FString>(Context, &WeightMap.StringValue));
311     Выбор ветви — switch (MeshTarget)
313       Ветка default
314       Ветка EChaosClothAssetWeightMapMeshTarget::Simulation
315         Если (ClothFacade.HasWeightMap(WeightMapName))
317           Записывает в Result значение ClothFacade.GetWeightMap(WeightMapName)
319         Выходит из ближайшего цикла или switch — break;
320       Ветка EChaosClothAssetWeightMapMeshTarget::Render
321         Если (ClothFacade.HasUserDefinedAttribute<float>(WeightMapName, ClothCollectionGroup::RenderVertices))
323           Записывает в Result значение ClothFacade.GetUserDefinedAttribute<float>(WeightMapName, ClothCollectionGroup::RenderVertices)
325         Выходит из ближайшего цикла или switch — break;
328     Если (bReorderForDynamicMesh && !Result.IsEmpty())
330       Если (const TObjectPtr<const UDynamicMesh> InMesh = GetValue(Context, &DynamicMesh))
332         Объявляет — const UE::Geometry::FDynamicMesh3& DynMesh = InMesh->GetMeshRef();
333         Объявляет — FClothPatternToDynamicMeshMappingSupport ClothMapping(DynMesh);
335         Объявляет — TArray<float> ReorderedResult;
336         Вызывает ReorderedResult.Init(0.f, DynMesh.MaxVertexID())
337         Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
339           Объявляет — const int32 ClothMeshID = ClothMapping.GetOriginalVertexID(VertexID);
340           Если (Result.IsValidIndex(ClothMeshID))
342             Записывает в ReorderedResult[VertexID] значение Result[ClothMeshID]
346         Записывает в Result значение MoveTemp(ReorderedResult)
350   Вызывает SetValue(Context, MoveTemp(Result), &ExtractedWeightMap)
```

<a id="sym-115964"></a>

## FChaosClothAssetExtractSelectionSetNode::FChaosClothAssetExtractSelectionSetNode

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 356 · function

```
FChaosClothAssetExtractSelectionSetNode::FChaosClothAssetExtractSelectionSetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 356–366

```
357 Инициализирует — : FDataflowNode(InParam, InGuid)
359 Вызывает RegisterInputConnection(&Collection)
360 Вызывает RegisterInputConnection(&Selection.StringValue, GET_MEMBER_NAME_CHECKED(FChaosClothAssetConnectableIStringValue, StringValue))
361 Вызывает RegisterInputConnection(&DynamicMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
364 Вызывает RegisterOutputConnection(&ExtractedSelectionSet)
365 Вызывает RegisterOutputConnection(&ExtractedSelectionArray)
```

<a id="sym-115965"></a>

## FChaosClothAssetExtractSelectionSetNode::Evaluate

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothCollectionToDynamicMeshNode.cpp, строка 368 · function

```
void FChaosClothAssetExtractSelectionSetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 368–416

```
370 Если (Out->IsA(&ExtractedSelectionSet) || Out->IsA(&ExtractedSelectionArray))
372   Объявляет — using namespace UE::Chaos::ClothAsset;
374   Объявляет — TSet<int32> Result;
376   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
377   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(InCollection));
378   Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
379   Объявляет — FCollectionClothSelectionConstFacade SelectionFacade(ClothCollection);
380   Если (ClothFacade.IsValid() && SelectionFacade.IsValid())
382     Объявляет — const FName SelectionName(*GetValue<FString>(Context, &Selection.StringValue));
383     Если (SelectionFacade.HasSelection(SelectionName))
385       Объявляет — const FName SelectionGroup = SelectionFacade.GetSelectionGroup(SelectionName);
386       Если (SelectionGroup == ClothCollectionGroup::SimVertices3D || SelectionGroup == ClothCollectionGroup::RenderVertices)
388         Записывает в Result значение SelectionFacade.GetSelectionSet(SelectionName)
392     Если (bReorderForDynamicMesh && !Result.IsEmpty())
394       Если (const TObjectPtr<const UDynamicMesh> InMesh = GetValue(Context, &DynamicMesh))
396         Объявляет — const UE::Geometry::FDynamicMesh3& DynMesh = InMesh->GetMeshRef();
397         Объявляет — FClothPatternToDynamicMeshMappingSupport ClothMapping(DynMesh);
398         Объявляет — TSet<int32> ReorderedResult;
399         Вызывает ReorderedResult.Reserve(Result.Num())
400         Перебор — for (int32 VertexID : DynMesh.VertexIndicesItr())
402           Объявляет — const int32 ClothMeshID = ClothMapping.GetOriginalVertexID(VertexID);
403           Если (Result.Contains(ClothMeshID))
405             Вызывает ReorderedResult.Add(VertexID)
409         Записывает в Result значение MoveTemp(ReorderedResult)
413   Вызывает SetValue(Context, Result.Array(), &ExtractedSelectionArray)
414   Вызывает SetValue(Context, MoveTemp(Result), &ExtractedSelectionSet)
```

<a id="sym-115966"></a>

## DEFINE_LOG_CATEGORY

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosClothAssetDataflowNodes)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-115967"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::FSkelMeshSectionWrapper

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 44 · function

```
UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::FSkelMeshSectionWrapper(const FSkeletalMeshLODModel & SkeletalMeshModel,const int32 SectionIndex,bool bInHasNormals)
```

AST · строки 44–96

```
45 Инициализирует — : bHasNormals(bInHasNormals) , SourceSection(SkeletalMeshModel.Sections[SectionIndex]) , IndexBuffer(SkeletalMeshModel.IndexBuffer.GetData() + SourceSection.BaseIndex, SourceSection.NumTriangles * 3)
49 Объявляет — const int32 NumVerts = SourceSection.SoftVertices.Num();
50 Объявляет — const int32 NumTriangles = SourceSection.NumTriangles;
53 Объявляет — TArray<FVector> UniqueVerts;
54 Вызывает OriginalToMerged.AddDefaulted(NumVerts)
55 Объявляет — constexpr float ThreshSq = UE_THRESH_POINTS_ARE_SAME * UE_THRESH_POINTS_ARE_SAME;
56 Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
58   Объявляет — const FSoftSkinVertex& SourceVert = SourceSection.SoftVertices[VertIndex];
60   Объявляет — bool bUnique = true;
61   Объявляет — int32 RemapIndex = INDEX_NONE;
63   Объявляет — const int32 NumUniqueVerts = UniqueVerts.Num();
64   Цикл — for (int32 UniqueVertIndex = 0; UniqueVertIndex < NumUniqueVerts; ++UniqueVertIndex)
66     Объявляет — FVector& UniqueVert = UniqueVerts[UniqueVertIndex];
68     Если ((UniqueVert - (FVector)SourceVert.Position).SizeSquared() <= ThreshSq)
71       Записывает в bUnique значение false
72       Записывает в RemapIndex значение UniqueVertIndex
74       Выходит из ближайшего цикла или switch — break;
78   Если (bUnique)
81     Вызывает UniqueVerts.Add((FVector)SourceVert.Position)
82     Вызывает OriginalIndexes.Add(VertIndex)
83     Записывает в OriginalToMerged[VertIndex] значение VertIndex
85   Иначе
87     Записывает в OriginalToMerged[VertIndex] значение OriginalIndexes[RemapIndex]
91 Вызывает TriIDs.SetNum(NumTriangles)
92 Цикл — for (int32 Tri = 0; Tri < NumTriangles; ++Tri)
94   Записывает в TriIDs[Tri] значение Tri
```

<a id="sym-115968"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumTris

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 98 · function

```
int32 UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumTris() const
```

Возвращает результат TriIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TriIDs.Num()
```

<a id="sym-115969"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumVerts

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 103 · function

```
int32 UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumVerts() const
```

Возвращает результат OriginalIndexes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает OriginalIndexes.Num()
```

<a id="sym-115970"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumUVLayers

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 108 · function

```
int32 UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumUVLayers() const
```

AST · строки 108–111

```
110 Возвращает MAX_TEXCOORDS
```

<a id="sym-115971"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetVertIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 114 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetVertIDs() const
```

Границы Ctags · строки 114–117

```
116 Возвращает OriginalIndexes
```

<a id="sym-115972"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetPosition

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 119 · function

```
const FVector3d UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetPosition(const VertIDType VtxID) const
```

AST · строки 119–122

```
121 Возвращает (FVector3d)SourceSection.SoftVertices[VtxID].Position
```

<a id="sym-115973"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTriIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 125 · function

```
const TArray<int32> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTriIDs() const
```

Границы Ctags · строки 125–128

```
127 Возвращает TriIDs
```

<a id="sym-115974"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTri

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 131 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTri(const TriIDType TriID,VertIDType & VID0,VertIDType & VID1,VertIDType & VID2) const
```

AST · строки 131–141

```
133 Если (TriID >= 0 && TriID < (int32)SourceSection.NumTriangles)
135   Записывает в VID0 значение OriginalToMerged[IndexBuffer[3 * TriID + 0] - SourceSection.BaseVertexIndex]
136   Записывает в VID1 значение OriginalToMerged[IndexBuffer[3 * TriID + 1] - SourceSection.BaseVertexIndex]
137   Записывает в VID2 значение OriginalToMerged[IndexBuffer[3 * TriID + 2] - SourceSection.BaseVertexIndex]
138   Возвращает true
140 Возвращает false
```

<a id="sym-115975"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasNormals

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 143 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasNormals() const
```

AST · строки 143–146

```
145 Возвращает bHasNormals
```

<a id="sym-115976"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasTangents

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 148 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasTangents() const
```

AST · строки 148–151

```
150 Возвращает bHasTangents
```

<a id="sym-115977"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasBiTangents

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 153 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasBiTangents() const
```

AST · строки 153–156

```
155 Возвращает bHasBiTangents
```

<a id="sym-115978"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasColors

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 158 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::HasColors() const
```

AST · строки 158–161

```
160 Возвращает bHasColors
```

<a id="sym-115979"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 164 · function

```
void UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeIDs(const TriIDType & TriID,WedgeIDType & WID0,WedgeIDType & WID1,WedgeIDType & WID2) const
```

AST · строки 164–169

```
166 Записывает в WID0 значение IndexBuffer[3 * TriID + 0] - SourceSection.BaseVertexIndex
167 Записывает в WID1 значение IndexBuffer[3 * TriID + 1] - SourceSection.BaseVertexIndex
168 Записывает в WID2 значение IndexBuffer[3 * TriID + 2] - SourceSection.BaseVertexIndex
```

<a id="sym-115980"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeUV

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 173 · function

```
FVector2f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeUV(int32 UVLayerIndex,WedgeIDType WID) const
```

AST · строки 173–177

```
175 Вызывает check(UVLayerIndex < MAX_TEXCOORDS)
176 Возвращает SourceSection.SoftVertices[WID].UVs[UVLayerIndex]
```

<a id="sym-115981"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeNormal

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 179 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeNormal(WedgeIDType WID) const
```

AST · строки 179–182

```
181 Возвращает SourceSection.SoftVertices[WID].TangentZ
```

<a id="sym-115982"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeTangent

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 184 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeTangent(WedgeIDType WID) const
```

AST · строки 184–187

```
186 Возвращает SourceSection.SoftVertices[WID].TangentX
```

<a id="sym-115983"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeBiTangent

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 189 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeBiTangent(WedgeIDType WID) const
```

AST · строки 189–192

```
191 Возвращает SourceSection.SoftVertices[WID].TangentY
```

<a id="sym-115984"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeColor

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 194 · function

```
FVector4f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetWedgeColor(WedgeIDType WID) const
```

Возвращает результат FLinearColor с аргументами SourceSection.SoftVertices[WID].Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FLinearColor(SourceSection.SoftVertices[WID].Color)
```

<a id="sym-115985"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetUVIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 203 · function

```
const TArray<UVIDType> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetUVIDs(int32 LayerID) const
```

Границы Ctags · строки 203–206

```
205 Возвращает EmptyArray
```

<a id="sym-115986"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetUV

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 208 · function

```
FVector2f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetUV(int32 LayerID,UVIDType UVID) const
```

AST · строки 208–212

```
210 Вызывает check(false)
211 Возвращает FVector2f()
```

<a id="sym-115987"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetUVTri

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 214 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetUVTri(int32 LayerID,const TriIDType & TID,UVIDType & ID0,UVIDType & ID1,UVIDType & ID2) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–217

```
216 Возвращает false
```

<a id="sym-115988"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetNormalIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 219 · function

```
const TArray<NormalIDType> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetNormalIDs() const
```

Границы Ctags · строки 219–229

```
221 Если (bHasNormals)
223   Возвращает OriginalIndexes
225 Иначе
227   Возвращает EmptyArray
```

<a id="sym-115989"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetNormal

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 231 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetNormal(NormalIDType ID) const
```

AST · строки 231–235

```
233 Вызывает check(bHasNormals)
234 Возвращает SourceSection.SoftVertices[ID].TangentZ
```

<a id="sym-115990"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetNormalTri

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 237 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetNormalTri(const TriIDType & TriID,NormalIDType & NID0,NormalIDType & NID1,NormalIDType & NID2) const
```

AST · строки 237–244

```
239 Если (bHasNormals)
241   Возвращает GetTri(TriID, NID0, NID1, NID2)
243 Возвращает false
```

<a id="sym-115991"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTangentIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 246 · function

```
const TArray<NormalIDType> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTangentIDs() const
```

Границы Ctags · строки 246–249

```
248 Возвращает EmptyArray
```

<a id="sym-115992"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTangent

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 251 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTangent(NormalIDType ID) const
```

AST · строки 251–255

```
253 Вызывает check(false)
254 Возвращает FVector3f()
```

<a id="sym-115993"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTangentTri

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 257 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetTangentTri(const TriIDType & TID,NormalIDType & NID0,NormalIDType & NID1,NormalIDType & NID2) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 257–260

```
259 Возвращает false
```

<a id="sym-115994"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetBiTangentIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 262 · function

```
const TArray<NormalIDType> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetBiTangentIDs() const
```

Границы Ctags · строки 262–265

```
264 Возвращает EmptyArray
```

<a id="sym-115995"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetBiTangent

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 267 · function

```
FVector3f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetBiTangent(NormalIDType ID) const
```

AST · строки 267–271

```
269 Вызывает check(false)
270 Возвращает FVector3f()
```

<a id="sym-115996"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetBiTangentTri

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 273 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetBiTangentTri(const TriIDType & TID,NormalIDType & NID0,NormalIDType & NID1,NormalIDType & NID2) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–276

```
275 Возвращает false
```

<a id="sym-115997"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetColorIDs

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 278 · function

```
const TArray<ColorIDType> & UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetColorIDs() const
```

Границы Ctags · строки 278–281

```
280 Возвращает EmptyArray
```

<a id="sym-115998"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetColor

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 283 · function

```
FVector4f UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetColor(ColorIDType ID) const
```

AST · строки 283–287

```
285 Вызывает check(false)
286 Возвращает FVector4f()
```

<a id="sym-115999"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetColorTri

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 289 · function

```
bool UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::GetColorTri(const TriIDType & TID,ColorIDType & NID0,ColorIDType & NID1,ColorIDType & NID2) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–292

```
291 Возвращает false
```

<a id="sym-116000"></a>

## UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumWeightMapLayers

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/Private/ChaosClothAsset/ClothDataflowTools.cpp, строка 295 · function

```
int32 UE::Chaos::ClothAsset::Private::FSkelMeshSectionWrapper::NumWeightMapLayers() const
```

AST · строки 295–298

```
297 Возвращает 0
```

