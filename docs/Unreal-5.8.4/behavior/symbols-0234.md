# Записи 233001–234000

[По модулям](README.md) · [Предыдущий том](symbols-0233.md) · [Следующий том](symbols-0235.md)

<a id="sym-233001"></a>

## UDynamicWindSkeletalData::PostEditChangeProperty

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 110 · prototype

```
void UDynamicWindSkeletalData::PostEditChangeProperty(FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0233.md#sym-232968)

<a id="sym-233002"></a>

## UDynamicWindSubsystem::ShouldCreateSubsystem

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 23 · prototype

```
bool UDynamicWindSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232969)

<a id="sym-233003"></a>

## UDynamicWindSubsystem::PostInitialize

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 25 · prototype

```
void UDynamicWindSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0233.md#sym-232970)

<a id="sym-233004"></a>

## UDynamicWindSubsystem::PreDeinitialize

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 26 · prototype

```
void UDynamicWindSubsystem::PreDeinitialize()
```

[Разбор связанной реализации](symbols-0233.md#sym-232973)

<a id="sym-233005"></a>

## UDynamicWindSubsystem::GetBlendedWindAmplitude

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 30 · prototype

```
float UDynamicWindSubsystem::GetBlendedWindAmplitude() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232974)

<a id="sym-233006"></a>

## UDynamicWindSubsystem::UpdateWindParameters

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 33 · prototype

```
void UDynamicWindSubsystem::UpdateWindParameters(const FDynamicWindParameters & Parameters)
```

[Разбор связанной реализации](symbols-0233.md#sym-232975)

<a id="sym-233007"></a>

## UDynamicWindSubsystem::CreateTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 36 · prototype

```
void UDynamicWindSubsystem::CreateTransformProvider(UWorld & World)
```

[Разбор связанной реализации](symbols-0233.md#sym-232977)

<a id="sym-233008"></a>

## UDynamicWindSubsystem::ReleaseTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSubsystem.h, строка 37 · prototype

```
void UDynamicWindSubsystem::ReleaseTransformProvider()
```

[Разбор связанной реализации](symbols-0233.md#sym-232979)

<a id="sym-233009"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindBlueprintLibrary.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDynamicWindBlueprintLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-233010"></a>

## UDynamicWindBlueprintLibrary::ConvertPivotPainterTreeToSkeletalMesh

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindBlueprintLibrary.cpp, строка 27 · function

```
bool UDynamicWindBlueprintLibrary::ConvertPivotPainterTreeToSkeletalMesh(const UStaticMesh * TreeStaticMesh,UTexture2D * TreePivotPosTexture,int32 TreePivotUVIndex,USkeletalMesh * TargetSkeletalMesh,USkeleton * TargetSkeleton)
```

AST · строки 27–335

```
35 Если (!TreeStaticMesh)
37   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "No static mesh given")
38   Возвращает false
40 Если (!TreePivotPosTexture)
42   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "No pivot pos texture given")
43   Возвращает false
45 Если (!TargetSkeletalMesh)
47   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "No target skeletal mesh given")
48   Возвращает false
50 Если (!TargetSkeleton)
52   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "No target skeleton given")
53   Возвращает false
55 Если (TargetSkeletalMesh->GetLODNum() != 0 || TargetSkeletalMesh->GetSkeleton() || TargetSkeletalMesh->GetRefSkeleton().GetNum() != 0)
57   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "Target skeletal mesh is not empty")
58   Возвращает false
60 Если (TargetSkeleton->GetReferenceSkeleton().GetNum() != 0)
62   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "Target skeleton is not empty")
63   Возвращает false
68 Объявляет — FMeshDescription MeshDescription;
69 Если (!TreeStaticMesh->CloneHiResMeshDescription(MeshDescription))
71   Если (!TreeStaticMesh->CloneMeshDescription(0, MeshDescription))
73     Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "No valid geometry found on tree mesh")
74     Возвращает false
78 Объявляет — FSkeletalMeshAttributes MeshAttributes(MeshDescription);
80 Объявляет — constexpr bool bKeepExistingAttributes = true;
81 Вызывает MeshAttributes.Register(bKeepExistingAttributes)
83 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> UVCoords = MeshAttributes.GetVertexInstanceUVs();
85 Если (TreePivotUVIndex < 0 || TreePivotUVIndex >= UVCoords.GetNumChannels())
87   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "Invalid Pivot UV layer %d (Max layers: %d)", TreePivotUVIndex, UVCoords.GetNumChannels())
90 Объявляет — FImage PivotImage;
91 Вызывает TreePivotPosTexture->Source.GetMipImage(PivotImage, 0)
94 Операция — struct FPivot { FVector3f Pos; int32 Parent = INDEX_NONE; int32 BoneIndex = INDEX_NONE; bool bHasChildren = false; FName BoneName; }
103 Объявляет — TArray<FTriangleID> InvalidTriangleIDs;
104 Объявляет — TMap<int32, FPivot> Pivots;
105 Объявляет — TMap<FVector2f, int32> UVToPivot;
106 Перебор — for (FTriangleID TriangleID: MeshDescription.Triangles().GetElementIDs())
108   Объявляет — TArrayView<const FVertexInstanceID> Corners = MeshDescription.GetTriangleVertexInstances(TriangleID);
109   Цикл — for (int32 Index = 0; Index < Corners.Num(); Index++)
111     Объявляет — FVector2f UV = UVCoords.Get(Corners[Index], TreePivotUVIndex);
114     Если (UV.X >= 0.0f && UV.X < 1.0f && UV.Y >= 0.0f && UV.Y < 1.0f)
116       Объявляет — FInt32Vector2 Pixel;
117       Записывает в Pixel.X значение UV.X * PivotImage.SizeX
118       Записывает в Pixel.Y значение UV.Y * PivotImage.SizeY
120       Объявляет — const int32 PivotIndex = Pixel.X + Pixel.Y * PivotImage.SizeX;
121       Вызывает Pivots.Add(PivotIndex, {})
122       Вызывает UVToPivot.Add(UV, PivotIndex)
124     Иначе
126       Вызывает Pivots.Add(0, {})
127       Вызывает UVToPivot.Add(UV, 0)
133 Объявляет — TArray<int32> PivotOrder;
135 Перебор — for (TPair<int32, FPivot>& Item: Pivots)
137   Объявляет — const int32 PivotIndex = Item.Key;
138   Объявляет — FPivot& Pivot = Item.Value;
140   Вызывает PivotOrder.Add(PivotIndex)
143   Если (PivotIndex == 0)
145     Записывает в Pivot.Parent значение INDEX_NONE
146     Записывает в Pivot.Pos значение FVector3f::ZeroVector
148   Иначе
150     Объявляет — const int32 X = PivotIndex % PivotImage.SizeX;
151     Объявляет — const int32 Y = PivotIndex / PivotImage.SizeX;
153     Объявляет — FLinearColor C = PivotImage.GetOnePixelLinear(X, Y);
155     Объявляет — const uint32 FloatBits = *reinterpret_cast<uint32*>(&C.A);
156     Объявляет — const uint32 Sign = ((FloatBits>>16)&0x8000);
157     Объявляет — const uint32 Exponent = ((static_cast<const int32>((FloatBits >> 23) & 0xff)-127+15) << 10);
158     Объявляет — const uint32 Mantissa = ((FloatBits>>13)&0x3ff);
159     Объявляет — const uint32 Bits = (Sign | Exponent | Mantissa);
160     Объявляет — const uint32 ParentIndex = Bits - 1024;
162     Записывает в Pivot.Pos значение FVector3f(C.R, C.G, C.B)
163     Записывает в Pivot.Parent значение ParentIndex == PivotIndex ? 0 : ParentIndex
168 Если (!Pivots.Contains(0))
170   Объявляет — FPivot RootPivot;
171   Записывает в RootPivot.Parent значение INDEX_NONE
172   Записывает в RootPivot.Pos значение FVector3f::ZeroVector
173   Вызывает Pivots.Add(0, RootPivot)
174   Вызывает PivotOrder.Add(0)
178 Перебор — for (TPair<int32, FPivot>& Item: Pivots)
180   Объявляет — const int32 ParentIndex = Item.Value.Parent;
181   Если (Pivots.Contains(ParentIndex))
183     Записывает в Pivots[ParentIndex].bHasChildren значение true
187 Вызывает PivotOrder.Sort([Pivots](const int32 IndexA, const int32 IndexB) { return Pivots[IndexA].Parent < Pivots[IndexB].Parent; })
193 Объявляет — int32 LeafId = 0, BranchId = 0, TrunkId = 0;
194 Перебор — for (const int32 PivotIndex: PivotOrder)
196   Объявляет — FPivot& Pivot = Pivots[PivotIndex];
198   Если (Pivot.Parent == INDEX_NONE)
200     Записывает в Pivot.BoneName значение FName("Root")
202   Иначе
202     Если (Pivot.Parent == 0)
204       Записывает в Pivot.BoneName значение FName("Trunk", TrunkId++)
206     Иначе
206       Если (Pivot.bHasChildren)
208         Записывает в Pivot.BoneName значение FName("Branch", BranchId++)
210       Иначе
212         Записывает в Pivot.BoneName значение FName("Leaf", LeafId++)
215   Объявляет — int32 ParentIndex = Pivot.Parent;
216   Цикл с условием — while (ParentIndex != INDEX_NONE)
218     Обновляет Pivot.Pos операцией -= с Pivots[ParentIndex].Pos
219     Записывает в ParentIndex значение Pivots[ParentIndex].Parent
226 Объявляет — FReferenceSkeletonModifier SkeletonModifier(TargetSkeleton);
228 Перебор — for (const int32 PivotIndex: PivotOrder)
230   Объявляет — FPivot& Pivot = Pivots[PivotIndex];
232   Объявляет — FMeshBoneInfo BoneInfo;
233   Записывает в BoneInfo.Name значение Pivot.BoneName
234   Записывает в BoneInfo.ExportName значение Pivot.BoneName.ToString()
235   Если (Pivot.Parent != INDEX_NONE)
237     Записывает в BoneInfo.ParentIndex значение Pivots[Pivot.Parent].BoneIndex
240   Объявляет — FTransform BonePose(FVector3d(Pivot.Pos));
242   Вызывает SkeletonModifier.Add(BoneInfo, BonePose)
243   Записывает в Pivot.BoneIndex значение SkeletonModifier.FindBoneIndex(Pivot.BoneName)
249 Объявляет — FSkinWeightsVertexAttributesRef SkinWeights = MeshAttributes.GetVertexSkinWeights();
250 Объявляет — TMap<FBoneIndexType, int32> BoneIndexCounts;
251 Перебор — for (FVertexID VertexID: MeshDescription.Vertices().GetElementIDs())
253   Вызывает BoneIndexCounts.Reset()
254   Перебор — for (FVertexInstanceID VertexInstanceID: MeshDescription.GetVertexVertexInstanceIDs(VertexID))
256     Объявляет — FVector2f UV = UVCoords.Get(VertexInstanceID, TreePivotUVIndex);
257     Объявляет — const int32 PivotIndex = UVToPivot[UV];
258     Объявляет — const FBoneIndexType BoneIndex = Pivots[PivotIndex].BoneIndex;
260     Если (BoneIndexCounts.Contains(BoneIndex))
262       Операция — BoneIndexCounts[BoneIndex]++
264     Иначе
266       Вызывает BoneIndexCounts.Add(BoneIndex, 1)
270   Объявляет — FBoneIndexType BoneIndexes[3];
271   Объявляет — float BoneWeights[3];
273   Объявляет — int32 Index = 0;
274   Перебор — for (const TTuple<FBoneIndexType, int32>& Item: BoneIndexCounts)
276     Записывает в BoneIndexes[Index] значение Item.Key
277     Записывает в BoneWeights[Index] значение Item.Value / 3.0f
278     Операция — Index++
281   Вызывает SkinWeights.Set(VertexID, UE::AnimationCore::FBoneWeights::Create(BoneIndexes, BoneWeights, BoneIndexCounts.Num()))
284 Объявляет — FElementIDRemappings Remappings;
285 Вызывает MeshDescription.Compact(Remappings)
289 Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshChange(TargetSkeletalMesh);
291 Вызывает TargetSkeletalMesh->PreEditChange( nullptr )
292 Вызывает TargetSkeletalMesh->SetRefSkeleton(TargetSkeleton->GetReferenceSkeleton())
293 Вызывает TargetSkeletalMesh->CalculateInvRefMatrices()
295 Вызывает TargetSkeletalMesh->SetNaniteSettings(TreeStaticMesh->GetNaniteSettings())
297 Объявляет — FSkeletalMeshModel* ImportedModels = TargetSkeletalMesh->GetImportedModel();
298 Вызывает ImportedModels->LODModels.Add(new FSkeletalMeshLODModel)
300 Объявляет — FSkeletalMeshLODInfo& LODInfo = TargetSkeletalMesh->AddLODInfo();
303 Записывает в LODInfo.ReductionSettings.NumOfTrianglesPercentage значение 1.0f
304 Записывает в LODInfo.ReductionSettings.MaxNumOfTriangles значение MAX_uint32
305 Записывает в LODInfo.ReductionSettings.MaxNumOfTrianglesPercentage значение MAX_uint32
306 Записывает в LODInfo.ReductionSettings.NumOfVertPercentage значение 1.0f
307 Записывает в LODInfo.ReductionSettings.MaxNumOfVerts значение MAX_uint32
308 Записывает в LODInfo.ReductionSettings.MaxNumOfVertsPercentage значение MAX_uint32
309 Записывает в LODInfo.ReductionSettings.MaxDeviationPercentage значение 0.0f
311 Вызывает TargetSkeletalMesh->CreateMeshDescription(0, MoveTemp(MeshDescription))
312 Вызывает TargetSkeletalMesh->CommitMeshDescription(0)
315 Объявляет — TArray<FSkeletalMaterial> Materials;
316 Перебор — for (const FStaticMaterial& StaticMaterial: TreeStaticMesh->GetStaticMaterials())
318   Объявляет — FSkeletalMaterial Material( StaticMaterial.MaterialInterface, StaticMaterial.MaterialSlotName);
322   Вызывает Materials.Add(Material)
325 Вызывает TargetSkeletalMesh->SetMaterials(Materials)
327 Вызывает TargetSkeletalMesh->SetPositiveBoundsExtension(TreeStaticMesh->GetPositiveBoundsExtension())
328 Вызывает TargetSkeletalMesh->SetNegativeBoundsExtension(TreeStaticMesh->GetNegativeBoundsExtension())
331 Вызывает TargetSkeletalMesh->SetSkeleton(TargetSkeleton)
332 Вызывает TargetSkeleton->MergeAllBonesToBoneTree(TargetSkeletalMesh)
333 Вызывает TargetSkeleton->SetPreviewMesh(TargetSkeletalMesh)
334 Возвращает true
```

<a id="sym-233011"></a>

## UDynamicWindBlueprintLibrary::ConvertPivotPainterTreeToSkeletalMesh::__anon2aeef8020102

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindBlueprintLibrary.cpp, строка 188 · function

```
UDynamicWindBlueprintLibrary::ConvertPivotPainterTreeToSkeletalMesh::__anon2aeef8020102(const int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [Pivots]
189 Возвращает Pivots[IndexA].Parent < Pivots[IndexB].Parent
```

<a id="sym-233012"></a>

## UDynamicWindBlueprintLibrary::ImportDynamicWindSkeletalDataFromFile

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindBlueprintLibrary.cpp, строка 337 · function

```
bool UDynamicWindBlueprintLibrary::ImportDynamicWindSkeletalDataFromFile(USkeletalMesh * TargetSkeletalMesh)
```

AST · строки 337–384

```
339 Если (TargetSkeletalMesh == nullptr)
341   Возвращает false
344 Объявляет — FString DefaultDirectory;
345 Если (auto AssetImportData = TargetSkeletalMesh->GetAssetImportData())
347   Записывает в DefaultDirectory значение FPaths::GetPath(AssetImportData->GetFirstFilename())
349 Иначе
351   Записывает в DefaultDirectory значение FPaths::ProjectContentDir()
354 Объявляет — TArray<FString> FileNames;
355 Если (FDesktopPlatformModule::Get()->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), TEXT("Import Dynamic Wind JSON"), DefaultDirectory, TEXT(""), TEXT("JSON File (*.json)|*.json"), EFileDialogFlags::None, FileNames))
364   Объявляет — FString JsonString;
365   Если (FFileHelper::LoadFileToString(JsonString, *FileNames[0]))
367     Объявляет — FDynamicWindSkeletalImportData ImportData;
368     Если (FJsonObjectConverter::JsonObjectStringToUStruct(JsonString, &ImportData))
370       Если (DynamicWind::ImportSkeletalData(*TargetSkeletalMesh, ImportData))
372         Возвращает true
377   Вызывает UE_LOGF(LogDynamicWindBlueprintLibrary, Error, "ImportDynamicWindSkeletalDataFromFile: Failed to load dynamic wind skeletal data from %ls for SkeletalMesh %ls.", *FileNames[0], *TargetSkeletalMesh->GetFullName() )
383 Возвращает false
```

<a id="sym-233013"></a>

## UDynamicWindBlueprintLibrary::ConvertPivotPainterTreeToSkeletalMesh

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindBlueprintLibrary.h, строка 19 · prototype

```
bool UDynamicWindBlueprintLibrary::ConvertPivotPainterTreeToSkeletalMesh(const UStaticMesh * TreeStaticMesh,UTexture2D * TreePivotPosTexture,int32 TreePivotUVIndex,USkeletalMesh * TargetSkeletalMesh,USkeleton * TargetSkeleton)
```

[Разбор связанной реализации](symbols-0234.md#sym-233010)

<a id="sym-233014"></a>

## UDynamicWindBlueprintLibrary::ImportDynamicWindSkeletalDataFromFile

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindBlueprintLibrary.h, строка 28 · prototype

```
bool UDynamicWindBlueprintLibrary::ImportDynamicWindSkeletalDataFromFile(USkeletalMesh * TargetSkeletalMesh)
```

[Разбор связанной реализации](symbols-0234.md#sym-233012)

<a id="sym-233015"></a>

## FDynamicWindEditorModule::StartupModule

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.cpp, строка 9 · function

```
void FDynamicWindEditorModule::StartupModule()
```

AST · строки 9–16

```
14 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
```

<a id="sym-233016"></a>

## FDynamicWindEditorModule::ShutdownModule

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.cpp, строка 18 · function

```
void FDynamicWindEditorModule::ShutdownModule()
```

AST · строки 18–22

```
20 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
```

<a id="sym-233017"></a>

## FDynamicWindEditorModule::GetModule

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.cpp, строка 24 · function

```
FDynamicWindEditorModule & FDynamicWindEditorModule::GetModule()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FName ModuleName = "DynamicWindEditor";
27 Возвращает FModuleManager::LoadModuleChecked<FDynamicWindEditorModule>(ModuleName)
```

<a id="sym-233018"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FDynamicWindEditorModule,DynamicWindEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-233019"></a>

## FDynamicWindEditorModule::StartupModule

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.h, строка 15 · prototype

```
void FDynamicWindEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0234.md#sym-233015)

<a id="sym-233020"></a>

## FDynamicWindEditorModule::ShutdownModule

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.h, строка 16 · prototype

```
void FDynamicWindEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0234.md#sym-233016)

<a id="sym-233021"></a>

## FDynamicWindEditorModule::GetModule

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindEditorModule.h, строка 18 · prototype

```
FDynamicWindEditorModule & FDynamicWindEditorModule::GetModule()
```

[Разбор связанной реализации](symbols-0234.md#sym-233017)

<a id="sym-233022"></a>

## UDynamicWindDataFactory::UDynamicWindDataFactory

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindFactory.cpp, строка 6 · function

```
UDynamicWindDataFactory::UDynamicWindDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–11

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в SupportedClass значение UDynamicWindData::StaticClass()
10 Записывает в ProviderDataClass значение UDynamicWindData::StaticClass()
```

<a id="sym-233023"></a>

## UDynamicWindDataFactory::ConfigureProperties

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindFactory.cpp, строка 13 · function

```
bool UDynamicWindDataFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–16

```
15 Возвращает true
```

<a id="sym-233024"></a>

## DynamicWind::ImportSkeletalData

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindImportData.cpp, строка 9 · function

```
UDynamicWindSkeletalData * DynamicWind::ImportSkeletalData(USkeletalMesh & TargetSkeletalMesh,const FDynamicWindSkeletalImportData & ImportData)
```

AST · строки 9–143

```
14 Объявляет — const FReferenceSkeleton& SkeletonRef = TargetSkeletalMesh.GetRefSkeleton();
15 Объявляет — const TArray<FMeshBoneInfo>& MeshBoneInfos = SkeletonRef.GetRawRefBoneInfo();
17 Операция — struct FBoneInfo { int32 ID = INDEX_NONE; int32 ParentID = INDEX_NONE; FName Name = NAME_None; int32 SimulationGroupIndex = -1; FVector3f Start = FVector3f::Zero(); FVector3f End = FVector3f::Zero(); }
29 Объявляет — int32 MaxSimulationGroupIndex = -1;
30 Объявляет — TArray<FBoneInfo> BoneInfos;
31 Вызывает BoneInfos.Reserve(MeshBoneInfos.Num())
32 Перебор — for (auto Bone : MeshBoneInfos)
34   Объявляет — int Index = SkeletonRef.FindRawBoneIndex(Bone.Name);
36   Если (Index != INDEX_NONE)
38     Объявляет — FBoneInfo NewBone;
39     Записывает в NewBone.ID значение Index
40     Записывает в NewBone.ParentID значение Bone.ParentIndex
41     Записывает в NewBone.Name значение Bone.Name
43     Объявляет — int JointIndex = ImportData.Joints.IndexOfByPredicate( [BoneName=Bone.Name] (const FDynamicWindJointImportData& Joint) { return Joint.JointName == BoneName; } );
50     Если (JointIndex != INDEX_NONE)
52       Объявляет — const FDynamicWindJointImportData& Joint = ImportData.Joints[JointIndex];
53       Записывает в NewBone.SimulationGroupIndex значение Joint.SimulationGroupIndex
55       Записывает в MaxSimulationGroupIndex значение FMath::Max(MaxSimulationGroupIndex, NewBone.SimulationGroupIndex)
58     Объявляет — const auto& RawRefBonePose = SkeletonRef.GetRawRefBonePose();
59     Записывает в NewBone.Start значение RawRefBonePose.IsValidIndex(Bone.ParentIndex) ? FVector3f(RawRefBonePose[Bone.ParentIndex].GetLocation()) : FVector3f::Zero()
61     Записывает в NewBone.End значение FVector3f(RawRefBonePose[Index].GetLocation())
63     Вызывает BoneInfos.Add(NewBone)
67 Объявляет — auto AssetUserData = TargetSkeletalMesh.GetAssetUserData<UDynamicWindSkeletalData>();
68 Если (AssetUserData == nullptr)
70   Записывает в AssetUserData значение NewObject<UDynamicWindSkeletalData>(&TargetSkeletalMesh)
71   Вызывает TargetSkeletalMesh.AddAssetUserData(AssetUserData)
73 Иначе
76   Вызывает AssetUserData->SimulationGroups.Reset()
77   Вызывает AssetUserData->SimulationGroupBones.Reset()
78   Вызывает AssetUserData->BoneChains.Reset()
79   Вызывает AssetUserData->ExtraBonesData.Reset()
82 Записывает в AssetUserData->bIsEnabled значение true
83 Записывает в AssetUserData->bIsGroundCover значение ImportData.bIsGroundCover
84 Записывает в AssetUserData->GustAttenuation значение ImportData.GustAttenuation
85 Записывает в AssetUserData->SimulationGroups значение ImportData.SimulationGroups
89 Объявляет — TMap<int32, TSet<int32>> SimulationGroupBones;
90 Цикл с условием — while (AssetUserData->SimulationGroups.Num() < MaxSimulationGroupIndex + 1)
92   Вызывает AssetUserData->SimulationGroups.Add({ .Influence = 1.0f })
97 Перебор — for (const auto& BoneInfo : BoneInfos)
99   Если (BoneInfo.SimulationGroupIndex < 0)
101     Переходит к следующей итерации — continue;
104   Вызывает SimulationGroupBones.FindOrAdd(BoneInfo.SimulationGroupIndex).Add(BoneInfo.ID)
107   Объявляет — FDynamicWindExtraBoneData ExtraBoneData { .BoneChainOriginBoneIndex = BoneInfo.ID };
111   Объявляет — int32 CurrentParent = BoneInfo.ParentID;
112   Цикл с условием — while (CurrentParent != INDEX_NONE)
114     Если (BoneInfos[CurrentParent].SimulationGroupIndex != BoneInfo.SimulationGroupIndex)
116       Выходит из ближайшего цикла или switch — break;
119     Записывает в ExtraBoneData.BoneChainOriginBoneIndex значение BoneInfos[CurrentParent].ID
120     Операция — ExtraBoneData.IndexInBoneChain++
122     Записывает в CurrentParent значение BoneInfos[CurrentParent].ParentID
125   Объявляет — auto& ChainInfo = AssetUserData->BoneChains.FindOrAdd(ExtraBoneData.BoneChainOriginBoneIndex);
126   Операция — ChainInfo.NumBones++
127   Обновляет ChainInfo.ChainLength операцией += с FVector3f::Distance(BoneInfo.Start, BoneInfo.End)
128   Вызывает AssetUserData->ExtraBonesData.Emplace(BoneInfo.ID, ExtraBoneData)
131 Перебор — for (auto& [SimulationGroupIndex, BoneIndices] : SimulationGroupBones)
133   Вызывает AssetUserData->SimulationGroupBones.Add({ SimulationGroupIndex, MoveTemp(BoneIndices) })
136 Вызывает AssetUserData->RecalculateSkeletalDataHash()
138 Вызывает TargetSkeletalMesh.MarkPackageDirty()
139 Вызывает TargetSkeletalMesh.PostEditChange()
140 Вызывает TargetSkeletalMesh.Modify()
142 Возвращает AssetUserData
```

<a id="sym-233025"></a>

## DynamicWind::ImportSkeletalData::__anonecab1e2d0102

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Private/DynamicWindImportData.cpp, строка 45 · function

```
DynamicWind::ImportSkeletalData::__anonecab1e2d0102(const FDynamicWindJointImportData& Joint)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [BoneName=Bone.Name]
46 Возвращает Joint.JointName == BoneName
```

<a id="sym-233026"></a>

## UDynamicWindDataFactory::ConfigureProperties

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Public/DynamicWindFactory.h, строка 16 · prototype

```
bool UDynamicWindDataFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0234.md#sym-233023)

<a id="sym-233027"></a>

## UDynamicWindDataFactory::ShouldShowInNewMenu

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Public/DynamicWindFactory.h, строка 17 · function

```
bool UDynamicWindDataFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-233028"></a>

## FDynamicWindJointImportData::GENERATED_USTRUCT_BODY

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Public/DynamicWindImportData.h, строка 14 · prototype

```
FDynamicWindJointImportData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-233029"></a>

## FDynamicWindSkeletalImportData::GENERATED_USTRUCT_BODY

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Public/DynamicWindImportData.h, строка 26 · prototype

```
FDynamicWindSkeletalImportData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-233030"></a>

## DynamicWind::ImportSkeletalData

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/Public/DynamicWindImportData.h, строка 45 · prototype

```
UDynamicWindSkeletalData * DynamicWind::ImportSkeletalData(USkeletalMesh & TargetSkeletalMesh,const FDynamicWindSkeletalImportData & ImportData)
```

[Разбор связанной реализации](symbols-0234.md#sym-233024)

Комментарий исходника

```
Attempts to create dynamic wind asset user data for a skeletal mesh with the given import data
```

<a id="sym-233031"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::FCollection

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 39 · prototype

```
UE::Editor::DataStorage::FCommandBuffer::FCollection::FCollection()
```

[Разбор связанной реализации](symbols-0234.md#sym-233074)

<a id="sym-233032"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 43 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand()
```

[Разбор связанной реализации](symbols-0234.md#sym-233075)

Комментарий исходника

```
Adds a new command at the end of the command collection.
```

<a id="sym-233033"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 46 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand(T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233076)

Комментарий исходника

```
Adds a new command at the end of the command collection.
```

<a id="sym-233034"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 53 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand(int32 Index)
```

[Разбор связанной реализации](symbols-0234.md#sym-233077)

Комментарий исходника

```
Replaces the command at the given index. Prefer this over directly replacing the command variant to make sure tracking
in the buffer remains consistent.
```

<a id="sym-233035"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 59 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand(int32 Index,T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233078)

Комментарий исходника

```
Replaces the command at the given index. Prefer this over directly replacing the command variant to make sure tracking
in the buffer remains consistent.
```

<a id="sym-233036"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 63 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore(int32 Index)
```

[Разбор связанной реализации](symbols-0234.md#sym-233079)

Комментарий исходника

```
Inserts a new command before the provided index, moving the command at the given index one position up.
```

<a id="sym-233037"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 67 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore(int32 Index,T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233080)

Комментарий исходника

```
Inserts a new command before the provided index, moving the command at the given index one position up.
```

<a id="sym-233038"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::ForEach

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 73 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::ForEach(TFunctionRef<void (int32 Index,TCommandVariant & Command)> Iterator)
```

[Разбор связанной реализации](symbols-0234.md#sym-233081)

Комментарий исходника

```
Iterates over all collected commands, allowing commands to be updated.
Do not use this function to replace a command with new one as this will cause internal counters to mismatch.
```

<a id="sym-233039"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::Sort

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 77 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::Sort(TFunctionRef<bool (const TCommandVariant & Lhs,const TCommandVariant & Rhs)> Comparer)
```

Комментарий исходника

```
Sorts commands using the provided compare function.
```

<a id="sym-233040"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::Process

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 85 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::Process(TProcessor && Processor) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233083)

Комментарий исходника

```
Processes the local commands, that are retrieved after calling Collect or that still remain in the local queue. The
provided can be any object that has functions that can receive a comment. As an example
	struct FProcessor{ void operator()(const TNopCommand&) {} };
```

<a id="sym-233041"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::Reset

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 88 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::Reset()
```

[Разбор связанной реализации](symbols-0234.md#sym-233084)

Комментарий исходника

```
Resets the locally stored information, effectively clearing the command buffer until the next collect is called.
```

<a id="sym-233042"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::GetCommandCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 92 · prototype

```
uint32 UE::Editor::DataStorage::FCommandBuffer::FCollection::GetCommandCount() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233085)

Комментарий исходника

```
Returns the number of instances of a command that are locally queued.
```

<a id="sym-233043"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::GetTotalCommandCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 95 · prototype

```
uint32 UE::Editor::DataStorage::FCommandBuffer::FCollection::GetTotalCommandCount() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233086)

Комментарий исходника

```
Returns the total number of commands, excluding nop operations.
```

<a id="sym-233044"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 108 · prototype

```
UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer(FCommandBuffer::FCollection & InCommands)
```

[Разбор связанной реализации](symbols-0234.md#sym-233087)

<a id="sym-233045"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 110 · prototype

```
TCommandVariant & UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetLeft()
```

[Разбор связанной реализации](symbols-0234.md#sym-233090)

<a id="sym-233046"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 111 · prototype

```
TCommandVariant & UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233091)

<a id="sym-233047"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 119 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeft()
```

[Разбор связанной реализации](symbols-0234.md#sym-233094)

Комментарий исходника

```
Moves the left index one command to the right. If the right index is on the same command, right will also be moved one 
position to the right.
Before: 0 | L1 | R2 | 3  | 4
After:  0 | 1  | L2 | R3 | 4
```

<a id="sym-233048"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 125 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233095)

Комментарий исходника

```
Move the right index one command to the right
Before: 0 | L1 | R2 | 3  | 4
After:  0 | L1 | 2  | R3 | 4
```

<a id="sym-233049"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeftAndRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 131 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeftAndRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233096)

Комментарий исходника

```
Moves both the left and right index one command to the right
Before: 0 | L1 | 2  | R3 | 4
After:  0 | 1  | L2 | 3  | R4
```

<a id="sym-233050"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ResetRightNextToLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 137 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ResetRightNextToLeft()
```

[Разбор связанной реализации](symbols-0234.md#sym-233097)

Комментарий исходника

```
Resets the right index to be one next to the left index.
Before: 0 | L1 | 2  | 3 | R4
After:  0 | L1 | R2 | 3 | 4
```

<a id="sym-233051"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftBeforeRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 143 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftBeforeRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233098)

Комментарий исходника

```
Moves the left index to one less than the right index.
Before: L0 | 1 | 2  | R3 | 4
After:  0  | 1 | L2 | R3 | 4
```

<a id="sym-233052"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftToRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 149 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftToRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233099)

Комментарий исходника

```
Moves the left index to the right index and moves the right index one to the right.
Before: L0 | 1 | 2 | R3 | 4
After:  0  | 1 | 2 | L3 | R4
```

<a id="sym-233053"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 153 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft(T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233101)

Комментарий исходника

```
Replaces the command at the left index with a new command.
```

<a id="sym-233054"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 156 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft()
```

[Разбор связанной реализации](symbols-0234.md#sym-233102)

Комментарий исходника

```
Replaces the command at the left index with a new command.
```

<a id="sym-233055"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 159 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight(T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233103)

Комментарий исходника

```
Replaces the command at the right index with a new command.
```

<a id="sym-233056"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 162 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233104)

Комментарий исходника

```
Replaces the command at the right index with a new command.
```

<a id="sym-233057"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 170 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft(T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233105)

Комментарий исходника

```
Inserts a new command before the command at the left index.
Before: 10 | L20 | 30  | R40 | 50
After:  10 | 15  | L20 | 30  | R40 | 50
```

<a id="sym-233058"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 177 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft()
```

[Разбор связанной реализации](symbols-0234.md#sym-233106)

Комментарий исходника

```
Inserts a new command before the command at the left index.
Before: 10 | L20 | 30  | R40 | 50
After:  10 | 15  | L20 | 30  | R40 | 50
```

<a id="sym-233059"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 180 · prototype

```
FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft()
```

[Разбор связанной реализации](symbols-0234.md#sym-233107)

Комментарий исходника

```
Creates a new optimizer starting at the left of the current optimizer.
```

<a id="sym-233060"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 182 · prototype

```
FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft(IsValidCallback Callback)
```

[Разбор связанной реализации](symbols-0234.md#sym-233108)

Комментарий исходника

```
Creates a new optimizer starting at the left of the current optimizer. The provides callback is used to check range.
```

<a id="sym-233061"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 184 · prototype

```
FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight()
```

[Разбор связанной реализации](symbols-0234.md#sym-233109)

Комментарий исходника

```
Creates a new optimizer starting at the right of the current optimizer.
```

<a id="sym-233062"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 186 · prototype

```
FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight(IsValidCallback Callback)
```

[Разбор связанной реализации](symbols-0234.md#sym-233110)

Комментарий исходника

```
Creates a new optimizer starting at the right of the current optimizer. The provides callback is used to check range.
```

<a id="sym-233063"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::IsValid

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 188 · prototype

```
bool UE::Editor::DataStorage::FCommandBuffer::FOptimizer::IsValid() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233100)

<a id="sym-233064"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 191 · prototype

```
UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer(FCommandBuffer::FCollection & InCommands,int32 InLeft)
```

[Разбор связанной реализации](symbols-0234.md#sym-233088)

<a id="sym-233065"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 192 · prototype

```
UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer(FCommandBuffer::FCollection & InCommands,int32 InLeft,IsValidCallback InCallback)
```

[Разбор связанной реализации](symbols-0234.md#sym-233089)

<a id="sym-233066"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextNonNop

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 194 · prototype

```
int32 UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextNonNop(int32 Location)
```

[Разбор связанной реализации](symbols-0234.md#sym-233092)

<a id="sym-233067"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToPreviousNonNop

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 195 · prototype

```
int32 UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToPreviousNonNop(int32 Location)
```

[Разбор связанной реализации](symbols-0234.md#sym-233093)

<a id="sym-233068"></a>

## UE::Editor::DataStorage::FCommandBuffer::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 203 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::Initialize(FScratchBuffer & InScratchBuffer)
```

[Разбор связанной реализации](symbols-0234.md#sym-233112)

<a id="sym-233069"></a>

## UE::Editor::DataStorage::FCommandBuffer::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 207 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::AddCommand()
```

[Разбор связанной реализации](symbols-0234.md#sym-233113)

Комментарий исходника

```
Adds a command the command buffer in a thread-safe manner. T has to be one of the provided commands or TNopCommand.
```

<a id="sym-233070"></a>

## UE::Editor::DataStorage::FCommandBuffer::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 211 · prototype

```
void UE::Editor::DataStorage::FCommandBuffer::AddCommand(T && Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233114)

Комментарий исходника

```
Adds a command the command buffer in a thread-safe manner. T has to be one of the provided commands or TNopCommand.
```

<a id="sym-233071"></a>

## UE::Editor::DataStorage::FCommandBuffer::Collect

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 218 · prototype

```
SIZE_T UE::Editor::DataStorage::FCommandBuffer::Collect(FCollection & Storage)
```

[Разбор связанной реализации](symbols-0234.md#sym-233115)

Комментарий исходника

```
Collects commands from all thread locally for further processing. This needs to be called every frame as commands are
stored in a temporary buffer that will get cleared after the frame.
Returns the number of collected commands.
```

<a id="sym-233072"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCommandInstance::FCommandInstance

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 224 · prototype

```
UE::Editor::DataStorage::FCommandBuffer::FCommandInstance::FCommandInstance()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233073"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCommandInstance::FCommandInstance

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.h, строка 226 · prototype

```
UE::Editor::DataStorage::FCommandBuffer::FCommandInstance::FCommandInstance(TInPlaceType<U> &&,TArgs &&...Args)
```

[Разбор связанной реализации](symbols-0234.md#sym-233111)

<a id="sym-233074"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::FCollection

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 13 · function

```
UE::Editor::DataStorage::FCommandBuffer::FCollection::FCollection()
```

Передаёт управление FMemory::Memset с аргументами CommandCount, 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 13–16

```
15 Вызывает FMemory::Memset(CommandCount, 0)
```

<a id="sym-233075"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 20 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand()
```

Границы Ctags · строки 20–24

```
22 Вызывает CommandReferences.Add(ScratchBuffer->Emplace<TCommandVariant>(TInPlaceType<T>()))
23 Операция — CommandCount[TCommandVariant::template IndexOfType<T>()]++
```

<a id="sym-233076"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 28 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::AddCommand(T && Command)
```

Границы Ctags · строки 28–32

```
30 Вызывает CommandReferences.Add(ScratchBuffer->Emplace<TCommandVariant>(TInPlaceType<T>(), Forward<T>(Command)))
31 Операция — CommandCount[TCommandVariant::template IndexOfType<T>()]++
```

<a id="sym-233077"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 36 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand(int32 Index)
```

Границы Ctags · строки 36–45

```
38 Вызывает checkf(Index < CommandReferences.Num(), TEXT("Attempting to replace a command which is not in a valid position."))
40 Объявляет — TCommandVariant* OriginalCommand = CommandReferences[Index];
41 Вызывает ensureMsgf(CommandCount[OriginalCommand->GetIndex()]-- > 0, TEXT("A command is being replaced in TEDS command buffer isn't matching the expected count."))
43 Операция — CommandCount[TCommandVariant::template IndexOfType<T>()]++
44 Вызывает OriginalCommand->template Emplace<T>()
```

<a id="sym-233078"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 49 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::ReplaceCommand(int32 Index,T && Command)
```

Границы Ctags · строки 49–58

```
51 Вызывает checkf(Index < CommandReferences.Num(), TEXT("Attempting to replace a command which is not in a valid position."))
53 Объявляет — TCommandVariant* OriginalCommand = CommandReferences[Index];
54 Вызывает ensureMsgf(CommandCount[OriginalCommand->GetIndex()]-- > 0, TEXT("A command is being replaced in TEDS command buffer isn't matching the expected count."))
56 Операция — CommandCount[TCommandVariant::template IndexOfType<T>()]++
57 Вызывает OriginalCommand->template Emplace<T>(Forward<T>(Command))
```

<a id="sym-233079"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 62 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore(int32 Index)
```

Границы Ctags · строки 62–67

```
64 Объявляет — TCommandVariant* CommandStorage = ScratchBuffer->Emplace<TCommandVariant>(TInPlaceType<T>());
65 Вызывает CommandReferences.Insert(CommandStorage, Index)
66 Операция — CommandCount[TCommandVariant::template IndexOfType<T>()]++
```

<a id="sym-233080"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 71 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::InsertCommandBefore(int32 Index,T && Command)
```

Границы Ctags · строки 71–76

```
73 Объявляет — TCommandVariant* CommandStorage = ScratchBuffer->Emplace<TCommandVariant>(TInPlaceType<T>(), Forward<T>(Command));
74 Вызывает CommandReferences.Insert(CommandStorage, Index)
75 Операция — CommandCount[TCommandVariant::template IndexOfType<T>()]++
```

<a id="sym-233081"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::ForEach

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 79 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::ForEach(TFunctionRef<void (int32 Index,TCommandVariant & Command)> Iterator)
```

Границы Ctags · строки 79–86

```
82 Цикл — for (int32 Index = 0; Index < CommandReferences.Num(); ++Index)
84   Вызывает Iterator(Index, *CommandReferences[Index])
```

<a id="sym-233082"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::Sort

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 90 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::Sort(TFunctionRef<bool (const TCommandVariant &,const TCommandVariant &)> Comparer)
```

Границы Ctags · строки 90–100

```
92 Если (bStableSort)
94   Вызывает CommandReferences.StableSort(Comparer)
96 Иначе
98   Вызывает CommandReferences.Sort(Comparer)
```

<a id="sym-233083"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::Process

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 104 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::Process(TProcessor && Processor) const
```

Границы Ctags · строки 104–110

```
106 Перебор — for (TCommandVariant* Command : CommandReferences)
108   Вызывает Visit(Processor, *Command)
```

<a id="sym-233084"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::Reset

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 113 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FCollection::Reset()
```

Границы Ctags · строки 113–117

```
115 Вызывает CommandReferences.Reset()
116 Вызывает FMemory::Memset(CommandCount, 0)
```

<a id="sym-233085"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::GetCommandCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 121 · function

```
uint32 UE::Editor::DataStorage::FCommandBuffer::FCollection::GetCommandCount() const
```

Границы Ctags · строки 121–124

```
123 Возвращает CommandCount[FCommandBuffer::TCommandVariant::template IndexOfType<Command>()]
```

<a id="sym-233086"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCollection::GetTotalCommandCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 127 · function

```
uint32 UE::Editor::DataStorage::FCommandBuffer::FCollection::GetTotalCommandCount() const
```

Границы Ctags · строки 127–135

```
129 Объявляет — uint32 Result = 0;
130 Цикл — for (uint32 Index = 1; Index < sizeof...(TCommand) + 1; ++Index)
132   Обновляет Result операцией += с CommandCount[Index]
134 Возвращает Result
```

<a id="sym-233087"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 143 · function

```
UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer(FCommandBuffer::FCollection & InCommands)
```

Границы Ctags · строки 143–157

```
148 Если (!Commands.CommandReferences.IsEmpty() && Commands.CommandReferences[0]->template IsType<FNopCommand>())
150   Записывает в Left значение MoveToNextNonNop(0)
151   Записывает в Right значение MoveToNextNonNop(Left)
153 Иначе
153   Если (Commands.CommandReferences.IsValidIndex(1) && Commands.CommandReferences[1]->template IsType<FNopCommand>())
155     Записывает в Right значение MoveToNextNonNop(1)
```

<a id="sym-233088"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 160 · function

```
UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer(FCommandBuffer::FCollection & InCommands,int32 InLeft)
```

Границы Ctags · строки 160–174

```
165 Если (Commands.CommandReferences.IsValidIndex(Left) && Commands.CommandReferences[Left]->template IsType<FNopCommand>())
167   Записывает в Left значение MoveToNextNonNop(Left)
168   Записывает в Right значение MoveToNextNonNop(Left)
170 Иначе
170   Если (Commands.CommandReferences.IsValidIndex(Right) && Commands.CommandReferences[Right]->template IsType<FNopCommand>())
172     Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233089"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 177 · function

```
UE::Editor::DataStorage::FCommandBuffer::FOptimizer::FOptimizer(FCommandBuffer::FCollection & InCommands,int32 InLeft,IsValidCallback InCallback)
```

Границы Ctags · строки 177–192

```
183 Если (Commands.CommandReferences.IsValidIndex(Left) && Commands.CommandReferences[Left]->template IsType<FNopCommand>())
185   Записывает в Left значение MoveToNextNonNop(Left)
186   Записывает в Right значение MoveToNextNonNop(Left)
188 Иначе
188   Если (Commands.CommandReferences.IsValidIndex(Right) && Commands.CommandReferences[Right]->template IsType<FNopCommand>())
190     Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233090"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 195 · function

```
FCommandBuffer<TCommand...>::TCommandVariant & UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetLeft()
```

Границы Ctags · строки 195–199

```
197 Вызывает checkf(Left < Commands.CommandReferences.Num(), TEXT("Attempting to access an invalid left command from a command buffer."))
198 Возвращает *Commands.CommandReferences[Left]
```

<a id="sym-233091"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 202 · function

```
FCommandBuffer<TCommand...>::TCommandVariant & UE::Editor::DataStorage::FCommandBuffer::FOptimizer::GetRight()
```

Границы Ctags · строки 202–206

```
204 Вызывает checkf(Right < Commands.CommandReferences.Num(), TEXT("Attempting to access an invalid right command from a command buffer."))
205 Возвращает *Commands.CommandReferences[Right]
```

<a id="sym-233092"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextNonNop

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 209 · function

```
int32 UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextNonNop(int32 Location)
```

Границы Ctags · строки 209–217

```
211 Объявляет — int32 CommandCount = Commands.CommandReferences.Num();
212 Тело цикла — do
214   Операция — ++Location
212 Условие продолжения — (Location < CommandCount && Commands.CommandReferences[Location]->template IsType<FNopCommand>())
216 Возвращает Location
```

<a id="sym-233093"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToPreviousNonNop

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 220 · function

```
int32 UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToPreviousNonNop(int32 Location)
```

Границы Ctags · строки 220–231

```
222 Цикл с условием — while (Location > 0)
224   Операция — --Location
225   Если (!Commands.CommandReferences[Location]->template IsType<FNopCommand>())
227     Выходит из ближайшего цикла или switch — break;
230 Возвращает Location
```

<a id="sym-233094"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 234 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeft()
```

Границы Ctags · строки 234–241

```
236 Записывает в Left значение MoveToNextNonNop(Left)
237 Если (Left == Right)
239   Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233095"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 244 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextRight()
```

Границы Ctags · строки 244–247

```
246 Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233096"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeftAndRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 250 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveToNextLeftAndRight()
```

Границы Ctags · строки 250–258

```
252 Записывает в Left значение MoveToNextNonNop(Left)
253 Записывает в Right значение MoveToNextNonNop(Right)
254 Если (Right == Left)
256   Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233097"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ResetRightNextToLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 261 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ResetRightNextToLeft()
```

Границы Ctags · строки 261–265

```
263 Записывает в Right значение Left
264 Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233098"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftBeforeRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 268 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftBeforeRight()
```

Границы Ctags · строки 268–271

```
270 Записывает в Left значение MoveToPreviousNonNop(Right)
```

<a id="sym-233099"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftToRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 274 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::MoveLeftToRight()
```

Границы Ctags · строки 274–278

```
276 Записывает в Left значение Right
277 Записывает в Right значение MoveToNextNonNop(Right)
```

<a id="sym-233100"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::IsValid

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 281 · function

```
bool UE::Editor::DataStorage::FCommandBuffer::FOptimizer::IsValid() const
```

Границы Ctags · строки 281–291

```
283 Если (!IsValidCheck)
285   Возвращает Right < Commands.CommandReferences.Num()
287 Иначе
289   Возвращает Right < Commands.CommandReferences.Num() ? IsValidCheck(*Commands.CommandReferences[Right]) : false
```

<a id="sym-233101"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 295 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft(T && Command)
```

Границы Ctags · строки 295–298

```
297 Вызывает Commands.ReplaceCommand(Left, Forward<T>(Command))
```

<a id="sym-233102"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 302 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceLeft()
```

Границы Ctags · строки 302–305

```
304 Вызывает Commands.template ReplaceCommand<T>(Left)
```

<a id="sym-233103"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 309 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight(T && Command)
```

Границы Ctags · строки 309–312

```
311 Вызывает Commands.ReplaceCommand(Right, Forward<T>(Command))
```

<a id="sym-233104"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 316 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::ReplaceRight()
```

Границы Ctags · строки 316–319

```
318 Вызывает Commands.template ReplaceCommand<T>(Right)
```

<a id="sym-233105"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 323 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft(T && Command)
```

Границы Ctags · строки 323–328

```
325 Вызывает Commands.InsertCommandBefore(Left, Forward<T>(Command))
326 Операция — ++Left
327 Операция — ++Right
```

<a id="sym-233106"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 332 · function

```
void UE::Editor::DataStorage::FCommandBuffer::FOptimizer::InsertBeforeLeft()
```

Границы Ctags · строки 332–337

```
334 Вызывает Commands.template InsertCommandBefore<T>(Left)
335 Операция — ++Left
336 Операция — ++Right
```

<a id="sym-233107"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 340 · function

```
FCommandBuffer<TCommand...>::FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft()
```

Возвращает результат FOptimizer с аргументами Commands, Left. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 340–343

```
342 Возвращает FOptimizer(Commands, Left)
```

<a id="sym-233108"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 346 · function

```
FCommandBuffer<TCommand...>::FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnLeft(IsValidCallback Callback)
```

Границы Ctags · строки 346–349

```
348 Возвращает FOptimizer(Commands, Left, MoveTemp(Callback))
```

<a id="sym-233109"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 352 · function

```
FCommandBuffer<TCommand...>::FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight()
```

Возвращает результат FOptimizer с аргументами Commands, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 352–355

```
354 Возвращает FOptimizer(Commands, Right)
```

<a id="sym-233110"></a>

## UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 358 · function

```
FCommandBuffer<TCommand...>::FOptimizer UE::Editor::DataStorage::FCommandBuffer::FOptimizer::BranchOnRight(IsValidCallback Callback)
```

Границы Ctags · строки 358–361

```
360 Возвращает FOptimizer(Commands, Right, MoveTemp(Callback))
```

<a id="sym-233111"></a>

## UE::Editor::DataStorage::FCommandBuffer::FCommandInstance::FCommandInstance

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 372 · function

```
UE::Editor::DataStorage::FCommandBuffer::FCommandInstance::FCommandInstance(TInPlaceType<U> &&,TArgs &&...Args)
```

Границы Ctags · строки 372–375

```
374 Пустое тело функции.
```

<a id="sym-233112"></a>

## UE::Editor::DataStorage::FCommandBuffer::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 384 · function

```
void UE::Editor::DataStorage::FCommandBuffer::Initialize(FScratchBuffer & InScratchBuffer)
```

AST · строки 384–389

```
386 Записывает в ScratchBuffer значение &InScratchBuffer
387 Записывает в CommandFront значение ScratchBuffer->Emplace<FCommandInstance>()
388 Записывает в CommandBack значение CommandFront
```

<a id="sym-233113"></a>

## UE::Editor::DataStorage::FCommandBuffer::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 393 · function

```
void UE::Editor::DataStorage::FCommandBuffer::AddCommand()
```

AST · строки 393–401

```
395 Вызывает checkf(ScratchBuffer, TEXT("Attempting to add a command to the command buffer before it's been initialized."))
397 Объявляет — FCommandInstance* AllocatedCommand = ScratchBuffer->Emplace<FCommandInstance>(TInPlaceType<T>());
398 Объявляет — FCommandInstance* Previous = CommandBack.load();
399 Цикл с условием — while (!CommandBack.compare_exchange_weak(Previous, AllocatedCommand))
400 Записывает в Previous->Next значение AllocatedCommand
```

<a id="sym-233114"></a>

## UE::Editor::DataStorage::FCommandBuffer::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 405 · function

```
void UE::Editor::DataStorage::FCommandBuffer::AddCommand(T && Command)
```

AST · строки 405–413

```
407 Вызывает checkf(ScratchBuffer, TEXT("Attempting to add a command to the command buffer before it's been initialized."))
409 Объявляет — FCommandInstance* AllocatedCommand = ScratchBuffer->Emplace<FCommandInstance>(TInPlaceType<T>(), Forward<T>(Command));
410 Объявляет — FCommandInstance* Previous = CommandBack.load();
411 Цикл с условием — while (!CommandBack.compare_exchange_weak(Previous, AllocatedCommand))
412 Записывает в Previous->Next значение AllocatedCommand
```

<a id="sym-233115"></a>

## UE::Editor::DataStorage::FCommandBuffer::Collect

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCommandBuffer.inl, строка 416 · function

```
SIZE_T UE::Editor::DataStorage::FCommandBuffer::Collect(FCollection & Storage)
```

AST с фрагментами · строки 416–442

```
418 Вызывает checkf(ScratchBuffer, TEXT("Attempting to collect the command buffer before it's been initialized."))
419 Записывает в Storage.ScratchBuffer значение ScratchBuffer
422 Объявляет — FCommandInstance* NewCommandFront = ScratchBuffer->Emplace<FCommandInstance>();
423 Объявляет — FCommandInstance* CurrentBack = CommandBack.load();
424 Цикл с условием — while (!CommandBack.compare_exchange_weak(CurrentBack, NewCommandFront))
427 Вызывает checkf(CommandFront->Command.template IsType<FNopCommand>(), TEXT("The first operation in TEDS' command buffers should always be a no-op. ") TEXT("As this is not the case, the buffer may have gotten corrupted."))
430 Объявляет — SIZE_T Result = 0;
431 Объявляет — FCommandInstance* Front = CommandFront->Next;
432 Цикл с условием — while (Front)
434   Вызывает Storage.CommandReferences.Add(&Front->Command)
435   Операция — Storage.CommandCount[Front->Command.GetIndex()]++
436   Записывает в Front значение Front->Next
437   Операция — ++Result
439 Записывает в CommandFront значение NewCommandFront
441 Возвращает Result
```

<a id="sym-233116"></a>

## UE::Editor::DataStorage::FAddSyncFromWorldTag::GetType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 18 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAddSyncFromWorldTag::GetType()
```

AST · строки 18–21

```
20 Возвращает *GetTypeAddress()
```

<a id="sym-233117"></a>

## UE::Editor::DataStorage::FAddSyncFromWorldTag::GetTypeAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 23 · function

```
const UScriptStruct ** UE::Editor::DataStorage::FAddSyncFromWorldTag::GetTypeAddress()
```

AST · строки 23–27

```
25 Объявляет — static const UScriptStruct* Type = FTypedElementSyncFromWorldTag::StaticStruct();
26 Возвращает &Type
```

<a id="sym-233118"></a>

## UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 29 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetType()
```

AST · строки 29–32

```
31 Возвращает *GetTypeAddress()
```

<a id="sym-233119"></a>

## UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetTypeAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 34 · function

```
const UScriptStruct ** UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetTypeAddress()
```

AST · строки 34–38

```
36 Объявляет — static const UScriptStruct* Type = FTypedElementSyncFromWorldInteractiveTag::StaticStruct();
37 Возвращает &Type
```

<a id="sym-233120"></a>

## UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 44 · function

```
UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo(const UScriptStruct * InScriptStruct)
```

AST · строки 44–47

```
45 Инициализирует — : TypeInfoType(EObjectType::Struct) , ScriptStruct(InScriptStruct)
47 Пустое тело функции.
```

<a id="sym-233121"></a>

## UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 49 · function

```
UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo(const UClass * InClass)
```

AST · строки 49–52

```
50 Инициализирует — : TypeInfoType(EObjectType::Class) , Class(InClass)
52 Пустое тело функции.
```

<a id="sym-233122"></a>

## UE::Editor::DataStorage::FObjectTypeInfo::GetFName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 54 · function

```
FName UE::Editor::DataStorage::FObjectTypeInfo::GetFName() const
```

AST · строки 54–62

```
56 Выбор ветви — switch (TypeInfoType)
58   Ветка EObjectType::Struct
58     Возвращает ScriptStruct->GetFName()
59   Ветка EObjectType::Class
59     Возвращает Class->GetFName()
60   Ветка default
60     Возвращает FName()
```

<a id="sym-233123"></a>

## UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 71 · function

```
FTypeInfoReinstanced * UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObject(TArrayView<FTypeInfoReinstanced> Range,const TWeakObjectPtr<T> & Object)
```

AST · строки 71–97

```
77 Объявляет — uint32 TargetHash = Object.GetWeakPtrTypeHash();
78 Объявляет — int32 FoundIndex = Algo::LowerBoundBy(Range, TargetHash, [](FTypeInfoReinstanced& Reinstanced) { return Reinstanced.Original.GetWeakPtrTypeHash(); });
84 Объявляет — FTypeInfoReinstanced* Result = Range.GetData() + FoundIndex;
85 Объявляет — FTypeInfoReinstanced* End = Range.end();
86 Цикл с условием — while (Result < End && Result->Original.GetWeakPtrTypeHash() == TargetHash && !Result->Original.HasSameIndexAndSerialNumber(Object))
90   Операция — Result++
92 Если (Result < End && Result->Original.HasSameIndexAndSerialNumber(Object))
94   Возвращает Result
96 Возвращает nullptr
```

<a id="sym-233124"></a>

## UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObject::__anon00214ade0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 80 · function

```
UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObject::__anon00214ade0102(FTypeInfoReinstanced& Reinstanced)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает Reinstanced.Original.GetWeakPtrTypeHash()
```

<a id="sym-233125"></a>

## UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObjectRecursively

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 100 · function

```
TWeakObjectPtr<T> UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObjectRecursively(TArrayView<FTypeInfoReinstanced> Range,const TWeakObjectPtr<T> & Object)
```

AST · строки 100–113

```
103 Если (FTypeInfoReinstanced* NewObject = FindObject(Range, Object))
105   Объявляет — FTypeInfoReinstanced* LastNewObject = NewObject;
106   Цикл с условием — while (FTypeInfoReinstanced* NextNewObject = FindObject(Range, LastNewObject->Reinstanced))
108     Записывает в LastNewObject значение NextNewObject
110   Возвращает Cast<T>(LastNewObject->Reinstanced)
112 Возвращает Object
```

<a id="sym-233126"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::FPatchCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 121 · function

```
UE::Editor::DataStorage::FPatchData::FPatchCommand::FPatchCommand(TArrayView<FTypeInfoReinstanced> & InReinstances)
```

Границы Ctags · строки 121–124

```
123 Пустое тело функции.
```

<a id="sym-233127"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 126 · function

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(FRegisterTypeTableAssociation & Command)
```

Границы Ctags · строки 126–129

```
128 Записывает в Command.TypeInfo значение FTypeBatchInfoReinstanced::FindObjectRecursively(Reinstances, Command.TypeInfo)
```

<a id="sym-233128"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 131 · function

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(FAddCompatibleExternalObject & Command)
```

Границы Ctags с фрагментами · строки 131–135

```
133 Записывает в Command.TypeInfo значение FTypeBatchInfoReinstanced::FindObjectRecursively(Reinstances, Command.TypeInfo)
134 Вызывает checkf(Command.TypeInfo.IsValid(), TEXT("A script struct has be re-instanced to an object that's not a script struct."))
```

<a id="sym-233129"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 137 · function

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(FBatchAddCompatibleExternalObject & Command)
```

Границы Ctags с фрагментами · строки 137–147

```
139 Объявляет — TArrayView<TWeakObjectPtr<const UScriptStruct>> TypeInfoArray = TArrayView<TWeakObjectPtr<const UScriptStruct>>(Command.TypeInfoArray, Command.Count);
142 Перебор — for (TWeakObjectPtr<const UScriptStruct>& TypeInfo : TypeInfoArray)
144   Записывает в TypeInfo значение FTypeBatchInfoReinstanced::FindObjectRecursively(Reinstances, TypeInfo)
145   Вызывает checkf(TypeInfo.IsValid(), TEXT("A script struct has be re-instanced to an object that's not a script struct."))
```

<a id="sym-233130"></a>

## UE::Editor::DataStorage::FPatchData::IsPatchingRequired

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 150 · function

```
bool UE::Editor::DataStorage::FPatchData::IsPatchingRequired(const CompatibilityCommandBuffer::FCollection & Commands)
```

AST · строки 150–153

```
152 Возвращает Commands.GetCommandCount<FTypeInfoReinstanced>() > 0
```

<a id="sym-233131"></a>

## UE::Editor::DataStorage::FPatchData::RunPatch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 155 · function

```
void UE::Editor::DataStorage::FPatchData::RunPatch(CompatibilityCommandBuffer::FCollection & Commands,UEditorDataStorageCompatibility & StorageCompat,FScratchBuffer & ScratchBuffer)
```

AST · строки 155–217

```
158 Объявляет — uint32 ReinstanceCount = Commands.GetCommandCount<FTypeInfoReinstanced>();
159 Объявляет — TArrayView<FTypeInfoReinstanced> ReinstanceArray = ScratchBuffer.EmplaceArray<FTypeInfoReinstanced>(ReinstanceCount);
162 Объявляет — FTypeInfoReinstanced* ReinstanceArrayIt = ReinstanceArray.GetData();
163 Вызывает Commands.ForEach( [&Commands, &ReinstanceArrayIt] (int32 Index, CompatibilityCommandBuffer::TCommandVariant& Command) { if (FTypeInfoReinstanced* ReinstanceData = Command.TryGet<FTypeInfoReinstanced>()) { *ReinstanceArrayIt = *ReinstanceData; Commands.ReplaceCommand<FNopCommand>(Index); ++ReinstanceArrayIt; } })
176 Вызывает Commands.AddCommand<FTypeBatchInfoReinstanced>(FTypeBatchInfoReinstanced{ .Batch = ReinstanceArray })
179 Вызывает ReinstanceArray.Sort([](const FTypeInfoReinstanced& Lhs, const FTypeInfoReinstanced& Rhs) { return Lhs.Original.GetWeakPtrTypeHash() < Rhs.Original.GetWeakPtrTypeHash(); })
187 Операция — using TypeTablePair = TPair<TWeakObjectPtr<UStruct>, TableHandle>;
188 Объявляет — TArrayView<TypeTablePair> TempTypeToTable = ScratchBuffer.EmplaceArray<TypeTablePair>(StorageCompat.TypeToTableMap.Num());
189 Объявляет — TypeTablePair* TempTypeToTableIt = TempTypeToTable.GetData();
190 Цикл — for (decltype(StorageCompat.TypeToTableMap)::TIterator It = StorageCompat.TypeToTableMap.CreateIterator(); It; ++It)
192   Записывает в TempTypeToTableIt->Key значение It.Key()
193   Записывает в TempTypeToTableIt->Value значение It.Value()
194   Операция — ++TempTypeToTableIt
196 Вызывает StorageCompat.TypeToTableMap.Reset()
197 Перебор — for (TypeTablePair It : TempTypeToTable)
199   Вызывает StorageCompat.TypeToTableMap.Add(FTypeBatchInfoReinstanced::FindObjectRecursively(ReinstanceArray, It.Key), It.Value)
203 Объявляет — const UScriptStruct** LocalTypeInfoStorage[] = { FAddSyncFromWorldTag::GetTypeAddress(), FAddInteractiveSyncFromWorldTag::GetTypeAddress() };
208 Объявляет — TArrayView<const UScriptStruct**> LocalTypeInfo(LocalTypeInfoStorage, sizeof(LocalTypeInfoStorage) / sizeof(UScriptStruct**));
209 Перебор — for (const UScriptStruct** TypeInfo : LocalTypeInfo)
211   Записывает в *TypeInfo значение Cast<const UScriptStruct>( FTypeBatchInfoReinstanced::FindObjectRecursively(ReinstanceArray, TWeakObjectPtr<const UStruct>(*TypeInfo)))
216 Вызывает Commands.Process(FPatchCommand(ReinstanceArray))
```

<a id="sym-233132"></a>

## UE::Editor::DataStorage::FPatchData::RunPatch::__anon00214ade0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 166 · function

```
UE::Editor::DataStorage::FPatchData::RunPatch::__anon00214ade0202(int32 Index, CompatibilityCommandBuffer::TCommandVariant& Command)
```

Лямбда AST · строки 166–173

```
164 Захват лямбды — [&Commands, &ReinstanceArrayIt]
167 Если (FTypeInfoReinstanced* ReinstanceData = Command.TryGet<FTypeInfoReinstanced>())
169   Записывает в *ReinstanceArrayIt значение *ReinstanceData
170   Вызывает Commands.ReplaceCommand<FNopCommand>(Index)
171   Операция — ++ReinstanceArrayIt
```

<a id="sym-233133"></a>

## UE::Editor::DataStorage::FPatchData::RunPatch::__anon00214ade0302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 180 · function

```
UE::Editor::DataStorage::FPatchData::RunPatch::__anon00214ade0302(const FTypeInfoReinstanced& Lhs, const FTypeInfoReinstanced& Rhs)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — []
181 Возвращает Lhs.Original.GetWeakPtrTypeHash() < Rhs.Original.GetWeakPtrTypeHash()
```

<a id="sym-233134"></a>

## UE::Editor::DataStorage::FPrepareCommands::FPrepareCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 225 · function

```
UE::Editor::DataStorage::FPrepareCommands::FPrepareCommands(ICoreProvider & InStorage,UEditorDataStorageCompatibility & InStorageCompat,CompatibilityCommandBuffer::FCollection & InCommands)
```

AST · строки 225–230

```
227 Инициализирует — : Storage(InStorage) , StorageCompat(InStorageCompat) , Commands(InCommands)
230 Пустое тело функции.
```

<a id="sym-233135"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 232 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddCompatibleUObject & Object)
```

AST · строки 232–248

```
235 Объявляет — UObject* ObjectPtr = Object.Object.Get();
236 Если (ObjectPtr && Storage.IsRowAvailable(Object.Row))
238   Записывает в Object.Table значение StorageCompat.FindBestMatchingTable(ObjectPtr->GetClass())
239   Вызывает checkf(Object.Table != InvalidTableHandle, TEXT("The data storage could not find any matching tables for object of type '%s'. " "This can mean that the object doesn't derive from UObject or that a table for UObject is no longer registered."), *Object.Object->GetClass()->GetFName().ToString())
244 Иначе
246   Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233136"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 250 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddCompatibleExternalObject & Object)
```

AST · строки 250–261

```
252 Если (Storage.IsRowAvailable(Object.Row) && Object.Object != nullptr)
254   Записывает в Object.Table значение StorageCompat.FindBestMatchingTable(Object.TypeInfo.Get())
255   Записывает в Object.Table значение (Object.Table != InvalidTableHandle) ? Object.Table : StorageCompat.StandardExternalObjectTable
257 Иначе
259   Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233137"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 263 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FRemoveCompatibleUObject & Command)
```

AST · строки 263–274

```
265 Если (Command.ObjectRow == InvalidRowHandle)
267   Объявляет — FMapKeyView Key = FMapKeyView(Command.Object);
268   Записывает в Command.ObjectRow значение Storage.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, Key)
269   Если (!Storage.IsRowAvailable(Command.ObjectRow))
271     Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233138"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 276 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FRemoveCompatibleExternalObject & Command)
```

AST · строки 276–284

```
278 Объявляет — FMapKeyView Key = FMapKeyView(Command.Object);
279 Записывает в Command.ObjectRow значение Storage.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, Key)
280 Если (!Storage.IsRowAvailable(Command.ObjectRow))
282   Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233139"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 286 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddSyncFromWorldTag & Command)
```

AST · строки 286–293

```
288 Записывает в Command.Row значение StorageCompat.FindRowWithCompatibleObject(Command.Target)
289 Если (!Storage.IsRowAvailable(Command.Row))
291   Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233140"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 295 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FRemoveInteractiveSyncFromWorldTag & Command)
```

AST · строки 295–302

```
297 Записывает в Command.Row значение StorageCompat.FindRowWithCompatibleObject(Command.Target)
298 Если (!Storage.IsRowAvailable(Command.Row))
300   Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233141"></a>

## UE::Editor::DataStorage::FPrepareCommands::RunPreparation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 304 · function

```
void UE::Editor::DataStorage::FPrepareCommands::RunPreparation(ICoreProvider & Storage,UEditorDataStorageCompatibility & StorageCompat,CompatibilityCommandBuffer::FCollection & Commands)
```

AST · строки 304–314

```
307 Объявляет — FPrepareCommands PrepareVisitor(Storage, StorageCompat, Commands);
308 Вызывает Commands.ForEach( [&PrepareVisitor](int32 Index, CompatibilityCommandBuffer::TCommandVariant& Command) { PrepareVisitor.CurrentIndex = Index; Visit(PrepareVisitor, Command); })
```

<a id="sym-233142"></a>

## UE::Editor::DataStorage::FPrepareCommands::RunPreparation::__anon00214ade0402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 310 · function

```
UE::Editor::DataStorage::FPrepareCommands::RunPreparation::__anon00214ade0402(int32 Index, CompatibilityCommandBuffer::TCommandVariant& Command)
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [&PrepareVisitor]
311 Записывает в PrepareVisitor.CurrentIndex значение Index
312 Вызывает Visit(PrepareVisitor, Command)
```

<a id="sym-233143"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 316 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddInteractiveSyncFromWorldTag & Command)
```

AST · строки 316–323

```
318 Записывает в Command.Row значение StorageCompat.FindRowWithCompatibleObject(Command.Target)
319 Если (!Storage.IsRowAvailable(Command.Row))
321   Вызывает Commands.ReplaceCommand<FNopCommand>(CurrentIndex)
```

<a id="sym-233144"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 329 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddCompatibleUObject & Command)
```

AST · строки 329–332

```
331 Возвращает Command.Row
```

<a id="sym-233145"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 334 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddCompatibleExternalObject & Command)
```

AST · строки 334–337

```
336 Возвращает Command.Row
```

<a id="sym-233146"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 339 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FCreateMemento & Command)
```

AST · строки 339–342

```
341 Возвращает Command.TargetRow
```

<a id="sym-233147"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 344 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRestoreMemento & Command)
```

AST · строки 344–347

```
346 Возвращает Command.TargetRow
```

<a id="sym-233148"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 349 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FDestroyMemento & Command)
```

AST · строки 349–352

```
351 Возвращает Command.MementoRow
```

<a id="sym-233149"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 354 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRemoveCompatibleUObject & Command)
```

AST · строки 354–357

```
356 Возвращает Command.ObjectRow
```

<a id="sym-233150"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 359 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRemoveCompatibleExternalObject & Command)
```

AST · строки 359–362

```
361 Возвращает Command.ObjectRow
```

<a id="sym-233151"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 364 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::Get(const CompatibilityCommandBuffer::TCommandVariant & Command)
```

Возвращает результат Visit с аргументами FGetSourceRowHandle{}, Command. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает Visit(FGetSourceRowHandle{}, Command)
```

<a id="sym-233152"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 369 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddInteractiveSyncFromWorldTag & Command)
```

AST · строки 369–372

```
371 Возвращает Command.Row
```

<a id="sym-233153"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 374 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

AST · строки 374–377

```
376 Возвращает Command.Row
```

<a id="sym-233154"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 379 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddSyncFromWorldTag & Command)
```

AST · строки 379–382

```
381 Возвращает Command.Row
```

<a id="sym-233155"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 392 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FBatchAddCompatibleUObject & Command)
```

AST · строки 392–395

```
394 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233156"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 397 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FAddCompatibleExternalObject & Command)
```

AST · строки 397–400

```
399 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233157"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 402 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FBatchAddCompatibleExternalObject & Command)
```

AST · строки 402–405

```
404 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233158"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 407 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FCreateMemento & Command)
```

AST · строки 407–410

```
409 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233159"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 412 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRestoreMemento & Command)
```

AST · строки 412–415

```
414 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233160"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 417 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FDestroyMemento & Command)
```

AST · строки 417–420

```
419 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233161"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 422 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRemoveCompatibleUObject & Command)
```

AST · строки 422–425

```
424 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233162"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 427 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRemoveCompatibleExternalObject & Command)
```

AST · строки 427–430

```
429 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddCompatibleUObject>()
```

<a id="sym-233163"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 436 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

AST · строки 436–439

```
438 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<FAddInteractiveSyncFromWorldTag>()
```

<a id="sym-233164"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 443 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::Get(const CompatibilityCommandBuffer::TCommandVariant & Command)
```

Возвращает результат Visit с аргументами FGetCommandGroupId{}, Command. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает Visit(FGetCommandGroupId{}, Command)
```

<a id="sym-233165"></a>

## UE::Editor::DataStorage::FSorter::SortCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 456 · function

```
void UE::Editor::DataStorage::FSorter::SortCommands(CompatibilityCommandBuffer::FCollection & Commands)
```

AST · строки 456–482

```
461 Операция — Commands.Sort<true /* Use stable sort */>( [](const CompatibilityCommandBuffer::TCommandVariant& Lhs, const CompatibilityCommandBuffer::TCommandVariant& Rhs) { RowHandle Left = FGetSourceRowHandle::Get(Lhs); RowHandle Right = FGetSourceRowHandle::Get(Rhs); // Sort commands by index to make sure operations stay close together so the same table gets accessed more // frequently, but operations continue to execute in the order they were issued. For instance an Add + Remove // gives a different result from a Remove + Add. if (Left < Right) { return true; } else if (Left == Right) { SIZE_T LeftGroupId = FGetCommandGroupId::Get(Lhs); SIZE_T RightGroupId = FGetCommandGroupId::Get(Rhs); return LeftGroupId < RightGroupId; } return false; })
```

<a id="sym-233166"></a>

## UE::Editor::DataStorage::FSorter::SortCommands::__anon00214ade0502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 463 · function

```
UE::Editor::DataStorage::FSorter::SortCommands::__anon00214ade0502(const CompatibilityCommandBuffer::TCommandVariant& Lhs, const CompatibilityCommandBuffer::TCommandVariant& Rhs)
```

Лямбда AST · строки 463–481

```
462 Захват лямбды — []
464 Объявляет — RowHandle Left = FGetSourceRowHandle::Get(Lhs);
465 Объявляет — RowHandle Right = FGetSourceRowHandle::Get(Rhs);
470 Если (Left < Right)
472   Возвращает true
474 Иначе
474   Если (Left == Right)
476     Объявляет — SIZE_T LeftGroupId = FGetCommandGroupId::Get(Lhs);
477     Объявляет — SIZE_T RightGroupId = FGetCommandGroupId::Get(Rhs);
478     Возвращает LeftGroupId < RightGroupId
480 Возвращает false
```

<a id="sym-233167"></a>

## UE::Editor::DataStorage::FCommandProcessor::FCommandProcessor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 490 · function

```
UE::Editor::DataStorage::FCommandProcessor::FCommandProcessor(ICoreProvider & InStorage,UEditorDataStorageCompatibility & InStorageCompatibility)
```

AST · строки 490–494

```
491 Инициализирует — : Storage(InStorage) , StorageCompatibility(InStorageCompatibility) , MementoSystem(InStorageCompatibility.Environment->GetMementoSystem())
494 Пустое тело функции.
```

<a id="sym-233168"></a>

## UE::Editor::DataStorage::FCommandProcessor::SetupRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 496 · function

```
void UE::Editor::DataStorage::FCommandProcessor::SetupRow(ICoreProvider & Storage,UEditorDataStorageCompatibility & StorageCompatibility,RowHandle Row,UObject * Object)
```

AST · строки 496–513

```
499 Вызывает Storage.AddColumn(Row, FTypedElementUObjectColumn{ .Object = Object })
500 Вызывает Storage.AddColumn(Row, FTypedElementUObjectIdColumn { .Id = Object->GetUniqueID(), .SerialNumber = GUObjectArray.GetSerialNumber(Object->GetUniqueID()) })
505 Вызывает Storage.AddColumn(Row, FTypedElementClassTypeInfoColumn{ .TypeInfo = Object->GetClass() })
506 Если (Object->HasAnyFlags(RF_ClassDefaultObject))
508   Вызывает Storage.AddColumn<FTypedElementClassDefaultObjectTag>(Row)
511 Вызывает Storage.AddColumn<FTypedElementSyncFromWorldTag>(Row)
512 Вызывает StorageCompatibility.TriggerOnObjectAdded(Object, Object->GetClass(), Row)
```

<a id="sym-233169"></a>

## UE::Editor::DataStorage::FCommandProcessor::SetupRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 515 · function

```
void UE::Editor::DataStorage::FCommandProcessor::SetupRow(ICoreProvider & Storage,UEditorDataStorageCompatibility & StorageCompatibility,RowHandle Row,void * Object,TWeakObjectPtr<const UScriptStruct> TypeInfo)
```

AST · строки 515–523

```
518 Вызывает Storage.AddColumn(Row, FTypedElementExternalObjectColumn{ .Object = Object })
519 Вызывает Storage.AddColumn(Row, FTypedElementScriptStructTypeInfoColumn{ .TypeInfo = TypeInfo })
521 Вызывает Storage.AddColumn<FTypedElementSyncFromWorldTag>(Row)
522 Вызывает StorageCompatibility.TriggerOnObjectAdded(Object, TypeInfo.Get(), Row)
```

<a id="sym-233170"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 525 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FTypeBatchInfoReinstanced & Command)
```

AST · строки 525–544

```
527 Объявляет — using namespace UE::Editor::DataStorage::Queries;
529 Вызывает StorageCompatibility.Storage->RunQuery(StorageCompatibility.ClassTypeInfoQuery, CreateDirectQueryCallbackBinding( [Range = Command.Batch](IDirectQueryContext& Context, FTypedElementClassTypeInfoColumn& Type) { Type.TypeInfo = FTypeBatchInfoReinstanced::FindObjectRecursively(Range, Type.TypeInfo); checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without class type information")); }))
537 Вызывает StorageCompatibility.Storage->RunQuery(StorageCompatibility.ScriptStructTypeInfoQuery, CreateDirectQueryCallbackBinding( [Range = Command.Batch](IDirectQueryContext& Context, FTypedElementScriptStructTypeInfoColumn& Type) { Type.TypeInfo = FTypeBatchInfoReinstanced::FindObjectRecursively(Range, Type.TypeInfo); checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without struct type information")); }))
```

<a id="sym-233171"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 531 · function

```
UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0602(IDirectQueryContext& Context, FTypedElementClassTypeInfoColumn& Type)
```

Лямбда AST · строки 531–535

```
530 Захват лямбды — [Range = Command.Batch]
532 Записывает в Type.TypeInfo значение FTypeBatchInfoReinstanced::FindObjectRecursively(Range, Type.TypeInfo)
533 Вызывает checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without class type information"))
```

<a id="sym-233172"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 539 · function

```
UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0702(IDirectQueryContext& Context, FTypedElementScriptStructTypeInfoColumn& Type)
```

Лямбда AST · строки 539–543

```
538 Захват лямбды — [Range = Command.Batch]
540 Записывает в Type.TypeInfo значение FTypeBatchInfoReinstanced::FindObjectRecursively(Range, Type.TypeInfo)
541 Вызывает checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without struct type information"))
```

<a id="sym-233173"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 546 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRegisterTypeTableAssociation & Command)
```

Передаёт управление StorageCompatibility.TypeToTableMap.Add с аргументами Command.TypeInfo, Command.Table. Сам вызов записан как отдельная инструкция.

AST · строки 546–549

```
548 Вызывает StorageCompatibility.TypeToTableMap.Add(Command.TypeInfo, Command.Table)
```

<a id="sym-233174"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 551 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRegisterObjectAddedCallback & Command)
```

AST · строки 551–554

```
553 Вызывает StorageCompatibility.ObjectAddedCallbackList.Emplace(MoveTemp(Command.Callback), Command.Handle)
```

<a id="sym-233175"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 556 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FUnregisterObjectAddedCallback & Command)
```

AST · строки 556–563

```
558 Вызывает StorageCompatibility.ObjectAddedCallbackList.RemoveAll( [Handle = Command.Handle](const TPair<ObjectAddedCallback, FDelegateHandle>& Element) -> bool { return Element.Value == Handle; })
```

<a id="sym-233176"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 560 · function

```
bool UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0802(const TPair<ObjectAddedCallback, FDelegateHandle>& Element)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [Handle = Command.Handle]
561 Возвращает Element.Value == Handle
```

<a id="sym-233177"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 565 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddCompatibleUObject & Object)
```

AST · строки 565–575

```
567 Объявляет — UObject* ObjectPtr = Object.Object.Get();
568 Вызывает checkf(ObjectPtr, TEXT( "Expected a valid object pointer. If there isn't one here then the filter pass did not correctly clean up this command."))
570 Вызывает Storage.AddRow(Object.Row, Object.Table, [ObjectPtr, this](RowHandle Row) { SetupRow(Storage, StorageCompatibility, Row, ObjectPtr); })
```

<a id="sym-233178"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 572 · function

```
UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0902(RowHandle Row)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [ObjectPtr, this]
573 Вызывает SetupRow(Storage, StorageCompatibility, Row, ObjectPtr)
```

<a id="sym-233179"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 577 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FBatchAddCompatibleUObject & Batch)
```

AST · строки 577–592

```
579 Объявляет — TConstArrayView<RowHandle> Rows(Batch.RowArray, Batch.Count);
580 Объявляет — RowHandle* RowIterator = Batch.RowArray;
581 Объявляет — TWeakObjectPtr<UObject>* ObjectIterator = Batch.ObjectArray;
583 Вызывает Storage.BatchAddRow(Batch.Table, Rows, [&RowIterator, &ObjectIterator, this](RowHandle Row) { checkf(Row == *RowIterator++, TEXT("Expecting the same sequence of rows when batch adding object to TEDS Compatibility.")); UObject* ObjectPtr = ObjectIterator->Get(); checkf(ObjectPtr, TEXT( "Expected a valid object pointer. If there isn't one here then the filter pass did not correctly clean up this command.")); SetupRow(Storage, StorageCompatibility, Row, ObjectPtr); ObjectIterator++; })
```

<a id="sym-233180"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 584 · function

```
UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0a02(RowHandle Row)
```

Лямбда AST · строки 584–591

```
583 Захват лямбды — [&RowIterator, &ObjectIterator, this]
585 Вызывает checkf(Row == *RowIterator++, TEXT("Expecting the same sequence of rows when batch adding object to TEDS Compatibility."))
586 Объявляет — UObject* ObjectPtr = ObjectIterator->Get();
587 Вызывает checkf(ObjectPtr, TEXT( "Expected a valid object pointer. If there isn't one here then the filter pass did not correctly clean up this command."))
589 Вызывает SetupRow(Storage, StorageCompatibility, Row, ObjectPtr)
590 Операция — ObjectIterator++
```

<a id="sym-233181"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 594 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddCompatibleExternalObject & Object)
```

AST · строки 594–600

```
596 Вызывает Storage.AddRow(Object.Row, Object.Table, [&Object, this](RowHandle Row) { SetupRow(Storage, StorageCompatibility, Object.Row, Object.Object, Object.TypeInfo); })
```

<a id="sym-233182"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 597 · function

```
UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0b02(RowHandle Row)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — [&Object, this]
598 Вызывает SetupRow(Storage, StorageCompatibility, Object.Row, Object.Object, Object.TypeInfo)
```

<a id="sym-233183"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 602 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FBatchAddCompatibleExternalObject & Batch)
```

AST · строки 602–614

```
604 Объявляет — TConstArrayView<RowHandle> Rows(Batch.RowArray, Batch.Count);
605 Объявляет — RowHandle* RowIterator = Batch.RowArray;
606 Объявляет — void** ObjectIterator = Batch.ObjectArray;
607 Объявляет — TWeakObjectPtr<const UScriptStruct>* TypeInfoIterator = Batch.TypeInfoArray;
609 Вызывает Storage.BatchAddRow(Batch.Table, Rows, [&RowIterator, &ObjectIterator, &TypeInfoIterator, this](RowHandle Row) { checkf(Row == *RowIterator++, TEXT("Expecting the same sequence of rows when batch adding object to TEDS Compatibility.")); SetupRow(Storage, StorageCompatibility, Row, *ObjectIterator++, *TypeInfoIterator++); })
```

<a id="sym-233184"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 610 · function

```
UE::Editor::DataStorage::FCommandProcessor::operator ()::__anon00214ade0c02(RowHandle Row)
```

Лямбда AST · строки 610–613

```
609 Захват лямбды — [&RowIterator, &ObjectIterator, &TypeInfoIterator, this]
611 Вызывает checkf(Row == *RowIterator++, TEXT("Expecting the same sequence of rows when batch adding object to TEDS Compatibility."))
612 Вызывает SetupRow(Storage, StorageCompatibility, Row, *ObjectIterator++, *TypeInfoIterator++)
```

<a id="sym-233185"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 616 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FCreateMemento & Command)
```

Передаёт управление MementoSystem.CreateMemento с аргументами Command.ReservedMementoRow, Command.TargetRow. Сам вызов записан как отдельная инструкция.

AST · строки 616–619

```
618 Вызывает MementoSystem.CreateMemento(Command.ReservedMementoRow, Command.TargetRow)
```

<a id="sym-233186"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 621 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRestoreMemento & Command)
```

Передаёт управление MementoSystem.RestoreMemento с аргументами Command.MementoRow, Command.TargetRow. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает MementoSystem.RestoreMemento(Command.MementoRow, Command.TargetRow)
```

<a id="sym-233187"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 626 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FDestroyMemento & Command)
```

Передаёт управление MementoSystem.DestroyMemento с аргументами Command.MementoRow. Сам вызов записан как отдельная инструкция.

AST · строки 626–629

```
628 Вызывает MementoSystem.DestroyMemento(Command.MementoRow)
```

<a id="sym-233188"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 631 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRemoveCompatibleUObject & Command)
```

AST · строки 631–641

```
633 Если (Storage.IsRowAssigned(Command.ObjectRow))
635   Объявляет — const FTypedElementClassTypeInfoColumn* TypeInfoColumn = Storage.GetColumn<FTypedElementClassTypeInfoColumn>(Command.ObjectRow);
636   Вызывает checkf(TypeInfoColumn, TEXT("Missing type information for removed UObject at ptr 0x%p [%s]"), Command.Object, *Command.Object->GetName())
638   Вызывает StorageCompatibility.TriggerOnPreObjectRemoved(Command.Object, TypeInfoColumn->TypeInfo.Get(), Command.ObjectRow)
640 Вызывает Storage.RemoveRow(Command.ObjectRow)
```

<a id="sym-233189"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 643 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRemoveCompatibleExternalObject & Command)
```

AST · строки 643–652

```
645 Если (Storage.IsRowAssigned(Command.ObjectRow))
647   Объявляет — const FTypedElementScriptStructTypeInfoColumn* TypeInfoColumn = Storage.GetColumn<FTypedElementScriptStructTypeInfoColumn>(Command.ObjectRow);
648   Вызывает checkf(TypeInfoColumn, TEXT("Missing type information for removed void* object at ptr 0x%p"), Command.Object)
649   Вызывает StorageCompatibility.TriggerOnPreObjectRemoved(Command.Object, TypeInfoColumn->TypeInfo.Get(), Command.ObjectRow)
651 Вызывает Storage.RemoveRow(Command.ObjectRow)
```

<a id="sym-233190"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 654 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddInteractiveSyncFromWorldTag & Command)
```

AST · строки 654–657

```
656 Вызывает Storage.AddColumn(Command.Row, FAddInteractiveSyncFromWorldTag::GetType())
```

<a id="sym-233191"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 659 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRemoveInteractiveSyncFromWorldTag & Command)
```

AST · строки 659–664

```
661 Вызывает Storage.AddRemoveColumns(Command.Row, { FAddSyncFromWorldTag::GetType()}, { FAddInteractiveSyncFromWorldTag::GetType() })
```

<a id="sym-233192"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 666 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddSyncFromWorldTag & Command)
```

AST · строки 666–669

```
668 Вызывает Storage.AddColumn(Command.Row, FAddSyncFromWorldTag::GetType())
```

<a id="sym-233193"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 678 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FNopCommand & Command)
```

AST · строки 678–684

```
680 Если (bIncludeNops)
682   Вызывает CommandDescriptions.Append(TEXT("    FNopCommand\n"))
```

<a id="sym-233194"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 686 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FTypeInfoReinstanced & Command)
```

AST · строки 686–691

```
688 Вызывает CommandDescriptions.Append(TEXT("    FTypeInfoReinstanced: '"))
689 Вызывает Command.Reinstanced.GetEvenIfUnreachable()->AppendName(CommandDescriptions)
690 Вызывает CommandDescriptions.Append(TEXT("' \n"))
```

<a id="sym-233195"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 693 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FTypeBatchInfoReinstanced & Command)
```

AST · строки 693–702

```
695 Вызывает CommandDescriptions.Appendf(TEXT("    FTypeBatchInfoReinstanced: %i re-instances\n"), Command.Batch.Num())
696 Перебор — for (FTypeInfoReinstanced& TypeInfo : Command.Batch)
698   Вызывает CommandDescriptions.Append(TEXT("        "))
699   Вызывает TypeInfo.Reinstanced.GetEvenIfUnreachable()->AppendName(CommandDescriptions)
700   Вызывает CommandDescriptions.Append(TEXT("\n"))
```

<a id="sym-233196"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 704 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRegisterTypeTableAssociation & Command)
```

AST · строки 704–709

```
706 Вызывает CommandDescriptions.Append(TEXT("    FRegisterTypeTableAssociation: "))
707 Вызывает Command.TypeInfo->AppendName(CommandDescriptions)
708 Вызывает CommandDescriptions.Append(TEXT("\n"))
```

<a id="sym-233197"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 711 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRegisterObjectAddedCallback & Command)
```

AST · строки 711–714

```
713 Вызывает CommandDescriptions.Append(TEXT("    FRegisterObjectAddedCallback\n"))
```

<a id="sym-233198"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 716 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FUnregisterObjectAddedCallback & Command)
```

AST · строки 716–719

```
718 Вызывает CommandDescriptions.Append(TEXT("    FUnregisterObjectAddedCallback\n"))
```

<a id="sym-233199"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 721 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddCompatibleUObject & Command)
```

AST · строки 721–726

```
723 Вызывает CommandDescriptions.Append(TEXT("    FAddCompatibleUObject: '"))
724 Вызывает Command.Object->AppendName(CommandDescriptions)
725 Вызывает CommandDescriptions.Appendf(TEXT("' row %llu, table %llu\n"), Command.Row, Command.Table)
```

<a id="sym-233200"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 728 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FBatchAddCompatibleUObject & Command)
```

AST · строки 728–737

```
730 Вызывает CommandDescriptions.Appendf(TEXT("    FBatchAddCompatibleUObject: %u objects, table %llu\n"), Command.Count, Command.Table)
731 Цикл — for (uint32 Index = 0; Index < Command.Count; ++Index)
733   Вызывает CommandDescriptions.Append(TEXT("        '"))
734   Вызывает Command.ObjectArray[Index]->AppendName(CommandDescriptions)
735   Вызывает CommandDescriptions.Appendf(TEXT("`row %llu\n"), Command.RowArray[Index])
```

<a id="sym-233201"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 739 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddCompatibleExternalObject & Command)
```

AST · строки 739–744

```
741 Вызывает CommandDescriptions.Append(TEXT("    FAddCompatibleExternalObject: '"))
742 Вызывает Command.TypeInfo->AppendName(CommandDescriptions)
743 Вызывает CommandDescriptions.Appendf(TEXT("' row %llu, table %llu\n"), Command.Row, Command.Table)
```

<a id="sym-233202"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 746 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FBatchAddCompatibleExternalObject & Command)
```

AST · строки 746–749

```
748 Вызывает CommandDescriptions.Appendf(TEXT("    FBatchAddCompatibleExternalObject: %u objects, table %llu\n"), Command.Count, Command.Table)
```

<a id="sym-233203"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 751 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FCreateMemento & Command)
```

AST · строки 751–754

```
753 Вызывает CommandDescriptions.Appendf(TEXT("    FCreateMemento: row %llu, memento row %llu\n"), Command.TargetRow, Command.ReservedMementoRow)
```

<a id="sym-233204"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 756 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRestoreMemento & Command)
```

AST · строки 756–759

```
758 Вызывает CommandDescriptions.Appendf(TEXT("    FRestoreMemento: row %llu, memento row %llu\n"), Command.TargetRow, Command.MementoRow)
```

<a id="sym-233205"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 761 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FDestroyMemento & Command)
```

AST · строки 761–764

```
763 Вызывает CommandDescriptions.Appendf(TEXT("    FDestroyMemento: memento row %llu\n"), Command.MementoRow)
```

<a id="sym-233206"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 766 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRemoveCompatibleUObject & Command)
```

AST · строки 766–771

```
768 Вызывает CommandDescriptions.Append(TEXT("    FRemoveCompatibleUObject: '"))
769 Вызывает Command.Object->AppendName(CommandDescriptions)
770 Вызывает CommandDescriptions.Appendf(TEXT("' row %llu\n"), Command.ObjectRow)
```

<a id="sym-233207"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 773 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRemoveCompatibleExternalObject & Command)
```

AST · строки 773–776

```
775 Вызывает CommandDescriptions.Appendf(TEXT("    FRemoveCompatibleExternalObject: row %llu\n"), Command.ObjectRow)
```

<a id="sym-233208"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 778 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddInteractiveSyncFromWorldTag & Command)
```

AST · строки 778–781

```
780 Вызывает CommandDescriptions.Appendf(TEXT("    FAddInteractiveSyncFromWorldTag: row %llu\n"), Command.Row)
```

<a id="sym-233209"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 783 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

AST · строки 783–786

```
785 Вызывает CommandDescriptions.Appendf(TEXT("    FRemoveInteractiveSyncFromWorldTag: row %llu\n"), Command.Row)
```

<a id="sym-233210"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 788 · function

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddSyncFromWorldTag & Command)
```

AST · строки 788–791

```
790 Вызывает CommandDescriptions.Appendf(TEXT("    FAddSyncFromWorldTag: row %llu\n"), Command.Row)
```

<a id="sym-233211"></a>

## UE::Editor::DataStorage::FRecordCommands::PrintToString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 793 · function

```
FString UE::Editor::DataStorage::FRecordCommands::PrintToString(CompatibilityCommandBuffer::FCollection & Commands,bool bIncludeNops)
```

AST · строки 793–807

```
795 Объявляет — FRecordCommands Printer;
796 Если (bIncludeNops)
798   Записывает в Printer.bIncludeNops значение true
799   Вызывает Commands.Process(Printer)
801 Иначе
803   Записывает в Printer.bIncludeNops значение false
804   Вызывает Commands.Process(Printer)
806 Возвращает MoveTemp(Printer.CommandDescriptions)
```

<a id="sym-233212"></a>

## UE::Editor::DataStorage::FCommandOptimizer::FCommandOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 816 · function

```
UE::Editor::DataStorage::FCommandOptimizer::FCommandOptimizer(CompatibilityCommandBuffer::FOptimizer & InOptimizer,FScratchBuffer & InScratchBuffer)
```

AST · строки 816–820

```
818 Инициализирует — : Optimizer(InOptimizer) , ScratchBuffer(InScratchBuffer)
820 Пустое тело функции.
```

<a id="sym-233213"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 822 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddCompatibleUObject & Command)
```

AST · строки 822–857

```
824 Объявляет — int32 Count = FoldCommandsForAdd(Command);
827 Если (Count > 1)
829   Объявляет — TArrayView<RowHandle> Rows = ScratchBuffer.AllocateUninitializedArray<RowHandle>(Count);
830   Объявляет — TArrayView<TWeakObjectPtr<UObject>> Objects = ScratchBuffer.EmplaceArray<TWeakObjectPtr<UObject>>(Count);
832   Записывает в Rows[0] значение Command.Row
833   Записывает в Objects[0] значение Command.Object
835   Цикл — for (int32 Index = 1; Index < Count;)
837     Если (FAddCompatibleUObject* Right = Optimizer.GetRight().TryGet<FAddCompatibleUObject>())
839       Записывает в Rows[Index] значение Right->Row
840       Записывает в Objects[Index] значение Right->Object
841       Вызывает Optimizer.ReplaceRight<FNopCommand>()
842       Операция — ++Index
844     Вызывает Optimizer.MoveToNextRight()
846   Вызывает Optimizer.ReplaceLeft<FBatchAddCompatibleUObject>( FBatchAddCompatibleUObject { .ObjectArray = Objects.GetData(), .RowArray = Rows.GetData(), .Table = Command.Table, .Count = static_cast<uint32>(Count) })
855   Вызывает Optimizer.MoveLeftToRight()
```

<a id="sym-233214"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 859 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddCompatibleExternalObject & Command)
```

AST · строки 859–895

```
861 Объявляет — int32 Count = FoldCommandsForAdd(Command);
864 Если (Count > 1)
866   Объявляет — TArrayView<RowHandle> Rows = ScratchBuffer.AllocateUninitializedArray<RowHandle>(Count);
867   Объявляет — TArrayView<void*> Objects = ScratchBuffer.AllocateUninitializedArray<void*>(Count);
868   Объявляет — TArrayView<TWeakObjectPtr<const UScriptStruct>> TypeInfo = ScratchBuffer.EmplaceArray<TWeakObjectPtr<const UScriptStruct>>(Count);
870   Записывает в Rows[0] значение Command.Row
871   Записывает в Objects[0] значение Command.Object
872   Записывает в TypeInfo[0] значение Command.TypeInfo
874   Цикл — for (int32 Index = 1; Index < Count; ++Index)
876     Объявляет — FAddCompatibleExternalObject& Right = Optimizer.GetRight().Get<FAddCompatibleExternalObject>();
877     Записывает в Rows[Index] значение Right.Row
878     Записывает в Objects[Index] значение Right.Object
879     Записывает в TypeInfo[Index] значение Right.TypeInfo
880     Вызывает Optimizer.ReplaceRight<FNopCommand>()
881     Вызывает Optimizer.MoveToNextRight()
883   Вызывает Optimizer.GetLeft().Emplace<FBatchAddCompatibleExternalObject>( FBatchAddCompatibleExternalObject { .ObjectArray = Objects.GetData(), .TypeInfoArray = TypeInfo.GetData(), .RowArray = Rows.GetData(), .Table = Command.Table, .Count = static_cast<uint32>(Count) })
893   Вызывает Optimizer.MoveLeftToRight()
```

<a id="sym-233215"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 897 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FRemoveCompatibleUObject & Command)
```

AST · строки 897–915

```
901 Цикл с условием — while(Optimizer.IsValid())
903   Объявляет — RowHandle RightRow = FGetSourceRowHandle::Get(Optimizer.GetRight());
904   Если (RightRow == Command.ObjectRow)
906     Вызывает Optimizer.ReplaceRight<FNopCommand>()
907     Вызывает Optimizer.MoveToNextRight()
909   Иначе
911     Выходит из ближайшего цикла или switch — break;
914 Вызывает Optimizer.MoveLeftBeforeRight()
```

<a id="sym-233216"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 917 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FRemoveCompatibleExternalObject & Command)
```

AST · строки 917–935

```
921 Цикл с условием — while (Optimizer.IsValid())
923   Объявляет — RowHandle RightRow = FGetSourceRowHandle::Get(Optimizer.GetRight());
924   Если (RightRow == Command.ObjectRow)
926     Вызывает Optimizer.ReplaceRight<FNopCommand>()
927     Вызывает Optimizer.MoveToNextRight()
929   Иначе
931     Выходит из ближайшего цикла или switch — break;
934 Вызывает Optimizer.MoveLeftBeforeRight()
```

<a id="sym-233217"></a>

## UE::Editor::DataStorage::FCommandOptimizer::FoldCommandsForAdd

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 938 · function

```
int32 UE::Editor::DataStorage::FCommandOptimizer::FoldCommandsForAdd(const AddCommandType & Command)
```

AST · строки 938–1010

```
942 Объявляет — int32 Count = 1;
943 Объявляет — RowHandle SourceRow = Command.Row;
944 Цикл — for (; Optimizer.IsValid(); Optimizer.MoveToNextRight())
946   Объявляет — const CompatibilityCommandBuffer::TCommandVariant& TargetCommand = Optimizer.GetRight();
947   Если (const AddCommandType* Right = TargetCommand.TryGet<AddCommandType>())
949     Если (Right->Table == Command.Table)
951       Операция — ++Count
952       Записывает в SourceRow значение Right->Row
954     Иначе
957       Выходит из ближайшего цикла или switch — break;
960   Иначе
962     Объявляет — RowHandle TargetRow = FGetSourceRowHandle::Get(TargetCommand);
963     Если (TargetRow == SourceRow)
965       Если (TargetCommand.IsType<FAddSyncFromWorldTag>())
970         Вызывает Optimizer.ReplaceRight<FNopCommand>()
972       Иначе
972         Если (TargetCommand.IsType<FAddInteractiveSyncFromWorldTag>() || TargetCommand.IsType<FRemoveInteractiveSyncFromWorldTag>())
976           Вызывает RunRightOnRowCluster(SourceRow)
985           Если (Optimizer.GetRight().IsType<FNopCommand>())
988             Вызывает Optimizer.MoveToNextRight()
990           Если (Optimizer.GetRight().IsType<FRemoveInteractiveSyncFromWorldTag>() || Optimizer.GetRight().IsType<FAddSyncFromWorldTag>())
993             Вызывает Optimizer.ReplaceRight<FNopCommand>()
996         Иначе
999           Выходит из ближайшего цикла или switch — break;
1002     Иначе
1004       Выходит из ближайшего цикла или switch — break;
1008 Вызывает Optimizer.ResetRightNextToLeft()
1009 Возвращает Count
```

<a id="sym-233218"></a>

## UE::Editor::DataStorage::FCommandOptimizer::FoldSyncFromWorldTags

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1012 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::FoldSyncFromWorldTags(CompatibilityCommandBuffer::FOptimizer & Cluster)
```

AST · строки 1012–1070

```
1023 Цикл с условием — while (Cluster.IsValid())
1025   Объявляет — const CompatibilityCommandBuffer::TCommandVariant& Left = Cluster.GetLeft();
1026   Объявляет — const CompatibilityCommandBuffer::TCommandVariant& Right = Cluster.GetRight();
1028   Если (Left.IsType<FAddInteractiveSyncFromWorldTag>() && Right.IsType<FRemoveInteractiveSyncFromWorldTag>())
1030     Вызывает Cluster.ReplaceLeft<FNopCommand>()
1031     Вызывает Cluster.ReplaceRight<FNopCommand>()
1034     Вызывает Cluster.MoveLeftToRight()
1035     Вызывает Cluster.MoveToNextLeft()
1036     Цикл — for (; Cluster.IsValid(); Cluster.MoveToNextRight())
1038       Объявляет — const CompatibilityCommandBuffer::TCommandVariant& NewLeft = Cluster.GetLeft();
1039       Если (NewLeft.IsType<FAddInteractiveSyncFromWorldTag>() || NewLeft.IsType<FRemoveInteractiveSyncFromWorldTag>() || NewLeft.IsType<FAddSyncFromWorldTag>())
1043         Выходит из ближайшего цикла или switch — break;
1047   Иначе
1047     Если (Left.IsType<FRemoveInteractiveSyncFromWorldTag>() && Right.IsType<FAddInteractiveSyncFromWorldTag>())
1049       Вызывает Cluster.ReplaceLeft<FNopCommand>()
1050       Вызывает Cluster.MoveLeftToRight()
1052     Иначе
1052       Если ( (Left.IsType<FAddInteractiveSyncFromWorldTag>() && Right.IsType<FAddInteractiveSyncFromWorldTag>()) || // 3 (Left.IsType<FRemoveInteractiveSyncFromWorldTag>() && Right.IsType<FRemoveInteractiveSyncFromWorldTag>()) || // 4 (Left.IsType<FRemoveInteractiveSyncFromWorldTag>() && Right.IsType<FAddSyncFromWorldTag>()) || // 6 (Left.IsType<FAddSyncFromWorldTag>() && Right.IsType<FAddSyncFromWorldTag>()))
1058         Вызывает Cluster.ReplaceRight<FNopCommand>()
1059         Вызывает Cluster.MoveToNextRight()
1061       Иначе
1061         Если (Left.IsType<FAddInteractiveSyncFromWorldTag>() && Right.IsType<FAddSyncFromWorldTag>())
1063           Вызывает Cluster.MoveLeftToRight()
1065         Иначе
1067           Вызывает Cluster.MoveToNextRight()
```

<a id="sym-233219"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1072 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddInteractiveSyncFromWorldTag & Command)
```

AST · строки 1072–1076

```
1074 Объявляет — CompatibilityCommandBuffer::FOptimizer Range = CreateRangeOptimizer(Command.Row);
1075 Вызывает FoldSyncFromWorldTags(Range)
```

<a id="sym-233220"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1078 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

AST · строки 1078–1082

```
1080 Объявляет — CompatibilityCommandBuffer::FOptimizer Range = CreateRangeOptimizer(Command.Row);
1081 Вызывает FoldSyncFromWorldTags(Range)
```

<a id="sym-233221"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1084 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddSyncFromWorldTag & Command)
```

AST · строки 1084–1088

```
1086 Объявляет — CompatibilityCommandBuffer::FOptimizer Range = CreateRangeOptimizer(Command.Row);
1087 Вызывает FoldSyncFromWorldTags(Range)
```

<a id="sym-233222"></a>

## UE::Editor::DataStorage::FCommandOptimizer::CreateRangeOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1090 · function

```
CompatibilityCommandBuffer::FOptimizer UE::Editor::DataStorage::FCommandOptimizer::CreateRangeOptimizer(RowHandle RowCluster)
```

AST · строки 1090–1097

```
1092 Возвращает Optimizer.BranchOnLeft( [RowCluster](const CompatibilityCommandBuffer::TCommandVariant& Command) { return FGetSourceRowHandle::Get(Command) == RowCluster; })
```

<a id="sym-233223"></a>

## UE::Editor::DataStorage::FCommandOptimizer::CreateRangeOptimizer::__anon00214ade0d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1094 · function

```
UE::Editor::DataStorage::FCommandOptimizer::CreateRangeOptimizer::__anon00214ade0d02(const CompatibilityCommandBuffer::TCommandVariant& Command)
```

Лямбда AST · строки 1094–1096

```
1093 Захват лямбды — [RowCluster]
1095 Возвращает FGetSourceRowHandle::Get(Command) == RowCluster
```

<a id="sym-233224"></a>

## UE::Editor::DataStorage::FCommandOptimizer::RunRightOnRowCluster

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1099 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::RunRightOnRowCluster(RowHandle RowCluster)
```

AST · строки 1099–1111

```
1101 Объявляет — CompatibilityCommandBuffer::FOptimizer SubOptimizer = Optimizer.BranchOnRight( [RowCluster](const CompatibilityCommandBuffer::TCommandVariant& Command) { return FGetSourceRowHandle::Get(Command) == RowCluster; });
1106 Объявляет — FCommandOptimizer OptimizationSelector(SubOptimizer, ScratchBuffer);
1107 Если (SubOptimizer.IsValid())
1109   Вызывает Visit(OptimizationSelector, SubOptimizer.GetLeft())
```

<a id="sym-233225"></a>

## UE::Editor::DataStorage::FCommandOptimizer::RunRightOnRowCluster::__anon00214ade0e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1103 · function

```
UE::Editor::DataStorage::FCommandOptimizer::RunRightOnRowCluster::__anon00214ade0e02(const CompatibilityCommandBuffer::TCommandVariant& Command)
```

Лямбда AST · строки 1103–1105

```
1102 Захват лямбды — [RowCluster]
1104 Возвращает FGetSourceRowHandle::Get(Command) == RowCluster
```

<a id="sym-233226"></a>

## UE::Editor::DataStorage::FCommandOptimizer::Run

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.cpp, строка 1113 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::Run(CompatibilityCommandBuffer::FCollection & Commands,FScratchBuffer & ScratchBuffer)
```

AST · строки 1113–1123

```
1115 Объявляет — CompatibilityCommandBuffer::FOptimizer Optimizer(Commands);
1116 Объявляет — FCommandOptimizer OptimizationSelector(Optimizer, ScratchBuffer);
1117 Цикл с условием — while (Optimizer.IsValid())
1119   Вызывает Visit(OptimizationSelector, Optimizer.GetLeft())
1120   Вызывает Optimizer.MoveToNextLeft()
1121   Вызывает Optimizer.ResetRightNextToLeft()
```

<a id="sym-233227"></a>

## UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 43 · prototype

```
UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0234.md#sym-233120)

<a id="sym-233228"></a>

## UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 44 · prototype

```
UE::Editor::DataStorage::FObjectTypeInfo::FObjectTypeInfo(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0234.md#sym-233121)

<a id="sym-233229"></a>

## UE::Editor::DataStorage::FObjectTypeInfo::GetFName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 46 · prototype

```
FName UE::Editor::DataStorage::FObjectTypeInfo::GetFName() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233122)

<a id="sym-233230"></a>

## UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 62 · prototype

```
FTypeInfoReinstanced * UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObject(TArrayView<FTypeInfoReinstanced> Range,const TWeakObjectPtr<T> & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233123)

<a id="sym-233231"></a>

## UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObjectRecursively

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 64 · prototype

```
TWeakObjectPtr<T> UE::Editor::DataStorage::FTypeBatchInfoReinstanced::FindObjectRecursively(TArrayView<FTypeInfoReinstanced> Range,const TWeakObjectPtr<T> & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233125)

<a id="sym-233232"></a>

## UE::Editor::DataStorage::FAddSyncFromWorldTag::GetType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 159 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAddSyncFromWorldTag::GetType()
```

[Разбор связанной реализации](symbols-0234.md#sym-233116)

<a id="sym-233233"></a>

## UE::Editor::DataStorage::FAddSyncFromWorldTag::GetTypeAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 160 · prototype

```
const UScriptStruct ** UE::Editor::DataStorage::FAddSyncFromWorldTag::GetTypeAddress()
```

[Разбор связанной реализации](symbols-0234.md#sym-233117)

<a id="sym-233234"></a>

## UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 168 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetType()
```

[Разбор связанной реализации](symbols-0234.md#sym-233118)

<a id="sym-233235"></a>

## UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetTypeAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 169 · prototype

```
const UScriptStruct ** UE::Editor::DataStorage::FAddInteractiveSyncFromWorldTag::GetTypeAddress()
```

[Разбор связанной реализации](symbols-0234.md#sym-233119)

<a id="sym-233236"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::FPatchCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 211 · prototype

```
UE::Editor::DataStorage::FPatchData::FPatchCommand::FPatchCommand(TArrayView<FTypeInfoReinstanced> & InReinstances)
```

[Разбор связанной реализации](symbols-0234.md#sym-233126)

<a id="sym-233237"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 214 · function

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(T &)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-233238"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 216 · prototype

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(FRegisterTypeTableAssociation & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233127)

<a id="sym-233239"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 217 · prototype

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(FAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233128)

<a id="sym-233240"></a>

## UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 218 · prototype

```
void UE::Editor::DataStorage::FPatchData::FPatchCommand::operator ()(FBatchAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233129)

<a id="sym-233241"></a>

## UE::Editor::DataStorage::FPatchData::IsPatchingRequired

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 223 · prototype

```
bool UE::Editor::DataStorage::FPatchData::IsPatchingRequired(const CompatibilityCommandBuffer::FCollection & Commands)
```

[Разбор связанной реализации](symbols-0234.md#sym-233130)

<a id="sym-233242"></a>

## UE::Editor::DataStorage::FPatchData::RunPatch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 224 · prototype

```
void UE::Editor::DataStorage::FPatchData::RunPatch(CompatibilityCommandBuffer::FCollection & Commands,UEditorDataStorageCompatibility & StorageCompat,FScratchBuffer & ScratchBuffer)
```

[Разбор связанной реализации](symbols-0234.md#sym-233131)

<a id="sym-233243"></a>

## UE::Editor::DataStorage::FPrepareCommands::FPrepareCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 231 · prototype

```
UE::Editor::DataStorage::FPrepareCommands::FPrepareCommands(ICoreProvider & InStorage,UEditorDataStorageCompatibility & InStorageCompat,CompatibilityCommandBuffer::FCollection & InCommands)
```

[Разбор связанной реализации](symbols-0234.md#sym-233134)

<a id="sym-233244"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 235 · function

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(T &)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-233245"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 236 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddCompatibleUObject & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233135)

<a id="sym-233246"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 237 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddCompatibleExternalObject & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233136)

<a id="sym-233247"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 238 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FRemoveCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233137)

<a id="sym-233248"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 239 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FRemoveCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233138)

<a id="sym-233249"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 240 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233143)

<a id="sym-233250"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 241 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FRemoveInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233140)

<a id="sym-233251"></a>

## UE::Editor::DataStorage::FPrepareCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 242 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::operator ()(FAddSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233139)

<a id="sym-233252"></a>

## UE::Editor::DataStorage::FPrepareCommands::RunPreparation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 249 · prototype

```
void UE::Editor::DataStorage::FPrepareCommands::RunPreparation(ICoreProvider & Storage,UEditorDataStorageCompatibility & StorageCompat,CompatibilityCommandBuffer::FCollection & Commands)
```

[Разбор связанной реализации](symbols-0234.md#sym-233141)

<a id="sym-233253"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 257 · function

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const T &)
```

AST · строки 257–257

```
257 Возвращает InvalidRowHandle
```

<a id="sym-233254"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 258 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233144)

<a id="sym-233255"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 259 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233145)

<a id="sym-233256"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 260 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FCreateMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233146)

<a id="sym-233257"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 261 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRestoreMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233147)

<a id="sym-233258"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 262 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FDestroyMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233148)

<a id="sym-233259"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 263 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRemoveCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233149)

<a id="sym-233260"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 264 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRemoveCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233150)

<a id="sym-233261"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 265 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233152)

<a id="sym-233262"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 266 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233153)

<a id="sym-233263"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 267 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::operator ()(const FAddSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233154)

<a id="sym-233264"></a>

## UE::Editor::DataStorage::FGetSourceRowHandle::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 268 · prototype

```
RowHandle UE::Editor::DataStorage::FGetSourceRowHandle::Get(const CompatibilityCommandBuffer::TCommandVariant & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233151)

<a id="sym-233265"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 278 · function

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const T &)
```

AST · строки 278–278

```
278 Возвращает CompatibilityCommandBuffer::TCommandVariant::template IndexOfType<T>()
```

<a id="sym-233266"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 281 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FBatchAddCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233155)

Комментарий исходника

```
FAddCompatibleUObject group
```

<a id="sym-233267"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 282 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233156)

<a id="sym-233268"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 283 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FBatchAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233157)

<a id="sym-233269"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 284 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FCreateMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233158)

<a id="sym-233270"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 285 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRestoreMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233159)

<a id="sym-233271"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 286 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FDestroyMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233160)

<a id="sym-233272"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 287 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRemoveCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233161)

<a id="sym-233273"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 288 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRemoveCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233162)

<a id="sym-233274"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 290 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233163)

Комментарий исходника

```
FAddInteractiveSyncFromWorldTag group
```

<a id="sym-233275"></a>

## UE::Editor::DataStorage::FGetCommandGroupId::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 291 · prototype

```
SIZE_T UE::Editor::DataStorage::FGetCommandGroupId::Get(const CompatibilityCommandBuffer::TCommandVariant & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233164)

<a id="sym-233276"></a>

## UE::Editor::DataStorage::FSorter::SortCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 296 · prototype

```
void UE::Editor::DataStorage::FSorter::SortCommands(CompatibilityCommandBuffer::FCollection & Commands)
```

[Разбор связанной реализации](symbols-0234.md#sym-233165)

<a id="sym-233277"></a>

## UE::Editor::DataStorage::FCommandProcessor::FCommandProcessor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 302 · prototype

```
UE::Editor::DataStorage::FCommandProcessor::FCommandProcessor(ICoreProvider & InStorage,UEditorDataStorageCompatibility & InStorageCompatibility)
```

[Разбор связанной реализации](symbols-0234.md#sym-233167)

<a id="sym-233278"></a>

## UE::Editor::DataStorage::FCommandProcessor::SetupRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 304 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::SetupRow(ICoreProvider & Storage,UEditorDataStorageCompatibility & StorageCompatibility,RowHandle Row,UObject * Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233168)

<a id="sym-233279"></a>

## UE::Editor::DataStorage::FCommandProcessor::SetupRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 306 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::SetupRow(ICoreProvider & Storage,UEditorDataStorageCompatibility & StorageCompatibility,RowHandle Row,void * Object,TWeakObjectPtr<const UScriptStruct> TypeInfo)
```

[Разбор связанной реализации](symbols-0234.md#sym-233169)

<a id="sym-233280"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 309 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FNopCommand &)
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-233281"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 310 · function

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FTypeInfoReinstanced &)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-233282"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 311 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FTypeBatchInfoReinstanced & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233170)

<a id="sym-233283"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 312 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRegisterTypeTableAssociation & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233173)

<a id="sym-233284"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 313 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRegisterObjectAddedCallback & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233174)

<a id="sym-233285"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 314 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FUnregisterObjectAddedCallback & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233175)

<a id="sym-233286"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 315 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddCompatibleUObject & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233177)

<a id="sym-233287"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 316 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FBatchAddCompatibleUObject & Batch)
```

[Разбор связанной реализации](symbols-0234.md#sym-233179)

<a id="sym-233288"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 317 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddCompatibleExternalObject & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233181)

<a id="sym-233289"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 318 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FBatchAddCompatibleExternalObject & Object)
```

[Разбор связанной реализации](symbols-0234.md#sym-233183)

<a id="sym-233290"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 319 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FCreateMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233185)

<a id="sym-233291"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 320 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRestoreMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233186)

<a id="sym-233292"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 321 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FDestroyMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233187)

<a id="sym-233293"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 322 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRemoveCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233188)

<a id="sym-233294"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 323 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRemoveCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233189)

<a id="sym-233295"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 324 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233190)

<a id="sym-233296"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 325 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FRemoveInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233191)

<a id="sym-233297"></a>

## UE::Editor::DataStorage::FCommandProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 326 · prototype

```
void UE::Editor::DataStorage::FCommandProcessor::operator ()(FAddSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233192)

<a id="sym-233298"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 335 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FNopCommand & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233193)

<a id="sym-233299"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 336 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FTypeInfoReinstanced & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233194)

<a id="sym-233300"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 337 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FTypeBatchInfoReinstanced & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233195)

<a id="sym-233301"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 338 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRegisterTypeTableAssociation & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233196)

<a id="sym-233302"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 339 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRegisterObjectAddedCallback & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233197)

<a id="sym-233303"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 340 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FUnregisterObjectAddedCallback & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233198)

<a id="sym-233304"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 341 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233199)

<a id="sym-233305"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 342 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FBatchAddCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233200)

<a id="sym-233306"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 343 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233201)

<a id="sym-233307"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 344 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FBatchAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233202)

<a id="sym-233308"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 345 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FCreateMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233203)

<a id="sym-233309"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 346 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRestoreMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233204)

<a id="sym-233310"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 347 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FDestroyMemento & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233205)

<a id="sym-233311"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 348 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRemoveCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233206)

<a id="sym-233312"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 349 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRemoveCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233207)

<a id="sym-233313"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 350 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233208)

<a id="sym-233314"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 351 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233209)

<a id="sym-233315"></a>

## UE::Editor::DataStorage::FRecordCommands::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 352 · prototype

```
void UE::Editor::DataStorage::FRecordCommands::operator ()(const FAddSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233210)

<a id="sym-233316"></a>

## UE::Editor::DataStorage::FRecordCommands::PrintToString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 357 · prototype

```
FString UE::Editor::DataStorage::FRecordCommands::PrintToString(CompatibilityCommandBuffer::FCollection & Commands,bool bIncludeNops)
```

[Разбор связанной реализации](symbols-0234.md#sym-233211)

<a id="sym-233317"></a>

## UE::Editor::DataStorage::FCommandOptimizer::FCommandOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 365 · prototype

```
UE::Editor::DataStorage::FCommandOptimizer::FCommandOptimizer(CompatibilityCommandBuffer::FOptimizer & InOptimizer,FScratchBuffer & InScratchBuffer)
```

[Разбор связанной реализации](symbols-0234.md#sym-233212)

Комментарий исходника

```
TODO: Allow [add object + restore memento] to be folded into one and [create memento + remove object].
Not sure how that will fit into the batch add though.
```

<a id="sym-233318"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 368 · function

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const T &)
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-233319"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 369 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233213)

<a id="sym-233320"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 370 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233214)

<a id="sym-233321"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 371 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FRemoveCompatibleUObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233215)

<a id="sym-233322"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 372 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FRemoveCompatibleExternalObject & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233216)

<a id="sym-233323"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 373 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233219)

<a id="sym-233324"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 374 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FRemoveInteractiveSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233220)

<a id="sym-233325"></a>

## UE::Editor::DataStorage::FCommandOptimizer::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 375 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::operator ()(const FAddSyncFromWorldTag & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233221)

<a id="sym-233326"></a>

## UE::Editor::DataStorage::FCommandOptimizer::FoldCommandsForAdd

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 381 · prototype

```
int32 UE::Editor::DataStorage::FCommandOptimizer::FoldCommandsForAdd(const AddCommandType & Command)
```

[Разбор связанной реализации](symbols-0234.md#sym-233217)

<a id="sym-233327"></a>

## UE::Editor::DataStorage::FCommandOptimizer::FoldSyncFromWorldTags

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 382 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::FoldSyncFromWorldTags(CompatibilityCommandBuffer::FOptimizer & Cluster)
```

[Разбор связанной реализации](symbols-0234.md#sym-233218)

<a id="sym-233328"></a>

## UE::Editor::DataStorage::FCommandOptimizer::CreateRangeOptimizer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 387 · prototype

```
CompatibilityCommandBuffer::FOptimizer UE::Editor::DataStorage::FCommandOptimizer::CreateRangeOptimizer(RowHandle RowCluster)
```

[Разбор связанной реализации](symbols-0234.md#sym-233222)

Комментарий исходника

```
Creates a new optimizer starting at the left of the current optimizer that will run only as long as commands on the right use 
the same row as the provided argument.
```

<a id="sym-233329"></a>

## UE::Editor::DataStorage::FCommandOptimizer::RunRightOnRowCluster

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 389 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::RunRightOnRowCluster(RowHandle RowCluster)
```

[Разбор связанной реализации](symbols-0234.md#sym-233224)

Комментарий исходника

```
Keeps processing a subset of commands until the right no longer has a command with the provided source row.
```

<a id="sym-233330"></a>

## UE::Editor::DataStorage::FCommandOptimizer::Run

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Commands/EditorDataStorageCompatibilityCommands.h, строка 390 · prototype

```
void UE::Editor::DataStorage::FCommandOptimizer::Run(CompatibilityCommandBuffer::FCollection & Commands,FScratchBuffer & ScratchBuffer)
```

[Разбор связанной реализации](symbols-0234.md#sym-233226)

<a id="sym-233331"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 14 · function

```
DECLARE_LOG_CATEGORY_CLASS(LogTedsObjectReinstancing,Log,Log)
```

Границы Ctags · строки 14–19

```
18 Пустое тело функции.
```

<a id="sym-233332"></a>

## UTedsObjectReinstancingManager::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 21 · function

```
void UTedsObjectReinstancingManager::Initialize(UEditorDataStorage & InDataStorage,UEditorDataStorageCompatibility & InDataStorageCompatibility)
```

AST · строки 21–37

```
23 Объявляет — using namespace UE::Editor::DataStorage;
25 Записывает в DataStorage значение &InDataStorage
26 Записывает в DataStorageCompatibility значение &InDataStorageCompatibility
28 Записывает в UpdateCompletedCallbackHandle значение DataStorage->OnUpdateCompleted().AddUObject(this, &UTedsObjectReinstancingManager::UpdateCompleted)
30 Записывает в ReinstancingCallbackHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddUObject(this, &UTedsObjectReinstancingManager::HandleOnObjectsReinstanced)
32 Записывает в ObjectRemovedCallbackHandle значение DataStorageCompatibility->RegisterObjectRemovedCallback( [this](const void* Object, const FObjectTypeInfo& TypeInfo, RowHandle Row) { HandleOnObjectPreRemoved(Object, TypeInfo, Row); })
```

<a id="sym-233333"></a>

## UTedsObjectReinstancingManager::Initialize::__anon589ab18b0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 34 · function

```
UTedsObjectReinstancingManager::Initialize::__anon589ab18b0102(const void* Object, const FObjectTypeInfo& TypeInfo, RowHandle Row)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [this]
35 Вызывает HandleOnObjectPreRemoved(Object, TypeInfo, Row)
```

<a id="sym-233334"></a>

## UTedsObjectReinstancingManager::Deinitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 39 · function

```
void UTedsObjectReinstancingManager::Deinitialize()
```

AST · строки 39–47

```
41 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(ReinstancingCallbackHandle)
42 Вызывает DataStorageCompatibility->UnregisterObjectRemovedCallback(ObjectRemovedCallbackHandle)
43 Вызывает DataStorage->OnUpdateCompleted().Remove(UpdateCompletedCallbackHandle)
45 Записывает в DataStorageCompatibility значение nullptr
46 Записывает в DataStorage значение nullptr
```

<a id="sym-233335"></a>

## UTedsObjectReinstancingManager::UpdateCompleted

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 49 · function

```
void UTedsObjectReinstancingManager::UpdateCompleted()
```

AST · строки 49–59

```
51 Объявляет — using namespace UE::Editor::DataStorage;
53 Объявляет — FMementoSystem& MementoSystem = DataStorage->GetEnvironment().GetMementoSystem();
54 Цикл — for (TMap<const void*, RowHandle>::TConstIterator It = OldObjectToMementoMap.CreateConstIterator(); It; ++It)
56   Вызывает MementoSystem.DestroyMemento(It.Value())
58 Вызывает OldObjectToMementoMap.Reset()
```

<a id="sym-233336"></a>

## UTedsObjectReinstancingManager::HandleOnObjectPreRemoved

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 61 · function

```
void UTedsObjectReinstancingManager::HandleOnObjectPreRemoved(const void * Object,const UE::Editor::DataStorage::FObjectTypeInfo & TypeInfo,UE::Editor::DataStorage::RowHandle ObjectRow)
```

AST · строки 61–69

```
67 Объявляет — UE::Editor::DataStorage::RowHandle Memento = DataStorage->GetEnvironment().GetMementoSystem().CreateMemento(ObjectRow);
68 Вызывает OldObjectToMementoMap.Add(Object, Memento)
```

<a id="sym-233337"></a>

## UTedsObjectReinstancingManager::HandleOnObjectsReinstanced

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.cpp, строка 71 · function

```
void UTedsObjectReinstancingManager::HandleOnObjectsReinstanced(const FCoreUObjectDelegates::FReplacementObjectMap & ObjectReplacementMap)
```

AST · строки 71–102

```
74 Объявляет — using namespace UE::Editor::DataStorage;
76 Объявляет — ICoreProvider* Interface = DataStorage;
77 Цикл — for (FCoreUObjectDelegates::FReplacementObjectMap::TConstIterator Iter = ObjectReplacementMap.CreateConstIterator(); Iter; ++Iter)
79   Объявляет — const void* PreDeleteObject = Iter->Key;
80   Если (const RowHandle* MementoRowPtr = OldObjectToMementoMap.Find(PreDeleteObject))
82     Объявляет — RowHandle Memento = *MementoRowPtr;
84     Объявляет — UObject* NewInstanceObject = Iter->Value;
85     Если (NewInstanceObject == nullptr)
87       Переходит к следующей итерации — continue;
90     Объявляет — RowHandle NewObjectRow = DataStorageCompatibility->FindRowWithCompatibleObjectExplicit(NewInstanceObject);
93     Если (!Interface->IsRowAvailable(NewObjectRow))
95       Записывает в NewObjectRow значение DataStorageCompatibility->AddCompatibleObjectExplicit(NewInstanceObject)
99     Вызывает DataStorage->GetEnvironment().GetMementoSystem().RestoreMemento(Memento, NewObjectRow)
```

<a id="sym-233338"></a>

## UTedsObjectReinstancingManager::UTedsObjectReinstancingManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.h, строка 27 · prototype

```
UTedsObjectReinstancingManager::UTedsObjectReinstancingManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-233339"></a>

## UTedsObjectReinstancingManager::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.h, строка 29 · prototype

```
void UTedsObjectReinstancingManager::Initialize(UEditorDataStorage & InDataStorage,UEditorDataStorageCompatibility & InDataStorageCompatibility)
```

[Разбор связанной реализации](symbols-0234.md#sym-233332)

<a id="sym-233340"></a>

## UTedsObjectReinstancingManager::Deinitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.h, строка 30 · prototype

```
void UTedsObjectReinstancingManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0234.md#sym-233334)

<a id="sym-233341"></a>

## UTedsObjectReinstancingManager::UpdateCompleted

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.h, строка 33 · prototype

```
void UTedsObjectReinstancingManager::UpdateCompleted()
```

[Разбор связанной реализации](symbols-0234.md#sym-233335)

<a id="sym-233342"></a>

## UTedsObjectReinstancingManager::HandleOnObjectPreRemoved

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.h, строка 34 · prototype

```
void UTedsObjectReinstancingManager::HandleOnObjectPreRemoved(const void * Object,const UE::Editor::DataStorage::FObjectTypeInfo & TypeInfo,UE::Editor::DataStorage::RowHandle ObjectRow)
```

[Разбор связанной реализации](symbols-0234.md#sym-233336)

<a id="sym-233343"></a>

## UTedsObjectReinstancingManager::HandleOnObjectsReinstanced

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementObjectReinstancingManager.h, строка 38 · prototype

```
void UTedsObjectReinstancingManager::HandleOnObjectsReinstanced(const FCoreUObjectDelegates::FReplacementObjectMap & ObjectReplacementMap)
```

[Разбор связанной реализации](symbols-0234.md#sym-233337)

<a id="sym-233344"></a>

## UObjectNameDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectNameQueries.cpp, строка 12 · function

```
void UObjectNameDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

Передаёт управление RegisterUObjectAddNameColumn с аргументами DataStorage. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает RegisterUObjectAddNameColumn(DataStorage)
```

<a id="sym-233345"></a>

## UObjectNameDataStorageFactory::RegisterUObjectAddNameColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectNameQueries.cpp, строка 17 · function

```
void UObjectNameDataStorageFactory::RegisterUObjectAddNameColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 17–37

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync UObject Name to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](const FTypedElementUObjectColumn& Object, FUObjectIdNameColumn& IdName) { if (UObject* ObjectInstance = Object.Object.Get()) { IdName.IdName = ObjectInstance->GetFName(); } } ) .Where() .All<FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-233346"></a>

## UObjectNameDataStorageFactory::RegisterUObjectAddNameColumn::__anon87f4559f0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectNameQueries.cpp, строка 27 · function

```
UObjectNameDataStorageFactory::RegisterUObjectAddNameColumn::__anon87f4559f0102(const FTypedElementUObjectColumn& Object, FUObjectIdNameColumn& IdName)
```

Лямбда AST · строки 27–32

```
26 Захват лямбды — []
28 Если (UObject* ObjectInstance = Object.Object.Get())
30   Записывает в IdName.IdName значение ObjectInstance->GetFName()
```

<a id="sym-233347"></a>

## UObjectNameDataStorageFactory::~UObjectNameDataStorageFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectNameQueries.h, строка 16 · prototype

```
UObjectNameDataStorageFactory::~UObjectNameDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233348"></a>

## UObjectNameDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectNameQueries.h, строка 18 · prototype

```
void UObjectNameDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0234.md#sym-233344)

<a id="sym-233349"></a>

## UObjectNameDataStorageFactory::RegisterUObjectAddNameColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectNameQueries.h, строка 25 · prototype

```
void UObjectNameDataStorageFactory::RegisterUObjectAddNameColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233345)

Комментарий исходника

```
Adds the Name columns to new actors that do not have one already.
```

<a id="sym-233350"></a>

## UObjectWorldDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 12 · function

```
void UObjectWorldDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 12–17

```
14 Вызывает RegisterAddWorldColumn(DataStorage)
15 Вызывает RegisterUpdateOrRemoveWorldColumn(DataStorage)
16 Вызывает RegisterPIEWorldSyncQueries(DataStorage)
```

<a id="sym-233351"></a>

## UObjectWorldDataStorageFactory::RegisterAddWorldColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 19 · function

```
void UObjectWorldDataStorageFactory::RegisterAddWorldColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 19–44

```
21 Объявляет — using namespace UE::Editor::DataStorage::Queries;
23 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add world column to UObject"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { // Not all objects, in particular actors, are always correctly cleaned up, resulting in dangling // pointers in TEDS. if (UObject* ObjectInstance = Object.Object.Get()) { if (UWorld* World = ObjectInstance->GetWorld()) { Context.AddColumn(Row, FTypedElementWorldColumn{ .World = World }); } } }) .Where() .All<FTypedElementSyncFromWorldTag>() .None<FTypedElementWorldColumn, FTypedElementClassDefaultObjectTag>() .Compile())
```

<a id="sym-233352"></a>

## UObjectWorldDataStorageFactory::RegisterAddWorldColumn::__anond3d211a60102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 29 · function

```
UObjectWorldDataStorageFactory::RegisterAddWorldColumn::__anond3d211a60102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 29–39

```
28 Захват лямбды — []
32 Если (UObject* ObjectInstance = Object.Object.Get())
34   Если (UWorld* World = ObjectInstance->GetWorld())
36     Вызывает Context.AddColumn(Row, FTypedElementWorldColumn{ .World = World })
```

<a id="sym-233353"></a>

## UObjectWorldDataStorageFactory::RegisterUpdateOrRemoveWorldColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 46 · function

```
void UObjectWorldDataStorageFactory::RegisterUpdateOrRemoveWorldColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 46–72

```
48 Объявляет — using namespace UE::Editor::DataStorage::Queries;
50 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync UObject's world to column"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FTypedElementWorldColumn& World) { // Not all objects, in particular actors, are always correctly cleaned up, resulting in dangling // pointers in TEDS. if (UObject* ObjectInstance = Object.Object.Get()) { if (UWorld* UObjectWorld = ObjectInstance->GetWorld()) { World.World = UObjectWorld; return; } } Context.RemoveColumns<FTypedElementWorldColumn>(Row); }) .Where() .All<FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-233354"></a>

## UObjectWorldDataStorageFactory::RegisterUpdateOrRemoveWorldColumn::__anond3d211a60202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 56 · function

```
UObjectWorldDataStorageFactory::RegisterUpdateOrRemoveWorldColumn::__anond3d211a60202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FTypedElementWorldColumn& World)
```

Лямбда AST · строки 56–68

```
55 Захват лямбды — []
59 Если (UObject* ObjectInstance = Object.Object.Get())
61   Если (UWorld* UObjectWorld = ObjectInstance->GetWorld())
63     Записывает в World.World значение UObjectWorld
64     Завершает вызов без значения
67 Вызывает Context.RemoveColumns<FTypedElementWorldColumn>(Row)
```

<a id="sym-233355"></a>

## UObjectWorldDataStorageFactory::RegisterPIEWorldSyncQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 74 · function

```
void UObjectWorldDataStorageFactory::RegisterPIEWorldSyncQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 74–100

```
76 Объявляет — using namespace UE::Editor::DataStorage::Queries;
78 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync PIE Object Tag"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PostUpdate)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementWorldColumn& WorldColumn) { if (UWorld* World = WorldColumn.World.Get()) { if (World->IsPlayInEditor()) { Context.AddColumns<FPieObjectTag>(Row); } else { Context.RemoveColumns<FPieObjectTag>(Row); } } }) .Where() .All<FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-233356"></a>

## UObjectWorldDataStorageFactory::RegisterPIEWorldSyncQueries::__anond3d211a60302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.cpp, строка 84 · function

```
UObjectWorldDataStorageFactory::RegisterPIEWorldSyncQueries::__anond3d211a60302(IQueryContext& Context, RowHandle Row, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 84–96

```
83 Захват лямбды — []
85 Если (UWorld* World = WorldColumn.World.Get())
87   Если (World->IsPlayInEditor())
89     Вызывает Context.AddColumns<FPieObjectTag>(Row)
91   Иначе
93     Вызывает Context.RemoveColumns<FPieObjectTag>(Row)
```

<a id="sym-233357"></a>

## UObjectWorldDataStorageFactory::~UObjectWorldDataStorageFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.h, строка 16 · prototype

```
UObjectWorldDataStorageFactory::~UObjectWorldDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233358"></a>

## UObjectWorldDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.h, строка 18 · prototype

```
void UObjectWorldDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0234.md#sym-233350)

<a id="sym-233359"></a>

## UObjectWorldDataStorageFactory::RegisterAddWorldColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.h, строка 25 · prototype

```
void UObjectWorldDataStorageFactory::RegisterAddWorldColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233351)

Комментарий исходника

```
Checks rows with UObjects that don't have a world column yet if one needs to be added whenever
the row is marked for updates.
```

<a id="sym-233360"></a>

## UObjectWorldDataStorageFactory::RegisterUpdateOrRemoveWorldColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.h, строка 30 · prototype

```
void UObjectWorldDataStorageFactory::RegisterUpdateOrRemoveWorldColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233353)

Комментарий исходника

```
Updates the world column with the world in the UObject or removes it if there's no world associated
with the UObject anymore.
```

<a id="sym-233361"></a>

## UObjectWorldDataStorageFactory::RegisterPIEWorldSyncQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Compatibility/TypedElementUObjectWorldQueries.h, строка 32 · prototype

```
void UObjectWorldDataStorageFactory::RegisterPIEWorldSyncQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233355)

<a id="sym-233362"></a>

## UE::Editor::DataStorage::Private::GetTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 20 · function

```
const UStruct * UE::Editor::DataStorage::Private::GetTypeInfo(const TWeakObjectPtr<const UClass> & TypeInfo)
```

Возвращает результат TypeInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TypeInfo.Get()
```

<a id="sym-233363"></a>

## UE::Editor::DataStorage::Private::GetTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 21 · function

```
const UStruct * UE::Editor::DataStorage::Private::GetTypeInfo(const TWeakObjectPtr<const UScriptStruct> & TypeInfo)
```

Возвращает результат TypeInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TypeInfo.Get()
```

<a id="sym-233364"></a>

## UE::Editor::DataStorage::Private::GetTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 22 · function

```
const UStruct * UE::Editor::DataStorage::Private::GetTypeInfo(const TObjectPtr<const UClass> & TypeInfo)
```

AST · строки 22–22

```
22 Возвращает TypeInfo
```

<a id="sym-233365"></a>

## UE::Editor::DataStorage::Private::GetTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 23 · function

```
const UStruct * UE::Editor::DataStorage::Private::GetTypeInfo(const TObjectPtr<const UScriptStruct> & TypeInfo)
```

AST · строки 23–23

```
23 Возвращает TypeInfo
```

<a id="sym-233366"></a>

## UE::Editor::DataStorage::Private::GetTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 24 · function

```
const UStruct * UE::Editor::DataStorage::Private::GetTypeInfo(const UClass * TypeInfo)
```

AST · строки 24–24

```
24 Возвращает TypeInfo
```

<a id="sym-233367"></a>

## UE::Editor::DataStorage::Private::GetTypeInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 25 · function

```
const UStruct * UE::Editor::DataStorage::Private::GetTypeInfo(const UScriptStruct * TypeInfo)
```

AST · строки 25–25

```
25 Возвращает TypeInfo
```

<a id="sym-233368"></a>

## UE::Editor::DataStorage::Private::PrintObjectTypeInformation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 28 · function

```
void UE::Editor::DataStorage::Private::PrintObjectTypeInformation(ICoreProvider * DataStorage,FString Message,FOutputDevice & Output)
```

AST · строки 28–63

```
30 Объявляет — using namespace UE::Editor::DataStorage::Queries;
32 Объявляет — static QueryHandle Query = DataStorage->RegisterQuery( Select() .ReadOnly<TypeInfoType>() .Compile());
37 Если (Query != InvalidQueryHandle)
39   Вызывает DataStorage->RunQuery(Query, CreateDirectQueryCallbackBinding( [&Output, &Message](IDirectQueryContext& Context, const TypeInfoType* Types) { Message.Reset(); Message += TEXT("  Batch start\n"); TConstArrayView<TypeInfoType> TypeList(Types, Context.GetRowCount()); for (const TypeInfoType& Type : TypeList) { if (const UStruct* TypeInfo = GetTypeInfo(Type.TypeInfo)) { Message += TEXT("    Type: "); TypeInfo->AppendName(Message); Message += TEXT('\n'); } else { Message += TEXT("    Type: [Invalid]\n"); } } Message += TEXT("  Batch end\n"); Output.Log(Message); }))
```

<a id="sym-233369"></a>

## UE::Editor::DataStorage::Private::PrintObjectTypeInformation::__anon6a89c0af0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 41 · function

```
UE::Editor::DataStorage::Private::PrintObjectTypeInformation::__anon6a89c0af0102(IDirectQueryContext& Context, const TypeInfoType* Types)
```

Лямбда AST · строки 41–61

```
40 Захват лямбды — [&Output, &Message]
42 Вызывает Message.Reset()
43 Обновляет Message операцией += с TEXT("  Batch start\n")
45 Объявляет — TConstArrayView<TypeInfoType> TypeList(Types, Context.GetRowCount());
46 Перебор — for (const TypeInfoType& Type : TypeList)
48   Если (const UStruct* TypeInfo = GetTypeInfo(Type.TypeInfo))
50     Обновляет Message операцией += с TEXT("    Type: ")
51     Вызывает TypeInfo->AppendName(Message)
52     Обновляет Message операцией += с TEXT('\n')
54   Иначе
56     Обновляет Message операцией += с TEXT("    Type: [Invalid]\n")
59 Обновляет Message операцией += с TEXT("  Batch end\n")
60 Вызывает Output.Log(Message)
```

<a id="sym-233370"></a>

## UE::Editor::DataStorage::Private::PrintObjectLabels

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 66 · function

```
void UE::Editor::DataStorage::Private::PrintObjectLabels(FOutputDevice & Output)
```

AST · строки 66–129

```
68 Объявляет — using namespace UE::Editor::DataStorage::Queries;
70 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
72   Объявляет — static QueryHandle LabelQuery = [DataStorage] { if constexpr (sizeof...(Conditions) > 0) { return DataStorage->RegisterQuery( Select() .ReadOnly<FTypedElementUObjectColumn, FTypedElementLabelColumn>() .Where() .All(Conditions::StaticStruct()...) .Compile()); } else { return DataStorage->RegisterQuery( Select() .ReadOnly<FTypedElementUObjectColumn, FTypedElementLabelColumn>() .Compile()); } }();
92   Если (LabelQuery != InvalidQueryHandle)
94     Объявляет — FString Message;
95     Вызывает DataStorage->RunQuery(LabelQuery, CreateDirectQueryCallbackBinding( [&Output, &Message](IDirectQueryContext& Context, const FTypedElementUObjectColumn* Objects, const FTypedElementLabelColumn* Labels) { const uint32 Count = Context.GetRowCount(); const FTypedElementLabelColumn* LabelsIt = Labels; int32 CharacterCount = 2; // Initial blank space and new line. // Reserve memory first to avoid repeated memory allocations. for (uint32 Index = 0; Index < Count; ++Index) { CharacterCount += 4 /* Indention */ + 16 /* Hex address of actor */ + 2 /* Colon and space */ + LabelsIt->Label.Len() + 1 /* Trailing new line */; ++LabelsIt; } Message.Reset(CharacterCount); Message = TEXT(" \n"); LabelsIt = Labels; for (uint32 Index = 0; Index < Count; ++Index) { Message.Appendf(TEXT("    0x%p: %s\n"), Objects->Object.Get(), *LabelsIt->Label); ++LabelsIt; ++Objects; } Output.Log(Message); }))
```

<a id="sym-233371"></a>

## UE::Editor::DataStorage::Private::PrintObjectLabels::__anon6a89c0af0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 73 · function

```
UE::Editor::DataStorage::Private::PrintObjectLabels::__anon6a89c0af0202
```

Лямбда AST · строки 73–90

```
72 Захват лямбды — [DataStorage]
74 Если (sizeof...(Conditions) > 0)
76   Возвращает DataStorage->RegisterQuery( Select() .ReadOnly<FTypedElementUObjectColumn, FTypedElementLabelColumn>() .Where() .All(Conditions::StaticStruct()...) .Compile())
83 Иначе
85   Возвращает DataStorage->RegisterQuery( Select() .ReadOnly<FTypedElementUObjectColumn, FTypedElementLabelColumn>() .Compile())
```

<a id="sym-233372"></a>

## UE::Editor::DataStorage::Private::PrintObjectLabels::__anon6a89c0af0302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 97 · function

```
UE::Editor::DataStorage::Private::PrintObjectLabels::__anon6a89c0af0302(IDirectQueryContext& Context, const FTypedElementUObjectColumn* Objects, const FTypedElementLabelColumn* Labels)
```

Лямбда AST · строки 97–126

```
96 Захват лямбды — [&Output, &Message]
98 Объявляет — const uint32 Count = Context.GetRowCount();
100 Объявляет — const FTypedElementLabelColumn* LabelsIt = Labels;
101 Объявляет — int32 CharacterCount = 2;
103 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
105   Обновляет CharacterCount операцией += с 4 /* Indention */ + 16 /* Hex address of actor */ + 2 /* Colon and space */ + LabelsIt->Label.Len() + 1
111   Операция — ++LabelsIt
113 Вызывает Message.Reset(CharacterCount)
114 Записывает в Message значение TEXT(" \n")
116 Записывает в LabelsIt значение Labels
117 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
119   Вызывает Message.Appendf(TEXT("    0x%p: %s\n"), Objects->Object.Get(), *LabelsIt->Label)
121   Операция — ++LabelsIt
122   Операция — ++Objects
125 Вызывает Output.Log(Message)
```

<a id="sym-233373"></a>

## __anon6a89c0af0402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 136 · function

```
__anon6a89c0af0402(FOutputDevice& Output)
```

Лямбда AST · строки 136–149

```
135 Захват лямбды — []
137 Объявляет — using namespace UE::Editor::DataStorage;
139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.PrintObjectTypeInfo)
141 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
143   Объявляет — FString Message;
144   Вызывает Output.Log(TEXT("The Typed Elements Data Storage has the types:"))
145   Вызывает Private::PrintObjectTypeInformation<FTypedElementClassTypeInfoColumn>(DataStorage, Message, Output)
146   Вызывает Private::PrintObjectTypeInformation<FTypedElementScriptStructTypeInfoColumn>(DataStorage, Message, Output)
147   Вызывает Output.Log(TEXT("End of Typed Elements Data Storage type list."))
```

<a id="sym-233374"></a>

## __anon6a89c0af0502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 156 · function

```
__anon6a89c0af0502(FOutputDevice& Output)
```

Лямбда AST · строки 156–163

```
155 Захват лямбды — []
157 Объявляет — using namespace UE::Editor::DataStorage;
159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.PrintAllUObjectsLabels)
160 Вызывает Output.Log(TEXT("The Typed Elements Data Storage has the following UObjects:"))
161 Вызывает Private::PrintObjectLabels(Output)
162 Вызывает Output.Log(TEXT("End of Typed Elements Data Storage UObjects list."))
```

<a id="sym-233375"></a>

## __anon6a89c0af0602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 169 · function

```
__anon6a89c0af0602(FOutputDevice& Output)
```

Лямбда AST · строки 169–176

```
168 Захват лямбды — []
170 Объявляет — using namespace UE::Editor::DataStorage;
172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.PrintActorLabels)
173 Вызывает Output.Log(TEXT("The Typed Elements Data Storage has the following actors:"))
174 Вызывает Private::PrintObjectLabels<FTypedElementActorTag>(Output)
175 Вызывает Output.Log(TEXT("End of Typed Elements Data Storage actors list."))
```

<a id="sym-233376"></a>

## __anon6a89c0af0702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 182 · function

```
__anon6a89c0af0702(FOutputDevice& Output)
```

Лямбда AST · строки 182–211

```
181 Захват лямбды — []
183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.ListExtensions)
184 Объявляет — using namespace UE::Editor::DataStorage;
186 Объявляет — FString Message;
187 Объявляет — auto RecordExtensions = [&Message](FName Extension) { Message += TEXT("    "); Extension.AppendString(Message); Message += TEXT('\n'); };
194 Если (const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
196   Записывает в Message значение TEXT("Data Storage Extensions: \n")
197   Вызывает DataStorage->ListExtensions(RecordExtensions)
199 Если (const ICompatibilityProvider* DataStorageCompat = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
201   Обновляет Message операцией += с TEXT("Data Storage Compatibility Extensions: \n")
202   Вызывает DataStorageCompat->ListExtensions(RecordExtensions)
204 Если (const IUiProvider* DataStorageUi = GetDataStorageFeature<IUiProvider>(UiFeatureName))
206   Обновляет Message операцией += с TEXT("Data Storage UI Extensions: \n")
207   Вызывает DataStorageUi->ListExtensions(RecordExtensions)
210 Вызывает Output.Log(Message)
```

<a id="sym-233377"></a>

## __anon6a89c0af0702::__anon6a89c0af0802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 188 · function

```
__anon6a89c0af0702::__anon6a89c0af0802(FName Extension)
```

Лямбда AST · строки 188–192

```
187 Захват лямбды — [&Message]
189 Обновляет Message операцией += с TEXT("    ")
190 Вызывает Extension.AppendString(Message)
191 Обновляет Message операцией += с TEXT('\n')
```

<a id="sym-233378"></a>

## __anon6a89c0af0902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 220 · function

```
__anon6a89c0af0902(const TArray<FString>& Args)
```

Лямбда AST · строки 220–228

```
219 Захват лямбды — []
221 Объявляет — using namespace UE::Editor::DataStorage;
222 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
223 Объявляет — static TableHandle Table = DataStorage->RegisterTable<FTestColumnA>(FName(TEXT("Debug.CreateRow Table")));
225 Объявляет — const RowHandle RowHandle = DataStorage->AddRow(Table);
227 Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Added Row %llu", static_cast<uint64>(RowHandle))
```

<a id="sym-233379"></a>

## __anon6a89c0af0a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 234 · function

```
__anon6a89c0af0a02(const TArray<FString>& Args)
```

Лямбда AST · строки 234–250

```
233 Захват лямбды — []
235 Объявляет — using namespace UE::Editor::DataStorage;
236 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
238 Если (Args.Num() != 2)
240   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Must be 2")
241   Завершает вызов без значения
244 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
245 Объявляет — const RowHandle Row = RowAsU64;
246 Объявляет — const FName Identifier = FName(*Args[1]);
248 Вызывает DataStorage->AddColumn<FTestDynamicTag>(Row, Identifier)
```

<a id="sym-233380"></a>

## __anon6a89c0af0b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 257 · function

```
__anon6a89c0af0b02(const TArray<FString>& Args)
```

Лямбда AST · строки 257–282

```
256 Захват лямбды — []
258 Объявляет — using namespace UE::Editor::DataStorage;
259 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
261 Если (Args.Num() != 2)
263   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Row, TagId")
264   Завершает вызов без значения
267 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
268 Объявляет — const RowHandle Row = RowAsU64;
269 Объявляет — const FName Identifier = FName(*Args[1]);
271 Объявляет — bool bUseDefaultApi = false;
273 Если (bUseDefaultApi)
275   Вызывает DataStorage->AddColumn<FTestDynamicColumn>(Row, Identifier)
277 Иначе
279   Объявляет — FTestDynamicColumn TemplateColumn;
280   Вызывает DataStorage->AddColumn(Row, Identifier, MoveTemp(TemplateColumn))
```

<a id="sym-233381"></a>

## __anon6a89c0af0c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 289 · function

```
__anon6a89c0af0c02(const TArray<FString>& Args)
```

Лямбда AST · строки 289–304

```
288 Захват лямбды — []
290 Объявляет — using namespace UE::Editor::DataStorage;
291 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
293 Если (Args.Num() != 2)
295   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Row, TagId, [optional] default=true/false")
296   Завершает вызов без значения
299 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
300 Объявляет — const RowHandle Row = RowAsU64;
301 Объявляет — const FName Identifier = FName(*Args[1]);
303 Вызывает DataStorage->RemoveColumn<FTestDynamicColumn>(Row, Identifier)
```

<a id="sym-233382"></a>

## __anon6a89c0af0d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 312 · function

```
__anon6a89c0af0d02(const TArray<FString>& Args)
```

Лямбда AST · строки 312–358

```
311 Захват лямбды — []
313 Объявляет — using namespace UE::Editor::DataStorage;
314 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
316 Если (Args.Num() < 3 || Args.Num() > 4)
318   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Row, TagId, Value")
319   Завершает вызов без значения
322 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
323 Объявляет — const RowHandle Row = RowAsU64;
324 Объявляет — const FName TagId = FName(*Args[1]);
325 Объявляет — const int32 Value = FCString::Strtoi(*Args[2], nullptr, 10);
326 Объявляет — const uint64 MethodId = Args.Num() >= 4 ? FCString::Strtoui64(*Args[3], nullptr, 10) : 0;
330 Если (MethodId == 0)
332   Объявляет — FTestDynamicColumn* Column = DataStorage->GetColumn<FTestDynamicColumn>(Row, TagId);
333   Если (!Column)
335     Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Row does not contain dynamic column")
336     Завершает вызов без значения
338   Вызывает Column->IntArray.Add(Value)
340 Иначе
340   Если (MethodId == 1)
342     Объявляет — FTestDynamicColumn* Column = DataStorage->GetColumn<FTestDynamicColumn>(Row, TagId);
343     Если (!Column)
345       Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Row does not contain dynamic column. Creating one.")
346       Объявляет — FTestDynamicColumn TemplateColumn;
347       Вызывает TemplateColumn.IntArray.Add(Value)
348       Вызывает DataStorage->AddColumn(Row, TagId, MoveTemp(TemplateColumn))
350     Иначе
353       Объявляет — FTestDynamicColumn TemplateColumn = MoveTemp(*Column);
354       Вызывает TemplateColumn.IntArray.Add(Value)
355       Вызывает DataStorage->AddColumn(Row, TagId, MoveTemp(TemplateColumn))
```

<a id="sym-233383"></a>

## __anon6a89c0af0e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 365 · function

```
__anon6a89c0af0e02(const TArray<FString>& Args)
```

Лямбда AST · строки 365–403

```
364 Захват лямбды — []
366 Объявляет — using namespace UE::Editor::DataStorage;
367 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
369 Если (Args.Num() != 2)
371   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Row, TagId")
372   Завершает вызов без значения
374 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
375 Объявляет — const RowHandle Row = RowAsU64;
376 Объявляет — const FName TagId = FName(*Args[1]);
378 Объявляет — FTestDynamicColumn* Column = DataStorage->GetColumn<FTestDynamicColumn>(Row, TagId);
379 Если (!Column)
381   Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Row does not contain dynamic column")
382   Завершает вызов без значения
385 Объявляет — TStringBuilder<512> StringBuilder;
386 Вызывает StringBuilder.Append(TEXT("Array: \n"))
387 Объявляет — const int32 EndIndex = Column->IntArray.Num();
388 Цикл — for (int32 Index = 0; Index < EndIndex - 1; ++Index)
390   Вызывает StringBuilder.Appendf(TEXT("[%d] %llu\n"), Index, Column->IntArray[Index])
392 Если (const int32 LastIndex = EndIndex - 1; LastIndex >= 0)
394   Вызывает StringBuilder.Appendf(TEXT("[%d] %llu\n"), LastIndex, Column->IntArray[LastIndex])
396 Иначе
398   Вызывает StringBuilder.Append(TEXT("Empty"))
401 Вызывает UE_LOGF(LogEditorDataStorage, Warning, "%ls", StringBuilder.ToString())
```

<a id="sym-233384"></a>

## __anon6a89c0af0f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 413 · function

```
__anon6a89c0af0f02(const TArray<FString>& Args)
```

Лямбда AST · строки 413–466

```
412 Захват лямбды — []
414 Объявляет — using namespace UE::Editor::DataStorage::Queries;
417 Если (Args.Num() != 1)
419   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Identifier")
420   Завершает вызов без значения
423 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
425 Объявляет — const FName Identifier(*Args[0]);
427 Объявляет — const QueryHandle Query = DataStorage->RegisterQuery( Select(). // Specify ReadOnly access to a dynamic column of type FTestDynamicColumn specified by the Identifier ReadOnly<FTestDynamicColumn>(Identifier). Compile());
433 Объявляет — TStringBuilder<1024> StringBuilder;
434 Объявляет — FQueryResult Result = DataStorage->RunQuery(Query,CreateDirectQueryCallbackBinding( [Identifier, &StringBuilder](IDirectQueryContext& Context, const RowHandle* Rows) { const TArrayView<const RowHandle> RowView = MakeConstArrayView(Rows, Context.GetRowCount()); // Get pointer to the start of the range of columns to process const FTestDynamicColumn* DynamicColumnsRangeStart = Context.GetColumn<FTestDynamicColumn>(Identifier); const TArrayView<const FTestDynamicColumn> DynamicColumnView = MakeConstArrayView(DynamicColumnsRangeStart, Context.GetRowCount()); for (int32 Index = 0, End = RowView.Num(); Index < End; ++Index) { StringBuilder.Appendf(TEXT("%llu: {"), static_cast<uint64>(RowView[Index])); const FTestDynamicColumn& DynamicColumn = DynamicColumnView[Index]; if (!DynamicColumn.IntArray.IsEmpty()) { for (int32 Value : DynamicColumn.IntArray) { StringBuilder.Appendf(TEXT("%d, "), Value); } // Trim the last ', ' StringBuilder.RemoveSuffix(2); } StringBuilder.Append(TEXT("}\n")); } }));
459 Объявляет — const int32 RowCount = Result.Count;
460 Вызывает StringBuilder.Appendf(TEXT("Processed '%d' items."), RowCount)
462 Вызывает DataStorage->UnregisterQuery(Query)
464 Вызывает UE_LOGF(LogEditorDataStorage, Warning, "%ls", StringBuilder.ToString())
```

<a id="sym-233385"></a>

## __anon6a89c0af0f02::__anon6a89c0af1002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 436 · function

```
__anon6a89c0af0f02::__anon6a89c0af1002(IDirectQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 436–457

```
435 Захват лямбды — [Identifier, &StringBuilder]
437 Объявляет — const TArrayView<const RowHandle> RowView = MakeConstArrayView(Rows, Context.GetRowCount());
439 Объявляет — const FTestDynamicColumn* DynamicColumnsRangeStart = Context.GetColumn<FTestDynamicColumn>(Identifier);
440 Объявляет — const TArrayView<const FTestDynamicColumn> DynamicColumnView = MakeConstArrayView(DynamicColumnsRangeStart, Context.GetRowCount());
442 Цикл — for (int32 Index = 0, End = RowView.Num(); Index < End; ++Index)
444   Вызывает StringBuilder.Appendf(TEXT("%llu: {"), static_cast<uint64>(RowView[Index]))
445   Объявляет — const FTestDynamicColumn& DynamicColumn = DynamicColumnView[Index];
446   Если (!DynamicColumn.IntArray.IsEmpty())
448     Перебор — for (int32 Value : DynamicColumn.IntArray)
450       Вызывает StringBuilder.Appendf(TEXT("%d, "), Value)
453     Вызывает StringBuilder.RemoveSuffix(2)
455   Вызывает StringBuilder.Append(TEXT("}\n"))
```

<a id="sym-233386"></a>

## __anon6a89c0af1102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 473 · function

```
__anon6a89c0af1102(const TArray<FString>& Args)
```

Лямбда AST · строки 473–504

```
472 Захват лямбды — []
474 Объявляет — using namespace UE::Editor::DataStorage::Queries;
477 Если (Args.Num() != 1)
479   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. Identifier")
480   Завершает вызов без значения
483 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
485 Объявляет — const FName Identifier(*Args[0]);
487 Объявляет — const QueryHandle Query = DataStorage->RegisterQuery( Select(). // Specify Any access to a dynamically created tag Where(). Any<FTestDynamicTag>(Identifier). Compile());
494 Объявляет — int32 Count = 0;
495 Вызывает DataStorage->RunQuery(Query, CreateDirectQueryCallbackBinding([Identifier, &Count](IDirectQueryContext& Context, const RowHandle* Rows) { Count += Context.GetRowCount(); }))
500 Вызывает DataStorage->UnregisterQuery(Query)
502 Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Processed '%d' items.", Count)
```

<a id="sym-233387"></a>

## __anon6a89c0af1102::__anon6a89c0af1202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 496 · function

```
__anon6a89c0af1102::__anon6a89c0af1202(IDirectQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [Identifier, &Count]
497 Обновляет Count операцией += с Context.GetRowCount()
```

<a id="sym-233388"></a>

## __anon6a89c0af1302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 516 · function

```
__anon6a89c0af1302(const TArray<FString>& Args)
```

Лямбда AST · строки 516–555

```
515 Захват лямбды — []
517 Объявляет — using namespace UE::Editor::DataStorage::Queries;
520 Если (Args.Num() < 1 || Args.Num() > 2)
522   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. ActivationGroup [Identifer]")
523   Завершает вызов без значения
526 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
528 Объявляет — const FName ActivationGroup(*Args[0]);
529 Объявляет — FName Identifier;
530 Если (Args.Num() == 2)
532   Записывает в Identifier значение *Args[1]
536 Объявляет — QueryHandle Handle = DataStorage->RegisterQuery( Select( TEXT("ProcessDynamicTagColumns"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage->GetQueryTickGroupName(EQueryTickGroups::Default)) .MakeActivatable(ActivationGroup), [](IQueryContext& Context, const RowHandle* Rows) { auto RowView = MakeConstArrayView(Rows, Context.GetRowCount()); for (RowHandle Row : RowView) { UE_LOGF(LogEditorDataStorage, Log, "- '%llu'\n", Row); } }) .Where(TColumn<FTestDynamicTag>(Identifier)) .Compile());
552 Вызывает DynamicColumnQueries.Add(Handle)
554 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Query registered for Dynamic Column FTestDynamicTag::%ls with activation group '%ls'", *Identifier.ToString(), *ActivationGroup.ToString())
```

<a id="sym-233389"></a>

## __anon6a89c0af1302::__anon6a89c0af1402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 542 · function

```
__anon6a89c0af1302::__anon6a89c0af1402(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 542–548

```
541 Захват лямбды — []
543 Объявляет — auto RowView = MakeConstArrayView(Rows, Context.GetRowCount());
544 Перебор — for (RowHandle Row : RowView)
546   Вызывает UE_LOGF(LogEditorDataStorage, Log, "- '%llu'\n", Row)
```

<a id="sym-233390"></a>

## __anon6a89c0af1502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 565 · function

```
__anon6a89c0af1502(const TArray<FString>& Args)
```

Лямбда AST · строки 565–575

```
564 Захват лямбды — []
566 Объявляет — using namespace UE::Editor::DataStorage;
567 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(UE::Editor::DataStorage::StorageFeatureName);
569 Перебор — for (UE::Editor::DataStorage::QueryHandle& Handle : DynamicColumnQueries)
571   Вызывает DataStorage->UnregisterQuery(Handle)
573 Вызывает DynamicColumnQueries.Empty()
```

<a id="sym-233391"></a>

## __anon6a89c0af1602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 582 · function

```
__anon6a89c0af1602(const TArray<FString>& Args)
```

Лямбда AST · строки 582–596

```
581 Захват лямбды — []
584 Если (Args.Num() != 1)
586   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments. ActivationGroup")
587   Завершает вызов без значения
590 Объявляет — using namespace UE::Editor::DataStorage;
591 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
593 Объявляет — const FName ActivationGroup(*Args[0]);
595 Вызывает DataStorage->ActivateQueries(ActivationGroup)
```

<a id="sym-233392"></a>

## __anon6a89c0af1702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 603 · function

```
__anon6a89c0af1702(const TArray<FString>& Args)
```

Лямбда AST · строки 603–631

```
602 Захват лямбды — []
604 Объявляет — using namespace UE::Editor::DataStorage;
605 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
607 Если (Args.Num() != 3)
609   Завершает вызов без значения
612 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
613 Объявляет — const RowHandle Row = RowAsU64;
616 Объявляет — const FName Value(*Args[2]);
618 Объявляет — constexpr bool bUseTemplateSugar = true;
619 Если (bUseTemplateSugar)
621   Объявляет — const FName Tag = *Args[1];
622   Вызывает DataStorage->AddColumn<FValueTag>(Row, Tag, Value)
624 Иначе
626   Объявляет — const FValueTag Tag(*Args[1]);
627   Вызывает DataStorage->AddColumn(Row, Tag, Value)
```

<a id="sym-233393"></a>

## __anon6a89c0af1802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 638 · function

```
__anon6a89c0af1802(const TArray<FString>& Args)
```

Лямбда AST · строки 638–662

```
637 Захват лямбды — []
639 Объявляет — using namespace UE::Editor::DataStorage;
640 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
642 Если (Args.Num() != 2)
644   Завершает вызов без значения
647 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
648 Объявляет — const UE::Editor::DataStorage::RowHandle Row = RowAsU64;
650 Объявляет — constexpr bool bUseTemplateSugar = true;
651 Если (bUseTemplateSugar)
653   Объявляет — using namespace UE::Editor::DataStorage;
654   Объявляет — const FName Tag = *Args[1];
655   Вызывает DataStorage->RemoveColumn<FValueTag>(Row, Tag)
657 Иначе
659   Объявляет — const UE::Editor::DataStorage::FValueTag Tag(*Args[1]);
660   Вызывает DataStorage->RemoveColumn(Row, Tag)
```

<a id="sym-233394"></a>

## __anon6a89c0af1902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 669 · function

```
__anon6a89c0af1902(const TArray<FString>& Args)
```

Лямбда AST · строки 669–716

```
668 Захват лямбды — []
670 Объявляет — using namespace UE::Editor::DataStorage::Queries;
672 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
674 Если (Args.Num() < 1 || Args.Num() > 2)
676   Завершает вызов без значения
679 Объявляет — const QueryHandle Query = [&Args, DataStorage]() -> QueryHandle { const FName Tag(*Args[0]); if (Args.Num() == 1) { // Matches all rows with the return DataStorage->RegisterQuery( Select() .Where() // Match all rows with a value tag of type Tag (ie. all rows with a value tag of "Color") .All<FValueTag>(Tag) .All<FTestColumnA>() .Compile()); } else { const FName MatchValue(*Args[1]); return DataStorage->RegisterQuery( Select(). Where(). // Match all rows with a value tag of type Tag that has a MatchValue (ie. all rows with value tag "Color" with value "Red") All<FValueTag>(Tag, MatchValue). All<FTestColumnA>(). Compile()); } }();
706 Объявляет — uint64 Count = 0;
708 Объявляет — const FQueryResult Result = DataStorage->RunQuery(Query, CreateDirectQueryCallbackBinding( [&Count](const IDirectQueryContext& Context, const RowHandle*) { Count += Context.GetRowCount(); }));
713 Вызывает DataStorage->UnregisterQuery(Query)
715 Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Processed %llu rows", static_cast<uint64>(Count))
```

<a id="sym-233395"></a>

## __anon6a89c0af1902::__anon6a89c0af1a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 680 · function

```
QueryHandle __anon6a89c0af1902::__anon6a89c0af1a02()
```

Лямбда AST · строки 680–704

```
679 Захват лямбды — [&Args, DataStorage]
681 Объявляет — const FName Tag(*Args[0]);
682 Если (Args.Num() == 1)
685   Возвращает DataStorage->RegisterQuery( Select() .Where() // Match all rows with a value tag of type Tag (ie. all rows with a value tag of "Color") .All<FValueTag>(Tag) .All<FTestColumnA>() .Compile())
693 Иначе
695   Объявляет — const FName MatchValue(*Args[1]);
696   Возвращает DataStorage->RegisterQuery( Select(). Where(). // Match all rows with a value tag of type Tag that has a MatchValue (ie. all rows with value tag "Color" with value "Red") All<FValueTag>(Tag, MatchValue). All<FTestColumnA>(). Compile())
```

<a id="sym-233396"></a>

## __anon6a89c0af1902::__anon6a89c0af1b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 710 · function

```
__anon6a89c0af1902::__anon6a89c0af1b02(const IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — [&Count]
711 Обновляет Count операцией += с Context.GetRowCount()
```

<a id="sym-233397"></a>

## __anon6a89c0af1c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 723 · function

```
__anon6a89c0af1c02(const TArray<FString>& Args)
```

Лямбда AST · строки 723–755

```
722 Захват лямбды — []
724 Объявляет — using namespace UE::Editor::DataStorage;
726 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
728 Если (Args.Num() < 1 || Args.Num() > 2)
730   Завершает вызов без значения
733 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
734 Объявляет — const RowHandle Row = RowAsU64;
736 Если (Args.Num() == 1)
739   Вызывает DataStorage->AddColumn<ETedsDebugEnum::Red>(Row)
741 Иначе
745   Объявляет — UEnum* Enum = StaticEnum<ETedsDebugEnum>();
746   Объявляет — int64 EnumValueAsI64 = Enum->GetValueByNameString(*Args[1]);
747   Если (EnumValueAsI64 == INDEX_NONE)
749     Завершает вызов без значения
751   Объявляет — const ETedsDebugEnum EnumValue = static_cast<ETedsDebugEnum>(EnumValueAsI64);
753   Вызывает DataStorage->AddColumn(Row, EnumValue)
```

<a id="sym-233398"></a>

## __anon6a89c0af1d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 762 · function

```
__anon6a89c0af1d02(const TArray<FString>& Args)
```

Лямбда AST · строки 762–775

```
761 Захват лямбды — []
763 Объявляет — using namespace UE::Editor::DataStorage;
764 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
766 Если (Args.Num() != 1)
768   Завершает вызов без значения
771 Объявляет — const uint64 RowAsU64 = FCString::Strtoui64(*Args[0], nullptr, 10);
772 Объявляет — const RowHandle Row = RowAsU64;
774 Вызывает DataStorage->RemoveColumn<ETedsDebugEnum>(Row)
```

<a id="sym-233399"></a>

## __anon6a89c0af1e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 783 · function

```
__anon6a89c0af1e02(const TArray<FString>& Args)
```

Лямбда AST · строки 783–854

```
782 Захват лямбды — []
784 Объявляет — using namespace UE::Editor::DataStorage::Queries;
786 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
788 Если (Args.Num() > 1)
790   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments")
791   Завершает вызов без значения
794 Если (Args.Num() == 1)
797   Объявляет — UEnum* Enum = StaticEnum<ETedsDebugEnum>();
798   Объявляет — int64 EnumValue = Enum->GetValueByNameString(*Args[0]);
799   Если (EnumValue == INDEX_NONE)
801     Завершает вызов без значения
805 Объявляет — const QueryHandle Query = [&Args, DataStorage]() -> QueryHandle { if (Args.Num() == 0) { // Matches all rows with the return DataStorage->RegisterQuery( Select() .Where() // Match all rows with an enum value tag of the hardcoded enum type .All<ETedsDebugEnum>() .Compile()); } else if (Args.Num() == 1) { UEnum* Enum = StaticEnum<ETedsDebugEnum>(); int64 EnumValue = Enum->GetValueByNameString(*Args[0]); return DataStorage->RegisterQuery( Select(). Where(). // Match all rows with a value tag of the hardcoded enum type that has the given value // Note, usually this would be written something like: // All(ETedsDebugEnum::Red). // However it isn't possible to do that when getting the enum value from a string. API is still exercised // using the static_cast All(static_cast<ETedsDebugEnum>(EnumValue)). Compile()); } else { return InvalidQueryHandle; } }();
837 Если (Query == InvalidQueryHandle)
839   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Invalid number of arguments")
840   Завершает вызов без значения
843 Объявляет — uint64 Count = 0;
845 Объявляет — const FQueryResult Result = DataStorage->RunQuery(Query, CreateDirectQueryCallbackBinding( [&Count](const IDirectQueryContext& Context, const RowHandle*) { Count += Context.GetRowCount(); }));
850 Вызывает DataStorage->UnregisterQuery(Query)
852 Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Processed %llu rows", static_cast<uint64>(Count))
```

<a id="sym-233400"></a>

## __anon6a89c0af1e02::__anon6a89c0af1f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 806 · function

```
QueryHandle __anon6a89c0af1e02::__anon6a89c0af1f02()
```

Лямбда AST · строки 806–836

```
805 Захват лямбды — [&Args, DataStorage]
807 Если (Args.Num() == 0)
810   Возвращает DataStorage->RegisterQuery( Select() .Where() // Match all rows with an enum value tag of the hardcoded enum type .All<ETedsDebugEnum>() .Compile())
817 Иначе
817   Если (Args.Num() == 1)
819     Объявляет — UEnum* Enum = StaticEnum<ETedsDebugEnum>();
820     Объявляет — int64 EnumValue = Enum->GetValueByNameString(*Args[0]);
821     Возвращает DataStorage->RegisterQuery( Select(). Where(). // Match all rows with a value tag of the hardcoded enum type that has the given value // Note, usually this would be written something like: // All(ETedsDebugEnum::Red). // However it isn't possible to do that when getting the enum value from a string. API is still exercised // using the static_cast All(static_cast<ETedsDebugEnum>(EnumValue)). Compile())
832   Иначе
834     Возвращает InvalidQueryHandle
```

<a id="sym-233401"></a>

## __anon6a89c0af1e02::__anon6a89c0af2002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Debug/TypedElementDatabaseDebugCommands.cpp, строка 847 · function

```
__anon6a89c0af1e02::__anon6a89c0af2002(const IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 847–849

```
846 Захват лямбды — [&Count]
848 Обновляет Count операцией += с Context.GetRowCount()
```

<a id="sym-233402"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::SetQueryStore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 19 · function

```
void UE::Editor::DataStorage::FDynamicColumnGenerator::SetQueryStore(FExtendedQueryStore & InQueryStore)
```

AST · строки 19–22

```
21 Записывает в QueryStore значение &InQueryStore
```

<a id="sym-233403"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 24 · function

```
FDynamicColumnGeneratorInfo UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn(const UScriptStruct & Template,const FName & Identifier)
```

AST · строки 24–149

```
26 Объявляет — const FTemplateIdKey Key { .Template = Template, .Identifier = Identifier, };
32 Если (!ensureMsgf(!Identifier.IsNone(), TEXT("Identifier cannot be None")))
34   Возвращает FDynamicColumnGeneratorInfo { .Type = nullptr, .Template = nullptr, .bNewlyGenerated = false }
42 Объявляет — FDynamicColumnGeneratorInfo GeneratedColumnInfo;
43 Вызывает UE_MT_SCOPED_WRITE_ACCESS(AccessDetector)
46 Объявляет — const int32* GeneratedColumnIndex = TemplateIdLookup.Find(Key);
47 Если (GeneratedColumnIndex != nullptr)
49   Объявляет — const FGeneratedColumnRecord& GeneratedColumnRecord = GeneratedColumnData[*GeneratedColumnIndex];
50   Записывает в GeneratedColumnInfo.Type значение GeneratedColumnRecord.Type
51   Записывает в GeneratedColumnInfo.Template значение GeneratedColumnRecord.Template
52   Записывает в GeneratedColumnInfo.bNewlyGenerated значение false
53   Возвращает GeneratedColumnInfo
57 Объявляет — auto IsValidType = [](const UScriptStruct& Template) { return Template.IsChildOf(FColumn::StaticStruct()) || Template.IsChildOf(FTag::StaticStruct()) || Template.IsChildOf(FTedsSharedColumn::StaticStruct()); };
64 Объявляет — auto HasTemplateMetadata = [](const UScriptStruct& Template) { return UE::Editor::DataStorage::ColumnUtils::IsDynamicTemplate(&Template); };
68 Объявляет — bool bCanUseTemplate = true;
69 Если (!IsValidType(Template))
71   Вызывает ensureAlwaysMsgf(false, TEXT("Template struct [%s] must derive from Column, Tag or SharedColumn"), *Template.GetName())
72   Записывает в bCanUseTemplate значение false
74 Если (!HasTemplateMetadata(Template))
76   Вызывает ensureAlwaysMsgf(false, TEXT("Template struct [%s] must be declared with 'meta=(EditorDataStorage_DynamicColumnTemplate)'"), *Template.GetName())
77   Записывает в bCanUseTemplate значение false
79 Если (!bCanUseTemplate)
81   Возвращает FDynamicColumnGeneratorInfo { .Type = nullptr, .Template = nullptr, .bNewlyGenerated = false }
89 Вызывает TemplateTypeLookup.Add(&Template)
92 Вызывает checkf(Template.GetCppStructOps() != nullptr && Template.IsNative(), TEXT("Can only create column from native struct"))
94 Объявляет — TStringBuilder<256> ObjectNameBuilder;
95 Вызывает ObjectNameBuilder.Append(Template.GetName())
96 Вызывает ObjectNameBuilder.Append(TEXT("::"))
97 Вызывает ObjectNameBuilder.Append(Identifier.ToString())
99 Объявляет — const FName ObjectName = FName(ObjectNameBuilder);
103 Объявляет — TStringBuilder<256> PackagePathBuilder;
104 Вызывает PackagePathBuilder.Append(TEXT("/Engine/TedsDynamicColumns/"))
105 Вызывает PackagePathBuilder.Append(Template.GetName())
106 Вызывает PackagePathBuilder.Append(TEXT("_"))
107 Вызывает Identifier.AppendString(PackagePathBuilder)
108 Объявляет — UPackage* ColumnPackage = NewObject<UPackage>(nullptr, *FString(PackagePathBuilder), RF_Transient);
110 Объявляет — UScriptStruct* NewScriptStruct = NewObject<UScriptStruct>(ColumnPackage, ObjectName);
114 Вызывает NewScriptStruct->AddToRoot()
118 Вызывает NewScriptStruct->SetSuperStruct(&const_cast<UScriptStruct&>(Template))
120 Вызывает NewScriptStruct->Bind()
121 Вызывает NewScriptStruct->PrepareCppStructOps()
122 Вызывает NewScriptStruct->StaticLink(true)
125 Объявляет — TStringBuilder<256> IdentifierStringBuilder;
126 Вызывает Identifier.AppendString(IdentifierStringBuilder)
127 Вызывает ColumnPackage->GetMetaData().SetValue(NewScriptStruct, TEXT("EditorDataStorage_DerivedFromDynamicTemplate"), IdentifierStringBuilder.ToString())
128 Объявляет — const int32 Index = GeneratedColumnData.Emplace(FGeneratedColumnRecord { .Identifier = Identifier, .Template = &Template, .Type = NewScriptStruct });
135 Вызывает TemplateIdLookup.Add(Key, Index)
136 Вызывает GeneratedTypeLookup.Add(NewScriptStruct, Index)
138 Записывает в GeneratedColumnInfo.Type значение NewScriptStruct
139 Записывает в GeneratedColumnInfo.Template значение &Template
140 Записывает в GeneratedColumnInfo.bNewlyGenerated значение true
142 Если (QueryStore)
144   Вызывает QueryStore->NotifyNewDynamicColumn(GeneratedColumnInfo)
147 Возвращает GeneratedColumnInfo
```

<a id="sym-233404"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn::__anonb210f4950102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 58 · function

```
UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn::__anonb210f4950102(const UScriptStruct& Template)
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — []
59 Возвращает Template.IsChildOf(FColumn::StaticStruct()) || Template.IsChildOf(FTag::StaticStruct()) || Template.IsChildOf(FTedsSharedColumn::StaticStruct())
```

<a id="sym-233405"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn::__anonb210f4950202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 65 · function

```
UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn::__anonb210f4950202(const UScriptStruct& Template)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает UE::Editor::DataStorage::ColumnUtils::IsDynamicTemplate(&Template)
```

<a id="sym-233406"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::ForEachDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 151 · function

```
void UE::Editor::DataStorage::FDynamicColumnGenerator::ForEachDynamicColumn(const UScriptStruct & Template,TFunctionRef<void (const FDynamicColumnGeneratorInfo &)> Callback) const
```

AST · строки 151–166

```
153 Вызывает UE_MT_SCOPED_READ_ACCESS(AccessDetector)
155 Перебор — for (const FGeneratedColumnRecord& Record : GeneratedColumnData)
157   Если (Record.Type->IsChildOf(&Template))
159     Объявляет — FDynamicColumnGeneratorInfo Info;
160     Записывает в Info.Template значение &Template
161     Записывает в Info.Type значение Record.Type
162     Записывает в Info.bNewlyGenerated значение false
163     Вызывает Callback(Info)
```

<a id="sym-233407"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::IsDynamicTemplate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 168 · function

```
bool UE::Editor::DataStorage::FDynamicColumnGenerator::IsDynamicTemplate(const UScriptStruct & InCandidate) const
```

AST · строки 168–171

```
170 Возвращает TemplateTypeLookup.Find(&InCandidate) != nullptr
```

<a id="sym-233408"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::FindByTemplateId

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 173 · function

```
const UScriptStruct * UE::Editor::DataStorage::FDynamicColumnGenerator::FindByTemplateId(const UScriptStruct & Template,const FName & Identifier) const
```

AST · строки 173–186

```
175 Вызывает UE_MT_SCOPED_READ_ACCESS(AccessDetector)
177 Объявляет — const int32* IndexPtr = TemplateIdLookup.Find(FTemplateIdKey{ .Template = Template, .Identifier = Identifier });
181 Если (IndexPtr)
183   Возвращает GeneratedColumnData[*IndexPtr].Type
185 Возвращает nullptr
```

<a id="sym-233409"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::FindByGeneratedType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 188 · function

```
bool UE::Editor::DataStorage::FDynamicColumnGenerator::FindByGeneratedType(const UScriptStruct & GeneratedType,FDynamicColumnGeneratorInfo & Out) const
```

AST · строки 188–202

```
190 Вызывает UE_MT_SCOPED_READ_ACCESS(AccessDetector)
192 Объявляет — const int32* IndexPtr = GeneratedTypeLookup.Find(&GeneratedType);
193 Если (IndexPtr)
195   Объявляет — const FGeneratedColumnRecord& Record = GeneratedColumnData[*IndexPtr];
196   Записывает в Out.Type значение Record.Type
197   Записывает в Out.Template значение Record.Template
198   Записывает в Out.bNewlyGenerated значение false
199   Возвращает true
201 Возвращает false
```

<a id="sym-233410"></a>

## UE::Editor::DataStorage::FValueTagManager::FValueTagManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 204 · function

```
UE::Editor::DataStorage::FValueTagManager::FValueTagManager(FMassEntityManager & InEntityManager,FDynamicColumnGenerator & InColumnGenerator)
```

AST · строки 204–208

```
205 Инициализирует — : EntityManager(InEntityManager) , ColumnGenerator(InColumnGenerator)
207 Пустое тело функции.
```

<a id="sym-233411"></a>

## UE::Editor::DataStorage::FValueTagManager::GenerateValueTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 210 · function

```
FConstSharedStruct UE::Editor::DataStorage::FValueTagManager::GenerateValueTag(const FValueTag & InTag,const FName & InValue)
```

AST · строки 210–224

```
212 Объявляет — TPair<FValueTag, FName> Pair(InTag, InValue);
214 Вызывает UE_MT_SCOPED_WRITE_ACCESS(AccessDetector)
216 Объявляет — const UScriptStruct* ColumnType = GenerateColumnType(InTag);
217 Объявляет — const FTedsValueTagColumn Overlay { .Value = InValue };
222 Объявляет — const FConstSharedStruct& SharedStruct = EntityManager.GetOrCreateConstSharedFragment(*ColumnType, reinterpret_cast<const uint8*>(&Overlay));
223 Возвращает SharedStruct
```

<a id="sym-233412"></a>

## UE::Editor::DataStorage::FValueTagManager::GenerateColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.cpp, строка 226 · function

```
const UScriptStruct * UE::Editor::DataStorage::FValueTagManager::GenerateColumnType(const FValueTag & Tag)
```

AST · строки 226–231

```
228 Объявляет — const FDynamicColumnGeneratorInfo GeneratedColumnType = ColumnGenerator.GenerateColumn(*FTedsValueTagColumn::StaticStruct(), Tag.GetName());
230 Возвращает GeneratedColumnType.Type
```

<a id="sym-233413"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::SetQueryStore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 51 · prototype

```
void UE::Editor::DataStorage::FDynamicColumnGenerator::SetQueryStore(FExtendedQueryStore & InQueryStore)
```

[Разбор связанной реализации](symbols-0234.md#sym-233402)

<a id="sym-233414"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 56 · prototype

```
FDynamicColumnGeneratorInfo UE::Editor::DataStorage::FDynamicColumnGenerator::GenerateColumn(const UScriptStruct & Template,const FName & Identifier)
```

[Разбор связанной реализации](symbols-0234.md#sym-233403)

Комментарий исходника

```
Generates a dynamic TEDS column type based on a Template type (if it hasn't been generated before)
```

<a id="sym-233415"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::ForEachDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 58 · prototype

```
void UE::Editor::DataStorage::FDynamicColumnGenerator::ForEachDynamicColumn(const UScriptStruct & Template,TFunctionRef<void (const FDynamicColumnGeneratorInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233406)

<a id="sym-233416"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::IsDynamicTemplate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 60 · prototype

```
bool UE::Editor::DataStorage::FDynamicColumnGenerator::IsDynamicTemplate(const UScriptStruct & InCandidate) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233407)

<a id="sym-233417"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::FindByTemplateId

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 61 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FDynamicColumnGenerator::FindByTemplateId(const UScriptStruct & Template,const FName & Identifier) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233408)

<a id="sym-233418"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::FindByGeneratedType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 64 · prototype

```
bool UE::Editor::DataStorage::FDynamicColumnGenerator::FindByGeneratedType(const UScriptStruct & GeneratedType,FDynamicColumnGeneratorInfo & Out) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233409)

Комментарий исходника

```
Returns true if found, false otherwise.
If found, Out will be populated
```

<a id="sym-233419"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::operator ==

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 79 · function

```
bool UE::Editor::DataStorage::FDynamicColumnGenerator::operator ==(const FTemplateIdKey & Lhs,const FTemplateIdKey & Rhs)
```

AST · строки 79–82

```
81 Возвращает Lhs.Identifier == Rhs.Identifier && &Lhs.Template == &Rhs.Template
```

<a id="sym-233420"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::operator !=

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 84 · function

```
bool UE::Editor::DataStorage::FDynamicColumnGenerator::operator !=(const FTemplateIdKey & Lhs,const FTemplateIdKey & Rhs)
```

AST · строки 84–87

```
86 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-233421"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::GetTypeHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 89 · function

```
uint32 UE::Editor::DataStorage::FDynamicColumnGenerator::GetTypeHash(const FTemplateIdKey & Key)
```

AST · строки 89–92

```
91 Возвращает HashCombineFast(GetTypeHash(Key.Identifier), PointerHash(&Key.Template))
```

<a id="sym-233422"></a>

## UE::Editor::DataStorage::FDynamicColumnGenerator::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 95 · prototype

```
UE::Editor::DataStorage::FDynamicColumnGenerator::UE_MT_DECLARE_RW_ACCESS_DETECTOR(AccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-233423"></a>

## UE::Editor::DataStorage::FValueTagManager::FValueTagManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 114 · prototype

```
UE::Editor::DataStorage::FValueTagManager::FValueTagManager(FMassEntityManager & InEntityManager,FDynamicColumnGenerator & InColumnGenerator)
```

[Разбор связанной реализации](symbols-0234.md#sym-233410)

<a id="sym-233424"></a>

## UE::Editor::DataStorage::FValueTagManager::GenerateValueTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 115 · prototype

```
FConstSharedStruct UE::Editor::DataStorage::FValueTagManager::GenerateValueTag(const FValueTag & InTag,const FName & InValue)
```

[Разбор связанной реализации](symbols-0234.md#sym-233411)

<a id="sym-233425"></a>

## UE::Editor::DataStorage::FValueTagManager::GenerateColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 116 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FValueTagManager::GenerateColumnType(const FValueTag & InTag)
```

[Разбор связанной реализации](symbols-0234.md#sym-233412)

<a id="sym-233426"></a>

## UE::Editor::DataStorage::FValueTagManager::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/DynamicColumnGenerator.h, строка 119 · prototype

```
UE::Editor::DataStorage::FValueTagManager::UE_MT_DECLARE_RW_ACCESS_DETECTOR(AccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-233427"></a>

## UE::Editor::DataStorage::FGlobalLock::SharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 16 · function

```
void UE::Editor::DataStorage::FGlobalLock::SharedLock(EGlobalLockScope Scope)
```

AST · строки 16–33

```
18 Если (Scope == EGlobalLockScope::Public)
21   Если (LockStatus == EGlobalLockStatus::Unlocked)
23     Вызывает Lock.ReadLock()
24     Записывает в LockStatus значение EGlobalLockStatus::SharedLocked
26   Операция — LockCount++
28 Иначе
30   Вызывает checkf(InternalLockStatus == EGlobalLockStatus::SharedLocked || LockStatus != EGlobalLockStatus::Unlocked, TEXT("Requesting an global internal shared lock in TEDS while the internal or shared lock hasn't been acquired."))
```

<a id="sym-233428"></a>

## UE::Editor::DataStorage::FGlobalLock::ExclusiveLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 35 · function

```
void UE::Editor::DataStorage::FGlobalLock::ExclusiveLock(EGlobalLockScope Scope)
```

AST · строки 35–52

```
37 Если (Scope == EGlobalLockScope::Public)
39   Если (LockStatus != EGlobalLockStatus::ExclusiveLocked)
41     Вызывает checkf(LockStatus != EGlobalLockStatus::SharedLocked, TEXT("Attempting to get a global TEDS exclusive lock on a thread that's already shared locked."))
43     Вызывает Lock.WriteLock()
44     Записывает в LockStatus значение EGlobalLockStatus::ExclusiveLocked
46   Операция — LockCount++
48 Иначе
50   Вызывает checkf(false, TEXT("Internal exclusive locks for TEDS can't be safely requested as internal locks are shared only."))
```

<a id="sym-233429"></a>

## UE::Editor::DataStorage::FGlobalLock::Unlock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 54 · function

```
void UE::Editor::DataStorage::FGlobalLock::Unlock(EGlobalLockScope Scope)
```

AST · строки 54–83

```
56 Если (Scope == EGlobalLockScope::Public)
58   Выбор ветви — switch (LockStatus)
60     Ветка default
62     Ветка EGlobalLockStatus::Unlocked
63       Вызывает checkf(false, TEXT("Attempting to unlock the global TEDS lock that wasn't locked."))
64       Выходит из ближайшего цикла или switch — break;
65     Ветка EGlobalLockStatus::SharedLocked
66       Вызывает checkf(LockCount > 0, TEXT("Attempting to unlock the global TEDS lock while its lock count is already zero."))
67       Если (--LockCount == 0)
69         Записывает в LockStatus значение EGlobalLockStatus::Unlocked
70         Вызывает Lock.ReadUnlock()
72       Выходит из ближайшего цикла или switch — break;
73     Ветка EGlobalLockStatus::ExclusiveLocked
74       Вызывает checkf(LockCount > 0, TEXT("Attempting to unlock the global TEDS lock while its lock count is already zero."))
75       Если (--LockCount == 0)
77         Записывает в LockStatus значение EGlobalLockStatus::Unlocked
78         Вызывает Lock.WriteUnlock()
80       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-233430"></a>

## UE::Editor::DataStorage::FGlobalLock::GetLockStatus

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 85 · function

```
EGlobalLockStatus UE::Editor::DataStorage::FGlobalLock::GetLockStatus(EGlobalLockScope Scope)
```

AST · строки 85–88

```
87 Возвращает Scope == EGlobalLockScope::Public ? LockStatus : InternalLockStatus.load()
```

<a id="sym-233431"></a>

## UE::Editor::DataStorage::FGlobalLock::InternalSharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 90 · function

```
void UE::Editor::DataStorage::FGlobalLock::InternalSharedLock()
```

AST · строки 90–97

```
92 Вызывает checkf(InternalLockStatus == EGlobalLockStatus::Unlocked, TEXT("Attempting to acquire a global internal TEDS lock while there is already an internal lock."))
95 Вызывает SharedLock(EGlobalLockScope::Public)
96 Записывает в InternalLockStatus значение EGlobalLockStatus::SharedLocked
```

<a id="sym-233432"></a>

## UE::Editor::DataStorage::FGlobalLock::InternalSharedUnlock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 99 · function

```
void UE::Editor::DataStorage::FGlobalLock::InternalSharedUnlock()
```

AST · строки 99–105

```
101 Вызывает checkf(InternalLockStatus == EGlobalLockStatus::SharedLocked, TEXT("Attempting to release a global internal TEDS lock while there is not internal lock."))
103 Записывает в InternalLockStatus значение EGlobalLockStatus::Unlocked
104 Вызывает Unlock(EGlobalLockScope::Public)
```

<a id="sym-233433"></a>

## UE::Editor::DataStorage::FScopedSharedLock::FScopedSharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 112 · function

```
UE::Editor::DataStorage::FScopedSharedLock::FScopedSharedLock(EGlobalLockScope InScope)
```

AST · строки 112–116

```
113 Инициализирует — : Scope(InScope)
115 Вызывает FGlobalLock::SharedLock(Scope)
```

<a id="sym-233434"></a>

## UE::Editor::DataStorage::FScopedSharedLock::~FScopedSharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 118 · function

```
UE::Editor::DataStorage::FScopedSharedLock::~FScopedSharedLock()
```

Передаёт управление FGlobalLock::Unlock с аргументами Scope. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает FGlobalLock::Unlock(Scope)
```

<a id="sym-233435"></a>

## UE::Editor::DataStorage::FScopedExclusiveLock::FScopedExclusiveLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 128 · function

```
UE::Editor::DataStorage::FScopedExclusiveLock::FScopedExclusiveLock(EGlobalLockScope InScope)
```

AST · строки 128–132

```
129 Инициализирует — :Scope(InScope)
131 Вызывает FGlobalLock::ExclusiveLock(Scope)
```

<a id="sym-233436"></a>

## UE::Editor::DataStorage::FScopedExclusiveLock::~FScopedExclusiveLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.cpp, строка 134 · function

```
UE::Editor::DataStorage::FScopedExclusiveLock::~FScopedExclusiveLock()
```

Передаёт управление FGlobalLock::Unlock с аргументами Scope. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает FGlobalLock::Unlock(Scope)
```

<a id="sym-233437"></a>

## UE::Editor::DataStorage::FGlobalLock::SharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 49 · prototype

```
void UE::Editor::DataStorage::FGlobalLock::SharedLock(EGlobalLockScope Scope)
```

[Разбор связанной реализации](symbols-0234.md#sym-233427)

<a id="sym-233438"></a>

## UE::Editor::DataStorage::FGlobalLock::ExclusiveLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 50 · prototype

```
void UE::Editor::DataStorage::FGlobalLock::ExclusiveLock(EGlobalLockScope Scope)
```

[Разбор связанной реализации](symbols-0234.md#sym-233428)

<a id="sym-233439"></a>

## UE::Editor::DataStorage::FGlobalLock::Unlock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 51 · prototype

```
void UE::Editor::DataStorage::FGlobalLock::Unlock(EGlobalLockScope Scope)
```

[Разбор связанной реализации](symbols-0234.md#sym-233429)

<a id="sym-233440"></a>

## UE::Editor::DataStorage::FGlobalLock::GetLockStatus

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 53 · prototype

```
EGlobalLockStatus UE::Editor::DataStorage::FGlobalLock::GetLockStatus(EGlobalLockScope Scope)
```

[Разбор связанной реализации](symbols-0234.md#sym-233430)

<a id="sym-233441"></a>

## UE::Editor::DataStorage::FGlobalLock::InternalSharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 56 · prototype

```
void UE::Editor::DataStorage::FGlobalLock::InternalSharedLock()
```

[Разбор связанной реализации](symbols-0234.md#sym-233431)

<a id="sym-233442"></a>

## UE::Editor::DataStorage::FGlobalLock::InternalSharedUnlock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 57 · prototype

```
void UE::Editor::DataStorage::FGlobalLock::InternalSharedUnlock()
```

[Разбор связанной реализации](symbols-0234.md#sym-233432)

<a id="sym-233443"></a>

## UE::Editor::DataStorage::FScopedSharedLock::FScopedSharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 69 · prototype

```
UE::Editor::DataStorage::FScopedSharedLock::FScopedSharedLock(EGlobalLockScope InScope)
```

[Разбор связанной реализации](symbols-0234.md#sym-233433)

<a id="sym-233444"></a>

## UE::Editor::DataStorage::FScopedSharedLock::~FScopedSharedLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 70 · prototype

```
UE::Editor::DataStorage::FScopedSharedLock::~FScopedSharedLock()
```

[Разбор связанной реализации](symbols-0234.md#sym-233434)

<a id="sym-233445"></a>

## UE::Editor::DataStorage::FScopedExclusiveLock::FScopedExclusiveLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 79 · prototype

```
UE::Editor::DataStorage::FScopedExclusiveLock::FScopedExclusiveLock(EGlobalLockScope InScope)
```

[Разбор связанной реализации](symbols-0234.md#sym-233435)

<a id="sym-233446"></a>

## UE::Editor::DataStorage::FScopedExclusiveLock::~FScopedExclusiveLock

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/GlobalLock.h, строка 80 · prototype

```
UE::Editor::DataStorage::FScopedExclusiveLock::~FScopedExclusiveLock()
```

[Разбор связанной реализации](symbols-0234.md#sym-233436)

<a id="sym-233447"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::FAdjacencyListBackedHierarchyAccess

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 29 · prototype

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::FAdjacencyListBackedHierarchyAccess(const FConstructParams & Params)
```

[Разбор связанной реализации](symbols-0234.md#sym-233504)

<a id="sym-233448"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetChildTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 31 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetChildTagType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233505)

<a id="sym-233449"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 32 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentTagType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233506)

<a id="sym-233450"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetHierarchyDataColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 33 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetHierarchyDataColumnType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233507)

<a id="sym-233451"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetUnresolvedParentColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 34 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetUnresolvedParentColumnType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233508)

<a id="sym-233452"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentChangedColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 35 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentChangedColumnType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233509)

<a id="sym-233453"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 37 · prototype

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow(ICoreProvider * CoreProvider,RowHandle Target,RowHandle Parent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233514)

<a id="sym-233454"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 38 · prototype

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent(ICoreProvider * CoreProvider,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233518)

<a id="sym-233455"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 39 · prototype

```
RowHandle UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentRow(const ICoreProvider * CoreProvider,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233521)

<a id="sym-233456"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 41 · prototype

```
bool UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::HasChildren(const ICoreProvider & Context,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233510)

<a id="sym-233457"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 42 · prototype

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::WalkDepthFirst(const ICoreProvider & Context,RowHandle Row,TFunction<void (const ICoreProvider & Context,RowHandle Owner,RowHandle Target)> OnVisitedFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233511)

<a id="sym-233458"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 47 · prototype

```
bool UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::IterateChildren(const ICoreProvider & Context,RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,RowHandle Child)> OnVisitedFn) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233513)

<a id="sym-233459"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 52 · prototype

```
TFunction<RowHandle (const void *,const UScriptStruct *)> UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::CreateParentExtractionFunction() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233522)

<a id="sym-233460"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 55 · prototype

```
RowHandle UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParent(const ICommonQueryContext & Context,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233529)

<a id="sym-233461"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::FTedsRelationBackedHierarchyAccess

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 72 · prototype

```
UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::FTedsRelationBackedHierarchyAccess(RelationTypeHandle InRelationType,const UScriptStruct * InUnresolvedParentColumnType,const UScriptStruct * InParentChangedColumn=nullptr)
```

[Разбор связанной реализации](symbols-0234.md#sym-233539)

<a id="sym-233462"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetChildTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 77 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetChildTagType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–77

```
77 Возвращает nullptr
```

<a id="sym-233463"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 78 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentTagType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–78

```
78 Возвращает nullptr
```

<a id="sym-233464"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetHierarchyDataColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 79 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetHierarchyDataColumnType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-233465"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetUnresolvedParentColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 80 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetUnresolvedParentColumnType() const
```

AST · строки 80–80

```
80 Возвращает UnresolvedParentColumnType
```

<a id="sym-233466"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentChangedColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 81 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentChangedColumnType() const
```

AST · строки 81–81

```
81 Возвращает ParentChangedColumnType
```

<a id="sym-233467"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 83 · prototype

```
void UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetParentRow(ICoreProvider * CoreProvider,RowHandle Target,RowHandle Parent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233540)

<a id="sym-233468"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 84 · prototype

```
void UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetUnresolvedParent(ICoreProvider * CoreProvider,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233541)

<a id="sym-233469"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 85 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentRow(const ICoreProvider * CoreProvider,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233542)

<a id="sym-233470"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 87 · prototype

```
bool UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::HasChildren(const ICoreProvider & Context,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233543)

<a id="sym-233471"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 88 · prototype

```
void UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::WalkDepthFirst(const ICoreProvider & Context,RowHandle Row,TFunction<void (const ICoreProvider & Context,RowHandle Owner,RowHandle Target)> OnVisitedFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233544)

<a id="sym-233472"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 93 · prototype

```
bool UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::IterateChildren(const ICoreProvider & Context,RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,RowHandle Child)> OnVisitedFn) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233546)

<a id="sym-233473"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 98 · prototype

```
TFunction<RowHandle (const void *,const UScriptStruct *)> UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::CreateParentExtractionFunction() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233547)

<a id="sym-233474"></a>

## UE::Editor::DataStorage::GetHandleIndex

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 117 · function

```
int32 UE::Editor::DataStorage::GetHandleIndex(const FHierarchyHandle & Handle)
```

AST · строки 117–121

```
119 Объявляет — const FHierarchyHandleInterpretation& Interp = reinterpret_cast<const FHierarchyHandleInterpretation&>(Handle);
120 Возвращает Interp.IsSet ? Interp.Index : INDEX_NONE
```

<a id="sym-233475"></a>

## UE::Editor::DataStorage::GetHandleBackend

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 123 · function

```
EHierarchyBackend UE::Editor::DataStorage::GetHandleBackend(const FHierarchyHandle & Handle)
```

AST · строки 123–127

```
125 Объявляет — const FHierarchyHandleInterpretation& Interp = reinterpret_cast<const FHierarchyHandleInterpretation&>(Handle);
126 Возвращает Interp.IsSet ? static_cast<EHierarchyBackend>(Interp.Backend) : EHierarchyBackend::Legacy
```

<a id="sym-233476"></a>

## UE::Editor::DataStorage::CreateHandle

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 129 · function

```
FHierarchyHandle UE::Editor::DataStorage::CreateHandle(int32 Index,EHierarchyBackend Backend=EHierarchyBackend::Legacy)
```

AST · строки 129–140

```
131 Объявляет — FHierarchyHandle Handle;
133 Объявляет — FHierarchyHandleInterpretation& Interp = reinterpret_cast<FHierarchyHandleInterpretation&>(Handle);
134 Операция — new (&Interp) FHierarchyHandleInterpretation()
135 Записывает в Interp.Index значение Index
136 Записывает в Interp.IsSet значение true
137 Записывает в Interp.Backend значение static_cast<uint8>(Backend)
139 Возвращает Handle
```

<a id="sym-233477"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::GetAccessInterface

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 147 · function

```
const FTedsHierarchyAccessInterface * UE::Editor::DataStorage::FTedsHierarchyRegistrar::GetAccessInterface(FHierarchyHandle Handle) const
```

AST · строки 147–154

```
149 Если (int32 Index = GetHandleIndex(Handle); Index != INDEX_NONE)
151   Возвращает RegisteredHierarchies[Index].AccessInterface.Get()
153 Возвращает nullptr
```

<a id="sym-233478"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::ListHierarchyNames

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 156 · function

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::ListHierarchyNames(TFunctionRef<void (const FName & HierarchyName)> Callback) const
```

AST · строки 156–162

```
158 Цикл — for (int32 HierarchyIndex = 0; HierarchyIndex < RegisteredHierarchies.Num(); ++HierarchyIndex)
160   Вызывает Callback(RegisteredHierarchies[HierarchyIndex].Name)
```

<a id="sym-233479"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::ResolveHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 164 · function

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::ResolveHierarchy(ICoreProvider & CoreProvider,FHierarchyHandle HierarchyHandle)
```

AST · строки 164–209

```
166 Объявляет — using namespace UE::Editor::DataStorage::Queries;
168 Если (int32 Index = GetHandleIndex(HierarchyHandle); Index != INDEX_NONE)
170   Если (FTedsHierarchyAccessInterface* AccessInterface = RegisteredHierarchies[Index].AccessInterface.Get())
173     Если (RegisteredHierarchies[Index].UnresolvedChildRowsQueryHandle == InvalidQueryHandle)
175       Записывает в RegisteredHierarchies[Index].UnresolvedChildRowsQueryHandle значение CoreProvider.RegisterQuery( Select() .Where() .All(AccessInterface->GetUnresolvedParentColumnType()) .Compile())
182     Объявляет — FRowHandleArray CollectedRows;
184     Вызывает CoreProvider.RunQuery(RegisteredHierarchies[Index].UnresolvedChildRowsQueryHandle, CreateDirectQueryCallbackBinding( [&CollectedRows](IDirectQueryContext& Context, const RowHandle*) { CollectedRows.Append(Context.GetRowHandles()); }))
191     Перебор — for (RowHandle UnresolvedChildRow : CollectedRows.GetRows())
193       Если (const void* UnresolvedParentColumnData = CoreProvider.GetColumnData(UnresolvedChildRow, AccessInterface->GetUnresolvedParentColumnType()))
195         Объявляет — const FEditorDataHierarchyUnresolvedParent_Template* UnresolvedParentColumn = static_cast<const FEditorDataHierarchyUnresolvedParent_Template*>(UnresolvedParentColumnData);
198         Объявляет — RowHandle ParentRow = CoreProvider.LookupMappedRow(UnresolvedParentColumn->MappingDomain, UnresolvedParentColumn->ParentId);
200         Если (CoreProvider.IsRowAvailable(ParentRow))
202           Вызывает AccessInterface->SetParentRow(&CoreProvider, UnresolvedChildRow, ParentRow)
```

<a id="sym-233480"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::ResolveHierarchy::__anon68427f240102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 186 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::ResolveHierarchy::__anon68427f240102(IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [&CollectedRows]
187 Вызывает CollectedRows.Append(Context.GetRowHandles())
```

<a id="sym-233481"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::~FTedsHierarchyRegistrar

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 211 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::~FTedsHierarchyRegistrar()
```

AST · строки 211–220

```
213 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
215   Цикл — for (int32 HierarchyIndex = 0; HierarchyIndex < RegisteredHierarchies.Num(); ++HierarchyIndex)
217     Вызывает Storage->UnregisterQuery(RegisteredHierarchies[HierarchyIndex].UnresolvedChildRowsQueryHandle)
```

<a id="sym-233482"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 222 · function

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchy(ICoreProvider * InProvider,const FHierarchyRegistrationParams & RegistrationParams)
```

AST · строки 222–230

```
224 Если (RegistrationParams.Backend == FHierarchyRegistrationParams::EBackend::Relations)
226   Возвращает RegisterHierarchyRelations(InProvider, RegistrationParams)
229 Возвращает RegisterHierarchyLegacy(InProvider, RegistrationParams)
```

<a id="sym-233483"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 232 · function

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy(ICoreProvider * InProvider,const FHierarchyRegistrationParams & RegistrationParams)
```

AST с фрагментами · строки 232–331

```
235 Объявляет — const UScriptStruct* HierarchyData = [InProvider, &RegistrationParams]() { FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyData_Template::StaticStruct(), .Identifier = RegistrationParams.Name }; return InProvider->GenerateDynamicColumn(Desc); }();
245 Объявляет — const UScriptStruct* ParentTag = [InProvider, &RegistrationParams]() { FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyParentTag_Template::StaticStruct(), .Identifier = RegistrationParams.Name }; return InProvider->GenerateDynamicColumn(Desc); }();
255 Объявляет — const UScriptStruct* ChildTag = [InProvider, &RegistrationParams]() { FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyChildTag_Template::StaticStruct(), .Identifier = RegistrationParams.Name }; return InProvider->GenerateDynamicColumn(Desc); }();
265 Объявляет — const UScriptStruct* UnresolvedParentColumn = [InProvider, &RegistrationParams]() { FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyUnresolvedParent_Template::StaticStruct(), .Identifier = RegistrationParams.Name }; return InProvider->GenerateDynamicColumn(Desc); }();
275 Объявляет — const UScriptStruct* ParentChangedColumn = nullptr;
278 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (RegistrationParams.ParentChangedColumn)
281 Записывает в ParentChangedColumn значение RegistrationParams.ParentChangedColumn
283 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS else if (RegistrationParams.bEnableParentChangedColumn)
286 Записывает в ParentChangedColumn значение [InProvider, &RegistrationParams]() { FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyParentChangedTag_Template::StaticStruct(), .Identifier = RegistrationParams.Name }; return InProvider->GenerateDynamicColumn(Desc); }()
297 Объявляет — TUniquePtr<FTedsHierarchyAccessInterface> AccessInterface = [&]() { FAdjacencyListBackedHierarchyAccess::FConstructParams Params { .ChildTag = ChildTag, .ParentTag = ParentTag, .HierarchyData = HierarchyData, .UnresolvedParentColumn = UnresolvedParentColumn, .ParentChangedColumn = ParentChangedColumn }; return MakeUnique<FAdjacencyListBackedHierarchyAccess>(Params); }();
310 Объявляет — FRegisteredHierarchy RegisteredHierarchy { .Name = RegistrationParams.Name, .ChildTag = ChildTag, .ParentTag = ParentTag, .HierarchyData = HierarchyData, .UnresolvedParentColumn = UnresolvedParentColumn, .ParentChangedColumn = ParentChangedColumn, .AccessInterface = MoveTemp(AccessInterface), .Backend = EHierarchyBackend::Legacy };
322 Объявляет — int32 Index = RegisteredHierarchies.Num();
323 Вызывает RegisteredHierarchies.Emplace(MoveTemp(RegisteredHierarchy))
325 Объявляет — FHierarchyHandle HierarchyHandle = CreateHandle(Index, EHierarchyBackend::Legacy);
327 Вызывает RegisterObservers(*InProvider, HierarchyHandle)
328 Вызывает RegisterProcessors(*InProvider, HierarchyHandle)
330 Возвращает HierarchyHandle
```

<a id="sym-233484"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 236 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240202()
```

Лямбда AST · строки 236–243

```
235 Захват лямбды — [InProvider, &RegistrationParams]
237 Объявляет — FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyData_Template::StaticStruct(), .Identifier = RegistrationParams.Name };
242 Возвращает InProvider->GenerateDynamicColumn(Desc)
```

<a id="sym-233485"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 246 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240302()
```

Лямбда AST · строки 246–253

```
245 Захват лямбды — [InProvider, &RegistrationParams]
247 Объявляет — FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyParentTag_Template::StaticStruct(), .Identifier = RegistrationParams.Name };
252 Возвращает InProvider->GenerateDynamicColumn(Desc)
```

<a id="sym-233486"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 256 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240402()
```

Лямбда AST · строки 256–263

```
255 Захват лямбды — [InProvider, &RegistrationParams]
257 Объявляет — FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyChildTag_Template::StaticStruct(), .Identifier = RegistrationParams.Name };
262 Возвращает InProvider->GenerateDynamicColumn(Desc)
```

<a id="sym-233487"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 266 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240502()
```

Лямбда AST · строки 266–273

```
265 Захват лямбды — [InProvider, &RegistrationParams]
267 Объявляет — FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyUnresolvedParent_Template::StaticStruct(), .Identifier = RegistrationParams.Name };
272 Возвращает InProvider->GenerateDynamicColumn(Desc)
```

<a id="sym-233488"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 287 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240602()
```

Лямбда AST · строки 287–294

```
286 Захват лямбды — [InProvider, &RegistrationParams]
288 Объявляет — FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyParentChangedTag_Template::StaticStruct(), .Identifier = RegistrationParams.Name };
293 Возвращает InProvider->GenerateDynamicColumn(Desc)
```

<a id="sym-233489"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 298 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy::__anon68427f240702()
```

Лямбда AST · строки 298–308

```
297 Захват лямбды — [&]
299 Объявляет — FAdjacencyListBackedHierarchyAccess::FConstructParams Params { .ChildTag = ChildTag, .ParentTag = ParentTag, .HierarchyData = HierarchyData, .UnresolvedParentColumn = UnresolvedParentColumn, .ParentChangedColumn = ParentChangedColumn };
307 Возвращает MakeUnique<FAdjacencyListBackedHierarchyAccess>(Params)
```

<a id="sym-233490"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyRelations

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 333 · function

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyRelations(ICoreProvider * InProvider,const FHierarchyRegistrationParams & RegistrationParams)
```

AST · строки 333–399

```
336 Объявляет — FRelationRegistrationParams RelationParams;
337 Записывает в RelationParams.Name значение RegistrationParams.Name
338 Записывает в RelationParams.Traits.HierarchyMode значение EHierarchyMode::IntervalEncoded
339 Записывает в RelationParams.Traits.Subject.bExclusive значение false
340 Записывает в RelationParams.Traits.Object.bExclusive значение true
343 Записывает в RelationParams.Traits.Object.DestructionPolicy значение FTedsRelationRoleTraits::EDestructionPolicy::CleanUp
346 Записывает в RelationParams.bEnableSubjectChangedColumn значение RegistrationParams.bEnableParentChangedColumn
348 Объявляет — const RelationTypeHandle RelationType = InProvider->RegisterRelationType(RelationParams);
349 Если (RelationType == InvalidRelationTypeHandle)
351   Возвращает FHierarchyHandle()
355 Объявляет — const UScriptStruct* ParentChangedColumn = RegistrationParams.bEnableParentChangedColumn ? InProvider->GetRelationSubjectChangedColumn(RelationType) : nullptr;
362 Объявляет — const UScriptStruct* UnresolvedParentColumn = [InProvider, &RegistrationParams]() { FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyUnresolvedParent_Template::StaticStruct(), .Identifier = RegistrationParams.Name }; return InProvider->GenerateDynamicColumn(Desc); }();
373 Объявляет — TUniquePtr<FTedsHierarchyAccessInterface> AccessInterface = MakeUnique<FTedsRelationBackedHierarchyAccess>(RelationType, UnresolvedParentColumn, ParentChangedColumn);
376 Объявляет — FRegisteredHierarchy RegisteredHierarchy { .Name = RegistrationParams.Name, .ChildTag = nullptr, .ParentTag = nullptr, .HierarchyData = nullptr, .UnresolvedParentColumn = UnresolvedParentColumn, .ParentChangedColumn = ParentChangedColumn, .AccessInterface = MoveTemp(AccessInterface), .Backend = EHierarchyBackend::Relations, .HierarchyRelationType = RelationType };
389 Объявляет — int32 Index = RegisteredHierarchies.Num();
390 Вызывает RegisteredHierarchies.Emplace(MoveTemp(RegisteredHierarchy))
392 Объявляет — FHierarchyHandle HierarchyHandle = CreateHandle(Index, EHierarchyBackend::Relations);
396 Вызывает RegisterProcessors(*InProvider, HierarchyHandle)
398 Возвращает HierarchyHandle
```

<a id="sym-233491"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyRelations::__anon68427f240802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 363 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyRelations::__anon68427f240802()
```

Лямбда AST · строки 363–370

```
362 Захват лямбды — [InProvider, &RegistrationParams]
364 Объявляет — FDynamicColumnDescription Desc { .TemplateType = FEditorDataHierarchyUnresolvedParent_Template::StaticStruct(), .Identifier = RegistrationParams.Name };
369 Возвращает InProvider->GenerateDynamicColumn(Desc)
```

<a id="sym-233492"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindHierarchyByName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 401 · function

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindHierarchyByName(const FName & Name) const
```

AST · строки 401–411

```
403 Цикл — for (int32 HierarchyIndex = 0; HierarchyIndex < RegisteredHierarchies.Num(); ++HierarchyIndex)
405   Если (RegisteredHierarchies[HierarchyIndex].Name == Name)
407     Возвращает CreateHandle(HierarchyIndex, RegisteredHierarchies[HierarchyIndex].Backend)
410 Возвращает FHierarchyHandle()
```

<a id="sym-233493"></a>

## UE::Editor::DataStorage::__anon68427f240902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 414 · function

```
int32 UE::Editor::DataStorage::__anon68427f240902(const ICommonQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 414–427

```
413 Захват лямбды — []
415 Объявляет — int32 RowIndex = INDEX_NONE;
416 Объявляет — TConstArrayView<RowHandle> RowHandes = Context.GetRowHandles();
417 Объявляет — const int32 RowCount = RowHandes.Num();
418 Цикл — for (int32 CandidateRowIndex = 0; CandidateRowIndex < RowCount; ++CandidateRowIndex)
420   Если (RowHandes[CandidateRowIndex] == Row)
422     Записывает в RowIndex значение CandidateRowIndex
423     Выходит из ближайшего цикла или switch — break;
426 Возвращает RowIndex
```

<a id="sym-233494"></a>

## UE::Editor::DataStorage::GetHierarchyDataComponentHelperInProcessor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 429 · function

```
FEditorDataHierarchyData_Template * UE::Editor::DataStorage::GetHierarchyDataComponentHelperInProcessor(ICommonQueryContext & Context,RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 429–436

```
431 Объявляет — const int RowIndexInChunk = Hack_FindRowIndexInChunk(Context, Row);
432 Вызывает check(RowIndexInChunk != INDEX_NONE)
433 Объявляет — void* HierarchyDataComponentArrayStart = Context.GetMutableColumn(ColumnType);
434 Объявляет — uint8* HierarchyDataComponentObjectAddress = static_cast<uint8*>(HierarchyDataComponentArrayStart) + (RowIndexInChunk * ColumnType->GetStructureSize());
435 Возвращает reinterpret_cast<FEditorDataHierarchyData_Template*>(HierarchyDataComponentObjectAddress)
```

<a id="sym-233495"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 438 · function

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers(ICoreProvider & DataStorage,const FHierarchyHandle & Handle)
```

AST · строки 438–558

```
440 Объявляет — using namespace UE::Editor::DataStorage::Queries;
442 Объявляет — const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle);
443 Вызывает checkf(Hierarchy, TEXT("Couldn't find hierarchy that was just registered, observers for the hierarchy could not be registered successfully"))
445 Объявляет — QueryHandle Subquery = DataStorage.RegisterQuery( Select() .ReadWrite(Hierarchy->HierarchyData) .Compile());
450 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove child from parent's child array"), FObserver(FObserver::EEvent::Remove, Hierarchy->ChildTag), [this, Handle](IQueryContext& Context, RowHandle Row) { const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle); FEditorDataHierarchyData_Template* ChildHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(Context, Row, Hierarchy->HierarchyData); if (ChildHierarchyDataComponent->Parent == InvalidRowHandle) { return; } // Remove the ParentTag from the parent row if it has no more children bool bRemoveParentTag = false; bool bRemoveParentsDataColumn = false; Context.RunSubquery(0, ChildHierarchyDataComponent->Parent, CreateSubqueryCallbackBinding([Row, &bRemoveParentTag, &bRemoveParentsDataColumn, Hierarchy](ISubqueryContext& SubQueryContext, RowHandle ParentRow) { FEditorDataHierarchyData_Template* ParentHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(SubQueryContext, ParentRow, Hierarchy->HierarchyData); ParentHierarchyDataComponent->Children.RemoveSwap(FTedsRowHandle(Row)); if (ParentHierarchyDataComponent->Children.IsEmpty()) { bRemoveParentTag = true; if (ParentHierarchyDataComponent->Parent == InvalidRowHandle) { bRemoveParentsDataColumn = true; } } })); if (bRemoveParentsDataColumn) { Context.RemoveColumns(ChildHierarchyDataComponent->Parent, {Hierarchy->HierarchyData}); } if (bRemoveParentTag) { Context.RemoveColumns(ChildHierarchyDataComponent->Parent, {Hierarchy->ParentTag}); } ChildHierarchyDataComponent->Parent = InvalidRowHandle; } ) .ReadWrite(Hierarchy->HierarchyData) .DependsOn().SubQuery(Subquery) .Compile())
497 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove parent reference from children of destroyed parent"), FObserver(FObserver::EEvent::Remove, Hierarchy->ParentTag), [this, Handle](IQueryContext& Context, RowHandle ParentRow) { const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle); FEditorDataHierarchyData_Template* ParentHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(Context, ParentRow, Hierarchy->HierarchyData); for (int32 ChildIndex = 0; ChildIndex < ParentHierarchyDataComponent->Children.Num(); ++ChildIndex) { RowHandle ChildRow = ParentHierarchyDataComponent->Children[ChildIndex]; Context.RunSubquery(0, ChildRow, CreateSubqueryCallbackBinding([ParentRow, Hierarchy](ISubqueryContext& SubQueryContext, RowHandle ChildRow) { FEditorDataHierarchyData_Template* ChildHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(SubQueryContext, ChildRow, Hierarchy->HierarchyData); ChildHierarchyDataComponent->Parent = InvalidRowHandle; if (ChildHierarchyDataComponent->Children.IsEmpty()) { SubQueryContext.RemoveColumns(ChildRow, {Hierarchy->HierarchyData}); } })); Context.RemoveColumns(ChildRow, {Hierarchy->ChildTag}); if (Hierarchy->ParentChangedColumn) { Context.AddColumns(ChildRow, {Hierarchy->ParentChangedColumn}); } } ParentHierarchyDataComponent->Children.Reset(); if (ParentHierarchyDataComponent->Parent == InvalidRowHandle) { Context.RemoveColumns(ParentRow, {Hierarchy->HierarchyData}); } } ) .ReadWrite(Hierarchy->HierarchyData) .DependsOn().SubQuery(Subquery) .Compile())
540 Если (Hierarchy->ParentChangedColumn)
542   Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove Parent Changed Tag at the end of the frame"), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [this, Handle](IQueryContext& Context, const RowHandle* Rows) { if (const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle)) { Context.RemoveColumns(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()), {Hierarchy->ParentChangedColumn}); } } ) .Where() .All(Hierarchy->ParentChangedColumn) .Compile())
```

<a id="sym-233496"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 455 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240a02(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 455–491

```
454 Захват лямбды — [this, Handle]
456 Объявляет — const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle);
458 Объявляет — FEditorDataHierarchyData_Template* ChildHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(Context, Row, Hierarchy->HierarchyData);
460 Если (ChildHierarchyDataComponent->Parent == InvalidRowHandle)
462   Завершает вызов без значения
465 Объявляет — bool bRemoveParentTag = false;
466 Объявляет — bool bRemoveParentsDataColumn = false;
467 Вызывает Context.RunSubquery(0, ChildHierarchyDataComponent->Parent, CreateSubqueryCallbackBinding([Row, &bRemoveParentTag, &bRemoveParentsDataColumn, Hierarchy](ISubqueryContext& SubQueryContext, RowHandle ParentRow) { FEditorDataHierarchyData_Template* ParentHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(SubQueryContext, ParentRow, Hierarchy->HierarchyData); ParentHierarchyDataComponent->Children.RemoveSwap(FTedsRowHandle(Row)); if (ParentHierarchyDataComponent->Children.IsEmpty()) { bRemoveParentTag = true; if (ParentHierarchyDataComponent->Parent == InvalidRowHandle) { bRemoveParentsDataColumn = true; } } }))
481 Если (bRemoveParentsDataColumn)
483   Вызывает Context.RemoveColumns(ChildHierarchyDataComponent->Parent, {Hierarchy->HierarchyData})
485 Если (bRemoveParentTag)
487   Вызывает Context.RemoveColumns(ChildHierarchyDataComponent->Parent, {Hierarchy->ParentTag})
490 Записывает в ChildHierarchyDataComponent->Parent значение InvalidRowHandle
```

<a id="sym-233497"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240a02::__anon68427f240b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 468 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240a02::__anon68427f240b02(ISubqueryContext& SubQueryContext, RowHandle ParentRow)
```

Лямбда AST · строки 468–480

```
467 Захват лямбды — [Row, &bRemoveParentTag, &bRemoveParentsDataColumn, Hierarchy]
469 Объявляет — FEditorDataHierarchyData_Template* ParentHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(SubQueryContext, ParentRow, Hierarchy->HierarchyData);
471 Вызывает ParentHierarchyDataComponent->Children.RemoveSwap(FTedsRowHandle(Row))
472 Если (ParentHierarchyDataComponent->Children.IsEmpty())
474   Записывает в bRemoveParentTag значение true
475   Если (ParentHierarchyDataComponent->Parent == InvalidRowHandle)
477     Записывает в bRemoveParentsDataColumn значение true
```

<a id="sym-233498"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 502 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240c02(IQueryContext& Context, RowHandle ParentRow)
```

Лямбда AST · строки 502–534

```
501 Захват лямбды — [this, Handle]
503 Объявляет — const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle);
505 Объявляет — FEditorDataHierarchyData_Template* ParentHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(Context, ParentRow, Hierarchy->HierarchyData);
507 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentHierarchyDataComponent->Children.Num(); ++ChildIndex)
509   Объявляет — RowHandle ChildRow = ParentHierarchyDataComponent->Children[ChildIndex];
510   Вызывает Context.RunSubquery(0, ChildRow, CreateSubqueryCallbackBinding([ParentRow, Hierarchy](ISubqueryContext& SubQueryContext, RowHandle ChildRow) { FEditorDataHierarchyData_Template* ChildHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(SubQueryContext, ChildRow, Hierarchy->HierarchyData); ChildHierarchyDataComponent->Parent = InvalidRowHandle; if (ChildHierarchyDataComponent->Children.IsEmpty()) { SubQueryContext.RemoveColumns(ChildRow, {Hierarchy->HierarchyData}); } }))
521   Вызывает Context.RemoveColumns(ChildRow, {Hierarchy->ChildTag})
523   Если (Hierarchy->ParentChangedColumn)
525     Вызывает Context.AddColumns(ChildRow, {Hierarchy->ParentChangedColumn})
529 Вызывает ParentHierarchyDataComponent->Children.Reset()
530 Если (ParentHierarchyDataComponent->Parent == InvalidRowHandle)
532   Вызывает Context.RemoveColumns(ParentRow, {Hierarchy->HierarchyData})
```

<a id="sym-233499"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240c02::__anon68427f240d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 511 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240c02::__anon68427f240d02(ISubqueryContext& SubQueryContext, RowHandle ChildRow)
```

Лямбда AST · строки 511–519

```
510 Захват лямбды — [ParentRow, Hierarchy]
512 Объявляет — FEditorDataHierarchyData_Template* ChildHierarchyDataComponent = GetHierarchyDataComponentHelperInProcessor(SubQueryContext, ChildRow, Hierarchy->HierarchyData);
514 Записывает в ChildHierarchyDataComponent->Parent значение InvalidRowHandle
515 Если (ChildHierarchyDataComponent->Children.IsEmpty())
517   Вызывает SubQueryContext.RemoveColumns(ChildRow, {Hierarchy->HierarchyData})
```

<a id="sym-233500"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 547 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers::__anon68427f240e02(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 547–552

```
546 Захват лямбды — [this, Handle]
548 Если (const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle))
550   Вызывает Context.RemoveColumns(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()), {Hierarchy->ParentChangedColumn})
```

<a id="sym-233501"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterProcessors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 560 · function

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterProcessors(ICoreProvider & CoreProvider,const FHierarchyHandle & Handle)
```

AST · строки 560–603

```
562 Объявляет — using namespace UE::Editor::DataStorage::Queries;
564 Объявляет — const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle);
565 Вызывает checkf(Hierarchy, TEXT("Couldn't find hierarchy that was just registered, processors for the hierarchy could not be registered successfully"))
567 Объявляет — auto ProcessorQuery = Select( TEXT("Resolve hierarchy rows"), FProcessor(EQueryTickPhase::PrePhysics, CoreProvider.GetQueryTickGroupName(EQueryTickGroups::Default)), [this, Handle](IQueryContext& Context, RowHandle Row) { const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle); FEditorDataHierarchyUnresolvedParent_Template* UnresolvedParentColumn; { const int RowIndexInChunk = Hack_FindRowIndexInChunk(Context, Row); check(RowIndexInChunk != INDEX_NONE); void* HierarchyDataComponentArrayStart = Context.GetMutableColumn(Hierarchy->UnresolvedParentColumn); uint8* HierarchyDataComponentObjectAddress = static_cast<uint8*>(HierarchyDataComponentArrayStart) + (RowIndexInChunk * Hierarchy->UnresolvedParentColumn->GetStructureSize()); UnresolvedParentColumn = reinterpret_cast<FEditorDataHierarchyUnresolvedParent_Template*>(HierarchyDataComponentObjectAddress); } RowHandle ParentRow = Context.LookupMappedRow(UnresolvedParentColumn->MappingDomain, UnresolvedParentColumn->ParentId); if (Context.IsRowAvailable(ParentRow)) { // Routes through HierarchyAccessInterface -- each backend's SetParentRow // handles the correct storage (Legacy: adjacency-list column; Relations: CreateRelation). Context.SetParentRow(Row, ParentRow); Context.RemoveColumns(Row, {Hierarchy->UnresolvedParentColumn}); } });
597 Вызывает ProcessorQuery.AccessesHierarchy(Hierarchy->Name)
599 Вызывает CoreProvider.RegisterQuery( ProcessorQuery .ReadWrite(Hierarchy->UnresolvedParentColumn) .Compile())
```

<a id="sym-233502"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterProcessors::__anon68427f240f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 571 · function

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterProcessors::__anon68427f240f02(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 571–591

```
570 Захват лямбды — [this, Handle]
572 Объявляет — const FRegisteredHierarchy* Hierarchy = FindRegisteredHierarchy(Handle);
574 Объявляет — FEditorDataHierarchyUnresolvedParent_Template* UnresolvedParentColumn;
576 Объявляет — const int RowIndexInChunk = Hack_FindRowIndexInChunk(Context, Row);
577 Вызывает check(RowIndexInChunk != INDEX_NONE)
578 Объявляет — void* HierarchyDataComponentArrayStart = Context.GetMutableColumn(Hierarchy->UnresolvedParentColumn);
579 Объявляет — uint8* HierarchyDataComponentObjectAddress = static_cast<uint8*>(HierarchyDataComponentArrayStart) + (RowIndexInChunk * Hierarchy->UnresolvedParentColumn->GetStructureSize());
580 Записывает в UnresolvedParentColumn значение reinterpret_cast<FEditorDataHierarchyUnresolvedParent_Template*>(HierarchyDataComponentObjectAddress)
583 Объявляет — RowHandle ParentRow = Context.LookupMappedRow(UnresolvedParentColumn->MappingDomain, UnresolvedParentColumn->ParentId);
584 Если (Context.IsRowAvailable(ParentRow))
588   Вызывает Context.SetParentRow(Row, ParentRow)
589   Вызывает Context.RemoveColumns(Row, {Hierarchy->UnresolvedParentColumn})
```

<a id="sym-233503"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindRegisteredHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 605 · function

```
const FTedsHierarchyRegistrar::FRegisteredHierarchy * UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindRegisteredHierarchy(const FHierarchyHandle & Handle)
```

AST · строки 605–613

```
607 Объявляет — int32 Index = GetHandleIndex(Handle);
608 Если (Index != INDEX_NONE)
610   Возвращает &RegisteredHierarchies[Index]
612 Возвращает nullptr
```

<a id="sym-233504"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::FAdjacencyListBackedHierarchyAccess

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 615 · function

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::FAdjacencyListBackedHierarchyAccess(const FConstructParams & Params)
```

AST · строки 615–624

```
616 Инициализирует — : ChildTag(Params.ChildTag) , ParentTag(Params.ParentTag) , HierarchyDataColumnType(Params.HierarchyData) , UnresolvedParentColumnType(Params.UnresolvedParentColumn) , ParentChangedColumn(Params.ParentChangedColumn)
623 Вызывает check(!HierarchyDataColumnType || HierarchyDataColumnType->IsChildOf(FEditorDataHierarchyData_Template::StaticStruct()))
```

<a id="sym-233505"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetChildTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 626 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetChildTagType() const
```

AST · строки 626–629

```
628 Возвращает ChildTag
```

<a id="sym-233506"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 631 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentTagType() const
```

AST · строки 631–634

```
633 Возвращает ParentTag
```

<a id="sym-233507"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetHierarchyDataColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 636 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetHierarchyDataColumnType() const
```

AST · строки 636–639

```
638 Возвращает HierarchyDataColumnType
```

<a id="sym-233508"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetUnresolvedParentColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 641 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetUnresolvedParentColumnType() const
```

AST · строки 641–644

```
643 Возвращает UnresolvedParentColumnType
```

<a id="sym-233509"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentChangedColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 646 · function

```
const UScriptStruct * UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentChangedColumnType() const
```

AST · строки 646–649

```
648 Возвращает ParentChangedColumn
```

<a id="sym-233510"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 651 · function

```
bool UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::HasChildren(const ICoreProvider & Context,RowHandle Row) const
```

AST · строки 651–655

```
653 Объявляет — const FEditorDataHierarchyData_Template* Hierarchy = static_cast<const FEditorDataHierarchyData_Template*>(Context.GetColumnData(Row, HierarchyDataColumnType));
654 Возвращает Hierarchy && !Hierarchy->Children.IsEmpty()
```

<a id="sym-233511"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 657 · function

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::WalkDepthFirst(const ICoreProvider & Context,RowHandle Row,TFunction<void (const ICoreProvider & Context,RowHandle Owner,RowHandle Target)> OnVisitedFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

AST · строки 657–703

```
663 Если (!Context.IsRowAvailable(Row))
665   Завершает вызов без значения
668 Объявляет — auto WalkDepthFirstImpl = [this, TraversalOrder](const ICoreProvider& Context_, RowHandle Row, decltype(OnVisitedFn)& OnVisitedFn_, auto& WalkDepthFirstImplRef) -> void { const FEditorDataHierarchyData_Template* HierarchyData = static_cast<const FEditorDataHierarchyData_Template*>(Context_.GetColumnData(Row, HierarchyDataColumnType)); if (HierarchyData) { for (RowHandle ChildRow : HierarchyData->Children) { if (TraversalOrder == ICoreProvider::ETraversalOrder::PreOrder) { OnVisitedFn_(Context_, Row, ChildRow); } WalkDepthFirstImplRef(Context_, ChildRow, OnVisitedFn_, WalkDepthFirstImplRef); if (TraversalOrder == ICoreProvider::ETraversalOrder::PostOrder) { OnVisitedFn_(Context_, Row, ChildRow); } } } };
690 Если (TraversalOrder == ICoreProvider::ETraversalOrder::PreOrder)
693   Вызывает OnVisitedFn(Context, InvalidRowHandle /*no parent*/, Row)
696 Вызывает WalkDepthFirstImpl(Context, Row, OnVisitedFn, WalkDepthFirstImpl)
698 Если (TraversalOrder == ICoreProvider::ETraversalOrder::PostOrder)
701   Вызывает OnVisitedFn(Context, InvalidRowHandle /*no parent*/, Row)
```

<a id="sym-233512"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::WalkDepthFirst::__anon68427f241002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 669 · function

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::WalkDepthFirst::__anon68427f241002(const ICoreProvider& Context_, RowHandle Row, decltype(OnVisitedFn)& OnVisitedFn_, auto& WalkDepthFirstImplRef)
```

Лямбда AST · строки 669–688

```
668 Захват лямбды — [this, TraversalOrder]
670 Объявляет — const FEditorDataHierarchyData_Template* HierarchyData = static_cast<const FEditorDataHierarchyData_Template*>(Context_.GetColumnData(Row, HierarchyDataColumnType));
671 Если (HierarchyData)
673   Перебор — for (RowHandle ChildRow : HierarchyData->Children)
675     Если (TraversalOrder == ICoreProvider::ETraversalOrder::PreOrder)
677       Вызывает OnVisitedFn_(Context_, Row, ChildRow)
680     Вызывает WalkDepthFirstImplRef(Context_, ChildRow, OnVisitedFn_, WalkDepthFirstImplRef)
682     Если (TraversalOrder == ICoreProvider::ETraversalOrder::PostOrder)
684       Вызывает OnVisitedFn_(Context_, Row, ChildRow)
```

<a id="sym-233513"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 705 · function

```
bool UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::IterateChildren(const ICoreProvider & Context,RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,RowHandle Child)> OnVisitedFn) const
```

AST · строки 705–725

```
708 Если (!Context.IsRowAvailable(Row))
710   Возвращает false
713 Объявляет — const FEditorDataHierarchyData_Template* HierarchyData = static_cast<const FEditorDataHierarchyData_Template*>(Context.GetColumnData(Row, HierarchyDataColumnType));
714 Если (HierarchyData)
716   Перебор — for (RowHandle ChildRow : HierarchyData->Children)
718     Если (!OnVisitedFn(Context, ChildRow))
720       Возвращает false
724 Возвращает true
```

<a id="sym-233514"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 727 · function

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow(ICoreProvider * CoreProvider,RowHandle Target,RowHandle Parent) const
```

AST · строки 727–842

```
731 Если (!CoreProvider->IsRowAvailable(Target))
733   Завершает вызов без значения
736 Вызывает CoreProvider->RemoveColumn(Target, UnresolvedParentColumnType)
738 Объявляет — auto AddHierarchyDataColumn = [this](ICoreProvider* CoreProvider, RowHandle Row, RowHandle ParentRow) { CoreProvider->AddColumnData( Row, HierarchyDataColumnType, [ParentRow](void* Dest, const UScriptStruct& ColumnType) { ColumnType.InitializeStruct(Dest); FEditorDataHierarchyData_Template* HierarchyDataColumn = static_cast<FEditorDataHierarchyData_Template*>(Dest); check(HierarchyDataColumn->Parent == InvalidRowHandle); HierarchyDataColumn->Parent = ParentRow; }, [](const UScriptStruct& ColumnType, void* Destination, void* Source) { // We could get away with defining this as the move operator of the base class as // it should be the same as whatever is in HierarchyDataColumnType // However, it is technically slicing. new (Destination) FEditorDataHierarchyData_Template(MoveTemp(*static_cast<FEditorDataHierarchyData_Template*>(Source))); } ); };
760 Объявляет — RowHandle PreviousParent = InvalidRowHandle;
761 Объявляет — FEditorDataHierarchyData_Template* HierarchyDataColumn_Target;
762 Если (void* TargetHierarchyDataColumnAddress = CoreProvider->GetColumnData(Target, HierarchyDataColumnType); TargetHierarchyDataColumnAddress == nullptr)
764   Вызывает AddHierarchyDataColumn(CoreProvider, Target, Parent)
765   Записывает в TargetHierarchyDataColumnAddress значение CoreProvider->GetColumnData(Target, HierarchyDataColumnType)
766   Вызывает check(TargetHierarchyDataColumnAddress)
767   Записывает в HierarchyDataColumn_Target значение static_cast<FEditorDataHierarchyData_Template*>(TargetHierarchyDataColumnAddress)
769 Иначе
771   Записывает в HierarchyDataColumn_Target значение static_cast<FEditorDataHierarchyData_Template*>(TargetHierarchyDataColumnAddress)
772   Записывает в PreviousParent значение HierarchyDataColumn_Target->Parent
775 Если (CoreProvider->IsRowAvailable(Parent))
778   Если (Parent != PreviousParent)
780     Объявляет — FEditorDataHierarchyData_Template* HierarchyDataColumn_PreviousParent = nullptr;
781     Если (void* PreviousParentHierarchyDataColumnAddress = CoreProvider->GetColumnData(PreviousParent, HierarchyDataColumnType))
783       Записывает в HierarchyDataColumn_PreviousParent значение static_cast<FEditorDataHierarchyData_Template*>(PreviousParentHierarchyDataColumnAddress)
787     Если (HierarchyDataColumn_PreviousParent)
789       Вызывает HierarchyDataColumn_PreviousParent->Children.RemoveSwap(FTedsRowHandle(Target))
791       Если (HierarchyDataColumn_PreviousParent->Children.IsEmpty())
793         Если (HierarchyDataColumn_PreviousParent->Parent == InvalidRowHandle)
795           Вызывает CoreProvider->RemoveColumn(PreviousParent, HierarchyDataColumnType)
797         Вызывает CoreProvider->RemoveColumn(PreviousParent, ParentTag)
802     Записывает в HierarchyDataColumn_Target->Parent значение Parent
803     Вызывает CoreProvider->AddColumn(Target, ChildTag)
805     Объявляет — FEditorDataHierarchyData_Template* HierarchyDataColumn_Parent;
806     Если (void* ParentHierarchyDataColumnAddress = CoreProvider->GetColumnData(Parent, HierarchyDataColumnType); ParentHierarchyDataColumnAddress == nullptr)
808       Вызывает AddHierarchyDataColumn(CoreProvider, Parent, InvalidRowHandle)
809       Записывает в ParentHierarchyDataColumnAddress значение CoreProvider->GetColumnData(Parent, HierarchyDataColumnType)
810       Вызывает check(ParentHierarchyDataColumnAddress)
811       Записывает в HierarchyDataColumn_Parent значение static_cast<FEditorDataHierarchyData_Template*>(ParentHierarchyDataColumnAddress)
813     Иначе
815       Записывает в HierarchyDataColumn_Parent значение static_cast<FEditorDataHierarchyData_Template*>(ParentHierarchyDataColumnAddress)
819     Вызывает HierarchyDataColumn_Parent->Children.Add(FTedsRowHandle(Target))
820     Вызывает CoreProvider->AddColumn(Parent, ParentTag)
823 Иначе
825   Вызывает CoreProvider->RemoveColumns(Target, {ChildTag})
838 Если (ParentChangedColumn && Parent != PreviousParent)
840   Вызывает CoreProvider->AddColumn(Target, ParentChangedColumn)
```

<a id="sym-233515"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow::__anon68427f241102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 739 · function

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow::__anon68427f241102(ICoreProvider* CoreProvider, RowHandle Row, RowHandle ParentRow)
```

Лямбда AST · строки 739–758

```
738 Захват лямбды — [this]
740 Вызывает CoreProvider->AddColumnData( Row, HierarchyDataColumnType, [ParentRow](void* Dest, const UScriptStruct& ColumnType) { ColumnType.InitializeStruct(Dest); FEditorDataHierarchyData_Template* HierarchyDataColumn = static_cast<FEditorDataHierarchyData_Template*>(Dest); check(HierarchyDataColumn->Parent == InvalidRowHandle); HierarchyDataColumn->Parent = ParentRow; }, [](const UScriptStruct& ColumnType, void* Destination, void* Source) { // We could get away with defining this as the move operator of the base class as // it should be the same as whatever is in HierarchyDataColumnType // However, it is technically slicing. new (Destination) FEditorDataHierarchyData_Template(MoveTemp(*static_cast<FEditorDataHierarchyData_Template*>(Source))); } )
```

<a id="sym-233516"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow::__anon68427f241102::__anon68427f241202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 744 · function

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow::__anon68427f241102::__anon68427f241202(void* Dest, const UScriptStruct& ColumnType)
```

Лямбда AST · строки 744–749

```
743 Захват лямбды — [ParentRow]
745 Вызывает ColumnType.InitializeStruct(Dest)
746 Объявляет — FEditorDataHierarchyData_Template* HierarchyDataColumn = static_cast<FEditorDataHierarchyData_Template*>(Dest);
747 Вызывает check(HierarchyDataColumn->Parent == InvalidRowHandle)
748 Записывает в HierarchyDataColumn->Parent значение ParentRow
```

<a id="sym-233517"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow::__anon68427f241102::__anon68427f241302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 751 · function

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetParentRow::__anon68427f241102::__anon68427f241302(const UScriptStruct& ColumnType, void* Destination, void* Source)
```

Лямбда AST · строки 751–756

```
750 Захват лямбды — []
755 Операция — new (Destination) FEditorDataHierarchyData_Template(MoveTemp(*static_cast<FEditorDataHierarchyData_Template*>(Source)))
```

<a id="sym-233518"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 844 · function

```
void UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent(ICoreProvider * CoreProvider,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 844–863

```
846 Объявляет — const UScriptStruct* UnresolvedParentColumn = GetUnresolvedParentColumnType();
848 Вызывает CoreProvider->AddColumnData( Target, UnresolvedParentColumn, [ParentId, MappingDomain](void* Dest, const UScriptStruct& ColumnType) { ColumnType.InitializeStruct(Dest); FEditorDataHierarchyUnresolvedParent_Template* UnresolvedParentColumn = static_cast<FEditorDataHierarchyUnresolvedParent_Template*>(Dest); UnresolvedParentColumn->ParentId = ParentId; UnresolvedParentColumn->MappingDomain = MappingDomain; }, [](const UScriptStruct& ColumnType, void* Destination, void* Source) { ColumnType.CopyScriptStruct(Destination, Source); } )
```

<a id="sym-233519"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent::__anon68427f241402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 852 · function

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent::__anon68427f241402(void* Dest, const UScriptStruct& ColumnType)
```

Лямбда AST · строки 852–857

```
851 Захват лямбды — [ParentId, MappingDomain]
853 Вызывает ColumnType.InitializeStruct(Dest)
854 Объявляет — FEditorDataHierarchyUnresolvedParent_Template* UnresolvedParentColumn = static_cast<FEditorDataHierarchyUnresolvedParent_Template*>(Dest);
855 Записывает в UnresolvedParentColumn->ParentId значение ParentId
856 Записывает в UnresolvedParentColumn->MappingDomain значение MappingDomain
```

<a id="sym-233520"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent::__anon68427f241502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 859 · function

```
UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::SetUnresolvedParent::__anon68427f241502(const UScriptStruct& ColumnType, void* Destination, void* Source)
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — []
860 Вызывает ColumnType.CopyScriptStruct(Destination, Source)
```

<a id="sym-233521"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 865 · function

```
RowHandle UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParentRow(const ICoreProvider * CoreProvider,RowHandle Target) const
```

AST · строки 865–875

```
867 Объявляет — const UScriptStruct* HierarchyDataColumn = GetHierarchyDataColumnType();
868 Объявляет — const void* ColumnData = CoreProvider->GetColumnData(Target, HierarchyDataColumn);
869 Если (ColumnData != nullptr)
871   Объявляет — const FEditorDataHierarchyData_Template* Column = static_cast<const FEditorDataHierarchyData_Template*>(ColumnData);
872   Возвращает Column->Parent.RowHandle
874 Возвращает InvalidRowHandle
```

<a id="sym-233522"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 877 · function

```
TFunction<RowHandle (const void *,const UScriptStruct *)> UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::CreateParentExtractionFunction() const
```

AST · строки 877–885

```
879 Возвращает [this](const void* ColumnData, const UScriptStruct* ColumnType)->RowHandle { check(ColumnType == GetHierarchyDataColumnType()); const FEditorDataHierarchyData_Template* HierarchyDataColumn = static_cast<const FEditorDataHierarchyData_Template*>(ColumnData); return HierarchyDataColumn->Parent.RowHandle; }
```

<a id="sym-233523"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::CreateParentExtractionFunction::__anon68427f241602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 880 · function

```
RowHandle UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::CreateParentExtractionFunction::__anon68427f241602(const void* ColumnData, const UScriptStruct* ColumnType)
```

Лямбда AST · строки 880–884

```
879 Захват лямбды — [this]
881 Вызывает check(ColumnType == GetHierarchyDataColumnType())
882 Объявляет — const FEditorDataHierarchyData_Template* HierarchyDataColumn = static_cast<const FEditorDataHierarchyData_Template*>(ColumnData);
883 Возвращает HierarchyDataColumn->Parent.RowHandle
```

<a id="sym-233524"></a>

## UE::Editor::DataStorage::FSetParentCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 897 · function

```
void UE::Editor::DataStorage::FSetParentCommand::operator ()()
```

AST · строки 897–903

```
899 Если ((Parent == InvalidRowHandle || CoreProvider->IsRowAssigned(Parent)) && CoreProvider->IsRowAssigned(Target))
901   Вызывает HierarchyAccessInterface->SetParentRow(CoreProvider, Target, Parent)
```

<a id="sym-233525"></a>

## UE::Editor::DataStorage::FSetUnresolvedParentCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 915 · function

```
void UE::Editor::DataStorage::FSetUnresolvedParentCommand::operator ()() const
```

Передаёт управление HierarchyAccessInterface->SetUnresolvedParent с аргументами CoreProvider, Target, ParentId, MappingDomain. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает HierarchyAccessInterface->SetUnresolvedParent(CoreProvider, Target, ParentId, MappingDomain)
```

<a id="sym-233526"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 922 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParent(ICommonQueryContext & Context,RowHandle Target,RowHandle Parent) const
```

AST · строки 922–930

```
924 Объявляет — FSetParentCommand Command;
925 Записывает в Command.Parent значение Parent
926 Записывает в Command.Target значение Target
927 Записывает в Command.HierarchyAccessInterface значение this
928 Записывает в Command.CoreProvider значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
929 Вызывает Context.PushCommand(MoveTemp(Command))
```

<a id="sym-233527"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 933 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(ICommonQueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 933–942

```
935 Объявляет — FSetUnresolvedParentCommand Command;
936 Записывает в Command.ParentId значение ParentId
937 Записывает в Command.Target значение Target
938 Записывает в Command.MappingDomain значение MappingDomain
939 Записывает в Command.HierarchyAccessInterface значение this
940 Записывает в Command.CoreProvider значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
941 Вызывает Context.PushCommand(MoveTemp(Command))
```

<a id="sym-233528"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 944 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParent(const ICommonQueryContext &,RowHandle) const
```

AST · строки 944–947

```
946 Возвращает InvalidRowHandle
```

<a id="sym-233529"></a>

## UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 949 · function

```
RowHandle UE::Editor::DataStorage::FAdjacencyListBackedHierarchyAccess::GetParent(const ICommonQueryContext & Context,RowHandle Target) const
```

AST · строки 949–972

```
955 Объявляет — const FEditorDataHierarchyData_Template* ParentHierarchyDataComponent;
957 Объявляет — const int RowIndexInChunk = Hack_FindRowIndexInChunk(Context, Target);
958 Если (RowIndexInChunk == INDEX_NONE)
960   Возвращает InvalidRowHandle
962 Объявляет — const void* HierarchyDataComponentArrayStart = Context.GetColumn(HierarchyDataColumnType);
963 Если (HierarchyDataComponentArrayStart == nullptr)
965   Возвращает InvalidRowHandle
967 Объявляет — const uint8* HierarchyDataComponentObjectAddress = static_cast<const uint8*>(HierarchyDataComponentArrayStart) + (RowIndexInChunk * HierarchyDataColumnType->GetStructureSize());
968 Записывает в ParentHierarchyDataComponent значение reinterpret_cast<const FEditorDataHierarchyData_Template*>(HierarchyDataComponentObjectAddress)
971 Возвращает ParentHierarchyDataComponent->Parent
```

<a id="sym-233530"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 974 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(IQueryContext & Context,RowHandle Target,RowHandle Parent) const
```

AST · строки 974–977

```
976 Вызывает SetParent(static_cast<ICommonQueryContext&>(Context), Target, Parent)
```

<a id="sym-233531"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 979 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(IQueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 979–982

```
981 Вызывает SetUnresolvedParent(static_cast<ICommonQueryContext&>(Context), Target, ParentId, MappingDomain)
```

<a id="sym-233532"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 984 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const IQueryContext & Context,RowHandle Target) const
```

AST · строки 984–987

```
986 Возвращает GetParent(static_cast<const ICommonQueryContext&>(Context), Target)
```

<a id="sym-233533"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 989 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(ISubqueryContext & Context,RowHandle Target,RowHandle Parent) const
```

AST · строки 989–992

```
991 Вызывает SetParent(static_cast<ICommonQueryContext&>(Context), Target, Parent)
```

<a id="sym-233534"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 994 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(ISubqueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 994–997

```
996 Вызывает SetUnresolvedParent(static_cast<ICommonQueryContext&>(Context), Target, ParentId, MappingDomain)
```

<a id="sym-233535"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 999 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const ISubqueryContext & Context,RowHandle Target) const
```

AST · строки 999–1002

```
1001 Возвращает GetParent(static_cast<const ICommonQueryContext&>(Context), Target)
```

<a id="sym-233536"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1004 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(IDirectQueryContext & Context,RowHandle Target,RowHandle Parent) const
```

AST · строки 1004–1007

```
1006 Вызывает SetParent(static_cast<ICommonQueryContext&>(Context), Target, Parent)
```

<a id="sym-233537"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1009 · function

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(IDirectQueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 1009–1012

```
1011 Вызывает SetUnresolvedParent(static_cast<ICommonQueryContext&>(Context), Target, ParentId, MappingDomain)
```

<a id="sym-233538"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1014 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const IDirectQueryContext & Context,RowHandle Target) const
```

AST · строки 1014–1017

```
1016 Возвращает GetParent(static_cast<const ICommonQueryContext&>(Context), Target)
```

<a id="sym-233539"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::FTedsRelationBackedHierarchyAccess

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1023 · function

```
UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::FTedsRelationBackedHierarchyAccess(RelationTypeHandle InRelationType,const UScriptStruct * InUnresolvedParentColumnType,const UScriptStruct * InParentChangedColumn)
```

AST · строки 1023–1031

```
1027 Инициализирует — : HierarchyRelationType(InRelationType) , UnresolvedParentColumnType(InUnresolvedParentColumnType) , ParentChangedColumnType(InParentChangedColumn)
1030 Пустое тело функции.
```

<a id="sym-233540"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1033 · function

```
void UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetParentRow(ICoreProvider * CoreProvider,RowHandle Target,RowHandle Parent) const
```

AST · строки 1033–1049

```
1035 Вызывает check(CoreProvider != nullptr)
1038 Объявляет — RowHandle CurrentParent = CoreProvider->GetRelationObject(HierarchyRelationType, Target);
1039 Если (CurrentParent != InvalidRowHandle)
1041   Вызывает CoreProvider->DestroyRelation(HierarchyRelationType, Target, CurrentParent)
1045 Если (Parent != InvalidRowHandle)
1047   Вызывает CoreProvider->CreateRelation(HierarchyRelationType, Target, Parent)
```

<a id="sym-233541"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1051 · function

```
void UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::SetUnresolvedParent(ICoreProvider * CoreProvider,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 1051–1079

```
1054 Вызывает check(CoreProvider != nullptr)
1057 Объявляет — RowHandle ParentRow = CoreProvider->LookupMappedRow(MappingDomain, ParentId);
1058 Если (CoreProvider->IsRowAvailable(ParentRow))
1060   Вызывает SetParentRow(CoreProvider, Target, ParentRow)
1061   Завершает вызов без значения
1067 Объявляет — const UScriptStruct* UnresolvedColumn = GetUnresolvedParentColumnType();
1068 Если (UnresolvedColumn)
1070   Вызывает CoreProvider->AddColumn(Target, UnresolvedColumn)
1071   Если (void* ColumnData = CoreProvider->GetColumnData(Target, UnresolvedColumn))
1073     Объявляет — FEditorDataHierarchyUnresolvedParent_Template* Unresolved = static_cast<FEditorDataHierarchyUnresolvedParent_Template*>(ColumnData);
1075     Записывает в Unresolved->ParentId значение ParentId
1076     Записывает в Unresolved->MappingDomain значение MappingDomain
```

<a id="sym-233542"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1081 · function

```
RowHandle UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::GetParentRow(const ICoreProvider * CoreProvider,RowHandle Target) const
```

AST · строки 1081–1085

```
1083 Вызывает check(CoreProvider != nullptr)
1084 Возвращает CoreProvider->GetRelationObject(HierarchyRelationType, Target)
```

<a id="sym-233543"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1087 · function

```
bool UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::HasChildren(const ICoreProvider & Context,RowHandle Row) const
```

Возвращает результат Context.HasRelationSubject с аргументами HierarchyRelationType, Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1090

```
1089 Возвращает Context.HasRelationSubject(HierarchyRelationType, Row)
```

<a id="sym-233544"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1092 · function

```
void UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::WalkDepthFirst(const ICoreProvider & Context,RowHandle Row,TFunction<void (const ICoreProvider & Context,RowHandle Owner,RowHandle Target)> OnVisitedFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

AST · строки 1092–1121

```
1098 Если (Row == InvalidRowHandle || !OnVisitedFn)
1100   Завершает вызов без значения
1105 Если (TraversalOrder == ICoreProvider::ETraversalOrder::PreOrder)
1107   Вызывает OnVisitedFn(Context, InvalidRowHandle /*no parent*/, Row)
1110 Вызывает Context.TraverseDescendants(HierarchyRelationType, Row, [&Context, &OnVisitedFn](RowHandle Current, RowHandle Parent, int32 /*Depth*/) { OnVisitedFn(Context, Parent, Current); }, TraversalOrder)
1117 Если (TraversalOrder == ICoreProvider::ETraversalOrder::PostOrder)
1119   Вызывает OnVisitedFn(Context, InvalidRowHandle /*no parent*/, Row)
```

<a id="sym-233545"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::WalkDepthFirst::__anon68427f241702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1112 · function

```
UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::WalkDepthFirst::__anon68427f241702(RowHandle Current, RowHandle Parent, int32 )
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — [&Context, &OnVisitedFn]
1113 Вызывает OnVisitedFn(Context, Parent, Current)
```

<a id="sym-233546"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1123 · function

```
bool UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::IterateChildren(const ICoreProvider & Context,RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,RowHandle Child)> OnVisitedFn) const
```

AST · строки 1123–1143

```
1128 Если (!Context.IsRowAvailable(Row))
1130   Возвращает false
1133 Объявляет — TArray<RowHandle> Children;
1134 Вызывает Context.GetRelationSubjects(HierarchyRelationType, Row, Children)
1135 Перебор — for (RowHandle Child : Children)
1137   Если (!OnVisitedFn(Context, Child))
1139     Возвращает false
1142 Возвращает true
```

<a id="sym-233547"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1145 · function

```
TFunction<RowHandle (const void *,const UScriptStruct *)> UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::CreateParentExtractionFunction() const
```

AST · строки 1145–1153

```
1149 Возвращает [](const void*, const UScriptStruct*) -> RowHandle { return InvalidRowHandle; }
```

<a id="sym-233548"></a>

## UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::CreateParentExtractionFunction::__anon68427f241802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.cpp, строка 1150 · function

```
RowHandle UE::Editor::DataStorage::FTedsRelationBackedHierarchyAccess::CreateParentExtractionFunction::__anon68427f241802(const void*, const UScriptStruct*)
```

Лямбда AST · строки 1150–1152

```
1149 Захват лямбды — []
1151 Возвращает InvalidRowHandle
```

<a id="sym-233549"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::~FTedsHierarchyRegistrar

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 22 · prototype

```
UE::Editor::DataStorage::FTedsHierarchyRegistrar::~FTedsHierarchyRegistrar()
```

[Разбор связанной реализации](symbols-0234.md#sym-233481)

<a id="sym-233550"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 27 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchy(ICoreProvider * InProvider,const FHierarchyRegistrationParams & Params)
```

[Разбор связанной реализации](symbols-0234.md#sym-233482)

Комментарий исходника

```
Registers a hierarchy type with TEDS
This sets up the internal columns and processors to kee the bidirectional relationship in sync
```

<a id="sym-233551"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindHierarchyByName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 31 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindHierarchyByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233492)

Комментарий исходника

```
Finds a registered hierarchy by name
```

<a id="sym-233552"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::GetAccessInterface

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 35 · prototype

```
const FTedsHierarchyAccessInterface * UE::Editor::DataStorage::FTedsHierarchyRegistrar::GetAccessInterface(FHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233477)

Комментарий исходника

```
Gets an interface to add and remove rows from a hierarchy and walk the hierarchy
```

<a id="sym-233553"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::ListHierarchyNames

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 40 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::ListHierarchyNames(TFunctionRef<void (const FName & HierarchyName)> Callback) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233478)

Комментарий исходника

```
Iterate over all registered hierarchyes
```

<a id="sym-233554"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::ResolveHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 45 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::ResolveHierarchy(ICoreProvider & CoreProvider,FHierarchyHandle HierarchyHandle)
```

[Разбор связанной реализации](symbols-0234.md#sym-233479)

Комментарий исходника

```
Try to resolve all child rows with unresolved parent columns
```

<a id="sym-233555"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 48 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyLegacy(ICoreProvider * InProvider,const FHierarchyRegistrationParams & Params)
```

[Разбор связанной реализации](symbols-0234.md#sym-233483)

<a id="sym-233556"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyRelations

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 49 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterHierarchyRelations(ICoreProvider * InProvider,const FHierarchyRegistrationParams & Params)
```

[Разбор связанной реализации](symbols-0234.md#sym-233490)

<a id="sym-233557"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 50 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterObservers(ICoreProvider & CoreProvider,const FHierarchyHandle & Handle)
```

[Разбор связанной реализации](symbols-0234.md#sym-233495)

<a id="sym-233558"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterProcessors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 51 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyRegistrar::RegisterProcessors(ICoreProvider & CoreProvider,const FHierarchyHandle & Handle)
```

[Разбор связанной реализации](symbols-0234.md#sym-233501)

<a id="sym-233559"></a>

## UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindRegisteredHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 67 · prototype

```
const FRegisteredHierarchy * UE::Editor::DataStorage::FTedsHierarchyRegistrar::FindRegisteredHierarchy(const FHierarchyHandle & Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-233560"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::~FTedsHierarchyAccessInterface

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 83 · prototype

```
UE::Editor::DataStorage::FTedsHierarchyAccessInterface::~FTedsHierarchyAccessInterface()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233561"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetChildTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 85 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetChildTagType() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233562"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 86 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentTagType() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233563"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetHierarchyDataColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 87 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetHierarchyDataColumnType() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233564"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetUnresolvedParentColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 88 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetUnresolvedParentColumnType() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233565"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentChangedColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 89 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentChangedColumnType() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233566"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 91 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(ICoreProvider * CoreProvider,RowHandle Target,RowHandle Parent) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233567"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 92 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(ICoreProvider * CoreProvider,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233568"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 93 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const ICoreProvider * CoreProvider,RowHandle Target) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233569"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 95 · prototype

```
bool UE::Editor::DataStorage::FTedsHierarchyAccessInterface::HasChildren(const ICoreProvider & Context,RowHandle Row) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233570"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 96 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::WalkDepthFirst(const ICoreProvider & Context,RowHandle Row,TFunction<void (const ICoreProvider & Context,RowHandle Owner,RowHandle Target)> OnVisitedFn,ICoreProvider::ETraversalOrder TraversalOrder=ICoreProvider::ETraversalOrder::PreOrder) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233571"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 102 · function

```
bool UE::Editor::DataStorage::FTedsHierarchyAccessInterface::IterateChildren(const ICoreProvider & Context,RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,RowHandle Child)> OnVisitedFn) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–108

```
107 Возвращает false
```

<a id="sym-233572"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 110 · prototype

```
TFunction<RowHandle (const void *,const UScriptStruct *)> UE::Editor::DataStorage::FTedsHierarchyAccessInterface::CreateParentExtractionFunction() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233573"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 113 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(IQueryContext & Context,RowHandle Target,RowHandle Parent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233530)

Комментарий исходника

```
Non-virtual context-dispatch overloads — generic for all backends.
```

<a id="sym-233574"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 114 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(IQueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233531)

<a id="sym-233575"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 115 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const IQueryContext & Context,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233532)

<a id="sym-233576"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 116 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(ISubqueryContext & Context,RowHandle Target,RowHandle Parent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233533)

<a id="sym-233577"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 117 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(ISubqueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233534)

<a id="sym-233578"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 118 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const ISubqueryContext & Context,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233535)

<a id="sym-233579"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 119 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParentRow(IDirectQueryContext & Context,RowHandle Target,RowHandle Parent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233536)

<a id="sym-233580"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 120 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(IDirectQueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233537)

<a id="sym-233581"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 121 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParentRow(const IDirectQueryContext & Context,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233538)

<a id="sym-233582"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 125 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetParent(ICommonQueryContext & Context,RowHandle Target,RowHandle Parent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233526)

Комментарий исходника

```
Generic context-dispatch helpers shared by all backends.
```

<a id="sym-233583"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 126 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchyAccessInterface::SetUnresolvedParent(ICommonQueryContext & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233527)

<a id="sym-233584"></a>

## UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Hierarchy/EditorDataStorageHierarchyImplementation.h, строка 129 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchyAccessInterface::GetParent(const ICommonQueryContext & Context,RowHandle Target) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233528)

Комментарий исходника

```
Context-aware parent lookup. Default returns InvalidRowHandle; override in column-backed backends.
```

<a id="sym-233585"></a>

## UE::Editor::DataStorage::FMementoSystem::FMementoSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 14 · function

```
UE::Editor::DataStorage::FMementoSystem::FMementoSystem(ICoreProvider & InDataStorage,FTableManager & TableManager)
```

AST · строки 14–39

```
15 Инициализирует — : DataStorage(InDataStorage)
17 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
20 Записывает в MementoRowBaseTable значение TableManager.Register({ FTypedElementMementoTag::StaticStruct() }, TEXT("MementoRowBaseTable"))
24 Объявляет — constexpr bool bIncludeDerived = true;
25 Объявляет — constexpr EObjectFlags ExcludeFlags = EObjectFlags::RF_NoFlags;
26 Вызывает ForEachObjectOfClass(UTedsMementoTranslatorBase::StaticClass(), [this](UObject* Object) { const UTedsMementoTranslatorBase* TranslatorCandidate = Cast<UTedsMementoTranslatorBase>(Object); // Exclude abstract classes if (TranslatorCandidate->GetClass()->GetClassFlags() & EClassFlags::CLASS_Abstract) { return; } MementoTranslators.Add(TranslatorCandidate); }, bIncludeDerived, ExcludeFlags)
```

<a id="sym-233586"></a>

## UE::Editor::DataStorage::FMementoSystem::FMementoSystem::__anon69494a890102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 28 · function

```
UE::Editor::DataStorage::FMementoSystem::FMementoSystem::__anon69494a890102(UObject* Object)
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — [this]
29 Объявляет — const UTedsMementoTranslatorBase* TranslatorCandidate = Cast<UTedsMementoTranslatorBase>(Object);
31 Если (TranslatorCandidate->GetClass()->GetClassFlags() & EClassFlags::CLASS_Abstract)
33   Завершает вызов без значения
35 Вызывает MementoTranslators.Add(TranslatorCandidate)
```

<a id="sym-233587"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 41 · function

```
RowHandle UE::Editor::DataStorage::FMementoSystem::CreateMemento(RowHandle SourceRow)
```

AST · строки 41–48

```
43 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
45 Объявляет — RowHandle MementoRow = DataStorage.AddRow(MementoRowBaseTable);
46 Вызывает CreateMementoInternal(MementoRow, SourceRow)
47 Возвращает MementoRow
```

<a id="sym-233588"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 50 · function

```
void UE::Editor::DataStorage::FMementoSystem::CreateMemento(RowHandle ReservedMementoRow,RowHandle SourceRow)
```

AST · строки 50–56

```
52 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
54 Вызывает DataStorage.AddRow(ReservedMementoRow, MementoRowBaseTable)
55 Вызывает CreateMementoInternal(ReservedMementoRow, SourceRow)
```

<a id="sym-233589"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 58 · function

```
void UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal(RowHandle MementoRow,RowHandle SourceRow)
```

AST · строки 58–81

```
60 Перебор — for (const UTedsMementoTranslatorBase* Translator : MementoTranslators)
62   Если (void* SourceColumn = DataStorage.GetColumnData(SourceRow, Translator->GetColumnType()))
64     Объявляет — const UScriptStruct* MementoType = Translator->GetMementoType();
65     Вызывает DataStorage.AddColumnData(MementoRow, MementoType, [Translator, SourceColumn](void* MementoColumn, const UScriptStruct& ColumnType) { ColumnType.InitializeStruct(MementoColumn); FScopedSharedLock Lock(EGlobalLockScope::Public); Translator->TranslateColumnToMemento(SourceColumn, MementoColumn); }, [](const UScriptStruct& ColumnType, void* Destination, void* Source) { ColumnType.CopyScriptStruct(Destination, Source); })
77     Вызывает UE_LOGF(LogEditorDataStorage, VeryVerbose, "Column->Memento: %llu -> %llu", SourceRow, MementoRow)
```

<a id="sym-233590"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal::__anon69494a890202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 67 · function

```
UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal::__anon69494a890202(void* MementoColumn, const UScriptStruct& ColumnType)
```

Лямбда AST · строки 67–71

```
66 Захват лямбды — [Translator, SourceColumn]
68 Вызывает ColumnType.InitializeStruct(MementoColumn)
69 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
70 Вызывает Translator->TranslateColumnToMemento(SourceColumn, MementoColumn)
```

<a id="sym-233591"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal::__anon69494a890302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 73 · function

```
UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal::__anon69494a890302(const UScriptStruct& ColumnType, void* Destination, void* Source)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Вызывает ColumnType.CopyScriptStruct(Destination, Source)
```

<a id="sym-233592"></a>

## UE::Editor::DataStorage::FMementoSystem::RestoreMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 83 · function

```
void UE::Editor::DataStorage::FMementoSystem::RestoreMemento(RowHandle MementoRow,RowHandle TargetRow)
```

AST · строки 83–113

```
85 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
87 Перебор — for (const UTedsMementoTranslatorBase* Translator : MementoTranslators)
89   Если (void* MementoColumn = DataStorage.GetColumnData(MementoRow, Translator->GetMementoType()))
91     Объявляет — const UScriptStruct* TargetType = Translator->GetColumnType();
92     Вызывает DataStorage.AddColumnData(TargetRow, TargetType, [Translator, MementoColumn](void* TargetColumn, const UScriptStruct& ColumnType) { ColumnType.InitializeStruct(TargetColumn); FScopedSharedLock Lock(EGlobalLockScope::Public); Translator->TranslateMementoToColumn(MementoColumn, TargetColumn); }, [](const UScriptStruct& ColumnType, void* Destination, void* Source) { ColumnType.CopyScriptStruct(Destination, Source); })
104     Если (const UScriptStruct* Tag = Translator->GetColumnToAddOnRestore())
106       Вызывает DataStorage.AddColumn(TargetRow, Tag)
109     Вызывает UE_LOGF(LogEditorDataStorage, VeryVerbose, "Memento->Column: %llu -> %llu", MementoRow, TargetRow)
```

<a id="sym-233593"></a>

## UE::Editor::DataStorage::FMementoSystem::RestoreMemento::__anon69494a890402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 94 · function

```
UE::Editor::DataStorage::FMementoSystem::RestoreMemento::__anon69494a890402(void* TargetColumn, const UScriptStruct& ColumnType)
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [Translator, MementoColumn]
95 Вызывает ColumnType.InitializeStruct(TargetColumn)
96 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
97 Вызывает Translator->TranslateMementoToColumn(MementoColumn, TargetColumn)
```

<a id="sym-233594"></a>

## UE::Editor::DataStorage::FMementoSystem::RestoreMemento::__anon69494a890502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 100 · function

```
UE::Editor::DataStorage::FMementoSystem::RestoreMemento::__anon69494a890502(const UScriptStruct& ColumnType, void* Destination, void* Source)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Вызывает ColumnType.CopyScriptStruct(Destination, Source)
```

<a id="sym-233595"></a>

## UE::Editor::DataStorage::FMementoSystem::DestroyMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.cpp, строка 115 · function

```
void UE::Editor::DataStorage::FMementoSystem::DestroyMemento(RowHandle MementoRow)
```

AST · строки 115–122

```
119 Вызывает checkf(DataStorage.IsRowAvailable(MementoRow) && DataStorage.HasColumns<FTypedElementMementoTag>(MementoRow), TEXT("Deleting memento row that's not marked as such."))
121 Вызывает DataStorage.RemoveRow(MementoRow)
```

<a id="sym-233596"></a>

## UE::Editor::DataStorage::FMementoSystem::FMementoSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.h, строка 18 · prototype

```
UE::Editor::DataStorage::FMementoSystem::FMementoSystem(ICoreProvider & InDataStorage,FTableManager & TableManager)
```

[Разбор связанной реализации](symbols-0234.md#sym-233585)

<a id="sym-233597"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.h, строка 20 · prototype

```
RowHandle UE::Editor::DataStorage::FMementoSystem::CreateMemento(RowHandle SourceRow)
```

[Разбор связанной реализации](symbols-0234.md#sym-233587)

<a id="sym-233598"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.h, строка 21 · prototype

```
void UE::Editor::DataStorage::FMementoSystem::CreateMemento(RowHandle ReservedMementoRow,RowHandle SourceRow)
```

[Разбор связанной реализации](symbols-0234.md#sym-233588)

<a id="sym-233599"></a>

## UE::Editor::DataStorage::FMementoSystem::RestoreMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.h, строка 22 · prototype

```
void UE::Editor::DataStorage::FMementoSystem::RestoreMemento(RowHandle MementoRow,RowHandle TargetRow)
```

[Разбор связанной реализации](symbols-0234.md#sym-233592)

<a id="sym-233600"></a>

## UE::Editor::DataStorage::FMementoSystem::DestroyMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.h, строка 23 · prototype

```
void UE::Editor::DataStorage::FMementoSystem::DestroyMemento(RowHandle MementoRow)
```

[Разбор связанной реализации](symbols-0234.md#sym-233595)

<a id="sym-233601"></a>

## UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoSystem.h, строка 26 · prototype

```
void UE::Editor::DataStorage::FMementoSystem::CreateMementoInternal(RowHandle MementoRow,RowHandle SourceRow)
```

[Разбор связанной реализации](symbols-0234.md#sym-233589)

<a id="sym-233602"></a>

## UTedsMementoTranslatorBase::GetColumnToAddOnRestore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoTranslators.cpp, строка 10 · function

```
const UScriptStruct * UTedsMementoTranslatorBase::GetColumnToAddOnRestore() const
```

AST · строки 10–13

```
12 Возвращает ColumnToAddOnRestore
```

<a id="sym-233603"></a>

## UTedsDefaultMementoTranslator::GetMementoType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoTranslators.cpp, строка 15 · function

```
const UScriptStruct * UTedsDefaultMementoTranslator::GetMementoType() const
```

AST · строки 15–18

```
17 Возвращает MementoType
```

<a id="sym-233604"></a>

## UTedsDefaultMementoTranslator::PostInitProperties

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoTranslators.cpp, строка 20 · function

```
void UTedsDefaultMementoTranslator::PostInitProperties()
```

AST · строки 20–57

```
22 Вызывает Super::PostInitProperties()
24 Объявляет — const UScriptStruct* SourceColumnType = GetColumnType();
25 Если (SourceColumnType == nullptr)
27   Завершает вызов без значения
34 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs;
35 Цикл — for (FProperty* Property = SourceColumnType->PropertyLink; Property; Property = Property->PropertyLinkNext)
37   Вызывает PropertyDescs.Add(FPropertyBagPropertyDesc(Property->GetFName(), Property))
40 Объявляет — const FString GeneratedMementoStructName = FString::Printf(TEXT("%s_Memento"), *SourceColumnType->GetName());
41 Объявляет — const UPropertyBag* PropertyBag = UPropertyBag::GetOrCreateFromDescs(PropertyDescs, *GeneratedMementoStructName);
42 Записывает в MementoType значение PropertyBag
45 Вызывает const_cast<UPropertyBag*>(PropertyBag)->SetSuperStruct(UE::Editor::DataStorage::FColumn::StaticStruct())
48 Цикл — for (FProperty* SourceProperty = SourceColumnType->PropertyLink; SourceProperty; SourceProperty = SourceProperty->PropertyLinkNext)
50   Объявляет — const FProperty* DestinationProperty = PropertyBag->FindPropertyByName(SourceProperty->GetFName());
51   Если (DestinationProperty && DestinationProperty->SameType(SourceProperty))
53     Вызывает MementoizedColumnProperties.Add(SourceProperty)
54     Вызывает MementoProperties.Add(DestinationProperty)
```

<a id="sym-233605"></a>

## UTedsDefaultMementoTranslator::TranslateColumnToMemento

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoTranslators.cpp, строка 59 · function

```
void UTedsDefaultMementoTranslator::TranslateColumnToMemento(const void * TypeErasedColumn,void * TypeErasedMemento) const
```

AST · строки 59–76

```
61 Объявляет — const std::byte* BaseAddressColumn = static_cast<const std::byte*>(TypeErasedColumn);
62 Объявляет — std::byte* BaseAddressMemento = static_cast<std::byte*>(TypeErasedMemento);
64 Вызывает check(MementoizedColumnProperties.Num() == MementoProperties.Num())
66 Цикл — for (int32 PropertyIndex = 0, PropertyIndexEnd = MementoizedColumnProperties.Num(); PropertyIndex < PropertyIndexEnd; ++PropertyIndex)
68   Объявляет — const FProperty* SourceProperty = MementoizedColumnProperties[PropertyIndex];
69   Объявляет — const FProperty* DestinationProperty = MementoProperties[PropertyIndex];
70   Объявляет — void* DestinationValueAddress = BaseAddressMemento + DestinationProperty->GetOffset_ForInternal();
71   Объявляет — const void* SourceValueAddress = BaseAddressColumn + SourceProperty->GetOffset_ForInternal();
72   Вызывает SourceProperty->CopyCompleteValue( DestinationValueAddress, SourceValueAddress)
```

<a id="sym-233606"></a>

## UTedsDefaultMementoTranslator::TranslateMementoToColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoTranslators.cpp, строка 78 · function

```
void UTedsDefaultMementoTranslator::TranslateMementoToColumn(const void * TypeErasedMemento,void * TypeErasedColumn) const
```

AST · строки 78–96

```
81 Объявляет — const std::byte* BaseAddressMemento = static_cast<const std::byte*>(TypeErasedMemento);
82 Объявляет — std::byte* BaseAddressColumn = static_cast<std::byte*>(TypeErasedColumn);
84 Вызывает check(MementoizedColumnProperties.Num() == MementoProperties.Num())
86 Цикл — for (int32 PropertyIndex = 0, PropertyIndexEnd = MementoizedColumnProperties.Num(); PropertyIndex < PropertyIndexEnd; ++PropertyIndex)
88   Объявляет — const FProperty* SourceProperty = MementoProperties[PropertyIndex];
89   Объявляет — const FProperty* DestinationProperty = MementoizedColumnProperties[PropertyIndex];
90   Объявляет — void* DestinationValueAddress = BaseAddressColumn + DestinationProperty->GetOffset_ForInternal();
91   Объявляет — const void* SourceValueAddress = BaseAddressMemento + SourceProperty->GetOffset_ForInternal();
92   Вызывает SourceProperty->CopyCompleteValue( DestinationValueAddress, SourceValueAddress)
```

<a id="sym-233607"></a>

## UTedsVisibilityColumnMementoTranslator::UTedsVisibilityColumnMementoTranslator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoizedColumns .cpp, строка 8 · function

```
UTedsVisibilityColumnMementoTranslator::UTedsVisibilityColumnMementoTranslator()
```

AST · строки 8–12

```
11 Записывает в ColumnToAddOnRestore значение FVisibilityChangedTag::StaticStruct()
```

<a id="sym-233608"></a>

## UTedsVisibilityColumnMementoTranslator::GetColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoizedColumns .cpp, строка 14 · function

```
const UScriptStruct * UTedsVisibilityColumnMementoTranslator::GetColumnType() const
```

Возвращает результат FVisibleInEditorColumn::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FVisibleInEditorColumn::StaticStruct()
```

<a id="sym-233609"></a>

## UTedsSelectionColumnMementoTranslator::GetColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoizedColumns.h, строка 18 · function

```
const UScriptStruct * UTedsSelectionColumnMementoTranslator::GetColumnType() const
```

Возвращает результат FTypedElementSelectionColumn::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает FTypedElementSelectionColumn::StaticStruct()
```

<a id="sym-233610"></a>

## UTedsVisibilityColumnMementoTranslator::UTedsVisibilityColumnMementoTranslator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoizedColumns.h, строка 30 · prototype

```
UTedsVisibilityColumnMementoTranslator::UTedsVisibilityColumnMementoTranslator()
```

[Разбор связанной реализации](symbols-0234.md#sym-233607)

<a id="sym-233611"></a>

## UTedsVisibilityColumnMementoTranslator::GetColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Memento/TypedElementMementoizedColumns.h, строка 31 · prototype

```
const UScriptStruct * UTedsVisibilityColumnMementoTranslator::GetColumnType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233608)

<a id="sym-233612"></a>

## UE::Editor::DataStorage::Queries::Private::TImplementationForwarder::TImplementationForwarder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/QueryCapabilityImplementationForwarder.h, строка 27 · prototype

```
UE::Editor::DataStorage::Queries::Private::TImplementationForwarder::TImplementationForwarder()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233613"></a>

## UE::Editor::DataStorage::Queries::Private::TImplementationForwarder::TImplementationForwarder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/QueryCapabilityImplementationForwarder.h, строка 30 · function

```
UE::Editor::DataStorage::Queries::Private::TImplementationForwarder::TImplementationForwarder(TArgs &&...Args)
```

AST · строки 30–33

```
31 Инициализирует — : ContextEnvironment(Forward<TArgs>(Args)...)
32 Пустое тело функции.
```

<a id="sym-233614"></a>

## UE::Editor::DataStorage::Private::HasRelationConditions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 27 · function

```
bool UE::Editor::DataStorage::Private::HasRelationConditions(const FQueryDescription & Description)
```

AST · строки 27–32

```
29 Возвращает !Description.RelationConditions.IsEmpty() || !Description.DescendantOfConditions.IsEmpty() || !Description.AncestorOfConditions.IsEmpty()
```

<a id="sym-233615"></a>

## UE::Editor::DataStorage::Private::PassesRelationConditions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 35 · function

```
bool UE::Editor::DataStorage::Private::PassesRelationConditions(RowHandle Row,const FQueryDescription & Description,FMassEntityManager & EntityManager,const FTedsRelationAdapter & RelationAdapter,const FTedsHierarchicalRelationManager * HierarchyManager)
```

AST · строки 35–153

```
40 Перебор — for (const FQueryDescription::FRelationCondition& Condition : Description.RelationConditions)
42   Если (Condition.RelationType == InvalidRelationTypeHandle)
44     Переходит к следующей итерации — continue;
47   Если (Condition.Role == FQueryDescription::ERelationRole::Subject)
49     Если (Condition.TargetRow != InvalidRowHandle)
52       Если (!RelationAdapter.HasMassRelationData(Condition.RelationType) || !EntityManager.GetRelationManager().IsSubjectOfRelation( RelationAdapter.GetMassHandle(Condition.RelationType), FMassEntityHandle::FromNumber(Row), FMassEntityHandle::FromNumber(Condition.TargetRow)))
58         Возвращает false
61     Иначе
64       Если (!RelationAdapter.HasMassRelationData(Condition.RelationType) || !EntityManager.GetRelationManager().HasRelationObjects( RelationAdapter.GetMassHandle(Condition.RelationType), FMassEntityHandle::FromNumber(Row)))
69         Возвращает false
73   Иначе
75     Если (Condition.TargetRow != InvalidRowHandle)
78       Если (!RelationAdapter.HasMassRelationData(Condition.RelationType) || !EntityManager.GetRelationManager().IsSubjectOfRelation( RelationAdapter.GetMassHandle(Condition.RelationType), FMassEntityHandle::FromNumber(Condition.TargetRow), FMassEntityHandle::FromNumber(Row)))
84         Возвращает false
87     Иначе
90       Если (!RelationAdapter.HasMassRelationData(Condition.RelationType) || !EntityManager.GetRelationManager().HasRelationSubjects( RelationAdapter.GetMassHandle(Condition.RelationType), FMassEntityHandle::FromNumber(Row)))
95         Возвращает false
102 Если (!Description.DescendantOfConditions.IsEmpty())
104   Если (!HierarchyManager)
106     Возвращает false
108   Перебор — for (const FQueryDescription::FHierarchyCondition& Condition : Description.DescendantOfConditions)
110     Если (Condition.RelationType == InvalidRelationTypeHandle || Condition.ReferenceRow == InvalidRowHandle)
112       Переходит к следующей итерации — continue;
114     Если (Condition.bIncludeSelf && Row == Condition.ReferenceRow)
116       Переходит к следующей итерации — continue;
118     Если (!HierarchyManager->IsDescendantOf(EntityManager, RelationAdapter, Condition.RelationType, Row, Condition.ReferenceRow))
120       Возвращает false
126 Если (!Description.AncestorOfConditions.IsEmpty())
128   Если (!HierarchyManager)
130     Возвращает false
132   Перебор — for (const FQueryDescription::FHierarchyCondition& Condition : Description.AncestorOfConditions)
134     Если (Condition.RelationType == InvalidRelationTypeHandle || Condition.ReferenceRow == InvalidRowHandle)
136       Переходит к следующей итерации — continue;
138     Если (Condition.bIncludeSelf && Row == Condition.ReferenceRow)
140       Переходит к следующей итерации — continue;
143     Если (!HierarchyManager->IsDescendantOf(EntityManager, RelationAdapter, Condition.RelationType, Condition.ReferenceRow, Row))
145       Возвращает false
152 Возвращает true
```

<a id="sym-233616"></a>

## UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 160 · function

```
void UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange(FMassExecutionContext & Context,const FQueryDescription & Description,FMassEntityManager & EntityManager,const FTedsRelationAdapter & RelationAdapter,const FTedsHierarchicalRelationManager * HierarchyManager,TFunctionRef<void (int32 SubRangeStart,int32 SubRangeLength)> Callback)
```

AST · строки 160–194

```
168 Объявляет — TConstArrayView<FMassEntityHandle> Entities = Context.GetEntities();
169 Объявляет — const int32 Num = Entities.Num();
171 Объявляет — FMemMark Mark(FMemStack::Get());
172 Объявляет — TArray<bool, TMemStackAllocator<>> Passes;
173 Вызывает Passes.SetNumUninitialized(Num)
174 Цикл — for (int32 i = 0; i < Num; ++i)
176   Записывает в Passes[i] значение PassesRelationConditions( Entities[i].AsNumber(), Description, EntityManager, RelationAdapter, HierarchyManager)
180 Объявляет — int32 RangeStart = INDEX_NONE;
181 Цикл — for (int32 i = 0; i <= Num; ++i)
183   Объявляет — const bool bPasses = (i < Num) && Passes[i];
184   Если (bPasses && RangeStart == INDEX_NONE)
186     Записывает в RangeStart значение i
188   Иначе
188     Если (!bPasses && RangeStart != INDEX_NONE)
190       Вызывает Callback(RangeStart, i - RangeStart)
191       Записывает в RangeStart значение INDEX_NONE
```

<a id="sym-233617"></a>

## UE::Editor::DataStorage::Processors::Private::FSetRelationObjectCommand::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 211 · function

```
void UE::Editor::DataStorage::Processors::Private::FSetRelationObjectCommand::operator ()()
```

AST · строки 211–230

```
213 Если (!CoreProvider || !CoreProvider->IsRowAssigned(Target))
215   Завершает вызов без значения
219 Объявляет — const RowHandle OldObject = CoreProvider->GetRelationObject(Type, Target);
220 Если (OldObject != InvalidRowHandle)
222   Вызывает CoreProvider->DestroyRelation(Type, Target, OldObject)
226 Если (NewObject != InvalidRowHandle && CoreProvider->IsRowAssigned(NewObject))
228   Вызывает CoreProvider->CreateRelation(Type, Target, NewObject)
```

<a id="sym-233618"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::FMassContextCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 240 · function

```
UE::Editor::DataStorage::Processors::Private::FMassContextCommon::FMassContextCommon(FMassExecutionContext & InContext,FEnvironment & InEnvironment)
```

AST · строки 240–243

```
241 Инициализирует — : Context(InContext) , Environment(InEnvironment)
243 Пустое тело функции.
```

<a id="sym-233619"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::SetSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 245 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextCommon::SetSubRange(int32 InStart,int32 InLength)
```

AST · строки 245–249

```
247 Записывает в SubRangeStart значение InStart
248 Записывает в SubRangeLength значение InLength
```

<a id="sym-233620"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::ClearSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 251 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextCommon::ClearSubRange()
```

AST · строки 251–255

```
253 Записывает в SubRangeStart значение 0
254 Записывает в SubRangeLength значение -1
```

<a id="sym-233621"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::HasSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 257 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextCommon::HasSubRange() const
```

Результат определяет оператор >= для левого операнда SubRangeLength и правого операнда 0.

AST · строки 257–257

```
257 Возвращает SubRangeLength >= 0
```

<a id="sym-233622"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetRowCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 259 · function

```
uint32 UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetRowCount() const
```

AST · строки 259–262

```
261 Возвращает HasSubRange() ? static_cast<uint32>(SubRangeLength) : Context.GetNumEntities()
```

<a id="sym-233623"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetRowHandles

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 264 · function

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetRowHandles() const
```

AST · строки 264–268

```
266 Объявляет — TConstArrayView<RowHandle> All = MassEntitiesToRowsConversion(Context.GetEntities());
267 Возвращает HasSubRange() ? All.Mid(SubRangeStart, SubRangeLength) : All
```

<a id="sym-233624"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 270 · function

```
const void * UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetColumn(const UScriptStruct * ColumnType) const
```

AST · строки 270–274

```
272 Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(Context.GetFragmentView(ColumnType).GetData());
273 Возвращает HasSubRange() ? Base + SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-233625"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetMutableColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 276 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetMutableColumn(const UScriptStruct * ColumnType)
```

AST · строки 276–280

```
278 Объявляет — uint8* Base = reinterpret_cast<uint8*>(Context.GetMutableFragmentView(ColumnType).GetData());
279 Возвращает HasSubRange() ? Base + SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-233626"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 282 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

AST · строки 282–292

```
286 Вызывает checkf(RetrievedAddresses.Num() == ColumnTypes.Num(), TEXT("Unable to retrieve a batch of columns as the number of addresses " "doesn't match the number of requested column."))
288 Вызывает checkf(RetrievedAddresses.Num() == AccessTypes.Num(), TEXT("Unable to retrieve a batch of columns as the number of addresses " "doesn't match the number of access types."))
291 Вызывает GetColumnsUnguarded(ColumnTypes.Num(), RetrievedAddresses.GetData(), ColumnTypes.GetData(), AccessTypes.GetData())
```

<a id="sym-233627"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetColumnsUnguarded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 294 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

AST · строки 294–318

```
300 Цикл — for (int32 Index = 0; Index < TypeCount; ++Index)
302   Вызывает checkf(ColumnTypes->IsValid(), TEXT("Attempting to retrieve a column that is not available."))
303   Если (*AccessTypes == EQueryAccessType::ReadWrite)
305     Объявляет — uint8* Base = reinterpret_cast<uint8*>(Context.GetMutableFragmentView(ColumnTypes->Get()).GetData());
306     Записывает в *RetrievedAddresses значение reinterpret_cast<char*>(HasSubRange() ? Base + SubRangeStart * ColumnTypes->Get()->GetStructureSize() : Base)
308   Иначе
310     Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(Context.GetFragmentView(ColumnTypes->Get()).GetData());
311     Записывает в *RetrievedAddresses значение const_cast<char*>(reinterpret_cast<const char*>(HasSubRange() ? Base + SubRangeStart * ColumnTypes->Get()->GetStructureSize() : Base))
314   Операция — ++RetrievedAddresses
315   Операция — ++ColumnTypes
316   Операция — ++AccessTypes
```

<a id="sym-233628"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 320 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextCommon::HasColumn(const UScriptStruct * ColumnType) const
```

AST · строки 320–333

```
322 Если (UE::Mass::IsA<FMassTag>(ColumnType))
324   Возвращает Context.DoesArchetypeHaveTag(ColumnType)
326 Если (UE::Mass::IsA<FMassFragment>(ColumnType))
328   Возвращает Context.DoesArchetypeHaveFragment(ColumnType)
330 Объявляет — const bool bIsTagOrFragment = false;
331 Вызывает checkf(bIsTagOrFragment, TEXT("Attempting to check for a column type that is not a column or tag."))
332 Возвращает false
```

<a id="sym-233629"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 335 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextCommon::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

AST · строки 335–354

```
337 Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
338 Объявляет — FMassEntityManager& Manager = Context.GetEntityManagerChecked();
339 Объявляет — FMassArchetypeHandle Archetype = Manager.GetArchetypeForEntity(Entity);
341 Если (!Archetype.IsValid())
343   Возвращает false
346 Если (UE::Mass::IsA<FMassTag>(ColumnType) || UE::Mass::IsA<FMassFragment>(ColumnType))
348   Объявляет — const FMassArchetypeCompositionDescriptor& Composition = Manager.GetArchetypeComposition(Archetype);
349   Возвращает Composition.GetElementsBitSet().Contains(ColumnType)
351 Объявляет — const bool bIsTagOrFragment = false;
352 Вызывает checkf(bIsTagOrFragment, TEXT("Attempting to check for a column type that is not a column or tag."))
353 Возвращает false
```

<a id="sym-233630"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetDeltaTimeSeconds

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 356 · function

```
float UE::Editor::DataStorage::Processors::Private::FMassContextCommon::GetDeltaTimeSeconds() const
```

Возвращает результат Context.GetDeltaTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает Context.GetDeltaTimeSeconds()
```

<a id="sym-233631"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::PushCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 361 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextCommon::PushCommand(void (* CommandFunction)(void *),void * InCommandData) const
```

AST · строки 361–373

```
363 Если (!ensure(CommandFunction))
365   Завершает вызов без значения
367 Объявляет — const FEnvironment::FEnvironmentCommand Command { .CommandFunction = CommandFunction, .CommandData = InCommandData };
372 Вызывает Environment.PushCommands(MakeConstArrayView(&Command, 1))
```

<a id="sym-233632"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::EmplaceObjectInScratch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 375 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextCommon::EmplaceObjectInScratch(size_t ObjectSize,size_t Alignment,void (* Construct)(void *,void *),void (* Destroy)(void *),void * SourceCommandContext) const
```

AST · строки 375–407

```
377 Операция — struct FDestructor final { using DestroyFnType = decltype(Destroy); FDestructor(DestroyFnType InDestroyFn, void* InObjectPtr) : DestroyFn(InDestroyFn) , ObjectPtr(InObjectPtr) { } ~FDestructor() { DestroyFn(ObjectPtr); } DestroyFnType DestroyFn; void* ObjectPtr; }
393 Объявляет — FScratchBuffer& ScratchBuffer = Environment.GetScratchBuffer();
395 Объявляет — void* ObjectMemory = ScratchBuffer.AllocateUninitialized(ObjectSize, Alignment);
396 Вызывает Construct(ObjectMemory, SourceCommandContext)
402 Если (Destroy)
404   Вызывает ScratchBuffer.Emplace<FDestructor>(Destroy, ObjectMemory)
406 Возвращает ObjectMemory
```

<a id="sym-233633"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::EmplaceObjectInScratch::FDestructor::FDestructor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 380 · function

```
UE::Editor::DataStorage::Processors::Private::FMassContextCommon::EmplaceObjectInScratch::FDestructor::FDestructor(DestroyFnType InDestroyFn,void * InObjectPtr)
```

AST · строки 380–384

```
381 Инициализирует — : DestroyFn(InDestroyFn) , ObjectPtr(InObjectPtr)
383 Пустое тело функции.
```

<a id="sym-233634"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextCommon::EmplaceObjectInScratch::FDestructor::~FDestructor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 385 · function

```
UE::Editor::DataStorage::Processors::Private::FMassContextCommon::EmplaceObjectInScratch::FDestructor::~FDestructor()
```

Передаёт управление DestroyFn с аргументами ObjectPtr. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает DestroyFn(ObjectPtr)
```

<a id="sym-233635"></a>

## UE::Editor::DataStorage::Processors::Private::FRowColumnModifications::operator ==

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 418 · function

```
bool UE::Editor::DataStorage::Processors::Private::FRowColumnModifications::operator ==(const FRowColumnModifications & Other) const
```

AST · строки 418–426

```
420 Возвращает AddedTags == Other.AddedTags && AddedFragments == Other.AddedFragments && AddedDynamicColumns.Num() == Other.AddedDynamicColumns.Num() && AddedDynamicColumns.Includes(Other.AddedDynamicColumns) && RemovedTags == Other.RemovedTags && RemovedFragments == Other.RemovedFragments
```

<a id="sym-233636"></a>

## UE::Editor::DataStorage::Processors::Private::GetTypeHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 429 · function

```
uint32 UE::Editor::DataStorage::Processors::Private::GetTypeHash(const FRowColumnModifications & InModification)
```

AST · строки 429–436

```
431 Объявляет — uint32 Hash = GetTypeHash(InModification.AddedTags);
432 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InModification.AddedFragments))
433 Записывает в Hash значение HashCombine(Hash, uint32(InModification.AddedDynamicColumns.Num()))
434 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InModification.RemovedTags))
435 Возвращает HashCombine(Hash, GetTypeHash(InModification.RemovedFragments))
```

<a id="sym-233637"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::TedsColumnsToMassDescriptorIfActiveTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 442 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::TedsColumnsToMassDescriptorIfActiveTable(FMassArchetypeCompositionDescriptor & Descriptor,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 442–465

```
446 Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
448   Если (UE::Mass::IsA<FMassTag>(ColumnType))
450     Если (this->Context.DoesArchetypeHaveTag(ColumnType))
452       Вызывает Descriptor.Add(ColumnType)
455   Иначе
457     Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Given struct type is not a valid fragment or tag type."))
459     Если (this->Context.DoesArchetypeHaveFragment(ColumnType))
461       Вызывает Descriptor.Add(ColumnType)
```

<a id="sym-233638"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::TedsColumnsToMassDescriptor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 467 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::TedsColumnsToMassDescriptor(FMassArchetypeCompositionDescriptor & Descriptor,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 467–485

```
471 Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
473   Если (UE::Mass::IsA<FMassTag>(ColumnType))
475     Вызывает Descriptor.Add(ColumnType)
477   Иначе
479     Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Given struct type is not a valid fragment or tag type."))
481     Вызывает Descriptor.Add(ColumnType)
```

<a id="sym-233639"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FMassWithEnvironmentContextCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 490 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FMassWithEnvironmentContextCommon(FMassExecutionContext & InContext,FEnvironment & InEnvironment,bool bInBatchDeferredCommands)
```

AST · строки 490–493

```
491 Инициализирует — : FMassContextCommon(InContext, InEnvironment) , bBatchDeferredCommands(bInBatchDeferredCommands)
493 Пустое тело функции.
```

<a id="sym-233640"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::~FMassWithEnvironmentContextCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 495 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::~FMassWithEnvironmentContextCommon()
```

AST · строки 495–794

```
497 Операция — struct FRelocator { ObjectCopyOrMove CopyOrMove = nullptr; const UScriptStruct* FragmentType = nullptr; FName Identifier; void* Object = nullptr; }
505 Операция — struct FRowOperations { FRowColumnModifications ColumnsChange; TArray<FRelocator> Relocators; }
511 Если (bBatchDeferredCommands)
513   Объявляет — TMap<FMassEntityHandle, FRowOperations> RowOperations;
517   Объявляет — TSet<TPair<FMassTagBitSet,FMassFragmentBitSet> , DefaultKeyFuncs<TPair<FMassTagBitSet, FMassFragmentBitSet>> , TInlineSetAllocator<16>> UniqueAdd;
521   Перебор — for (const FAddedColumns* const AddColumns : AddedColumnsQueue)
523     Вызывает UniqueAdd.Add(TPair<FMassTagBitSet, FMassFragmentBitSet>(AddColumns->AddDescriptor.Get<FMassTagBitSet>(), AddColumns->AddDescriptor.Get<FMassFragmentBitSet>()))
525   Объявляет — const int32 AddedColumnsRowGuess = UniqueAdd.IsEmpty() ? 0 : AddedColumnsQueue.Num() / UniqueAdd.Num();
526   Вызывает UniqueAdd.Empty()
528   Объявляет — TSet<const UScriptStruct* , DefaultKeyFuncs<const UScriptStruct*> , TInlineSetAllocator<16>> UniqueColumns;
532   Перебор — for (const FAddValueColumn* const AddValueColumn : AddedColumnWithRelocationQueue)
534     Вызывает UniqueColumns.Add(AddValueColumn->FragmentType)
536   Объявляет — const int32 AddedColumnsWithRelocationRowGuess = UniqueColumns.IsEmpty() ? 0 : AddedColumnWithRelocationQueue.Num() / UniqueColumns.Num();
537   Вызывает UniqueColumns.Empty()
539   Объявляет — TSet<FDynamicColumnDescription , DefaultKeyFuncs<FDynamicColumnDescription> , TInlineSetAllocator<16>> UniqueDynamicColumnsAdd;
542   Перебор — for (const FAddDynamicColumn* const AddDynamicColumn : AddedDynamicColumnWithRelocationQueue)
544     Вызывает UniqueDynamicColumnsAdd.Add(AddDynamicColumn->Description)
546   Объявляет — const int32 AddDynamicColumnRowsGuess = UniqueDynamicColumnsAdd.IsEmpty() ? 0 : AddedDynamicColumnWithRelocationQueue.Num() / UniqueDynamicColumnsAdd.Num();
547   Вызывает UniqueDynamicColumnsAdd.Empty()
550   Объявляет — int32 AddedColumnsBathRowsCount = 0;
551   Перебор — for (FAddedColumnsBatch* const AddColumns : AddedColumnsBatchQueue)
553     Записывает в AddedColumnsBathRowsCount значение FMath::Max(AddColumns->Entities.Num(), AddedColumnsBathRowsCount)
556   Объявляет — int32 AddedDynamicColumnsRowCount = 0;
557   Перебор — for (FAddDynamicColumnsBatch* const AddedDynamicColumns : AddedDynamicColumnsBatchQueue)
559     Обновляет AddedDynamicColumnsRowCount операцией += с FMath::Max(AddedDynamicColumns->Rows.Num(), AddedDynamicColumnsRowCount)
562   Объявляет — int32 RemovedColumnsBatchRowCount = 0;
563   Перебор — for (FRemovedColumnsBatch* const RemovedColumns : RemovedColumnsBatchQueue)
565     Записывает в RemovedColumnsBatchRowCount значение FMath::Max(RemovedColumns->Entities.Num(), RemovedColumnsBatchRowCount)
569   Вызывает RowOperations.Reserve(FMath::Max(AddedColumnsRowGuess, AddedColumnsBathRowsCount, AddedColumnsWithRelocationRowGuess, AddDynamicColumnRowsGuess, AddedDynamicColumnsRowCount, RemovedColumnsQueue.Num(), RemovedColumnsBatchRowCount ))
579   Перебор — for (FAddedColumns* const AddColumns : AddedColumnsQueue)
581     Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(AddColumns->Entity);
582     Записывает в Operations.ColumnsChange.AddedTags значение AddColumns->AddDescriptor.Get<FMassTagBitSet>()
583     Записывает в Operations.ColumnsChange.AddedFragments значение AddColumns->AddDescriptor.Get<FMassFragmentBitSet>()
585   Вызывает AddedColumnsQueue.Empty()
587   Перебор — for (FAddedColumnsBatch* const AddColumns : AddedColumnsBatchQueue)
589     Перебор — for (const FMassEntityHandle& Row : AddColumns->Entities)
591       Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(Row);
592       Обновляет Operations.ColumnsChange.AddedTags операцией += с AddColumns->AddDescriptor.Get<FMassTagBitSet>()
593       Обновляет Operations.ColumnsChange.AddedFragments операцией += с AddColumns->AddDescriptor.Get<FMassFragmentBitSet>()
596   Вызывает AddedColumnsBatchQueue.Empty()
598   Перебор — for (FAddValueColumn* const AddColumn : AddedColumnWithRelocationQueue)
600     Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(AddColumn->Entity);
601     Вызывает Operations.ColumnsChange.AddedFragments.Add(AddColumn->FragmentType)
602     Вызывает Operations.Relocators.Add(FRelocator{ .CopyOrMove = AddColumn->Relocator, .FragmentType = AddColumn->FragmentType, .Object = AddColumn->Object, })
608   Вызывает AddedColumnWithRelocationQueue.Empty()
610   Перебор — for (FAddDynamicColumn* const AddDynamicColumn : AddedDynamicColumnWithRelocationQueue)
612     Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(AddDynamicColumn->Entity);
613     Вызывает Operations.ColumnsChange.AddedDynamicColumns.Add(AddDynamicColumn->Description)
614     Вызывает Operations.Relocators.Add(FRelocator{ .CopyOrMove = AddDynamicColumn->Relocator, .FragmentType = AddDynamicColumn->Description.TemplateType, .Identifier = AddDynamicColumn->Description.Identifier, .Object = AddDynamicColumn->Object, })
621   Вызывает AddedDynamicColumnWithRelocationQueue.Empty()
623   Перебор — for (FAddDynamicColumnsBatch* const AddedDynamicColumns : AddedDynamicColumnsBatchQueue)
625     Перебор — for (const RowHandle& Row : AddedDynamicColumns->Rows)
627       Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(FMassEntityHandle::FromNumber(Row));
628       Вызывает Operations.ColumnsChange.AddedDynamicColumns.Append(AddedDynamicColumns->Descriptions)
631   Вызывает AddedDynamicColumnsBatchQueue.Empty()
633   Перебор — for (FRemovedColumns* const RemovedColumns : RemovedColumnsQueue)
635     Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(RemovedColumns->Entity);
636     Обновляет Operations.ColumnsChange.RemovedTags операцией += с RemovedColumns->RemovedColumns.Get<FMassTagBitSet>()
637     Обновляет Operations.ColumnsChange.RemovedFragments операцией += с RemovedColumns->RemovedColumns.Get<FMassFragmentBitSet>()
639   Вызывает RemovedColumnsQueue.Empty()
641   Перебор — for (FRemovedColumnsBatch* const RemovedColumns : RemovedColumnsBatchQueue)
643     Перебор — for (const FMassEntityHandle& Row : RemovedColumns->Entities)
645       Объявляет — FRowOperations& Operations = RowOperations.FindOrAdd(Row);
646       Обновляет Operations.ColumnsChange.RemovedTags операцией += с RemovedColumns->RemovedColumns.Get<FMassTagBitSet>()
647       Обновляет Operations.ColumnsChange.RemovedFragments операцией += с RemovedColumns->RemovedColumns.Get<FMassFragmentBitSet>()
650   Вызывает RemovedColumnsBatchQueue.Empty()
655   Объявляет — TMap<FRowColumnModifications, TArray<FMassEntityHandle>> ChangesAndRows;
656   Перебор — for (const TPair<FMassEntityHandle, FRowOperations>& RowOperation : RowOperations)
658     Вызывает ChangesAndRows.FindOrAdd(RowOperation.Value.ColumnsChange).Add(RowOperation.Key)
662   Объявляет — TMap<FMassArchetypeHandle, TArray<FMassEntityHandle>> RowsToAdd;
663   Перебор — for (const FAddRow& AddRow : AddedRowsQueue)
665     Вызывает RowsToAdd.FindOrAdd(AddRow.Archetype).Add(AddRow.Entity)
669   Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
670   Вызывает EntitiesToDestroy.Reserve(RemovedRowsQueue.Num())
671   Перебор — for (const RowHandle& Row : RemovedRowsQueue)
673     Вызывает EntitiesToDestroy.Add(FMassEntityHandle::FromNumber(Row))
675   Вызывает RemovedRowsQueue.Empty()
677   Вызывает this->Context.Defer().template PushCommand<FMassDeferredChangeCompositionCommand>( [InChangesAndRows = MoveTemp(ChangesAndRows), InRowOperations = MoveTemp(RowOperations), PtrToEnvironment = &Environment, InEntitiesToDestroy = MoveTemp(EntitiesToDestroy), InRowsToAdd = MoveTemp(RowsToAdd) ](FMassEntityManager& System) mutable { { TSharedRef<FMassEntityManager::FEntityCreationContext> ObtainedContext = System.GetOrMakeCreationContext(); // Adds Rows for (TPair<FMassArchetypeHandle, TArray<FMassEntityHandle>>& ArchetypeAndRows : InRowsToAdd) { FMassArchetypeEntityCollection EntityCollection(FMassArchetypeHandle(), ArchetypeAndRows.Value, FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates); const FMassArchetypeCompositionDescriptor& ArchetypeComposition = System.GetArchetypeComposition(ArchetypeAndRows.Key); FMassArchetypeEntityCollectionWithPayload EntityCollectionWithPayload(MoveTemp(EntityCollection)); System.BatchBuildEntities(EntityCollectionWithPayload, ArchetypeComposition); } using EntityHandleArray = TArray<FMassEntityHandle, TInlineAllocator<32>>; using EntityArchetypeLookup = TMap<FMassArchetypeHandle, EntityHandleArray, TInlineSetAllocator<32>>; using ArchetypeEntityArray = TArray<FMassArchetypeEntityCollection, TInlineAllocator<32>>; EntityArchetypeLookup LookupTable; ArchetypeEntityArray EntityCollections; // Change the entity types for (TPair<FRowColumnModifications, TArray<FMassEntityHandle>>& BatchedModification : InChangesAndRows) { for (const FDynamicColumnDescription& DynamicColumnAdded : BatchedModification.Key.AddedDynamicColumns) { BatchedModification.Key.AddedFragments.Add(PtrToEnvironment->GenerateDynamicColumn(*DynamicColumnAdded.TemplateType, DynamicColumnAdded.Identifier)); } const FRowColumnModifications& ColumnModification = BatchedModification.Key; if (!ColumnModification.AddedFragments.IsEmpty() || !ColumnModification.RemovedFragments.IsEmpty()) { LookupTable.Reset(); EntityCollections.Reset(); // Sort rows (entities) into to matching table (archetype) bucket. for (FMassEntityHandle EntityHandle : BatchedModification.Value) { if (System.IsEntityValid(EntityHandle)) { FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(EntityHandle); EntityHandleArray& EntityCollection = LookupTable.FindOrAdd(Archetype); EntityCollection.Add(EntityHandle); } } // Construct table (archetype) specific row (entity) collections. EntityCollections.Reserve(LookupTable.Num()); for (auto It = LookupTable.CreateConstIterator(); It; ++It) { // Since we use a map to combine all the operation on a row in one via a map go, we already know there won't be any duplicate
											EntityCollections.Emplace(It.Key(), It.Value(), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
										}

										// This could be improved by adding an operation that would both combine the Fragments and Tags change in one bath operation.
										System.BatchChangeFragmentCompositionForEntities(EntityCollections, ColumnModification.AddedFragments, ColumnModification.RemovedFragments);
									}

									if (!ColumnModification.AddedTags.IsEmpty() || !ColumnModification.RemovedTags.IsEmpty())
									{
										LookupTable.Reset();
										EntityCollections.Reset();

										// Sort rows (entities) into to matching table (archetype) bucket.
										for (FMassEntityHandle EntityHandle : BatchedModification.Value)
										{
											if (System.IsEntityValid(EntityHandle))
											{
												FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(EntityHandle);
												EntityHandleArray& EntityCollection = LookupTable.FindOrAdd(Archetype);
												EntityCollection.Add(EntityHandle);
											}
										}

										// Construct table (archetype) specific row (entity) collections.
										EntityCollections.Reserve(LookupTable.Num());
										for (auto It = LookupTable.CreateConstIterator(); It; ++It)
										{
											// Since we use a map to combine all the operation on a row in one via a map go, we already know there won't be any duplicate EntityCollections.Emplace(It.Key(), It.Value(), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates); } System.BatchChangeTagsForEntities(EntityCollections, ColumnModification.AddedTags, ColumnModification.RemovedTags); } } // Do the relocation for (TPair<FMassEntityHandle, FRowOperations>& PerRowOperations : InRowOperations) { const FMassEntityHandle Handle = PerRowOperations.Key; for (FRelocator& Relocator : PerRowOperations.Value.Relocators) { if (!Relocator.Identifier.IsNone()) { Relocator.FragmentType = PtrToEnvironment->GenerateDynamicColumn(*Relocator.FragmentType, Relocator.Identifier); } FStructView Fragment = System.GetFragmentDataStruct(Handle, Relocator.FragmentType); Relocator.CopyOrMove(*Relocator.FragmentType, Fragment.GetMemory(), Relocator.Object); } } } // We use a scope here to trigger the notification. We can't delete a row while we are holding a EntityCreationContext. // Remove Rows if (!InEntitiesToDestroy.IsEmpty()) { System.BatchDestroyEntities(InEntitiesToDestroy); } })
```

<a id="sym-233641"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::~FMassWithEnvironmentContextCommon::__anon3a971aab0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 684 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::~FMassWithEnvironmentContextCommon::__anon3a971aab0102(FMassEntityManager& System)
```

Лямбда AST · строки 684–792

```
678 Захват лямбды — [InChangesAndRows = MoveTemp(ChangesAndRows), InRowOperations = MoveTemp(RowOperations), PtrToEnvironment = &Environment, InEntitiesToDestroy = MoveTemp(EntitiesToDestroy), InRowsToAdd = MoveTemp(RowsToAdd) ]
686 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> ObtainedContext = System.GetOrMakeCreationContext();
689 Перебор — for (TPair<FMassArchetypeHandle, TArray<FMassEntityHandle>>& ArchetypeAndRows : InRowsToAdd)
691   Объявляет — FMassArchetypeEntityCollection EntityCollection(FMassArchetypeHandle(), ArchetypeAndRows.Value, FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates);
692   Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = System.GetArchetypeComposition(ArchetypeAndRows.Key);
694   Объявляет — FMassArchetypeEntityCollectionWithPayload EntityCollectionWithPayload(MoveTemp(EntityCollection));
695   Вызывает System.BatchBuildEntities(EntityCollectionWithPayload, ArchetypeComposition)
698 Операция — using EntityHandleArray = TArray<FMassEntityHandle, TInlineAllocator<32>>;
699 Операция — using EntityArchetypeLookup = TMap<FMassArchetypeHandle, EntityHandleArray, TInlineSetAllocator<32>>;
700 Операция — using ArchetypeEntityArray = TArray<FMassArchetypeEntityCollection, TInlineAllocator<32>>;
702 Объявляет — EntityArchetypeLookup LookupTable;
703 Объявляет — ArchetypeEntityArray EntityCollections;
706 Перебор — for (TPair<FRowColumnModifications, TArray<FMassEntityHandle>>& BatchedModification : InChangesAndRows)
708   Перебор — for (const FDynamicColumnDescription& DynamicColumnAdded : BatchedModification.Key.AddedDynamicColumns)
710     Вызывает BatchedModification.Key.AddedFragments.Add(PtrToEnvironment->GenerateDynamicColumn(*DynamicColumnAdded.TemplateType, DynamicColumnAdded.Identifier))
713   Объявляет — const FRowColumnModifications& ColumnModification = BatchedModification.Key;
714   Если (!ColumnModification.AddedFragments.IsEmpty() || !ColumnModification.RemovedFragments.IsEmpty())
716     Вызывает LookupTable.Reset()
717     Вызывает EntityCollections.Reset()
720     Перебор — for (FMassEntityHandle EntityHandle : BatchedModification.Value)
722       Если (System.IsEntityValid(EntityHandle))
724         Объявляет — FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(EntityHandle);
725         Объявляет — EntityHandleArray& EntityCollection = LookupTable.FindOrAdd(Archetype);
726         Вызывает EntityCollection.Add(EntityHandle)
731     Вызывает EntityCollections.Reserve(LookupTable.Num())
732     Цикл — for (auto It = LookupTable.CreateConstIterator(); It; ++It)
735       Вызывает EntityCollections.Emplace(It.Key(), It.Value(), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates)
739     Вызывает System.BatchChangeFragmentCompositionForEntities(EntityCollections, ColumnModification.AddedFragments, ColumnModification.RemovedFragments)
742   Если (!ColumnModification.AddedTags.IsEmpty() || !ColumnModification.RemovedTags.IsEmpty())
744     Вызывает LookupTable.Reset()
745     Вызывает EntityCollections.Reset()
748     Перебор — for (FMassEntityHandle EntityHandle : BatchedModification.Value)
750       Если (System.IsEntityValid(EntityHandle))
752         Объявляет — FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(EntityHandle);
753         Объявляет — EntityHandleArray& EntityCollection = LookupTable.FindOrAdd(Archetype);
754         Вызывает EntityCollection.Add(EntityHandle)
759     Вызывает EntityCollections.Reserve(LookupTable.Num())
760     Цикл — for (auto It = LookupTable.CreateConstIterator(); It; ++It)
763       Вызывает EntityCollections.Emplace(It.Key(), It.Value(), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates)
766     Вызывает System.BatchChangeTagsForEntities(EntityCollections, ColumnModification.AddedTags, ColumnModification.RemovedTags)
771 Перебор — for (TPair<FMassEntityHandle, FRowOperations>& PerRowOperations : InRowOperations)
773   Объявляет — const FMassEntityHandle Handle = PerRowOperations.Key;
774   Перебор — for (FRelocator& Relocator : PerRowOperations.Value.Relocators)
776     Если (!Relocator.Identifier.IsNone())
778       Записывает в Relocator.FragmentType значение PtrToEnvironment->GenerateDynamicColumn(*Relocator.FragmentType, Relocator.Identifier)
781     Объявляет — FStructView Fragment = System.GetFragmentDataStruct(Handle, Relocator.FragmentType);
782     Вызывает Relocator.CopyOrMove(*Relocator.FragmentType, Fragment.GetMemory(), Relocator.Object)
788 Если (!InEntitiesToDestroy.IsEmpty())
790   Вызывает System.BatchDestroyEntities(InEntitiesToDestroy)
```

<a id="sym-233642"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::GetUpdateCycleId

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 796 · function

```
uint64 UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::GetUpdateCycleId() const
```

Возвращает результат Environment.GetUpdateCycleId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–799

```
798 Возвращает Environment.GetUpdateCycleId()
```

<a id="sym-233643"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 801 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::IsRowAvailable(RowHandle Row) const
```

AST · строки 801–804

```
803 Возвращает Environment.GetMassEntityManager().IsEntityValid(FMassEntityHandle::FromNumber(Row))
```

<a id="sym-233644"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 806 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::IsRowAssigned(RowHandle Row) const
```

AST · строки 806–809

```
808 Возвращает Environment.GetMassEntityManager().IsEntityActive(FMassEntityHandle::FromNumber(Row))
```

<a id="sym-233645"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 811 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::ActivateQueries(FName ActivationName)
```

AST · строки 811–818

```
813 Вызывает this->Context.Defer().template PushCommand<FMassDeferredCommand<EMassCommandOperationType::None>>( [Environment = &this->Environment, ActivationName](FMassEntityManager&) { Environment->GetQueryStore().ActivateQueries(ActivationName); })
```

<a id="sym-233646"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::ActivateQueries::__anon3a971aab0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 815 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::ActivateQueries::__anon3a971aab0202(FMassEntityManager&)
```

Лямбда AST · строки 815–817

```
814 Захват лямбды — [Environment = &this->Environment, ActivationName]
816 Вызывает Environment->GetQueryStore().ActivateQueries(ActivationName)
```

<a id="sym-233647"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::CopyArrayViews

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 821 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::CopyArrayViews(const InputT Input,OutputT Output)
```

AST · строки 821–827

```
823 Цикл — for (int32 Index = 0, End = Input.Num(); Index < End; ++Index)
825   Записывает в Output[Index] значение Input[Index]
```

<a id="sym-233648"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 829 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<UE::Editor::DataStorage::FDynamicColumnDescription> DynamicColumnDescriptions)
```

AST · строки 829–880

```
831 Объявляет — FScratchBuffer& ScratchBuffer = Environment.GetScratchBuffer();
833 Объявляет — FAddDynamicColumnsBatch* CommandData = ScratchBuffer.Emplace<FAddDynamicColumnsBatch>();
834 Объявляет — TArrayView<RowHandle> ScratchRows = ScratchBuffer.AllocateUninitializedArray<RowHandle>(Rows.Num());
836 Объявляет — TArrayView<FDynamicColumnDescription> ScratchDescriptions = ScratchBuffer.AllocateZeroInitializedArray<FDynamicColumnDescription>(DynamicColumnDescriptions.Num());
838 Объявляет — TArrayView<const UScriptStruct*> ScratchTypes = ScratchBuffer.AllocateUninitializedArray<const UScriptStruct*>(DynamicColumnDescriptions.Num());
841 Вызывает CopyArrayViews(Rows, ScratchRows)
842 Вызывает CopyArrayViews(DynamicColumnDescriptions, ScratchDescriptions)
844 Записывает в *CommandData значение FAddDynamicColumnsBatch { .Rows = ScratchRows, .Descriptions = ScratchDescriptions, .ResolvedTypes = ScratchTypes }
851 Если (bBatchDeferredCommands)
853   Вызывает AddedDynamicColumnsBatchQueue.AddElement(CommandData)
855 Иначе
857   Вызывает this->Context.Defer().template PushCommand<FMassDeferredAddCommand>( [CommandData, this](FMassEntityManager& System) { for (int32 DynamicTypeIndex = 0, DynamicTypeIndexEnd = CommandData->Descriptions.Num(); DynamicTypeIndex < DynamicTypeIndexEnd; ++DynamicTypeIndex) { const FDynamicColumnDescription& Description = CommandData->Descriptions[DynamicTypeIndex]; const UScriptStruct* DynamicColumnType = Environment.GenerateDynamicColumn(*Description.TemplateType, Description.Identifier); CommandData->ResolvedTypes[DynamicTypeIndex] = DynamicColumnType; } FMassArchetypeCompositionDescriptor AddDescriptor; TedsColumnsToMassDescriptor(AddDescriptor, CommandData->ResolvedTypes); for (RowHandle Row : CommandData->Rows) { FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row); if (System.IsEntityActive(Entity)) { System.AddCompositionToEntity_GetDelta(Entity, AddDescriptor); } } })
```

<a id="sym-233649"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns::__anon3a971aab0302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 859 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns::__anon3a971aab0302(FMassEntityManager& System)
```

Лямбда AST · строки 859–878

```
858 Захват лямбды — [CommandData, this]
860 Цикл — for (int32 DynamicTypeIndex = 0, DynamicTypeIndexEnd = CommandData->Descriptions.Num(); DynamicTypeIndex < DynamicTypeIndexEnd; ++DynamicTypeIndex)
862   Объявляет — const FDynamicColumnDescription& Description = CommandData->Descriptions[DynamicTypeIndex];
863   Объявляет — const UScriptStruct* DynamicColumnType = Environment.GenerateDynamicColumn(*Description.TemplateType, Description.Identifier);
864   Записывает в CommandData->ResolvedTypes[DynamicTypeIndex] значение DynamicColumnType
867 Объявляет — FMassArchetypeCompositionDescriptor AddDescriptor;
868 Вызывает TedsColumnsToMassDescriptor(AddDescriptor, CommandData->ResolvedTypes)
870 Перебор — for (RowHandle Row : CommandData->Rows)
872   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
873   Если (System.IsEntityActive(Entity))
875     Вызывает System.AddCompositionToEntity_GetDelta(Entity, AddDescriptor)
```

<a id="sym-233650"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 882 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ObjectType)
```

AST · строки 882–889

```
884 Возвращает AddColumnUninitialized(Row, ObjectType, [](const UScriptStruct& TypeInfo, void* Destination, void* Source) { TypeInfo.CopyScriptStruct(Destination, Source); })
```

<a id="sym-233651"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 886 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0402(const UScriptStruct& TypeInfo, void* Destination, void* Source)
```

Лямбда AST · строки 886–888

```
885 Захват лямбды — []
887 Вызывает TypeInfo.CopyScriptStruct(Destination, Source)
```

<a id="sym-233652"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 891 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ObjectType,ObjectCopyOrMove Relocator)
```

AST · строки 891–932

```
893 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ObjectType), TEXT("Column [%s] can not be a tag"), *ObjectType->GetName())
895 Объявляет — FScratchBuffer& ScratchBuffer = Environment.GetScratchBuffer();
896 Объявляет — void* ColumnData = ScratchBuffer.AllocateUninitialized(ObjectType->GetStructureSize(), ObjectType->GetMinAlignment());
897 Объявляет — FAddValueColumn* AddedColumn = ScratchBuffer.Emplace<FAddValueColumn>(Relocator, ObjectType, FMassEntityHandle::FromNumber(Row), ColumnData);
900 Если (bBatchDeferredCommands)
902   Вызывает AddedColumnWithRelocationQueue.AddElement(AddedColumn)
904 Иначе
906   Вызывает this->Context.Defer().template PushCommand<FMassDeferredAddCommand>( [AddedColumn](FMassEntityManager& System) { // Check entity before proceeding. It's possible it may have been invalidated before this deferred call fired.
							if (System.IsEntityActive(AddedColumn->Entity))
							{
								// Check before adding.  Mass's AddFragmentToEntity is not idempotent and will assert if adding // column to a row that already has one FStructView Fragment = System.GetFragmentDataStruct(AddedColumn->Entity, AddedColumn->FragmentType); if (!Fragment.IsValid()) { System.AddFragmentToEntity(AddedColumn->Entity, AddedColumn->FragmentType, [AddedColumn](void* Fragment, const UScriptStruct& FragmentType) { AddedColumn->Relocator(FragmentType, Fragment, AddedColumn->Object); }); } else { AddedColumn->Relocator(*AddedColumn->FragmentType, Fragment.GetMemory(), AddedColumn->Object); } } })
931 Возвращает ColumnData
```

<a id="sym-233653"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 908 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0502(FMassEntityManager& System)
```

Лямбда AST · строки 908–928

```
907 Захват лямбды — [AddedColumn]
910 Если (System.IsEntityActive(AddedColumn->Entity))
914   Объявляет — FStructView Fragment = System.GetFragmentDataStruct(AddedColumn->Entity, AddedColumn->FragmentType);
915   Если (!Fragment.IsValid())
917     Вызывает System.AddFragmentToEntity(AddedColumn->Entity, AddedColumn->FragmentType, [AddedColumn](void* Fragment, const UScriptStruct& FragmentType) { AddedColumn->Relocator(FragmentType, Fragment, AddedColumn->Object); })
923   Иначе
925     Вызывает AddedColumn->Relocator(*AddedColumn->FragmentType, Fragment.GetMemory(), AddedColumn->Object)
```

<a id="sym-233654"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0502::__anon3a971aab0602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 919 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0502::__anon3a971aab0602(void* Fragment, const UScriptStruct& FragmentType)
```

Лямбда AST · строки 919–921

```
918 Захват лямбды — [AddedColumn]
920 Вызывает AddedColumn->Relocator(FragmentType, Fragment, AddedColumn->Object)
```

<a id="sym-233655"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 934 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized(RowHandle Row,const FDynamicColumnDescription & Description)
```

AST · строки 934–940

```
936 Возвращает AddColumnUninitialized(Row, Description, [](const UScriptStruct& TypeInfo, void* Destination, void* Source) { TypeInfo.CopyScriptStruct(Destination, Source); })
```

<a id="sym-233656"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 937 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0702(const UScriptStruct& TypeInfo, void* Destination, void* Source)
```

Лямбда AST · строки 937–939

```
936 Захват лямбды — []
938 Вызывает TypeInfo.CopyScriptStruct(Destination, Source)
```

<a id="sym-233657"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 942 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized(RowHandle Row,const FDynamicColumnDescription & Description,ObjectCopyOrMove Relocator)
```

AST · строки 942–984

```
944 Объявляет — FScratchBuffer& ScratchBuffer = Environment.GetScratchBuffer();
946 Объявляет — void* ColumnData = ScratchBuffer.AllocateUninitialized(Description.TemplateType->GetStructureSize(), Description.TemplateType->GetMinAlignment());
947 Объявляет — FAddDynamicColumn* AddedColumn = ScratchBuffer.Emplace<FAddDynamicColumn>(Relocator, Description, FMassEntityHandle::FromNumber(Row), ColumnData);
950 Если (bBatchDeferredCommands)
952   Вызывает AddedDynamicColumnWithRelocationQueue.AddElement(AddedColumn)
954 Иначе
956   Вызывает this->Context.Defer().template PushCommand<FMassDeferredAddCommand>( [AddedColumn, PtrToEnvironment = &Environment](FMassEntityManager& System) { // Check entity before proceeding. It's possible it may have been invalidated before this deferred call fired.
							if (System.IsEntityActive(AddedColumn->Entity))
							{
								const UScriptStruct* DynamicStructType = PtrToEnvironment->GenerateDynamicColumn(*AddedColumn->Description.TemplateType, AddedColumn->Description.Identifier);

								FStructView Fragment = System.GetFragmentDataStruct(AddedColumn->Entity, DynamicStructType);
								// Check before adding.  Mass's AddFragmentToEntity is not idempotent and will assert if adding // column to a row that already has one if (!Fragment.IsValid()) { System.AddFragmentToEntity(AddedColumn->Entity, DynamicStructType, [AddedColumn](void* Fragment, const UScriptStruct& FragmentType) { AddedColumn->Relocator(FragmentType, Fragment, AddedColumn->Object); }); } else { AddedColumn->Relocator(*DynamicStructType, Fragment.GetMemory(), AddedColumn->Object); } } })
983 Возвращает ColumnData
```

<a id="sym-233658"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 958 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0802(FMassEntityManager& System)
```

Лямбда AST · строки 958–980

```
957 Захват лямбды — [AddedColumn, PtrToEnvironment = &Environment]
960 Если (System.IsEntityActive(AddedColumn->Entity))
962   Объявляет — const UScriptStruct* DynamicStructType = PtrToEnvironment->GenerateDynamicColumn(*AddedColumn->Description.TemplateType, AddedColumn->Description.Identifier);
964   Объявляет — FStructView Fragment = System.GetFragmentDataStruct(AddedColumn->Entity, DynamicStructType);
967   Если (!Fragment.IsValid())
969     Вызывает System.AddFragmentToEntity(AddedColumn->Entity, DynamicStructType, [AddedColumn](void* Fragment, const UScriptStruct& FragmentType) { AddedColumn->Relocator(FragmentType, Fragment, AddedColumn->Object); })
975   Иначе
977     Вызывает AddedColumn->Relocator(*DynamicStructType, Fragment.GetMemory(), AddedColumn->Object)
```

<a id="sym-233659"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0802::__anon3a971aab0902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 971 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumnUninitialized::__anon3a971aab0802::__anon3a971aab0902(void* Fragment, const UScriptStruct& FragmentType)
```

Лямбда AST · строки 971–973

```
970 Захват лямбды — [AddedColumn]
972 Вызывает AddedColumn->Relocator(FragmentType, Fragment, AddedColumn->Object)
```

<a id="sym-233660"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 986 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 986–1007

```
988 Объявляет — FAddedColumns* AddedColumns = Environment.GetScratchBuffer().template Emplace<FAddedColumns>();
989 Вызывает TedsColumnsToMassDescriptor(AddedColumns->AddDescriptor, ColumnTypes)
990 Записывает в AddedColumns->Entity значение FMassEntityHandle::FromNumber(Row)
992 Если (bBatchDeferredCommands)
994   Вызывает AddedColumnsQueue.AddElement(AddedColumns)
996 Иначе
998   Вызывает this->Context.Defer().template PushCommand<FMassDeferredAddCommand>( [AddedColumns](FMassEntityManager& System) { if (System.IsEntityActive(AddedColumns->Entity)) { System.AddCompositionToEntity_GetDelta(AddedColumns->Entity, AddedColumns->AddDescriptor); } })
```

<a id="sym-233661"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns::__anon3a971aab0a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1000 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns::__anon3a971aab0a02(FMassEntityManager& System)
```

Лямбда AST · строки 1000–1005

```
999 Захват лямбды — [AddedColumns]
1001 Если (System.IsEntityActive(AddedColumns->Entity))
1003   Вызывает System.AddCompositionToEntity_GetDelta(AddedColumns->Entity, AddedColumns->AddDescriptor)
```

<a id="sym-233662"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1009 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 1009–1041

```
1011 Объявляет — FScratchBuffer& ScratchBuffer = Environment.GetScratchBuffer();
1012 Объявляет — FAddedColumnsBatch* AddedColumns = ScratchBuffer.Emplace<FAddedColumnsBatch>();
1013 Вызывает TedsColumnsToMassDescriptor(AddedColumns->AddDescriptor, ColumnTypes)
1015 Записывает в AddedColumns->Entities значение ScratchBuffer.AllocateZeroInitializedArray<FMassEntityHandle>(Rows.Num())
1016 Объявляет — FMassEntityHandle* Entities = AddedColumns->Entities.GetData();
1017 Перебор — for (RowHandle Row : Rows)
1019   Записывает в *Entities значение FMassEntityHandle::FromNumber(Row)
1020   Операция — Entities++
1023 Если (bBatchDeferredCommands)
1025   Вызывает AddedColumnsBatchQueue.AddElement(AddedColumns)
1027 Иначе
1029   Вызывает this->Context.Defer().template PushCommand<FMassDeferredAddCommand>( [AddedColumns](FMassEntityManager& System) { for (FMassEntityHandle& Entity : AddedColumns->Entities) { if (System.IsEntityActive(Entity)) { System.AddCompositionToEntity_GetDelta(Entity, AddedColumns->AddDescriptor); } } })
```

<a id="sym-233663"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns::__anon3a971aab0b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1031 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddColumns::__anon3a971aab0b02(FMassEntityManager& System)
```

Лямбда AST · строки 1031–1039

```
1030 Захват лямбды — [AddedColumns]
1032 Перебор — for (FMassEntityHandle& Entity : AddedColumns->Entities)
1034   Если (System.IsEntityActive(Entity))
1036     Вызывает System.AddCompositionToEntity_GetDelta(Entity, AddedColumns->AddDescriptor)
```

<a id="sym-233664"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1043 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 1043–1065

```
1045 Объявляет — FRemovedColumns* RemovedColumns = Environment.GetScratchBuffer().template Emplace<FRemovedColumns>();
1046 Записывает в RemovedColumns->RemovedColumns значение FMassElementBitSet(ColumnTypes)
1047 Записывает в RemovedColumns->Entity значение FMassEntityHandle::FromNumber(Row)
1049 Если (bBatchDeferredCommands)
1051   Вызывает RemovedColumnsQueue.AddElement(RemovedColumns)
1053 Иначе
1055   Вызывает this->Context.Defer().template PushCommand<FMassDeferredRemoveCommand>( [RemovedColumns](FMassEntityManager& System) { if (FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(RemovedColumns->Entity); Archetype.IsValid()) { FMassArchetypeEntityCollection Collection(Archetype, RemovedColumns->Entity); System.BatchChangeCompositionForEntities({ Collection }, {}, RemovedColumns->RemovedColumns); } })
```

<a id="sym-233665"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns::__anon3a971aab0c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1057 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns::__anon3a971aab0c02(FMassEntityManager& System)
```

Лямбда AST · строки 1057–1063

```
1056 Захват лямбды — [RemovedColumns]
1058 Если (FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(RemovedColumns->Entity); Archetype.IsValid())
1060   Объявляет — FMassArchetypeEntityCollection Collection(Archetype, RemovedColumns->Entity);
1061   Вызывает System.BatchChangeCompositionForEntities({ Collection }, {}, RemovedColumns->RemovedColumns)
```

<a id="sym-233666"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1067 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 1067–1126

```
1069 Выбор ветви — switch (Rows.Num())
1071   Ветка 0
1072     Завершает вызов без значения
1073   Ветка 1
1074     Вызывает RemoveColumns(*Rows.GetData(), ColumnTypes)
1075     Завершает вызов без значения
1076   Ветка default
1078     Объявляет — FScratchBuffer& ScratchBuffer = Environment.GetScratchBuffer();
1079     Объявляет — FRemovedColumnsBatch* RemovedColumns = ScratchBuffer.Emplace<FRemovedColumnsBatch>();
1081     Записывает в RemovedColumns->RemovedColumns значение FMassElementBitSet(ColumnTypes)
1082     Записывает в RemovedColumns->Entities значение ScratchBuffer.EmplaceArray<FMassEntityHandle>(Rows.Num())
1083     Объявляет — FMassEntityHandle* Entities = RemovedColumns->Entities.GetData();
1084     Перебор — for (RowHandle Row : Rows)
1086       Записывает в *Entities значение FMassEntityHandle::FromNumber(Row)
1087       Операция — Entities++
1090     Если (bBatchDeferredCommands)
1092       Вызывает RemovedColumnsBatchQueue.AddElement(RemovedColumns)
1094     Иначе
1096       Вызывает this->Context.Defer().template PushCommand<FMassDeferredRemoveCommand>( [RemovedColumns](FMassEntityManager& System) { using EntityHandleArray = TArray<FMassEntityHandle, TInlineAllocator<32>>; using EntityArchetypeLookup = TMap<FMassArchetypeHandle, EntityHandleArray, TInlineSetAllocator<32>>; using EntityCollectionArray = TArray<FMassArchetypeEntityCollection, TInlineAllocator<32>>; TArrayView<FMassEntityHandle> Entities = RemovedColumns->Entities; EntityArchetypeLookup LookupTable; for (FMassEntityHandle Entity : Entities) { if (FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(Entity); Archetype.IsValid()) { LookupTable.FindOrAdd(Archetype).Add(Entity); } } EntityCollectionArray EntityCollections; EntityCollections.Reserve(LookupTable.Num()); for (EntityArchetypeLookup::TIterator It = LookupTable.CreateIterator(); It; ++It) { EntityCollections.Emplace(It.Key(), TConstArrayView<FMassEntityHandle>(It.Value()), FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates); } System.BatchChangeCompositionForEntities(EntityCollections, {}, RemovedColumns->RemovedColumns); })
```

<a id="sym-233667"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns::__anon3a971aab0d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1098 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveColumns::__anon3a971aab0d02(FMassEntityManager& System)
```

Лямбда AST · строки 1098–1123

```
1097 Захват лямбды — [RemovedColumns]
1099 Операция — using EntityHandleArray = TArray<FMassEntityHandle, TInlineAllocator<32>>;
1100 Операция — using EntityArchetypeLookup = TMap<FMassArchetypeHandle, EntityHandleArray, TInlineSetAllocator<32>>;
1101 Операция — using EntityCollectionArray = TArray<FMassArchetypeEntityCollection, TInlineAllocator<32>>;
1103 Объявляет — TArrayView<FMassEntityHandle> Entities = RemovedColumns->Entities;
1104 Объявляет — EntityArchetypeLookup LookupTable;
1106 Перебор — for (FMassEntityHandle Entity : Entities)
1108   Если (FMassArchetypeHandle Archetype = System.GetArchetypeForEntity(Entity); Archetype.IsValid())
1110     Вызывает LookupTable.FindOrAdd(Archetype).Add(Entity)
1114 Объявляет — EntityCollectionArray EntityCollections;
1115 Вызывает EntityCollections.Reserve(LookupTable.Num())
1116 Цикл — for (EntityArchetypeLookup::TIterator It = LookupTable.CreateIterator(); It; ++It)
1118   Вызывает EntityCollections.Emplace(It.Key(), TConstArrayView<FMassEntityHandle>(It.Value()), FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates)
1122 Вызывает System.BatchChangeCompositionForEntities(EntityCollections, {}, RemovedColumns->RemovedColumns)
```

<a id="sym-233668"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1128 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddRow(TableHandle Table)
```

AST · строки 1128–1159

```
1130 Объявляет — FMassEntityHandle EntityHandle = Environment.GetMassEntityManager().ReserveEntity();
1131 Объявляет — FMassArchetypeHandle ArchetypeHandle = Environment.GetTableManager().GetArchetype(Table);
1133 Если (!ArchetypeHandle.IsValid())
1135   Возвращает InvalidRowHandle
1138 Объявляет — FAddRow AddRowTmp{ .Entity = EntityHandle, .Archetype = MoveTemp(ArchetypeHandle) };
1143 Если (bBatchDeferredCommands)
1145   Вызывает AddedRowsQueue.AddElement(MoveTemp(AddRowTmp))
1147 Иначе
1149   Вызывает this->Context.Defer().template PushCommand<FMassDeferredCreateCommand>( [AddRow = MoveTemp(AddRowTmp)](FMassEntityManager& System) { const FMassArchetypeSharedFragmentValues SharedFragmentValues; System.BuildEntity(AddRow.Entity, AddRow.Archetype, SharedFragmentValues); })
1157 Объявляет — const RowHandle TedsRowHandle = EntityHandle.AsNumber();
1158 Возвращает TedsRowHandle
```

<a id="sym-233669"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddRow::__anon3a971aab0e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1151 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::AddRow::__anon3a971aab0e02(FMassEntityManager& System)
```

Лямбда AST · строки 1151–1154

```
1150 Захват лямбды — [AddRow = MoveTemp(AddRowTmp)]
1152 Объявляет — const FMassArchetypeSharedFragmentValues SharedFragmentValues;
1153 Вызывает System.BuildEntity(AddRow.Entity, AddRow.Archetype, SharedFragmentValues)
```

<a id="sym-233670"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1161 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveRow(RowHandle Row)
```

AST · строки 1161–1171

```
1163 Если (bBatchDeferredCommands)
1165   Вызывает RemovedRowsQueue.AddElement(Row)
1167 Иначе
1169   Вызывает this->Context.Defer().DestroyEntity(FMassEntityHandle::FromNumber(Row))
```

<a id="sym-233671"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1173 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::RemoveRows(TConstArrayView<RowHandle> Rows)
```

AST · строки 1173–1186

```
1175 Если (bBatchDeferredCommands)
1177   Перебор — for (const RowHandle& Row : Rows)
1179     Вызывает RemovedRowsQueue.AddElement(Row)
1182 Иначе
1184   Вызывает this->Context.Defer().DestroyEntities(RowsToMassEntitiesConversion(Rows))
```

<a id="sym-233672"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::SetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1189 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::SetParent(ContextType & Context,RowHandle Target,RowHandle Parent) const
```

AST · строки 1189–1195

```
1191 Если (HierarchyAccessInterface)
1193   Вызывает HierarchyAccessInterface->SetParentRow(Context, Target, Parent)
```

<a id="sym-233673"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1198 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::SetUnresolvedParent(ContextType & Context,RowHandle Target,FMapKey ParentId,FName MappingDomain) const
```

AST · строки 1198–1204

```
1200 Если (HierarchyAccessInterface)
1202   Вызывает HierarchyAccessInterface->SetUnresolvedParent(Context, Target, ParentId, MappingDomain)
```

<a id="sym-233674"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::GetParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1207 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::GetParent(ContextType & Context,RowHandle Target) const
```

AST · строки 1207–1214

```
1209 Если (HierarchyAccessInterface)
1211   Возвращает HierarchyAccessInterface->GetParentRow(Context, Target)
1213 Возвращает InvalidRowHandle
```

<a id="sym-233675"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddValueColumn::FAddValueColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1235 · prototype

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddValueColumn::FAddValueColumn()
```

Явное объявление · строки 1235–1235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233676"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddValueColumn::FAddValueColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1236 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddValueColumn::FAddValueColumn(ObjectCopyOrMove InRelocator,const UScriptStruct * InFragmentType,FMassEntityHandle InEntity,void * InObject)
```

AST · строки 1236–1241

```
1237 Инициализирует — : Relocator(InRelocator) , FragmentType(InFragmentType) , Entity(InEntity) , Object(InObject)
1241 Пустое тело функции.
```

<a id="sym-233677"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddValueColumn::~FAddValueColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1243 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddValueColumn::~FAddValueColumn()
```

AST · строки 1243–1249

```
1245 Если (this->FragmentType && (this->FragmentType->StructFlags & (STRUCT_IsPlainOldData | STRUCT_NoDestructor)) == 0)
1247   Вызывает this->FragmentType->DestroyStruct(this->Object)
```

<a id="sym-233678"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddDynamicColumn::FAddDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1260 · prototype

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddDynamicColumn::FAddDynamicColumn()
```

Явное объявление · строки 1260–1260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233679"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddDynamicColumn::FAddDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1261 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddDynamicColumn::FAddDynamicColumn(ObjectCopyOrMove InRelocator,const FDynamicColumnDescription & InDescription,FMassEntityHandle InEntity,void * InObject)
```

AST · строки 1261–1270

```
1262 Инициализирует — : Relocator(InRelocator) , Description(InDescription) , Entity(InEntity) , Object(InObject)
1269 Записывает в bNeedsDestruction значение (this->Description.TemplateType->StructFlags & (STRUCT_IsPlainOldData | STRUCT_NoDestructor)) == 0
```

<a id="sym-233680"></a>

## UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddDynamicColumn::~FAddDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1272 · function

```
UE::Editor::DataStorage::Processors::Private::FMassWithEnvironmentContextCommon::FAddDynamicColumn::~FAddDynamicColumn()
```

AST · строки 1272–1278

```
1274 Если (bNeedsDestruction)
1276   Вызывает this->Description.TemplateType->DestroyStruct(this->Object)
```

<a id="sym-233681"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::FMassDirectContextForwarder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1326 · function

```
UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::FMassDirectContextForwarder(FMassExecutionContext & InContext,FEnvironment & InEnvironment,FQueryDescription & Description)
```

AST · строки 1326–1332

```
1327 Инициализирует — : FMassDirectContextForwarderBase(InEnvironment, InContext) , Implementation(InContext, InEnvironment)
1330 Объявляет — FHierarchyHandle Handle = InEnvironment.GetHierarchyRegistrar().FindHierarchyByName(Description.Hierarchy);
1331 Записывает в HierarchyAccessInterface значение InEnvironment.GetHierarchyRegistrar().GetAccessInterface(Handle)
```

<a id="sym-233682"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetRowCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1334 · function

```
uint32 UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetRowCount() const
```

Возвращает результат Implementation.GetRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1334–1334

```
1334 Возвращает Implementation.GetRowCount()
```

<a id="sym-233683"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetRowHandles

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1335 · function

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetRowHandles() const
```

Возвращает результат Implementation.GetRowHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает Implementation.GetRowHandles()
```

<a id="sym-233684"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1336 · function

```
const void * UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.GetColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1336

```
1336 Возвращает Implementation.GetColumn(ColumnType)
```

<a id="sym-233685"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetMutableColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1337 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetMutableColumn(const UScriptStruct * ColumnType)
```

Возвращает результат Implementation.GetMutableColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1337

```
1337 Возвращает Implementation.GetMutableColumn(ColumnType)
```

<a id="sym-233686"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1338 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Возвращает результат Implementation.GetColumns с аргументами RetrievedAddresses, ColumnTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1338–1338

```
1338 Возвращает Implementation.GetColumns(RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-233687"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetColumnsUnguarded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1339 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

Возвращает результат Implementation.GetColumnsUnguarded с аргументами TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1339–1339

```
1339 Возвращает Implementation.GetColumnsUnguarded(TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-233688"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1340 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::HasColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.HasColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1340–1340

```
1340 Возвращает Implementation.HasColumn(ColumnType)
```

<a id="sym-233689"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1341 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.HasColumn с аргументами Row, ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1341

```
1341 Возвращает Implementation.HasColumn(Row, ColumnType)
```

<a id="sym-233690"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetDeltaTimeSeconds

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1342 · function

```
float UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetDeltaTimeSeconds() const
```

Возвращает результат Implementation.GetDeltaTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1342–1342

```
1342 Возвращает Implementation.GetDeltaTimeSeconds()
```

<a id="sym-233691"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1343 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::SetParentRow(RowHandle Target,RowHandle Parent)
```

AST · строки 1343–1343

```
1343 Если (HierarchyAccessInterface)
1343   Вызывает HierarchyAccessInterface->SetParentRow(*static_cast<IDirectQueryContext*>(this), Target, Parent)
```

<a id="sym-233692"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::SetRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1344 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::SetRelation(RelationTypeHandle Type,RowHandle Target,RowHandle NewObject)
```

AST · строки 1344–1352

```
1346 Объявляет — FSetRelationObjectCommand Command;
1347 Записывает в Command.Type значение Type
1348 Записывает в Command.Target значение Target
1349 Записывает в Command.NewObject значение NewObject
1350 Записывает в Command.CoreProvider значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
1351 Вызывает ICommonQueryContext::PushCommand(MoveTemp(Command))
```

<a id="sym-233693"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1353 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::SetUnresolvedParent(RowHandle Target,FMapKey ParentId,FName MappingDomain)
```

AST · строки 1353–1359

```
1355 Если (HierarchyAccessInterface)
1357   Вызывает HierarchyAccessInterface->SetUnresolvedParent(*static_cast<IDirectQueryContext*>(this), Target, ParentId, MappingDomain)
```

<a id="sym-233694"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1360 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::GetParentRow(RowHandle Target) const
```

AST · строки 1360–1360

```
1360 Возвращает HierarchyAccessInterface ? HierarchyAccessInterface->GetParentRow(*static_cast<const IDirectQueryContext*>(this), Target) : InvalidRowHandle
```

<a id="sym-233695"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::PushCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1361 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::PushCommand(void (* CommandFunction)(void *),void * InCommandData)
```

Возвращает результат Implementation.PushCommand с аргументами CommandFunction, InCommandData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1361–1361

```
1361 Возвращает Implementation.PushCommand(CommandFunction, InCommandData)
```

<a id="sym-233696"></a>

## UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::EmplaceObjectInScratch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1364 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassDirectContextForwarder::EmplaceObjectInScratch(const FEmplaceObjectParams & Params)
```

Возвращает результат Implementation.EmplaceObjectInScratch с аргументами Params.ObjectSize, Params.Alignment, Params.Construct, Params.Destroy, Params.SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1364

```
1364 Возвращает Implementation.EmplaceObjectInScratch(Params.ObjectSize, Params.Alignment, Params.Construct, Params.Destroy, Params.SourceObject)
```

<a id="sym-233697"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::FMassSubqueryContextForwarder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1379 · function

```
UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::FMassSubqueryContextForwarder(FMassExecutionContext & InContext,FEnvironment & InEnvironment,FQueryDescription & Description)
```

AST · строки 1379–1385

```
1380 Инициализирует — : FMassSubqueryContextForwarderBase(InEnvironment, InContext) , Implementation(InContext, InEnvironment, Description.bShouldBatchModifications)
1383 Объявляет — FHierarchyHandle Handle = InEnvironment.GetHierarchyRegistrar().FindHierarchyByName(Description.Hierarchy);
1384 Записывает в Implementation.HierarchyAccessInterface значение InEnvironment.GetHierarchyRegistrar().GetAccessInterface(Handle)
```

<a id="sym-233698"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::~FMassSubqueryContextForwarder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1387 · prototype

```
UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::~FMassSubqueryContextForwarder()
```

Явное объявление · строки 1387–1387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233699"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetHierarchyAccessInterface

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1388 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetHierarchyAccessInterface(const FTedsHierarchyAccessInterface * InHierarchyAccessInterface)
```

Выполняет присваивание Implementation.HierarchyAccessInterface из InHierarchyAccessInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1388–1391

```
1390 Записывает в Implementation.HierarchyAccessInterface значение InHierarchyAccessInterface
```

<a id="sym-233700"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetRowCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1392 · function

```
uint32 UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetRowCount() const
```

Возвращает результат Implementation.GetRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1392

```
1392 Возвращает Implementation.GetRowCount()
```

<a id="sym-233701"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetRowHandles

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1393 · function

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetRowHandles() const
```

Возвращает результат Implementation.GetRowHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1393

```
1393 Возвращает Implementation.GetRowHandles()
```

<a id="sym-233702"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1394 · function

```
const void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.GetColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1394–1394

```
1394 Возвращает Implementation.GetColumn(ColumnType)
```

<a id="sym-233703"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetMutableColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1395 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetMutableColumn(const UScriptStruct * ColumnType)
```

Возвращает результат Implementation.GetMutableColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1395–1395

```
1395 Возвращает Implementation.GetMutableColumn(ColumnType)
```

<a id="sym-233704"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1396 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Возвращает результат Implementation.GetColumns с аргументами RetrievedAddresses, ColumnTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1396

```
1396 Возвращает Implementation.GetColumns(RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-233705"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetColumnsUnguarded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1397 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

Возвращает результат Implementation.GetColumnsUnguarded с аргументами TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1397–1397

```
1397 Возвращает Implementation.GetColumnsUnguarded(TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-233706"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1398 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::HasColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.HasColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1398–1398

```
1398 Возвращает Implementation.HasColumn(ColumnType)
```

<a id="sym-233707"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1399 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.HasColumn с аргументами Row, ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1399–1399

```
1399 Возвращает Implementation.HasColumn(Row, ColumnType)
```

<a id="sym-233708"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetUpdateCycleId

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1400 · function

```
uint64 UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetUpdateCycleId() const
```

Возвращает результат Implementation.GetUpdateCycleId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1400

```
1400 Возвращает Implementation.GetUpdateCycleId()
```

<a id="sym-233709"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1401 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::IsRowAvailable(RowHandle Row) const
```

Возвращает результат Implementation.IsRowAvailable с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1401–1401

```
1401 Возвращает Implementation.IsRowAvailable(Row)
```

<a id="sym-233710"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1402 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::IsRowAssigned(RowHandle Row) const
```

Возвращает результат Implementation.IsRowAssigned с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1402

```
1402 Возвращает Implementation.IsRowAssigned(Row)
```

<a id="sym-233711"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1403 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::ActivateQueries(FName ActivationName)
```

Возвращает результат Implementation.ActivateQueries с аргументами ActivationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1403

```
1403 Возвращает Implementation.ActivateQueries(ActivationName)
```

<a id="sym-233712"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1404 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddRow(TableHandle Table)
```

Возвращает результат Implementation.AddRow с аргументами Table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1404–1404

```
1404 Возвращает Implementation.AddRow(Table)
```

<a id="sym-233713"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1405 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveRow(RowHandle Row)
```

Возвращает результат Implementation.RemoveRow с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1405

```
1405 Возвращает Implementation.RemoveRow(Row)
```

<a id="sym-233714"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1406 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveRows(TConstArrayView<RowHandle> Rows)
```

Возвращает результат Implementation.RemoveRows с аргументами Rows. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1406

```
1406 Возвращает Implementation.RemoveRows(Rows)
```

<a id="sym-233715"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1407 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Возвращает результат Implementation.AddColumns с аргументами Row, ColumnTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1407–1407

```
1407 Возвращает Implementation.AddColumns(Row, ColumnTypes)
```

<a id="sym-233716"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1408 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Возвращает результат Implementation.AddColumns с аргументами Rows, ColumnTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1408

```
1408 Возвращает Implementation.AddColumns(Rows, ColumnTypes)
```

<a id="sym-233717"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1409 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<UE::Editor::DataStorage::FDynamicColumnDescription> DynamicColumnDescriptions)
```

Передаёт управление Implementation.AddColumns с аргументами Rows, DynamicColumnDescriptions. Сам вызов записан как отдельная инструкция.

AST · строки 1409–1409

```
1409 Вызывает Implementation.AddColumns(Rows, DynamicColumnDescriptions)
```

<a id="sym-233718"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1410 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ColumnType)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1410–1410

```
1410 Возвращает Implementation.AddColumnUninitialized(Row, ColumnType)
```

<a id="sym-233719"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1411 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ObjectType,ObjectCopyOrMove Relocator)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, ObjectType, Relocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1411–1411

```
1411 Возвращает Implementation.AddColumnUninitialized(Row, ObjectType, Relocator)
```

<a id="sym-233720"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1412 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized(RowHandle Row,const UE::Editor::DataStorage::FDynamicColumnDescription & DynamicColumnDescription)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, DynamicColumnDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1412–1412

```
1412 Возвращает Implementation.AddColumnUninitialized(Row, DynamicColumnDescription)
```

<a id="sym-233721"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1413 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::AddColumnUninitialized(RowHandle Row,const UE::Editor::DataStorage::FDynamicColumnDescription & DynamicColumnDescription,ObjectCopyOrMove Relocator)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, DynamicColumnDescription, Relocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1413–1413

```
1413 Возвращает Implementation.AddColumnUninitialized(Row, DynamicColumnDescription, Relocator)
```

<a id="sym-233722"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1414 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление Implementation.RemoveColumns с аргументами Row, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 1414–1414

```
1414 Вызывает Implementation.RemoveColumns(Row, ColumnTypes)
```

<a id="sym-233723"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1415 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::RemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление Implementation.RemoveColumns с аргументами Rows, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 1415–1415

```
1415 Вызывает Implementation.RemoveColumns(Rows, ColumnTypes)
```

<a id="sym-233724"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetDeltaTimeSeconds

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1416 · function

```
float UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetDeltaTimeSeconds() const
```

Возвращает результат Implementation.GetDeltaTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1416–1416

```
1416 Возвращает Implementation.GetDeltaTimeSeconds()
```

<a id="sym-233725"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1417 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetParentRow(RowHandle Target,RowHandle Parent)
```

AST · строки 1417–1417

```
1417 Вызывает Implementation.SetParent(*static_cast<ISubqueryContext*>(this), Target, Parent)
```

<a id="sym-233726"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1418 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetRelation(RelationTypeHandle Type,RowHandle Target,RowHandle NewObject)
```

AST · строки 1418–1426

```
1420 Объявляет — FSetRelationObjectCommand Command;
1421 Записывает в Command.Type значение Type
1422 Записывает в Command.Target значение Target
1423 Записывает в Command.NewObject значение NewObject
1424 Записывает в Command.CoreProvider значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
1425 Вызывает ICommonQueryContext::PushCommand(MoveTemp(Command))
```

<a id="sym-233727"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1427 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::SetUnresolvedParent(RowHandle Target,FMapKey ParentId,FName MappingDomain)
```

AST · строки 1427–1427

```
1427 Вызывает Implementation.SetUnresolvedParent(*static_cast<ISubqueryContext*>(this), Target, ParentId, MappingDomain)
```

<a id="sym-233728"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1428 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::GetParentRow(RowHandle Target) const
```

AST · строки 1428–1428

```
1428 Возвращает Implementation.GetParent(*static_cast<const ISubqueryContext*>(this), Target)
```

<a id="sym-233729"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::PushCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1429 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::PushCommand(void (* CommandFunction)(void *),void * CommandData)
```

Возвращает результат Implementation.PushCommand с аргументами CommandFunction, CommandData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1429–1429

```
1429 Возвращает Implementation.PushCommand(CommandFunction, CommandData)
```

<a id="sym-233730"></a>

## UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::EmplaceObjectInScratch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1431 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassSubqueryContextForwarder::EmplaceObjectInScratch(const FEmplaceObjectParams & Params)
```

Возвращает результат Implementation.EmplaceObjectInScratch с аргументами Params.ObjectSize, Params.Alignment, Params.Construct, Params.Destroy, Params.SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1431

```
1431 Возвращает Implementation.EmplaceObjectInScratch(Params.ObjectSize, Params.Alignment, Params.Construct, Params.Destroy, Params.SourceObject)
```

<a id="sym-233731"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::FMassQueryContextImplementation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1438 · function

```
UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::FMassQueryContextImplementation(FQueryDescription & InQueryDescription,FMassExecutionContext & InContext,FExtendedQueryStore & InQueryStore,FEnvironment & InEnvironment)
```

AST · строки 1438–1449

```
1443 Инициализирует — : FMassWithEnvironmentContextCommon(InContext, InEnvironment, InQueryDescription.bShouldBatchModifications) , QueryDescription(InQueryDescription) , QueryStore(InQueryStore)
1447 Объявляет — FHierarchyHandle Handle = InEnvironment.GetHierarchyRegistrar().FindHierarchyByName(InQueryDescription.Hierarchy);
1448 Записывает в HierarchyAccessInterface значение InEnvironment.GetHierarchyRegistrar().GetAccessInterface(Handle)
```

<a id="sym-233732"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::~FMassQueryContextImplementation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1451 · prototype

```
UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::~FMassQueryContextImplementation()
```

Явное объявление · строки 1451–1451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233733"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetMutableDependency

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1453 · function

```
UObject * UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetMutableDependency(const UClass * DependencyClass)
```

AST · строки 1453–1456

```
1455 Возвращает Context.GetMutableSubsystem<USubsystem>(const_cast<UClass*>(DependencyClass))
```

<a id="sym-233734"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetDependency

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1458 · function

```
const UObject * UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetDependency(const UClass * DependencyClass)
```

AST · строки 1458–1461

```
1460 Возвращает Context.GetSubsystem<USubsystem>(const_cast<UClass*>(DependencyClass))
```

<a id="sym-233735"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetDependencies

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1463 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetDependencies(TArrayView<UObject * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UClass>> SubsystemTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

AST · строки 1463–1470

```
1466 Вызывает checkf(RetrievedAddresses.Num() == SubsystemTypes.Num(), TEXT("Unable to retrieve a batch of subsystem as the number of addresses " "doesn't match the number of requested subsystem types."))
1469 Вызывает GetDependenciesUnguarded(RetrievedAddresses.Num(), RetrievedAddresses.GetData(), SubsystemTypes.GetData(), AccessTypes.GetData())
```

<a id="sym-233736"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetDependenciesUnguarded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1472 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::GetDependenciesUnguarded(int32 SubsystemCount,UObject ** RetrievedAddresses,const TWeakObjectPtr<const UClass> * DependencyTypes,const EQueryAccessType * AccessTypes)
```

AST · строки 1472–1486

```
1475 Цикл — for (int32 Index = 0; Index < SubsystemCount; ++Index)
1477   Вызывает checkf(DependencyTypes->IsValid(), TEXT("Attempting to retrieve a subsystem that's no longer valid."))
1478   Записывает в *RetrievedAddresses значение *AccessTypes == EQueryAccessType::ReadWrite ? Context.GetMutableSubsystem<USubsystem>(const_cast<UClass*>(DependencyTypes->Get())) : const_cast<USubsystem*>(Context.GetSubsystem<USubsystem>(const_cast<UClass*>(DependencyTypes->Get())))
1482   Операция — ++RetrievedAddresses
1483   Операция — ++DependencyTypes
1484   Операция — ++AccessTypes
```

<a id="sym-233737"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::LookupMappedRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1488 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::LookupMappedRow(const FName & Domain,const FMapKeyView & Key) const
```

AST · строки 1488–1494

```
1490 Объявляет — EGlobalLockScope Scope = FGlobalLock::GetLockStatus(EGlobalLockScope::Internal) == EGlobalLockStatus::Unlocked ? EGlobalLockScope::Public // There's no internal lock so use a public lock instead. : EGlobalLockScope::Internal;
1493 Возвращает Environment.GetMappingTable().Lookup(Scope, Domain, Key)
```

<a id="sym-233738"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1496 · function

```
UE::Editor::DataStorage::FQueryResult UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunQuery(QueryHandle Query)
```

AST · строки 1496–1501

```
1498 Объявляет — const FExtendedQueryStore::Handle Handle(Query);
1500 Возвращает QueryStore.RunQuery(Context.GetEntityManagerChecked(), Handle)
```

<a id="sym-233739"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunSubquery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1503 · function

```
UE::Editor::DataStorage::FQueryResult UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunSubquery(int32 SubqueryIndex)
```

AST · строки 1503–1508

```
1505 Возвращает SubqueryIndex < QueryDescription.Subqueries.Num() ? RunQuery(QueryDescription.Subqueries[SubqueryIndex]) : UE::Editor::DataStorage::FQueryResult{}
```

<a id="sym-233740"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunSubquery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1510 · function

```
UE::Editor::DataStorage::FQueryResult UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunSubquery(int32 SubqueryIndex,UE::Editor::DataStorage::SubqueryCallbackRef Callback)
```

AST · строки 1510–1522

```
1512 Если (SubqueryIndex < QueryDescription.Subqueries.Num())
1514   Объявляет — const QueryHandle SubqueryHandle = QueryDescription.Subqueries[SubqueryIndex];
1515   Объявляет — const FExtendedQueryStore::Handle StorageHandle(SubqueryHandle);
1516   Возвращает QueryStore.RunQuery(Context.GetEntityManagerChecked(), Environment, Context, StorageHandle, Callback)
1518 Иначе
1520   Возвращает UE::Editor::DataStorage::FQueryResult{}
```

<a id="sym-233741"></a>

## UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunSubquery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1524 · function

```
UE::Editor::DataStorage::FQueryResult UE::Editor::DataStorage::Processors::Private::FMassQueryContextImplementation::RunSubquery(int32 SubqueryIndex,RowHandle Row,UE::Editor::DataStorage::SubqueryCallbackRef Callback)
```

AST · строки 1524–1537

```
1527 Если (SubqueryIndex < QueryDescription.Subqueries.Num())
1529   Объявляет — const QueryHandle SubqueryHandle = QueryDescription.Subqueries[SubqueryIndex];
1530   Объявляет — const FExtendedQueryStore::Handle StorageHandle(SubqueryHandle);
1531   Возвращает QueryStore.RunQuery(Context.GetEntityManagerChecked(), Environment, Context, StorageHandle, Row, Callback)
1533 Иначе
1535   Возвращает UE::Editor::DataStorage::FQueryResult{}
```

<a id="sym-233742"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::FMassContextForwarder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1550 · function

```
UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::FMassContextForwarder(FQueryDescription & InQueryDescription,FMassExecutionContext & InContext,FExtendedQueryStore & InQueryStore,FEnvironment & InEnvironment)
```

AST · строки 1550–1558

```
1555 Инициализирует — : FMassContextForwarderBase(InEnvironment, InContext) , Implementation(InQueryDescription, InContext, InQueryStore, InEnvironment)
1557 Пустое тело функции.
```

<a id="sym-233743"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetRowCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1560 · function

```
uint32 UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetRowCount() const
```

Возвращает результат Implementation.GetRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1560–1560

```
1560 Возвращает Implementation.GetRowCount()
```

<a id="sym-233744"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetRowHandles

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1561 · function

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetRowHandles() const
```

Возвращает результат Implementation.GetRowHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1561–1561

```
1561 Возвращает Implementation.GetRowHandles()
```

<a id="sym-233745"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1562 · function

```
const void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.GetColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1562–1562

```
1562 Возвращает Implementation.GetColumn(ColumnType)
```

<a id="sym-233746"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetMutableColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1563 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetMutableColumn(const UScriptStruct * ColumnType)
```

Возвращает результат Implementation.GetMutableColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1563

```
1563 Возвращает Implementation.GetMutableColumn(ColumnType)
```

<a id="sym-233747"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1564 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Возвращает результат Implementation.GetColumns с аргументами RetrievedAddresses, ColumnTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1564–1564

```
1564 Возвращает Implementation.GetColumns(RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-233748"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetColumnsUnguarded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1565 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

Возвращает результат Implementation.GetColumnsUnguarded с аргументами TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1565–1565

```
1565 Возвращает Implementation.GetColumnsUnguarded(TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-233749"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1566 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::HasColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.HasColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1566–1566

```
1566 Возвращает Implementation.HasColumn(ColumnType)
```

<a id="sym-233750"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1567 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

Возвращает результат Implementation.HasColumn с аргументами Row, ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1567–1567

```
1567 Возвращает Implementation.HasColumn(Row, ColumnType)
```

<a id="sym-233751"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetUpdateCycleId

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1568 · function

```
uint64 UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetUpdateCycleId() const
```

Возвращает результат Implementation.GetUpdateCycleId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1568–1568

```
1568 Возвращает Implementation.GetUpdateCycleId()
```

<a id="sym-233752"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1569 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::IsRowAvailable(RowHandle Row) const
```

Возвращает результат Implementation.IsRowAvailable с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1569–1569

```
1569 Возвращает Implementation.IsRowAvailable(Row)
```

<a id="sym-233753"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1570 · function

```
bool UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::IsRowAssigned(RowHandle Row) const
```

Возвращает результат Implementation.IsRowAssigned с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1570

```
1570 Возвращает Implementation.IsRowAssigned(Row)
```

<a id="sym-233754"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1571 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::ActivateQueries(FName ActivationName)
```

Возвращает результат Implementation.ActivateQueries с аргументами ActivationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1571–1571

```
1571 Возвращает Implementation.ActivateQueries(ActivationName)
```

<a id="sym-233755"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1572 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddRow(TableHandle Table)
```

Возвращает результат Implementation.AddRow с аргументами Table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1572–1572

```
1572 Возвращает Implementation.AddRow(Table)
```

<a id="sym-233756"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1573 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveRow(RowHandle Row)
```

Возвращает результат Implementation.RemoveRow с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1573–1573

```
1573 Возвращает Implementation.RemoveRow(Row)
```

<a id="sym-233757"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1574 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveRows(TConstArrayView<RowHandle> Rows)
```

Возвращает результат Implementation.RemoveRows с аргументами Rows. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1574–1574

```
1574 Возвращает Implementation.RemoveRows(Rows)
```

<a id="sym-233758"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1575 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Возвращает результат Implementation.AddColumns с аргументами Row, ColumnTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1575–1575

```
1575 Возвращает Implementation.AddColumns(Row, ColumnTypes)
```

<a id="sym-233759"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1576 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Возвращает результат Implementation.AddColumns с аргументами Rows, ColumnTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1576–1576

```
1576 Возвращает Implementation.AddColumns(Rows, ColumnTypes)
```

<a id="sym-233760"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1577 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<UE::Editor::DataStorage::FDynamicColumnDescription> DynamicColumnDescriptions)
```

Возвращает результат Implementation.AddColumns с аргументами Rows, DynamicColumnDescriptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1577–1577

```
1577 Возвращает Implementation.AddColumns(Rows, DynamicColumnDescriptions)
```

<a id="sym-233761"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1578 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ColumnType)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1578

```
1578 Возвращает Implementation.AddColumnUninitialized(Row, ColumnType)
```

<a id="sym-233762"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1579 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ObjectType,ObjectCopyOrMove Relocator)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, ObjectType, Relocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1579–1579

```
1579 Возвращает Implementation.AddColumnUninitialized(Row, ObjectType, Relocator)
```

<a id="sym-233763"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1580 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized(RowHandle Row,const FDynamicColumnDescription & DynamicColumnDescription,ObjectCopyOrMove Relocator)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, DynamicColumnDescription, Relocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1580–1580

```
1580 Возвращает Implementation.AddColumnUninitialized(Row, DynamicColumnDescription, Relocator)
```

<a id="sym-233764"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1581 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::AddColumnUninitialized(RowHandle Row,const FDynamicColumnDescription & DynamicColumnDescription)
```

Возвращает результат Implementation.AddColumnUninitialized с аргументами Row, DynamicColumnDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1581–1581

```
1581 Возвращает Implementation.AddColumnUninitialized(Row, DynamicColumnDescription)
```

<a id="sym-233765"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1582 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление Implementation.RemoveColumns с аргументами Row, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 1582–1582

```
1582 Вызывает Implementation.RemoveColumns(Row, ColumnTypes)
```

<a id="sym-233766"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1583 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление Implementation.RemoveColumns с аргументами Rows, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 1583–1583

```
1583 Вызывает Implementation.RemoveColumns(Rows, ColumnTypes)
```

<a id="sym-233767"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetDeltaTimeSeconds

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1584 · function

```
float UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetDeltaTimeSeconds() const
```

Возвращает результат Implementation.GetDeltaTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1584

```
1584 Возвращает Implementation.GetDeltaTimeSeconds()
```

<a id="sym-233768"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1585 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetParentRow(RowHandle Target,RowHandle Parent)
```

AST · строки 1585–1585

```
1585 Вызывает Implementation.SetParent(*static_cast<IQueryContext*>(this), Target, Parent)
```

<a id="sym-233769"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1586 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetRelation(RelationTypeHandle Type,RowHandle Target,RowHandle NewObject)
```

AST · строки 1586–1594

```
1588 Объявляет — FSetRelationObjectCommand Command;
1589 Записывает в Command.Type значение Type
1590 Записывает в Command.Target значение Target
1591 Записывает в Command.NewObject значение NewObject
1592 Записывает в Command.CoreProvider значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
1593 Вызывает ICommonQueryContext::PushCommand(MoveTemp(Command))
```

<a id="sym-233770"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1595 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetUnresolvedParent(RowHandle Target,FMapKey ParentId,FName MappingDomain)
```

AST · строки 1595–1595

```
1595 Вызывает Implementation.SetUnresolvedParent(*static_cast<IQueryContext*>(this), Target, ParentId, MappingDomain)
```

<a id="sym-233771"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1596 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetParentRow(RowHandle Target) const
```

AST · строки 1596–1596

```
1596 Возвращает Implementation.GetParent(*static_cast<const IQueryContext*>(this), Target)
```

<a id="sym-233772"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::PushCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1597 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::PushCommand(void (* CommandFunction)(void *),void * Context)
```

Возвращает результат Implementation.PushCommand с аргументами CommandFunction, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1597–1597

```
1597 Возвращает Implementation.PushCommand(CommandFunction, Context)
```

<a id="sym-233773"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetDependency

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1598 · function

```
const UObject * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetDependency(const UClass * DependencyClass)
```

Возвращает результат Implementation.GetDependency с аргументами DependencyClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1598–1598

```
1598 Возвращает Implementation.GetDependency(DependencyClass)
```

<a id="sym-233774"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetMutableDependency

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1599 · function

```
UObject * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetMutableDependency(const UClass * DependencyClass)
```

Возвращает результат Implementation.GetMutableDependency с аргументами DependencyClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1599–1599

```
1599 Возвращает Implementation.GetMutableDependency(DependencyClass)
```

<a id="sym-233775"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetDependencies

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1600 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::GetDependencies(TArrayView<UObject * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UClass>> DependencyTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Возвращает результат Implementation.GetDependencies с аргументами RetrievedAddresses, DependencyTypes, AccessTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1600–1600

```
1600 Возвращает Implementation.GetDependencies(RetrievedAddresses, DependencyTypes, AccessTypes)
```

<a id="sym-233776"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::LookupMappedRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1601 · function

```
RowHandle UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::LookupMappedRow(const FName & Domain,const FMapKeyView & Index) const
```

Возвращает результат Implementation.LookupMappedRow с аргументами Domain, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1601–1601

```
1601 Возвращает Implementation.LookupMappedRow(Domain, Index)
```

<a id="sym-233777"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1602 · function

```
FQueryResult UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunQuery(QueryHandle Query)
```

Возвращает результат Implementation.RunQuery с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1602

```
1602 Возвращает Implementation.RunQuery(Query)
```

<a id="sym-233778"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunSubquery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1603 · function

```
FQueryResult UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunSubquery(int32 SubqueryIndex)
```

Возвращает результат Implementation.RunSubquery с аргументами SubqueryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1603

```
1603 Возвращает Implementation.RunSubquery(SubqueryIndex)
```

<a id="sym-233779"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunSubquery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1604 · function

```
FQueryResult UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunSubquery(int32 SubqueryIndex,UE::Editor::DataStorage::SubqueryCallbackRef Callback)
```

Возвращает результат Implementation.RunSubquery с аргументами SubqueryIndex, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1604–1604

```
1604 Возвращает Implementation.RunSubquery(SubqueryIndex, Callback)
```

<a id="sym-233780"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunSubquery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1605 · function

```
FQueryResult UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::RunSubquery(int32 SubqueryIndex,RowHandle Row,UE::Editor::DataStorage::SubqueryCallbackRef Callback)
```

Возвращает результат Implementation.RunSubquery с аргументами SubqueryIndex, Row, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1605–1605

```
1605 Возвращает Implementation.RunSubquery(SubqueryIndex, Row, Callback)
```

<a id="sym-233781"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1607 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::SetSubRange(int32 InStart,int32 InLength)
```

Передаёт управление Implementation.SetSubRange с аргументами InStart, InLength. Сам вызов записан как отдельная инструкция.

AST · строки 1607–1607

```
1607 Вызывает Implementation.SetSubRange(InStart, InLength)
```

<a id="sym-233782"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::ClearSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1608 · function

```
void UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::ClearSubRange()
```

Передаёт управление Implementation.ClearSubRange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1608–1608

```
1608 Вызывает Implementation.ClearSubRange()
```

<a id="sym-233783"></a>

## UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::EmplaceObjectInScratch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1611 · function

```
void * UE::Editor::DataStorage::Processors::Private::FMassContextForwarder::EmplaceObjectInScratch(const FEmplaceObjectParams & Params)
```

Возвращает результат Implementation.EmplaceObjectInScratch с аргументами Params.ObjectSize, Params.Alignment, Params.Construct, Params.Destroy, Params.SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1611–1611

```
1611 Возвращает Implementation.EmplaceObjectInScratch(Params.ObjectSize, Params.Alignment, Params.Construct, Params.Destroy, Params.SourceObject)
```

<a id="sym-233784"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::FPhasePreOrPostAmbleExecutor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1621 · function

```
UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::FPhasePreOrPostAmbleExecutor(FMassEntityManager & EntityManager,float DeltaTime)
```

AST · строки 1621–1625

```
1622 Инициализирует — : Context(EntityManager, DeltaTime)
1624 Вызывает Context.SetDeferredCommandBuffer(MakeShared<FMassCommandBuffer>())
```

<a id="sym-233785"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::~FPhasePreOrPostAmbleExecutor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1627 · function

```
UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::~FPhasePreOrPostAmbleExecutor()
```

Передаёт управление Context.FlushDeferred без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1627–1630

```
1629 Вызывает Context.FlushDeferred()
```

<a id="sym-233786"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::ExecuteQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1632 · function

```
void UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::ExecuteQuery(FQueryDescription & Description,FExtendedQueryStore & QueryStore,FEnvironment & Environment,FMassEntityQuery & NativeQuery,QueryCallbackRef Callback)
```

AST · строки 1632–1652

```
1639 Если (Description.Callback.Active)
1641   Вызывает NativeQuery.ForEachEntityChunk(Context, [&Callback, &QueryStore, &Environment, &Description](FMassExecutionContext& ExecutionContext) { if (FTypedElementQueryProcessorData::PrepareCachedDependenciesOnQuery(Description, ExecutionContext)) { Processors::Private::FMassContextForwarder QueryContext(Description, ExecutionContext, QueryStore, Environment); Callback(Description, QueryContext); } } )
```

<a id="sym-233787"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::ExecuteQuery::__anon3a971aab0f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1643 · function

```
UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::ExecuteQuery::__anon3a971aab0f02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 1643–1649

```
1642 Захват лямбды — [&Callback, &QueryStore, &Environment, &Description]
1644 Если (FTypedElementQueryProcessorData::PrepareCachedDependenciesOnQuery(Description, ExecutionContext))
1646   Объявляет — Processors::Private::FMassContextForwarder QueryContext(Description, ExecutionContext, QueryStore, Environment);
1647   Вызывает Callback(Description, QueryContext)
```

<a id="sym-233788"></a>

## FTypedElementQueryProcessorData::FTypedElementQueryProcessorData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1659 · function

```
FTypedElementQueryProcessorData::FTypedElementQueryProcessorData(UMassProcessor & Owner)
```

AST · строки 1659–1662

```
1660 Инициализирует — : NativeQuery(Owner)
1661 Пустое тело функции.
```

<a id="sym-233789"></a>

## FTypedElementQueryProcessorData::CommonQueryConfiguration

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1664 · function

```
bool FTypedElementQueryProcessorData::CommonQueryConfiguration(UMassProcessor & InOwner,UE::Editor::DataStorage::FExtendedQuery & InQuery,UE::Editor::DataStorage::FExtendedQueryStore::Handle InQueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & InQueryStore,UE::Editor::DataStorage::FEnvironment & InEnvironment,TArrayView<FMassEntityQuery> Subqueries)
```

AST · строки 1664–1708

```
1672 Объявляет — using namespace UE::Editor::DataStorage;
1674 Записывает в ParentQuery значение InQueryHandle
1675 Записывает в QueryStore значение &InQueryStore
1676 Записывает в Environment значение &InEnvironment
1678 Если (ensureMsgf(InQuery.Description.Subqueries.Num() <= Subqueries.Num(), TEXT("Provided query has too many (%i) subqueries."), InQuery.Description.Subqueries.Num()))
1681   Объявляет — bool Result = true;
1682   Объявляет — int32 CurrentSubqueryIndex = 0;
1683   Перебор — for (QueryHandle SubqueryHandle : InQuery.Description.Subqueries)
1685     Объявляет — const FExtendedQueryStore::Handle SubqueryStoreHandle(SubqueryHandle);
1686     Если (const FExtendedQuery* Subquery = InQueryStore.Get(SubqueryStoreHandle))
1688       Если (ensureMsgf(Subquery->NativeQuery.CheckValidity(), TEXT("Provided subquery isn't valid. This can be because it couldn't be " "constructed properly or because it's been bound to a callback.")))
1691         Записывает в Subqueries[CurrentSubqueryIndex] значение Subquery->NativeQuery
1692         Вызывает Subqueries[CurrentSubqueryIndex].RegisterWithProcessor(InOwner)
1693         Операция — ++CurrentSubqueryIndex
1695       Иначе
1697         Записывает в Result значение false
1700     Иначе
1702       Записывает в Result значение false
1705   Возвращает Result
1707 Возвращает false
```

<a id="sym-233790"></a>

## FTypedElementQueryProcessorData::MapToMassProcessingPhase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1710 · function

```
EMassProcessingPhase FTypedElementQueryProcessorData::MapToMassProcessingPhase(UE::Editor::DataStorage::EQueryTickPhase Phase)
```

AST · строки 1710–1728

```
1712 Объявляет — using namespace UE::Editor::DataStorage;
1714 Выбор ветви — switch(Phase)
1716   Ветка EQueryTickPhase::PrePhysics
1717     Возвращает EMassProcessingPhase::PrePhysics
1718   Ветка EQueryTickPhase::DuringPhysics
1719     Возвращает EMassProcessingPhase::DuringPhysics
1720   Ветка EQueryTickPhase::PostPhysics
1721     Возвращает EMassProcessingPhase::PostPhysics
1722   Ветка EQueryTickPhase::FrameEnd
1723     Возвращает EMassProcessingPhase::FrameEnd
1724   Ветка default
1725     Вызывает checkf(false, TEXT("Query tick phase '%i' is unsupported."), static_cast<int>(Phase))
1726     Возвращает EMassProcessingPhase::MAX
1727 Операция — ;
```

<a id="sym-233791"></a>

## FTypedElementQueryProcessorData::GetProcessorName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1730 · function

```
FString FTypedElementQueryProcessorData::GetProcessorName() const
```

AST · строки 1730–1742

```
1732 Объявляет — using namespace UE::Editor::DataStorage;
1734 Если (const FExtendedQuery* StoredQuery = QueryStore ? QueryStore->Get(ParentQuery) : nullptr)
1736   Возвращает StoredQuery->Description.Callback.Name.ToString()
1738 Иначе
1740   Возвращает TEXT("<unnamed>")
```

<a id="sym-233792"></a>

## FTypedElementQueryProcessorData::DebugOutputDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1744 · function

```
void FTypedElementQueryProcessorData::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 1744–1807

```
1746 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1747   Объявляет — using namespace UE::Editor::DataStorage;
1749   Если (const FExtendedQuery* StoredQuery = QueryStore ? QueryStore->Get(ParentQuery) : nullptr)
1751     Объявляет — const FQueryDescription& Description = StoredQuery->Description;
1752     Объявляет — const FQueryDescription::FCallbackData& Callback = Description.Callback;
1754     Если (!Callback.Group.IsNone())
1756       Вызывает Ar.Logf(TEXT("\n%*sGroup: %s"), Indent, TEXT(""), *Callback.Group.ToString())
1758     Если (!Callback.BeforeGroups.IsEmpty())
1760       Вызывает Ar.Logf(TEXT("\n%*sBefore:"), Indent, TEXT(""))
1761       Объявляет — int32 Index = 0;
1762       Перебор — for (FName BeforeName : Callback.BeforeGroups)
1764         Вызывает Ar.Logf(TEXT("\n%*s[%i] %s"), Indent + 4, TEXT(""), Index++, *BeforeName.ToString())
1767     Если (!Callback.AfterGroups.IsEmpty())
1769       Вызывает Ar.Logf(TEXT("\n%*sAfter:"), Indent, TEXT(""))
1770       Объявляет — int32 Index = 0;
1771       Перебор — for (FName AfterName : Callback.AfterGroups)
1773         Вызывает Ar.Logf(TEXT("\n%*s[%i] %s"), Indent + 4, TEXT(""), Index++, *AfterName.ToString())
1777     Если (!Callback.ActivationName.IsNone())
1779       Вызывает Ar.Logf(TEXT("\n%*sActivatable: %s"), Indent, TEXT(""), *Callback.ActivationName.ToString())
1782     Если (Callback.MonitoredType)
1784       Вызывает Ar.Logf(TEXT("\n%*sMonitored type: %s"), Indent, TEXT(""), *Callback.MonitoredType->GetName())
1787     Выбор ветви — switch (Callback.ExecutionMode)
1789       Ветка EExecutionMode::Default
1790         Вызывает Ar.Logf(TEXT("\n%*sExecution mode: Default"), Indent, TEXT(""))
1791         Выходит из ближайшего цикла или switch — break;
1792       Ветка EExecutionMode::GameThread
1793         Вызывает Ar.Logf(TEXT("\n%*sExecution mode: Game Thread"), Indent, TEXT(""))
1794         Выходит из ближайшего цикла или switch — break;
1795       Ветка EExecutionMode::Threaded
1796         Вызывает Ar.Logf(TEXT("\n%*sExecution mode: Threaded"), Indent, TEXT(""))
1797         Выходит из ближайшего цикла или switch — break;
1798       Ветка EExecutionMode::ThreadedChunks
1799         Вызывает Ar.Logf(TEXT("\n%*sExecution mode: Threaded Chunks"), Indent, TEXT(""))
1800         Выходит из ближайшего цикла или switch — break;
1801       Ветка default
1802         Вызывает Ar.Logf(TEXT("\n%*sExecution mode: <Unknown option>"), Indent, TEXT(""))
1803         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-233793"></a>

## FTypedElementQueryProcessorData::PrepareCachedDependenciesOnQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1809 · function

```
bool FTypedElementQueryProcessorData::PrepareCachedDependenciesOnQuery(UE::Editor::DataStorage::FQueryDescription & Description,FMassExecutionContext & Context)
```

AST · строки 1809–1842

```
1812 Объявляет — using namespace UE::Editor::DataStorage;
1814 Объявляет — const int32 DependencyCount = Description.DependencyTypes.Num();
1815 Объявляет — const TWeakObjectPtr<const UClass>* Types = Description.DependencyTypes.GetData();
1816 Объявляет — const EQueryDependencyFlags* Flags = Description.DependencyFlags.GetData();
1817 Объявляет — TWeakObjectPtr<UObject>* Caches = Description.CachedDependencies.GetData();
1819 Цикл — for (int32 Index = 0; Index < DependencyCount; ++Index)
1821   Вызывает checkf(Types->IsValid(), TEXT("Attempting to retrieve a dependency type that's no longer available."))
1823   Если (EnumHasAnyFlags(*Flags, EQueryDependencyFlags::AlwaysRefresh) || !Caches->IsValid())
1825     Записывает в *Caches значение EnumHasAnyFlags(*Flags, EQueryDependencyFlags::ReadOnly) ? const_cast<USubsystem*>(Context.GetSubsystem<USubsystem>(const_cast<UClass*>(Types->Get()))) : Context.GetMutableSubsystem<USubsystem>(const_cast<UClass*>(Types->Get()))
1828     Если (*Caches != nullptr)
1830       Операция — ++Types
1831       Операция — ++Flags
1832       Операция — ++Caches
1834     Иначе
1836       Вызывает checkf(false, TEXT("Unable to retrieve instance of dependency '%s'."), *((*Types)->GetName()))
1837       Возвращает false
1841 Возвращает true
```

<a id="sym-233794"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1844 · function

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::DirectQueryCallbackRef & Callback,UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,UE::Editor::DataStorage::EDirectQueryExecutionFlags ExecutionFlags)
```

AST · строки 1844–1910

```
1852 Объявляет — using namespace UE::Editor::DataStorage;
1854 Объявляет — FQueryResult Result;
1855 Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
1857 Если (EnumHasAnyFlags(ExecutionFlags, EDirectQueryExecutionFlags::AllowBoundQueries) || !Description.Callback.Function)
1859   Объявляет — const bool bHasRelationConditions = UE::Editor::DataStorage::Private::HasRelationConditions(Description);
1860   Объявляет — const FTedsRelationAdapter* RelationAdapter = bHasRelationConditions ? &Environment.GetRelationAdapter() : nullptr;
1861   Объявляет — const FTedsHierarchicalRelationManager* HierarchyManager = bHasRelationConditions ? &Environment.GetHierarchicalRelationManager() : nullptr;
1863   Объявляет — auto ExecuteFunction = [&Result, &Callback, &Description, &Environment, &EntityManager, bHasRelationConditions, RelationAdapter, HierarchyManager](FMassExecutionContext& Context) { using namespace Processors::Private; FMassDirectContextForwarder QueryContext(Context, Environment, Description); if (bHasRelationConditions) { UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange( Context, Description, EntityManager, *RelationAdapter, HierarchyManager, [&](int32 SubStart, int32 SubLength) { QueryContext.Implementation.SetSubRange(SubStart, SubLength); Callback(Description, QueryContext); Result.Count += SubLength; }); QueryContext.Implementation.ClearSubRange(); } else { Callback(Description, QueryContext); Result.Count += Context.GetNumEntities(); } };
1888   Объявляет — FMassExecutionContext Context(EntityManager);
1889   Вызывает Context.SetDeferredCommandBuffer(Environment.GetSharedMassCommandBuffer())
1890   Вызывает Context.SetFlushDeferredCommands(false)
1892   Если (EnumHasAnyFlags(ExecutionFlags, EDirectQueryExecutionFlags::ParallelizeChunks))
1894     Объявляет — const FMassEntityQuery::EParallelExecutionFlags Mode = EnumHasAnyFlags(ExecutionFlags, EDirectQueryExecutionFlags::AutoBalanceParallelChunkProcessing) ? FMassEntityQuery::EParallelExecutionFlags::AutoBalance : FMassEntityQuery::EParallelExecutionFlags::Default;
1898     Вызывает NativeQuery.ParallelForEachEntityChunk(Context, ExecuteFunction, Mode)
1900   Иначе
1902     Вызывает NativeQuery.ForEachEntityChunk(Context, ExecuteFunction)
1905 Иначе
1907   Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
1909 Возвращает Result
```

<a id="sym-233795"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1865 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1002(FMassExecutionContext& Context)
```

Лямбда AST · строки 1865–1886

```
1863 Захват лямбды — [&Result, &Callback, &Description, &Environment, &EntityManager, bHasRelationConditions, RelationAdapter, HierarchyManager]
1866 Объявляет — using namespace Processors::Private;
1867 Объявляет — FMassDirectContextForwarder QueryContext(Context, Environment, Description);
1869 Если (bHasRelationConditions)
1871   Вызывает UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange( Context, Description, EntityManager, *RelationAdapter, HierarchyManager, [&](int32 SubStart, int32 SubLength) { QueryContext.Implementation.SetSubRange(SubStart, SubLength); Callback(Description, QueryContext); Result.Count += SubLength; })
1879   Вызывает QueryContext.Implementation.ClearSubRange()
1881 Иначе
1883   Вызывает Callback(Description, QueryContext)
1884   Обновляет Result.Count операцией += с Context.GetNumEntities()
```

<a id="sym-233796"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1002::__anon3a971aab1102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1874 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1002::__anon3a971aab1102(int32 SubStart, int32 SubLength)
```

Лямбда AST · строки 1874–1878

```
1873 Захват лямбды — [&]
1875 Вызывает QueryContext.Implementation.SetSubRange(SubStart, SubLength)
1876 Вызывает Callback(Description, QueryContext)
1877 Обновляет Result.Count операцией += с SubLength
```

<a id="sym-233797"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1912 · function

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::Queries::TQueryFunction<void> & Callback,UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,UE::Editor::DataStorage::ERunQueryFlags ExecutionFlags)
```

AST · строки 1912–1967

```
1920 Объявляет — using namespace UE::Editor::DataStorage;
1921 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1923 Объявляет — FQueryResult Result;
1924 Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
1927 Если (!QueryContext_ProcessorApi::SupportsCapabilities(Callback.CapabilityMask))
1929   Вызывает QueryContext_ProcessorApi::StaticReportCompatibility(Callback.CapabilityMask)
1930   Объявляет — FQueryResult UnsupportedResult;
1931   Записывает в UnsupportedResult.Completed значение FQueryResult::ECompletion::Unsupported
1932   Возвращает UnsupportedResult
1935 Если (EnumHasAnyFlags(ExecutionFlags, ERunQueryFlags::AllowBoundQueries) || !Description.Callback.Function)
1937   Объявляет — FMassExecutionContext Context(EntityManager);
1938   Вызывает Context.SetDeferredCommandBuffer(Environment.GetSharedMassCommandBuffer())
1939   Вызывает Context.SetFlushDeferredCommands(false)
1940   Объявляет — auto ExecuteFunction = [&Result, &Callback, &Environment](FMassExecutionContext& Context) { using namespace Processors::Private; FProcessorContextEnvironment MassContextEnvironment(Environment, Context); QueryContext_ProcessorApi QueryContext(MassContextEnvironment); // This assumes that there already has been a check that the provided function is compatible with the query. Callback.Call(QueryContext, MassContextEnvironment); Result.Count += Context.GetNumEntities(); };
1949   Если (EnumHasAnyFlags(ExecutionFlags, ERunQueryFlags::ParallelizeChunks))
1951     Объявляет — FMassEntityQuery::EParallelExecutionFlags Mode = EnumHasAnyFlags(ExecutionFlags, ERunQueryFlags::AutoBalanceParallelChunkProcessing) ? FMassEntityQuery::EParallelExecutionFlags::AutoBalance : FMassEntityQuery::EParallelExecutionFlags::Default;
1955     Вызывает NativeQuery.ParallelForEachEntityChunk(Context, ExecuteFunction, Mode)
1957   Иначе
1959     Вызывает NativeQuery.ForEachEntityChunk(Context, ExecuteFunction)
1962 Иначе
1964   Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
1966 Возвращает Result
```

<a id="sym-233798"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1941 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1202(FMassExecutionContext& Context)
```

Лямбда AST · строки 1941–1948

```
1940 Захват лямбды — [&Result, &Callback, &Environment]
1942 Объявляет — using namespace Processors::Private;
1943 Объявляет — FProcessorContextEnvironment MassContextEnvironment(Environment, Context);
1944 Объявляет — QueryContext_ProcessorApi QueryContext(MassContextEnvironment);
1946 Вызывает Callback.Call(QueryContext, MassContextEnvironment)
1947 Обновляет Result.Count операцией += с Context.GetNumEntities()
```

<a id="sym-233799"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 1969 · function

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(const UE::Editor::DataStorage::Queries::TConstQueryFunction<void> & Callback,const UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,UE::Editor::DataStorage::ERunQueryFlags ExecutionFlags)
```

AST · строки 1969–2046

```
1977 Объявляет — using namespace UE::Editor::DataStorage;
1978 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1981 Если (!QueryContext_ProcessorApi::SupportsCapabilities(Callback.CapabilityMask))
1983   Вызывает QueryContext_ProcessorApi::StaticReportCompatibility(Callback.CapabilityMask)
1984   Объявляет — FQueryResult UnsupportedResult;
1985   Записывает в UnsupportedResult.Completed значение FQueryResult::ECompletion::Unsupported
1986   Возвращает UnsupportedResult
1989 Объявляет — FQueryResult Result;
1990 Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
1992 Если (EnumHasAnyFlags(ExecutionFlags, ERunQueryFlags::AllowBoundQueries) || !Description.Callback.Function)
1994   Объявляет — const bool bHasRelationConditions = UE::Editor::DataStorage::Private::HasRelationConditions(Description);
1995   Объявляет — const FTedsRelationAdapter* RelationAdapter = bHasRelationConditions ? &Environment.GetRelationAdapter() : nullptr;
1996   Объявляет — const FTedsHierarchicalRelationManager* HierarchyManager = bHasRelationConditions ? &Environment.GetHierarchicalRelationManager() : nullptr;
1998   Объявляет — auto ExecuteFunction = [&Result, &Callback, &Environment, &Description, &EntityManager, bHasRelationConditions, RelationAdapter, HierarchyManager](FMassExecutionContext& Context) { using namespace Processors::Private; FConstProcessorContextEnvironment MassContextEnvironment(Environment, Context); QueryContext_ConstProcessorApi QueryContext(MassContextEnvironment); if (bHasRelationConditions) { UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange( Context, Description, EntityManager, *RelationAdapter, HierarchyManager, [&](int32 SubStart, int32 SubLength) { MassContextEnvironment.SetSubRange(SubStart, SubLength); Callback.Call(QueryContext, MassContextEnvironment); Result.Count += SubLength; }); MassContextEnvironment.ClearSubRange(); } else { Callback.Call(QueryContext, MassContextEnvironment); Result.Count += Context.GetNumEntities(); } };
2024   Объявляет — FMassExecutionContext Context(EntityManager);
2025   Вызывает Context.SetDeferredCommandBuffer(Environment.GetSharedMassCommandBuffer())
2026   Вызывает Context.SetFlushDeferredCommands(false)
2028   Если (EnumHasAnyFlags(ExecutionFlags, ERunQueryFlags::ParallelizeChunks))
2030     Объявляет — const FMassEntityQuery::EParallelExecutionFlags Mode = EnumHasAnyFlags(ExecutionFlags, ERunQueryFlags::AutoBalanceParallelChunkProcessing) ? FMassEntityQuery::EParallelExecutionFlags::AutoBalance : FMassEntityQuery::EParallelExecutionFlags::Default;
2034     Вызывает NativeQuery.ParallelForEachEntityChunk(Context, ExecuteFunction, Mode)
2036   Иначе
2038     Вызывает NativeQuery.ForEachEntityChunk(Context, ExecuteFunction)
2041 Иначе
2043   Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
2045 Возвращает Result
```

<a id="sym-233800"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2000 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1302(FMassExecutionContext& Context)
```

Лямбда AST · строки 2000–2022

```
1998 Захват лямбды — [&Result, &Callback, &Environment, &Description, &EntityManager, bHasRelationConditions, RelationAdapter, HierarchyManager]
2001 Объявляет — using namespace Processors::Private;
2002 Объявляет — FConstProcessorContextEnvironment MassContextEnvironment(Environment, Context);
2003 Объявляет — QueryContext_ConstProcessorApi QueryContext(MassContextEnvironment);
2005 Если (bHasRelationConditions)
2007   Вызывает UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange( Context, Description, EntityManager, *RelationAdapter, HierarchyManager, [&](int32 SubStart, int32 SubLength) { MassContextEnvironment.SetSubRange(SubStart, SubLength); Callback.Call(QueryContext, MassContextEnvironment); Result.Count += SubLength; })
2015   Вызывает MassContextEnvironment.ClearSubRange()
2017 Иначе
2019   Вызывает Callback.Call(QueryContext, MassContextEnvironment)
2020   Обновляет Result.Count операцией += с Context.GetNumEntities()
```

<a id="sym-233801"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1302::__anon3a971aab1402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2010 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1302::__anon3a971aab1402(int32 SubStart, int32 SubLength)
```

Лямбда AST · строки 2010–2014

```
2009 Захват лямбды — [&]
2011 Вызывает MassContextEnvironment.SetSubRange(SubStart, SubLength)
2012 Вызывает Callback.Call(QueryContext, MassContextEnvironment)
2013 Обновляет Result.Count операцией += с SubLength
```

<a id="sym-233802"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2048 · function

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::SubqueryCallbackRef & Callback,UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,FMassExecutionContext & ParentContext)
```

AST · строки 2048–2080

```
2056 Объявляет — using namespace UE::Editor::DataStorage;
2058 Объявляет — FQueryResult Result;
2059 Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
2061 Вызывает checkf(Description.Callback.ExecutionMode != EExecutionMode::ThreadedChunks, TEXT("TEDS Sub-queries do not support parallel chunk processing."))
2064 Объявляет — FMassExecutionContext Context(EntityManager);
2065 Вызывает Context.SetDeferredCommandBuffer(ParentContext.GetSharedDeferredCommandBuffer())
2066 Вызывает Context.SetFlushDeferredCommands(false)
2068 Вызывает NativeQuery.ForEachEntityChunk(Context, [&Result, &Callback, &Description, &Environment](FMassExecutionContext& Context) { using namespace Processors::Private; // No need to cache any subsystem dependencies as these are not accessible from a subquery. FMassSubqueryContextForwarder QueryContext(Context, Environment, Description); Callback(Description, QueryContext); Result.Count += Context.GetNumEntities(); } )
2079 Возвращает Result
```

<a id="sym-233803"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2070 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1502(FMassExecutionContext& Context)
```

Лямбда AST · строки 2070–2076

```
2069 Захват лямбды — [&Result, &Callback, &Description, &Environment]
2071 Объявляет — using namespace Processors::Private;
2073 Объявляет — FMassSubqueryContextForwarder QueryContext(Context, Environment, Description);
2074 Вызывает Callback(Description, QueryContext)
2075 Обновляет Result.Count операцией += с Context.GetNumEntities()
```

<a id="sym-233804"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2082 · function

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::SubqueryCallbackRef & Callback,UE::Editor::DataStorage::FQueryDescription & Description,UE::Editor::DataStorage::RowHandle RowHandle,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,FMassExecutionContext & ParentContext)
```

AST · строки 2082–2130

```
2091 Объявляет — using namespace UE::Editor::DataStorage;
2093 Объявляет — FQueryResult Result;
2094 Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
2096 Объявляет — FMassEntityHandle NativeEntity = FMassEntityHandle::FromNumber(RowHandle);
2097 Если (EntityManager.IsEntityActive(NativeEntity))
2099   Вызывает checkf(Description.Callback.ExecutionMode != EExecutionMode::ThreadedChunks, TEXT("TEDS Sub-queries do not support parallel chunk processing."))
2102   Объявляет — FMassArchetypeHandle NativeArchetype = EntityManager.GetArchetypeForEntityUnsafe(NativeEntity);
2103   Объявляет — FMassExecutionContext Context(EntityManager);
2104   Вызывает Context.SetEntityCollection(FMassArchetypeEntityCollection(NativeArchetype, { NativeEntity }, FMassArchetypeEntityCollection::NoDuplicates))
2105   Вызывает Context.SetDeferredCommandBuffer(ParentContext.GetSharedDeferredCommandBuffer())
2106   Вызывает Context.SetFlushDeferredCommands(false)
2108   Объявляет — const FTedsHierarchyAccessInterface* HierarchyAccessInterface = nullptr;
2109   Если (!Description.Hierarchy.IsNone())
2111     Объявляет — FHierarchyHandle Handle = Environment.GetHierarchyRegistrar().FindHierarchyByName(Description.Hierarchy);
2112     Записывает в HierarchyAccessInterface значение Environment.GetHierarchyRegistrar().GetAccessInterface(Handle)
2115   Вызывает NativeQuery.ForEachEntityChunk(Context, [&Result, &Callback, &Description, &Environment, HierarchyAccessInterface](FMassExecutionContext& Context) { using namespace Processors::Private; // No need to cache any subsystem dependencies as these are not accessible from a subquery. FMassSubqueryContextForwarder QueryContext(Context, Environment, Description); QueryContext.SetHierarchyAccessInterface(HierarchyAccessInterface); Callback(Description, QueryContext); Result.Count += Context.GetNumEntities(); } )
2127   Вызывает checkf(Result.Count < 2, TEXT("Single row subquery produced multiple results."))
2129 Возвращает Result
```

<a id="sym-233805"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2117 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1602(FMassExecutionContext& Context)
```

Лямбда AST · строки 2117–2125

```
2116 Захват лямбды — [&Result, &Callback, &Description, &Environment, HierarchyAccessInterface]
2118 Объявляет — using namespace Processors::Private;
2120 Объявляет — FMassSubqueryContextForwarder QueryContext(Context, Environment, Description);
2121 Вызывает QueryContext.SetHierarchyAccessInterface(HierarchyAccessInterface)
2123 Вызывает Callback(Description, QueryContext)
2124 Обновляет Result.Count операцией += с Context.GetNumEntities()
```

<a id="sym-233806"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2132 · function

```
void FTypedElementQueryProcessorData::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 2132–2179

```
2134 Объявляет — using namespace UE::Editor::DataStorage;
2136 Объявляет — FExtendedQuery* StoredQuery = QueryStore->GetMutable(ParentQuery);
2138 Вызывает checkf(StoredQuery, TEXT("A query callback was registered for execution without an associated query. Processor: [%s]"), *GetProcessorName())
2140 Объявляет — FQueryDescription& Description = StoredQuery->Description;
2142 Объявляет — const bool bHasRelationConditions = UE::Editor::DataStorage::Private::HasRelationConditions(Description);
2143 Объявляет — const FTedsRelationAdapter* RelationAdapter = bHasRelationConditions ? &Environment->GetRelationAdapter() : nullptr;
2144 Объявляет — const FTedsHierarchicalRelationManager* HierarchyManager = bHasRelationConditions ? &Environment->GetHierarchicalRelationManager() : nullptr;
2146 Объявляет — auto ExecuteFunction = [this, &Description, &EntityManager, bHasRelationConditions, RelationAdapter, HierarchyManager](FMassExecutionContext& Context) { if (PrepareCachedDependenciesOnQuery(Description, Context)) { Processors::Private::FMassContextForwarder QueryContext(Description, Context, *QueryStore, *Environment); if (bHasRelationConditions) { UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange( Context, Description, EntityManager, *RelationAdapter, HierarchyManager, [&](int32 SubStart, int32 SubLength) { QueryContext.SetSubRange(SubStart, SubLength); Description.Callback.Function(Description, QueryContext); }); QueryContext.ClearSubRange(); } else { Description.Callback.Function(Description, QueryContext); } } };
2171 Если (StoredQuery->Description.Callback.ExecutionMode == EExecutionMode::ThreadedChunks)
2173   Вызывает NativeQuery.ParallelForEachEntityChunk(Context, ExecuteFunction)
2175 Иначе
2177   Вызывает NativeQuery.ForEachEntityChunk(Context, ExecuteFunction)
```

<a id="sym-233807"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2148 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1702(FMassExecutionContext& Context)
```

Лямбда AST · строки 2148–2169

```
2146 Захват лямбды — [this, &Description, &EntityManager, bHasRelationConditions, RelationAdapter, HierarchyManager]
2149 Если (PrepareCachedDependenciesOnQuery(Description, Context))
2151   Объявляет — Processors::Private::FMassContextForwarder QueryContext(Description, Context, *QueryStore, *Environment);
2153   Если (bHasRelationConditions)
2155     Вызывает UE::Editor::DataStorage::Private::ForEachRelationFilteredSubrange( Context, Description, EntityManager, *RelationAdapter, HierarchyManager, [&](int32 SubStart, int32 SubLength) { QueryContext.SetSubRange(SubStart, SubLength); Description.Callback.Function(Description, QueryContext); })
2162     Вызывает QueryContext.ClearSubRange()
2164   Иначе
2166     Вызывает Description.Callback.Function(Description, QueryContext)
```

<a id="sym-233808"></a>

## FTypedElementQueryProcessorData::Execute::__anon3a971aab1702::__anon3a971aab1802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2158 · function

```
FTypedElementQueryProcessorData::Execute::__anon3a971aab1702::__anon3a971aab1802(int32 SubStart, int32 SubLength)
```

Лямбда AST · строки 2158–2161

```
2157 Захват лямбды — [&]
2159 Вызывает QueryContext.SetSubRange(SubStart, SubLength)
2160 Вызывает Description.Callback.Function(Description, QueryContext)
```

<a id="sym-233809"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::UTypedElementQueryProcessorCallbackAdapterProcessorBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2187 · function

```
UTypedElementQueryProcessorCallbackAdapterProcessorBase::UTypedElementQueryProcessorCallbackAdapterProcessorBase()
```

AST · строки 2187–2192

```
2188 Инициализирует — : Data(*this)
2190 Записывает в bAllowMultipleInstances значение true
2191 Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-233810"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2194 · function

```
FMassEntityQuery & UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetQuery()
```

Границы Ctags · строки 2194–2197

```
2196 Возвращает Data.NativeQuery
```

<a id="sym-233811"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2199 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2199–2206

```
2205 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, {})
```

<a id="sym-233812"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ShouldAllowQueryBasedPruning

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2208 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorBase::ShouldAllowQueryBasedPruning(const bool bRuntimeMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2208–2215

```
2214 Возвращает false
```

<a id="sym-233813"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallbackData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2217 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallbackData(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment,TArrayView<FMassEntityQuery> Subqueries)
```

AST · строки 2217–2237

```
2224 Объявляет — using namespace UE::Editor::DataStorage;
2226 Объявляет — bool Result = Data.CommonQueryConfiguration(*this, Query, QueryHandle, QueryStore, Environment, Subqueries);
2228 Записывает в bRequiresGameThreadExecution значение Query.Description.Callback.ExecutionMode == EExecutionMode::GameThread
2229 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Editor)
2230 Записывает в ExecutionOrder.ExecuteInGroup значение Query.Description.Callback.Group
2231 Записывает в ExecutionOrder.ExecuteBefore значение Query.Description.Callback.BeforeGroups
2232 Записывает в ExecutionOrder.ExecuteAfter значение Query.Description.Callback.AfterGroups
2233 Записывает в ProcessingPhase значение Data.MapToMassProcessingPhase(Query.Description.Callback.Phase)
2235 Вызывает Super::PostInitProperties()
2236 Возвращает Result
```

<a id="sym-233814"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2239 · function

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueries(const TSharedRef<FMassEntityManager> &)
```

AST · строки 2239–2242

```
2240 Пустое тело функции.
```

<a id="sym-233815"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::PostInitProperties

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2244 · function

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::PostInitProperties()
```

Передаёт управление Super::Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2244–2247

```
2246 Вызывает Super::Super::PostInitProperties()
```

<a id="sym-233816"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetProcessorName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2249 · function

```
FString UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetProcessorName() const
```

Возвращает результат Data.GetProcessorName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2249–2252

```
2251 Возвращает Data.GetProcessorName()
```

<a id="sym-233817"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::DebugOutputDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2254 · function

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 2254–2261

```
2256 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
2257   Вызывает UMassProcessor::DebugOutputDescription(Ar, Indent)
2258   Вызывает Ar.Logf(TEXT("\n%*sType: Editor Processor"), Indent, TEXT(""))
2259   Вызывает Data.DebugOutputDescription(Ar, Indent)
```

<a id="sym-233818"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2263 · function

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

Передаёт управление Data.Execute с аргументами EntityManager, Context. Сам вызов записан как отдельная инструкция.

AST · строки 2263–2266

```
2265 Вызывает Data.Execute(EntityManager, Context)
```

<a id="sym-233819"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2268 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2268–2275

```
2274 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233820"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2277 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2277–2284

```
2283 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233821"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2286 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2293

```
2292 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233822"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2295 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2295–2302

```
2301 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233823"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2304 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2304–2311

```
2310 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233824"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2313 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2313–2320

```
2319 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233825"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2322 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2322–2329

```
2328 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233826"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2331 · function

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2331–2338

```
2337 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233827"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::UTypedElementQueryObserverCallbackAdapterProcessorBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2345 · function

```
UTypedElementQueryObserverCallbackAdapterProcessorBase::UTypedElementQueryObserverCallbackAdapterProcessorBase()
```

AST · строки 2345–2350

```
2346 Инициализирует — : Data(*this)
2348 Записывает в bAllowMultipleInstances значение true
2349 Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-233828"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2352 · function

```
FMassEntityQuery & UTypedElementQueryObserverCallbackAdapterProcessorBase::GetQuery()
```

Границы Ctags · строки 2352–2355

```
2354 Возвращает Data.NativeQuery
```

<a id="sym-233829"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2357 · function

```
const UScriptStruct * UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedType() const
```

Возвращает результат GetSingleObservedType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2357–2360

```
2359 Возвращает GetSingleObservedType()
```

<a id="sym-233830"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedOperations

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2362 · function

```
EMassObservedOperationFlags UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedOperations() const
```

AST · строки 2362–2365

```
2364 Возвращает static_cast<EMassObservedOperationFlags>(ObservedOperations)
```

<a id="sym-233831"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2367 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2367–2374

```
2373 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, {})
```

<a id="sym-233832"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallbackData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2376 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallbackData(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment,TArrayView<FMassEntityQuery> Subqueries)
```

AST · строки 2376–2408

```
2382 Объявляет — using namespace UE::Editor::DataStorage;
2384 Объявляет — bool Result = Data.CommonQueryConfiguration(*this, Query, QueryHandle, QueryStore, Environment, Subqueries);
2386 Записывает в bRequiresGameThreadExecution значение Query.Description.Callback.ExecutionMode == EExecutionMode::GameThread
2387 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Editor)
2389 Вызывает ObservedTypes.Reset()
2390 Вызывает ObservedTypes.Add(Query.Description.Callback.MonitoredType)
2392 Выбор ветви — switch (Query.Description.Callback.Type)
2394   Ветка EQueryCallbackType::ObserveAdd
2395     Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
2396     Выходит из ближайшего цикла или switch — break;
2397   Ветка EQueryCallbackType::ObserveRemove
2398     Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
2399     Выходит из ближайшего цикла или switch — break;
2400   Ветка default
2401     Вызывает checkf(false, TEXT("Query type %i is not supported from the observer processor adapter."), static_cast<int>(Query.Description.Callback.Type))
2403     Возвращает false
2406 Вызывает Super::PostInitProperties()
2407 Возвращает Result
```

<a id="sym-233833"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2410 · function

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 2410–2413

```
2411 Пустое тело функции.
```

<a id="sym-233834"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::PostInitProperties

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2415 · function

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::PostInitProperties()
```

Передаёт управление Super::Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2415–2418

```
2417 Вызывает Super::Super::PostInitProperties()
```

<a id="sym-233835"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::Register

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2420 · function

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::Register()
```

AST · строки 2420–2423

```
2421 Пустое тело функции.
```

<a id="sym-233836"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetProcessorName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2425 · function

```
FString UTypedElementQueryObserverCallbackAdapterProcessorBase::GetProcessorName() const
```

Возвращает результат Data.GetProcessorName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2425–2428

```
2427 Возвращает Data.GetProcessorName()
```

<a id="sym-233837"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::DebugOutputDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2430 · function

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 2430–2453

```
2432 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
2433   Вызывает UMassObserverProcessor::DebugOutputDescription(Ar, Indent)
2434   Объявляет — const uint8 ObservationTypes = static_cast<uint8>(GetObservedOperations());
2436   Если (ObservationTypes)
2438     Цикл — for (uint8 OperationIndex = 0; OperationIndex < static_cast<uint8>(EMassObservedOperation::MAX); ++OperationIndex)
2440       Если ((ObservationTypes & (1 << OperationIndex)))
2442         Вызывает Ar.Logf(TEXT("\n%*sType: Editor %s Observer"), Indent, TEXT("") , *UEnum::GetValueAsString(static_cast<EMassObservedOperation>(OperationIndex)))
2447   Иначе
2449     Вызывает Ar.Logf(TEXT("\n%*sType: Editor <Unknown> Observer"), Indent, TEXT(""))
2451   Вызывает Data.DebugOutputDescription(Ar, Indent)
```

<a id="sym-233838"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2456 · function

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

Передаёт управление Data.Execute с аргументами EntityManager, Context. Сам вызов записан как отдельная инструкция.

AST · строки 2456–2459

```
2458 Вызывает Data.Execute(EntityManager, Context)
```

<a id="sym-233839"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2461 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2461–2468

```
2467 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233840"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2470 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2470–2477

```
2476 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233841"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2479 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2479–2486

```
2485 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233842"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2488 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2488–2495

```
2494 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233843"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2497 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2497–2504

```
2503 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233844"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2506 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2506–2513

```
2512 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233845"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2515 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2515–2522

```
2521 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233846"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.cpp, строка 2524 · function

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

Возвращает результат ConfigureQueryCallbackData с аргументами Query, QueryHandle, QueryStore, Environment, NativeSubqueries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2524–2531

```
2530 Возвращает ConfigureQueryCallbackData(Query, QueryHandle, QueryStore, Environment, NativeSubqueries)
```

<a id="sym-233847"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::FPhasePreOrPostAmbleExecutor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 23 · prototype

```
UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::FPhasePreOrPostAmbleExecutor(FMassEntityManager & EntityManager,float DeltaTime)
```

[Разбор связанной реализации](symbols-0234.md#sym-233784)

<a id="sym-233848"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::~FPhasePreOrPostAmbleExecutor

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 24 · prototype

```
UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::~FPhasePreOrPostAmbleExecutor()
```

[Разбор связанной реализации](symbols-0234.md#sym-233785)

<a id="sym-233849"></a>

## UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::ExecuteQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 26 · prototype

```
void UE::Editor::DataStorage::FPhasePreOrPostAmbleExecutor::ExecuteQuery(FQueryDescription & Description,FExtendedQueryStore & QueryStore,FEnvironment & Environment,FMassEntityQuery & NativeQuery,QueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0234.md#sym-233786)

<a id="sym-233850"></a>

## FTypedElementQueryProcessorData::FTypedElementQueryProcessorData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 42 · prototype

```
FTypedElementQueryProcessorData::FTypedElementQueryProcessorData()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233851"></a>

## FTypedElementQueryProcessorData::FTypedElementQueryProcessorData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 43 · prototype

```
FTypedElementQueryProcessorData::FTypedElementQueryProcessorData(UMassProcessor & Owner)
```

[Разбор связанной реализации](symbols-0234.md#sym-233788)

<a id="sym-233852"></a>

## FTypedElementQueryProcessorData::CommonQueryConfiguration

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 45 · prototype

```
bool FTypedElementQueryProcessorData::CommonQueryConfiguration(UMassProcessor & InOwner,UE::Editor::DataStorage::FExtendedQuery & InQuery,UE::Editor::DataStorage::FExtendedQueryStore::Handle InQueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & InQueryStore,UE::Editor::DataStorage::FEnvironment & InEnvironment,TArrayView<FMassEntityQuery> Subqueries)
```

[Разбор связанной реализации](symbols-0234.md#sym-233789)

<a id="sym-233853"></a>

## FTypedElementQueryProcessorData::MapToMassProcessingPhase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 52 · prototype

```
EMassProcessingPhase FTypedElementQueryProcessorData::MapToMassProcessingPhase(UE::Editor::DataStorage::EQueryTickPhase Phase)
```

[Разбор связанной реализации](symbols-0234.md#sym-233790)

<a id="sym-233854"></a>

## FTypedElementQueryProcessorData::GetProcessorName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 53 · prototype

```
FString FTypedElementQueryProcessorData::GetProcessorName() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233791)

<a id="sym-233855"></a>

## FTypedElementQueryProcessorData::DebugOutputDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 54 · prototype

```
void FTypedElementQueryProcessorData::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233792)

<a id="sym-233856"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 56 · prototype

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::DirectQueryCallbackRef & Callback,UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,UE::Editor::DataStorage::EDirectQueryExecutionFlags ExecutionFlags)
```

[Разбор связанной реализации](symbols-0234.md#sym-233794)

<a id="sym-233857"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 63 · prototype

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::Queries::TQueryFunction<void> & Callback,UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,UE::Editor::DataStorage::ERunQueryFlags ExecutionFlags)
```

[Разбор связанной реализации](symbols-0234.md#sym-233797)

<a id="sym-233858"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 70 · prototype

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(const UE::Editor::DataStorage::Queries::TConstQueryFunction<void> & Callback,const UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,UE::Editor::DataStorage::ERunQueryFlags ExecutionFlags)
```

[Разбор связанной реализации](symbols-0234.md#sym-233799)

<a id="sym-233859"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 77 · prototype

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::SubqueryCallbackRef & Callback,UE::Editor::DataStorage::FQueryDescription & Description,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,FMassExecutionContext & ParentContext)
```

[Разбор связанной реализации](symbols-0234.md#sym-233802)

<a id="sym-233860"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 84 · prototype

```
UE::Editor::DataStorage::FQueryResult FTypedElementQueryProcessorData::Execute(UE::Editor::DataStorage::SubqueryCallbackRef & Callback,UE::Editor::DataStorage::FQueryDescription & Description,UE::Editor::DataStorage::RowHandle RowHandle,FMassEntityQuery & NativeQuery,FMassEntityManager & EntityManager,UE::Editor::DataStorage::FEnvironment & Environment,FMassExecutionContext & ParentContext)
```

[Разбор связанной реализации](symbols-0234.md#sym-233804)

<a id="sym-233861"></a>

## FTypedElementQueryProcessorData::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 92 · prototype

```
void FTypedElementQueryProcessorData::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0234.md#sym-233806)

<a id="sym-233862"></a>

## FTypedElementQueryProcessorData::PrepareCachedDependenciesOnQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 94 · prototype

```
bool FTypedElementQueryProcessorData::PrepareCachedDependenciesOnQuery(UE::Editor::DataStorage::FQueryDescription & Description,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0234.md#sym-233793)

<a id="sym-233863"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::UTypedElementQueryProcessorCallbackAdapterProcessorBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 112 · prototype

```
UTypedElementQueryProcessorCallbackAdapterProcessorBase::UTypedElementQueryProcessorCallbackAdapterProcessorBase()
```

[Разбор связанной реализации](symbols-0234.md#sym-233809)

<a id="sym-233864"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 114 · prototype

```
FMassEntityQuery & UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetQuery()
```

[Разбор связанной реализации](symbols-0234.md#sym-233810)

<a id="sym-233865"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 115 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233811)

<a id="sym-233866"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ShouldAllowQueryBasedPruning

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 121 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorBase::ShouldAllowQueryBasedPruning(const bool bRuntimeMode) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233812)

<a id="sym-233867"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallbackData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 124 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueryCallbackData(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment,TArrayView<FMassEntityQuery> Subqueries)
```

[Разбор связанной реализации](symbols-0234.md#sym-233813)

<a id="sym-233868"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 130 · prototype

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::ConfigureQueries(const TSharedRef<FMassEntityManager> &)
```

[Разбор связанной реализации](symbols-0234.md#sym-233814)

<a id="sym-233869"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 131 · prototype

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & TargetParentQuery)
```

[Разбор связанной реализации](symbols-0234.md#sym-233818)

<a id="sym-233870"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::PostInitProperties

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 133 · prototype

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0234.md#sym-233815)

<a id="sym-233871"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetProcessorName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 134 · prototype

```
FString UTypedElementQueryProcessorCallbackAdapterProcessorBase::GetProcessorName() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233816)

<a id="sym-233872"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorBase::DebugOutputDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 135 · prototype

```
void UTypedElementQueryProcessorCallbackAdapterProcessorBase::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233817)

<a id="sym-233873"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 162 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233819)

<a id="sym-233874"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 178 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233820)

<a id="sym-233875"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 194 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233821)

<a id="sym-233876"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 210 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233822)

<a id="sym-233877"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 226 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233823)

<a id="sym-233878"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 242 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233824)

<a id="sym-233879"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 258 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233825)

<a id="sym-233880"></a>

## UTypedElementQueryProcessorCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 274 · prototype

```
bool UTypedElementQueryProcessorCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233826)

<a id="sym-233881"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::UTypedElementQueryObserverCallbackAdapterProcessorBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 293 · prototype

```
UTypedElementQueryObserverCallbackAdapterProcessorBase::UTypedElementQueryObserverCallbackAdapterProcessorBase()
```

[Разбор связанной реализации](symbols-0234.md#sym-233827)

<a id="sym-233882"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 295 · prototype

```
FMassEntityQuery & UTypedElementQueryObserverCallbackAdapterProcessorBase::GetQuery()
```

[Разбор связанной реализации](symbols-0234.md#sym-233828)

<a id="sym-233883"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 296 · prototype

```
const UScriptStruct * UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233829)

<a id="sym-233884"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedOperations

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 297 · prototype

```
EMassObservedOperationFlags UTypedElementQueryObserverCallbackAdapterProcessorBase::GetObservedOperations() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233830)

<a id="sym-233885"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 298 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233831)

<a id="sym-233886"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallbackData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 305 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueryCallbackData(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment,TArrayView<FMassEntityQuery> Subqueries)
```

[Разбор связанной реализации](symbols-0234.md#sym-233832)

<a id="sym-233887"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 311 · prototype

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0234.md#sym-233833)

<a id="sym-233888"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::Execute

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 312 · prototype

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & TargetParentQuery)
```

[Разбор связанной реализации](symbols-0234.md#sym-233838)

<a id="sym-233889"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::PostInitProperties

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 314 · prototype

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0234.md#sym-233834)

<a id="sym-233890"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::Register

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 315 · prototype

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::Register()
```

[Разбор связанной реализации](symbols-0234.md#sym-233835)

<a id="sym-233891"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::GetProcessorName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 316 · prototype

```
FString UTypedElementQueryObserverCallbackAdapterProcessorBase::GetProcessorName() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233836)

<a id="sym-233892"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorBase::DebugOutputDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 317 · prototype

```
void UTypedElementQueryObserverCallbackAdapterProcessorBase::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233837)

<a id="sym-233893"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 343 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith1Subquery::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233839)

<a id="sym-233894"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 359 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith2Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233840)

<a id="sym-233895"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 375 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith3Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233841)

<a id="sym-233896"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 391 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith4Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233842)

<a id="sym-233897"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 407 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith5Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233843)

<a id="sym-233898"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 423 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith6Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233844)

<a id="sym-233899"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 439 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith7Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233845)

<a id="sym-233900"></a>

## UTypedElementQueryObserverCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Processors/TypedElementProcessorAdaptors.h, строка 455 · prototype

```
bool UTypedElementQueryObserverCallbackAdapterProcessorWith8Subqueries::ConfigureQueryCallback(UE::Editor::DataStorage::FExtendedQuery & Query,UE::Editor::DataStorage::FExtendedQueryStore::Handle QueryHandle,UE::Editor::DataStorage::FExtendedQueryStore & QueryStore,UE::Editor::DataStorage::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0234.md#sym-233846)

<a id="sym-233901"></a>

## UDefaultPropertySearcherFactory::RegisterPropertySearchers

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/DefaultPropertySearcherFactory.cpp, строка 13 · function

```
void UDefaultPropertySearcherFactory::RegisterPropertySearchers(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 13–30

```
15 Объявляет — using namespace UE::Editor::DataStorage::Searchers;
17 Объявляет — auto RegisterCallback = [&DataStorageUi]<typename Searcher, typename PropertyType>() { DataStorageUi.RegisterSearcherGeneratorForProperty(PropertyType::StaticClass(), [](TWeakObjectPtr<const UScriptStruct> ColumnType, const FProperty& Property) { return MakeShared<Searcher>(ColumnType, CastField<PropertyType>(&Property)); }); };
27 Вызывает RegisterCallback.operator()<FStringSearcher, FStrProperty>()
28 Вызывает RegisterCallback.operator()<FTextSearcher, FTextProperty>()
29 Вызывает RegisterCallback.operator()<FNameSearcher, FNameProperty>()
```

<a id="sym-233902"></a>

## UDefaultPropertySearcherFactory::RegisterPropertySearchers::__anon66ac9bfe0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/DefaultPropertySearcherFactory.cpp, строка 21 · function

```
UDefaultPropertySearcherFactory::RegisterPropertySearchers::__anon66ac9bfe0102(TWeakObjectPtr<const UScriptStruct> ColumnType, const FProperty& Property)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Возвращает MakeShared<Searcher>(ColumnType, CastField<PropertyType>(&Property))
```

<a id="sym-233903"></a>

## UDefaultPropertySearcherFactory::RegisterPropertySearchers

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/DefaultPropertySearcherFactory.h, строка 18 · prototype

```
void UDefaultPropertySearcherFactory::RegisterPropertySearchers(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233901)

<a id="sym-233904"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::TPropertySearcherBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.h, строка 21 · prototype

```
UE::Editor::DataStorage::Searchers::TPropertySearcherBase::TPropertySearcherBase(TWeakObjectPtr<const UScriptStruct> ColumnType,const PropertyType * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233908)

<a id="sym-233905"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.h, строка 23 · prototype

```
void UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233909)

<a id="sym-233906"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.h, строка 26 · prototype

```
void UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const SearchableType & Value) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233907"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetValue

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.h, строка 29 · prototype

```
const SearchableType * UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetValue(const ICoreProvider & Storage,const UScriptStruct * Column,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233910)

<a id="sym-233908"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::TPropertySearcherBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.inl, строка 8 · function

```
UE::Editor::DataStorage::Searchers::TPropertySearcherBase::TPropertySearcherBase(TWeakObjectPtr<const UScriptStruct> ColumnType,const PropertyType * Property)
```

AST · строки 8–13

```
10 Инициализирует — : ColumnType(MoveTemp(ColumnType)) , Property(Property)
12 Пустое тело функции.
```

<a id="sym-233909"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.inl, строка 16 · function

```
void UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 16–26

```
19 Если (const UScriptStruct* Column = ColumnType.Get())
21   Если (const SearchableType* Value = GetValue(Storage, Column, Row))
23     Вызывает GetSearchableString(SearchableString, Storage, *Value)
```

<a id="sym-233910"></a>

## UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetValue

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/PropertySearcherBase.inl, строка 29 · function

```
const SearchableType * UE::Editor::DataStorage::Searchers::TPropertySearcherBase::GetValue(const ICoreProvider & Storage,const UScriptStruct * Column,RowHandle Row) const
```

AST · строки 29–37

```
32 Если (const void* Data = Storage.GetColumnData(Row, Column))
34   Возвращает Property->template ContainerPtrToValuePtr<SearchableType>(Data)
36 Возвращает nullptr
```

<a id="sym-233911"></a>

## UE::Editor::DataStorage::Searchers::FStringSearcher::FStringSearcher

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.cpp, строка 11 · function

```
UE::Editor::DataStorage::Searchers::FStringSearcher::FStringSearcher(TWeakObjectPtr<const UScriptStruct> ColumnType,const FStrProperty * Property)
```

AST · строки 11–13

```
12 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
13 Пустое тело функции.
```

<a id="sym-233912"></a>

## UE::Editor::DataStorage::Searchers::FStringSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.cpp, строка 15 · function

```
void UE::Editor::DataStorage::Searchers::FStringSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FString & Value) const
```

Выполняет присваивание SearchableString из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в SearchableString значение Value
```

<a id="sym-233913"></a>

## UE::Editor::DataStorage::Searchers::FTextSearcher::FTextSearcher

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.cpp, строка 24 · function

```
UE::Editor::DataStorage::Searchers::FTextSearcher::FTextSearcher(TWeakObjectPtr<const UScriptStruct> ColumnType,const FTextProperty * Property)
```

AST · строки 24–26

```
25 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
26 Пустое тело функции.
```

<a id="sym-233914"></a>

## UE::Editor::DataStorage::Searchers::FTextSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.cpp, строка 28 · function

```
void UE::Editor::DataStorage::Searchers::FTextSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FText & Value) const
```

AST · строки 28–31

```
30 Записывает в SearchableString значение Value.ToString()
```

<a id="sym-233915"></a>

## UE::Editor::DataStorage::Searchers::FNameSearcher::FNameSearcher

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.cpp, строка 37 · function

```
UE::Editor::DataStorage::Searchers::FNameSearcher::FNameSearcher(TWeakObjectPtr<const UScriptStruct> ColumnType,const FNameProperty * Property)
```

AST · строки 37–39

```
38 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
39 Пустое тело функции.
```

<a id="sym-233916"></a>

## UE::Editor::DataStorage::Searchers::FNameSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.cpp, строка 41 · function

```
void UE::Editor::DataStorage::Searchers::FNameSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FName & Value) const
```

AST · строки 41–44

```
43 Записывает в SearchableString значение Value.ToString()
```

<a id="sym-233917"></a>

## UE::Editor::DataStorage::Searchers::FStringSearcher::FStringSearcher

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.h, строка 25 · prototype

```
UE::Editor::DataStorage::Searchers::FStringSearcher::FStringSearcher(TWeakObjectPtr<const UScriptStruct> ColumnType,const FStrProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233911)

<a id="sym-233918"></a>

## UE::Editor::DataStorage::Searchers::FStringSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.h, строка 28 · prototype

```
void UE::Editor::DataStorage::Searchers::FStringSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FString & Value) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233912)

<a id="sym-233919"></a>

## UE::Editor::DataStorage::Searchers::FTextSearcher::FTextSearcher

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.h, строка 36 · prototype

```
UE::Editor::DataStorage::Searchers::FTextSearcher::FTextSearcher(TWeakObjectPtr<const UScriptStruct> ColumnType,const FTextProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233913)

<a id="sym-233920"></a>

## UE::Editor::DataStorage::Searchers::FTextSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.h, строка 39 · prototype

```
void UE::Editor::DataStorage::Searchers::FTextSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FText & Value) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233914)

<a id="sym-233921"></a>

## UE::Editor::DataStorage::Searchers::FNameSearcher::FNameSearcher

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.h, строка 47 · prototype

```
UE::Editor::DataStorage::Searchers::FNameSearcher::FNameSearcher(TWeakObjectPtr<const UScriptStruct> ColumnType,const FNameProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233915)

<a id="sym-233922"></a>

## UE::Editor::DataStorage::Searchers::FNameSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySearchers/StringSearchers.h, строка 50 · prototype

```
void UE::Editor::DataStorage::Searchers::FNameSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FName & Value) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233916)

<a id="sym-233923"></a>

## UDefaultPropertySorterFactory::RegisterPropertySorters

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/DefaultPropertySorterFactory.cpp, строка 14 · function

```
void UDefaultPropertySorterFactory::RegisterPropertySorters(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 14–59

```
16 Объявляет — using namespace UE::Editor::DataStorage::Sorters;
18 Объявляет — auto RegisterCallback = [&DataStorageUi]<typename Sorter, typename PropertyType>() { DataStorageUi.RegisterSorterGeneratorForProperty(PropertyType::StaticClass(), [](TWeakObjectPtr<const UScriptStruct> ColumnType, const FProperty& Property) { return MakeShared<Sorter>(ColumnType, CastField<PropertyType>(&Property)); }); };
27 Объявляет — auto RegisterNumericCallback = [&DataStorageUi]<typename ValueType, typename PropertyType>() { DataStorageUi.RegisterSorterGeneratorForProperty(PropertyType::StaticClass(), [](TWeakObjectPtr<const UScriptStruct> ColumnType, const FProperty& Property) { return MakeShared<TNumericSorter<ValueType, PropertyType>>(ColumnType, CastField<PropertyType>(&Property)); }); };
37 Вызывает RegisterCallback.operator()<FStringSorter, FStrProperty>()
38 Вызывает RegisterCallback.operator()<FTextSorter, FTextProperty>()
39 Вызывает RegisterCallback.operator()<FNameSorter, FNameProperty>()
42 Вызывает RegisterNumericCallback.operator()<int64, FInt64Property>()
43 Вызывает RegisterNumericCallback.operator()<int32, FIntProperty>()
44 Вызывает RegisterNumericCallback.operator()<int16, FInt16Property>()
45 Вызывает RegisterNumericCallback.operator()<int8, FInt8Property>()
48 Вызывает RegisterNumericCallback.operator()<uint64, FUInt64Property>()
49 Вызывает RegisterNumericCallback.operator()<uint32, FUInt32Property>()
50 Вызывает RegisterNumericCallback.operator()<uint16, FUInt16Property>()
51 Вызывает RegisterNumericCallback.operator()<uint8, FByteProperty>()
54 Вызывает RegisterNumericCallback.operator()<float, FFloatProperty>()
55 Вызывает RegisterNumericCallback.operator()<double, FDoubleProperty>()
58 Вызывает RegisterCallback.operator()<FBooleanSorter, FBoolProperty>()
```

<a id="sym-233924"></a>

## UDefaultPropertySorterFactory::RegisterPropertySorters::__anon51baba220102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/DefaultPropertySorterFactory.cpp, строка 22 · function

```
UDefaultPropertySorterFactory::RegisterPropertySorters::__anon51baba220102(TWeakObjectPtr<const UScriptStruct> ColumnType, const FProperty& Property)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает MakeShared<Sorter>(ColumnType, CastField<PropertyType>(&Property))
```

<a id="sym-233925"></a>

## UDefaultPropertySorterFactory::RegisterPropertySorters::__anon51baba220202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/DefaultPropertySorterFactory.cpp, строка 31 · function

```
UDefaultPropertySorterFactory::RegisterPropertySorters::__anon51baba220202(TWeakObjectPtr<const UScriptStruct> ColumnType, const FProperty& Property)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Возвращает MakeShared<TNumericSorter<ValueType, PropertyType>>(ColumnType, CastField<PropertyType>(&Property))
```

<a id="sym-233926"></a>

## UDefaultPropertySorterFactory::RegisterPropertySorters

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/DefaultPropertySorterFactory.h, строка 18 · prototype

```
void UDefaultPropertySorterFactory::RegisterPropertySorters(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233923)

<a id="sym-233927"></a>

## UE::Editor::DataStorage::Sorters::FBooleanSorter::FBooleanSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.cpp, строка 8 · function

```
UE::Editor::DataStorage::Sorters::FBooleanSorter::FBooleanSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FBoolProperty * Property)
```

AST · строки 8–11

```
9 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
10 Пустое тело функции.
```

<a id="sym-233928"></a>

## UE::Editor::DataStorage::Sorters::FBooleanSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.cpp, строка 13 · function

```
int32 UE::Editor::DataStorage::Sorters::FBooleanSorter::Compare(const bool & Left,const bool & Right) const
```

AST · строки 13–16

```
15 Возвращает static_cast<int32>(Left) - static_cast<int32>(Right)
```

<a id="sym-233929"></a>

## UE::Editor::DataStorage::Sorters::FBooleanSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.cpp, строка 18 · function

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FBooleanSorter::CalculatePrefix(const bool & Value,uint32 ByteIndex) const
```

Возвращает результат CreateSortPrefix с аргументами ByteIndex, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает CreateSortPrefix(ByteIndex, Value)
```

<a id="sym-233930"></a>

## UE::Editor::DataStorage::Sorters::TNumericSorter::TNumericSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 26 · prototype

```
UE::Editor::DataStorage::Sorters::TNumericSorter::TNumericSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const NumericPropertyType * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233936)

<a id="sym-233931"></a>

## UE::Editor::DataStorage::Sorters::TNumericSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 29 · prototype

```
int32 UE::Editor::DataStorage::Sorters::TNumericSorter::Compare(const NumericType & Left,const NumericType & Right) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233937)

<a id="sym-233932"></a>

## UE::Editor::DataStorage::Sorters::TNumericSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 30 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::TNumericSorter::CalculatePrefix(const NumericType & Value,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233938)

<a id="sym-233933"></a>

## UE::Editor::DataStorage::Sorters::FBooleanSorter::FBooleanSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 37 · prototype

```
UE::Editor::DataStorage::Sorters::FBooleanSorter::FBooleanSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FBoolProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233927)

<a id="sym-233934"></a>

## UE::Editor::DataStorage::Sorters::FBooleanSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 40 · prototype

```
int32 UE::Editor::DataStorage::Sorters::FBooleanSorter::Compare(const bool & Left,const bool & Right) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233928)

<a id="sym-233935"></a>

## UE::Editor::DataStorage::Sorters::FBooleanSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 41 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FBooleanSorter::CalculatePrefix(const bool & Value,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233929)

<a id="sym-233936"></a>

## UE::Editor::DataStorage::Sorters::TNumericSorter::TNumericSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 50 · function

```
UE::Editor::DataStorage::Sorters::TNumericSorter::TNumericSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const NumericPropertyType * Property)
```

AST · строки 50–54

```
52 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
53 Пустое тело функции.
```

<a id="sym-233937"></a>

## UE::Editor::DataStorage::Sorters::TNumericSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 57 · function

```
int32 UE::Editor::DataStorage::Sorters::TNumericSorter::Compare(const NumericType & Left,const NumericType & Right) const
```

AST · строки 57–60

```
59 Возвращает Left == Right ? 0 : (Left < Right ? -1 : 1)
```

<a id="sym-233938"></a>

## UE::Editor::DataStorage::Sorters::TNumericSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/NumericSorters.h, строка 63 · function

```
FPrefixInfo UE::Editor::DataStorage::Sorters::TNumericSorter::CalculatePrefix(const NumericType & Value,uint32 ByteIndex) const
```

Возвращает результат CreateSortPrefix с аргументами ByteIndex, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает CreateSortPrefix(ByteIndex, Value)
```

<a id="sym-233939"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::TPropertySorterBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 21 · prototype

```
UE::Editor::DataStorage::Sorters::TPropertySorterBase::TPropertySorterBase(TWeakObjectPtr<const UScriptStruct> ColumnType,const PropertyType * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233947)

<a id="sym-233940"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 23 · prototype

```
int32 UE::Editor::DataStorage::Sorters::TPropertySorterBase::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233948)

<a id="sym-233941"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 24 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::TPropertySorterBase::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233949)

<a id="sym-233942"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetSortType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 25 · prototype

```
ESortType UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetSortType() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233950)

<a id="sym-233943"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetShortName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 26 · prototype

```
FText UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetShortName() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233951)

<a id="sym-233944"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 29 · prototype

```
int32 UE::Editor::DataStorage::Sorters::TPropertySorterBase::Compare(const CompareType & Left,const CompareType & Right) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233945"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 30 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::TPropertySorterBase::CalculatePrefix(const CompareType & Value,uint32 ByteIndex) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-233946"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetValue

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.h, строка 33 · prototype

```
const CompareType * UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetValue(const ICoreProvider & Storage,const UScriptStruct * Column,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233952)

<a id="sym-233947"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::TPropertySorterBase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.inl, строка 8 · function

```
UE::Editor::DataStorage::Sorters::TPropertySorterBase::TPropertySorterBase(TWeakObjectPtr<const UScriptStruct> ColumnType,const PropertyType * Property)
```

AST · строки 8–13

```
10 Инициализирует — : ColumnType(MoveTemp(ColumnType)) , Property(Property)
12 Пустое тело функции.
```

<a id="sym-233948"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.inl, строка 16 · function

```
int32 UE::Editor::DataStorage::Sorters::TPropertySorterBase::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 16–29

```
19 Если (const UScriptStruct* Column = ColumnType.Get())
21   Объявляет — const CompareType* LeftValue = GetValue(Storage, Column, Left);
22   Объявляет — const CompareType* RightValue = GetValue(Storage, Column, Right);
24   Возвращает (LeftValue && RightValue) ? Compare(*LeftValue, *RightValue) : ((LeftValue == nullptr) - (RightValue == nullptr))
28 Возвращает 0
```

<a id="sym-233949"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.inl, строка 32 · function

```
FPrefixInfo UE::Editor::DataStorage::Sorters::TPropertySorterBase::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 32–46

```
35 Если (const UScriptStruct* Column = ColumnType.Get())
37   Если (const void* Data = Storage.GetColumnData(Row, Column))
39     Если (const CompareType* Value = Property->template ContainerPtrToValuePtr<CompareType>(Data))
41       Возвращает CalculatePrefix(*Value, ByteIndex)
45 Возвращает FPrefixInfo{}
```

<a id="sym-233950"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetSortType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.inl, строка 49 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetSortType() const
```

AST · строки 49–52

```
51 Возвращает SortType
```

<a id="sym-233951"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetShortName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.inl, строка 55 · function

```
FText UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetShortName() const
```

AST · строки 55–59

```
58 Возвращает ColumnType.IsValid() ? Property->GetDisplayNameText() : FText::GetEmpty()
```

<a id="sym-233952"></a>

## UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetValue

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/PropertySorterBase.inl, строка 62 · function

```
const CompareType * UE::Editor::DataStorage::Sorters::TPropertySorterBase::GetValue(const ICoreProvider & Storage,const UScriptStruct * Column,RowHandle Row) const
```

AST · строки 62–70

```
65 Если (const void* Data = Storage.GetColumnData(Row, Column))
67   Возвращает Property->template ContainerPtrToValuePtr<CompareType>(Data)
69 Возвращает nullptr
```

<a id="sym-233953"></a>

## UE::Editor::DataStorage::Sorters::FStringSorter::FStringSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 11 · function

```
UE::Editor::DataStorage::Sorters::FStringSorter::FStringSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FStrProperty * Property)
```

AST · строки 11–19

```
12 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
14 Объявляет — const FString& Sortable = Property->GetMetaData(TEXT("Sortable"));
15 Если (Sortable.Contains(TEXT("FString_CaseSensitive")))
17   Записывает в bCaseSensitive значение true
```

<a id="sym-233954"></a>

## UE::Editor::DataStorage::Sorters::FStringSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 21 · function

```
int32 UE::Editor::DataStorage::Sorters::FStringSorter::Compare(const FString & Left,const FString & Right) const
```

Возвращает результат Left.Compare с аргументами Right, bCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Left.Compare(Right, bCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase)
```

<a id="sym-233955"></a>

## UE::Editor::DataStorage::Sorters::FStringSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 26 · function

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FStringSorter::CalculatePrefix(const FString & Value,uint32 ByteIndex) const
```

AST · строки 26–32

```
28 Объявляет — FPrefixInfo Result = bCaseSensitive ? CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseSensitive{}, Value)) : CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseInsensitive{}, Value));
31 Возвращает Result
```

<a id="sym-233956"></a>

## UE::Editor::DataStorage::Sorters::FTextSorter::FTextSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 40 · function

```
UE::Editor::DataStorage::Sorters::FTextSorter::FTextSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FTextProperty * Property)
```

AST · строки 40–48

```
41 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
43 Объявляет — const FString& Sortable = Property->GetMetaData(TEXT("Sortable"));
44 Если (Sortable.Contains(TEXT("FText_CaseSensitive")))
46   Записывает в bCaseSensitive значение true
```

<a id="sym-233957"></a>

## UE::Editor::DataStorage::Sorters::FTextSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 50 · function

```
int32 UE::Editor::DataStorage::Sorters::FTextSorter::Compare(const FText & Left,const FText & Right) const
```

AST · строки 50–55

```
52 Возвращает bCaseSensitive ? Left.CompareTo(Right) : Left.CompareToCaseIgnored(Right)
```

<a id="sym-233958"></a>

## UE::Editor::DataStorage::Sorters::FTextSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 57 · function

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FTextSorter::CalculatePrefix(const FText & Value,uint32 ByteIndex) const
```

AST · строки 57–62

```
59 Возвращает bCaseSensitive ? CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseSensitive{}, Value.ToString())) : CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseInsensitive{}, Value.ToString()))
```

<a id="sym-233959"></a>

## UE::Editor::DataStorage::Sorters::FNameSorter::FNameSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 70 · function

```
UE::Editor::DataStorage::Sorters::FNameSorter::FNameSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FNameProperty * Property)
```

AST · строки 70–82

```
71 Инициализирует — : BaseType(MoveTemp(ColumnType), Property)
73 Объявляет — const FString& Sortable = Property->GetMetaData(TEXT("Sortable"));
74 Если (Sortable.Contains(TEXT("FName_WithNone")))
76   Обновляет SortByFlags операцией |= с ESortByNameFlags::WithNone
78 Если (Sortable.Contains(TEXT("FName_RemoveLeadingSlash")))
80   Обновляет SortByFlags операцией |= с ESortByNameFlags::RemoveLeadingSlash
```

<a id="sym-233960"></a>

## UE::Editor::DataStorage::Sorters::FNameSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 84 · function

```
int32 UE::Editor::DataStorage::Sorters::FNameSorter::Compare(const FName & Left,const FName & Right) const
```

AST · строки 84–99

```
86 Выбор ветви — switch (SortByFlags)
88   Ветка default
90   Ветка ESortByNameFlags::Default
91     Возвращает TSortNameView(TSortByName<>{}, Left).Compare(Right)
92   Ветка ESortByNameFlags::WithNone
93     Возвращает TSortNameView(TSortByName<ESortByNameFlags::WithNone>{}, Left).Compare(Right)
94   Ветка ESortByNameFlags::RemoveLeadingSlash
95     Возвращает TSortNameView(TSortByName<ESortByNameFlags::RemoveLeadingSlash>{}, Left).Compare(Right)
96   Ветка ESortByNameFlags::WithNone | ESortByNameFlags::RemoveLeadingSlash
97     Возвращает TSortNameView(TSortByName<ESortByNameFlags::WithNone | ESortByNameFlags::RemoveLeadingSlash>{}, Left).Compare(Right)
```

<a id="sym-233961"></a>

## UE::Editor::DataStorage::Sorters::FNameSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.cpp, строка 101 · function

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FNameSorter::CalculatePrefix(const FName & Value,uint32 ByteIndex) const
```

AST · строки 101–117

```
103 Выбор ветви — switch (SortByFlags)
105   Ветка default
107   Ветка ESortByNameFlags::Default
108     Возвращает CreateSortPrefix(ByteIndex, TSortNameView(TSortByName<>{}, Value))
109   Ветка ESortByNameFlags::WithNone
110     Возвращает CreateSortPrefix(ByteIndex, TSortNameView(TSortByName<ESortByNameFlags::WithNone>{}, Value))
111   Ветка ESortByNameFlags::RemoveLeadingSlash
112     Возвращает CreateSortPrefix(ByteIndex, TSortNameView(TSortByName<ESortByNameFlags::RemoveLeadingSlash>{}, Value))
113   Ветка ESortByNameFlags::WithNone | ESortByNameFlags::RemoveLeadingSlash
114     Возвращает CreateSortPrefix(ByteIndex, TSortNameView(TSortByName<ESortByNameFlags::WithNone | ESortByNameFlags::RemoveLeadingSlash>{}, Value))
```

<a id="sym-233962"></a>

## UE::Editor::DataStorage::Sorters::FStringSorter::FStringSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 25 · prototype

```
UE::Editor::DataStorage::Sorters::FStringSorter::FStringSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FStrProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233953)

<a id="sym-233963"></a>

## UE::Editor::DataStorage::Sorters::FStringSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 28 · prototype

```
int32 UE::Editor::DataStorage::Sorters::FStringSorter::Compare(const FString & Left,const FString & Right) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233954)

<a id="sym-233964"></a>

## UE::Editor::DataStorage::Sorters::FStringSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 29 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FStringSorter::CalculatePrefix(const FString & Value,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233955)

<a id="sym-233965"></a>

## UE::Editor::DataStorage::Sorters::FTextSorter::FTextSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 39 · prototype

```
UE::Editor::DataStorage::Sorters::FTextSorter::FTextSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FTextProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233956)

<a id="sym-233966"></a>

## UE::Editor::DataStorage::Sorters::FTextSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 42 · prototype

```
int32 UE::Editor::DataStorage::Sorters::FTextSorter::Compare(const FText & Left,const FText & Right) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233957)

<a id="sym-233967"></a>

## UE::Editor::DataStorage::Sorters::FTextSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 43 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FTextSorter::CalculatePrefix(const FText & Value,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233958)

<a id="sym-233968"></a>

## UE::Editor::DataStorage::Sorters::FNameSorter::FNameSorter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 53 · prototype

```
UE::Editor::DataStorage::Sorters::FNameSorter::FNameSorter(TWeakObjectPtr<const UScriptStruct> ColumnType,const FNameProperty * Property)
```

[Разбор связанной реализации](symbols-0234.md#sym-233959)

<a id="sym-233969"></a>

## UE::Editor::DataStorage::Sorters::FNameSorter::Compare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 56 · prototype

```
int32 UE::Editor::DataStorage::Sorters::FNameSorter::Compare(const FName & Left,const FName & Right) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233960)

<a id="sym-233970"></a>

## UE::Editor::DataStorage::Sorters::FNameSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/PropertySorters/StringSorters.h, строка 57 · prototype

```
FPrefixInfo UE::Editor::DataStorage::Sorters::FNameSorter::CalculatePrefix(const FName & Value,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233961)

<a id="sym-233971"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::FDirectContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 12 · function

```
UE::Editor::DataStorage::Queries::FDirectContextEnvironment::FDirectContextEnvironment(FEnvironment & Environment,UEditorDataStorage & DirectContext)
```

AST · строки 12–16

```
13 Инициализирует — : Environment(&Environment) , DirectContext(&DirectContext)
15 Пустое тело функции.
```

<a id="sym-233972"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetBatch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 18 · function

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetBatch(FRowHandleArrayView InRows)
```

Выполняет присваивание Rows из InRows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в Rows значение InRows
```

<a id="sym-233973"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 23 · function

```
FEnvironment * UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment()
```

AST · строки 23–26

```
25 Возвращает Environment
```

<a id="sym-233974"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 28 · function

```
const FEnvironment * UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment() const
```

AST · строки 28–31

```
30 Возвращает Environment
```

<a id="sym-233975"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 33 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetBatchRows() const
```

AST · строки 33–36

```
35 Возвращает Rows
```

<a id="sym-233976"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 38 · function

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

AST · строки 38–54

```
41 Если (!Rows.IsEmpty())
43   Объявляет — RowHandle Root = *Rows.GetData();
44   Объявляет — const void** ColumnsDataIt = ColumnsData.GetData();
45   Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
47     Записывает в *ColumnsDataIt++ значение DirectContext->GetColumnData(Root, ColumnType)
50 Иначе
52   Вызывает FMemory::Memzero(ColumnsData.GetData(), ColumnsData.NumBytes())
```

<a id="sym-233977"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 56 · function

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 56–73

```
59 Если (!Rows.IsEmpty())
62   Объявляет — RowHandle Root = *Rows.GetData();
63   Объявляет — void** ColumnsDataIt = ColumnsData.GetData();
64   Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
66     Записывает в *ColumnsDataIt++ значение DirectContext->GetColumnData(Root, ColumnType)
69 Иначе
71   Вызывает FMemory::Memzero(ColumnsData.GetData(), ColumnsData.NumBytes())
```

<a id="sym-233978"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 75 · function

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetCurrentRow(RowHandle Row)
```

Выполняет присваивание CurrentRow из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в CurrentRow значение Row
```

<a id="sym-233979"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::FConstDirectContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 86 · function

```
UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::FConstDirectContextEnvironment(const FEnvironment & Environment,const UEditorDataStorage & DirectContext)
```

AST · строки 86–90

```
87 Инициализирует — : Environment(&Environment) , DirectContext(&DirectContext)
89 Пустое тело функции.
```

<a id="sym-233980"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetBatch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 92 · function

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetBatch(FRowHandleArrayView InRows)
```

Выполняет присваивание Rows из InRows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в Rows значение InRows
```

<a id="sym-233981"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 97 · function

```
FEnvironment * UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment()
```

AST · строки 97–101

```
99 Вызывает checkf(false, TEXT("Calling a mutable version of the environment is not supported by a const environment."))
100 Возвращает nullptr
```

<a id="sym-233982"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 103 · function

```
const FEnvironment * UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment() const
```

AST · строки 103–106

```
105 Возвращает Environment
```

<a id="sym-233983"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 108 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetBatchRows() const
```

AST · строки 108–111

```
110 Возвращает Rows
```

<a id="sym-233984"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 113 · function

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

AST · строки 113–129

```
116 Если (!Rows.IsEmpty())
118   Объявляет — RowHandle Root = *Rows.GetData();
119   Объявляет — const void** ColumnsDataIt = ColumnsData.GetData();
120   Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
122     Записывает в *ColumnsDataIt++ значение DirectContext->GetColumnData(Root, ColumnType)
125 Иначе
127   Вызывает FMemory::Memzero(ColumnsData.GetData(), ColumnsData.NumBytes())
```

<a id="sym-233985"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 131 · function

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 131–136

```
134 Вызывает checkf(false, TEXT("Retrieving mutable columns is not supported from a const environment."))
135 Вызывает FMemory::Memzero(ColumnsData.GetData(), ColumnsData.NumBytes())
```

<a id="sym-233986"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.cpp, строка 138 · function

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetCurrentRow(RowHandle Row)
```

Выполняет присваивание CurrentRow из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в CurrentRow значение Row
```

<a id="sym-233987"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::FDirectContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 21 · prototype

```
UE::Editor::DataStorage::Queries::FDirectContextEnvironment::FDirectContextEnvironment()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233988"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::FDirectContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 22 · prototype

```
UE::Editor::DataStorage::Queries::FDirectContextEnvironment::FDirectContextEnvironment(FEnvironment & Environment,UEditorDataStorage & DirectContext)
```

[Разбор связанной реализации](symbols-0234.md#sym-233971)

<a id="sym-233989"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetBatch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 24 · prototype

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetBatch(FRowHandleArrayView InRows)
```

[Разбор связанной реализации](symbols-0234.md#sym-233972)

<a id="sym-233990"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 26 · prototype

```
FEnvironment * UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment()
```

[Разбор связанной реализации](symbols-0234.md#sym-233973)

<a id="sym-233991"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 27 · prototype

```
const FEnvironment * UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetEnvironment() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233974)

<a id="sym-233992"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 29 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetBatchRows() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233975)

<a id="sym-233993"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 30 · prototype

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233976)

<a id="sym-233994"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 31 · prototype

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-0234.md#sym-233977)

<a id="sym-233995"></a>

## UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 32 · prototype

```
void UE::Editor::DataStorage::Queries::FDirectContextEnvironment::SetCurrentRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0234.md#sym-233978)

<a id="sym-233996"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::FConstDirectContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 43 · prototype

```
UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::FConstDirectContextEnvironment()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-233997"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::FConstDirectContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 44 · prototype

```
UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::FConstDirectContextEnvironment(const FEnvironment & Environment,const UEditorDataStorage & DirectContext)
```

[Разбор связанной реализации](symbols-0234.md#sym-233979)

<a id="sym-233998"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetBatch

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 46 · prototype

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetBatch(FRowHandleArrayView InRows)
```

[Разбор связанной реализации](symbols-0234.md#sym-233980)

<a id="sym-233999"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 48 · prototype

```
FEnvironment * UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment()
```

[Разбор связанной реализации](symbols-0234.md#sym-233981)

<a id="sym-234000"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 49 · prototype

```
const FEnvironment * UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetEnvironment() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233982)

